//! Native Win32 in-process Vencord Settings & Theme Manager window (`Ctrl+Shift+V`).
//!
//! Opens a lightweight settings dialog inside the Phoenix process so users can toggle
//! plugins, edit plugin settings, choose a `.theme.css` file, and switch GPUI
//! `ManaTheme` base themes/accent colors in real time while `PV_CONFIG` is
//! hot-reloaded by `pv-loader`.

use crate::{
    apply_theme_now, host_state, mark_theme_dirty, plugin_chain, refresh_theme_overlay_from_host,
    save_config_to_env,
};
use pv_core::SettingValue;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};

type Hwnd = *mut c_void;
type Hmenu = *mut c_void;
type Hinstance = *mut c_void;
type Hfont = *mut c_void;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_COMMAND: u32 = 0x0111;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_HOTKEY: u32 = 0x0312;
const WM_SETFONT: u32 = 0x0030;

const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
const WS_CLIPCHILDREN: u32 = 0x0200_0000;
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
const ES_MULTILINE: u32 = 0x0004;
const ES_AUTOVSCROLL: u32 = 0x0040;
const ES_AUTOHSCROLL: u32 = 0x0080;
const ES_WANTRETURN: u32 = 0x1000;

const SW_SHOWNORMAL: i32 = 1;
const HWND_TOPMOST: isize = -1;
const HWND_NOTOPMOST: isize = -2;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_SHOWWINDOW: u32 = 0x0040;
const RDW_INVALIDATE: u32 = 0x0001;
const RDW_ERASE: u32 = 0x0004;
const RDW_ALLCHILDREN: u32 = 0x0080;
const RDW_UPDATENOW: u32 = 0x0100;
const MOD_CONTROL: u32 = 0x0002;
const MOD_SHIFT: u32 = 0x0004;
const VK_V: u32 = 0x56;
const HOTKEY_ID: i32 = 0x5056; // "PV"
const BG_COLOR_REF: u32 = 0x00F0_F0F0; // RGB(240,240,240), COLORREF is 0x00BBGGRR
const IDC_ARROW: usize = 32512;

const ID_LIST: usize = 101;
const ID_ENABLED: usize = 102;
const ID_DESC: usize = 103;
const ID_THEME_EDIT: usize = 104;
const ID_SAVE_BTN: usize = 105;
const ID_ACCENT_EDIT: usize = 106;
const ID_SETTINGS_EDIT: usize = 107;
const ID_CSS_EDIT: usize = 108;
const ID_CSS_BROWSE: usize = 109;
const ID_STATUS: usize = 110;

const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
const OFN_EXPLORER: u32 = 0x0008_0000;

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

#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct PaintStruct {
    hdc: *mut c_void,
    f_erase: i32,
    rc_paint: Rect,
    f_restore: i32,
    f_inc_update: i32,
    rgb_reserved: [u8; 32],
}

#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32,
    hwnd_owner: Hwnd,
    h_instance: Hinstance,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: *mut c_void,
    lp_template_name: *const u16,
    pv_reserved: *mut c_void,
    dw_reserved: u32,
    flags_ex: u32,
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
    fn GetMessageW(
        lp_msg: *mut Msg,
        h_wnd: Hwnd,
        w_msg_filter_min: u32,
        w_msg_filter_max: u32,
    ) -> i32;
    fn TranslateMessage(lp_msg: *const Msg) -> i32;
    fn DispatchMessageW(lp_msg: *const Msg) -> isize;
    fn SendMessageW(h_wnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
    fn SetWindowTextW(h_wnd: Hwnd, lp_string: *const u16) -> i32;
    fn GetWindowTextW(h_wnd: Hwnd, lp_string: *mut u16, n_max_count: i32) -> i32;
    fn RegisterHotKey(h_wnd: Hwnd, id: i32, fs_modifiers: u32, vk: u32) -> i32;
    fn UnregisterHotKey(h_wnd: Hwnd, id: i32) -> i32;
    fn PostQuitMessage(n_exit_code: i32);
    fn GetClientRect(h_wnd: Hwnd, lp_rect: *mut Rect) -> i32;
    fn FillRect(hdc: *mut c_void, lprc: *const Rect, hbr: *mut c_void) -> i32;
    fn BeginPaint(h_wnd: Hwnd, lp_paint: *mut PaintStruct) -> *mut c_void;
    fn EndPaint(h_wnd: Hwnd, lp_paint: *const PaintStruct) -> i32;
    fn SetWindowPos(
        h_wnd: Hwnd,
        h_wnd_insert_after: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        u_flags: u32,
    ) -> i32;
    fn RedrawWindow(
        h_wnd: Hwnd,
        lprc_update: *const Rect,
        hrgn_update: *mut c_void,
        flags: u32,
    ) -> i32;
    fn LoadCursorW(h_instance: Hinstance, lp_cursor_name: *const u16) -> *mut c_void;
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn GetStockObject(i: i32) -> *mut c_void;
    fn CreateSolidBrush(color: u32) -> *mut c_void;
    fn SetTextColor(hdc: *mut c_void, color: u32) -> u32;
    fn SetBkColor(hdc: *mut c_void, color: u32) -> u32;
}

extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> Hinstance;
}

static UI_STARTED: AtomicBool = AtomicBool::new(false);
static mut MAIN_HWND: Hwnd = std::ptr::null_mut();
static mut LIST_HWND: Hwnd = std::ptr::null_mut();
static mut CHECK_HWND: Hwnd = std::ptr::null_mut();
static mut DESC_HWND: Hwnd = std::ptr::null_mut();
static mut SETTINGS_HWND: Hwnd = std::ptr::null_mut();
static mut THEME_HWND: Hwnd = std::ptr::null_mut();
static mut ACCENT_HWND: Hwnd = std::ptr::null_mut();
static mut CSS_HWND: Hwnd = std::ptr::null_mut();
static mut STATUS_HWND: Hwnd = std::ptr::null_mut();
static mut BG_BRUSH: *mut c_void = std::ptr::null_mut();

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn set_text(hwnd: Hwnd, text: &str) {
    if hwnd.is_null() {
        return;
    }
    let w = wide(text);
    SetWindowTextW(hwnd, w.as_ptr());
}

unsafe fn get_text(hwnd: Hwnd, max_chars: usize) -> String {
    if hwnd.is_null() {
        return String::new();
    }
    let mut buf = vec![0u16; max_chars.max(2)];
    let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    if n <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..n as usize]).to_string()
    }
}

fn value_to_string(v: &SettingValue) -> String {
    match v {
        SettingValue::Bool(b) => b.to_string(),
        SettingValue::Integer(n) => n.to_string(),
        SettingValue::String(s) => s.clone(),
    }
}

fn settings_for_plugin(plugin_id: &str) -> String {
    let meta = plugin_chain()
        .plugins()
        .iter()
        .find(|p| p.meta().id == plugin_id)
        .map(|p| p.meta());
    let Some(meta) = meta else {
        return String::new();
    };
    if meta.settings.is_empty() {
        return "(no settings)".to_string();
    }
    let cfg = host_state()
        .lock()
        .map(|g| g.config.clone())
        .unwrap_or_default();
    let saved = cfg.plugins.get(plugin_id).map(|p| &p.settings);
    let mut lines = Vec::new();
    for def in meta.settings {
        let val = saved
            .and_then(|m| m.get(def.key))
            .cloned()
            .unwrap_or_else(|| def.default.clone());
        lines.push(format!("{} = {}", def.key, value_to_string(&val)));
    }
    lines.join("\r\n")
}

fn parse_settings_text(plugin_id: &str, text: &str) -> usize {
    let Some(meta) = plugin_chain()
        .plugins()
        .iter()
        .find(|p| p.meta().id == plugin_id)
        .map(|p| p.meta())
    else {
        return 0;
    };
    let mut applied = 0usize;
    let Ok(mut hs) = host_state().lock() else {
        return 0;
    };
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        let Some(def) = meta.settings.iter().find(|d| d.key == key) else {
            continue;
        };
        let parsed = match &def.default {
            SettingValue::Bool(_) => match value.to_ascii_lowercase().as_str() {
                "true" | "1" | "yes" | "on" => Some(SettingValue::Bool(true)),
                "false" | "0" | "no" | "off" => Some(SettingValue::Bool(false)),
                _ => None,
            },
            SettingValue::Integer(_) => value.parse::<i64>().ok().map(SettingValue::Integer),
            SettingValue::String(_) => Some(SettingValue::String(value.to_string())),
        };
        if let Some(v) = parsed {
            hs.config.set_setting(plugin_id, key, v);
            applied += 1;
        }
    }
    applied
}

unsafe fn populate_list(selected: usize) {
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
    let count = chain.plugins().len();
    let idx = if count == 0 { 0 } else { selected.min(count - 1) };
    SendMessageW(LIST_HWND, LB_SETCURSEL, idx, 0);
    set_text(THEME_HWND, cfg.theme.base_theme.as_deref().unwrap_or(""));
    set_text(ACCENT_HWND, cfg.theme.accent_hex.as_deref().unwrap_or(""));
    set_text(CSS_HWND, cfg.theme.css_file.as_deref().unwrap_or(""));
    sync_selection(idx);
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
        let mut text = format!(
            "{}\r\n\r\nID: {}\r\nSource: {}",
            meta.description, meta.id, meta.vencord_source
        );
        if !meta.settings.is_empty() {
            let mut key_lines = Vec::new();
            for def in meta.settings {
                key_lines.push(format!("- {}: {}", def.key, def.description));
            }
            text.push_str("\r\n\r\nSettings:\r\n");
            text.push_str(&key_lines.join("\r\n"));
        }
        set_text(DESC_HWND, &text);
    }
    set_text(SETTINGS_HWND, &settings_for_plugin(meta.id));
}

unsafe fn browse_css_file(owner: Hwnd) {
    let mut file_buf = [0u16; 1024];
    let current = get_text(CSS_HWND, 1020);
    if !current.is_empty() {
        let w = wide(&current);
        let n = w.len().saturating_sub(1).min(file_buf.len() - 1);
        file_buf[..n].copy_from_slice(&w[..n]);
    }
    let filter: Vec<u16> = "Theme CSS (*.css)\0*.css\0All files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title = wide("Select a .theme.css file");
    let mut ofn = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: owner,
        h_instance: GetModuleHandleW(std::ptr::null()),
        lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: std::ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: std::ptr::null(),
        lpstr_title: title.as_ptr(),
        flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: std::ptr::null(),
        l_cust_data: 0,
        lpfn_hook: std::ptr::null_mut(),
        lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };
    if GetOpenFileNameW(&mut ofn) != 0 {
        let end = file_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(file_buf.len());
        let path = String::from_utf16_lossy(&file_buf[..end]);
        set_text(CSS_HWND, &path);
    }
}

/// Opens a native Win32 file picker for background images or videos.
pub(crate) unsafe fn pick_media_file_dialog() -> Option<std::path::PathBuf> {
    let mut file_buf = vec![0u16; 4096];
    let filter: Vec<u16> =
        "Media Files (*.png;*.jpg;*.jpeg;*.webp;*.bmp;*.gif;*.mp4;*.webm;*.mov;*.mkv)\0*.png;*.jpg;*.jpeg;*.webp;*.bmp;*.gif;*.mp4;*.webm;*.mov;*.mkv\0Images (*.png;*.jpg;*.jpeg;*.webp;*.bmp;*.gif)\0*.png;*.jpg;*.jpeg;*.webp;*.bmp;*.gif\0Videos (*.mp4;*.webm;*.mov;*.mkv;*.avi;*.wmv;*.m4v)\0*.mp4;*.webm;*.mov;*.mkv;*.avi;*.wmv;*.m4v\0All Files (*.*)\0*.*\0\0"
            .encode_utf16()
            .collect();
    let title = wide("Select Background Image or Video");
    let mut ofn = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: std::ptr::null_mut(),
        h_instance: GetModuleHandleW(std::ptr::null()),
        lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: std::ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: std::ptr::null(),
        lpstr_title: title.as_ptr(),
        flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: std::ptr::null(),
        l_cust_data: 0,
        lpfn_hook: std::ptr::null_mut(),
        lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };
    if GetOpenFileNameW(&mut ofn) != 0 {
        let end = file_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(file_buf.len());
        let path = String::from_utf16_lossy(&file_buf[..end]);
        if !path.is_empty() {
            return Some(std::path::PathBuf::from(path));
        }
    }
    None
}

unsafe extern "system" fn wnd_proc(
    hwnd: Hwnd,
    msg: u32,
    w_param: usize,
    l_param: isize,
) -> isize {
    match msg {
        WM_ERASEBKGND => {
            if !BG_BRUSH.is_null() {
                let mut rc = Rect {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                if GetClientRect(hwnd, &mut rc) != 0 {
                    FillRect(l_param as *mut c_void, &rc, BG_BRUSH);
                }
            }
            1
        }
        WM_PAINT => {
            let mut ps: PaintStruct = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !hdc.is_null() && !BG_BRUSH.is_null() {
                let mut rc = Rect {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                if GetClientRect(hwnd, &mut rc) != 0 {
                    FillRect(hdc, &rc, BG_BRUSH);
                }
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_CTLCOLORSTATIC => {
            let hdc = w_param as *mut c_void;
            if !hdc.is_null() {
                SetTextColor(hdc, 0x001E_1F22);
                SetBkColor(hdc, BG_COLOR_REF);
            }
            if !BG_BRUSH.is_null() {
                BG_BRUSH as isize
            } else {
                DefWindowProcW(hwnd, msg, w_param, l_param)
            }
        }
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
                520,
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
                46,
                450,
                82,
                hwnd,
                ID_DESC as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            let lbl_settings = CreateWindowExW(
                0,
                cls_static.as_ptr(),
                wide("Plugin settings (key = value, one per line):").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                236,
                132,
                450,
                18,
                hwnd,
                std::ptr::null_mut(),
                hinst,
                std::ptr::null_mut(),
            );
            SETTINGS_HWND = CreateWindowExW(
                0,
                cls_edit.as_ptr(),
                std::ptr::null(),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_BORDER
                    | WS_TABSTOP
                    | WS_VSCROLL
                    | ES_LEFT
                    | ES_MULTILINE
                    | ES_AUTOVSCROLL
                    | ES_WANTRETURN,
                236,
                152,
                450,
                150,
                hwnd,
                ID_SETTINGS_EDIT as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            let lbl_theme = CreateWindowExW(
                0,
                cls_static.as_ptr(),
                wide("Base theme (light/dark/darker/midnight):").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                236,
                312,
                200,
                18,
                hwnd,
                std::ptr::null_mut(),
                hinst,
                std::ptr::null_mut(),
            );
            let lbl_accent = CreateWindowExW(
                0,
                cls_static.as_ptr(),
                wide("Accent hex (#RRGGBB):").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                446,
                312,
                180,
                18,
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
                332,
                180,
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
                446,
                332,
                180,
                24,
                hwnd,
                ID_ACCENT_EDIT as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            let lbl_css = CreateWindowExW(
                0,
                cls_static.as_ptr(),
                wide("Theme CSS file (.theme.css, --token: #hex;):").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                236,
                370,
                450,
                18,
                hwnd,
                std::ptr::null_mut(),
                hinst,
                std::ptr::null_mut(),
            );
            CSS_HWND = CreateWindowExW(
                0,
                cls_edit.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | ES_LEFT | ES_AUTOHSCROLL,
                236,
                390,
                340,
                24,
                hwnd,
                ID_CSS_EDIT as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            let browse_btn = CreateWindowExW(
                0,
                cls_btn.as_ptr(),
                wide("Browse...").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                586,
                388,
                100,
                28,
                hwnd,
                ID_CSS_BROWSE as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            let save_btn = CreateWindowExW(
                0,
                cls_btn.as_ptr(),
                wide("Save & Apply").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                236,
                436,
                140,
                32,
                hwnd,
                ID_SAVE_BTN as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            STATUS_HWND = CreateWindowExW(
                0,
                cls_static.as_ptr(),
                wide("Changes are written to config.toml. Press Ctrl+Shift+V to reopen this window.")
                    .as_ptr(),
                WS_CHILD | WS_VISIBLE,
                236,
                478,
                450,
                44,
                hwnd,
                ID_STATUS as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            for w in [
                LIST_HWND,
                CHECK_HWND,
                DESC_HWND,
                lbl_settings,
                SETTINGS_HWND,
                lbl_theme,
                THEME_HWND,
                lbl_accent,
                ACCENT_HWND,
                lbl_css,
                CSS_HWND,
                browse_btn,
                save_btn,
                STATUS_HWND,
            ] {
                if !w.is_null() && !font.is_null() {
                    SendMessageW(w, WM_SETFONT, font as usize, 1);
                }
            }
            populate_list(0);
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
                        save_config_to_env();
                        populate_list(sel as usize);
                    }
                }
            } else if id == ID_CSS_BROWSE {
                browse_css_file(hwnd);
            } else if id == ID_SAVE_BTN {
                let sel = SendMessageW(LIST_HWND, LB_GETCURSEL, 0, 0);
                let settings_count = if sel >= 0 {
                    if let Some(p) = plugin_chain().plugins().get(sel as usize) {
                        let text = get_text(SETTINGS_HWND, 32768);
                        parse_settings_text(p.meta().id, &text)
                    } else {
                        0
                    }
                } else {
                    0
                };
                let theme_str = get_text(THEME_HWND, 64).trim().to_string();
                let accent_str = get_text(ACCENT_HWND, 64).trim().to_string();
                let css_str = get_text(CSS_HWND, 1024).trim().to_string();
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
                    hs.config.theme.css_file = if css_str.is_empty() {
                        None
                    } else {
                        Some(css_str)
                    };
                }
                save_config_to_env();
                refresh_theme_overlay_from_host();
                mark_theme_dirty();
                let _ = apply_theme_now();
                crate::embedded::gpui::notify_redraw();
                set_text(
                    STATUS_HWND,
                    &format!("Saved. Plugin settings updated: {settings_count}. Theme synced."),
                );
            }
            0
        }
        WM_HOTKEY if w_param as i32 == HOTKEY_ID => {
            ShowWindow(hwnd, SW_SHOWNORMAL);
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
            SetWindowPos(
                hwnd,
                HWND_NOTOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
            SetForegroundWindow(hwnd);
            RedrawWindow(
                hwnd,
                std::ptr::null(),
                std::ptr::null_mut(),
                RDW_ERASE | RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_UPDATENOW,
            );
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
        if BG_BRUSH.is_null() {
            BG_BRUSH = CreateSolidBrush(BG_COLOR_REF);
        }
        let cls = wide("PhoenixVencordSettingsWnd");
        let wc = WndClassExW {
            cb_size: std::mem::size_of::<WndClassExW>() as u32,
            style: 0x0003, // CS_VREDRAW | CS_HREDRAW
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: std::ptr::null_mut(),
            h_cursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW as *const u16),
            h_br_background: BG_BRUSH,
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
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            100,
            100,
            704,
            580,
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
