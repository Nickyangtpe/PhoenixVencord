//! Embedded MCP server, approval gate, and settings model for PhoenixVencord.
//!
//! Design reference: `https://github.com/Nickyangtpe/discord-user-mcp` (MIT).
//! Reimplemented in Rust inside `pv-loader` with **no HTML dashboard**:
//! configuration, pending approvals, and redacted audit logs are rendered
//! directly in the native GPUI `MCP` settings page (`embedded/pages.rs`).
//!
//! Two modes are defined:
//! 1. `UiInteraction` (recommended): interact through native client UI.
//! 2. `ApiRequest` (risky): HTTP user-API requests behind a hard server-side
//!    approval gate, read-only switch, scope allow-list, and loopback-only
//!    JSON-RPC 2.0 MCP endpoint (`POST /mcp`).
//!
//! Safety invariants:
//! - Loopback-only (`127.0.0.1:<port>`); no CORS headers.
//! - No MCP tool can approve a pending request (`cancel_approval` only).
//! - Approval transitions are single-shot (`pending -> approved | denied | cancelled`).
//! - Expired approvals fail closed at decision time.
//! - Tokens / `Authorization` / `Cookie` values are redacted from audit entries.

use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MAX_AUDIT_ENTRIES: usize = 64;
const MAX_HTTP_BODY_BYTES: usize = 128 * 1024;
const MAX_PENDING_DISPLAY: usize = 50;
pub const DEFAULT_MCP_PORT: u16 = 38421;
pub const DEFAULT_APPROVAL_TTL_SECS: u64 = 300;
pub const MIN_APPROVAL_TTL_SECS: u64 = 30;
pub const MAX_APPROVAL_TTL_SECS: u64 = 3600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpMode {
    UiInteraction,
    ApiRequest,
}

impl Default for McpMode {
    fn default() -> Self {
        Self::UiInteraction
    }
}

impl McpMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UiInteraction => "ui_interaction",
            Self::ApiRequest => "api_request",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "api_request" => Self::ApiRequest,
            _ => Self::UiInteraction,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::UiInteraction => "UI Interaction (Recommended)",
            Self::ApiRequest => "API Requests (Risky)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::UiInteraction => "UI Interaction",
            Self::ApiRequest => "API Requests",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiskLevel {
    Read,
    Write,
    Admin,
    Destructive,
    Sensitive,
}

impl RiskLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Admin => "admin",
            Self::Destructive => "destructive",
            Self::Sensitive => "sensitive",
        }
    }

    pub fn is_mutating(self) -> bool {
        !matches!(self, Self::Read)
    }

    pub fn is_high_risk(self) -> bool {
        matches!(self, Self::Admin | Self::Destructive | Self::Sensitive)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Denied,
    Cancelled,
    Expired,
}

impl ApprovalStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Denied => "denied",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
        }
    }
}

#[derive(Clone, Debug)]
pub struct McpConfig {
    pub enabled: bool,
    pub mode: McpMode,
    pub bind_port: u16,
    pub read_only: bool,
    pub require_approval: bool,
    pub approval_ttl_secs: u64,
    pub audit_enabled: bool,
    /// Optional allow-list for user IDs (empty = unrestricted).
    pub allowed_users: Vec<String>,
    /// Optional allow-list for channel IDs (empty = unrestricted).
    pub allowed_channels: Vec<String>,
    /// Optional allow-list for guild IDs (empty = unrestricted).
    pub allowed_guilds: Vec<String>,
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: McpMode::UiInteraction,
            bind_port: DEFAULT_MCP_PORT,
            read_only: true,
            require_approval: true,
            approval_ttl_secs: DEFAULT_APPROVAL_TTL_SECS,
            audit_enabled: true,
            allowed_users: Vec::new(),
            allowed_channels: Vec::new(),
            allowed_guilds: Vec::new(),
        }
    }
}

impl McpConfig {
    pub fn clamped_ttl(&self) -> u64 {
        self.approval_ttl_secs
            .clamp(MIN_APPROVAL_TTL_SECS, MAX_APPROVAL_TTL_SECS)
    }

    pub fn scope_allows(&self, user_id: Option<&str>, channel_id: Option<&str>, guild_id: Option<&str>) -> bool {
        if let Some(uid) = user_id {
            if !uid.is_empty() && !self.allowed_users.is_empty() && !self.allowed_users.iter().any(|x| x == uid) {
                return false;
            }
        }
        if let Some(ch) = channel_id {
            if !ch.is_empty() && !self.allowed_channels.is_empty() && !self.allowed_channels.iter().any(|x| x == ch) {
                return false;
            }
        }
        if let Some(gid) = guild_id {
            if !gid.is_empty() && !self.allowed_guilds.is_empty() && !self.allowed_guilds.iter().any(|x| x == gid) {
                return false;
            }
        }
        true
    }
}

#[derive(Clone, Debug)]
pub struct PendingApproval {
    pub id: String,
    pub tool: String,
    pub method: String,
    pub path: String,
    pub risk: RiskLevel,
    pub target_summary: String,
    pub arguments: Value,
    pub created_at: u64,
    pub expires_at: u64,
    pub status: ApprovalStatus,
    pub result_note: Option<String>,
}

impl PendingApproval {
    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "tool": self.tool,
            "method": self.method,
            "path": self.path,
            "risk": self.risk.as_str(),
            "target_summary": self.target_summary,
            "arguments": self.arguments,
            "created_at": self.created_at,
            "expires_at": self.expires_at,
            "status": self.status.as_str(),
            "result_note": self.result_note,
        })
    }
}

#[derive(Clone, Debug)]
pub struct AuditEntry {
    pub ts: u64,
    pub action: String,
    pub detail: String,
}

impl AuditEntry {
    pub fn to_json(&self) -> Value {
        json!({
            "ts": self.ts,
            "action": self.action,
            "detail": self.detail,
        })
    }
}

#[derive(Clone, Debug)]
pub struct McpToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub method: &'static str,
    pub path_template: &'static str,
    pub risk: RiskLevel,
}

pub const API_TOOLS: &[McpToolSpec] = &[
    McpToolSpec {
        name: "get_server_status",
        description: "Return embedded PhoenixVencord MCP server status, mode, safety switches, and tool counts.",
        method: "LOCAL",
        path_template: "local://status",
        risk: RiskLevel::Read,
    },
    McpToolSpec {
        name: "list_approvals",
        description: "List pending and recent human approval requests.",
        method: "LOCAL",
        path_template: "local://approvals",
        risk: RiskLevel::Read,
    },
    McpToolSpec {
        name: "check_approval",
        description: "Check the current status of a specific approval ID.",
        method: "LOCAL",
        path_template: "local://approvals/{approval_id}",
        risk: RiskLevel::Read,
    },
    McpToolSpec {
        name: "cancel_approval",
        description: "Cancel a pending approval request. Cannot approve requests.",
        method: "LOCAL",
        path_template: "local://approvals/{approval_id}/cancel",
        risk: RiskLevel::Read,
    },
    McpToolSpec {
        name: "get_audit_log",
        description: "Return recent redacted MCP audit log entries.",
        method: "LOCAL",
        path_template: "local://audit",
        risk: RiskLevel::Read,
    },
    McpToolSpec {
        name: "get_current_user",
        description: "Read current Discord user profile metadata (read-only).",
        method: "GET",
        path_template: "/users/@me",
        risk: RiskLevel::Read,
    },
    McpToolSpec {
        name: "list_channel_messages",
        description: "Read recent messages in an allowed channel (respects channel allow-list).",
        method: "GET",
        path_template: "/channels/{channel_id}/messages",
        risk: RiskLevel::Read,
    },
    McpToolSpec {
        name: "send_message",
        description: "Queue a message send for human approval in the native GPUI MCP tab.",
        method: "POST",
        path_template: "/channels/{channel_id}/messages",
        risk: RiskLevel::Write,
    },
    McpToolSpec {
        name: "edit_message",
        description: "Queue a message edit for human approval in the native GPUI MCP tab.",
        method: "PATCH",
        path_template: "/channels/{channel_id}/messages/{message_id}",
        risk: RiskLevel::Write,
    },
    McpToolSpec {
        name: "delete_message",
        description: "Queue a message deletion (destructive) for human approval in the native GPUI MCP tab.",
        method: "DELETE",
        path_template: "/channels/{channel_id}/messages/{message_id}",
        risk: RiskLevel::Destructive,
    },
];

pub struct McpState {
    pub config: McpConfig,
    pub approvals: HashMap<String, PendingApproval>,
    pub approval_order: VecDeque<String>,
    pub audit: VecDeque<AuditEntry>,
    pub last_error: Option<String>,
}

impl McpState {
    pub fn new(config: McpConfig) -> Self {
        Self {
            config,
            approvals: HashMap::new(),
            approval_order: VecDeque::new(),
            audit: VecDeque::new(),
            last_error: None,
        }
    }

    pub fn push_audit(&mut self, action: &str, detail: &str) {
        if !self.config.audit_enabled {
            return;
        }
        let redacted = redact_secrets(detail);
        if self.audit.len() >= MAX_AUDIT_ENTRIES {
            self.audit.pop_front();
        }
        self.audit.push_back(AuditEntry {
            ts: now_secs(),
            action: action.to_string(),
            detail: redacted,
        });
    }

    pub fn expire_stale(&mut self, now: u64) {
        for req in self.approvals.values_mut() {
            if req.status == ApprovalStatus::Pending && now >= req.expires_at {
                req.status = ApprovalStatus::Expired;
                req.result_note = Some("Expired before human decision.".to_string());
            }
        }
    }

    pub fn create_approval(
        &mut self,
        tool: &str,
        method: &str,
        path: &str,
        risk: RiskLevel,
        target_summary: String,
        arguments: Value,
        now: u64,
    ) -> PendingApproval {
        let seq = APPROVAL_SEQ.fetch_add(1, Ordering::Relaxed) + 1;
        let id = format!("ap_{seq:06}");
        let ttl = self.config.clamped_ttl();
        let req = PendingApproval {
            id: id.clone(),
            tool: tool.to_string(),
            method: method.to_string(),
            path: path.to_string(),
            risk,
            target_summary,
            arguments,
            created_at: now,
            expires_at: now.saturating_add(ttl),
            status: ApprovalStatus::Pending,
            result_note: None,
        };
        if self.approval_order.len() >= MAX_PENDING_DISPLAY {
            if let Some(old_id) = self.approval_order.pop_front() {
                self.approvals.remove(&old_id);
            }
        }
        self.approval_order.push_back(id.clone());
        self.approvals.insert(id.clone(), req.clone());
        self.push_audit(
            "approval_created",
            &format!("{id} tool={tool} risk={} target={}", risk.as_str(), req.target_summary),
        );
        req
    }

    pub fn decide_approval(&mut self, id: &str, approve: bool, now: u64) -> Result<PendingApproval, String> {
        self.expire_stale(now);
        let Some(req) = self.approvals.get_mut(id) else {
            return Err("approval_not_found".to_string());
        };
        if req.status != ApprovalStatus::Pending {
            return Err(format!("approval_already_decided:{}", req.status.as_str()));
        }
        if approve {
            req.status = ApprovalStatus::Approved;
            req.result_note = Some(
                "Approved by operator (outbound Discord HTTP executor pending live wiring)."
                    .to_string(),
            );
        } else {
            req.status = ApprovalStatus::Denied;
            req.result_note = Some("Denied by operator.".to_string());
        }
        let cloned = req.clone();
        self.push_audit(
            if approve { "approval_approved" } else { "approval_denied" },
            &format!("{} tool={}", cloned.id, cloned.tool),
        );
        Ok(cloned)
    }

    pub fn cancel_approval(&mut self, id: &str, now: u64) -> Result<PendingApproval, String> {
        self.expire_stale(now);
        let Some(req) = self.approvals.get_mut(id) else {
            return Err("approval_not_found".to_string());
        };
        if req.status != ApprovalStatus::Pending {
            return Err(format!("approval_already_decided:{}", req.status.as_str()));
        }
        req.status = ApprovalStatus::Cancelled;
        req.result_note = Some("Cancelled via MCP client.".to_string());
        let cloned = req.clone();
        self.push_audit("approval_cancelled", &format!("{} tool={}", cloned.id, cloned.tool));
        Ok(cloned)
    }

    pub fn pending_count(&self) -> usize {
        self.approvals
            .values()
            .filter(|r| r.status == ApprovalStatus::Pending)
            .count()
    }
}

static MCP_STATE: OnceLock<Mutex<McpState>> = OnceLock::new();
static APPROVAL_SEQ: AtomicU64 = AtomicU64::new(0);
static SERVER_RUNNING: AtomicBool = AtomicBool::new(false);
static SERVER_STOP: AtomicBool = AtomicBool::new(false);
static SERVER_BOUND_PORT: AtomicU16 = AtomicU16::new(0);

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn mcp_config_path() -> PathBuf {
    crate::settings_dir().join("mcp-settings.json")
}

pub fn load_mcp_config() -> McpConfig {
    let path = mcp_config_path();
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return McpConfig::default();
    };
    let Ok(v) = serde_json::from_str::<Value>(&raw) else {
        return McpConfig::default();
    };
    let mut cfg = McpConfig::default();
    if let Some(b) = v.get("enabled").and_then(Value::as_bool) {
        cfg.enabled = b;
    }
    if let Some(s) = v.get("mode").and_then(Value::as_str) {
        cfg.mode = McpMode::from_str(s);
    }
    if let Some(p) = v.get("bind_port").and_then(Value::as_u64) {
        cfg.bind_port = p as u16;
    }
    if let Some(b) = v.get("read_only").and_then(Value::as_bool) {
        cfg.read_only = b;
    }
    if let Some(b) = v.get("require_approval").and_then(Value::as_bool) {
        cfg.require_approval = b;
    }
    if let Some(t) = v.get("approval_ttl_secs").and_then(Value::as_u64) {
        cfg.approval_ttl_secs = t;
    }
    if let Some(b) = v.get("audit_enabled").and_then(Value::as_bool) {
        cfg.audit_enabled = b;
    }
    let read_str_list = |key: &str| -> Vec<String> {
        v.get(key)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };
    cfg.allowed_users = read_str_list("allowed_users");
    cfg.allowed_channels = read_str_list("allowed_channels");
    cfg.allowed_guilds = read_str_list("allowed_guilds");
    cfg
}

pub fn save_mcp_config(cfg: &McpConfig) -> Result<(), String> {
    let path = mcp_config_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let v = json!({
        "enabled": cfg.enabled,
        "mode": cfg.mode.as_str(),
        "bind_port": cfg.bind_port,
        "read_only": cfg.read_only,
        "require_approval": cfg.require_approval,
        "approval_ttl_secs": cfg.approval_ttl_secs,
        "audit_enabled": cfg.audit_enabled,
        "allowed_users": cfg.allowed_users,
        "allowed_channels": cfg.allowed_channels,
        "allowed_guilds": cfg.allowed_guilds,
    });
    let json = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())
}

pub fn mcp_state() -> &'static Mutex<McpState> {
    MCP_STATE.get_or_init(|| Mutex::new(McpState::new(load_mcp_config())))
}

pub fn is_server_running() -> bool {
    SERVER_RUNNING.load(Ordering::Acquire)
}

pub fn bound_port() -> u16 {
    SERVER_BOUND_PORT.load(Ordering::Acquire)
}

/// Redacts common bearer/token/cookie patterns before recording audit strings.
pub fn redact_secrets(input: &str) -> String {
    let mut out = input.to_string();
    for needle in ["Authorization", "authorization", "token", "TOKEN", "Cookie", "cookie"] {
        if let Some(pos) = out.find(needle) {
            let tail = &out[pos + needle.len()..];
            if tail.starts_with(':') || tail.starts_with('=') {
                out.truncate(pos + needle.len());
                out.push_str(":<redacted>");
                break;
            }
        }
    }
    out
}

pub fn start_server() -> Result<u16, String> {
    if SERVER_RUNNING.load(Ordering::Acquire) {
        return Ok(bound_port());
    }
    let port = mcp_state()
        .lock()
        .map(|s| s.config.bind_port)
        .unwrap_or(DEFAULT_MCP_PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("bind 127.0.0.1:{port}: {e}"))?;
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("set_nonblocking: {e}"))?;
    let actual_port = listener.local_addr().map(|a| a.port()).unwrap_or(port);

    SERVER_STOP.store(false, Ordering::Release);
    SERVER_BOUND_PORT.store(actual_port, Ordering::Release);
    SERVER_RUNNING.store(true, Ordering::Release);

    if let Ok(mut s) = mcp_state().lock() {
        s.config.enabled = true;
        s.last_error = None;
        s.push_audit("server_started", &format!("listening on 127.0.0.1:{actual_port}/mcp"));
        let _ = save_mcp_config(&s.config);
    }

    thread::Builder::new()
        .name("pv-mcp-server".to_string())
        .spawn(move || serve_loop(listener))
        .map_err(|e| {
            SERVER_RUNNING.store(false, Ordering::Release);
            format!("spawn mcp thread: {e}")
        })?;

    Ok(actual_port)
}

pub fn stop_server() {
    SERVER_STOP.store(true, Ordering::Release);
    SERVER_RUNNING.store(false, Ordering::Release);
    SERVER_BOUND_PORT.store(0, Ordering::Release);
    if let Ok(mut s) = mcp_state().lock() {
        s.config.enabled = false;
        s.push_audit("server_stopped", "operator stopped MCP listener");
        let _ = save_mcp_config(&s.config);
    }
}

fn serve_loop(listener: TcpListener) {
    while !SERVER_STOP.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((mut stream, _addr)) => {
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
                thread::sleep(Duration::from_millis(100));
            }
        }
    }
    SERVER_RUNNING.store(false, Ordering::Release);
    SERVER_BOUND_PORT.store(0, Ordering::Release);
}

fn handle_http_conn(stream: &mut TcpStream) {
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

    if method == "GET" && path == "/health" {
        let running = is_server_running();
        let port = bound_port();
        write_http_json(stream, 200, &json!({ "status": "ok", "running": running, "port": port }));
        return;
    }
    if method != "POST" || path != "/mcp" {
        write_http_json(
            stream,
            404,
            &json!({ "error": "not_found", "message": "Use POST /mcp (JSON-RPC 2.0). No HTML dashboard is served." }),
        );
        return;
    }
    let Ok(req) = serde_json::from_slice::<Value>(body) else {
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

    match method {
        "initialize" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": "2024-11-05",
                "serverInfo": {
                    "name": "phoenix-vencord-mcp",
                    "version": "0.1.0"
                },
                "capabilities": {
                    "tools": {}
                }
            }
        }),
        "tools/list" => {
            let tools: Vec<Value> = API_TOOLS
                .iter()
                .map(|t| {
                    json!({
                        "name": t.name,
                        "description": t.description,
                        "inputSchema": {
                            "type": "object",
                            "properties": {},
                            "additionalProperties": true
                        },
                        "annotations": {
                            "risk": t.risk.as_str(),
                            "method": t.method,
                            "path": t.path_template
                        }
                    })
                })
                .collect();
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "tools": tools }
            })
        }
        "tools/call" => {
            let tool_name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            let tool_res = dispatch_tool(state, tool_name, args, now);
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
        _ => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {
                "code": -32601,
                "message": format!("Method not found: {method}")
            }
        }),
    }
}

pub fn dispatch_tool(state: &mut McpState, name: &str, args: Value, now: u64) -> Value {
    state.expire_stale(now);
    let Some(spec) = API_TOOLS.iter().find(|t| t.name == name) else {
        return json!({
            "status": "error",
            "tool": name,
            "error": { "code": "validation_error", "message": "Unknown tool" }
        });
    };

    match name {
        "get_server_status" => {
            return json!({
                "status": "ok",
                "data": {
                    "mode": state.config.mode.as_str(),
                    "read_only": state.config.read_only,
                    "require_approval": state.config.require_approval,
                    "approval_ttl_secs": state.config.clamped_ttl(),
                    "audit_enabled": state.config.audit_enabled,
                    "bind_port": state.config.bind_port,
                    "running": is_server_running(),
                    "pending_approvals": state.pending_count(),
                    "tool_count": API_TOOLS.len(),
                    "ui": "embedded_gpui_no_html"
                }
            });
        }
        "list_approvals" => {
            let items: Vec<Value> = state
                .approval_order
                .iter()
                .rev()
                .filter_map(|id| state.approvals.get(id).map(PendingApproval::to_json))
                .collect();
            return json!({ "status": "ok", "data": items });
        }
        "check_approval" => {
            let aid = args.get("approval_id").and_then(Value::as_str).unwrap_or("");
            return match state.approvals.get(aid) {
                Some(req) => json!({ "status": "ok", "data": req.to_json() }),
                None => json!({
                    "status": "error",
                    "tool": name,
                    "error": { "code": "approval_not_found", "message": "Approval ID not found" }
                }),
            };
        }
        "cancel_approval" => {
            let aid = args.get("approval_id").and_then(Value::as_str).unwrap_or("");
            return match state.cancel_approval(aid, now) {
                Ok(req) => json!({ "status": "ok", "data": req.to_json() }),
                Err(code) => json!({
                    "status": "error",
                    "tool": name,
                    "error": { "code": code, "message": "Unable to cancel approval" }
                }),
            };
        }
        "get_audit_log" => {
            let entries: Vec<Value> = state
                .audit
                .iter()
                .rev()
                .take(32)
                .map(AuditEntry::to_json)
                .collect();
            return json!({ "status": "ok", "data": entries });
        }
        _ => {}
    }

    let user_id = args.get("user_id").and_then(Value::as_str);
    let channel_id = args.get("channel_id").and_then(Value::as_str);
    let guild_id = args.get("guild_id").and_then(Value::as_str);
    if !state.config.scope_allows(user_id, channel_id, guild_id) {
        state.push_audit("scope_denied", &format!("tool={name} ch={:?} g={:?}", channel_id, guild_id));
        return json!({
            "status": "error",
            "tool": name,
            "error": {
                "code": "scope_denied",
                "message": "Target is outside the configured MCP allow-list."
            }
        });
    }

    let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
    let resolved_path = resolve_path_template(spec.path_template, &args);
    if dry_run {
        return json!({
            "status": "ok",
            "dry_run": true,
            "request": {
                "method": spec.method,
                "path": resolved_path,
                "risk": spec.risk.as_str(),
                "mode": state.config.mode.as_str()
            }
        });
    }

    if spec.risk.is_mutating() {
        if state.config.read_only {
            state.push_audit("read_only_blocked", &format!("tool={name}"));
            return json!({
                "status": "error",
                "tool": name,
                "error": {
                    "code": "read_only_mode",
                    "message": "MCP read-only mode is enabled; mutating tools are blocked."
                }
            });
        }
        if state.config.require_approval {
            let target_summary = format!(
                "ch={} g={} u={}",
                channel_id.unwrap_or("-"),
                guild_id.unwrap_or("-"),
                user_id.unwrap_or("-")
            );
            let req = state.create_approval(
                name,
                spec.method,
                &resolved_path,
                spec.risk,
                target_summary,
                args,
                now,
            );
            return json!({
                "status": "approval_required",
                "approval_id": req.id,
                "risk": req.risk.as_str(),
                "expires_at": req.expires_at,
                "ui_hint": "Open Discord Settings -> Vencord Settings -> MCP to approve or deny."
            });
        }
    }

    if state.config.mode == McpMode::UiInteraction {
        return json!({
            "status": "error",
            "tool": name,
            "error": {
                "code": "ui_backend_not_implemented",
                "message": "UI Interaction mode is planned next. Switch to API Requests mode to test the approval gate and API contract."
            }
        });
    }

    state.push_audit("api_read_pending_executor", &format!("tool={name} path={resolved_path}"));
    json!({
        "status": "error",
        "tool": name,
        "error": {
            "code": "executor_not_wired",
            "message": format!("API request {0} {resolved_path} validated, but outbound Discord HTTP executor is not yet wired.", spec.method)
        }
    })
}

fn resolve_path_template(template: &str, args: &Value) -> String {
    let mut out = template.to_string();
    for key in ["channel_id", "message_id", "guild_id", "user_id", "approval_id"] {
        let val = args.get(key).and_then(Value::as_str).unwrap_or("unknown");
        out = out.replace(&format!("{{{key}}}"), val);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approval_gate_enforces_read_only_expiry_and_single_shot() {
        let mut cfg = McpConfig::default();
        cfg.mode = McpMode::ApiRequest;
        cfg.read_only = true;
        let mut state = McpState::new(cfg);

        // Read-only blocks mutations.
        let blocked = dispatch_tool(&mut state, "send_message", json!({"channel_id": "123", "content": "hi"}), 100);
        assert_eq!(blocked["error"]["code"], "read_only_mode");

        // Disable read-only -> creates pending approval.
        state.config.read_only = false;
        let queued = dispatch_tool(&mut state, "send_message", json!({"channel_id": "123", "content": "hi"}), 100);
        assert_eq!(queued["status"], "approval_required");
        let aid = queued["approval_id"].as_str().unwrap().to_string();

        // Approve once succeeds; second decision fails.
        let ok = state.decide_approval(&aid, true, 120).unwrap();
        assert_eq!(ok.status, ApprovalStatus::Approved);
        assert!(state.decide_approval(&aid, false, 121).is_err());

        // Expiry check.
        let queued2 = dispatch_tool(&mut state, "delete_message", json!({"channel_id": "123", "message_id": "456"}), 200);
        let aid2 = queued2["approval_id"].as_str().unwrap().to_string();
        let err = state.decide_approval(&aid2, true, 200 + DEFAULT_APPROVAL_TTL_SECS + 1).unwrap_err();
        assert_eq!(err, "approval_already_decided:expired");
    }

    #[test]
    fn scope_allowlist_and_dry_run_work() {
        let mut cfg = McpConfig::default();
        cfg.mode = McpMode::ApiRequest;
        cfg.read_only = false;
        cfg.allowed_channels = vec!["1266389313575452723".to_string()];
        cfg.allowed_guilds = vec!["1002598198377971722".to_string()];
        let mut state = McpState::new(cfg);

        let denied = dispatch_tool(&mut state, "send_message", json!({"channel_id": "999", "content": "no"}), 10);
        assert_eq!(denied["error"]["code"], "scope_denied");

        let dry = dispatch_tool(&mut state, "send_message", json!({"channel_id": "1266389313575452723", "dry_run": true}), 10);
        assert_eq!(dry["status"], "ok");
        assert_eq!(dry["dry_run"], true);
        assert_eq!(dry["request"]["path"], "/channels/1266389313575452723/messages");
        assert_eq!(state.pending_count(), 0);
    }

    #[test]
    fn jsonrpc_loopback_initialize_and_tools_list() {
        let mut state = McpState::new(McpConfig::default());
        let init = handle_jsonrpc(&mut state, &json!({"jsonrpc":"2.0","id":1,"method":"initialize"}), 1);
        assert_eq!(init["result"]["serverInfo"]["name"], "phoenix-vencord-mcp");

        let list = handle_jsonrpc(&mut state, &json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}), 1);
        let tools = list["result"]["tools"].as_array().unwrap();
        assert!(tools.len() >= 10);

        let status = handle_jsonrpc(
            &mut state,
            &json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_server_status","arguments":{}}}),
            1,
        );
        let text = status["result"]["content"][0]["text"].as_str().unwrap();
        let parsed: Value = serde_json::from_str(text).unwrap();
        assert_eq!(parsed["data"]["ui"], "embedded_gpui_no_html");
    }

    #[test]
    fn redacts_tokens_in_audit_log() {
        assert_eq!(redact_secrets("Authorization: secret123"), "Authorization:<redacted>");
        assert_eq!(redact_secrets("Cookie=abc"), "Cookie:<redacted>");
        assert_eq!(redact_secrets("tool=send_message"), "tool=send_message");
    }

    #[test]
    fn tcp_loopback_mcp_endpoint_responds() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                handle_http_conn(&mut stream);
            }
        });

        let mut client = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let body = r#"{"jsonrpc":"2.0","id":9,"method":"initialize"}"#;
        let req = format!(
            "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        client.write_all(req.as_bytes()).unwrap();
        let mut resp = String::new();
        client.read_to_string(&mut resp).unwrap();
        handle.join().unwrap();

        assert!(resp.starts_with("HTTP/1.1 200 OK"));
        assert!(resp.contains("phoenix-vencord-mcp"));
        assert!(!resp.contains("Access-Control-Allow-Origin"));
    }
}
