//! Global window-level GPUI overlay host (`mana_root::root::Root` render closure).
//!
//! Hooks Discord's top-level `Root` render closure (`0x0894_7000` on 2.0.101989)
//! so that plugin modals (such as MessageLogger's `View Edit History`) render on
//! top of the ENTIRE Discord window on every frame — above titlebar, ChromeView,
//! Workspace, and LayerHost.
//!
//! Calling convention (`0x0894_7000`, Windows x64):
//! - `rcx` (`a1`) = closure capture (`*[rcx + 0x10]` is `*mut AnySlot` sret)
//! - `rdx` (`a2`) = arg2
//! - `r8`  (`a3`) = arg3
//! - `r9`  (`cx`) = `*mut Context`
//! - returns `sret` (`*mut AnySlot`) in `rax`.

use super::gpui::{holds_element, record_root_redraw_context, AnySlot, Builders};
use super::memory::is_writable;
use super::style::{Length, Style};
use crate::build;
use crate::detour;
use pv_core::{pv_log, LogCategory, LogLevel};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const EXPECTED_PROLOGUE: [u8; 19] = [
    0x55, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x28, 0x03, 0x00, 0x00, 0x48, 0x8d, 0xac, 0x24, 0x80,
    0x00, 0x00, 0x00,
];

type RootRenderFn = unsafe extern "C" fn(usize, usize, usize, usize) -> usize;

static BASE_ADDR: AtomicU64 = AtomicU64::new(0);
static TRAMPOLINE: AtomicU64 = AtomicU64::new(0);
static INSTALLED: AtomicBool = AtomicBool::new(false);
static HOOK_HITS: AtomicU64 = AtomicU64::new(0);
static MODAL_PAINTS: AtomicU64 = AtomicU64::new(0);

/// Returns true if the global `layer_host_render` overlay hook is active.
pub fn is_installed() -> bool {
    INSTALLED.load(Ordering::Acquire) && TRAMPOLINE.load(Ordering::Acquire) != 0
}

/// Wraps an `AnySlot` (`gpui::AnyElement`) in a `gpui::elements::deferred::Deferred`
/// with a high draw `priority` so it paints and hit-tests above Settings, Popouts,
/// and native `ModalLayerHook` deferred draws.
///
/// Verified on Discord Phoenix `2.0.101989` via Hex-Rays (`local/notes/ida_deferred_drop.c`):
/// - `Deferred` layout (`0x60` bytes, align `8`):
///   - `+0x00..0x38`: state enum (`0` = initial/unlaid-out)
///   - `+0x38..0x58`: `child: AnyElement` (`AnySlot`, 32 bytes)
///   - `+0x58..0x60`: `priority: usize`
/// - `ElementObject` vtable at RVA `0x1759_7c70` (`drop` `0x0b14_7b40`, `size` `0x60`, `align` `8`).
/// - Returned `AnySlot` has `arena_ref = 0` so Discord's `AnyElement` deref
///   (`sub_14CFEA780`) returns `data_ptr` directly without touching the arena
///   header, and `AnyElement::drop` (`sub_14A4B1330`) never attempts to free our
///   Rust-allocated `Box` with Discord's allocator.
unsafe fn wrap_deferred_priority(base: usize, child: AnySlot, priority: usize) -> AnySlot {
    let rva_deferred_vt = build::current().rva_deferred_vt;
    if rva_deferred_vt == 0 {
        return child;
    }
    const DEFERRED_SIZE: usize = 0x60;

    #[repr(C, align(8))]
    struct DeferredBuf([u8; DEFERRED_SIZE]);

    let mut buf = Box::new(DeferredBuf([0u8; DEFERRED_SIZE]));
    let raw = buf.0.as_mut_ptr();
    std::ptr::write_unaligned(raw.add(0x38) as *mut AnySlot, child);
    std::ptr::write_unaligned(raw.add(0x58) as *mut usize, priority);
    let data_ptr = Box::into_raw(buf) as usize;
    let vt_ptr = base + rva_deferred_vt;

    AnySlot([0, data_ptr, vt_ptr, 0])
}

unsafe extern "C" fn layer_host_render_detour(
    a1: usize,
    a2: usize,
    a3: usize,
    cx: usize,
) -> usize {
    let tramp = TRAMPOLINE.load(Ordering::Acquire);
    let orig: RootRenderFn = std::mem::transmute(tramp);
    let sret = orig(a1, a2, a3, cx);

    let _ = std::panic::catch_unwind(|| {
        let hit = HOOK_HITS.fetch_add(1, Ordering::Relaxed) + 1;
        let base = BASE_ADDR.load(Ordering::Relaxed) as usize;
        if base == 0 {
            return;
        }
        if cx != 0 {
            record_root_redraw_context(base, cx);
        }
        if hit <= 3 {
            crate::abi_log(format!(
                "[overlay] root_render #{hit} sret={sret:#x} cx={cx:#x}"
            ));
        }
        pv_log!(
            LogCategory::Ui,
            LogLevel::Trace,
            "pv-loader/overlay",
            "root_render #{hit} a1={a1:#x} a2={a2:#x} a3={a3:#x} cx={cx:#x} sret={sret:#x}"
        );

        // If no modal handler was registered yet (for example, Settings was never opened),
        // register the default handler once so modal clicks work immediately from any window layer.
        super::pages::ensure_handlers_registered();

        // Drain any pending MessageLogger UI signals on the UI thread before rendering.
        if let Ok(mut hs) = crate::host_state().try_lock() {
            super::message_logger_ui::drain_host_ui_signals(&mut hs);
        }

        // Only wrap when a modal is actually queued so idle frames have zero overhead.
        let top_modal = pv_core::get_top_modal();
        if top_modal.is_none() {
            return;
        }
        pv_log!(
            LogCategory::Modal,
            LogLevel::Debug,
            "pv-loader/overlay",
            "render frame has active modal title={:?}",
            top_modal.as_ref().map(|m| m.title.clone())
        );
        if !is_writable(sret, std::mem::size_of::<AnySlot>()) || !holds_element(sret) {
            pv_log!(
                LogCategory::Modal,
                LogLevel::Warn,
                "pv-loader/overlay",
                "skipping modal layer: sret={sret:#x} not a writable AnySlot element"
            );
            return;
        }
        let b = Builders::from_base(base);
        let Some(modal_overlay) = super::modal::build_modal_layer(&b) else {
            pv_log!(
                LogCategory::Modal,
                LogLevel::Warn,
                "pv-loader/overlay",
                "build_modal_layer returned None"
            );
            return;
        };
        let orig_elem = std::ptr::read_unaligned(sret as *const AnySlot);
        // Wrap the modal overlay in `gpui::elements::deferred::Deferred` with a
        // very high priority so it paints and hit-tests above Settings, Popouts,
        // and native modal layers.
        let modal_deferred = wrap_deferred_priority(base, modal_overlay, 1_000_000);
        let mut stack_st = Style::column();
        stack_st.width = Some(Length::Fraction(1.0));
        stack_st.height = Some(Length::Fraction(1.0));
        stack_st.min_height = Some(Length::Px(0.0));
        stack_st.grow = Some(1.0);
        stack_st.shrink = Some(1.0);
        let wrapped = b.div_box(
            Some(true),
            Some(&stack_st),
            None,
            vec![orig_elem, modal_deferred],
        );
        if holds_element((&raw const wrapped) as usize) {
            std::ptr::write_unaligned(sret as *mut AnySlot, wrapped);
            let n = MODAL_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
            if n <= 5 {
                crate::abi_log(format!(
                    "[overlay] mounted global modal layer (#{n}) deferred_vt={:#x}",
                    build::current().rva_deferred_vt
                ));
            }
            pv_log!(
                LogCategory::Modal,
                LogLevel::Debug,
                "pv-loader/overlay",
                "mounted global modal layer frame=#{n} sret={sret:#x}"
            );
        } else {
            pv_log!(
                LogCategory::Modal,
                LogLevel::Error,
                "pv-loader/overlay",
                "wrapped element failed holds_element check"
            );
        }
    });

    sret
}

pub fn install(base: usize) -> Result<(), String> {
    let prof = build::current();
    if prof.rva_layer_host_render == 0 {
        return Err("layer_host_render: unavailable on this build".into());
    }
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    // Always hook modal open/dismiss to trigger an immediate redraw even when
    // callers (`show_message_box`, `show_confirm_dialog`, plugins) do not call
    // `notify_redraw()` themselves.
    // Notify the host even if `show_message_box` is called from a plugin or context
    // menu while Settings is closed.
    crate::abi_log(format!(
        "[overlay] modal_change_hook registered (rva_deferred_vt={:#x})",
        prof.rva_deferred_vt
    ));
    pv_core::set_modal_change_hook(super::gpui::notify_redraw);
    let target = match crate::sigscan::resolve_hook(
        base,
        prof.rva_layer_host_render,
        &EXPECTED_PROLOGUE,
        prof.layer_host_render_sig,
    ) {
        Ok(addr) => {
            crate::hook_registry::record_ok(
                "layer_host_render",
                prof.rva_layer_host_render,
                addr.saturating_sub(base),
            );
            addr
        }
        Err(e) => {
            crate::hook_registry::record_err("layer_host_render", prof.rva_layer_host_render, &e);
            INSTALLED.store(false, Ordering::Release);
            pv_log!(
                LogCategory::Hook,
                LogLevel::Error,
                "pv-loader/overlay",
                "layer_host_render resolve failed rva={:#x} error={e}",
                prof.rva_layer_host_render
            );
            return Err(format!("layer_host_render: {e}"));
        }
    };
    let resolved_rva = target.saturating_sub(base);
    if resolved_rva != prof.rva_layer_host_render {
        crate::early_log(format!(
            "overlay_host: auto-relocated layer_host_render RVA {:#x} -> {resolved_rva:#x}",
            prof.rva_layer_host_render
        ));
    }
    let page = unsafe {
        detour::alloc_exec_page().ok_or_else(|| {
            INSTALLED.store(false, Ordering::Release);
            "layer_host_render: VirtualAlloc failed".to_string()
        })?
    };
    let trampoline = detour::encode_trampoline(&EXPECTED_PROLOGUE, (target + EXPECTED_PROLOGUE.len()) as u64);
    unsafe {
        std::ptr::copy_nonoverlapping(trampoline.as_ptr(), page as *mut u8, trampoline.len());
    }
    let patch = detour::encode_abs_jmp_rax(layer_host_render_detour as *const () as u64);
    if let Err(e) = crate::apply_patch(target, &patch) {
        INSTALLED.store(false, Ordering::Release);
        return Err(format!("layer_host_render: {e}"));
    }
    BASE_ADDR.store(base as u64, Ordering::Relaxed);
    TRAMPOLINE.store(page as usize as u64, Ordering::Release);
    crate::early_log(format!(
        "overlay_host: layer_host_render installed at rva={resolved_rva:#x}"
    ));
    pv_log!(
        LogCategory::Hook,
        LogLevel::Info,
        "pv-loader/overlay",
        "layer_host_render installed target={target:#x} rva={resolved_rva:#x} page={page:p}"
    );
    Ok(())
}
