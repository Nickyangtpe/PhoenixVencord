//! Centralized registry of installed / relocated / failed hooks.
//!
//! Used by `sigscan` / `embedded` installers to record hook resolution outcomes
//! in one place so the debug MCP tools and settings diagnostics can inspect
//! exact hook health without scraping logs.

use std::sync::{Mutex, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HookStatus {
    Ok,
    Relocated,
    Failed,
}

impl HookStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Relocated => "relocated",
            Self::Failed => "failed",
        }
    }
}

#[derive(Clone, Debug)]
pub struct HookRecord {
    pub name: String,
    pub configured_rva: usize,
    pub resolved_rva: Option<usize>,
    pub status: HookStatus,
    pub detail: Option<String>,
}

impl HookRecord {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "name": self.name,
            "configured_rva": format!("{:#x}", self.configured_rva),
            "resolved_rva": self.resolved_rva.map(|r| format!("{r:#x}")),
            "status": self.status.as_str(),
            "detail": self.detail,
        })
    }
}

fn registry() -> &'static Mutex<Vec<HookRecord>> {
    static REG: OnceLock<Mutex<Vec<HookRecord>>> = OnceLock::new();
    REG.get_or_init(|| Mutex::new(Vec::new()))
}

/// Records or updates the installation status of a named hook.
pub fn record(
    name: impl Into<String>,
    configured_rva: usize,
    resolved_rva: Option<usize>,
    status: HookStatus,
    detail: Option<String>,
) {
    let name = name.into();
    if let Ok(mut list) = registry().lock() {
        if let Some(existing) = list.iter_mut().find(|r| r.name == name) {
            existing.configured_rva = configured_rva;
            existing.resolved_rva = resolved_rva;
            existing.status = status;
            existing.detail = detail;
        } else {
            list.push(HookRecord {
                name,
                configured_rva,
                resolved_rva,
                status,
                detail,
            });
        }
    }
}

pub fn record_ok(name: impl Into<String>, configured_rva: usize, resolved_rva: usize) {
    let status = if resolved_rva == configured_rva {
        HookStatus::Ok
    } else {
        HookStatus::Relocated
    };
    let detail = if status == HookStatus::Relocated {
        Some(format!("auto-relocated {configured_rva:#x} -> {resolved_rva:#x}"))
    } else {
        None
    };
    record(name, configured_rva, Some(resolved_rva), status, detail);
}

pub fn record_err(name: impl Into<String>, configured_rva: usize, err: impl Into<String>) {
    record(name, configured_rva, None, HookStatus::Failed, Some(err.into()));
}

/// Returns a snapshot of all recorded hooks.
pub fn snapshot() -> Vec<HookRecord> {
    registry()
        .lock()
        .map(|list| list.clone())
        .unwrap_or_default()
}

/// Returns summary counts `(total, ok, relocated, failed)`.
pub fn summary_counts() -> (usize, usize, usize, usize) {
    let list = snapshot();
    let mut ok = 0usize;
    let mut relocated = 0usize;
    let mut failed = 0usize;
    for r in &list {
        match r.status {
            HookStatus::Ok => ok += 1,
            HookStatus::Relocated => relocated += 1,
            HookStatus::Failed => failed += 1,
        }
    }
    (list.len(), ok, relocated, failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_updates_and_summarizes_hooks() {
        record_ok("unit_hook_ok", 0x1000, 0x1000);
        record_ok("unit_hook_reloc", 0x2000, 0x2040);
        record_err("unit_hook_fail", 0x3000, "signature mismatch");

        let snap = snapshot();
        let ok_rec = snap.iter().find(|r| r.name == "unit_hook_ok").unwrap();
        assert_eq!(ok_rec.status, HookStatus::Ok);
        assert_eq!(ok_rec.resolved_rva, Some(0x1000));

        let reloc_rec = snap.iter().find(|r| r.name == "unit_hook_reloc").unwrap();
        assert_eq!(reloc_rec.status, HookStatus::Relocated);
        assert_eq!(reloc_rec.resolved_rva, Some(0x2040));

        let fail_rec = snap.iter().find(|r| r.name == "unit_hook_fail").unwrap();
        assert_eq!(fail_rec.status, HookStatus::Failed);
        assert_eq!(fail_rec.detail.as_deref(), Some("signature mismatch"));

        // Updating an existing entry replaces it instead of duplicating.
        record_ok("unit_hook_fail", 0x3000, 0x3000);
        let snap2 = snapshot();
        assert_eq!(snap2.iter().filter(|r| r.name == "unit_hook_fail").count(), 1);
        assert_eq!(
            snap2.iter().find(|r| r.name == "unit_hook_fail").unwrap().status,
            HookStatus::Ok
        );
    }
}
