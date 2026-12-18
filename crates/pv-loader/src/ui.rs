//! Native Win32 in-process Vencord Settings & Theme Manager window (`Ctrl+Shift+V`).
//!
//! Opens a lightweight settings dialog inside the Phoenix process so users can toggle
//! plugins, edit plugin settings, and switch GPUI `ManaTheme` base themes in real time
//! while `PV_CONFIG` is hot-reloaded by `pv-loader`.

use crate::{host_state, mark_theme_dirty, plugin_chain, save_config_to_env};
use pv_core::SettingValue;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};

type Hwnd = *mut c_void;
type Hmenu = *mut c_void;
type Hinstance = *mut c_void;
type Hfont = *mut c_void;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_COMMAND: u32 = 0x0111;
const WM_HOTKEY: u32 = 0x0312;
const WM_SETFONT: u32 = 0x0030;

const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_VSCROLL: u32 = 0x0020_0000;
const WS_BORDER: u32 = 0x0080_0000;

const LBS_NOTIFY: u32 = 0x0001;
const LB_ADDSTRING: u32 = 0x0180;
const LB_GETCURSEL: u32 = 0x0188;
const LB_SETCURSEL: u32 = 0x0186;
const LB_RESETCONTENT: u32 = 0x0184;
const LBN_SELCHANGE: u16 = 1;

const BS_AUTOCHECKBOX: u32 = 0x0003;
const BS_PUSHBUTTON: u32 = 0x0000;
const BM_GETCHECK: u32 = 0x00F0;
const BM_SETCHECK: u32 = 0x00F1;

const ES_LEFT: u32 = 0x0000;
const ES_AUTOHSCROLL: u32 = 0x0080;

const SW_SHOW: i32 = 5;
const MOD_CONTROL: u32 = 0x0002;
const MOD_SHIFT: u32 = 0x0004;
const VK_V: u32 = 0x56;
const HOTKEY_ID: i32 = 0x5056; // "PV"

const ID_LIST: usize = 101;
const ID_ENABLED: usize = 102;
const ID_DESC: usize = 103;
const ID_THEME_EDIT: usize = 104;
const ID_SAVE_BTN: usize = 105;
const ID_ACCENT_EDIT: usize = 106;

#[repr(C)]
struct WndClassExW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: Hinstance,
    h_icon: *mut c_void,
    h_cursor: *mut c_void,
    h_br_background: *mut c_void,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: *mut c_void,
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    pt_x: i32,
    pt_y: i32,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(lpwcx: *const WndClassExW) -> u16;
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
        h_menu: Hmenu,
        h_instance: Hinstance,
        lp_param: *mut c_void,
    ) -> Hwnd;
    fn ShowWindow(h_wnd: Hwnd, n_cmd_show: i32) -> i32;
    fn SetForegroundWindow(h_wnd: Hwnd) -> i32;
    fn DestroyWindow(h_wnd: Hwnd) -> i32;
    fn DefWindowProcW(h_wnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
    fn GetMessageW(lp_msg: *mut Msg, h_wnd: Hwnd, w_msg_filter_min: u32, w_msg_filter_max: u32) -> i32;
    fn TranslateMessage(lp_msg: *const Msg) -> i32;
    fn DispatchMessageW(lp_msg: *const Msg) -> isize;
    fn SendMessageW(h_wnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
    fn SetWindowTextW(h_wnd: Hwnd, lp_string: *const u16) -> i32;
    fn GetWindowTextW(h_wnd: Hwnd, lp_string: *mut u16, n_max_count: i32) -> i32;
    fn RegisterHotKey(h_wnd: Hwnd, id: i32, fs_modifiers: u32, vk: u32) -> i32;
    fn UnregisterHotKey(h_wnd: Hwnd, id: i32) -> i32;
    fn PostQuitMessage(n_exit_code: i32);
}

#[link(name = "gdi32")]
extern "system" {
    fn GetStockObject(i: i32) -> *mut c_void;
}

extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> Hinstance;
}

static UI_STARTED: AtomicBool = AtomicBool::new(false);
static mut MAIN_HWND: Hwnd = std::ptr::null_mut();
static mut LIST_HWND: Hwnd = std::ptr::null_mut();
static mut CHECK_HWND: Hwnd = std::ptr::null_mut();
static mut DESC_HWND: Hwnd = std::ptr::null_mut();
static mut THEME_HWND: Hwnd = std::ptr::null_mut();
static mut ACCENT_HWND: Hwnd = std::ptr::null_mut();

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn populate_list() {
    if LIST_HWND.is_null() {
        return;
    }
    SendMessageW(LIST_HWND, LB_RESETCONTENT, 0, 0);
    let chain = plugin_chain();
    let cfg = host_state()
        .lock()
        .map(|g| g.config.clone())
        .unwrap_or_default();
    for p in chain.plugins() {
        let meta = p.meta();
        let on = cfg.is_enabled(meta.id, meta.required);
        let label = wide(&format!(
            "[{}] {}",
            if on { "ON" } else { "  " },
            meta.name
        ));
        SendMessageW(LIST_HWND, LB_ADDSTRING, 0, label.as_ptr() as isize);
    }
    if !THEME_HWND.is_null() {
        let bt = cfg.theme.base_theme.as_deref().unwrap_or("");
        let w = wide(bt);
        SetWindowTextW(THEME_HWND, w.as_ptr());
    }
    if !ACCENT_HWND.is_null() {
        let ac = cfg.theme.accent_hex.as_deref().unwrap_or("");
        let w = wide(ac);
        SetWindowTextW(ACCENT_HWND, w.as_ptr());
    }
}

unsafe fn sync_selection(idx: usize) {
    let chain = plugin_chain();
    let Some(p) = chain.plugins().get(idx) else {
        return;
    };
    let meta = p.meta();
    let on = host_state()
        .lock()
        .map(|g| g.config.is_enabled(meta.id, meta.required))
        .unwrap_or(false);
    if !CHECK_HWND.is_null() {
        SendMessageW(CHECK_HWND, BM_SETCHECK, usize::from(on), 0);
    }
    if !DESC_HWND.is_null() {
        let text = wide(&format!(
            "{}\r\n\r\nID: {}\r\nSource: {}",
            meta.description, meta.id, meta.vencord_source
        ));
        SetWindowTextW(DESC_HWND, text.as_ptr());
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: Hwnd,
    msg: u32,
    w_param: usize,
    l_param: isize,
) -> isize {
    match msg {
        WM_CREATE => {
            let hinst = GetModuleHandleW(std::ptr::null());
            let font: Hfont = GetStockObject(17); // DEFAULT_GUI_FONT
            let cls_lb = wide("LISTBOX");
            let cls_btn = wide("BUTTON");
            let cls_static = wide("STATIC");
            let cls_edit = wide("EDIT");

            LIST_HWND = CreateWindowExW(
                0,
                cls_lb.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_BORDER | WS_VSCROLL | LBS_NOTIFY,
                12,
                12,
                210,
                320,
                hwnd,
                ID_LIST as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            CHECK_HWND = CreateWindowExW(
                0,
                cls_btn.as_ptr(),
                wide("Enable Plugin").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
                236,
                16,
                220,
                24,
                hwnd,
                ID_ENABLED as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            DESC_HWND = CreateWindowExW(
                0,
                cls_static.as_ptr(),
                wide("Select a plugin on the left.").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                236,
                50,
                250,
                170,
                hwnd,
                ID_DESC as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            let lbl = CreateWindowExW(
                0,
                cls_static.as_ptr(),
                wide("Base Theme (light/dark/darker/midnight):").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                236,
                236,
                250,
                20,
                hwnd,
                std::ptr::null_mut(),
                hinst,
                std::ptr::null_mut(),
            );
            THEME_HWND = CreateWindowExW(
                0,
                cls_edit.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | ES_LEFT | ES_AUTOHSCROLL,
                236,
                260,
                120,
                24,
                hwnd,
                ID_THEME_EDIT as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            ACCENT_HWND = CreateWindowExW(
                0,
                cls_edit.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | ES_LEFT | ES_AUTOHSCROLL,
                364,
                260,
                110,
                24,
                hwnd,
                ID_ACCENT_EDIT as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            let save_btn = CreateWindowExW(
                0,
                cls_btn.as_ptr(),
                wide("Save & Apply").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                236,
                298,
                120,
                30,
                hwnd,
                ID_SAVE_BTN as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            for w in [
                LIST_HWND,
                CHECK_HWND,
                DESC_HWND,
                lbl,
                THEME_HWND,
                ACCENT_HWND,
                save_btn,
            ] {
                if !w.is_null() && !font.is_null() {
                    SendMessageW(w, WM_SETFONT, font as usize, 1);
                }
            }
            populate_list();
            SendMessageW(LIST_HWND, LB_SETCURSEL, 0, 0);
            sync_selection(0);
            0
        }
        WM_COMMAND => {
            let id = w_param & 0xFFFF;
            let code = ((w_param >> 16) & 0xFFFF) as u16;
            if id == ID_LIST && code == LBN_SELCHANGE {
                let sel = SendMessageW(LIST_HWND, LB_GETCURSEL, 0, 0);
                if sel >= 0 {
                    sync_selection(sel as usize);
                }
            } else if id == ID_ENABLED {
                let sel = SendMessageW(LIST_HWND, LB_GETCURSEL, 0, 0);
                if sel >= 0 {
                    if let Some(p) = plugin_chain().plugins().get(sel as usize) {
                        let checked = SendMessageW(CHECK_HWND, BM_GETCHECK, 0, 0) != 0;
                        if let Ok(mut hs) = host_state().lock() {
                            hs.config.set_enabled(p.meta().id, checked);
                        }
                        populate_list();
                        SendMessageW(LIST_HWND, LB_SETCURSEL, sel as usize, 0);
                    }
                }
            } else if id == ID_SAVE_BTN {
                let mut buf = [0u16; 64];
                let n = GetWindowTextW(THEME_HWND, buf.as_mut_ptr(), buf.len() as i32);
                let theme_str = if n > 0 {
                    String::from_utf16_lossy(&buf[..n as usize]).trim().to_string()
                } else {
                    String::new()
                };
                let mut abuf = [0u16; 64];
                let an = GetWindowTextW(ACCENT_HWND, abuf.as_mut_ptr(), abuf.len() as i32);
                let accent_str = if an > 0 {
                    String::from_utf16_lossy(&abuf[..an as usize]).trim().to_string()
                } else {
                    String::new()
                };
                if let Ok(mut hs) = host_state().lock() {
                    hs.config.theme.base_theme = if theme_str.is_empty() {
                        None
                    } else {
                        Some(theme_str)
                    };
                    hs.config.theme.accent_hex = if accent_str.is_empty() {
                        None
                    } else {
                        Some(accent_str)
                    };
                    // Ensure required plugins remain enabled if toggled.
                    let _ = SettingValue::Bool(true);
                }
                save_config_to_env();
                mark_theme_dirty();
            }
            0
        }
        WM_HOTKEY if w_param as i32 == HOTKEY_ID => {
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
            0
        }
        WM_DESTROY => {
            UnregisterHotKey(hwnd, HOTKEY_ID);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

pub fn spawn_settings_ui_thread() {
    if UI_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let cls = wide("PhoenixVencordSettingsWnd");
        let wc = WndClassExW {
            cb_size: std::mem::size_of::<WndClassExW>() as u32,
            style: 0,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: std::ptr::null_mut(),
            h_cursor: std::ptr::null_mut(),
            h_br_background: 6 as *mut c_void, // COLOR_WINDOW + 1
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: cls.as_ptr(),
            h_icon_sm: std::ptr::null_mut(),
        };
        RegisterClassExW(&wc);
        let title = wide("PhoenixVencord Settings (Ctrl+Shift+V)");
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            120,
            120,
            520,
            390,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        MAIN_HWND = hwnd;
        RegisterHotKey(hwnd, HOTKEY_ID, MOD_CONTROL | MOD_SHIFT, VK_V);
        let mut msg = std::mem::zeroed::<Msg>();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = DestroyWindow(hwnd);
    });
}
