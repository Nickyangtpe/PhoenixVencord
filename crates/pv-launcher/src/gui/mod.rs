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

mod events;
mod gfx;
mod i18n;
mod log_store;
mod render;
mod system;
mod theme;
mod win32;

use system::{discover_local_installs, query_running_exes};
use win32::*;

use crate::discovery::{discover_official_discord_roots, normalize_discord_root};
use crate::{
    check_bundle_status, create_isolated_copy, create_isolated_standalone,
    default_discord_dir, default_installed_dir, delete_isolated_copy, discover_phoenix_under,
    install_bundle, install_installed_edition, is_allowed_phoenix_exe, is_dir_empty,
    is_isolated_local_exe, load_custom_paths, load_hidden_paths, remove_custom_path,
    remove_hidden_path, repair_installed_edition, repair_isolated_bundle, resolve_isolated_root,
    restore_non_phoenix_default, save_custom_path, save_hidden_path, uninstall_bundle,
    BundleStatus,
};
use gfx::{GdiPlus, RectF};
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
    Downgrade,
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
    ActionDowngrade,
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
            BundleOpMode::Downgrade => lang.stage_downgrading().to_string(),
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
                BundleOpMode::Downgrade => lang.action_verb_downgraded(),
                BundleOpMode::Install => lang.action_verb_installed(),
            };
            let res = if entry.is_local {
                match mode {
                    BundleOpMode::Repair => {
                        report(lang.status_msg_repairing_iso());
                        repair_isolated_bundle(&src, &dest, &entry.exe)
                    }
                    BundleOpMode::Update | BundleOpMode::Downgrade | BundleOpMode::Install => {
                        report(if mode == BundleOpMode::Downgrade {
                            lang.status_msg_downgrading()
                        } else {
                            lang.status_msg_updating_iso()
                        });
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
                    BundleOpMode::Downgrade => {
                        report(lang.status_msg_downgrading());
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

