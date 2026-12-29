//! Out-of-process crash watcher using Windows Debug API for injected Phoenix processes.

use super::*;

const DBG_CONTINUE: u32 = 0x0001_0002;
const DBG_EXCEPTION_NOT_HANDLED: u32 = 0x8001_0001;
const EXCEPTION_DEBUG_EVENT: u32 = 1;
const CREATE_PROCESS_DEBUG_EVENT: u32 = 3;
const EXIT_PROCESS_DEBUG_EVENT: u32 = 5;
const LOAD_DLL_DEBUG_EVENT: u32 = 6;
const UNLOAD_DLL_DEBUG_EVENT: u32 = 7;
const OUTPUT_DEBUG_STRING_EVENT: u32 = 8;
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
pub(super) fn init_inject_logging(watcher: bool) {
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

pub(super) fn is_fatal_exception(code: u32) -> bool {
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

/// Returns `true` when an `EXIT_PROCESS_DEBUG_EVENT` exit code represents an
/// unexpected crash that bypassed second-chance SEH handling (for example,
/// Rust panic exit `0x65` / `0x66` or a fatal NTSTATUS code).
pub(super) fn is_abnormal_exit_code(code: u32) -> bool {
    match code {
        0 => false,
        // STATUS_CONTROL_C_EXIT (Ctrl+C / console closed) and 0xFFFFFFFF (-1 from
        // `TerminateProcess` / `Stop-Process -Force` / Task Manager kill).
        0xC000_013A | 0xFFFF_FFFF => false,
        // Rust panic (`exit(101)`) and double-panic / abort (`exit(102)`)
        0x0000_0065 | 0x0000_0066 => true,
        // Any other NTSTATUS error/warning exit code (0x8000_0000..=0xFFFF_FFFE)
        c if c >= 0x8000_0000 => true,
        _ => false,
    }
}

pub(super) fn run_crash_watcher(pid: u32, log_path: Option<PathBuf>) -> i32 {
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
    let mut saw_second_chance = false;
    let mut last_first_chance: Option<String> = None;
    let mut last_debug_strings: std::collections::VecDeque<String> = std::collections::VecDeque::new();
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
                        last_first_chance = Some(line);
                    }
                } else {
                    saw_second_chance = true;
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
                let abnormal = !saw_second_chance && is_abnormal_exit_code(exit_code);
                if abnormal {
                    log_watch_line(
                        &log_path,
                        &format!(
                            "[crash-watch] abnormal exit captured pid={pid} exit_code={exit_code:#010x}"
                        ),
                    );
                    if dump_enabled {
                        write_minidump(&state, h_process, event.thread_id, exit_code);
                    }
                }
                unsafe { ContinueDebugEvent(event.process_id, event.thread_id, status) };
                if abnormal {
                    let mut extra_diag: Vec<String> = Vec::new();
                    if let Some(p) = &state.log_path {
                        if let Ok(content) = std::fs::read_to_string(p) {
                            for line in content.lines().rev().take(60) {
                                if line.contains("[crash-exit]")
                                    || line.contains("[crash-terminate]")
                                    || line.contains("[crash-failfast]")
                                    || line.contains("[crash-panic]")
                                    || line.contains("[crash-veh]")
                                    || line.contains("[discord-stderr]")
                                {
                                    extra_diag.push(line.to_string());
                                    if extra_diag.len() >= 6 {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    extra_diag.reverse();
                    let mut parts = Vec::new();
                    parts.push(format!("exit_code={exit_code:#010x}"));
                    if let Some(prev) = last_first_chance.as_deref() {
                        parts.push(format!("last-first-chance: {prev}"));
                    }
                    for d in extra_diag {
                        parts.push(d);
                    }
                    for s in &last_debug_strings {
                        parts.push(format!("dbg: {s}"));
                    }
                    if parts.len() == 1 {
                        parts.push("(abnormal exit / Rust panic without second-chance SEH)".to_string());
                    }
                    let snapshot = parts.join("\r\n");
                    show_crash_dialog(&state, &snapshot, exit_code);
                }
                break;
            }
            OUTPUT_DEBUG_STRING_EVENT => {
                let lp_data = read_u64_le(&event.u, 0) as *const c_void;
                let f_unicode = read_u16_le(&event.u, 8);
                let n_len = read_u16_le(&event.u, 10) as usize;
                if !lp_data.is_null() && n_len > 0 {
                    let byte_len = if f_unicode != 0 { n_len.saturating_mul(2) } else { n_len }.min(1024);
                    let mut buf = vec![0u8; byte_len];
                    let mut read = 0usize;
                    let ok = unsafe {
                        ReadProcessMemory(
                            h_process,
                            lp_data,
                            buf.as_mut_ptr() as *mut c_void,
                            byte_len,
                            &mut read,
                        )
                    };
                    if ok != 0 && read > 0 {
                        let raw = &buf[..read];
                        let text = if f_unicode != 0 {
                            let u16s: Vec<u16> = raw
                                .chunks_exact(2)
                                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                                .take_while(|&w| w != 0)
                                .collect();
                            String::from_utf16_lossy(&u16s)
                        } else {
                            let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
                            String::from_utf8_lossy(&raw[..end]).into_owned()
                        };
                        let trimmed = text.trim();
                        if !trimmed.is_empty() {
                            if last_debug_strings.len() >= 8 {
                                last_debug_strings.pop_front();
                            }
                            last_debug_strings.push_back(trimmed.to_string());
                            log_watch_line(&log_path, &format!("[crash-watch] dbg: {trimmed}"));
                        }
                    }
                }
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

