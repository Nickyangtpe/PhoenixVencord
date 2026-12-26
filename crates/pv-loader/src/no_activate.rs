//! Env-gated (`PV_NO_ACTIVATE=1`) protection against the isolated Discord
//! window stealing foreground focus during automated tests (AGENTS.md rule 7).
//!
//! `pv-inject` starts the process with `SW_SHOWNOACTIVATE`, but Phoenix/GPUI
//! still calls `SetForegroundWindow` / `ShowWindow(SW_SHOW*)` while creating or
//! first showing its main window. Patch the main module's `user32.dll` IAT
//! slots before the process entry point runs so those calls become
//! non-activating, and keep a tiny watchdog thread as a safety net.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use pv_core::{pv_log, LogCategory, LogLevel};

type Hwnd = *mut c_void;
type Bool = i32;

const PAGE_READWRITE: u32 = 0x04;
const SW_SHOWNOACTIVATE: i32 = 4;
const SW_SHOWMINNOACTIVE: i32 = 7;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_SHOWWINDOW: u32 = 0x0040;
const HWND_TOPMOST: isize = -1;
const HWND_NOTOPMOST: isize = -2;
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const GWL_EXSTYLE: i32 = -20;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_CHILD: u32 = 0x4000_0000;

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcessId() -> u32;
    fn VirtualProtect(
        lp_address: *mut c_void,
        dw_size: usize,
        fl_new_protect: u32,
        lpfl_old_protect: *mut u32,
    ) -> Bool;
}

#[link(name = "user32")]
extern "system" {
    fn SetForegroundWindow(h_wnd: Hwnd) -> Bool;
    fn ShowWindow(h_wnd: Hwnd, n_cmd_show: i32) -> Bool;
    fn ShowWindowAsync(h_wnd: Hwnd, n_cmd_show: i32) -> Bool;
    fn SetActiveWindow(h_wnd: Hwnd) -> Hwnd;
    fn SetFocus(h_wnd: Hwnd) -> Hwnd;
    fn SetWindowPos(
        h_wnd: Hwnd,
        h_wnd_insert_after: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        u_flags: u32,
    ) -> Bool;
    fn BringWindowToTop(h_wnd: Hwnd) -> Bool;
    fn AllowSetForegroundWindow(dw_process_id: u32) -> Bool;
    fn CreateWindowExW(
        dw_ex_style: u32,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: u32,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: Hwnd,
        h_menu: *mut c_void,
        h_instance: *mut c_void,
        lp_param: *mut c_void,
    ) -> Hwnd;
    fn SetWindowPlacement(h_wnd: Hwnd, lpwndpl: *const WindowPlacement) -> Bool;
    fn GetWindowLongW(h_wnd: Hwnd, n_index: i32) -> i32;
    fn GetForegroundWindow() -> Hwnd;
    fn GetWindowThreadProcessId(h_wnd: Hwnd, lpdw_process_id: *mut u32) -> u32;
    fn IsWindow(h_wnd: Hwnd) -> Bool;
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct WindowPlacement {
    length: u32,
    flags: u32,
    show_cmd: u32,
    pt_min_position: Point,
    pt_max_position: Point,
    rc_normal_position: Rect,
}

static ENABLED: AtomicBool = AtomicBool::new(false);
static BLOCKED: AtomicU64 = AtomicU64::new(0);
static GUARD_STARTED: AtomicBool = AtomicBool::new(false);

fn own_process_is_foreground() -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() {
            return false;
        }
        let own = GetCurrentProcessId();
        let mut pid = 0u32;
        GetWindowThreadProcessId(fg, &mut pid);
        pid == own
    }
}

/// True when `hwnd` belongs to this process and our process is not already
/// foreground (i.e. activating/showing it would steal focus from the user).
fn should_block(hwnd: Hwnd) -> bool {
    if !ENABLED.load(Ordering::Relaxed) || hwnd.is_null() {
        return false;
    }
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid != GetCurrentProcessId() {
            return false;
        }
    }
    !own_process_is_foreground()
}

fn log_blocked(what: &str) {
    let n = BLOCKED.fetch_add(1, Ordering::Relaxed) + 1;
    if n <= 8 || n % 500 == 0 {
        pv_log!(
            LogCategory::Core,
            LogLevel::Info,
            "pv-loader/no_activate",
            "blocked {what} #{n}"
        );
    }
}

fn non_activating_show_cmd(cmd: i32) -> i32 {
    match cmd {
        // SW_SHOWNORMAL, SW_SHOWMAXIMIZED, SW_SHOW, SW_RESTORE, SW_SHOWDEFAULT
        1 | 3 | 5 | 9 | 10 => SW_SHOWNOACTIVATE,
        // SW_SHOWMINIMIZED
        2 => SW_SHOWMINNOACTIVE,
        other => other,
    }
}

fn show_cmd_affects_zorder(cmd: i32) -> bool {
    // SW_HIDE and the minimize variants do not leave a normal visible window.
    matches!(cmd, 1 | 3 | 4 | 5 | 8 | 9 | 10)
}

/// Showing a window with `SW_SHOWNOACTIVATE`/`SW_SHOWNA` still inserts it at
/// the top of the Z-order, covering the user's foreground window even though
/// the foreground window keeps keyboard focus. Keep our test window directly
/// below the user's foreground window instead so it never appears "always on
/// top" until the user clicks away.
unsafe fn place_below_foreground(hwnd: Hwnd) {
    if !ENABLED.load(Ordering::Relaxed) || hwnd.is_null() {
        return;
    }
    let fg = GetForegroundWindow();
    if fg.is_null() || fg == hwnd {
        return;
    }
    let own = GetCurrentProcessId();
    let mut fg_pid = 0u32;
    GetWindowThreadProcessId(fg, &mut fg_pid);
    if fg_pid == 0 || fg_pid == own {
        return;
    }
    if ((GetWindowLongW(hwnd, GWL_EXSTYLE) as u32) & WS_EX_TOPMOST) != 0 {
        SetWindowPos(
            hwnd,
            HWND_NOTOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
    SetWindowPos(
        hwnd,
        fg as isize,
        0,
        0,
        0,
        0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
    );
}

unsafe extern "system" fn hook_set_foreground_window(hwnd: Hwnd) -> Bool {
    if should_block(hwnd) {
        log_blocked("SetForegroundWindow");
        return 0;
    }
    SetForegroundWindow(hwnd)
}

unsafe extern "system" fn hook_show_window(hwnd: Hwnd, cmd: i32) -> Bool {
    let blocked = should_block(hwnd);
    let mapped = if blocked {
        non_activating_show_cmd(cmd)
    } else {
        cmd
    };
    if blocked && mapped != cmd {
        log_blocked("ShowWindow");
    }
    let result = ShowWindow(hwnd, mapped);
    if blocked && show_cmd_affects_zorder(mapped) {
        if mapped == cmd && mapped != SW_SHOWNOACTIVATE {
            log_blocked("ShowWindow(noactivate)");
        }
        place_below_foreground(hwnd);
    }
    result
}

unsafe extern "system" fn hook_show_window_async(hwnd: Hwnd, cmd: i32) -> Bool {
    if should_block(hwnd) {
        let mapped = non_activating_show_cmd(cmd);
        if mapped != cmd {
            log_blocked("ShowWindowAsync");
            return ShowWindowAsync(hwnd, mapped);
        }
    }
    ShowWindowAsync(hwnd, cmd)
}

unsafe extern "system" fn hook_set_active_window(hwnd: Hwnd) -> Hwnd {
    if should_block(hwnd) {
        log_blocked("SetActiveWindow");
        return std::ptr::null_mut();
    }
    SetActiveWindow(hwnd)
}

unsafe extern "system" fn hook_set_focus(hwnd: Hwnd) -> Hwnd {
    if should_block(hwnd) {
        log_blocked("SetFocus");
        return std::ptr::null_mut();
    }
    SetFocus(hwnd)
}

unsafe extern "system" fn hook_set_window_pos(
    hwnd: Hwnd,
    mut after: isize,
    x: i32,
    y: i32,
    cx: i32,
    cy: i32,
    mut flags: u32,
) -> Bool {
    let blocked = should_block(hwnd);
    if blocked {
        if (flags & SWP_NOACTIVATE) == 0 {
            log_blocked("SetWindowPos");
            flags |= SWP_NOACTIVATE;
        }
        if after == HWND_TOPMOST {
            after = HWND_NOTOPMOST;
        }
    }
    let result = SetWindowPos(hwnd, after, x, y, cx, cy, flags);
    if blocked && ((flags & SWP_NOZORDER) == 0 || (flags & SWP_SHOWWINDOW) != 0) {
        place_below_foreground(hwnd);
    }
    result
}

unsafe extern "system" fn hook_bring_window_to_top(hwnd: Hwnd) -> Bool {
    if should_block(hwnd) {
        log_blocked("BringWindowToTop");
        return 0;
    }
    BringWindowToTop(hwnd)
}

unsafe extern "system" fn hook_allow_set_foreground_window(pid: u32) -> Bool {
    if ENABLED.load(Ordering::Relaxed) && !own_process_is_foreground() {
        log_blocked("AllowSetForegroundWindow");
        return 0;
    }
    AllowSetForegroundWindow(pid)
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
    let visible_stripped = ENABLED.load(Ordering::Relaxed)
        && (style & WS_VISIBLE) != 0
        && (style & WS_CHILD) == 0
        && !own_process_is_foreground();
    let effective_style = if visible_stripped {
        style & !WS_VISIBLE
    } else {
        style
    };
    let hwnd = CreateWindowExW(
        ex_style,
        class_name,
        window_name,
        effective_style,
        x,
        y,
        width,
        height,
        parent,
        menu,
        instance,
        param,
    );
    if visible_stripped && !hwnd.is_null() {
        log_blocked("CreateWindowExW(WS_VISIBLE)");
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        place_below_foreground(hwnd);
    }
    hwnd
}

unsafe extern "system" fn hook_set_window_placement(
    hwnd: Hwnd,
    placement: *const WindowPlacement,
) -> Bool {
    let blocked = should_block(hwnd);
    if !placement.is_null() && blocked {
        let p = &*placement;
        let mapped = non_activating_show_cmd(p.show_cmd as i32);
        if mapped != p.show_cmd as i32 {
            let mut copy = *placement;
            copy.show_cmd = mapped as u32;
            log_blocked("SetWindowPlacement");
            let result = SetWindowPlacement(hwnd, &copy);
            if show_cmd_affects_zorder(mapped) {
                place_below_foreground(hwnd);
            }
            return result;
        }
    }
    let result = SetWindowPlacement(hwnd, placement);
    if blocked {
        place_below_foreground(hwnd);
    }
    result
}

fn hook_for_import(name: &str) -> Option<usize> {
    let hook: *const () = match name {
        "SetForegroundWindow" => hook_set_foreground_window as *const (),
        "ShowWindow" => hook_show_window as *const (),
        "ShowWindowAsync" => hook_show_window_async as *const (),
        "SetActiveWindow" => hook_set_active_window as *const (),
        "SetFocus" => hook_set_focus as *const (),
        "SetWindowPos" => hook_set_window_pos as *const (),
        "BringWindowToTop" => hook_bring_window_to_top as *const (),
        "AllowSetForegroundWindow" => hook_allow_set_foreground_window as *const (),
        "CreateWindowExW" => hook_create_window_ex_w as *const (),
        "SetWindowPlacement" => hook_set_window_placement as *const (),
        _ => return None,
    };
    Some(hook as usize)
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

unsafe fn cstr_eq_ignore_ascii_case(ptr: *const u8, expected: &[u8]) -> bool {
    for (i, want) in expected.iter().enumerate() {
        let b = *ptr.add(i);
        if b == 0 || !b.eq_ignore_ascii_case(want) {
            return false;
        }
    }
    *ptr.add(expected.len()) == 0
}

unsafe fn read_import_name<'a>(ptr: *const u8, buf: &'a mut [u8; 64]) -> Option<&'a str> {
    for i in 0..buf.len() {
        let b = *ptr.add(i);
        if b == 0 {
            return std::str::from_utf8(&buf[..i]).ok();
        }
        buf[i] = b;
    }
    None
}

unsafe fn patch_iat_slot(slot: *mut *const c_void, value: *const c_void) -> bool {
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

/// Patches the main module's `user32.dll` IAT entries. Must be called from
/// `DllMain` (`early_install`) before the client creates its first window.
pub(crate) fn install_iat_hooks(base: usize) {
    if base == 0 {
        return;
    }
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
        // PE32+ DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT] is at optional+112+8.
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
            if name_rva != 0
                && cstr_eq_ignore_ascii_case(dos.add(name_rva), b"user32.dll")
                && first_thunk != 0
            {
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
                        if let Some(name) = read_import_name(name_ptr, &mut buf) {
                            if let Some(hook) = hook_for_import(name) {
                                if patch_iat_slot(slot, hook as *const c_void) {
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
    crate::early_log(format!("no-activate: user32 IAT hooks patched={patched}"));
}

/// Safety net: if anything still manages to make one of our windows
/// foreground (e.g. an activation path outside the main module's IAT), hand
/// focus back to the previous foreground window owned by another process.
pub fn spawn_guard() {
    if GUARD_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    unsafe {
        let own_pid = GetCurrentProcessId();
        let mut restore = GetForegroundWindow() as usize;
        if restore != 0 {
            let mut pid = 0u32;
            GetWindowThreadProcessId(restore as Hwnd, &mut pid);
            if pid == own_pid {
                restore = 0;
            }
        }
        crate::early_log(format!(
            "no-activate guard started pid={own_pid} initial_fg={restore:#x}"
        ));
        std::thread::spawn(move || {
            let mut restores = 0u64;
            loop {
                std::thread::sleep(Duration::from_millis(2));
                let fg = GetForegroundWindow();
                if fg.is_null() {
                    continue;
                }
                let mut fg_pid = 0u32;
                GetWindowThreadProcessId(fg, &mut fg_pid);
                if fg_pid != own_pid {
                    restore = fg as usize;
                    continue;
                }
                let target = restore as Hwnd;
                if target.is_null() || target == fg || IsWindow(target) == 0 {
                    continue;
                }
                let mut target_pid = 0u32;
                GetWindowThreadProcessId(target, &mut target_pid);
                if target_pid == own_pid {
                    continue;
                }
                SetForegroundWindow(target);
                restores += 1;
                if restores <= 4 || restores % 200 == 0 {
                    pv_log!(
                        LogCategory::Core,
                        LogLevel::Info,
                        "pv-loader/no_activate",
                        "guard restored focus #{restores} to {:#x}",
                        target as usize
                    );
                }
            }
        });
    }
}
