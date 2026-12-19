//! Native Win32 launcher window for PhoenixVencord (Portable and Installed).
//!
//! Detects its edition from the `pv-edition.txt` marker: Portable runs beside
//! its extracted folder without changing global settings; Installed lives in
//! `%LOCALAPPDATA%\PhoenixVencord`. Both can launch an existing official
//! Phoenix install at its original path or an isolated `local/` copy, and the
//! "Install (Installed)" action sets up the installed edition, shortcuts and
//! Discord's default Phoenix distribution.

use crate::{
    default_discord_dir, default_installed_dir, detect_edition, discover_phoenix_under,
    install_bundle, install_installed_edition, is_allowed_phoenix_exe, is_isolated_local_exe,
    uninstall_bundle, Edition,
};
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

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
const WM_SETFONT: u32 = 0x0030;
const WM_APP_STATUS: u32 = 0x8001;
const WM_APP_DONE: u32 = 0x8002;

const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
const WS_CLIPCHILDREN: u32 = 0x0200_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_BORDER: u32 = 0x0080_0000;

const BG_COLOR_REF: u32 = 0x00F0_F0F0; // RGB(240,240,240)
const IDC_ARROW: usize = 32512;

const BS_PUSHBUTTON: u32 = 0x0000;
const BS_DEFPUSHBUTTON: u32 = 0x0001;
const ES_LEFT: u32 = 0x0000;
const ES_AUTOHSCROLL: u32 = 0x0080;

const SW_SHOW: i32 = 5;

const ID_PHOENIX_EDIT: usize = 201;
const ID_DEST_EDIT: usize = 202;
const ID_BROWSE_BTN: usize = 203;
const ID_INSTALL_BTN: usize = 204;
const ID_LAUNCH_BTN: usize = 205;
const ID_FOLDER_BTN: usize = 206;
const ID_UNINSTALL_BTN: usize = 207;
const ID_STATUS: usize = 208;
const ID_INSTALLED_BTN: usize = 209;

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
    fn UpdateWindow(h_wnd: Hwnd) -> i32;
    fn DefWindowProcW(h_wnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
    fn GetMessageW(
        lp_msg: *mut Msg,
        h_wnd: Hwnd,
        w_msg_filter_min: u32,
        w_msg_filter_max: u32,
    ) -> i32;
    fn TranslateMessage(lp_msg: *const Msg) -> i32;
    fn DispatchMessageW(lp_msg: *const Msg) -> isize;
    fn PostMessageW(h_wnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> i32;
    fn SendMessageW(h_wnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
    fn SetWindowTextW(h_wnd: Hwnd, lp_string: *const u16) -> i32;
    fn GetWindowTextW(h_wnd: Hwnd, lp_string: *mut u16, n_max_count: i32) -> i32;
    fn PostQuitMessage(n_exit_code: i32);
    fn GetClientRect(h_wnd: Hwnd, lp_rect: *mut Rect) -> i32;
    fn FillRect(hdc: *mut c_void, lprc: *const Rect, hbr: *mut c_void) -> i32;
    fn BeginPaint(h_wnd: Hwnd, lp_paint: *mut PaintStruct) -> *mut c_void;
    fn EndPaint(h_wnd: Hwnd, lp_paint: *const PaintStruct) -> i32;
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
}

extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> Hinstance;
}

static mut PHOENIX_HWND: Hwnd = std::ptr::null_mut();
static mut DEST_HWND: Hwnd = std::ptr::null_mut();
static mut STATUS_HWND: Hwnd = std::ptr::null_mut();
static mut BG_BRUSH: *mut c_void = std::ptr::null_mut();
static WORKER_BUSY: AtomicBool = AtomicBool::new(false);

struct WorkerResult {
    status: String,
    phoenix: Option<PathBuf>,
}

fn status_slot() -> &'static Mutex<String> {
    static SLOT: OnceLock<Mutex<String>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(String::new()))
}

fn done_slot() -> &'static Mutex<Option<WorkerResult>> {
    static SLOT: OnceLock<Mutex<Option<WorkerResult>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

fn post_status(hwnd_addr: usize, text: impl Into<String>) {
    if let Ok(mut slot) = status_slot().lock() {
        *slot = text.into();
    }
    unsafe {
        PostMessageW(hwnd_addr as Hwnd, WM_APP_STATUS, 0, 0);
    }
}

fn post_done(hwnd_addr: usize, status: String, phoenix: Option<PathBuf>) {
    if let Ok(mut slot) = done_slot().lock() {
        *slot = Some(WorkerResult { status, phoenix });
    }
    unsafe {
        PostMessageW(hwnd_addr as Hwnd, WM_APP_DONE, 0, 0);
    }
}

fn spawn_worker<F>(hwnd: Hwnd, work: F)
where
    F: FnOnce(usize) -> Result<(String, Option<PathBuf>), String> + Send + 'static,
{
    if WORKER_BUSY.swap(true, Ordering::SeqCst) {
        unsafe {
            set_text(
                STATUS_HWND,
                "An install or download is already running...",
            );
        }
        return;
    }
    let hwnd_addr = hwnd as usize;
    std::thread::spawn(move || match work(hwnd_addr) {
        Ok((status, phoenix)) => post_done(hwnd_addr, status, phoenix),
        Err(e) => post_done(hwnd_addr, e, None),
    });
}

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
        String::from_utf16_lossy(&buf[..n as usize])
    }
}

fn src_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Finds isolated Phoenix copies near the current executable (for example
/// `local\phoenix-2.0.101652\Discord.exe` when the launcher lives in
/// `local\PhoenixVencord-Beta\`).
fn find_local_phoenix() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let mut dir = exe.parent()?.to_path_buf();
    for _ in 0..6 {
        for root in [dir.clone(), dir.join("local")] {
            let installs = discover_phoenix_under(&root);
            if let Some(ins) = installs.into_iter().rev().find(|i| is_isolated_local_exe(&i.exe)) {
                return Some(ins.exe);
            }
        }
        if !dir.pop() {
            break;
        }
    }
    None
}

/// Prefers the existing official Phoenix install (no re-download), then falls
/// back to an isolated local test copy.
fn find_preferred_phoenix() -> Option<PathBuf> {
    if let Some(discord_dir) = default_discord_dir() {
        let installs = discover_phoenix_under(&discord_dir);
        if let Some(ins) = installs
            .into_iter()
            .rev()
            .find(|i| is_allowed_phoenix_exe(&i.exe))
        {
            return Some(ins.exe);
        }
    }
    find_local_phoenix()
}

/// Resolves the Phoenix executable for an install action. An explicitly
/// selected path is validated; an empty field reuses an existing install or
/// isolated local copy and otherwise downloads official Phoenix automatically.
fn resolve_phoenix_from_field(
    phoenix_text: &str,
    progress: &mut dyn FnMut(&str),
) -> Result<PathBuf, String> {
    let trimmed = phoenix_text.trim();
    if !trimmed.is_empty() {
        let path = PathBuf::from(trimmed);
        if !is_allowed_phoenix_exe(&path) {
            return Err("Refused: select %LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe or a PhoenixVencord\\local\\ copy.".into());
        }
        if !path.is_file() {
            return Err(format!("Phoenix executable not found: {}", path.display()));
        }
        return Ok(path);
    }
    if let Some(discord_dir) = default_discord_dir() {
        if let Some(install) = discover_phoenix_under(&discord_dir).into_iter().rev().next() {
            return Ok(install.exe);
        }
    }
    if let Some(local) = find_local_phoenix() {
        return Ok(local);
    }
    let discord_dir = default_discord_dir()
        .ok_or("No Phoenix install found and LOCALAPPDATA is not set; select a Phoenix Discord.exe.")?;
    progress("No Phoenix install found; downloading official Discord Phoenix...");
    let (install, _) = crate::phoenix_download::ensure_or_download_phoenix(&discord_dir, progress)?;
    Ok(install.exe)
}

unsafe fn browse_phoenix(owner: Hwnd) {
    let mut file_buf = [0u16; 1024];
    let current = get_text(PHOENIX_HWND, 1020);
    if !current.is_empty() {
        let w = wide(&current);
        let n = w.len().saturating_sub(1).min(file_buf.len() - 1);
        file_buf[..n].copy_from_slice(&w[..n]);
    }
    let filter: Vec<u16> = "Phoenix Discord.exe (Discord.exe)\0Discord.exe\0All files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title = wide("Select an existing Phoenix Discord.exe or an isolated local copy");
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
        if is_allowed_phoenix_exe(Path::new(&path)) {
            set_text(PHOENIX_HWND, &path);
            set_text(
                STATUS_HWND,
                "Selected Phoenix Discord.exe (existing install or local copy). Click Install / Update.",
            );
        } else {
            set_text(
                STATUS_HWND,
                "Refused: select %LOCALAPPDATA%\\Discord\\phoenix-*\\Discord.exe or a PhoenixVencord\\local\\ copy.",
            );
        }
    }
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
            if !BG_BRUSH.is_null() {
                BG_BRUSH as isize
            } else {
                DefWindowProcW(hwnd, msg, w_param, l_param)
            }
        }
        WM_CREATE => {
            let hinst = GetModuleHandleW(std::ptr::null());
            let font: Hfont = GetStockObject(17); // DEFAULT_GUI_FONT
            let cls_btn = wide("BUTTON");
            let cls_static = wide("STATIC");
            let cls_edit = wide("EDIT");

            let lbl1 = CreateWindowExW(
                0,
                cls_static.as_ptr(),
                wide("Phoenix (Discord.exe, existing install or local copy):").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                14,
                14,
                560,
                18,
                hwnd,
                std::ptr::null_mut(),
                hinst,
                std::ptr::null_mut(),
            );
            PHOENIX_HWND = CreateWindowExW(
                0,
                cls_edit.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | ES_LEFT | ES_AUTOHSCROLL,
                14,
                34,
                486,
                24,
                hwnd,
                ID_PHOENIX_EDIT as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            let browse_btn = CreateWindowExW(
                0,
                cls_btn.as_ptr(),
                wide("Browse...").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                508,
                33,
                86,
                26,
                hwnd,
                ID_BROWSE_BTN as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );

            let lbl2 = CreateWindowExW(
                0,
                cls_static.as_ptr(),
                wide("PhoenixVencord install folder:").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                14,
                70,
                560,
                18,
                hwnd,
                std::ptr::null_mut(),
                hinst,
                std::ptr::null_mut(),
            );
            DEST_HWND = CreateWindowExW(
                0,
                cls_edit.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | ES_LEFT | ES_AUTOHSCROLL,
                14,
                90,
                580,
                24,
                hwnd,
                ID_DEST_EDIT as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );

            let install_btn = CreateWindowExW(
                0,
                cls_btn.as_ptr(),
                wide("Install / Update").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON,
                14,
                132,
                130,
                32,
                hwnd,
                ID_INSTALL_BTN as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            let launch_btn = CreateWindowExW(
                0,
                cls_btn.as_ptr(),
                wide("Launch").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                154,
                132,
                110,
                32,
                hwnd,
                ID_LAUNCH_BTN as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            let folder_btn = CreateWindowExW(
                0,
                cls_btn.as_ptr(),
                wide("Open Folder").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                274,
                132,
                110,
                32,
                hwnd,
                ID_FOLDER_BTN as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            let uninstall_btn = CreateWindowExW(
                0,
                cls_btn.as_ptr(),
                wide("Uninstall").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                394,
                132,
                110,
                32,
                hwnd,
                ID_UNINSTALL_BTN as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );
            let installed_btn = CreateWindowExW(
                0,
                cls_btn.as_ptr(),
                wide("Install (Installed)").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                14,
                170,
                160,
                30,
                hwnd,
                ID_INSTALLED_BTN as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );

            STATUS_HWND = CreateWindowExW(
                0,
                cls_static.as_ptr(),
                wide("Ready. Select an existing Phoenix install or isolated local copy.").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                14,
                212,
                584,
                56,
                hwnd,
                ID_STATUS as Hmenu,
                hinst,
                std::ptr::null_mut(),
            );

            for w in [
                lbl1,
                PHOENIX_HWND,
                browse_btn,
                lbl2,
                DEST_HWND,
                install_btn,
                launch_btn,
                folder_btn,
                uninstall_btn,
                installed_btn,
                STATUS_HWND,
            ] {
                if !w.is_null() && !font.is_null() {
                    SendMessageW(w, WM_SETFONT, font as usize, 1);
                }
            }

            let edition = detect_edition(&src_dir());
            let dest = src_dir();
            set_text(DEST_HWND, &dest.to_string_lossy());
            let auto_note = default_installed_dir()
                .map(|d| pv_shim::auto_inject_status(&d))
                .filter(|s| *s != pv_shim::AutoInjectStatus::NotInstalled)
                .map(|s| format!("\nAuto-inject (normal Discord.exe launch): {}", s.label()))
                .unwrap_or_default();
            set_text(
                STATUS_HWND,
                &format!(
                    "Edition: {}. Existing Phoenix is reused without re-downloading; if none exists, Install downloads official stable Phoenix automatically.{auto_note}",
                    edition.label()
                ),
            );
            if let Some(phoenix) = find_preferred_phoenix() {
                set_text(PHOENIX_HWND, &phoenix.to_string_lossy());
            }
            0
        }
        WM_COMMAND => {
            let id = w_param & 0xFFFF;
            match id {
                ID_BROWSE_BTN => browse_phoenix(hwnd),
                ID_INSTALL_BTN => {
                    let phoenix_text = get_text(PHOENIX_HWND, 1020);
                    let dest = PathBuf::from(get_text(DEST_HWND, 1020).trim());
                    if dest.as_os_str().is_empty() {
                        set_text(STATUS_HWND, "Choose an install folder first.");
                        return 0;
                    }
                    let src = src_dir();
                    spawn_worker(hwnd, move |hwnd_addr| {
                        let mut progress = |msg: &str| post_status(hwnd_addr, msg);
                        let phoenix = resolve_phoenix_from_field(&phoenix_text, &mut progress)?;
                        progress("Installing PhoenixVencord bundle...");
                        let files = install_bundle(&src, &dest, &phoenix)?;
                        let mut auto_note = String::new();
                        if detect_edition(&dest) == Edition::Installed {
                            if let Some(discord_dir) = default_discord_dir() {
                                progress("Installing auto-inject for normal Discord launches...");
                                let auto = pv_shim::install_auto_inject(&discord_dir, &dest)?;
                                auto_note = format!(" Auto-inject: {}.", auto.label());
                            }
                        }
                        Ok((
                            format!(
                                "Installed/updated {} files in {}.{auto_note} Click Launch. Inside the game, press Ctrl+Shift+V for settings.",
                                files.len(),
                                dest.display()
                            ),
                            Some(phoenix),
                        ))
                    });
                }
                ID_LAUNCH_BTN => {
                    let dest = PathBuf::from(get_text(DEST_HWND, 1020).trim());
                    let cmd = dest.join("Launch-PhoenixVencord.cmd");
                    if !cmd.is_file() {
                        set_text(
                            STATUS_HWND,
                            "Not installed yet. Click Install / Update first.",
                        );
                        return 0;
                    }
                    match std::process::Command::new("cmd.exe")
                        .arg("/C")
                        .arg(&cmd)
                        .current_dir(&dest)
                        .spawn()
                    {
                        Ok(child) => set_text(
                            STATUS_HWND,
                            &format!(
                                "Launched Phoenix (pid {}). In-game settings: Ctrl+Shift+V.",
                                child.id()
                            ),
                        ),
                        Err(e) => set_text(STATUS_HWND, &format!("Launch failed: {e}")),
                    }
                }
                ID_FOLDER_BTN => {
                    let dest = PathBuf::from(get_text(DEST_HWND, 1020).trim());
                    if dest.is_dir() {
                        let _ = std::process::Command::new("explorer.exe")
                            .arg(&dest)
                            .spawn();
                    } else {
                        set_text(STATUS_HWND, "Install folder does not exist yet.");
                    }
                }
                ID_UNINSTALL_BTN => {
                    let dest = PathBuf::from(get_text(DEST_HWND, 1020).trim());
                    match uninstall_bundle(&dest) {
                        Ok(n) => set_text(
                            STATUS_HWND,
                            &format!(
                                "Removed {n} PhoenixVencord files (Phoenix install, config.toml, and official Discord.exe preserved/restored)."
                            ),
                        ),
                        Err(e) => set_text(STATUS_HWND, &format!("Uninstall failed: {e}")),
                    }
                }
                ID_INSTALLED_BTN => {
                    let phoenix_text = get_text(PHOENIX_HWND, 1020);
                    let Some(dest) = default_installed_dir() else {
                        set_text(STATUS_HWND, "LOCALAPPDATA is not set.");
                        return 0;
                    };
                    let src = src_dir();
                    let discord_dir = default_discord_dir();
                    spawn_worker(hwnd, move |hwnd_addr| {
                        let mut progress = |msg: &str| post_status(hwnd_addr, msg);
                        let phoenix = resolve_phoenix_from_field(&phoenix_text, &mut progress)?;
                        progress("Setting up PhoenixVencord Installed edition...");
                        let outcome = install_installed_edition(
                            &src,
                            &dest,
                            &phoenix,
                            discord_dir.as_deref(),
                            true,
                        )?;
                        let auto_note = outcome
                            .auto_inject
                            .as_ref()
                            .map(|a| format!(" Auto-inject: {}.", a.label()))
                            .unwrap_or_default();
                        Ok((
                            format!(
                                "Installed edition ready in {}. Discord default Phoenix: {}.{auto_note}",
                                outcome.dest_dir.display(),
                                if outcome.default_changed {
                                    "updated"
                                } else {
                                    "already set"
                                }
                            ),
                            Some(phoenix),
                        ))
                    });
                }
                _ => {}
            }
            0
        }
        WM_APP_STATUS => {
            if let Ok(slot) = status_slot().lock() {
                if !slot.is_empty() {
                    set_text(STATUS_HWND, &slot);
                }
            }
            0
        }
        WM_APP_DONE => {
            let result = done_slot().lock().ok().and_then(|mut slot| slot.take());
            if let Some(result) = result {
                set_text(STATUS_HWND, &result.status);
                if let Some(phoenix) = result.phoenix {
                    set_text(PHOENIX_HWND, &phoenix.to_string_lossy());
                }
            }
            WORKER_BUSY.store(false, Ordering::SeqCst);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

pub fn run_gui() {
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        if BG_BRUSH.is_null() {
            BG_BRUSH = CreateSolidBrush(BG_COLOR_REF);
        }
        let cls = wide("PhoenixVencordLauncher");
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
        let title = wide("PhoenixVencord Launcher");
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            120,
            120,
            640,
            340,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null_mut(),
        );
        if hwnd.is_null() {
            eprintln!("failed to create launcher window");
            return;
        }
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        let mut msg = std::mem::zeroed::<Msg>();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
