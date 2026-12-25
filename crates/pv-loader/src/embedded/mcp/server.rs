//! Loopback HTTP/1.1 and JSON-RPC 2.0 server for the embedded MCP endpoint.

use super::*;

pub fn start_server() -> Result<u16, String> {
    if SERVER_RUNNING.load(Ordering::Acquire) {
        return Ok(bound_port());
    }
    let port = mcp_state()
        .lock()
        .map(|s| s.config.bind_port)
        .unwrap_or(DEFAULT_MCP_PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| {
            pv_log!(
                LogCategory::Mcp,
                LogLevel::Error,
                "pv-loader/mcp",
                "start_server bind failed 127.0.0.1:{port} error={e}"
            );
            format!("bind 127.0.0.1:{port}: {e}")
        })?;
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("set_nonblocking: {e}"))?;
    let actual_port = listener.local_addr().map(|a| a.port()).unwrap_or(port);

    // Generate a fresh per-run loopback auth token in memory and write it to
    // `<settings_dir>/mcp-auth-token` for local MCP clients (never logged).
    let auth_tok = generate_local_auth_token();
    redact::register_secret(&auth_tok);
    write_auth_token_file(&auth_tok);
    if let Ok(mut g) = auth_token_slot().lock() {
        *g = Some(auth_tok);
    }

    SERVER_STOP.store(false, Ordering::Release);
    SERVER_BOUND_PORT.store(actual_port, Ordering::Release);
    SERVER_RUNNING.store(true, Ordering::Release);
    set_audit_file_active(!cfg!(test));

    if let Ok(mut s) = mcp_state().lock() {
        s.config.enabled = true;
        s.last_error = None;
        s.push_audit(
            "server_started",
            json!({"host": "127.0.0.1", "port": actual_port, "path": "/mcp"}),
        );
        let _ = save_mcp_config(&s.config);
    }

    thread::Builder::new()
        .name("pv-mcp-server".to_string())
        .spawn(move || serve_loop(listener))
        .map_err(|e| {
            SERVER_RUNNING.store(false, Ordering::Release);
            pv_log!(
                LogCategory::Mcp,
                LogLevel::Error,
                "pv-loader/mcp",
                "start_server thread spawn failed: {e}"
            );
            format!("spawn mcp thread: {e}")
        })?;

    pv_log!(
        LogCategory::Mcp,
        LogLevel::Info,
        "pv-loader/mcp",
        "server started on 127.0.0.1:{actual_port} path=/mcp version={SERVER_VERSION}"
    );
    Ok(actual_port)
}

pub fn stop_server() {
    pv_log!(
        LogCategory::Mcp,
        LogLevel::Info,
        "pv-loader/mcp",
        "server stopping port={}",
        bound_port()
    );
    SERVER_STOP.store(true, Ordering::Release);
    SERVER_RUNNING.store(false, Ordering::Release);
    SERVER_BOUND_PORT.store(0, Ordering::Release);
    if let Ok(mut g) = auth_token_slot().lock() {
        *g = None;
    }
    remove_auth_token_file();
    if let Ok(mut s) = mcp_state().lock() {
        s.config.enabled = false;
        s.push_audit("server_stopped", json!({"actor": "operator"}));
        let _ = save_mcp_config(&s.config);
    }
}

fn serve_loop(listener: TcpListener) {
    while !SERVER_STOP.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((mut stream, _addr)) => {
                // On Windows, accepted sockets inherit the listener's non-blocking mode.
                // Switch back to blocking so read/write timeouts behave reliably and
                // partial HTTP requests never trigger premature RST (10053/10054).
                let _ = stream.set_nonblocking(false);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
                handle_http_conn(&mut stream);
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                if let Ok(mut s) = mcp_state().lock() {
                    s.last_error = Some(format!("accept error: {e}"));
                }
                pv_log!(
                    LogCategory::Mcp,
                    LogLevel::Warn,
                    "pv-loader/mcp",
                    "serve_loop accept error: {e}"
                );
                thread::sleep(Duration::from_millis(100));
            }
        }
    }
    SERVER_RUNNING.store(false, Ordering::Release);
    SERVER_BOUND_PORT.store(0, Ordering::Release);
}

pub(super) fn handle_http_conn(stream: &mut TcpStream) {
    let mut buf = Vec::with_capacity(2048);
    let mut tmp = [0u8; 2048];
    let header_end;
    loop {
        match stream.read(&mut tmp) {
            Ok(0) => return,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    header_end = pos + 4;
                    break;
                }
                if buf.len() > MAX_HTTP_BODY_BYTES {
                    write_http_json(stream, 413, &json!({ "error": "payload_too_large" }));
                    return;
                }
            }
            Err(_) => return,
        }
    }
    let header_text = String::from_utf8_lossy(&buf[..header_end]).into_owned();
    let mut lines = header_text.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");

    let content_len = lines
        .filter_map(|l| {
            let (k, v) = l.split_once(':')?;
            if k.eq_ignore_ascii_case("content-length") {
                v.trim().parse::<usize>().ok()
            } else {
                None
            }
        })
        .next()
        .unwrap_or(0);

    if content_len > MAX_HTTP_BODY_BYTES {
        write_http_json(stream, 413, &json!({ "error": "payload_too_large" }));
        return;
    }
    while buf.len() < header_end + content_len {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
            Err(_) => break,
        }
    }
    let body = &buf[header_end..(header_end + content_len).min(buf.len())];
    pv_log!(
        LogCategory::Mcp,
        LogLevel::Debug,
        "pv-loader/mcp",
        "http request method={method} path={path} content_len={content_len} authorized_probe=false"
    );

    if method == "GET" && path == "/health" {
        let running = is_server_running();
        let port = bound_port();
        pv_log!(
            LogCategory::Mcp,
            LogLevel::Debug,
            "pv-loader/mcp",
            "http GET /health running={running} port={port}"
        );
        write_http_json(
            stream,
            200,
            &json!({ "status": "ok", "running": running, "port": port }),
        );
        return;
    }
    if method != "POST" || path != "/mcp" {
        pv_log!(
            LogCategory::Mcp,
            LogLevel::Debug,
            "pv-loader/mcp",
            "http 404 method={method} path={path}"
        );
        write_http_json(
            stream,
            404,
            &json!({ "error": "not_found", "message": "Use POST /mcp (JSON-RPC 2.0). No HTML dashboard is served." }),
        );
        return;
    }
    if !is_request_authorized(&header_text) {
        pv_log!(
            LogCategory::Mcp,
            LogLevel::Warn,
            "pv-loader/mcp",
            "http 401 unauthorized POST /mcp"
        );
        write_http_json(
            stream,
            401,
            &json!({ "error": "unauthorized", "message": "Missing or invalid loopback MCP auth token (Authorization: Bearer <token> or X-PV-MCP-Token)." }),
        );
        return;
    }
    let Ok(req) = serde_json::from_slice::<Value>(body) else {
        pv_log!(
            LogCategory::Mcp,
            LogLevel::Warn,
            "pv-loader/mcp",
            "http 400 invalid JSON body len={}",
            body.len()
        );
        write_http_json(
            stream,
            400,
            &json!({ "jsonrpc": "2.0", "id": Value::Null, "error": { "code": -32700, "message": "Parse error" } }),
        );
        return;
    };
    let resp = if let Ok(mut state) = mcp_state().lock() {
        handle_jsonrpc(&mut state, &req, now_secs())
    } else {
        json!({ "jsonrpc": "2.0", "id": req.get("id").cloned().unwrap_or(Value::Null), "error": { "code": -32603, "message": "Internal lock error" } })
    };
    write_http_json(stream, 200, &resp);
}

fn write_http_json(stream: &mut TcpStream, status: u16, payload: &Value) {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        413 => "Payload Too Large",
        _ => "Error",
    };
    let body = serde_json::to_vec(payload).unwrap_or_else(|_| b"{}".to_vec());
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&body);
    let _ = stream.flush();
}

/// Handles a single JSON-RPC 2.0 MCP message. Exposed for unit tests.
pub fn handle_jsonrpc(state: &mut McpState, req: &Value, now: u64) -> Value {
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
    pv_log!(
        LogCategory::Mcp,
        LogLevel::Debug,
        "pv-loader/mcp",
        "jsonrpc method={method} id={id}"
    );

    match method {
        "initialize" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": "2024-11-05",
                "serverInfo": {
                    "name": "phoenix-vencord-mcp",
                    "version": SERVER_VERSION
                },
                "capabilities": {
                    "tools": {}
                }
            }
        }),
        "notifications/initialized" | "ping" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {}
        }),
        "tools/list" => {
            let cat = catalog::catalog();
            let mut tools: Vec<&catalog::ToolDef> = cat
                .tools
                .iter()
                .filter(|t| state.config.is_tool_enabled(&t.name))
                .collect();
            tools.sort_by(|a, b| a.name.cmp(&b.name));
            let mut list: Vec<Value> = tools
                .iter()
                .map(|t| {
                    json!({
                        "name": t.name,
                        "description": t.description,
                        "inputSchema": t.input_schema(),
                        "annotations": t.annotations(),
                    })
                })
                .collect();
            list.extend(debug_tools::tool_definitions());
            list.extend(ui_tools::tool_definitions());
            list.sort_by(|a, b| {
                let an = a["name"].as_str().unwrap_or("");
                let bn = b["name"].as_str().unwrap_or("");
                an.cmp(bn)
            });
            state.push_audit(
                "tools_listed",
                json!({
                    "count": list.len(),
                    "total": cat.tools.len(),
                    "mode": state.config.mode.as_str(),
                }),
            );
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "tools": list }
            })
        }
        "tools/call" => {
            let tool_name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            pv_log!(
                LogCategory::Mcp,
                LogLevel::Info,
                "pv-loader/mcp",
                "jsonrpc tools/call tool={tool_name} arg_keys={}",
                args.as_object().map(|m| m.len()).unwrap_or(0)
            );
            let tool_res = if let Some(dbg_res) = debug_tools::try_dispatch(state, tool_name, &args) {
                dbg_res
            } else if let Some(ui_res) = ui_tools::try_dispatch(state, tool_name, &args) {
                ui_res
            } else {
                exec::dispatch_tool(state, tool_name, args, now)
            };
            let is_error = tool_res.get("error").is_some()
                || tool_res
                    .get("status")
                    .and_then(Value::as_str)
                    .is_some_and(|s| s == "error" || s == "approval_required" || s == "pending_approval");
            pv_log!(
                LogCategory::Mcp,
                LogLevel::Info,
                "pv-loader/mcp",
                "jsonrpc tools/call tool={tool_name} status={} error={is_error}",
                tool_res
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or(if is_error { "error" } else { "ok" })
            );
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "content": [{
                        "type": "text",
                        "text": serde_json::to_string(&tool_res).unwrap_or_else(|_| "{}".to_string())
                    }]
                }
            })
        }
        _ => {
            pv_log!(
                LogCategory::Mcp,
                LogLevel::Warn,
                "pv-loader/mcp",
                "jsonrpc method not found: {method}"
            );
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {
                    "code": -32601,
                    "message": format!("Method not found: {method}")
                }
            })
        }
    }
}

