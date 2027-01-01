//! Crash diagnostics: panic hook, vectored exception handler (VEH), and process memory helper.

use crate::{
    abi_log, memory_range_accessible, AddVectoredExceptionHandler, GetCurrentThreadId,
    GetModuleFileNameW, GetModuleHandleExW, Handle, MemoryBasicInformation,
    RtlCaptureStackBackTrace, VirtualQuery,
};
use std::collections::VecDeque;
use std::ffi::c_void;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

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
pub(crate) fn process_memory_bytes() -> Option<(usize, usize)> {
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
pub(crate) struct ExceptionPointers {
    exception_record: *mut ExceptionRecord,
    context_record: *mut c_void,
}

static CRASH_DIAG_INSTALLED: AtomicBool = AtomicBool::new(false);
static FATAL_EX_LOGS: AtomicU64 = AtomicU64::new(0);
static EXIT_HOOK_LOGS: AtomicU64 = AtomicU64::new(0);
static ORIG_EXIT_PROCESS: AtomicUsize = AtomicUsize::new(0);
static ORIG_TERMINATE_PROCESS: AtomicUsize = AtomicUsize::new(0);
static ORIG_RAISE_FAIL_FAST: AtomicUsize = AtomicUsize::new(0);
static STDERR_RING: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

fn push_stderr_line(line: &str) {
    if let Ok(mut q) = STDERR_RING.lock() {
        if q.len() >= 32 {
            q.pop_front();
        }
        q.push_back(line.to_string());
    }
}

fn recent_stderr_summary() -> String {
    let Ok(q) = STDERR_RING.lock() else {
        return String::new();
    };
    if q.is_empty() {
        return String::new();
    }
    let tail: Vec<&str> = q.iter().rev().take(6).map(String::as_str).collect();
    let ordered: Vec<&str> = tail.into_iter().rev().collect();
    format!(" stderr=[{}]", ordered.join(" | "))
}

fn is_critical_stderr_line(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.contains("panic")
        || lower.contains("fatal")
        || lower.contains("exception")
        || lower.contains("crash")
        || lower.contains("segfault")
        || lower.contains("abort")
        || lower.contains("error:")
        || lower.contains(" error ")
}

fn append_crash_line(line: &str) {
    abi_log(line.to_string());
    if let Some(path) = std::env::var_os("PV_SESSION_LOG")
        .or_else(|| std::env::var_os("PV_LOG"))
        .map(PathBuf::from)
    {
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
            | 0xC000_0008 // INVALID_HANDLE
            | 0xC000_001D // ILLEGAL_INSTRUCTION (ud2)
            | 0xC000_0094 // INT_DIVIDE_BY_ZERO
            | 0xC000_0096 // PRIVILEGED_INSTRUCTION
            | 0xC000_00FD // STACK_OVERFLOW
            | 0xC000_0374 // STATUS_HEAP_CORRUPTION
            | 0xC000_0409 // STACK_BUFFER_OVERRUN
            | 0xC000_0602 // STATUS_FAIL_FAST_EXCEPTION
            | 0x4000_0015 // STATUS_FATAL_APP_EXIT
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
    let stderr_tail = recent_stderr_summary();
    append_crash_line(&format!(
        "[crash-veh] pid={} tid={} code={code:#010x} mod={mod_name} rva={rva:#x} addr={addr:#x}{access_info}{mem_info}{reg_info}{obj_info}{stk_info}{stderr_tail} bt=[{}]",
        std::process::id(),
        GetCurrentThreadId(),
        bt_parts.join(" <- ")
    ));
    EXCEPTION_CONTINUE_SEARCH
}

unsafe fn capture_backtrace_str(frames_to_skip: u32) -> String {
    const GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS: u32 = 0x0000_0004;
    const GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT: u32 = 0x0000_0002;
    let mut frames = [std::ptr::null_mut::<c_void>(); 24];
    let n_frames = RtlCaptureStackBackTrace(
        frames_to_skip,
        frames.len() as u32,
        frames.as_mut_ptr(),
        std::ptr::null_mut(),
    ) as usize;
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
    bt_parts.join(" <- ")
}

fn is_abnormal_exit(code: u32) -> bool {
    code != 0 && code != 0xC000_013A
}

unsafe extern "system" fn exit_process_hook(exit_code: u32) {
    if is_abnormal_exit(exit_code) && EXIT_HOOK_LOGS.fetch_add(1, Ordering::Relaxed) < 4 {
        let bt = capture_backtrace_str(1);
        let stderr_tail = recent_stderr_summary();
        append_crash_line(&format!(
            "[crash-exit] pid={} tid={} exit_code={exit_code:#010x}{stderr_tail} bt=[{bt}]",
            std::process::id(),
            GetCurrentThreadId()
        ));
    }
    let orig = ORIG_EXIT_PROCESS.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "system" fn(u32) = std::mem::transmute(orig);
        f(exit_code);
    }
}

unsafe extern "system" fn terminate_process_hook(h_process: Handle, exit_code: u32) -> i32 {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> Handle;
        fn GetProcessId(process: Handle) -> u32;
    }
    let is_self = h_process == GetCurrentProcess() || GetProcessId(h_process) == std::process::id();
    if is_self && is_abnormal_exit(exit_code) && EXIT_HOOK_LOGS.fetch_add(1, Ordering::Relaxed) < 4 {
        let bt = capture_backtrace_str(1);
        let stderr_tail = recent_stderr_summary();
        append_crash_line(&format!(
            "[crash-terminate] pid={} tid={} exit_code={exit_code:#010x}{stderr_tail} bt=[{bt}]",
            std::process::id(),
            GetCurrentThreadId()
        ));
    }
    let orig = ORIG_TERMINATE_PROCESS.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "system" fn(Handle, u32) -> i32 = std::mem::transmute(orig);
        f(h_process, exit_code)
    } else {
        0
    }
}

unsafe extern "system" fn raise_fail_fast_hook(
    exception_record: *const c_void,
    context_record: *const c_void,
    flags: u32,
) {
    if EXIT_HOOK_LOGS.fetch_add(1, Ordering::Relaxed) < 4 {
        let bt = capture_backtrace_str(1);
        let stderr_tail = recent_stderr_summary();
        append_crash_line(&format!(
            "[crash-failfast] pid={} tid={} flags={flags:#x}{stderr_tail} bt=[{bt}]",
            std::process::id(),
            GetCurrentThreadId()
        ));
    }
    let orig = ORIG_RAISE_FAIL_FAST.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "system" fn(*const c_void, *const c_void, u32) = std::mem::transmute(orig);
        f(exception_record, context_record, flags);
    }
}

unsafe fn install_iat_exit_hooks() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(lp_module_name: *const u16) -> Handle;
        fn VirtualProtect(
            lp_address: *mut c_void,
            dw_size: usize,
            fl_new_protect: u32,
            lpfl_old_protect: *mut u32,
        ) -> i32;
    }
    const PAGE_READWRITE: u32 = 0x04;
    let base = GetModuleHandleW(std::ptr::null()) as usize;
    if base == 0 || !memory_range_accessible(base, 0x100, false) {
        return;
    }
    let e_magic = std::ptr::read_unaligned(base as *const u16);
    if e_magic != 0x5A4D {
        return;
    }
    let e_lfanew = std::ptr::read_unaligned((base + 0x3C) as *const u32) as usize;
    let nt = base + e_lfanew;
    if !memory_range_accessible(nt, 0x108, false) {
        return;
    }
    if std::ptr::read_unaligned(nt as *const u32) != 0x0000_4550 {
        return;
    }
    let magic = std::ptr::read_unaligned((nt + 0x18) as *const u16);
    if magic != 0x020B {
        return;
    }
    // PE32+ DataDirectory[1] (IMPORT) is at nt + 0x18 + 0x70 + 8 = nt + 0x90
    let import_rva = std::ptr::read_unaligned((nt + 0x90) as *const u32) as usize;
    let import_size = std::ptr::read_unaligned((nt + 0x94) as *const u32) as usize;
    if import_rva == 0 || import_size < 20 {
        return;
    }
    let mut desc = base + import_rva;
    let desc_end = desc + import_size;
    while desc + 20 <= desc_end && memory_range_accessible(desc, 20, false) {
        let orig_first_thunk = std::ptr::read_unaligned(desc as *const u32) as usize;
        let name_rva = std::ptr::read_unaligned((desc + 12) as *const u32) as usize;
        let first_thunk = std::ptr::read_unaligned((desc + 16) as *const u32) as usize;
        if name_rva == 0 && first_thunk == 0 {
            break;
        }
        if name_rva != 0 && first_thunk != 0 {
            let dll_ptr = (base + name_rva) as *const u8;
            if memory_range_accessible(dll_ptr as usize, 16, false) {
                let mut len = 0usize;
                while len < 64 && *dll_ptr.add(len) != 0 {
                    len += 1;
                }
                let dll_name = std::str::from_utf8(std::slice::from_raw_parts(dll_ptr, len))
                    .unwrap_or("");
                if dll_name.eq_ignore_ascii_case("KERNEL32.dll") {
                    let ilt_rva = if orig_first_thunk != 0 { orig_first_thunk } else { first_thunk };
                    let mut idx = 0usize;
                    loop {
                        let ilt_slot = base + ilt_rva + idx * 8;
                        let iat_slot = base + first_thunk + idx * 8;
                        if !memory_range_accessible(ilt_slot, 8, false)
                            || !memory_range_accessible(iat_slot, 8, false)
                        {
                            break;
                        }
                        let thunk = std::ptr::read_unaligned(ilt_slot as *const u64);
                        if thunk == 0 {
                            break;
                        }
                        if (thunk & (1u64 << 63)) == 0 {
                            let hint_name = base + (thunk as usize);
                            if memory_range_accessible(hint_name + 2, 32, false) {
                                let np = (hint_name + 2) as *const u8;
                                let mut nlen = 0usize;
                                while nlen < 64 && *np.add(nlen) != 0 {
                                    nlen += 1;
                                }
                                let fname = std::str::from_utf8(std::slice::from_raw_parts(np, nlen))
                                    .unwrap_or("");
                                let replacement: Option<(&AtomicUsize, usize)> = match fname {
                                    "ExitProcess" => Some((
                                        &ORIG_EXIT_PROCESS,
                                        exit_process_hook as *const () as usize,
                                    )),
                                    "TerminateProcess" => Some((
                                        &ORIG_TERMINATE_PROCESS,
                                        terminate_process_hook as *const () as usize,
                                    )),
                                    "RaiseFailFastException" => Some((
                                        &ORIG_RAISE_FAIL_FAST,
                                        raise_fail_fast_hook as *const () as usize,
                                    )),
                                    _ => None,
                                };
                                if let Some((orig_store, hook_addr)) = replacement {
                                    let cur = std::ptr::read_unaligned(iat_slot as *const usize);
                                    if cur != 0 && cur != hook_addr {
                                        let mut old_prot = 0u32;
                                        if VirtualProtect(
                                            iat_slot as *mut c_void,
                                            8,
                                            PAGE_READWRITE,
                                            &mut old_prot,
                                        ) != 0
                                        {
                                            orig_store.store(cur, Ordering::Release);
                                            std::ptr::write_unaligned(iat_slot as *mut usize, hook_addr);
                                            let _ = VirtualProtect(
                                                iat_slot as *mut c_void,
                                                8,
                                                old_prot,
                                                &mut old_prot,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        idx += 1;
                    }
                }
            }
        }
        desc += 20;
    }
}

fn install_stderr_capture() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(n_std_handle: u32) -> Handle;
        fn SetStdHandle(n_std_handle: u32, h_handle: Handle) -> i32;
        fn GetFileType(h_file: Handle) -> u32;
        fn CreatePipe(
            h_read_pipe: *mut Handle,
            h_write_pipe: *mut Handle,
            lp_pipe_attributes: *const c_void,
            n_size: u32,
        ) -> i32;
        fn ReadFile(
            h_file: Handle,
            lp_buffer: *mut u8,
            n_number_of_bytes_to_read: u32,
            lp_number_of_bytes_read: *mut u32,
            lp_overlapped: *mut c_void,
        ) -> i32;
        fn CloseHandle(h_object: Handle) -> i32;
    }
    const STD_ERROR_HANDLE: u32 = (-12i32) as u32;
    const INVALID_HANDLE_VALUE: isize = -1;
    unsafe {
        let cur = GetStdHandle(STD_ERROR_HANDLE);
        let needs_pipe = cur.is_null()
            || (cur as isize) == INVALID_HANDLE_VALUE
            || GetFileType(cur) == 0;
        if !needs_pipe {
            return;
        }
        let mut read_h: Handle = std::ptr::null_mut();
        let mut write_h: Handle = std::ptr::null_mut();
        if CreatePipe(&mut read_h, &mut write_h, std::ptr::null(), 65536) == 0 {
            return;
        }
        if SetStdHandle(STD_ERROR_HANDLE, write_h) == 0 {
            let _ = CloseHandle(read_h);
            let _ = CloseHandle(write_h);
            return;
        }
        let read_raw = read_h as usize;
        let _ = std::thread::Builder::new()
            .name("pv-stderr-cap".to_string())
            .spawn(move || {
                let h = read_raw as Handle;
                let mut buf = [0u8; 2048];
                let mut pending = String::new();
                loop {
                    let mut n = 0u32;
                    let ok = ReadFile(h, buf.as_mut_ptr(), buf.len() as u32, &mut n, std::ptr::null_mut());
                    if ok == 0 || n == 0 {
                        break;
                    }
                    let chunk = String::from_utf8_lossy(&buf[..n as usize]);
                    pending.push_str(&chunk);
                    while let Some(pos) = pending.find('\n') {
                        let line = pending[..pos].trim_end_matches('\r').trim();
                        if !line.is_empty() {
                            push_stderr_line(line);
                            // Keep full stderr in the in-memory ring buffer only so Discord's
                            // noisy INFO/WARN output never floods pv-loader.log. Only forward
                            // actual fatal/error/panic lines to the log file.
                            if is_critical_stderr_line(&line) {
                                append_crash_line(&format!("[discord-stderr] {line}"));
                            }
                        }
                        pending.drain(..=pos);
                    }
                    if pending.len() > 4096 {
                        let line = pending.trim().to_string();
                        pending.clear();
                        if !line.is_empty() {
                            push_stderr_line(&line);
                            if is_critical_stderr_line(&line) {
                                append_crash_line(&format!("[discord-stderr] {line}"));
                            }
                        }
                    }
                }
                let _ = CloseHandle(h);
            });
    }
}

pub(crate) fn install_crash_diagnostics() {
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
        let bt = unsafe { capture_backtrace_str(1) };
        append_crash_line(&format!(
            "[crash-panic] pid={} tid={} at {loc}: {msg} bt=[{bt}]",
            std::process::id(),
            unsafe { GetCurrentThreadId() }
        ));
        prev(info);
    }));
    install_stderr_capture();
    unsafe {
        install_iat_exit_hooks();
        let _ = AddVectoredExceptionHandler(1, veh_crash_logger);
    }
}

