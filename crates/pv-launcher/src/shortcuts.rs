//! Windows Desktop and Start Menu shortcut creation and cleanup.

use std::env;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};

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

pub(crate) fn shortcut_paths() -> Vec<PathBuf> {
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

pub(crate) fn create_shortcut(link: &Path, target: &Path, working_dir: &Path) -> Result<(), String> {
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

