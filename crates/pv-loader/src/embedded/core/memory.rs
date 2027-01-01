//! Safe memory-reading helpers for PhoenixVencord embedded GPUI hooks.
//!
//! Uses `VirtualQuery` before reading arbitrary client pointers so malformed or
//! version-mismatched structures fail closed instead of crashing the client.

use std::ffi::c_void;

const MEM_COMMIT: u32 = 0x1000;
const PAGE_GUARD: u32 = 0x100;
const PAGE_NOACCESS: u32 = 0x01;
const READABLE_MASKS: u32 = 0x02 | 0x04 | 0x08 | 0x20 | 0x40 | 0x80;
const WRITABLE_MASKS: u32 = 0x04 | 0x08 | 0x40 | 0x80;

#[repr(C)]
struct MemoryBasicInfo {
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

#[link(name = "kernel32")]
extern "system" {
    fn VirtualQuery(
        lp_address: *const c_void,
        lp_buffer: *mut MemoryBasicInfo,
        dw_length: usize,
    ) -> usize;
}

/// Returns `true` if `[addr, addr + len)` is committed, non-guard, readable memory.
pub fn is_readable(addr: usize, len: usize) -> bool {
    check_prot(addr, len, READABLE_MASKS)
}

/// Returns `true` if `[addr, addr + len)` is committed, non-guard, writable memory.
pub fn is_writable(addr: usize, len: usize) -> bool {
    check_prot(addr, len, WRITABLE_MASKS)
}

fn check_prot(addr: usize, len: usize, mask: u32) -> bool {
    if addr == 0 || len == 0 {
        return false;
    }
    let Some(end) = addr.checked_add(len) else {
        return false;
    };
    let mut cur = addr;
    while cur < end {
        let mut mbi = std::mem::MaybeUninit::<MemoryBasicInfo>::zeroed();
        let ret = unsafe {
            VirtualQuery(
                cur as *const c_void,
                mbi.as_mut_ptr(),
                std::mem::size_of::<MemoryBasicInfo>(),
            )
        };
        if ret == 0 {
            return false;
        }
        let mbi = unsafe { mbi.assume_init() };
        if mbi.state != MEM_COMMIT
            || (mbi.protect & PAGE_GUARD) != 0
            || (mbi.protect & PAGE_NOACCESS) != 0
            || (mbi.protect & mask) == 0
        {
            return false;
        }
        let region_end = (mbi.base_address as usize).saturating_add(mbi.region_size);
        if region_end <= cur {
            return false;
        }
        cur = region_end;
    }
    true
}

pub fn read_word(addr: usize) -> Option<usize> {
    if !is_readable(addr, std::mem::size_of::<usize>()) {
        return None;
    }
    Some(unsafe { std::ptr::read_unaligned(addr as *const usize) })
}

pub fn read_u32(addr: usize) -> Option<u32> {
    if !is_readable(addr, std::mem::size_of::<u32>()) {
        return None;
    }
    Some(unsafe { std::ptr::read_unaligned(addr as *const u32) })
}

pub fn read_u16(addr: usize) -> Option<u16> {
    if !is_readable(addr, std::mem::size_of::<u16>()) {
        return None;
    }
    Some(unsafe { std::ptr::read_unaligned(addr as *const u16) })
}

pub fn read_u8(addr: usize) -> Option<u8> {
    if !is_readable(addr, 1) {
        return None;
    }
    Some(unsafe { std::ptr::read(addr as *const u8) })
}

pub fn read_bytes(addr: usize, dst: &mut [u8]) -> bool {
    if !is_readable(addr, dst.len()) {
        return false;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(addr as *const u8, dst.as_mut_ptr(), dst.len());
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_and_zero_len_are_not_readable() {
        assert!(!is_readable(0, 8));
        assert!(!is_readable(0x1000, 0));
        assert_eq!(read_word(0), None);
        assert_eq!(read_u32(0), None);
        assert_eq!(read_u8(0), None);
    }

    #[test]
    fn stack_value_is_readable() {
        let val: usize = 0x1122_3344_5566_7788;
        let addr = &val as *const usize as usize;
        assert!(is_readable(addr, 8));
        assert!(is_writable(addr, 8));
        assert!(!is_writable(stack_value_is_readable as *const () as usize, 8));
        assert_eq!(read_word(addr), Some(val));
        assert_eq!(read_u32(addr), Some(0x5566_7788));
        assert_eq!(read_u16(addr), Some(0x7788));
        assert_eq!(read_u8(addr), Some(0x88));
    }
}
