//! PoC in-process loader for Discord Phoenix 2.0.101652 (isolated `local/` copy).
//!
//! `DllMain` synchronously parses the mapped PE and locates `ClientAccessGate`'s
//! reader with the same structural shape as Sunbird / PhoeCord (string anchor ->
//! page function -> inlined `cmp al, 2` call, or a <=64-byte stub two calls deep).
//! This runs before the client's startup code so the patch is in place in time.
//! A worker thread afterwards writes the log and, in hook mode, counts calls.
//!
//! Environment:
//!   PV_LOG   path of the log file (required for a useful run; empty = no log)
//!   PV_MODE  "probe" (default; locate only), "patch" (mov al,2; ret at entry),
//!            "hook" (access gate), "net-hook" (HTTP + Gateway counting detours),
//!            or "alloc-hook" (rust_alloc counting detour)
//!
//! Nothing here reads account data or tokens.

// Platform, OS, and diagnostics
#[path = "platform/build.rs"]
mod build;
#[path = "platform/crash_diag.rs"]
mod crash_diag;
#[path = "platform/isolated_singleton.rs"]
mod isolated_singleton;
#[path = "platform/no_activate.rs"]
mod no_activate;
#[path = "platform/ui.rs"]
mod ui;
#[path = "platform/win32.rs"]
pub(crate) mod win32;

// PE scanning, detours, and Discord hooks
#[path = "hooks/access_gate.rs"]
mod access_gate;
#[path = "hooks/delete_hooks.rs"]
mod delete_hooks;
#[path = "hooks/detour.rs"]
mod detour;
#[path = "hooks/gateway_hooks.rs"]
mod gateway_hooks;
#[path = "hooks/hook_registry.rs"]
pub mod hook_registry;
#[path = "hooks/sigscan.rs"]
mod sigscan;

// Network intercept and polling
#[path = "net/http_poll.rs"]
mod http_poll;
#[path = "net/http_send.rs"]
mod http_send;

// Media, backdrop, video/audio, and theme overlay
#[path = "media/backdrop.rs"]
pub(crate) mod backdrop;
#[path = "media/d3d11_video.rs"]
mod d3d11_video;
#[path = "media/theme_overlay.rs"]
mod theme_overlay;
#[path = "media/video_atlas_sink.rs"]
pub(crate) mod video_atlas_sink;
#[path = "media/video_audio.rs"]
pub(crate) mod video_audio;
#[path = "media/video_backdrop.rs"]
pub(crate) mod video_backdrop;

// Embedded GPUI settings, MCP, and plugin UI hooks
mod embedded;

pub(crate) use crash_diag::{install_crash_diagnostics, process_memory_bytes, ExceptionPointers};

pub(crate) use theme_overlay::{
    apply_theme_now, live_theme_colors, mark_theme_dirty, refresh_theme_overlay_from_host,
};

use detour::{apply_patch, install_counting_detour, install_observer_detour, HookTarget};
use pv_core::pv_log;
use pv_core::{
    logging as pvlog, Chain, Config, HostState, LogCategory, LogLevel, LoggingConfig,
};
use pv_plugins::builtin_plugins;
use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

type Handle = *mut c_void;
type Bool = i32;

const DLL_PROCESS_ATTACH: u32 = 1;

static EARLY_LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static ABI_LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static ABI_LINES_DROPPED: AtomicU64 = AtomicU64::new(0);
static ABI_LINES_TOTAL: AtomicU64 = AtomicU64::new(0);
const ABI_LINES_CAP: usize = 65_536;
static HOOK_HITS: AtomicU64 = AtomicU64::new(0);
static HTTP_SEND_HITS: AtomicU64 = AtomicU64::new(0);
static HTTP_POLL_HITS: AtomicU64 = AtomicU64::new(0);
static GW_SEND_TEXT_HITS: AtomicU64 = AtomicU64::new(0);
static GW_INFLATE_HITS: AtomicU64 = AtomicU64::new(0);
static GW_FRAME_HITS: AtomicU64 = AtomicU64::new(0);
static PENDING_DELETE_SUPPRESSED: AtomicU64 = AtomicU64::new(0);
static MANA_SET_HITS: AtomicU64 = AtomicU64::new(0);
static MANA_SYNC_HITS: AtomicU64 = AtomicU64::new(0);
static OVERLAY_RENDER_HITS: AtomicU64 = AtomicU64::new(0);
static ALLOC_HITS: AtomicU64 = AtomicU64::new(0);
static HOOK_MODE: Mutex<bool> = Mutex::new(false);
static NETSEND_MODE: Mutex<bool> = Mutex::new(false);
static ALLOC_MODE: Mutex<bool> = Mutex::new(false);
static ABI_PROBE_MODE: Mutex<bool> = Mutex::new(false);
static NET_ACTIVE_MODE: Mutex<bool> = Mutex::new(false);

// Target metadata is now version-dispatched via `crate::build::BuildProfile`.

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> Handle;
    fn CreateThread(
        lp_thread_attributes: *mut c_void,
        dw_stack_size: usize,
        lp_start_address: extern "system" fn(*mut c_void) -> u32,
        lp_parameter: *mut c_void,
        dw_creation_flags: u32,
        lp_thread_id: *mut u32,
    ) -> Handle;
    fn CloseHandle(h_object: Handle) -> Bool;
    fn VirtualQuery(
        lp_address: *const c_void,
        lp_buffer: *mut MemoryBasicInformation,
        dw_length: usize,
    ) -> usize;
    fn AddVectoredExceptionHandler(
        first: u32,
        handler: unsafe extern "system" fn(*mut ExceptionPointers) -> i32,
    ) -> Handle;
    fn GetModuleHandleExW(
        dw_flags: u32,
        lp_module_name: *const u16,
        ph_module: *mut Handle,
    ) -> Bool;
    fn GetModuleFileNameW(
        h_module: Handle,
        lp_filename: *mut u16,
        n_size: u32,
    ) -> u32;
    fn GetCurrentThreadId() -> u32;
    fn RtlCaptureStackBackTrace(
        frames_to_skip: u32,
        frames_to_capture: u32,
        back_trace: *mut *mut c_void,
        back_trace_hash: *mut u32,
    ) -> u16;
}

#[repr(C)]
struct MemoryBasicInformation {
    base_address: *mut c_void,
    allocation_base: *mut c_void,
    allocation_protect: u32,
    partition_id: u16,
    _pad: u16,
    region_size: usize,
    state: u32,
    protect: u32,
    mem_type: u32,
}

fn early_log(msg: impl Into<String>) {
    if let Ok(mut guard) = EARLY_LINES.lock() {
        guard.push(msg.into());
    }
}

fn install_logging_sink() {
    pvlog::set_sink(Box::new(|ev| {
        abi_log(pvlog::format_event(ev));
    }));
}

pub(crate) fn apply_logging_runtime(cfg: &LoggingConfig) {
    pvlog::apply_config(cfg);
}

#[no_mangle]
pub extern "system" fn DllMain(_hmodule: Handle, reason: u32, _reserved: *mut c_void) -> Bool {
    if reason == DLL_PROCESS_ATTACH {
        install_logging_sink();
        // Apply `[logging]` as early as possible so the master switch and
        // per-category overrides also govern startup/hook-install logs.
        let _ = pvlog::apply_from_config_file(&config_file_path());
        let mode = std::env::var("PV_MODE").unwrap_or_else(|_| "probe".into());
        pv_log!(
            LogCategory::Startup,
            LogLevel::Info,
            "pv-loader/dllmain",
            "DLL_PROCESS_ATTACH pid={} mode={}",
            std::process::id(),
            mode
        );
        if let Ok(mut guard) = HOOK_MODE.lock() {
            *guard = mode == "hook";
        }
        if let Ok(mut guard) = NETSEND_MODE.lock() {
            *guard = mode == "net-hook";
        }
        if let Ok(mut guard) = ALLOC_MODE.lock() {
            *guard = mode == "alloc-hook";
        }
        if let Ok(mut guard) = ABI_PROBE_MODE.lock() {
            *guard = mode == "abi-probe" || mode == "ui-probe";
        }
        if let Ok(mut guard) = NET_ACTIVE_MODE.lock() {
            *guard = mode == "net-active";
        }
        let started = Instant::now();
        match std::panic::catch_unwind(|| early_install(&mode)) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                early_log(format!("early_install failed: {e}"));
                pv_log!(
                    LogCategory::Startup,
                    LogLevel::Error,
                    "pv-loader/dllmain",
                    "early_install failed: {e}"
                );
            }
            Err(_) => {
                early_log("early_install panicked");
                pv_log!(
                    LogCategory::Startup,
                    LogLevel::Error,
                    "pv-loader/dllmain",
                    "early_install panicked"
                );
            }
        }
        let elapsed = started.elapsed().as_millis();
        early_log(format!("early_install took {} ms", elapsed));
        pv_log!(
            LogCategory::Startup,
            LogLevel::Info,
            "pv-loader/dllmain",
            "early_install finished in {elapsed} ms"
        );
        unsafe {
            let mut tid = 0u32;
            let h = CreateThread(
                std::ptr::null_mut(),
                0,
                worker,
                std::ptr::null_mut(),
                0,
                &mut tid,
            );
            if !h.is_null() {
                CloseHandle(h);
            }
        }
    }
    1
}

extern "system" fn worker(_param: *mut c_void) -> u32 {
    install_crash_diagnostics();
    pv_log!(
        LogCategory::Core,
        LogLevel::Info,
        "pv-loader/worker",
        "worker thread started pid={} log={:?}",
        std::process::id(),
        std::env::var_os("PV_LOG")
    );
    let net_active_mode = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    if net_active_mode && std::env::var_os("PV_NO_UI").is_none() {
        ui::spawn_settings_ui_thread();
    }
    if std::env::var_os("PV_NO_ACTIVATE").is_some() {
        no_activate::spawn_guard();
    }
    let log_path = std::env::var_os("PV_LOG").map(PathBuf::from);
    let mut file: Option<File> = None;
    if let Some(path) = log_path {
        let mut target_log = path.clone();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
            // Store each session's log in `<log_dir>/logs/pv-loader-<ts>-<pid>.log`
            // and compress every older `.log` in that folder to `.zip`.
            let logs_dir = parent.join("logs");
            let _ = std::fs::create_dir_all(&logs_dir);
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let session_log = logs_dir.join(format!("pv-loader-{ts}-{}.log", std::process::id()));
            rotate_and_compress_old_logs(&logs_dir, &session_log);
            std::env::set_var("PV_SESSION_LOG", &session_log);
            target_log = session_log;
        }
        match OpenOptions::new().create(true).append(true).open(&target_log) {
            Ok(f) => {
                file = Some(f);
                pv_log!(
                    LogCategory::Config,
                    LogLevel::Info,
                    "pv-loader/worker",
                    "log file opened path={}",
                    target_log.display()
                );
            }
            Err(e) => {
                pv_log!(
                    LogCategory::Config,
                    LogLevel::Error,
                    "pv-loader/worker",
                    "log file open failed path={} error={e}",
                    target_log.display()
                );
            }
        }
    }
    if net_active_mode && crate::embedded::mcp::load_mcp_config().enabled {
        match crate::embedded::mcp::start_server() {
            Ok(port) => early_log(format!(
                "MCP server auto-started on 127.0.0.1:{port}/mcp"
            )),
            Err(e) => early_log(format!("MCP server auto-start failed: {e}")),
        }
    }
    if let Some(f) = file.as_mut() {
        if let Ok(guard) = EARLY_LINES.lock() {
            let _ = writeln!(f, "pv-loader attached pid={} mode={}", std::process::id(), std::env::var("PV_MODE").unwrap_or_else(|_| "probe".into()));
            for line in guard.iter() {
                let _ = writeln!(f, "{line}");
            }
            let _ = f.flush();
        }
        let hook_mode = HOOK_MODE.lock().map(|g| *g).unwrap_or(false);
        let netsend_mode = NETSEND_MODE.lock().map(|g| *g).unwrap_or(false);
        let alloc_mode = ALLOC_MODE.lock().map(|g| *g).unwrap_or(false);
        let abi_probe_mode = ABI_PROBE_MODE.lock().map(|g| *g).unwrap_or(false);
        let net_active_mode = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
        if hook_mode || netsend_mode || alloc_mode || abi_probe_mode || net_active_mode {
            let _ = writeln!(
                f,
                "waiting for hook hits (access_gate={hook_mode}, net_hooks={netsend_mode}, rust_alloc={alloc_mode}, abi_probe={abi_probe_mode}, net_active={net_active_mode})..."
            );
            let _ = f.flush();
            let mut last_gate = 0u64;
            let mut last_http_send = 0u64;
            let mut last_http_poll = 0u64;
            let mut last_gw_send = 0u64;
            let mut last_gw_inflate = 0u64;
            let mut last_alloc = 0u64;
            let mut last_mem_priv = 0usize;
            let mut last_mem_tick = 0u64;
            for tick in 0u64.. {
                std::thread::sleep(Duration::from_millis(200));
                if abi_probe_mode || net_active_mode {
                    let lines: Vec<String> = match ABI_LINES.lock() {
                        Ok(mut guard) => {
                            if guard.is_empty() {
                                Vec::new()
                            } else {
                                guard.drain(..).collect()
                            }
                        }
                        Err(e) => e.into_inner().drain(..).collect(),
                    };
                    if !lines.is_empty() {
                        for line in lines {
                            let _ = writeln!(f, "{line}");
                        }
                        let _ = f.flush();
                    }
                    if tick % 1500 == 0 {
                        let total = ABI_LINES_TOTAL.load(Ordering::Relaxed);
                        let dropped = ABI_LINES_DROPPED.load(Ordering::Relaxed);
                        pv_log!(
                            LogCategory::Core,
                            LogLevel::Debug,
                            "pv-loader/worker",
                            "log drain heartbeat tick={tick} total_lines={total} dropped_lines={dropped}"
                        );
                        let _ = writeln!(
                            f,
                            "[mem] pid={} tick={tick} log_total={total} log_dropped={dropped}",
                            std::process::id()
                        );
                        let _ = f.flush();
                    }
                }
                if tick >= 150 && !net_active_mode {
                    break;
                }
                if hook_mode {
                    let hits = HOOK_HITS.load(Ordering::Relaxed);
                    if hits != last_gate {
                        let _ = writeln!(f, "access_gate hook hits: {hits}");
                        let _ = f.flush();
                        last_gate = hits;
                    }
                }
                if netsend_mode {
                    let hs = HTTP_SEND_HITS.load(Ordering::Relaxed);
                    let hp = HTTP_POLL_HITS.load(Ordering::Relaxed);
                    let gs = GW_SEND_TEXT_HITS.load(Ordering::Relaxed);
                    let gi = GW_INFLATE_HITS.load(Ordering::Relaxed);
                    if (hs, hp, gs, gi) != (last_http_send, last_http_poll, last_gw_send, last_gw_inflate) {
                        let _ = writeln!(
                            f,
                            "net hooks: http_send={hs} http_poll={hp} gateway_send_text={gs} gateway_inflate={gi}"
                        );
                        let _ = f.flush();
                        last_http_send = hs;
                        last_http_poll = hp;
                        last_gw_send = gs;
                        last_gw_inflate = gi;
                    }
                }
                if alloc_mode {
                    let hits = ALLOC_HITS.load(Ordering::Relaxed);
                    if hits != last_alloc {
                        let _ = writeln!(f, "rust_alloc hits: {hits}");
                        let _ = f.flush();
                        last_alloc = hits;
                    }
                }
                if net_active_mode {
                    if let Some((ws, priv_bytes)) = process_memory_bytes() {
                        let grew = priv_bytes >= last_mem_priv.saturating_add(256 * 1024 * 1024);
                        let first_baseline = last_mem_tick == 0 && tick >= 25;
                        let due = tick.saturating_sub(last_mem_tick) >= 1500;
                        if priv_bytes > 0 && (first_baseline || grew || due) {
                            let (row_hits, body_hits, del_rows, del_colors, edited_rows) =
                                crate::embedded::message_logger_ui::get_stats();
                            let _ = writeln!(
                                f,
                                "[mem] pid={} tick={tick} ws={}MB private={}MB mlui=[rows={row_hits} body={body_hits} del_rows={del_rows} del_colors={del_colors} edited_rows={edited_rows}]",
                                std::process::id(),
                                ws / 1_048_576,
                                priv_bytes / 1_048_576
                            );
                            let _ = f.flush();
                            pv_log!(
                                LogCategory::Memory,
                                LogLevel::Debug,
                                "pv-loader/memory",
                                "pid={} tick={tick} ws={}MB private={}MB rows={row_hits} body={body_hits} del_rows={del_rows} del_colors={del_colors} edited_rows={edited_rows}",
                                std::process::id(),
                                ws / 1_048_576,
                                priv_bytes / 1_048_576
                            );
                            last_mem_priv = priv_bytes;
                            last_mem_tick = tick;
                        }
                    }
                }
            }
            let _ = writeln!(
                f,
                "hook monitor finished: access_gate={last_gate} http_send={last_http_send} http_poll={last_http_poll} gateway_send_text={last_gw_send} gateway_inflate={last_gw_inflate} rust_alloc={last_alloc}"
            );
        }
        let _ = writeln!(f, "worker done");
        let _ = f.flush();
        pv_log!(
            LogCategory::Core,
            LogLevel::Info,
            "pv-loader/worker",
            "worker thread exiting pid={}",
            std::process::id()
        );
    }
    0
}

fn abi_log(msg: String) {
    ABI_LINES_TOTAL.fetch_add(1, Ordering::Relaxed);
    let flush_now = msg.starts_with("[emb]")
        || msg.starts_with("[video]")
        || msg.starts_with("[video-sink]");
    if let Ok(mut guard) = ABI_LINES.try_lock() {
        if guard.len() < ABI_LINES_CAP {
            guard.push(msg.clone());
        } else {
            let dropped = ABI_LINES_DROPPED.fetch_add(1, Ordering::Relaxed) + 1;
            if dropped.is_power_of_two() {
                guard.push(format!(
                    "[log] queue full (cap={ABI_LINES_CAP}), dropped {dropped} line(s) total; increase drain rate or level thresholds"
                ));
            }
        }
    }
    if flush_now {
        if let Some(path) = std::env::var_os("PV_LOG") {
            if !path.is_empty() {
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                {
                    use std::io::Write;
                    let _ = writeln!(f, "{msg}");
                    let _ = f.flush();
                }
            }
        }
    }
}

fn looks_like_user_ptr(p: usize) -> bool {
    (0x10000..=0x7FFF_FFFF_FFFF).contains(&p)
}

static PLUGIN_CHAIN: OnceLock<Chain> = OnceLock::new();
static HOST_STATE: OnceLock<Mutex<HostState>> = OnceLock::new();

fn plugin_chain() -> &'static Chain {
    PLUGIN_CHAIN.get_or_init(|| Chain::new(builtin_plugins()))
}

/// Resolve the persistent config file path: `PV_CONFIG` if set, otherwise
/// `config.toml` next to `pv_loader.dll` (or `%LOCALAPPDATA%\PhoenixVencord\config.toml`).
pub(crate) fn config_file_path() -> std::path::PathBuf {
    if let Some(p) = std::env::var_os("PV_CONFIG") {
        if !p.is_empty() {
            return std::path::PathBuf::from(p);
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return std::path::PathBuf::from(local)
            .join("PhoenixVencord")
            .join("config.toml");
    }
    std::path::PathBuf::from("config.toml")
}

fn rotate_and_compress_old_logs(logs_dir: &std::path::Path, active_file: &std::path::Path) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let active_name = active_file.file_name().map(|n| n.to_os_string());
    let dir = logs_dir.to_path_buf();
    let _ = std::thread::Builder::new()
        .name("pv-log-rotate".to_string())
        .spawn(move || {
            let Ok(rd) = std::fs::read_dir(&dir) else {
                return;
            };
            for ent in rd.flatten() {
                let path = ent.path();
                if !path.is_file() {
                    continue;
                }
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if ext != "log" {
                    continue;
                }
                if active_name.as_deref() == path.file_name() {
                    continue;
                }
                let zip_path = path.with_extension("zip");
                if zip_path.exists() {
                    continue;
                }
                let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                let Some(zip_name) = zip_path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                let ok = std::process::Command::new("tar.exe")
                    .args(["-a", "-c", "-f", zip_name, file_name])
                    .current_dir(&dir)
                    .creation_flags(CREATE_NO_WINDOW)
                    .status()
                    .is_ok_and(|s| s.success());
                if ok && zip_path.is_file() {
                    let _ = std::fs::remove_file(&path);
                }
            }
        });
}

/// Directory containing `config.toml`, `themes/`, and `quickCss.css`.
pub(crate) fn settings_dir() -> std::path::PathBuf {
    config_file_path()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| std::path::PathBuf::from("."))
}

/// Directory containing local `.theme.css` files.
pub(crate) fn themes_dir() -> std::path::PathBuf {
    settings_dir().join("themes")
}

const BUNDLED_PRESETS_ZIP: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bundled_presets.zip"));

/// Directory containing the shared Media Library (`items/`, `presets/`, `manifest.json`).
/// Placed directly under `settings_dir()` (`%LOCALAPPDATA%\PhoenixVencord\media-library`),
/// migrating any legacy `themes/media-library` folder automatically on first access.
pub(crate) fn media_library_dir() -> std::path::PathBuf {
    let dir = settings_dir().join("media-library");
    if !dir.exists() {
        let legacy = themes_dir().join("media-library");
        if legacy.is_dir() {
            let _ = std::fs::rename(&legacy, &dir);
        }
    }
    if !BUNDLED_PRESETS_ZIP.is_empty() {
        let presets_dir = dir.join("presets");
        let _ = std::fs::create_dir_all(&presets_dir);
        let target_zip = presets_dir.join("bundled-presets.zip");
        let need_write = std::fs::metadata(&target_zip)
            .map(|m| m.len() != BUNDLED_PRESETS_ZIP.len() as u64)
            .unwrap_or(true);
        if need_write {
            let _ = std::fs::remove_dir_all(presets_dir.join(".unpacked").join("bundled-presets"));
            let _ = std::fs::write(&target_zip, BUNDLED_PRESETS_ZIP);
        }
    }
    dir
}

fn load_config_from_env() -> Config {
    let path = config_file_path();
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| Config::from_toml(&s).ok())
        .unwrap_or_else(pv_plugins::default_config)
}

fn host_state() -> &'static Mutex<HostState> {
    HOST_STATE.get_or_init(|| {
        let cfg = load_config_from_env();
        pv_core::set_manual_language(cfg.language.as_deref());
        pvlog::apply_config(&cfg.logging);
        video_audio::sync_from_config(&cfg.video);
        embedded::notifications::install_listener();
        pv_log!(
            LogCategory::Config,
            LogLevel::Info,
            "pv-loader/config",
            "host_state initialized config={} logging.enabled={} logging.level={}",
            config_file_path().display(),
            cfg.logging.enabled,
            cfg.logging.level
        );
        Mutex::new(HostState::new(cfg))
    })
}

pub(crate) fn save_config_to_env() {
    let path = config_file_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut log_summary: Option<(bool, String, usize, usize)> = None;
    if let Ok(hs) = host_state().lock() {
        if let Ok(toml_str) = hs.config.to_toml() {
            match std::fs::write(&path, toml_str) {
                Ok(()) => {}
                Err(e) => {
                    pv_log!(
                        LogCategory::Config,
                        LogLevel::Warn,
                        "pv-loader/config",
                        "config save failed path={} error={e}",
                        path.display()
                    );
                }
            }
        }
        pvlog::apply_config(&hs.config.logging);
        video_audio::sync_from_config(&hs.config.video);
        video_backdrop::sync_audio_worker_if_enabled();
        log_summary = Some((
            hs.config.logging.enabled,
            hs.config.logging.level.clone(),
            hs.config.logging.categories.len(),
            hs.config.logging.plugins.len(),
        ));
    }
    if let Some((enabled, level, cats, plugins)) = log_summary {
        pv_log!(
            LogCategory::Config,
            LogLevel::Debug,
            "pv-loader/config",
            "config saved path={} logging.enabled={enabled} logging.level={level} category_overrides={cats} plugin_overrides={plugins}",
            path.display()
        );
    }
}

/// List local `.theme.css`, `.pvtheme`, and `.pvtheme.zip` files inside
/// `themes_dir()` sorted by filename.
pub(crate) fn list_local_themes() -> Vec<std::path::PathBuf> {
    let dir = themes_dir();
    let _ = std::fs::create_dir_all(&dir);
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                    let lower = name.to_ascii_lowercase();
                    if lower.ends_with(".theme.css") || pv_core::is_theme_pack_path(&p) {
                        out.push(p);
                    }
                }
            }
        }
    }
    out.sort();
    out
}

const MAX_PENDING_REST_WORKERS: usize = 12;
const MAX_PENDING_REST_QUEUE: usize = 256;
const MAX_SYNTHETIC_VU_SEEN: usize = 512;

struct PendingRestItem {
    req: pv_core::PendingRestRequest,
    priority: bool,
}

#[derive(Default)]
struct PendingRestQueue {
    items: std::collections::VecDeque<PendingRestItem>,
    active_workers: usize,
}

#[derive(Default)]
struct SyntheticVuSeen {
    set: std::collections::HashSet<String>,
    order: std::collections::VecDeque<String>,
}

fn pending_rest_queue() -> &'static Mutex<PendingRestQueue> {
    static Q: OnceLock<Mutex<PendingRestQueue>> = OnceLock::new();
    Q.get_or_init(|| Mutex::new(PendingRestQueue::default()))
}

fn mark_synthetic_vu_queued(uid: &str) -> bool {
    static SEEN: OnceLock<Mutex<SyntheticVuSeen>> = OnceLock::new();
    let m = SEEN.get_or_init(|| Mutex::new(SyntheticVuSeen::default()));
    let Ok(mut g) = m.lock() else {
        return true;
    };
    if g.set.contains(uid) {
        return false;
    }
    while g.order.len() >= MAX_SYNTHETIC_VU_SEEN {
        if let Some(old) = g.order.pop_front() {
            g.set.remove(&old);
        } else {
            break;
        }
    }
    g.set.insert(uid.to_string());
    g.order.push_back(uid.to_string());
    true
}

fn maybe_queue_synthetic_user_update(
    user_obj: &serde_json::Value,
    priority: bool,
    via: &str,
) -> bool {
    let uid = user_obj.get("id").and_then(|v| v.as_str()).unwrap_or("");
    let has_name = user_obj.get("username").and_then(|v| v.as_str()).is_some();
    let is_self = gateway_hooks::current_user_id()
        .as_deref()
        .is_some_and(|me| me == uid);
    if uid.is_empty() || !has_name || is_self || !mark_synthetic_vu_queued(uid) {
        return false;
    }
    let synth = serde_json::json!({
        "op": 0,
        "t": "USER_UPDATE",
        "d": user_obj,
    });
    let Ok(json_str) = serde_json::to_string(&synth) else {
        return false;
    };
    if priority {
        gateway_hooks::enqueue_synthetic_gateway_json_front(json_str);
    } else {
        gateway_hooks::enqueue_synthetic_gateway_json(json_str);
    }
    abi_log(format!(
        "[validUser] queued synthetic USER_UPDATE{via} uid={uid} priority={priority}"
    ));
    true
}

fn run_one_pending_rest(item: PendingRestItem) {
    let PendingRestItem { req, priority } = item;
    let path = if req.route.starts_with('/') {
        req.route.clone()
    } else {
        format!("/{}", req.route)
    };
    let dreq = embedded::mcp::http::DiscordRequest {
        method: req.method.as_str(),
        path: &path,
        query: Vec::new(),
        body: req.body,
        audit_reason: None,
        idempotent: None,
    };
    match embedded::mcp::http::send_discord(dreq) {
        Ok(val) => {
            let clean_path = path.split('?').next().unwrap_or(&path);
            if req.method == pv_core::HttpMethod::Get && clean_path.starts_with("/users/") {
                let user_obj = val.get("user").unwrap_or(&val);
                if user_obj.get("id").is_some() {
                    pv_plugins::entity_cache::ingest_user(user_obj);
                    if req.plugin_id == "validUser" {
                        maybe_queue_synthetic_user_update(user_obj, priority, "");
                    }
                }
            }
            let mut body_json = Some(val);
            if let Ok(mut hs) = host_state().lock() {
                let _ = plugin_chain().run_rest_response(
                    &mut hs,
                    req.method,
                    &path,
                    200,
                    &mut body_json,
                );
                for line in hs.logs.drain(..) {
                    abi_log(format!("[plugin] {line}"));
                }
                let _ = hs.drain_pending_rest();
            }
            pv_log!(
                LogCategory::Rest,
                LogLevel::Info,
                "pv-loader/pending_rest",
                "dispatched plugin={} method={} path={path} priority={priority}",
                req.plugin_id,
                req.method.as_str()
            );
        }
        Err(e) => {
            let status = e.http_status.unwrap_or(500);
            if let Ok(mut hs) = host_state().lock() {
                let mut empty: Option<serde_json::Value> = None;
                let _ = plugin_chain().run_rest_response(
                    &mut hs,
                    req.method,
                    &path,
                    status,
                    &mut empty,
                );
                for line in hs.logs.drain(..) {
                    abi_log(format!("[plugin] {line}"));
                }
                let _ = hs.drain_pending_rest();
            }
            pv_log!(
                LogCategory::Rest,
                LogLevel::Warn,
                "pv-loader/pending_rest",
                "failed plugin={} method={} path={path} err={:?}",
                req.plugin_id,
                req.method.as_str(),
                e
            );
        }
    }
}

fn enqueue_pending_rest_items(items: Vec<PendingRestItem>) {
    if items.is_empty() {
        return;
    }
    let spawn_count = {
        let Ok(mut q) = pending_rest_queue().lock() else {
            return;
        };
        for item in items {
            if q.items.len() >= MAX_PENDING_REST_QUEUE {
                if item.priority {
                    q.items.pop_back();
                } else {
                    continue;
                }
            }
            if item.priority {
                q.items.push_front(item);
            } else {
                q.items.push_back(item);
            }
        }
        let needed = q.items.len().min(MAX_PENDING_REST_WORKERS);
        let to_spawn = needed.saturating_sub(q.active_workers);
        q.active_workers += to_spawn;
        to_spawn
    };
    for _ in 0..spawn_count {
        let spawned = std::thread::Builder::new()
            .name("pv-pending-rest".into())
            .spawn(|| loop {
                let next = {
                    let Ok(mut q) = pending_rest_queue().lock() else {
                        return;
                    };
                    if let Some(item) = q.items.pop_front() {
                        Some(item)
                    } else {
                        q.active_workers = q.active_workers.saturating_sub(1);
                        None
                    }
                };
                match next {
                    Some(item) => run_one_pending_rest(item),
                    None => break,
                }
            });
        if spawned.is_err() {
            if let Ok(mut q) = pending_rest_queue().lock() {
                q.active_workers = q.active_workers.saturating_sub(1);
            }
        }
    }
}

pub(crate) fn dispatch_pending_rest(pending: Vec<pv_core::PendingRestRequest>) {
    if pending.is_empty() {
        return;
    }
    let items = pending
        .into_iter()
        .map(|req| PendingRestItem {
            req,
            priority: false,
        })
        .collect();
    enqueue_pending_rest_items(items);
}

/// Queue a high-priority `validUser` lookup at the front of the REST pool and
/// synthetic gateway queue (for mention hover/interaction hooks).
pub(crate) fn dispatch_valid_user_priority(uid: String) {
    if uid.is_empty()
        || pv_plugins::valid_user::has_resolved_user(&uid)
        || !pv_plugins::valid_user::mark_in_flight_if_needed(&uid)
    {
        return;
    }
    let req = pv_core::PendingRestRequest {
        plugin_id: "validUser".to_string(),
        method: pv_core::HttpMethod::Get,
        route: format!("/users/{uid}"),
        body: None,
    };
    enqueue_pending_rest_items(vec![PendingRestItem {
        req,
        priority: true,
    }]);
}

/// Enable or disable QuickCSS without touching the selected local `.theme.css`
/// file (`theme.css_file`) or explicit token color overrides.
pub(crate) fn set_quickcss_enabled(on: bool) -> usize {
    if let Ok(mut hs) = host_state().lock() {
        if on {
            if hs.config.theme.css.is_none() {
                hs.config.theme.css = Some(String::new());
            }
        } else {
            hs.config.theme.css = None;
        }
    }
    save_config_to_env();
    refresh_theme_overlay_from_host();
    mark_theme_dirty();
    let _ = apply_theme_now();
    0
}

/// Open a file or directory using the Windows shell (best-effort, non-blocking).
pub(crate) fn open_path_in_shell(path: &std::path::Path) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer")
            .arg(path.as_os_str())
            .spawn();
    }
}

fn open_url_from_core(url: &str) -> bool {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(
                hwnd: isize,
                lp_operation: *const u16,
                lp_file: *const u16,
                lp_parameters: *const u16,
                lp_directory: *const u16,
                n_show_cmd: i32,
            ) -> isize;
        }

        let op: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
        let target: Vec<u16> = OsStr::new(url).encode_wide().chain(Some(0)).collect();
        // `ShellExecuteW` returns a value > 32 on success; values <= 32 indicate
        // missing association/handler (e.g. no default browser) or launch error.
        let res = unsafe {
            ShellExecuteW(
                0,
                op.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1, // SW_SHOWNORMAL
            )
        };
        if res <= 32 {
            abi_log(format!(
                "[url] ShellExecuteW failed code={res} url={url}"
            ));
            return false;
        }
        true
    }
    #[cfg(not(windows))]
    {
        let _ = url;
        false
    }
}

/// Export current `Config` as JSON to `<settings_dir>/vencord-backup.json`.
pub(crate) fn export_settings_json() -> Result<std::path::PathBuf, String> {
    let dir = settings_dir();
    let _ = std::fs::create_dir_all(&dir);
    let out_path = dir.join("vencord-backup.json");
    let json = host_state()
        .lock()
        .map_err(|_| "host state poisoned".to_string())?
        .config
        .to_json_pretty()
        .map_err(|e| e.to_string())?;
    std::fs::write(&out_path, json).map_err(|e| e.to_string())?;
    Ok(out_path)
}

/// Import `Config` from `<settings_dir>/vencord-backup.json`, persist to
/// `config.toml`, and refresh theme overlay.
pub(crate) fn import_settings_json() -> Result<std::path::PathBuf, String> {
    let in_path = settings_dir().join("vencord-backup.json");
    let raw = std::fs::read_to_string(&in_path).map_err(|e| format!("{}: {e}", in_path.display()))?;
    let parsed = Config::from_json(&raw).map_err(|e| e.to_string())?;
    {
        let mut hs = host_state()
            .lock()
            .map_err(|_| "host state poisoned".to_string())?;
        hs.config = parsed;
    }
    save_config_to_env();
    refresh_theme_overlay_from_host();
    mark_theme_dirty();
    let _ = apply_theme_now();
    Ok(in_path)
}

fn redact_route_ids(route: &str) -> String {
    route
        .split('/')
        .map(|seg| {
            if !seg.is_empty() && seg.bytes().all(|b| b.is_ascii_digit()) {
                "<id>"
            } else {
                seg
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

unsafe fn try_read_rust_string(base_ptr: usize) -> Option<(usize, usize, String)> {
    if !memory_range_accessible(base_ptr, 3 * std::mem::size_of::<usize>(), false) {
        return None;
    }
    let words = std::slice::from_raw_parts(base_ptr as *const usize, 3);
    // Try (cap, ptr, len) first, then (ptr, cap, len)
    for (cap_i, ptr_i, len_i) in [(0, 1, 2), (1, 0, 2)] {
        let cap = words[cap_i];
        let ptr = words[ptr_i];
        let len = words[len_i];
        if looks_like_user_ptr(ptr)
            && len > 0
            && len <= cap
            && len <= 65536
            && memory_range_accessible(ptr, len, false)
        {
            let slice = std::slice::from_raw_parts(ptr as *const u8, len);
            if let Ok(s) = std::str::from_utf8(slice) {
                return Some((ptr_i, len, s.to_string()));
            }
        }
    }
    None
}

unsafe fn try_read_bytes_slice<'a>(base_ptr: usize) -> Option<&'a [u8]> {
    if !memory_range_accessible(base_ptr, 4 * std::mem::size_of::<usize>(), false) {
        return None;
    }
    let words = std::slice::from_raw_parts(base_ptr as *const usize, 4);
    // Confirmed `bytes::Bytes` layout on 2.0.101652: (vtable, ptr, len, data)
    let vtable = words[0];
    let ptr = words[1];
    let len = words[2];
    if looks_like_user_ptr(vtable)
        && looks_like_user_ptr(ptr)
        && len > 0
        && len <= 1024 * 1024
        && memory_range_accessible(ptr, len, false)
    {
        Some(std::slice::from_raw_parts(ptr as *const u8, len))
    } else {
        None
    }
}

fn memory_range_accessible(addr: usize, len: usize, write: bool) -> bool {
    if addr < 0x10000 || len == 0 {
        return false;
    }
    let Some(end) = addr.checked_add(len) else {
        return false;
    };
    let mut cur = addr;
    let mbi_size = std::mem::size_of::<MemoryBasicInformation>();
    while cur < end {
        let mut mbi: MemoryBasicInformation = unsafe { std::mem::zeroed() };
        let got = unsafe { VirtualQuery(cur as *const c_void, &mut mbi, mbi_size) };
        if got != mbi_size || mbi.state != 0x1000 {
            return false;
        }
        if (mbi.protect & 0x100) != 0 {
            return false; // PAGE_GUARD
        }
        let base_prot = mbi.protect & 0xFF;
        let writable = matches!(base_prot, 0x04 | 0x08 | 0x40 | 0x80);
        let readable = writable || matches!(base_prot, 0x02 | 0x20);
        if !readable || (write && !writable) {
            return false;
        }
        let Some(region_end) = (mbi.base_address as usize).checked_add(mbi.region_size) else {
            return false;
        };
        if region_end <= cur {
            return false;
        }
        cur = region_end;
    }
    true
}

unsafe fn try_rewrite_bytes_in_place(base_ptr: usize, new_bytes: &[u8]) -> bool {
    if !memory_range_accessible(base_ptr, 4 * std::mem::size_of::<usize>(), true) {
        return false;
    }
    let words = std::slice::from_raw_parts_mut(base_ptr as *mut usize, 4);
    let vtable = words[0];
    let ptr = words[1];
    let len = words[2];
    if !looks_like_user_ptr(vtable) || !looks_like_user_ptr(ptr) {
        return false;
    }
    if new_bytes.len() <= len {
        if !memory_range_accessible(ptr, new_bytes.len(), true) {
            return false;
        }
        std::ptr::copy_nonoverlapping(new_bytes.as_ptr(), ptr as *mut u8, new_bytes.len());
        words[2] = new_bytes.len();
        return true;
    }
    // Larger payload: replace with static Bytes vtable (0x181fb770, drop is no-op 0x224dd0).
    let base = GetModuleHandleW(std::ptr::null()) as usize;
    if base == 0 {
        return false;
    }
    let static_vt = base + build::current().rva_bytes_static_vtable;
    let leaked: &'static mut [u8] = Box::leak(new_bytes.to_vec().into_boxed_slice());
    words[0] = static_vt;
    words[1] = leaked.as_ptr() as usize;
    words[2] = leaked.len();
    words[3] = 0;
    true
}

unsafe fn try_rewrite_rust_string(base_ptr: usize, new_str: &str) -> bool {
    if !memory_range_accessible(base_ptr, 3 * std::mem::size_of::<usize>(), true) {
        return false;
    }
    let words = std::slice::from_raw_parts_mut(base_ptr as *mut usize, 3);
    // Confirmed layout on 2.0.101652: (cap, ptr, len)
    let cap = words[0];
    let ptr = words[1];
    let len = words[2];
    if !looks_like_user_ptr(ptr) || len == 0 || len > cap {
        return false;
    }
    if new_str.len() <= cap {
        if !memory_range_accessible(ptr, new_str.len(), true) {
            return false;
        }
        std::ptr::copy_nonoverlapping(new_str.as_ptr(), ptr as *mut u8, new_str.len());
        words[2] = new_str.len();
        return true;
    }
    let base = GetModuleHandleW(std::ptr::null()) as usize;
    if base == 0 {
        return false;
    }
    let alloc_fn: extern "C" fn(usize, usize) -> *mut u8 =
        std::mem::transmute(base + build::current().rva_rust_alloc);
    let new_cap = new_str.len().next_power_of_two().max(64);
    let new_ptr = alloc_fn(new_cap, 1);
    if new_ptr.is_null() {
        return false;
    }
    std::ptr::copy_nonoverlapping(new_str.as_ptr(), new_ptr, new_str.len());
    words[0] = new_cap;
    words[1] = new_ptr as usize;
    words[2] = new_str.len();
    true
}

#[no_mangle]
pub extern "system" fn pv_access_gate_hook() -> u32 {
    let n = HOOK_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    pv_log!(
        LogCategory::AccessGate,
        LogLevel::Debug,
        "pv-loader/access_gate",
        "pv_access_gate_hook invoked #{n} -> 2 (no gate)"
    );
    2
}

fn log_sections(image: &Image) {
    early_log(format!(
        "sections: text={:#x}+{:#x} rdata={:#x}+{:#x} pdata={:#x}+{:#x}",
        image.text.va,
        image.text.size,
        image.rdata.va,
        image.rdata.size,
        image.pdata.va,
        image.pdata.size
    ));
    pv_log!(
        LogCategory::Startup,
        LogLevel::Debug,
        "pv-loader/pe",
        "sections text={:#x}+{:#x} rdata={:#x}+{:#x} pdata={:#x}+{:#x}",
        image.text.va,
        image.text.size,
        image.rdata.va,
        image.rdata.size,
        image.pdata.va,
        image.pdata.size
    );
}

/// Applies the access-gate bypass for either the legacy 2.0.101652 anchor or
/// newer experiment-evaluator builds. Fails closed when nothing usable exists.
fn install_gate_bypass(image: &Image, mode: &str) -> Result<(), String> {
    pv_log!(
        LogCategory::AccessGate,
        LogLevel::Info,
        "pv-loader/access_gate",
        "install_gate_bypass mode={mode} base={:#x}",
        image.base
    );
    match locate_access_gate(image) {
        Ok(reader_rva) => {
            let base = image.base;
            let target = base + reader_rva as usize;
            early_log(format!("access_gate reader rva = {reader_rva:#x} va = {target:#x}"));
            let bytes = unsafe { std::slice::from_raw_parts(target as *const u8, 16) };
            early_log(format!("reader prologue: {}", hex(bytes)));
            pv_log!(
                LogCategory::AccessGate,
                LogLevel::Info,
                "pv-loader/access_gate",
                "legacy reader anchor found rva={reader_rva:#x} va={target:#x} prologue={}",
                hex(bytes)
            );

            match mode {
                "patch" | "net-active" => {
                    apply_patch(target, &[0xB0, 0x02, 0xC3])?;
                    early_log("patched entry to B0 02 C3 (mov al,2; ret)");
                    pv_log!(
                        LogCategory::AccessGate,
                        LogLevel::Info,
                        "pv-loader/access_gate",
                        "patched legacy reader entry to mov al,2; ret"
                    );
                }
                "hook" => {
                    let hook_addr = pv_access_gate_hook as *const () as usize;
                    let mut patch = Vec::with_capacity(14);
                    patch.extend_from_slice(&[0xFF, 0x25, 0x00, 0x00, 0x00, 0x00]);
                    patch.extend_from_slice(&(hook_addr as u64).to_le_bytes());
                    apply_patch(target, &patch)?;
                    early_log(format!("installed absolute jmp hook -> {hook_addr:#x}"));
                    pv_log!(
                        LogCategory::AccessGate,
                        LogLevel::Info,
                        "pv-loader/access_gate",
                        "installed absolute jmp hook -> {hook_addr:#x}"
                    );
                }
                _ => {
                    early_log("probe mode: no patch written");
                    pv_log!(
                        LogCategory::AccessGate,
                        LogLevel::Debug,
                        "pv-loader/access_gate",
                        "probe mode: legacy reader found but no patch written"
                    );
                }
            }
            let after = unsafe { std::slice::from_raw_parts(target as *const u8, 16) };
            early_log(format!("after: {}", hex(after)));
            pv_log!(
                LogCategory::AccessGate,
                LogLevel::Debug,
                "pv-loader/access_gate",
                "reader bytes after patch: {}",
                hex(after)
            );
            Ok(())
        }
        Err(legacy_err) => {
            early_log(format!("legacy access-gate anchor not usable: {legacy_err}"));
            pv_log!(
                LogCategory::AccessGate,
                LogLevel::Info,
                "pv-loader/access_gate",
                "legacy anchor not usable: {legacy_err}"
            );
            if mode == "probe" {
                let mut located_any = false;
                let mut errors = Vec::new();
                match access_gate::locate_experiment_evaluators(image) {
                    Ok(gate) => {
                        located_any = true;
                        early_log(format!(
                            "access-gate experiments present: {}; candidate evaluators: {}",
                            gate.experiments.join(", "),
                            gate.evaluators
                                .iter()
                                .map(|rva| format!("{rva:#x}"))
                                .collect::<Vec<_>>()
                                .join(", ")
                        ));
                    }
                    Err(e) => {
                        early_log(format!("access-gate experiment evaluators not located: {e}"));
                        errors.push(format!("evaluators: {e}"));
                    }
                }
                match access_gate::locate_gate_mapper(image) {
                    Ok(rva) => {
                        located_any = true;
                        early_log(format!(
                            "access-gate mapper candidate {rva:#x} (probe mode: no patch written)"
                        ));
                    }
                    Err(e) => {
                        early_log(format!("access-gate mapper not located: {e}"));
                        errors.push(format!("mapper: {e}"));
                    }
                }
                if !located_any {
                    return Err(errors.join("; "));
                }
                early_log("probe mode: no patch written");
                return Ok(());
            }
            let evaluator_result = access_gate::apply_experiment_bypass(image);
            let mapper_result = access_gate::apply_gate_mapper_bypass(image);
            let mut errors = Vec::new();
            match &evaluator_result {
                Ok(gate) => {
                    early_log(format!(
                        "access-gate experiments present: {}; patched evaluators {} -> B0 01 C3 (return Some(true))",
                        gate.experiments.join(", "),
                        gate.evaluators
                            .iter()
                            .map(|rva| format!("{rva:#x}"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                    pv_log!(
                        LogCategory::AccessGate,
                        LogLevel::Info,
                        "pv-loader/access_gate",
                        "evaluator bypass ok experiments={} evaluators={}",
                        gate.experiments.join(","),
                        gate.evaluators
                            .iter()
                            .map(|rva| format!("{rva:#x}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    );
                }
                Err(e) => {
                    early_log(format!("access-gate evaluator bypass failed: {e}"));
                    pv_log!(
                        LogCategory::AccessGate,
                        LogLevel::Error,
                        "pv-loader/access_gate",
                        "evaluator bypass failed: {e}"
                    );
                    errors.push(format!("evaluators: {e}"));
                }
            }
            match &mapper_result {
                Ok(rva) => {
                    early_log(format!(
                        "patched access-gate mapper {rva:#x} -> B8 02 00 00 00 C3 (mov eax,2; ret; normal route page)"
                    ));
                    pv_log!(
                        LogCategory::AccessGate,
                        LogLevel::Info,
                        "pv-loader/access_gate",
                        "mapper bypass ok rva={rva:#x}"
                    );
                }
                Err(e) => {
                    early_log(format!("access-gate mapper bypass failed: {e}"));
                    pv_log!(
                        LogCategory::AccessGate,
                        LogLevel::Error,
                        "pv-loader/access_gate",
                        "mapper bypass failed: {e}"
                    );
                    errors.push(format!("mapper: {e}"));
                }
            }
            let _ = &evaluator_result;
            if mapper_result.is_ok() {
                Ok(())
            } else {
                Err(errors.join("; "))
            }
        }
    }
}

fn hook_target(spec: &'static build::HookSpec) -> HookTarget {
    HookTarget {
        name: spec.name,
        rva: spec.rva,
        expected_prologue: spec.expected_prologue,
        fallback_sig: spec.fallback_sig,
    }
}

fn early_install(mode: &str) -> Result<(), String> {
    let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    if base == 0 {
        return Err("GetModuleHandleW(NULL) failed".into());
    }
    early_log(format!("image base = {base:#x}"));
    if std::env::var_os("PV_NO_ACTIVATE").is_some() {
        no_activate::install_iat_hooks(base);
    }
    isolated_singleton::install_if_isolated(base);
    let prof = build::detect_and_latch(base)?;
    pv_core::set_url_opener(open_url_from_core);
    early_log(format!("detected Phoenix build {}", prof.build.as_str()));
    pv_log!(
        LogCategory::Startup,
        LogLevel::Info,
        "pv-loader/early_install",
        "image base={base:#x} mode={mode} build={}",
        prof.build.as_str()
    );

    if mode == "net-hook" {
        for (spec, counter) in [
            (&prof.http_send, &HTTP_SEND_HITS),
            (&prof.http_poll, &HTTP_POLL_HITS),
            (&prof.gateway_send_text, &GW_SEND_TEXT_HITS),
            (&prof.gateway_inflate, &GW_INFLATE_HITS),
        ] {
            let target = hook_target(spec);
            let (page, tramp) = install_counting_detour(base, &target, counter)?;
            early_log(format!(
                "installed {} detour rva={:#x} page={page:#x} trampoline={tramp:#x}",
                spec.name, spec.rva
            ));
        }
        return Ok(());
    }
    if mode == "ui-probe" {
        for (name, spec, obs) in [
            (
                "mana_set_global",
                &prof.mana_set_global,
                theme_overlay::observe_mana_set_global as extern "C" fn(usize, usize, usize, usize),
            ),
            (
                "mana_theme_sync",
                &prof.mana_theme_sync,
                theme_overlay::observe_mana_theme_sync as extern "C" fn(usize, usize, usize, usize),
            ),
            (
                "overlay_render",
                &prof.overlay_render,
                theme_overlay::observe_overlay_render as extern "C" fn(usize, usize, usize, usize),
            ),
        ] {
            let target = hook_target(spec);
            let (page, tramp) = install_observer_detour(base, &target, obs)?;
            early_log(format!(
                "installed {name} observer rva={:#x} page={page:#x} trampoline={tramp:#x}",
                spec.rva
            ));
        }
        return Ok(());
    }
    if mode == "abi-probe" || mode == "net-active" {
        let mut gate_result = Ok(());
        if mode == "net-active" {
            match Image::parse(base) {
                Ok(image) => {
                    log_sections(&image);
                    if let Err(e) = install_gate_bypass(&image, "net-active") {
                        early_log(format!("access-gate bypass failed (fail-closed): {e}"));
                        pv_log!(
                            LogCategory::AccessGate,
                            LogLevel::Error,
                            "pv-loader/early_install",
                            "bypass failed (fail-closed): {e}"
                        );
                        gate_result = Err(format!("access-gate bypass failed: {e}"));
                    } else {
                        pv_log!(
                            LogCategory::AccessGate,
                            LogLevel::Info,
                            "pv-loader/early_install",
                            "access-gate bypass installed"
                        );
                    }
                }
                Err(e) => {
                    early_log(format!("access-gate PE parse failed (fail-closed): {e}"));
                    pv_log!(
                        LogCategory::AccessGate,
                        LogLevel::Error,
                        "pv-loader/early_install",
                        "PE parse failed (fail-closed): {e}"
                    );
                    gate_result = Err(format!("access-gate PE parse failed: {e}"));
                }
            }
        }
        for (name, spec, obs) in [
            ("http_send", &prof.http_send, http_send::observe_http_send as extern "C" fn(usize, usize, usize, usize)),
            (
                "gateway_send_text",
                &prof.gateway_send_text,
                gateway_hooks::observe_gateway_send_text as extern "C" fn(usize, usize, usize, usize),
            ),
            (
                "gateway_inflate",
                &prof.gateway_inflate,
                gateway_hooks::observe_gateway_inflate as extern "C" fn(usize, usize, usize, usize),
            ),
            (
                "gateway_frame",
                &prof.gateway_frame,
                gateway_hooks::observe_gateway_frame as extern "C" fn(usize, usize, usize, usize),
            ),
            (
                "mana_set_global",
                &prof.mana_set_global,
                theme_overlay::observe_mana_set_global as extern "C" fn(usize, usize, usize, usize),
            ),
            (
                "mana_theme_sync",
                &prof.mana_theme_sync,
                theme_overlay::observe_mana_theme_sync as extern "C" fn(usize, usize, usize, usize),
            ),
        ] {
            let target = hook_target(spec);
            match install_observer_detour(base, &target, obs) {
                Ok((page, tramp)) => {
                    early_log(format!(
                        "installed {name} observer rva={:#x} page={page:#x} trampoline={tramp:#x}",
                        spec.rva
                    ));
                    pv_log!(
                        LogCategory::Hook,
                        LogLevel::Info,
                        "pv-loader/early_install",
                        "installed {name} observer rva={:#x} page={page:#x} trampoline={tramp:#x}",
                        spec.rva
                    );
                }
                Err(e) if mode == "net-active" => {
                    early_log(format!("skipped {name} observer (fail-closed): {e}"));
                    pv_log!(
                        LogCategory::Hook,
                        LogLevel::Warn,
                        "pv-loader/early_install",
                        "skipped {name} observer (fail-closed): {e}"
                    );
                }
                Err(e) => return Err(e),
            }
        }
        match http_poll::install_http_poll_hook(base, prof) {
            Ok((page, tramp)) => {
                early_log(format!(
                    "installed http_poll wrapper rva={:#x} page={page:#x} trampoline={tramp:#x}",
                    prof.http_poll.rva
                ));
                pv_log!(
                    LogCategory::Hook,
                    LogLevel::Info,
                    "pv-loader/early_install",
                    "installed http_poll wrapper rva={:#x} page={page:#x} trampoline={tramp:#x}",
                    prof.http_poll.rva
                );
            }
            Err(e) if mode == "net-active" => {
                early_log(format!("skipped http_poll wrapper (fail-closed): {e}"));
                pv_log!(
                    LogCategory::Hook,
                    LogLevel::Warn,
                    "pv-loader/early_install",
                    "skipped http_poll wrapper (fail-closed): {e}"
                );
            }
            Err(e) => return Err(e),
        }
        if mode == "net-active" {
            match delete_hooks::install_pending_delete_hook(base, prof) {
                Ok((page, tramp)) => {
                    early_log(format!(
                        "installed pending_delete_record detour rva={:#x} page={page:#x} trampoline={tramp:#x}",
                        prof.rva_pending_delete_record
                    ));
                    pv_log!(
                        LogCategory::Hook,
                        LogLevel::Info,
                        "pv-loader/early_install",
                        "installed pending_delete_record detour rva={:#x} page={page:#x}",
                        prof.rva_pending_delete_record
                    );
                }
                Err(e) => {
                    early_log(format!("skipped pending_delete_record detour (fail-closed): {e}"));
                    pv_log!(
                        LogCategory::Hook,
                        LogLevel::Warn,
                        "pv-loader/early_install",
                        "skipped pending_delete_record detour (fail-closed): {e}"
                    );
                }
            }
            match delete_hooks::install_local_delete_apply_hook(base, prof) {
                Ok((page, tramp)) => {
                    early_log(format!(
                        "installed local_delete_apply detour rva={:#x} page={page:#x} trampoline={tramp:#x}",
                        prof.rva_local_delete_apply
                    ));
                    pv_log!(
                        LogCategory::Hook,
                        LogLevel::Info,
                        "pv-loader/early_install",
                        "installed local_delete_apply detour rva={:#x} page={page:#x}",
                        prof.rva_local_delete_apply
                    );
                }
                Err(e) => {
                    early_log(format!("skipped local_delete_apply detour (fail-closed): {e}"));
                    pv_log!(
                        LogCategory::Hook,
                        LogLevel::Warn,
                        "pv-loader/early_install",
                        "skipped local_delete_apply detour (fail-closed): {e}"
                    );
                }
            }
        }
        if mode == "net-active" && std::env::var_os("PV_NO_EMBEDDED_UI").is_none() {
            match embedded::install(base) {
                Ok(()) => {
                    early_log("embedded GPUI settings hooks installed");
                    pv_log!(
                        LogCategory::Hook,
                        LogLevel::Info,
                        "pv-loader/early_install",
                        "embedded GPUI settings hooks installed"
                    );
                }
                Err(e) => {
                    early_log(format!("embedded GPUI settings skipped (fail-closed): {e}"));
                    pv_log!(
                        LogCategory::Hook,
                        LogLevel::Error,
                        "pv-loader/early_install",
                        "embedded GPUI settings skipped (fail-closed): {e}"
                    );
                }
            }
            // Eagerly register UI click/switch handlers and sync MessageLogger config from
            // `config.toml` at startup so plugins work immediately without opening Settings
            // or toggling them off and back on.
            embedded::pages::ensure_handlers_registered();
            if let Ok(hs) = host_state().lock() {
                embedded::sync_all_plugin_ui_configs(&hs.config);
                pvlog::apply_config(&hs.config.logging);
                let ml_enabled = hs
                    .config
                    .plugins
                    .get("messageLogger")
                    .is_some_and(|p| p.enabled);
                early_log(format!(
                    "synced startup config (messageLogger enabled={ml_enabled})"
                ));
                pv_log!(
                    LogCategory::Config,
                    LogLevel::Info,
                    "pv-loader/early_install",
                    "synced startup config messageLogger_enabled={ml_enabled} logging_enabled={} logging_level={}",
                    hs.config.logging.enabled,
                    hs.config.logging.level
                );
            }
        }
        return gate_result;
    }
    if mode == "alloc-hook" {
        let target = hook_target(&prof.rust_alloc_hook);
        let (page, tramp) = install_counting_detour(base, &target, &ALLOC_HITS)?;
        early_log(format!(
            "installed {} detour rva={:#x} page={page:#x} trampoline={tramp:#x}",
            target.name, target.rva
        ));
        return Ok(());
    }
    let image = Image::parse(base)?;
    log_sections(&image);
    install_gate_bypass(&image, mode)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Copy)]
struct Section {
    va: usize,
    size: usize,
    executable: bool,
}

struct Image {
    base: usize,
    text: Section,
    rdata: Section,
    pdata: Section,
    sections: Vec<Section>,
    functions: Vec<(u32, u32)>,
    pdata_functions: Vec<(u32, u32, u32)>,
}

impl Image {
    fn parse(base: usize) -> Result<Self, String> {
        unsafe {
            let dos = std::slice::from_raw_parts(base as *const u8, 0x1000);
            if &dos[0..2] != b"MZ" {
                return Err("no MZ signature".into());
            }
            let lfanew = u32::from_le_bytes(dos[0x3c..0x40].try_into().unwrap()) as usize;
            let nt = std::slice::from_raw_parts((base + lfanew) as *const u8, 0x1000);
            if &nt[0..4] != b"PE\0\0" {
                return Err("no PE signature".into());
            }
            let nsec = u16::from_le_bytes(nt[6..8].try_into().unwrap()) as usize;
            let opt_size = u16::from_le_bytes(nt[20..22].try_into().unwrap()) as usize;
            let opt = 24usize;
            let magic = u16::from_le_bytes(nt[opt..opt + 2].try_into().unwrap());
            if magic != 0x20b {
                return Err(format!("unexpected optional header magic {magic:#x}"));
            }
            let mut text = None;
            let mut rdata = None;
            let mut pdata = None;
            let mut sections = Vec::with_capacity(nsec);
            let sec_tab = opt + opt_size;
            for i in 0..nsec {
                let o = sec_tab + i * 40;
                let name = &nt[o..o + 8];
                let vsize = u32::from_le_bytes(nt[o + 8..o + 12].try_into().unwrap()) as usize;
                let va = u32::from_le_bytes(nt[o + 12..o + 16].try_into().unwrap()) as usize;
                let raw_size = u32::from_le_bytes(nt[o + 16..o + 20].try_into().unwrap()) as usize;
                let characteristics = u32::from_le_bytes(nt[o + 36..o + 40].try_into().unwrap());
                let name_trimmed = name.split(|&b| b == 0).next().unwrap_or(name);
                let sec = Section {
                    va,
                    size: vsize.min(raw_size),
                    executable: characteristics & 0x2000_0000 != 0,
                };
                sections.push(sec);
                match name_trimmed {
                    b".text" => text = Some(sec),
                    b".rdata" => rdata = Some(sec),
                    b".pdata" => pdata = Some(sec),
                    _ => {}
                }
            }
            let text = text.ok_or("no .text")?;
            let rdata = rdata.ok_or("no .rdata")?;
            let pdata = pdata.ok_or("no .pdata")?;
            let pdata_ptr = (base + pdata.va) as *const u8;
            let n = pdata.size / 12;
            let mut functions = Vec::with_capacity(n);
            let mut pdata_functions = Vec::with_capacity(n);
            for i in 0..n {
                let p = pdata_ptr.add(i * 12);
                let begin = u32::from_le_bytes(std::slice::from_raw_parts(p, 4).try_into().unwrap());
                let end = u32::from_le_bytes(std::slice::from_raw_parts(p.add(4), 4).try_into().unwrap());
                let unwind = u32::from_le_bytes(std::slice::from_raw_parts(p.add(8), 4).try_into().unwrap());
                if begin != 0 || end != 0 {
                    functions.push((begin, end));
                    pdata_functions.push((begin, end, unwind));
                }
            }
            if !functions.windows(2).all(|w| w[0].0 <= w[1].0) {
                functions.sort_unstable_by_key(|f| f.0);
            }
            if !pdata_functions.windows(2).all(|w| w[0].0 <= w[1].0) {
                pdata_functions.sort_unstable_by_key(|f| f.0);
            }
            Ok(Image {
                base,
                text,
                rdata,
                pdata,
                sections,
                functions,
                pdata_functions,
            })
        }
    }

    fn read_rva(&self, rva: u32, len: usize) -> Option<&[u8]> {
        let rva = rva as usize;
        let end = rva.checked_add(len)?;
        let mapped = self
            .sections
            .iter()
            .any(|section| rva >= section.va && end <= section.va.saturating_add(section.size));
        if !mapped {
            return None;
        }
        Some(unsafe { std::slice::from_raw_parts((self.base + rva) as *const u8, len) })
    }

    fn bytes_raw_base(&self, addr: usize, len: usize) -> &[u8] {
        unsafe { std::slice::from_raw_parts(addr as *const u8, len) }
    }

    fn func_of(&self, rva: u32) -> Option<(u32, u32)> {
        let idx = match self.functions.binary_search_by_key(&rva, |f| f.0) {
            Ok(i) => i,
            Err(0) => return None,
            Err(i) => i - 1,
        };
        let (b, e) = self.functions[idx];
        if rva >= b && rva < e {
            Some((b, e))
        } else {
            None
        }
    }

    fn is_func_start(&self, rva: u32) -> bool {
        self.functions.binary_search_by_key(&rva, |f| f.0).is_ok()
    }

    fn bytes(&self, rva: u32, len: usize) -> &[u8] {
        unsafe { std::slice::from_raw_parts((self.base + rva as usize) as *const u8, len) }
    }
}

fn locate_access_gate(image: &Image) -> Result<u32, String> {
    const NEEDLE: &[u8] = b"desktop_access_gate_blocked";
    let rdata = image.bytes(image.rdata.va as u32, image.rdata.size);
    let str_off = find_bytes(rdata, NEEDLE).ok_or("anchor string not found in .rdata")?;
    let str_rva = image.rdata.va as u32 + str_off as u32;
    let str_va = image.base as u64 + str_rva as u64;

    let text = image.bytes(image.text.va as u32, image.text.size);
    let mut page_call_sites = Vec::new();
    for i in 0..text.len().saturating_sub(7) {
        if !matches!(text[i], 0x48 | 0x4C) || text[i + 1] != 0x8D {
            continue;
        }
        let modrm = text[i + 2];
        if modrm & 0xC7 != 0x05 {
            continue;
        }
        let disp = i32::from_le_bytes(text[i + 3..i + 7].try_into().unwrap()) as i64;
        let next_va = image.base as i64 + image.text.va as i64 + (i + 7) as i64;
        if next_va + disp == str_va as i64 {
            let site_rva = image.text.va as u32 + i as u32;
            page_call_sites.push(site_rva);
            early_log(format!("xref: lea at rva {site_rva:#x} -> string rva {str_rva:#x}"));
        }
    }
    if page_call_sites.is_empty() {
        for i in 0..text.len().saturating_sub(4) {
            let disp = i32::from_le_bytes(text[i..i + 4].try_into().unwrap()) as i64;
            let next_va = image.base as i64 + image.text.va as i64 + (i + 4) as i64;
            if next_va + disp == str_va as i64 {
                let rva = image.text.va as u32 + i as u32;
                if image.func_of(rva).is_some() {
                    early_log(format!("xref (raw disp) at rva {rva:#x}"));
                    page_call_sites.push(rva);
                }
            }
        }
    }
    let page_funcs: Vec<(u32, u32)> = {
        let mut v = Vec::new();
        for site in &page_call_sites {
            if let Some(f) = image.func_of(*site) {
                if !v.contains(&f) {
                    v.push(f);
                }
            }
        }
        v
    };
    if page_funcs.len() != 1 {
        return Err(format!("expected 1 page function, got {}", page_funcs.len()));
    }
    let (page_begin, page_end) = page_funcs[0];
    early_log(format!("page function: {page_begin:#x}..{page_end:#x}"));

    let calls = calls_in(image, page_begin, page_end);
    early_log(format!("page calls: {}", calls.iter().map(|(t, _)| format!("{t:#x}")).collect::<Vec<_>>().join(", ")));

    let mut reads = Vec::new();
    for pair in calls.windows(2) {
        let (stub, reader) = (pair[0].0, pair[1].0);
        if let Some((sb, se)) = image.func_of(stub) {
            if se - sb <= 64 {
                if let Some((first, _)) = calls_in(image, sb, se).first() {
                    if *first == reader {
                        reads.push(reader);
                    }
                }
            }
        }
    }
    if reads.is_empty() {
        for (target, tail) in &calls {
            if tail.starts_with(&[0x3C, 0x02]) || tail.starts_with(&[0x83, 0xF8, 0x02]) {
                reads.push(*target);
            }
        }
    }
    reads.sort_unstable();
    reads.dedup();
    early_log(format!("candidate readers: {}", reads.iter().map(|r| format!("{r:#x}")).collect::<Vec<_>>().join(", ")));
    if reads.len() != 1 {
        return Err(format!("expected 1 access-gate reader, got {}", reads.len()));
    }
    Ok(reads[0])
}

fn calls_in(image: &Image, begin: u32, end: u32) -> Vec<(u32, Vec<u8>)> {
    if end <= begin {
        return Vec::new();
    }
    let len = (end - begin) as usize;
    let code = image.bytes(begin, len);
    let mut out = Vec::new();
    for i in 0..code.len().saturating_sub(5) {
        if code[i] != 0xE8 {
            continue;
        }
        let rel = i32::from_le_bytes(code[i + 1..i + 5].try_into().unwrap()) as i64;
        let target = (begin as i64) + (i as i64) + 5 + rel;
        if target < 0 || target > u32::MAX as i64 {
            continue;
        }
        let target = target as u32;
        if image.is_func_start(target) {
            let tail = code[i + 5..].to_vec();
            out.push((target, tail));
        }
    }
    out
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_scan_and_json_backup_roundtrip() {
        let dir = std::env::temp_dir().join(format!("pv_loader_themes_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let tdir = dir.join("themes");
        std::fs::create_dir_all(&tdir).unwrap();
        std::fs::write(tdir.join("b.theme.css"), ":root { --x: #112233; }").unwrap();
        std::fs::write(tdir.join("a.theme.css"), ":root { --x: #445566; }").unwrap();
        std::fs::write(tdir.join("ignore.txt"), "not a theme").unwrap();
        let cfg = dir.join("config.toml");
        std::env::set_var("PV_CONFIG", &cfg);

        let found = list_local_themes();
        assert_eq!(found.len(), 2);
        assert!(found[0].ends_with("a.theme.css"));
        assert!(found[1].ends_with("b.theme.css"));

        let exported = export_settings_json().unwrap();
        assert!(exported.is_file());
        import_settings_json().unwrap();
        assert!(cfg.is_file());

        std::env::remove_var("PV_CONFIG");
        let _ = std::fs::remove_dir_all(&dir);
    }

}
