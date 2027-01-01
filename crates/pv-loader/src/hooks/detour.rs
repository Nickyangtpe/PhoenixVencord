//! Minimal x86_64 inline detour & trampoline engine for PhoenixVencord.
//!
//! Designed and implemented from scratch for `pv-loader` (GPL-3.0-or-later).
//!
//! Constraints on stolen prologue bytes:
//! - Must be at least 12 bytes (`mov rax, imm64; jmp rax`).
//! - Must end on an instruction boundary.
//! - Must not contain RIP-relative or relative branch/call instructions, because
//!   the stolen bytes are copied verbatim into an allocated trampoline page.

use std::ffi::c_void;
use std::sync::atomic::AtomicU64;

const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const MEM_COMMIT: u32 = 0x0000_1000;
const MEM_RESERVE: u32 = 0x0000_2000;

#[link(name = "kernel32")]
extern "system" {
    fn VirtualProtect(
        lp_address: *mut c_void,
        dw_size: usize,
        fl_new_protect: u32,
        lpfl_old_protect: *mut u32,
    ) -> i32;
    fn FlushInstructionCache(
        h_process: *mut c_void,
        lp_base_address: *const c_void,
        dw_size: usize,
    ) -> i32;
    fn GetCurrentProcess() -> *mut c_void;
    fn VirtualAlloc(
        lp_address: *mut c_void,
        dw_size: usize,
        fl_allocation_type: u32,
        fl_protect: u32,
    ) -> *mut c_void;
    fn GetLastError() -> u32;
}

/// Allocates a 4 KiB RWX page for a detour stub and trampoline.
pub(crate) unsafe fn alloc_exec_page() -> Option<*mut c_void> {
    let page = VirtualAlloc(
        std::ptr::null_mut(),
        4096,
        MEM_COMMIT | MEM_RESERVE,
        PAGE_EXECUTE_READWRITE,
    );
    if page.is_null() {
        None
    } else {
        Some(page)
    }
}

/// Allocates a 4 KiB RWX page, returning a descriptive Win32 error on failure.
pub(crate) fn alloc_exec_page_err(context: &str) -> Result<*mut c_void, String> {
    unsafe { alloc_exec_page() }.ok_or_else(|| {
        format!(
            "VirtualAlloc failed for {context} (Win32 error {})",
            unsafe { GetLastError() }
        )
    })
}

/// Target descriptor for a known hook point.
#[derive(Clone, Copy)]
pub struct HookTarget {
    pub name: &'static str,
    pub rva: usize,
    pub expected_prologue: &'static [u8],
    pub fallback_sig: Option<&'static str>,
}

/// Resolves `spec` to a validated target address, trying the fast O(1) RVA
/// first and falling back to `.text` near/unique-signature scan if `fallback_sig` is set.
pub fn resolve_hook_target(base: usize, spec: &HookTarget) -> Result<usize, String> {
    if spec.expected_prologue.len() < 12 {
        return Err(format!("{}: prologue shorter than 12 bytes", spec.name));
    }

    crate::sigscan::resolve_hook(base, spec.rva, spec.expected_prologue, spec.fallback_sig)
        .map_err(|e| format!("{}: {e}", spec.name))
}

/// Builds the 12-byte absolute jump sequence: `mov rax, addr; jmp rax`.
pub fn encode_abs_jmp_rax(addr: u64) -> [u8; 12] {
    let mut patch = [0u8; 12];
    patch[0] = 0x48;
    patch[1] = 0xB8;
    patch[2..10].copy_from_slice(&addr.to_le_bytes());
    patch[10] = 0xFF;
    patch[11] = 0xE0;
    patch
}

/// Builds a counting-only detour stub that preserves `rax` and `rflags`,
/// atomically increments `*counter_addr`, and jumps to `trampoline_addr`.
pub fn encode_counting_detour(counter_addr: u64, trampoline_addr: u64) -> Vec<u8> {
    let mut stub = Vec::with_capacity(40);
    stub.extend_from_slice(&[0xF3, 0x0F, 0x1E, 0xFA]); // endbr64
    stub.push(0x50); // push rax
    stub.push(0x9C); // pushfq
    stub.extend_from_slice(&[0x48, 0xB8]); // mov rax, counter_addr
    stub.extend_from_slice(&counter_addr.to_le_bytes());
    stub.extend_from_slice(&[0xF0, 0x48, 0xFF, 0x00]); // lock inc qword ptr [rax]
    stub.push(0x9D); // popfq
    stub.push(0x58); // pop rax
    stub.extend_from_slice(&[0xFF, 0x25, 0x00, 0x00, 0x00, 0x00]); // jmp qword ptr [rip+0]
    stub.extend_from_slice(&trampoline_addr.to_le_bytes());
    stub
}

/// Builds an observer detour stub that preserves `rcx, rdx, r8, r9, r10, r11, rax, rflags`,
/// calls `observer(rcx, rdx, r8, r9)` with Win64 shadow space & 16-byte alignment,
/// restores all registers, and jumps to `trampoline_addr`.
pub fn encode_observer_detour(observer_addr: u64, trampoline_addr: u64) -> Vec<u8> {
    let mut stub = Vec::with_capacity(64);
    stub.extend_from_slice(&[0xF3, 0x0F, 0x1E, 0xFA]); // endbr64
    stub.push(0x51); // push rcx
    stub.push(0x52); // push rdx
    stub.extend_from_slice(&[0x41, 0x50]); // push r8
    stub.extend_from_slice(&[0x41, 0x51]); // push r9
    stub.extend_from_slice(&[0x41, 0x52]); // push r10
    stub.extend_from_slice(&[0x41, 0x53]); // push r11
    stub.push(0x50); // push rax
    stub.push(0x9C); // pushfq
    stub.extend_from_slice(&[0x48, 0x83, 0xEC, 0x28]); // sub rsp, 0x28 (32B shadow + 8B align)
    stub.extend_from_slice(&[0x48, 0xB8]); // mov rax, observer_addr
    stub.extend_from_slice(&observer_addr.to_le_bytes());
    stub.extend_from_slice(&[0xFF, 0xD0]); // call rax
    stub.extend_from_slice(&[0x48, 0x83, 0xC4, 0x28]); // add rsp, 0x28
    stub.push(0x9D); // popfq
    stub.push(0x58); // pop rax
    stub.extend_from_slice(&[0x41, 0x5B]); // pop r11
    stub.extend_from_slice(&[0x41, 0x5A]); // pop r10
    stub.extend_from_slice(&[0x41, 0x59]); // pop r9
    stub.extend_from_slice(&[0x41, 0x58]); // pop r8
    stub.push(0x5A); // pop rdx
    stub.push(0x59); // pop rcx
    stub.extend_from_slice(&[0xFF, 0x25, 0x00, 0x00, 0x00, 0x00]); // jmp qword ptr [rip+0]
    stub.extend_from_slice(&trampoline_addr.to_le_bytes());
    stub
}

/// Installs an observer inline detour on `target` after verifying `expected_prologue`.
/// `observer` receives `(rcx, rdx, r8, r9)` at function entry.
pub fn install_observer_detour(
    base: usize,
    spec: &HookTarget,
    observer: extern "C" fn(usize, usize, usize, usize),
) -> Result<(usize, usize), String> {
    let target = resolve_hook_target(base, spec)?;

    let page = alloc_exec_page_err("detour")?;

    let page_addr = page as usize;
    let trampoline_addr = page_addr + 0x80;
    let detour = encode_observer_detour(observer as usize as u64, trampoline_addr as u64);
    if detour.len() > 0x80 {
        return Err("observer detour stub exceeds 0x80 bytes".into());
    }
    let trampoline = encode_trampoline(
        spec.expected_prologue,
        (target + spec.expected_prologue.len()) as u64,
    );
    if 0x80 + trampoline.len() > 4096 {
        return Err("trampoline exceeds page".into());
    }

    unsafe {
        std::ptr::copy_nonoverlapping(detour.as_ptr(), page as *mut u8, detour.len());
        std::ptr::copy_nonoverlapping(
            trampoline.as_ptr(),
            trampoline_addr as *mut u8,
            trampoline.len(),
        );
    }

    let patch = encode_abs_jmp_rax(page_addr as u64);
    apply_patch(target, &patch)?;
    Ok((page_addr, trampoline_addr))
}

/// Installs a full wrapper detour on `target` after verifying `expected_prologue`.
/// Writes the stolen-prologue trampoline to an RWX page and patches `target` with
/// an absolute jump to `wrapper`, which is responsible for invoking the returned
/// trampoline address with the original arguments.
pub fn install_wrapper_detour(
    base: usize,
    spec: &HookTarget,
    wrapper: usize,
) -> Result<(usize, usize), String> {
    let target = resolve_hook_target(base, spec)?;

    let page = alloc_exec_page_err("detour")?;

    let page_addr = page as usize;
    let trampoline = encode_trampoline(
        spec.expected_prologue,
        (target + spec.expected_prologue.len()) as u64,
    );
    if trampoline.len() > 4096 {
        return Err("trampoline exceeds page".into());
    }

    unsafe {
        std::ptr::copy_nonoverlapping(trampoline.as_ptr(), page as *mut u8, trampoline.len());
    }

    let patch = encode_abs_jmp_rax(wrapper as u64);
    apply_patch(target, &patch)?;
    Ok((page_addr, page_addr))
}

/// Resolves `rva` (falling back to `fallback_sig` via `sigscan`), records the
/// result in `hook_registry`, allocates an executable trampoline page, and
/// patches `target` with an absolute jump to `detour_fn`.
/// Returns `(resolved_rva, trampoline_addr)`.
pub(crate) fn install_relocatable_detour(
    base: usize,
    name: &str,
    rva: usize,
    expected: &[u8],
    fallback_sig: Option<&str>,
    detour_fn: usize,
) -> Result<(usize, u64), String> {
    if expected.len() < 12 {
        return Err(format!("{name}: unavailable on this build"));
    }
    let target = match crate::sigscan::resolve_hook(base, rva, expected, fallback_sig) {
        Ok(addr) => {
            crate::hook_registry::record_ok(name, rva, addr.saturating_sub(base));
            addr
        }
        Err(e) => {
            crate::hook_registry::record_err(name, rva, &e);
            return Err(format!("{name}: {e}"));
        }
    };
    let resolved_rva = target.saturating_sub(base);
    let page = alloc_exec_page_err(name)?;
    let trampoline = encode_trampoline(expected, (target + expected.len()) as u64);
    unsafe {
        std::ptr::copy_nonoverlapping(trampoline.as_ptr(), page as *mut u8, trampoline.len());
    }
    let patch = encode_abs_jmp_rax(detour_fn as u64);
    crate::apply_patch(target, &patch)?;
    Ok((resolved_rva, page as usize as u64))
}

/// Builds the trampoline: stolen prologue bytes followed by an absolute jump
/// back to `resume_addr` (`target + prologue.len()`).
pub fn encode_trampoline(prologue: &[u8], resume_addr: u64) -> Vec<u8> {
    let mut tramp = Vec::with_capacity(prologue.len() + 14);
    tramp.extend_from_slice(prologue);
    tramp.extend_from_slice(&[0xFF, 0x25, 0x00, 0x00, 0x00, 0x00]);
    tramp.extend_from_slice(&resume_addr.to_le_bytes());
    tramp
}

pub fn apply_patch(target: usize, patch: &[u8]) -> Result<(), String> {
    let mut old = 0u32;
    let ok = unsafe {
        VirtualProtect(
            target as *mut c_void,
            patch.len(),
            PAGE_EXECUTE_READWRITE,
            &mut old,
        )
    };
    if ok == 0 {
        return Err("VirtualProtect(RWX) failed".into());
    }
    unsafe {
        std::ptr::copy_nonoverlapping(patch.as_ptr(), target as *mut u8, patch.len());
        FlushInstructionCache(GetCurrentProcess(), target as *const c_void, patch.len());
        let mut ignored = 0u32;
        VirtualProtect(target as *mut c_void, patch.len(), old, &mut ignored);
    }
    Ok(())
}

/// Installs a counting inline detour on `target` after verifying `expected_prologue`.
/// Returns `(page_addr, trampoline_addr)` on success.
pub fn install_counting_detour(
    base: usize,
    spec: &HookTarget,
    counter: &AtomicU64,
) -> Result<(usize, usize), String> {
    let target = resolve_hook_target(base, spec)?;

    let page = alloc_exec_page_err("detour")?;

    let page_addr = page as usize;
    let trampoline_addr = page_addr + 0x40;
    let counter_addr = counter as *const AtomicU64 as u64;

    let detour = encode_counting_detour(counter_addr, trampoline_addr as u64);
    if detour.len() > 0x40 {
        return Err("detour stub exceeds 0x40 bytes".into());
    }
    let trampoline = encode_trampoline(
        spec.expected_prologue,
        (target + spec.expected_prologue.len()) as u64,
    );
    if 0x40 + trampoline.len() > 4096 {
        return Err("trampoline exceeds page".into());
    }

    unsafe {
        std::ptr::copy_nonoverlapping(detour.as_ptr(), page as *mut u8, detour.len());
        std::ptr::copy_nonoverlapping(
            trampoline.as_ptr(),
            trampoline_addr as *mut u8,
            trampoline.len(),
        );
    }

    let patch = encode_abs_jmp_rax(page_addr as u64);
    apply_patch(target, &patch)?;
    Ok((page_addr, trampoline_addr))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_12_byte_abs_jump() {
        let patch = encode_abs_jmp_rax(0x1122_3344_5566_7788);
        assert_eq!(patch[0..2], [0x48, 0xB8]);
        assert_eq!(patch[10..12], [0xFF, 0xE0]);
        assert_eq!(&patch[2..10], &0x1122_3344_5566_7788u64.to_le_bytes());
    }

    #[test]
    fn encodes_detour_and_variable_length_trampoline() {
        let detour = encode_counting_detour(0x1000, 0x2000);
        assert!(detour.len() <= 0x40);
        assert_eq!(&detour[0..4], &[0xF3, 0x0F, 0x1E, 0xFA]);

        let obs = encode_observer_detour(0x3000, 0x4000);
        assert!(obs.len() <= 0x80);
        assert_eq!(&obs[0..4], &[0xF3, 0x0F, 0x1E, 0xFA]);

        let prologue_19 = [0x90u8; 19];
        let tramp = encode_trampoline(&prologue_19, 0x14000_1234);
        assert_eq!(tramp.len(), 19 + 14);
        assert_eq!(&tramp[0..19], &prologue_19);
        assert_eq!(&tramp[19..25], &[0xFF, 0x25, 0x00, 0x00, 0x00, 0x00]);
    }
}
