//! Discord-styled dark Win32 crash reporter dialog for `pv-inject`.
//!
//! Displays a topmost dark window modeled after Discord's own crash screen with
//! a scrollable full crash report and three explicit buttons:
//! - **Restart** (`ID_RESTART`): relaunches PhoenixVencord
//! - **Copy** (`ID_COPY`): copies the full report to clipboard with inline feedback
//! - **OK** (`ID_OK`): closes the dialog
//!
//! Pure Win32 FFI (no extra crate dependencies). All strings are English-only ASCII.

use pv_core::{pv_log, LogCategory, LogLevel};
use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};

type Handle = *mut c_void;
type Hwnd = *mut c_void;
type Hbrush = *mut c_void;
type Hfont = *mut c_void;
type Hmenu = *mut c_void;
type Hinstance = *mut c_void;
type Bool = i32;
type Lresult = isize;
type Wparam = usize;
type Lparam = isize;
type Atom = u16;

const WS_OVERLAPPED: u32 = 0x0000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VSCROLL: u32 = 0x0020_0000;
const WS_TABSTOP: u32 = 0x0001_0000;

const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_APPWINDOW: u32 = 0x0004_0000;

const ES_MULTILINE: u32 = 0x0004;
const ES_READONLY: u32 = 0x0800;
const ES_AUTOVSCROLL: u32 = 0x0040;

const BS_OWNERDRAW: u32 = 0x000B;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_CTLCOLOREDIT: u32 = 0x0133;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_DRAWITEM: u32 = 0x002B;
const WM_COMMAND: u32 = 0x0111;
const WM_SETFONT: u32 = 0x0030;

const SW_SHOW: i32 = 5;
const DT_SINGLELINE: u32 = 0x0020;
const DT_CENTER: u32 = 0x0001;
const DT_VCENTER: u32 = 0x0004;
const DT_WORDBREAK: u32 = 0x0010;
const DT_LEFT: u32 = 0x0000;

const TRANSPARENT: i32 = 1;
const ODS_SELECTED: u32 = 0x0001;
const ODS_FOCUS: u32 = 0x0010;

const COLOR_BG: u32 = 0x0038_3331; // #313338 (BGR)
const COLOR_PANEL: u32 = 0x0022_1F1E; // #1E1F22 (BGR)
const COLOR_TEXT: u32 = 0x00F5_F3F2; // #F2F3F5 (BGR)
const COLOR_MUTED: u32 = 0x00BC_B9B5; // #B5BAC1 (BGR)
const COLOR_BLURPLE: u32 = 0x00F2_6558; // #5865F2 (BGR)
const COLOR_BLURPLE_DARK: u32 = 0x00C4_5247; // #4752C4 (BGR)
const COLOR_BTN_SEC: u32 = 0x0058_504E; // #4E5058 (BGR)
const COLOR_BTN_SEC_DARK: u32 = 0x0045_3E3C; // #3C3E45 (BGR)
const COLOR_BORDER: u32 = 0x0045_403E; // #3E4045 (BGR)
const COLOR_RED: u32 = 0x0045_42F2; // #F24245 (BGR)

const IDC_ARROW: usize = 32512;
const ID_RESTART: usize = 1001;
const ID_COPY: usize = 1002;
const ID_OK: usize = 1003;
const ID_EDIT: usize = 1004;
const ID_SUBTITLE: usize = 1005;

const GWLP_USERDATA: i32 = -21;

const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct PaintStruct {
    hdc: Handle,
    f_erase: Bool,
    rc_paint: Rect,
    f_restore: Bool,
    f_inc_update: Bool,
    rgb_reserved: [u8; 32],
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w_param: Wparam,
    l_param: Lparam,
    time: u32,
    pt_x: i32,
    pt_y: i32,
}

#[repr(C)]
struct WndClassExW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: Option<unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: Hinstance,
    h_icon: Handle,
    h_cursor: Handle,
    hbr_background: Hbrush,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: Handle,
}

#[repr(C)]
struct DrawItemStruct {
    ctl_type: u32,
    ctl_id: u32,
    item_id: u32,
    item_action: u32,
    item_state: u32,
    hwnd_item: Hwnd,
    hdc: Handle,
    rc_item: Rect,
    item_data: usize,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(wc: *const WndClassExW) -> Atom;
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
        menu: Hmenu,
        instance: Hinstance,
        param: *mut c_void,
    ) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, w_param: Wparam, l_param: Lparam) -> Lresult;
    fn DestroyWindow(hwnd: Hwnd) -> Bool;
    fn ShowWindow(hwnd: Hwnd, cmd: i32) -> Bool;
    fn UpdateWindow(hwnd: Hwnd) -> Bool;
    fn SetForegroundWindow(hwnd: Hwnd) -> Bool;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> Bool;
    fn TranslateMessage(msg: *const Msg) -> Bool;
    fn DispatchMessageW(msg: *const Msg) -> Lresult;
    fn PostQuitMessage(exit_code: i32);
    fn BeginPaint(hwnd: Hwnd, ps: *mut PaintStruct) -> Handle;
    fn EndPaint(hwnd: Hwnd, ps: *const PaintStruct) -> Bool;
    fn FillRect(hdc: Handle, rect: *const Rect, brush: Hbrush) -> i32;
    fn DrawTextW(hdc: Handle, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
    fn LoadCursorW(instance: Hinstance, name: *const u16) -> Handle;
    fn GetSystemMetrics(index: i32) -> i32;
    fn SendMessageW(hwnd: Hwnd, msg: u32, w_param: Wparam, l_param: Lparam) -> Lresult;
    fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> Bool;
    fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: Bool) -> Bool;
    fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, new_long: isize) -> isize;
    fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
    fn GetDlgItem(hwnd: Hwnd, id: i32) -> Hwnd;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> Hbrush;
    fn DeleteObject(obj: Handle) -> Bool;
    fn SetTextColor(hdc: Handle, color: u32) -> u32;
    fn SetBkColor(hdc: Handle, color: u32) -> u32;
    fn SetBkMode(hdc: Handle, mode: i32) -> i32;
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face_name: *const u16,
    ) -> Hfont;
    fn SelectObject(hdc: Handle, obj: Handle) -> Handle;
    fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32) -> Handle;
    fn FillRgn(hdc: Handle, rgn: Handle, brush: Hbrush) -> Bool;
    fn FrameRgn(hdc: Handle, rgn: Handle, brush: Hbrush, w: i32, h: i32) -> Bool;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Hinstance;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: Hwnd,
        attribute: u32,
        value: *const c_void,
        size: u32,
    ) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogAction {
    Restart,
    Close,
}

struct DialogState {
    report: String,
    subtitle: String,
    copied: bool,
    action: DialogAction,
    brush_bg: Hbrush,
    brush_panel: Hbrush,
    brush_border: Hbrush,
    brush_blurple: Hbrush,
    brush_blurple_dark: Hbrush,
    brush_btn_sec: Hbrush,
    brush_btn_sec_dark: Hbrush,
    brush_red: Hbrush,
    font_title: Hfont,
    font_body: Hfont,
    font_mono: Hfont,
    font_btn: Hfont,
    copy_fn: fn(&str),
}

impl DialogState {
    unsafe fn new(report: String, subtitle: String, copy_fn: fn(&str)) -> Self {
        let segoe = wide("Segoe UI");
        let consolas = wide("Consolas");
        Self {
            report,
            subtitle,
            copied: false,
            action: DialogAction::Close,
            brush_bg: CreateSolidBrush(COLOR_BG),
            brush_panel: CreateSolidBrush(COLOR_PANEL),
            brush_border: CreateSolidBrush(COLOR_BORDER),
            brush_blurple: CreateSolidBrush(COLOR_BLURPLE),
            brush_blurple_dark: CreateSolidBrush(COLOR_BLURPLE_DARK),
            brush_btn_sec: CreateSolidBrush(COLOR_BTN_SEC),
            brush_btn_sec_dark: CreateSolidBrush(COLOR_BTN_SEC_DARK),
            brush_red: CreateSolidBrush(COLOR_RED),
            font_title: CreateFontW(-22, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, segoe.as_ptr()),
            font_body: CreateFontW(-14, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, segoe.as_ptr()),
            font_mono: CreateFontW(-12, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, consolas.as_ptr()),
            font_btn: CreateFontW(-14, 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 5, 0, segoe.as_ptr()),
            copy_fn,
        }
    }
}

impl Drop for DialogState {
    fn drop(&mut self) {
        unsafe {
            for b in [
                self.brush_bg,
                self.brush_panel,
                self.brush_border,
                self.brush_blurple,
                self.brush_blurple_dark,
                self.brush_btn_sec,
                self.brush_btn_sec_dark,
                self.brush_red,
            ] {
                if !b.is_null() {
                    DeleteObject(b);
                }
            }
            for f in [self.font_title, self.font_body, self.font_mono, self.font_btn] {
                if !f.is_null() {
                    DeleteObject(f);
                }
            }
        }
    }
}

unsafe fn draw_button(st: &DialogState, dis: &DrawItemStruct) {
    let pressed = (dis.item_state & ODS_SELECTED) != 0;
    let focused = (dis.item_state & ODS_FOCUS) != 0;
    let (label, brush) = match dis.ctl_id as usize {
        ID_RESTART => (
            pv_core::i18n::tr_crash_restart(),
            if pressed {
                st.brush_blurple_dark
            } else {
                st.brush_blurple
            },
        ),
        ID_COPY => (
            if st.copied {
                pv_core::i18n::tr_crash_copied()
            } else {
                pv_core::i18n::tr_crash_copy()
            },
            if pressed {
                st.brush_btn_sec_dark
            } else {
                st.brush_btn_sec
            },
        ),
        _ => (
            pv_core::i18n::tr_crash_ok(),
            if pressed {
                st.brush_btn_sec_dark
            } else {
                st.brush_btn_sec
            },
        ),
    };

    FillRect(dis.hdc, &dis.rc_item, st.brush_bg);
    let rgn = CreateRoundRectRgn(
        dis.rc_item.left,
        dis.rc_item.top,
        dis.rc_item.right + 1,
        dis.rc_item.bottom + 1,
        8,
        8,
    );
    if !rgn.is_null() {
        FillRgn(dis.hdc, rgn, brush);
        if focused {
            FrameRgn(dis.hdc, rgn, st.brush_border, 1, 1);
        }
        DeleteObject(rgn);
    } else {
        FillRect(dis.hdc, &dis.rc_item, brush);
    }

    SetBkMode(dis.hdc, TRANSPARENT);
    SetTextColor(dis.hdc, COLOR_TEXT);
    let old_font = SelectObject(dis.hdc, st.font_btn);
    let text_w = wide(label);
    let mut rc = dis.rc_item;
    DrawTextW(
        dis.hdc,
        text_w.as_ptr(),
        -1,
        &mut rc,
        DT_SINGLELINE | DT_CENTER | DT_VCENTER,
    );
    if !old_font.is_null() {
        SelectObject(dis.hdc, old_font);
    }
}

unsafe extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, w_param: Wparam, l_param: Lparam) -> Lresult {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DialogState;

    match msg {
        WM_CREATE => {
            // Pointer is set immediately after CreateWindowExW; children are created in `show`.
            0
        }
        WM_PAINT => {
            let mut ps: PaintStruct = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if let Some(st) = ptr.as_ref() {
                let bg_rect = Rect {
                    left: 0,
                    top: 0,
                    right: 680,
                    bottom: 520,
                };
                FillRect(hdc, &bg_rect, st.brush_bg);

                // Top red accent strip modeled after Discord's error dialog.
                let accent = Rect {
                    left: 0,
                    top: 0,
                    right: 680,
                    bottom: 4,
                };
                FillRect(hdc, &accent, st.brush_red);

                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, COLOR_TEXT);
                let old_font = SelectObject(hdc, st.font_title);
                let title = wide(pv_core::i18n::tr_crash_heading());
                let mut trc = Rect {
                    left: 28,
                    top: 24,
                    right: 652,
                    bottom: 58,
                };
                DrawTextW(hdc, title.as_ptr(), -1, &mut trc, DT_SINGLELINE | DT_LEFT);

                SetTextColor(hdc, COLOR_MUTED);
                SelectObject(hdc, st.font_body);
                let sub = wide(&st.subtitle);
                let mut src = Rect {
                    left: 28,
                    top: 60,
                    right: 652,
                    bottom: 100,
                };
                DrawTextW(hdc, sub.as_ptr(), -1, &mut src, DT_WORDBREAK | DT_LEFT);

                // Border frame around the crash report panel.
                let frame = Rect {
                    left: 27,
                    top: 107,
                    right: 653,
                    bottom: 413,
                };
                FillRect(hdc, &frame, st.brush_border);

                if !old_font.is_null() {
                    SelectObject(hdc, old_font);
                }
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
            if let Some(st) = ptr.as_ref() {
                let hdc = w_param as Handle;
                SetBkColor(hdc, COLOR_PANEL);
                SetTextColor(hdc, COLOR_TEXT);
                return st.brush_panel as Lresult;
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }
        WM_DRAWITEM => {
            if let Some(st) = ptr.as_ref() {
                if l_param != 0 {
                    let dis = &*(l_param as *const DrawItemStruct);
                    draw_button(st, dis);
                    return 1;
                }
            }
            0
        }
        WM_COMMAND => {
            let id = w_param & 0xFFFF;
            if let Some(st) = ptr.as_mut() {
                match id {
                    ID_RESTART => {
                        st.action = DialogAction::Restart;
                        pv_log!(
                            LogCategory::Crash,
                            LogLevel::Info,
                            "pv-inject/crash_dialog",
                            "user clicked Restart report_bytes={}",
                            st.report.len()
                        );
                        DestroyWindow(hwnd);
                        return 0;
                    }
                    ID_COPY => {
                        (st.copy_fn)(&st.report);
                        st.copied = true;
                        pv_log!(
                            LogCategory::Crash,
                            LogLevel::Info,
                            "pv-inject/crash_dialog",
                            "user clicked Copy report_bytes={}",
                            st.report.len()
                        );
                        let copy_btn = GetDlgItem(hwnd, ID_COPY as i32);
                        if !copy_btn.is_null() {
                            InvalidateRect(copy_btn, null(), 1);
                        }
                        return 0;
                    }
                    ID_OK => {
                        st.action = DialogAction::Close;
                        pv_log!(
                            LogCategory::Crash,
                            LogLevel::Info,
                            "pv-inject/crash_dialog",
                            "user clicked OK report_bytes={}",
                            st.report.len()
                        );
                        DestroyWindow(hwnd);
                        return 0;
                    }
                    _ => {}
                }
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

/// Shows the Discord-styled crash dialog and blocks until the user clicks a button.
pub fn show(subtitle: &str, report: &str, copy_fn: fn(&str)) -> DialogAction {
    pv_log!(
        LogCategory::Crash,
        LogLevel::Info,
        "pv-inject/crash_dialog",
        "showing crash dialog subtitle_len={} report_bytes={}",
        subtitle.len(),
        report.len()
    );
    unsafe {
        let h_inst = GetModuleHandleW(null());
        let class_name = wide("PhoenixVencordCrashDialog");
        let wc = WndClassExW {
            cb_size: std::mem::size_of::<WndClassExW>() as u32,
            style: 0,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: h_inst,
            h_icon: null_mut(),
            h_cursor: LoadCursorW(null_mut(), IDC_ARROW as *const u16),
            hbr_background: null_mut(),
            lpsz_menu_name: null(),
            lpsz_class_name: class_name.as_ptr(),
            h_icon_sm: null_mut(),
        };
        RegisterClassExW(&wc);

        let win_w = 696;
        let win_h = 524;
        let screen_w = GetSystemMetrics(0);
        let screen_h = GetSystemMetrics(1);
        let x = (screen_w - win_w) / 2;
        let y = (screen_h - win_h) / 2;

        let title = wide(pv_core::i18n::tr_crash_window_title());
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_APPWINDOW,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            x,
            y,
            win_w,
            win_h,
            null_mut(),
            null_mut(),
            h_inst,
            null_mut(),
        );
        if hwnd.is_null() {
            pv_log!(
                LogCategory::Crash,
                LogLevel::Error,
                "pv-inject/crash_dialog",
                "CreateWindowExW failed; closing dialog without showing"
            );
            return DialogAction::Close;
        }

        let dark_mode: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_mode as *const i32 as *const c_void,
            std::mem::size_of::<i32>() as u32,
        );

        let mut state = Box::new(DialogState::new(report.to_string(), subtitle.to_string(), copy_fn));
        let state_ptr: *mut DialogState = &mut *state;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

        // Scrollable read-only report box.
        let edit_class = wide("EDIT");
        let edit_hwnd = CreateWindowExW(
            0,
            edit_class.as_ptr(),
            null(),
            WS_CHILD | WS_VISIBLE | WS_VSCROLL | ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL,
            28,
            108,
            624,
            304,
            hwnd,
            ID_EDIT as Hmenu,
            h_inst,
            null_mut(),
        );
        if !edit_hwnd.is_null() {
            SendMessageW(edit_hwnd, WM_SETFONT, state.font_mono as Wparam, 1);
            let report_w = wide(report);
            SetWindowTextW(edit_hwnd, report_w.as_ptr());
        }

        let btn_class = wide("BUTTON");
        let btn_y = 432;
        let btn_h = 38;
        let btn_restart = CreateWindowExW(
            0,
            btn_class.as_ptr(),
            wide(pv_core::i18n::tr_crash_restart()).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
            292,
            btn_y,
            116,
            btn_h,
            hwnd,
            ID_RESTART as Hmenu,
            h_inst,
            null_mut(),
        );
        let btn_copy = CreateWindowExW(
            0,
            btn_class.as_ptr(),
            wide(pv_core::i18n::tr_crash_copy()).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
            420,
            btn_y,
            116,
            btn_h,
            hwnd,
            ID_COPY as Hmenu,
            h_inst,
            null_mut(),
        );
        let btn_ok = CreateWindowExW(
            0,
            btn_class.as_ptr(),
            wide(pv_core::i18n::tr_crash_ok()).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
            548,
            btn_y,
            104,
            btn_h,
            hwnd,
            ID_OK as Hmenu,
            h_inst,
            null_mut(),
        );
        for b in [btn_restart, btn_copy, btn_ok] {
            if !b.is_null() {
                SendMessageW(b, WM_SETFONT, state.font_btn as Wparam, 1);
            }
        }
        let _ = ID_SUBTITLE;

        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        SetForegroundWindow(hwnd);

        let mut msg: Msg = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        pv_log!(
            LogCategory::Crash,
            LogLevel::Info,
            "pv-inject/crash_dialog",
            "crash dialog closed action={:?} copied={}",
            state.action,
            state.copied
        );
        state.action
    }
}
