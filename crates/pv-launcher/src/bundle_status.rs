//! Bundle integrity checking, version manifest markers, and repair helpers.

use crate::{
    compare_versions, detect_edition, embedded_bundle, install_bundle, install_installed_edition,
    Edition, InstalledOutcome, VERSION_MARKER,
};
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BundleStatus {
    NotInstalled,
    UpdateAvailable {
        installed_version: Option<String>,
        available_version: String,
    },
    DowngradeAvailable {
        installed_version: String,
        available_version: String,
    },
    NeedsRepair {
        reason: String,
    },
    UpToDate {
        version: String,
    },
}

#[derive(Debug, Clone)]
struct BundleManifest {
    version: String,
    build_number: Option<u64>,
    build_id: Option<String>,
    files: std::collections::BTreeMap<String, String>,
}

fn sha256_bytes_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn sha256_file_hex(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    Some(sha256_bytes_hex(&bytes))
}

fn source_artifact_sha256(src_dir: &Path, bin: &str) -> Option<String> {
    let from = src_dir.join(bin);
    if from.is_file() {
        return sha256_file_hex(&from);
    }
    let embedded = match bin {
        "pv-inject.exe" => embedded_bundle::EMBED_PV_INJECT,
        "pv_loader.dll" => embedded_bundle::EMBED_PV_LOADER,
        "pv-shim.exe" => embedded_bundle::EMBED_PV_SHIM,
        _ => None,
    };
    if let Some(bytes) = embedded {
        return Some(sha256_bytes_hex(bytes));
    }
    if bin == "pv-launcher.exe" {
        if let Ok(cur) = env::current_exe() {
            if cur.is_file() {
                return sha256_file_hex(&cur);
            }
        }
    }
    None
}

pub(crate) fn write_version_marker(dest_dir: &Path) -> Result<PathBuf, String> {
    let mut files = serde_json::Map::new();
    for bin in ["pv-inject.exe", "pv_loader.dll", "pv-launcher.exe", "pv-shim.exe"] {
        let p = dest_dir.join(bin);
        if p.is_file() {
            if let Some(hash) = sha256_file_hex(&p) {
                files.insert(bin.to_string(), serde_json::Value::String(hash));
            }
        }
    }
    let obj = serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "build_number": embedded_bundle::BUILD_NUMBER,
        "build_id": embedded_bundle::BUILD_ID,
        "files": files,
    });
    let json = serde_json::to_string_pretty(&obj)
        .map_err(|e| format!("serialize version marker: {e}"))?;
    let marker = dest_dir.join(VERSION_MARKER);
    fs::write(&marker, format!("{json}\n")).map_err(|e| format!("write version marker: {e}"))?;
    Ok(marker)
}

fn read_version_marker(dest_dir: &Path) -> Option<BundleManifest> {
    let raw = fs::read_to_string(dest_dir.join(VERSION_MARKER)).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let version = val.get("version")?.as_str()?.to_string();
    let build_number = val.get("build_number").and_then(|v| v.as_u64());
    let build_id = val.get("build_id").and_then(|v| v.as_str()).map(ToString::to_string);
    let mut files = std::collections::BTreeMap::new();
    if let Some(map) = val.get("files").and_then(|v| v.as_object()) {
        for (k, v) in map {
            if let Some(s) = v.as_str() {
                files.insert(k.clone(), s.to_string());
            }
        }
    }
    Some(BundleManifest {
        version,
        build_number,
        build_id,
        files,
    })
}

pub fn check_bundle_status(
    src_dir: &Path,
    dest_dir: &Path,
    discord_dir: Option<&Path>,
    is_local: bool,
) -> BundleStatus {
    let has_loader = dest_dir.join("pv_loader.dll").is_file();
    let has_inject = dest_dir.join("pv-inject.exe").is_file();
    if !has_loader && !has_inject {
        return BundleStatus::NotInstalled;
    }

    let available_version = env!("CARGO_PKG_VERSION").to_string();
    let required_bins: &[&str] = if is_local {
        &["pv-inject.exe", "pv_loader.dll", "pv-launcher.exe", "pv-shim.exe"]
    } else {
        &["pv-inject.exe", "pv_loader.dll", "pv-launcher.exe", "pv-shim.exe"]
    };
    for bin in required_bins {
        if !dest_dir.join(bin).is_file() {
            return BundleStatus::NeedsRepair {
                reason: format!("missing {bin}"),
            };
        }
    }

    let cfg_path = dest_dir.join("config.toml");
    if !cfg_path.is_file() {
        return BundleStatus::NeedsRepair {
            reason: "missing config.toml".into(),
        };
    }
    match fs::read_to_string(&cfg_path) {
        Ok(raw) => {
            if pv_core::Config::from_toml(&raw).is_err() {
                return BundleStatus::NeedsRepair {
                    reason: "invalid config.toml".into(),
                };
            }
        }
        Err(_) => {
            return BundleStatus::NeedsRepair {
                reason: "unreadable config.toml".into(),
            };
        }
    }

    if !is_local {
        if detect_edition(dest_dir) != Edition::Installed {
            return BundleStatus::NeedsRepair {
                reason: "missing pv-edition.txt".into(),
            };
        }
        match pv_shim::auto_inject_status(dest_dir) {
            pv_shim::AutoInjectStatus::Active => {}
            other => {
                return BundleStatus::NeedsRepair {
                    reason: format!("auto-inject: {}", other.label()),
                };
            }
        }
        if let Some(d_dir) = discord_dir {
            let settings_path = d_dir.join("launcher_settings.toml");
            let ok = fs::read_to_string(&settings_path)
                .map(|s| s.lines().any(|l| {
                    let t = l.trim();
                    !t.starts_with('#') && t.starts_with("distribution") && t.contains("\"phoenix\"")
                }))
                .unwrap_or(false);
            if !ok {
                return BundleStatus::NeedsRepair {
                    reason: "launcher_settings.toml not set to phoenix".into(),
                };
            }
        }
    }

    let marker = read_version_marker(dest_dir);
    if let Some(ref m) = marker {
        // Check if installed binaries were corrupted (don't match recorded hashes)
        for (bin, recorded_hash) in &m.files {
            if let Some(actual) = sha256_file_hex(&dest_dir.join(bin)) {
                if &actual != recorded_hash {
                    return BundleStatus::NeedsRepair {
                        reason: format!("corrupted {bin}"),
                    };
                }
            }
        }
        // Check version bump or downgrade
        match compare_versions(&available_version, &m.version) {
            std::cmp::Ordering::Greater => {
                return BundleStatus::UpdateAvailable {
                    installed_version: Some(m.version.clone()),
                    available_version,
                };
            }
            std::cmp::Ordering::Less => {
                return BundleStatus::DowngradeAvailable {
                    installed_version: m.version.clone(),
                    available_version,
                };
            }
            std::cmp::Ordering::Equal => {}
        }
    }

    // Even when version string matches (or legacy install lacks .pv-version),
    // compare bundled pv_loader.dll / pv-inject.exe / pv-shim.exe hashes.
    let mut binary_differs = false;
    for bin in ["pv_loader.dll", "pv-inject.exe", "pv-shim.exe"] {
        if let (Some(src_h), Some(dst_h)) =
            (source_artifact_sha256(src_dir, bin), sha256_file_hex(&dest_dir.join(bin)))
        {
            if src_h != dst_h {
                binary_differs = true;
                break;
            }
        }
    }
    if binary_differs || marker.is_none() {
        return classify_bundle_diff(
            marker
                .as_ref()
                .map(|m| (m.version.as_str(), m.build_number, m.build_id.as_deref())),
            &available_version,
            embedded_bundle::BUILD_NUMBER,
            embedded_bundle::BUILD_ID,
        );
    }

    BundleStatus::UpToDate {
        version: available_version,
    }
}

fn classify_bundle_diff(
    installed: Option<(&str, Option<u64>, Option<&str>)>,
    available_version: &str,
    available_build_number: u64,
    available_build_id: &str,
) -> BundleStatus {
    if let Some((inst_ver, inst_build_num, inst_build_id)) = installed {
        match compare_versions(available_version, inst_ver) {
            std::cmp::Ordering::Less => {
                return BundleStatus::DowngradeAvailable {
                    installed_version: inst_ver.to_string(),
                    available_version: available_version.to_string(),
                };
            }
            std::cmp::Ordering::Equal => {
                if let Some(num) = inst_build_num {
                    if available_build_number < num {
                        return BundleStatus::DowngradeAvailable {
                            installed_version: format!("{inst_ver} (#{num})"),
                            available_version: format!(
                                "{available_version} (#{available_build_number})"
                            ),
                        };
                    }
                    if available_build_number > num {
                        return BundleStatus::UpdateAvailable {
                            installed_version: Some(format!("{inst_ver} (#{num})")),
                            available_version: format!(
                                "{available_version} (#{available_build_number})"
                            ),
                        };
                    }
                }
                let _ = inst_build_id;
                let _ = available_build_id;
            }
            std::cmp::Ordering::Greater => {}
        }
    }
    BundleStatus::UpdateAvailable {
        installed_version: installed.map(|(v, n, id)| match (n, id) {
            (Some(num), Some(bid)) => format!("{v} (#{num} {bid})"),
            (Some(num), None) => format!("{v} (#{num})"),
            _ => v.to_string(),
        }),
        available_version: available_version.to_string(),
    }
}

pub fn repair_installed_edition(
    src_dir: &Path,
    dest_dir: &Path,
    phoenix_exe: &Path,
    discord_dir: Option<&Path>,
    create_shortcuts: bool,
) -> Result<InstalledOutcome, String> {
    let cfg_path = dest_dir.join("config.toml");
    if cfg_path.is_file() {
        let invalid = fs::read_to_string(&cfg_path)
            .map(|raw| pv_core::Config::from_toml(&raw).is_err())
            .unwrap_or(true);
        if invalid {
            let backup = dest_dir.join("config.toml.pv-corrupt-backup");
            let _ = fs::copy(&cfg_path, &backup);
            let _ = fs::remove_file(&cfg_path);
        }
    }
    install_installed_edition(src_dir, dest_dir, phoenix_exe, discord_dir, create_shortcuts)
}

pub fn repair_isolated_bundle(
    src_dir: &Path,
    dest_dir: &Path,
    phoenix_exe: &Path,
) -> Result<Vec<PathBuf>, String> {
    let cfg_path = dest_dir.join("config.toml");
    if cfg_path.is_file() {
        let invalid = fs::read_to_string(&cfg_path)
            .map(|raw| pv_core::Config::from_toml(&raw).is_err())
            .unwrap_or(true);
        if invalid {
            let backup = dest_dir.join("config.toml.pv-corrupt-backup");
            let _ = fs::copy(&cfg_path, &backup);
            let _ = fs::remove_file(&cfg_path);
        }
    }
    install_bundle(src_dir, dest_dir, phoenix_exe)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_bundle_diff_distinguishes_downgrade_from_update() {
        assert_eq!(
            classify_bundle_diff(Some(("0.2.0", Some(200), Some("bbb2222"))), "0.1.0", 300, "ccc3333"),
            BundleStatus::DowngradeAvailable {
                installed_version: "0.2.0".into(),
                available_version: "0.1.0".into(),
            }
        );
        assert_eq!(
            classify_bundle_diff(Some(("0.1.0", Some(200), Some("bbb2222"))), "0.1.0", 194, "1de2f49"),
            BundleStatus::DowngradeAvailable {
                installed_version: "0.1.0 (#200)".into(),
                available_version: "0.1.0 (#194)".into(),
            }
        );
        assert_eq!(
            classify_bundle_diff(Some(("0.1.0", Some(100), Some("aaa1111"))), "0.2.0", 50, "bbb2222"),
            BundleStatus::UpdateAvailable {
                installed_version: Some("0.1.0 (#100 aaa1111)".into()),
                available_version: "0.2.0".into(),
            }
        );
        assert_eq!(
            classify_bundle_diff(Some(("0.1.0", Some(194), Some("1de2f49"))), "0.1.0", 195, "abc1234"),
            BundleStatus::UpdateAvailable {
                installed_version: Some("0.1.0 (#194)".into()),
                available_version: "0.1.0 (#195)".into(),
            }
        );
        assert_eq!(
            classify_bundle_diff(Some(("0.1.0", None, None)), "0.1.0", 194, "1de2f49"),
            BundleStatus::UpdateAvailable {
                installed_version: Some("0.1.0".into()),
                available_version: "0.1.0".into(),
            }
        );
        assert_eq!(
            classify_bundle_diff(None, "0.1.0", 194, "1de2f49"),
            BundleStatus::UpdateAvailable {
                installed_version: None,
                available_version: "0.1.0".into(),
            }
        );
    }
}

