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

mod args;
mod hash_io;
mod runner;
mod state;

pub use runner::{run_shim, run_shim_for_exe, show_error_dialog};

pub use args::{classify_launcher_args, classify_phoenix_args, injector_args, plan_launch, split_windows_args};
pub use hash_io::{is_shim_file, sha256_bytes, sha256_file};
use hash_io::{contains_marker, copy_atomic_verified, starts_with_mz, tmp_path, write_atomic};
use runner::log_shim;
#[cfg(test)]
use runner::spawn_delegate;
#[cfg(test)]
use serde_json::Value;
use state::{read_state, state_path, write_state, ShimRecord};

use std::fs;
use std::path::{Component, Path, PathBuf};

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

#[cfg(test)]
mod tests;
