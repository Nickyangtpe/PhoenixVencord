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
const STARTF_USESHOWWINDOW: u32 = 0x0000_0001;
/// `SW_SHOWNOACTIVATE`: show the window without activating / stealing focus.
const SW_SHOWNOACTIVATE: u16 = 4;
/// `DESKTOP_ALL_ACCESS` for the isolated test desktop.
#[allow(dead_code)]
const DESKTOP_ALL_ACCESS: u32 = 0x000F_01FF;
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

    #[path = "../crash_watch.rs"]
mod crash_watch;
use crash_watch::{init_inject_logging, run_crash_watcher};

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
    if env::var_os("PV_NO_ACTIVATE").is_some() {
        si.dw_flags |= STARTF_USESHOWWINDOW;
        si.w_show_window = SW_SHOWNOACTIVATE;
        pv_log!(
            LogCategory::Inject,
            LogLevel::Info,
            "pv-inject/main",
            "PV_NO_ACTIVATE enabled: STARTF_USESHOWWINDOW wShowWindow=SW_SHOWNOACTIVATE"
        );
    }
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
