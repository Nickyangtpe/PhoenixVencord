//! Secret scrubbing for audit records, approval results and error payloads.
//!
//! Mirrors the reference `utils/redact.py` rules without a regex crate:
//! - registered secrets (the in-memory Discord token) are replaced verbatim;
//! - `Authorization` / `Proxy-Authorization` headers are masked;
//! - Discord token shapes (`xxx.yyy.zzz`, optional `mfa.` prefix) are masked;
//! - `password|token|cookie|secret|...` `key=value` pairs are masked.

use serde_json::Value;
use std::sync::{Mutex, OnceLock};

pub const REDACTED: &str = "[REDACTED]";

static REGISTERED: OnceLock<Mutex<Vec<String>>> = OnceLock::new();

fn registered() -> &'static Mutex<Vec<String>> {
    REGISTERED.get_or_init(|| Mutex::new(Vec::new()))
}

/// Remember a secret so every redaction pass scrubs it verbatim.
pub fn register_secret(value: &str) {
    if value.len() < 8 {
        return;
    }
    if let Ok(mut list) = registered().lock() {
        if !list.iter().any(|s| s == value) {
            list.push(value.to_string());
        }
    }
}

#[cfg(test)]
pub fn clear_registered_secrets() {
    if let Ok(mut list) = registered().lock() {
        list.clear();
    }
}

pub fn redact(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let mut out = text.to_string();
    let secrets: Vec<String> = registered()
        .lock()
        .map(|l| l.clone())
        .unwrap_or_default();
    for secret in secrets {
        if !secret.is_empty() && out.contains(&secret) {
            out = out.replace(&secret, REDACTED);
        }
    }
    out = mask_auth_headers(&out);
    out = mask_token_shapes(&out);
    out = mask_sensitive_keys(&out);
    out
}

/// Backwards-compatible name used by the settings page and earlier tests.
pub fn redact_secrets(input: &str) -> String {
    redact(input)
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn starts_with_ci(hay: &[u8], at: usize, needle: &str) -> bool {
    let n = needle.as_bytes();
    if at + n.len() > hay.len() {
        return false;
    }
    hay[at..at + n.len()]
        .iter()
        .zip(n)
        .all(|(a, b)| a.eq_ignore_ascii_case(b))
}

fn skip_ws(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

fn mask_auth_headers(input: &str) -> String {
    const NAMES: [&str; 2] = ["proxy-authorization", "authorization"];
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    let mut copied = 0;
    while i < bytes.len() {
        if is_word_byte(bytes[i]) && (i == 0 || !is_word_byte(bytes[i - 1])) {
            let mut matched: Option<(&str, usize)> = None;
            for name in NAMES {
                if starts_with_ci(bytes, i, name) {
                    let end = i + name.len();
                    if end < bytes.len() && is_word_byte(bytes[end]) {
                        continue;
                    }
                    matched = Some((name, end));
                    break;
                }
            }
            if let Some((name, end)) = matched {
                let mut j = skip_ws(bytes, end);
                if j < bytes.len() && (bytes[j] == b':' || bytes[j] == b'=') {
                    j = skip_ws(bytes, j + 1);
                    let val_start = j;
                    // Mask an optional scheme word (`Bearer`, `Bot`, `Basic`)
                    // together with the following credential token.
                    let mut token_end = j;
                    while token_end < bytes.len() && !bytes[token_end].is_ascii_whitespace() {
                        token_end += 1;
                    }
                    if token_end < bytes.len() {
                        let token = &input[val_start..token_end];
                        if token.eq_ignore_ascii_case("bearer")
                            || token.eq_ignore_ascii_case("bot")
                            || token.eq_ignore_ascii_case("basic")
                        {
                            let next_start = skip_ws(bytes, token_end);
                            let mut next_end = next_start;
                            while next_end < bytes.len() && !bytes[next_end].is_ascii_whitespace() {
                                next_end += 1;
                            }
                            token_end = next_end;
                        }
                    }
                    if token_end > val_start {
                        out.push_str(&input[copied..i]);
                        out.push_str(&input[i..i + name.len()]);
                        out.push_str(": ");
                        out.push_str(REDACTED);
                        copied = token_end;
                        i = token_end;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    out.push_str(&input[copied..]);
    out
}

fn chunk_len(bytes: &[u8], start: usize) -> usize {
    let mut j = start;
    while j < bytes.len()
        && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_' || bytes[j] == b'-')
    {
        j += 1;
    }
    j - start
}

fn mask_token_shapes(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    let mut copied = 0;
    while i < bytes.len() {
        if (i == 0 || !is_word_byte(bytes[i - 1])) && bytes[i].is_ascii_alphanumeric() {
            let mut start = i;
            let mut j = i;
            if starts_with_ci(bytes, i, "mfa.") {
                start = i;
                j = i + 4;
            }
            let c1 = chunk_len(bytes, j);
            if c1 >= 20 {
                let p1 = j + c1;
                if p1 < bytes.len() && bytes[p1] == b'.' {
                    let c2 = chunk_len(bytes, p1 + 1);
                    if c2 >= 5 {
                        let p2 = p1 + 1 + c2;
                        if p2 < bytes.len() && bytes[p2] == b'.' {
                            let c3 = chunk_len(bytes, p2 + 1);
                            let end = p2 + 1 + c3;
                            if c3 >= 20 && (end >= bytes.len() || !is_word_byte(bytes[end])) {
                                out.push_str(&input[copied..start]);
                                out.push_str(REDACTED);
                                copied = end;
                                i = end;
                                continue;
                            }
                        }
                    }
                }
            }
        }
        i += 1;
    }
    out.push_str(&input[copied..]);
    out
}

fn mask_sensitive_keys(input: &str) -> String {
    const KEYS: [&str; 8] = [
        "password",
        "passwd",
        "secret",
        "token",
        "cookie",
        "authorization",
        "session_id",
        "mfa_code",
    ];
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    let mut copied = 0;
    while i < bytes.len() {
        if is_word_byte(bytes[i]) && (i == 0 || !is_word_byte(bytes[i - 1])) {
            let mut matched: Option<(&str, usize)> = None;
            for key in KEYS {
                if starts_with_ci(bytes, i, key) {
                    let end = i + key.len();
                    if end < bytes.len() && is_word_byte(bytes[end]) {
                        continue;
                    }
                    matched = Some((key, end));
                    break;
                }
            }
            if let Some((key, end)) = matched {
                let mut j = skip_ws(bytes, end);
                if j < bytes.len() && (bytes[j] == b':' || bytes[j] == b'=') {
                    j = skip_ws(bytes, j + 1);
                    let value_end = if j < bytes.len() && (bytes[j] == b'"' || bytes[j] == b'\'') {
                        let quote = bytes[j];
                        match bytes[j + 1..].iter().position(|&b| b == quote) {
                            Some(pos) => Some(j + 1 + pos + 1),
                            None => None,
                        }
                    } else {
                        None
                    };
                    let value_end = value_end.unwrap_or_else(|| {
                        let mut k = j;
                        while k < bytes.len() && !bytes[k].is_ascii_whitespace() {
                            k += 1;
                        }
                        k
                    });
                    if value_end > j {
                        out.push_str(&input[copied..i]);
                        out.push_str(&input[i..i + key.len()]);
                        out.push('=');
                        out.push_str(REDACTED);
                        copied = value_end;
                        i = value_end;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    out.push_str(&input[copied..]);
    out
}

/// Recursively scrub strings inside JSON-like values (depth limit 12).
pub fn redact_value(value: &Value) -> Value {
    redact_value_depth(value, 0)
}

fn redact_value_depth(value: &Value, depth: usize) -> Value {
    if depth > 12 {
        return Value::String(REDACTED.to_string());
    }
    match value {
        Value::String(s) => Value::String(redact(s)),
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (key, item) in map {
                let normalized = key.to_ascii_lowercase().replace('-', "_");
                if matches!(
                    normalized.as_str(),
                    "token" | "authorization" | "password" | "secret" | "cookie"
                ) || normalized.ends_with("_token")
                    || normalized.ends_with("_secret")
                {
                    out.insert(key.clone(), Value::String(REDACTED.to_string()));
                } else {
                    out.insert(key.clone(), redact_value_depth(item, depth + 1));
                }
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| redact_value_depth(item, depth + 1))
                .collect(),
        ),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn masks_headers_tokens_and_key_values() {
        assert_eq!(redact("Authorization: secret123"), "Authorization=[REDACTED]");
        assert_eq!(redact("Authorization: Bearer supersecretvalue"), "Authorization=[REDACTED]");
        assert_eq!(redact("Cookie=abc"), "Cookie=[REDACTED]");
        assert_eq!(redact("tool=send_message"), "tool=send_message");
        assert_eq!(redact("token: abc"), "token=[REDACTED]");
        assert_eq!(redact(r#"password="hunter2" rest"#), "password=[REDACTED] rest");
        assert_eq!(
            redact("Proxy-Authorization: Basic zzz"),
            "Proxy-Authorization=[REDACTED]"
        );
        assert_eq!(redact(r#"{"token":"abc"}"#), r#"{"token":"abc"}"#);
    }

    #[test]
    fn masks_discord_token_shape_and_registered_secret() {
        let fake = "AAAAAAAAAAAAAAAAAAAAAAAA.BBBBBB.CCCCCCCCCCCCCCCCCCCCCCCC";
        assert_eq!(redact(&format!("got {fake} end")), "got [REDACTED] end");
        let secret = "registered-secret-value";
        register_secret(secret);
        assert_eq!(redact(&format!("x={secret}")), "x=[REDACTED]");
    }

    #[test]
    fn redacts_sensitive_json_keys_recursively() {
        let v = json!({
            "authorization": "Bearer x",
            "access_token": "abc",
            "nested": {"password": "p", "ok": "keep"},
            "list": [{"secret": "s"}, "Authorization: z"]
        });
        let r = redact_value(&v);
        assert_eq!(r["authorization"], "[REDACTED]");
        assert_eq!(r["access_token"], "[REDACTED]");
        assert_eq!(r["nested"]["password"], "[REDACTED]");
        assert_eq!(r["nested"]["ok"], "keep");
        assert_eq!(r["list"][0]["secret"], "[REDACTED]");
        assert_eq!(r["list"][1], "Authorization=[REDACTED]");
    }
}
