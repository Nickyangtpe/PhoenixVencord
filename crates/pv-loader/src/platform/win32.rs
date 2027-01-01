//! Shared Win32 ABI types, string conversion, and monotonic clock/easing helpers.
//!
//! Centralizing these prevents duplicate `#[repr(C)]` definitions and
//! `clashing_extern_declarations` warnings (for example `RegisterClassExW`).

use std::ffi::c_void;
use std::sync::OnceLock;
use std::time::Instant;

pub(crate) type Hwnd = *mut c_void;
pub(crate) type Hinstance = *mut c_void;
pub(crate) type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct WinPoint {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct WinRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub(crate) struct WndClassExW {
    pub cb_size: u32,
    pub style: u32,
    pub lpfn_wnd_proc: Option<WndProc>,
    pub cb_cls_extra: i32,
    pub cb_wnd_extra: i32,
    pub h_instance: Hinstance,
    pub h_icon: *mut c_void,
    pub h_cursor: *mut c_void,
    pub h_br_background: *mut c_void,
    pub lpsz_menu_name: *const u16,
    pub lpsz_class_name: *const u16,
    pub h_icon_sm: *mut c_void,
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    pub(crate) fn RegisterClassExW(lpwcx: *const WndClassExW) -> u16;
}

#[cfg(windows)]
pub(crate) const PAGE_READWRITE: u32 = 0x04;

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    pub(crate) fn VirtualProtect(
        lp_address: *mut c_void,
        dw_size: usize,
        fl_new_protect: u32,
        lpfl_old_protect: *mut u32,
    ) -> i32;
}

/// Temporarily marks a pointer-sized slot writable (e.g. an IAT entry), writes
/// `value`, restores protection, and returns the previous value on success.
#[cfg(windows)]
pub(crate) unsafe fn patch_ptr_slot(
    slot: *mut *const c_void,
    value: *const c_void,
) -> Option<*const c_void> {
    let mut old_protect = 0u32;
    if VirtualProtect(
        slot as *mut c_void,
        std::mem::size_of::<usize>(),
        PAGE_READWRITE,
        &mut old_protect,
    ) == 0
    {
        return None;
    }
    let prev = slot.read();
    slot.write(value);
    let mut ignored = 0u32;
    VirtualProtect(
        slot as *mut c_void,
        std::mem::size_of::<usize>(),
        old_protect,
        &mut ignored,
    );
    Some(prev)
}

/// Encodes a Rust string as a NUL-terminated UTF-16 buffer for Win32 `*W` APIs.
pub(crate) fn wide_z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Monotonic milliseconds elapsed since the first call in this process.
pub(crate) fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// Cubic ease-out curve for `t` in `[0.0, 1.0]`.
#[inline]
pub(crate) fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

/// Cubic ease-in-out curve for `t` in `[0.0, 1.0]`.
#[inline]
pub(crate) fn ease_in_out_cubic(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}
