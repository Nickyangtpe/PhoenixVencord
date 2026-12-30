//! Build script for `pv-loader`.
//!
//! Generates a unique build ID and monotonically incrementing build counter on
//! every compilation, exposed at compile time via:
//! - `PV_BUILD_COUNT` (e.g. `"42"`)
//! - `PV_BUILD_ID` (e.g. `"b42-9a3f1c2e"`)
//! - `PV_BUILD_LABEL` (e.g. `"Build #42 (b42-9a3f1c2e)"`)

use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    // Re-run whenever source files or build config change.
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=Cargo.toml");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".into()));
    let state_file = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .map(|root| root.join("target").join(".pv_build_count"))
        .unwrap_or_else(|| manifest_dir.join(".pv_build_count"));

    if let Some(parent) = state_file.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let prev: u64 = fs::read_to_string(&state_file)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    let count = prev.saturating_add(1);
    let _ = fs::write(&state_file, format!("{count}\n"));

    let now_nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    // Mix timestamp and count with FNV-1a (64-bit) for a compact, deterministic-format ID.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in now_nanos.to_le_bytes() {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    for b in count.to_le_bytes() {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let short_hex = format!("{:08x}", (hash & 0xffff_ffff) as u32);
    let build_id = format!("b{count}-{short_hex}");
    let build_label = format!("Build #{count} ({build_id})");

    println!("cargo:rustc-env=PV_BUILD_COUNT={count}");
    println!("cargo:rustc-env=PV_BUILD_ID={build_id}");
    println!("cargo:rustc-env=PV_BUILD_LABEL={build_label}");

    // Auto-compress any default preset media placed in `resources/presets/`
    // (git-ignored) into `OUT_DIR/bundled_presets.zip` at compile time.
    let presets_src = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .map(|root| root.join("resources").join("presets"))
        .unwrap_or_else(|| manifest_dir.join("presets"));
    println!("cargo:rerun-if-changed={}", presets_src.display());
    let mut preset_files: Vec<PathBuf> = Vec::new();
    if presets_src.is_dir() {
        if let Ok(rd) = fs::read_dir(&presets_src) {
            for ent in rd.flatten() {
                let p = ent.path();
                if p.is_file() {
                    println!("cargo:rerun-if-changed={}", p.display());
                    preset_files.push(p);
                }
            }
        }
    }
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap_or_else(|_| ".".into()));
    let zip_out = out_dir.join("bundled_presets.zip");
    let _ = fs::remove_file(&zip_out);
    if !preset_files.is_empty() {
        // Use PowerShell Compress-Archive (supports Unicode/CJK filenames reliably;
        // Windows bsdtar crashes with 0xC0000005 on full-width CJK filenames).
        let src_escaped = presets_src.to_string_lossy().replace('\'', "''");
        let dst_escaped = zip_out.to_string_lossy().replace('\'', "''");
        let ps_cmd = format!(
            "Compress-Archive -LiteralPath (Get-ChildItem -LiteralPath '{src_escaped}' -File | Select-Object -ExpandProperty FullName) -DestinationPath '{dst_escaped}' -Force"
        );
        let ok = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps_cmd])
            .status()
            .is_ok_and(|s| s.success());
        if !ok || !zip_out.is_file() || fs::metadata(&zip_out).map(|m| m.len()).unwrap_or(0) == 0 {
            panic!(
                "failed to compress resources/presets into {}",
                zip_out.display()
            );
        }
    } else {
        let _ = fs::write(&zip_out, b"");
    }
}
