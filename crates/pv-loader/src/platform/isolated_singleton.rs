//! Isolated-copy single-instance namespace separation.
//!
//! When Discord Phoenix is launched from a `.pv-isolated` copy, official
//! Discord and the isolated copy would otherwise share the same Windows
//! singleton mutexes, `Chrome_MessageWindow` (`HWND_MESSAGE`), and IPC named
//! pipes — causing whichever client opens second to hand off and exit.
//!
//! This module hooks the main module's IAT in `early_install` (only when
//! `.pv-isolated` is present and never for `%LOCALAPPDATA%\Discord\`) to
//! suffix those singleton object names with a deterministic hash of the
//! isolated directory. Official Discord and `.pv-isolated` copies run side by
//! side without interfering, while each copy still enforces single-instance
//! internally.

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::OnceLock;

const PAGE_READWRITE: u32 = 0x04;

type Handle = *mut c_void;
type Hwnd = *mut c_void;
type Bool = i32;

static ENABLED: AtomicBool = AtomicBool::new(false);
static ISO_TAG: OnceLock<String> = OnceLock::new();

static ORIG_CREATE_MUTEX_W: AtomicUsize = AtomicUsize::new(0);
static ORIG_OPEN_MUTEX_W: AtomicUsize = AtomicUsize::new(0);
static ORIG_CREATE_MUTEX_EX_W: AtomicUsize = AtomicUsize::new(0);
static ORIG_CREATE_EVENT_W: AtomicUsize = AtomicUsize::new(0);
static ORIG_OPEN_EVENT_W: AtomicUsize = AtomicUsize::new(0);
static ORIG_CREATE_NAMED_PIPE_W: AtomicUsize = AtomicUsize::new(0);
static ORIG_CREATE_FILE_W: AtomicUsize = AtomicUsize::new(0);
static ORIG_WAIT_NAMED_PIPE_W: AtomicUsize = AtomicUsize::new(0);
static ORIG_FIND_WINDOW_EX_W: AtomicUsize = AtomicUsize::new(0);
static ORIG_FIND_WINDOW_W: AtomicUsize = AtomicUsize::new(0);
static ORIG_CREATE_WINDOW_EX_W: AtomicUsize = AtomicUsize::new(0);

#[link(name = "kernel32")]
extern "system" {
    fn VirtualProtect(
        address: *mut c_void,
        size: usize,
        new_protect: u32,
        old_protect: *mut u32,
    ) -> Bool;
    fn CreateMutexW(attrs: *mut c_void, initial_owner: Bool, name: *const u16) -> Handle;
    fn OpenMutexW(access: u32, inherit: Bool, name: *const u16) -> Handle;
    fn CreateMutexExW(
        attrs: *mut c_void,
        name: *const u16,
        flags: u32,
        access: u32,
    ) -> Handle;
    fn CreateEventW(
        attrs: *mut c_void,
        manual_reset: Bool,
        initial_state: Bool,
        name: *const u16,
    ) -> Handle;
    fn OpenEventW(access: u32, inherit: Bool, name: *const u16) -> Handle;
    fn CreateNamedPipeW(
        name: *const u16,
        open_mode: u32,
        pipe_mode: u32,
        max_instances: u32,
        out_buf_size: u32,
        in_buf_size: u32,
        default_timeout: u32,
        attrs: *mut c_void,
    ) -> Handle;
    fn CreateFileW(
        file_name: *const u16,
        desired_access: u32,
        share_mode: u32,
        security_attributes: *mut c_void,
        creation_disposition: u32,
        flags_and_attributes: u32,
        template_file: Handle,
    ) -> Handle;
    fn WaitNamedPipeW(pipe_name: *const u16, timeout: u32) -> Bool;
}

#[link(name = "user32")]
extern "system" {
    fn FindWindowExW(
        parent: Hwnd,
        child_after: Hwnd,
        class_name: *const u16,
        window_name: *const u16,
    ) -> Hwnd;
    fn FindWindowW(class_name: *const u16, window_name: *const u16) -> Hwnd;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: *mut c_void,
        instance: *mut c_void,
        param: *mut c_void,
    ) -> Hwnd;
}

fn fnv1a_32(bytes: &[u8]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &b in bytes {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

pub(crate) fn iso_tag_for_dir(dir: &Path) -> String {
    let norm = dir
        .to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase();
    format!("pv_iso_{:08x}", fnv1a_32(norm.as_bytes()))
}

fn detect_isolated_dir(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let official_root = PathBuf::from(local).join("Discord");
        let dir_low = dir.to_string_lossy().to_ascii_lowercase();
        let off_low = official_root.to_string_lossy().to_ascii_lowercase();
        if dir_low == off_low || dir_low.starts_with(&format!("{off_low}\\")) {
            return None;
        }
    }
    if dir.join(".pv-isolated").is_file() {
        return Some(dir.to_path_buf());
    }
    if let Some(parent) = dir.parent() {
        if parent.join(".pv-isolated").is_file() {
            return Some(parent.to_path_buf());
        }
    }
    None
}

unsafe fn wide_ptr_to_string(ptr: *const u16) -> Option<String> {
    if (ptr as usize) <= 0xFFFF {
        return None;
    }
    let mut len = 0usize;
    while *ptr.add(len) != 0 && len < 1024 {
        len += 1;
    }
    Some(String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len)))
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub(crate) fn rewrite_sync_name(name: &str, tag: &str) -> Option<String> {
    let low = name.to_ascii_lowercase();
    if low.contains("discord") && !low.contains(tag) {
        Some(format!("{name}.{tag}"))
    } else {
        None
    }
}

pub(crate) fn rewrite_pipe_name(name: &str, tag: &str) -> Option<String> {
    let low = name.to_ascii_lowercase();
    if (low.starts_with("\\\\.\\pipe\\") || low.starts_with("\\\\?\\pipe\\"))
        && low.contains("discord")
        && !low.contains(tag)
    {
        Some(format!("{name}.{tag}"))
    } else {
        None
    }
}

pub(crate) fn rewrite_window_name(class_name: &str, window_name: &str, tag: &str) -> Option<String> {
    if class_name == "Chrome_MessageWindow" && !window_name.is_empty() && !window_name.contains(tag) {
        Some(format!("{window_name}.{tag}"))
    } else {
        None
    }
}

fn current_tag() -> Option<&'static str> {
    if !ENABLED.load(Ordering::Relaxed) {
        return None;
    }
    ISO_TAG.get().map(String::as_str)
}

unsafe fn maybe_rewrite_sync(ptr: *const u16) -> Option<Vec<u16>> {
    let tag = current_tag()?;
    let name = wide_ptr_to_string(ptr)?;
    rewrite_sync_name(&name, tag).map(|s| to_wide_null(&s))
}

unsafe fn maybe_rewrite_pipe(ptr: *const u16) -> Option<Vec<u16>> {
    let tag = current_tag()?;
    let name = wide_ptr_to_string(ptr)?;
    rewrite_pipe_name(&name, tag).map(|s| to_wide_null(&s))
}

unsafe fn maybe_rewrite_window(class_ptr: *const u16, win_ptr: *const u16) -> Option<Vec<u16>> {
    let tag = current_tag()?;
    let cls = wide_ptr_to_string(class_ptr)?;
    let win = wide_ptr_to_string(win_ptr)?;
    rewrite_window_name(&cls, &win, tag).map(|s| to_wide_null(&s))
}

unsafe extern "system" fn hook_create_mutex_w(
    attrs: *mut c_void,
    initial_owner: Bool,
    name: *const u16,
) -> Handle {
    let rewritten = maybe_rewrite_sync(name);
    let effective = rewritten.as_ref().map_or(name, |v| v.as_ptr());
    let orig = ORIG_CREATE_MUTEX_W.load(Ordering::Relaxed);
    if orig != 0 {
        let f: unsafe extern "system" fn(*mut c_void, Bool, *const u16) -> Handle =
            std::mem::transmute(orig);
        f(attrs, initial_owner, effective)
    } else {
        CreateMutexW(attrs, initial_owner, effective)
    }
}

unsafe extern "system" fn hook_open_mutex_w(
    access: u32,
    inherit: Bool,
    name: *const u16,
) -> Handle {
    let rewritten = maybe_rewrite_sync(name);
    let effective = rewritten.as_ref().map_or(name, |v| v.as_ptr());
    let orig = ORIG_OPEN_MUTEX_W.load(Ordering::Relaxed);
    if orig != 0 {
        let f: unsafe extern "system" fn(u32, Bool, *const u16) -> Handle =
            std::mem::transmute(orig);
        f(access, inherit, effective)
    } else {
        OpenMutexW(access, inherit, effective)
    }
}

unsafe extern "system" fn hook_create_mutex_ex_w(
    attrs: *mut c_void,
    name: *const u16,
    flags: u32,
    access: u32,
) -> Handle {
    let rewritten = maybe_rewrite_sync(name);
    let effective = rewritten.as_ref().map_or(name, |v| v.as_ptr());
    let orig = ORIG_CREATE_MUTEX_EX_W.load(Ordering::Relaxed);
    if orig != 0 {
        let f: unsafe extern "system" fn(*mut c_void, *const u16, u32, u32) -> Handle =
            std::mem::transmute(orig);
        f(attrs, effective, flags, access)
    } else {
        CreateMutexExW(attrs, effective, flags, access)
    }
}

unsafe extern "system" fn hook_create_event_w(
    attrs: *mut c_void,
    manual_reset: Bool,
    initial_state: Bool,
    name: *const u16,
) -> Handle {
    let rewritten = maybe_rewrite_sync(name);
    let effective = rewritten.as_ref().map_or(name, |v| v.as_ptr());
    let orig = ORIG_CREATE_EVENT_W.load(Ordering::Relaxed);
    if orig != 0 {
        let f: unsafe extern "system" fn(*mut c_void, Bool, Bool, *const u16) -> Handle =
            std::mem::transmute(orig);
        f(attrs, manual_reset, initial_state, effective)
    } else {
        CreateEventW(attrs, manual_reset, initial_state, effective)
    }
}

unsafe extern "system" fn hook_open_event_w(
    access: u32,
    inherit: Bool,
    name: *const u16,
) -> Handle {
    let rewritten = maybe_rewrite_sync(name);
    let effective = rewritten.as_ref().map_or(name, |v| v.as_ptr());
    let orig = ORIG_OPEN_EVENT_W.load(Ordering::Relaxed);
    if orig != 0 {
        let f: unsafe extern "system" fn(u32, Bool, *const u16) -> Handle =
            std::mem::transmute(orig);
        f(access, inherit, effective)
    } else {
        OpenEventW(access, inherit, effective)
    }
}

unsafe extern "system" fn hook_create_named_pipe_w(
    name: *const u16,
    open_mode: u32,
    pipe_mode: u32,
    max_instances: u32,
    out_buf_size: u32,
    in_buf_size: u32,
    default_timeout: u32,
    attrs: *mut c_void,
) -> Handle {
    let rewritten = maybe_rewrite_pipe(name);
    let effective = rewritten.as_ref().map_or(name, |v| v.as_ptr());
    let orig = ORIG_CREATE_NAMED_PIPE_W.load(Ordering::Relaxed);
    if orig != 0 {
        let f: unsafe extern "system" fn(
            *const u16,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            *mut c_void,
        ) -> Handle = std::mem::transmute(orig);
        f(
            effective,
            open_mode,
            pipe_mode,
            max_instances,
            out_buf_size,
            in_buf_size,
            default_timeout,
            attrs,
        )
    } else {
        CreateNamedPipeW(
            effective,
            open_mode,
            pipe_mode,
            max_instances,
            out_buf_size,
            in_buf_size,
            default_timeout,
            attrs,
        )
    }
}

unsafe extern "system" fn hook_create_file_w(
    file_name: *const u16,
    desired_access: u32,
    share_mode: u32,
    security_attributes: *mut c_void,
    creation_disposition: u32,
    flags_and_attributes: u32,
    template_file: Handle,
) -> Handle {
    let rewritten = maybe_rewrite_pipe(file_name);
    let effective = rewritten.as_ref().map_or(file_name, |v| v.as_ptr());
    let orig = ORIG_CREATE_FILE_W.load(Ordering::Relaxed);
    if orig != 0 {
        let f: unsafe extern "system" fn(
            *const u16,
            u32,
            u32,
            *mut c_void,
            u32,
            u32,
            Handle,
        ) -> Handle = std::mem::transmute(orig);
        f(
            effective,
            desired_access,
            share_mode,
            security_attributes,
            creation_disposition,
            flags_and_attributes,
            template_file,
        )
    } else {
        CreateFileW(
            effective,
            desired_access,
            share_mode,
            security_attributes,
            creation_disposition,
            flags_and_attributes,
            template_file,
        )
    }
}

unsafe extern "system" fn hook_wait_named_pipe_w(pipe_name: *const u16, timeout: u32) -> Bool {
    let rewritten = maybe_rewrite_pipe(pipe_name);
    let effective = rewritten.as_ref().map_or(pipe_name, |v| v.as_ptr());
    let orig = ORIG_WAIT_NAMED_PIPE_W.load(Ordering::Relaxed);
    if orig != 0 {
        let f: unsafe extern "system" fn(*const u16, u32) -> Bool = std::mem::transmute(orig);
        f(effective, timeout)
    } else {
        WaitNamedPipeW(effective, timeout)
    }
}

unsafe extern "system" fn hook_find_window_ex_w(
    parent: Hwnd,
    child_after: Hwnd,
    class_name: *const u16,
    window_name: *const u16,
) -> Hwnd {
    let rewritten = maybe_rewrite_window(class_name, window_name);
    let effective = rewritten.as_ref().map_or(window_name, |v| v.as_ptr());
    let orig = ORIG_FIND_WINDOW_EX_W.load(Ordering::Relaxed);
    if orig != 0 {
        let f: unsafe extern "system" fn(Hwnd, Hwnd, *const u16, *const u16) -> Hwnd =
            std::mem::transmute(orig);
        f(parent, child_after, class_name, effective)
    } else {
        FindWindowExW(parent, child_after, class_name, effective)
    }
}

unsafe extern "system" fn hook_find_window_w(
    class_name: *const u16,
    window_name: *const u16,
) -> Hwnd {
    let rewritten = maybe_rewrite_window(class_name, window_name);
    let effective = rewritten.as_ref().map_or(window_name, |v| v.as_ptr());
    let orig = ORIG_FIND_WINDOW_W.load(Ordering::Relaxed);
    if orig != 0 {
        let f: unsafe extern "system" fn(*const u16, *const u16) -> Hwnd = std::mem::transmute(orig);
        f(class_name, effective)
    } else {
        FindWindowW(class_name, effective)
    }
}

unsafe extern "system" fn hook_create_window_ex_w(
    ex_style: u32,
    class_name: *const u16,
    window_name: *const u16,
    style: u32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    parent: Hwnd,
    menu: *mut c_void,
    instance: *mut c_void,
    param: *mut c_void,
) -> Hwnd {
    let rewritten = maybe_rewrite_window(class_name, window_name);
    let effective = rewritten.as_ref().map_or(window_name, |v| v.as_ptr());
    let orig = ORIG_CREATE_WINDOW_EX_W.load(Ordering::Relaxed);
    if orig != 0 {
        let f: unsafe extern "system" fn(
            u32,
            *const u16,
            *const u16,
            u32,
            i32,
            i32,
            i32,
            i32,
            Hwnd,
            *mut c_void,
            *mut c_void,
            *mut c_void,
        ) -> Hwnd = std::mem::transmute(orig);
        f(
            ex_style,
            class_name,
            effective,
            style,
            x,
            y,
            width,
            height,
            parent,
            menu,
            instance,
            param,
        )
    } else {
        CreateWindowExW(
            ex_style,
            class_name,
            effective,
            style,
            x,
            y,
            width,
            height,
            parent,
            menu,
            instance,
            param,
        )
    }
}

fn hook_spec_for_import(name: &str) -> Option<(usize, &'static AtomicUsize)> {
    let (hook, orig): (*const (), &'static AtomicUsize) = match name {
        "CreateMutexW" => (hook_create_mutex_w as *const (), &ORIG_CREATE_MUTEX_W),
        "OpenMutexW" => (hook_open_mutex_w as *const (), &ORIG_OPEN_MUTEX_W),
        "CreateMutexExW" => (hook_create_mutex_ex_w as *const (), &ORIG_CREATE_MUTEX_EX_W),
        "CreateEventW" => (hook_create_event_w as *const (), &ORIG_CREATE_EVENT_W),
        "OpenEventW" => (hook_open_event_w as *const (), &ORIG_OPEN_EVENT_W),
        "CreateNamedPipeW" => (
            hook_create_named_pipe_w as *const (),
            &ORIG_CREATE_NAMED_PIPE_W,
        ),
        "CreateFileW" => (hook_create_file_w as *const (), &ORIG_CREATE_FILE_W),
        "WaitNamedPipeW" => (hook_wait_named_pipe_w as *const (), &ORIG_WAIT_NAMED_PIPE_W),
        "FindWindowExW" => (hook_find_window_ex_w as *const (), &ORIG_FIND_WINDOW_EX_W),
        "FindWindowW" => (hook_find_window_w as *const (), &ORIG_FIND_WINDOW_W),
        "CreateWindowExW" => (hook_create_window_ex_w as *const (), &ORIG_CREATE_WINDOW_EX_W),
        _ => return None,
    };
    Some((hook as usize, orig))
}

unsafe fn read_u16(ptr: *const u8) -> u16 {
    (ptr as *const u16).read_unaligned()
}

unsafe fn read_u32(ptr: *const u8) -> u32 {
    (ptr as *const u32).read_unaligned()
}

unsafe fn read_u64(ptr: *const u8) -> u64 {
    (ptr as *const u64).read_unaligned()
}

unsafe fn read_cstr<'a>(ptr: *const u8, buf: &'a mut [u8; 64]) -> Option<&'a str> {
    for i in 0..buf.len() {
        let b = *ptr.add(i);
        if b == 0 {
            return std::str::from_utf8(&buf[..i]).ok();
        }
        buf[i] = b;
    }
    None
}

fn is_target_dll(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low == "user32.dll"
        || low == "kernel32.dll"
        || low.starts_with("api-ms-win-core-synch-")
        || low.starts_with("api-ms-win-core-namedpipe-")
        || low.starts_with("api-ms-win-core-file-")
}

unsafe fn patch_iat_slot(
    slot: *mut *const c_void,
    value: *const c_void,
    orig_out: &AtomicUsize,
) -> bool {
    let mut old_protect = 0u32;
    if VirtualProtect(
        slot as *mut c_void,
        std::mem::size_of::<usize>(),
        PAGE_READWRITE,
        &mut old_protect,
    ) == 0
    {
        return false;
    }
    let prev = slot.read() as usize;
    let _ = orig_out.compare_exchange(0, prev, Ordering::AcqRel, Ordering::Acquire);
    slot.write(value);
    let mut ignored = 0u32;
    VirtualProtect(
        slot as *mut c_void,
        std::mem::size_of::<usize>(),
        old_protect,
        &mut ignored,
    );
    true
}

/// Install isolated single-instance IAT hooks when running from a `.pv-isolated`
/// folder (never touches official `%LOCALAPPDATA%\Discord\`).
pub(crate) fn install_if_isolated(base: usize) {
    if base == 0 {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Some(iso_dir) = detect_isolated_dir(&exe) else {
        return;
    };
    let tag = iso_tag_for_dir(&iso_dir);
    let _ = ISO_TAG.set(tag.clone());
    ENABLED.store(true, Ordering::SeqCst);

    let mut patched = 0usize;
    unsafe {
        let dos = base as *const u8;
        if read_u16(dos) != 0x5A4D {
            ENABLED.store(false, Ordering::SeqCst);
            return;
        }
        let nt_off = read_u32(dos.add(0x3c)) as usize;
        let nt = dos.add(nt_off);
        if read_u32(nt) != 0x0000_4550 {
            ENABLED.store(false, Ordering::SeqCst);
            return;
        }
        let optional = nt.add(24);
        if read_u16(optional) != 0x020b {
            ENABLED.store(false, Ordering::SeqCst);
            return;
        }
        let import_rva = read_u32(optional.add(120)) as usize;
        if import_rva == 0 {
            ENABLED.store(false, Ordering::SeqCst);
            return;
        }
        let mut desc = dos.add(import_rva);
        loop {
            let original_first_thunk = read_u32(desc) as usize;
            let name_rva = read_u32(desc.add(12)) as usize;
            let first_thunk = read_u32(desc.add(16)) as usize;
            if original_first_thunk == 0 && name_rva == 0 && first_thunk == 0 {
                break;
            }
            let mut dll_buf = [0u8; 64];
            let dll_ok = name_rva != 0
                && read_cstr(dos.add(name_rva), &mut dll_buf)
                    .is_some_and(is_target_dll)
                && first_thunk != 0;
            if dll_ok {
                let lookup_base = if original_first_thunk != 0 {
                    original_first_thunk
                } else {
                    first_thunk
                };
                let mut index = 0usize;
                loop {
                    let lookup = read_u64(dos.add(lookup_base + index * 8));
                    if lookup == 0 {
                        break;
                    }
                    let slot = dos.add(first_thunk + index * 8) as *mut *const c_void;
                    if (lookup & 0x8000_0000_0000_0000) == 0 {
                        let name_ptr = dos.add(lookup as usize + 2);
                        let mut buf = [0u8; 64];
                        if let Some(name) = read_cstr(name_ptr, &mut buf) {
                            if let Some((hook, orig_cell)) = hook_spec_for_import(name) {
                                if patch_iat_slot(slot, hook as *const c_void, orig_cell) {
                                    patched += 1;
                                }
                            }
                        }
                    }
                    index += 1;
                }
            }
            desc = desc.add(20);
        }
    }
    if patched == 0 {
        ENABLED.store(false, Ordering::SeqCst);
    }
    crate::early_log(format!(
        "isolated-singleton: dir={} tag={tag} patched={patched}",
        iso_dir.display()
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_tag_is_deterministic_per_dir() {
        let a1 = iso_tag_for_dir(Path::new("C:\\Users\\Test\\iso-a"));
        let a2 = iso_tag_for_dir(Path::new("c:/users/test/iso-a/"));
        let b = iso_tag_for_dir(Path::new("C:\\Users\\Test\\iso-b"));
        assert_eq!(a1, a2);
        assert_ne!(a1, b);
        assert!(a1.starts_with("pv_iso_"));
    }

    #[test]
    fn rewrites_only_discord_singleton_objects() {
        let tag = "pv_iso_12345678";
        assert_eq!(
            rewrite_sync_name("Local\\discordProcessSingletonStartup", tag).as_deref(),
            Some("Local\\discordProcessSingletonStartup.pv_iso_12345678")
        );
        assert_eq!(
            rewrite_sync_name("Local\\DiscordPhoenix.app.123", tag).as_deref(),
            Some("Local\\DiscordPhoenix.app.123.pv_iso_12345678")
        );
        assert_eq!(rewrite_sync_name("Local\\OtherMutex", tag), None);

        assert_eq!(
            rewrite_pipe_name("\\\\.\\pipe\\DiscordPhoenix-cmd", tag).as_deref(),
            Some("\\\\.\\pipe\\DiscordPhoenix-cmd.pv_iso_12345678")
        );
        assert_eq!(rewrite_pipe_name("C:\\discord\\app.log", tag), None);

        assert_eq!(
            rewrite_window_name("Chrome_MessageWindow", "C:\\AppData\\discord", tag).as_deref(),
            Some("C:\\AppData\\discord.pv_iso_12345678")
        );
        assert_eq!(rewrite_window_name("OtherClass", "C:\\AppData\\discord", tag), None);
    }
}
