//! Outbound Discord REST transport for MCP API mode.
//!
//! Uses raw WinHTTP FFI (no HTTP crate in the offline build):
//! - raw user token in `Authorization` (never `Bot `), never logged;
//! - no redirects, no cookies, no proxy changes;
//! - retry policy mirrors the reference `api_client.py`: 401 never retried,
//!   429 honours `retry_after` (per-bucket / global backoff), 5xx retries
//!   `{500,502,503,504}` with exponential backoff + jitter, network errors
//!   only retry idempotent methods.
//!
//! Response budgets follow `utils_responses.py` (`limit_response`).

use super::catalog::percent_encode;
use super::redact;
use super::token;
use pv_core::{pv_log, LogCategory, LogLevel};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const DEFAULT_BASE_URL: &str = "https://discord.com/api/v10";
pub const MIN_RESPONSE_BYTES: usize = 1024;
pub const DEFAULT_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
pub const HARD_RESPONSE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_RETRIES: u32 = 3;
pub const MAX_RATE_LIMIT_RETRIES: u32 = 3;
const MAX_BODY_BYTES: usize = 64 * 1024 * 1024;

const CHROME_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";

// ---------------------------------------------------------------------------
// Error model (mirrors api_errors.py)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    pub retryable: bool,
    pub http_status: Option<u16>,
    pub retry_after: Option<f64>,
    pub details: Option<Value>,
}

impl ApiError {
    pub fn new(code: &str, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
            retryable,
            http_status: None,
            retry_after: None,
            details: None,
        }
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::new("validation_error", message, false)
    }

    pub fn read_only() -> Self {
        Self::new(
            "read_only_mode",
            "The MCP server is in read-only mode; mutating tools are blocked.",
            false,
        )
    }

    pub fn to_json(&self) -> Value {
        let mut out = Map::new();
        out.insert("code".to_string(), json!(self.code));
        out.insert("message".to_string(), json!(redact::redact(&self.message)));
        out.insert("retryable".to_string(), json!(self.retryable));
        if let Some(status) = self.http_status {
            out.insert("http_status".to_string(), json!(status));
        }
        if let Some(retry) = self.retry_after {
            out.insert("retry_after".to_string(), json!(retry));
        }
        if let Some(details) = &self.details {
            out.insert("details".to_string(), redact::redact_value(details));
        }
        Value::Object(out)
    }
}

// ---------------------------------------------------------------------------
// Base URL override (tests use a loopback stub server)
// ---------------------------------------------------------------------------

static BASE_URL_OVERRIDE: OnceLock<Mutex<Option<String>>> = OnceLock::new();
static BACKOFF_SCALE_BITS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(1.0f64.to_bits());

fn base_override() -> &'static Mutex<Option<String>> {
    BASE_URL_OVERRIDE.get_or_init(|| Mutex::new(None))
}

pub fn set_base_url_override(url: Option<String>) {
    if let Ok(mut guard) = base_override().lock() {
        *guard = url.map(|u| u.trim_end_matches('/').to_string());
    }
}

pub fn api_base_url() -> String {
    base_override()
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .unwrap_or_else(|| DEFAULT_BASE_URL.to_string())
}

/// Test knob: multiplies retry sleeps (0.0 disables waiting).
pub fn set_backoff_scale(scale: f64) {
    BACKOFF_SCALE_BITS.store(scale.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

fn backoff_scale() -> f64 {
    f64::from_bits(BACKOFF_SCALE_BITS.load(std::sync::atomic::Ordering::Relaxed))
}

#[cfg(test)]
pub fn reset_backoff_scale() {
    BACKOFF_SCALE_BITS.store(1.0f64.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

// ---------------------------------------------------------------------------
// Rate limiter (mirrors api_ratelimit.py)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct BucketState {
    remaining: i64,
    reset_at: f64,
    bucket: Option<String>,
    scope: Option<String>,
    limit: Option<i64>,
}

impl Default for BucketState {
    fn default() -> Self {
        Self {
            remaining: 1,
            reset_at: 0.0,
            bucket: None,
            scope: None,
            limit: None,
        }
    }
}

#[derive(Default)]
struct LimiterInner {
    buckets: HashMap<String, BucketState>,
    hash_of_route: HashMap<String, String>,
    hash_blocked_until: HashMap<String, f64>,
    global_until: f64,
}

const MAX_RATE_LIMITER_ENTRIES: usize = 256;

impl LimiterInner {
    fn sweep_expired(&mut self, now: f64) {
        if self.buckets.len() <= MAX_RATE_LIMITER_ENTRIES
            && self.hash_of_route.len() <= MAX_RATE_LIMITER_ENTRIES
            && self.hash_blocked_until.len() <= MAX_RATE_LIMITER_ENTRIES
        {
            return;
        }
        self.buckets.retain(|_, st| st.reset_at > now);
        self.hash_blocked_until.retain(|_, until| *until > now);
        self.hash_of_route
            .retain(|route, hash| self.buckets.contains_key(route) || self.hash_blocked_until.contains_key(hash));
        // Hard cap if still oversized (e.g. long future reset times).
        while self.buckets.len() > MAX_RATE_LIMITER_ENTRIES {
            if let Some(k) = self.buckets.keys().next().cloned() {
                self.buckets.remove(&k);
                self.hash_of_route.remove(&k);
            } else {
                break;
            }
        }
        while self.hash_of_route.len() > MAX_RATE_LIMITER_ENTRIES {
            if let Some(k) = self.hash_of_route.keys().next().cloned() {
                self.hash_of_route.remove(&k);
            } else {
                break;
            }
        }
        while self.hash_blocked_until.len() > MAX_RATE_LIMITER_ENTRIES {
            if let Some(k) = self.hash_blocked_until.keys().next().cloned() {
                self.hash_blocked_until.remove(&k);
            } else {
                break;
            }
        }
    }
}

fn unix_now_f64() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub struct RateLimiter {
    inner: Mutex<LimiterInner>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(LimiterInner::default()),
        }
    }

    /// Wait until this route may be called again (slices of at most 5s).
    pub fn acquire(&self, route_key: &str) {
        loop {
            let delay = {
                let Ok(inner) = self.inner.lock() else {
                    return;
                };
                let now = unix_now_f64();
                let mut delay = 0.0f64;
                if inner.global_until > now {
                    delay = inner.global_until - now;
                } else {
                    if let Some(state) = inner.buckets.get(route_key) {
                        if state.remaining <= 0 {
                            delay = delay.max(state.reset_at - now);
                        }
                    }
                    if let Some(hash) = inner.hash_of_route.get(route_key) {
                        if let Some(until) = inner.hash_blocked_until.get(hash) {
                            delay = delay.max(until - now);
                        }
                    }
                }
                delay
            };
            if delay <= 0.0 {
                return;
            }
            let slice = delay.clamp(0.0, 5.0) + 0.01;
            std::thread::sleep(Duration::from_secs_f64(slice * backoff_scale()));
        }
    }

    pub fn observe(&self, route_key: &str, headers: &HashMap<String, String>) {
        let now = unix_now_f64();
        let remaining = headers
            .get("x-ratelimit-remaining")
            .and_then(|v| v.trim().parse::<i64>().ok());
        let mut reset_at = headers
            .get("x-ratelimit-reset")
            .and_then(|v| v.trim().parse::<f64>().ok());
        let limit = headers
            .get("x-ratelimit-limit")
            .and_then(|v| v.trim().parse::<i64>().ok());
        let bucket = headers.get("x-ratelimit-bucket").cloned();
        let scope = headers.get("x-ratelimit-scope").cloned();
        if remaining.is_none() && reset_at.is_none() && bucket.is_none() {
            return;
        }
        if let Some(reset) = reset_at {
            if reset - now > 900.0 {
                reset_at = None;
            }
        }
        let Ok(mut inner) = self.inner.lock() else {
            return;
        };
        inner.sweep_expired(now);
        if let Some(b) = &bucket {
            inner
                .hash_of_route
                .insert(route_key.to_string(), b.clone());
        }
        let state = inner.buckets.entry(route_key.to_string()).or_default();
        if let Some(r) = remaining {
            state.remaining = r;
        }
        if let Some(r) = reset_at {
            state.reset_at = r;
        }
        if let Some(l) = limit {
            state.limit = Some(l);
        }
        if let Some(b) = &bucket {
            state.bucket = Some(b.clone());
        }
        if let Some(s) = scope {
            state.scope = Some(s);
        }
        if remaining.is_some_and(|r| r <= 0) && reset_at.is_some() {
            if let Some(b) = bucket {
                let entry = inner.hash_blocked_until.entry(b).or_insert(0.0);
                *entry = entry.max(reset_at.unwrap_or(0.0));
            }
        }
    }

    pub fn block(&self, route_key: &str, seconds: f64, bucket: Option<&str>) {
        let deadline = unix_now_f64() + seconds.max(0.0);
        let Ok(mut inner) = self.inner.lock() else {
            return;
        };
        let state = inner.buckets.entry(route_key.to_string()).or_default();
        state.remaining = 0;
        state.reset_at = state.reset_at.max(deadline);
        if let Some(b) = bucket {
            let entry = inner.hash_blocked_until.entry(b.to_string()).or_insert(0.0);
            *entry = entry.max(deadline);
        }
    }

    pub fn block_global(&self, seconds: f64) {
        let deadline = unix_now_f64() + seconds.max(0.0);
        if let Ok(mut inner) = self.inner.lock() {
            inner.global_until = inner.global_until.max(deadline);
        }
    }

    pub fn global_blocked_for(&self) -> f64 {
        let now = unix_now_f64();
        let until = self
            .inner
            .lock()
            .map(|i| i.global_until)
            .unwrap_or(0.0);
        round3((until - now).max(0.0))
    }

    pub fn snapshot(&self) -> Vec<Value> {
        let now = unix_now_f64();
        let Ok(inner) = self.inner.lock() else {
            return Vec::new();
        };
        let mut routes: Vec<&String> = inner.buckets.keys().collect();
        routes.sort();
        routes
            .into_iter()
            .map(|route| {
                let s = &inner.buckets[route];
                json!({
                    "route": route,
                    "remaining": s.remaining,
                    "reset_in": round3((s.reset_at - now).max(0.0)),
                    "limit": s.limit,
                    "bucket": s.bucket,
                    "scope": s.scope,
                })
            })
            .collect()
    }

    pub fn tracked_routes(&self) -> usize {
        self.inner.lock().map(|i| i.buckets.len()).unwrap_or(0)
    }

    pub fn reset(&self) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.buckets.clear();
            inner.hash_of_route.clear();
            inner.hash_blocked_until.clear();
            inner.global_until = 0.0;
        }
    }
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

static LIMITER: OnceLock<RateLimiter> = OnceLock::new();

pub fn limiter() -> &'static RateLimiter {
    LIMITER.get_or_init(RateLimiter::new)
}

/// Collapses 5-20 digit path segments to `:id` and `%`-encoded segments to
/// `:encoded`, matching `api_client.normalize_path`.
pub fn normalize_path(path: &str) -> String {
    path.split('/')
        .map(|seg| {
            if seg.len() >= 5 && seg.len() <= 20 && seg.bytes().all(|b| b.is_ascii_digit()) {
                ":id"
            } else if seg.starts_with('%') {
                ":encoded"
            } else {
                seg
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

pub fn route_key(method: &str, path: &str) -> String {
    format!("{} {}", method.to_uppercase(), normalize_path(path))
}

// ---------------------------------------------------------------------------
// WinHTTP
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod winhttp {
    use std::ffi::c_void;

    pub type Handle = *mut c_void;

    pub const WINHTTP_ACCESS_TYPE_DEFAULT_PROXY: u32 = 0;
    pub const WINHTTP_ACCESS_TYPE_NO_PROXY: u32 = 1;
    pub const WINHTTP_OPTION_DISABLE_FEATURE: u32 = 63;
    pub const WINHTTP_DISABLE_COOKIES: u32 = 1;
    pub const WINHTTP_OPTION_REDIRECT_POLICY: u32 = 88;
    pub const WINHTTP_OPTION_REDIRECT_POLICY_NEVER: u32 = 0;
    pub const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
    pub const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
    pub const WINHTTP_QUERY_RAW_HEADERS_CRLF: u32 = 22;
    pub const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
    pub const WINHTTP_ADDREQ_FLAG_ADD: u32 = 0x2000_0000;
    pub const WINHTTP_ADDREQ_FLAG_REPLACE: u32 = 0x8000_0000;

    #[link(name = "winhttp")]
    extern "system" {
        pub fn WinHttpOpen(
            psz_agent_w: *const u16,
            dw_access_type: u32,
            psz_proxy_w: *const u16,
            psz_proxy_bypass_w: *const u16,
            dw_flags: u32,
        ) -> Handle;
        pub fn WinHttpConnect(
            h_session: Handle,
            psz_server_name: *const u16,
            n_server_port: u16,
            dw_reserved: u32,
        ) -> Handle;
        pub fn WinHttpOpenRequest(
            h_connect: Handle,
            psz_verb: *const u16,
            psz_object_name: *const u16,
            psz_version: *const u16,
            psz_referrer: *const u16,
            accept_types: *const *const u16,
            dw_flags: u32,
        ) -> Handle;
        pub fn WinHttpSetOption(
            h_internet: Handle,
            dw_option: u32,
            lp_buffer: *mut c_void,
            dw_buffer_length: u32,
        ) -> i32;
        pub fn WinHttpSetTimeouts(
            h_internet: Handle,
            resolve_timeout: i32,
            connect_timeout: i32,
            send_timeout: i32,
            receive_timeout: i32,
        ) -> i32;
        pub fn WinHttpAddRequestHeaders(
            h_request: Handle,
            lpsz_headers: *const u16,
            dw_headers_length: u32,
            dw_modifiers: u32,
        ) -> i32;
        pub fn WinHttpSendRequest(
            h_request: Handle,
            lpsz_headers: *const u16,
            dw_headers_length: u32,
            lp_optional: *const c_void,
            dw_optional_length: u32,
            dw_total_length: u32,
            dw_context: usize,
        ) -> i32;
        pub fn WinHttpReceiveResponse(h_request: Handle, lp_reserved: *mut c_void) -> i32;
        pub fn WinHttpQueryHeaders(
            h_request: Handle,
            dw_info_level: u32,
            pwsz_name: *const u16,
            lp_buffer: *mut c_void,
            lpdw_buffer_length: *mut u32,
            lpdw_index: *mut u32,
        ) -> i32;
        pub fn WinHttpQueryDataAvailable(
            h_request: Handle,
            lpdw_number_of_bytes_available: *mut u32,
        ) -> i32;
        pub fn WinHttpReadData(
            h_request: Handle,
            lp_buffer: *mut c_void,
            dw_number_of_bytes_to_read: u32,
            lpdw_number_of_bytes_read: *mut u32,
        ) -> i32;
        pub fn WinHttpCloseHandle(h_internet: Handle) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetLastError() -> u32;
    }
}

#[derive(Debug, Clone)]
struct ParsedUrl {
    https: bool,
    host: String,
    port: u16,
    path: String,
}

fn parse_url(url: &str) -> Result<ParsedUrl, String> {
    let (scheme, rest) = url
        .split_once("://")
        .ok_or_else(|| "URL is missing a scheme".to_string())?;
    let https = match scheme.to_ascii_lowercase().as_str() {
        "https" => true,
        "http" => false,
        other => return Err(format!("unsupported URL scheme: {other}")),
    };
    if rest.is_empty() || rest.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("URL contains invalid characters".into());
    }
    let split = rest.find(|c| c == '/' || c == '?' || c == '#').unwrap_or(rest.len());
    let authority = &rest[..split];
    let mut path = &rest[split..];
    if authority.is_empty() || authority.contains('@') {
        return Err("URL authority is invalid".into());
    }
    let default_port = if https { 443 } else { 80 };
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port_str)) if !authority.starts_with('[') => {
            let port: u16 = port_str
                .parse()
                .map_err(|_| "URL port is invalid".to_string())?;
            if port == 0 {
                return Err("URL port must not be zero".into());
            }
            (host, port)
        }
        _ => (authority, default_port),
    };
    if host.is_empty()
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    {
        return Err("URL host contains unsupported characters".into());
    }
    if let Some(hash) = path.find('#') {
        path = &path[..hash];
    }
    let path = if path.is_empty() {
        "/".to_string()
    } else if path.starts_with('?') {
        format!("/{path}")
    } else {
        path.to_string()
    };
    Ok(ParsedUrl {
        https,
        host: host.to_ascii_lowercase(),
        port,
        path,
    })
}

pub struct RawResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub content_type: String,
    pub body: Vec<u8>,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn query_param_escape(value: &str) -> String {
    percent_encode(value, false)
}

fn encode_query(params: &[(String, String)]) -> String {
    params
        .iter()
        .map(|(k, v)| format!("{}={}", query_param_escape(k), query_param_escape(v)))
        .collect::<Vec<_>>()
        .join("&")
}

/// Performs one HTTP exchange. Returns Err(String) for transport failures.
pub fn raw_http(
    method: &str,
    url_path: &str,
    query: &[(String, String)],
    body: Option<&[u8]>,
    content_type: Option<&str>,
    audit_reason: Option<&str>,
    auth_token: &str,
) -> Result<RawResponse, String> {
    let base = api_base_url();
    let full_url = format!("{}{}", base, url_path);
    let parsed = parse_url(&full_url)?;
    let mut target = parsed.path.clone();
    if !query.is_empty() {
        target.push(if target.contains('?') { '&' } else { '?' });
        target.push_str(&encode_query(query));
    }
    pv_log!(
        LogCategory::Rest,
        LogLevel::Debug,
        "pv-loader/mcp/http",
        "raw_http {method} host={} port={} https={} path={} query_params={} body_bytes={} audit_reason={}",
        parsed.host,
        parsed.port,
        parsed.https,
        parsed.path,
        query.len(),
        body.map(|b| b.len()).unwrap_or(0),
        audit_reason.is_some()
    );
    if pv_core::logging::payloads_enabled() {
        if let Some(b) = body {
            let preview: String = String::from_utf8_lossy(b).chars().take(512).collect();
            pv_log!(
                LogCategory::Rest,
                LogLevel::Trace,
                "pv-loader/mcp/http",
                "raw_http payload preview={}",
                redact::redact(&preview)
            );
        }
    }

    let mut headers = String::new();
    headers.push_str(&format!("Authorization: {auth_token}\r\n"));
    headers.push_str("Accept: */*\r\n");
    headers.push_str("Accept-Language: en-US,en;q=0.9\r\n");
    headers.push_str(&format!("User-Agent: {CHROME_UA}\r\n"));
    headers.push_str("X-Discord-Locale: en-US\r\n");
    headers.push_str("X-Discord-Timezone: Etc/UTC\r\n");
    if let Some(ct) = content_type {
        headers.push_str(&format!("Content-Type: {ct}\r\n"));
    }
    if let Some(reason) = audit_reason {
        if !reason.is_empty() {
            let truncated: String = reason.chars().take(512).collect();
            let encoded = percent_encode(&truncated, false);
            headers.push_str(&format!("X-Audit-Log-Reason: {encoded}\r\n"));
        }
    }

    #[cfg(windows)]
    {
        use winhttp::*;
        struct HandleGuard(Handle);
        impl Drop for HandleGuard {
            fn drop(&mut self) {
                if !self.0.is_null() {
                    unsafe {
                        WinHttpCloseHandle(self.0);
                    }
                }
            }
        }
        let last_err = || unsafe { GetLastError() };
        let is_loopback = matches!(parsed.host.as_str(), "127.0.0.1" | "localhost" | "::1");
        let access_type = if is_loopback {
            WINHTTP_ACCESS_TYPE_NO_PROXY
        } else {
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY
        };
        let agent = wide("PhoenixVencord/0.1");
        let session = unsafe {
            WinHttpOpen(
                agent.as_ptr(),
                access_type,
                std::ptr::null(),
                std::ptr::null(),
                0,
            )
        };
        if session.is_null() {
            return Err(format!("WinHttpOpen failed ({})", last_err()));
        }
        let session = HandleGuard(session);
        unsafe {
            let _ = WinHttpSetTimeouts(session.0, 10_000, 10_000, 30_000, 30_000);
            let mut feature = WINHTTP_DISABLE_COOKIES;
            let _ = WinHttpSetOption(
                session.0,
                WINHTTP_OPTION_DISABLE_FEATURE,
                &mut feature as *mut u32 as *mut c_void,
                4,
            );
        }
        let host_w = wide(&parsed.host);
        let connect = unsafe { WinHttpConnect(session.0, host_w.as_ptr(), parsed.port, 0) };
        if connect.is_null() {
            return Err(format!("WinHttpConnect failed ({})", last_err()));
        }
        let connect = HandleGuard(connect);
        let verb_w = wide(method);
        let target_w = wide(&target);
        let flags = if parsed.https { WINHTTP_FLAG_SECURE } else { 0 };
        let request = unsafe {
            WinHttpOpenRequest(
                connect.0,
                verb_w.as_ptr(),
                target_w.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                flags,
            )
        };
        if request.is_null() {
            return Err(format!("WinHttpOpenRequest failed ({})", last_err()));
        }
        let request = HandleGuard(request);
        unsafe {
            let mut policy = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
            let _ = WinHttpSetOption(
                request.0,
                WINHTTP_OPTION_REDIRECT_POLICY,
                &mut policy as *mut u32 as *mut c_void,
                4,
            );
        }
        let headers_w = wide(&headers);
        let ok = unsafe {
            WinHttpAddRequestHeaders(
                request.0,
                headers_w.as_ptr(),
                u32::MAX,
                WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
            )
        };
        if ok == 0 {
            return Err(format!("WinHttpAddRequestHeaders failed ({})", last_err()));
        }
        let body_bytes = body.unwrap_or(&[]);
        let ok = unsafe {
            WinHttpSendRequest(
                request.0,
                std::ptr::null(),
                0,
                if body_bytes.is_empty() {
                    std::ptr::null()
                } else {
                    body_bytes.as_ptr() as *const c_void
                },
                body_bytes.len() as u32,
                body_bytes.len() as u32,
                0,
            )
        };
        if ok == 0 {
            return Err(format!("WinHttpSendRequest failed ({})", last_err()));
        }
        if unsafe { WinHttpReceiveResponse(request.0, std::ptr::null_mut()) } == 0 {
            return Err(format!("WinHttpReceiveResponse failed ({})", last_err()));
        }
        let mut status: u32 = 0;
        let mut len: u32 = 4;
        let ok = unsafe {
            WinHttpQueryHeaders(
                request.0,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                std::ptr::null(),
                &mut status as *mut u32 as *mut c_void,
                &mut len,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(format!("WinHttpQueryHeaders(status) failed ({})", last_err()));
        }
        let mut header_text = String::new();
        for _ in 0..2 {
            let mut buf_len: u32 = 16 * 1024;
            let mut buf = vec![0u16; (buf_len as usize) / 2];
            let ok = unsafe {
                WinHttpQueryHeaders(
                    request.0,
                    WINHTTP_QUERY_RAW_HEADERS_CRLF,
                    std::ptr::null(),
                    buf.as_mut_ptr() as *mut c_void,
                    &mut buf_len,
                    std::ptr::null_mut(),
                )
            };
            if ok != 0 {
                let units = (buf_len as usize / 2).min(buf.len());
                let mut units_slice = &buf[..units];
                while let Some(&0) = units_slice.last() {
                    units_slice = &units_slice[..units_slice.len() - 1];
                }
                header_text = String::from_utf16_lossy(units_slice);
                break;
            }
            if last_err() != 122 {
                break;
            }
            buf.resize(buf_len as usize / 2 + 1, 0);
            let ok2 = unsafe {
                WinHttpQueryHeaders(
                    request.0,
                    WINHTTP_QUERY_RAW_HEADERS_CRLF,
                    std::ptr::null(),
                    buf.as_mut_ptr() as *mut c_void,
                    &mut buf_len,
                    std::ptr::null_mut(),
                )
            };
            if ok2 != 0 {
                let units = (buf_len as usize / 2).min(buf.len());
                let mut units_slice = &buf[..units];
                while let Some(&0) = units_slice.last() {
                    units_slice = &units_slice[..units_slice.len() - 1];
                }
                header_text = String::from_utf16_lossy(units_slice);
            }
            break;
        }
        let mut header_map = HashMap::new();
        for line in header_text.split("\r\n").skip(1) {
            if let Some((k, v)) = line.split_once(':') {
                header_map.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
            }
        }
        let content_type = header_map
            .get("content-type")
            .cloned()
            .unwrap_or_default();
        let mut body_out = Vec::new();
        loop {
            let mut avail: u32 = 0;
            if unsafe { WinHttpQueryDataAvailable(request.0, &mut avail) } == 0 {
                return Err(format!("WinHttpQueryDataAvailable failed ({})", last_err()));
            }
            if avail == 0 {
                break;
            }
            let want = (avail as usize).min(64 * 1024);
            let mut chunk = vec![0u8; want];
            let mut read: u32 = 0;
            if unsafe {
                WinHttpReadData(
                    request.0,
                    chunk.as_mut_ptr() as *mut c_void,
                    want as u32,
                    &mut read,
                )
            } == 0
            {
                return Err(format!("WinHttpReadData failed ({})", last_err()));
            }
            if read == 0 {
                break;
            }
            body_out.extend_from_slice(&chunk[..read as usize]);
            if body_out.len() > MAX_BODY_BYTES {
                return Err("response body exceeds the 64 MiB safety cap".into());
            }
        }
        Ok(RawResponse {
            status: status as u16,
            headers: header_map,
            content_type,
            body: body_out,
        })
    }

    #[cfg(not(windows))]
    {
        let _ = (method, parsed, query, body, content_type, audit_reason, auth_token, headers);
        Err("WinHTTP is only available on Windows".into())
    }
}

// ---------------------------------------------------------------------------
// Discord request wrapper
// ---------------------------------------------------------------------------

pub struct DiscordRequest<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub query: Vec<(String, String)>,
    pub body: Option<Value>,
    pub audit_reason: Option<String>,
    pub idempotent: Option<bool>,
}

fn parse_json_body(body: &[u8], content_type: &str) -> Value {
    let text = String::from_utf8_lossy(body).into_owned();
    if content_type.to_ascii_lowercase().contains("json") {
        serde_json::from_str(&text).unwrap_or(Value::Null)
    } else if text.is_empty() {
        Value::Null
    } else {
        let clipped: String = text.chars().take(500).collect();
        Value::String(clipped)
    }
}

fn parse_success(response: &RawResponse) -> Value {
    if response.status == 204 || response.body.is_empty() {
        return json!({});
    }
    let text = String::from_utf8_lossy(&response.body).into_owned();
    if response.content_type.to_ascii_lowercase().contains("json") {
        match serde_json::from_str::<Value>(&text) {
            Ok(v) => v,
            Err(_) => {
                let clipped: String = text.chars().take(2000).collect();
                json!({ "raw": clipped })
            }
        }
    } else {
        Value::String(text)
    }
}

fn retry_after_from(response: &RawResponse) -> f64 {
    let payload = parse_json_body(&response.body, &response.content_type);
    if let Some(map) = payload.as_object() {
        if let Some(v) = map.get("retry_after").and_then(|v| v.as_f64()) {
            return v.max(0.0);
        }
    }
    if let Some(h) = response.headers.get("retry-after") {
        if let Ok(v) = h.trim().parse::<f64>() {
            return v.max(0.0);
        }
    }
    if let Some(reset) = response.headers.get("x-ratelimit-reset") {
        if let Ok(v) = reset.trim().parse::<f64>() {
            return (v - unix_now_f64()).max(0.0);
        }
    }
    1.0
}

fn backoff_delay(attempt: u32) -> f64 {
    let base = 8.0f64.min(0.5 * (2f64).powi(attempt as i32));
    // Uniform jitter in [0, 0.25) derived from the clock.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let jitter = (nanos as f64 / 1_000_000_000.0) * 0.25;
    (base + jitter) * backoff_scale()
}

fn sleep_secs(seconds: f64) {
    let scaled = seconds * backoff_scale();
    if scaled > 0.0 {
        std::thread::sleep(Duration::from_secs_f64(scaled));
    }
}

fn error_from_response(response: &RawResponse, method: &str, path: &str) -> ApiError {
    let payload = parse_json_body(&response.body, &response.content_type);
    let message = payload
        .as_object()
        .and_then(|m| m.get("message"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let code_number = payload.as_object().and_then(|m| m.get("code")).cloned();
    let errors = payload.as_object().and_then(|m| m.get("errors")).cloned();
    let mut details = Map::new();
    if let Some(code) = code_number {
        if !code.is_null() {
            details.insert("discord_code".to_string(), code);
        }
    }
    if let Some(errors) = errors {
        if !errors.is_null() {
            details.insert("errors".to_string(), errors);
        }
    }
    let details = if details.is_empty() {
        None
    } else {
        Some(Value::Object(details))
    };
    let status = response.status;
    let mut err = match status {
        401 => ApiError::new(
            "discord_unauthorized",
            "Discord rejected the user token (HTTP 401). The token is invalid, expired, or was revoked.",
            false,
        ),
        403 => {
            if response.content_type.to_ascii_lowercase().contains("text/html") {
                ApiError::new(
                    "discord_forbidden",
                    "Discord returned an HTML 403 (Cloudflare or a platform security check). This server does not and will not attempt to bypass those checks.",
                    false,
                )
            } else {
                ApiError::new(
                    "discord_forbidden",
                    message.unwrap_or_else(|| {
                        "Discord refused the request (HTTP 403): missing permission, blocked by a platform check, or the target is not accessible to this account.".to_string()
                    }),
                    false,
                )
            }
        }
        404 => ApiError::new(
            "discord_not_found",
            message.unwrap_or_else(|| {
                "Discord returned 404: the resource does not exist or is not visible.".to_string()
            }),
            false,
        ),
        429 => {
            let retry = payload
                .as_object()
                .and_then(|m| m.get("retry_after"))
                .and_then(Value::as_f64);
            let mut e = ApiError::new(
                "discord_rate_limited",
                "Discord rate limited the request (HTTP 429) and retries were exhausted.",
                true,
            );
            e.retry_after = retry;
            e
        }
        s if (500..=599).contains(&s) => ApiError::new(
            "discord_server_error",
            message.unwrap_or_else(|| format!("Discord server error (HTTP {s}) after retries.")),
            true,
        ),
        s if (400..=499).contains(&s) => ApiError::new(
            "discord_rejected_payload",
            message.unwrap_or_else(|| format!("Discord rejected the request body (HTTP {s}).")),
            false,
        ),
        s => ApiError::new(
            "discord_api_error",
            message.unwrap_or_else(|| format!("Discord API error (HTTP {s}) on {method} {path}.")),
            false,
        ),
    };
    err.http_status = Some(status);
    err.details = details;
    err
}

/// Sends a Discord REST request with the reference retry/backoff policy.
pub fn send_discord(req: DiscordRequest<'_>) -> Result<Value, ApiError> {
    let Some(auth_token) = token::current_auth_token() else {
        return Err(ApiError::new(
            "config_error",
            "No Discord user token is available yet. Open the client so PhoenixVencord can capture the in-memory session token.",
            false,
        ));
    };
    let method = req.method.to_uppercase();
    let path = req.path;
    let key = route_key(&method, req.path);
    let idempotent = req.idempotent.unwrap_or(matches!(
        method.as_str(),
        "GET" | "HEAD" | "OPTIONS" | "PUT" | "DELETE"
    ));
    let body_bytes = match &req.body {
        Some(v) => Some(
            serde_json::to_vec(v).map_err(|e| ApiError::validation(format!("payload serialization failed: {e}")))?,
        ),
        None => None,
    };
    let content_type = if body_bytes.is_some() {
        Some("application/json")
    } else {
        None
    };
    let limiter = limiter();
    let mut attempts_429 = 0u32;
    let mut attempts_retry = 0u32;
    loop {
        limiter.acquire(&key);
        pv_log!(
            LogCategory::Rest,
            LogLevel::Debug,
            "pv-loader/mcp/http",
            "send_discord {method} {path} attempt429={attempts_429} attempt_retry={attempts_retry} idempotent={idempotent}"
        );
        let result = raw_http(
            &method,
            req.path,
            &req.query,
            body_bytes.as_deref(),
            content_type,
            req.audit_reason.as_deref(),
            &auth_token,
        );
        let response = match result {
            Ok(r) => r,
            Err(transport_message) => {
                pv_log!(
                    LogCategory::Rest,
                    LogLevel::Warn,
                    "pv-loader/mcp/http",
                    "send_discord {method} {path} transport error attempt={attempts_retry}: {transport_message}"
                );
                if idempotent && attempts_retry < MAX_RETRIES {
                    let delay = backoff_delay(attempts_retry);
                    attempts_retry += 1;
                    sleep_secs(delay);
                    continue;
                }
                let hint = if idempotent {
                    ""
                } else {
                    " The request may already have been applied by Discord; check the target before retrying."
                };
                return Err(ApiError::new(
                    "discord_network_error",
                    format!("Network error talking to Discord ({transport_message}).{hint}"),
                    true,
                ));
            }
        };
        limiter.observe(&key, &response.headers);
        if response.status == 429 {
            let retry_after = retry_after_from(&response);
            let bucket = response.headers.get("x-ratelimit-bucket").cloned();
            let global = response
                .headers
                .get("x-ratelimit-global")
                .is_some_and(|v| v.eq_ignore_ascii_case("true"));
            pv_log!(
                LogCategory::Rest,
                LogLevel::Warn,
                "pv-loader/mcp/http",
                "send_discord {method} {path} rate-limited 429 retry_after={retry_after:.3}s global={global} attempt={attempts_429}"
            );
            if global {
                limiter.block_global(retry_after);
            } else {
                limiter.block(&key, retry_after, bucket.as_deref());
            }
            if attempts_429 < MAX_RATE_LIMIT_RETRIES {
                attempts_429 += 1;
                sleep_secs(retry_after + 0.05);
                continue;
            }
            return Err(error_from_response(&response, &method, req.path));
        }
        if matches!(response.status, 500 | 502 | 503 | 504) && attempts_retry < MAX_RETRIES {
            pv_log!(
                LogCategory::Rest,
                LogLevel::Warn,
                "pv-loader/mcp/http",
                "send_discord {method} {path} server error status={} retrying attempt={attempts_retry}",
                response.status
            );
            let delay = backoff_delay(attempts_retry);
            attempts_retry += 1;
            sleep_secs(delay);
            continue;
        }
        if (200..300).contains(&response.status) {
            let data = parse_success(&response);
            pv_log!(
                LogCategory::Rest,
                LogLevel::Debug,
                "pv-loader/mcp/http",
                "send_discord {method} {path} status={} body_bytes={} ok=true",
                response.status,
                response.body.len()
            );
            if pv_core::logging::payloads_enabled() {
                let preview: String = serde_json::to_string(&data)
                    .unwrap_or_default()
                    .chars()
                    .take(512)
                    .collect();
                pv_log!(
                    LogCategory::Rest,
                    LogLevel::Trace,
                    "pv-loader/mcp/http",
                    "send_discord response preview path={path} body={}",
                    redact::redact(&preview)
                );
            }
            return Ok(data);
        }
        pv_log!(
            LogCategory::Rest,
            LogLevel::Warn,
            "pv-loader/mcp/http",
            "send_discord {method} {path} failed status={} body_bytes={}",
            response.status,
            response.body.len()
        );
        return Err(error_from_response(&response, &method, req.path));
    }
}

// ---------------------------------------------------------------------------
// Response budget (mirrors utils_responses.py)
// ---------------------------------------------------------------------------

pub fn encoded_pretty(value: &Value) -> Vec<u8> {
    serde_json::to_vec_pretty(value).unwrap_or_else(|_| b"null".to_vec())
}

fn encoded_size(value: &Value, depth: usize) -> usize {
    let raw = encoded_pretty(value);
    let newlines = raw.iter().filter(|&&b| b == b'\n').count();
    raw.len() + newlines * 2 * depth
}

/// Resolves `response_max_bytes`. Returns Err(message) when the requested value
/// is not an integer in `[1024, 16 MiB]`.
pub fn resolve_budget(requested: Option<&Value>, default: usize, maximum: usize) -> Result<usize, String> {
    if let Some(v) = requested {
        if !v.is_null() {
            let n = match v {
                Value::Number(n) if n.is_i64() || n.is_u64() => n.as_i64(),
                _ => None,
            };
            match n {
                Some(n) if n >= MIN_RESPONSE_BYTES as i64 && n <= HARD_RESPONSE_BYTES as i64 => {}
                _ => {
                    return Err(format!(
                        "response_max_bytes must be an integer between {MIN_RESPONSE_BYTES} and {HARD_RESPONSE_BYTES}"
                    ))
                }
            }
        }
    }
    let base = match requested.and_then(|v| v.as_i64()) {
        Some(n) if !requested.is_some_and(Value::is_null) => n as usize,
        _ => default,
    };
    Ok(base.min(maximum).min(HARD_RESPONSE_BYTES))
}

const PRIORITY: &[&str] = &[
    "response",
    "status",
    "tool",
    "endpoint",
    "approval_id",
    "risk",
    "risk_label",
    "requires_typed_confirmation",
    "expires_at",
    "expires_in_seconds",
    "console",
    "error",
    "next_step",
    "do_not",
];

enum Fit {
    Omit,
    Value(Value),
}

fn fit_value(value: &Value, budget: usize, depth: usize) -> Fit {
    if budget < 2 {
        return Fit::Omit;
    }
    let owned;
    let value = if depth > 32 {
        owned = Value::String("[depth limit]".to_string());
        &owned
    } else {
        value
    };
    if encoded_size(value, depth) <= budget {
        return Fit::Value(value.clone());
    }
    match value {
        Value::String(s) => {
            let chars: Vec<char> = s.chars().collect();
            let mut low = 0usize;
            let mut high = chars.len().min(budget);
            while low < high {
                let middle = (low + high + 1) / 2;
                let candidate: String = chars[..middle].iter().collect::<String>() + "…";
                if encoded_size(&Value::String(candidate), 0) <= budget {
                    low = middle;
                } else {
                    high = middle - 1;
                }
            }
            let clipped: String = chars[..low].iter().collect::<String>() + "…";
            if encoded_size(&Value::String(clipped.clone()), 0) <= budget {
                Fit::Value(Value::String(clipped))
            } else {
                Fit::Value(Value::String(String::new()))
            }
        }
        Value::Object(map) => {
            let mut result = Map::new();
            let mut used = 4 + 2 * depth;
            let mut keys: Vec<&String> = PRIORITY
                .iter()
                .filter_map(|k| map.get_key_value(*k).map(|(key, _)| key))
                .collect();
            for key in map.keys() {
                if !PRIORITY.contains(&key.as_str()) {
                    keys.push(key);
                }
            }
            for key in keys {
                let mut overhead = 2 * (depth + 1) + if result.is_empty() { 0 } else { 2 };
                overhead += encoded_size(&Value::String(key.clone()), 0) + 2;
                if used + overhead >= budget {
                    continue;
                }
                let remaining = budget.saturating_sub(used + overhead);
                if remaining < 2 {
                    continue;
                }
                match fit_value(&map[key], remaining, depth + 1) {
                    Fit::Omit => continue,
                    Fit::Value(child) => {
                        let child_size = encoded_size(&child, depth + 1);
                        result.insert(key.clone(), child);
                        used += overhead + child_size;
                    }
                }
            }
            Fit::Value(Value::Object(result))
        }
        Value::Array(items) => {
            let mut result = Vec::new();
            let mut used = 4 + 2 * depth;
            for item in items {
                let overhead = 2 * (depth + 1) + if result.is_empty() { 0 } else { 2 };
                if used + overhead >= budget {
                    break;
                }
                let remaining = budget.saturating_sub(used + overhead);
                if remaining < 2 {
                    break;
                }
                match fit_value(item, remaining, depth + 1) {
                    Fit::Omit => break,
                    Fit::Value(child) => {
                        let child_size = encoded_size(&child, depth + 1);
                        result.push(child);
                        used += overhead + child_size;
                    }
                }
            }
            Fit::Value(Value::Array(result))
        }
        other => {
            if budget >= 4 {
                Fit::Value(Value::Null)
            } else {
                let _ = other;
                Fit::Omit
            }
        }
    }
}

/// Applies the response budget and adds the `response` metadata block.
/// Mirrors `limit_response` in `utils_responses.py`.
pub fn limit_response(
    result: Value,
    maximum: usize,
    requested: Option<&Value>,
    server_maximum: usize,
) -> Value {
    let maximum = maximum.clamp(MIN_RESPONSE_BYTES, HARD_RESPONSE_BYTES);
    let mut normalized = match serde_json::from_slice::<Value>(&encoded_pretty(&result)) {
        Ok(v) => v,
        Err(_) => json!({
            "status": "error",
            "tool": result.get("tool").cloned().unwrap_or(json!("unknown")),
            "error": {
                "code": "response_serialization_error",
                "message": "Tool result could not be safely serialized."
            }
        }),
    };
    let original_bytes = encoded_pretty(&normalized).len();
    let requested_value = match requested {
        Some(v) if !v.is_null() => v.clone(),
        _ => Value::Null,
    };
    let mut metadata = Map::new();
    metadata.insert("truncated".to_string(), Value::Bool(false));
    metadata.insert("requested_max_bytes".to_string(), requested_value);
    metadata.insert("effective_max_bytes".to_string(), json!(maximum));
    metadata.insert("server_max_bytes".to_string(), json!(server_maximum));
    metadata.insert("original_bytes".to_string(), json!(original_bytes));
    metadata.insert("returned_bytes".to_string(), json!(maximum));
    if let Some(obj) = normalized.as_object_mut() {
        obj.insert("response".to_string(), Value::Object(metadata.clone()));
    } else {
        normalized = json!({
            "value": normalized,
            "response": Value::Object(metadata.clone()),
        });
    }
    if encoded_size(&normalized, 0) > maximum {
        if let Some(obj) = normalized.as_object_mut() {
            if let Some(meta) = obj.get_mut("response").and_then(Value::as_object_mut) {
                meta.insert("truncated".to_string(), Value::Bool(true));
                meta.insert(
                    "hint".to_string(),
                    Value::String(
                        "Partial response. Increase response_max_bytes within server_max_bytes, or narrow/paginate the query. Never repeat a mutation; collect it with check_approval."
                            .to_string(),
                    ),
                );
            }
        }
        if let Fit::Value(fitted) = fit_value(&normalized, maximum, 0) {
            normalized = fitted;
        }
    }
    for _ in 0..4 {
        let size = encoded_size(&normalized, 0);
        let current = normalized
            .get("response")
            .and_then(|r| r.get("returned_bytes"))
            .and_then(Value::as_u64);
        if current == Some(size as u64) {
            break;
        }
        if let Some(meta) = normalized.get_mut("response").and_then(Value::as_object_mut) {
            meta.insert("returned_bytes".to_string(), json!(size));
        } else {
            break;
        }
    }
    normalized
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::embedded::mcp::test_support::{self, StubResponse, StubServer};

    fn setup_stub<F>(handler: F) -> StubServer
    where
        F: Fn(&test_support::StubRequest) -> StubResponse + Send + Sync + 'static,
    {
        let server = StubServer::start(handler);
        set_base_url_override(Some(server.base_url.clone()));
        token::remember_auth_token(test_support::fake_token());
        server
    }

    #[test]
    fn route_normalization_matches_reference() {
        assert_eq!(
            normalize_path("/channels/123456789012345678/messages/99999"),
            "/channels/:id/messages/:id"
        );
        assert_eq!(normalize_path("/reactions/%F0%9F%98%80/@me"), "/reactions/:encoded/@me");
        assert_eq!(
            route_key("get", "/channels/123456789012345678/messages"),
            "GET /channels/:id/messages"
        );
    }

    #[test]
    fn budget_resolution_and_metadata() {
        assert_eq!(resolve_budget(None, DEFAULT_RESPONSE_BYTES, HARD_RESPONSE_BYTES).unwrap(), DEFAULT_RESPONSE_BYTES);
        assert_eq!(resolve_budget(Some(&json!(2048)), DEFAULT_RESPONSE_BYTES, 4096).unwrap(), 2048);
        assert_eq!(resolve_budget(Some(&json!(999999)), DEFAULT_RESPONSE_BYTES, 4096).unwrap(), 4096);
        let err = resolve_budget(Some(&json!(512)), DEFAULT_RESPONSE_BYTES, HARD_RESPONSE_BYTES).unwrap_err();
        assert_eq!(err, "response_max_bytes must be an integer between 1024 and 16777216");
        assert!(resolve_budget(Some(&json!(true)), DEFAULT_RESPONSE_BYTES, HARD_RESPONSE_BYTES).is_err());
        assert!(resolve_budget(Some(&json!("2048")), DEFAULT_RESPONSE_BYTES, HARD_RESPONSE_BYTES).is_err());
    }

    #[test]
    fn small_response_is_not_truncated() {
        let result = json!({"status": "ok", "tool": "x", "endpoint": "e", "data": {"a": 1}});
        let limited = limit_response(result, 4096, Some(&json!(2048)), HARD_RESPONSE_BYTES);
        assert_eq!(limited["response"]["truncated"], false);
        assert_eq!(limited["response"]["requested_max_bytes"], 2048);
        assert_eq!(limited["response"]["effective_max_bytes"], 4096);
        assert_eq!(limited["status"], "ok");
        let actual = encoded_pretty(&limited).len() as u64;
        assert_eq!(limited["response"]["returned_bytes"], actual);
    }

    #[test]
    fn oversized_response_is_structurally_truncated() {
        let big: Vec<String> = (0..500).map(|i| format!("line-{i}-{}", "x".repeat(40))).collect();
        let result = json!({"status": "ok", "tool": "list_messages", "endpoint": "messages.list", "data": big});
        let limited = limit_response(result, 1024, None, HARD_RESPONSE_BYTES);
        assert_eq!(limited["response"]["truncated"], true);
        assert_eq!(limited["status"], "ok");
        assert!(limited["response"]["hint"].as_str().unwrap().contains("Partial response"));
        let actual = encoded_pretty(&limited).len();
        assert!(actual <= 1024, "limited size {actual} must fit 1024");
        assert_eq!(limited["response"]["returned_bytes"], actual as u64);
    }

    #[test]
    fn sends_headers_query_audit_reason_and_parses_success() {
        let _lock = test_support::global_lock();
        test_support::reset_http_globals();
        let server = setup_stub(|req| {
            if req.path() == "/users/@me" {
                StubResponse::json(200, json!({"id": "123456789012345678", "username": "tester"}))
            } else if req.path() == "/channels/123456789012345678/messages" && req.method == "POST" {
                StubResponse::json(201, json!({"id": "999999999999999999", "content": req.json_body()["content"]}))
            } else if req.path() == "/channels/123456789012345678/messages/999999999999999999" && req.method == "DELETE" {
                StubResponse { status: 204, headers: vec![], body: String::new() }
            } else if req.path() == "/raw" {
                StubResponse::text(200, "text/plain", "plain text result")
            } else if req.path() == "/broken-json" {
                StubResponse::text(200, "application/json", "{not json")
            } else {
                StubResponse::json(404, json!({"message": "missing"}))
            }
        });

        let me = send_discord(DiscordRequest {
            method: "GET",
            path: "/users/@me",
            query: vec![],
            body: None,
            audit_reason: None,
            idempotent: None,
        })
        .unwrap();
        assert_eq!(me["username"], "tester");

        let sent = send_discord(DiscordRequest {
            method: "POST",
            path: "/channels/123456789012345678/messages",
            query: vec![
                ("limit".to_string(), "50".to_string()),
                ("flag".to_string(), "true".to_string()),
                ("note".to_string(), "a b".to_string()),
            ],
            body: Some(json!({"content": "hello world"})),
            audit_reason: Some("moderation reason / test".to_string()),
            idempotent: None,
        })
        .unwrap();
        assert_eq!(sent["content"], "hello world");

        let deleted = send_discord(DiscordRequest {
            method: "DELETE",
            path: "/channels/123456789012345678/messages/999999999999999999",
            query: vec![],
            body: None,
            audit_reason: None,
            idempotent: None,
        })
        .unwrap();
        assert_eq!(deleted, json!({}));

        let raw = send_discord(DiscordRequest {
            method: "GET",
            path: "/raw",
            query: vec![],
            body: None,
            audit_reason: None,
            idempotent: None,
        })
        .unwrap();
        assert_eq!(raw, json!("plain text result"));

        let broken = send_discord(DiscordRequest {
            method: "GET",
            path: "/broken-json",
            query: vec![],
            body: None,
            audit_reason: None,
            idempotent: None,
        })
        .unwrap();
        assert_eq!(broken["raw"], "{not json");

        let recorded = server.recorded();
        assert_eq!(recorded.len(), 5);
        let me_req = &recorded[0];
        assert_eq!(me_req.method, "GET");
        assert_eq!(me_req.header("authorization"), Some(test_support::fake_token().as_str()));
        assert_eq!(me_req.header("accept"), Some("*/*"));
        assert_eq!(me_req.header("x-discord-locale"), Some("en-US"));
        assert_eq!(me_req.header("x-discord-timezone"), Some("Etc/UTC"));
        assert!(me_req.header("user-agent").unwrap().contains("Chrome/124"));
        assert!(!me_req.header("authorization").unwrap().starts_with("Bot "));
        let post_req = &recorded[1];
        assert_eq!(post_req.method, "POST");
        assert_eq!(post_req.query(), "limit=50&flag=true&note=a%20b");
        assert_eq!(post_req.header("content-type"), Some("application/json"));
        assert_eq!(post_req.header("x-audit-log-reason"), Some("moderation%20reason%20%2F%20test"));
        assert_eq!(post_req.json_body()["content"], "hello world");

        // Rate limiter observed the route bucket.
        test_support::restore_http_globals();
    }

    #[test]
    fn maps_http_errors_and_retries_per_reference_policy() {
        let _lock = test_support::global_lock();
        test_support::reset_http_globals();
        let rl_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let rl_clone = std::sync::Arc::clone(&rl_calls);
        let global_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let global_clone = std::sync::Arc::clone(&global_calls);
        let server_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let server_clone = std::sync::Arc::clone(&server_calls);
        let server = setup_stub(move |req| {
            match req.path() {
                "/unauthorized" => StubResponse::json(401, json!({"message": "401: Unauthorized", "code": 0})),
                "/forbidden" => StubResponse::json(403, json!({"message": "Missing Permissions", "code": 50013})),
                "/forbidden-html" => StubResponse::text(403, "text/html", "<html>blocked</html>"),
                "/not-found" => StubResponse::json(404, json!({"message": "Unknown Channel", "code": 10003})),
                "/bad-request" => StubResponse::json(400, json!({"message": "Invalid Form Body", "code": 50035, "errors": {"content": {"_errors": [{"code": "BASE_TYPE_MAX_LENGTH"}]}}})),
                "/rate-limit" => {
                    let n = rl_clone.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    if n == 0 {
                        StubResponse::json(429, json!({"message": "rate limited", "retry_after": 0.0}))
                            .with_header("X-RateLimit-Bucket", "abc123")
                            .with_header("X-RateLimit-Remaining", "0")
                            .with_header("X-RateLimit-Limit", "5")
                            .with_header("X-RateLimit-Reset", "1")
                    } else {
                        StubResponse::json(200, json!({"ok": true}))
                    }
                }
                "/rate-limit-global" => {
                    let n = global_clone.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    if n <= 1 {
                        StubResponse::json(429, json!({"message": "global", "retry_after": 0.0}))
                            .with_header("X-RateLimit-Global", "true")
                    } else {
                        StubResponse::json(200, json!({"ok": true}))
                    }
                }
                "/rate-limit-exhausted" => {
                    StubResponse::json(429, json!({"message": "too many", "retry_after": 0.0}))
                        .with_header("Retry-After", "0")
                }
                "/server-error" => {
                    let n = server_clone.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    if n < 2 {
                        StubResponse::json(503, json!({"message": "unavailable"}))
                    } else {
                        StubResponse::json(200, json!({"recovered": true}))
                    }
                }
                "/server-error-exhausted" => StubResponse::json(500, json!({"message": "boom"})),
                _ => StubResponse::json(404, json!({"message": "missing"})),
            }
        });

        let req = |method: &'static str, path: &'static str| DiscordRequest {
            method,
            path,
            query: vec![],
            body: None,
            audit_reason: None,
            idempotent: None,
        };

        // 401 never retried, mapped to discord_unauthorized.
        let err = send_discord(req("GET", "/unauthorized")).unwrap_err();
        assert_eq!(err.code, "discord_unauthorized");
        assert_eq!(err.http_status, Some(401));
        assert!(!err.retryable);
        assert_eq!(server.recorded().iter().filter(|r| r.path() == "/unauthorized").count(), 1);

        // 403 JSON and HTML.
        let err = send_discord(req("GET", "/forbidden")).unwrap_err();
        assert_eq!(err.code, "discord_forbidden");
        assert!(err.message.contains("Missing Permissions"));
        assert_eq!(err.to_json()["details"]["discord_code"], 50013);
        let err = send_discord(req("GET", "/forbidden-html")).unwrap_err();
        assert_eq!(err.code, "discord_forbidden");
        assert!(err.message.contains("HTML 403"));
        assert!(err.message.contains("will not attempt to bypass"));

        // 404.
        let err = send_discord(req("GET", "/not-found")).unwrap_err();
        assert_eq!(err.code, "discord_not_found");
        assert!(err.message.contains("Unknown Channel"));

        // 400 rejected payload with details.
        let err = send_discord(req("POST", "/bad-request")).unwrap_err();
        assert_eq!(err.code, "discord_rejected_payload");
        assert_eq!(err.http_status, Some(400));
        assert!(err.to_json()["details"]["errors"]["content"].is_object());

        // 429 retries once and succeeds; bucket observed.
        let ok = send_discord(req("GET", "/rate-limit")).unwrap();
        assert_eq!(ok["ok"], true);
        assert_eq!(server.recorded().iter().filter(|r| r.path() == "/rate-limit").count(), 2);

        // 429 global retries.
        let ok = send_discord(req("GET", "/rate-limit-global")).unwrap();
        assert_eq!(ok["ok"], true);

        // 429 exhausted -> discord_rate_limited with retry_after.
        let err = send_discord(req("GET", "/rate-limit-exhausted")).unwrap_err();
        assert_eq!(err.code, "discord_rate_limited");
        assert!(err.retryable);
        assert!(err.retry_after.is_some());
        assert_eq!(server.recorded().iter().filter(|r| r.path() == "/rate-limit-exhausted").count(), 1 + MAX_RATE_LIMIT_RETRIES as usize);

        // 503 retried until success.
        let ok = send_discord(req("GET", "/server-error")).unwrap();
        assert_eq!(ok["recovered"], true);
        assert_eq!(server.recorded().iter().filter(|r| r.path() == "/server-error").count(), 3);

        // 500 exhausted -> discord_server_error.
        let err = send_discord(req("GET", "/server-error-exhausted")).unwrap_err();
        assert_eq!(err.code, "discord_server_error");
        assert!(err.retryable);
        assert_eq!(err.http_status, Some(500));
        let exhausted: Vec<String> = server
            .recorded()
            .iter()
            .filter(|r| r.path() == "/server-error-exhausted")
            .map(|r| format!("{} {} {}", r.method, r.target, r.body))
            .collect();
        assert_eq!(exhausted.len(), 1 + MAX_RETRIES as usize, "{exhausted:?}");

        test_support::restore_http_globals();
    }

    #[test]
    fn network_errors_retry_only_idempotent_methods_and_missing_token_fails_closed() {
        let _lock = test_support::global_lock();
        test_support::reset_http_globals();
        // Point at a loopback listener that accepts and immediately drops the
        // connection (fast transport failure, no SYN timeout).
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stop_clone = std::sync::Arc::clone(&stop);
        let dropper = std::thread::spawn(move || {
            while !stop_clone.load(std::sync::atomic::Ordering::Acquire) {
                match listener.accept() {
                    Ok((stream, _)) => drop(stream),
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        set_base_url_override(Some(format!("http://127.0.0.1:{port}")));

        // No token yet -> config_error before any network attempt.
        let err = send_discord(DiscordRequest {
            method: "GET",
            path: "/users/@me",
            query: vec![],
            body: None,
            audit_reason: None,
            idempotent: None,
        })
        .unwrap_err();
        assert_eq!(err.code, "config_error");

        token::remember_auth_token(test_support::fake_token());
        let err = send_discord(DiscordRequest {
            method: "GET",
            path: "/users/@me",
            query: vec![],
            body: None,
            audit_reason: None,
            idempotent: None,
        })
        .unwrap_err();
        assert_eq!(err.code, "discord_network_error");
        assert!(err.retryable);

        // Non-idempotent POST is not retried (transport fails immediately).
        let err = send_discord(DiscordRequest {
            method: "POST",
            path: "/channels/123456789012345678/messages",
            query: vec![],
            body: Some(json!({"content": "x"})),
            audit_reason: None,
            idempotent: None,
        })
        .unwrap_err();
        assert_eq!(err.code, "discord_network_error");
        assert!(err.message.contains("may already have been applied"));

        stop.store(true, std::sync::atomic::Ordering::Release);
        let _ = dropper.join();
        test_support::restore_http_globals();
    }
}
