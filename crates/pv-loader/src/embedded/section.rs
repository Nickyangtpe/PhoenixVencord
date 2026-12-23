//! `settings_section` detour hook (`sub_140128BB8`, RVA `0x128bb8`).
//!
//! Verifies the 12-byte prologue (`55 41 57 41 56 41 55 41 54 56 57 53`),
//! installs a trampoline + entry stub, and in `on_section_post` checks
//! `holds_element(sret)` and `SELECTION.shown(self_ptr, client_page)` before
//! replacing the rendered `AnyElement` with the selected Vencord page.

use super::gpui::{holds_element, record_redraw_context, AnySlot, Builders, SharedString};
use super::memory::{read_bytes, read_u8};
use super::pages::build_page;
use super::selection::{CARRIER, SELECTION};
use super::stub::{
    encode_abs_jmp_12, encode_abs_jmp_14, encode_developer_entry, encode_section_entry,
    encode_title_entry,
};
use crate::build;
use crate::detour::apply_patch;
use pv_core::{pv_log, LogCategory, LogLevel};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub const EXPECTED_TITLE_PROLOGUE: [u8; 14] = [
    0x56, 0x48, 0x83, 0xec, 0x50, 0x48, 0x89, 0xce, 0x0f, 0xb6, 0xc2, 0x48, 0x8d, 0x0d,
];
pub const EXPECTED_PROLOGUE: [u8; 12] = [
    0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53,
];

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
static LOGGED_DEV_ENTER: AtomicBool = AtomicBool::new(false);
static LOGGED_RENDER: AtomicBool = AtomicBool::new(false);

fn install_developer_render(base: usize, dev_rva: usize) -> Result<(), String> {
    let prof = build::current();
    let target = match crate::sigscan::resolve_hook(
        base,
        dev_rva,
        &EXPECTED_PROLOGUE,
        prof.developer_render_sig,
    ) {
        Ok(va) => {
            crate::hook_registry::record_ok("developer_render", dev_rva, va.saturating_sub(base));
            va
        }
        Err(e) => {
            crate::hook_registry::record_err("developer_render", dev_rva, &e);
            return Err(format!("developer_render: {e}"));
        }
    };
    if target != base + dev_rva {
        crate::early_log(format!(
            "section: auto-relocated developer_render RVA {dev_rva:#x} -> {:#x}",
            target.saturating_sub(base)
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
        return Err("VirtualAlloc failed for developer_render stub".into());
    }

    let page_addr = page as usize;
    let tramp_addr = page_addr + 0x100;

    let mut tramp = Vec::with_capacity(24);
    tramp.extend_from_slice(&EXPECTED_PROLOGUE);
    tramp.extend_from_slice(&encode_abs_jmp_12((target + 12) as u64));

    let entry = encode_developer_entry(
        on_developer_enter as *const () as usize as u64,
        tramp_addr as u64,
        on_developer_post as *const () as usize as u64,
    );
    if entry.len() > 0x100 {
        return Err("developer_render entry stub exceeds 0x100 bytes".into());
    }

    unsafe {
        std::ptr::copy_nonoverlapping(entry.as_ptr(), page_addr as *mut u8, entry.len());
        std::ptr::copy_nonoverlapping(tramp.as_ptr(), tramp_addr as *mut u8, tramp.len());
    }

    let patch = encode_abs_jmp_12(page_addr as u64);
    apply_patch(target, &patch)?;
    crate::early_log(format!(
        "embedded developer_render hook installed at rva={:#x} stub={page_addr:#x} tramp={tramp_addr:#x}",
        dev_rva
    ));
    Ok(())
}

unsafe extern "C" fn on_developer_enter(_sret: usize, _a2: usize, _a3: usize, _a4: usize) {
    if !LOGGED_DEV_ENTER.swap(true, Ordering::AcqRel) {
        crate::abi_log("[emb] developer_render entered".into());
    }
}

static TITLE_TRAMP: AtomicUsize = AtomicUsize::new(0);

unsafe extern "C" fn settings_title_detour(
    sret: *mut SharedString,
    page: u8,
    caller_ip: usize,
) -> *mut SharedString {
    if page == CARRIER {
        let base = BASE_ADDR.load(Ordering::Acquire);
        let caller_rva = caller_ip.saturating_sub(base);
        let is_sidebar = build::current()
            .sidebar_title_caller_rvas
            .contains(&caller_rva);
        if !is_sidebar {
            if let Some(vp) = SELECTION.current() {
                if !sret.is_null() {
                    std::ptr::write_unaligned(sret, SharedString::of(vp.label()));
                    return sret;
                }
            }
        }
    }
    let tramp: unsafe extern "C" fn(*mut SharedString, u8) -> *mut SharedString =
        std::mem::transmute(TITLE_TRAMP.load(Ordering::Acquire));
    tramp(sret, page)
}

fn install_settings_title(base: usize) -> Result<(), String> {
    let prof = build::current();
    let target = match crate::sigscan::resolve_hook(
        base,
        prof.rva_settings_title,
        &EXPECTED_TITLE_PROLOGUE,
        prof.settings_title_sig,
    ) {
        Ok(va) => {
            crate::hook_registry::record_ok(
                "settings_title",
                prof.rva_settings_title,
                va.saturating_sub(base),
            );
            va
        }
        Err(e) => {
            crate::hook_registry::record_err("settings_title", prof.rva_settings_title, &e);
            return Err(format!("settings_title: {e}"));
        }
    };
    if target != base + prof.rva_settings_title {
        crate::early_log(format!(
            "section: auto-relocated settings_title RVA {:#x} -> {:#x}",
            prof.rva_settings_title,
            target.saturating_sub(base)
        ));
    }
    let mut orig = [0u8; 14];
    if !read_bytes(target, &mut orig) {
        return Err(format!("settings_title unreadable at {target:#x}"));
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
        return Err("VirtualAlloc failed for settings_title trampoline".into());
    }

    let entry_addr = page as usize;
    let tramp_addr = entry_addr + 0x100;
    let jt_addr = (base + prof.rva_settings_title_jt) as u64;

    let entry = encode_title_entry(settings_title_detour as *const () as usize as u64);

    // Replay first 11 bytes + `mov rcx, jt_addr` (replaces 7-byte RIP-rel `lea rcx, [rip+disp]`)
    // then jump to `target + 18`.
    let mut tramp = Vec::with_capacity(36);
    tramp.extend_from_slice(&orig[..11]);
    tramp.extend_from_slice(&[0x48, 0xB9]); // mov rcx, imm64
    tramp.extend_from_slice(&jt_addr.to_le_bytes());
    // Use 14-byte indirect jump so `rax` (holding `movzx eax, dl`) is preserved.
    tramp.extend_from_slice(&encode_abs_jmp_14((target + 18) as u64));

    unsafe {
        std::ptr::copy_nonoverlapping(entry.as_ptr(), entry_addr as *mut u8, entry.len());
        std::ptr::copy_nonoverlapping(tramp.as_ptr(), tramp_addr as *mut u8, tramp.len());
    }
    TITLE_TRAMP.store(tramp_addr, Ordering::Release);

    let patch = encode_abs_jmp_12(entry_addr as u64);
    apply_patch(target, &patch)?;
    crate::early_log(format!(
        "embedded settings_title hook installed at rva={:#x} entry={entry_addr:#x} tramp={tramp_addr:#x}",
        prof.rva_settings_title
    ));
    Ok(())
}

unsafe extern "C" fn on_developer_post(sret: usize, _a2: usize, _window: usize, cx: usize) {
    let _ = std::panic::catch_unwind(|| {
        let base = BASE_ADDR.load(Ordering::Acquire);
        if base == 0 || sret == 0 {
            return;
        }
        let Some(page) = SELECTION.current() else {
            return;
        };
        let valid = holds_element(sret);
        static LAST_LOG: AtomicUsize = AtomicUsize::new(0);
        let key = ((page.number() as usize) << 1) | (valid as usize);
        if LAST_LOG.swap(key, Ordering::AcqRel) != key {
            crate::abi_log(format!(
                "[emb] developer_post: page={page:?} holds={valid}"
            ));
        }
        if !valid {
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
                crate::abi_log(format!(
                    "[emb] settings page rendered (developer_render): {:?}",
                    page
                ));
            }
        } else {
            crate::abi_log(format!(
                "[emb] build_page returned invalid AnyElement for {:?}",
                page
            ));
        }
    });
}

pub fn install(base: usize) -> Result<(), String> {
    let prof = build::current();
    let target = match crate::sigscan::resolve_hook(
        base,
        prof.rva_settings_section,
        &EXPECTED_PROLOGUE,
        prof.settings_section_sig,
    ) {
        Ok(va) => {
            crate::hook_registry::record_ok(
                "settings_section",
                prof.rva_settings_section,
                va.saturating_sub(base),
            );
            va
        }
        Err(e) => {
            crate::hook_registry::record_err("settings_section", prof.rva_settings_section, &e);
            return Err(format!("settings_section: {e}"));
        }
    };
    if target != base + prof.rva_settings_section {
        crate::early_log(format!(
            "section: auto-relocated settings_section RVA {:#x} -> {:#x}",
            prof.rva_settings_section,
            target.saturating_sub(base)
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
        "embedded settings_section hook installed ({}) at rva={:#x} stub={page_addr:#x} tramp={tramp_addr:#x}",
        prof.build.as_str(),
        prof.rva_settings_section
    ));
    pv_log!(
        LogCategory::Ui,
        LogLevel::Info,
        "pv-loader/section",
        "settings_section hook installed build={} rva={:#x} target={target:#x} stub={page_addr:#x}",
        prof.build.as_str(),
        prof.rva_settings_section
    );
    if let Some(dev_rva) = prof.rva_developer_render {
        install_developer_render(base, dev_rva)?;
    }
    if let Err(e) = install_settings_title(base) {
        crate::early_log(format!("embedded settings_title hook skipped: {e}"));
    }
    Ok(())
}

unsafe extern "C" fn on_section_enter(_sret: usize, _self_ptr: usize, _a3: usize, _a4: usize) {
    if !LOGGED_ENTER.swap(true, Ordering::AcqRel) {
        crate::abi_log("[emb] settings_section entered".into());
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
        let Some(client_page) = read_u8(self_ptr + build::current().page_byte_offset) else {
            return;
        };
        let cur = SELECTION.current();
        if cur.is_some() {
            crate::abi_log(format!(
                "[emb] section_post: self={self_ptr:#x} client_page={client_page} sel={cur:?} holds={}",
                holds_element(sret)
            ));
        }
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
                crate::abi_log(format!("[emb] settings page rendered: {:?}", page));
            }
        } else {
            crate::abi_log(format!(
                "[emb] build_page returned invalid AnyElement for {:?}",
                page
            ));
        }
    });
}
