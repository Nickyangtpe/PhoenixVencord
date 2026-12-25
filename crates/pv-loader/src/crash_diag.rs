//! Crash diagnostics: panic hook, vectored exception handler (VEH), and process memory helper.

use crate::{
    abi_log, memory_range_accessible, AddVectoredExceptionHandler, GetCurrentThreadId,
    GetModuleFileNameW, GetModuleHandleExW, Handle, MemoryBasicInformation,
    RtlCaptureStackBackTrace, VirtualQuery,
};
use std::ffi::c_void;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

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

