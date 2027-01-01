//! x86_64 machine-code stub builders and near-target `VirtualAlloc` allocator.
//!
//! Designed from scratch for `pv-loader` (GPL-3.0-or-later) to support:
//! - 6-byte `call rel32; nop` patch (`E8 rel32 90`) at `0x140157393`
//! - Near-target executable page allocation within ±0x7000_0000
//! - 12-byte (`mov rax, imm64; jmp rax`) and 14-byte (`jmp [rip+0]`) abs jumps
//! - `list_call_entry` stub preserving caller args and dispatching through CFG slot
//! - `settings_section` entry stub saving `rsi`/`rdi`/args, calling trampoline & post-hook

use std::ffi::c_void;

const MEM_COMMIT: u32 = 0x0000_1000;
const MEM_RESERVE: u32 = 0x0000_2000;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const NEAR_MAX_DIST: usize = 0x7000_0000;
const ALLOC_GRANULARITY: usize = 0x1_0000;

#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(
        lp_address: *mut c_void,
        dw_size: usize,
        fl_allocation_type: u32,
        fl_protect: u32,
    ) -> *mut c_void;
}

/// Encodes a 6-byte `call rel32; nop` (`E8 rel32 90`) from `from` to `to`.
/// Returns `None` if the relative displacement does not fit in `i32`.
pub fn encode_call_patch(from: usize, to: usize) -> Option<[u8; 6]> {
    let next_ip = from.checked_add(5)?;
    let diff = (to as i128).checked_sub(next_ip as i128)?;
    let rel32 = i32::try_from(diff).ok()?;
    let mut out = [0u8; 6];
    out[0] = 0xE8;
    out[1..5].copy_from_slice(&rel32.to_le_bytes());
    out[5] = 0x90;
    Some(out)
}

/// Encodes a 12-byte `mov rax, imm64; jmp rax` (`48 B8 imm64 FF E0`).
pub fn encode_abs_jmp_12(addr: u64) -> [u8; 12] {
    let mut out = [0u8; 12];
    out[0] = 0x48;
    out[1] = 0xB8;
    out[2..10].copy_from_slice(&addr.to_le_bytes());
    out[10] = 0xFF;
    out[11] = 0xE0;
    out
}

/// Encodes a 14-byte `jmp qword ptr [rip+0]; imm64` (`FF 25 00000000 imm64`).
pub fn encode_abs_jmp_14(addr: u64) -> [u8; 14] {
    let mut out = [0u8; 14];
    out[0..6].copy_from_slice(&[0xFF, 0x25, 0x00, 0x00, 0x00, 0x00]);
    out[6..14].copy_from_slice(&addr.to_le_bytes());
    out
}

/// Allocates RWX memory within ±0x7000_0000 of `target` so `call rel32` can reach it.
pub fn alloc_near(target: usize, size: usize) -> Result<usize, String> {
    let base = target & !(ALLOC_GRANULARITY - 1);
    let steps = NEAR_MAX_DIST / ALLOC_GRANULARITY;
    for step in 1..=steps {
        let delta = step * ALLOC_GRANULARITY;
        for cand in [base.checked_add(delta), base.checked_sub(delta)] {
            let Some(addr) = cand else {
                continue;
            };
            if addr < 0x10_0000 {
                continue;
            }
            let p = unsafe {
                VirtualAlloc(
                    addr as *mut c_void,
                    size,
                    MEM_COMMIT | MEM_RESERVE,
                    PAGE_EXECUTE_READWRITE,
                )
            };
            if !p.is_null() {
                let got = p as usize;
                let dist = got.abs_diff(target);
                if dist <= NEAR_MAX_DIST {
                    return Ok(got);
                }
            }
        }
    }
    Err(format!("alloc_near failed near {target:#x}"))
}

/// Builds `list_call_entry`:
/// - Saves `rax, rcx, rdx, r8, r9` (40B; stack becomes 16-byte aligned)
/// - `sub rsp, 0x20` (32B shadow space; `[rsp+0x70]` holds original arg5 `list`)
/// - `mov rcx, [rsp+0x70]; mov rax, hook_fn; call rax`
/// - `add rsp, 0x20`; restores `r9, r8, rdx, rcx, rax`
/// - `mov r11, cfg_slot; mov r11, [r11]; jmp r11` (dispatches original CFG target)
pub fn encode_list_call_entry(hook_fn: u64, cfg_slot: u64) -> Vec<u8> {
    let mut s = Vec::with_capacity(64);
    s.push(0x50); // push rax
    s.push(0x51); // push rcx
    s.push(0x52); // push rdx
    s.extend_from_slice(&[0x41, 0x50]); // push r8
    s.extend_from_slice(&[0x41, 0x51]); // push r9
    s.extend_from_slice(&[0x48, 0x83, 0xEC, 0x20]); // sub rsp, 0x20
    s.extend_from_slice(&[0x48, 0x8B, 0x4C, 0x24, 0x70]); // mov rcx, [rsp+0x70]
    s.extend_from_slice(&[0x48, 0xB8]); // mov rax, hook_fn
    s.extend_from_slice(&hook_fn.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xD0]); // call rax
    s.extend_from_slice(&[0x48, 0x83, 0xC4, 0x20]); // add rsp, 0x20
    s.extend_from_slice(&[0x41, 0x59]); // pop r9
    s.extend_from_slice(&[0x41, 0x58]); // pop r8
    s.push(0x5A); // pop rdx
    s.push(0x59); // pop rcx
    s.push(0x58); // pop rax
    s.extend_from_slice(&[0x49, 0xBB]); // mov r11, cfg_slot
    s.extend_from_slice(&cfg_slot.to_le_bytes());
    s.extend_from_slice(&[0x4D, 0x8B, 0x1B]); // mov r11, [r11]
    s.extend_from_slice(&[0x41, 0xFF, 0xE3]); // jmp r11
    s
}

/// Builds `list_call_entry` for `2.0.101989` where `list` is `arg4` (`r9`) and
/// the patched call site directly calls `target` (`0x140256368`).
/// `[rsp+0x20]` after `sub rsp, 0x20` holds the saved `r9` (`list`).
pub fn encode_list_call_entry_direct(hook_fn: u64, target: u64) -> Vec<u8> {
    let mut s = Vec::with_capacity(64);
    s.push(0x50); // push rax
    s.push(0x51); // push rcx
    s.push(0x52); // push rdx
    s.extend_from_slice(&[0x41, 0x50]); // push r8
    s.extend_from_slice(&[0x41, 0x51]); // push r9
    s.extend_from_slice(&[0x48, 0x83, 0xEC, 0x20]); // sub rsp, 0x20
    s.extend_from_slice(&[0x48, 0x8B, 0x4C, 0x24, 0x20]); // mov rcx, [rsp+0x20] (saved r9)
    s.extend_from_slice(&[0x48, 0xB8]); // mov rax, hook_fn
    s.extend_from_slice(&hook_fn.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xD0]); // call rax
    s.extend_from_slice(&[0x48, 0x83, 0xC4, 0x20]); // add rsp, 0x20
    s.extend_from_slice(&[0x41, 0x59]); // pop r9
    s.extend_from_slice(&[0x41, 0x58]); // pop r8
    s.push(0x5A); // pop rdx
    s.push(0x59); // pop rcx
    s.push(0x58); // pop rax
    s.extend_from_slice(&[0x49, 0xBB]); // mov r11, target
    s.extend_from_slice(&target.to_le_bytes());
    s.extend_from_slice(&[0x41, 0xFF, 0xE3]); // jmp r11
    s
}

/// Builds `settings_section` entry stub:
/// - `push rsi; push rdi; sub rsp, 0x48` (total 0x58B; `[rsp+0x80]` = window, `[rsp+0x88]` = cx)
/// - Saves `rcx -> rsi`, `rdx -> rdi`, `r8 -> [rsp+0x38]`, `r9 -> [rsp+0x40]`
/// - Calls `on_enter(rcx, rdx, r8, r9)`
/// - Restores `rcx, rdx, r8, r9` and copies `[rsp+0x80..+0x90]` -> `[rsp+0x20..+0x30]`
/// - Calls `trampoline`; saves `rax -> [rsp+0x30]`
/// - Calls `on_post(rsi, rdi, [rsp+0x80], [rsp+0x88])`
/// - Restores `rax = [rsp+0x30]`, `add rsp, 0x48; pop rdi; pop rsi; ret`
pub fn encode_section_entry(on_enter: u64, trampoline: u64, on_post: u64) -> Vec<u8> {
    let mut s = Vec::with_capacity(160);
    s.push(0x56); // push rsi
    s.push(0x57); // push rdi
    s.extend_from_slice(&[0x48, 0x83, 0xEC, 0x48]); // sub rsp, 0x48
    s.extend_from_slice(&[0x48, 0x89, 0xCE]); // mov rsi, rcx
    s.extend_from_slice(&[0x48, 0x89, 0xD7]); // mov rdi, rdx
    s.extend_from_slice(&[0x4C, 0x89, 0x44, 0x24, 0x38]); // mov [rsp+0x38], r8
    s.extend_from_slice(&[0x4C, 0x89, 0x4C, 0x24, 0x40]); // mov [rsp+0x40], r9

    // call on_enter
    s.extend_from_slice(&[0x48, 0xB8]);
    s.extend_from_slice(&on_enter.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xD0]);

    // restore args and copy stack args [rsp+0x80]/[rsp+0x88] to [rsp+0x20]/[rsp+0x28]
    s.extend_from_slice(&[0x48, 0x89, 0xF1]); // mov rcx, rsi
    s.extend_from_slice(&[0x48, 0x89, 0xFA]); // mov rdx, rdi
    s.extend_from_slice(&[0x4C, 0x8B, 0x44, 0x24, 0x38]); // mov r8, [rsp+0x38]
    s.extend_from_slice(&[0x4C, 0x8B, 0x4C, 0x24, 0x40]); // mov r9, [rsp+0x40]
    s.extend_from_slice(&[0x48, 0x8B, 0x84, 0x24, 0x80, 0x00, 0x00, 0x00]); // mov rax, [rsp+0x80]
    s.extend_from_slice(&[0x48, 0x89, 0x44, 0x24, 0x20]); // mov [rsp+0x20], rax
    s.extend_from_slice(&[0x48, 0x8B, 0x84, 0x24, 0x88, 0x00, 0x00, 0x00]); // mov rax, [rsp+0x88]
    s.extend_from_slice(&[0x48, 0x89, 0x44, 0x24, 0x28]); // mov [rsp+0x28], rax

    // call trampoline
    s.extend_from_slice(&[0x48, 0xB8]);
    s.extend_from_slice(&trampoline.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xD0]);

    // save rax
    s.extend_from_slice(&[0x48, 0x89, 0x44, 0x24, 0x30]); // mov [rsp+0x30], rax

    // call on_post(sret=rsi, self=rdi, window=[rsp+0x80], cx=[rsp+0x88])
    s.extend_from_slice(&[0x48, 0x89, 0xF1]); // mov rcx, rsi
    s.extend_from_slice(&[0x48, 0x89, 0xFA]); // mov rdx, rdi
    s.extend_from_slice(&[0x4C, 0x8B, 0x84, 0x24, 0x80, 0x00, 0x00, 0x00]); // mov r8, [rsp+0x80]
    s.extend_from_slice(&[0x4C, 0x8B, 0x8C, 0x24, 0x88, 0x00, 0x00, 0x00]); // mov r9, [rsp+0x88]
    s.extend_from_slice(&[0x48, 0xB8]);
    s.extend_from_slice(&on_post.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xD0]);

    // restore rax and return
    s.extend_from_slice(&[0x48, 0x8B, 0x44, 0x24, 0x30]); // mov rax, [rsp+0x30]
    s.extend_from_slice(&[0x48, 0x83, 0xC4, 0x48]); // add rsp, 0x48
    s.push(0x5F); // pop rdi
    s.push(0x5E); // pop rsi
    s.push(0xC3); // ret
    s
}

/// Builds `developer_render` entry stub (`RVA 0x0e07_0dcd`):
/// Same prologue/trampoline handling as `encode_section_entry`, except `on_post`
/// receives the original register args `(sret=rcx, self=rdx, window=r8, cx=r9)`
/// instead of stack args 5 & 6.
pub fn encode_developer_entry(on_enter: u64, trampoline: u64, on_post: u64) -> Vec<u8> {
    let mut s = Vec::with_capacity(160);
    s.push(0x56); // push rsi
    s.push(0x57); // push rdi
    s.extend_from_slice(&[0x48, 0x83, 0xEC, 0x48]); // sub rsp, 0x48
    s.extend_from_slice(&[0x48, 0x89, 0xCE]); // mov rsi, rcx
    s.extend_from_slice(&[0x48, 0x89, 0xD7]); // mov rdi, rdx
    s.extend_from_slice(&[0x4C, 0x89, 0x44, 0x24, 0x38]); // mov [rsp+0x38], r8
    s.extend_from_slice(&[0x4C, 0x89, 0x4C, 0x24, 0x40]); // mov [rsp+0x40], r9

    // call on_enter
    s.extend_from_slice(&[0x48, 0xB8]);
    s.extend_from_slice(&on_enter.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xD0]);

    // restore args and copy stack args [rsp+0x80]/[rsp+0x88] to [rsp+0x20]/[rsp+0x28]
    s.extend_from_slice(&[0x48, 0x89, 0xF1]); // mov rcx, rsi
    s.extend_from_slice(&[0x48, 0x89, 0xFA]); // mov rdx, rdi
    s.extend_from_slice(&[0x4C, 0x8B, 0x44, 0x24, 0x38]); // mov r8, [rsp+0x38]
    s.extend_from_slice(&[0x4C, 0x8B, 0x4C, 0x24, 0x40]); // mov r9, [rsp+0x40]
    s.extend_from_slice(&[0x48, 0x8B, 0x84, 0x24, 0x80, 0x00, 0x00, 0x00]); // mov rax, [rsp+0x80]
    s.extend_from_slice(&[0x48, 0x89, 0x44, 0x24, 0x20]); // mov [rsp+0x20], rax
    s.extend_from_slice(&[0x48, 0x8B, 0x84, 0x24, 0x88, 0x00, 0x00, 0x00]); // mov rax, [rsp+0x88]
    s.extend_from_slice(&[0x48, 0x89, 0x44, 0x24, 0x28]); // mov [rsp+0x28], rax

    // call trampoline
    s.extend_from_slice(&[0x48, 0xB8]);
    s.extend_from_slice(&trampoline.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xD0]);

    // save rax
    s.extend_from_slice(&[0x48, 0x89, 0x44, 0x24, 0x30]); // mov [rsp+0x30], rax

    // call on_post(sret=rsi, self=rdi, window=[rsp+0x38], cx=[rsp+0x40])
    s.extend_from_slice(&[0x48, 0x89, 0xF1]); // mov rcx, rsi
    s.extend_from_slice(&[0x48, 0x89, 0xFA]); // mov rdx, rdi
    s.extend_from_slice(&[0x4C, 0x8B, 0x44, 0x24, 0x38]); // mov r8, [rsp+0x38]
    s.extend_from_slice(&[0x4C, 0x8B, 0x4C, 0x24, 0x40]); // mov r9, [rsp+0x40]
    s.extend_from_slice(&[0x48, 0xB8]);
    s.extend_from_slice(&on_post.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xD0]);

    // restore rax and return
    s.extend_from_slice(&[0x48, 0x8B, 0x44, 0x24, 0x30]); // mov rax, [rsp+0x30]
    s.extend_from_slice(&[0x48, 0x83, 0xC4, 0x48]); // add rsp, 0x48
    s.push(0x5F); // pop rdi
    s.push(0x5E); // pop rsi
    s.push(0xC3); // ret
    s
}

/// Tiny entry thunk for `settings_title` that forwards the caller return address
/// (`[rsp]`) as the 3rd argument (`r8`) to `detour_fn(sret, page, caller_ip)`.
pub fn encode_title_entry(detour_fn: u64) -> Vec<u8> {
    let mut s = Vec::with_capacity(24);
    s.extend_from_slice(&[0x4C, 0x8B, 0x04, 0x24]); // mov r8, [rsp]
    s.extend_from_slice(&[0x48, 0xB8]); // mov rax, detour_fn
    s.extend_from_slice(&detour_fn.to_le_bytes());
    s.extend_from_slice(&[0xFF, 0xE0]); // jmp rax (tail call preserves [rsp])
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_patch_encodes_positive_and_negative_rel32() {
        let p1 = encode_call_patch(0x14015_7393, 0x14015_8398).unwrap();
        assert_eq!(p1[0], 0xE8);
        assert_eq!(p1[5], 0x90);
        assert_eq!(i32::from_le_bytes(p1[1..5].try_into().unwrap()), 0x1000);

        let p2 = encode_call_patch(0x14015_7393, 0x14015_6398).unwrap();
        assert_eq!(i32::from_le_bytes(p2[1..5].try_into().unwrap()), -0x1000);

        assert!(encode_call_patch(0x1000_0000, 0x1_0000_0000).is_none());
    }

    #[test]
    fn abs_jmps_have_expected_opcodes() {
        let j12 = encode_abs_jmp_12(0x1122_3344_5566_7788);
        assert_eq!(&j12[0..2], &[0x48, 0xB8]);
        assert_eq!(&j12[10..12], &[0xFF, 0xE0]);

        let j14 = encode_abs_jmp_14(0x1122_3344_5566_7788);
        assert_eq!(&j14[0..6], &[0xFF, 0x25, 0, 0, 0, 0]);
        assert_eq!(&j14[6..14], &0x1122_3344_5566_7788u64.to_le_bytes());
    }

    #[test]
    fn list_call_and_section_entry_stubs_end_with_expected_tails() {
        let l = encode_list_call_entry(0x1111, 0x2222);
        assert_eq!(&l[l.len() - 6..], &[0x4D, 0x8B, 0x1B, 0x41, 0xFF, 0xE3]);

    let s = encode_section_entry(0x1111, 0x2222, 0x3333);
        assert_eq!(&s[s.len() - 7..], &[0x48, 0x83, 0xC4, 0x48, 0x5F, 0x5E, 0xC3]);

        let d = encode_developer_entry(0x1111, 0x2222, 0x3333);
        assert_eq!(&d[d.len() - 7..], &[0x48, 0x83, 0xC4, 0x48, 0x5F, 0x5E, 0xC3]);
        assert!(d.len() < 0x100);
    }

    #[test]
    fn alloc_near_succeeds_within_2gb_of_code() {
        let target = encode_abs_jmp_12 as *const () as usize;
        let ptr = alloc_near(target, 4096).expect("alloc_near");
        assert!(ptr.abs_diff(target) <= NEAR_MAX_DIST);
    }
}
