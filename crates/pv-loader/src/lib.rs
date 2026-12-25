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
pub mod hook_registry;
mod sigscan;
mod ui;

use detour::{
    apply_patch, install_counting_detour, install_observer_detour, install_wrapper_detour,
    HookTarget,
};
use pv_core::pv_log;
use pv_core::{
    logging as pvlog, normalize_route, parse_css_color_vars, parse_hex_rgba, split_query, Chain,
    ChainOutcome, Config, HostState, HttpMethod, LogCategory, LogLevel, LoggingConfig,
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
struct ProcessMemoryCounters {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
    private_usage: usize,
}

/// Returns `(working_set_bytes, private_bytes)` for the current process.
fn process_memory_bytes() -> Option<(usize, usize)> {
    #[link(name = "kernel32")]
    extern "system" {
        fn K32GetProcessMemoryInfo(
            h_process: Handle,
            ppsmem_counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
        fn GetCurrentProcess() -> Handle;
    }
    let mut pmc: ProcessMemoryCounters = unsafe { std::mem::zeroed() };
    pmc.cb = std::mem::size_of::<ProcessMemoryCounters>() as u32;
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb) };
    if ok == 0 {
        None
    } else {
        Some((pmc.working_set_size, pmc.private_usage))
    }
}

#[repr(C)]
struct ExceptionRecord {
    exception_code: u32,
    exception_flags: u32,
    exception_record: *mut ExceptionRecord,
    exception_address: *mut c_void,
    number_parameters: u32,
    exception_information: [usize; 15],
}

#[repr(C)]
struct ExceptionPointers {
    exception_record: *mut ExceptionRecord,
    context_record: *mut c_void,
}

static CRASH_DIAG_INSTALLED: AtomicBool = AtomicBool::new(false);
static FATAL_EX_LOGS: AtomicU64 = AtomicU64::new(0);

fn append_crash_line(line: &str) {
    abi_log(line.to_string());
    if let Some(path) = std::env::var_os("PV_LOG").map(PathBuf::from) {
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{line}");
            let _ = f.flush();
        }
    }
}

unsafe extern "system" fn veh_crash_logger(info: *mut ExceptionPointers) -> i32 {
    const EXCEPTION_CONTINUE_SEARCH: i32 = 0;
    const GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS: u32 = 0x0000_0004;
    const GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT: u32 = 0x0000_0002;

    if info.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let rec = (*info).exception_record;
    if rec.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let code = (*rec).exception_code;
    let is_fatal = matches!(
        code,
        0xC000_0005 // ACCESS_VIOLATION
            | 0xC000_001D // ILLEGAL_INSTRUCTION (ud2)
            | 0xC000_0094 // INT_DIVIDE_BY_ZERO
            | 0xC000_00FD // STACK_OVERFLOW
            | 0xC000_0409 // STACK_BUFFER_OVERRUN
    );
    if !is_fatal {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    if FATAL_EX_LOGS.fetch_add(1, Ordering::Relaxed) >= 8 {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let addr = (*rec).exception_address as usize;
    let mut hmod: Handle = std::ptr::null_mut();
    let ok = GetModuleHandleExW(
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
        addr as *const u16,
        &mut hmod,
    );
    let (mod_name, rva) = if ok != 0 && !hmod.is_null() {
        let mut buf = [0u16; 260];
        let n = GetModuleFileNameW(hmod, buf.as_mut_ptr(), buf.len() as u32) as usize;
        let full = String::from_utf16_lossy(&buf[..n.min(buf.len())]);
        let short = full.rsplit(['\\', '/']).next().unwrap_or("unknown").to_string();
        (short, addr.saturating_sub(hmod as usize))
    } else {
        ("unknown".to_string(), addr)
    };
    let access_info = if code == 0xC000_0005 && (*rec).number_parameters >= 2 {
        format!(
            " op={} target={:#x}",
            (*rec).exception_information[0],
            (*rec).exception_information[1]
        )
    } else {
        String::new()
    };
    let mut mem_info = String::new();
    if mod_name == "unknown" {
        let mut mbi: MemoryBasicInformation = std::mem::zeroed();
        if VirtualQuery(addr as *const c_void, &mut mbi, std::mem::size_of::<MemoryBasicInformation>()) != 0 {
            mem_info = format!(
                " mem=[base={:#x} alloc={:#x} size={:#x} state={:#x} prot={:#x} type={:#x}]",
                mbi.base_address as usize,
                mbi.allocation_base as usize,
                mbi.region_size,
                mbi.state,
                mbi.protect,
                mbi.mem_type
            );
        }
    }
    let mut reg_info = String::new();
    let mut obj_info = String::new();
    let mut stk_info = String::new();
    let ctx = (*info).context_record as usize;
    if memory_range_accessible(ctx, 0x100, false) {
        let rax = std::ptr::read_unaligned((ctx + 0x78) as *const usize);
        let rcx = std::ptr::read_unaligned((ctx + 0x80) as *const usize);
        let rdx = std::ptr::read_unaligned((ctx + 0x88) as *const usize);
        let rbx = std::ptr::read_unaligned((ctx + 0x90) as *const usize);
        let rsp = std::ptr::read_unaligned((ctx + 0x98) as *const usize);
        let rbp = std::ptr::read_unaligned((ctx + 0xa0) as *const usize);
        let rsi = std::ptr::read_unaligned((ctx + 0xa8) as *const usize);
        let rdi = std::ptr::read_unaligned((ctx + 0xb0) as *const usize);
        let r8 = std::ptr::read_unaligned((ctx + 0xb8) as *const usize);
        let r9 = std::ptr::read_unaligned((ctx + 0xc0) as *const usize);
        let r10 = std::ptr::read_unaligned((ctx + 0xc8) as *const usize);
        let r11 = std::ptr::read_unaligned((ctx + 0xd0) as *const usize);
        let r12 = std::ptr::read_unaligned((ctx + 0xd8) as *const usize);
        let r13 = std::ptr::read_unaligned((ctx + 0xe0) as *const usize);
        let r14 = std::ptr::read_unaligned((ctx + 0xe8) as *const usize);
        let r15 = std::ptr::read_unaligned((ctx + 0xf0) as *const usize);
        reg_info = format!(
            " regs=[rax={rax:#x} rcx={rcx:#x} rdx={rdx:#x} rbx={rbx:#x} rsp={rsp:#x} rbp={rbp:#x} rsi={rsi:#x} rdi={rdi:#x} r8={r8:#x} r9={r9:#x} r10={r10:#x} r11={r11:#x} r12={r12:#x} r13={r13:#x} r14={r14:#x} r15={r15:#x}]"
        );
        // Dump the first two words of candidate object pointers (`rdi`/`rdx`) and the
        // first 8 qwords behind their second word (candidate vtable / fat pointer).
        for (name, ptr) in [("rdi", rdi), ("rdx", rdx)] {
            if !memory_range_accessible(ptr, 16, false) {
                continue;
            }
            let w0 = std::ptr::read_unaligned(ptr as *const usize);
            let w1 = std::ptr::read_unaligned((ptr + 8) as *const usize);
            obj_info.push_str(&format!(" {name}=[w0={w0:#x} w1={w1:#x}]"));
            if memory_range_accessible(w1, 0x40, false) {
                let mut vt = String::new();
                for i in 0..8usize {
                    let val = std::ptr::read_unaligned((w1 + i * 8) as *const usize);
                    vt.push_str(&format!("{val:#x} "));
                }
                obj_info.push_str(&format!(" {name}_w1=[{}]", vt.trim_end()));
            }
        }
        if memory_range_accessible(rsp, 0x140, false) {
            let mut stk_parts = Vec::new();
            for off in (0..0x140usize).step_by(8) {
                let val = std::ptr::read_unaligned((rsp + off) as *const usize);
                if val < 0x10000 {
                    continue;
                }
                let mut sm: Handle = std::ptr::null_mut();
                if GetModuleHandleExW(
                    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS
                        | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                    val as *const u16,
                    &mut sm,
                ) != 0
                    && !sm.is_null()
                {
                    let mut buf = [0u16; 260];
                    let n = GetModuleFileNameW(sm, buf.as_mut_ptr(), buf.len() as u32) as usize;
                    let full = String::from_utf16_lossy(&buf[..n.min(buf.len())]);
                    let short = full.rsplit(['\\', '/']).next().unwrap_or("?").to_string();
                    stk_parts.push(format!("+{off:#x}:{short}+{:#x}", val.saturating_sub(sm as usize)));
                    if stk_parts.len() >= 10 {
                        break;
                    }
                }
            }
            if !stk_parts.is_empty() {
                stk_info = format!(" stk=[{}]", stk_parts.join(" "));
            }
        }
    }
    let mut frames = [std::ptr::null_mut::<c_void>(); 12];
    let n_frames = RtlCaptureStackBackTrace(0, frames.len() as u32, frames.as_mut_ptr(), std::ptr::null_mut()) as usize;
    let mut bt_parts = Vec::with_capacity(n_frames);
    for &f in &frames[..n_frames.min(frames.len())] {
        let fa = f as usize;
        if fa == 0 {
            continue;
        }
        let mut fm: Handle = std::ptr::null_mut();
        if GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            fa as *const u16,
            &mut fm,
        ) != 0
            && !fm.is_null()
        {
            let mut buf = [0u16; 260];
            let n = GetModuleFileNameW(fm, buf.as_mut_ptr(), buf.len() as u32) as usize;
            let full = String::from_utf16_lossy(&buf[..n.min(buf.len())]);
            let short = full.rsplit(['\\', '/']).next().unwrap_or("?").to_string();
            bt_parts.push(format!("{short}+{:#x}", fa.saturating_sub(fm as usize)));
        } else {
            bt_parts.push(format!("{fa:#x}"));
        }
    }
    append_crash_line(&format!(
        "[crash-veh] pid={} tid={} code={code:#010x} mod={mod_name} rva={rva:#x} addr={addr:#x}{access_info}{mem_info}{reg_info}{obj_info}{stk_info} bt=[{}]",
        std::process::id(),
        GetCurrentThreadId(),
        bt_parts.join(" <- ")
    ));
    EXCEPTION_CONTINUE_SEARCH
}

fn install_crash_diagnostics() {
    if CRASH_DIAG_INSTALLED.swap(true, Ordering::AcqRel) {
        return;
    }
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let loc = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown".to_string());
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "non-string panic".to_string()
        };
        append_crash_line(&format!(
            "[crash-panic] pid={} at {loc}: {msg}",
            std::process::id()
        ));
        prev(info);
    }));
    unsafe {
        let _ = AddVectoredExceptionHandler(1, veh_crash_logger);
    }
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
    let log_path = std::env::var_os("PV_LOG").map(PathBuf::from);
    let mut file: Option<File> = None;
    if let Some(path) = log_path {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match OpenOptions::new().create(true).append(true).open(&path) {
            Ok(f) => {
                file = Some(f);
                pv_log!(
                    LogCategory::Config,
                    LogLevel::Info,
                    "pv-loader/worker",
                    "log file opened path={}",
                    path.display()
                );
            }
            Err(e) => {
                pv_log!(
                    LogCategory::Config,
                    LogLevel::Error,
                    "pv-loader/worker",
                    "log file open failed path={} error={e}",
                    path.display()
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
    let is_emb = msg.starts_with("[emb]");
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
    if is_emb {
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
    HOST_STATE.get_or_init(|| {
        let cfg = load_config_from_env();
        pv_core::set_manual_language(cfg.language.as_deref());
        pvlog::apply_config(&cfg.logging);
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

pub(crate) fn dispatch_pending_rest(pending: Vec<pv_core::PendingRestRequest>) {
    if pending.is_empty() {
        return;
    }
    std::thread::Builder::new()
        .name("pv-pending-rest".into())
        .spawn(move || {
            for req in pending {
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
                    Ok(_) => {
                        pv_log!(
                            LogCategory::Rest,
                            LogLevel::Info,
                            "pv-loader/pending_rest",
                            "dispatched plugin={} method={} path={path}",
                            req.plugin_id,
                            req.method.as_str()
                        );
                    }
                    Err(e) => {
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
        })
        .ok();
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

unsafe fn read_process_bytes(addr: usize, max: usize) -> Option<&'static [u8]> {
    if addr < 0x10000 {
        return None;
    }
    let mut mbi: MemoryBasicInformation = std::mem::zeroed();
    if VirtualQuery(addr as *const c_void, &mut mbi, std::mem::size_of::<MemoryBasicInformation>()) == 0 {
        return None;
    }
    if mbi.state != 0x1000 {
        return None;
    }
    let prot = mbi.protect & 0xff;
    if !matches!(prot, 0x02 | 0x04 | 0x08 | 0x20 | 0x40 | 0x80) {
        return None;
    }
    let end = (mbi.base_address as usize).saturating_add(mbi.region_size);
    let avail = end.saturating_sub(addr).min(max);
    if avail == 0 {
        return None;
    }
    Some(std::slice::from_raw_parts(addr as *const u8, avail))
}

/// Copies the in-process Discord user token from the client's request context
/// into memory-only cache (`embedded::mcp`). Never logs, serializes, or returns
/// the raw value outside the outbound HTTP executor.
unsafe fn capture_auth_token_from_request(req_ptr: usize) {
    if !looks_like_user_ptr(req_ptr) {
        return;
    }
    // Observed on 2.0.101989: `req + 0x8` points at the session/auth context,
    // and `ctx + 0x98` points directly to the raw 70-char token bytes.
    let Some(head) = read_process_bytes(req_ptr.wrapping_add(0x8), 8) else {
        return;
    };
    let ctx = u64::from_le_bytes(head[0..8].try_into().unwrap()) as usize;
    if !looks_like_user_ptr(ctx) {
        return;
    }
    for off in [0x90usize, 0x98] {
        if read_process_bytes(ctx.wrapping_add(off), 0x18).is_some() {
            if let Some((_, len, token)) = try_read_rust_string(ctx.wrapping_add(off)) {
                if (40..=200).contains(&len) && crate::embedded::mcp::looks_like_discord_token(&token)
                {
                    crate::embedded::mcp::remember_auth_token(token);
                    return;
                }
            }
        }
    }
    let Some(ctx_words) = read_process_bytes(ctx.wrapping_add(0x90), 0x18) else {
        return;
    };
    let w0 = u64::from_le_bytes(ctx_words[0..8].try_into().unwrap()) as usize;
    let ptr = u64::from_le_bytes(ctx_words[8..16].try_into().unwrap()) as usize;
    let w2 = u64::from_le_bytes(ctx_words[16..24].try_into().unwrap()) as usize;
    if !looks_like_user_ptr(ptr) {
        return;
    }
    let Some(raw) = read_process_bytes(ptr, 200) else {
        return;
    };
    for len in [w2, w0] {
        if (40..=200).contains(&len) && len <= raw.len() {
            if let Ok(s) = std::str::from_utf8(&raw[..len]) {
                if crate::embedded::mcp::looks_like_discord_token(s) {
                    crate::embedded::mcp::remember_auth_token(s.to_string());
                    return;
                }
            }
        }
    }
    let tok_len = raw
        .iter()
        .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        .count();
    if (40..=200).contains(&tok_len) {
        if let Ok(s) = std::str::from_utf8(&raw[..tok_len]) {
            if crate::embedded::mcp::looks_like_discord_token(s) {
                crate::embedded::mcp::remember_auth_token(s.to_string());
            }
        }
    }
}

extern "C" fn observe_http_send(_self_ptr: usize, req_ptr: usize, _r8: usize, _r9: usize) {
    let n = HTTP_SEND_HITS.fetch_add(1, Ordering::Relaxed);
    unsafe {
        capture_auth_token_from_request(req_ptr);
    }
    if looks_like_user_ptr(req_ptr)
        && memory_range_accessible(req_ptr + 0x78, 8, false)
        && memory_range_accessible(req_ptr + 0xf8, 24, false)
    {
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
            let payload_preview = if pvlog::payloads_enabled() {
                body_json.as_ref().map(|b| {
                    let raw = b.to_string();
                    let clipped: String = raw.chars().take(512).collect();
                    crate::embedded::mcp::redact_secrets(&clipped)
                })
            } else {
                None
            };
            let outcome = match host_state().try_lock() {
                Ok(mut hs) => {
                    if method == HttpMethod::Patch
                        && pv_core::route_matches("/users/@me/settings", &route)
                    {
                        if let Some(loc) = body_json
                            .as_ref()
                            .and_then(|b| b.get("locale"))
                            .and_then(|v| v.as_str())
                        {
                            pv_core::set_discord_locale(loc);
                        }
                    }
                    let out = plugin_chain().run_rest_request(
                        &mut hs,
                        method,
                        &route,
                        split_query(&raw),
                        &mut body_json,
                    );
                    let pending = hs.drain_pending_rest();
                    drop(hs);
                    dispatch_pending_rest(pending);
                    out
                }
                Err(_) => {
                    pv_log!(
                        LogCategory::Rest,
                        LogLevel::Warn,
                        "pv-loader/http_send",
                        "host_state busy; request passed through method={} route={safe_route}",
                        method.as_str()
                    );
                    ChainOutcome::Pass
                }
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
            pv_log!(
                LogCategory::Rest,
                LogLevel::Debug,
                "pv-loader/http_send",
                "request #{n} method={} route={safe_route} body_disc={body_disc} json={has_json} query={:?} outcome={tag}{acted}",
                method.as_str(),
                split_query(&raw)
            );
            if let Some(preview) = payload_preview {
                pv_log!(
                    LogCategory::Rest,
                    LogLevel::Trace,
                    "pv-loader/http_send",
                    "request #{n} route={safe_route} payload_preview={preview}"
                );
            }
        }
    }
}

static HTTP_POLL_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static HTTP_POLL_FUTS: OnceLock<Mutex<std::collections::HashMap<usize, (HttpMethod, String)>>> =
    OnceLock::new();

fn http_poll_futs() -> &'static Mutex<std::collections::HashMap<usize, (HttpMethod, String)>> {
    HTTP_POLL_FUTS.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

unsafe fn extract_http_poll_meta(fut_ptr: usize) -> Option<(HttpMethod, String)> {
    // At state == 0, `fut_ptr + 56..328` (0x110 bytes) holds the request data
    // constructed in `http_send`. Scan aligned/unaligned qword pairs for the
    // URL (`http://` / `https://`) and HTTP method slice.
    const START: usize = 56;
    const END: usize = 328;
    if !memory_range_accessible(fut_ptr + START, END - START, false) {
        return None;
    }
    let mut url: Option<String> = None;
    let mut method: Option<HttpMethod> = None;
    let mut off = START;
    while off + 16 <= END {
        let ptr = std::ptr::read_unaligned((fut_ptr + off) as *const usize);
        let len = std::ptr::read_unaligned((fut_ptr + off + 8) as *const usize);
        if looks_like_user_ptr(ptr) && len >= 3 && len <= 8192 {
            if url.is_none()
                && len >= 8
                && memory_range_accessible(ptr, len, false)
            {
                let bytes = std::slice::from_raw_parts(ptr as *const u8, len);
                if bytes.starts_with(b"https://") || bytes.starts_with(b"http://") {
                    if let Ok(s) = std::str::from_utf8(bytes) {
                        url = Some(s.to_string());
                    }
                }
            } else if method.is_none()
                && len <= 7
                && memory_range_accessible(ptr, len, false)
            {
                let bytes = std::slice::from_raw_parts(ptr as *const u8, len);
                method = match bytes {
                    b"GET" => Some(HttpMethod::Get),
                    b"POST" => Some(HttpMethod::Post),
                    b"PUT" => Some(HttpMethod::Put),
                    b"DELETE" => Some(HttpMethod::Delete),
                    b"PATCH" => Some(HttpMethod::Patch),
                    _ => None,
                };
            }
        }
        if url.is_some() && method.is_some() {
            break;
        }
        off += 8;
    }
    url.map(|u| (method.unwrap_or(HttpMethod::Other), u))
}

unsafe fn rewrite_http_poll_body(sret: usize, cap: usize, ptr: usize, new_bytes: &[u8]) -> &'static str {
    if new_bytes.len() <= cap
        && cap > 0
        && looks_like_user_ptr(ptr)
        && memory_range_accessible(ptr, new_bytes.len(), true)
    {
        std::ptr::copy_nonoverlapping(new_bytes.as_ptr(), ptr as *mut u8, new_bytes.len());
        std::ptr::write_unaligned((sret + 432) as *mut usize, new_bytes.len());
        return " [resp-rewritten]";
    }
    if let Some((new_cap, new_ptr)) = rust_alloc_copy_cap(new_bytes) {
        std::ptr::write_unaligned((sret + 416) as *mut usize, new_cap);
        std::ptr::write_unaligned((sret + 424) as *mut usize, new_ptr);
        std::ptr::write_unaligned((sret + 432) as *mut usize, new_bytes.len());
        return " [resp-rewritten-alloc]";
    }
    ""
}

extern "C" fn detour_http_poll(sret: usize, fut_ptr: usize, cx_ptr: usize) -> usize {
    let tramp = HTTP_POLL_TRAMPOLINE.load(Ordering::Acquire);
    if tramp == 0 {
        return sret;
    }
    if looks_like_user_ptr(fut_ptr)
        && memory_range_accessible(fut_ptr, 456, false)
    {
        let state = unsafe { std::ptr::read_unaligned((fut_ptr + 442) as *const u8) };
        if state == 0 {
            if let Some(meta) = unsafe { extract_http_poll_meta(fut_ptr) } {
                if let Ok(mut map) = http_poll_futs().lock() {
                    if map.len() >= 4096 {
                        map.clear();
                    }
                    map.insert(fut_ptr, meta);
                }
            }
        }
    }

    let orig: extern "C" fn(usize, usize, usize) -> usize = unsafe { std::mem::transmute(tramp) };
    let ret = orig(sret, fut_ptr, cx_ptr);

    if !looks_like_user_ptr(sret) || !memory_range_accessible(sret, 456, true) {
        return ret;
    }
    let disc = unsafe { std::ptr::read_unaligned(sret as *const u64) };
    if disc == u64::MAX {
        return ret;
    }
    let meta = http_poll_futs()
        .lock()
        .ok()
        .and_then(|mut map| map.remove(&fut_ptr));
    if disc == 2 {
        return ret;
    }
    let n = HTTP_POLL_HITS.fetch_add(1, Ordering::Relaxed);
    let Some((method, raw_url)) = meta else {
        if n < 12 {
            abi_log(format!("[abi] http_poll #{n}: Ready(Ok) missing fut meta disc={disc}"));
        }
        return ret;
    };

    let status = unsafe { std::ptr::read_unaligned((sret + 448) as *const u16) };
    let cap = unsafe { std::ptr::read_unaligned((sret + 416) as *const usize) };
    let ptr = unsafe { std::ptr::read_unaligned((sret + 424) as *const usize) };
    let len = unsafe { std::ptr::read_unaligned((sret + 432) as *const usize) };
    if len == 0
        || len > cap
        || len > 16 * 1024 * 1024
        || !looks_like_user_ptr(ptr)
        || !memory_range_accessible(ptr, len, true)
    {
        return ret;
    }

    let slice = unsafe { std::slice::from_raw_parts(ptr as *const u8, len) };
    let mut body_json = serde_json::from_slice::<serde_json::Value>(slice).ok();
    if body_json.is_none() {
        return ret;
    }
    let route = normalize_route(&raw_url);
    let safe_route = redact_route_ids(&route);
    let mut plugin_logs = Vec::new();
    let outcome = match host_state().try_lock() {
        Ok(mut hs) => {
            let out = plugin_chain().run_rest_response(
                &mut hs,
                method,
                &route,
                status,
                &mut body_json,
            );
            if !hs.logs.is_empty() {
                plugin_logs.append(&mut hs.logs);
            }
            let pending = hs.drain_pending_rest();
            drop(hs);
            dispatch_pending_rest(pending);
            out
        }
        Err(_) => {
            pv_log!(
                LogCategory::Rest,
                LogLevel::Warn,
                "pv-loader/http_poll",
                "host_state busy; response passed through method={} route={safe_route} status={status}",
                method.as_str()
            );
            ChainOutcome::Pass
        }
    };
    for line in plugin_logs {
        abi_log(format!("[plugin] {line}"));
    }

    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    let mut acted = "";
    if active && matches!(outcome, ChainOutcome::Changed) {
        if let Some(ref val) = body_json {
            if let Ok(new_bytes) = serde_json::to_vec(val) {
                acted = unsafe { rewrite_http_poll_body(sret, cap, ptr, &new_bytes) };
            }
        }
    }
    let tag = match outcome {
        ChainOutcome::Reply { status, .. } => format!("Reply({status})"),
        ChainOutcome::Drop => "Drop".to_string(),
        ChainOutcome::Changed => "Changed".to_string(),
        ChainOutcome::Pass => "Pass".to_string(),
    };
    if n < 12 || !matches!(outcome, ChainOutcome::Pass) {
        abi_log(format!(
            "[abi] http_poll #{n}: m={} status={status} len={len} route={safe_route} chain={tag}{acted}",
            method.as_str()
        ));
    }
    pv_log!(
        LogCategory::Rest,
        LogLevel::Debug,
        "pv-loader/http_poll",
        "response #{n} method={} route={safe_route} status={status} len={len} outcome={tag}{acted}",
        method.as_str()
    );
    ret
}

fn install_http_poll_hook(base: usize, prof: &'static build::BuildProfile) -> Result<(usize, usize), String> {
    let target = hook_target(&prof.http_poll);
    let (page, tramp) = install_wrapper_detour(base, &target, detour_http_poll as *const () as usize)?;
    HTTP_POLL_TRAMPOLINE.store(tramp, Ordering::Release);
    Ok((page, tramp))
}

extern "C" fn observe_gateway_send_text(_sret: usize, _self_ptr: usize, str_ptr: usize, _r9: usize) {
    let n = GW_SEND_TEXT_HITS.fetch_add(1, Ordering::Relaxed);
    if let Some((ptr_idx, len, raw)) = unsafe { try_read_rust_string(str_ptr) } {
        if let Ok(mut json_val) = serde_json::from_str::<serde_json::Value>(&raw) {
            let op = json_val.get("op").and_then(|o| o.as_u64()).unwrap_or(255) as u8;
            let outcome = match host_state().try_lock() {
                Ok(mut hs) => {
                    let out = plugin_chain().run_send(&mut hs, op, &mut json_val);
                    let pending = hs.drain_pending_rest();
                    drop(hs);
                    dispatch_pending_rest(pending);
                    out
                }
                Err(_) => {
                    pv_log!(
                        LogCategory::Gateway,
                        LogLevel::Warn,
                        "pv-loader/gateway_send",
                        "host_state busy; gateway send passed through op={op}"
                    );
                    ChainOutcome::Pass
                }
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
            pv_log!(
                LogCategory::Gateway,
                LogLevel::Debug,
                "pv-loader/gateway_send",
                "send #{n} ptr_idx={ptr_idx} len={len} op={op} outcome={tag}{acted}"
            );
            if pvlog::payloads_enabled() {
                let preview = crate::embedded::mcp::redact_secrets(
                    &serde_json::to_string(&json_val)
                        .unwrap_or_default()
                        .chars()
                        .take(512)
                        .collect::<String>(),
                );
                pv_log!(
                    LogCategory::Gateway,
                    LogLevel::Trace,
                    "pv-loader/gateway_send",
                    "send #{n} op={op} payload_preview={preview}"
                );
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
    if n < 20
        && looks_like_user_ptr(ptr)
        && len > 0
        && len < 16 * 1024 * 1024
        && memory_range_accessible(ptr, len.min(4), false)
    {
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

static PENDING_DELETE_HITS: AtomicU64 = AtomicU64::new(0);

extern "C" fn should_suppress_pending_delete(
    _store: usize,
    _channel: usize,
    _message: usize,
    action_ptr: usize,
) -> u8 {
    let hit = PENDING_DELETE_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    if !looks_like_user_ptr(action_ptr) {
        if hit <= 10 {
            abi_log(format!(
                "[ml] pending_delete_record hit #{hit} skipped: invalid action_ptr={action_ptr:#x}"
            ));
        }
        return 0;
    }
    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    if !active {
        return 0;
    }
    // Check action discriminant: `-1` (u64::MAX) is Delete (no edit content).
    let tag = unsafe { std::ptr::read_unaligned(action_ptr as *const u64) };
    if hit <= 20 {
        abi_log(format!(
            "[ml] pending_delete_record hit #{hit} action_ptr={action_ptr:#x} tag={tag:#x}"
        ));
    }
    if tag != u64::MAX {
        return 0;
    }
    let suppress = if let Ok(hs) = host_state().lock() {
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
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Debug,
            "pv-loader/pending_delete",
            "suppressed optimistic PendingDelete::record #{n} (own message)"
        );
        1
    } else {
        if hit <= 20 {
            abi_log(format!(
                "[ml] pending_delete_record hit #{hit} NOT suppressed (config)"
            ));
        }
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
    // pop rdx (original store); xor eax, eax (return 0, matching native
    // `pending_delete_record`'s `v12 == 0` skip path at `0x0c83_1c40` so
    // `sub_14C831930` also skips recording the pending delete); ret
    s.extend_from_slice(&[0x5A, 0x31, 0xC0, 0xC3]);
    s
}

fn install_pending_delete_hook(base: usize, prof: &build::BuildProfile) -> Result<(usize, usize), String> {
    if (prof.rva_pending_delete_record == 0 && prof.pending_delete_sig.is_none())
        || prof.pending_delete_prologue.len() < 12
        || prof.rva_pending_delete_drop_action == 0
    {
        return Err("pending_delete_record layout unavailable for this build".into());
    }
    let expected = prof.pending_delete_prologue;
    let target = match crate::sigscan::resolve_hook(
        base,
        prof.rva_pending_delete_record,
        expected,
        prof.pending_delete_sig,
    ) {
        Ok(addr) => {
            crate::hook_registry::record_ok(
                "pending_delete_record",
                prof.rva_pending_delete_record,
                addr.saturating_sub(base),
            );
            addr
        }
        Err(e) => {
            crate::hook_registry::record_err(
                "pending_delete_record",
                prof.rva_pending_delete_record,
                &e,
            );
            return Err(e);
        }
    };
    if target != base + prof.rva_pending_delete_record {
        early_log(format!(
            "auto-relocated pending_delete_record RVA {:#x} -> {:#x}",
            prof.rva_pending_delete_record,
            target.saturating_sub(base)
        ));
    }
    let drop_action_fn = (base + prof.rva_pending_delete_drop_action) as u64;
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

static LOCAL_DELETE_HITS: AtomicU64 = AtomicU64::new(0);
static LOCAL_DELETE_SUPPRESSED: AtomicU64 = AtomicU64::new(0);

extern "C" fn should_suppress_local_delete(
    _client: usize,
    channel_id: u64,
    message_id: u64,
) -> u8 {
    let hit = LOCAL_DELETE_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    if !active {
        return 0;
    }
    let suppress = if let Ok(hs) = host_state().lock() {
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
        crate::embedded::message_logger_ui::mark_deleted(message_id);
        let n = LOCAL_DELETE_SUPPRESSED.fetch_add(1, Ordering::Relaxed) + 1;
        abi_log(format!(
            "[ml] suppressed local_delete_apply #{n} channel_id={channel_id} msg_id={message_id} (hit #{hit})"
        ));
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Info,
            "pv-loader/local_delete_apply",
            "suppressed local_delete_apply #{n} channel_id={channel_id} msg_id={message_id} (hit #{hit})"
        );
        1
    } else {
        if hit <= 20 {
            abi_log(format!(
                "[ml] local_delete_apply hit #{hit} NOT suppressed channel_id={channel_id} msg_id={message_id}"
            ));
        }
        0
    }
}

fn encode_local_delete_apply_detour(check_fn: u64, trampoline_addr: u64) -> Vec<u8> {
    let mut s = Vec::with_capacity(64);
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
    // .suppressed: ret (void function)
    s.push(0xC3);
    s
}

fn install_local_delete_apply_hook(
    base: usize,
    prof: &build::BuildProfile,
) -> Result<(usize, usize), String> {
    if (prof.rva_local_delete_apply == 0 && prof.local_delete_apply_sig.is_none())
        || prof.local_delete_apply_prologue.len() < 12
    {
        return Err("local_delete_apply layout unavailable for this build".into());
    }
    let expected = prof.local_delete_apply_prologue;
    let target = match crate::sigscan::resolve_hook(
        base,
        prof.rva_local_delete_apply,
        expected,
        prof.local_delete_apply_sig,
    ) {
        Ok(addr) => {
            crate::hook_registry::record_ok(
                "local_delete_apply",
                prof.rva_local_delete_apply,
                addr.saturating_sub(base),
            );
            addr
        }
        Err(e) => {
            crate::hook_registry::record_err(
                "local_delete_apply",
                prof.rva_local_delete_apply,
                &e,
            );
            return Err(e);
        }
    };
    if target != base + prof.rva_local_delete_apply {
        early_log(format!(
            "auto-relocated local_delete_apply RVA {:#x} -> {:#x}",
            prof.rva_local_delete_apply,
            target.saturating_sub(base)
        ));
    }
    let page = unsafe {
        detour::alloc_exec_page()
            .ok_or_else(|| "VirtualAlloc failed for local_delete_apply detour".to_string())?
    };
    let page_addr = page as usize;
    let trampoline_addr = page_addr + 0x80;
    let stub = encode_local_delete_apply_detour(
        should_suppress_local_delete as *const () as usize as u64,
        trampoline_addr as u64,
    );
    if stub.len() > 0x80 {
        return Err("local_delete_apply detour stub exceeds 0x80 bytes".into());
    }
    let trampoline = detour::encode_trampoline(expected, (target + expected.len()) as u64);
    if 0x80 + trampoline.len() > 4096 {
        return Err("local_delete_apply trampoline exceeds page".into());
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
    if !memory_range_accessible(payload_ptr, 2 * std::mem::size_of::<usize>(), true) {
        return;
    }
    let w = unsafe { std::slice::from_raw_parts_mut(payload_ptr as *mut usize, 2) };
    let (ptr, len, len_slot): (usize, usize, *mut usize) = if w[0] == 0 {
        if memory_range_accessible(w[1], 3 * std::mem::size_of::<usize>(), true) {
            let inner = unsafe { std::slice::from_raw_parts_mut(w[1] as *mut usize, 3) };
            (inner[1], inner[2], &mut inner[2] as *mut usize)
        } else {
            (0, 0, std::ptr::null_mut())
        }
    } else {
        (w[0], w[1], &mut w[1] as *mut usize)
    };
    if len == 0 || len >= 16 * 1024 * 1024 || !memory_range_accessible(ptr, len, true) {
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
            match *ev_name {
                "READY" => {
                    if let Some(loc) = d_val
                        .pointer("/user_settings/locale")
                        .or_else(|| d_val.get("locale"))
                        .and_then(|x| x.as_str())
                    {
                        pv_core::set_discord_locale(loc);
                    }
                }
                "USER_SETTINGS_UPDATE" => {
                    if let Some(loc) = d_val.get("locale").and_then(|x| x.as_str()) {
                        pv_core::set_discord_locale(loc);
                    }
                }
                _ => {}
            }
            embedded::ui_accesskit::ingest_gateway_dispatch(ev_name, d_val);
            pv_plugins::entity_cache::ingest_dispatch(ev_name, d_val);
            let native_ui = embedded::message_logger_ui::is_native_ui_installed();
            let pre_ev = ev_name.to_string();
            let pre_msg_id = d_val
                .get("id")
                .and_then(|x| x.as_str())
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            let pre_bulk_ids: Vec<u64> = if pre_ev == "MESSAGE_DELETE_BULK" {
                d_val
                    .get("ids")
                    .and_then(|x| x.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().and_then(|s| s.parse::<u64>().ok()))
                            .collect()
                    })
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            let pre_ch_id = d_val
                .get("channel_id")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();

            if let Ok(mut hs) = host_state().lock() {
                embedded::message_logger_ui::sync_config_from_host(&hs.config);
                hs.kv
                    .entry("messageLogger".to_string())
                    .or_default()
                    .insert(
                        "_pv_native_ui".to_string(),
                        serde_json::Value::Bool(native_ui),
                    );
                outcome = plugin_chain().run_dispatch(&mut hs, ev_name, d_val);
                if native_ui {
                    match pre_ev.as_str() {
                        "MESSAGE_DELETE" if matches!(outcome, ChainOutcome::Drop) && pre_msg_id != 0 => {
                            pv_log!(
                                LogCategory::MessageLogger,
                                LogLevel::Debug,
                                "pv-loader/gateway_bridge",
                                "MESSAGE_DELETE dropped id={pre_msg_id} -> mark_deleted"
                            );
                            embedded::message_logger_ui::mark_deleted(pre_msg_id);
                        }
                        "MESSAGE_DELETE_BULK" if matches!(outcome, ChainOutcome::Drop) => {
                            pv_log!(
                                LogCategory::MessageLogger,
                                LogLevel::Debug,
                                "pv-loader/gateway_bridge",
                                "MESSAGE_DELETE_BULK dropped ids={} -> mark_deleted",
                                pre_bulk_ids.len()
                            );
                            for id in pre_bulk_ids {
                                embedded::message_logger_ui::mark_deleted(id);
                            }
                        }
                        "MESSAGE_UPDATE" if pre_msg_id != 0 && !pre_ch_id.is_empty() => {
                            let key = format!("msg:{pre_ch_id}:{pre_msg_id}");
                            if let Some(msg_entry) = hs
                                .kv
                                .get("messageLogger")
                                .and_then(|m| m.get(&key))
                            {
                                if msg_entry
                                    .get("attachments")
                                    .and_then(|a| a.as_array())
                                    .is_some_and(|arr| {
                                        arr.iter().any(|x| {
                                            x.get("deleted")
                                                .and_then(|d| d.as_bool())
                                                .unwrap_or(false)
                                        })
                                    })
                                {
                                    pv_log!(
                                        LogCategory::MessageLogger,
                                        LogLevel::Debug,
                                        "pv-loader/gateway_bridge",
                                        "MESSAGE_UPDATE id={pre_msg_id} deleted attachment(s) -> mark_deleted_attachments"
                                    );
                                    embedded::message_logger_ui::mark_deleted_attachments(
                                        pre_msg_id,
                                    );
                                }
                                if let Some(edits) =
                                    msg_entry.get("editHistory").and_then(|a| a.as_array())
                                {
                                    if !edits.is_empty() {
                                        let entries = edits
                                            .iter()
                                            .map(|e| embedded::message_logger_ui::EditEntry {
                                                content: e
                                                    .get("content")
                                                    .and_then(|x| x.as_str())
                                                    .unwrap_or("")
                                                    .to_string(),
                                                timestamp: e
                                                    .get("timestamp")
                                                    .and_then(|x| x.as_str())
                                                    .unwrap_or("")
                                                    .to_string(),
                                            })
                                            .collect::<Vec<_>>();
                                        pv_log!(
                                            LogCategory::MessageLogger,
                                            LogLevel::Debug,
                                            "pv-loader/gateway_bridge",
                                            "MESSAGE_UPDATE id={pre_msg_id} editHistory entries={} -> set_edit_history",
                                            entries.len()
                                        );
                                        embedded::message_logger_ui::set_edit_history(
                                            pre_msg_id, entries,
                                        );
                                    }
                                }
                            } else {
                                pv_log!(
                                    LogCategory::MessageLogger,
                                    LogLevel::Debug,
                                    "pv-loader/gateway_bridge",
                                    "MESSAGE_UPDATE id={pre_msg_id} no messageLogger cache entry for key={key}"
                                );
                            }
                        }
                        _ => {}
                    }
                }
                if !hs.logs.is_empty() {
                    plugin_logs.append(&mut hs.logs);
                }
                let pending = hs.drain_pending_rest();
                drop(hs);
                dispatch_pending_rest(pending);
            } else {
                pv_log!(
                    LogCategory::Gateway,
                    LogLevel::Error,
                    "pv-loader/gateway_bridge",
                    "host_state lock poisoned during dispatch event={ev_name}"
                );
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
    pv_log!(
        LogCategory::Gateway,
        LogLevel::Debug,
        "pv-loader/gateway_frame",
        "frame #{n} len={len} op={op:?} event={} outcome={outcome:?}{acted}",
        t_owned.as_deref().unwrap_or("-")
    );
    if pvlog::payloads_enabled() && op == Some(0) {
        let preview = crate::embedded::mcp::redact_secrets(
            &v.to_string().chars().take(512).collect::<String>(),
        );
        pv_log!(
            LogCategory::Gateway,
            LogLevel::Trace,
            "pv-loader/gateway_frame",
            "dispatch event={} payload_preview={preview}",
            t_owned.as_deref().unwrap_or("-")
        );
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
        pv_log!(
            LogCategory::Theme,
            LogLevel::Debug,
            "pv-loader/theme",
            "mana_set_global #{n} cx={cx:#x} theme={theme_ptr:#x} base_theme={base_theme} grad_tag={grad_tag}{applied}"
        );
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
        pv_log!(
            LogCategory::Theme,
            LogLevel::Debug,
            "pv-loader/theme",
            "mana_theme_sync #{n} cx={cx:#x}{applied}"
        );
    }
}

extern "C" fn observe_overlay_render(sret: usize, cx: usize, r8: usize, r9: usize) {
    let n = OVERLAY_RENDER_HITS.fetch_add(1, Ordering::Relaxed);
    if n < 5 {
        abi_log(format!(
            "[ui] overlay_render #{n}: sret={sret:#x} cx={cx:#x} r8={r8:#x} r9={r9:#x}"
        ));
    }
    pv_log!(
        LogCategory::Ui,
        LogLevel::Trace,
        "pv-loader/ui",
        "overlay_render #{n} sret={sret:#x} cx={cx:#x} r8={r8:#x} r9={r9:#x}"
    );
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
    let prof = build::detect_and_latch(base)?;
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
        match install_http_poll_hook(base, prof) {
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
            match install_pending_delete_hook(base, prof) {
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
            match install_local_delete_apply_hook(base, prof) {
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
                embedded::message_logger_ui::sync_config_from_host(&hs.config);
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
    fn encodes_local_delete_apply_detour_with_exact_branch_offset() {
        let stub = encode_local_delete_apply_detour(0x1111, 0x2222);
        assert!(stub.len() <= 0x80);
        assert_eq!(&stub[0..4], &[0xF3, 0x0F, 0x1E, 0xFA]);
        let jnz_pos = stub
            .windows(4)
            .position(|w| w == [0x84, 0xC0, 0x75, 0x0C])
            .expect("test al, al; jnz .suppressed");
        let after_jmp = jnz_pos + 4 + 12;
        assert_eq!(stub[after_jmp], 0xC3, "ret at .suppressed");
        assert_eq!(after_jmp + 1, stub.len());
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

    #[test]
    fn extracts_http_poll_meta_and_rewrites_body_in_place() {
        let url = b"https://discord.com/api/v9/channels/123/messages?limit=50";
        let method = b"GET";
        let mut fut = [0usize; 60]; // 480 bytes
        // Place method at offset 160 (word 20) and URL at offset 272 (word 34).
        fut[20] = method.as_ptr() as usize;
        fut[21] = method.len();
        fut[34] = url.as_ptr() as usize;
        fut[35] = url.len();

        let (m, u) = unsafe { extract_http_poll_meta(fut.as_ptr() as usize) }
            .expect("should extract method and url");
        assert_eq!(m, HttpMethod::Get);
        assert_eq!(u, std::str::from_utf8(url).unwrap());

        let mut buf = vec![0u8; 64];
        let orig = b"{\"ok\":true}";
        buf[..orig.len()].copy_from_slice(orig);
        let mut sret = [0usize; 60]; // 480 bytes
        sret[416 / 8] = buf.capacity();
        sret[424 / 8] = buf.as_mut_ptr() as usize;
        sret[432 / 8] = orig.len();

        let new_body = b"{\"ok\":false,\"extra\":1}";
        let tag = unsafe {
            rewrite_http_poll_body(
                sret.as_mut_ptr() as usize,
                buf.capacity(),
                buf.as_mut_ptr() as usize,
                new_body,
            )
        };
        assert_eq!(tag, " [resp-rewritten]");
        assert_eq!(sret[432 / 8], new_body.len());
        assert_eq!(&buf[..new_body.len()], new_body);
    }
}
