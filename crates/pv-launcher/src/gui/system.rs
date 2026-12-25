//! Local isolated install discovery and Discord process helpers.

use super::i18n::Lang;
use crate::discovery::discover_isolated_under;
use crate::{
    default_installed_dir, is_isolated_local_exe, load_registered_isolated_paths, ISOLATED_MARKER,
};
use std::path::{Path, PathBuf};

pub(super) fn discover_local_installs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut push_iso = |ins_exe: PathBuf| {
        if is_isolated_local_exe(&ins_exe) && !out.contains(&ins_exe) {
            out.push(ins_exe);
        }
    };

    // 1. Scan %LOCALAPPDATA%\PhoenixVencord\isolated\ (default isolated copies)
    if let Some(installed_root) = default_installed_dir() {
        let iso_root = installed_root.join("isolated");
        for ins in discover_isolated_under(&iso_root) {
            push_iso(ins.exe);
        }
    }
    // 2. Scan user-chosen custom isolated folders recorded in isolated-paths.txt
    for root in load_registered_isolated_paths() {
        for ins in discover_isolated_under(&root) {
            push_iso(ins.exe);
        }
    }
    // 3. Scan current working directory and nearby PhoenixVencord\local\ workspaces
    if let Ok(cwd) = std::env::current_dir() {
        for root in [cwd.clone(), cwd.join("local")] {
            for ins in discover_isolated_under(&root) {
                push_iso(ins.exe);
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(mut dir) = exe.parent().map(Path::to_path_buf) {
            for _ in 0..5 {
                for root in [dir.clone(), dir.join("local")] {
                    for ins in discover_isolated_under(&root) {
                        push_iso(ins.exe);
                    }
                }
                if !dir.pop() {
                    break;
                }
            }
        }
    }
    // 4. Scan top-level marked (.pv-isolated) folders under Desktop / Downloads
    if let Some(home) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        for parent in [
            home.join("Desktop"),
            home.join("OneDrive").join("Desktop"),
            home.join("Downloads"),
        ] {
            if let Ok(entries) = std::fs::read_dir(&parent) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() && p.join(ISOLATED_MARKER).is_file() {
                        for ins in discover_isolated_under(&p) {
                            push_iso(ins.exe);
                        }
                    }
                }
            }
        }
    }
    out
}

pub(super) fn stop_running_discord_exes() -> Result<usize, String> {
    #[cfg(windows)]
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        "$p = @(Get-Process -Name Discord* -ErrorAction SilentlyContinue); $n = $p.Count; if ($n -gt 0) { $p | Stop-Process -Force -ErrorAction SilentlyContinue }; Write-Output $n",
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .output()
        .map_err(|e| Lang::detect().close_discord_error(&e.to_string()))?;
    let count = String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<usize>()
        .unwrap_or(0);
    // Give Windows a brief moment to release file locks on Discord.exe / pv_loader.dll.
    std::thread::sleep(std::time::Duration::from_millis(500));
    Ok(count)
}

pub(super) fn query_running_exes() -> Vec<String> {
    #[cfg(windows)]
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        "Get-Process -Name Discord* -ErrorAction SilentlyContinue | Where-Object { $_.Path } | ForEach-Object { $_.Path.ToLowerInvariant() }",
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let Ok(out) = cmd.output() else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

