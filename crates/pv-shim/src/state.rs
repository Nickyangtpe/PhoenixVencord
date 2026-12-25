//! Auto-inject state persistence (`auto-inject.json`).

use crate::{write_atomic, BACKUP_FILENAME, STATE_FILENAME};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn state_path(bundle_dir: &Path) -> PathBuf {
    bundle_dir.join(STATE_FILENAME)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ShimRecord {
    pub(crate) version: String,
    pub(crate) official_sha256: String,
    pub(crate) official_size: u64,
    pub(crate) shim_sha256: String,
}

fn shim_records_to_json(records: &[ShimRecord]) -> Value {
    Value::Array(
        records
            .iter()
            .map(|r| {
                serde_json::json!({
                    "version": r.version,
                    "official_sha256": r.official_sha256,
                    "official_size": r.official_size,
                    "shim_sha256": r.shim_sha256,
                })
            })
            .collect(),
    )
}

fn parse_shim_records(value: &Value, key: &str) -> Vec<ShimRecord> {
    let mut out = Vec::new();
    let Some(items) = value.get(key).and_then(Value::as_array) else {
        return out;
    };
    for item in items {
        let Some(version) = item.get("version").and_then(Value::as_str) else {
            continue;
        };
        let Some(official_sha256) = item.get("official_sha256").and_then(Value::as_str) else {
            continue;
        };
        out.push(ShimRecord {
            version: version.to_string(),
            official_sha256: official_sha256.to_ascii_lowercase(),
            official_size: item
                .get("official_size")
                .and_then(Value::as_u64)
                .unwrap_or(0),
            shim_sha256: item
                .get("shim_sha256")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_ascii_lowercase(),
        });
    }
    out
}

pub(crate) fn write_state(
    discord_dir: &Path,
    bundle_dir: &Path,
    official_sha256: &str,
    official_size: u64,
    shim_sha256: &str,
    shim_size: u64,
    update: Option<&ShimRecord>,
    phoenix: &[ShimRecord],
    app: &[ShimRecord],
) -> Result<(), String> {
    let update_json = update.map(|r| {
        serde_json::json!({
            "version": r.version,
            "official_sha256": r.official_sha256,
            "official_size": r.official_size,
            "shim_sha256": r.shim_sha256,
        })
    });
    let value = serde_json::json!({
        "scheme": 1,
        "discord_dir": discord_dir.to_string_lossy(),
        "backup": BACKUP_FILENAME,
        "official_sha256": official_sha256,
        "official_size": official_size,
        "shim_sha256": shim_sha256,
        "shim_size": shim_size,
        "update": update_json,
        "phoenix": shim_records_to_json(phoenix),
        "app": shim_records_to_json(app),
    });
    let bytes = serde_json::to_vec_pretty(&value).map_err(|e| format!("encode state: {e}"))?;
    write_atomic(&state_path(bundle_dir), &bytes)
}

pub(crate) struct AutoState {
    pub(crate) discord_dir: PathBuf,
    pub(crate) official_sha256: String,
    #[allow(dead_code)]
    pub(crate) official_size: u64,
    #[allow(dead_code)]
    pub(crate) shim_sha256: String,
    #[allow(dead_code)]
    pub(crate) shim_size: u64,
    pub(crate) update: Option<ShimRecord>,
    pub(crate) phoenix: Vec<ShimRecord>,
    pub(crate) app: Vec<ShimRecord>,
}

pub(crate) fn read_state(bundle_dir: &Path) -> Result<AutoState, String> {
    let path = state_path(bundle_dir);
    let text = fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let value: Value =
        serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))?;
    if value.get("scheme").and_then(Value::as_u64) != Some(1) {
        return Err("unsupported auto-inject state scheme".into());
    }
    let discord_dir = value
        .get("discord_dir")
        .and_then(Value::as_str)
        .ok_or("auto-inject state missing discord_dir")?;
    let official_sha256 = value
        .get("official_sha256")
        .and_then(Value::as_str)
        .ok_or("auto-inject state missing official_sha256")?
        .to_ascii_lowercase();
    let shim_sha256 = value
        .get("shim_sha256")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let update = value.get("update").and_then(|item| {
        let official_sha256 = item.get("official_sha256")?.as_str()?;
        Some(ShimRecord {
            version: item
                .get("version")
                .and_then(Value::as_str)
                .unwrap_or("root")
                .to_string(),
            official_sha256: official_sha256.to_ascii_lowercase(),
            official_size: item
                .get("official_size")
                .and_then(Value::as_u64)
                .unwrap_or(0),
            shim_sha256: item
                .get("shim_sha256")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_ascii_lowercase(),
        })
    });
    Ok(AutoState {
        discord_dir: PathBuf::from(discord_dir),
        official_sha256,
        official_size: value
            .get("official_size")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        shim_sha256,
        shim_size: value.get("shim_size").and_then(Value::as_u64).unwrap_or(0),
        update,
        phoenix: parse_shim_records(&value, "phoenix"),
        app: parse_shim_records(&value, "app"),
    })
}

