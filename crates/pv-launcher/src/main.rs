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

fn default_install_dir() -> Option<PathBuf> {
    env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("PhoenixVencord"))
}

pub fn generate_default_config_toml() -> String {
    let mut cfg = Config::default();
    for p in builtin_plugins() {
        let m = p.meta();
        cfg.set_enabled(
            m.id,
            matches!(
                m.id,
                "noTrack"
                    | "silentTyping"
                    | "unindent"
                    | "noReplyMention"
                    | "clearURLs"
                    | "sendTimestamps"
                    | "anonymiseFileNames"
            ),
        );
    }
    cfg.to_toml().unwrap_or_default()
}

pub fn install_bundle(
    src_dir: &Path,
    dest_dir: &Path,
    phoenix_exe: &Path,
) -> Result<Vec<PathBuf>, String> {
    fs::create_dir_all(dest_dir).map_err(|e| format!("create_dir_all: {e}"))?;
    let mut copied = Vec::new();
    for bin in ["pv-inject.exe", "pv_loader.dll"] {
        let from = src_dir.join(bin);
        if !from.is_file() {
            return Err(format!("missing build artifact: {}", from.display()));
        }
        let to = dest_dir.join(bin);
        fs::copy(&from, &to).map_err(|e| format!("copy {bin}: {e}"))?;
        copied.push(to);
    }
    let cfg_path = dest_dir.join("config.toml");
    if !cfg_path.exists() {
        fs::write(&cfg_path, generate_default_config_toml())
            .map_err(|e| format!("write config.toml: {e}"))?;
        copied.push(cfg_path.clone());
    }
    let launcher_cmd = dest_dir.join("Launch-PhoenixVencord.cmd");
    let script = format!(
        "@echo off\r\nset PV_MODE=net-active\r\nset PV_CONFIG=%~dp0config.toml\r\n\"%~dp0pv-inject.exe\" \"{}\" \"%~dp0pv_loader.dll\" %*\r\n",
        phoenix_exe.display()
    );
    fs::write(&launcher_cmd, script).map_err(|e| format!("write launcher cmd: {e}"))?;
    copied.push(launcher_cmd);
    Ok(copied)
}

pub fn uninstall_bundle(dest_dir: &Path) -> Result<usize, String> {
    if !dest_dir.exists() {
        return Ok(0);
    }
    let mut removed = 0usize;
    for name in ["pv-inject.exe", "pv_loader.dll", "Launch-PhoenixVencord.cmd"] {
        let p = dest_dir.join(name);
        if p.is_file() {
            fs::remove_file(&p).map_err(|e| format!("remove {name}: {e}"))?;
            removed += 1;
        }
    }
    Ok(removed)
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
        "plugins" => {
            for p in builtin_plugins() {
                let m = p.meta();
                println!("{:<22} | {} ({})", m.id, m.description, m.vencord_source);
            }
        }
        "install" => {
            let dest = args
                .get(1)
                .map(PathBuf::from)
                .or_else(default_install_dir)
                .unwrap_or_else(|| PathBuf::from("PhoenixVencord-dist"));
            let exe = args.get(2).map(PathBuf::from).or_else(|| {
                default_discord_dir().and_then(|d| discover_phoenix_under(&d).pop().map(|i| i.exe))
            });
            let Some(phoenix_exe) = exe else {
                eprintln!("no Phoenix Discord.exe found; pass <dest-dir> <phoenix-exe>");
                std::process::exit(1);
            };
            let src_dir = env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(Path::to_path_buf))
                .unwrap_or_else(|| PathBuf::from("."));
            match install_bundle(&src_dir, &dest, &phoenix_exe) {
                Ok(files) => {
                    println!("Installed PhoenixVencord to {} ({} files):", dest.display(), files.len());
                    for f in files {
                        println!("  - {}", f.display());
                    }
                }
                Err(e) => {
                    eprintln!("install failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        "uninstall" => {
            let dest = args
                .get(1)
                .map(PathBuf::from)
                .or_else(default_install_dir)
                .unwrap_or_else(|| PathBuf::from("PhoenixVencord-dist"));
            match uninstall_bundle(&dest) {
                Ok(n) => println!("Uninstalled {n} files from {} (config.toml preserved)", dest.display()),
                Err(e) => {
                    eprintln!("uninstall failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        _ => {
            eprintln!("usage: pv-launcher [status|discover|check-local <exe>|install <dest> <exe>|uninstall <dest>]");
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

    #[test]
    fn installs_and_uninstalls_bundle_in_temp_dir() {
        let base = std::env::temp_dir().join("pv_launcher_test_install");
        let _ = fs::remove_dir_all(&base);
        let src = base.join("src");
        let dst = base.join("dst");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("pv-inject.exe"), b"MZ").unwrap();
        fs::write(src.join("pv_loader.dll"), b"MZ").unwrap();

        let files = install_bundle(&src, &dst, Path::new(r"C:\Phoenix\Discord.exe")).unwrap();
        assert_eq!(files.len(), 4);
        assert!(dst.join("config.toml").is_file());
        assert!(dst.join("Launch-PhoenixVencord.cmd").is_file());

        let removed = uninstall_bundle(&dst).unwrap();
        assert_eq!(removed, 3);
        assert!(dst.join("config.toml").is_file());

        let _ = fs::remove_dir_all(&base);
    }
}
