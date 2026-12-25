//! Win32 FFI bindings, constants, and clipboard/shell helpers for the launcher GUI.

use std::ffi::c_void;

pub(super) type Hwnd = *mut c_void;
pub(super) type Hinstance = *mut c_void;
pub(super) type Hdc = *mut c_void;
pub(super) type Hbitmap = *mut c_void;

pub(super) const WM_CREATE: u32 = 0x0001;
pub(super) const WM_DESTROY: u32 = 0x0002;
pub(super) const WM_SIZE: u32 = 0x0005;
pub(super) const WM_PAINT: u32 = 0x000F;
pub(super) const WM_ERASEBKGND: u32 = 0x0014;
pub(super) const WM_CLOSE: u32 = 0x0010;
pub(super) const WM_TIMER: u32 = 0x0113;
pub(super) const WM_MOUSEMOVE: u32 = 0x0200;
pub(super) const WM_LBUTTONDOWN: u32 = 0x0201;
pub(super) const WM_MOUSEWHEEL: u32 = 0x020A;
pub(super) const WM_MOUSELEAVE: u32 = 0x02A3;
pub(super) const WM_DROPFILES: u32 = 0x0233;
pub(super) const WM_SETICON: u32 = 0x0080;
pub(super) const WM_APP_WORKER_STATUS: u32 = 0x8001;
pub(super) const WM_APP_WORKER_DONE: u32 = 0x8002;

pub(super) const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
pub(super) const WS_CLIPCHILDREN: u32 = 0x0200_0000;
pub(super) const SW_SHOW: i32 = 5;
pub(super) const IDC_ARROW: usize = 32512;
pub(super) const IDC_HAND: usize = 32649;
pub(super) const TIMER_SPINNER_ID: usize = 1;
pub(super) const TME_LEAVE: u32 = 0x0000_0002;

pub(super) const CF_UNICODETEXT: u32 = 13;
pub(super) const GMEM_MOVEABLE: u32 = 0x0002;
pub(super) const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
pub(super) const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
pub(super) const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
pub(super) const OFN_EXPLORER: u32 = 0x0008_0000;

pub(super) const WINDOW_W: i32 = 900;
pub(super) const WINDOW_H: i32 = 640;

#[repr(C)]
pub(super) struct WndClassExW {
    pub(super) cb_size: u32,
    pub(super) style: u32,
    pub(super) lpfn_wnd_proc: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>,
    pub(super) cb_cls_extra: i32,
    pub(super) cb_wnd_extra: i32,
    pub(super) h_instance: Hinstance,
    pub(super) h_icon: *mut c_void,
    pub(super) h_cursor: *mut c_void,
    pub(super) h_br_background: *mut c_void,
    pub(super) lpsz_menu_name: *const u16,
    pub(super) lpsz_class_name: *const u16,
    pub(super) h_icon_sm: *mut c_void,
}

#[repr(C)]
pub(super) struct Msg {
    pub(super) hwnd: Hwnd,
    pub(super) message: u32,
    pub(super) w_param: usize,
    pub(super) l_param: isize,
    pub(super) time: u32,
    pub(super) pt_x: i32,
    pub(super) pt_y: i32,
}

#[repr(C)]
pub(super) struct Rect {
    pub(super) left: i32,
    pub(super) top: i32,
    pub(super) right: i32,
    pub(super) bottom: i32,
}

#[repr(C)]
pub(super) struct PaintStruct {
    pub(super) hdc: Hdc,
    pub(super) f_erase: i32,
    pub(super) rc_paint: Rect,
    pub(super) f_restore: i32,
    pub(super) f_inc_update: i32,
    pub(super) rgb_reserved: [u8; 32],
}

#[repr(C)]
pub(super) struct TrackMouseEvent {
    pub(super) cb_size: u32,
    pub(super) dw_flags: u32,
    pub(super) hwnd_track: Hwnd,
    pub(super) dw_hover_time: u32,
}

#[repr(C)]
pub(super) struct OpenFileNameW {
    pub(super) l_struct_size: u32,
    pub(super) hwnd_owner: Hwnd,
    pub(super) h_instance: Hinstance,
    pub(super) lpstr_filter: *const u16,
    pub(super) lpstr_custom_filter: *mut u16,
    pub(super) n_max_cust_filter: u32,
    pub(super) n_filter_index: u32,
    pub(super) lpstr_file: *mut u16,
    pub(super) n_max_file: u32,
    pub(super) lpstr_file_title: *mut u16,
    pub(super) n_max_file_title: u32,
    pub(super) lpstr_initial_dir: *const u16,
    pub(super) lpstr_title: *const u16,
    pub(super) flags: u32,
    pub(super) n_file_offset: u16,
    pub(super) n_file_extension: u16,
    pub(super) lpstr_def_ext: *const u16,
    pub(super) l_cust_data: isize,
    pub(super) lpfn_hook: *mut c_void,
    pub(super) lp_template_name: *const u16,
    pub(super) pv_reserved: *mut c_void,
    pub(super) dw_reserved: u32,
    pub(super) flags_ex: u32,
}

#[link(name = "user32")]
extern "system" {
    pub(super) fn RegisterClassExW(lpwcx: *const WndClassExW) -> u16;
    pub(super) fn CreateWindowExW(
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
        h_instance: Hinstance,
        lp_param: *mut c_void,
    ) -> Hwnd;
    pub(super) fn ShowWindow(h_wnd: Hwnd, n_cmd_show: i32) -> i32;
    pub(super) fn UpdateWindow(h_wnd: Hwnd) -> i32;
    pub(super) fn DefWindowProcW(h_wnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
    pub(super) fn GetMessageW(lp_msg: *mut Msg, h_wnd: Hwnd, min: u32, max: u32) -> i32;
    pub(super) fn TranslateMessage(lp_msg: *const Msg) -> i32;
    pub(super) fn DispatchMessageW(lp_msg: *const Msg) -> isize;
    pub(super) fn PostMessageW(h_wnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> i32;
    pub(super) fn SendMessageW(h_wnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
    pub(super) fn PostQuitMessage(n_exit_code: i32);
    pub(super) fn GetClientRect(h_wnd: Hwnd, lp_rect: *mut Rect) -> i32;
    pub(super) fn InvalidateRect(h_wnd: Hwnd, lp_rect: *const Rect, b_erase: i32) -> i32;
    pub(super) fn BeginPaint(h_wnd: Hwnd, lp_paint: *mut PaintStruct) -> Hdc;
    pub(super) fn EndPaint(h_wnd: Hwnd, lp_paint: *const PaintStruct) -> i32;
    pub(super) fn LoadCursorW(h_instance: Hinstance, lp_cursor_name: *const u16) -> *mut c_void;
    pub(super) fn SetCursor(h_cursor: *mut c_void) -> *mut c_void;
    pub(super) fn LoadIconW(h_instance: Hinstance, lp_icon_name: *const u16) -> *mut c_void;
    pub(super) fn SetTimer(h_wnd: Hwnd, id: usize, elapse: u32, func: *const c_void) -> usize;
    pub(super) fn KillTimer(h_wnd: Hwnd, id: usize) -> i32;
    pub(super) fn TrackMouseEvent(lp_event_track: *mut TrackMouseEvent) -> i32;
    pub(super) fn OpenClipboard(h_wnd_new_owner: Hwnd) -> i32;
    pub(super) fn CloseClipboard() -> i32;
    pub(super) fn EmptyClipboard() -> i32;
    pub(super) fn SetClipboardData(u_format: u32, h_mem: *mut c_void) -> *mut c_void;
    pub(super) fn GetDpiForWindow(hwnd: Hwnd) -> u32;
    pub(super) fn GetSystemMetrics(n_index: i32) -> i32;
    pub(super) fn SetWindowTextW(hwnd: Hwnd, lp_string: *const u16) -> i32;
    pub(super) fn DestroyWindow(hwnd: Hwnd) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub(super) fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
    pub(super) fn DeleteDC(hdc: Hdc) -> i32;
    pub(super) fn CreateCompatibleBitmap(hdc: Hdc, w: i32, h: i32) -> Hbitmap;
    pub(super) fn SelectObject(hdc: Hdc, obj: *mut c_void) -> *mut c_void;
    pub(super) fn DeleteObject(obj: *mut c_void) -> i32;
    pub(super) fn BitBlt(
        hdc_dest: Hdc,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdc_src: Hdc,
        x1: i32,
        y1: i32,
        rop: u32,
    ) -> i32;
}

#[link(name = "comdlg32")]
extern "system" {
    pub(super) fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
}

#[repr(C)]
pub(super) struct BrowseInfoW {
    pub(super) hwnd_owner: Hwnd,
    pub(super) pidl_root: *mut c_void,
    pub(super) psz_display_name: *mut u16,
    pub(super) lpsz_title: *const u16,
    pub(super) ul_flags: u32,
    pub(super) lpfn: *mut c_void,
    pub(super) l_param: isize,
    pub(super) i_image: i32,
}

pub(super) const BIF_RETURNONLYFSDIRS: u32 = 0x0000_0001;
pub(super) const BIF_NEWDIALOGSTYLE: u32 = 0x0000_0040;
pub(super) const BIF_EDITBOX: u32 = 0x0000_0010;

#[link(name = "shell32")]
extern "system" {
    pub(super) fn DragAcceptFiles(hwnd: Hwnd, f_accept: i32);
    pub(super) fn DragQueryFileW(hdrop: *mut c_void, i_file: u32, lpsz_file: *mut u16, cch: u32) -> u32;
    pub(super) fn DragFinish(hdrop: *mut c_void);
    pub(super) fn SHBrowseForFolderW(lpbi: *mut BrowseInfoW) -> *mut c_void;
    pub(super) fn SHGetPathFromIDListW(pidl: *mut c_void, psz_path: *mut u16) -> i32;
    pub(super) fn ShellExecuteW(
        hwnd: Hwnd,
        lp_operation: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show_cmd: i32,
    ) -> isize;
}

#[link(name = "ole32")]
extern "system" {
    pub(super) fn CoTaskMemFree(pv: *mut c_void);
}

#[link(name = "kernel32")]
extern "system" {
    pub(super) fn GetModuleHandleW(lp_module_name: *const u16) -> Hinstance;
    pub(super) fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> *mut c_void;
    pub(super) fn GlobalLock(h_mem: *mut c_void) -> *mut c_void;
    pub(super) fn GlobalUnlock(h_mem: *mut c_void) -> i32;
}

pub(super) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub(super) fn copy_to_clipboard(hwnd: Hwnd, text: &str) {
    let utf16 = wide(text);
    let bytes = utf16.len() * 2;
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return;
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if !hmem.is_null() {
            let ptr = GlobalLock(hmem) as *mut u16;
            if !ptr.is_null() {
                std::ptr::copy_nonoverlapping(utf16.as_ptr(), ptr, utf16.len());
                GlobalUnlock(hmem);
                SetClipboardData(CF_UNICODETEXT, hmem);
            }
        }
        CloseClipboard();
    }
}

pub(super) fn open_url_or_path(target: &str) {
    let op = wide("open");
    let file = wide(target);
    unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOW,
        );
    }
}

