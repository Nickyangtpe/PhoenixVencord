//! In-memory Discord user token cache captured from the client's own HTTP
//! request object. The token is **never** logged, persisted, or included in
//! any tool result; only its `sha256:<first 12 hex>` fingerprint is exposed.

use super::redact;
use super::sha256;
use serde_json::Value;
use std::sync::{Mutex, OnceLock};

static AUTH_TOKEN: OnceLock<Mutex<Option<String>>> = OnceLock::new();
static SUPER_PROPS: OnceLock<Mutex<Option<String>>> = OnceLock::new();
static IDENTITY: OnceLock<Mutex<Option<Value>>> = OnceLock::new();

fn super_props_cache() -> &'static Mutex<Option<String>> {
    SUPER_PROPS.get_or_init(|| Mutex::new(None))
}

#[allow(dead_code)]
pub fn remember_super_properties(value: String) {
    let trimmed = value.trim().to_string();
    if trimmed.is_empty() {
        return;
    }
    if let Ok(mut guard) = super_props_cache().lock() {
        *guard = Some(trimmed);
    }
}

pub fn current_super_properties() -> Option<String> {
    super_props_cache().lock().ok().and_then(|g| g.clone())
}

fn cache() -> &'static Mutex<Option<String>> {
    AUTH_TOKEN.get_or_init(|| Mutex::new(None))
}

fn identity_cache() -> &'static Mutex<Option<Value>> {
    IDENTITY.get_or_init(|| Mutex::new(None))
}

/// Validates the shape of a Discord user token without logging it.
///
/// Observed shape on Phoenix 2.0.101989: three dot-separated base64url-ish
/// chunks (first chunk base64url-decodes to ASCII digits), optional `mfa.`
/// prefix. Reference regex: `(?:mfa\.)?[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{5,}\.[A-Za-z0-9_-]{20,}`.
pub fn looks_like_discord_token(value: &str) -> bool {
    let value = value.trim();
    if value.len() < 40 || value.len() > 200 {
        return false;
    }
    if !value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return false;
    }
    let body = value.strip_prefix("mfa.").unwrap_or(value);
    let parts: Vec<&str> = body.split('.').collect();
    if parts.len() != 3 {
        return false;
    }
    let (p1, p2, p3) = (parts[0], parts[1], parts[2]);
    if p1.len() < 20 || p2.len() < 5 || p3.len() < 20 {
        return false;
    }
    // First segment is a base64url-encoded user id: decoded bytes are digits.
    match sha256::base64url_decode(p1) {
        Some(decoded) if !decoded.is_empty() && decoded.iter().all(|b| b.is_ascii_digit()) => true,
        _ => false,
    }
}

/// Stores a captured token in memory only (never persisted or logged).
pub fn remember_auth_token(token: String) {
    let trimmed = token.trim().to_string();
    if !looks_like_discord_token(&trimmed) {
        return;
    }
    redact::register_secret(&trimmed);
    if let Ok(mut guard) = cache().lock() {
        let changed = guard.as_deref() != Some(trimmed.as_str());
        if changed {
            let fp = sha256::prefixed_digest_12(trimmed.as_bytes());
            let len = trimmed.len();
            *guard = Some(trimmed);
            drop(guard);
            crate::abi_log(format!("[auth] captured token len={len} fp={fp}"));
        }
    }
}

pub fn current_auth_token() -> Option<String> {
    cache().lock().ok().and_then(|g| g.clone())
}

pub fn token_configured() -> bool {
    current_auth_token().is_some()
}

/// `sha256:<first 12 hex>` of the raw token, or `None` when no token is cached.
pub fn token_fingerprint() -> Option<String> {
    current_auth_token().map(|t| sha256::prefixed_digest_12(t.as_bytes()))
}

pub fn token_source() -> &'static str {
    "discord_client_memory"
}

pub fn clear_auth_token() {
    if let Ok(mut guard) = cache().lock() {
        *guard = None;
    }
    if let Ok(mut guard) = identity_cache().lock() {
        *guard = None;
    }
}

pub fn remember_identity(user: &Value) {
    if let Some(obj) = user.as_object() {
        if let Some(id) = obj.get("id").and_then(Value::as_str) {
            let mut out = serde_json::Map::new();
            out.insert("user_id".to_string(), Value::String(id.to_string()));
            if let Some(name) = obj.get("username").and_then(Value::as_str) {
                out.insert("username".to_string(), Value::String(name.to_string()));
            }
            if let Some(global) = obj.get("global_name").and_then(Value::as_str) {
                out.insert("global_name".to_string(), Value::String(global.to_string()));
            }
            if let Ok(mut guard) = identity_cache().lock() {
                *guard = Some(Value::Object(out));
            }
        }
    }
}

pub fn identity_snapshot() -> Option<Value> {
    identity_cache().lock().ok().and_then(|g| g.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_token() -> String {
        // user id 123456789012345678 -> base64url of its decimal bytes, then
        // arbitrary base64url chunks of the required minimum length.
        let first = sha256::base64url(b"123456789012345678");
        format!("{first}.abcdef.{}{}", "C".repeat(20), "d".repeat(16))
    }

    #[test]
    fn validates_token_shape() {
        let token = fake_token();
        assert!(looks_like_discord_token(&token));
        assert!(!looks_like_discord_token("short"));
        assert!(!looks_like_discord_token(
            "AAAAAAAAAAAAAAAAAAAAAAAA.BBBBBB.CCCCCCCCCCCCCCCCCCCCCCCC"
        ));
        assert!(!looks_like_discord_token(&format!("{token} extra")));
        assert!(looks_like_discord_token(&format!("mfa.{token}")));
    }

    #[test]
    fn fingerprint_hides_token_and_cache_is_memory_only() {
        let _lock = crate::embedded::mcp::test_support::global_lock();
        clear_auth_token();
        assert!(!token_configured());
        assert!(token_fingerprint().is_none());
        let token = fake_token();
        remember_auth_token(token.clone());
        assert!(token_configured());
        let fp = token_fingerprint().unwrap();
        assert!(fp.starts_with("sha256:"));
        assert_eq!(fp.len(), "sha256:".len() + 12);
        assert!(!fp.contains(&token));
        assert_eq!(current_auth_token().unwrap(), token);
        clear_auth_token();
        crate::embedded::mcp::redact::clear_registered_secrets();
    }
}
