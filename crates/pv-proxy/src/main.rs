//! `pv-proxy`: local HTTP CONNECT + TLS MITM fallback proxy for PhoenixVencord.
//!
//! Used when in-process hooks are unavailable (for example, right after a Discord
//! update). Only Discord API hosts are intercepted; all other CONNECT targets
//! are tunnelled untouched. Sensitive headers (`Authorization`, `Cookie`) are
//! never logged.

mod ca;

use ca::CaAuthority;
use pv_core::{normalize_route, split_query, Chain, ChainOutcome, Config, HostState, HttpMethod};
use pv_plugins::builtin_plugins;
use rustls::pki_types::ServerName;
use rustls::ServerConfig;
use serde_json::Value;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::{TlsAcceptor, TlsConnector};

const INTERCEPT_HOSTS: &[&str] = &["discord.com", "discordapp.com"];

fn should_intercept(host: &str) -> bool {
    let h = host.split(':').next().unwrap_or(host).to_ascii_lowercase();
    INTERCEPT_HOSTS
        .iter()
        .any(|&base| h == base || h.ends_with(&format!(".{base}")))
}

#[derive(Clone)]
struct AppState {
    ca: Arc<CaAuthority>,
    client_tls: Arc<rustls::ClientConfig>,
    chain: Arc<Chain>,
    host_state: Arc<Mutex<HostState>>,
}

#[derive(Debug)]
struct DynamicCertResolver {
    ca: Arc<CaAuthority>,
}

impl rustls::server::ResolvesServerCert for DynamicCertResolver {
    fn resolve(
        &self,
        client_hello: rustls::server::ClientHello<'_>,
    ) -> Option<Arc<rustls::sign::CertifiedKey>> {
        let sni = client_hello.server_name()?;
        self.ca.cert_for_host(sni).ok()
    }
}

fn build_client_tls_config() -> rustls::ClientConfig {
    let roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    rustls::ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth()
}

fn build_server_tls_config(ca: Arc<CaAuthority>) -> ServerConfig {
    ServerConfig::builder()
        .with_no_client_auth()
        .with_cert_resolver(Arc::new(DynamicCertResolver { ca }))
}

#[tokio::main]
async fn main() {
    let _ = rustls::crypto::ring::default_provider().install_default();

    let addr: SocketAddr = std::env::var("PV_PROXY_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:18463".to_string())
        .parse()
        .expect("invalid PV_PROXY_ADDR");

    let ca = Arc::new(CaAuthority::generate_ephemeral().expect("CA generation failed"));
    if let Ok(ca_out) = std::env::var("PV_CA_PEM_OUT") {
        std::fs::write(&ca_out, ca.ca_pem()).expect("failed to write PV_CA_PEM_OUT");
        eprintln!("wrote ephemeral CA PEM to {ca_out}");
    }

    let mut cfg = Config::default();
    cfg.set_enabled("silentTyping", true);
    cfg.set_enabled("unindent", true);
    let state = AppState {
        ca,
        client_tls: Arc::new(build_client_tls_config()),
        chain: Arc::new(Chain::new(builtin_plugins())),
        host_state: Arc::new(Mutex::new(HostState::new(cfg))),
    };

    let listener = TcpListener::bind(addr).await.expect("bind failed");
    eprintln!("pv-proxy listening on http://{addr}");

    loop {
        let Ok((stream, peer)) = listener.accept().await else {
            continue;
        };
        if !peer.ip().is_loopback() {
            continue;
        }
        let st = state.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_client(stream, st).await {
                eprintln!("conn error: {e}");
            }
        });
    }
}

async fn handle_client(mut client: TcpStream, state: AppState) -> Result<(), String> {
    let head = read_http_head(&mut client).await?;
    let first_line = head
        .split("\r\n")
        .next()
        .ok_or("empty request")?;
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");

    if !method.eq_ignore_ascii_case("CONNECT") {
        client
            .write_all(b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\n\r\n")
            .await
            .map_err(|e| e.to_string())?;
        return Ok(());
    }

    let (host, port) = target
        .rsplit_once(':')
        .map(|(h, p)| (h, p.parse::<u16>().unwrap_or(443)))
        .unwrap_or((target, 443));

    client
        .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
        .await
        .map_err(|e| e.to_string())?;

    if !should_intercept(host) || port != 443 {
        let mut upstream = TcpStream::connect((host, port))
            .await
            .map_err(|e| format!("connect {host}:{port}: {e}"))?;
        let _ = tokio::io::copy_bidirectional(&mut client, &mut upstream).await;
        return Ok(());
    }

    let server_cfg = Arc::new(build_server_tls_config(Arc::clone(&state.ca)));
    let acceptor = TlsAcceptor::from(server_cfg);
    let mut tls_client = acceptor
        .accept(client)
        .await
        .map_err(|e| format!("tls accept {host}: {e}"))?;

    let upstream_tcp = TcpStream::connect((host, port))
        .await
        .map_err(|e| format!("upstream connect {host}:{port}: {e}"))?;
    let server_name = ServerName::try_from(host.to_string())
        .map_err(|_| format!("invalid server name {host}"))?;
    let connector = TlsConnector::from(Arc::clone(&state.client_tls));
    let mut tls_upstream = connector
        .connect(server_name, upstream_tcp)
        .await
        .map_err(|e| format!("upstream tls {host}: {e}"))?;

    // Handle HTTP/1.1 request/response loop; switch to raw tunnel if upgraded (WebSocket).
    loop {
        let Some((raw_req_head, req_body)) = read_http_message(&mut tls_client).await? else {
            break;
        };
        let (method_str, path) = parse_request_line(&raw_req_head)?;
        let method = HttpMethod::from_str_lossy(&method_str);
        let route = normalize_route(&path);
        let query = split_query(&path);

        let is_upgrade = raw_req_head
            .to_ascii_lowercase()
            .contains("\r\nupgrade:");

        if is_upgrade {
            tls_upstream
                .write_all(raw_req_head.as_bytes())
                .await
                .map_err(|e| e.to_string())?;
            tls_upstream
                .write_all(&req_body)
                .await
                .map_err(|e| e.to_string())?;
            let _ = tokio::io::copy_bidirectional(&mut tls_client, &mut tls_upstream).await;
            break;
        }

        let mut json_body: Option<Value> = if req_body.is_empty() {
            None
        } else {
            serde_json::from_slice(&req_body).ok()
        };

        let outcome = {
            let mut hs = state.host_state.lock().map_err(|_| "host lock poisoned")?;
            state
                .chain
                .run_rest_request(&mut hs, method, &route, query, &mut json_body)
        };

        match outcome {
            ChainOutcome::Reply { status, body } => {
                let bytes = body
                    .map(|v| serde_json::to_vec(&v).unwrap_or_default())
                    .unwrap_or_default();
                let resp = format!(
                    "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n",
                    bytes.len()
                );
                tls_client
                    .write_all(resp.as_bytes())
                    .await
                    .map_err(|e| e.to_string())?;
                if !bytes.is_empty() {
                    tls_client
                        .write_all(&bytes)
                        .await
                        .map_err(|e| e.to_string())?;
                }
                continue;
            }
            ChainOutcome::Drop => {
                let resp = "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: keep-alive\r\n\r\n";
                tls_client
                    .write_all(resp.as_bytes())
                    .await
                    .map_err(|e| e.to_string())?;
                continue;
            }
            ChainOutcome::Changed => {
                let new_body = json_body
                    .map(|v| serde_json::to_vec(&v).unwrap_or_default())
                    .unwrap_or_default();
                let rewritten_head = replace_content_length(&raw_req_head, new_body.len());
                tls_upstream
                    .write_all(rewritten_head.as_bytes())
                    .await
                    .map_err(|e| e.to_string())?;
                tls_upstream
                    .write_all(&new_body)
                    .await
                    .map_err(|e| e.to_string())?;
            }
            ChainOutcome::Pass => {
                tls_upstream
                    .write_all(raw_req_head.as_bytes())
                    .await
                    .map_err(|e| e.to_string())?;
                tls_upstream
                    .write_all(&req_body)
                    .await
                    .map_err(|e| e.to_string())?;
            }
        }

        let Some((raw_resp_head, resp_body)) = read_http_message(&mut tls_upstream).await? else {
            break;
        };

        let status_code = parse_status_code(&raw_resp_head).unwrap_or(200);
        let is_compressed = raw_resp_head
            .to_ascii_lowercase()
            .contains("\r\ncontent-encoding:");
        let mut resp_json: Option<Value> = if !is_compressed && !resp_body.is_empty() {
            serde_json::from_slice(&resp_body).ok()
        } else {
            None
        };

        let resp_outcome = if resp_json.is_some() {
            let mut hs = state.host_state.lock().map_err(|_| "host lock poisoned")?;
            state
                .chain
                .run_rest_response(&mut hs, method, &route, status_code, &mut resp_json)
        } else {
            ChainOutcome::Pass
        };

        match resp_outcome {
            ChainOutcome::Changed => {
                let new_body = resp_json
                    .map(|v| serde_json::to_vec(&v).unwrap_or_default())
                    .unwrap_or_default();
                let rewritten_head = replace_content_length(&raw_resp_head, new_body.len());
                tls_client
                    .write_all(rewritten_head.as_bytes())
                    .await
                    .map_err(|e| e.to_string())?;
                tls_client
                    .write_all(&new_body)
                    .await
                    .map_err(|e| e.to_string())?;
            }
            _ => {
                tls_client
                    .write_all(raw_resp_head.as_bytes())
                    .await
                    .map_err(|e| e.to_string())?;
                tls_client
                    .write_all(&resp_body)
                    .await
                    .map_err(|e| e.to_string())?;
            }
        }
    }

    Ok(())
}

async fn read_http_head<S: AsyncReadExt + Unpin>(stream: &mut S) -> Result<String, String> {
    let mut buf = Vec::with_capacity(1024);
    let mut tmp = [0u8; 1024];
    loop {
        let n = stream.read(&mut tmp).await.map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("unexpected EOF reading HTTP head".into());
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            return String::from_utf8(buf[..pos + 4].to_vec())
                .map_err(|_| "non-utf8 HTTP head".into());
        }
        if buf.len() > 64 * 1024 {
            return Err("HTTP head too large".into());
        }
    }
}

async fn read_http_message<S: AsyncReadExt + Unpin>(
    stream: &mut S,
) -> Result<Option<(String, Vec<u8>)>, String> {
    let mut buf = Vec::with_capacity(2048);
    let mut tmp = [0u8; 4096];
    let head_end;
    loop {
        let n = match stream.read(&mut tmp).await {
            Ok(n) => n,
            Err(e) if buf.is_empty() && e.kind() == std::io::ErrorKind::UnexpectedEof => {
                return Ok(None);
            }
            Err(e) => return Err(e.to_string()),
        };
        if n == 0 {
            if buf.is_empty() {
                return Ok(None);
            }
            return Err("unexpected EOF mid-header".into());
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            head_end = pos + 4;
            break;
        }
        if buf.len() > 64 * 1024 {
            return Err("HTTP head too large".into());
        }
    }

    let head = String::from_utf8(buf[..head_end].to_vec()).map_err(|_| "non-utf8 head")?;
    let mut body = buf[head_end..].to_vec();

    let content_len = find_content_length(&head);
    while body.len() < content_len {
        let n = stream.read(&mut tmp).await.map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("unexpected EOF reading body".into());
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(content_len);
    Ok(Some((head, body)))
}

fn parse_status_code(head: &str) -> Option<u16> {
    let first = head.split("\r\n").next()?;
    let mut parts = first.split_whitespace();
    let _proto = parts.next()?;
    parts.next()?.parse::<u16>().ok()
}

fn find_content_length(head: &str) -> usize {
    for line in head.split("\r\n").skip(1) {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                if let Ok(n) = v.trim().parse::<usize>() {
                    return n;
                }
            }
        }
    }
    0
}

fn replace_content_length(head: &str, new_len: usize) -> String {
    let mut out = String::with_capacity(head.len() + 16);
    let mut replaced = false;
    for (i, line) in head.split("\r\n").enumerate() {
        if i > 0 {
            out.push_str("\r\n");
        }
        if let Some((k, _)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                out.push_str(&format!("Content-Length: {new_len}"));
                replaced = true;
                continue;
            }
        }
        if !replaced && line.is_empty() && i > 0 {
            out.push_str(&format!("Content-Length: {new_len}\r\n"));
            replaced = true;
        }
        out.push_str(line);
    }
    out
}

fn parse_request_line(head: &str) -> Result<(String, String), String> {
    let first = head.split("\r\n").next().ok_or("empty head")?;
    let mut parts = first.split_whitespace();
    let method = parts.next().ok_or("missing method")?.to_string();
    let path = parts.next().ok_or("missing path")?.to_string();
    Ok((method, path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intercepts_only_discord_api_hosts() {
        assert!(should_intercept("discord.com"));
        assert!(should_intercept("canary.discord.com"));
        assert!(!should_intercept("example.com"));
        assert!(!should_intercept("notdiscord.com"));
    }

    #[test]
    fn updates_content_length_header() {
        let head = "POST /api/v9/messages HTTP/1.1\r\nHost: discord.com\r\nContent-Length: 10\r\n\r\n";
        let updated = replace_content_length(head, 42);
        assert!(updated.contains("Content-Length: 42"));
        assert!(!updated.contains("Content-Length: 10"));
    }

    #[tokio::test]
    async fn e2e_local_tls_mitm_applies_plugins() {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let ca = Arc::new(CaAuthority::generate_ephemeral().unwrap());

        // Fake upstream TLS server pretending to be discord.com.
        let upstream_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let upstream_addr = upstream_listener.local_addr().unwrap();
        let upstream_ca = Arc::clone(&ca);
        let upstream_task = tokio::spawn(async move {
            let (tcp, _) = upstream_listener.accept().await.unwrap();
            let acceptor = TlsAcceptor::from(Arc::new(build_server_tls_config(upstream_ca)));
            let mut tls = acceptor.accept(tcp).await.unwrap();
            let (head, body) = read_http_message(&mut tls).await.unwrap().unwrap();
            let body_str = String::from_utf8(body).unwrap();
            assert!(head.starts_with("POST /api/v9/channels/123/messages"));
            assert!(body_str.contains("fn a() {\\n    1\\n}"));
            let resp = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}";
            tls.write_all(resp).await.unwrap();
        });

        // Local proxy listener.
        let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let proxy_addr = proxy_listener.local_addr().unwrap();

        let mut cfg = Config::default();
        cfg.set_enabled("silentTyping", true);
        cfg.set_enabled("unindent", true);
        let proxy_ca = Arc::clone(&ca);
        let proxy_task = tokio::spawn(async move {
            let (mut client_tcp, _) = proxy_listener.accept().await.unwrap();
            let _head = read_http_head(&mut client_tcp).await.unwrap();
            client_tcp
                .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
                .await
                .unwrap();

            let acceptor = TlsAcceptor::from(Arc::new(build_server_tls_config(Arc::clone(&proxy_ca))));
            let mut tls_client = acceptor.accept(client_tcp).await.unwrap();

            // Client trusts the same ephemeral CA for the fake upstream in test.
            let mut root_store = rustls::RootCertStore::empty();
            root_store
                .add(rustls::pki_types::CertificateDer::from(proxy_ca.ca_der().to_vec()))
                .unwrap();
            let client_tls = Arc::new(
                rustls::ClientConfig::builder()
                    .with_root_certificates(root_store)
                    .with_no_client_auth(),
            );
            let up_tcp = TcpStream::connect(upstream_addr).await.unwrap();
            let mut tls_upstream = TlsConnector::from(client_tls)
                .connect(ServerName::try_from("discord.com".to_string()).unwrap(), up_tcp)
                .await
                .unwrap();

            let chain = Chain::new(builtin_plugins());
            let mut hs = HostState::new(cfg);

            while let Some((raw_head, req_body)) = read_http_message(&mut tls_client).await.unwrap() {
                let (m_str, path) = parse_request_line(&raw_head).unwrap();
                let method = HttpMethod::from_str_lossy(&m_str);
                let route = normalize_route(&path);
                let mut json_body: Option<Value> = if req_body.is_empty() {
                    None
                } else {
                    serde_json::from_slice(&req_body).ok()
                };
                match chain.run_rest_request(&mut hs, method, &route, None, &mut json_body) {
                    ChainOutcome::Reply { status, .. } => {
                        let resp = format!("HTTP/1.1 {status} No Content\r\nContent-Length: 0\r\n\r\n");
                        tls_client.write_all(resp.as_bytes()).await.unwrap();
                    }
                    ChainOutcome::Changed => {
                        let new_body = serde_json::to_vec(&json_body.unwrap()).unwrap();
                        let new_head = replace_content_length(&raw_head, new_body.len());
                        tls_upstream.write_all(new_head.as_bytes()).await.unwrap();
                        tls_upstream.write_all(&new_body).await.unwrap();
                        let (rh, rb) = read_http_message(&mut tls_upstream).await.unwrap().unwrap();
                        tls_client.write_all(rh.as_bytes()).await.unwrap();
                        tls_client.write_all(&rb).await.unwrap();
                    }
                    _ => unreachable!(),
                }
            }
        });

        // Simulated Discord client connecting through CONNECT + TLS trusting ca.
        let mut client_tcp = TcpStream::connect(proxy_addr).await.unwrap();
        client_tcp
            .write_all(b"CONNECT discord.com:443 HTTP/1.1\r\nHost: discord.com:443\r\n\r\n")
            .await
            .unwrap();
        let connect_resp = read_http_head(&mut client_tcp).await.unwrap();
        assert!(connect_resp.starts_with("HTTP/1.1 200"));

        let mut root_store = rustls::RootCertStore::empty();
        root_store
            .add(rustls::pki_types::CertificateDer::from(ca.ca_der().to_vec()))
            .unwrap();
        let tls_cfg = Arc::new(
            rustls::ClientConfig::builder()
                .with_root_certificates(root_store)
                .with_no_client_auth(),
        );
        let mut tls = TlsConnector::from(tls_cfg)
            .connect(ServerName::try_from("discord.com".to_string()).unwrap(), client_tcp)
            .await
            .unwrap();

        // 1. /science -> blocked locally with 204 (NoTrack)
        let sci = b"POST /api/v9/science HTTP/1.1\r\nHost: discord.com\r\nContent-Length: 2\r\n\r\n{}";
        tls.write_all(sci).await.unwrap();
        let (h1, _) = read_http_message(&mut tls).await.unwrap().unwrap();
        assert!(h1.starts_with("HTTP/1.1 204"));

        // 2. /typing -> blocked locally with 204 (SilentTyping)
        let typ = b"POST /api/v9/channels/123/typing HTTP/1.1\r\nHost: discord.com\r\nContent-Length: 0\r\n\r\n";
        tls.write_all(typ).await.unwrap();
        let (h2, _) = read_http_message(&mut tls).await.unwrap().unwrap();
        assert!(h2.starts_with("HTTP/1.1 204"));

        // 3. /messages -> unindented & forwarded to upstream
        let msg_body = br#"{"content":"```rs\n    fn a() {\n        1\n    }\n```"}"#;
        let msg_head = format!(
            "POST /api/v9/channels/123/messages HTTP/1.1\r\nHost: discord.com\r\nContent-Length: {}\r\n\r\n",
            msg_body.len()
        );
        tls.write_all(msg_head.as_bytes()).await.unwrap();
        tls.write_all(msg_body).await.unwrap();
        let (h3, b3) = read_http_message(&mut tls).await.unwrap().unwrap();
        assert!(h3.starts_with("HTTP/1.1 200"));
        assert_eq!(b3, b"{}");

        let _ = tls.shutdown().await;
        drop(tls);
        upstream_task.await.unwrap();
        proxy_task.await.unwrap();
    }
}
