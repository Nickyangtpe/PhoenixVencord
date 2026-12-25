//! Embedded MCP server, approval gate, and settings model for PhoenixVencord.
//!
//! Design reference: `https://github.com/Nickyangtpe/discord-user-mcp` (MIT).
//! Reimplemented in Rust inside `pv-loader` with **no HTML dashboard**:
//! configuration, pending approvals, and redacted audit logs are rendered
//! directly in the native GPUI `MCP` settings page (`embedded/pages.rs`).
//!
//! Two modes are defined:
//! 1. `UiInteraction` (beta): interact through native client UI.
//! 2. `ApiRequest` (default): HTTP user-API requests behind a hard server-side
//!    approval gate, read-only switch, scope allow-list, and loopback-only
//!    JSON-RPC 2.0 MCP endpoint (`POST /mcp`).
//!
//! Safety invariants:
//! - Loopback-only (`127.0.0.1:<port>`); no CORS headers.
//! - No MCP tool can approve a pending request (`cancel_approval` only).
//! - Approval transitions are single-shot
//!   (`pending -> approved -> executing -> completed | failed`).
//! - High-risk approvals (admin/destructive/sensitive) require the human to
//!   type `APPROVE` in the embedded GPUI panel.
//! - Expired approvals fail closed at decision time and at execution time.
//! - Stored arguments are checked against their `sha256:` digest before
//!   execution (tamper detection).
//! - Tokens / `Authorization` / `Cookie` values are redacted from audit
//!   entries, results and error payloads.

pub mod approval;
mod audit;
mod catalog;
pub mod debug_tools;
pub mod ui_tools;
mod exec;
pub(crate) mod http;
mod redact;
mod sha256;
#[cfg(test)]
mod test_support;
mod token;
pub mod ui_backend;

pub use http::{DEFAULT_RESPONSE_BYTES, HARD_RESPONSE_BYTES};
pub use token::{looks_like_discord_token, remember_auth_token};

use pv_core::{pv_log, LogCategory, LogLevel};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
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
pub const APPROVAL_PHRASE: &str = "APPROVE";
pub const SERVER_VERSION: &str = "0.1.0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum McpMode {
    UiInteraction,
    ApiRequest,
}

impl Default for McpMode {
    fn default() -> Self {
        Self::ApiRequest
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
            "ui_interaction" => Self::UiInteraction,
            _ => Self::ApiRequest,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::UiInteraction => crate::embedded::i18n::tr_mcp_mode_ui_label(),
            Self::ApiRequest => crate::embedded::i18n::tr_mcp_mode_api_label(),
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::UiInteraction => crate::embedded::i18n::tr_mcp_mode_ui_short(),
            Self::ApiRequest => crate::embedded::i18n::tr_mcp_mode_api_short(),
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

    pub fn label(self) -> &'static str {
        crate::embedded::i18n::tr_mcp_risk_label(self.as_str())
    }

    /// Unknown risk names are coerced to `sensitive` (fail closed).
    pub fn from_str(s: &str) -> Self {
        match s {
            "read" => Self::Read,
            "write" => Self::Write,
            "admin" => Self::Admin,
            "destructive" => Self::Destructive,
            _ => Self::Sensitive,
        }
    }

    pub fn is_mutating(self) -> bool {
        !matches!(self, Self::Read)
    }

    pub fn is_high_risk(self) -> bool {
        matches!(self, Self::Admin | Self::Destructive | Self::Sensitive)
    }

    pub fn requires_approval(self) -> bool {
        self != Self::Read
    }

    pub fn requires_typed_confirmation(self) -> bool {
        self.is_high_risk()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Executing,
    Completed,
    Failed,
    Denied,
    Cancelled,
    Expired,
}

impl ApprovalStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Executing => "executing",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Denied => "denied",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "approved" => Self::Approved,
            "executing" => Self::Executing,
            "completed" => Self::Completed,
            "failed" => Self::Failed,
            "denied" => Self::Denied,
            "cancelled" => Self::Cancelled,
            "expired" => Self::Expired,
            _ => Self::Pending,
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
    /// Tools explicitly disabled by the user in the GPUI Tool Catalog.
    pub disabled_tools: HashSet<String>,
    /// Skip the embedded risk warning modal when enabling the MCP server.
    pub skip_enable_warning: bool,
}

/// Returns the default set of disabled tools (sensitive and destructive tools
/// are disabled by default so the user must opt in from the GPUI Tools UI).
pub fn default_disabled_tools() -> HashSet<String> {
    catalog::catalog()
        .tools
        .iter()
        .filter(|t| matches!(t.risk.as_str(), "sensitive" | "destructive"))
        .map(|t| t.name.clone())
        .collect()
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: McpMode::ApiRequest,
            bind_port: DEFAULT_MCP_PORT,
            read_only: true,
            require_approval: true,
            approval_ttl_secs: DEFAULT_APPROVAL_TTL_SECS,
            audit_enabled: true,
            allowed_users: Vec::new(),
            allowed_channels: Vec::new(),
            allowed_guilds: Vec::new(),
            disabled_tools: default_disabled_tools(),
            skip_enable_warning: false,
        }
    }
}

impl McpConfig {
    pub fn clamped_ttl(&self) -> u64 {
        self.approval_ttl_secs
            .clamp(MIN_APPROVAL_TTL_SECS, MAX_APPROVAL_TTL_SECS)
    }

    pub fn is_tool_enabled(&self, name: &str) -> bool {
        !self.disabled_tools.contains(name)
    }

    /// Checks whether a target `(user_id, channel_id, guild_id)` is allowed by
    /// the configured allow-lists.
    ///
    /// Fail-closed semantics:
    /// - If an allow-list is **empty**, that dimension is unrestricted.
    /// - If an allow-list is **non-empty**, the corresponding ID **must be
    ///   present, non-empty, and match an entry** in the allow-list.
    pub fn scope_allows(
        &self,
        user_id: Option<&str>,
        channel_id: Option<&str>,
        guild_id: Option<&str>,
    ) -> bool {
        if !self.allowed_users.is_empty() {
            match user_id {
                Some(uid) if !uid.is_empty() && self.allowed_users.iter().any(|x| x == uid) => {}
                _ => return false,
            }
        }
        if !self.allowed_channels.is_empty() {
            match channel_id {
                Some(ch) if !ch.is_empty() && self.allowed_channels.iter().any(|x| x == ch) => {}
                _ => return false,
            }
        }
        if !self.allowed_guilds.is_empty() {
            match guild_id {
                Some(gid) if !gid.is_empty() && self.allowed_guilds.iter().any(|x| x == gid) => {}
                _ => return false,
            }
        }
        true
    }
}

#[derive(Clone, Debug)]
pub struct PendingApproval {
    pub id: String,
    pub tool: String,
    pub endpoint: Option<String>,
    pub method: String,
    pub path: String,
    pub risk: RiskLevel,
    pub risk_label: String,
    pub summary: String,
    pub target: String,
    /// Kept for the settings page display; mirrors `target`.
    pub target_summary: String,
    pub arguments: Value,
    pub args_hash: String,
    pub created_at: u64,
    pub expires_at: u64,
    pub status: ApprovalStatus,
    pub requires_typed_confirmation: bool,
    pub decided_at: Option<u64>,
    pub decided_by: Option<String>,
    pub decision_note: Option<String>,
    pub executed_at: Option<u64>,
    pub result: Option<Value>,
    pub error: Option<Value>,
    pub result_note: Option<String>,
}

fn iso_opt(ts: Option<u64>) -> Value {
    match ts {
        Some(t) => Value::String(sha256::iso_utc(t)),
        None => Value::Null,
    }
}

impl PendingApproval {
    pub fn public_json(&self) -> Value {
        self.public_json_at(now_secs())
    }

    pub fn public_json_at(&self, now: u64) -> Value {
        let remaining = self.expires_at.saturating_sub(now);
        json!({
            "approval_id": self.id,
            "tool": self.tool,
            "endpoint": self.endpoint,
            "risk": self.risk.as_str(),
            "risk_label": self.risk.label(),
            "summary": self.summary,
            "target": self.target,
            "status": self.status.as_str(),
            "args": self.arguments,
            "args_hash": self.args_hash,
            "created_at": sha256::iso_utc(self.created_at),
            "expires_at": sha256::iso_utc(self.expires_at),
            "expires_in_seconds": remaining,
            "requires_typed_confirmation": self.requires_typed_confirmation,
            "approval_phrase": if self.requires_typed_confirmation {
                Some(APPROVAL_PHRASE)
            } else {
                None
            },
            "decided_at": iso_opt(self.decided_at),
            "decided_by": self.decided_by,
            "decision_note": self.decision_note,
            "executed_at": iso_opt(self.executed_at),
            "result": self.result,
            "error": self.error,
        })
    }

    /// Backwards-compatible alias used by the settings page.
    pub fn to_json(&self) -> Value {
        self.public_json()
    }
}

#[derive(Clone, Debug)]
pub struct AuditEntry {
    /// UTC ISO-8601 timestamp (`YYYY-MM-DDTHH:MM:SS+00:00`).
    pub ts: String,
    pub event: String,
    pub fields: serde_json::Map<String, Value>,
}

impl AuditEntry {
    /// Flat `{ts, event, ...fields}` object matching the reference audit log.
    pub fn to_json(&self) -> Value {
        let mut m = serde_json::Map::new();
        m.insert("ts".to_string(), Value::String(self.ts.clone()));
        m.insert("event".to_string(), Value::String(self.event.clone()));
        for (k, v) in &self.fields {
            m.insert(k.clone(), v.clone());
        }
        Value::Object(m)
    }

    /// Compact one-line rendering for the embedded GPUI audit card.
    pub fn display_line(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for key in [
            "tool",
            "outcome",
            "duration_ms",
            "approval_id",
            "risk",
            "actor",
            "mode",
            "setting",
            "value",
            "port",
            "code",
            "target",
            "args",
            "error",
        ] {
            if let Some(v) = self.fields.get(key) {
                let text = match v {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                let text: String = text.chars().take(72).collect();
                parts.push(format!("{key}={text}"));
            }
        }
        if parts.is_empty() {
            for (k, v) in &self.fields {
                let text = match v {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                let text: String = text.chars().take(72).collect();
                parts.push(format!("{k}={text}"));
            }
        }
        format!("[{}] {} {}", self.ts, self.event, parts.join(" "))
    }
}

pub struct McpState {
    pub config: McpConfig,
    pub approvals: HashMap<String, PendingApproval>,
    pub approval_order: VecDeque<String>,
    pub audit: VecDeque<AuditEntry>,
    pub last_error: Option<String>,
    pub started_at: u64,
}

impl McpState {
    pub fn new(config: McpConfig) -> Self {
        let mut state = Self {
            config,
            approvals: HashMap::new(),
            approval_order: VecDeque::new(),
            audit: VecDeque::new(),
            last_error: None,
            started_at: now_secs(),
        };
        state.fail_orphaned_executions();
        state
    }

    /// Fail-closed on restart: any approval that was approved or executing
    /// when the process died can never be executed now.
    pub fn fail_orphaned_executions(&mut self) {
        let orphans: Vec<(String, String, String)> = self
            .approvals
            .iter()
            .filter(|(_, r)| {
                matches!(r.status, ApprovalStatus::Approved | ApprovalStatus::Executing)
            })
            .map(|(id, r)| (id.clone(), r.tool.clone(), r.risk.as_str().to_string()))
            .collect();
        for (id, tool, risk) in orphans {
            if let Some(req) = self.approvals.get_mut(&id) {
                req.status = ApprovalStatus::Failed;
                req.error = Some(json!({
                    "code": "server_restarted",
                    "message": "Server restarted before execution"
                }));
                req.result_note = Some("Server restarted before execution.".to_string());
            }
            self.push_audit(
                "execution_failed",
                json!({
                    "approval_id": id,
                    "tool": tool,
                    "risk": risk,
                    "error": {
                        "code": "server_restarted",
                        "message": "Server restarted before execution"
                    }
                }),
            );
        }
    }

    /// Records a redacted audit entry in memory and (when the durable log is
    /// active) appends it to the JSONL file.
    pub fn push_audit(&mut self, event: &str, fields: Value) {
        if !self.config.audit_enabled {
            return;
        }
        let map = match redact::redact_value(&fields) {
            Value::Object(m) => m,
            _ => serde_json::Map::new(),
        };
        if self.audit.len() >= MAX_AUDIT_ENTRIES {
            self.audit.pop_front();
        }
        self.audit.push_back(AuditEntry {
            ts: sha256::iso_utc(now_secs()),
            event: event.to_string(),
            fields: map.clone(),
        });
        if audit_file_active() {
            audit::append_async(event, &map);
        }
    }

    /// Up to `limit` most recent audit entries, chronological (oldest first).
    /// Reads from the in-memory ring buffer so UI redraws never perform disk I/O
    /// while holding the `McpState` lock.
    pub fn audit_tail(&self, limit: usize) -> Vec<Value> {
        let limit = limit.clamp(1, 500);
        if self.audit.is_empty() && audit_file_active() {
            return audit::tail(limit);
        }
        let skip = self.audit.len().saturating_sub(limit);
        self.audit
            .iter()
            .skip(skip)
            .map(AuditEntry::to_json)
            .collect()
    }

    pub fn expire_stale(&mut self, now: u64) {
        let expired: Vec<(String, String)> = self
            .approvals
            .values()
            .filter(|r| r.status == ApprovalStatus::Pending && now >= r.expires_at)
            .map(|r| (r.id.clone(), r.tool.clone()))
            .collect();
        for (id, tool) in expired {
            if let Some(req) = self.approvals.get_mut(&id) {
                req.status = ApprovalStatus::Expired;
                req.result_note = Some("Expired before human decision.".to_string());
                req.decision_note = Some("Expired before human decision.".to_string());
            }
            self.push_audit(
                "approval_expired",
                json!({"approval_id": id, "tool": tool}),
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_approval_full(
        &mut self,
        tool: &str,
        endpoint: Option<String>,
        method: &str,
        path: &str,
        risk: RiskLevel,
        summary: String,
        target: String,
        arguments: Value,
        now: u64,
    ) -> PendingApproval {
        let id = sha256::new_approval_id();
        let ttl = self.config.clamped_ttl();
        let args_hash = sha256::args_digest(&arguments);
        let requires = risk.requires_typed_confirmation();
        let req = PendingApproval {
            id: id.clone(),
            tool: tool.to_string(),
            endpoint,
            method: method.to_string(),
            path: path.to_string(),
            risk,
            risk_label: risk.label().to_string(),
            summary: summary.clone(),
            target: target.clone(),
            target_summary: target,
            arguments,
            args_hash,
            created_at: now,
            expires_at: now.saturating_add(ttl),
            status: ApprovalStatus::Pending,
            requires_typed_confirmation: requires,
            decided_at: None,
            decided_by: None,
            decision_note: None,
            executed_at: None,
            result: None,
            error: None,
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
            "approval_requested",
            json!({
                "approval_id": req.id,
                "tool": req.tool,
                "endpoint": req.endpoint,
                "risk": req.risk.as_str(),
                "summary": req.summary,
                "target": req.target,
                "args_preview": audit::preview_args(&req.arguments),
                "args_hash": req.args_hash,
                "expires_at": sha256::iso_utc(req.expires_at),
            }),
        );
        req
    }

    /// Backwards-compatible helper used by the settings page test button.
    #[allow(clippy::too_many_arguments)]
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
        let summary = target_summary.clone();
        self.create_approval_full(
            tool,
            None,
            method,
            path,
            risk,
            summary,
            target_summary,
            arguments,
            now,
        )
    }

    /// Compatibility wrapper without typed confirmation phrase. High-risk
    /// approvals require `decide_approval_with_phrase(..., Some("APPROVE"))`.
    pub fn decide_approval(
        &mut self,
        id: &str,
        approve: bool,
        now: u64,
    ) -> Result<PendingApproval, String> {
        self.decide_approval_with_phrase(id, approve, None, now)
    }

    pub fn decide_approval_with_phrase(
        &mut self,
        id: &str,
        approve: bool,
        phrase: Option<&str>,
        now: u64,
    ) -> Result<PendingApproval, String> {
        self.expire_stale(now);
        let Some(req) = self.approvals.get(id) else {
            return Err("approval_not_found".to_string());
        };
        if req.status != ApprovalStatus::Pending {
            if approve && req.status == ApprovalStatus::Expired {
                return Err("approval_expired".to_string());
            }
            return Err("approval_already_decided".to_string());
        }
        if approve && req.requires_typed_confirmation {
            let ok = phrase.map(|p| p.trim() == APPROVAL_PHRASE).unwrap_or(false);
            if !ok {
                return Err("approval_confirmation_required".to_string());
            }
        }
        let actor = "embedded-gpui-console";
        let note = if approve {
            "Approved by operator in embedded GPUI panel."
        } else {
            "Denied by operator in embedded GPUI panel."
        };
        let cloned = {
            let req = self.approvals.get_mut(id).unwrap();
            req.status = if approve {
                ApprovalStatus::Approved
            } else {
                ApprovalStatus::Denied
            };
            req.decided_at = Some(now);
            req.decided_by = Some(actor.to_string());
            req.decision_note = Some(note.to_string());
            req.result_note = req.decision_note.clone();
            req.clone()
        };
        if approve {
            self.push_audit(
                "approval_granted",
                json!({
                    "approval_id": cloned.id,
                    "tool": cloned.tool,
                    "risk": cloned.risk.as_str(),
                    "actor": actor,
                    "args_hash": cloned.args_hash,
                    "note": note,
                }),
            );
        } else {
            self.push_audit(
                "approval_denied",
                json!({
                    "approval_id": cloned.id,
                    "tool": cloned.tool,
                    "risk": cloned.risk.as_str(),
                    "actor": actor,
                    "note": note,
                }),
            );
        }
        Ok(cloned)
    }

    pub fn cancel_approval(
        &mut self,
        id: &str,
        now: u64,
        actor: &str,
    ) -> Result<(), String> {
        self.expire_stale(now);
        let Some(req) = self.approvals.get_mut(id) else {
            return Err("approval_not_found".to_string());
        };
        if req.status != ApprovalStatus::Pending {
            if req.status == ApprovalStatus::Expired {
                return Err("approval_expired".to_string());
            }
            return Err("approval_already_decided".to_string());
        }
        req.status = ApprovalStatus::Cancelled;
        req.decided_at = Some(now);
        req.decided_by = Some(actor.to_string());
        req.decision_note = Some("Cancelled by MCP client.".to_string());
        req.result_note = req.decision_note.clone();
        let tool = req.tool.clone();
        self.push_audit(
            "approval_cancelled",
            json!({"approval_id": id, "tool": tool, "actor": actor}),
        );
        Ok(())
    }

    pub fn pending_count(&self) -> usize {
        self.approvals
            .values()
            .filter(|r| r.status == ApprovalStatus::Pending)
            .count()
    }
}

static MCP_STATE: OnceLock<Mutex<McpState>> = OnceLock::new();
static SERVER_RUNNING: AtomicBool = AtomicBool::new(false);
static SERVER_STOP: AtomicBool = AtomicBool::new(false);
static SERVER_BOUND_PORT: AtomicU16 = AtomicU16::new(0);
static LOCAL_AUTH_TOKEN: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn auth_token_slot() -> &'static Mutex<Option<String>> {
    LOCAL_AUTH_TOKEN.get_or_init(|| Mutex::new(None))
}

pub fn auth_token_file_path() -> std::path::PathBuf {
    crate::settings_dir().join("mcp-auth-token")
}

fn write_auth_token_file(token: &str) {
    #[cfg(not(test))]
    {
        let p = auth_token_file_path();
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&p, token);
    }
    let _ = token;
}

fn remove_auth_token_file() {
    #[cfg(not(test))]
    {
        let p = auth_token_file_path();
        let _ = std::fs::remove_file(&p);
    }
}

/// Returns the active loopback Bearer token required for `POST /mcp`
/// (generated in memory on `start_server()`). Never written to logs.
pub fn active_auth_token() -> Option<String> {
    auth_token_slot().lock().ok().and_then(|g| g.clone())
}

/// Sets or clears the loopback auth token (primarily for tests).
pub fn set_auth_token_for_test(token: Option<String>) {
    if let Ok(mut g) = auth_token_slot().lock() {
        *g = token;
    }
}

fn generate_local_auth_token() -> String {
    let mut raw = [0u8; 32];
    sha256::random_fill(&mut raw);
    sha256::base64url(&raw)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn is_request_authorized(headers_text: &str) -> bool {
    let Some(expected) = active_auth_token() else {
        // Fail closed: require an active local auth token for POST /mcp.
        return false;
    };
    if expected.is_empty() {
        return false;
    }
    for line in headers_text.lines().skip(1) {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            let val = v.trim();
            if key.eq_ignore_ascii_case("authorization") {
                if let Some(tok) = val.strip_prefix("Bearer ").or_else(|| val.strip_prefix("bearer ")) {
                    return constant_time_eq(tok.trim().as_bytes(), expected.as_bytes());
                }
            } else if key.eq_ignore_ascii_case("x-pv-mcp-token") {
                return constant_time_eq(val.as_bytes(), expected.as_bytes());
            }
        }
    }
    false
}
static AUDIT_FILE_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn set_audit_file_active(active: bool) {
    AUDIT_FILE_ACTIVE.store(active, Ordering::Release);
}

fn audit_file_active() -> bool {
    AUDIT_FILE_ACTIVE.load(Ordering::Acquire)
}

pub fn now_secs() -> u64 {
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
    let Ok(v) = serde_json::from_str::<Value>(raw.trim_start_matches('\u{feff}')) else {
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
    if v.get("disabled_tools").is_some() {
        cfg.disabled_tools = read_str_list("disabled_tools").into_iter().collect();
    }
    if let Some(b) = v.get("skip_enable_warning").and_then(Value::as_bool) {
        cfg.skip_enable_warning = b;
    }
    cfg
}

pub fn save_mcp_config(cfg: &McpConfig) -> Result<(), String> {
    let path = mcp_config_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut disabled_sorted: Vec<&String> = cfg.disabled_tools.iter().collect();
    disabled_sorted.sort();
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
        "disabled_tools": disabled_sorted,
        "skip_enable_warning": cfg.skip_enable_warning,
    });
    let json = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())
}

pub fn mcp_state() -> &'static Mutex<McpState> {
    MCP_STATE.get_or_init(|| {
        // Unit tests never write to the real per-user audit file unless a test
        // explicitly enables it with a temporary directory override.
        set_audit_file_active(!cfg!(test));
        Mutex::new(McpState::new(load_mcp_config()))
    })
}

pub fn is_server_running() -> bool {
    SERVER_RUNNING.load(Ordering::Acquire)
}

pub fn bound_port() -> u16 {
    SERVER_BOUND_PORT.load(Ordering::Acquire)
}

pub fn tool_count() -> usize {
    catalog::catalog().tools.len()
}

pub fn catalog_categories() -> Vec<(String, Vec<&'static catalog::ToolDef>)> {
    let cat = catalog::catalog();
    cat.categories_with_tool_indices()
        .into_iter()
        .map(|(category, indices)| {
            let defs = indices.into_iter().map(|i| &cat.tools[i]).collect();
            (category, defs)
        })
        .collect()
}

/// Safe token summary for the embedded GPUI panel (fingerprint only, never
/// the raw token).
pub fn token_status() -> Value {
    json!({
        "configured": token::token_configured(),
        "source": token::token_source(),
        "fingerprint": token::token_fingerprint(),
        "bot_tokens_supported": false,
    })
}

/// Compact catalog statistics for the embedded GPUI panel.
pub fn catalog_overview() -> Value {
    let c = catalog::catalog();
    let mut read = 0u64;
    let mut write = 0u64;
    let mut admin = 0u64;
    let mut destructive = 0u64;
    let mut sensitive = 0u64;
    let mut local = 0u64;
    for t in &c.tools {
        if t.local {
            local += 1;
        }
        match t.risk_enum() {
            RiskLevel::Read => read += 1,
            RiskLevel::Write => write += 1,
            RiskLevel::Admin => admin += 1,
            RiskLevel::Destructive => destructive += 1,
            RiskLevel::Sensitive => sensitive += 1,
        }
    }
    json!({
        "total": c.tools.len(),
        "local": local,
        "rest": c.tools.len() as u64 - local,
        "by_risk": {
            "read": read,
            "write": write,
            "admin": admin,
            "destructive": destructive,
            "sensitive": sensitive,
        },
        "registry": c.registry_stats(),
    })
}

/// Approves an approval request from the embedded GPUI panel and spawns the
/// background execution worker. High-risk requests require `phrase == "APPROVE"`.
pub fn ui_approve(id: &str, phrase: Option<&str>) -> Result<PendingApproval, String> {
    exec::approve_global(id, phrase)
}

/// Denies a pending approval request from the embedded GPUI panel.
pub fn ui_deny(id: &str) -> Result<PendingApproval, String> {
    let mut state = mcp_state()
        .lock()
        .map_err(|_| "approval_state_lock".to_string())?;
    state.decide_approval_with_phrase(id, false, None, now_secs())
}

/// Human-readable error text for an approval error code.
pub fn approval_error_message(code: &str) -> String {
    exec::approval_error(code).message
}

/// Clears both the in-memory audit ring and the durable JSONL file.
pub fn clear_audit_log() {
    if let Ok(mut state) = mcp_state().lock() {
        state.audit.clear();
    }
    let _ = audit::clear();
}

/// UTC ISO-8601 timestamp (`YYYY-MM-DDTHH:MM:SS+00:00`) for GPUI display.
pub fn iso_time(secs: u64) -> String {
    sha256::iso_utc(secs)
}

/// Redacts common bearer/token/cookie patterns before recording audit strings.
pub fn redact_secrets(input: &str) -> String {
    redact::redact(input)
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

#[cfg(test)]
mod tests {
    use super::exec::dispatch_tool;
    use super::*;

    #[test]
    fn approval_gate_enforces_read_only_expiry_and_single_shot() {
        let mut cfg = McpConfig::default();
        cfg.mode = McpMode::ApiRequest;
        cfg.read_only = true;
        let mut state = McpState::new(cfg);

        // Read-only blocks mutations.
        let blocked = dispatch_tool(
            &mut state,
            "send_message",
            json!({"channel_id": "123456789012345678", "content": "hi"}),
            100,
        );
        assert_eq!(blocked["error"]["code"], "read_only_mode");

        // Disable read-only -> creates pending approval.
        state.config.read_only = false;
        let queued = dispatch_tool(
            &mut state,
            "send_message",
            json!({"channel_id": "123456789012345678", "content": "hi"}),
            100,
        );
        assert_eq!(queued["status"], "approval_required");
        let aid = queued["approval_id"].as_str().unwrap().to_string();
        assert!(aid.starts_with("ap_"));
        assert!(queued["args_hash"].as_str().unwrap().starts_with("sha256:"));

        // Approve once succeeds; second decision fails.
        let ok = state.decide_approval(&aid, true, 120).unwrap();
        assert_eq!(ok.status, ApprovalStatus::Approved);
        assert_eq!(
            state.decide_approval(&aid, false, 121).unwrap_err(),
            "approval_already_decided"
        );

        // High-risk approval needs the typed phrase (opt-in first since
        // sensitive/destructive tools are disabled by default).
        state.config.disabled_tools.remove("delete_message");
        let queued2 = dispatch_tool(
            &mut state,
            "delete_message",
            json!({"channel_id": "123456789012345678", "message_id": "123456789012345679"}),
            200,
        );
        let aid2 = queued2["approval_id"].as_str().unwrap().to_string();
        assert_eq!(queued2["requires_typed_confirmation"], true);
        assert_eq!(
            state.decide_approval(&aid2, true, 200).unwrap_err(),
            "approval_confirmation_required"
        );
        assert_eq!(
            state
                .decide_approval_with_phrase(&aid2, true, Some("approve"), 200)
                .unwrap_err(),
            "approval_confirmation_required"
        );
        assert_eq!(
            state
                .decide_approval_with_phrase(&aid2, true, Some("APPROVE"), 200)
                .unwrap()
                .status,
            ApprovalStatus::Approved
        );

        // Expiry check.
        let queued3 = dispatch_tool(
            &mut state,
            "send_message",
            json!({"channel_id": "123456789012345678", "content": "later"}),
            300,
        );
        let aid3 = queued3["approval_id"].as_str().unwrap().to_string();
        let err = state
            .decide_approval(&aid3, true, 300 + DEFAULT_APPROVAL_TTL_SECS + 1)
            .unwrap_err();
        assert_eq!(err, "approval_expired");
        assert_eq!(
            state.approvals.get(&aid3).unwrap().status,
            ApprovalStatus::Expired
        );
    }

    #[test]
    fn approval_digest_detects_tampering_and_orphans_fail_closed() {
        let mut cfg = McpConfig::default();
        cfg.mode = McpMode::ApiRequest;
        cfg.read_only = false;
        let mut state = McpState::new(cfg);
        let req = state.create_approval_full(
            "send_message",
            Some("messages.create".to_string()),
            "POST",
            "/channels/123456789012345678/messages",
            RiskLevel::Write,
            "Send message".to_string(),
            "channel_id=123456789012345678".to_string(),
            json!({"channel_id": "123456789012345678", "content": "hello"}),
            100,
        );
        let id = req.id.clone();
        assert_eq!(
            sha256::args_digest(&req.arguments),
            req.args_hash
        );
        state
            .decide_approval(&id, true, 101)
            .expect("write approval does not need phrase");
        state.approvals.get_mut(&id).unwrap().arguments["content"] = json!("tampered");
        assert_ne!(
            sha256::args_digest(&state.approvals[&id].arguments),
            state.approvals[&id].args_hash
        );

        // Approved/executing orphans become failed on restart.
        state.approvals.get_mut(&id).unwrap().status = ApprovalStatus::Executing;
        state.fail_orphaned_executions();
        let after = &state.approvals[&id];
        assert_eq!(after.status, ApprovalStatus::Failed);
        assert_eq!(after.error.as_ref().unwrap()["code"], "server_restarted");
    }

    #[test]
    fn scope_allowlist_and_dry_run_work() {
        let mut cfg = McpConfig::default();
        cfg.mode = McpMode::ApiRequest;
        cfg.read_only = false;
        cfg.allowed_channels = vec!["111111111111111111".to_string()];
        cfg.allowed_guilds = vec!["222222222222222222".to_string()];
        let mut state = McpState::new(cfg);

        let denied = dispatch_tool(
            &mut state,
            "send_message",
            json!({"channel_id": "123456789012345678", "content": "no"}),
            10,
        );
        assert_eq!(denied["error"]["code"], "scope_denied");

        let dry = dispatch_tool(
            &mut state,
            "send_message",
            json!({"channel_id": "111111111111111111", "content": "hi", "dry_run": true}),
            10,
        );
        assert_eq!(dry["status"], "dry_run");
        assert_eq!(dry["request"]["path"], "/channels/111111111111111111/messages");
        assert_eq!(dry["approval_would_be_required"], true);
        assert_eq!(state.pending_count(), 0);
    }

    #[test]
    fn jsonrpc_loopback_initialize_and_tools_list() {
        let mut state = McpState::new(McpConfig::default());
        let init = handle_jsonrpc(
            &mut state,
            &json!({"jsonrpc":"2.0","id":1,"method":"initialize"}),
            1,
        );
        assert_eq!(init["result"]["serverInfo"]["name"], "phoenix-vencord-mcp");

        let list = handle_jsonrpc(
            &mut state,
            &json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
            1,
        );
        let tools = list["result"]["tools"].as_array().unwrap();
        let default_disabled = default_disabled_tools();
        assert_eq!(default_disabled.len(), 36);
        assert_eq!(tools.len(), 257 - default_disabled.len() + 3 + 3);
        assert!(tools.iter().any(|t| t["name"] == "pv_debug_status"));
        assert!(tools.iter().any(|t| t["name"] == "pv_debug_logs"));
        assert!(tools.iter().any(|t| t["name"] == "pv_debug_ui_tree"));
        assert!(tools.iter().any(|t| t["name"] == "ui_snapshot"));
        assert!(tools.iter().any(|t| t["name"] == "ui_action"));
        assert!(tools.iter().any(|t| t["name"] == "ui_wait_change"));
        assert!(!tools.iter().any(|t| t["name"] == "delete_message"));
        assert!(!tools.iter().any(|t| t["name"] == "block_user"));
        // Sorted by name and carrying annotations + inputSchema.
        let names: Vec<&str> = tools
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        let mut sorted = names.clone();
        sorted.sort();
        assert_eq!(names, sorted);
        let send = tools.iter().find(|t| t["name"] == "send_message").unwrap();
        assert_eq!(send["annotations"]["readOnlyHint"], false);
        assert_eq!(send["inputSchema"]["additionalProperties"], false);

        let status = handle_jsonrpc(
            &mut state,
            &json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_server_status","arguments":{}}}),
            1,
        );
        let text = status["result"]["content"][0]["text"].as_str().unwrap();
        let parsed: Value = serde_json::from_str(text).unwrap();
        assert_eq!(parsed["data"]["ui"], "embedded_gpui_no_html");
        assert_eq!(parsed["data"]["tools"]["registered"], 257);
        assert!(parsed["response"]["truncated"].is_boolean());
    }

    #[test]
    fn redacts_tokens_in_audit_log() {
        assert_eq!(
            redact_secrets("Authorization: secret123"),
            "Authorization=[REDACTED]"
        );
        assert_eq!(redact_secrets("Cookie=abc"), "Cookie=[REDACTED]");
        assert_eq!(redact_secrets("tool=send_message"), "tool=send_message");
    }

    #[test]
    fn tcp_loopback_mcp_endpoint_responds() {
        let test_tok = "unit-test-loopback-token-0123456789";
        set_auth_token_for_test(Some(test_tok.to_string()));

        // 1. Missing token -> 401 Unauthorized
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
        assert!(resp.starts_with("HTTP/1.1 401 Unauthorized"));

        // 2. Valid Bearer token -> 200 OK
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                handle_http_conn(&mut stream);
            }
        });
        let mut client = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let req = format!(
            "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {test_tok}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        client.write_all(req.as_bytes()).unwrap();
        let mut resp = String::new();
        client.read_to_string(&mut resp).unwrap();
        handle.join().unwrap();

        set_auth_token_for_test(None);

        assert!(resp.starts_with("HTTP/1.1 200 OK"));
        assert!(resp.contains("phoenix-vencord-mcp"));
        assert!(!resp.contains("Access-Control-Allow-Origin"));
    }

    #[test]
    fn scope_allows_is_fail_closed_when_allowlist_set() {
        let mut cfg = McpConfig::default();
        cfg.allowed_channels = vec!["111111111111111111".to_string()];
        assert!(cfg.scope_allows(None, Some("111111111111111111"), None));
        assert!(!cfg.scope_allows(None, Some("222222222222222222"), None));
        assert!(!cfg.scope_allows(None, None, None));
        assert!(!cfg.scope_allows(None, Some(""), None));

        cfg.allowed_guilds = vec!["999999999999999999".to_string()];
        assert!(cfg.scope_allows(None, Some("111111111111111111"), Some("999999999999999999")));
        assert!(!cfg.scope_allows(None, Some("111111111111111111"), None));

        cfg.allowed_users = vec!["333333333333333333".to_string()];
        assert!(cfg.scope_allows(
            Some("333333333333333333"),
            Some("111111111111111111"),
            Some("999999999999999999")
        ));
        assert!(!cfg.scope_allows(None, Some("111111111111111111"), Some("999999999999999999")));
    }

    #[test]
    fn default_mode_is_api_request_and_skip_warning_defaults_false() {
        let cfg = McpConfig::default();
        assert_eq!(cfg.mode, McpMode::ApiRequest);
        assert_eq!(McpMode::default(), McpMode::ApiRequest);
        assert_eq!(McpMode::from_str("unknown"), McpMode::ApiRequest);
        assert_eq!(McpMode::from_str("ui_interaction"), McpMode::UiInteraction);
        assert_eq!(
            McpMode::UiInteraction.label(),
            crate::embedded::i18n::tr_mcp_mode_ui_label()
        );
        assert_eq!(
            McpMode::ApiRequest.label(),
            crate::embedded::i18n::tr_mcp_mode_api_label()
        );
        assert!(!cfg.skip_enable_warning);
    }
}
