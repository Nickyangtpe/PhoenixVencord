//! Append-only JSONL audit log for MCP approval decisions and executions.
//!
//! Mirrors the reference `security/audit.py`: entries are flat JSON objects
//! `{ts, event, ...fields}`, rotated at 5 MiB, and every value passes through
//! redaction. The file lives next to `mcp-settings.json` under
//! `%LOCALAPPDATA%\PhoenixVencord\mcp-audit.jsonl` (overridable in tests).

use super::redact;
use super::sha256;
use serde_json::{json, Map, Value};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

const MAX_AUDIT_FILE_BYTES: u64 = 5 * 1024 * 1024;
const MAX_PREVIEW_CHARS: usize = 600;

static DIR_OVERRIDE: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();
static FILE_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
static AUDIT_TX: OnceLock<std::sync::mpsc::SyncSender<AuditCmd>> = OnceLock::new();
static AUDIT_DROPPED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

enum AuditCmd {
    Write { path: PathBuf, line: String },
    Flush(std::sync::mpsc::SyncSender<()>),
}

fn audit_writer_tx() -> &'static std::sync::mpsc::SyncSender<AuditCmd> {
    AUDIT_TX.get_or_init(|| {
        const AUDIT_QUEUE_CAP: usize = 1024;
        let (tx, rx) = std::sync::mpsc::sync_channel::<AuditCmd>(AUDIT_QUEUE_CAP);
        let _ = std::thread::Builder::new()
            .name("pv-mcp-audit-writer".into())
            .spawn(move || loop {
                match rx.recv() {
                    Ok(AuditCmd::Write { path, line }) => {
                        write_audit_line(&path, &line);
                    }
                    Ok(AuditCmd::Flush(ack)) => {
                        let _ = ack.send(());
                    }
                    Err(_) => break,
                }
            });
        tx
    })
}

fn write_audit_line(path: &PathBuf, line: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _guard = file_lock().lock();
    if let Ok(meta) = std::fs::metadata(path) {
        if meta.len() > MAX_AUDIT_FILE_BYTES {
            let backup = PathBuf::from(format!("{}.1", path.display()));
            let _ = std::fs::remove_file(&backup);
            let _ = std::fs::rename(path, &backup);
        }
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = file.write_all(line.as_bytes());
    }
}

/// Waits until all previously queued async audit writes have completed.
pub fn flush() {
    if let Some(tx) = AUDIT_TX.get() {
        let (ack_tx, ack_rx) = std::sync::mpsc::sync_channel(1);
        if tx.send(AuditCmd::Flush(ack_tx)).is_ok() {
            let _ = ack_rx.recv();
        }
    }
}

/// Total number of async audit lines dropped because the bounded queue was full.
#[allow(dead_code)]
pub fn dropped_count() -> u64 {
    AUDIT_DROPPED.load(std::sync::atomic::Ordering::Relaxed)
}

fn dir_override() -> &'static Mutex<Option<PathBuf>> {
    DIR_OVERRIDE.get_or_init(|| Mutex::new(None))
}

fn file_lock() -> &'static Mutex<()> {
    FILE_LOCK.get_or_init(|| Mutex::new(()))
}

/// Test hook: redirect the audit file to another directory (`None` restores).
pub fn set_audit_dir_override(dir: Option<PathBuf>) {
    if let Ok(mut guard) = dir_override().lock() {
        *guard = dir;
    }
}

pub fn audit_path() -> PathBuf {
    if let Some(dir) = dir_override().lock().ok().and_then(|g| g.clone()) {
        return dir.join("mcp-audit.jsonl");
    }
    crate::settings_dir().join("mcp-audit.jsonl")
}

/// UTC `YYYY-MM-DDTHH:MM:SSZ` (reference uses `time.strftime` with `Z`).
pub fn ts_z(secs: u64) -> String {
    let iso = sha256::iso_utc(secs);
    iso.replacen("+00:00", "Z", 1)
}

/// Redacted, length-capped preview of tool arguments for `approval_requested`
/// audit entries (mirrors `AuditLogger._preview`).
pub fn preview_args(args: &Value) -> Value {
    let Some(map) = args.as_object() else {
        return Value::Null;
    };
    let mut out = Map::new();
    for (key, value) in map {
        let mut text = match value {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        if text.chars().count() > MAX_PREVIEW_CHARS {
            text = text.chars().take(MAX_PREVIEW_CHARS).collect::<String>() + "...(truncated)";
        }
        out.insert(key.clone(), Value::String(text));
    }
    redact::redact_value(&Value::Object(out))
}

/// Formats one redacted entry `{ts, event, ...fields}` (sorted keys, compact UTF-8 JSONL).
fn format_audit_line(event: &str, fields: &Map<String, Value>) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut entry = Map::new();
    entry.insert("ts".to_string(), json!(ts_z(now)));
    entry.insert("event".to_string(), json!(event));
    for (k, v) in fields {
        entry.insert(k.clone(), redact::redact_value(v));
    }
    let mut line = String::new();
    let mut keys: Vec<&String> = entry.keys().collect();
    keys.sort();
    line.push('{');
    for (i, k) in keys.iter().enumerate() {
        if i > 0 {
            line.push(',');
        }
        line.push_str(&serde_json::to_string(k).unwrap_or_else(|_| "\"\"".to_string()));
        line.push(':');
        line.push_str(&serde_json::to_string(&entry[*k]).unwrap_or_else(|_| "null".to_string()));
    }
    line.push_str("}\n");
    line
}

/// Appends one redacted entry `{ts, event, ...fields}` synchronously to the JSONL file.
pub fn append(event: &str, fields: &Map<String, Value>) {
    let path = audit_path();
    let line = format_audit_line(event, fields);
    write_audit_line(&path, &line);
}

/// Enqueues one redacted entry for asynchronous writing on the bounded audit
/// writer thread so callers holding `McpState` never block on disk I/O.
pub fn append_async(event: &str, fields: &Map<String, Value>) {
    let path = audit_path();
    let line = format_audit_line(event, fields);
    if audit_writer_tx().try_send(AuditCmd::Write { path, line }).is_err() {
        AUDIT_DROPPED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Removes the durable audit file (used by the "Clear Audit Log" button).
pub fn clear() -> std::io::Result<()> {
    flush();
    let _guard = file_lock().lock();
    match std::fs::remove_file(audit_path()) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

/// Returns up to `limit` most recent entries in chronological order (oldest
/// first, newest last, matching `AuditLogger.tail`).
pub fn tail(limit: usize) -> Vec<Value> {
    flush();
    let path = audit_path();
    let limit = limit.clamp(1, 500);
    let text = {
        use std::io::{Read, Seek, SeekFrom};
        let _guard = file_lock().lock();
        let Ok(mut file) = std::fs::File::open(&path) else {
            return Vec::new();
        };
        let Ok(meta) = file.metadata() else {
            return Vec::new();
        };
        // Read only the tail window so large JSONL files do not trigger full-file
        // reads and JSON parsing on every MCP tab redraw.
        let file_len = meta.len();
        let max_tail_bytes: u64 = (limit as u64).saturating_mul(2048).clamp(64 * 1024, 512 * 1024);
        let skip_first_partial = file_len > max_tail_bytes;
        let start = file_len.saturating_sub(max_tail_bytes);
        if file.seek(SeekFrom::Start(start)).is_err() {
            return Vec::new();
        }
        let mut buf = Vec::with_capacity((file_len - start) as usize);
        if file.read_to_end(&mut buf).is_err() {
            return Vec::new();
        }
        let raw = String::from_utf8_lossy(&buf).into_owned();
        if skip_first_partial {
            raw.find('\n').map(|i| raw[i + 1..].to_string()).unwrap_or_default()
        } else {
            raw
        }
    };
    let mut rows: Vec<Value> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect();
    if rows.len() > limit {
        rows.drain(0..rows.len() - limit);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_redacts_and_tails_jsonl() {
        let _lock = super::super::test_support::global_lock();
        let dir = std::env::temp_dir().join(format!(
            "pv-mcp-audit-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        set_audit_dir_override(Some(dir.clone()));
        let mut f1 = Map::new();
        f1.insert("approval_id".to_string(), json!("ap_test"));
        f1.insert(
            "note".to_string(),
            json!("Authorization: Bearer supersecretvalue"),
        );
        append("approval_requested", &f1);
        let mut f2 = Map::new();
        f2.insert("approval_id".to_string(), json!("ap_test"));
        f2.insert("tool".to_string(), json!("send_message"));
        append("approval_granted", &f2);
        let rows = tail(10);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["event"], "approval_requested");
        assert_eq!(rows[0]["approval_id"], "ap_test");
        assert!(!rows[0]["note"].as_str().unwrap().contains("supersecretvalue"));
        assert!(rows[0]["note"].as_str().unwrap().contains("[REDACTED]"));
        assert_eq!(rows[1]["event"], "approval_granted");
        assert_eq!(rows[1]["tool"], "send_message");
        assert!(rows[0]["ts"].as_str().unwrap().ends_with('Z'));
        // Chronological order preserved (oldest first).
        assert_eq!(tail(1)[0]["event"], "approval_granted");
        let raw = std::fs::read_to_string(audit_path()).unwrap();
        assert!(!raw.contains("supersecretvalue"));
        set_audit_dir_override(None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn preview_args_redacts_and_truncates() {
        let long = "a".repeat(700);
        let preview = preview_args(&json!({
            "content": long,
            "token": "raw-secret",
            "nested": {"password": "p"}
        }));
        assert!(preview["content"].as_str().unwrap().ends_with("...(truncated)"));
        assert_eq!(preview["content"].as_str().unwrap().chars().count(), 600 + 14);
        assert_eq!(preview["token"], "[REDACTED]");
        assert!(preview["nested"].is_string());
    }
}
