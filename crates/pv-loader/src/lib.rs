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

mod access_gate;
mod build;
mod detour;
mod embedded;
mod sigscan;
mod ui;

use detour::{apply_patch, install_counting_detour, install_observer_detour, HookTarget};
use pv_core::{
    normalize_route, parse_css_color_vars, parse_hex_rgba, split_query, Chain, ChainOutcome,
    Config, HostState, HttpMethod,
};
use pv_plugins::builtin_plugins;
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

type Handle = *mut c_void;
type Bool = i32;

const DLL_PROCESS_ATTACH: u32 = 1;

static EARLY_LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static ABI_LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static HOOK_HITS: AtomicU64 = AtomicU64::new(0);
static HTTP_SEND_HITS: AtomicU64 = AtomicU64::new(0);
static HTTP_POLL_HITS: AtomicU64 = AtomicU64::new(0);
static GW_SEND_TEXT_HITS: AtomicU64 = AtomicU64::new(0);
static GW_INFLATE_HITS: AtomicU64 = AtomicU64::new(0);
static GW_FRAME_HITS: AtomicU64 = AtomicU64::new(0);
static PENDING_DELETE_SUPPRESSED: AtomicU64 = AtomicU64::new(0);
static HIT_TEST_REENTRY_SKIPPED: AtomicU64 = AtomicU64::new(0);
static HANDLE_RESIZE_REENTRY_SKIPPED: AtomicU64 = AtomicU64::new(0);
static HANDLE_MOVE_REENTRY_SKIPPED: AtomicU64 = AtomicU64::new(0);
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

#[no_mangle]
pub extern "system" fn DllMain(_hmodule: Handle, reason: u32, _reserved: *mut c_void) -> Bool {
    if reason == DLL_PROCESS_ATTACH {
        let mode = std::env::var("PV_MODE").unwrap_or_else(|_| "probe".into());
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
            Ok(Err(e)) => early_log(format!("early_install failed: {e}")),
            Err(_) => early_log("early_install panicked"),
        }
        early_log(format!("early_install took {} ms", started.elapsed().as_millis()));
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
    let net_active_mode = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    if net_active_mode && std::env::var_os("PV_NO_UI").is_none() {
        ui::spawn_settings_ui_thread();
    }
    let log_path = std::env::var_os("PV_LOG").map(PathBuf::from);
    let mut file: Option<File> = None;
    if let Some(path) = log_path {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        file = OpenOptions::new().create(true).append(true).open(&path).ok();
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
            for tick in 0u64.. {
                std::thread::sleep(Duration::from_millis(200));
                if abi_probe_mode || net_active_mode {
                    if let Ok(mut guard) = ABI_LINES.lock() {
                        if !guard.is_empty() {
                            for line in guard.drain(..) {
                                let _ = writeln!(f, "{line}");
                            }
                            let _ = f.flush();
                        }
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
            }
            let _ = writeln!(
                f,
                "hook monitor finished: access_gate={last_gate} http_send={last_http_send} http_poll={last_http_poll} gateway_send_text={last_gw_send} gateway_inflate={last_gw_inflate} rust_alloc={last_alloc}"
            );
        }
        let _ = writeln!(f, "worker done");
        let _ = f.flush();
    }
    0
}

fn abi_log(msg: String) {
    if let Ok(mut guard) = ABI_LINES.try_lock() {
        if guard.len() < 128 {
            guard.push(msg);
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

/// Path to the user's QuickCSS file.
pub(crate) fn quickcss_path() -> std::path::PathBuf {
    settings_dir().join("quickCss.css")
}

fn load_config_from_env() -> Config {
    let path = config_file_path();
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| Config::from_toml(&s).ok())
        .unwrap_or_else(pv_plugins::default_config)
}

fn host_state() -> &'static Mutex<HostState> {
    HOST_STATE.get_or_init(|| Mutex::new(HostState::new(load_config_from_env())))
}

pub(crate) fn save_config_to_env() {
    let path = config_file_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(hs) = host_state().lock() {
        if let Ok(toml_str) = hs.config.to_toml() {
            let _ = std::fs::write(&path, toml_str);
        }
    }
}

/// List local `.theme.css` files inside `themes_dir()` sorted by filename.
pub(crate) fn list_local_themes() -> Vec<std::path::PathBuf> {
    let dir = themes_dir();
    let _ = std::fs::create_dir_all(&dir);
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                    if name.to_ascii_lowercase().ends_with(".theme.css") {
                        out.push(p);
                    }
                }
            }
        }
    }
    out.sort();
    out
}

/// Ensure `quickCss.css` exists and return its path.
pub(crate) fn ensure_quickcss_file() -> std::path::PathBuf {
    let p = quickcss_path();
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if !p.exists() {
        let _ = std::fs::write(&p, "/* PhoenixVencord QuickCSS (--token: #RRGGBB;) */\n");
    }
    p
}

/// Load `quickCss.css` contents into `host.config.theme.css` and refresh overlay.
pub(crate) fn reload_quickcss() -> usize {
    let p = ensure_quickcss_file();
    let text = std::fs::read_to_string(&p).unwrap_or_default();
    let len = text.len();
    if let Ok(mut hs) = host_state().lock() {
        let trimmed = text.trim();
        hs.config.theme.css = if trimmed.is_empty() {
            None
        } else {
            Some(text)
        };
    }
    save_config_to_env();
    refresh_theme_overlay_from_host();
    mark_theme_dirty();
    len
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
    if !looks_like_user_ptr(base_ptr) {
        return None;
    }
    let words = std::slice::from_raw_parts(base_ptr as *const usize, 3);
    // Try (cap, ptr, len) first, then (ptr, cap, len)
    for (cap_i, ptr_i, len_i) in [(0, 1, 2), (1, 0, 2)] {
        let cap = words[cap_i];
        let ptr = words[ptr_i];
        let len = words[len_i];
        if looks_like_user_ptr(ptr) && len > 0 && len <= cap && len <= 65536 {
            let slice = std::slice::from_raw_parts(ptr as *const u8, len);
            if let Ok(s) = std::str::from_utf8(slice) {
                return Some((ptr_i, len, s.to_string()));
            }
        }
    }
    None
}

unsafe fn try_read_bytes_slice<'a>(base_ptr: usize) -> Option<&'a [u8]> {
    if !looks_like_user_ptr(base_ptr) {
        return None;
    }
    let words = std::slice::from_raw_parts(base_ptr as *const usize, 4);
    // Confirmed `bytes::Bytes` layout on 2.0.101652: (vtable, ptr, len, data)
    let vtable = words[0];
    let ptr = words[1];
    let len = words[2];
    if looks_like_user_ptr(vtable) && looks_like_user_ptr(ptr) && len > 0 && len <= 1024 * 1024 {
        Some(std::slice::from_raw_parts(ptr as *const u8, len))
    } else {
        None
    }
}

const MANA_THEME_SIZE: usize = 0xc0;
const MANA_COLORS_SIZE: usize = 0xbc0;
const MANA_COLORS_REF_OFFSET: usize = 0x10;
const MANA_BASE_THEME_OFFSET: usize = 0xb8;
const ARC_THEME_COLORS_DATA_OFFSET: usize = 0x70;
const ARC_COLORS_DATA_OFFSET: usize = 0x10;
static THEME_DIRTY: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Default)]
struct ThemeOverlay {
    base_theme: Option<u8>,
    palette: BTreeMap<String, u32>,
}

struct ThemeTableState {
    addr: usize,
    /// Slot offsets we have written, mapped to the original 4 bytes so a theme
    /// edit or config clear restores only the slots we touched.
    saved: BTreeMap<u32, [u8; 4]>,
}

static THEME_OVERLAY: Mutex<Option<ThemeOverlay>> = Mutex::new(None);
static THEME_TABLES: Mutex<Vec<ThemeTableState>> = Mutex::new(Vec::new());

pub(crate) fn mark_theme_dirty() {
    THEME_DIRTY.store(true, Ordering::Release);
}

pub(crate) fn refresh_theme_overlay_from_host() {
    let cfg = host_state()
        .lock()
        .map(|g| g.config.clone())
        .unwrap_or_default();
    let overlay = build_theme_overlay(&cfg);
    if let Ok(mut guard) = THEME_OVERLAY.lock() {
        *guard = Some(overlay);
    }
}

fn build_theme_overlay(cfg: &Config) -> ThemeOverlay {
    let mut overlay = ThemeOverlay::default();
    if let Some(ref bt) = cfg.theme.base_theme {
        overlay.base_theme = match bt.to_ascii_lowercase().as_str() {
            "light" => Some(0),
            "dark" => Some(1),
            "darker" => Some(2),
            "midnight" | "amoled" => Some(3),
            _ => None,
        };
    }
    if let Some(ref hex) = cfg.theme.accent_hex {
        if let Some(rgba) = parse_hex_rgba(hex) {
            for tok in ACCENT_TOKENS {
                overlay.palette.insert((*tok).to_string(), rgba);
            }
        }
    }
    for (tok, hex) in &cfg.theme.colors {
        if let Some(rgba) = parse_hex_rgba(hex) {
            overlay.palette.insert(tok.clone(), rgba);
        }
    }
    if let Some(ref css) = cfg.theme.css {
        for (tok, rgba) in parse_css_color_vars(css) {
            overlay.palette.insert(tok, rgba);
        }
    }
    // Read and parse `.theme.css` here (on config load / UI save), never inside a
    // hot hook. Hooks apply an immutable, pre-parsed snapshot.
    if let Some(ref css_path) = cfg.theme.css_file {
        if let Ok(css_text) = std::fs::read_to_string(css_path) {
            for (tok, rgba) in parse_css_color_vars(&css_text) {
                overlay.palette.insert(tok, rgba);
            }
        }
    }
    overlay
}

fn current_theme_overlay() -> ThemeOverlay {
    if let Ok(guard) = THEME_OVERLAY.lock() {
        if let Some(overlay) = guard.as_ref() {
            return overlay.clone();
        }
    }
    if let Ok(host) = host_state().try_lock() {
        let overlay = build_theme_overlay(&host.config);
        if let Ok(mut guard) = THEME_OVERLAY.lock() {
            *guard = Some(overlay.clone());
        }
        return overlay;
    }
    ThemeOverlay::default()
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

/// Decodes `ManaTheme.colors_ref`: a `(tag, pointer)` pair where tag 0 points
/// directly at `ManaThemeColors`, tag 1 is an `Arc` whose data sits at +0x70,
/// and tag 2 is an `Arc` whose data sits at +0x10.
fn decode_colors_table_ptr(tag: u64, ptr: usize) -> Option<usize> {
    if ptr == 0 || ptr % 8 != 0 {
        return None;
    }
    let offset = match tag {
        0 => 0usize,
        1 => ARC_THEME_COLORS_DATA_OFFSET,
        2 => ARC_COLORS_DATA_OFFSET,
        _ => return None,
    };
    let at = ptr.checked_add(offset)?;
    if at % 4 != 0 {
        return None;
    }
    Some(at)
}

unsafe fn colors_table_for_theme(theme_ptr: usize) -> Option<(usize, usize, u64)> {
    if theme_ptr % 8 != 0 || !memory_range_accessible(theme_ptr, MANA_THEME_SIZE, false) {
        return None;
    }
    let colors_ref = theme_ptr + MANA_COLORS_REF_OFFSET;
    let tag = std::ptr::read(colors_ref as *const u64);
    let ptr = std::ptr::read((colors_ref + 8) as *const usize);
    let table_at = decode_colors_table_ptr(tag, ptr)?;
    if !memory_range_accessible(table_at, MANA_COLORS_SIZE, false) {
        return None;
    }
    Some((table_at, ptr, tag))
}

unsafe fn ensure_table_state(addr: usize, arc_ptr: usize, tag: u64) {
    let Ok(mut tables) = THEME_TABLES.lock() else {
        return;
    };
    if tables.iter().any(|t| t.addr == addr) || tables.len() >= 8 {
        return;
    }
    if !memory_range_accessible(addr, MANA_COLORS_SIZE, true) {
        return;
    }
    // Keep one strong reference for Arc-backed tables so the address cannot be
    // recycled while we hold slot snapshots. Bounded to 8 tables per process.
    // Validate the Arc strong/weak counters before touching them; if they look
    // wrong, skip this table entirely instead of writing through a bad pointer.
    if matches!(tag, 1 | 2) {
        if arc_ptr % 8 != 0
            || !memory_range_accessible(arc_ptr, 16, true)
            || !memory_range_accessible(arc_ptr, 16, false)
        {
            return;
        }
        let strong = std::ptr::read(arc_ptr as *const usize);
        let weak = std::ptr::read((arc_ptr + 8) as *const usize);
        if strong == 0 || strong > (1usize << 48) || weak == 0 || weak > (1usize << 48) {
            return;
        }
        let counter = &*(arc_ptr as *const AtomicU64);
        counter.fetch_add(1, Ordering::Relaxed);
    } else if tag != 0 {
        return;
    }
    tables.push(ThemeTableState {
        addr,
        saved: BTreeMap::new(),
    });
}

unsafe fn apply_palette(
    palette: &BTreeMap<String, u32>,
    table_at: usize,
    arc_ptr: usize,
    tag: u64,
) -> (usize, usize) {
    let base = GetModuleHandleW(std::ptr::null()) as usize;
    if base == 0 {
        return (0, 0);
    }
    let get_mut: extern "C" fn(usize, *const u8, usize) -> *mut u32 =
        std::mem::transmute(base + build::current().rva_mana_theme_get_mut);
    ensure_table_state(table_at, arc_ptr, tag);
    let Ok(mut tables) = THEME_TABLES.lock() else {
        return (0, 0);
    };
    let mut hits = 0usize;
    let mut painted = 0usize;
    // Resolve token offsets on the current table only. `get_mut` is called for
    // lookup; we never write through the returned pointer without re-checking
    // that the slot lies inside the validated 0xbc0-byte table.
    let mut desired: BTreeMap<u32, [u8; 4]> = BTreeMap::new();
    for (tok, rgba) in palette {
        if tok.is_empty() || tok.len() > 256 {
            continue;
        }
        let slot = get_mut(table_at, tok.as_ptr(), tok.len());
        if slot.is_null() {
            continue;
        }
        let Some(offset) = (slot as usize).checked_sub(table_at) else {
            continue;
        };
        if offset % 4 != 0 || offset + 4 > MANA_COLORS_SIZE {
            continue;
        }
        desired.insert(offset as u32, rgba.to_le_bytes());
        hits += 1;
    }
    for table in tables.iter_mut() {
        let is_current = table.addr == table_at;
        if !memory_range_accessible(table.addr, MANA_COLORS_SIZE, false) {
            continue;
        }
        if is_current {
            // Restore slots that are no longer overridden.
            let stale: Vec<u32> = table
                .saved
                .keys()
                .copied()
                .filter(|off| !desired.contains_key(off))
                .collect();
            for off in stale {
                let Some(orig) = table.saved.get(&off).copied() else {
                    continue;
                };
                let at = table.addr + off as usize;
                if memory_range_accessible(at, 4, true) {
                    let cur = std::slice::from_raw_parts(at as *const u8, 4);
                    if cur != orig {
                        std::ptr::copy_nonoverlapping(orig.as_ptr(), at as *mut u8, 4);
                        painted += 1;
                    }
                    table.saved.remove(&off);
                }
            }
            for (off, bytes) in &desired {
                let at = table.addr + *off as usize;
                if !memory_range_accessible(at, 4, true) {
                    continue;
                }
                if !table.saved.contains_key(off) {
                    let cur = std::slice::from_raw_parts(at as *const u8, 4);
                    let mut orig = [0u8; 4];
                    orig.copy_from_slice(cur);
                    table.saved.insert(*off, orig);
                }
                let cur = std::slice::from_raw_parts(at as *const u8, 4);
                if cur != bytes.as_slice() {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), at as *mut u8, 4);
                    painted += 1;
                }
            }
        } else {
            // A previous table (e.g. after a base-theme swap): restore any
            // slots we had overridden so stale colors don't linger.
            let stale: Vec<u32> = table.saved.keys().copied().collect();
            for off in stale {
                let Some(orig) = table.saved.get(&off).copied() else {
                    continue;
                };
                let at = table.addr + off as usize;
                if memory_range_accessible(at, 4, true) {
                    std::ptr::copy_nonoverlapping(orig.as_ptr(), at as *mut u8, 4);
                    painted += 1;
                }
                table.saved.remove(&off);
            }
        }
    }
    (hits, painted)
}

const ACCENT_TOKENS: &[&str] = &[
    "text-brand",
    "icon-brand",
    "control-brand-foreground-new",
    "brand-background-hover",
    "brand-border-active",
];

unsafe fn try_rewrite_bytes_in_place(base_ptr: usize, new_bytes: &[u8]) -> bool {
    if !looks_like_user_ptr(base_ptr) {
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
    if !looks_like_user_ptr(base_ptr) {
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

extern "C" fn observe_http_send(_self_ptr: usize, req_ptr: usize, _r8: usize, _r9: usize) {
    let n = HTTP_SEND_HITS.fetch_add(1, Ordering::Relaxed);
    if looks_like_user_ptr(req_ptr) {
        let url_info = unsafe { try_read_rust_string(req_ptr + 0xb0) };
        if let Some((_, _, raw)) = url_info {
            let m_bytes = unsafe { std::slice::from_raw_parts((req_ptr + 0xf8) as *const u8, 24) };
            let body_disc = unsafe { *(req_ptr.wrapping_add(0x78) as *const u64) };
            let route = normalize_route(&raw);
            let safe_route = redact_route_ids(&route);
            let method = match m_bytes[0] {
                1 => HttpMethod::Get,
                2 => HttpMethod::Post,
                3 => HttpMethod::Put,
                4 => HttpMethod::Delete,
                8 => HttpMethod::Patch,
                _ => HttpMethod::Other,
            };
            let mut body_json = if body_disc == 3 {
                unsafe { try_read_bytes_slice(req_ptr + 0x80) }
                    .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(bytes).ok())
            } else {
                None
            };
            let has_json = body_json.is_some();
            let outcome = if let Ok(mut hs) = host_state().try_lock() {
                plugin_chain().run_rest_request(&mut hs, method, &route, split_query(&raw), &mut body_json)
            } else {
                ChainOutcome::Pass
            };
            let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
            let mut acted = "";
            if active {
                match outcome {
                    ChainOutcome::Reply { .. } | ChainOutcome::Drop => {
                        if unsafe { try_rewrite_rust_string(req_ptr + 0xb0, "http://127.0.0.1:0/pv-blocked") } {
                            acted = " [blocked-in-place]";
                        }
                    }
                    ChainOutcome::Changed => {
                        if body_disc == 3 {
                            if let Some(ref val) = body_json {
                                if let Ok(new_bytes) = serde_json::to_vec(val) {
                                    if unsafe { try_rewrite_bytes_in_place(req_ptr + 0x80, &new_bytes) } {
                                        acted = " [body-rewritten]";
                                    }
                                }
                            }
                        }
                    }
                    ChainOutcome::Pass => {}
                }
            }
            let tag = match outcome {
                ChainOutcome::Reply { status, .. } => format!("Reply({status})"),
                ChainOutcome::Drop => "Drop".to_string(),
                ChainOutcome::Changed => "Changed".to_string(),
                ChainOutcome::Pass => "Pass".to_string(),
            };
            if n < 12 || route == "/science" || route == "/quests/decision" || !matches!(outcome, ChainOutcome::Pass) {
                abi_log(format!(
                    "[abi] http_send #{n}: m={:#04x}({}) body_disc={body_disc} json={has_json} route={safe_route} chain={tag}{acted}",
                    m_bytes[0],
                    method.as_str()
                ));
            }
        }
    }
}

extern "C" fn observe_gateway_send_text(_sret: usize, _self_ptr: usize, str_ptr: usize, _r9: usize) {
    let n = GW_SEND_TEXT_HITS.fetch_add(1, Ordering::Relaxed);
    if let Some((ptr_idx, len, raw)) = unsafe { try_read_rust_string(str_ptr) } {
        if let Ok(mut json_val) = serde_json::from_str::<serde_json::Value>(&raw) {
            let op = json_val.get("op").and_then(|o| o.as_u64()).unwrap_or(255) as u8;
            let outcome = if let Ok(mut hs) = host_state().try_lock() {
                plugin_chain().run_send(&mut hs, op, &mut json_val)
            } else {
                ChainOutcome::Pass
            };
            let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
            let mut acted = "";
            if active && matches!(outcome, ChainOutcome::Changed) && ptr_idx == 1 {
                if let Ok(new_str) = serde_json::to_string(&json_val) {
                    if unsafe { try_rewrite_rust_string(str_ptr, &new_str) } {
                        acted = " [gw-rewritten]";
                    }
                }
            }
            let tag = match outcome {
                ChainOutcome::Reply { status, .. } => format!("Reply({status})"),
                ChainOutcome::Drop => "Drop".to_string(),
                ChainOutcome::Changed => "Changed".to_string(),
                ChainOutcome::Pass => "Pass".to_string(),
            };
            if n < 25 || !matches!(outcome, ChainOutcome::Pass) {
                abi_log(format!(
                    "[abi] gateway_send_text #{n}: ptr_idx={ptr_idx} len={len} op={op} chain={tag}{acted}"
                ));
            }
        } else if n < 25 {
            abi_log(format!(
                "[abi] gateway_send_text #{n}: ptr_idx={ptr_idx} len={len} (non-json)"
            ));
        }
    }
}

extern "C" fn observe_gateway_inflate(_sret: usize, _buf: usize, ptr: usize, len: usize) {
    let n = GW_INFLATE_HITS.fetch_add(1, Ordering::Relaxed);
    if n < 20 && looks_like_user_ptr(ptr) && len > 0 && len < 16 * 1024 * 1024 {
        let head = unsafe { std::slice::from_raw_parts(ptr as *const u8, len.min(4)) };
        abi_log(format!("[abi] gateway_inflate #{n}: len={len} head={}", hex(head)));
    }
}

unsafe fn rust_alloc_copy_cap(bytes: &[u8]) -> Option<(usize, usize)> {
    let base = GetModuleHandleW(std::ptr::null()) as usize;
    if base == 0 {
        return None;
    }
    let alloc_fn: extern "C" fn(usize, usize) -> *mut u8 =
        std::mem::transmute(base + build::current().rva_rust_alloc);
    let new_cap = bytes.len().next_power_of_two().max(64);
    let new_ptr = alloc_fn(new_cap, 1);
    if new_ptr.is_null() {
        return None;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), new_ptr, bytes.len());
    Some((new_cap, new_ptr as usize))
}

static GW_REWRITE_IDX: AtomicUsize = AtomicUsize::new(0);
static GW_REWRITE_RING: OnceLock<[Mutex<Vec<u8>>; 16]> = OnceLock::new();

fn stash_gw_frame_bytes(bytes: &[u8]) -> (usize, usize) {
    let ring = GW_REWRITE_RING.get_or_init(|| std::array::from_fn(|_| Mutex::new(Vec::new())));
    let idx = GW_REWRITE_IDX.fetch_add(1, Ordering::Relaxed) % ring.len();
    let mut slot = ring[idx].lock().unwrap_or_else(|e| e.into_inner());
    slot.clear();
    slot.extend_from_slice(bytes);
    (slot.as_ptr() as usize, slot.len())
}

extern "C" fn should_suppress_pending_delete(
    _store: usize,
    _channel: usize,
    _message: usize,
    action_ptr: usize,
) -> u8 {
    if !looks_like_user_ptr(action_ptr) {
        return 0;
    }
    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    if !active {
        return 0;
    }
    // Check action discriminant: `-1` (u64::MAX) is Delete (no edit content).
    let tag = unsafe { std::ptr::read_unaligned(action_ptr as *const u64) };
    if tag != u64::MAX {
        return 0;
    }
    let suppress = if let Ok(hs) = host_state().try_lock() {
        let cfg = &hs.config;
        let ml = cfg.plugins.get("messageLogger");
        let enabled = ml.is_some_and(|p| p.enabled);
        let log_deletes = ml
            .and_then(|p| p.settings.get("logDeletes"))
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let ignore_self = ml
            .and_then(|p| p.settings.get("ignoreSelf"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        enabled && log_deletes && !ignore_self
    } else {
        false
    };
    if suppress {
        let n = PENDING_DELETE_SUPPRESSED.fetch_add(1, Ordering::Relaxed) + 1;
        abi_log(format!(
            "[ml] suppressed optimistic PendingDelete::record #{n} (own message)"
        ));
        1
    } else {
        0
    }
}

fn encode_pending_delete_detour(
    check_fn: u64,
    drop_action_fn: u64,
    trampoline_addr: u64,
) -> Vec<u8> {
    let mut s = Vec::with_capacity(96);
    // endbr64
    s.extend_from_slice(&[0xF3, 0x0F, 0x1E, 0xFA]);
    // push rcx, rdx, r8, r9 (4 * 8 = 32; RSP % 16 == 8)
    s.extend_from_slice(&[0x51, 0x52, 0x41, 0x50, 0x41, 0x51]);
    // sub rsp, 0x28 (shadow space + 16-byte align -> RSP % 16 == 0)
    s.extend_from_slice(&[0x48, 0x83, 0xEC, 0x28]);
    // mov rax, check_fn; call rax
    s.extend_from_slice(&[0x48, 0xB8]);
    s.extend_from_slice(&check_fn.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xD0]);
    // add rsp, 0x28; pop r9, r8, rdx, rcx
    s.extend_from_slice(&[0x48, 0x83, 0xC4, 0x28]);
    s.extend_from_slice(&[0x41, 0x59, 0x41, 0x58, 0x5A, 0x59]);
    // test al, al; jnz .suppressed
    s.extend_from_slice(&[0x84, 0xC0, 0x75, 0x0C]);
    // mov rax, trampoline_addr; jmp rax (12 bytes)
    s.extend_from_slice(&[0x48, 0xB8]);
    s.extend_from_slice(&trampoline_addr.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xE0]);
    // .suppressed:
    // push rcx (save store; RSP % 16 == 0)
    s.push(0x51);
    // sub rsp, 0x20 (shadow space; RSP % 16 == 0)
    s.extend_from_slice(&[0x48, 0x83, 0xEC, 0x20]);
    // mov rcx, r9 (action ptr)
    s.extend_from_slice(&[0x4C, 0x89, 0xC9]);
    // mov rax, drop_action_fn; call rax
    s.extend_from_slice(&[0x48, 0xB8]);
    s.extend_from_slice(&drop_action_fn.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xD0]);
    // add rsp, 0x20
    s.extend_from_slice(&[0x48, 0x83, 0xC4, 0x20]);
    // pop rdx (original store); xor eax, eax (return 0); ret
    s.extend_from_slice(&[0x5A, 0x31, 0xC0, 0xC3]);
    s
}

fn install_pending_delete_hook(base: usize, prof: &build::BuildProfile) -> Result<(usize, usize), String> {
    if prof.rva_pending_delete_record == 0
        || prof.pending_delete_prologue.len() < 12
        || prof.rva_pending_delete_drop_action == 0
    {
        return Err("pending_delete_record layout unavailable for this build".into());
    }
    let target = base + prof.rva_pending_delete_record;
    let drop_action_fn = (base + prof.rva_pending_delete_drop_action) as u64;
    let expected = prof.pending_delete_prologue;
    let actual = unsafe { std::slice::from_raw_parts(target as *const u8, expected.len()) };
    if actual != expected {
        return Err(format!(
            "pending_delete_record prologue mismatch at {target:#x}"
        ));
    }
    let page = unsafe {
        detour::alloc_exec_page().ok_or_else(|| "VirtualAlloc failed for pending_delete detour".to_string())?
    };
    let page_addr = page as usize;
    let trampoline_addr = page_addr + 0x80;
    let stub = encode_pending_delete_detour(
        should_suppress_pending_delete as *const () as usize as u64,
        drop_action_fn,
        trampoline_addr as u64,
    );
    if stub.len() > 0x80 {
        return Err("pending_delete detour stub exceeds 0x80 bytes".into());
    }
    let trampoline = detour::encode_trampoline(
        expected,
        (target + expected.len()) as u64,
    );
    if 0x80 + trampoline.len() > 4096 {
        return Err("pending_delete trampoline exceeds page".into());
    }
    unsafe {
        std::ptr::copy_nonoverlapping(stub.as_ptr(), page as *mut u8, stub.len());
        std::ptr::copy_nonoverlapping(
            trampoline.as_ptr(),
            trampoline_addr as *mut u8,
            trampoline.len(),
        );
    }
    let patch = detour::encode_abs_jmp_rax(page_addr as u64);
    apply_patch(target, &patch)?;
    Ok((page_addr, trampoline_addr))
}

fn read_usize_safe(addr: usize) -> Option<usize> {
    let mut buf = [0u8; std::mem::size_of::<usize>()];
    if embedded::memory::read_bytes(addr, &mut buf) {
        Some(usize::from_le_bytes(buf))
    } else {
        None
    }
}

/// Checks whether the GPUI `App` `RefCell` referenced by `hit_test_window_controls(ctx)`
/// is already mutably borrowed (`[app_box + 0x78] != 0`). When true, skipping the call
/// and returning `0xff` avoids the `RefCell already borrowed` error-logging storm during
/// voice calls / window restoration without altering refcounts or caller drop behavior.
extern "C" fn should_skip_hit_test_window_controls(ctx: usize) -> u8 {
    if !looks_like_user_ptr(ctx) {
        return 0;
    }
    let Some(app_box) = read_usize_safe(ctx + 0x28) else {
        return 0;
    };
    if app_box == usize::MAX || !looks_like_user_ptr(app_box) {
        return 0;
    }
    let Some(strong) = read_usize_safe(app_box) else {
        return 0;
    };
    if strong == 0 {
        return 0;
    }
    let Some(borrow_flag) = read_usize_safe(app_box + 0x78) else {
        return 0;
    };
    if borrow_flag != 0 {
        let n = HIT_TEST_REENTRY_SKIPPED.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 5 || n % 500 == 0 {
            early_log(format!(
                "hit_test_window_controls: skipped re-entrant RefCell borrow #{n} (flag={borrow_flag:#x})"
            ));
        }
        1
    } else {
        0
    }
}

fn encode_hit_test_reentry_detour(check_fn: u64, trampoline_addr: u64) -> Vec<u8> {
    let mut s = Vec::with_capacity(64);
    // endbr64
    s.extend_from_slice(&[0xF3, 0x0F, 0x1E, 0xFA]);
    // push rcx, rdx, r8, r9 (RSP % 16 == 8)
    s.extend_from_slice(&[0x51, 0x52, 0x41, 0x50, 0x41, 0x51]);
    // sub rsp, 0x28 (shadow space + align -> RSP % 16 == 0)
    s.extend_from_slice(&[0x48, 0x83, 0xEC, 0x28]);
    // mov rax, check_fn; call rax
    s.extend_from_slice(&[0x48, 0xB8]);
    s.extend_from_slice(&check_fn.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xD0]);
    // add rsp, 0x28; pop r9, r8, rdx, rcx
    s.extend_from_slice(&[0x48, 0x83, 0xC4, 0x28]);
    s.extend_from_slice(&[0x41, 0x59, 0x41, 0x58, 0x5A, 0x59]);
    // test al, al; jnz .skip (skip 12-byte abs jmp)
    s.extend_from_slice(&[0x84, 0xC0, 0x75, 0x0C]);
    // mov rax, trampoline_addr; jmp rax
    s.extend_from_slice(&[0x48, 0xB8]);
    s.extend_from_slice(&trampoline_addr.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xE0]);
    // .skip: mov al, 0xff; ret
    s.extend_from_slice(&[0xB0, 0xFF, 0xC3]);
    s
}

fn install_hit_test_reentry_guard(
    base: usize,
    prof: &build::BuildProfile,
) -> Result<(usize, usize), String> {
    if prof.rva_hit_test_window_controls == 0 || prof.hit_test_window_controls_prologue.len() < 12 {
        return Err("hit_test_window_controls layout unavailable for this build".into());
    }
    let target = base + prof.rva_hit_test_window_controls;
    let expected = prof.hit_test_window_controls_prologue;
    if !embedded::memory::is_readable(target, expected.len()) {
        return Err(format!("hit_test_window_controls unreadable at {target:#x}"));
    }
    let actual = unsafe { std::slice::from_raw_parts(target as *const u8, expected.len()) };
    if actual != expected {
        return Err(format!(
            "hit_test_window_controls prologue mismatch at {target:#x}"
        ));
    }
    let page = unsafe {
        detour::alloc_exec_page()
            .ok_or_else(|| "VirtualAlloc failed for hit_test_window_controls guard".to_string())?
    };
    let page_addr = page as usize;
    let trampoline_addr = page_addr + 0x80;
    let stub = encode_hit_test_reentry_detour(
        should_skip_hit_test_window_controls as *const () as usize as u64,
        trampoline_addr as u64,
    );
    if stub.len() > 0x80 {
        return Err("hit_test_window_controls guard stub exceeds 0x80 bytes".into());
    }
    let trampoline = detour::encode_trampoline(expected, (target + expected.len()) as u64);
    if 0x80 + trampoline.len() > 4096 {
        return Err("hit_test_window_controls trampoline exceeds page".into());
    }
    unsafe {
        std::ptr::copy_nonoverlapping(stub.as_ptr(), page as *mut u8, stub.len());
        std::ptr::copy_nonoverlapping(
            trampoline.as_ptr(),
            trampoline_addr as *mut u8,
            trampoline.len(),
        );
    }
    let patch = detour::encode_abs_jmp_rax(page_addr as u64);
    apply_patch(target, &patch)?;
    Ok((page_addr, trampoline_addr))
}

fn check_app_refcell_borrowed(ctx: usize, counter: &AtomicU64, label: &str) -> u8 {
    if !looks_like_user_ptr(ctx) {
        return 0;
    }
    let Some(app_box) = read_usize_safe(ctx + 0x28) else {
        return 0;
    };
    if app_box == usize::MAX || !looks_like_user_ptr(app_box) {
        return 0;
    }
    let Some(strong) = read_usize_safe(app_box) else {
        return 0;
    };
    if strong == 0 {
        return 0;
    }
    let Some(borrow_flag) = read_usize_safe(app_box + 0x78) else {
        return 0;
    };
    if borrow_flag != 0 {
        let n = counter.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 5 || n % 500 == 0 {
            early_log(format!(
                "{label}: skipped re-entrant RefCell borrow #{n} (flag={borrow_flag:#x})"
            ));
        }
        1
    } else {
        0
    }
}

extern "C" fn should_skip_handle_resize(ctx: usize) -> u8 {
    check_app_refcell_borrowed(ctx, &HANDLE_RESIZE_REENTRY_SKIPPED, "handle_resize")
}

extern "C" fn should_skip_handle_move(ctx: usize) -> u8 {
    check_app_refcell_borrowed(ctx, &HANDLE_MOVE_REENTRY_SKIPPED, "handle_move")
}

/// Detour stub for void GPUI window event handlers (`handle_resize`, `handle_move`):
/// when `check_fn(rcx)` returns non-zero, returns immediately without modifying
/// refcounts (caller wrapper drops `ctx + 0x28` after the call returns).
fn encode_void_reentry_detour(check_fn: u64, trampoline_addr: u64) -> Vec<u8> {
    let mut s = Vec::with_capacity(64);
    // endbr64
    s.extend_from_slice(&[0xF3, 0x0F, 0x1E, 0xFA]);
    // push rcx, rdx, r8, r9 (RSP % 16 == 8)
    s.extend_from_slice(&[0x51, 0x52, 0x41, 0x50, 0x41, 0x51]);
    // sub rsp, 0x28 (shadow space + align -> RSP % 16 == 0)
    s.extend_from_slice(&[0x48, 0x83, 0xEC, 0x28]);
    // mov rax, check_fn; call rax
    s.extend_from_slice(&[0x48, 0xB8]);
    s.extend_from_slice(&check_fn.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xD0]);
    // add rsp, 0x28; pop r9, r8, rdx, rcx
    s.extend_from_slice(&[0x48, 0x83, 0xC4, 0x28]);
    s.extend_from_slice(&[0x41, 0x59, 0x41, 0x58, 0x5A, 0x59]);
    // test al, al; jnz .skip (skip 12-byte abs jmp)
    s.extend_from_slice(&[0x84, 0xC0, 0x75, 0x0C]);
    // mov rax, trampoline_addr; jmp rax
    s.extend_from_slice(&[0x48, 0xB8]);
    s.extend_from_slice(&trampoline_addr.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xE0]);
    // .skip: ret
    s.push(0xC3);
    s
}

fn install_void_reentry_guard(
    base: usize,
    rva: usize,
    expected: &[u8],
    check_fn: extern "C" fn(usize) -> u8,
    label: &str,
) -> Result<(usize, usize), String> {
    if rva == 0 || expected.len() < 12 {
        return Err(format!("{label} layout unavailable for this build"));
    }
    let target = base + rva;
    if !embedded::memory::is_readable(target, expected.len()) {
        return Err(format!("{label} unreadable at {target:#x}"));
    }
    let actual = unsafe { std::slice::from_raw_parts(target as *const u8, expected.len()) };
    if actual != expected {
        return Err(format!("{label} prologue mismatch at {target:#x}"));
    }
    let page = unsafe {
        detour::alloc_exec_page()
            .ok_or_else(|| format!("VirtualAlloc failed for {label} guard"))?
    };
    let page_addr = page as usize;
    let trampoline_addr = page_addr + 0x80;
    let stub = encode_void_reentry_detour(check_fn as *const () as usize as u64, trampoline_addr as u64);
    if stub.len() > 0x80 {
        return Err(format!("{label} guard stub exceeds 0x80 bytes"));
    }
    let trampoline = detour::encode_trampoline(expected, (target + expected.len()) as u64);
    if 0x80 + trampoline.len() > 4096 {
        return Err(format!("{label} trampoline exceeds page"));
    }
    unsafe {
        std::ptr::copy_nonoverlapping(stub.as_ptr(), page as *mut u8, stub.len());
        std::ptr::copy_nonoverlapping(
            trampoline.as_ptr(),
            trampoline_addr as *mut u8,
            trampoline.len(),
        );
    }
    let patch = detour::encode_abs_jmp_rax(page_addr as u64);
    apply_patch(target, &patch)?;
    Ok((page_addr, trampoline_addr))
}

extern "C" fn observe_gateway_frame(_sret: usize, _state: usize, payload_ptr: usize, _meta: usize) {
    let n = GW_FRAME_HITS.fetch_add(1, Ordering::Relaxed);
    if !looks_like_user_ptr(payload_ptr) {
        return;
    }
    let w = unsafe { std::slice::from_raw_parts_mut(payload_ptr as *mut usize, 2) };
    let (ptr, len, len_slot): (usize, usize, *mut usize) = if w[0] == 0 {
        if looks_like_user_ptr(w[1]) {
            let inner = unsafe { std::slice::from_raw_parts_mut(w[1] as *mut usize, 3) };
            (inner[1], inner[2], &mut inner[2] as *mut usize)
        } else {
            (0, 0, std::ptr::null_mut())
        }
    } else {
        (w[0], w[1], &mut w[1] as *mut usize)
    };
    if !looks_like_user_ptr(ptr) || len == 0 || len >= 16 * 1024 * 1024 {
        return;
    }
    let slice = unsafe { std::slice::from_raw_parts_mut(ptr as *mut u8, len) };
    if slice[0] == 0x83 {
        if n < 20 {
            abi_log(format!("[abi] gateway_frame #{n}: ETF len={len}"));
        }
        return;
    }
    let Ok(mut v) = serde_json::from_slice::<serde_json::Value>(slice) else {
        if n < 20 {
            abi_log(format!(
                "[abi] gateway_frame #{n}: raw len={len} head={}",
                hex(&slice[..len.min(4)])
            ));
        }
        return;
    };

    let op = v.get("op").and_then(|x| x.as_u64());
    let mut t_owned = v.get("t").and_then(|x| x.as_str()).map(str::to_string);
    let mut outcome = ChainOutcome::Pass;
    let mut plugin_logs = Vec::new();
    if op == Some(0) {
        let mut rewrite_t: Option<String> = None;
        if let (Some(ref ev_name), Some(d_val)) = (t_owned.as_deref(), v.get_mut("d")) {
            if let Ok(mut hs) = host_state().try_lock() {
                outcome = plugin_chain().run_dispatch(&mut hs, ev_name, d_val);
                if !hs.logs.is_empty() {
                    plugin_logs.append(&mut hs.logs);
                }
            }
            if matches!(outcome, ChainOutcome::Changed) {
                rewrite_t = d_val
                    .as_object_mut()
                    .and_then(|obj| obj.remove("_pv_rewrite_t"))
                    .and_then(|val| val.as_str().map(str::to_string));
            }
        }
        if let Some(new_t) = rewrite_t {
            if let Some(v_obj) = v.as_object_mut() {
                v_obj.insert("t".to_string(), serde_json::Value::String(new_t.clone()));
            }
            t_owned = Some(new_t);
        }
    }
    for line in plugin_logs {
        abi_log(format!("[plugin] {line}"));
    }

    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    let mut acted = "";
    if active && !len_slot.is_null() {
        match outcome {
            ChainOutcome::Drop => {
                let noop = b"{\"op\":11}";
                if len >= noop.len() {
                    slice[..noop.len()].copy_from_slice(noop);
                    unsafe { *len_slot = noop.len() };
                    acted = " [gw-dropped->op11]";
                }
            }
            ChainOutcome::Changed => {
                if let Ok(new_bytes) = serde_json::to_vec(&v) {
                    if w[0] == 0 {
                        let inner = unsafe { std::slice::from_raw_parts_mut(w[1] as *mut usize, 3) };
                        let cap = inner[0];
                        if new_bytes.len() <= cap {
                            unsafe {
                                std::ptr::copy_nonoverlapping(
                                    new_bytes.as_ptr(),
                                    inner[1] as *mut u8,
                                    new_bytes.len(),
                                );
                                inner[2] = new_bytes.len();
                            }
                            acted = " [gw-dispatch-rewritten]";
                        } else if let Some((new_cap, new_ptr)) = unsafe { rust_alloc_copy_cap(&new_bytes) } {
                            inner[0] = new_cap;
                            inner[1] = new_ptr;
                            inner[2] = new_bytes.len();
                            acted = " [gw-dispatch-rewritten-alloc]";
                        } else {
                            acted = " [gw-dispatch-too-large]";
                        }
                    } else if new_bytes.len() <= len {
                        slice[..new_bytes.len()].copy_from_slice(&new_bytes);
                        unsafe { *len_slot = new_bytes.len() };
                        acted = " [gw-dispatch-rewritten]";
                    } else {
                        let (new_ptr, new_len) = stash_gw_frame_bytes(&new_bytes);
                        w[0] = new_ptr;
                        w[1] = new_len;
                        acted = " [gw-dispatch-rewritten-alloc]";
                    }
                }
            }
            _ => {}
        }
    }

    if n < 20 || !matches!(outcome, ChainOutcome::Pass) {
        let t_disp = t_owned.as_deref().unwrap_or("-");
        abi_log(format!(
            "[abi] gateway_frame #{n}: JSON len={len} op={op:?} t={t_disp} chain={outcome:?}{acted}"
        ));
    }
}

fn apply_theme_to_ptr(theme_ptr: usize) -> String {
    let mut applied = String::new();
    if theme_ptr % 8 != 0 || !memory_range_accessible(theme_ptr, MANA_THEME_SIZE, false) {
        return applied;
    }
    let overlay = current_theme_overlay();
    if let Some(code) = overlay.base_theme {
        let slot = theme_ptr + MANA_BASE_THEME_OFFSET;
        if memory_range_accessible(slot, 1, true) {
            unsafe { *(slot as *mut u8) = code };
            applied.push_str(" [base_theme-applied]");
        }
    }
    if let Some((table_at, arc_ptr, tag)) = unsafe { colors_table_for_theme(theme_ptr) } {
        let (hits, painted) =
            unsafe { apply_palette(&overlay.palette, table_at, arc_ptr, tag) };
        if hits > 0 {
            applied.push_str(&format!(" [colors={hits} tables_painted={painted}]"));
        } else if overlay.palette.is_empty() && painted > 0 {
            applied.push_str(&format!(" [theme-restored tables={painted}]"));
        }
    }
    applied
}

extern "C" fn observe_mana_set_global(cx: usize, theme_ptr: usize, _r8: usize, _r9: usize) {
    let n = MANA_SET_HITS.fetch_add(1, Ordering::Relaxed);
    if !looks_like_user_ptr(theme_ptr) {
        return;
    }
    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    let applied = if active {
        THEME_DIRTY.store(false, Ordering::Release);
        apply_theme_to_ptr(theme_ptr)
    } else {
        String::new()
    };
    if n < 10 {
        let mut base_theme = 0u8;
        let mut grad_tag = 0u8;
        let mut colors_arc = 0usize;
        if theme_ptr % 8 == 0 && memory_range_accessible(theme_ptr, MANA_THEME_SIZE, false) {
            unsafe {
                base_theme = *(theme_ptr.wrapping_add(0xb8) as *const u8);
                grad_tag = *(theme_ptr.wrapping_add(0xa0) as *const u8);
                colors_arc = *(theme_ptr.wrapping_add(0x10 + 8) as *const usize);
            }
        }
        abi_log(format!(
            "[ui] mana_set_global #{n}: cx={cx:#x} theme={theme_ptr:#x} base_theme={base_theme} grad_tag={grad_tag} colors_arc={colors_arc:#x}{applied}"
        ));
    }
}

extern "C" fn observe_mana_theme_sync(cx: usize, _r2: usize, _r3: usize, _r4: usize) {
    let n = MANA_SYNC_HITS.fetch_add(1, Ordering::Relaxed);
    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    let mut applied = String::new();
    if active && THEME_DIRTY.swap(false, Ordering::AcqRel) && looks_like_user_ptr(cx) {
        let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
        if base != 0 {
            let get_global: extern "C" fn(usize) -> usize =
                unsafe { std::mem::transmute(base + build::current().rva_mana_get_global) };
            let theme_ptr = get_global(cx);
            if looks_like_user_ptr(theme_ptr) {
                applied = apply_theme_to_ptr(theme_ptr);
            }
        }
    }
    if n < 10 || !applied.is_empty() {
        abi_log(format!("[ui] mana_theme_sync #{n}: cx={cx:#x}{applied}"));
    }
}

extern "C" fn observe_overlay_render(sret: usize, cx: usize, r8: usize, r9: usize) {
    let n = OVERLAY_RENDER_HITS.fetch_add(1, Ordering::Relaxed);
    if n < 5 {
        abi_log(format!(
            "[ui] overlay_render #{n}: sret={sret:#x} cx={cx:#x} r8={r8:#x} r9={r9:#x}"
        ));
    }
}

#[no_mangle]
pub extern "system" fn pv_access_gate_hook() -> u32 {
    HOOK_HITS.fetch_add(1, Ordering::Relaxed);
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
}

/// Applies the access-gate bypass for either the legacy 2.0.101652 anchor or
/// newer experiment-evaluator builds. Fails closed when nothing usable exists.
fn install_gate_bypass(image: &Image, mode: &str) -> Result<(), String> {
    match locate_access_gate(image) {
        Ok(reader_rva) => {
            let base = image.base;
            let target = base + reader_rva as usize;
            early_log(format!("access_gate reader rva = {reader_rva:#x} va = {target:#x}"));
            let bytes = unsafe { std::slice::from_raw_parts(target as *const u8, 16) };
            early_log(format!("reader prologue: {}", hex(bytes)));

            match mode {
                "patch" | "net-active" => {
                    apply_patch(target, &[0xB0, 0x02, 0xC3])?;
                    early_log("patched entry to B0 02 C3 (mov al,2; ret)");
                }
                "hook" => {
                    let hook_addr = pv_access_gate_hook as *const () as usize;
                    let mut patch = Vec::with_capacity(14);
                    patch.extend_from_slice(&[0xFF, 0x25, 0x00, 0x00, 0x00, 0x00]);
                    patch.extend_from_slice(&(hook_addr as u64).to_le_bytes());
                    apply_patch(target, &patch)?;
                    early_log(format!("installed absolute jmp hook -> {hook_addr:#x}"));
                }
                _ => {
                    early_log("probe mode: no patch written");
                }
            }
            let after = unsafe { std::slice::from_raw_parts(target as *const u8, 16) };
            early_log(format!("after: {}", hex(after)));
            Ok(())
        }
        Err(legacy_err) => {
            early_log(format!("legacy access-gate anchor not usable: {legacy_err}"));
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
                Ok(gate) => early_log(format!(
                    "access-gate experiments present: {}; patched evaluators {} -> B0 01 C3 (return Some(true))",
                    gate.experiments.join(", "),
                    gate.evaluators
                        .iter()
                        .map(|rva| format!("{rva:#x}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
                Err(e) => {
                    early_log(format!("access-gate evaluator bypass failed: {e}"));
                    errors.push(format!("evaluators: {e}"));
                }
            }
            match &mapper_result {
                Ok(rva) => early_log(format!(
                    "patched access-gate mapper {rva:#x} -> B8 02 00 00 00 C3 (mov eax,2; ret; normal route page)"
                )),
                Err(e) => {
                    early_log(format!("access-gate mapper bypass failed: {e}"));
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
        fallback_sig: None,
    }
}

fn early_install(mode: &str) -> Result<(), String> {
    let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    if base == 0 {
        return Err("GetModuleHandleW(NULL) failed".into());
    }
    early_log(format!("image base = {base:#x}"));
    let prof = build::detect_and_latch(base)?;
    early_log(format!("detected Phoenix build {}", prof.build.as_str()));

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
                observe_mana_set_global as extern "C" fn(usize, usize, usize, usize),
            ),
            (
                "mana_theme_sync",
                &prof.mana_theme_sync,
                observe_mana_theme_sync as extern "C" fn(usize, usize, usize, usize),
            ),
            (
                "overlay_render",
                &prof.overlay_render,
                observe_overlay_render as extern "C" fn(usize, usize, usize, usize),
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
                        gate_result = Err(format!("access-gate bypass failed: {e}"));
                    }
                }
                Err(e) => {
                    early_log(format!("access-gate PE parse failed (fail-closed): {e}"));
                    gate_result = Err(format!("access-gate PE parse failed: {e}"));
                }
            }
        }
        for (name, spec, obs) in [
            ("http_send", &prof.http_send, observe_http_send as extern "C" fn(usize, usize, usize, usize)),
            (
                "gateway_send_text",
                &prof.gateway_send_text,
                observe_gateway_send_text as extern "C" fn(usize, usize, usize, usize),
            ),
            (
                "gateway_inflate",
                &prof.gateway_inflate,
                observe_gateway_inflate as extern "C" fn(usize, usize, usize, usize),
            ),
            (
                "gateway_frame",
                &prof.gateway_frame,
                observe_gateway_frame as extern "C" fn(usize, usize, usize, usize),
            ),
            (
                "mana_set_global",
                &prof.mana_set_global,
                observe_mana_set_global as extern "C" fn(usize, usize, usize, usize),
            ),
            (
                "mana_theme_sync",
                &prof.mana_theme_sync,
                observe_mana_theme_sync as extern "C" fn(usize, usize, usize, usize),
            ),
        ] {
            let target = hook_target(spec);
            match install_observer_detour(base, &target, obs) {
                Ok((page, tramp)) => early_log(format!(
                    "installed {name} observer rva={:#x} page={page:#x} trampoline={tramp:#x}",
                    spec.rva
                )),
                Err(e) if mode == "net-active" => {
                    early_log(format!("skipped {name} observer (fail-closed): {e}"));
                }
                Err(e) => return Err(e),
            }
        }
        if mode == "net-active" {
            match install_pending_delete_hook(base, prof) {
                Ok((page, tramp)) => early_log(format!(
                    "installed pending_delete_record detour rva={:#x} page={page:#x} trampoline={tramp:#x}",
                    prof.rva_pending_delete_record
                )),
                Err(e) => {
                    early_log(format!("skipped pending_delete_record detour (fail-closed): {e}"));
                }
            }
            if std::env::var_os("PV_NO_HIT_TEST_GUARD").is_none() {
                match install_hit_test_reentry_guard(base, prof) {
                    Ok((page, tramp)) => early_log(format!(
                        "installed hit_test_window_controls guard rva={:#x} page={page:#x} trampoline={tramp:#x}",
                        prof.rva_hit_test_window_controls
                    )),
                    Err(e) => {
                        early_log(format!(
                            "skipped hit_test_window_controls guard (fail-closed): {e}"
                        ));
                    }
                }
                match install_void_reentry_guard(
                    base,
                    prof.rva_handle_resize,
                    prof.handle_resize_prologue,
                    should_skip_handle_resize,
                    "handle_resize",
                ) {
                    Ok((page, tramp)) => early_log(format!(
                        "installed handle_resize guard rva={:#x} page={page:#x} trampoline={tramp:#x}",
                        prof.rva_handle_resize
                    )),
                    Err(e) => {
                        early_log(format!("skipped handle_resize guard (fail-closed): {e}"));
                    }
                }
                match install_void_reentry_guard(
                    base,
                    prof.rva_handle_move,
                    prof.handle_move_prologue,
                    should_skip_handle_move,
                    "handle_move",
                ) {
                    Ok((page, tramp)) => early_log(format!(
                        "installed handle_move guard rva={:#x} page={page:#x} trampoline={tramp:#x}",
                        prof.rva_handle_move
                    )),
                    Err(e) => {
                        early_log(format!("skipped handle_move guard (fail-closed): {e}"));
                    }
                }
            }
        }
        if mode == "net-active" && std::env::var_os("PV_NO_EMBEDDED_UI").is_none() {
            match embedded::install(base) {
                Ok(()) => early_log("embedded GPUI settings hooks installed"),
                Err(e) => early_log(format!("embedded GPUI settings skipped (fail-closed): {e}")),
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
    fn encodes_pending_delete_detour_with_exact_branch_offset() {
        let stub = encode_pending_delete_detour(0x1111, 0x2222, 0x3333);
        assert!(stub.len() <= 0x80);
        assert_eq!(&stub[0..4], &[0xF3, 0x0F, 0x1E, 0xFA]);
        let jnz_pos = stub
            .windows(4)
            .position(|w| w == [0x84, 0xC0, 0x75, 0x0C])
            .expect("test al, al; jnz .suppressed");
        let after_jmp = jnz_pos + 4 + 12;
        assert_eq!(stub[after_jmp], 0x51, "push rcx at .suppressed");
        assert_eq!(&stub[stub.len() - 4..], &[0x5A, 0x31, 0xC0, 0xC3]);
    }

    #[test]
    fn encodes_hit_test_reentry_detour_with_exact_branch_offset() {
        let stub = encode_hit_test_reentry_detour(0x1111, 0x2222);
        assert!(stub.len() <= 0x80);
        assert_eq!(&stub[0..4], &[0xF3, 0x0F, 0x1E, 0xFA]);
        let jnz_pos = stub
            .windows(4)
            .position(|w| w == [0x84, 0xC0, 0x75, 0x0C])
            .expect("test al, al; jnz .skip");
        let after_jmp = jnz_pos + 4 + 12;
        assert_eq!(&stub[after_jmp..], &[0xB0, 0xFF, 0xC3]);
    }

    #[test]
    fn encodes_void_reentry_detour_with_exact_branch_offset() {
        let stub = encode_void_reentry_detour(0x1111, 0x2222);
        assert!(stub.len() <= 0x80);
        assert_eq!(&stub[0..4], &[0xF3, 0x0F, 0x1E, 0xFA]);
        let jnz_pos = stub
            .windows(4)
            .position(|w| w == [0x84, 0xC0, 0x75, 0x0C])
            .expect("test al, al; jnz .skip");
        let after_jmp = jnz_pos + 4 + 12;
        assert_eq!(&stub[after_jmp..], &[0xC3]);
    }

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

        let qc = ensure_quickcss_file();
        assert!(qc.is_file());
        std::fs::write(&qc, ":root { --brand-500: #ff55aa; }").unwrap();
        assert!(reload_quickcss() > 0);

        let exported = export_settings_json().unwrap();
        assert!(exported.is_file());
        import_settings_json().unwrap();
        assert!(cfg.is_file());

        std::env::remove_var("PV_CONFIG");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
