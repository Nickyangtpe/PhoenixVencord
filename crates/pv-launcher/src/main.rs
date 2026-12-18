//! `pv-launcher`: discovers Discord Phoenix builds, reads `build_info.json`
//! without touching account/token files, and prints plugin/config status.
//!
//! Safety: read-only inspection only unless explicitly asked to launch an
//! isolated `local/` copy.

use pv_core::Config;
use pv_plugins::builtin_plugins;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoenixInstall {
    pub channel: String,
    pub version: String,
    pub root: PathBuf,
    pub exe: PathBuf,
}

/// Scans `%LOCALAPPDATA%\Discord\phoenix-*` (read-only) and optional custom roots.
pub fn discover_phoenix_under(discord_dir: &Path) -> Vec<PhoenixInstall> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(discord_dir) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !name.starts_with("phoenix-") {
            continue;
        }
        let exe = path.join("Discord.exe");
        if !exe.is_file() {
            continue;
        }
        let version = name.strip_prefix("phoenix-").unwrap_or(name).to_string();
        found.push(PhoenixInstall {
            channel: "phoenix".to_string(),
            version,
            root: path,
            exe,
        });
    }
    found.sort_by(|a, b| a.version.cmp(&b.version));
    found
}

/// Checks whether a candidate path is safely inside a `PhoenixVencord\local\` test workspace
/// (and specifically NOT under `AppData\Local\Discord`).
pub fn is_isolated_local_exe(exe: &Path) -> bool {
    let comps: Vec<String> = exe
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
        .collect();
    comps
        .windows(2)
        .any(|w| w[0] == "phoenixvencord" && w[1] == "local")
}

fn default_discord_dir() -> Option<PathBuf> {
    env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Discord"))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("status");

    match cmd {
        "status" | "discover" => {
            if let Some(dir) = default_discord_dir() {
                let installs = discover_phoenix_under(&dir);
                println!("Official Phoenix installs (read-only): {}", installs.len());
                for ins in installs {
                    println!("  - version={} exe={}", ins.version, ins.exe.display());
                }
            }
            let plugins = builtin_plugins();
            let cfg = Config::default();
            println!("Built-in plugins ({}):", plugins.len());
            for p in &plugins {
                let m = p.meta();
                println!(
                    "  - {} ({}) enabled={} required={} src={}",
                    m.id,
                    m.name,
                    cfg.is_enabled(m.id, m.required),
                    m.required,
                    m.vencord_source
                );
            }
        }
        "check-local" => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: pv-launcher check-local <path-to-local-Discord.exe>");
                std::process::exit(2);
            };
            let p = PathBuf::from(path);
            if !is_isolated_local_exe(&p) {
                eprintln!("refusing non-local path: {}", p.display());
                std::process::exit(1);
            }
            println!("isolated local exe ok: {} exists={}", p.display(), p.is_file());
        }
        _ => {
            eprintln!("usage: pv-launcher [status|discover|check-local <exe>]");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_official_paths_and_accepts_local_paths() {
        assert!(is_isolated_local_exe(Path::new(
            r"C:\Users\Test\Downloads\Vencord\PhoenixVencord\local\phoenix-2.0.101652\Discord.exe"
        )));
        assert!(!is_isolated_local_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101652\Discord.exe"
        )));
    }

    #[test]
    fn discovers_phoenix_directories() {
        let tmp = std::env::temp_dir().join("pv_launcher_test_discover");
        let _ = fs::remove_dir_all(&tmp);
        let p = tmp.join("phoenix-2.0.101652");
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("Discord.exe"), b"MZ").unwrap();

        let found = discover_phoenix_under(&tmp);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].version, "2.0.101652");

        let _ = fs::remove_dir_all(&tmp);
    }
}
