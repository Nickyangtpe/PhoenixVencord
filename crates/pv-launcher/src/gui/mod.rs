//! Native Win32 + GDI+ Installer GUI for PhoenixVencord.
//!
//! Visually translated from `Vencord/Installer/gui/` (GPL-3.0, Copyright (c) 2023
//! Vendicated and Vencord contributors):
//! - Gruvbox Material light/dark palette + System/Light/Dark switcher
//! - Embedded Inter Regular / SemiBold fonts
//! - Header with icon, title, installer metadata & theme switcher
//! - Collapsible download warning banner
//! - Discord Phoenix install list with selection bar, status indicator, Running dot,
//!   Add custom install / Refresh buttons, and drag-and-drop folder support
//! - Action bar (Install / Repair / Update / Uninstall / Launch)
//! - Progress spinner panel with expandable details log
//! - Footer links, data folder shortcut, and Installs / Logs tab switcher
//! - Session Logs view with copy button and modal error/info dialogs

mod gfx;
mod i18n;
mod log_store;
mod theme;

use crate::discovery::{
    discover_isolated_under, discover_official_discord_roots, normalize_discord_root,
};
use crate::{
    check_bundle_status, clear_hidden_paths, create_isolated_copy, create_isolated_standalone,
    default_discord_dir, default_installed_dir, delete_isolated_copy, discover_phoenix_under,
    install_bundle, install_installed_edition, is_allowed_phoenix_exe, is_dir_empty,
    is_isolated_local_exe, load_custom_paths, load_hidden_paths, load_registered_isolated_paths,
    remove_custom_path, remove_hidden_path, repair_installed_edition, repair_isolated_bundle,
    resolve_isolated_root, restore_non_phoenix_default, save_custom_path, save_hidden_path,
    uninstall_bundle, BundleStatus, ISOLATED_MARKER,
};
use gfx::{Canvas, GdiPlus, RectF, ALIGN_CENTER, ALIGN_FAR, ALIGN_NEAR};
use i18n::Lang;
use log_store::LogLevel;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use theme::{Palette, ThemeSource};

static INTER_REGULAR: &[u8] = include_bytes!("../../../../resources/installer/fonts/Inter-Regular.ttf");
static INTER_SEMIBOLD: &[u8] = include_bytes!("../../../../resources/installer/fonts/Inter-SemiBold.ttf");
static ICON_BGRA: &[u8] = include_bytes!("../../../../resources/installer/icon.bgra");
static DISCORD_BGRA: &[u8] = include_bytes!("../../../../resources/installer/discord.bgra");

type Hwnd = *mut c_void;
type Hinstance = *mut c_void;
type Hdc = *mut c_void;
type Hbitmap = *mut c_void;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_CLOSE: u32 = 0x0010;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_DROPFILES: u32 = 0x0233;
const WM_SETICON: u32 = 0x0080;
const WM_APP_WORKER_STATUS: u32 = 0x8001;
const WM_APP_WORKER_DONE: u32 = 0x8002;

const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
const WS_CLIPCHILDREN: u32 = 0x0200_0000;
const SW_SHOW: i32 = 5;
const IDC_ARROW: usize = 32512;
const IDC_HAND: usize = 32649;
const TIMER_SPINNER_ID: usize = 1;
const TME_LEAVE: u32 = 0x0000_0002;

const CF_UNICODETEXT: u32 = 13;
const GMEM_MOVEABLE: u32 = 0x0002;
const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
const OFN_EXPLORER: u32 = 0x0008_0000;

const WINDOW_W: i32 = 900;
const WINDOW_H: i32 = 640;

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
    hdc: Hdc,
    f_erase: i32,
    rc_paint: Rect,
    f_restore: i32,
    f_inc_update: i32,
    rgb_reserved: [u8; 32],
}

#[repr(C)]
struct TrackMouseEvent {
    cb_size: u32,
    dw_flags: u32,
    hwnd_track: Hwnd,
    dw_hover_time: u32,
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
        h_menu: *mut c_void,
        h_instance: Hinstance,
        lp_param: *mut c_void,
    ) -> Hwnd;
    fn ShowWindow(h_wnd: Hwnd, n_cmd_show: i32) -> i32;
    fn UpdateWindow(h_wnd: Hwnd) -> i32;
    fn DefWindowProcW(h_wnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
    fn GetMessageW(lp_msg: *mut Msg, h_wnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(lp_msg: *const Msg) -> i32;
    fn DispatchMessageW(lp_msg: *const Msg) -> isize;
    fn PostMessageW(h_wnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> i32;
    fn SendMessageW(h_wnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
    fn PostQuitMessage(n_exit_code: i32);
    fn GetClientRect(h_wnd: Hwnd, lp_rect: *mut Rect) -> i32;
    fn InvalidateRect(h_wnd: Hwnd, lp_rect: *const Rect, b_erase: i32) -> i32;
    fn BeginPaint(h_wnd: Hwnd, lp_paint: *mut PaintStruct) -> Hdc;
    fn EndPaint(h_wnd: Hwnd, lp_paint: *const PaintStruct) -> i32;
    fn LoadCursorW(h_instance: Hinstance, lp_cursor_name: *const u16) -> *mut c_void;
    fn SetCursor(h_cursor: *mut c_void) -> *mut c_void;
    fn LoadIconW(h_instance: Hinstance, lp_icon_name: *const u16) -> *mut c_void;
    fn SetTimer(h_wnd: Hwnd, id: usize, elapse: u32, func: *const c_void) -> usize;
    fn KillTimer(h_wnd: Hwnd, id: usize) -> i32;
    fn TrackMouseEvent(lp_event_track: *mut TrackMouseEvent) -> i32;
    fn OpenClipboard(h_wnd_new_owner: Hwnd) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(u_format: u32, h_mem: *mut c_void) -> *mut c_void;
    fn GetDpiForWindow(hwnd: Hwnd) -> u32;
    fn GetSystemMetrics(n_index: i32) -> i32;
    fn SetWindowTextW(hwnd: Hwnd, lp_string: *const u16) -> i32;
    fn DestroyWindow(hwnd: Hwnd) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
    fn DeleteDC(hdc: Hdc) -> i32;
    fn CreateCompatibleBitmap(hdc: Hdc, w: i32, h: i32) -> Hbitmap;
    fn SelectObject(hdc: Hdc, obj: *mut c_void) -> *mut c_void;
    fn DeleteObject(obj: *mut c_void) -> i32;
    fn BitBlt(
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
    fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
}

#[repr(C)]
struct BrowseInfoW {
    hwnd_owner: Hwnd,
    pidl_root: *mut c_void,
    psz_display_name: *mut u16,
    lpsz_title: *const u16,
    ul_flags: u32,
    lpfn: *mut c_void,
    l_param: isize,
    i_image: i32,
}

const BIF_RETURNONLYFSDIRS: u32 = 0x0000_0001;
const BIF_NEWDIALOGSTYLE: u32 = 0x0000_0040;
const BIF_EDITBOX: u32 = 0x0000_0010;

#[link(name = "shell32")]
extern "system" {
    fn DragAcceptFiles(hwnd: Hwnd, f_accept: i32);
    fn DragQueryFileW(hdrop: *mut c_void, i_file: u32, lpsz_file: *mut u16, cch: u32) -> u32;
    fn DragFinish(hdrop: *mut c_void);
    fn SHBrowseForFolderW(lpbi: *mut BrowseInfoW) -> *mut c_void;
    fn SHGetPathFromIDListW(pidl: *mut c_void, psz_path: *mut u16) -> i32;
    fn ShellExecuteW(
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
    fn CoTaskMemFree(pv: *mut c_void);
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> Hinstance;
    fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> *mut c_void;
    fn GlobalLock(h_mem: *mut c_void) -> *mut c_void;
    fn GlobalUnlock(h_mem: *mut c_void) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn copy_to_clipboard(hwnd: Hwnd, text: &str) {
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

fn open_url_or_path(target: &str) {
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

fn src_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

#[derive(Debug, Clone)]
struct InstallEntry {
    name: String,
    exe: PathBuf,
    is_local: bool,
    is_installed: bool,
    bundle_status: BundleStatus,
    is_running: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BundleOpMode {
    Install,
    Update,
    Repair,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum HitId {
    ThemeSwitcher,
    LangSwitcher,
    LangOption(Lang),
    NoticeToggle,
    AddCustom,
    Refresh,
    InstallRow(usize),
    InstallRemove(usize),
    ActionPrimary,
    ActionUpdate,
    ActionRepair,
    ActionUninstall,
    ActionCreateIsolated,
    ActionDeleteIsolated,
    ActionLaunch,
    FooterRepo,
    FooterSupport,
    FooterDataDir,
    TabInstalls,
    TabLogs,
    LogCopy,
    OpDetailsToggle,
    DialogOk,
    DialogConfirmClose,
    DialogUninstallRestore,
    DialogUninstallKeepPhoenix,
    DialogCreateIsoDefault,
    DialogCreateIsoCustom,
    DialogDeleteIsolatedConfirm,
    DialogPickScanned(usize),
    DialogBrowseManual,
    DialogShowHidden,
    DialogCancel,
    DialogCopyError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingOp {
    Install(BundleOpMode),
    Uninstall { restore_non_phoenix: bool },
    DeleteIsolated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DialogKind {
    Info,
    ConfirmCloseDiscord,
    ConfirmRestoreNonPhoenix,
    ConfirmCreateIsolated,
    ConfirmDeleteIsolated,
    PickInstallPath,
}

#[derive(Clone)]
struct ScannedCandidate {
    name: String,
    exe: PathBuf,
}

struct HitBox {
    id: HitId,
    rect: RectF,
}

#[derive(Clone)]
struct DialogState {
    title: String,
    message: String,
    details: String,
    is_error: bool,
    is_success: bool,
    kind: DialogKind,
    pending_op: Option<PendingOp>,
}

struct WorkerOutcome {
    stage: String,
    result: Result<String, String>,
}

fn worker_status_slot() -> &'static Mutex<String> {
    static SLOT: OnceLock<Mutex<String>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(String::new()))
}

fn worker_done_slot() -> &'static Mutex<Option<WorkerOutcome>> {
    static SLOT: OnceLock<Mutex<Option<WorkerOutcome>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

struct AppState {
    gdi: Option<GdiPlus>,
    lang: Lang,
    lang_menu_open: bool,
    theme_source: ThemeSource,
    active_tab: usize, // 0 = Installs, 1 = Logs
    notice_open: bool,
    op_details_open: bool,
    op_stage: Option<String>,
    op_log_start: usize,
    spinner_angle: f32,
    installs: Vec<InstallEntry>,
    scanned_candidates: Vec<ScannedCandidate>,
    custom_paths: Vec<PathBuf>,
    hidden_paths: Vec<PathBuf>,
    selected: usize,
    scroll_y: f32,
    log_scroll_y: f32,
    hovered: Option<HitId>,
    mouse_x: f32,
    mouse_y: f32,
    tracking_leave: bool,
    hits: Vec<HitBox>,
    dialog: Option<DialogState>,
    toast: Option<(String, u32)>,
    width: f32,
    height: f32,
    scale: f32,
}

static mut APP_PTR: *mut AppState = std::ptr::null_mut();

fn discover_local_installs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut push_iso = |ins_exe: PathBuf| {
        if is_isolated_local_exe(&ins_exe) && !out.contains(&ins_exe) {
            out.push(ins_exe);
        }
    };

    // 1. Scan %LOCALAPPDATA%\PhoenixVencord\isolated\ (default isolated copies)
    if let Some(installed_root) = default_installed_dir() {
        let iso_root = installed_root.join("isolated");
        for ins in discover_isolated_under(&iso_root) {
            push_iso(ins.exe);
        }
    }
    // 2. Scan user-chosen custom isolated folders recorded in isolated-paths.txt
    for root in load_registered_isolated_paths() {
        for ins in discover_isolated_under(&root) {
            push_iso(ins.exe);
        }
    }
    // 3. Scan current working directory and nearby PhoenixVencord\local\ workspaces
    if let Ok(cwd) = std::env::current_dir() {
        for root in [cwd.clone(), cwd.join("local")] {
            for ins in discover_isolated_under(&root) {
                push_iso(ins.exe);
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(mut dir) = exe.parent().map(Path::to_path_buf) {
            for _ in 0..5 {
                for root in [dir.clone(), dir.join("local")] {
                    for ins in discover_isolated_under(&root) {
                        push_iso(ins.exe);
                    }
                }
                if !dir.pop() {
                    break;
                }
            }
        }
    }
    // 4. Scan top-level marked (.pv-isolated) folders under Desktop / Downloads
    if let Some(home) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        for parent in [
            home.join("Desktop"),
            home.join("OneDrive").join("Desktop"),
            home.join("Downloads"),
        ] {
            if let Ok(entries) = std::fs::read_dir(&parent) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() && p.join(ISOLATED_MARKER).is_file() {
                        for ins in discover_isolated_under(&p) {
                            push_iso(ins.exe);
                        }
                    }
                }
            }
        }
    }
    out
}

fn stop_running_discord_exes() -> Result<usize, String> {
    #[cfg(windows)]
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        "$p = @(Get-Process -Name Discord* -ErrorAction SilentlyContinue); $n = $p.Count; if ($n -gt 0) { $p | Stop-Process -Force -ErrorAction SilentlyContinue }; Write-Output $n",
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .output()
        .map_err(|e| Lang::detect().close_discord_error(&e.to_string()))?;
    let count = String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<usize>()
        .unwrap_or(0);
    // Give Windows a brief moment to release file locks on Discord.exe / pv_loader.dll.
    std::thread::sleep(std::time::Duration::from_millis(500));
    Ok(count)
}

fn query_running_exes() -> Vec<String> {
    #[cfg(windows)]
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        "Get-Process -Name Discord* -ErrorAction SilentlyContinue | Where-Object { $_.Path } | ForEach-Object { $_.Path.ToLowerInvariant() }",
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let Ok(out) = cmd.output() else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

impl AppState {
    fn new() -> Self {
        let lang = Lang::detect();
        let gdi = GdiPlus::init(lang, INTER_REGULAR, INTER_SEMIBOLD, ICON_BGRA, DISCORD_BGRA);
        let mut s = Self {
            gdi,
            lang,
            lang_menu_open: false,
            theme_source: ThemeSource::Dark,
            active_tab: 0,
            notice_open: false,
            op_details_open: false,
            op_stage: None,
            op_log_start: 0,
            spinner_angle: 0.0,
            installs: Vec::new(),
            scanned_candidates: Vec::new(),
            custom_paths: load_custom_paths(),
            hidden_paths: load_hidden_paths(),
            selected: 0,
            scroll_y: 0.0,
            log_scroll_y: 0.0,
            hovered: None,
            mouse_x: -1.0,
            mouse_y: -1.0,
            tracking_leave: false,
            hits: Vec::new(),
            dialog: None,
            toast: None,
            width: WINDOW_W as f32,
            height: WINDOW_H as f32,
            scale: 1.0,
        };
        log_store::push(LogLevel::Info, "app", lang.log_started(lang.code()));
        s.refresh_installs();
        s
    }

    fn palette(&self) -> Palette {
        Palette::for_source(self.theme_source)
    }

    fn busy(&self) -> bool {
        self.op_stage.is_some()
    }

    fn refresh_installs(&mut self) {
        let prev_exe = self.installs.get(self.selected).map(|i| i.exe.clone());
        let src = src_dir();
        let dest = default_installed_dir();
        let running = query_running_exes();

        let mut entries = Vec::new();
        let mut scanned = Vec::new();
        let mut seen = Vec::<String>::new();
        let lang = self.lang;
        let hidden = self.hidden_paths.clone();
        let mut push_entry = |exe: PathBuf, version: String, is_local: bool, root_override: Option<PathBuf>| {
            let key = exe.to_string_lossy().to_ascii_lowercase();
            if seen.contains(&key) {
                return;
            }
            seen.push(key.clone());
            let name = lang.install_display_name(&version, is_local);
            scanned.push(ScannedCandidate {
                name: name.clone(),
                exe: exe.clone(),
            });
            if hidden
                .iter()
                .any(|h| h.to_string_lossy().to_ascii_lowercase() == key)
            {
                return;
            }
            let bundle_status = if is_local {
                resolve_isolated_root(&exe)
                    .map(|r| check_bundle_status(&src, &r.join("pv-bundle"), None, true))
                    .unwrap_or(BundleStatus::NotInstalled)
            } else {
                let d_dir = root_override.or_else(|| normalize_discord_root(&exe));
                dest.as_deref()
                    .map(|d| check_bundle_status(&src, d, d_dir.as_deref(), false))
                    .unwrap_or(BundleStatus::NotInstalled)
            };
            let is_installed = !matches!(bundle_status, BundleStatus::NotInstalled);
            let is_running = running.iter().any(|r| r == &key);
            entries.push(InstallEntry {
                name,
                exe,
                is_local,
                is_installed,
                bundle_status,
                is_running,
            });
        };

        let mut official_roots = discover_official_discord_roots();
        for run_exe in &running {
            if let Some(root) = normalize_discord_root(Path::new(run_exe)) {
                if root.is_dir()
                    && !official_roots
                        .iter()
                        .any(|r| r.to_string_lossy().eq_ignore_ascii_case(&root.to_string_lossy()))
                {
                    official_roots.push(root);
                }
            }
        }
        for discord_dir in official_roots {
            for ins in discover_phoenix_under(&discord_dir).into_iter().rev() {
                if is_allowed_phoenix_exe(&ins.exe) {
                    let is_local = is_isolated_local_exe(&ins.exe);
                    push_entry(ins.exe, ins.version, is_local, Some(discord_dir.clone()));
                }
            }
        }
        for local_exe in discover_local_installs() {
            let ver = local_exe
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or(lang.fallback_version_local())
                .trim_start_matches("phoenix-")
                .to_string();
            push_entry(local_exe, ver, true, None);
        }
        for custom in self.custom_paths.clone() {
            let ver = custom
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or(lang.fallback_version_custom())
                .trim_start_matches("phoenix-")
                .to_string();
            let is_local = is_isolated_local_exe(&custom);
            push_entry(custom, ver, is_local, None);
        }

        let count = entries.len();
        self.installs = entries;
        self.scanned_candidates = scanned;
        if let Some(prev) = prev_exe {
            if let Some(idx) = self.installs.iter().position(|e| e.exe == prev) {
                self.selected = idx;
            } else {
                self.selected = 0;
            }
        } else {
            self.selected = 0;
        }
        log_store::push(
            LogLevel::Info,
            "scan",
            self.lang.log_found_installs(count),
        );
    }

    fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), 120));
    }

    fn any_discord_running(&self) -> bool {
        self.installs.iter().any(|e| e.is_running) || !query_running_exes().is_empty()
    }

    fn request_install(&mut self, hwnd: Hwnd, mode: BundleOpMode) {
        if self.busy() {
            return;
        }
        if self.any_discord_running() {
            self.dialog = Some(DialogState {
                title: self.lang.dlg_close_discord_title().into(),
                message: self.lang.dlg_close_discord_install_msg().into(),
                details: String::new(),
                is_error: false,
                is_success: false,
                kind: DialogKind::ConfirmCloseDiscord,
                pending_op: Some(PendingOp::Install(mode)),
            });
            return;
        }
        self.start_install(hwnd, mode);
    }

    fn request_uninstall(&mut self, _hwnd: Hwnd) {
        if self.busy() {
            return;
        }
        self.dialog = Some(DialogState {
            title: self.lang.dlg_restore_title().into(),
            message: self.lang.dlg_restore_msg().into(),
            details: String::new(),
            is_error: false,
            is_success: false,
            kind: DialogKind::ConfirmRestoreNonPhoenix,
            pending_op: None,
        });
    }

    fn proceed_uninstall(&mut self, hwnd: Hwnd, restore_non_phoenix: bool) {
        if self.any_discord_running() {
            self.dialog = Some(DialogState {
                title: self.lang.dlg_close_discord_title().into(),
                message: self.lang.dlg_close_discord_uninstall_msg().into(),
                details: String::new(),
                is_error: false,
                is_success: false,
                kind: DialogKind::ConfirmCloseDiscord,
                pending_op: Some(PendingOp::Uninstall { restore_non_phoenix }),
            });
            return;
        }
        self.start_uninstall(hwnd, restore_non_phoenix);
    }

    fn start_install(&mut self, hwnd: Hwnd, mode: BundleOpMode) {
        if self.busy() {
            return;
        }
        let Some(entry) = self.installs.get(self.selected).cloned() else {
            self.dialog = Some(DialogState {
                title: self.lang.err_no_install_title().into(),
                message: self.lang.err_no_install_msg().into(),
                details: String::new(),
                is_error: true,
                is_success: false,
                kind: DialogKind::Info,
                pending_op: None,
            });
            return;
        };
        let target_dest = if entry.is_local {
            resolve_isolated_root(&entry.exe)
                .map(|r| r.join("pv-bundle"))
                .or_else(default_installed_dir)
        } else {
            default_installed_dir()
        };
        let Some(dest) = target_dest else {
            self.dialog = Some(DialogState {
                title: self.lang.err_env_title().into(),
                message: self.lang.err_localappdata_missing().into(),
                details: String::new(),
                is_error: true,
                is_success: false,
                kind: DialogKind::Info,
                pending_op: None,
            });
            return;
        };
        let src = src_dir();
        let discord_dir = if entry.is_local {
            None
        } else {
            normalize_discord_root(&entry.exe).or_else(default_discord_dir)
        };
        let lang = self.lang;
        let stage = match mode {
            BundleOpMode::Install => lang.stage_installing().to_string(),
            BundleOpMode::Update => lang.stage_updating().to_string(),
            BundleOpMode::Repair => lang.stage_repairing().to_string(),
        };
        self.op_log_start = log_store::last_id();
        self.op_stage = Some(stage.clone());
        self.op_details_open = false;
        log_store::push(LogLevel::Info, "install", lang.log_starting(&stage));
        let hwnd_addr = hwnd as usize;
        unsafe { SetTimer(hwnd, TIMER_SPINNER_ID, 33, std::ptr::null()) };
        std::thread::spawn(move || {
            let report = |msg: &str| {
                log_store::push(LogLevel::Info, "install", msg.to_string());
                if let Ok(mut slot) = worker_status_slot().lock() {
                    *slot = msg.to_string();
                }
                unsafe { PostMessageW(hwnd_addr as Hwnd, WM_APP_WORKER_STATUS, 0, 0) };
            };
            let action_verb = match mode {
                BundleOpMode::Repair => lang.action_verb_repaired(),
                BundleOpMode::Update => lang.action_verb_updated(),
                BundleOpMode::Install => lang.action_verb_installed(),
            };
            let res = if entry.is_local {
                match mode {
                    BundleOpMode::Repair => {
                        report(lang.status_msg_repairing_iso());
                        repair_isolated_bundle(&src, &dest, &entry.exe)
                    }
                    BundleOpMode::Update | BundleOpMode::Install => {
                        report(lang.status_msg_updating_iso());
                        install_bundle(&src, &dest, &entry.exe)
                    }
                }
                .map(|files| {
                    lang.done_bundle_msg(
                        action_verb,
                        files.len(),
                        &dest.display().to_string(),
                        "",
                        "",
                    )
                })
            } else {
                match mode {
                    BundleOpMode::Repair => {
                        report(lang.status_msg_repairing());
                        repair_installed_edition(
                            &src,
                            &dest,
                            &entry.exe,
                            discord_dir.as_deref(),
                            true,
                        )
                    }
                    BundleOpMode::Update => {
                        report(lang.status_msg_updating());
                        install_installed_edition(
                            &src,
                            &dest,
                            &entry.exe,
                            discord_dir.as_deref(),
                            true,
                        )
                    }
                    BundleOpMode::Install => {
                        report(lang.status_msg_installing());
                        install_installed_edition(
                            &src,
                            &dest,
                            &entry.exe,
                            discord_dir.as_deref(),
                            true,
                        )
                    }
                }
                .map(|out| {
                    let auto = out
                        .auto_inject
                        .as_ref()
                        .map(|a| lang.auto_inject_line(a.label()))
                        .unwrap_or_default();
                    let ver_suffix = format!(" (v{})", env!("CARGO_PKG_VERSION"));
                    lang.done_bundle_msg(
                        action_verb,
                        out.files.len(),
                        &out.dest_dir.display().to_string(),
                        &ver_suffix,
                        &auto,
                    )
                })
            };
            if let Ok(mut slot) = worker_done_slot().lock() {
                *slot = Some(WorkerOutcome { stage, result: res });
            }
            unsafe { PostMessageW(hwnd_addr as Hwnd, WM_APP_WORKER_DONE, 0, 0) };
        });
    }

    fn start_uninstall(&mut self, hwnd: Hwnd, restore_non_phoenix: bool) {
        if self.busy() {
            return;
        }
        let Some(dest) = default_installed_dir() else {
            return;
        };
        let discord_dir = self
            .installs
            .get(self.selected)
            .filter(|e| !e.is_local)
            .and_then(|e| normalize_discord_root(&e.exe))
            .or_else(default_discord_dir);
        let lang = self.lang;
        let stage = lang.stage_uninstalling().to_string();
        self.op_log_start = log_store::last_id();
        self.op_stage = Some(stage.clone());
        log_store::push(
            LogLevel::Info,
            "install",
            lang.log_uninstall_started(&stage, restore_non_phoenix),
        );
        let hwnd_addr = hwnd as usize;
        unsafe { SetTimer(hwnd, TIMER_SPINNER_ID, 33, std::ptr::null()) };
        std::thread::spawn(move || {
            let res = uninstall_bundle(&dest).and_then(|n| {
                let restored_note = if restore_non_phoenix {
                    if let Some(dir) = discord_dir.as_deref() {
                        if restore_non_phoenix_default(dir)? {
                            lang.uninstall_note_restored()
                        } else {
                            lang.uninstall_note_already_std()
                        }
                    } else {
                        ""
                    }
                } else {
                    lang.uninstall_note_kept_phoenix()
                };
                Ok(lang.done_uninstall_msg(n, restored_note))
            });
            if let Ok(mut slot) = worker_done_slot().lock() {
                *slot = Some(WorkerOutcome { stage, result: res });
            }
            unsafe { PostMessageW(hwnd_addr as Hwnd, WM_APP_WORKER_DONE, 0, 0) };
        });
    }

    fn browse_empty_folder(&self, hwnd: Hwnd) -> Option<PathBuf> {
        let mut display_buf = [0u16; 260];
        let mut path_buf = [0u16; 1024];
        let title = wide(self.lang.browse_isolated_folder_title());
        let mut bi = BrowseInfoW {
            hwnd_owner: hwnd,
            pidl_root: std::ptr::null_mut(),
            psz_display_name: display_buf.as_mut_ptr(),
            lpsz_title: title.as_ptr(),
            ul_flags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE | BIF_EDITBOX,
            lpfn: std::ptr::null_mut(),
            l_param: 0,
            i_image: 0,
        };
        let pidl = unsafe { SHBrowseForFolderW(&mut bi) };
        if pidl.is_null() {
            return None;
        }
        let ok = unsafe { SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr()) } != 0;
        unsafe { CoTaskMemFree(pidl) };
        if !ok {
            return None;
        }
        let end = path_buf.iter().position(|&c| c == 0).unwrap_or(path_buf.len());
        Some(PathBuf::from(String::from_utf16_lossy(&path_buf[..end])))
    }

    fn request_create_isolated(&mut self, _hwnd: Hwnd) {
        if self.busy() {
            return;
        }
        let ver_tag = self
            .installs
            .get(self.selected)
            .and_then(|e| e.exe.parent())
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("phoenix-standalone");
        let default_hint = default_installed_dir()
            .map(|root| root.join("isolated").join(ver_tag).display().to_string())
            .unwrap_or_default();
        self.dialog = Some(DialogState {
            title: self.lang.dlg_create_isolated_title().into(),
            message: self.lang.dlg_create_isolated_msg().into(),
            details: default_hint,
            is_error: false,
            is_success: false,
            kind: DialogKind::ConfirmCreateIsolated,
            pending_op: None,
        });
    }

    fn start_create_isolated(&mut self, hwnd: Hwnd, custom_folder: bool) {
        if self.busy() {
            return;
        }
        let selected_entry = self.installs.get(self.selected).cloned();
        let ver_tag = selected_entry
            .as_ref()
            .and_then(|e| e.exe.parent())
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("phoenix-standalone")
            .to_string();
        let iso_dest = if custom_folder {
            let Some(picked) = self.browse_empty_folder(hwnd) else {
                return;
            };
            picked
        } else {
            let Some(installed_root) = default_installed_dir() else {
                self.show_toast(self.lang.err_localappdata_missing());
                return;
            };
            let mut candidate = installed_root.join("isolated").join(&ver_tag);
            if !is_dir_empty(&candidate).unwrap_or(false) {
                for idx in 2..=99 {
                    let next = installed_root
                        .join("isolated")
                        .join(format!("{ver_tag}-{idx}"));
                    if is_dir_empty(&next).unwrap_or(false) {
                        candidate = next;
                        break;
                    }
                }
            }
            candidate
        };
        match is_dir_empty(&iso_dest) {
            Ok(true) => {}
            Ok(false) => {
                self.dialog = Some(DialogState {
                    title: self.lang.err_dir_not_empty_title().into(),
                    message: self.lang.err_dir_not_empty_msg().into(),
                    details: iso_dest.display().to_string(),
                    is_error: true,
                    is_success: false,
                    kind: DialogKind::Info,
                    pending_op: None,
                });
                return;
            }
            Err(e) => {
                self.dialog = Some(DialogState {
                    title: self.lang.err_dir_not_empty_title().into(),
                    message: e,
                    details: iso_dest.display().to_string(),
                    is_error: true,
                    is_success: false,
                    kind: DialogKind::Info,
                    pending_op: None,
                });
                return;
            }
        }
        let src = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .or_else(default_installed_dir)
            .unwrap_or_else(|| PathBuf::from("."));

        let lang = self.lang;
        let stage = lang.stage_isolating().to_string();
        self.op_log_start = log_store::last_id();
        self.op_stage = Some(stage.clone());
        self.op_details_open = false;
        let source_label = selected_entry
            .as_ref()
            .filter(|e| e.exe.is_file())
            .map(|e| e.exe.display().to_string())
            .unwrap_or_else(|| "standalone".to_string());
        log_store::push(
            LogLevel::Info,
            "isolated",
            lang.log_creating_isolated(&source_label, &iso_dest.display().to_string()),
        );
        let hwnd_addr = hwnd as usize;
        unsafe { SetTimer(hwnd, TIMER_SPINNER_ID, 33, std::ptr::null()) };
        std::thread::spawn(move || {
            let mut report = |msg: &str| {
                log_store::push(LogLevel::Info, "isolated", msg.to_string());
                if let Ok(mut slot) = worker_status_slot().lock() {
                    *slot = msg.to_string();
                }
                unsafe { PostMessageW(hwnd_addr as Hwnd, WM_APP_WORKER_STATUS, 0, 0) };
            };
            let outcome = match selected_entry.filter(|e| e.exe.is_file()) {
                Some(entry) => create_isolated_copy(&src, &entry.exe, &iso_dest, &mut report),
                None => create_isolated_standalone(&src, &iso_dest, &mut report),
            };
            let res = outcome.map(|out| {
                lang.done_created_isolated(
                    out.files_copied,
                    &out.dest_dir.display().to_string(),
                    &out.dest_dir.join("Launch-Isolated.cmd").display().to_string(),
                )
            });
            if let Ok(mut slot) = worker_done_slot().lock() {
                *slot = Some(WorkerOutcome { stage, result: res });
            }
            unsafe { PostMessageW(hwnd_addr as Hwnd, WM_APP_WORKER_DONE, 0, 0) };
        });
    }

    fn request_delete_isolated(&mut self, _hwnd: Hwnd) {
        if self.busy() {
            return;
        }
        let Some(entry) = self.installs.get(self.selected).cloned() else {
            return;
        };
        let Some(root) = resolve_isolated_root(&entry.exe) else {
            return;
        };
        self.dialog = Some(DialogState {
            title: self.lang.dlg_delete_isolated_title().into(),
            message: self.lang.dlg_delete_isolated_msg().into(),
            details: root.display().to_string(),
            is_error: false,
            is_success: false,
            kind: DialogKind::ConfirmDeleteIsolated,
            pending_op: None,
        });
    }

    fn proceed_delete_isolated(&mut self, hwnd: Hwnd) {
        let Some(entry) = self.installs.get(self.selected).cloned() else {
            return;
        };
        let key = entry.exe.to_string_lossy().to_ascii_lowercase();
        let is_running = query_running_exes().iter().any(|r| r == &key);
        if is_running {
            self.dialog = Some(DialogState {
                title: self.lang.dlg_close_discord_title().into(),
                message: self.lang.dlg_close_discord_uninstall_msg().into(),
                details: String::new(),
                is_error: false,
                is_success: false,
                kind: DialogKind::ConfirmCloseDiscord,
                pending_op: Some(PendingOp::DeleteIsolated),
            });
            return;
        }
        self.start_delete_isolated(hwnd);
    }

    fn start_delete_isolated(&mut self, hwnd: Hwnd) {
        if self.busy() {
            return;
        }
        let Some(entry) = self.installs.get(self.selected).cloned() else {
            return;
        };
        let lang = self.lang;
        let stage = lang.stage_deleting_isolated().to_string();
        self.op_log_start = log_store::last_id();
        self.op_stage = Some(stage.clone());
        log_store::push(
            LogLevel::Info,
            "isolated",
            lang.log_deleting_isolated(&entry.exe.display().to_string()),
        );
        let exe_path = entry.exe.clone();
        let hwnd_addr = hwnd as usize;
        unsafe { SetTimer(hwnd, TIMER_SPINNER_ID, 33, std::ptr::null()) };
        std::thread::spawn(move || {
            let res = delete_isolated_copy(&exe_path)
                .map(|root| lang.done_deleted_isolated(&root.display().to_string()));
            if let Ok(mut slot) = worker_done_slot().lock() {
                *slot = Some(WorkerOutcome { stage, result: res });
            }
            unsafe { PostMessageW(hwnd_addr as Hwnd, WM_APP_WORKER_DONE, 0, 0) };
        });
    }

    fn launch_selected(&mut self) {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        if let Some(entry) = self.installs.get(self.selected).cloned() {
            if entry.is_local {
                let iso_root = resolve_isolated_root(&entry.exe).or_else(|| {
                    entry
                        .exe
                        .parent()
                        .and_then(|p| p.parent())
                        .map(Path::to_path_buf)
                });
                if let Some(root) = iso_root {
                    let bundle_dir = root.join("pv-bundle");
                    let inject_exe = bundle_dir.join("pv-inject.exe");
                    let loader_dll = bundle_dir.join("pv_loader.dll");
                    let target_exe = entry
                        .exe
                        .parent()
                        .and_then(pv_shim::phoenix_runtime_exe)
                        .unwrap_or_else(|| entry.exe.clone());
                    let spawned = if inject_exe.is_file() && loader_dll.is_file() {
                        Some(
                            std::process::Command::new(&inject_exe)
                                .arg(&target_exe)
                                .arg(&loader_dll)
                                .args(["--", "--no-store", "--secrets", "file"])
                                .env("PV_MODE", "net-active")
                                .env("PV_CONFIG", bundle_dir.join("config.toml"))
                                .env("PV_LOG", bundle_dir.join("pv-loader.log"))
                                .current_dir(&root)
                                .creation_flags(CREATE_NO_WINDOW)
                                .spawn(),
                        )
                    } else {
                        let iso_cmd = root.join("Launch-Isolated.cmd");
                        if iso_cmd.is_file() {
                            Some(
                                std::process::Command::new("cmd.exe")
                                    .arg("/C")
                                    .arg(&iso_cmd)
                                    .current_dir(&root)
                                    .creation_flags(CREATE_NO_WINDOW)
                                    .spawn(),
                            )
                        } else {
                            None
                        }
                    };
                    if let Some(res) = spawned {
                        match res {
                            Ok(child) => {
                                log_store::push(
                                    LogLevel::Info,
                                    "launch",
                                    self.lang.log_launched_isolated(child.id()),
                                );
                                self.show_toast(self.lang.toast_launched_pid(child.id(), true));
                                return;
                            }
                            Err(e) => {
                                log_store::push(
                                    LogLevel::Error,
                                    "launch",
                                    self.lang.log_isolated_launch_failed(&e.to_string()),
                                );
                                self.dialog = Some(DialogState {
                                    title: self.lang.err_launch_title().into(),
                                    message: self.lang.err_launch_msg().into(),
                                    details: e.to_string(),
                                    is_error: true,
                                    is_success: false,
                                    kind: DialogKind::Info,
                                    pending_op: None,
                                });
                                return;
                            }
                        }
                    }
                }
            }
        }

        let Some(dest) = default_installed_dir() else {
            self.show_toast(self.lang.err_localappdata_missing());
            return;
        };
        let inject_exe = dest.join("pv-inject.exe");
        let loader_dll = dest.join("pv_loader.dll");
        if !inject_exe.is_file() || !loader_dll.is_file() {
            self.show_toast(self.lang.toast_not_installed_yet());
            return;
        }
        let target_exe = self
            .installs
            .get(self.selected)
            .filter(|e| !e.is_local)
            .map(|e| {
                e.exe
                    .parent()
                    .and_then(pv_shim::phoenix_runtime_exe)
                    .unwrap_or_else(|| e.exe.clone())
            })
            .or_else(|| {
                default_discord_dir().and_then(|d| {
                    discover_phoenix_under(&d)
                        .into_iter()
                        .rev()
                        .map(|i| i.exe)
                        .next()
                })
            });
        let Some(phoenix_exe) = target_exe else {
            self.show_toast(self.lang.toast_not_installed_yet());
            return;
        };
        match std::process::Command::new(&inject_exe)
            .arg(&phoenix_exe)
            .arg(&loader_dll)
            .arg("--")
            .env("PV_MODE", "net-active")
            .env("PV_CONFIG", dest.join("config.toml"))
            .env("PV_LOG", dest.join("pv-loader.log"))
            .current_dir(&dest)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
        {
            Ok(child) => {
                log_store::push(
                    LogLevel::Info,
                    "launch",
                    self.lang.log_launched(child.id()),
                );
                self.show_toast(self.lang.toast_launched_pid(child.id(), false));
            }
            Err(e) => {
                log_store::push(
                    LogLevel::Error,
                    "launch",
                    self.lang.log_launch_failed(&e.to_string()),
                );
                self.dialog = Some(DialogState {
                    title: self.lang.err_launch_title().into(),
                    message: self.lang.err_launch_msg().into(),
                    details: e.to_string(),
                    is_error: true,
                    is_success: false,
                    kind: DialogKind::Info,
                    pending_op: None,
                });
            }
        }
    }

    fn browse_custom(&mut self, hwnd: Hwnd) {
        let mut buf = [0u16; 1024];
        let filter_text = format!(
            "Phoenix Discord.exe (Discord.exe)\0Discord.exe\0{}\0*.*\0\0",
            self.lang.file_dialog_all_files()
        );
        let filter: Vec<u16> = filter_text.encode_utf16().collect();
        let title = wide(self.lang.browse_discord_exe_title());
        let mut ofn = OpenFileNameW {
            l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
            hwnd_owner: hwnd,
            h_instance: unsafe { GetModuleHandleW(std::ptr::null()) },
            lpstr_filter: filter.as_ptr(),
            lpstr_custom_filter: std::ptr::null_mut(),
            n_max_cust_filter: 0,
            n_filter_index: 1,
            lpstr_file: buf.as_mut_ptr(),
            n_max_file: buf.len() as u32,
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
        if unsafe { GetOpenFileNameW(&mut ofn) } != 0 {
            let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let path = PathBuf::from(String::from_utf16_lossy(&buf[..end]));
            self.add_custom_path(path);
        }
    }

    fn add_custom_path(&mut self, path: PathBuf) {
        let candidate = if path.is_dir() {
            pv_shim::phoenix_runtime_exe(&path).unwrap_or_else(|| path.join("Discord.exe"))
        } else {
            path
        };
        if !is_allowed_phoenix_exe(&candidate) {
            self.dialog = Some(DialogState {
                title: self.lang.err_invalid_loc_title().into(),
                message: self.lang.err_invalid_loc_msg().into(),
                details: candidate.display().to_string(),
                is_error: true,
                is_success: false,
                kind: DialogKind::Info,
                pending_op: None,
            });
            return;
        }
        let key = candidate.to_string_lossy().to_ascii_lowercase();
        self.hidden_paths
            .retain(|p| p.to_string_lossy().to_ascii_lowercase() != key);
        remove_hidden_path(&candidate);
        if !self.custom_paths.contains(&candidate) {
            self.custom_paths.push(candidate.clone());
        }
        save_custom_path(&candidate);
        self.refresh_installs();
        if let Some(idx) = self.installs.iter().position(|e| e.exe == candidate) {
            self.selected = idx;
        }
        self.show_toast(self.lang.toast_added_custom());
    }

    fn available_scanned_candidates(&self) -> Vec<ScannedCandidate> {
        self.scanned_candidates
            .iter()
            .filter(|cand| {
                let key = cand.exe.to_string_lossy().to_ascii_lowercase();
                !self
                    .installs
                    .iter()
                    .any(|e| e.exe.to_string_lossy().to_ascii_lowercase() == key)
            })
            .cloned()
            .collect()
    }

    fn open_pick_install_dialog(&mut self) {
        if self.busy() {
            return;
        }
        self.dialog = Some(DialogState {
            title: self.lang.dlg_pick_install_title().into(),
            message: self.lang.dlg_pick_install_msg().into(),
            details: String::new(),
            is_error: false,
            is_success: false,
            kind: DialogKind::PickInstallPath,
            pending_op: None,
        });
    }

    fn remove_install_at(&mut self, idx: usize) {
        if self.busy() {
            return;
        }
        let Some(entry) = self.installs.get(idx).cloned() else {
            return;
        };
        let key = entry.exe.to_string_lossy().to_ascii_lowercase();
        self.custom_paths
            .retain(|p| p.to_string_lossy().to_ascii_lowercase() != key);
        remove_custom_path(&entry.exe);
        if !self
            .hidden_paths
            .iter()
            .any(|p| p.to_string_lossy().to_ascii_lowercase() == key)
        {
            self.hidden_paths.push(entry.exe.clone());
        }
        save_hidden_path(&entry.exe);
        self.refresh_installs();
        self.show_toast(self.lang.toast_removed_from_list());
    }

    fn is_hovered(&self, id: &HitId) -> bool {
        self.hovered.as_ref() == Some(id)
    }

    fn add_hit(&mut self, id: HitId, rect: RectF) {
        self.hits.push(HitBox { id, rect });
    }

    fn render(&mut self, hdc: Hdc) {
        let p = self.palette();
        let Some(gdi) = self.gdi.as_ref() else {
            return;
        };
        let font_family = gdi.font_family();
        let cjk_font_family = gdi.cjk_font_family();
        let icon_bmp = gdi.icon_bmp;
        let discord_bmp = gdi.discord_bmp;
        let Some(canvas) = Canvas::from_hdc(hdc, font_family, cjk_font_family) else {
            return;
        };
        let w = self.width;
        let h = self.height;
        self.hits.clear();

        canvas.clear(p.bg1);

        let pad_x = 28.0;
        let pad_top = 22.0;
        let content_w = (w - pad_x * 2.0).max(200.0);
        let mut y = pad_top;

        let lang = self.lang;
        // 1. Header (translated from gui/gui.go header())
        let icon_sz = 60.0;
        canvas.draw_image(icon_bmp, RectF::new(pad_x, y, icon_sz, icon_sz));

        let title_x = pad_x + icon_sz + 16.0;
        let title_text = lang.window_title();
        let badge_text = lang.unofficial_badge();
        let badge_w = (canvas.measure_text_width(badge_text, 11.0, true) + 22.0).max(96.0);
        let lang_lbl = lang.native_name();
        let lang_w = (canvas.measure_text_width(lang_lbl, 12.0, true) + 38.0).max(88.0);
        let right_controls_w = 34.0 + 8.0 + lang_w + 12.0;

        canvas.draw_text(
            title_text,
            RectF::new(title_x, y - 2.0, content_w - icon_sz - badge_w - right_controls_w - 20.0, 40.0),
            32.0,
            true,
            p.purple,
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );

        let title_w = canvas.measure_text_width(title_text, 32.0, true);
        let badge_x = (title_x + title_w + 12.0).min(w - pad_x - badge_w - right_controls_w);
        let badge_rc = RectF::new(badge_x, y + 6.0, badge_w, 24.0);
        canvas.fill_round_rect(badge_rc, 6.0, p.bg_red);
        canvas.stroke_round_rect(badge_rc, 6.0, p.red.with_alpha(0.55), 1.0);
        canvas.draw_text(
            badge_text,
            badge_rc,
            11.0,
            true,
            p.red,
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );

        let meta_y = y + 40.0;
        let dest_str = default_installed_dir()
            .map(|d| d.display().to_string())
            .unwrap_or_else(|| "%LOCALAPPDATA%\\PhoenixVencord".into());
        let meta = lang.header_meta(env!("CARGO_PKG_VERSION"), &dest_str);
        canvas.draw_text(
            &meta,
            RectF::new(title_x, meta_y, content_w - icon_sz - 56.0, 20.0),
            13.0,
            false,
            p.grey2,
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );

        // Theme switcher button (top-right) & Language switcher button
        let sw_rc = RectF::new(w - pad_x - 34.0, y + 6.0, 34.0, 34.0);
        let sw_hover = self.is_hovered(&HitId::ThemeSwitcher);
        if sw_hover {
            canvas.fill_round_rect(sw_rc, 8.0, p.bg3);
        }
        canvas.draw_icon(
            "contrast",
            sw_rc.x + 6.0,
            sw_rc.y + 6.0,
            22.0,
            if sw_hover { p.fg1 } else { p.grey2 },
        );
        self.add_hit(HitId::ThemeSwitcher, sw_rc);

        let lang_rc = RectF::new(sw_rc.x - 8.0 - lang_w, y + 7.0, lang_w, 32.0);
        let lang_hover = self.is_hovered(&HitId::LangSwitcher);
        if lang_hover || self.lang_menu_open {
            canvas.fill_round_rect(lang_rc, 8.0, p.bg3);
        }
        canvas.stroke_round_rect(
            lang_rc,
            8.0,
            if self.lang_menu_open { p.purple } else { p.border },
            1.0,
        );
        canvas.draw_text(
            lang_lbl,
            RectF::new(lang_rc.x + 10.0, lang_rc.y, lang_rc.w - 30.0, lang_rc.h),
            12.0,
            true,
            if lang_hover || self.lang_menu_open { p.fg1 } else { p.grey2 },
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );
        canvas.draw_icon(
            if self.lang_menu_open {
                "expand_less"
            } else {
                "expand_more"
            },
            lang_rc.x + lang_rc.w - 22.0,
            lang_rc.y + 8.0,
            16.0,
            if lang_hover || self.lang_menu_open { p.fg1 } else { p.grey2 },
        );
        self.add_hit(HitId::LangSwitcher, lang_rc);

        y += icon_sz + 16.0;

        // Footer reserve
        let footer_h = 34.0;
        let footer_y = h - 22.0 - footer_h;

        // Action / Progress area height
        let bottom_panel_h = if self.busy() {
            if self.op_details_open {
                172.0
            } else {
                72.0
            }
        } else if self.active_tab == 0 && !self.installs.is_empty() {
            66.0
        } else {
            0.0
        };
        let list_bottom = footer_y - 14.0 - bottom_panel_h;

        if self.active_tab == 0 {
            // 2. Collapsible download notice (translated from gui/gui.go downloadNotice())
            let notice_h = if self.notice_open { 82.0 } else { 44.0 };
            let notice_rc = RectF::new(pad_x, y, content_w, notice_h);
            canvas.fill_round_rect(notice_rc, 10.0, p.bg_yellow);
            let trig_rc = RectF::new(pad_x, y, content_w, 44.0);
            if self.is_hovered(&HitId::NoticeToggle) {
                canvas.fill_round_rect(trig_rc, 10.0, p.yellow.with_alpha(0.08));
            }
            canvas.draw_icon("warning", pad_x + 16.0, y + 11.0, 22.0, p.yellow);
            canvas.draw_text(
                lang.notice_title(),
                RectF::new(pad_x + 48.0, y, content_w - 92.0, 44.0),
                14.0,
                true,
                p.yellow,
                ALIGN_NEAR,
                ALIGN_CENTER,
                true,
            );
            canvas.draw_icon(
                if self.notice_open { "expand_less" } else { "expand_more" },
                pad_x + content_w - 38.0,
                y + 11.0,
                22.0,
                p.yellow,
            );
            if self.notice_open {
                canvas.draw_text(
                    lang.notice_body(),
                    RectF::new(pad_x + 16.0, y + 44.0, content_w - 32.0, 28.0),
                    13.0,
                    false,
                    p.fg0,
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    true,
                );
            }
            self.add_hit(HitId::NoticeToggle, trig_rc);
            y += notice_h + 16.0;

            // 3. List header (translated from gui/installs.go listHeader())
            let hdr_h = 38.0;
            canvas.draw_text(
                lang.select_install_heading(),
                RectF::new(pad_x, y, 360.0, hdr_h),
                21.0,
                true,
                p.fg1,
                ALIGN_NEAR,
                ALIGN_CENTER,
                true,
            );

            let ref_lbl = lang.refresh();
            let ref_w = Self::measure_icon_button_w(&canvas, ref_lbl, 112.0);
            let ref_rc = RectF::new(pad_x + content_w - ref_w, y, ref_w, 38.0);
            self.draw_icon_button(&canvas, &p, ref_rc, "refresh", ref_lbl, &HitId::Refresh, false);
            let add_lbl = lang.add_custom_install();
            let add_w = Self::measure_icon_button_w(&canvas, add_lbl, 186.0);
            let add_rc = RectF::new(ref_rc.x - 10.0 - add_w, y, add_w, 38.0);
            self.draw_icon_button(
                &canvas,
                &p,
                add_rc,
                "add",
                add_lbl,
                &HitId::AddCustom,
                false,
            );
            y += hdr_h + 12.0;

            // 4. Install list (translated from gui/installs.go installList/installRow)
            let list_rc = RectF::new(pad_x, y, content_w, (list_bottom - y).max(70.0));
            canvas.set_clip(list_rc);
            if self.installs.is_empty() {
                canvas.draw_text(
                    lang.no_installs_found(),
                    RectF::new(list_rc.x, list_rc.y + 12.0, list_rc.w, 40.0),
                    15.5,
                    false,
                    p.grey2,
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    false,
                );
            } else {
                let row_h = 72.0;
                let row_gap = 6.0;
                let mut row_hits: Vec<(HitId, RectF)> = Vec::new();
                for (idx, entry) in self.installs.iter().enumerate() {
                    let ry = list_rc.y + (idx as f32) * (row_h + row_gap) - self.scroll_y;
                    let r_rc = RectF::new(list_rc.x, ry, list_rc.w, row_h);
                    if ry + row_h < list_rc.y || ry > list_rc.y + list_rc.h {
                        continue;
                    }
                    let selected = idx == self.selected;
                    let hovered = self.is_hovered(&HitId::InstallRow(idx))
                        || self.is_hovered(&HitId::InstallRemove(idx));
                    if selected {
                        canvas.fill_round_rect(r_rc, 7.0, p.purple.with_alpha(0.11));
                    } else if hovered {
                        canvas.fill_round_rect(r_rc, 7.0, p.bg_current);
                    }
                    if selected {
                        let bar = RectF::new(r_rc.x + 4.0, r_rc.y + 14.0, 4.0, row_h - 28.0);
                        canvas.fill_round_rect(bar, 2.0, p.purple);
                    }
                    // Discord icon
                    canvas.draw_image(
                        discord_bmp,
                        RectF::new(r_rc.x + 22.0, r_rc.y + (row_h - 38.0) * 0.5, 38.0, 38.0),
                    );
                    let right_pad = 46.0;
                    let tx = r_rc.x + 74.0;
                    let status_w = 210.0;
                    let tw = (r_rc.w - 74.0 - status_w - right_pad - 6.0).max(80.0);
                    let name_w = canvas.measure_text_width(&entry.name, 16.5, true);
                    let running_reserve = if entry.is_running { 76.0 } else { 0.0 };
                    let title_max_w = (tw - running_reserve).max(80.0);

                    canvas.draw_text(
                        &entry.name,
                        RectF::new(tx, r_rc.y + 12.0, title_max_w, 24.0),
                        16.5,
                        true,
                        p.fg1,
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );
                    if entry.is_running {
                        let rx = tx + name_w.min(title_max_w) + 12.0;
                        canvas.fill_circle(rx, r_rc.y + 24.0, 3.5, p.green);
                        canvas.draw_text(
                            lang.running(),
                            RectF::new(rx + 8.0, r_rc.y + 14.0, 68.0, 20.0),
                            12.5,
                            false,
                            p.grey2,
                            ALIGN_NEAR,
                            ALIGN_CENTER,
                            true,
                        );
                    }
                    canvas.draw_text(
                        &entry.exe.to_string_lossy(),
                        RectF::new(tx, r_rc.y + 39.0, tw, 20.0),
                        13.0,
                        false,
                        p.grey2,
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );

                    // Status badge on right
                    let status_right = r_rc.x + r_rc.w - right_pad;
                    let sx = status_right - status_w;
                    match &entry.bundle_status {
                        BundleStatus::UpToDate { .. } => {
                            let lbl = if entry.is_local {
                                lang.status_isolated()
                            } else {
                                lang.status_up_to_date()
                            };
                            let lbl_w = canvas.measure_text_width(lbl, 13.5, false);
                            let icon_x = (status_right - lbl_w - 24.0).max(sx);
                            canvas.draw_icon("check_circle", icon_x, r_rc.y + 27.0, 18.0, p.green);
                            canvas.draw_text(
                                lbl,
                                RectF::new(icon_x + 24.0, r_rc.y, status_right - (icon_x + 24.0), row_h),
                                13.5,
                                false,
                                p.green,
                                ALIGN_NEAR,
                                ALIGN_CENTER,
                                true,
                            );
                        }
                        BundleStatus::UpdateAvailable { .. } => {
                            let lbl = lang.status_update_available();
                            let lbl_w = canvas.measure_text_width(lbl, 13.5, false);
                            let icon_x = (status_right - lbl_w - 24.0).max(sx);
                            canvas.draw_icon("file_download", icon_x, r_rc.y + 27.0, 18.0, p.blue);
                            canvas.draw_text(
                                lbl,
                                RectF::new(icon_x + 24.0, r_rc.y, status_right - (icon_x + 24.0), row_h),
                                13.5,
                                false,
                                p.blue,
                                ALIGN_NEAR,
                                ALIGN_CENTER,
                                true,
                            );
                        }
                        BundleStatus::NeedsRepair { .. } => {
                            let lbl = lang.status_needs_repair();
                            let lbl_w = canvas.measure_text_width(lbl, 13.5, false);
                            let icon_x = (status_right - lbl_w - 24.0).max(sx);
                            canvas.draw_icon("warning", icon_x, r_rc.y + 27.0, 18.0, p.yellow);
                            canvas.draw_text(
                                lbl,
                                RectF::new(icon_x + 24.0, r_rc.y, status_right - (icon_x + 24.0), row_h),
                                13.5,
                                false,
                                p.yellow,
                                ALIGN_NEAR,
                                ALIGN_CENTER,
                                true,
                            );
                        }
                        BundleStatus::NotInstalled => {
                            if entry.is_local {
                                canvas.draw_text(
                                    lang.status_isolated(),
                                    RectF::new(sx, r_rc.y, status_w, row_h),
                                    13.5,
                                    false,
                                    p.blue,
                                    ALIGN_FAR,
                                    ALIGN_CENTER,
                                    true,
                                );
                            } else {
                                canvas.draw_text(
                                    lang.status_not_installed(),
                                    RectF::new(sx, r_rc.y, status_w, row_h),
                                    13.5,
                                    false,
                                    p.grey2,
                                    ALIGN_FAR,
                                    ALIGN_CENTER,
                                    true,
                                );
                            }
                        }
                    }

                    let rm_sz = 28.0;
                    let rm_rc = RectF::new(
                        r_rc.x + r_rc.w - 10.0 - rm_sz,
                        r_rc.y + (row_h - rm_sz) * 0.5,
                        rm_sz,
                        rm_sz,
                    );
                    let rm_hovered = self.is_hovered(&HitId::InstallRemove(idx));
                    if rm_hovered {
                        canvas.fill_round_rect(rm_rc, 6.0, p.red.with_alpha(0.18));
                    }
                    canvas.draw_icon(
                        "close",
                        rm_rc.x + (rm_sz - 15.0) * 0.5,
                        rm_rc.y + (rm_sz - 15.0) * 0.5,
                        15.0,
                        if rm_hovered { p.red } else { p.grey2 },
                    );

                    if !self.busy() && self.dialog.is_none() {
                        row_hits.push((HitId::InstallRow(idx), r_rc));
                        row_hits.push((HitId::InstallRemove(idx), rm_rc));
                    }
                }
                for (id, rc) in row_hits {
                    self.add_hit(id, rc);
                }
            }
            canvas.reset_clip();
        } else {
            // Logs Tab (translated from gui/logs.go logView())
            let hdr_h = 38.0;
            canvas.draw_text(
                lang.session_logs(),
                RectF::new(pad_x, y, 300.0, hdr_h),
                21.0,
                true,
                p.fg1,
                ALIGN_NEAR,
                ALIGN_CENTER,
                true,
            );
            let copy_lbl = lang.copy_logs();
            let copy_w = Self::measure_icon_button_w(&canvas, copy_lbl, 132.0);
            let copy_rc = RectF::new(pad_x + content_w - copy_w, y, copy_w, 38.0);
            self.draw_icon_button(
                &canvas,
                &p,
                copy_rc,
                "content_copy",
                copy_lbl,
                &HitId::LogCopy,
                false,
            );
            y += hdr_h + 12.0;

            let log_box = RectF::new(pad_x, y, content_w, (footer_y - 14.0 - y).max(120.0));
            canvas.fill_round_rect(log_box, 10.0, p.bg0);
            let entries = log_store::snapshot();
            canvas.set_clip(RectF::new(
                log_box.x + 8.0,
                log_box.y + 8.0,
                log_box.w - 16.0,
                log_box.h - 16.0,
            ));
            let line_h = 22.0;
            let total_h = (entries.len() as f32) * line_h;
            let max_scroll = (total_h - (log_box.h - 20.0)).max(0.0);
            let scroll = self.log_scroll_y.clamp(0.0, max_scroll);
            self.log_scroll_y = scroll;
            for (i, e) in entries.iter().enumerate() {
                let ly = log_box.y + 10.0 + (i as f32) * line_h - scroll;
                if ly + line_h < log_box.y || ly > log_box.y + log_box.h {
                    continue;
                }
                let lvl_color = match e.level {
                    LogLevel::Info => p.green,
                    LogLevel::Warn => p.yellow,
                    LogLevel::Error => p.red,
                };
                canvas.draw_text(
                    &e.time,
                    RectF::new(log_box.x + 14.0, ly, 78.0, line_h),
                    13.0,
                    false,
                    p.grey2,
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    true,
                );
                canvas.draw_text(
                    e.level.label(),
                    RectF::new(log_box.x + 96.0, ly, 50.0, line_h),
                    13.0,
                    true,
                    lvl_color,
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    true,
                );
                canvas.draw_text(
                    e.category,
                    RectF::new(log_box.x + 150.0, ly, 68.0, line_h),
                    13.0,
                    true,
                    p.blue,
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    true,
                );
                canvas.draw_text(
                    &e.message,
                    RectF::new(log_box.x + 224.0, ly, log_box.w - 240.0, line_h),
                    13.0,
                    false,
                    p.fg0,
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    true,
                );
            }
            canvas.reset_clip();
        }

        // 5. Action Bar or Progress Panel (translated from gui/actions.go & gui/progress.go)
        if let Some(stage) = self.op_stage.clone() {
            let py = footer_y - 12.0 - bottom_panel_h;
            canvas.draw_spinner(
                pad_x + 12.0,
                py + 18.0,
                9.5,
                self.spinner_angle,
                p.bg3,
                p.purple,
            );
            canvas.draw_text(
                &stage,
                RectF::new(pad_x + 32.0, py + 4.0, content_w - 180.0, 28.0),
                16.0,
                true,
                p.fg1,
                ALIGN_NEAR,
                ALIGN_CENTER,
                true,
            );
            let det_lbl = if self.op_details_open {
                lang.hide_details()
            } else {
                lang.show_details()
            };
            let det_w = (canvas.measure_text_width(det_lbl, 13.5, false) + 16.0).max(120.0);
            let det_rc = RectF::new(pad_x, py + 36.0, det_w, 26.0);
            canvas.draw_text(
                det_lbl,
                det_rc,
                13.5,
                false,
                if self.is_hovered(&HitId::OpDetailsToggle) {
                    p.purple
                } else {
                    p.blue
                },
                ALIGN_NEAR,
                ALIGN_CENTER,
                true,
            );
            self.add_hit(HitId::OpDetailsToggle, det_rc);
            if self.op_details_open {
                let box_rc = RectF::new(pad_x, py + 66.0, content_w, 96.0);
                canvas.fill_round_rect(box_rc, 8.0, p.bg0);
                let lines: Vec<String> = log_store::since(self.op_log_start)
                    .into_iter()
                    .rev()
                    .take(4)
                    .rev()
                    .map(|e| e.format_line())
                    .collect();
                for (i, line) in lines.iter().enumerate() {
                    canvas.draw_text(
                        line,
                        RectF::new(
                            box_rc.x + 10.0,
                            box_rc.y + 8.0 + (i as f32) * 20.0,
                            box_rc.w - 20.0,
                            20.0,
                        ),
                        12.5,
                        false,
                        p.fg0,
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );
                }
            }
        } else if self.active_tab == 0 && !self.installs.is_empty() {
            let ay = footer_y - 14.0 - 48.0;
            canvas.fill_rect(RectF::new(pad_x, ay - 10.0, content_w, 1.0), p.separator);
            let sel_entry = self.installs.get(self.selected);
            let sel_installed = sel_entry.is_some_and(|e| e.is_installed);
            let sel_local = sel_entry.is_some_and(|e| e.is_local);
            let sel_status = sel_entry.map(|e| e.bundle_status.clone()).unwrap_or(BundleStatus::NotInstalled);
            let sel_deletable_isolated = sel_entry
                .filter(|e| e.is_local)
                .and_then(|e| resolve_isolated_root(&e.exe))
                .is_some();
            let mut ax = pad_x;
            match sel_status {
                BundleStatus::NotInstalled => {
                    let lbl = lang.install_btn();
                    let w = Self::measure_filled_button_w(&canvas, lbl, true, 180.0);
                    let rc = RectF::new(ax, ay, w, 48.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        rc,
                        "file_download",
                        lbl,
                        p.green,
                        &HitId::ActionPrimary,
                    );
                    ax += rc.w + 10.0;
                }
                BundleStatus::UpdateAvailable { .. } => {
                    let upd_lbl = lang.update_btn();
                    let upd_w = Self::measure_filled_button_w(&canvas, upd_lbl, true, 118.0);
                    let upd_rc = RectF::new(ax, ay, upd_w, 48.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        upd_rc,
                        "file_download",
                        upd_lbl,
                        p.blue,
                        &HitId::ActionUpdate,
                    );
                    ax += upd_rc.w + 10.0;

                    let rep_lbl = lang.repair_short_btn();
                    let rep_w = Self::measure_icon_button_w(&canvas, rep_lbl, 108.0);
                    let rep_rc = RectF::new(ax, ay, rep_w, 48.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        rep_rc,
                        "build",
                        rep_lbl,
                        &HitId::ActionRepair,
                        false,
                    );
                    ax += rep_rc.w + 10.0;
                }
                BundleStatus::NeedsRepair { .. } => {
                    let rep_lbl = lang.repair_short_btn();
                    let rep_w = Self::measure_filled_button_w(&canvas, rep_lbl, true, 118.0);
                    let rep_rc = RectF::new(ax, ay, rep_w, 48.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        rep_rc,
                        "build",
                        rep_lbl,
                        p.yellow,
                        &HitId::ActionRepair,
                    );
                    ax += rep_rc.w + 10.0;

                    let upd_lbl = lang.update_btn();
                    let upd_w = Self::measure_icon_button_w(&canvas, upd_lbl, 108.0);
                    let upd_rc = RectF::new(ax, ay, upd_w, 48.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        upd_rc,
                        "file_download",
                        upd_lbl,
                        &HitId::ActionUpdate,
                        false,
                    );
                    ax += upd_rc.w + 10.0;
                }
                BundleStatus::UpToDate { .. } => {
                    let rep_lbl = lang.repair_short_btn();
                    let rep_w = Self::measure_filled_button_w(&canvas, rep_lbl, true, 112.0);
                    let rep_rc = RectF::new(ax, ay, rep_w, 48.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        rep_rc,
                        "build",
                        rep_lbl,
                        p.green,
                        &HitId::ActionRepair,
                    );
                    ax += rep_rc.w + 10.0;

                    let upd_lbl = lang.update_btn();
                    let upd_w = Self::measure_icon_button_w(&canvas, upd_lbl, 108.0);
                    let upd_rc = RectF::new(ax, ay, upd_w, 48.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        upd_rc,
                        "file_download",
                        upd_lbl,
                        &HitId::ActionUpdate,
                        false,
                    );
                    ax += upd_rc.w + 10.0;
                }
            }
            if sel_installed && !sel_local {
                let un_lbl = lang.uninstall_btn();
                let un_w = (canvas.measure_text_width(un_lbl, 15.0, true) + 56.0).max(114.0);
                let un_rc = RectF::new(ax, ay, un_w, 48.0);
                self.draw_danger_button(
                    &canvas,
                    &p,
                    un_rc,
                    "delete",
                    un_lbl,
                    &HitId::ActionUninstall,
                );
                ax += un_rc.w + 10.0;
            }
            if sel_local && sel_deletable_isolated {
                let del_lbl = lang.delete_isolated_btn();
                let del_w = (canvas.measure_text_width(del_lbl, 15.0, true) + 56.0).max(126.0);
                let del_rc = RectF::new(ax, ay, del_w, 48.0);
                self.draw_danger_button(
                    &canvas,
                    &p,
                    del_rc,
                    "delete",
                    del_lbl,
                    &HitId::ActionDeleteIsolated,
                );
                ax += del_rc.w + 10.0;
            }
            let _ = ax;
            let launch_lbl = lang.launch_btn();
            let launch_w = Self::measure_icon_button_w(&canvas, launch_lbl, 110.0);
            let launch_rc = RectF::new(pad_x + content_w - launch_w, ay, launch_w, 48.0);
            let iso_lbl = lang.create_isolated_btn();
            let iso_w = Self::measure_icon_button_w(&canvas, iso_lbl, 126.0);
            let iso_rc = RectF::new(launch_rc.x - 10.0 - iso_w, ay, iso_w, 48.0);
            self.draw_icon_button(
                &canvas,
                &p,
                iso_rc,
                "add",
                iso_lbl,
                &HitId::ActionCreateIsolated,
                false,
            );
            self.draw_icon_button(
                &canvas,
                &p,
                launch_rc,
                "play",
                launch_lbl,
                &HitId::ActionLaunch,
                false,
            );
        }

        // 6. Footer (translated from gui/gui.go footer())
        let f_repo = RectF::new(pad_x, footer_y, 76.0, footer_h);
        self.draw_link(&canvas, &p, f_repo, "GitHub", &HitId::FooterRepo);
        canvas.draw_text(
            "|",
            RectF::new(f_repo.x + f_repo.w + 2.0, footer_y, 12.0, footer_h),
            13.5,
            false,
            p.grey0,
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );
        let f_sup = RectF::new(f_repo.x + f_repo.w + 18.0, footer_y, 118.0, footer_h);
        self.draw_link(&canvas, &p, f_sup, "Vencord.dev", &HitId::FooterSupport);

        // Right-aligned tabs & data folder
        let logs_lbl = lang.tab_logs();
        let logs_w = (canvas.measure_text_width(logs_lbl, 13.5, true) + 22.0).max(58.0);
        let logs_rc = RectF::new(pad_x + content_w - logs_w, footer_y, logs_w, footer_h);
        self.draw_tab(&canvas, &p, logs_rc, logs_lbl, self.active_tab == 1, &HitId::TabLogs);
        let inst_lbl = lang.tab_installs();
        let inst_w = (canvas.measure_text_width(inst_lbl, 13.5, true) + 22.0).max(66.0);
        let inst_rc = RectF::new(logs_rc.x - 4.0 - inst_w, footer_y, inst_w, footer_h);
        self.draw_tab(
            &canvas,
            &p,
            inst_rc,
            inst_lbl,
            self.active_tab == 0,
            &HitId::TabInstalls,
        );
        canvas.draw_text(
            "|",
            RectF::new(inst_rc.x - 16.0, footer_y, 12.0, footer_h),
            13.5,
            false,
            p.grey0,
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );
        let data_lbl = lang.install_folder();
        let data_w = (canvas.measure_text_width(data_lbl, 13.5, false) + 42.0).max(120.0);
        let data_rc = RectF::new(inst_rc.x - 20.0 - data_w, footer_y, data_w, footer_h);
        if self.is_hovered(&HitId::FooterDataDir) {
            canvas.fill_round_rect(data_rc, 6.0, p.blue.with_alpha(0.14));
        }
        canvas.draw_icon("folder_open", data_rc.x + 8.0, data_rc.y + 8.0, 17.0, p.blue);
        canvas.draw_text(
            data_lbl,
            RectF::new(data_rc.x + 30.0, data_rc.y, data_rc.w - 32.0, data_rc.h),
            13.5,
            false,
            p.blue,
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );
        self.add_hit(HitId::FooterDataDir, data_rc);

        // Toast notification
        if let Some((ref msg, _)) = self.toast {
            let tw = (canvas.measure_text_width(msg, 13.5, true) + 36.0).clamp(180.0, 520.0);
            let tx = (w - tw) * 0.5;
            let ty = footer_y - 52.0;
            let trc = RectF::new(tx, ty, tw, 36.0);
            canvas.fill_round_rect(trc, 8.0, p.bg0);
            canvas.stroke_round_rect(trc, 8.0, p.border, 1.0);
            canvas.draw_text(
                msg,
                trc,
                13.5,
                true,
                p.fg1,
                ALIGN_CENTER,
                ALIGN_CENTER,
                true,
            );
        }

        // Language dropdown menu overlay
        if self.lang_menu_open && self.dialog.is_none() {
            let item_h = 30.0;
            let menu_pad = 6.0;
            let max_item_w = Lang::ALL
                .iter()
                .map(|l| canvas.measure_text_width(l.native_name(), 12.5, *l == lang))
                .fold(0.0f32, f32::max);
            let menu_w = (max_item_w + 46.0).max(lang_w).max(148.0);
            let menu_h = menu_pad * 2.0 + (Lang::ALL.len() as f32) * item_h;
            let menu_x = (lang_rc.x + lang_rc.w - menu_w).max(pad_x);
            let menu_y = lang_rc.y + lang_rc.h + 4.0;
            let menu_rc = RectF::new(menu_x, menu_y, menu_w, menu_h);
            canvas.fill_round_rect(menu_rc, 10.0, p.bg_current);
            canvas.stroke_round_rect(menu_rc, 10.0, p.border, 1.0);
            for (idx, &opt) in Lang::ALL.iter().enumerate() {
                let iy = menu_y + menu_pad + (idx as f32) * item_h;
                let item_rc = RectF::new(menu_x + 4.0, iy, menu_w - 8.0, item_h);
                let opt_id = HitId::LangOption(opt);
                let active = opt == lang;
                let hovered = self.is_hovered(&opt_id);
                if active {
                    canvas.fill_round_rect(item_rc, 6.0, p.purple.with_alpha(0.18));
                } else if hovered {
                    canvas.fill_round_rect(item_rc, 6.0, p.bg3);
                }
                canvas.draw_text(
                    opt.native_name(),
                    RectF::new(item_rc.x + 10.0, item_rc.y, item_rc.w - 32.0, item_rc.h),
                    12.5,
                    active,
                    if active { p.purple } else { p.fg1 },
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    true,
                );
                if active {
                    canvas.draw_icon(
                        "check_circle",
                        item_rc.x + item_rc.w - 22.0,
                        item_rc.y + (item_h - 14.0) * 0.5,
                        14.0,
                        p.purple,
                    );
                }
                self.add_hit(opt_id, item_rc);
            }
        }

        // Modal dialog overlay (translated from gui/dialogs.go showDialog())
        if let Some(ref dlg) = self.dialog.clone() {
            self.hits.clear();
            canvas.fill_rect(RectF::new(0.0, 0.0, w, h), theme::Rgba::rgba(0, 0, 0, 130));
            let title_icon = if dlg.is_error {
                Some("error")
            } else if dlg.is_success {
                Some("check_circle")
            } else if dlg.kind == DialogKind::PickInstallPath {
                Some("folder_open")
            } else if dlg.kind != DialogKind::Info {
                Some("warning")
            } else {
                None
            };
            let title_w = canvas.measure_text_width(&dlg.title, 22.0, true)
                + if title_icon.is_some() { 36.0 } else { 0.0 }
                + 52.0;
            let pick_cands = if dlg.kind == DialogKind::PickInstallPath {
                self.available_scanned_candidates()
            } else {
                Vec::new()
            };
            let btn_row_w = match dlg.kind {
                DialogKind::ConfirmCloseDiscord => {
                    Self::measure_filled_button_w(&canvas, lang.close_discord_continue_btn(), false, 180.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.cancel(), 96.0)
                        + 52.0
                }
                DialogKind::ConfirmRestoreNonPhoenix => {
                    Self::measure_filled_button_w(&canvas, lang.restore_non_phoenix_btn(), false, 160.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.keep_phoenix_btn(), 130.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.cancel(), 96.0)
                        + 52.0
                }
                DialogKind::ConfirmCreateIsolated => {
                    Self::measure_filled_button_w(&canvas, lang.use_default_folder_btn(), false, 150.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.choose_folder_btn(), 140.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.cancel(), 96.0)
                        + 52.0
                }
                DialogKind::ConfirmDeleteIsolated => {
                    Self::measure_filled_button_w(&canvas, lang.delete_btn(), false, 130.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.cancel(), 96.0)
                        + 52.0
                }
                DialogKind::PickInstallPath => {
                    let mut w_sum = Self::measure_filled_button_w(&canvas, lang.browse_manual_btn(), false, 140.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.cancel(), 96.0)
                        + 52.0;
                    if !self.hidden_paths.is_empty() {
                        w_sum += Self::measure_icon_button_w(&canvas, lang.show_all_hidden_btn(), 120.0) + 10.0;
                    }
                    w_sum
                }
                DialogKind::Info => {
                    let ok_w = Self::measure_filled_button_w(&canvas, lang.ok(), false, 100.0);
                    if dlg.details.is_empty() {
                        ok_w + 52.0
                    } else {
                        ok_w + 10.0 + Self::measure_icon_button_w(&canvas, lang.copy_details(), 140.0) + 52.0
                    }
                }
            };
            let dw = if dlg.kind == DialogKind::PickInstallPath {
                (w - 80.0).clamp(520.0, 680.0).max(title_w.min(w - 40.0)).max(btn_row_w.min(w - 40.0))
            } else {
                (w - 80.0).clamp(360.0, 680.0).max(title_w.min(w - 40.0)).max(btn_row_w.min(w - 40.0))
            };
            let dh = if dlg.kind == DialogKind::PickInstallPath {
                let shown = pick_cands.len().min(5);
                let list_h = if shown == 0 { 68.0 } else { (shown as f32) * 56.0 + 12.0 };
                (170.0 + list_h).min(h - 48.0)
            } else if dlg.details.is_empty() {
                226.0
            } else {
                324.0
            };
            let dx = (w - dw) * 0.5;
            let dy = (h - dh) * 0.5;
            let drc = RectF::new(dx, dy, dw, dh);
            canvas.fill_round_rect(drc, 14.0, p.bg_current);
            canvas.stroke_round_rect(drc, 14.0, p.border, 1.0);

            let title_color = if dlg.is_error {
                p.red
            } else if dlg.is_success {
                p.green
            } else if dlg.kind == DialogKind::PickInstallPath || dlg.kind == DialogKind::Info {
                p.purple
            } else {
                p.yellow
            };
            let mut tx = dx + 26.0;
            if let Some(ic) = title_icon {
                canvas.draw_icon(ic, tx, dy + 24.0, 26.0, title_color);
                tx += 36.0;
            }
            canvas.draw_text(
                &dlg.title,
                RectF::new(tx, dy + 20.0, dw - (tx - dx) - 24.0, 34.0),
                22.0,
                true,
                title_color,
                ALIGN_NEAR,
                ALIGN_CENTER,
                true,
            );
            canvas.draw_text(
                &dlg.message,
                RectF::new(dx + 26.0, dy + 66.0, dw - 52.0, 72.0),
                14.5,
                false,
                p.fg0,
                ALIGN_NEAR,
                ALIGN_NEAR,
                false,
            );
            if !dlg.details.is_empty() {
                let det_box = RectF::new(dx + 26.0, dy + 136.0, dw - 52.0, 96.0);
                canvas.fill_round_rect(det_box, 10.0, p.bg0);
                canvas.stroke_round_rect(det_box, 10.0, p.separator, 1.0);
                canvas.draw_text(
                    &dlg.details,
                    RectF::new(det_box.x + 12.0, det_box.y + 10.0, det_box.w - 24.0, det_box.h - 20.0),
                    12.5,
                    false,
                    p.fg1,
                    ALIGN_NEAR,
                    ALIGN_NEAR,
                    false,
                );
            }
            match dlg.kind {
                DialogKind::ConfirmCloseDiscord => {
                    let close_lbl = lang.close_discord_continue_btn();
                    let close_w = Self::measure_filled_button_w(&canvas, close_lbl, false, 180.0);
                    let close_rc = RectF::new(dx + 26.0, dy + dh - 60.0, close_w, 40.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        close_rc,
                        "",
                        close_lbl,
                        p.yellow,
                        &HitId::DialogConfirmClose,
                    );
                    let cancel_lbl = lang.cancel();
                    let cancel_w = Self::measure_icon_button_w(&canvas, cancel_lbl, 96.0);
                    let cancel_rc = RectF::new(close_rc.x + close_rc.w + 10.0, close_rc.y, cancel_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        cancel_rc,
                        "close",
                        cancel_lbl,
                        &HitId::DialogCancel,
                        false,
                    );
                }
                DialogKind::ConfirmRestoreNonPhoenix => {
                    let restore_lbl = lang.restore_non_phoenix_btn();
                    let restore_w = Self::measure_filled_button_w(&canvas, restore_lbl, false, 160.0);
                    let restore_rc = RectF::new(dx + 26.0, dy + dh - 60.0, restore_w, 40.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        restore_rc,
                        "",
                        restore_lbl,
                        p.yellow,
                        &HitId::DialogUninstallRestore,
                    );
                    let keep_lbl = lang.keep_phoenix_btn();
                    let keep_w = Self::measure_icon_button_w(&canvas, keep_lbl, 130.0);
                    let keep_rc = RectF::new(restore_rc.x + restore_rc.w + 10.0, restore_rc.y, keep_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        keep_rc,
                        "delete",
                        keep_lbl,
                        &HitId::DialogUninstallKeepPhoenix,
                        false,
                    );
                    let cancel_lbl = lang.cancel();
                    let cancel_w = Self::measure_icon_button_w(&canvas, cancel_lbl, 96.0);
                    let cancel_rc = RectF::new(keep_rc.x + keep_rc.w + 10.0, restore_rc.y, cancel_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        cancel_rc,
                        "close",
                        cancel_lbl,
                        &HitId::DialogCancel,
                        false,
                    );
                }
                DialogKind::ConfirmCreateIsolated => {
                    let def_lbl = lang.use_default_folder_btn();
                    let def_w = Self::measure_filled_button_w(&canvas, def_lbl, false, 150.0);
                    let def_rc = RectF::new(dx + 26.0, dy + dh - 60.0, def_w, 40.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        def_rc,
                        "",
                        def_lbl,
                        p.green,
                        &HitId::DialogCreateIsoDefault,
                    );
                    let pick_lbl = lang.choose_folder_btn();
                    let pick_w = Self::measure_icon_button_w(&canvas, pick_lbl, 140.0);
                    let pick_rc = RectF::new(def_rc.x + def_rc.w + 10.0, def_rc.y, pick_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        pick_rc,
                        "folder_open",
                        pick_lbl,
                        &HitId::DialogCreateIsoCustom,
                        false,
                    );
                    let cancel_lbl = lang.cancel();
                    let cancel_w = Self::measure_icon_button_w(&canvas, cancel_lbl, 96.0);
                    let cancel_rc = RectF::new(pick_rc.x + pick_rc.w + 10.0, def_rc.y, cancel_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        cancel_rc,
                        "close",
                        cancel_lbl,
                        &HitId::DialogCancel,
                        false,
                    );
                }
                DialogKind::ConfirmDeleteIsolated => {
                    let del_lbl = lang.delete_btn();
                    let del_w = Self::measure_filled_button_w(&canvas, del_lbl, false, 130.0);
                    let del_rc = RectF::new(dx + 26.0, dy + dh - 60.0, del_w, 40.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        del_rc,
                        "",
                        del_lbl,
                        p.red,
                        &HitId::DialogDeleteIsolatedConfirm,
                    );
                    let cancel_lbl = lang.cancel();
                    let cancel_w = Self::measure_icon_button_w(&canvas, cancel_lbl, 96.0);
                    let cancel_rc = RectF::new(del_rc.x + del_rc.w + 10.0, del_rc.y, cancel_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        cancel_rc,
                        "close",
                        cancel_lbl,
                        &HitId::DialogCancel,
                        false,
                    );
                }
                DialogKind::PickInstallPath => {
                    let list_x = dx + 26.0;
                    let list_y = dy + 114.0;
                    let list_w = dw - 52.0;
                    if pick_cands.is_empty() {
                        let empty_box = RectF::new(list_x, list_y, list_w, 56.0);
                        canvas.fill_round_rect(empty_box, 8.0, p.bg0);
                        canvas.draw_text(
                            lang.picker_empty_scanned(),
                            RectF::new(empty_box.x + 12.0, empty_box.y, empty_box.w - 24.0, empty_box.h),
                            13.0,
                            false,
                            p.grey2,
                            ALIGN_NEAR,
                            ALIGN_CENTER,
                            false,
                        );
                    } else {
                        for (i, cand) in pick_cands.iter().take(5).enumerate() {
                            let row_rc = RectF::new(list_x, list_y + (i as f32) * 56.0, list_w, 50.0);
                            let id = HitId::DialogPickScanned(i);
                            let hovered = self.is_hovered(&id);
                            canvas.fill_round_rect(
                                row_rc,
                                8.0,
                                if hovered { p.bg3 } else { p.bg0 },
                            );
                            canvas.stroke_round_rect(row_rc, 8.0, p.border, 1.0);
                            canvas.draw_icon("add", row_rc.x + 12.0, row_rc.y + 16.0, 18.0, p.green);
                            canvas.draw_text(
                                &cand.name,
                                RectF::new(row_rc.x + 38.0, row_rc.y + 6.0, row_rc.w - 50.0, 20.0),
                                13.5,
                                true,
                                p.fg1,
                                ALIGN_NEAR,
                                ALIGN_CENTER,
                                true,
                            );
                            canvas.draw_text(
                                &cand.exe.to_string_lossy(),
                                RectF::new(row_rc.x + 38.0, row_rc.y + 26.0, row_rc.w - 50.0, 18.0),
                                11.5,
                                false,
                                p.grey2,
                                ALIGN_NEAR,
                                ALIGN_CENTER,
                                true,
                            );
                            self.add_hit(id, row_rc);
                        }
                    }
                    let browse_lbl = lang.browse_manual_btn();
                    let browse_w = Self::measure_filled_button_w(&canvas, browse_lbl, false, 140.0);
                    let browse_rc = RectF::new(dx + 26.0, dy + dh - 60.0, browse_w, 40.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        browse_rc,
                        "",
                        browse_lbl,
                        p.purple,
                        &HitId::DialogBrowseManual,
                    );
                    let mut next_x = browse_rc.x + browse_rc.w + 10.0;
                    if !self.hidden_paths.is_empty() {
                        let show_lbl = lang.show_all_hidden_btn();
                        let show_w = Self::measure_icon_button_w(&canvas, show_lbl, 120.0);
                        let show_rc = RectF::new(next_x, browse_rc.y, show_w, 40.0);
                        self.draw_icon_button(
                            &canvas,
                            &p,
                            show_rc,
                            "refresh",
                            show_lbl,
                            &HitId::DialogShowHidden,
                            false,
                        );
                        next_x = show_rc.x + show_rc.w + 10.0;
                    }
                    let cancel_lbl = lang.cancel();
                    let cancel_w = Self::measure_icon_button_w(&canvas, cancel_lbl, 96.0);
                    let cancel_rc = RectF::new(next_x, browse_rc.y, cancel_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        cancel_rc,
                        "close",
                        cancel_lbl,
                        &HitId::DialogCancel,
                        false,
                    );
                }
                DialogKind::Info => {
                    let ok_lbl = lang.ok();
                    let ok_w = Self::measure_filled_button_w(&canvas, ok_lbl, false, 100.0);
                    let ok_rc = RectF::new(dx + 26.0, dy + dh - 60.0, ok_w, 40.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        ok_rc,
                        "",
                        ok_lbl,
                        p.purple,
                        &HitId::DialogOk,
                    );
                    if !dlg.details.is_empty() {
                        let cp_lbl = lang.copy_details();
                        let cp_w = Self::measure_icon_button_w(&canvas, cp_lbl, 140.0);
                        let cp_rc = RectF::new(ok_rc.x + ok_rc.w + 10.0, ok_rc.y, cp_w, 40.0);
                        self.draw_icon_button(
                            &canvas,
                            &p,
                            cp_rc,
                            "content_copy",
                            cp_lbl,
                            &HitId::DialogCopyError,
                            false,
                        );
                    }
                }
            }
        }
    }

    fn measure_icon_button_w(canvas: &Canvas, label: &str, min_w: f32) -> f32 {
        (canvas.measure_text_width(label, 14.5, true) + 56.0).max(min_w)
    }

    fn measure_filled_button_w(canvas: &Canvas, label: &str, has_icon: bool, min_w: f32) -> f32 {
        let extra = if has_icon { 64.0 } else { 36.0 };
        (canvas.measure_text_width(label, 15.0, true) + extra).max(min_w)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_icon_button(
        &mut self,
        canvas: &Canvas,
        p: &Palette,
        rc: RectF,
        icon: &str,
        label: &str,
        id: &HitId,
        disabled: bool,
    ) {
        let hovered = !disabled && self.is_hovered(id);
        if hovered {
            canvas.fill_round_rect(rc, 9.0, p.bg3);
        }
        canvas.stroke_round_rect(rc, 9.0, p.border, 1.0);
        let color = if disabled { p.grey0 } else { p.fg1 };
        canvas.draw_icon(icon, rc.x + 12.0, rc.y + (rc.h - 19.0) * 0.5, 19.0, color);
        canvas.draw_text(
            label,
            RectF::new(rc.x + 36.0, rc.y, rc.w - 44.0, rc.h),
            14.5,
            true,
            color,
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );
        if !disabled
            && (self.dialog.is_none()
                || matches!(
                    id,
                    HitId::DialogCancel
                        | HitId::DialogCopyError
                        | HitId::DialogUninstallKeepPhoenix
                ))
        {
            self.add_hit(id.clone(), rc);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_filled_button(
        &mut self,
        canvas: &Canvas,
        p: &Palette,
        rc: RectF,
        icon: &str,
        label: &str,
        accent: theme::Rgba,
        id: &HitId,
    ) {
        let hovered = self.is_hovered(id);
        let bg = if hovered { accent.mix_black(0.12) } else { accent };
        canvas.fill_round_rect(rc, 10.0, bg);
        if icon.is_empty() {
            canvas.draw_text(label, rc, 15.0, true, p.bg0, ALIGN_CENTER, ALIGN_CENTER, true);
        } else {
            canvas.draw_icon(icon, rc.x + 16.0, rc.y + (rc.h - 20.0) * 0.5, 20.0, p.bg0);
            canvas.draw_text(
                label,
                RectF::new(rc.x + 40.0, rc.y, rc.w - 50.0, rc.h),
                15.0,
                true,
                p.bg0,
                ALIGN_CENTER,
                ALIGN_CENTER,
                true,
            );
        }
        if self.dialog.is_none()
            || matches!(
                id,
                HitId::DialogOk | HitId::DialogConfirmClose | HitId::DialogUninstallRestore
            )
        {
            self.add_hit(id.clone(), rc);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_danger_button(
        &mut self,
        canvas: &Canvas,
        p: &Palette,
        rc: RectF,
        icon: &str,
        label: &str,
        id: &HitId,
    ) {
        let hovered = self.is_hovered(id);
        if hovered {
            canvas.fill_round_rect(rc, 10.0, p.bg_red);
        }
        canvas.stroke_round_rect(rc, 10.0, p.red.with_alpha(0.55), 1.0);
        canvas.draw_icon(icon, rc.x + 14.0, rc.y + (rc.h - 20.0) * 0.5, 20.0, p.red);
        canvas.draw_text(
            label,
            RectF::new(rc.x + 38.0, rc.y, rc.w - 48.0, rc.h),
            15.0,
            true,
            p.red,
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );
        if self.dialog.is_none() {
            self.add_hit(id.clone(), rc);
        }
    }

    fn draw_link(&mut self, canvas: &Canvas, p: &Palette, rc: RectF, label: &str, id: &HitId) {
        if self.is_hovered(id) {
            canvas.fill_round_rect(rc, 6.0, p.blue.with_alpha(0.16));
        }
        canvas.draw_text(
            label,
            RectF::new(rc.x + 6.0, rc.y, rc.w - 24.0, rc.h),
            13.5,
            false,
            p.blue,
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );
        canvas.draw_icon("open_in_new", rc.x + rc.w - 19.0, rc.y + 10.0, 14.0, p.blue);
        if self.dialog.is_none() {
            self.add_hit(id.clone(), rc);
        }
    }

    fn draw_tab(
        &mut self,
        canvas: &Canvas,
        p: &Palette,
        rc: RectF,
        label: &str,
        active: bool,
        id: &HitId,
    ) {
        if self.is_hovered(id) {
            canvas.fill_round_rect(rc, 6.0, p.bg3);
        }
        canvas.draw_text(
            label,
            rc,
            13.5,
            active,
            if active { p.purple } else { p.blue },
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );
        if self.dialog.is_none() {
            self.add_hit(id.clone(), rc);
        }
    }

    fn hit_test(&self, x: f32, y: f32) -> Option<HitId> {
        self.hits
            .iter()
            .rev()
            .find(|h| h.rect.contains(x, y))
            .map(|h| h.id.clone())
    }

    fn handle_click(&mut self, hwnd: Hwnd, id: HitId) {
        match id {
            HitId::ThemeSwitcher => {
                self.lang_menu_open = false;
                self.theme_source = self.theme_source.next();
                theme::apply_window_theme(hwnd, self.theme_source.is_dark());
                self.show_toast(
            self.lang
                .toast_theme_changed(self.lang.theme_label(self.theme_source.label())),
        );
            }
            HitId::LangSwitcher => {
                self.lang_menu_open = !self.lang_menu_open;
            }
            HitId::LangOption(chosen) => {
                self.lang_menu_open = false;
                self.lang = chosen;
                if let Some(ref mut gdi) = self.gdi {
                    gdi.set_lang(self.lang);
                }
                let wt = wide(self.lang.window_title());
                unsafe { SetWindowTextW(hwnd, wt.as_ptr()) };
                self.show_toast(self.lang.native_name());
            }
            HitId::NoticeToggle => {
                self.notice_open = !self.notice_open;
            }
            HitId::AddCustom => self.open_pick_install_dialog(),
            HitId::Refresh => {
                self.refresh_installs();
                self.show_toast(self.lang.toast_refreshed());
            }
            HitId::InstallRow(idx) => {
                self.selected = idx;
            }
            HitId::InstallRemove(idx) => {
                self.remove_install_at(idx);
            }
            HitId::ActionPrimary => self.request_install(hwnd, BundleOpMode::Install),
            HitId::ActionUpdate => self.request_install(hwnd, BundleOpMode::Update),
            HitId::ActionRepair => self.request_install(hwnd, BundleOpMode::Repair),
            HitId::ActionUninstall => self.request_uninstall(hwnd),
            HitId::ActionCreateIsolated => self.request_create_isolated(hwnd),
            HitId::ActionDeleteIsolated => self.request_delete_isolated(hwnd),
            HitId::ActionLaunch => self.launch_selected(),
            HitId::FooterRepo => open_url_or_path("https://github.com/Nickyangtpe/PhoenixVencord"),
            HitId::FooterSupport => open_url_or_path("https://vencord.dev"),
            HitId::FooterDataDir => {
                if let Some(d) = default_installed_dir() {
                    if d.is_dir() {
                        open_url_or_path(&d.to_string_lossy());
                    } else {
                        self.show_toast(self.lang.toast_no_install_folder());
                    }
                }
            }
            HitId::TabInstalls => self.active_tab = 0,
            HitId::TabLogs => {
                self.active_tab = 1;
                self.log_scroll_y = f32::MAX;
            }
            HitId::LogCopy => {
                let text = log_store::snapshot()
                    .into_iter()
                    .map(|e| e.format_line())
                    .collect::<Vec<_>>()
                    .join("\r\n");
                copy_to_clipboard(hwnd, &text);
                self.show_toast(self.lang.toast_logs_copied());
            }
            HitId::OpDetailsToggle => self.op_details_open = !self.op_details_open,
            HitId::DialogOk | HitId::DialogCancel => self.dialog = None,
            HitId::DialogUninstallRestore => {
                self.dialog = None;
                self.proceed_uninstall(hwnd, true);
            }
            HitId::DialogUninstallKeepPhoenix => {
                self.dialog = None;
                self.proceed_uninstall(hwnd, false);
            }
            HitId::DialogCreateIsoDefault => {
                self.dialog = None;
                self.start_create_isolated(hwnd, false);
            }
            HitId::DialogCreateIsoCustom => {
                self.dialog = None;
                self.start_create_isolated(hwnd, true);
            }
            HitId::DialogDeleteIsolatedConfirm => {
                self.dialog = None;
                self.proceed_delete_isolated(hwnd);
            }
            HitId::DialogPickScanned(idx) => {
                let picked = self.available_scanned_candidates().get(idx).cloned();
                self.dialog = None;
                if let Some(cand) = picked {
                    let key = cand.exe.to_string_lossy().to_ascii_lowercase();
                    self.hidden_paths
                        .retain(|p| p.to_string_lossy().to_ascii_lowercase() != key);
                    remove_hidden_path(&cand.exe);
                    self.refresh_installs();
                    if let Some(sel) = self
                        .installs
                        .iter()
                        .position(|e| e.exe.to_string_lossy().to_ascii_lowercase() == key)
                    {
                        self.selected = sel;
                    }
                    self.show_toast(self.lang.toast_added_custom());
                }
            }
            HitId::DialogBrowseManual => {
                self.dialog = None;
                self.browse_custom(hwnd);
            }
            HitId::DialogShowHidden => {
                clear_hidden_paths();
                self.hidden_paths.clear();
                self.dialog = None;
                self.refresh_installs();
                self.show_toast(self.lang.toast_refreshed());
            }
            HitId::DialogConfirmClose => {
                let pending = self.dialog.as_ref().and_then(|d| d.pending_op);
                self.dialog = None;
                match stop_running_discord_exes() {
                    Ok(n) => {
                        log_store::push(
                            LogLevel::Info,
                            "process",
                            self.lang.log_closed_processes(n),
                        );
                        self.refresh_installs();
                        match pending {
                            Some(PendingOp::Install(mode)) => self.start_install(hwnd, mode),
                            Some(PendingOp::Uninstall { restore_non_phoenix }) => {
                                self.start_uninstall(hwnd, restore_non_phoenix);
                            }
                            Some(PendingOp::DeleteIsolated) => {
                                self.start_delete_isolated(hwnd);
                            }
                            None => {}
                        }
                    }
                    Err(err) => {
                        log_store::push(LogLevel::Error, "process", err.clone());
                        self.dialog = Some(DialogState {
                            title: self.lang.err_close_discord_title().into(),
                            message: self.lang.err_close_discord_msg().into(),
                            details: err,
                            is_error: true,
                            is_success: false,
                            kind: DialogKind::Info,
                            pending_op: None,
                        });
                    }
                }
            }
            HitId::DialogCopyError => {
                if let Some(ref dlg) = self.dialog {
                    copy_to_clipboard(hwnd, &dlg.details);
                    self.show_toast(self.lang.toast_copied_clipboard());
                }
            }
        }
        unsafe { InvalidateRect(hwnd, std::ptr::null(), 0) };
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: Hwnd,
    msg: u32,
    w_param: usize,
    l_param: isize,
) -> isize {
    let app = if APP_PTR.is_null() {
        None
    } else {
        Some(&mut *APP_PTR)
    };
    match msg {
        WM_CREATE => {
            DragAcceptFiles(hwnd, 1);
            let dpi = GetDpiForWindow(hwnd);
            if let Some(a) = app {
                a.scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };
                theme::apply_window_theme(hwnd, a.theme_source.is_dark());
            }
            SetTimer(hwnd, TIMER_SPINNER_ID, 33, std::ptr::null());
            0
        }
        WM_SIZE => {
            if let Some(a) = app {
                let w = (l_param as u32 & 0xFFFF) as f32;
                let h = ((l_param as u32 >> 16) & 0xFFFF) as f32;
                if w > 0.0 && h > 0.0 {
                    a.width = w;
                    a.height = h;
                }
            }
            InvalidateRect(hwnd, std::ptr::null(), 0);
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PaintStruct = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if let Some(a) = app {
                let mut rc = Rect {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                GetClientRect(hwnd, &mut rc);
                let w = (rc.right - rc.left).max(1);
                let h = (rc.bottom - rc.top).max(1);
                a.width = w as f32;
                a.height = h as f32;
                let mem_dc = CreateCompatibleDC(hdc);
                let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
                let old = SelectObject(mem_dc, mem_bmp);
                a.render(mem_dc);
                BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, 0x00CC_0020 /* SRCCOPY */);
                SelectObject(mem_dc, old);
                DeleteObject(mem_bmp);
                DeleteDC(mem_dc);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_MOUSEMOVE => {
            if let Some(a) = app {
                let x = (l_param & 0xFFFF) as i16 as f32;
                let y = ((l_param >> 16) & 0xFFFF) as i16 as f32;
                a.mouse_x = x;
                a.mouse_y = y;
                if !a.tracking_leave {
                    let mut tme = TrackMouseEvent {
                        cb_size: std::mem::size_of::<TrackMouseEvent>() as u32,
                        dw_flags: TME_LEAVE,
                        hwnd_track: hwnd,
                        dw_hover_time: 0,
                    };
                    TrackMouseEvent(&mut tme);
                    a.tracking_leave = true;
                }
                let next_hover = a.hit_test(x, y);
                if next_hover != a.hovered {
                    a.hovered = next_hover;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                let cur = if a.hovered.is_some() { IDC_HAND } else { IDC_ARROW };
                SetCursor(LoadCursorW(std::ptr::null_mut(), cur as *const u16));
            }
            0
        }
        WM_MOUSELEAVE => {
            if let Some(a) = app {
                a.tracking_leave = false;
                if a.hovered.is_some() {
                    a.hovered = None;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_LBUTTONDOWN => {
            if let Some(a) = app {
                let x = (l_param & 0xFFFF) as i16 as f32;
                let y = ((l_param >> 16) & 0xFFFF) as i16 as f32;
                if let Some(id) = a.hit_test(x, y) {
                    if a.lang_menu_open
                        && !matches!(id, HitId::LangSwitcher | HitId::LangOption(_))
                    {
                        a.lang_menu_open = false;
                    }
                    a.handle_click(hwnd, id);
                } else if a.lang_menu_open {
                    a.lang_menu_open = false;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_MOUSEWHEEL => {
            if let Some(a) = app {
                let delta = ((w_param >> 16) & 0xFFFF) as i16 as f32 / 120.0;
                if a.active_tab == 1 {
                    a.log_scroll_y = (a.log_scroll_y - delta * 44.0).max(0.0);
                } else {
                    a.scroll_y = (a.scroll_y - delta * 48.0).max(0.0);
                }
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_DROPFILES => {
            if let Some(a) = app {
                let hdrop = w_param as *mut c_void;
                let count = DragQueryFileW(hdrop, 0xFFFF_FFFF, std::ptr::null_mut(), 0);
                for i in 0..count {
                    let len = DragQueryFileW(hdrop, i, std::ptr::null_mut(), 0);
                    if len > 0 {
                        let mut buf = vec![0u16; (len + 1) as usize];
                        DragQueryFileW(hdrop, i, buf.as_mut_ptr(), len + 1);
                        let path = PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
                        a.add_custom_path(path);
                    }
                }
                DragFinish(hdrop);
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_TIMER => {
            if let Some(a) = app {
                let mut redraw = false;
                if a.busy() {
                    a.spinner_angle = (a.spinner_angle + 12.0) % 360.0;
                    redraw = true;
                }
                if let Some((_, ref mut ticks)) = a.toast {
                    if *ticks <= 1 {
                        a.toast = None;
                        redraw = true;
                    } else {
                        *ticks -= 1;
                    }
                }
                if redraw {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_APP_WORKER_STATUS => {
            if let Some(a) = app {
                if let Ok(slot) = worker_status_slot().lock() {
                    if !slot.is_empty() {
                        a.op_stage = Some(slot.clone());
                    }
                }
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_APP_WORKER_DONE => {
            if let Some(a) = app {
                a.op_stage = None;
                let outcome = worker_done_slot().lock().ok().and_then(|mut s| s.take());
                a.refresh_installs();
                if let Some(out) = outcome {
                    match out.result {
                        Ok(msg) => {
                            log_store::push(LogLevel::Info, "install", a.lang.log_succeeded(&out.stage));
                            a.dialog = Some(DialogState {
                                title: a.lang.success_title().into(),
                                message: msg,
                                details: String::new(),
                                is_error: false,
                                is_success: true,
                                kind: DialogKind::Info,
                                pending_op: None,
                            });
                        }
                        Err(err) => {
                            log_store::push(LogLevel::Error, "install", err.clone());
                            a.dialog = Some(DialogState {
                                title: a.lang.failed_suffix(&out.stage),
                                message: a.lang.check_error_details().into(),
                                details: err,
                                is_error: true,
                                is_success: false,
                                kind: DialogKind::Info,
                                pending_op: None,
                            });
                        }
                    }
                }
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_CLOSE => {
            if let Some(a) = app {
                if a.busy() {
                    a.show_toast(a.lang.toast_op_in_progress());
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                    return 0;
                }
            }
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_SPINNER_ID);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

pub fn run_gui() {
    let mut state = Box::new(AppState::new());
    unsafe {
        APP_PTR = state.as_mut() as *mut AppState;
        let hinst = GetModuleHandleW(std::ptr::null());
        let icon = LoadIconW(hinst, 1usize as *const u16);
        let cls = wide("PhoenixVencordInstaller");
        let wc = WndClassExW {
            cb_size: std::mem::size_of::<WndClassExW>() as u32,
            style: 0x0003,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: icon,
            h_cursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW as *const u16),
            h_br_background: std::ptr::null_mut(),
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: cls.as_ptr(),
            h_icon_sm: icon,
        };
        RegisterClassExW(&wc);
        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        let x = ((sw - WINDOW_W) / 2).max(40);
        let y = ((sh - WINDOW_H) / 2).max(40);
        let title = wide(state.lang.window_title());
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            x,
            y,
            WINDOW_W,
            WINDOW_H,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null_mut(),
        );
        if hwnd.is_null() {
            eprintln!("{}", state.lang.window_create_failed());
            APP_PTR = std::ptr::null_mut();
            return;
        }
        if !icon.is_null() {
            SendMessageW(hwnd, WM_SETICON, 0, icon as isize);
            SendMessageW(hwnd, WM_SETICON, 1, icon as isize);
        }
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        let mut msg = std::mem::zeroed::<Msg>();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        APP_PTR = std::ptr::null_mut();
    }
    drop(state);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gruvbox_palette_light_and_dark_distinction() {
        let light = Palette::light();
        let dark = Palette::dark();
        assert!(!light.is_dark);
        assert!(dark.is_dark);
        assert_eq!(light.bg1.to_argb(), 0xFFF5_EDCA);
        assert_eq!(dark.bg1.to_argb(), 0xFF28_2828);
        assert_eq!(dark.purple.to_argb(), 0xFFD3_869B);
        assert_eq!(light.purple.to_argb(), 0xFF87_5273);
    }

    #[test]
    fn theme_source_cycles_and_reports_labels() {
        assert_eq!(ThemeSource::System.next(), ThemeSource::Light);
        assert_eq!(ThemeSource::Light.next(), ThemeSource::Dark);
        assert_eq!(ThemeSource::Dark.next(), ThemeSource::System);
        assert_eq!(ThemeSource::System.label(), "System");
        assert_eq!(ThemeSource::Light.label(), "Light");
        assert_eq!(ThemeSource::Dark.label(), "Dark");
    }

    #[test]
    fn log_store_records_and_slices_since_id() {
        let before = log_store::last_id();
        log_store::push(LogLevel::Info, "test-gui", "hello installer");
        let recent = log_store::since(before);
        assert!(!recent.is_empty());
        assert_eq!(recent.last().unwrap().category, "test-gui");
        assert_eq!(recent.last().unwrap().message, "hello installer");
    }

    #[test]
    fn rectf_hit_testing_matches_bounds() {
        let rc = RectF::new(10.0, 20.0, 100.0, 40.0);
        assert!(rc.contains(10.0, 20.0));
        assert!(rc.contains(110.0, 60.0));
        assert!(!rc.contains(9.9, 30.0));
        assert!(!rc.contains(50.0, 60.1));
    }

    #[test]
    fn i18n_maps_windows_lang_ids_and_detects_non_empty_strings() {
        assert_eq!(Lang::from_lang_id(0x0404), Lang::ZhTw); // zh-TW
        assert_eq!(Lang::from_lang_id(0x0C04), Lang::ZhTw); // zh-HK
        assert_eq!(Lang::from_lang_id(0x0804), Lang::ZhCn); // zh-CN
        assert_eq!(Lang::from_lang_id(0x0411), Lang::Ja);
        assert_eq!(Lang::from_lang_id(0x0412), Lang::Ko);
        assert_eq!(Lang::from_lang_id(0x0407), Lang::De);
        assert_eq!(Lang::from_lang_id(0x040C), Lang::Fr);
        assert_eq!(Lang::from_lang_id(0x0C0A), Lang::Es);
        assert_eq!(Lang::from_lang_id(0x0416), Lang::PtBr);
        assert_eq!(Lang::from_lang_id(0x0419), Lang::Ru);
        assert_eq!(Lang::from_lang_id(0x0409), Lang::En);

        let detected = Lang::detect();
        assert!(!detected.window_title().is_empty());
        assert!(!detected.unofficial_badge().is_empty());
        assert!(!detected.install_btn().is_empty());
        assert!(!detected.restore_non_phoenix_btn().is_empty());

        let mut cur = Lang::En;
        for _ in 0..Lang::ALL.len() {
            assert!(!cur.short_label().is_empty());
            assert!(!cur.native_name().is_empty());
            cur = cur.next();
        }
        assert_eq!(cur, Lang::En);
    }
}

