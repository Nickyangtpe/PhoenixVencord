//! MessageLogger delete-suppression native hooks.
//!
//! Contains the `pending_delete_record` (optimistic local delete) and
//! `local_delete_apply` (applied delete removal) conditional detours that keep
//! deleted messages visible when MessageLogger is enabled.

use crate::detour::{self, apply_patch};
use crate::{
    abi_log, build, early_log, host_state, looks_like_user_ptr, NET_ACTIVE_MODE,
    PENDING_DELETE_SUPPRESSED,
};
use pv_core::{pv_log, LogCategory, LogLevel};
use std::sync::atomic::{AtomicU64, Ordering};

static PENDING_DELETE_HITS: AtomicU64 = AtomicU64::new(0);
static LOCAL_DELETE_HITS: AtomicU64 = AtomicU64::new(0);
static LOCAL_DELETE_SUPPRESSED: AtomicU64 = AtomicU64::new(0);
static LOCAL_DELETE_TRAMP: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Cached heap `StoreInner*` (dereferenced from `local_delete_apply`'s `a1`,
/// which is a temporary stack `&mut StoreInner*`). Storing `a1` directly was
/// a dangling stack pointer that crashed at `sub_14C1AB1B0` writing `0x1098`.
static LAST_STORE_INNER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static BYPASS_SUPPRESS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Removes `(channel_id, message_id)` directly via Discord's native
/// `local_delete_apply` (`sub_14C831880`) trampoline so MessageStore deletes
/// the row and re-groups the next message's avatar/username/timestamp instantly.
/// Returns `false` if no valid `StoreInner*` has been captured yet.
pub(crate) fn apply_native_local_delete(channel_id: u64, message_id: u64) -> bool {
    let tramp = LOCAL_DELETE_TRAMP.load(Ordering::Acquire);
    let inner = LAST_STORE_INNER.load(Ordering::Acquire);
    if tramp == 0 || inner < 0x10000 || channel_id == 0 || message_id == 0 {
        return false;
    }
    // Validate `StoreInner` header + `*(inner + 2024)` + `*(inner + 4232)` before calling.
    if !crate::embedded::memory::is_readable(inner, 4240) {
        LAST_STORE_INNER.store(0, Ordering::Release);
        return false;
    }
    let sub = unsafe { std::ptr::read_unaligned((inner + 2024) as *const usize) };
    if sub < 0x10000 || !crate::embedded::memory::is_readable(sub, 32) {
        LAST_STORE_INNER.store(0, Ordering::Release);
        return false;
    }
    type LocalDeleteFn = unsafe extern "C" fn(*mut usize, u64, u64) -> usize;
    let f: LocalDeleteFn = unsafe { std::mem::transmute(tramp) };
    let mut store_cell: usize = inner;
    let prev = BYPASS_SUPPRESS.swap(true, Ordering::AcqRel);
    unsafe {
        let _ = f(&mut store_cell as *mut usize, channel_id, message_id);
    }
    BYPASS_SUPPRESS.store(prev, Ordering::Release);
    true
}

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
    let suppress = message_logger_delete_suppress_enabled();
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

fn message_logger_delete_suppress_enabled() -> bool {
    let Ok(hs) = host_state().lock() else {
        return false;
    };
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

pub(crate) fn install_pending_delete_hook(
    base: usize,
    prof: &build::BuildProfile,
) -> Result<(usize, usize), String> {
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
    let page = detour::alloc_exec_page_err("pending_delete detour")?;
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
    let trampoline = detour::encode_trampoline(expected, (target + expected.len()) as u64);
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

extern "C" fn should_suppress_local_delete(
    client_ptr_ptr: usize,
    channel_id: u64,
    message_id: u64,
) -> u8 {
    if client_ptr_ptr >= 0x10000 && crate::embedded::memory::is_readable(client_ptr_ptr, 8) {
        let inner = unsafe { std::ptr::read_unaligned(client_ptr_ptr as *const usize) };
        if inner >= 0x10000 && crate::embedded::memory::is_readable(inner, 4240) {
            LAST_STORE_INNER.store(inner, Ordering::Release);
        }
    }
    if BYPASS_SUPPRESS.load(Ordering::Acquire) {
        return 0;
    }
    let hit = LOCAL_DELETE_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    if !active {
        return 0;
    }
    let suppress = message_logger_delete_suppress_enabled();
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

pub(crate) fn install_local_delete_apply_hook(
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
    let page = detour::alloc_exec_page_err("local_delete_apply detour")?;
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
    LOCAL_DELETE_TRAMP.store(trampoline_addr, Ordering::Release);
    Ok((page_addr, trampoline_addr))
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
}
