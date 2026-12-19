//! `settings_section` detour hook (`sub_140128BB8`, RVA `0x128bb8`).
//!
//! Verifies the 12-byte prologue (`55 41 57 41 56 41 55 41 54 56 57 53`),
//! installs a trampoline + entry stub, and in `on_section_post` checks
//! `holds_element(sret)` and `SELECTION.shown(self_ptr, client_page)` before
//! replacing the rendered `AnyElement` with the selected Vencord page.

use super::gpui::{holds_element, record_redraw_context, AnySlot, Builders};
use super::memory::{read_bytes, read_u8};
use super::pages::build_page;
use super::selection::SELECTION;
use super::stub::{encode_abs_jmp_12, encode_section_entry};
use crate::detour::apply_patch;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub const RVA_SETTINGS_SECTION: usize = 0x0012_8bb8;
pub const EXPECTED_PROLOGUE: [u8; 12] = [
    0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53,
];
pub const PAGE_BYTE_OFFSET: usize = 0x614;

const MEM_COMMIT: u32 = 0x0000_1000;
const MEM_RESERVE: u32 = 0x0000_2000;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;

#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(
        lp_address: *mut c_void,
        dw_size: usize,
        fl_allocation_type: u32,
        fl_protect: u32,
    ) -> *mut c_void;
}

static BASE_ADDR: AtomicUsize = AtomicUsize::new(0);
static LOGGED_ENTER: AtomicBool = AtomicBool::new(false);
static LOGGED_RENDER: AtomicBool = AtomicBool::new(false);

pub fn install(base: usize) -> Result<(), String> {
    let target = base + RVA_SETTINGS_SECTION;
    let mut orig = [0u8; 12];
    if !read_bytes(target, &mut orig) || orig != EXPECTED_PROLOGUE {
        return Err(format!(
            "settings_section prologue mismatch at {:#x}",
            RVA_SETTINGS_SECTION
        ));
    }

    let page = unsafe {
        VirtualAlloc(
            std::ptr::null_mut(),
            4096,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_EXECUTE_READWRITE,
        )
    };
    if page.is_null() {
        return Err("VirtualAlloc failed for settings_section stub".into());
    }

    let page_addr = page as usize;
    let tramp_addr = page_addr + 0x100;

    // Trampoline: stolen 12-byte prologue + 12-byte abs jump to target + 12.
    let mut tramp = Vec::with_capacity(24);
    tramp.extend_from_slice(&EXPECTED_PROLOGUE);
    tramp.extend_from_slice(&encode_abs_jmp_12((target + 12) as u64));

    let entry = encode_section_entry(
        on_section_enter as *const () as usize as u64,
        tramp_addr as u64,
        on_section_post as *const () as usize as u64,
    );
    if entry.len() > 0x100 {
        return Err("settings_section entry stub exceeds 0x100 bytes".into());
    }

    BASE_ADDR.store(base, Ordering::Release);
    unsafe {
        std::ptr::copy_nonoverlapping(entry.as_ptr(), page_addr as *mut u8, entry.len());
        std::ptr::copy_nonoverlapping(tramp.as_ptr(), tramp_addr as *mut u8, tramp.len());
    }

    let patch = encode_abs_jmp_12(page_addr as u64);
    apply_patch(target, &patch)?;
    crate::early_log(format!(
        "embedded settings_section hook installed at rva={:#x} stub={page_addr:#x} tramp={tramp_addr:#x}",
        RVA_SETTINGS_SECTION
    ));
    Ok(())
}

unsafe extern "C" fn on_section_enter(_sret: usize, _self_ptr: usize, _a3: usize, _a4: usize) {
    if !LOGGED_ENTER.swap(true, Ordering::AcqRel) {
        crate::early_log("embedded settings_section entered");
    }
}

unsafe extern "C" fn on_section_post(
    sret: usize,
    self_ptr: usize,
    _window: usize,
    cx: usize,
) {
    let _ = std::panic::catch_unwind(|| {
        let base = BASE_ADDR.load(Ordering::Acquire);
        if base == 0 || sret == 0 || self_ptr == 0 {
            return;
        }
        let Some(client_page) = read_u8(self_ptr + PAGE_BYTE_OFFSET) else {
            return;
        };
        let Some(page) = SELECTION.shown(self_ptr, client_page) else {
            return;
        };
        if !holds_element(sret) {
            return;
        }
        if cx != 0 {
            record_redraw_context(base, cx);
        }
        let builders = Builders::from_base(base);
        let built: AnySlot = build_page(&builders, page);
        if holds_element((&raw const built) as usize) {
            std::ptr::copy_nonoverlapping(
                (&raw const built) as *const u8,
                sret as *mut u8,
                std::mem::size_of::<AnySlot>(),
            );
            if !LOGGED_RENDER.swap(true, Ordering::AcqRel) {
                crate::early_log(format!("embedded settings page rendered: {:?}", page));
            }
        }
    });
}
