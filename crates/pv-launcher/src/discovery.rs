//! Enhanced Discord Phoenix path discovery for `pv-launcher`.
//!
//! Combines environment variables, Windows Registry uninstall/app-paths keys,
//! Desktop / Start Menu `.lnk` shortcuts, fixed drive common folders, running
//! process paths, and local isolated workspaces.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use crate::{compare_versions, is_isolated_local_exe, PhoenixInstall, ISOLATED_MARKER};

pub const DISCORD_FLAVORS: &[&str] = &[
    "Discord",
    "DiscordPTB",
    "DiscordCanary",
    "DiscordDevelopment",
];

#[cfg(windows)]
mod win_reg {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};

    pub type Hkey = isize;
    pub const HKEY_CURRENT_USER: Hkey = -0x7FFF_FFFF_isize; // 0x80000001
    pub const HKEY_LOCAL_MACHINE: Hkey = -0x7FFF_FFFE_isize; // 0x80000002
    const KEY_READ: u32 = 0x20019;
    const ERROR_SUCCESS: i32 = 0;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            hkey: Hkey,
            sub_key: *const u16,
            options: u32,
            sam_desired: u32,
            result: *mut Hkey,
        ) -> i32;
        fn RegEnumKeyExW(
            hkey: Hkey,
            index: u32,
            name: *mut u16,
            name_len: *mut u32,
            reserved: *mut u32,
            class: *mut u16,
            class_len: *mut u32,
            last_write_time: *mut u8,
        ) -> i32;
        fn RegQueryValueExW(
            hkey: Hkey,
            value_name: *const u16,
            reserved: *mut u32,
            val_type: *mut u32,
            data: *mut u8,
            data_len: *mut u32,
        ) -> i32;
        fn RegCloseKey(hkey: Hkey) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetLogicalDrives() -> u32;
        pub fn GetDriveTypeW(root_path: *const u16) -> u32;
    }

    pub const DRIVE_FIXED: u32 = 3;

    fn to_wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    pub fn enum_subkeys(root: Hkey, subkey: &str) -> Vec<String> {
        let mut hkey: Hkey = 0;
        let wsub = to_wide(subkey);
        if unsafe { RegOpenKeyExW(root, wsub.as_ptr(), 0, KEY_READ, &mut hkey) } != ERROR_SUCCESS {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut idx = 0u32;
        let mut buf = vec![0u16; 512];
        loop {
            let mut len = buf.len() as u32;
            let rc = unsafe {
                RegEnumKeyExW(
                    hkey,
                    idx,
                    buf.as_mut_ptr(),
                    &mut len,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            };
            if rc != ERROR_SUCCESS {
                break;
            }
            let s = OsString::from_wide(&buf[..len as usize])
                .to_string_lossy()
                .into_owned();
            out.push(s);
            idx += 1;
        }
        unsafe { RegCloseKey(hkey) };
        out
    }

    pub fn query_string_value(root: Hkey, subkey: &str, value_name: Option<&str>) -> Option<String> {
        let mut hkey: Hkey = 0;
        let wsub = to_wide(subkey);
        if unsafe { RegOpenKeyExW(root, wsub.as_ptr(), 0, KEY_READ, &mut hkey) } != ERROR_SUCCESS {
            return None;
        }
        let wval = value_name.map(to_wide);
        let name_ptr = wval.as_ref().map_or(std::ptr::null(), |v| v.as_ptr());
        let mut val_type = 0u32;
        let mut bytes = 0u32;
        let rc = unsafe {
            RegQueryValueExW(
                hkey,
                name_ptr,
                std::ptr::null_mut(),
                &mut val_type,
                std::ptr::null_mut(),
                &mut bytes,
            )
        };
        if rc != ERROR_SUCCESS || bytes < 2 || bytes > 32768 || (val_type != 1 && val_type != 2) {
            unsafe { RegCloseKey(hkey) };
            return None;
        }
        let mut buf = vec![0u16; (bytes as usize + 1) / 2];
        let mut actual = bytes;
        let rc2 = unsafe {
            RegQueryValueExW(
                hkey,
                name_ptr,
                std::ptr::null_mut(),
                &mut val_type,
                buf.as_mut_ptr() as *mut u8,
                &mut actual,
            )
        };
        unsafe { RegCloseKey(hkey) };
        if rc2 != ERROR_SUCCESS {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let s = OsString::from_wide(&buf[..end])
            .to_string_lossy()
            .trim()
            .to_string();
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    }
}

/// Cleans a Windows Registry command/icon/path value into a filesystem path.
/// Handles surrounding quotes, `,0` icon indices, CLI arguments after `.exe`,
/// and `%ENV_VAR%` expansion.
pub fn parse_registry_path_value(raw: &str) -> Option<PathBuf> {
    let mut s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if let Some(rest) = s.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            s = &rest[..end];
        } else {
            s = rest;
        }
    } else if let Some(idx) = s.to_ascii_lowercase().find(".exe") {
        s = &s[..idx + 4];
    } else if let Some(idx) = s.rfind(',') {
        // Strip ",0" icon index when not inside path
        if s[idx + 1..].trim().chars().all(|c| c.is_ascii_digit() || c == '-') {
            s = &s[..idx];
        }
    }
    let expanded = expand_env_vars(s.trim());
    if expanded.is_empty() {
        return None;
    }
    Some(PathBuf::from(expanded))
}

fn expand_env_vars(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        if let Some(end) = after.find('%') {
            let var = &after[..end];
            if !var.is_empty() {
                if let Some(val) = env::var_os(var) {
                    out.push_str(&val.to_string_lossy());
                    rest = &after[end + 1..];
                    continue;
                }
            }
            out.push('%');
            out.push_str(var);
            out.push('%');
            rest = &after[end + 1..];
        } else {
            out.push('%');
            out.push_str(after);
            rest = "";
        }
    }
    out.push_str(rest);
    out
}

/// Converts a candidate file or directory path (e.g. `...\Discord\Update.exe` or
/// `...\Discord\phoenix-2.0.102170\Discord.exe`) into the Discord root folder
/// that contains `phoenix-*` subdirectories.
pub fn normalize_discord_root(candidate: &Path) -> Option<PathBuf> {
    let dir = if candidate.is_file() || candidate.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
        candidate.parent()?
    } else {
        candidate
    };
    let name = dir.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if name.starts_with("phoenix-") || name.starts_with("app-") {
        return dir.parent().map(Path::to_path_buf);
    }
    Some(dir.to_path_buf())
}

/// Enumerates candidate Discord root directories from environment paths,
/// fixed drives, Windows Registry, and Desktop/Start Menu `.lnk` shortcuts.
pub fn discover_official_discord_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();

    let mut push_root = |p: PathBuf| {
        if !p.is_dir() {
            return;
        }
        let key = p.to_string_lossy().to_ascii_lowercase();
        if seen.insert(key) {
            roots.push(p);
        }
    };

    // 1. Standard environment locations across all Discord flavors
    for var in ["LOCALAPPDATA", "APPDATA", "PROGRAMFILES", "PROGRAMFILES(X86)"] {
        if let Some(base) = env::var_os(var).map(PathBuf::from) {
            for flavor in DISCORD_FLAVORS {
                push_root(base.join(flavor));
            }
        }
    }

    // 2. Fixed drive common install directories (e.g. D:\Discord, D:\Games\Discord)
    for drive in fixed_drive_roots() {
        for sub in ["", "Games", "Apps", "Program Files", "Program Files (x86)"] {
            let parent = if sub.is_empty() {
                drive.clone()
            } else {
                drive.join(sub)
            };
            if !parent.is_dir() {
                continue;
            }
            for flavor in DISCORD_FLAVORS {
                push_root(parent.join(flavor));
            }
        }
    }

    // 3. Windows Registry (Uninstall & App Paths)
    for p in discover_registry_discord_paths() {
        if let Some(root) = normalize_discord_root(&p) {
            push_root(root);
        }
    }

    // 4. Desktop / Start Menu .lnk shortcuts
    for p in discover_shortcut_discord_paths() {
        if let Some(root) = normalize_discord_root(&p) {
            push_root(root);
        }
    }

    roots
}

fn fixed_drive_roots() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        let mask = unsafe { win_reg::GetLogicalDrives() };
        let mut out = Vec::new();
        for i in 2..26u32 {
            // Skip A: and B:
            if (mask & (1 << i)) == 0 {
                continue;
            }
            let letter = (b'A' + i as u8) as char;
            let root_str = format!("{letter}:\\");
            let wroot: Vec<u16> = std::ffi::OsStr::new(&root_str)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            if unsafe { win_reg::GetDriveTypeW(wroot.as_ptr()) } == win_reg::DRIVE_FIXED {
                out.push(PathBuf::from(root_str));
            }
        }
        out
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

fn discover_registry_discord_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    #[cfg(windows)]
    {
        let uninstall_bases = [
            (
                win_reg::HKEY_CURRENT_USER,
                r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
            (
                win_reg::HKEY_LOCAL_MACHINE,
                r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
            (
                win_reg::HKEY_LOCAL_MACHINE,
                r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
        ];
        for (hive, base) in uninstall_bases {
            for key_name in win_reg::enum_subkeys(hive, base) {
                let full = format!("{base}\\{key_name}");
                let is_discord_key = key_name.to_ascii_lowercase().contains("discord");
                let display_name = win_reg::query_string_value(hive, &full, Some("DisplayName"));
                let is_discord_name = display_name
                    .as_deref()
                    .is_some_and(|n| n.to_ascii_lowercase().contains("discord"));
                if !is_discord_key && !is_discord_name {
                    continue;
                }
                for val_name in ["InstallLocation", "DisplayIcon", "UninstallString"] {
                    if let Some(raw) = win_reg::query_string_value(hive, &full, Some(val_name)) {
                        if let Some(p) = parse_registry_path_value(&raw) {
                            out.push(p);
                        }
                    }
                }
            }
        }

        for hive in [win_reg::HKEY_CURRENT_USER, win_reg::HKEY_LOCAL_MACHINE] {
            for exe_name in [
                "Discord.exe",
                "DiscordPTB.exe",
                "DiscordCanary.exe",
                "DiscordDevelopment.exe",
            ] {
                let sub = format!(
                    r"Software\Microsoft\Windows\CurrentVersion\App Paths\{exe_name}"
                );
                for val_name in [None, Some("Path")] {
                    if let Some(raw) = win_reg::query_string_value(hive, &sub, val_name) {
                        if let Some(p) = parse_registry_path_value(&raw) {
                            out.push(p);
                        }
                    }
                }
            }
        }
    }
    out
}

fn discover_shortcut_discord_paths() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = env::var_os("USERPROFILE").map(PathBuf::from) {
        dirs.push(home.join("Desktop"));
        dirs.push(home.join("OneDrive").join("Desktop"));
    }
    if let Some(public) = env::var_os("PUBLIC").map(PathBuf::from) {
        dirs.push(public.join("Desktop"));
    }
    if let Some(appdata) = env::var_os("APPDATA").map(PathBuf::from) {
        let progs = appdata.join("Microsoft").join("Windows").join("Start Menu").join("Programs");
        dirs.push(progs.join("Discord Inc"));
        dirs.push(progs);
    }

    let mut out = Vec::new();
    for dir in dirs {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            let Some(name) = p.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".lnk") && lower.contains("discord") {
                if let Ok(bytes) = fs::read(&p) {
                    if let Some(target) = extract_lnk_target_path(&bytes) {
                        out.push(target);
                    }
                }
            }
        }
    }
    out
}

/// Lightweight parser for Windows `.lnk` (Shell Link Binary File Format)
/// `LinkInfo` / `StringData` to recover local `.exe` or `.cmd` target paths
/// without invoking external PowerShell or COM automation.
pub fn extract_lnk_target_path(bytes: &[u8]) -> Option<PathBuf> {
    // MS-SHLLINK header is 76 bytes, magic 0x0000004C
    if bytes.len() < 76 || u32::from_le_bytes(bytes[0..4].try_into().ok()?) != 0x4C {
        return None;
    }
    let flags = u32::from_le_bytes(bytes[20..24].try_into().ok()?);
    let mut pos = 76usize;

    // HasLinkTargetIDList (0x01)
    if (flags & 0x01) != 0 {
        if pos + 2 > bytes.len() {
            return None;
        }
        let id_list_size = u16::from_le_bytes(bytes[pos..pos + 2].try_into().ok()?) as usize;
        pos = pos.checked_add(2 + id_list_size)?;
    }

    // HasLinkInfo (0x02)
    if (flags & 0x02) != 0 && pos + 28 <= bytes.len() {
        let info_size = u32::from_le_bytes(bytes[pos..pos + 4].try_into().ok()?) as usize;
        let info_flags = u32::from_le_bytes(bytes[pos + 8..pos + 12].try_into().ok()?);
        // VolumeIDAndLocalBasePath (0x01)
        if (info_flags & 0x01) != 0 {
            let local_base_off =
                u32::from_le_bytes(bytes[pos + 16..pos + 20].try_into().ok()?) as usize;
            let suffix_off =
                u32::from_le_bytes(bytes[pos + 24..pos + 28].try_into().ok()?) as usize;
            if let Some(base) = read_cstr(bytes, pos + local_base_off) {
                let suffix = read_cstr(bytes, pos + suffix_off).unwrap_or_default();
                let combined = if suffix.is_empty() {
                    base
                } else {
                    format!("{base}{suffix}")
                };
                if looks_like_windows_path(&combined) {
                    return Some(PathBuf::from(combined));
                }
            }
        }
        if info_size >= 4 && pos + info_size <= bytes.len() {
            let _ = pos + info_size;
        }
    }

    // Fallback: scan UTF-16LE / ASCII strings for a `X:\...` Discord executable path
    scan_bytes_for_windows_exe_path(bytes)
}

fn read_cstr(bytes: &[u8], start: usize) -> Option<String> {
    if start >= bytes.len() {
        return None;
    }
    let slice = &bytes[start..];
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    let s = String::from_utf8_lossy(&slice[..end]).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn looks_like_windows_path(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

fn scan_bytes_for_windows_exe_path(bytes: &[u8]) -> Option<PathBuf> {
    // Check UTF-16LE occurrences of ":\"
    for i in 0..bytes.len().saturating_sub(8) {
        if bytes[i].is_ascii_alphabetic()
            && bytes[i + 1] == 0
            && bytes[i + 2] == b':'
            && bytes[i + 3] == 0
            && bytes[i + 4] == b'\\'
            && bytes[i + 5] == 0
        {
            let mut u16s = Vec::new();
            let mut j = i;
            while j + 1 < bytes.len() {
                let ch = u16::from_le_bytes([bytes[j], bytes[j + 1]]);
                if ch == 0 || ch == b'"' as u16 || ch == b'\r' as u16 || ch == b'\n' as u16 {
                    break;
                }
                u16s.push(ch);
                j += 2;
                if u16s.len() > 260 {
                    break;
                }
            }
            let s = String::from_utf16_lossy(&u16s);
            if s.to_ascii_lowercase().contains("discord") {
                return Some(PathBuf::from(s));
            }
        }
    }
    None
}

/// Scans an isolated/local root up to 2 directory levels deep for Phoenix
/// executables (`phoenix-*` subdirectories or standalone `.pv-isolated` folders).
pub fn discover_isolated_under(root: &Path) -> Vec<PhoenixInstall> {
    let mut found = Vec::new();
    if !root.is_dir() {
        return found;
    }
    discover_isolated_recursive(root, 0, 2, &mut found);
    found.sort_by(|a, b| compare_versions(&a.version, &b.version));
    found
}

fn discover_isolated_recursive(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    out: &mut Vec<PhoenixInstall>,
) {
    let dir_name = dir.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let is_phoenix_dir = dir_name.starts_with("phoenix-");
    let has_marker = dir.join(ISOLATED_MARKER).is_file()
        || dir.parent().is_some_and(|p| p.join(ISOLATED_MARKER).is_file());

    if (is_phoenix_dir || has_marker) && dir.is_dir() {
        if let Some(exe) = pv_shim::phoenix_runtime_exe(dir) {
            if is_isolated_local_exe(&exe) && !out.iter().any(|x| x.exe == exe) {
                let version = if is_phoenix_dir {
                    dir_name.strip_prefix("phoenix-").unwrap_or(dir_name).to_string()
                } else {
                    dir_name.to_string()
                };
                out.push(PhoenixInstall {
                    channel: "phoenix".to_string(),
                    version,
                    root: dir.to_path_buf(),
                    exe,
                });
            }
        }
    }

    if depth >= max_depth {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            discover_isolated_recursive(&path, depth + 1, max_depth, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_registry_path_variants() {
        assert_eq!(
            parse_registry_path_value(r#""C:\Program Files\Discord\Update.exe" --processStart Discord.exe"#),
            Some(PathBuf::from(r"C:\Program Files\Discord\Update.exe"))
        );
        assert_eq!(
            parse_registry_path_value(r"D:\Apps\DiscordPTB\app-1.0.9\DiscordPTB.exe,0"),
            Some(PathBuf::from(r"D:\Apps\DiscordPTB\app-1.0.9\DiscordPTB.exe"))
        );
        assert_eq!(
            parse_registry_path_value(r"D:\Games\Discord"),
            Some(PathBuf::from(r"D:\Games\Discord"))
        );
    }

    #[test]
    fn normalizes_discord_root_from_exe_or_version_dir() {
        assert_eq!(
            normalize_discord_root(Path::new(r"D:\Discord\phoenix-2.0.102170\Discord.exe")),
            Some(PathBuf::from(r"D:\Discord"))
        );
        assert_eq!(
            normalize_discord_root(Path::new(r"D:\Discord\Update.exe")),
            Some(PathBuf::from(r"D:\Discord"))
        );
        assert_eq!(
            normalize_discord_root(Path::new(r"D:\Discord\phoenix-2.0.102170")),
            Some(PathBuf::from(r"D:\Discord"))
        );
    }

    #[test]
    fn extracts_lnk_target_from_linkinfo() {
        // Minimal MS-SHLLINK header (76 bytes) + LinkInfo with LocalBasePath
        let mut buf = vec![0u8; 76];
        buf[0..4].copy_from_slice(&0x4Cu32.to_le_bytes());
        buf[20..24].copy_from_slice(&0x02u32.to_le_bytes()); // HasLinkInfo
        let target = b"D:\\Custom\\Discord\\Update.exe\0";
        let info_hdr_size = 28u32;
        let info_size = info_hdr_size + target.len() as u32;
        let mut info = vec![0u8; info_size as usize];
        info[0..4].copy_from_slice(&info_size.to_le_bytes());
        info[4..8].copy_from_slice(&info_hdr_size.to_le_bytes());
        info[8..12].copy_from_slice(&0x01u32.to_le_bytes()); // VolumeIDAndLocalBasePath
        info[16..20].copy_from_slice(&info_hdr_size.to_le_bytes()); // LocalBasePathOffset
        info[24..28].copy_from_slice(&(info_size - 1).to_le_bytes()); // CommonPathSuffixOffset -> '\0'
        info[info_hdr_size as usize..].copy_from_slice(target);
        buf.extend_from_slice(&info);

        assert_eq!(
            extract_lnk_target_path(&buf),
            Some(PathBuf::from(r"D:\Custom\Discord\Update.exe"))
        );
    }

    #[test]
    fn discovers_isolated_nested_and_marked_folders() {
        let tmp = std::env::temp_dir().join("pv_launcher_test_iso_discovery");
        let _ = fs::remove_dir_all(&tmp);
        let iso_a = tmp.join("iso_a").join("phoenix-2.0.102170");
        fs::create_dir_all(&iso_a).unwrap();
        fs::write(tmp.join("iso_a").join(ISOLATED_MARKER), b"1\n").unwrap();
        fs::write(iso_a.join("Discord.exe"), b"MZ").unwrap();

        let iso_b = tmp.join("iso_b");
        fs::create_dir_all(&iso_b).unwrap();
        fs::write(iso_b.join(ISOLATED_MARKER), b"1\n").unwrap();
        fs::write(iso_b.join("Discord.exe"), b"MZ").unwrap();

        let found = discover_isolated_under(&tmp);
        assert_eq!(found.len(), 2);
        let _ = fs::remove_dir_all(&tmp);
    }
}
