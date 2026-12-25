//! `pv-shim`: file-based auto-inject for normal Discord launches.
//!
//! The Installed edition places the shim over:
//!
//! - root `%LOCALAPPDATA%\Discord\Discord.exe` (official launcher backed up as
//!   `Discord-original.exe`);
//! - every `phoenix-*\\Discord.exe` (real Phoenix binary renamed in place to
//!   `Discord-original.exe`, avoiding a second ~570 MB copy);
//! - every `app-*\\updater_launcher.exe` (backed up as
//!   `updater_launcher.exe.pv-backup`), so an official self-heal that copies the
//!   app updater launcher over root copies our shim instead of the official one.
//!
//! Existing installs that still use the legacy `Discord.exe.pv-backup` name are
//! migrated automatically to `Discord-original.exe`.
//!
//! A root shim launch injects the newest Phoenix runtime through the bundled
//! `pv-inject.exe`; a direct launch of a versioned `phoenix-*\\Discord.exe`
//! injects its own backed-up real binary; management/update arguments are
//! delegated to the backed-up official launcher. Before launching, the shim
//! performs a cheap check and repairs any unshimmed child directory (for
//! example a newly downloaded Phoenix version) through
//! [`install_auto_inject`], without staying resident.
//!
//! No registry values and no resident background processes are used.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const SHIM_FILENAME: &str = "pv-shim.exe";
pub const BACKUP_FILENAME: &str = "Discord-original.exe";
pub const UPDATE_EXE_FILENAME: &str = "Update.exe";
pub const UPDATE_BACKUP_FILENAME: &str = "Update-original.exe";
pub const PHOENIX_BACKUP_FILENAME: &str = "Discord-original.exe";
pub const LEGACY_BACKUP_FILENAME: &str = "Discord.exe.pv-backup";
pub const APP_UPDATER_EXE: &str = "updater_launcher.exe";
pub const APP_UPDATER_BACKUP_FILENAME: &str = "updater_launcher.exe.pv-backup";
pub const STATE_FILENAME: &str = "auto-inject.json";
pub const SHIM_MARKER: &[u8] = b"PHOENIXVENCORD_AUTO_INJECT_SHIM_V1";

/// Refuse to scan arbitrarily large files for the shim marker (Phoenix's
/// `Discord.exe` is hundreds of MB; the launcher/shim are well under 8 MiB).
const MAX_MARKER_SCAN: u64 = 8 * 1024 * 1024;
const MAX_BACKUP_BYTES: u64 = 64 * 1024 * 1024;
/// Sanity limit for a real Phoenix / updater executable that is renamed
/// behind a shim.
const MAX_SHIM_TARGET_BYTES: u64 = 4 * 1024 * 1024 * 1024;

const MANAGEMENT_FLAGS: &[&str] = &[
    "--install",
    "--uninstall",
    "--download",
    "--update",
    "--check",
    "--checkforupdate",
    "--updateself",
    "--createshortcut",
    "--removeshortcut",
    "--releasify",
    "--processstartandwait",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgDecision {
    /// Normal client launch; arguments after filtering are forwarded to Phoenix.
    Normal { client_args: Vec<String> },
    /// Let the official launcher handle the arguments unchanged.
    Delegate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchPlan {
    Inject {
        phoenix_exe: PathBuf,
        bundle_dir: PathBuf,
        client_args: Vec<String>,
        raw_args: Vec<String>,
    },
    Delegate {
        backup: PathBuf,
        args: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutoInjectOutcome {
    Applied,
    UpdatedShim,
    AlreadyActive,
    SkippedNoLauncher,
}

impl AutoInjectOutcome {
    pub fn label(&self) -> &'static str {
        match self {
            AutoInjectOutcome::Applied => "installed (official Discord.exe backed up)",
            AutoInjectOutcome::UpdatedShim => "shim updated (official backup preserved/updated)",
            AutoInjectOutcome::AlreadyActive => "already active",
            AutoInjectOutcome::SkippedNoLauncher => {
                "skipped (no official root Discord.exe found)"
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UninstallOutcome {
    NotInstalled,
    Restored,
    LeftOfficialLauncher,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutoInjectStatus {
    NotInstalled,
    Active,
    OverwrittenByOfficialUpdate,
    PartiallyActive,
    BackupMissing,
    StateUnreadable,
}

impl AutoInjectStatus {
    pub fn label(&self) -> &'static str {
        match self {
            AutoInjectStatus::NotInstalled => "not installed",
            AutoInjectStatus::Active => {
                "active (root Discord.exe and Phoenix executables are the PhoenixVencord shim)"
            }
            AutoInjectStatus::OverwrittenByOfficialUpdate => {
                "inactive (Discord.exe was replaced by an official update; run Install or setup to reapply)"
            }
            AutoInjectStatus::PartiallyActive => {
                "partially active (a new Phoenix version is not shimmed yet; run Install or setup to repair)"
            }
            AutoInjectStatus::BackupMissing => {
                "degraded (backup Discord-original.exe is missing; run Install or setup to repair)"
            }
            AutoInjectStatus::StateUnreadable => {
                "state file is unreadable; run Install or setup to repair"
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Distribution {
    Phoenix,
    Other,
    Missing,
    Ambiguous,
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

/// Existing official Phoenix executable layout:
/// `...\AppData\Local\Discord\phoenix-<version>\Discord.exe`. The runtime
/// target may also be the renamed real binary `Discord-original.exe` (or legacy
/// `Discord.exe.pv-backup`).
pub fn is_official_phoenix_exe(exe: &Path) -> bool {
    let stack = path_stack(exe);
    let n = stack.len();
    n >= 5
        && stack[n - 5] == "appdata"
        && stack[n - 4] == "local"
        && stack[n - 3] == "discord"
        && stack[n - 2].starts_with("phoenix-")
        && stack[n - 2].len() > "phoenix-".len()
        && matches!(
            stack[n - 1].as_str(),
            "discord.exe" | "discord-original.exe" | "discord.exe.pv-backup"
        )
}

/// Migrates a legacy `Discord.exe.pv-backup` sibling to `Discord-original.exe`.
/// Returns `Ok(true)` if the file was renamed in place (or a stale legacy copy
/// was removed after verifying the new backup exists).
fn migrate_legacy_backup(dir: &Path, backup_name: &str) -> Result<bool, String> {
    if backup_name != BACKUP_FILENAME {
        return Ok(false);
    }
    let backup = dir.join(backup_name);
    let legacy = dir.join(LEGACY_BACKUP_FILENAME);
    if !legacy.is_file() {
        return Ok(false);
    }
    if backup.is_file() && starts_with_mz(&backup) {
        let _ = fs::remove_file(&legacy);
        return Ok(true);
    }
    if !starts_with_mz(&legacy) {
        return Ok(false);
    }
    if backup.exists() {
        fs::remove_file(&backup)
            .map_err(|e| format!("remove invalid backup {}: {e}", backup.display()))?;
    }
    fs::rename(&legacy, &backup)
        .map_err(|e| format!("migrate {} to {}: {e}", legacy.display(), backup.display()))?;
    Ok(true)
}

/// Resolves the backup executable in `dir`, preferring `Discord-original.exe`
/// and falling back to legacy `Discord.exe.pv-backup` during transition.
fn resolve_discord_backup(dir: &Path) -> PathBuf {
    let backup = dir.join(BACKUP_FILENAME);
    if backup.is_file() && starts_with_mz(&backup) {
        return backup;
    }
    let legacy = dir.join(LEGACY_BACKUP_FILENAME);
    if legacy.is_file() && starts_with_mz(&legacy) {
        return legacy;
    }
    backup
}

/// Returns the launchable real Phoenix binary, accounting for our shim layout:
/// `phoenix-*\Discord.exe` (real) or `Discord.exe` (shim) + `Discord-original.exe`
/// (or legacy `Discord.exe.pv-backup`).
pub fn phoenix_runtime_exe(dir: &Path) -> Option<PathBuf> {
    let exe = dir.join("Discord.exe");
    if !exe.is_file() {
        return None;
    }
    if is_shim_file(&exe) {
        let backup = resolve_discord_backup(dir);
        if backup.is_file() && starts_with_mz(&backup) {
            Some(backup)
        } else {
            None
        }
    } else {
        Some(exe)
    }
}

fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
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

/// Finds the newest official `phoenix-*\\Discord.exe` (read-only).
pub fn discover_official_phoenix(discord_dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(discord_dir).ok()?;
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let Some(version) = name.strip_prefix("phoenix-") else {
            continue;
        };
        if version.is_empty() {
            continue;
        }
        let runtime = phoenix_runtime_exe(&path);
        if let Some(exe) = runtime {
            found.push((version.to_string(), exe));
        }
    }
    found.sort_by(|a, b| compare_versions(&a.0, &b.0));
    found.pop().map(|(_, exe)| exe)
}

/// The installed bundle lives next to the Discord directory:
/// `%LOCALAPPDATA%\Discord` -> `%LOCALAPPDATA%\PhoenixVencord`.
pub fn bundle_dir_for(discord_dir: &Path) -> Option<PathBuf> {
    Some(discord_dir.parent()?.join("PhoenixVencord"))
}

/// Which installed file was launched. Detected from the shim's own path so the
/// same `pv-shim.exe` binary can serve the root launcher, versioned Phoenix
/// shims and app updater shims.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShimRole {
    Root {
        discord_dir: PathBuf,
    },
    Update {
        discord_dir: PathBuf,
    },
    Phoenix {
        discord_dir: PathBuf,
        phoenix_dir: PathBuf,
    },
    AppUpdater {
        discord_dir: PathBuf,
        app_dir: PathBuf,
    },
}

/// Resolves the role from the running executable path. Falls back to root
/// semantics for unusual layouts so behavior stays predictable.
pub fn resolve_shim_role(exe: &Path) -> ShimRole {
    let resolved = fs::canonicalize(exe).unwrap_or_else(|_| exe.to_path_buf());
    let parent = resolved.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
    let file = resolved
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let parent_name = parent
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let grandparent_name = parent
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if file == "discord.exe"
        && parent_name.starts_with("phoenix-")
        && parent_name.len() > "phoenix-".len()
        && grandparent_name == "discord"
    {
        if let Some(discord_dir) = parent.parent() {
            return ShimRole::Phoenix {
                discord_dir: discord_dir.to_path_buf(),
                phoenix_dir: parent,
            };
        }
    }
    if file == "updater_launcher.exe"
        && parent_name.starts_with("app-")
        && parent_name.len() > "app-".len()
        && grandparent_name == "discord"
    {
        if let Some(discord_dir) = parent.parent() {
            return ShimRole::AppUpdater {
                discord_dir: discord_dir.to_path_buf(),
                app_dir: parent,
            };
        }
    }
    if file == "update.exe" {
        return ShimRole::Update {
            discord_dir: parent,
        };
    }
    ShimRole::Root {
        discord_dir: parent,
    }
}

fn read_distribution(settings_path: &Path) -> Distribution {
    let Ok(meta) = fs::metadata(settings_path) else {
        return Distribution::Missing;
    };
    if !meta.is_file() || meta.len() > 64 * 1024 {
        return Distribution::Missing;
    }
    let Ok(text) = fs::read_to_string(settings_path) else {
        return Distribution::Missing;
    };
    let mut values = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() != "distribution" {
            continue;
        }
        let mut value = value.trim();
        if let Some(hash) = value.find('#') {
            value = value[..hash].trim();
        }
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
            .unwrap_or(value);
        values.push(value.to_string());
    }
    match values.as_slice() {
        [] => Distribution::Missing,
        [one] if one == "phoenix" => Distribution::Phoenix,
        [_] => Distribution::Other,
        _ => Distribution::Ambiguous,
    }
}

fn is_forbidden_client_arg(arg: &str) -> bool {
    let lower = arg.to_ascii_lowercase();
    lower == "--start-minimized" || lower.starts_with("--start-minimized=")
}

/// Splits a `--process-start-args` string into arguments, honoring simple
/// double-quote grouping and backslash escapes.
pub fn split_windows_args(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut has_token = false;
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                has_token = true;
            }
            '\\' if in_quotes && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
                has_token = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if has_token {
                    out.push(std::mem::take(&mut cur));
                    has_token = false;
                }
            }
            c => {
                cur.push(c);
                has_token = true;
            }
        }
    }
    if has_token {
        out.push(cur);
    }
    out
}

fn is_discord_exe_name(target: &str) -> bool {
    let target = target.trim_matches('"');
    let base = target.rsplit(['\\', '/']).next().unwrap_or(target);
    base.eq_ignore_ascii_case("Discord.exe")
}

/// Classifies root-launcher arguments. Only plain launches and the Squirrel
/// `--processStart Discord.exe [--process-start-args ...]` form are treated as
/// normal client launches; every management, unknown or other-process form is
/// delegated to the backed-up official launcher unchanged.
pub fn classify_launcher_args(args: &[String]) -> ArgDecision {
    let mut i = 0usize;
    let mut nested: Vec<String> = Vec::new();
    let mut saw_process_start = false;
    while i < args.len() {
        let arg = &args[i];
        let lower = arg.to_ascii_lowercase();
        if lower == "--processstart" {
            let Some(target) = args.get(i + 1) else {
                return ArgDecision::Delegate;
            };
            if saw_process_start || !is_discord_exe_name(target) {
                return ArgDecision::Delegate;
            }
            saw_process_start = true;
            i += 2;
        } else if lower == "--process-start-args" {
            let Some(value) = args.get(i + 1) else {
                return ArgDecision::Delegate;
            };
            nested.extend(split_windows_args(value));
            i += 2;
        } else if MANAGEMENT_FLAGS.contains(&lower.as_str()) {
            return ArgDecision::Delegate;
        } else {
            return ArgDecision::Delegate;
        }
    }
    let client_args = nested
        .into_iter()
        .filter(|a| !is_forbidden_client_arg(a))
        .collect();
    ArgDecision::Normal { client_args }
}

/// Classifies arguments passed directly to a versioned `phoenix-*\\Discord.exe`.
/// Normal client launches forward every argument (except the forbidden
/// `--start-minimized`); management/update or Squirrel process-start forms are
/// delegated unchanged to the backed-up real binary.
pub fn classify_phoenix_args(args: &[String]) -> ArgDecision {
    for arg in args {
        let lower = arg.to_ascii_lowercase();
        if MANAGEMENT_FLAGS.contains(&lower.as_str())
            || lower == "--processstart"
            || lower.starts_with("--processstart=")
            || lower == "--process-start-args"
            || lower.starts_with("--process-start-args=")
            || lower.starts_with("--processstartandwait")
        {
            return ArgDecision::Delegate;
        }
    }
    ArgDecision::Normal {
        client_args: args
            .iter()
            .filter(|a| !is_forbidden_client_arg(a))
            .cloned()
            .collect(),
    }
}

/// Decides whether a root `Discord.exe` launch should inject Phoenix, or be
/// handed to the official backup launcher.
pub fn plan_launch(discord_dir: &Path, args: &[String]) -> LaunchPlan {
    let backup = resolve_discord_backup(discord_dir);
    let ArgDecision::Normal { client_args } = classify_launcher_args(args) else {
        return LaunchPlan::Delegate {
            backup,
            args: args.to_vec(),
        };
    };
    if read_distribution(&discord_dir.join("launcher_settings.toml")) != Distribution::Phoenix {
        return LaunchPlan::Delegate {
            backup,
            args: args.to_vec(),
        };
    }
    let Some(phoenix_exe) = discover_official_phoenix(discord_dir) else {
        return LaunchPlan::Delegate {
            backup,
            args: args.to_vec(),
        };
    };
    let Some(bundle_dir) = bundle_dir_for(discord_dir) else {
        return LaunchPlan::Delegate {
            backup,
            args: args.to_vec(),
        };
    };
    if !bundle_dir.join("pv-inject.exe").is_file() || !bundle_dir.join("pv_loader.dll").is_file() {
        return LaunchPlan::Delegate {
            backup,
            args: args.to_vec(),
        };
    }
    LaunchPlan::Inject {
        phoenix_exe,
        bundle_dir,
        client_args,
        raw_args: args.to_vec(),
    }
}

pub fn injector_args(phoenix_exe: &Path, loader_dll: &Path, client_args: &[String]) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec![
        phoenix_exe.as_os_str().to_os_string(),
        loader_dll.as_os_str().to_os_string(),
        "--".into(),
    ];
    args.extend(
        client_args
            .iter()
            .filter(|a| !is_forbidden_client_arg(a))
            .map(OsString::from),
    );
    args
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex(&hasher.finalize())
}

pub fn sha256_file(path: &Path) -> Result<(String, u64), String> {
    let mut file = fs::File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((hex(&hasher.finalize()), total))
}

pub fn is_shim_file(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() || meta.len() > MAX_MARKER_SCAN {
        return false;
    }
    match fs::read(path) {
        Ok(bytes) => contains_marker(&bytes),
        Err(_) => false,
    }
}

fn starts_with_mz(path: &Path) -> bool {
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let mut header = [0u8; 2];
    file.read_exact(&mut header).is_ok() && &header == b"MZ"
}

fn contains_marker(bytes: &[u8]) -> bool {
    bytes
        .windows(SHIM_MARKER.len())
        .any(|window| window == SHIM_MARKER)
}

fn tmp_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(format!(".pv-tmp-{}", std::process::id()));
    PathBuf::from(name)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = tmp_path(path);
    if let Err(e) = fs::write(&tmp, bytes) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("write {}: {e}", tmp.display()));
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("replace {}: {e}", path.display()));
    }
    Ok(())
}

fn copy_atomic_verified(
    src: &Path,
    dst: &Path,
    expected_sha: Option<&str>,
) -> Result<(String, u64), String> {
    let tmp = tmp_path(dst);
    let mut input = fs::File::open(src).map_err(|e| format!("open {}: {e}", src.display()))?;
    let mut output = fs::File::create(&tmp).map_err(|e| format!("create {}: {e}", tmp.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = match input.read(&mut buf) {
            Ok(n) => n,
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                return Err(format!("read {}: {e}", src.display()));
            }
        };
        if n == 0 {
            break;
        }
        if let Err(e) = std::io::Write::write_all(&mut output, &buf[..n]) {
            let _ = fs::remove_file(&tmp);
            return Err(format!("write {}: {e}", tmp.display()));
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    drop(output);
    let sha = hex(&hasher.finalize());
    if let Some(expected) = expected_sha {
        if !sha.eq_ignore_ascii_case(expected) {
            let _ = fs::remove_file(&tmp);
            return Err(format!(
                "checksum mismatch copying {} (expected {expected}, got {sha})",
                src.display()
            ));
        }
    }
    if let Err(e) = fs::rename(&tmp, dst) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("replace {}: {e}", dst.display()));
    }
    Ok((sha, total))
}

fn state_path(bundle_dir: &Path) -> PathBuf {
    bundle_dir.join(STATE_FILENAME)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ShimRecord {
    version: String,
    official_sha256: String,
    official_size: u64,
    shim_sha256: String,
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

fn write_state(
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

struct AutoState {
    discord_dir: PathBuf,
    official_sha256: String,
    #[allow(dead_code)]
    official_size: u64,
    #[allow(dead_code)]
    shim_sha256: String,
    #[allow(dead_code)]
    shim_size: u64,
    update: Option<ShimRecord>,
    phoenix: Vec<ShimRecord>,
    app: Vec<ShimRecord>,
}

fn read_state(bundle_dir: &Path) -> Result<AutoState, String> {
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

/// If root `Discord.exe` is already our shim but the backup disappeared, the
/// official root launcher is observed to be identical to
/// `app-<version>\\updater_launcher.exe`; use a copy from the newest `app-*`
/// directory as the replacement backup when available.
fn recover_official_launcher(discord_dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(discord_dir).ok()?;
    let mut apps: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let Some(version) = name.strip_prefix("app-") else {
            continue;
        };
        if version.is_empty() {
            continue;
        }
        for candidate in [
            path.join(APP_UPDATER_BACKUP_FILENAME),
            path.join(APP_UPDATER_EXE),
        ] {
            if candidate.is_file() {
                apps.push((version.to_string(), candidate));
                break;
            }
        }
    }
    apps.sort_by(|a, b| compare_versions(&a.0, &b.0));
    for (_, candidate) in apps.into_iter().rev() {
        let Ok(meta) = fs::metadata(&candidate) else {
            continue;
        };
        if meta.len() > MAX_BACKUP_BYTES || meta.len() < 2 {
            continue;
        }
        let Ok(bytes) = fs::read(&candidate) else {
            continue;
        };
        if bytes.starts_with(b"MZ") && !contains_marker(&bytes) {
            return Some(candidate);
        }
    }
    None
}

fn invalid_backup_error(root: &Path, backup: &Path) -> String {
    format!(
        "auto-inject: {} is already the PhoenixVencord shim but {} is missing or invalid and no app-*\\updater_launcher.exe could be used to repair it",
        root.display(),
        backup.display()
    )
}

/// Rebuilds `Discord.exe.pv-backup` from an observed identical
/// `app-*\\updater_launcher.exe` copy when the backup is missing or invalid.
fn recover_backup(
    discord_dir: &Path,
    backup: &Path,
    shim_sha: &str,
) -> Result<Option<(String, u64)>, String> {
    let Some(recovered) = recover_official_launcher(discord_dir) else {
        return Ok(None);
    };
    let (recovered_sha, recovered_size) = sha256_file(&recovered)?;
    if recovered_sha == shim_sha || recovered_size == 0 || recovered_size > MAX_BACKUP_BYTES {
        return Err("recovered official launcher is not usable (unexpected size or checksum)".into());
    }
    copy_atomic_verified(&recovered, backup, Some(&recovered_sha))?;
    Ok(Some((recovered_sha, recovered_size)))
}

fn list_named_dirs(discord_dir: &Path, prefix: &str) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(discord_dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let Some(version) = name.strip_prefix(prefix) else {
            continue;
        };
        if version.is_empty() {
            continue;
        }
        out.push((version.to_string(), path));
    }
    out.sort_by(|a, b| compare_versions(&a.0, &b.0));
    out
}

/// Ensures `<dir>\<exe_name>` is our shim and `<exe_name>.pv-backup` is the
/// real official executable (renamed in place, so no 569 MB copy is made).
/// Returns the record plus whether anything was changed.
fn ensure_child_shim(
    dir: &Path,
    version: &str,
    exe_name: &str,
    backup_name: &str,
    shim_bytes: &[u8],
    shim_sha: &str,
) -> Result<(ShimRecord, bool), String> {
    let exe = dir.join(exe_name);
    let backup = dir.join(backup_name);
    if !exe.is_file() {
        return Err(format!("missing executable {}", exe.display()));
    }
    let migrated = migrate_legacy_backup(dir, backup_name)?;
    if is_shim_file(&exe) {
        if !backup.is_file() {
            return Err(format!(
                "{} is already the PhoenixVencord shim but {} is missing",
                exe.display(),
                backup.display()
            ));
        }
        if !starts_with_mz(&backup) {
            return Err(format!("{} is not a PE executable", backup.display()));
        }
        let (official_sha, official_size) = sha256_file(&backup)?;
        if official_sha == shim_sha {
            return Err(format!("{} is the shim itself, not the real binary", backup.display()));
        }
        let (cur_sha, _) = sha256_file(&exe)?;
        let mut changed = migrated;
        if cur_sha != shim_sha {
            write_atomic(&exe, shim_bytes)?;
            let (verify_sha, _) = sha256_file(&exe)?;
            if verify_sha != shim_sha {
                return Err(format!("shim checksum verification failed for {}", exe.display()));
            }
            changed = true;
        }
        return Ok((
            ShimRecord {
                version: version.to_string(),
                official_sha256: official_sha,
                official_size,
                shim_sha256: shim_sha.to_string(),
            },
            changed,
        ));
    }

    if !starts_with_mz(&exe) {
        return Err(format!(
            "refusing to shim {}: not a PE executable (missing MZ)",
            exe.display()
        ));
    }
    let (official_sha, official_size) = sha256_file(&exe)?;
    if official_size == 0 || official_size > MAX_SHIM_TARGET_BYTES || official_sha == shim_sha {
        return Err(format!(
            "refusing to shim {}: unexpected executable size {official_size}",
            exe.display()
        ));
    }
    if backup.exists() {
        fs::remove_file(&backup)
            .map_err(|e| format!("remove stale backup {}: {e}", backup.display()))?;
    }
    fs::rename(&exe, &backup)
        .map_err(|e| format!("rename {} to {}: {e}", exe.display(), backup.display()))?;
    if let Err(e) = write_atomic(&exe, shim_bytes) {
        let _ = fs::rename(&backup, &exe);
        return Err(format!("write shim {}: {e}", exe.display()));
    }
    let (verify_sha, _) = sha256_file(&exe)?;
    if verify_sha != shim_sha {
        let _ = fs::remove_file(&exe);
        let _ = fs::rename(&backup, &exe);
        return Err(format!("shim checksum verification failed for {}", exe.display()));
    }
    Ok((
        ShimRecord {
            version: version.to_string(),
            official_sha256: official_sha,
            official_size,
            shim_sha256: shim_sha.to_string(),
        },
        true,
    ))
}

struct ChildShimScan {
    records: Vec<ShimRecord>,
    changed: bool,
    errors: Vec<String>,
}

/// Shim every `phoenix-*\Discord.exe` (or `app-*\updater_launcher.exe`). Any
/// locked/invalid directory is reported in `errors` and skipped so one running
/// old version cannot block the others.
fn collect_child_shims(
    discord_dir: &Path,
    prefix: &str,
    exe_name: &str,
    backup_name: &str,
    shim_bytes: &[u8],
    shim_sha: &str,
) -> ChildShimScan {
    let mut scan = ChildShimScan {
        records: Vec::new(),
        changed: false,
        errors: Vec::new(),
    };
    for (version, dir) in list_named_dirs(discord_dir, prefix) {
        let exe = dir.join(exe_name);
        if !exe.is_file() {
            continue;
        }
        match ensure_child_shim(
            &dir,
            &version,
            exe_name,
            backup_name,
            shim_bytes,
            shim_sha,
        ) {
            Ok((record, changed)) => {
                scan.records.push(record);
                scan.changed |= changed;
            }
            Err(e) => scan.errors.push(e),
        }
    }
    scan
}

/// Installs the auto-inject shim over `<discord_dir>\\Discord.exe`, every
/// `phoenix-*\\Discord.exe`, and every `app-*\\updater_launcher.exe`, backing up
/// the official binaries first. Idempotent; if an official update replaced a
/// shim, the new official binary becomes the backup and the shim is reinstalled.
#[cfg(windows)]
fn notify_shell_icon_cache() {
    #[link(name = "shell32")]
    extern "system" {
        fn SHChangeNotify(
            w_event_id: i32,
            u_flags: u32,
            dw_item1: *const std::ffi::c_void,
            dw_item2: *const std::ffi::c_void,
        );
    }
    const SHCNE_ASSOCCHANGED: i32 = 0x0800_0000;
    const SHCNF_IDLIST: u32 = 0x0000;
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, std::ptr::null(), std::ptr::null());
    }
}

#[cfg(not(windows))]
fn notify_shell_icon_cache() {}

pub fn install_auto_inject(
    discord_dir: &Path,
    bundle_dir: &Path,
) -> Result<AutoInjectOutcome, String> {
    if !discord_dir.is_dir() {
        return Err(format!(
            "Discord directory not found: {}",
            discord_dir.display()
        ));
    }
    let src_shim = bundle_dir.join(SHIM_FILENAME);
    if !src_shim.is_file() {
        return Err(format!(
            "missing bundled shim ({}); reinstall the PhoenixVencord package",
            src_shim.display()
        ));
    }
    for needed in ["pv-inject.exe", "pv_loader.dll"] {
        if !bundle_dir.join(needed).is_file() {
            return Err(format!(
                "missing bundled {needed} in {}; reinstall the PhoenixVencord package",
                bundle_dir.display()
            ));
        }
    }
    let shim_bytes =
        fs::read(&src_shim).map_err(|e| format!("read {}: {e}", src_shim.display()))?;
    if !contains_marker(&shim_bytes) {
        return Err(format!(
            "{} is not a PhoenixVencord shim binary",
            src_shim.display()
        ));
    }
    let shim_sha = sha256_bytes(&shim_bytes);
    let shim_size = shim_bytes.len() as u64;

    let root = discord_dir.join("Discord.exe");
    if !root.exists() {
        return Ok(AutoInjectOutcome::SkippedNoLauncher);
    }
    let root_meta = fs::metadata(&root).map_err(|e| format!("metadata {}: {e}", root.display()))?;
    if !root_meta.is_file() {
        return Err(format!("{} is not a regular file", root.display()));
    }
    if !starts_with_mz(&root) {
        return Err(format!(
            "refusing to replace {}: not a PE executable (missing MZ) or too small",
            root.display()
        ));
    }
    let backup = discord_dir.join(BACKUP_FILENAME);
    let root_migrated = migrate_legacy_backup(discord_dir, BACKUP_FILENAME)?;
    let root_is_shim = is_shim_file(&root);

    let (official_sha, official_size, repaired_backup, root_updated) = if root_is_shim {
        let (official_sha, official_size, repaired) = if backup.is_file() {
            let (sha, size) = sha256_file(&backup)?;
            let valid =
                size > 0 && size <= MAX_BACKUP_BYTES && sha != shim_sha && starts_with_mz(&backup);
            if valid {
                (sha, size, false)
            } else {
                recover_backup(discord_dir, &backup, &shim_sha)?
                    .map(|(sha, size)| (sha, size, true))
                    .ok_or_else(|| invalid_backup_error(&root, &backup))?
            }
        } else {
            recover_backup(discord_dir, &backup, &shim_sha)?
                .map(|(sha, size)| (sha, size, true))
                .ok_or_else(|| invalid_backup_error(&root, &backup))?
        };
        let (root_sha, _) = sha256_file(&root)?;
        let updated = root_sha != shim_sha;
        if updated {
            write_atomic(&root, &shim_bytes)?;
            let (verify_sha, _) = sha256_file(&root)?;
            if verify_sha != shim_sha {
                return Err("auto-inject: shim checksum verification failed after update".into());
            }
        }
        (official_sha, official_size, repaired, updated)
    } else {
        // Root is the official launcher: back it up, verify, then atomically swap.
        let (official_sha, official_size) = sha256_file(&root)?;
        if official_sha == shim_sha || official_size == 0 || official_size > MAX_BACKUP_BYTES {
            return Err(format!(
                "refusing to back up {}: unexpected launcher size {official_size}",
                root.display()
            ));
        }
        copy_atomic_verified(&root, &backup, Some(&official_sha))?;
        let (verify_backup_sha, _) = sha256_file(&backup)?;
        if verify_backup_sha != official_sha {
            return Err("auto-inject: backup checksum verification failed".into());
        }
        write_atomic(&root, &shim_bytes)?;
        let (verify_root_sha, _) = sha256_file(&root)?;
        if verify_root_sha != shim_sha {
            return Err(format!(
                "auto-inject: shim checksum verification failed; official backup remains at {}",
                backup.display()
            ));
        }
        (official_sha, official_size, false, true)
    };

    // Shim root `Update.exe` (used by HKCU\...\Run autostart and Squirrel
    // shortcuts). Backed up as `Update-original.exe`.
    let (update_record, update_changed) = if discord_dir.join(UPDATE_EXE_FILENAME).is_file() {
        match ensure_child_shim(
            discord_dir,
            "root",
            UPDATE_EXE_FILENAME,
            UPDATE_BACKUP_FILENAME,
            &shim_bytes,
            &shim_sha,
        ) {
            Ok((rec, changed)) => (Some(rec), changed),
            Err(e) => {
                log_shim(bundle_dir, &format!("auto-inject Update.exe shim warning: {e}"));
                (None, false)
            }
        }
    } else {
        (None, false)
    };

    // Shim every versioned Phoenix executable (real binary renamed in place to
    // `Discord-original.exe`) and app updater launcher (so official self-heal
    // copies our shim back to the root `Discord.exe`).
    let phoenix_scan = collect_child_shims(
        discord_dir,
        "phoenix-",
        "Discord.exe",
        PHOENIX_BACKUP_FILENAME,
        &shim_bytes,
        &shim_sha,
    );
    let app_scan = collect_child_shims(
        discord_dir,
        "app-",
        APP_UPDATER_EXE,
        APP_UPDATER_BACKUP_FILENAME,
        &shim_bytes,
        &shim_sha,
    );
    for e in phoenix_scan.errors.iter().chain(app_scan.errors.iter()) {
        log_shim(bundle_dir, &format!("auto-inject child shim warning: {e}"));
    }
    let any_child_changed = update_changed || phoenix_scan.changed || app_scan.changed;

    if let Err(e) = write_state(
        discord_dir,
        bundle_dir,
        &official_sha,
        official_size,
        &shim_sha,
        shim_size,
        update_record.as_ref(),
        &phoenix_scan.records,
        &app_scan.records,
    ) {
        // The shim is installed; try to leave a consistent state file next time.
        return Err(format!(
            "auto-inject shim installed but state could not be written ({e}); backup is at {}",
            backup.display()
        ));
    }
    let any_changed = !root_is_shim || root_updated || root_migrated || any_child_changed;
    if any_changed {
        notify_shell_icon_cache();
    }
    Ok(
        if root_updated && root_is_shim {
            AutoInjectOutcome::UpdatedShim
        } else if !root_is_shim || root_migrated || repaired_backup || any_child_changed {
            AutoInjectOutcome::Applied
        } else {
            AutoInjectOutcome::AlreadyActive
        },
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChildRestore {
    Restored,
    CleanedStale,
    Noop,
}

fn find_record<'a>(records: &'a [ShimRecord], version: &str) -> Option<&'a ShimRecord> {
    records.iter().find(|r| r.version == version)
}

/// Restores one shimmed child executable (`phoenix-*\\Discord.exe` or
/// `app-*\\updater_launcher.exe`) from its `.pv-backup` sibling. Validates the
/// backup against the recorded official hash/size when available, and leaves a
/// newer official executable installed by an update untouched.
fn restore_one_child(
    dir: &Path,
    exe_name: &str,
    backup_name: &str,
    record: Option<&ShimRecord>,
) -> Result<ChildRestore, String> {
    let _ = migrate_legacy_backup(dir, backup_name)?;
    let exe = dir.join(exe_name);
    let backup = dir.join(backup_name);
    let exe_is_file = exe.is_file();
    let backup_is_file = backup.is_file();

    if exe_is_file && !is_shim_file(&exe) {
        if backup_is_file {
            fs::remove_file(&backup)
                .map_err(|e| format!("remove stale backup {}: {e}", backup.display()))?;
            return Ok(ChildRestore::CleanedStale);
        }
        return Ok(ChildRestore::Noop);
    }
    if !exe_is_file && !backup_is_file {
        return Ok(ChildRestore::Noop);
    }
    if !backup_is_file {
        return Err(format!(
            "{} is the PhoenixVencord shim but backup {} is missing",
            exe.display(),
            backup.display()
        ));
    }
    if !starts_with_mz(&backup) {
        return Err(format!("{} is not a PE executable", backup.display()));
    }
    if is_shim_file(&backup) {
        return Err(format!(
            "{} is the shim itself, not the real executable",
            backup.display()
        ));
    }
    let (sha, size) = sha256_file(&backup)?;
    if size == 0 || size > MAX_SHIM_TARGET_BYTES {
        return Err(format!(
            "refusing to restore {}: unexpected executable size {size}",
            backup.display()
        ));
    }
    if let Some(rec) = record {
        if !rec.official_sha256.is_empty() && rec.official_sha256 != sha {
            return Err(format!(
                "backup {} checksum does not match the recorded official executable; refusing to restore",
                backup.display()
            ));
        }
        if rec.official_size != 0 && rec.official_size != size {
            return Err(format!(
                "backup {} size {size} does not match recorded {}; refusing to restore",
                backup.display(),
                rec.official_size
            ));
        }
    }

    if exe_is_file {
        let tmp = tmp_path(&exe);
        if tmp.exists() {
            let _ = fs::remove_file(&tmp);
        }
        fs::rename(&exe, &tmp)
            .map_err(|e| format!("move shim {} aside: {e}", exe.display()))?;
        match fs::rename(&backup, &exe) {
            Ok(()) => {
                let _ = fs::remove_file(&tmp);
            }
            Err(e) => {
                let _ = fs::rename(&tmp, &exe);
                return Err(format!(
                    "restore {} from {}: {e}",
                    exe.display(),
                    backup.display()
                ));
            }
        }
    } else {
        fs::rename(&backup, &exe).map_err(|e| {
            format!(
                "restore {} from {}: {e}",
                exe.display(),
                backup.display()
            )
        })?;
    }
    Ok(ChildRestore::Restored)
}

fn restore_child_shims(
    discord_dir: &Path,
    phoenix_records: &[ShimRecord],
    app_records: &[ShimRecord],
) -> Result<usize, String> {
    let mut restored = 0usize;
    let mut errors: Vec<String> = Vec::new();
    for (version, dir) in list_named_dirs(discord_dir, "phoenix-") {
        match restore_one_child(
            &dir,
            "Discord.exe",
            PHOENIX_BACKUP_FILENAME,
            find_record(phoenix_records, &version),
        ) {
            Ok(ChildRestore::Restored) => restored += 1,
            Ok(_) => {}
            Err(e) => errors.push(e),
        }
    }
    for (version, dir) in list_named_dirs(discord_dir, "app-") {
        match restore_one_child(
            &dir,
            APP_UPDATER_EXE,
            APP_UPDATER_BACKUP_FILENAME,
            find_record(app_records, &version),
        ) {
            Ok(ChildRestore::Restored) => restored += 1,
            Ok(_) => {}
            Err(e) => errors.push(e),
        }
    }
    if !errors.is_empty() {
        return Err(format!(
            "could not restore all versioned launchers: {}",
            errors.join("; ")
        ));
    }
    Ok(restored)
}

fn uninstall_with_unreadable_state(
    bundle_dir: &Path,
    state_file: &Path,
) -> Result<UninstallOutcome, String> {
    let Some(parent) = bundle_dir.parent() else {
        return Err(format!(
            "auto-inject: {} is unreadable and the Discord directory cannot be derived",
            state_file.display()
        ));
    };
    let discord_dir = parent.join("Discord");
    let _ = restore_one_child(&discord_dir, UPDATE_EXE_FILENAME, UPDATE_BACKUP_FILENAME, None);
    restore_child_shims(&discord_dir, &[], &[])
        .map_err(|e| format!("auto-inject: state is unreadable; {e}"))?;
    let _ = migrate_legacy_backup(&discord_dir, BACKUP_FILENAME);
    let root = discord_dir.join("Discord.exe");
    let backup = discord_dir.join(BACKUP_FILENAME);
    let root_is_shim = root.is_file() && is_shim_file(&root);
    if root_is_shim {
        if backup.is_file() && starts_with_mz(&backup) {
            if let (Ok((sha, size)), Ok((root_sha, _))) = (sha256_file(&backup), sha256_file(&root))
            {
                if size > 0 && size <= MAX_BACKUP_BYTES && sha != root_sha {
                    copy_atomic_verified(&backup, &root, Some(&sha))?;
                    let _ = fs::remove_file(&backup);
                    let _ = fs::remove_file(state_file);
                    return Ok(UninstallOutcome::Restored);
                }
            }
        }
        return Err(format!(
            "auto-inject: cannot restore {} because auto-inject state is unreadable and backup {} is missing or invalid; leaving PhoenixVencord files in place",
            root.display(),
            backup.display()
        ));
    }
    if backup.is_file() {
        let _ = fs::remove_file(&backup);
    }
    let _ = fs::remove_file(state_file);
    Ok(UninstallOutcome::LeftOfficialLauncher)
}

/// Restores the official launcher (root, every `phoenix-*` executable and every
/// `app-*` updater launcher) from backups when they are still our shims. Never
/// overwrites a newer official executable installed by an update.
pub fn uninstall_auto_inject(bundle_dir: &Path) -> Result<UninstallOutcome, String> {
    let state_file = state_path(bundle_dir);
    if !state_file.is_file() {
        return Ok(UninstallOutcome::NotInstalled);
    }
    let state = match read_state(bundle_dir) {
        Ok(state) => state,
        Err(_) => return uninstall_with_unreadable_state(bundle_dir, &state_file),
    };
    let discord_dir = state.discord_dir.clone();

    // Restore versioned launchers and root `Update.exe` first: if one is
    // locked/running, keep root and state intact so a later uninstall can finish cleanly.
    restore_one_child(
        &discord_dir,
        UPDATE_EXE_FILENAME,
        UPDATE_BACKUP_FILENAME,
        state.update.as_ref(),
    )?;
    restore_child_shims(&discord_dir, &state.phoenix, &state.app)?;

    let _ = migrate_legacy_backup(&discord_dir, BACKUP_FILENAME);
    let root = discord_dir.join("Discord.exe");
    let backup = discord_dir.join(BACKUP_FILENAME);
    let root_is_shim = root.is_file() && is_shim_file(&root);

    if backup.is_file() {
        let (backup_sha, backup_size) = sha256_file(&backup)?;
        if backup_size > MAX_BACKUP_BYTES
            || backup_size == 0
            || backup_sha != state.official_sha256
            || !starts_with_mz(&backup)
        {
            return Err(format!(
                "auto-inject: backup {} checksum does not match recorded official launcher; refusing to restore",
                backup.display()
            ));
        }
        if root_is_shim || !root.exists() {
            copy_atomic_verified(&backup, &root, Some(&state.official_sha256))?;
            let (verify_sha, _) = sha256_file(&root)?;
            if verify_sha != state.official_sha256 {
                return Err("auto-inject: restored launcher checksum verification failed".into());
            }
            fs::remove_file(&backup)
                .map_err(|e| format!("remove backup {}: {e}", backup.display()))?;
            fs::remove_file(&state_file)
                .map_err(|e| format!("remove state {}: {e}", state_file.display()))?;
            Ok(UninstallOutcome::Restored)
        } else {
            // A newer official launcher replaced our shim; leave it alone and
            // drop the stale backup/state.
            fs::remove_file(&backup)
                .map_err(|e| format!("remove stale backup {}: {e}", backup.display()))?;
            fs::remove_file(&state_file)
                .map_err(|e| format!("remove state {}: {e}", state_file.display()))?;
            Ok(UninstallOutcome::LeftOfficialLauncher)
        }
    } else if root_is_shim {
        // Backup is missing, but the observed official root launcher is
        // identical to `app-*\updater_launcher.exe`; use that copy if present.
        if let Some(recovered) = recover_official_launcher(&discord_dir) {
            let (sha, size) = sha256_file(&recovered)?;
            if size > 0 && size <= MAX_BACKUP_BYTES && sha != state.shim_sha256 {
                copy_atomic_verified(&recovered, &root, Some(&sha))?;
                let (verify_sha, _) = sha256_file(&root)?;
                if verify_sha != sha {
                    return Err("auto-inject: repaired launcher checksum verification failed".into());
                }
                fs::remove_file(&state_file)
                    .map_err(|e| format!("remove state {}: {e}", state_file.display()))?;
                return Ok(UninstallOutcome::Restored);
            }
        }
        Err(format!(
            "auto-inject: cannot restore {} because backup {} is missing; leaving PhoenixVencord files in place",
            root.display(),
            backup.display()
        ))
    } else {
        fs::remove_file(&state_file)
            .map_err(|e| format!("remove state {}: {e}", state_file.display()))?;
        Ok(UninstallOutcome::LeftOfficialLauncher)
    }
}

pub fn auto_inject_status(bundle_dir: &Path) -> AutoInjectStatus {
    let state_file = state_path(bundle_dir);
    if !state_file.is_file() {
        return AutoInjectStatus::NotInstalled;
    }
    let state = match read_state(bundle_dir) {
        Ok(state) => state,
        Err(_) => return AutoInjectStatus::StateUnreadable,
    };
    let root = state.discord_dir.join("Discord.exe");
    let backup = resolve_discord_backup(&state.discord_dir);
    if !(root.is_file() && is_shim_file(&root)) {
        return AutoInjectStatus::OverwrittenByOfficialUpdate;
    }
    if !(backup.is_file() && starts_with_mz(&backup)) {
        return AutoInjectStatus::BackupMissing;
    }

    let mut unshimmed = false;
    let mut missing_backup = false;
    let update_exe = state.discord_dir.join(UPDATE_EXE_FILENAME);
    if update_exe.is_file() {
        if is_shim_file(&update_exe) {
            let b = state.discord_dir.join(UPDATE_BACKUP_FILENAME);
            if !(b.is_file() && starts_with_mz(&b)) {
                missing_backup = true;
            }
        } else {
            unshimmed = true;
        }
    }
    for (_, dir) in list_named_dirs(&state.discord_dir, "phoenix-") {
        let exe = dir.join("Discord.exe");
        if !exe.is_file() {
            continue;
        }
        if is_shim_file(&exe) {
            let b = resolve_discord_backup(&dir);
            if !(b.is_file() && starts_with_mz(&b)) {
                missing_backup = true;
            }
        } else {
            unshimmed = true;
        }
    }
    for (_, dir) in list_named_dirs(&state.discord_dir, "app-") {
        let exe = dir.join(APP_UPDATER_EXE);
        if !exe.is_file() {
            continue;
        }
        if is_shim_file(&exe) {
            let b = dir.join(APP_UPDATER_BACKUP_FILENAME);
            if !(b.is_file() && starts_with_mz(&b)) {
                missing_backup = true;
            }
        } else {
            unshimmed = true;
        }
    }
    if missing_backup {
        AutoInjectStatus::BackupMissing
    } else if unshimmed {
        AutoInjectStatus::PartiallyActive
    } else {
        AutoInjectStatus::Active
    }
}

/// Cheap marker/existence check (never hashes the 570 MB Phoenix binary) to
/// decide whether the shim should self-heal before launching.
fn self_heal_needed(discord_dir: &Path) -> bool {
    let root = discord_dir.join("Discord.exe");
    if root.is_file() {
        if !is_shim_file(&root) {
            return true;
        }
        let b = discord_dir.join(BACKUP_FILENAME);
        if !(b.is_file() && starts_with_mz(&b)) {
            return true;
        }
    }
    if discord_dir.join(LEGACY_BACKUP_FILENAME).is_file() {
        return true;
    }
    let update_exe = discord_dir.join(UPDATE_EXE_FILENAME);
    if update_exe.is_file() {
        if !is_shim_file(&update_exe) {
            return true;
        }
        let b = discord_dir.join(UPDATE_BACKUP_FILENAME);
        if !(b.is_file() && starts_with_mz(&b)) {
            return true;
        }
    }
    for (_, dir) in list_named_dirs(discord_dir, "phoenix-") {
        let exe = dir.join("Discord.exe");
        if !exe.is_file() {
            continue;
        }
        if !is_shim_file(&exe) {
            return true;
        }
        let b = dir.join(PHOENIX_BACKUP_FILENAME);
        if !(b.is_file() && starts_with_mz(&b)) {
            return true;
        }
        if dir.join(LEGACY_BACKUP_FILENAME).is_file() {
            return true;
        }
    }
    for (_, dir) in list_named_dirs(discord_dir, "app-") {
        let exe = dir.join(APP_UPDATER_EXE);
        if !exe.is_file() {
            continue;
        }
        if !is_shim_file(&exe) {
            return true;
        }
        let b = dir.join(APP_UPDATER_BACKUP_FILENAME);
        if !(b.is_file() && starts_with_mz(&b)) {
            return true;
        }
    }
    false
}

fn best_effort_self_heal(discord_dir: &Path, bundle_dir: Option<&Path>) {
    let Some(bundle_dir) = bundle_dir else {
        return;
    };
    if !bundle_dir.join(SHIM_FILENAME).is_file() {
        return;
    }
    if self_heal_needed(discord_dir) {
        if let Err(e) = install_auto_inject(discord_dir, bundle_dir) {
            log_shim(
                bundle_dir,
                &format!("auto-heal after official update failed: {e}"),
            );
        }
    }
}

fn run_injector(
    bundle_dir: &Path,
    phoenix_exe: &Path,
    client_args: &[String],
) -> Result<(), String> {
    let injector = bundle_dir.join("pv-inject.exe");
    let loader = bundle_dir.join("pv_loader.dll");
    if !injector.is_file() {
        return Err(format!("missing injector: {}", injector.display()));
    }
    if !loader.is_file() {
        return Err(format!("missing loader: {}", loader.display()));
    }
    let mut cmd = Command::new(&injector);
    cmd.args(injector_args(phoenix_exe, &loader, client_args))
        .current_dir(bundle_dir)
        .env("PV_MODE", "net-active")
        .env("PV_CONFIG", bundle_dir.join("config.toml"))
        .env("PV_LOG", bundle_dir.join("pv-loader.log"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let output = cmd
        .output()
        .map_err(|e| format!("launch {}: {e}", injector.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "injector exited with {}: {}",
            output.status,
            stderr.trim()
        ));
    }
    Ok(())
}

fn log_shim(bundle_dir: &Path, message: &str) {
    use std::io::Write;
    let path = bundle_dir.join("pv-shim.log");
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(file, "[pv-shim] {message}");
    }
}

fn spawn_delegate(backup: &Path, discord_dir: &Path, args: &[String]) -> Result<(), String> {
    if !backup.is_file() {
        return Err(format!("backup launcher missing: {}", backup.display()));
    }
    let mut cmd = Command::new(backup);
    cmd.args(args)
        .current_dir(discord_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    // Do not wait for the official launcher: when it starts Discord it may
    // live for the whole session, and the shim must not stay resident.
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| format!("launch official launcher {}: {e}", backup.display()))
}

fn spawn_direct_uninjected(phoenix_exe: &Path, client_args: &[String]) -> Result<(), String> {
    let mut args: Vec<String> = Vec::new();
    args.extend(
        client_args
            .iter()
            .filter(|a| !is_forbidden_client_arg(a))
            .cloned(),
    );
    let mut cmd = Command::new(phoenix_exe);
    cmd.args(&args)
        .current_dir(phoenix_exe.parent().unwrap_or_else(|| Path::new(".")))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.spawn()
        .map_err(|e| format!("launch {} directly: {e}", phoenix_exe.display()))?;
    Ok(())
}

fn direct_fallback(discord_dir: &Path, raw_args: &[String]) -> Result<(), String> {
    let ArgDecision::Normal { client_args } = classify_launcher_args(raw_args) else {
        return Err("no official backup launcher is available for this management command".into());
    };
    if read_distribution(&discord_dir.join("launcher_settings.toml")) != Distribution::Phoenix {
        return Err("no official backup launcher is available for the non-Phoenix distribution".into());
    }
    let Some(phoenix_exe) = discover_official_phoenix(discord_dir) else {
        return Err("no Phoenix installation found".into());
    };
    spawn_direct_uninjected(&phoenix_exe, &client_args)
}

fn bundle_has_injection(bundle_dir: &Path) -> bool {
    bundle_dir.join("pv-inject.exe").is_file() && bundle_dir.join("pv_loader.dll").is_file()
}

fn run_root_shim(discord_dir: &Path, args: &[String]) -> Result<(), String> {
    let bundle_for_log = bundle_dir_for(discord_dir);
    best_effort_self_heal(discord_dir, bundle_for_log.as_deref());
    let plan = plan_launch(discord_dir, args);
    match plan {
        LaunchPlan::Inject {
            phoenix_exe,
            bundle_dir,
            client_args,
            raw_args,
        } => match run_injector(&bundle_dir, &phoenix_exe, &client_args) {
            Ok(()) => Ok(()),
            Err(inject_error) => {
                log_shim(
                    &bundle_dir,
                    &format!(
                        "injection failed for {}: {inject_error}",
                        phoenix_exe.display()
                    ),
                );
                let backup = resolve_discord_backup(discord_dir);
                if backup.is_file() {
                    spawn_delegate(&backup, discord_dir, &raw_args)
                } else {
                    direct_fallback(discord_dir, &raw_args).map_err(|fallback| {
                        let msg = format!(
                            "{inject_error}; official backup missing; fallback failed: {fallback}"
                        );
                        log_shim(&bundle_dir, &msg);
                        msg
                    })
                }
            }
        },
        LaunchPlan::Delegate { backup, args } => {
            if backup.is_file() {
                match spawn_delegate(&backup, discord_dir, &args) {
                    Ok(()) => Ok(()),
                    Err(e) => direct_fallback(discord_dir, &args).map_err(|fallback| {
                        let msg = format!("{e}; fallback failed: {fallback}");
                        if let Some(b) = &bundle_for_log {
                            log_shim(b, &msg);
                        }
                        msg
                    }),
                }
            } else {
                direct_fallback(discord_dir, &args).map_err(|fallback| {
                    let msg = format!("backup launcher missing; fallback failed: {fallback}");
                    if let Some(b) = &bundle_for_log {
                        log_shim(b, &msg);
                    }
                    msg
                })
            }
        }
    }
}

/// Direct launch of a shimmed `phoenix-*\\Discord.exe`: inject its own backed-up
/// real binary (`Discord-original.exe`, or legacy `Discord.exe.pv-backup`)
/// without involving the root launcher.
fn run_phoenix_shim(
    discord_dir: &Path,
    phoenix_dir: &Path,
    args: &[String],
) -> Result<(), String> {
    let bundle_for_log = bundle_dir_for(discord_dir);
    best_effort_self_heal(discord_dir, bundle_for_log.as_deref());

    let backup = resolve_discord_backup(phoenix_dir);
    if !(backup.is_file() && starts_with_mz(&backup)) {
        return Err(format!(
            "PhoenixVencord shim at {} has no usable backup at {}; run pv-launcher.exe setup to repair",
            phoenix_dir.join("Discord.exe").display(),
            backup.display()
        ));
    }

    match classify_phoenix_args(args) {
        ArgDecision::Normal { client_args } => {
            let bundle_dir = bundle_dir_for(discord_dir)
                .filter(|b| bundle_has_injection(b));
            let Some(bundle_dir) = bundle_dir else {
                return spawn_delegate(&backup, phoenix_dir, &client_args).map_err(|e| {
                    let msg = format!(
                        "PhoenixVencord injection bundle missing for {}; direct fallback failed: {e}",
                        backup.display()
                    );
                    if let Some(b) = &bundle_for_log {
                        log_shim(b, &msg);
                    }
                    msg
                });
            };
            match run_injector(&bundle_dir, &backup, &client_args) {
                Ok(()) => Ok(()),
                Err(inject_error) => {
                    log_shim(
                        &bundle_dir,
                        &format!(
                            "injection failed for {}: {inject_error}",
                            backup.display()
                        ),
                    );
                    spawn_delegate(&backup, phoenix_dir, &client_args).map_err(|fallback| {
                        let msg = format!(
                            "{inject_error}; direct fallback to real Phoenix failed: {fallback}"
                        );
                        log_shim(&bundle_dir, &msg);
                        msg
                    })
                }
            }
        }
        ArgDecision::Delegate => spawn_delegate(&backup, phoenix_dir, args).map_err(|e| {
            let msg = format!(
                "delegating to backed-up Phoenix {} failed: {e}",
                backup.display()
            );
            if let Some(b) = &bundle_for_log {
                log_shim(b, &msg);
            }
            msg
        }),
    }
}

/// Launch of `app-*\\updater_launcher.exe` (usually because an official launcher
/// or self-heal invoked it). Normal launches inject Phoenix exactly like the
/// root shim; management commands go to its own backed-up updater launcher.
fn run_app_updater_shim(
    discord_dir: &Path,
    app_dir: &Path,
    args: &[String],
) -> Result<(), String> {
    let bundle_for_log = bundle_dir_for(discord_dir);
    best_effort_self_heal(discord_dir, bundle_for_log.as_deref());
    let own_backup = app_dir.join(APP_UPDATER_BACKUP_FILENAME);

    let delegate_own = |raw: &[String]| -> Result<(), String> {
        if own_backup.is_file() && starts_with_mz(&own_backup) {
            spawn_delegate(&own_backup, app_dir, raw)
        } else {
            Err(format!(
                "backup updater launcher missing: {}",
                own_backup.display()
            ))
        }
    };

    match classify_launcher_args(args) {
        ArgDecision::Normal { client_args } => {
            if read_distribution(&discord_dir.join("launcher_settings.toml"))
                != Distribution::Phoenix
            {
                return delegate_own(args);
            }
            let Some(phoenix_exe) = discover_official_phoenix(discord_dir) else {
                return delegate_own(args);
            };
            let Some(bundle_dir) =
                bundle_dir_for(discord_dir).filter(|b| bundle_has_injection(b))
            else {
                return delegate_own(args);
            };
            match run_injector(&bundle_dir, &phoenix_exe, &client_args) {
                Ok(()) => Ok(()),
                Err(inject_error) => {
                    log_shim(
                        &bundle_dir,
                        &format!(
                            "injection failed for {} via updater shim: {inject_error}",
                            phoenix_exe.display()
                        ),
                    );
                    if own_backup.is_file() {
                        spawn_delegate(&own_backup, app_dir, args)
                    } else {
                        direct_fallback(discord_dir, args).map_err(|fallback| {
                            let msg = format!(
                                "{inject_error}; updater backup missing; fallback failed: {fallback}"
                            );
                            log_shim(&bundle_dir, &msg);
                            msg
                        })
                    }
                }
            }
        }
        ArgDecision::Delegate => {
            if own_backup.is_file() {
                spawn_delegate(&own_backup, app_dir, args)
            } else {
                let root_backup = resolve_discord_backup(discord_dir);
                if root_backup.is_file() {
                    spawn_delegate(&root_backup, discord_dir, args)
                } else {
                    direct_fallback(discord_dir, args).map_err(|fallback| {
                        let msg = format!(
                            "updater backup missing; root backup missing; fallback failed: {fallback}"
                        );
                        if let Some(b) = &bundle_for_log {
                            log_shim(b, &msg);
                        }
                        msg
                    })
                }
            }
        }
    }
}

/// Runtime entry for the root `Discord.exe` shim with an explicit Discord
/// directory (kept for tests and callers that already know the directory).
pub fn run_shim(discord_dir: &Path, args: &[String]) -> Result<(), String> {
    run_root_shim(discord_dir, args)
}

/// Launch of root `Update.exe` (used by Windows `HKCU\...\Run` autostart and
/// legacy Squirrel shortcuts). Normal `--processStart Discord.exe` launches
/// inject Phoenix when `distribution = "phoenix"`; management/update flags
/// delegate unchanged to `Update-original.exe`.
fn run_update_shim(discord_dir: &Path, args: &[String]) -> Result<(), String> {
    let bundle_for_log = bundle_dir_for(discord_dir);
    best_effort_self_heal(discord_dir, bundle_for_log.as_deref());
    let own_backup = discord_dir.join(UPDATE_BACKUP_FILENAME);

    let delegate_own = |raw: &[String]| -> Result<(), String> {
        if own_backup.is_file() && starts_with_mz(&own_backup) {
            spawn_delegate(&own_backup, discord_dir, raw)
        } else {
            direct_fallback(discord_dir, raw).map_err(|fallback| {
                format!(
                    "backup Update-original.exe missing; fallback failed: {fallback}"
                )
            })
        }
    };

    match classify_launcher_args(args) {
        ArgDecision::Normal { client_args } => {
            if read_distribution(&discord_dir.join("launcher_settings.toml"))
                != Distribution::Phoenix
            {
                return delegate_own(args);
            }
            let Some(phoenix_exe) = discover_official_phoenix(discord_dir) else {
                return delegate_own(args);
            };
            let Some(bundle_dir) =
                bundle_dir_for(discord_dir).filter(|b| bundle_has_injection(b))
            else {
                return delegate_own(args);
            };
            match run_injector(&bundle_dir, &phoenix_exe, &client_args) {
                Ok(()) => Ok(()),
                Err(inject_error) => {
                    log_shim(
                        &bundle_dir,
                        &format!(
                            "injection failed for {} via Update.exe shim: {inject_error}",
                            phoenix_exe.display()
                        ),
                    );
                    delegate_own(args)
                }
            }
        }
        ArgDecision::Delegate => delegate_own(args),
    }
}

/// Runtime entry used by the `pv-shim` binary. Detects whether the running
/// executable is the root launcher shim, root `Update.exe` shim, a versioned
/// Phoenix shim, or an app updater shim from its own path.
pub fn run_shim_for_exe(exe: &Path, args: &[String]) -> Result<(), String> {
    match resolve_shim_role(exe) {
        ShimRole::Root { discord_dir } => run_root_shim(&discord_dir, args),
        ShimRole::Update { discord_dir } => run_update_shim(&discord_dir, args),
        ShimRole::Phoenix {
            discord_dir,
            phoenix_dir,
        } => run_phoenix_shim(&discord_dir, &phoenix_dir, args),
        ShimRole::AppUpdater { discord_dir, app_dir } => {
            run_app_updater_shim(&discord_dir, &app_dir, args)
        }
    }
}

#[cfg(not(windows))]
pub fn show_error_dialog(message: &str) {
    eprintln!("PhoenixVencord: {message}");
}

#[cfg(windows)]
pub fn show_error_dialog(message: &str) {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *mut std::ffi::c_void,
            text: *const u16,
            caption: *const u16,
            utype: u32,
        ) -> i32;
    }
    let text: Vec<u16> = OsStr::new(message)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let caption: Vec<u16> = OsStr::new("PhoenixVencord")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        MessageBoxW(null_mut(), text.as_ptr(), caption.as_ptr(), 0x0000_0010);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIM_BYTES_V1: &[u8] = b"MZ-shim-v1-PHOENIXVENCORD_AUTO_INJECT_SHIM_V1-payload";
    const SHIM_BYTES_V2: &[u8] = b"MZ-shim-v2-PHOENIXVENCORD_AUTO_INJECT_SHIM_V1-payload-longer";

    struct Fixture {
        base: PathBuf,
        discord_dir: PathBuf,
        bundle_dir: PathBuf,
    }

    impl Fixture {
        fn new(name: &str) -> Self {
            let base = std::env::temp_dir()
                .join("PhoenixVencord")
                .join("local")
                .join(format!("pv_shim_test_{name}_{}", std::process::id()));
            let _ = fs::remove_dir_all(&base);
            let discord_dir = base
                .join("AppData")
                .join("Local")
                .join("Discord");
            let bundle_dir = base
                .join("AppData")
                .join("Local")
                .join("PhoenixVencord");
            fs::create_dir_all(&discord_dir).unwrap();
            fs::create_dir_all(&bundle_dir).unwrap();
            Fixture {
                base,
                discord_dir,
                bundle_dir,
            }
        }

        fn write_bundle(&self, shim_bytes: &[u8]) {
            fs::write(self.bundle_dir.join("pv-inject.exe"), b"MZ").unwrap();
            fs::write(self.bundle_dir.join("pv_loader.dll"), b"MZ").unwrap();
            fs::write(self.bundle_dir.join("config.toml"), b"").unwrap();
            fs::write(self.bundle_dir.join("pv-shim.exe"), shim_bytes).unwrap();
        }

        fn write_phoenix(&self, version: &str) -> PathBuf {
            let dir = self.discord_dir.join(format!("phoenix-{version}"));
            fs::create_dir_all(&dir).unwrap();
            let exe = dir.join("Discord.exe");
            fs::write(&exe, b"MZ-phoenix").unwrap();
            exe
        }

        fn write_phoenix_with(&self, version: &str, bytes: &[u8]) -> PathBuf {
            let dir = self.discord_dir.join(format!("phoenix-{version}"));
            fs::create_dir_all(&dir).unwrap();
            let exe = dir.join("Discord.exe");
            fs::write(&exe, bytes).unwrap();
            exe
        }

        fn write_app(&self, version: &str, bytes: &[u8]) -> PathBuf {
            let dir = self.discord_dir.join(format!("app-{version}"));
            fs::create_dir_all(&dir).unwrap();
            let exe = dir.join(APP_UPDATER_EXE);
            fs::write(&exe, bytes).unwrap();
            exe
        }

        fn write_settings(&self, text: &str) {
            fs::write(self.discord_dir.join("launcher_settings.toml"), text).unwrap();
        }

        fn write_root(&self, bytes: &[u8]) {
            fs::write(self.discord_dir.join("Discord.exe"), bytes).unwrap();
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.base);
        }
    }

    #[test]
    fn classifies_normal_launch_and_management_args() {
        assert_eq!(
            classify_launcher_args(&[]),
            ArgDecision::Normal { client_args: vec![] }
        );
        assert_eq!(
            classify_launcher_args(&["--processStart".into(), "Discord.exe".into()]),
            ArgDecision::Normal { client_args: vec![] }
        );
        assert_eq!(
            classify_launcher_args(&[
                "--processStart".into(),
                "Discord.exe".into(),
                "--process-start-args".into(),
                "--start-inactive".into(),
            ]),
            ArgDecision::Normal {
                client_args: vec!["--start-inactive".into()]
            }
        );
        assert_eq!(
            classify_launcher_args(&[
                "--processStart".into(),
                "Discord.exe".into(),
                "--process-start-args".into(),
                "--start-inactive --title=\"a b\" --start-minimized".into(),
            ]),
            ArgDecision::Normal {
                client_args: vec!["--start-inactive".into(), "--title=a b".into()]
            }
        );
        assert_eq!(
            classify_launcher_args(&["--start-minimized".into()]),
            ArgDecision::Delegate
        );
        for delegate in [
            vec!["--update".to_string()],
            vec!["--install".to_string()],
            vec!["--uninstall".to_string()],
            vec!["--download".to_string()],
            vec!["--checkForUpdate".to_string()],
            vec!["--updateSelf".to_string()],
            vec!["--createShortcut".to_string()],
            vec!["--removeShortcut".to_string()],
            vec!["--releasify".to_string()],
            vec!["--processStart".into(), "Update.exe".into()],
            vec!["--processStartAndWait".into(), "Discord.exe".into()],
            vec!["--processStart".into()],
            vec!["--unknown".into()],
            vec!["positional".into()],
        ] {
            assert_eq!(
                classify_launcher_args(&delegate),
                ArgDecision::Delegate,
                "expected delegate for {delegate:?}"
            );
        }
    }

    #[test]
    fn parses_distribution_setting() {
        let fx = Fixture::new("dist");
        let settings = fx.discord_dir.join("launcher_settings.toml");
        assert_eq!(read_distribution(&settings), Distribution::Missing);
        fs::write(&settings, "distribution = \"phoenix\"\n").unwrap();
        assert_eq!(read_distribution(&settings), Distribution::Phoenix);
        fs::write(&settings, "# comment\ndistribution='app' # x\n").unwrap();
        assert_eq!(read_distribution(&settings), Distribution::Other);
        fs::write(
            &settings,
            "distribution = \"phoenix\"\ndistribution = \"app\"\n",
        )
        .unwrap();
        assert_eq!(read_distribution(&settings), Distribution::Ambiguous);
    }

    #[test]
    fn plans_inject_only_for_phoenix_distribution_and_valid_layout() {
        let fx = Fixture::new("plan");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        let old = fx.write_phoenix("2.0.100001");
        let newest = fx.write_phoenix("2.0.100002");
        let app_dir = fx.discord_dir.join("app-1.0.9999");
        fs::create_dir_all(&app_dir).unwrap();
        fs::write(app_dir.join("Discord.exe"), b"MZ").unwrap();

        let plan = plan_launch(
            &fx.discord_dir,
            &[
                "--processStart".into(),
                "Discord.exe".into(),
                "--process-start-args".into(),
                "--start-inactive".into(),
            ],
        );
        match plan {
            LaunchPlan::Inject {
                phoenix_exe,
                bundle_dir,
                client_args,
                ..
            } => {
                assert_eq!(phoenix_exe, newest);
                assert_ne!(phoenix_exe, old);
                assert_eq!(bundle_dir, fx.bundle_dir);
                assert_eq!(client_args, vec!["--start-inactive".to_string()]);
            }
            other => panic!("expected inject plan, got {other:?}"),
        }

        fx.write_settings("distribution = \"app\"\n");
        assert!(matches!(
            plan_launch(&fx.discord_dir, &[]),
            LaunchPlan::Delegate { .. }
        ));
        fx.write_settings("distribution = \"phoenix\"\n");
        assert!(matches!(
            plan_launch(&fx.discord_dir, &["--update".into()]),
            LaunchPlan::Delegate { .. }
        ));
        fs::remove_file(fx.bundle_dir.join("pv_loader.dll")).unwrap();
        assert!(matches!(
            plan_launch(&fx.discord_dir, &[]),
            LaunchPlan::Delegate { .. }
        ));
    }

    #[test]
    fn injector_args_match_launcher_contract_and_filter_forbidden() {
        let rendered: Vec<String> = injector_args(
            Path::new(r"C:\X\phoenix-2.0.1\Discord.exe"),
            Path::new(r"C:\X\pv_loader.dll"),
            &[
                "--start-inactive".into(),
                "--start-minimized".into(),
                "--start-minimized=1".into(),
            ],
        )
        .into_iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
        assert_eq!(rendered[0], r"C:\X\phoenix-2.0.1\Discord.exe");
        assert_eq!(rendered[1], r"C:\X\pv_loader.dll");
        assert!(!rendered.windows(2).any(|w| w == ["--secrets", "file"]));
        assert!(!rendered.contains(&"--multi-instance".to_string()));
        assert!(!rendered.contains(&"--no-store".to_string()));
        assert!(rendered.contains(&"--start-inactive".to_string()));
        assert!(!rendered.iter().any(|a| a.starts_with("--start-minimized")));
    }

    #[test]
    fn installs_backs_up_updates_and_restores() {
        let fx = Fixture::new("install");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        fx.write_phoenix("2.0.100002");
        let official_v1 = b"MZ official launcher v1";
        fx.write_root(official_v1);

        assert_eq!(
            install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
            AutoInjectOutcome::Applied
        );
        assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), SHIM_BYTES_V1);
        assert_eq!(
            fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
            official_v1
        );
        assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::Active);

        // Idempotent reinstall keeps the original official backup.
        assert_eq!(
            install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
            AutoInjectOutcome::AlreadyActive
        );
        assert_eq!(
            fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
            official_v1
        );

        // Upgrading the shim updates root but preserves the backup.
        fx.write_bundle(SHIM_BYTES_V2);
        assert_eq!(
            install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
            AutoInjectOutcome::UpdatedShim
        );
        assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), SHIM_BYTES_V2);
        assert_eq!(
            fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
            official_v1
        );

        // An official update overwrites root; setup backs up the new official
        // launcher and reinstalls the shim.
        let official_v2 = b"MZ official launcher v2 newer";
        fx.write_root(official_v2);
        assert_eq!(
            auto_inject_status(&fx.bundle_dir),
            AutoInjectStatus::OverwrittenByOfficialUpdate
        );
        assert_eq!(
            install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
            AutoInjectOutcome::Applied
        );
        assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), SHIM_BYTES_V2);
        assert_eq!(
            fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
            official_v2
        );

        assert_eq!(
            uninstall_auto_inject(&fx.bundle_dir).unwrap(),
            UninstallOutcome::Restored
        );
        assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), official_v2);
        assert!(!fx.discord_dir.join(BACKUP_FILENAME).exists());
        assert!(!state_path(&fx.bundle_dir).exists());
        assert_eq!(
            auto_inject_status(&fx.bundle_dir),
            AutoInjectStatus::NotInstalled
        );
    }

    #[test]
    fn uninstall_keeps_official_update_and_handles_missing_backup() {
        let fx = Fixture::new("uninstall_official");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        fx.write_phoenix("2.0.100002");
        fx.write_root(b"MZ official v1");
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();
        let official_v2 = b"MZ official v2 from update";
        fx.write_root(official_v2);
        assert_eq!(
            uninstall_auto_inject(&fx.bundle_dir).unwrap(),
            UninstallOutcome::LeftOfficialLauncher
        );
        assert_eq!(
            fs::read(fx.discord_dir.join("Discord.exe")).unwrap(),
            official_v2
        );
        assert!(!fx.discord_dir.join(BACKUP_FILENAME).exists());
        assert!(!state_path(&fx.bundle_dir).exists());

        let fx2 = Fixture::new("missing_backup");
        fx2.write_bundle(SHIM_BYTES_V1);
        fx2.write_settings("distribution = \"phoenix\"\n");
        fx2.write_phoenix("2.0.100002");
        fx2.write_root(b"MZ official v1");
        install_auto_inject(&fx2.discord_dir, &fx2.bundle_dir).unwrap();
        fs::remove_file(fx2.discord_dir.join(BACKUP_FILENAME)).unwrap();
        assert!(uninstall_auto_inject(&fx2.bundle_dir).is_err());
        assert_eq!(
            fs::read(fx2.discord_dir.join("Discord.exe")).unwrap(),
            SHIM_BYTES_V1
        );
        assert!(state_path(&fx2.bundle_dir).exists());

        // Recovery from the observed identical app-*\\updater_launcher.exe copy.
        let app_dir = fx2.discord_dir.join("app-1.0.9275");
        fs::create_dir_all(&app_dir).unwrap();
        let recovered = b"MZ official recovered from app updater_launcher";
        fs::write(app_dir.join("updater_launcher.exe"), recovered).unwrap();
        assert_eq!(
            install_auto_inject(&fx2.discord_dir, &fx2.bundle_dir).unwrap(),
            AutoInjectOutcome::Applied
        );
        assert_eq!(
            fs::read(fx2.discord_dir.join(BACKUP_FILENAME)).unwrap(),
            recovered
        );
        assert_eq!(
            uninstall_auto_inject(&fx2.bundle_dir).unwrap(),
            UninstallOutcome::Restored
        );
        assert_eq!(
            fs::read(fx2.discord_dir.join("Discord.exe")).unwrap(),
            recovered
        );
    }

    #[test]
    fn skips_missing_root_and_refuses_non_pe_root() {
        let fx = Fixture::new("guards");
        fx.write_bundle(SHIM_BYTES_V1);
        assert_eq!(
            install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
            AutoInjectOutcome::SkippedNoLauncher
        );
        fx.write_root(b"not a PE file");
        assert!(install_auto_inject(&fx.discord_dir, &fx.bundle_dir).is_err());
        assert_eq!(
            fs::read(fx.discord_dir.join("Discord.exe")).unwrap(),
            b"not a PE file"
        );
        assert!(!fx.discord_dir.join(BACKUP_FILENAME).exists());
    }

    #[cfg(windows)]
    #[test]
    fn spawns_backup_with_non_exe_suffix_without_console() {
        let fx = Fixture::new("delegate_spawn");
        let comspec = std::env::var_os("ComSpec")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows\System32\cmd.exe"));
        let backup = fx.discord_dir.join(BACKUP_FILENAME);
        fs::copy(&comspec, &backup).unwrap();
        let marker = fx.discord_dir.join("delegated.txt");
        // `cmd /c` quoting is fragile for arguments with escaped quotes; use a
        // relative redirection target in the working directory instead.
        spawn_delegate(
            &backup,
            &fx.discord_dir,
            &["/c".to_string(), "echo ok>delegated.txt".to_string()],
        )
        .unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !marker.is_file() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert_eq!(fs::read_to_string(&marker).unwrap().trim(), "ok");
    }

    #[test]
    fn picks_newest_phoenix_with_numeric_version_order() {
        let fx = Fixture::new("versions");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        fx.write_phoenix("2.0.99999");
        let newest = fx.write_phoenix("2.0.101989");
        fx.write_phoenix("2.0.101652");
        match plan_launch(&fx.discord_dir, &[]) {
            LaunchPlan::Inject { phoenix_exe, .. } => assert_eq!(phoenix_exe, newest),
            other => panic!("expected inject plan, got {other:?}"),
        }
    }

    #[test]
    fn repairs_invalid_backup_from_app_updater_launcher_and_handles_corrupt_state() {
        let fx = Fixture::new("repair_invalid_backup");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        fx.write_phoenix("2.0.100002");
        fx.write_root(b"MZ official v1");
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();

        // Simulate a truncated/corrupt backup while root is still the shim.
        fs::write(fx.discord_dir.join(BACKUP_FILENAME), b"XX").unwrap();
        let app_dir = fx.discord_dir.join("app-1.0.9275");
        fs::create_dir_all(&app_dir).unwrap();
        let recovered = b"MZ official from app updater_launcher";
        fs::write(app_dir.join("updater_launcher.exe"), recovered).unwrap();
        assert_eq!(
            install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
            AutoInjectOutcome::Applied
        );
        assert_eq!(
            fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
            recovered
        );

        // Corrupt state file: uninstall still restores from the adjacent
        // backup using the derived sibling Discord directory.
        fs::write(state_path(&fx.bundle_dir), b"not json").unwrap();
        assert_eq!(
            auto_inject_status(&fx.bundle_dir),
            AutoInjectStatus::StateUnreadable
        );
        assert_eq!(
            uninstall_auto_inject(&fx.bundle_dir).unwrap(),
            UninstallOutcome::Restored
        );
        assert_eq!(
            fs::read(fx.discord_dir.join("Discord.exe")).unwrap(),
            recovered
        );
        assert!(!fx.discord_dir.join(BACKUP_FILENAME).exists());
        assert!(!state_path(&fx.bundle_dir).exists());
    }

    #[test]
    fn resolves_shim_roles_and_runtime_exe() {
        let fx = Fixture::new("roles");
        let root = fx.discord_dir.join("Discord.exe");
        fs::write(&root, SHIM_BYTES_V1).unwrap();
        let phoenix_exe = fx.write_phoenix("2.0.100002");
        let app_exe = fx.write_app("1.0.9999", b"MZ-app-updater");
        let canonical_root_dir = fs::canonicalize(&fx.discord_dir).unwrap();
        let canonical_phoenix_dir =
            fs::canonicalize(fx.discord_dir.join("phoenix-2.0.100002")).unwrap();
        let canonical_app_dir = fs::canonicalize(fx.discord_dir.join("app-1.0.9999")).unwrap();

        assert_eq!(
            resolve_shim_role(&root),
            ShimRole::Root {
                discord_dir: canonical_root_dir.clone()
            }
        );
        assert_eq!(
            resolve_shim_role(&phoenix_exe),
            ShimRole::Phoenix {
                discord_dir: canonical_root_dir.clone(),
                phoenix_dir: canonical_phoenix_dir.clone()
            }
        );
        assert_eq!(
            resolve_shim_role(&app_exe),
            ShimRole::AppUpdater {
                discord_dir: canonical_root_dir.clone(),
                app_dir: canonical_app_dir.clone()
            }
        );
        let update_exe = fx.discord_dir.join(UPDATE_EXE_FILENAME);
        fs::write(&update_exe, b"MZ-squirrel-update").unwrap();
        assert_eq!(
            resolve_shim_role(&update_exe),
            ShimRole::Update {
                discord_dir: canonical_root_dir.clone()
            }
        );
        // Unrelated locations fall back to root semantics.
        let stray = fx.base.join("other").join("Discord.exe");
        assert!(matches!(resolve_shim_role(&stray), ShimRole::Root { .. }));
        // A real (unshimmed) Phoenix executable is its own runtime target.
        assert_eq!(
            phoenix_runtime_exe(&fx.discord_dir.join("phoenix-2.0.100002")),
            Some(phoenix_exe.clone())
        );
        // A shim next to a real backup resolves to the backup; missing backup
        // fails closed.
        fs::write(&phoenix_exe, SHIM_BYTES_V1).unwrap();
        assert_eq!(phoenix_runtime_exe(&phoenix_exe.parent().unwrap()), None);
        fs::write(
            fx.discord_dir
                .join("phoenix-2.0.100002")
                .join(PHOENIX_BACKUP_FILENAME),
            b"MZ-real-phoenix",
        )
        .unwrap();
        assert_eq!(
            phoenix_runtime_exe(&phoenix_exe.parent().unwrap()),
            Some(
                fx.discord_dir
                    .join("phoenix-2.0.100002")
                    .join(PHOENIX_BACKUP_FILENAME)
            )
        );
    }

    #[test]
    fn shims_and_restores_root_update_exe() {
        let fx = Fixture::new("update_exe");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        fx.write_phoenix("2.0.100002");
        fx.write_root(b"MZ official root launcher");
        let official_update = b"MZ official squirrel Update.exe";
        let update_exe = fx.discord_dir.join(UPDATE_EXE_FILENAME);
        let update_backup = fx.discord_dir.join(UPDATE_BACKUP_FILENAME);
        fs::write(&update_exe, official_update).unwrap();

        assert_eq!(
            install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
            AutoInjectOutcome::Applied
        );
        assert_eq!(fs::read(&update_exe).unwrap(), SHIM_BYTES_V1);
        assert_eq!(fs::read(&update_backup).unwrap(), official_update);
        assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::Active);

        // Idempotent reinstall leaves backup untouched.
        assert_eq!(
            install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
            AutoInjectOutcome::AlreadyActive
        );
        assert_eq!(fs::read(&update_backup).unwrap(), official_update);

        // Unshimmed Update.exe is detected by status and self_heal_needed.
        let newer_update = b"MZ newer official Update.exe";
        fs::write(&update_exe, newer_update).unwrap();
        assert_eq!(
            auto_inject_status(&fx.bundle_dir),
            AutoInjectStatus::PartiallyActive
        );
        assert!(self_heal_needed(&fx.discord_dir));

        // Uninstall restores root Discord.exe but never overwrites a newer official Update.exe.
        assert_eq!(
            uninstall_auto_inject(&fx.bundle_dir).unwrap(),
            UninstallOutcome::Restored
        );
        assert_eq!(fs::read(&update_exe).unwrap(), newer_update);
        assert!(!update_backup.exists());

        // Reinstall and normal uninstall restores original Update.exe.
        assert_eq!(
            install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
            AutoInjectOutcome::Applied
        );
        assert_eq!(fs::read(&update_exe).unwrap(), SHIM_BYTES_V1);
        assert_eq!(fs::read(&update_backup).unwrap(), newer_update);
        assert_eq!(
            uninstall_auto_inject(&fx.bundle_dir).unwrap(),
            UninstallOutcome::Restored
        );
        assert_eq!(fs::read(&update_exe).unwrap(), newer_update);
        assert!(!update_backup.exists());
    }

    #[test]
    fn classify_phoenix_args_forwards_normal_launch_and_delegates_management() {
        assert_eq!(
            classify_phoenix_args(&[
                "--multi-instance".into(),
                "--start-inactive".into(),
                "--start-minimized".into(),
            ]),
            ArgDecision::Normal {
                client_args: vec!["--multi-instance".into(), "--start-inactive".into()]
            }
        );
        assert_eq!(
            classify_phoenix_args(&[]),
            ArgDecision::Normal { client_args: vec![] }
        );
        for delegate in [
            vec!["--update".to_string()],
            vec!["--processStart".to_string(), "Discord.exe".to_string()],
            vec!["--processStart=Discord.exe".to_string()],
            vec!["--process-start-args".to_string(), "x".to_string()],
            vec!["--processStartAndWait".to_string()],
            vec!["--install".to_string()],
        ] {
            assert_eq!(
                classify_phoenix_args(&delegate),
                ArgDecision::Delegate,
                "expected delegate for {delegate:?}"
            );
        }
    }

    #[test]
    fn shims_root_phoenix_and_app_updater_and_restores_all() {
        let fx = Fixture::new("all_children");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        let root_official = b"MZ official root launcher v1";
        fx.write_root(root_official);
        let phoenix_exe = fx.write_phoenix_with("2.0.100002", b"MZ-phoenix-runtime");
        let old_phoenix = fx.write_phoenix_with("2.0.100001", b"MZ-old-phoenix-runtime");
        let app_exe = fx.write_app("1.0.9999", b"MZ-app-updater");

        assert_eq!(
            install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
            AutoInjectOutcome::Applied
        );
        assert_eq!(fs::read(&fx.discord_dir.join("Discord.exe")).unwrap(), SHIM_BYTES_V1);
        assert_eq!(fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(), root_official);
        for (exe, backup, real) in [
            (&phoenix_exe, PHOENIX_BACKUP_FILENAME, b"MZ-phoenix-runtime".as_slice()),
            (&old_phoenix, PHOENIX_BACKUP_FILENAME, b"MZ-old-phoenix-runtime".as_slice()),
            (&app_exe, APP_UPDATER_BACKUP_FILENAME, b"MZ-app-updater".as_slice()),
        ] {
            assert_eq!(fs::read(exe).unwrap(), SHIM_BYTES_V1);
            let backup_path = exe.parent().unwrap().join(backup);
            assert_eq!(fs::read(&backup_path).unwrap(), real);
        }

        // State records every shimmed child with real hashes/sizes.
        let state: Value =
            serde_json::from_str(&fs::read_to_string(state_path(&fx.bundle_dir)).unwrap()).unwrap();
        let phoenix = state.get("phoenix").and_then(Value::as_array).unwrap();
        assert_eq!(phoenix.len(), 2);
        assert_eq!(phoenix[0].get("version").and_then(Value::as_str), Some("2.0.100001"));
        assert_eq!(
            phoenix[1].get("official_sha256").and_then(Value::as_str),
            Some(sha256_bytes(b"MZ-phoenix-runtime").as_str())
        );
        let app = state.get("app").and_then(Value::as_array).unwrap();
        assert_eq!(app.len(), 1);
        assert_eq!(app[0].get("version").and_then(Value::as_str), Some("1.0.9999"));

        assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::Active);
        assert!(!self_heal_needed(&fx.discord_dir));
        match plan_launch(&fx.discord_dir, &[]) {
            LaunchPlan::Inject { phoenix_exe, .. } => {
                assert_eq!(
                    phoenix_exe,
                    fx.discord_dir
                        .join("phoenix-2.0.100002")
                        .join(PHOENIX_BACKUP_FILENAME)
                );
            }
            other => panic!("expected inject plan, got {other:?}"),
        }

        // Idempotent when everything is already shimmed.
        assert_eq!(
            install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap(),
            AutoInjectOutcome::AlreadyActive
        );

        assert_eq!(
            uninstall_auto_inject(&fx.bundle_dir).unwrap(),
            UninstallOutcome::Restored
        );
        assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), root_official);
        assert_eq!(fs::read(&phoenix_exe).unwrap(), b"MZ-phoenix-runtime");
        assert_eq!(fs::read(&old_phoenix).unwrap(), b"MZ-old-phoenix-runtime");
        assert_eq!(fs::read(&app_exe).unwrap(), b"MZ-app-updater");
        for path in [
            fx.discord_dir.join(BACKUP_FILENAME),
            phoenix_exe.parent().unwrap().join(PHOENIX_BACKUP_FILENAME),
            old_phoenix.parent().unwrap().join(PHOENIX_BACKUP_FILENAME),
            app_exe.parent().unwrap().join(APP_UPDATER_BACKUP_FILENAME),
        ] {
            assert!(!path.exists(), "{} should be removed", path.display());
        }
        assert!(!state_path(&fx.bundle_dir).exists());
        assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::NotInstalled);
    }

    #[test]
    fn status_and_self_heal_cover_new_version_and_root_overwrite() {
        let fx = Fixture::new("selfheal");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        fx.write_root(b"MZ official root v1");
        fx.write_phoenix_with("2.0.100002", b"MZ-phoenix-runtime");
        fx.write_app("1.0.9999", b"MZ-app-updater");
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();

        // Official update adds a new Phoenix and app directory without a shim.
        let new_phoenix = fx.write_phoenix_with("2.0.100003", b"MZ-new-phoenix-runtime");
        let new_app = fx.write_app("1.0.10000", b"MZ-new-app-updater");
        assert!(self_heal_needed(&fx.discord_dir));
        assert_eq!(
            auto_inject_status(&fx.bundle_dir),
            AutoInjectStatus::PartiallyActive
        );
        match plan_launch(&fx.discord_dir, &[]) {
            LaunchPlan::Inject { phoenix_exe, .. } => {
                // Before self-heal the new version is unshimmed: the real exe.
                assert_eq!(phoenix_exe, new_phoenix);
            }
            other => panic!("expected inject plan, got {other:?}"),
        }

        // An official update also restored root Discord.exe to the official binary.
        fx.write_root(b"MZ official root v2");
        assert_eq!(
            auto_inject_status(&fx.bundle_dir),
            AutoInjectStatus::OverwrittenByOfficialUpdate
        );
        best_effort_self_heal(&fx.discord_dir, Some(&fx.bundle_dir));
        assert!(!self_heal_needed(&fx.discord_dir));
        assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::Active);
        assert_eq!(fs::read(&fx.discord_dir.join("Discord.exe")).unwrap(), SHIM_BYTES_V1);
        assert_eq!(
            fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
            b"MZ official root v2"
        );
        assert_eq!(fs::read(&new_phoenix).unwrap(), SHIM_BYTES_V1);
        assert_eq!(
            fs::read(new_phoenix.parent().unwrap().join(PHOENIX_BACKUP_FILENAME)).unwrap(),
            b"MZ-new-phoenix-runtime"
        );
        assert_eq!(fs::read(&new_app).unwrap(), SHIM_BYTES_V1);
        assert_eq!(
            fs::read(new_app.parent().unwrap().join(APP_UPDATER_BACKUP_FILENAME)).unwrap(),
            b"MZ-new-app-updater"
        );
        match plan_launch(&fx.discord_dir, &[]) {
            LaunchPlan::Inject { phoenix_exe, .. } => {
                assert_eq!(
                    phoenix_exe,
                    new_phoenix.parent().unwrap().join(PHOENIX_BACKUP_FILENAME)
                );
            }
            other => panic!("expected inject plan, got {other:?}"),
        }

        assert_eq!(
            uninstall_auto_inject(&fx.bundle_dir).unwrap(),
            UninstallOutcome::Restored
        );
        assert_eq!(
            fs::read(fx.discord_dir.join("Discord.exe")).unwrap(),
            b"MZ official root v2"
        );
        assert_eq!(fs::read(&new_phoenix).unwrap(), b"MZ-new-phoenix-runtime");
        assert_eq!(fs::read(&new_app).unwrap(), b"MZ-new-app-updater");
    }

    #[test]
    fn migrates_legacy_pv_backup_to_discord_original() {
        let fx = Fixture::new("migrate_legacy");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        let root_official = b"MZ official root launcher legacy";
        let phoenix_real = b"MZ-phoenix-runtime-legacy";
        fs::write(fx.discord_dir.join("Discord.exe"), SHIM_BYTES_V1).unwrap();
        fs::write(fx.discord_dir.join(LEGACY_BACKUP_FILENAME), root_official).unwrap();
        let phoenix_dir = fx.discord_dir.join("phoenix-2.0.101989");
        fs::create_dir_all(&phoenix_dir).unwrap();
        fs::write(phoenix_dir.join("Discord.exe"), SHIM_BYTES_V1).unwrap();
        fs::write(phoenix_dir.join(LEGACY_BACKUP_FILENAME), phoenix_real).unwrap();

        assert!(self_heal_needed(&fx.discord_dir));
        assert_eq!(
            phoenix_runtime_exe(&phoenix_dir),
            Some(phoenix_dir.join(LEGACY_BACKUP_FILENAME))
        );

        let outcome = install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();
        assert_eq!(outcome, AutoInjectOutcome::Applied);
        assert!(!fx.discord_dir.join(LEGACY_BACKUP_FILENAME).exists());
        assert_eq!(
            fs::read(fx.discord_dir.join(BACKUP_FILENAME)).unwrap(),
            root_official
        );
        assert!(!phoenix_dir.join(LEGACY_BACKUP_FILENAME).exists());
        assert_eq!(
            fs::read(phoenix_dir.join(PHOENIX_BACKUP_FILENAME)).unwrap(),
            phoenix_real
        );
        assert!(!self_heal_needed(&fx.discord_dir));
        assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::Active);
    }

    #[test]
    fn status_reports_missing_child_backup() {
        let fx = Fixture::new("child_backup_missing");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        fx.write_root(b"MZ official root v1");
        let phoenix_exe = fx.write_phoenix_with("2.0.100002", b"MZ-phoenix-runtime");
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();
        fs::remove_file(phoenix_exe.parent().unwrap().join(PHOENIX_BACKUP_FILENAME)).unwrap();
        assert!(self_heal_needed(&fx.discord_dir));
        assert_eq!(
            auto_inject_status(&fx.bundle_dir),
            AutoInjectStatus::BackupMissing
        );
    }

    #[test]
    fn uninstall_fails_closed_when_child_backup_missing_then_recovers() {
        let fx = Fixture::new("child_restore_failure");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        fx.write_root(b"MZ official root v1");
        let phoenix_exe = fx.write_phoenix_with("2.0.100002", b"MZ-phoenix-runtime");
        let app_exe = fx.write_app("1.0.9999", b"MZ-app-updater");
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();
        let phoenix_backup = phoenix_exe.parent().unwrap().join(PHOENIX_BACKUP_FILENAME);
        fs::remove_file(&phoenix_backup).unwrap();

        let err = uninstall_auto_inject(&fx.bundle_dir).unwrap_err();
        assert!(err.contains("could not restore all versioned launchers"));
        // Root stays shimmed and state stays so a retry can finish.
        assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), SHIM_BYTES_V1);
        assert!(state_path(&fx.bundle_dir).exists());
        assert_eq!(fs::read(&phoenix_exe).unwrap(), SHIM_BYTES_V1);

        // A child backup whose bytes do not match the recorded hash is refused.
        fs::write(&phoenix_backup, b"MZ-tampered-backup").unwrap();
        assert!(uninstall_auto_inject(&fx.bundle_dir).is_err());
        assert_eq!(fs::read(&phoenix_exe).unwrap(), SHIM_BYTES_V1);

        fs::write(&phoenix_backup, b"MZ-phoenix-runtime").unwrap();
        assert_eq!(
            uninstall_auto_inject(&fx.bundle_dir).unwrap(),
            UninstallOutcome::Restored
        );
        assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), b"MZ official root v1");
        assert_eq!(fs::read(&phoenix_exe).unwrap(), b"MZ-phoenix-runtime");
        assert_eq!(fs::read(&app_exe).unwrap(), b"MZ-app-updater");
        assert!(!state_path(&fx.bundle_dir).exists());
    }

    #[test]
    fn uninstall_cleans_stale_child_backup_next_to_newer_official_exe() {
        let fx = Fixture::new("child_stale_backup");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        fx.write_root(b"MZ official root v1");
        let phoenix_exe = fx.write_phoenix_with("2.0.100002", b"MZ-phoenix-runtime");
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();
        // Official update replaces the versioned Diskord.exe but leaves our backup.
        fs::write(&phoenix_exe, b"MZ-newer-official-phoenix").unwrap();
        assert_eq!(
            uninstall_auto_inject(&fx.bundle_dir).unwrap(),
            UninstallOutcome::Restored
        );
        assert_eq!(fs::read(&phoenix_exe).unwrap(), b"MZ-newer-official-phoenix");
        assert!(!phoenix_exe.parent().unwrap().join(PHOENIX_BACKUP_FILENAME).exists());
        assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), b"MZ official root v1");
    }

    #[test]
    fn uninstall_with_corrupt_state_restores_child_shims_too() {
        let fx = Fixture::new("corrupt_state_children");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        fx.write_root(b"MZ official root v1");
        let phoenix_exe = fx.write_phoenix_with("2.0.100002", b"MZ-phoenix-runtime");
        let app_exe = fx.write_app("1.0.9999", b"MZ-app-updater");
        install_auto_inject(&fx.discord_dir, &fx.bundle_dir).unwrap();
        fs::write(state_path(&fx.bundle_dir), b"not json").unwrap();
        assert_eq!(
            auto_inject_status(&fx.bundle_dir),
            AutoInjectStatus::StateUnreadable
        );
        assert_eq!(
            uninstall_auto_inject(&fx.bundle_dir).unwrap(),
            UninstallOutcome::Restored
        );
        assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), b"MZ official root v1");
        assert_eq!(fs::read(&phoenix_exe).unwrap(), b"MZ-phoenix-runtime");
        assert_eq!(fs::read(&app_exe).unwrap(), b"MZ-app-updater");
        assert!(!state_path(&fx.bundle_dir).exists());
    }

    #[test]
    fn reads_legacy_state_without_child_records() {
        let fx = Fixture::new("legacy_state");
        fx.write_bundle(SHIM_BYTES_V1);
        fx.write_settings("distribution = \"phoenix\"\n");
        fx.write_root(SHIM_BYTES_V1);
        fs::write(fx.discord_dir.join(BACKUP_FILENAME), b"MZ official root v1").unwrap();
        let legacy = serde_json::json!({
            "scheme": 1,
            "discord_dir": fx.discord_dir.to_string_lossy(),
            "backup": BACKUP_FILENAME,
            "official_sha256": sha256_bytes(b"MZ official root v1"),
            "official_size": b"MZ official root v1".len(),
            "shim_sha256": sha256_bytes(SHIM_BYTES_V1),
            "shim_size": SHIM_BYTES_V1.len(),
        });
        fs::write(state_path(&fx.bundle_dir), serde_json::to_vec(&legacy).unwrap()).unwrap();
        assert_eq!(auto_inject_status(&fx.bundle_dir), AutoInjectStatus::Active);
        assert_eq!(
            uninstall_auto_inject(&fx.bundle_dir).unwrap(),
            UninstallOutcome::Restored
        );
        assert_eq!(fs::read(fx.discord_dir.join("Discord.exe")).unwrap(), b"MZ official root v1");
    }
}
