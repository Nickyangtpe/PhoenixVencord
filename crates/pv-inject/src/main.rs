//! `pv-inject <exe> <dll> [-- arguments...]`
//!
//! Starts the given executable suspended (CREATE_SUSPENDED), writes the DLL path
//! into the new process, queues an APC on the target's main thread to call
//! LoadLibraryW on it, and resumes the thread. The technique is the same one
//! documented by Sunbird and PhoeCord for Phoenix (both GPL-compatible /
//! reference projects; see README).
//!
//! Starts an existing Discord Phoenix executable at its original path (or an
//! isolated `local/` test copy) by injecting the loader DLL. Both the portable
//! and installed PhoenixVencord editions use this launcher.

#[cfg(windows)]
mod crash_dialog;

#[cfg(windows)]
mod win_impl {
    use super::crash_dialog;
    use pv_core::{pv_log, LogCategory, LogLevel};
use std::env;
use std::ffi::{c_void, OsStr};
use std::io::{self, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::HANDLE as WinHandle;
use windows_sys::Win32::System::Diagnostics::Debug::{
    MiniDumpWriteDump, StackWalk64, SymCleanup, SymFromAddr, SymFunctionTableAccess64,
    SymGetModuleBase64, SymInitialize, SymSetOptions, AddrModeFlat, ADDRESS64, STACKFRAME64,
    SYMBOL_INFO, SYMOPT_DEFERRED_LOADS, SYMOPT_LOAD_LINES, SYMOPT_UNDNAME,
};

type Handle = *mut c_void;
type Bool = i32;

const CREATE_SUSPENDED: u32 = 0x0000_0004;
const DETACHED_PROCESS: u32 = 0x0000_0008;
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
const EXTENDED_STARTUPINFO_PRESENT: u32 = 0x0008_0000;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const PROC_THREAD_ATTRIBUTE_PARENT_PROCESS: usize = 0x0002_0000;
const MEM_COMMIT: u32 = 0x0000_1000;
const MEM_RESERVE: u32 = 0x0000_2000;
const PAGE_READWRITE: u32 = 0x0000_0004;

#[repr(C)]
struct StartupInfoW {
    cb: u32,
    lp_reserved: *mut u16,
    lp_desktop: *mut u16,
    lp_title: *mut u16,
    dw_x: u32,
    dw_y: u32,
    dw_x_size: u32,
    dw_y_size: u32,
    dw_x_count_chars: u32,
    dw_y_count_chars: u32,
    dw_fill_attribute: u32,
    dw_flags: u32,
    w_show_window: u16,
    cb_reserved2: u16,
    lp_reserved2: *mut u8,
    h_std_input: Handle,
    h_std_output: Handle,
    h_std_error: Handle,
}

impl Default for StartupInfoW {
    fn default() -> Self {
        Self {
            cb: std::mem::size_of::<StartupInfoW>() as u32,
            lp_reserved: null_mut(),
            lp_desktop: null_mut(),
            lp_title: null_mut(),
            dw_x: 0,
            dw_y: 0,
            dw_x_size: 0,
            dw_y_size: 0,
            dw_x_count_chars: 0,
            dw_y_count_chars: 0,
            dw_fill_attribute: 0,
            dw_flags: 0,
            w_show_window: 0,
            cb_reserved2: 0,
            lp_reserved2: null_mut(),
            h_std_input: null_mut(),
            h_std_output: null_mut(),
            h_std_error: null_mut(),
        }
    }
}

#[repr(C)]
struct StartupInfoExW {
    startup_info: StartupInfoW,
    lp_attribute_list: *mut c_void,
}

#[repr(C)]
struct ProcessInformation {
    h_process: Handle,
    h_thread: Handle,
    dw_process_id: u32,
    dw_thread_id: u32,
}

type ApcCallback = extern "system" fn(usize);

#[link(name = "kernel32")]
extern "system" {
    fn CreateProcessW(
        lp_application_name: *const u16,
        lp_command_line: *mut u16,
        lp_process_attributes: *mut c_void,
        lp_thread_attributes: *mut c_void,
        b_inherit_handles: Bool,
        dw_creation_flags: u32,
        lp_environment: *mut c_void,
        lp_current_directory: *const u16,
        lp_startup_info: *mut StartupInfoW,
        lp_process_information: *mut ProcessInformation,
    ) -> Bool;
    fn VirtualAllocEx(
        h_process: Handle,
        lp_address: *mut c_void,
        dw_size: usize,
        fl_allocation_type: u32,
        fl_protect: u32,
    ) -> *mut c_void;
    fn WriteProcessMemory(
        h_process: Handle,
        lp_base_address: *mut c_void,
        lp_buffer: *const c_void,
        n_size: usize,
        lp_number_of_bytes_written: *mut usize,
    ) -> Bool;
    fn QueueUserAPC(pfn_apc: ApcCallback, h_thread: Handle, dw_data: usize) -> u32;
    fn ResumeThread(h_thread: Handle) -> u32;
    fn CloseHandle(h_object: Handle) -> Bool;
    fn GetModuleHandleW(lp_module_name: *const u16) -> Handle;
    fn GetProcAddress(h_module: Handle, lp_proc_name: *const u8) -> *mut c_void;
    fn GetLastError() -> u32;
    fn InitializeProcThreadAttributeList(
        lp_attribute_list: *mut c_void,
        dw_attribute_count: u32,
        dw_flags: u32,
        lp_size: *mut usize,
    ) -> Bool;
    fn UpdateProcThreadAttribute(
        lp_attribute_list: *mut c_void,
        dw_flags: u32,
        attribute: usize,
        lp_value: *const c_void,
        cb_size: usize,
        lp_previous_value: *mut c_void,
        lp_return_size: *mut usize,
    ) -> Bool;
    fn DeleteProcThreadAttributeList(lp_attribute_list: *mut c_void);
}

fn path_stack(exe: &std::path::Path) -> Vec<String> {
    use std::path::Component;
    let resolved = std::fs::canonicalize(exe).unwrap_or_else(|_| exe.to_path_buf());
    let mut stack: Vec<String> = Vec::new();
    for comp in resolved.components() {
        match comp {
            Component::Prefix(p) => {
                stack.push(format!("prefix:{}", p.as_os_str().to_string_lossy().to_ascii_lowercase()))
            }
            Component::RootDir => stack.push("root".into()),
            Component::CurDir => {}
            Component::ParentDir => {
                if stack.len() > 2 {
                    stack.pop();
                }
            }
            Component::Normal(s) => stack.push(s.to_string_lossy().to_ascii_lowercase()),
        }
    }
    stack
}

const ISOLATED_MARKER: &str = ".pv-isolated";

fn has_isolated_marker(exe: &std::path::Path) -> bool {
    let Some(dir) = exe.parent() else {
        return false;
    };
    if dir.join(ISOLATED_MARKER).is_file() {
        return true;
    }
    dir.parent()
        .is_some_and(|parent| parent.join(ISOLATED_MARKER).is_file())
}

/// Isolated development/test copy under `PhoenixVencord\local\` or a user-created
/// isolated folder marked with `.pv-isolated` (never the official `%LOCALAPPDATA%\Discord\`
/// directory).
fn is_isolated_local_exe(exe: &std::path::Path) -> bool {
    let stack = path_stack(exe);
    let under_local = stack
        .windows(2)
        .any(|w| w[0] == "phoenixvencord" && w[1] == "local");
    let under_official = stack
        .windows(3)
        .any(|w| w[0] == "appdata" && w[1] == "local" && w[2] == "discord");
    if under_official {
        return false;
    }
    let is_discord_bin = stack
        .last()
        .is_some_and(|f| matches!(f.as_str(), "discord.exe" | "discord-original.exe"));
    under_local || (is_discord_bin && has_isolated_marker(exe))
}

/// Existing official Phoenix install at its original path:
/// `...\AppData\Local\<Discord|DiscordPTB|DiscordCanary|DiscordDevelopment>\phoenix-<version>\Discord.exe`,
/// or the renamed real Phoenix binary `Discord-original.exe` (or legacy `Discord.exe.pv-backup`)
/// placed there by the auto-inject versioned shim.
fn is_official_phoenix_exe(exe: &std::path::Path) -> bool {
    let stack = path_stack(exe);
    let n = stack.len();
    n >= 5
        && stack[n - 5] == "appdata"
        && stack[n - 4] == "local"
        && matches!(
            stack[n - 3].as_str(),
            "discord" | "discordptb" | "discordcanary" | "discorddevelopment"
        )
        && stack[n - 2].starts_with("phoenix-")
        && stack[n - 2].len() > "phoenix-".len()
        && matches!(
            stack[n - 1].as_str(),
            "discord.exe" | "discord-original.exe" | "discord.exe.pv-backup"
        )
}

/// Custom-location Phoenix install sitting directly inside a `phoenix-<version>`
/// directory (e.g. `C:\ProgramData\...\Discord\phoenix-2.0.102170\Discord-original.exe`
/// or a custom-drive install).
fn is_phoenix_dir_exe(exe: &std::path::Path) -> bool {
    let stack = path_stack(exe);
    let n = stack.len();
    n >= 2
        && stack[n - 2].starts_with("phoenix-")
        && stack[n - 2].len() > "phoenix-".len()
        && matches!(
            stack[n - 1].as_str(),
            "discord.exe" | "discord-original.exe" | "discord.exe.pv-backup"
        )
}

#[allow(dead_code)]
fn is_allowed_phoenix_exe(exe: &std::path::Path) -> bool {
    is_isolated_local_exe(exe) || is_official_phoenix_exe(exe) || is_phoenix_dir_exe(exe)
}

struct TargetGuardReport {
    allowed: bool,
    isolated: bool,
    official: bool,
    phoenix_dir: bool,
    exists: bool,
    stack: Vec<String>,
    reasons: Vec<String>,
}

fn evaluate_target_exe(exe: &std::path::Path) -> TargetGuardReport {
    let stack = path_stack(exe);
    let n = stack.len();
    let file_name = stack.last().map(String::as_str).unwrap_or("");
    let parent_name = if n >= 2 { stack[n - 2].as_str() } else { "" };
    let isolated = is_isolated_local_exe(exe);
    let official = is_official_phoenix_exe(exe);
    let phoenix_dir = is_phoenix_dir_exe(exe);
    let exists = exe.is_file();
    let allowed = isolated || official || phoenix_dir;
    let mut reasons = Vec::new();
    if !allowed {
        if !matches!(
            file_name,
            "discord.exe" | "discord-original.exe" | "discord.exe.pv-backup"
        ) {
            reasons.push(format!(
                "exe_name_not_supported(got='{file_name}', expected='discord.exe|discord-original.exe|discord.exe.pv-backup')"
            ));
        }
        if !(parent_name.starts_with("phoenix-") && parent_name.len() > "phoenix-".len()) {
            reasons.push(format!(
                "parent_dir_not_phoenix_version(got='{parent_name}', expected='phoenix-<version>')"
            ));
        }
        if !has_isolated_marker(exe) {
            let dir_hint = exe
                .parent()
                .map(|p| p.join(ISOLATED_MARKER).display().to_string())
                .unwrap_or_else(|| "<none>".to_string());
            reasons.push(format!(
                "not_isolated_and_missing_marker(checked='{dir_hint}')"
            ));
        }
    }
    if !exists {
        reasons.push(format!("target_file_missing_on_disk('{}')", exe.display()));
    }
    TargetGuardReport {
        allowed,
        isolated,
        official,
        phoenix_dir,
        exists,
        stack,
        reasons,
    }
}

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

fn quote_arg(s: &str) -> String {
    if !s.is_empty() && !s.chars().any(|c| c == ' ' || c == '\t' || c == '"') {
        return s.to_string();
    }
    let mut out = String::from("\"");
    let mut backslashes = 0usize;
    for c in s.chars() {
        if c == '\\' {
            backslashes += 1;
        } else if c == '"' {
            out.extend(std::iter::repeat('\\').take(backslashes * 2 + 1));
            out.push('"');
            backslashes = 0;
        } else {
            out.extend(std::iter::repeat('\\').take(backslashes));
            backslashes = 0;
            out.push(c);
        }
    }
    out.extend(std::iter::repeat('\\').take(backslashes * 2));
    out.push('"');
    out
}

fn last_error(context: &str) -> io::Error {
    let code = unsafe { GetLastError() };
    io::Error::new(
        io::ErrorKind::Other,
        format!("{context} failed (Win32 error {code})"),
    )
}

// ---------------------------------------------------------------------------
// Out-of-process crash watcher (`pv-inject --crash-watch <pid> [log]`)
//
// `__fastfail` (CFG failure, stack buffer overrun) bypasses in-process VEH/SEH,
// so the loader's crash logger never sees it. The watcher attaches to the
// injected process as a debugger, passes every exception through to the app
// (so VEH still logs normal access violations), and records the exception
// context + stack when the process dies (first-chance fatal snapshot and the
// second-chance terminal exception). It also logs the final exit code.
// ---------------------------------------------------------------------------

const DBG_CONTINUE: u32 = 0x0001_0002;
const DBG_EXCEPTION_NOT_HANDLED: u32 = 0x8001_0001;
const EXCEPTION_DEBUG_EVENT: u32 = 1;
const CREATE_PROCESS_DEBUG_EVENT: u32 = 3;
const EXIT_PROCESS_DEBUG_EVENT: u32 = 5;
const LOAD_DLL_DEBUG_EVENT: u32 = 6;
const UNLOAD_DLL_DEBUG_EVENT: u32 = 7;
const RIP_EVENT: u32 = 9;
const PROCESS_ALL_ACCESS: u32 = 0x001F_0FFF;
const THREAD_ALL_ACCESS: u32 = 0x001F_FFFF;

#[repr(C)]
struct DebugEvent {
    code: u32,
    process_id: u32,
    thread_id: u32,
    pad: u32,
    u: [u8; 160],
}

impl Default for DebugEvent {
    fn default() -> Self {
        Self {
            code: 0,
            process_id: 0,
            thread_id: 0,
            pad: 0,
            u: [0u8; 160],
        }
    }
}

#[repr(C, align(16))]
struct AlignedContext([u8; 1232]);

#[link(name = "kernel32")]
extern "system" {
    fn DebugActiveProcess(process_id: u32) -> Bool;
    fn DebugActiveProcessStop(process_id: u32) -> Bool;
    fn DebugSetProcessKillOnExit(kill_on_exit: Bool) -> Bool;
    fn WaitForDebugEvent(event: *mut DebugEvent, timeout_ms: u32) -> Bool;
    fn ContinueDebugEvent(process_id: u32, thread_id: u32, status: u32) -> Bool;
    fn WaitForSingleObject(handle: Handle, timeout_ms: u32) -> u32;
    fn OpenProcess(desired_access: u32, inherit: Bool, process_id: u32) -> Handle;
    fn OpenThread(desired_access: u32, inherit: Bool, thread_id: u32) -> Handle;
    fn GetThreadContext(thread: Handle, context: *mut c_void) -> Bool;
    fn ReadProcessMemory(
        process: Handle,
        base: *const c_void,
        buffer: *mut c_void,
        size: usize,
        read: *mut usize,
    ) -> Bool;
    fn GetFinalPathNameByHandleW(file: Handle, path: *mut u16, path_len: u32, flags: u32) -> u32;
}

fn read_u16_le(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}

fn read_u32_le(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

fn read_u64_le(buf: &[u8], off: usize) -> u64 {
    u64::from_le_bytes([
        buf[off],
        buf[off + 1],
        buf[off + 2],
        buf[off + 3],
        buf[off + 4],
        buf[off + 5],
        buf[off + 6],
        buf[off + 7],
    ])
}

fn log_watch_line(path: &Option<PathBuf>, line: &str) {
    if let Some(path) = path {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            let _ = writeln!(file, "{line}");
            let _ = file.flush();
        }
    }
}

/// Installs the shared `pv_core` logging sink for the injector/crash watcher
/// using the current `[logging]` section from `config.toml` and `PV_LOG`.
fn init_inject_logging(watcher: bool) {
    let cfg_path = pv_core::logging::default_config_file();
    let applied = pv_core::logging::apply_from_config_file(&cfg_path);
    let log_path = if watcher {
        env::var_os("PV_LOG")
            .map(PathBuf::from)
            .unwrap_or_else(pv_core::logging::default_log_file)
    } else {
        pv_core::logging::default_log_file()
    };
    pv_core::logging::install_file_sink(&log_path);
    pv_log!(
        LogCategory::Inject,
        LogLevel::Info,
        "pv-inject/main",
        "injector logging initialized watcher={watcher} pid={} config={} applied_level={:?} enabled={:?} payloads={:?} log={}",
        std::process::id(),
        cfg_path.display(),
        applied.as_ref().map(|c| c.level.clone()),
        applied.as_ref().map(|c| c.enabled),
        applied.as_ref().map(|c| c.log_payloads),
        log_path.display()
    );
}

fn is_fatal_exception(code: u32) -> bool {
    matches!(
        code,
        0xC000_0005 // ACCESS_VIOLATION (CFG guard dispatch failure arrives here first)
            | 0xC000_0409 // STACK_BUFFER_OVERRUN / fastfail
            | 0xC000_001D // ILLEGAL_INSTRUCTION
            | 0xC000_0094 // INT_DIVIDE_BY_ZERO
            | 0xC000_00FD // STACK_OVERFLOW
            | 0xC000_0006 // IN_PAGE_ERROR
            | 0xC000_008C..=0xC000_0096 // FLT_* / INTEGER_* arithmetic exceptions
    )
}

#[derive(Clone)]
struct WatcherModule {
    base: u64,
    size: u64,
    name: String,
}

struct WatcherState {
    pid: u32,
    log_path: Option<PathBuf>,
    modules: Vec<WatcherModule>,
    symbols_enabled: bool,
}

impl WatcherState {
    fn add_module(&mut self, h_process: Handle, base: u64, h_file: Handle, lp_image_name: u64) {
        if base == 0 || self.modules.iter().any(|m| m.base == base) {
            return;
        }
        let name = read_module_name(h_process, h_file, lp_image_name)
            .unwrap_or_else(|| format!("module_{base:x}"));
        let size = read_module_size(h_process, base);
        self.modules.push(WatcherModule { base, size, name });
    }

    fn remove_module(&mut self, base: u64) {
        self.modules.retain(|m| m.base != base);
    }

    fn resolve_opt(&self, addr: u64) -> Option<String> {
        if addr < 0x10000 {
            return None;
        }
        if let Some(m) = self
            .modules
            .iter()
            .find(|m| addr >= m.base && addr < m.base.saturating_add(m.size))
        {
            return Some(format!("{}+{:#x}", m.name, addr - m.base));
        }
        // Some ntdll CFG dispatch helpers sit just past SizeOfImage in the
        // adjacent section; resolve to the nearest module base within slack.
        const TAIL_SLACK: u64 = 0x40_0000;
        self.modules
            .iter()
            .filter(|m| addr >= m.base && addr < m.base.saturating_add(m.size).saturating_add(TAIL_SLACK))
            .max_by_key(|m| m.base)
            .map(|m| format!("{}+{:#x}", m.name, addr - m.base))
    }

    fn resolve(&self, addr: u64) -> String {
        self.resolve_opt(addr)
            .unwrap_or_else(|| format!("{addr:#x}"))
    }
}

fn read_module_name(h_process: Handle, h_file: Handle, lp_image_name: u64) -> Option<String> {
    if !h_file.is_null() {
        let mut buf = [0u16; 520];
        let n = unsafe { GetFinalPathNameByHandleW(h_file, buf.as_mut_ptr(), buf.len() as u32, 0) }
            as usize;
        if n > 0 && n < buf.len() {
            let full = String::from_utf16_lossy(&buf[..n]);
            return Some(
                full.rsplit(['\\', '/'])
                    .next()
                    .unwrap_or(&full)
                    .to_string(),
            );
        }
    }
    if lp_image_name != 0 {
        let mut us = [0u8; 16];
        let mut read = 0usize;
        let ok = unsafe {
            ReadProcessMemory(
                h_process,
                lp_image_name as *const c_void,
                us.as_mut_ptr().cast(),
                us.len(),
                &mut read,
            )
        };
        if ok != 0 && read == us.len() {
            let len = read_u16_le(&us, 0) as usize;
            let buf_ptr = read_u64_le(&us, 8) as usize;
            if len >= 2 && len <= 520 && buf_ptr != 0 {
                let mut wide = vec![0u16; len / 2 + 1];
                let mut r2 = 0usize;
                let ok2 = unsafe {
                    ReadProcessMemory(
                        h_process,
                        buf_ptr as *const c_void,
                        wide.as_mut_ptr().cast(),
                        len,
                        &mut r2,
                    )
                };
                if ok2 != 0 && r2 >= len {
                    let full = String::from_utf16_lossy(&wide[..len / 2]);
                    return Some(
                        full.rsplit(['\\', '/'])
                            .next()
                            .unwrap_or(&full)
                            .to_string(),
                    );
                }
            }
        }
    }
    None
}

fn read_module_size(h_process: Handle, base: u64) -> u64 {
    unsafe fn read_exact(h_process: Handle, addr: u64, out: &mut [u8]) -> bool {
        let mut read = 0usize;
        let ok = ReadProcessMemory(
            h_process,
            addr as *const c_void,
            out.as_mut_ptr().cast(),
            out.len(),
            &mut read,
        );
        ok != 0 && read == out.len()
    }
    let mut dos = [0u8; 0x40];
    if !unsafe { read_exact(h_process, base, &mut dos) } || &dos[0..2] != b"MZ" {
        return 0;
    }
    let e_lfanew = read_u32_le(&dos, 0x3c) as u64;
    if e_lfanew == 0 || e_lfanew > 0x1000_0000 {
        return 0;
    }
    let mut nt = [0u8; 0x60];
    if !unsafe { read_exact(h_process, base + e_lfanew, &mut nt) } || &nt[0..4] != b"PE\0\0" {
        return 0;
    }
    let size = read_u32_le(&nt, 0x50) as u64;
    // Fall back to a conservative window if the PE optional header is unreadable.
    if size == 0 {
        0x10_0000
    } else {
        size
    }
}

fn symbolize_address(h_process: Handle, addr: u64) -> Option<String> {
    let mut raw = vec![0u8; std::mem::size_of::<SYMBOL_INFO>() + 512];
    let si = raw.as_mut_ptr() as *mut SYMBOL_INFO;
    unsafe {
        (*si).SizeOfStruct = std::mem::size_of::<SYMBOL_INFO>() as u32;
        (*si).MaxNameLen = 511;
    }
    let mut disp: u64 = 0;
    let ok = unsafe { SymFromAddr(h_process as WinHandle, addr, &mut disp, si) };
    if ok == 0 {
        return None;
    }
    let name_ptr = unsafe { std::ptr::addr_of!((*si).Name) as *const i8 };
    let name = unsafe { std::ffi::CStr::from_ptr(name_ptr) }
        .to_string_lossy()
        .into_owned();
    if disp == 0 {
        Some(name)
    } else {
        Some(format!("{name}+{disp:#x}"))
    }
}

fn capture_backtrace(
    state: &WatcherState,
    h_process: Handle,
    h_thread: Handle,
    ctx: &mut AlignedContext,
) -> Vec<String> {
    let mut frames = Vec::new();
    if !state.symbols_enabled || h_thread.is_null() {
        return frames;
    }
    let reg = |off: usize| -> u64 { read_u64_le(&ctx.0, off) };
    let mut sf: STACKFRAME64 = unsafe { std::mem::zeroed() };
    sf.AddrPC = ADDRESS64 {
        Offset: reg(0xf8),
        Segment: 0,
        Mode: AddrModeFlat,
    };
    sf.AddrFrame = ADDRESS64 {
        Offset: reg(0xa0),
        Segment: 0,
        Mode: AddrModeFlat,
    };
    sf.AddrStack = ADDRESS64 {
        Offset: reg(0x98),
        Segment: 0,
        Mode: AddrModeFlat,
    };
    let mut prev_pc = 0u64;
    for idx in 0..24 {
        let ok = unsafe {
            StackWalk64(
                0x8664,
                h_process as WinHandle,
                h_thread as WinHandle,
                &mut sf,
                ctx.0.as_mut_ptr().cast(),
                None,
                Some(SymFunctionTableAccess64),
                Some(SymGetModuleBase64),
                None,
            )
        };
        if ok == 0 {
            break;
        }
        let pc = sf.AddrPC.Offset;
        if pc == 0 || pc == prev_pc {
            break;
        }
        prev_pc = pc;
        let mut text = state.resolve(pc);
        if let Some(sym) = symbolize_address(h_process, pc) {
            text.push(' ');
            text.push_str(&sym);
        }
        frames.push(format!("#{idx} {text}"));
        if sf.AddrReturn.Offset == 0 && sf.AddrFrame.Offset == 0 {
            break;
        }
    }
    frames
}

fn capture_exception_snapshot(
    state: &WatcherState,
    h_process: Handle,
    tid: u32,
    info: &[u8],
) -> String {
    let code = read_u32_le(info, 0);
    let flags = read_u32_le(info, 4);
    let addr = read_u64_le(info, 16);
    let nparams = read_u32_le(info, 24).min(15) as usize;
    let mut params = Vec::with_capacity(nparams);
    for i in 0..nparams {
        params.push(read_u64_le(info, 32 + i * 8));
    }
    let first_chance = read_u32_le(info, 152) != 0;
    let param_str = params
        .iter()
        .map(|p| format!("{p:#x}"))
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = format!(
        "pid={} tid={} code={code:#010x} flags={flags:#x} addr={} ({addr:#x}) first={first_chance} params=[{param_str}]",
        state.pid,
        tid,
        state.resolve(addr),
    );

    let ht = unsafe { OpenThread(THREAD_ALL_ACCESS, 0, tid) };
    if ht.is_null() {
        return out;
    }
    let mut ctx = AlignedContext([0u8; 1232]);
    // CONTEXT_AMD64 | CONTEXT_CONTROL | CONTEXT_INTEGER | CONTEXT_FLOATING_POINT
    ctx.0[0x30..0x34].copy_from_slice(&0x0010_000Bu32.to_le_bytes());
    let ok = unsafe { GetThreadContext(ht, ctx.0.as_mut_ptr().cast()) };
    if ok == 0 {
        unsafe { CloseHandle(ht) };
        return out;
    }
    let reg = |off: usize| -> u64 { read_u64_le(&ctx.0, off) };
    let rax = reg(0x78);
    let rcx = reg(0x80);
    let rdx = reg(0x88);
    let rbx = reg(0x90);
    let rsp = reg(0x98);
    let rbp = reg(0xa0);
    let rsi = reg(0xa8);
    let rdi = reg(0xb0);
    let r8 = reg(0xb8);
    let r9 = reg(0xc0);
    let r10 = reg(0xc8);
    let r11 = reg(0xd0);
    let r12 = reg(0xd8);
    let r13 = reg(0xe0);
    let r14 = reg(0xe8);
    let r15 = reg(0xf0);
    let rip = reg(0xf8);
    out.push_str(&format!(
        " regs=[rax={rax:#x} rcx={rcx:#x} rdx={rdx:#x} rbx={rbx:#x} rsp={rsp:#x} rbp={rbp:#x} rsi={rsi:#x} rdi={rdi:#x} r8={r8:#x} r9={r9:#x} r10={r10:#x} r11={r11:#x} r12={r12:#x} r13={r13:#x} r14={r14:#x} r15={r15:#x} rip={rip:#x}] rip_mod={}",
        state.resolve(rip)
    ));

    let bt = capture_backtrace(state, h_process, ht, &mut ctx);
    unsafe { CloseHandle(ht) };
    if !bt.is_empty() {
        out.push_str(&format!(" bt=[{}]", bt.join(" | ")));
    }

    if rsp >= 0x10000 {
        let mut stack = [0u8; 0x200];
        let mut got = 0usize;
        let ok = unsafe {
            ReadProcessMemory(
                h_process,
                rsp as *const c_void,
                stack.as_mut_ptr().cast(),
                stack.len(),
                &mut got,
            )
        };
        if ok != 0 && got >= 8 {
            let mut parts = Vec::new();
            let limit = got / 8 * 8;
            for off in (0..limit).step_by(8) {
                let val = read_u64_le(&stack, off);
                if let Some(res) = state.resolve_opt(val) {
                    parts.push(format!("rsp+{off:#x}:{res}"));
                    if parts.len() >= 16 {
                        break;
                    }
                }
            }
            if !parts.is_empty() {
                out.push_str(&format!(" stk=[{}]", parts.join(" ")));
            }
        }
    }
    out
}

fn copy_to_clipboard(text: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(hwnd: Handle) -> Bool;
        fn CloseClipboard() -> Bool;
        fn EmptyClipboard() -> Bool;
        fn SetClipboardData(format: u32, h_mem: Handle) -> Handle;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(flags: u32, bytes: usize) -> Handle;
        fn GlobalLock(h_mem: Handle) -> *mut c_void;
        fn GlobalUnlock(h_mem: Handle) -> Bool;
    }
    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 0x0002;
    let wide_text: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let byte_len = wide_text.len() * std::mem::size_of::<u16>();
    unsafe {
        if OpenClipboard(null_mut()) == 0 {
            return;
        }
        let _ = EmptyClipboard();
        let h_mem = GlobalAlloc(GMEM_MOVEABLE, byte_len);
        if !h_mem.is_null() {
            let ptr = GlobalLock(h_mem) as *mut u16;
            if !ptr.is_null() {
                std::ptr::copy_nonoverlapping(wide_text.as_ptr(), ptr, wide_text.len());
                GlobalUnlock(h_mem);
                let _ = SetClipboardData(CF_UNICODETEXT, h_mem);
            }
        }
        CloseClipboard();
    }
}

fn find_restart_launcher(log_path: &Option<PathBuf>) -> Option<PathBuf> {
    if let Some(lp) = log_path {
        if let Some(dir) = lp.parent() {
            for name in ["Launch-PhoenixVencord.cmd", "pv-launcher.exe", "PhoenixVencord.exe"] {
                let p = dir.join(name);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            for name in ["Launch-PhoenixVencord.cmd", "pv-launcher.exe", "PhoenixVencord.exe"] {
                let p = dir.join(name);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn show_crash_dialog(state: &WatcherState, snapshot: &str, code: u32) {
    if env::var_os("PV_NO_CRASH_DIALOG").is_some() {
        return;
    }

    let log_display = state
        .log_path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| pv_core::i18n::tr_crash_no_log().to_string());

    let log_tail = state
        .log_path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|s| {
            let lines: Vec<&str> = s.lines().collect();
            let start = lines.len().saturating_sub(25);
            lines[start..].join("\r\n")
        })
        .unwrap_or_default();

    let report = pv_core::i18n::tr_crash_report(
        code,
        state.pid,
        &log_display,
        snapshot,
        &log_tail,
    );

    let subtitle = pv_core::i18n::tr_crash_subtitle(code, &log_display);

    match crash_dialog::show(&subtitle, &report, copy_to_clipboard) {
        crash_dialog::DialogAction::Restart => {
            if let Some(launcher) = find_restart_launcher(&state.log_path) {
                let mut cmd = if launcher
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat"))
                {
                    let mut c = Command::new("cmd.exe");
                    c.arg("/C").arg(&launcher);
                    c
                } else {
                    Command::new(&launcher)
                };
                cmd.stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                let _ = cmd.spawn();
            }
        }
        crash_dialog::DialogAction::Close => {}
    }
}

fn write_minidump(state: &WatcherState, h_process: Handle, tid: u32, code: u32) {
    let Some(log_path) = &state.log_path else {
        return;
    };
    unsafe {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let dump_path = log_path.with_file_name(format!(
            "pv-crash-{}-{ts}-{code:08x}.dmp",
            state.pid
        ));
        match std::fs::File::create(&dump_path) {
            Ok(file) => {
                // MiniDumpNormal (0): thread contexts + stacks + module list.
                let ok = MiniDumpWriteDump(
                    h_process as WinHandle,
                    state.pid,
                    file.as_raw_handle() as WinHandle,
                    0,
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                );
                let err = GetLastError();
                let bytes = std::fs::metadata(&dump_path).map(|m| m.len()).unwrap_or(0);
                log_watch_line(
                    &state.log_path,
                    &format!(
                        "[crash-watch] minidump tid={tid} path={} ok={ok} err={err} bytes={bytes}",
                        dump_path.display()
                    ),
                );
            }
            Err(e) => {
                log_watch_line(
                    &state.log_path,
                    &format!("[crash-watch] minidump create failed: {e}"),
                );
            }
        }
    }
}

fn run_crash_watcher(pid: u32, log_path: Option<PathBuf>) -> i32 {
    if pid == 0 {
        return 2;
    }
    let dump_enabled = env::var_os("PV_CRASH_DUMP").is_some();
    let h_process = unsafe { OpenProcess(PROCESS_ALL_ACCESS, 0, pid) };
    if h_process.is_null() {
        log_watch_line(
            &log_path,
            &format!(
                "[crash-watch] open process failed pid={pid} err={}",
                unsafe { GetLastError() }
            ),
        );
        return 1;
    }
    if unsafe { DebugActiveProcess(pid) } == 0 {
        log_watch_line(
            &log_path,
            &format!(
                "[crash-watch] attach failed pid={pid} err={}",
                unsafe { GetLastError() }
            ),
        );
        unsafe { CloseHandle(h_process) };
        return 1;
    }
    // Never let the watcher's own exit kill the Discord client.
    unsafe { DebugSetProcessKillOnExit(0) };
    log_watch_line(
        &log_path,
        &format!(
            "[crash-watch] attached target_pid={pid} watcher_pid={}",
            std::process::id()
        ),
    );

    unsafe {
        SymSetOptions(SYMOPT_DEFERRED_LOADS | SYMOPT_UNDNAME | SYMOPT_LOAD_LINES);
    }
    let sym_ok = unsafe { SymInitialize(h_process as WinHandle, std::ptr::null(), 1) };
    let sym_err = unsafe { GetLastError() };
    log_watch_line(
        &log_path,
        &format!("[crash-watch] dbghelp init ok={sym_ok} err={sym_err}"),
    );

    let mut state = WatcherState {
        pid,
        log_path: log_path.clone(),
        modules: Vec::new(),
        symbols_enabled: sym_ok != 0,
    };
    let mut event = DebugEvent::default();
    loop {
        if unsafe { WaitForDebugEvent(&mut event, 250) } == 0 {
            if unsafe { WaitForSingleObject(h_process, 0) } == 0 {
                log_watch_line(
                    &log_path,
                    &format!("[crash-watch] target pid={pid} exited without EXIT_PROCESS event"),
                );
                break;
            }
            continue;
        }
        let mut status = DBG_CONTINUE;
        match event.code {
            EXCEPTION_DEBUG_EVENT => {
                status = DBG_EXCEPTION_NOT_HANDLED;
                let info = &event.u;
                let code = read_u32_le(info, 0);
                let first_chance = read_u32_le(info, 152) != 0;
                if first_chance {
                    if is_fatal_exception(code) {
                        let line = capture_exception_snapshot(
                            &state,
                            h_process,
                            event.thread_id,
                            info,
                        );
                        log_watch_line(
                            &log_path,
                            &format!("[crash-watch] first-chance {line}"),
                        );
                    }
                } else {
                    let line = capture_exception_snapshot(
                        &state,
                        h_process,
                        event.thread_id,
                        info,
                    );
                    log_watch_line(
                        &log_path,
                        &format!("[crash-watch] second-chance {line}"),
                    );
                    if dump_enabled {
                        write_minidump(&state, h_process, event.thread_id, code);
                    }
                    show_crash_dialog(&state, &line, code);
                }
            }
            CREATE_PROCESS_DEBUG_EVENT => {
                let h_file = read_u64_le(&event.u, 0) as Handle;
                let base = read_u64_le(&event.u, 24);
                let lp_image_name = read_u64_le(&event.u, 56);
                state.add_module(h_process, base, h_file, lp_image_name);
                if !h_file.is_null() {
                    unsafe { CloseHandle(h_file) };
                }
            }
            LOAD_DLL_DEBUG_EVENT => {
                let h_file = read_u64_le(&event.u, 0) as Handle;
                let base = read_u64_le(&event.u, 8);
                let lp_image_name = read_u64_le(&event.u, 24);
                state.add_module(h_process, base, h_file, lp_image_name);
                if !h_file.is_null() {
                    unsafe { CloseHandle(h_file) };
                }
            }
            UNLOAD_DLL_DEBUG_EVENT => {
                let base = read_u64_le(&event.u, 0);
                state.remove_module(base);
            }
            EXIT_PROCESS_DEBUG_EVENT => {
                let exit_code = read_u32_le(&event.u, 0);
                log_watch_line(
                    &log_path,
                    &format!("[crash-watch] exited pid={pid} exit_code={exit_code:#010x}"),
                );
                unsafe { ContinueDebugEvent(event.process_id, event.thread_id, status) };
                break;
            }
            RIP_EVENT => {
                let error = read_u32_le(&event.u, 0);
                let rtype = read_u32_le(&event.u, 4);
                log_watch_line(
                    &log_path,
                    &format!("[crash-watch] rip pid={pid} error={error} type={rtype}"),
                );
            }
            _ => {}
        }
        unsafe { ContinueDebugEvent(event.process_id, event.thread_id, status) };
    }
    unsafe {
        if state.symbols_enabled {
            SymCleanup(h_process as WinHandle);
        }
        let _ = DebugActiveProcessStop(pid);
        CloseHandle(h_process);
    }
    0
}

fn spawn_with_parent_process(
    exe: &Path,
    pid: u32,
    log_path: &Path,
    parent_handle: Handle,
) -> Result<u32, String> {
    if parent_handle.is_null() {
        return Err("null parent handle".into());
    }
    let exe_str = exe.to_string_lossy();
    let log_str = log_path.to_string_lossy();
    let cmdline = format!("\"{exe_str}\" --crash-watch {pid} \"{log_str}\"");
    let exe_wide: Vec<u16> = exe.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut cmdline_wide: Vec<u16> = cmdline.encode_utf16().chain(std::iter::once(0)).collect();

    let mut attr_size: usize = 0;
    unsafe {
        InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut attr_size);
    }
    if attr_size == 0 {
        return Err(format!(
            "InitializeProcThreadAttributeList(size) failed: {}",
            last_error("InitializeProcThreadAttributeList")
        ));
    }
    let mut attr_buf = vec![0u64; (attr_size + 7) / 8];
    let attr_list = attr_buf.as_mut_ptr() as *mut c_void;
    if unsafe { InitializeProcThreadAttributeList(attr_list, 1, 0, &mut attr_size) } == 0 {
        return Err(format!(
            "InitializeProcThreadAttributeList failed: {}",
            last_error("InitializeProcThreadAttributeList")
        ));
    }

    let parent_val = parent_handle;
    let upd_ok = unsafe {
        UpdateProcThreadAttribute(
            attr_list,
            0,
            PROC_THREAD_ATTRIBUTE_PARENT_PROCESS,
            (&parent_val as *const Handle) as *const c_void,
            std::mem::size_of::<Handle>(),
            null_mut(),
            null_mut(),
        )
    };
    if upd_ok == 0 {
        let err = last_error("UpdateProcThreadAttribute");
        unsafe { DeleteProcThreadAttributeList(attr_list) };
        return Err(format!("UpdateProcThreadAttribute failed: {err}"));
    }

    let mut si_ex = StartupInfoExW {
        startup_info: StartupInfoW {
            cb: std::mem::size_of::<StartupInfoExW>() as u32,
            ..StartupInfoW::default()
        },
        lp_attribute_list: attr_list,
    };
    let mut pi = ProcessInformation {
        h_process: null_mut(),
        h_thread: null_mut(),
        dw_process_id: 0,
        dw_thread_id: 0,
    };

    let ok = unsafe {
        CreateProcessW(
            exe_wide.as_ptr(),
            cmdline_wide.as_mut_ptr(),
            null_mut(),
            null_mut(),
            0,
            CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP | EXTENDED_STARTUPINFO_PRESENT,
            null_mut(),
            null_mut(),
            (&mut si_ex as *mut StartupInfoExW) as *mut StartupInfoW,
            &mut pi,
        )
    };
    unsafe { DeleteProcThreadAttributeList(attr_list) };
    if ok == 0 {
        return Err(format!(
            "CreateProcessW(parent=target) failed: {}",
            last_error("CreateProcessW")
        ));
    }
    let child_pid = pi.dw_process_id;
    unsafe {
        CloseHandle(pi.h_thread);
        CloseHandle(pi.h_process);
    }
    Ok(child_pid)
}

fn spawn_crash_watcher(pid: u32, parent_handle: Handle) {
    if env::var_os("PV_NO_CRASH_WATCH").is_some() {
        pv_log!(
            LogCategory::Inject,
            LogLevel::Debug,
            "pv-inject/main",
            "crash watcher disabled via PV_NO_CRASH_WATCH for pid={pid}"
        );
        return;
    }
    let Ok(exe) = env::current_exe() else {
        return;
    };
    let log_path = env::var_os("PV_LOG").map(PathBuf::from).unwrap_or_else(|| {
        exe.parent()
            .unwrap_or_else(|| Path::new("."))
            .join("pv-crash.log")
    });
    match spawn_with_parent_process(&exe, pid, &log_path, parent_handle) {
        Ok(child_pid) => {
            pv_log!(
                LogCategory::Crash,
                LogLevel::Info,
                "pv-inject/main",
                "spawned crash watcher pid={child_pid} (parent={pid}) log={}",
                log_path.display()
            );
            return;
        }
        Err(e) => {
            pv_log!(
                LogCategory::Crash,
                LogLevel::Warn,
                "pv-inject/main",
                "parent-attributed crash watcher spawn failed ({e}); falling back to normal spawn"
            );
        }
    }
    let mut cmd = Command::new(exe);
    cmd.arg("--crash-watch")
        .arg(pid.to_string())
        .arg(&log_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    match cmd.spawn() {
        Ok(child) => pv_log!(
            LogCategory::Crash,
            LogLevel::Info,
            "pv-inject/main",
            "spawned crash watcher pid={} for target pid={pid} log={}",
            child.id(),
            log_path.display()
        ),
        Err(e) => pv_log!(
            LogCategory::Crash,
            LogLevel::Warn,
            "pv-inject/main",
            "failed to spawn crash watcher for target pid={pid}: {e}"
        ),
    }
}

#[cfg(windows)]
pub(crate) fn run_windows_main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let is_watcher = args.first().map(String::as_str) == Some("--crash-watch");
    init_inject_logging(is_watcher);
    let cwd = env::current_dir()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|e| format!("<err:{e}>"));
    let self_exe = env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|e| format!("<err:{e}>"));
    pv_log!(
        LogCategory::Inject,
        LogLevel::Info,
        "pv-inject/main",
        "started version={} self_exe={} watcher={is_watcher} args_len={} args={:?} pid={} cwd={} pv_mode={:?} pv_config={:?} pv_log={:?} pv_phoenix={:?}",
        env!("CARGO_PKG_VERSION"),
        self_exe,
        args.len(),
        args,
        std::process::id(),
        cwd,
        env::var("PV_MODE").ok(),
        env::var("PV_CONFIG").ok(),
        env::var("PV_LOG").ok(),
        env::var("PV_PHOENIX").ok(),
    );
    if is_watcher {
        let pid = args
            .get(1)
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        let log_path = args
            .get(2)
            .map(PathBuf::from)
            .or_else(|| env::var_os("PV_LOG").map(PathBuf::from));
        std::process::exit(run_crash_watcher(pid, log_path));
    }
    if args.len() < 2 {
        eprintln!("usage: pv-inject <exe> <dll> [-- arguments...]");
        pv_log!(
            LogCategory::Inject,
            LogLevel::Error,
            "pv-inject/main",
            "invalid arguments count={} expected <exe> <dll>",
            args.len()
        );
        std::process::exit(2);
    }
    let exe = &args[0];
    let dll = &args[1];
    let exe_path = std::path::Path::new(exe);
    let report = evaluate_target_exe(exe_path);
    pv_log!(
        LogCategory::Inject,
        LogLevel::Info,
        "pv-inject/main",
        "target_check exe={exe} allowed={} exists={} isolated={} official={} phoenix_dir={} stack={:?} reasons={:?}",
        report.allowed,
        report.exists,
        report.isolated,
        report.official,
        report.phoenix_dir,
        report.stack,
        report.reasons
    );
    if !report.allowed {
        let joined_reasons = if report.reasons.is_empty() {
            "unknown_guard_rejection".to_string()
        } else {
            report.reasons.join("; ")
        };
        eprintln!(
            "refusing to inject unsupported executable: {exe}\nreasons: {joined_reasons}"
        );
        pv_log!(
            LogCategory::Inject,
            LogLevel::Error,
            "pv-inject/main",
            "refused unsupported executable path={exe} reasons=[{joined_reasons}] isolated={} official={} phoenix_dir={} exists={} stack={:?}",
            report.isolated,
            report.official,
            report.phoenix_dir,
            report.exists,
            report.stack
        );
        std::process::exit(1);
    }
    let dll_path = std::path::Path::new(dll);
    let dll_meta = std::fs::metadata(dll_path);
    pv_log!(
        LogCategory::Inject,
        LogLevel::Info,
        "pv-inject/main",
        "dll_check path={dll} exists={} size_bytes={}",
        dll_path.is_file(),
        dll_meta.as_ref().map(|m| m.len()).unwrap_or(0)
    );
    if !dll_path.is_file() {
        eprintln!("loader DLL not found: {dll}");
        pv_log!(
            LogCategory::Inject,
            LogLevel::Error,
            "pv-inject/main",
            "loader DLL not found path={dll}"
        );
        std::process::exit(1);
    }
    let child_args: Vec<String> = match args.iter().position(|a| a == "--") {
        Some(i) => args[i + 1..].to_vec(),
        None => Vec::new(),
    };

    let exe_wide = wide(OsStr::new(exe));
    let dll_wide = wide(OsStr::new(dll));

    let mut cmdline = format!("{}", quote_arg(exe));
    for a in &child_args {
        cmdline.push(' ');
        cmdline.push_str(&quote_arg(a));
    }
    pv_log!(
        LogCategory::Inject,
        LogLevel::Info,
        "pv-inject/main",
        "launching exe={exe} dll={dll} child_args={:?} cmdline={cmdline}",
        child_args
    );
    let mut cmdline_wide: Vec<u16> = cmdline.encode_utf16().chain(std::iter::once(0)).collect();

    // Log path can be carried to the DLL through the inherited environment.
    // The caller sets PV_LOG before starting this process.

    let mut si = StartupInfoW::default();
    let mut pi = ProcessInformation {
        h_process: null_mut(),
        h_thread: null_mut(),
        dw_process_id: 0,
        dw_thread_id: 0,
    };

    let ok = unsafe {
        CreateProcessW(
            exe_wide.as_ptr(),
            cmdline_wide.as_mut_ptr(),
            null_mut(),
            null_mut(),
            0,
            CREATE_SUSPENDED,
            null_mut(),
            null_mut(),
            &mut si,
            &mut pi,
        )
    };
    if ok == 0 {
        eprintln!("CreateProcessW failed: {}", last_error("CreateProcessW"));
        pv_log!(
            LogCategory::Inject,
            LogLevel::Error,
            "pv-inject/main",
            "CreateProcessW failed error={}",
            last_error("CreateProcessW")
        );
        std::process::exit(1);
    }
    pv_log!(
        LogCategory::Inject,
        LogLevel::Info,
        "pv-inject/main",
        "created suspended process pid={} tid={} exe={exe}",
        pi.dw_process_id,
        pi.dw_thread_id
    );

    let dll_bytes = dll_wide.len() * std::mem::size_of::<u16>();
    let remote = unsafe {
        VirtualAllocEx(
            pi.h_process,
            null_mut(),
            dll_bytes,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        )
    };
    if remote.is_null() {
        eprintln!("VirtualAllocEx failed: {}", last_error("VirtualAllocEx"));
        pv_log!(
            LogCategory::Inject,
            LogLevel::Error,
            "pv-inject/main",
            "VirtualAllocEx failed bytes={dll_bytes} error={}",
            last_error("VirtualAllocEx")
        );
        cleanup(&pi, false);
        std::process::exit(1);
    }
    pv_log!(
        LogCategory::Inject,
        LogLevel::Info,
        "pv-inject/main",
        "allocated remote dll path buffer remote={remote:p} bytes={dll_bytes}"
    );

    let mut written = 0usize;
    let ok = unsafe {
        WriteProcessMemory(
            pi.h_process,
            remote,
            dll_wide.as_ptr().cast(),
            dll_bytes,
            &mut written,
        )
    };
    if ok == 0 || written != dll_bytes {
        eprintln!("WriteProcessMemory failed: {}", last_error("WriteProcessMemory"));
        pv_log!(
            LogCategory::Inject,
            LogLevel::Error,
            "pv-inject/main",
            "WriteProcessMemory failed ok={ok} written={written} expected={dll_bytes} error={}",
            last_error("WriteProcessMemory")
        );
        cleanup(&pi, true);
        std::process::exit(1);
    }
    pv_log!(
        LogCategory::Inject,
        LogLevel::Info,
        "pv-inject/main",
        "wrote remote dll path bytes={written}/{dll_bytes} remote={remote:p}"
    );

    let kernel32 = unsafe { GetModuleHandleW(wide(OsStr::new("kernel32.dll")).as_ptr()) };
    let load_library_w = unsafe { GetProcAddress(kernel32, b"LoadLibraryW\0".as_ptr()) };
    if load_library_w.is_null() {
        eprintln!("GetProcAddress(LoadLibraryW) failed: {}", last_error("GetProcAddress"));
        pv_log!(
            LogCategory::Inject,
            LogLevel::Error,
            "pv-inject/main",
            "GetProcAddress(LoadLibraryW) failed kernel32={kernel32:p} error={}",
            last_error("GetProcAddress")
        );
        cleanup(&pi, true);
        std::process::exit(1);
    }
    pv_log!(
        LogCategory::Inject,
        LogLevel::Info,
        "pv-inject/main",
        "resolved LoadLibraryW kernel32={kernel32:p} proc={load_library_w:p}"
    );
    let apc: ApcCallback = unsafe { std::mem::transmute(load_library_w) };

    let queued = unsafe { QueueUserAPC(apc, pi.h_thread, remote as usize) };
    if queued == 0 {
        eprintln!("QueueUserAPC failed: {}", last_error("QueueUserAPC"));
        pv_log!(
            LogCategory::Inject,
            LogLevel::Error,
            "pv-inject/main",
            "QueueUserAPC failed error={}",
            last_error("QueueUserAPC")
        );
        cleanup(&pi, true);
        std::process::exit(1);
    }
    pv_log!(
        LogCategory::Inject,
        LogLevel::Info,
        "pv-inject/main",
        "queued LoadLibraryW APC tid={} remote={remote:p} queued={queued}",
        pi.dw_thread_id
    );

    let prev_suspend = unsafe { ResumeThread(pi.h_thread) };
    if prev_suspend == u32::MAX {
        eprintln!("ResumeThread failed: {}", last_error("ResumeThread"));
        pv_log!(
            LogCategory::Inject,
            LogLevel::Error,
            "pv-inject/main",
            "ResumeThread failed error={}",
            last_error("ResumeThread")
        );
        cleanup(&pi, true);
        std::process::exit(1);
    }

    println!("pid={}", pi.dw_process_id);
    pv_log!(
        LogCategory::Inject,
        LogLevel::Info,
        "pv-inject/main",
        "resumed target pid={} tid={} prev_suspend_count={prev_suspend} injection queued",
        pi.dw_process_id,
        pi.dw_thread_id
    );
    spawn_crash_watcher(pi.dw_process_id, pi.h_process);
    unsafe {
        CloseHandle(pi.h_thread);
        CloseHandle(pi.h_process);
    }
    pv_log!(
        LogCategory::Inject,
        LogLevel::Info,
        "pv-inject/main",
        "launcher finished pid={}",
        pi.dw_process_id
    );
}

fn cleanup(pi: &ProcessInformation, terminate: bool) {
    if terminate {
        #[link(name = "kernel32")]
        extern "system" {
            fn TerminateProcess(h_process: Handle, u_exit_code: u32) -> Bool;
        }
        unsafe {
            TerminateProcess(pi.h_process, 1);
        }
    }
    unsafe {
        CloseHandle(pi.h_thread);
        CloseHandle(pi.h_process);
    }
}

#[cfg(test)]
mod tests {
    use super::{is_allowed_phoenix_exe, is_isolated_local_exe};
    use std::path::Path;

    #[test]
    fn isolation_guard_rejects_official_and_parent_escape() {
        assert!(is_isolated_local_exe(Path::new(
            r"C:\Users\Test\Downloads\Vencord\PhoenixVencord\local\phoenix-2.0.101652\Discord.exe"
        )));
        assert!(!is_isolated_local_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101652\Discord.exe"
        )));
        assert!(!is_isolated_local_exe(Path::new(
            r"C:\Users\Test\Downloads\Vencord\PhoenixVencord\local\..\..\AppData\Local\Discord\phoenix-2.0.101652\Discord.exe"
        )));
    }

    #[test]
    fn product_guard_accepts_existing_official_phoenix_only() {
        assert!(is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\Discord.exe"
        )));
        assert!(is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\Discord-original.exe"
        )));
        assert!(is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\Discord.exe.pv-backup"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\other-original.exe"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\phoenix-2.0.101989\other.exe.pv-backup"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\app-1.0.9275\Discord-original.exe"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\app-1.0.9275\Discord.exe.pv-backup"
        )));
        assert!(is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\Downloads\Vencord\PhoenixVencord\local\phoenix-2.0.101652\Discord.exe"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\app-1.0.9275\Discord.exe"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\AppData\Local\Discord\Discord.exe"
        )));
        assert!(is_allowed_phoenix_exe(Path::new(
            r"C:\ProgramData\user\Discord\phoenix-2.0.102170\Discord-original.exe"
        )));
        assert!(is_allowed_phoenix_exe(Path::new(
            r"D:\Apps\DiscordPTB\phoenix-2.0.102170\Discord.exe"
        )));
        assert!(!is_allowed_phoenix_exe(Path::new(
            r"C:\Users\Test\Downloads\other\Discord.exe"
        )));
    }
}
} // mod win_impl

#[cfg(windows)]
fn main() {
    win_impl::run_windows_main();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("pv-inject is only supported on Windows.");
    std::process::exit(1);
}
