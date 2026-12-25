//! `pv-launcher`: discovers Discord Phoenix builds, installs/updates
//! PhoenixVencord, and reads `build_info.json`/config state without touching
//! account/token files.
//!
//! Installation:
//! - **Install (`pv-launcher install [exe]` / GUI `Install`)**: copies the
//!   bundle to `%LOCALAPPDATA%\PhoenixVencord`, marks it installed, creates
//!   Desktop and Start Menu shortcuts, ensures Discord's
//!   `launcher_settings.toml` defaults to `distribution = "phoenix"`, and
//!   enables auto-inject for normal Discord launches. `setup` is kept as an
//!   alias.
//! - **Portable (developer/isolated use)**: `pv-launcher install-portable
//!   [dest] [exe]` copies the bundle beside the launcher without changing
//!   system/global launcher settings.
//!
//! Install accepts an existing official Phoenix install at
//! `%LOCALAPPDATA%\Discord\phoenix-<version>\Discord.exe` (no re-download) as
//! well as an isolated `PhoenixVencord\local\...` test copy.
#![cfg_attr(not(test), windows_subsystem = "windows")]

use pv_plugins::builtin_plugins;
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::{Component, Path, PathBuf};

mod discovery;
mod gui;
mod phoenix_download;

mod embedded_bundle {
    include!(concat!(env!("OUT_DIR"), "/embedded_bundle.rs"));
}

pub const EDITION_MARKER: &str = "pv-edition.txt";
pub const VERSION_MARKER: &str = ".pv-version";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BundleStatus {
    NotInstalled,
    UpdateAvailable {
        installed_version: Option<String>,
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

fn write_version_marker(dest_dir: &Path) -> Result<PathBuf, String> {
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
    let mut files = std::collections::BTreeMap::new();
    if let Some(map) = val.get("files").and_then(|v| v.as_object()) {
        for (k, v) in map {
            if let Some(s) = v.as_str() {
                files.insert(k.clone(), s.to_string());
            }
        }
    }
    Some(BundleManifest { version, files })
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
        // Check version bump
        if compare_versions(&available_version, &m.version) == std::cmp::Ordering::Greater {
            return BundleStatus::UpdateAvailable {
                installed_version: Some(m.version.clone()),
                available_version,
            };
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
        return BundleStatus::UpdateAvailable {
            installed_version: marker.map(|m| m.version),
            available_version,
        };
    }

    BundleStatus::UpToDate {
        version: available_version,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edition {
    Portable,
    Installed,
}

impl Edition {
    pub fn label(self) -> &'static str {
        match self {
            Edition::Portable => "Portable",
            Edition::Installed => "Installed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoenixInstall {
    pub channel: String,
    pub version: String,
    pub root: PathBuf,
    pub exe: PathBuf,
}

#[derive(Debug)]
pub struct InstalledOutcome {
    pub dest_dir: PathBuf,
    pub files: Vec<PathBuf>,
    pub default_changed: bool,
    pub shortcuts: Vec<PathBuf>,
    pub auto_inject: Option<pv_shim::AutoInjectOutcome>,
}

/// Compares dotted version strings numerically per segment so that
/// `2.0.101989` sorts after `2.0.99999` (plain string order would not).
pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let mut ai = a.split('.');
    let mut bi = b.split('.');
    loop {
        match (ai.next(), bi.next()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(x), Some(y)) => {
                let ord = match (x.parse::<u64>(), y.parse::<u64>()) {
                    (Ok(xn), Ok(yn)) => xn.cmp(&yn),
                    _ => x.cmp(y),
                };
                if ord != std::cmp::Ordering::Equal {
                    return ord;
                }
            }
        }
    }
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
        // When the auto-inject shim is installed, `Discord.exe` is the shim and
        // the real Phoenix binary is `Discord-original.exe` (legacy:
        // `Discord.exe.pv-backup`); launch/inject the real binary so the shim
        // is not entered recursively.
        let Some(exe) = pv_shim::phoenix_runtime_exe(&path) else {
            continue;
        };
        let version = name.strip_prefix("phoenix-").unwrap_or(name).to_string();
        found.push(PhoenixInstall {
            channel: "phoenix".to_string(),
            version,
            root: path,
            exe,
        });
    }
    found.sort_by(|a, b| compare_versions(&a.version, &b.version));
    found
}

fn path_stack(path: &Path) -> Vec<String> {
    let resolved = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut stack: Vec<String> = Vec::new();
    for comp in resolved.components() {
        match comp {
            Component::Prefix(p) => stack.push(format!(
                "prefix:{}",
                p.as_os_str().to_string_lossy().to_ascii_lowercase()
            )),
            Component::RootDir => stack.push("root".into()),
            Component::CurDir => {}
            Component::ParentDir => {
                if stack.len() > 2 {
                    stack.pop();
                }
            }
            Component::Normal(s) => stack.push(s.to_string_lossy().to_ascii_lowercase()),
        }
    }
    stack
}

pub const ISOLATED_MARKER: &str = ".pv-isolated";

fn has_isolated_marker(exe: &Path) -> bool {
    let Some(dir) = exe.parent() else {
        return false;
    };
    if dir.join(ISOLATED_MARKER).is_file() {
        return true;
    }
    dir.parent()
        .is_some_and(|parent| parent.join(ISOLATED_MARKER).is_file())
}

/// Checks whether a candidate path is safely inside a `PhoenixVencord\local\` test workspace
/// or a user-created isolated folder marked with `.pv-isolated` (and specifically NOT under
/// `AppData\Local\Discord`). Parent-dir components are resolved lexically (and via
/// `canonicalize` when the path exists) so `local\..\..\AppData` cannot pass.
pub fn is_isolated_local_exe(exe: &Path) -> bool {
    let stack = path_stack(exe);
    let under_local = stack
        .windows(2)
        .any(|w| w[0] == "phoenixvencord" && w[1] == "local");
    let under_official = stack
        .windows(3)
        .any(|w| w[0] == "appdata" && w[1] == "local" && w[2] == "discord");
    if under_official {
        return false;
    }
    let is_discord_bin = stack
        .last()
        .is_some_and(|f| matches!(f.as_str(), "discord.exe" | "discord-original.exe"));
    under_local || (is_discord_bin && has_isolated_marker(exe))
}

/// Checks whether a candidate path is an official Discord Phoenix layout:
/// `...\AppData\Local\<Discord|DiscordPTB|DiscordCanary|DiscordDevelopment>\phoenix-<version>\Discord.exe`
/// (or `Discord-original.exe` / legacy `Discord.exe.pv-backup`).
pub fn is_official_phoenix_exe(exe: &Path) -> bool {
    let stack = path_stack(exe);
    let n = stack.len();
    n >= 5
        && stack[n - 5] == "appdata"
        && stack[n - 4] == "local"
        && matches!(
            stack[n - 3].as_str(),
            "discord" | "discordptb" | "discordcanary" | "discorddevelopment"
        )
        && stack[n - 2].starts_with("phoenix-")
        && stack[n - 2].len() > "phoenix-".len()
        && matches!(
            stack[n - 1].as_str(),
            "discord.exe" | "discord-original.exe" | "discord.exe.pv-backup"
        )
}

/// Checks whether a candidate path sits directly inside a `phoenix-<version>`
/// directory (e.g. a custom-drive Discord install discovered via Registry or
/// shortcut).
pub fn is_phoenix_dir_exe(exe: &Path) -> bool {
    let stack = path_stack(exe);
    let n = stack.len();
    n >= 2
        && stack[n - 2].starts_with("phoenix-")
        && stack[n - 2].len() > "phoenix-".len()
        && matches!(
            stack[n - 1].as_str(),
            "discord.exe" | "discord-original.exe" | "discord.exe.pv-backup"
        )
}

/// Product-supported Phoenix executable: isolated local test copy, existing
/// official Phoenix install, or a custom-location `phoenix-*` install.
pub fn is_allowed_phoenix_exe(exe: &Path) -> bool {
    is_isolated_local_exe(exe) || is_official_phoenix_exe(exe) || is_phoenix_dir_exe(exe)
}

pub(crate) fn default_discord_dir() -> Option<PathBuf> {
    env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Discord"))
}

pub fn default_installed_dir() -> Option<PathBuf> {
    env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("PhoenixVencord"))
}

pub fn detect_edition(dir: &Path) -> Edition {
    let marker = dir.join(EDITION_MARKER);
    if marker
        .is_file()
        .then(|| fs::read_to_string(&marker).ok())
        .flatten()
        .is_some_and(|s| s.trim().eq_ignore_ascii_case("installed"))
    {
        Edition::Installed
    } else {
        Edition::Portable
    }
}

pub fn generate_default_config_toml() -> String {
    pv_plugins::default_config().to_toml().unwrap_or_default()
}

pub fn install_bundle(
    src_dir: &Path,
    dest_dir: &Path,
    phoenix_exe: &Path,
) -> Result<Vec<PathBuf>, String> {
    if !is_allowed_phoenix_exe(phoenix_exe) {
        return Err(format!(
            "refusing unsupported Phoenix path: {} (expected an existing %LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe install or an isolated PhoenixVencord\\local\\ copy)",
            phoenix_exe.display()
        ));
    }
    if !phoenix_exe.is_file() {
        return Err(format!("Phoenix executable not found: {}", phoenix_exe.display()));
    }
    fs::create_dir_all(dest_dir).map_err(|e| format!("create_dir_all: {e}"))?;
    let mut copied = Vec::new();
    for bin in ["pv-inject.exe", "pv_loader.dll", "pv-launcher.exe", "pv-shim.exe"] {
        let from = src_dir.join(bin);
        let to = dest_dir.join(bin);
        if from.is_file() {
            if from != to {
                fs::copy(&from, &to).map_err(|e| format!("copy {bin}: {e}"))?;
                copied.push(to);
            }
            continue;
        }
        let embedded = match bin {
            "pv-inject.exe" => embedded_bundle::EMBED_PV_INJECT,
            "pv_loader.dll" => embedded_bundle::EMBED_PV_LOADER,
            "pv-shim.exe" => embedded_bundle::EMBED_PV_SHIM,
            _ => None,
        };
        if let Some(bytes) = embedded {
            fs::write(&to, bytes).map_err(|e| format!("write embedded {bin}: {e}"))?;
            copied.push(to);
            continue;
        }
        if bin == "pv-launcher.exe" {
            if let Ok(cur) = env::current_exe() {
                if cur.is_file() && cur != to {
                    fs::copy(&cur, &to).map_err(|e| format!("copy self as {bin}: {e}"))?;
                    copied.push(to);
                    continue;
                }
            }
        }
        return Err(format!("missing build artifact: {}", from.display()));
    }
    let cfg_path = dest_dir.join("config.toml");
    if !cfg_path.exists() {
        fs::write(&cfg_path, generate_default_config_toml())
            .map_err(|e| format!("write config.toml: {e}"))?;
        copied.push(cfg_path.clone());
    }
    let launcher_cmd = dest_dir.join("Launch-PhoenixVencord.cmd");
    let script = format!(
        "@echo off\r\nset \"PV_MODE=net-active\"\r\nset \"PV_CONFIG=%~dp0config.toml\"\r\nset \"PV_LOG=%~dp0pv-loader.log\"\r\nset \"PV_PHOENIX={}\"\r\n\"%~dp0pv-launcher.exe\" launch %*\r\n",
        phoenix_exe.display()
    );
    fs::write(&launcher_cmd, script).map_err(|e| format!("write launcher cmd: {e}"))?;
    copied.push(launcher_cmd);
    let version_marker = write_version_marker(dest_dir)?;
    copied.push(version_marker);
    Ok(copied)
}

/// Arguments passed to `pv-inject.exe`: target executable, loader DLL, then
/// the Discord command line after `--`.
fn inject_args(dest_dir: &Path, phoenix_exe: &Path, passthrough: &[String]) -> Vec<std::ffi::OsString> {
    let mut args: Vec<std::ffi::OsString> = vec![
        phoenix_exe.as_os_str().to_os_string(),
        dest_dir.join("pv_loader.dll").into_os_string(),
        "--".into(),
    ];
    args.extend(passthrough.iter().map(std::ffi::OsString::from));
    args
}

/// Picks the Phoenix executable for `pv-launcher launch`: the newest existing
/// official Phoenix install first, then the `PV_PHOENIX` hint written by the
/// installer (covers isolated test copies or custom layouts).
fn resolve_launch_phoenix_in(
    discord_dir: Option<&Path>,
    env_hint: Option<&Path>,
) -> Result<PathBuf, String> {
    if let Some(discord_dir) = discord_dir {
        if let Some(install) = discover_phoenix_under(discord_dir)
            .into_iter()
            .rev()
            .find(|install| is_allowed_phoenix_exe(&install.exe))
        {
            return Ok(install.exe);
        }
    }
    if let Some(hint) = env_hint {
        if is_allowed_phoenix_exe(hint) && hint.is_file() {
            return Ok(hint.to_path_buf());
        }
    }
    Err(
        "no existing Phoenix install found; run Install again or pass an existing Phoenix Discord.exe"
            .into(),
    )
}

fn launch_in_process(dest_dir: &Path, phoenix_exe: &Path, passthrough: &[String]) -> Result<(), String> {
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;

    let injector = dest_dir.join("pv-inject.exe");
    let loader = dest_dir.join("pv_loader.dll");
    if !injector.is_file() {
        return Err(format!("missing injector: {}", injector.display()));
    }
    if !loader.is_file() {
        return Err(format!("missing loader: {}", loader.display()));
    }
    let mut cmd = std::process::Command::new(&injector);
    cmd.args(inject_args(dest_dir, phoenix_exe, passthrough))
        .current_dir(dest_dir)
        .env("PV_MODE", "net-active")
        .env("PV_CONFIG", dest_dir.join("config.toml"))
        .env("PV_LOG", dest_dir.join("pv-loader.log"));
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    let status = cmd
        .status()
        .map_err(|e| format!("launch {}: {e}", injector.display()))?;
    if !status.success() {
        return Err(format!(
            "injector exited with {} while launching {}",
            status, phoenix_exe.display()
        ));
    }
    Ok(())
}

fn is_distribution_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    if trimmed.starts_with('#') || !trimmed.starts_with("distribution") {
        return false;
    }
    trimmed["distribution".len()..].trim_start().starts_with('=')
}

/// Ensures `<discord_dir>/launcher_settings.toml` selects the Phoenix
/// distribution (`distribution = "phoenix"`). Preserves other lines and writes
/// a `.pv-backup` before changing an existing file. Returns whether it changed.
pub fn ensure_default_phoenix(discord_dir: &Path) -> Result<bool, String> {
    if !discord_dir.is_dir() {
        return Err(format!("Discord directory not found: {}", discord_dir.display()));
    }
    let settings = discord_dir.join("launcher_settings.toml");
    let existed = settings.is_file();
    let original = if existed {
        if fs::metadata(&settings).map(|m| m.len()).unwrap_or(0) > 64 * 1024 {
            return Err("launcher_settings.toml exceeds size limit".into());
        }
        fs::read_to_string(&settings)
            .map_err(|e| format!("read launcher_settings.toml: {e}"))?
    } else {
        String::new()
    };
    let newline = if original.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = original.lines().map(|s| s.to_string()).collect();
    let matches: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| is_distribution_line(line).then_some(i))
        .collect();
    if matches.len() > 1 {
        return Err("multiple distribution entries in launcher_settings.toml".into());
    }
    if let Some(&index) = matches.first() {
        let current = lines[index].trim();
        if current == "distribution = \"phoenix\"" || current == "distribution=\"phoenix\"" {
            return Ok(false);
        }
        lines[index] = "distribution = \"phoenix\"".to_string();
    } else {
        lines.push("distribution = \"phoenix\"".to_string());
    }
    let mut updated = lines.join(newline);
    if original.is_empty() || original.ends_with('\n') {
        updated.push_str(newline);
    }
    if existed {
        fs::write(
            discord_dir.join("launcher_settings.toml.pv-backup"),
            &original,
        )
        .map_err(|e| format!("write launcher_settings backup: {e}"))?;
    }
    fs::write(&settings, updated).map_err(|e| format!("write launcher_settings.toml: {e}"))?;
    Ok(true)
}

/// Restores `<discord_dir>/launcher_settings.toml` back to the non-Phoenix
/// original Discord distribution: uses `launcher_settings.toml.pv-backup` if
/// present, otherwise removes `distribution = "phoenix"` (or resets it to
/// `distribution = "electron"` if needed). Returns `Ok(true)` if changed.
pub fn restore_non_phoenix_default(discord_dir: &Path) -> Result<bool, String> {
    if !discord_dir.is_dir() {
        return Ok(false);
    }
    let settings = discord_dir.join("launcher_settings.toml");
    let backup = discord_dir.join("launcher_settings.toml.pv-backup");
    if backup.is_file() {
        let content = fs::read_to_string(&backup)
            .map_err(|e| format!("read launcher_settings backup: {e}"))?;
        let trimmed = content.trim();
        let has_phoenix = content
            .lines()
            .any(|l| is_distribution_line(l) && l.contains("phoenix"));
        if !has_phoenix {
            if trimmed.is_empty() {
                let _ = fs::remove_file(&settings);
            } else {
                fs::write(&settings, &content)
                    .map_err(|e| format!("restore launcher_settings.toml: {e}"))?;
            }
            let _ = fs::remove_file(&backup);
            return Ok(true);
        }
        let _ = fs::remove_file(&backup);
    }
    if !settings.is_file() {
        return Ok(false);
    }
    let original = fs::read_to_string(&settings)
        .map_err(|e| format!("read launcher_settings.toml: {e}"))?;
    let newline = if original.contains("\r\n") { "\r\n" } else { "\n" };
    let mut changed = false;
    let mut kept = Vec::new();
    for line in original.lines() {
        if is_distribution_line(line) && line.contains("phoenix") {
            changed = true;
            continue;
        }
        kept.push(line.to_string());
    }
    if !changed {
        return Ok(false);
    }
    if kept.iter().all(|l| l.trim().is_empty()) {
        fs::remove_file(&settings)
            .map_err(|e| format!("remove launcher_settings.toml: {e}"))?;
    } else {
        let mut updated = kept.join(newline);
        if original.ends_with('\n') {
            updated.push_str(newline);
        }
        fs::write(&settings, updated)
            .map_err(|e| format!("write launcher_settings.toml: {e}"))?;
    }
    Ok(true)
}

#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// FOLDERID_Desktop {B4BFCC3A-DB2C-424C-B029-7FE99A87C641}
const FOLDERID_DESKTOP: Guid = Guid {
    data1: 0xB4BF_CC3A,
    data2: 0xDB2C,
    data3: 0x424C,
    data4: [0xB0, 0x29, 0x7F, 0xE9, 0x9A, 0x87, 0xC6, 0x41],
};

#[link(name = "shell32")]
extern "system" {
    fn SHGetKnownFolderPath(
        rfid: *const Guid,
        dwflags: u32,
        htoken: *mut std::ffi::c_void,
        ppsz_path: *mut *mut u16,
    ) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    fn CoTaskMemFree(pv: *mut std::ffi::c_void);
}

/// Resolves a Windows known folder (handles OneDrive/redirected Desktop and
/// localized Start Menu locations) without relying on environment guesses.
fn known_folder(id: &Guid) -> Option<PathBuf> {
    let mut raw: *mut u16 = std::ptr::null_mut();
    let hr = unsafe { SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut raw) };
    if hr < 0 || raw.is_null() {
        return None;
    }
    let mut len = 0usize;
    while len < 32768 {
        let ch = unsafe { *raw.add(len) };
        if ch == 0 {
            break;
        }
        len += 1;
    }
    let path = if len < 32768 {
        let os = std::ffi::OsString::from_wide(unsafe {
            std::slice::from_raw_parts(raw, len)
        });
        Some(PathBuf::from(os))
    } else {
        None
    };
    unsafe { CoTaskMemFree(raw as *mut std::ffi::c_void) };
    path
}

pub fn clean_desktop_shortcuts() {
    let desktop = known_folder(&FOLDERID_DESKTOP).or_else(|| {
        env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("Desktop"))
    });
    if let Some(desktop) = desktop {
        for name in [
            "PhoenixVencord.lnk",
            "PhoenixVencord.cmd",
            "Launch-PhoenixVencord.cmd",
        ] {
            let p = desktop.join(name);
            if p.is_file() {
                let _ = fs::remove_file(&p);
            }
        }
    }
}

fn shortcut_paths() -> Vec<PathBuf> {
    if env::var_os("PV_SKIP_SHORTCUTS").is_some_and(|v| v == "1") {
        return Vec::new();
    }
    // Omit extra shortcuts: auto-inject shim allows opening directly via
    // official Discord shortcuts without cluttering Desktop or Start Menu.
    Vec::new()
}

fn ps_quote(value: &str) -> String {
    value.replace('\'', "''")
}

fn create_shortcut(link: &Path, target: &Path, working_dir: &Path) -> Result<(), String> {
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create shortcut dir: {e}"))?;
    }
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');$s.TargetPath='{}';$s.WorkingDirectory='{}';$s.Description='PhoenixVencord';$s.Save()",
        ps_quote(&link.to_string_lossy()),
        ps_quote(&target.to_string_lossy()),
        ps_quote(&working_dir.to_string_lossy())
    );
    let status = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .status()
        .map_err(|e| format!("launch powershell for shortcut: {e}"))?;
    if !status.success() {
        return Err(format!("shortcut creation failed for {}", link.display()));
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct IsolatedOutcome {
    pub dest_dir: PathBuf,
    pub discord_exe: PathBuf,
    pub bundle_dir: PathBuf,
    pub files_copied: usize,
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<usize, String> {
    fs::create_dir_all(dst).map_err(|e| format!("create dir {}: {e}", dst.display()))?;
    let mut copied = 0usize;
    let entries = fs::read_dir(src).map_err(|e| format!("read dir {}: {e}", src.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("read dir entry: {e}"))?;
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        // Skip PhoenixVencord shim backup/state files if copying from a shimmed install
        if name_str.eq_ignore_ascii_case("Discord.exe.pv-backup")
            || name_str.eq_ignore_ascii_case(pv_shim::STATE_FILENAME)
        {
            continue;
        }
        let target = dst.join(&name);
        let ty = entry
            .file_type()
            .map_err(|e| format!("stat {}: {e}", path.display()))?;
        if ty.is_dir() {
            copied += copy_dir_recursive(&path, &target)?;
        } else if ty.is_file() {
            // If copying a shimmed folder, copy Discord-original.exe as real Discord.exe
            if name_str.eq_ignore_ascii_case("Discord.exe")
                && pv_shim::is_shim_file(&path)
                && src.join("Discord-original.exe").is_file()
            {
                continue;
            }
            let out_target = if name_str.eq_ignore_ascii_case("Discord-original.exe") {
                dst.join("Discord.exe")
            } else {
                target
            };
            fs::copy(&path, &out_target)
                .map_err(|e| format!("copy {} -> {}: {e}", path.display(), out_target.display()))?;
            copied += 1;
        }
    }
    Ok(copied)
}

pub fn is_dir_empty(dir: &Path) -> Result<bool, String> {
    if !dir.exists() {
        return Ok(true);
    }
    if !dir.is_dir() {
        return Err(format!("path is not a directory: {}", dir.display()));
    }
    let mut entries = fs::read_dir(dir).map_err(|e| format!("read dir {}: {e}", dir.display()))?;
    Ok(entries.next().is_none())
}

fn isolated_registry_path() -> Option<PathBuf> {
    default_installed_dir().map(|d| d.join("isolated-paths.txt"))
}

pub fn load_registered_isolated_paths() -> Vec<PathBuf> {
    let Some(reg) = isolated_registry_path() else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(&reg) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut changed = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let p = PathBuf::from(trimmed);
        if p.is_dir() && p.join(ISOLATED_MARKER).is_file() {
            if !out.contains(&p) {
                out.push(p);
            }
        } else {
            changed = true;
        }
    }
    if changed {
        let body = out
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\n");
        let _ = fs::write(&reg, if body.is_empty() { String::new() } else { format!("{body}\n") });
    }
    out
}

pub fn register_isolated_path(dest_dir: &Path) {
    let Some(reg) = isolated_registry_path() else {
        return;
    };
    if let Some(parent) = reg.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut list = load_registered_isolated_paths();
    let norm = dest_dir.to_path_buf();
    if !list.contains(&norm) {
        list.push(norm);
    }
    let body = list
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    let _ = fs::write(&reg, format!("{body}\n"));
}

pub fn unregister_isolated_path(dest_dir: &Path) {
    let Some(reg) = isolated_registry_path() else {
        return;
    };
    let Ok(raw) = fs::read_to_string(&reg) else {
        return;
    };
    let target = dest_dir.to_string_lossy().to_ascii_lowercase();
    let kept: Vec<&str> = raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && l.to_ascii_lowercase() != target)
        .collect();
    let body = if kept.is_empty() {
        String::new()
    } else {
        format!("{}\n", kept.join("\n"))
    };
    let _ = fs::write(&reg, body);
}

fn custom_registry_path() -> Option<PathBuf> {
    default_installed_dir().map(|d| d.join("custom-paths.txt"))
}

pub fn load_custom_paths() -> Vec<PathBuf> {
    let Some(reg) = custom_registry_path() else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(&reg) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut changed = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let p = PathBuf::from(trimmed);
        if p.is_file() && is_allowed_phoenix_exe(&p) {
            if !out.contains(&p) {
                out.push(p);
            }
        } else {
            changed = true;
        }
    }
    if changed {
        let body = out
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\n");
        let _ = fs::write(
            &reg,
            if body.is_empty() {
                String::new()
            } else {
                format!("{body}\n")
            },
        );
    }
    out
}

pub fn save_custom_path(exe: &Path) {
    let Some(reg) = custom_registry_path() else {
        return;
    };
    if let Some(parent) = reg.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut list = load_custom_paths();
    let norm = exe.to_path_buf();
    if !list.contains(&norm) {
        list.push(norm);
    }
    let body = list
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    let _ = fs::write(&reg, format!("{body}\n"));
}

pub fn remove_custom_path(exe: &Path) {
    let Some(reg) = custom_registry_path() else {
        return;
    };
    let target = exe.to_string_lossy().to_ascii_lowercase();
    let kept: Vec<PathBuf> = load_custom_paths()
        .into_iter()
        .filter(|p| p.to_string_lossy().to_ascii_lowercase() != target)
        .collect();
    let body = kept
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    let _ = fs::write(
        &reg,
        if body.is_empty() {
            String::new()
        } else {
            format!("{body}\n")
        },
    );
}

fn hidden_registry_path() -> Option<PathBuf> {
    default_installed_dir().map(|d| d.join("hidden-paths.txt"))
}

pub fn load_hidden_paths() -> Vec<PathBuf> {
    let Some(reg) = hidden_registry_path() else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(&reg) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let p = PathBuf::from(trimmed);
        if !out
            .iter()
            .any(|x: &PathBuf| x.to_string_lossy().eq_ignore_ascii_case(trimmed))
        {
            out.push(p);
        }
    }
    out
}

fn write_hidden_paths(list: &[PathBuf]) {
    let Some(reg) = hidden_registry_path() else {
        return;
    };
    if let Some(parent) = reg.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let body = list
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    let _ = fs::write(
        &reg,
        if body.is_empty() {
            String::new()
        } else {
            format!("{body}\n")
        },
    );
}

pub fn save_hidden_path(exe: &Path) {
    let mut list = load_hidden_paths();
    let target = exe.to_string_lossy().to_ascii_lowercase();
    if !list
        .iter()
        .any(|p| p.to_string_lossy().to_ascii_lowercase() == target)
    {
        list.push(exe.to_path_buf());
        write_hidden_paths(&list);
    }
}

pub fn remove_hidden_path(exe: &Path) {
    let target = exe.to_string_lossy().to_ascii_lowercase();
    let list: Vec<PathBuf> = load_hidden_paths()
        .into_iter()
        .filter(|p| p.to_string_lossy().to_ascii_lowercase() != target)
        .collect();
    write_hidden_paths(&list);
}

pub fn clear_hidden_paths() {
    write_hidden_paths(&[]);
}

/// Resolves the root directory of a user-created isolated copy (must carry `.pv-isolated`
/// and must never be inside `%LOCALAPPDATA%\Discord`).
pub fn resolve_isolated_root(exe: &Path) -> Option<PathBuf> {
    if !is_isolated_local_exe(exe) || is_official_phoenix_exe(exe) {
        return None;
    }
    let app_dir = exe.parent()?;
    if !app_dir.join(ISOLATED_MARKER).is_file() {
        return None;
    }
    if let Some(parent) = app_dir.parent() {
        if parent.join(ISOLATED_MARKER).is_file() {
            return Some(parent.to_path_buf());
        }
    }
    Some(app_dir.to_path_buf())
}

/// Deletes an isolated PhoenixVencord copy identified by `exe` (must have `.pv-isolated`).
pub fn delete_isolated_copy(exe: &Path) -> Result<PathBuf, String> {
    let root = resolve_isolated_root(exe).ok_or_else(|| {
        format!(
            "refusing to delete non-isolated or unmarked directory for: {}",
            exe.display()
        )
    })?;
    let stack = path_stack(&root);
    if stack
        .windows(3)
        .any(|w| w[0] == "appdata" && w[1] == "local" && w[2] == "discord")
    {
        return Err("refusing to delete inside official Discord directory".into());
    }
    fs::remove_dir_all(&root)
        .map_err(|e| format!("failed to remove isolated directory {}: {e}", root.display()))?;
    unregister_isolated_path(&root);
    Ok(root)
}

fn count_files_recursive(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut count = 0;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            count += count_files_recursive(&p);
        } else if p.is_file() {
            count += 1;
        }
    }
    count
}

fn finalize_isolated_copy(
    src_bundle_dir: &Path,
    dest_dir: &Path,
    app_dest: &Path,
    files_copied: usize,
    progress: &mut dyn FnMut(&str),
) -> Result<IsolatedOutcome, String> {
    let real_exe = app_dest.join("Discord.exe");
    if !real_exe.is_file() {
        return Err(format!(
            "isolated directory is missing Discord.exe: {}",
            real_exe.display()
        ));
    }
    let ver_dir_name = app_dest
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("phoenix-isolated");

    // Mark both app_dest and dest_dir so pv-inject and pv-launcher recognize this
    // isolated copy regardless of where the user chose to place it.
    let marker_content = "isolated\n";
    let _ = fs::write(dest_dir.join(ISOLATED_MARKER), marker_content);
    fs::write(app_dest.join(ISOLATED_MARKER), marker_content)
        .map_err(|e| format!("write isolated marker: {e}"))?;

    progress("Installing isolated PhoenixVencord bundle...");
    let bundle_dest = dest_dir.join("pv-bundle");
    let _ = install_bundle(src_bundle_dir, &bundle_dest, &real_exe)?;

    let cmd_path = dest_dir.join("Launch-Isolated.cmd");
    let cmd_body = format!(
        "@echo off\r\nsetlocal\r\nset \"PV_MODE=net-active\"\r\nset \"PV_CONFIG=%~dp0pv-bundle\\config.toml\"\r\nset \"PV_LOG=%~dp0pv-bundle\\pv-loader.log\"\r\n\"%~dp0pv-bundle\\pv-inject.exe\" \"%~dp0{ver_dir_name}\\Discord.exe\" \"%~dp0pv-bundle\\pv_loader.dll\" -- --no-store --secrets file %*\r\n"
    );
    fs::write(&cmd_path, cmd_body).map_err(|e| format!("write Launch-Isolated.cmd: {e}"))?;
    register_isolated_path(dest_dir);

    Ok(IsolatedOutcome {
        dest_dir: dest_dir.to_path_buf(),
        discord_exe: real_exe,
        bundle_dir: bundle_dest,
        files_copied,
    })
}

/// Creates a self-contained isolated PhoenixVencord copy directly under `dest_dir`
/// by downloading official Discord Phoenix without requiring any existing local install.
pub fn create_isolated_standalone(
    src_bundle_dir: &Path,
    dest_dir: &Path,
    progress: &mut dyn FnMut(&str),
) -> Result<IsolatedOutcome, String> {
    let dest_stack = path_stack(dest_dir);
    if dest_stack
        .windows(3)
        .any(|w| w[0] == "appdata" && w[1] == "local" && w[2] == "discord")
    {
        return Err("refusing to create isolated copy inside official Discord directory".into());
    }
    if !is_dir_empty(dest_dir)? {
        return Err(format!(
            "target folder is not empty: {}",
            dest_dir.display()
        ));
    }
    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("create isolated dir {}: {e}", dest_dir.display()))?;
    let (install, _) = phoenix_download::ensure_or_download_phoenix(dest_dir, progress)?;
    let app_dest = &install.root;
    let files_copied = count_files_recursive(app_dest);
    finalize_isolated_copy(src_bundle_dir, dest_dir, app_dest, files_copied, progress)
}

/// Creates a self-contained isolated PhoenixVencord copy under `dest_dir`
/// (e.g. `<dest_dir>/phoenix-<ver>/Discord.exe` + `<dest_dir>/pv-bundle/` +
/// `Launch-Isolated.cmd`) without touching the official Discord installation.
/// Requires `dest_dir` to be empty (or not yet exist).
pub fn create_isolated_copy(
    src_bundle_dir: &Path,
    phoenix_exe: &Path,
    dest_dir: &Path,
    progress: &mut dyn FnMut(&str),
) -> Result<IsolatedOutcome, String> {
    if !is_allowed_phoenix_exe(phoenix_exe) {
        return Err(format!(
            "refusing unsupported Phoenix path: {}",
            phoenix_exe.display()
        ));
    }
    let dest_stack = path_stack(dest_dir);
    if dest_stack
        .windows(3)
        .any(|w| w[0] == "appdata" && w[1] == "local" && w[2] == "discord")
    {
        return Err("refusing to create isolated copy inside official Discord directory".into());
    }
    if !is_dir_empty(dest_dir)? {
        return Err(format!(
            "target folder is not empty: {}",
            dest_dir.display()
        ));
    }
    let Some(phoenix_src_dir) = phoenix_exe.parent() else {
        return Err("invalid Phoenix executable path".into());
    };
    if !phoenix_src_dir.is_dir() {
        return Err(format!(
            "Phoenix directory not found: {}",
            phoenix_src_dir.display()
        ));
    }
    let ver_dir_name = phoenix_src_dir
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("phoenix-isolated");
    let app_dest = dest_dir.join(ver_dir_name);

    progress("Copying Discord Phoenix runtime files...");
    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("create isolated dir {}: {e}", dest_dir.display()))?;
    let files_copied = copy_dir_recursive(phoenix_src_dir, &app_dest)?;

    finalize_isolated_copy(src_bundle_dir, dest_dir, &app_dest, files_copied, progress)
}

/// Installs the installed edition into `dest_dir` from `src_dir`. When
/// `discord_dir` is given, also ensures Discord defaults to Phoenix. Shortcuts
/// are optional so tests can run against temporary fixtures.
pub fn install_installed_edition(
    src_dir: &Path,
    dest_dir: &Path,
    phoenix_exe: &Path,
    discord_dir: Option<&Path>,
    create_shortcuts: bool,
) -> Result<InstalledOutcome, String> {
    let mut files = install_bundle(src_dir, dest_dir, phoenix_exe)?;
    let marker = dest_dir.join(EDITION_MARKER);
    fs::write(&marker, "installed\n").map_err(|e| format!("write edition marker: {e}"))?;
    if !files.contains(&marker) {
        files.push(marker);
    }
    let default_changed = if let Some(discord_dir) = discord_dir {
        ensure_default_phoenix(discord_dir)?
    } else {
        false
    };
    let auto_inject = if let Some(discord_dir) = discord_dir {
        Some(pv_shim::install_auto_inject(discord_dir, dest_dir)?)
    } else {
        None
    };
    let mut shortcuts = Vec::new();
    if create_shortcuts {
        clean_desktop_shortcuts();
        let target = dest_dir.join("Launch-PhoenixVencord.cmd");
        for link in shortcut_paths() {
            create_shortcut(&link, &target, dest_dir)?;
            shortcuts.push(link);
        }
    }
    Ok(InstalledOutcome {
        dest_dir: dest_dir.to_path_buf(),
        files,
        default_changed,
        shortcuts,
        auto_inject,
    })
}

fn is_current_exe(path: &Path) -> bool {
    let Ok(current) = env::current_exe() else {
        return false;
    };
    if path == current {
        return true;
    }
    match (fs::canonicalize(path), fs::canonicalize(&current)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Removes only PhoenixVencord artifacts from `dest_dir` (and installed-edition
/// shortcuts). Always preserves `config.toml` and the Phoenix installation.
/// If the Installed edition replaced `<discord_dir>\Discord.exe` with the
/// auto-inject shim, the official launcher is restored first; if restoration
/// cannot be done safely, uninstall aborts before removing bundle files.
pub fn uninstall_bundle(dest_dir: &Path) -> Result<usize, String> {
    uninstall_bundle_with_shortcuts(dest_dir, &shortcut_paths())
}

fn uninstall_bundle_with_shortcuts(
    dest_dir: &Path,
    shortcuts: &[PathBuf],
) -> Result<usize, String> {
    if !dest_dir.exists() {
        return Ok(0);
    }
    let was_installed = detect_edition(dest_dir) == Edition::Installed;
    pv_shim::uninstall_auto_inject(dest_dir)?;
    let mut removed = 0usize;
    for name in [
        "pv-inject.exe",
        "pv_loader.dll",
        "Launch-PhoenixVencord.cmd",
        "pv-launcher.exe",
        "pv-shim.exe",
        pv_shim::STATE_FILENAME,
        EDITION_MARKER,
        VERSION_MARKER,
    ] {
        let p = dest_dir.join(name);
        if p.is_file() && !is_current_exe(&p) {
            fs::remove_file(&p).map_err(|e| format!("remove {name}: {e}"))?;
            removed += 1;
        }
    }
    if was_installed {
        for link in shortcuts {
            if link.is_file() {
                fs::remove_file(link)
                    .map_err(|e| format!("remove shortcut {}: {e}", link.display()))?;
                removed += 1;
            }
        }
    }
    Ok(removed)
}

fn current_dir() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Resolves the Phoenix executable for installation. An explicit path is
/// validated without downloading. When no path is given, an existing official
/// install is reused; if none exists, the latest official stable package is
/// downloaded, verified, and installed under `%LOCALAPPDATA%\Discord`.
fn resolve_phoenix_for_install_in(
    explicit: Option<PathBuf>,
    discord_dir: Option<PathBuf>,
    check_updates: bool,
    progress: &mut dyn FnMut(&str),
) -> Result<PathBuf, String> {
    if let Some(exe) = explicit {
        if !is_allowed_phoenix_exe(&exe) {
            return Err(format!(
                "refusing unsupported Phoenix path: {} (expected %LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe or an isolated local copy)",
                exe.display()
            ));
        }
        if !exe.is_file() {
            return Err(format!("Phoenix executable not found: {}", exe.display()));
        }
        return Ok(exe);
    }
    let discord_dir = discord_dir
        .ok_or("LOCALAPPDATA is not set; cannot locate or download Discord Phoenix")?;
    let (install, downloaded) = if check_updates {
        phoenix_download::ensure_latest_phoenix(&discord_dir, progress)?
    } else {
        phoenix_download::ensure_or_download_phoenix(&discord_dir, progress)?
    };
    if downloaded {
        progress(&format!(
            "Installed official Phoenix {} to {}",
            install.version,
            install.root.display()
        ));
    }
    Ok(install.exe)
}

fn resolve_phoenix_for_install(
    explicit: Option<PathBuf>,
    progress: &mut dyn FnMut(&str),
) -> Result<PathBuf, String> {
    resolve_phoenix_for_install_in(explicit, default_discord_dir(), true, progress)
}

#[cfg(windows)]
fn attach_parent_console_if_needed(args: &[String]) {
    if args.is_empty() || matches!(args.first().map(String::as_str), Some("gui")) {
        return;
    }
    extern "system" {
        fn AttachConsole(dw_process_id: u32) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    #[cfg(windows)]
    attach_parent_console_if_needed(&args);
    if args.is_empty() {
        gui::run_gui();
        return;
    }
    let cmd = args.first().map(String::as_str).unwrap_or("status");

    match cmd {
        "gui" => {
            gui::run_gui();
        }
        "status" | "discover" => {
            let exe_dir = current_dir();
            println!(
                "Edition: {} ({}; marker={})",
                detect_edition(&exe_dir).label(),
                exe_dir.display(),
                EDITION_MARKER
            );
            if let Some(dir) = default_installed_dir() {
                println!("Default installed dir: {}", dir.display());
            }
            if let Some(dir) = default_discord_dir() {
                let installs = discover_phoenix_under(&dir);
                println!("Official Phoenix installs (read-only): {}", installs.len());
                for ins in installs {
                    println!("  - version={} exe={}", ins.version, ins.exe.display());
                }
                let settings = dir.join("launcher_settings.toml");
                if let Ok(content) = fs::read_to_string(&settings) {
                    if let Some(line) = content.lines().find(|l| is_distribution_line(l)) {
                        println!("Discord launcher setting: {}", line.trim());
                    }
                }
            }
            if let Some(dir) = default_installed_dir() {
                if dir.is_dir() {
                    println!(
                        "Auto-inject (normal Discord.exe launch): {}",
                        pv_shim::auto_inject_status(&dir).label()
                    );
                }
            }
            let plugins = builtin_plugins();
            let cfg = pv_plugins::default_config();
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
        "install" | "setup" => {
            let src_dir = current_dir();
            let Some(dest) = default_installed_dir() else {
                eprintln!("LOCALAPPDATA is not set; cannot determine install directory");
                std::process::exit(1);
            };
            let exe = args.get(1).map(PathBuf::from);
            let mut progress = |msg: &str| println!("{msg}");
            let phoenix_exe = match resolve_phoenix_for_install(exe, &mut progress) {
                Ok(exe) => exe,
                Err(e) => {
                    eprintln!("install failed: {e}");
                    std::process::exit(1);
                }
            };
            let discord_dir = default_discord_dir();
            match install_installed_edition(
                &src_dir,
                &dest,
                &phoenix_exe,
                discord_dir.as_deref(),
                true,
            ) {
                Ok(outcome) => {
                    println!(
                        "Installed PhoenixVencord (Installed edition) to {} ({} files)",
                        outcome.dest_dir.display(),
                        outcome.files.len()
                    );
                    println!(
                        "Discord default Phoenix setting: {}",
                        if outcome.default_changed {
                            "updated to distribution = \"phoenix\""
                        } else {
                            "already distribution = \"phoenix\""
                        }
                    );
                    if let Some(auto) = &outcome.auto_inject {
                        println!(
                            "Auto-inject (normal Discord.exe launch): {}",
                            auto.label()
                        );
                    }
                    for shortcut in outcome.shortcuts {
                        println!("  shortcut: {}", shortcut.display());
                    }
                }
                Err(e) => {
                    eprintln!("install failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        "install-portable" => {
            let src_dir = current_dir();
            let dest = args
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(|| src_dir.clone());
            let exe = args.get(2).map(PathBuf::from);
            let mut progress = |msg: &str| println!("{msg}");
            let phoenix_exe = match resolve_phoenix_for_install(exe, &mut progress) {
                Ok(exe) => exe,
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            };
            let edition = detect_edition(&dest);
            match install_bundle(&src_dir, &dest, &phoenix_exe) {
                Ok(files) => {
                    println!(
                        "Installed PhoenixVencord ({}) to {} ({} files):",
                        edition.label(),
                        dest.display(),
                        files.len()
                    );
                    for f in files {
                        println!("  - {}", f.display());
                    }
                    if edition == Edition::Installed {
                        if let Some(discord_dir) = default_discord_dir() {
                            match pv_shim::install_auto_inject(&discord_dir, &dest) {
                                Ok(outcome) => println!(
                                    "Auto-inject (normal Discord.exe launch): {}",
                                    outcome.label()
                                ),
                                Err(e) => {
                                    eprintln!("auto-inject failed: {e}");
                                    std::process::exit(1);
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    eprintln!("install-portable failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        "update-phoenix" => {
            let discord_dir = args
                .get(1)
                .map(PathBuf::from)
                .or_else(default_discord_dir);
            let Some(discord_dir) = discord_dir else {
                eprintln!("no Discord directory found; pass <discord-dir>");
                std::process::exit(1);
            };
            let mut progress = |msg: &str| println!("{msg}");
            match phoenix_download::ensure_latest_phoenix(&discord_dir, &mut progress) {
                Ok((install, updated)) => {
                    if updated {
                        println!(
                            "Updated official Phoenix to {} at {}",
                            install.version,
                            install.root.display()
                        );
                        if let Some(installed_dir) = default_installed_dir() {
                            if installed_dir.is_dir()
                                && detect_edition(&installed_dir) == Edition::Installed
                            {
                                match pv_shim::install_auto_inject(&discord_dir, &installed_dir) {
                                    Ok(outcome) => println!(
                                        "Auto-inject updated for {}: {}",
                                        install.version,
                                        outcome.label()
                                    ),
                                    Err(e) => {
                                        eprintln!("auto-inject update failed: {e}");
                                        std::process::exit(1);
                                    }
                                }
                            }
                        }
                    } else {
                        println!(
                            "Official Phoenix is already up to date ({}) at {}",
                            install.version,
                            install.root.display()
                        );
                    }
                }
                Err(e) => {
                    eprintln!("update-phoenix failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        "set-default" => {
            let discord_dir = args
                .get(1)
                .map(PathBuf::from)
                .or_else(default_discord_dir);
            let Some(discord_dir) = discord_dir else {
                eprintln!("no Discord directory found; pass <discord-dir>");
                std::process::exit(1);
            };
            match ensure_default_phoenix(&discord_dir) {
                Ok(true) => println!(
                    "Updated launcher_settings.toml to distribution = \"phoenix\" in {}",
                    discord_dir.display()
                ),
                Ok(false) => println!(
                    "launcher_settings.toml already defaults to phoenix in {}",
                    discord_dir.display()
                ),
                Err(e) => {
                    eprintln!("set-default failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        "launch" => {
            let dest = current_dir();
            let passthrough: Vec<String> = args.iter().skip(1).cloned().collect();
            let hint = env::var_os("PV_PHOENIX").map(PathBuf::from);
            let phoenix = match resolve_launch_phoenix_in(
                default_discord_dir().as_deref(),
                hint.as_deref(),
            ) {
                Ok(exe) => exe,
                Err(e) => {
                    eprintln!("launch failed: {e}");
                    std::process::exit(1);
                }
            };
            if let Err(e) = launch_in_process(&dest, &phoenix, &passthrough) {
                eprintln!("launch failed: {e}");
                std::process::exit(1);
            }
        }
        "uninstall" => {
            let dest = args
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(current_dir);
            match uninstall_bundle(&dest) {
                Ok(n) => println!(
                    "Uninstalled {n} PhoenixVencord files from {} (Phoenix installation, config.toml, and official Discord.exe preserved/restored)",
                    dest.display()
                ),
                Err(e) => {
                    eprintln!("uninstall failed: {e}");
                    std::process::exit(1);
                }
            }
        }
        _ => {
            eprintln!("usage: pv-launcher [gui|status|discover|check-local <exe>|install [exe]|setup [exe]|install-portable [dest] [exe]|update-phoenix [discord-dir]|set-default [discord-dir]|launch [discord args...]|uninstall <dest>]");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_shim_bytes() -> Vec<u8> {
        let mut v = b"MZ".to_vec();
        v.extend_from_slice(pv_shim::SHIM_MARKER);
        v
    }

    #[test]
    fn allows_isolated_local_and_official_phoenix_paths() {
        assert!(is_isolated_local_exe(Path::new(
            r"C:\Users\Test\Downloads\Vencord\PhoenixVencord\local\phoenix-2.0.101652\Discord.exe"
        )));
        assert!(is_official_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\Discord.exe"
        )));
        assert!(is_official_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\Discord-original.exe"
        )));
        assert!(is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\Discord-original.exe"
        )));
        assert!(is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\Discord.exe"
        )));
        assert!(!is_isolated_local_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\Discord.exe"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\app-1.0.9275\Discord.exe"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\Downloads\somewhere\Discord.exe"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\Downloads\Vencord\PhoenixVencord\local\..\..\AppData\Local\Discord\phoenix-2.0.101652\Discord.exe"
        )) == false);
    }

    #[test]
    fn discovers_phoenix_directories() {
        let tmp = std::env::temp_dir().join("pv_launcher_test_discover");
        let _ = fs::remove_dir_all(&tmp);
        let p = tmp.join("phoenix-2.0.101652");
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("Discord.exe"), b"MZ").unwrap();

        // "2.0.99999" is numerically older than "2.0.101989" even though it
        // sorts later as a plain string.
        fs::create_dir_all(tmp.join("phoenix-2.0.99999")).unwrap();
        fs::write(tmp.join("phoenix-2.0.99999").join("Discord.exe"), b"MZ").unwrap();
        let found = discover_phoenix_under(&tmp);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].version, "2.0.99999");
        assert_eq!(found[1].version, "2.0.101652");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn launch_prefers_newest_official_and_falls_back_to_env_hint() {
        let base = std::env::temp_dir().join("pv_launcher_test_launch");
        let _ = fs::remove_dir_all(&base);
        let discord_dir = base.join("AppData").join("Local").join("Discord");
        for version in ["2.0.100000", "2.0.101989"] {
            let dir = discord_dir.join(format!("phoenix-{version}"));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("Discord.exe"), b"MZ").unwrap();
        }
        let newest = resolve_launch_phoenix_in(Some(&discord_dir), None).unwrap();
        assert_eq!(
            newest,
            discord_dir.join("phoenix-2.0.101989").join("Discord.exe")
        );

        let hint_dir = base
            .join("AppData")
            .join("Local")
            .join("Discord")
            .join("phoenix-2.0.999999");
        fs::create_dir_all(&hint_dir).unwrap();
        let hint_exe = hint_dir.join("Discord.exe");
        fs::write(&hint_exe, b"MZ").unwrap();
        let empty_discord = base.join("empty-discord");
        fs::create_dir_all(&empty_discord).unwrap();
        let from_hint = resolve_launch_phoenix_in(Some(&empty_discord), Some(&hint_exe)).unwrap();
        assert_eq!(from_hint, hint_exe);
        assert!(resolve_launch_phoenix_in(None, None).is_err());
        assert!(resolve_launch_phoenix_in(
            None,
            Some(Path::new(r"C:\Users\Test\AppData\Local\Discord\app-1.0.9275\Discord.exe"))
        )
        .is_err());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn detects_editions_and_preserves_phoenix_on_uninstall() {
        let base = std::env::temp_dir()
            .join("PhoenixVencord")
            .join("local")
            .join("pv_launcher_test_install");
        let _ = fs::remove_dir_all(&base);
        let src = base.join("src");
        let dst = base.join("dst");
        let phoenix_dir = base.join("phoenix-2.0.101652");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&phoenix_dir).unwrap();
        fs::write(src.join("pv-inject.exe"), b"MZ").unwrap();
        fs::write(src.join("pv_loader.dll"), b"MZ").unwrap();
        fs::write(src.join("pv-launcher.exe"), b"MZ").unwrap();
        fs::write(src.join("pv-shim.exe"), test_shim_bytes()).unwrap();
        let phoenix_exe = phoenix_dir.join("Discord.exe");
        fs::write(&phoenix_exe, b"MZ").unwrap();

        assert_eq!(detect_edition(&dst), Edition::Portable);
        let files = install_bundle(&src, &dst, &phoenix_exe).unwrap();
        assert_eq!(files.len(), 7);
        assert!(dst.join("config.toml").is_file());
        assert!(dst.join(VERSION_MARKER).is_file());
        let generated_cmd = fs::read_to_string(dst.join("Launch-PhoenixVencord.cmd")).unwrap();
        assert!(generated_cmd.contains("set \"PV_MODE=net-active\""));
        assert!(generated_cmd.contains("pv-launcher.exe\" launch"));
        assert!(!generated_cmd.contains("--start-minimized"));
        assert!(dst.join("pv-launcher.exe").is_file());
        let injected = inject_args(
            &dst,
            &phoenix_exe,
            &["--some-flag".to_string(), "value".to_string()],
        );
        let rendered: Vec<String> = injected
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(rendered[0], phoenix_exe.to_string_lossy());
        assert_eq!(rendered[1], dst.join("pv_loader.dll").to_string_lossy());
        assert!(!rendered.contains(&"--multi-instance".to_string()));
        assert!(!rendered.contains(&"--no-store".to_string()));
        assert!(!rendered.windows(2).any(|w| w == ["--secrets", "file"]));
        assert_eq!(&rendered[rendered.len() - 2..], &["--some-flag", "value"]);
        assert!(!rendered.iter().any(|a| a == "--start-minimized"));

        let refused = install_bundle(
            &src,
            &dst,
            Path::new(r"C:\Users\Test\AppData\Local\Discord\app-1.0.9275\Discord.exe"),
        );
        assert!(refused.is_err());

        // Official-path install is accepted by the product path policy.
        let official_fixture = base
            .join("AppData")
            .join("Local")
            .join("Discord")
            .join("phoenix-2.0.101989");
        fs::create_dir_all(&official_fixture).unwrap();
        let official_exe = official_fixture.join("Discord.exe");
        fs::write(&official_exe, b"MZ").unwrap();
        assert!(is_allowed_phoenix_exe(&official_exe));
        let dst2 = base.join("dst2");
        let accepted = install_bundle(&src, &dst2, &official_exe).unwrap();
        assert_eq!(accepted.len(), 7);

        let removed = uninstall_bundle_with_shortcuts(&dst, &[]).unwrap();
        assert_eq!(removed, 6);
        assert!(dst.join("config.toml").is_file());
        assert!(!dst.join("pv-inject.exe").exists());
        assert!(!dst.join("pv-shim.exe").exists());
        assert!(phoenix_exe.is_file());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn install_bundle_falls_back_to_embedded_when_src_dir_empty() {
        let base = std::env::temp_dir()
            .join("PhoenixVencord")
            .join("local")
            .join("pv_launcher_test_single_file");
        let _ = fs::remove_dir_all(&base);
        let empty_src = base.join("empty_src");
        let dst = base.join("dst");
        let phoenix_dir = base.join("phoenix-2.0.102170");
        fs::create_dir_all(&empty_src).unwrap();
        fs::create_dir_all(&phoenix_dir).unwrap();
        let phoenix_exe = phoenix_dir.join("Discord.exe");
        fs::write(&phoenix_exe, b"MZ").unwrap();

        assert!(embedded_bundle::EMBED_PV_INJECT.is_some());
        assert!(embedded_bundle::EMBED_PV_LOADER.is_some());
        assert!(embedded_bundle::EMBED_PV_SHIM.is_some());

        let files = install_bundle(&empty_src, &dst, &phoenix_exe).unwrap();
        assert_eq!(files.len(), 7);
        assert!(dst.join("pv-inject.exe").is_file());
        assert!(dst.join("pv_loader.dll").is_file());
        assert!(dst.join("pv-shim.exe").is_file());
        assert!(dst.join("pv-launcher.exe").is_file());
        assert!(dst.join("config.toml").is_file());
        assert!(dst.join("Launch-PhoenixVencord.cmd").is_file());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn restore_non_phoenix_default_restores_backup_and_strips_phoenix_line() {
        let base = std::env::temp_dir()
            .join("PhoenixVencord")
            .join("local")
            .join("pv_launcher_test_restore_non_phoenix");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        let settings = base.join("launcher_settings.toml");
        fs::write(&settings, "other = true\n").unwrap();
        assert!(ensure_default_phoenix(&base).unwrap());
        assert!(fs::read_to_string(&settings).unwrap().contains("distribution = \"phoenix\""));
        assert!(base.join("launcher_settings.toml.pv-backup").is_file());

        assert!(restore_non_phoenix_default(&base).unwrap());
        let restored = fs::read_to_string(&settings).unwrap();
        assert_eq!(restored, "other = true\n");
        assert!(!base.join("launcher_settings.toml.pv-backup").exists());

        // Also works without backup by stripping distribution = "phoenix"
        fs::write(&settings, "distribution = \"phoenix\"\nfoo = 1\n").unwrap();
        assert!(restore_non_phoenix_default(&base).unwrap());
        assert_eq!(fs::read_to_string(&settings).unwrap(), "foo = 1\n");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn installed_edition_writes_marker_and_sets_phoenix_default() {
        let base = std::env::temp_dir()
            .join("PhoenixVencord")
            .join("local")
            .join("pv_launcher_test_installed");
        let _ = fs::remove_dir_all(&base);
        let src = base.join("src");
        let dst = base.join("installed");
        let phoenix_dir = base.join("phoenix-2.0.101652");
        let discord_dir = base.join("discord-config");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&phoenix_dir).unwrap();
        fs::create_dir_all(&discord_dir).unwrap();
        fs::write(src.join("pv-inject.exe"), b"MZ").unwrap();
        fs::write(src.join("pv_loader.dll"), b"MZ").unwrap();
        fs::write(src.join("pv-launcher.exe"), b"MZ").unwrap();
        fs::write(src.join("pv-shim.exe"), test_shim_bytes()).unwrap();
        let phoenix_exe = phoenix_dir.join("Discord.exe");
        fs::write(&phoenix_exe, b"MZ").unwrap();
        let official_root = b"MZ official root launcher";
        fs::write(discord_dir.join("Discord.exe"), official_root).unwrap();
        fs::write(
            discord_dir.join("launcher_settings.toml"),
            "distribution = \"app\"\r\n# keep me\r\nother = 1\r\n",
        )
        .unwrap();

        let outcome = install_installed_edition(
            &src,
            &dst,
            &phoenix_exe,
            Some(&discord_dir),
            false,
        )
        .unwrap();
        assert!(outcome.default_changed);
        assert_eq!(detect_edition(&dst), Edition::Installed);
        assert_eq!(outcome.auto_inject, Some(pv_shim::AutoInjectOutcome::Applied));
        assert_eq!(
            fs::read(discord_dir.join("Discord.exe")).unwrap(),
            test_shim_bytes()
        );
        assert_eq!(
            fs::read(discord_dir.join(pv_shim::BACKUP_FILENAME)).unwrap(),
            official_root
        );
        assert_eq!(
            pv_shim::auto_inject_status(&dst),
            pv_shim::AutoInjectStatus::Active
        );
        let settings = fs::read_to_string(discord_dir.join("launcher_settings.toml")).unwrap();
        assert!(settings.contains("distribution = \"phoenix\""));
        assert!(settings.contains("# keep me"));
        assert!(settings.contains("other = 1"));
        assert!(discord_dir.join("launcher_settings.toml.pv-backup").is_file());

        // Idempotent second run.
        let second = install_installed_edition(
            &src,
            &dst,
            &phoenix_exe,
            Some(&discord_dir),
            false,
        )
        .unwrap();
        assert!(!second.default_changed);
        assert_eq!(
            second.auto_inject,
            Some(pv_shim::AutoInjectOutcome::AlreadyActive)
        );

        let removed = uninstall_bundle_with_shortcuts(&dst, &[]).unwrap();
        assert_eq!(removed, 7);
        assert!(dst.join("config.toml").is_file());
        assert!(!dst.join("pv-shim.exe").exists());
        assert!(!dst.join(pv_shim::STATE_FILENAME).exists());
        assert_eq!(detect_edition(&dst), Edition::Portable);
        assert_eq!(
            fs::read(discord_dir.join("Discord.exe")).unwrap(),
            official_root
        );
        assert!(!discord_dir.join(pv_shim::BACKUP_FILENAME).exists());
        assert!(phoenix_exe.is_file());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn installed_edition_uninstall_preserves_newer_official_launcher() {
        let base = std::env::temp_dir()
            .join("PhoenixVencord")
            .join("local")
            .join("pv_launcher_test_installed_official_update");
        let _ = fs::remove_dir_all(&base);
        let src = base.join("src");
        let dst = base.join("installed");
        let phoenix_dir = base.join("phoenix-2.0.101652");
        let discord_dir = base.join("discord-config");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&phoenix_dir).unwrap();
        fs::create_dir_all(&discord_dir).unwrap();
        fs::write(src.join("pv-inject.exe"), b"MZ").unwrap();
        fs::write(src.join("pv_loader.dll"), b"MZ").unwrap();
        fs::write(src.join("pv-launcher.exe"), b"MZ").unwrap();
        fs::write(src.join("pv-shim.exe"), test_shim_bytes()).unwrap();
        let phoenix_exe = phoenix_dir.join("Discord.exe");
        fs::write(&phoenix_exe, b"MZ").unwrap();
        fs::write(discord_dir.join("Discord.exe"), b"MZ official v1").unwrap();

        install_installed_edition(&src, &dst, &phoenix_exe, Some(&discord_dir), false).unwrap();
        // An official update replaces the shim before PhoenixVencord is uninstalled.
        let official_v2 = b"MZ official v2 from update";
        fs::write(discord_dir.join("Discord.exe"), official_v2).unwrap();
        assert_eq!(
            pv_shim::auto_inject_status(&dst),
            pv_shim::AutoInjectStatus::OverwrittenByOfficialUpdate
        );

        let removed = uninstall_bundle_with_shortcuts(&dst, &[]).unwrap();
        assert_eq!(removed, 7);
        assert_eq!(
            fs::read(discord_dir.join("Discord.exe")).unwrap(),
            official_v2
        );
        assert!(!discord_dir.join(pv_shim::BACKUP_FILENAME).exists());
        assert!(!dst.join(pv_shim::STATE_FILENAME).exists());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn install_resolver_reuses_existing_or_explicit_phoenix_without_download() {
        let tmp = std::env::temp_dir().join("pv_launcher_test_resolver");
        let _ = fs::remove_dir_all(&tmp);
        let discord_dir = tmp.join("Discord");
        let existing = discord_dir.join("phoenix-2.0.999994");
        fs::create_dir_all(&existing).unwrap();
        fs::write(existing.join("Discord.exe"), b"MZ").unwrap();
        let resolved = resolve_phoenix_for_install_in(
            None,
            Some(discord_dir.clone()),
            false,
            &mut |msg| panic!("existing install must not download: {msg}"),
        )
        .unwrap();
        assert_eq!(resolved, existing.join("Discord.exe"));

        // Explicit paths are validated and returned without touching discord_dir.
        let explicit_fixture = tmp
            .join("AppData")
            .join("Local")
            .join("Discord")
            .join("phoenix-2.0.999993");
        fs::create_dir_all(&explicit_fixture).unwrap();
        let explicit_exe = explicit_fixture.join("Discord.exe");
        fs::write(&explicit_exe, b"MZ").unwrap();
        let resolved = resolve_phoenix_for_install_in(
            Some(explicit_exe.clone()),
            None,
            false,
            &mut |msg| panic!("explicit path must not download: {msg}"),
        )
        .unwrap();
        assert_eq!(resolved, explicit_exe);

        assert!(resolve_phoenix_for_install_in(
            Some(explicit_fixture.join("missing.exe")),
            None,
            false,
            &mut |_| {}
        )
        .is_err());
        assert!(resolve_phoenix_for_install_in(
            Some(PathBuf::from(r"C:\Users\Test\Downloads\Discord.exe")),
            None,
            false,
            &mut |_| {}
        )
        .is_err());
        assert!(resolve_phoenix_for_install_in(None, None, false, &mut |_| {}).is_err());
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn refuses_ambiguous_launcher_settings() {
        let tmp = std::env::temp_dir().join("pv_launcher_test_multi_dist");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(
            tmp.join("launcher_settings.toml"),
            "distribution = \"app\"\ndistribution = \"phoenix\"\n",
        )
        .unwrap();
        assert!(ensure_default_phoenix(&tmp).is_err());
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn create_isolated_copy_copies_runtime_and_writes_marker_and_launcher() {
        let tmp = std::env::temp_dir().join("pv_launcher_test_isolated_copy");
        let _ = fs::remove_dir_all(&tmp);
        let src_bundle = tmp.join("src_bundle");
        let official_root = tmp.join("AppData").join("Local").join("Discord").join("phoenix-2.0.102170");
        let iso_dest = tmp.join("MyIsolatedPhoenix");
        fs::create_dir_all(&src_bundle).unwrap();
        fs::create_dir_all(&official_root).unwrap();
        for name in ["pv-inject.exe", "pv_loader.dll", "pv-shim.exe"] {
            fs::write(src_bundle.join(name), b"bin").unwrap();
        }
        // Simulate a shimmed official install (Discord.exe is shim, Discord-original.exe is real)
        fs::write(official_root.join("Discord.exe"), test_shim_bytes()).unwrap();
        fs::write(official_root.join("Discord-original.exe"), b"MZreal-discord").unwrap();
        fs::write(official_root.join("extra.dll"), b"dll").unwrap();

        let official_exe = official_root.join("Discord.exe");
        let mut stages = Vec::new();
        let outcome = create_isolated_copy(&src_bundle, &official_exe, &iso_dest, &mut |s| {
            stages.push(s.to_string());
        })
        .unwrap();

        assert!(!stages.is_empty());
        assert!(outcome.discord_exe.is_file());
        assert_eq!(fs::read(&outcome.discord_exe).unwrap(), b"MZreal-discord");
        assert!(outcome.dest_dir.join(ISOLATED_MARKER).is_file());
        assert!(outcome.bundle_dir.join("pv-inject.exe").is_file());
        assert!(outcome.bundle_dir.join("pv_loader.dll").is_file());
        assert!(outcome.dest_dir.join("Launch-Isolated.cmd").is_file());
        assert!(is_isolated_local_exe(&outcome.discord_exe));
        assert!(is_allowed_phoenix_exe(&outcome.discord_exe));

        // Second creation in the same non-empty folder must be refused
        assert!(create_isolated_copy(&src_bundle, &official_exe, &iso_dest, &mut |_| {}).is_err());

        // delete_isolated_copy removes the isolated root cleanly
        let deleted = delete_isolated_copy(&outcome.discord_exe).unwrap();
        assert_eq!(deleted, iso_dest);
        assert!(!iso_dest.exists());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn check_bundle_status_detects_not_installed_up_to_date_update_and_repair() {
        let base = std::env::temp_dir()
            .join("PhoenixVencord")
            .join("local")
            .join("pv_launcher_test_bundle_status");
        let _ = fs::remove_dir_all(&base);
        let src = base.join("src");
        let dst = base.join("installed");
        let phoenix_dir = base.join("phoenix-2.0.102170");
        let discord_dir = base.join("discord-config");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&dst).unwrap();
        fs::create_dir_all(&phoenix_dir).unwrap();
        fs::create_dir_all(&discord_dir).unwrap();

        fs::write(src.join("pv-inject.exe"), b"MZinject1").unwrap();
        fs::write(src.join("pv_loader.dll"), b"MZloader1").unwrap();
        fs::write(src.join("pv-launcher.exe"), b"MZlauncher1").unwrap();
        fs::write(src.join("pv-shim.exe"), test_shim_bytes()).unwrap();
        let phoenix_exe = phoenix_dir.join("Discord.exe");
        fs::write(&phoenix_exe, b"MZphoenix").unwrap();
        fs::write(discord_dir.join("Discord.exe"), b"MZofficial").unwrap();

        // 1. NotInstalled before install
        assert_eq!(
            check_bundle_status(&src, &dst, Some(&discord_dir), false),
            BundleStatus::NotInstalled
        );

        // 2. UpToDate after install
        install_installed_edition(&src, &dst, &phoenix_exe, Some(&discord_dir), false).unwrap();
        assert_eq!(
            check_bundle_status(&src, &dst, Some(&discord_dir), false),
            BundleStatus::UpToDate {
                version: env!("CARGO_PKG_VERSION").to_string()
            }
        );

        // 3. NeedsRepair when config.toml is corrupted
        fs::write(dst.join("config.toml"), "not = [valid toml").unwrap();
        assert!(matches!(
            check_bundle_status(&src, &dst, Some(&discord_dir), false),
            BundleStatus::NeedsRepair { .. }
        ));

        // 4. repair_installed_edition backs up corrupted config and restores UpToDate
        repair_installed_edition(&src, &dst, &phoenix_exe, Some(&discord_dir), false).unwrap();
        assert!(dst.join("config.toml.pv-corrupt-backup").is_file());
        assert_eq!(
            check_bundle_status(&src, &dst, Some(&discord_dir), false),
            BundleStatus::UpToDate {
                version: env!("CARGO_PKG_VERSION").to_string()
            }
        );

        // 5. NeedsRepair when installed pv_loader.dll is corrupted on disk
        fs::write(dst.join("pv_loader.dll"), b"corrupted").unwrap();
        assert!(matches!(
            check_bundle_status(&src, &dst, Some(&discord_dir), false),
            BundleStatus::NeedsRepair { .. }
        ));
        repair_installed_edition(&src, &dst, &phoenix_exe, Some(&discord_dir), false).unwrap();

        // 6. UpdateAvailable when src has a newer pv_loader.dll
        fs::write(src.join("pv_loader.dll"), b"MZloader2").unwrap();
        assert!(matches!(
            check_bundle_status(&src, &dst, Some(&discord_dir), false),
            BundleStatus::UpdateAvailable { .. }
        ));

        // 7. NeedsRepair when official Discord update overwrites shim
        fs::write(src.join("pv_loader.dll"), b"MZloader1").unwrap();
        fs::write(discord_dir.join("Discord.exe"), b"MZofficial_v2").unwrap();
        assert!(matches!(
            check_bundle_status(&src, &dst, Some(&discord_dir), false),
            BundleStatus::NeedsRepair { .. }
        ));

        let _ = fs::remove_dir_all(&base);
    }
}
