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

use super::gpui::{
    holds_element, record_root_app_entity, record_root_redraw_context, AnySlot, Builders,
};
use super::memory::{is_writable, read_word};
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

fn format_any_slot(slot: &AnySlot) -> String {
    format!(
        "[{:#x}, {:#x}, {:#x}, {:#x}]",
        slot.0[0], slot.0[1], slot.0[2], slot.0[3]
    )
}

/// Fake `Rc`/`Arena` header used when wrapping an `AnySlot` into a `Deferred`
/// element outside Discord's arena allocator.
///
/// Verified against `2.0.102170` (`Drawable<Deferred>` `ElementObject` vtable
/// `0x1759_cc68`, size `0x60`, align `0x8`):
/// - `+0x00`: `drop_in_place` (`0x0b14_7b40`) — drops child `arena_ref` at `+0x38`
///   and `meta` at `+0x50`; if state tag at `+0x00` is `1..=3`, decrements `Arc`
///   at `+0x10` if non-null.
/// - `+0x08`: `size` = `0x60`
/// - `+0x10`: `align` = `0x8`
/// - `+0x18`: `as_any` (`0x0b4f_fdc0`) -> `lea rax, [rcx + 0x38]`
/// - `+0x20`: `request_layout` (`0x0b4f_fde0 -> 0x0b33_6d90`) -> calls `0x0cff_98a0`
///   on `[self + 0x38]` (child `AnyElement`), transitions state tag `0 -> 1`.
/// - `+0x28`: `prepaint` (`0x0b4f_fe00 -> 0x0b33_7160`) -> calls `0x0cff_9900`
///   which reads child `AnyElement` (`+0x38..+0x58`) and `priority: u64` (`+0x58`)
///   and passes them to `defer_draw` (`0x0b94_1280`), transitions state tag -> `3`.
/// - `+0x30`: `paint` (`0x0b4f_fdf0 -> 0x0b33_6fc0`) -> requires state tag `3`.
/// - `+0x38`: `layout_as_root` (`0x0b4f_fdd0 -> 0x0b33_6890`).
///
/// NOTE: Previous `rva_deferred_vt = 0x1759_cc80` was off by `+0x18`, which made
/// `request_layout` (`+0x20`) jump to `layout_as_root` (`0x0b33_6890`, 4-arg)
/// and crash with `0xC0000005` reading `0x309` at `0x0cf9_bcb4`.
#[repr(C)]
struct FakeArenaHeader {
    strong: std::sync::atomic::AtomicUsize,
    weak: usize,
    active: u8,
    _pad: [u8; 7],
}

static FAKE_DEFERRED_ARENA: FakeArenaHeader = FakeArenaHeader {
    strong: std::sync::atomic::AtomicUsize::new(1 << 60),
    weak: 1,
    active: 1,
    _pad: [0; 7],
};

/// Wraps an `AnySlot` in Discord's native `gpui::elements::deferred::Deferred`
/// element with a high draw `priority` so it paints above Settings and other
/// native `Deferred` layers.
///
/// Returns `None` if `rva_deferred_vt == 0` or the input slot is invalid.
unsafe fn wrap_deferred_priority(
    base: usize,
    child: AnySlot,
    priority: u64,
) -> Option<AnySlot> {
    let vt_rva = build::current().rva_deferred_vt;
    if vt_rva == 0 || child.0[0] == 0 || child.0[1] == 0 || child.0[2] == 0 {
        return None;
    }
    let vt_ptr = base + vt_rva;
    let fake_arena = (&raw const FAKE_DEFERRED_ARENA) as usize;
    let layout = std::alloc::Layout::from_size_align(0x60, 8).ok()?;
    let ptr = std::alloc::alloc_zeroed(layout);
    if ptr.is_null() {
        return None;
    }
    // Offset `0x00..0x38`: zeroed `DrawableState` (`tag = 0`, `Arc = null`).
    // Offset `0x38..0x58`: inner child `AnyElement` (`arena_ref, data, vtable, meta`).
    std::ptr::write_unaligned(ptr.add(0x38) as *mut AnySlot, child);
    // Offset `0x58..0x60`: `priority: u64` passed as 5th arg to `defer_draw`.
    std::ptr::write_unaligned(ptr.add(0x58) as *mut u64, priority);
    // Return outer `AnySlot` using `FAKE_DEFERRED_ARENA` (non-null, `active = 1`).
    Some(AnySlot([fake_arena, ptr as usize, vt_ptr, 0]))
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
    // Register the `Root` render context (called with `r9 = cx: &mut App` and
    // `a1 = closure` where `*(a1 + 8)` is `&Entity<Root>`).
    //
    // `layer_host_render` (`0x0894_7000`) receives `cx` as `&mut gpui::App` directly,
    // NOT `&mut gpui::Context<Root>`. So `cx + 0` / `cx + 8` do NOT hold `(app, entity)`.
    // Instead:
    // - `app` = `cx`
    // - `entity` = `**(a1 + 8)` (`EntityId` = `(index: u32, version: u32)` at offset 0 of `Entity<Root>`).
        if cx != 0 {
            let entity_ptr = read_word(a1 + 8).unwrap_or(0);
            let entity_id = if entity_ptr != 0 {
                read_word(entity_ptr).unwrap_or(0)
            } else {
                0
            };
            if hit <= 3 {
                crate::abi_log(format!(
                    "[overlay] root_render #{hit} app={cx:#x} a1+8={entity_ptr:#x} entity_id={entity_id:#x} (idx={} ver={})",
                    entity_id as u32,
                    (entity_id >> 32) as u32
                ));
            }
            record_root_app_entity(base, cx, entity_id);
            if (entity_id >> 32) == 0 {
                record_root_redraw_context(base, cx);
            }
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

        // Only wrap when a modal, raw viewer, or active toast is present so idle frames have zero overhead.
        let top_modal = pv_core::get_top_modal();
        let has_toasts = super::notifications::has_active_toasts();
        let has_view_raw = super::view_raw_ui::is_open();
        if top_modal.is_none() && !has_toasts && !has_view_raw {
            return;
        }
        if !is_writable(sret, std::mem::size_of::<AnySlot>()) || !holds_element(sret) {
            return;
        }
        let b = Builders::from_base(base);
        let mut overlay_children: Vec<AnySlot> = Vec::new();
        let orig_elem = std::ptr::read_unaligned(sret as *const AnySlot);
        overlay_children.push(orig_elem);

        if has_toasts {
            if let Some(toast_overlay) = super::notifications::build_toast_layer(&b) {
                let toast_layer = wrap_deferred_priority(base, toast_overlay, 999_900);
                overlay_children.push(toast_layer.unwrap_or(toast_overlay));
            }
        }
        if has_view_raw {
            if let Some(raw_overlay) = super::view_raw_ui::build_layer(&b) {
                let raw_layer = wrap_deferred_priority(base, raw_overlay, 1_000_010);
                overlay_children.push(raw_layer.unwrap_or(raw_overlay));
            }
        }

        let mut mounted_modal = false;
        let mut used_deferred = false;
        let mut modal_id = String::new();
        if let Some(ref m) = top_modal {
            modal_id = m.id.clone();
            let modal_title = m.title.clone();
            let n_seen = MODAL_PAINTS.load(Ordering::Relaxed);
            if n_seen < 10 {
                crate::abi_log(format!(
                    "[overlay] active modal id={modal_id} title={modal_title:?} hit=#{hit} sret={sret:#x} cx={cx:#x}"
                ));
            }
            pv_log!(
                LogCategory::Modal,
                LogLevel::Debug,
                "pv-loader/overlay",
                "render frame has active modal id={modal_id} title={modal_title:?}"
            );
            if let Some(modal_overlay) = super::modal::build_modal_layer(&b) {
                let modal_layer = wrap_deferred_priority(base, modal_overlay, 1_000_000);
                used_deferred = modal_layer.is_some();
                overlay_children.push(modal_layer.unwrap_or(modal_overlay));
                mounted_modal = true;
            } else {
                crate::abi_log("[overlay] SKIP modal: build_modal_layer returned None".to_string());
                pv_log!(
                    LogCategory::Modal,
                    LogLevel::Warn,
                    "pv-loader/overlay",
                    "build_modal_layer returned None"
                );
            }
        }

        if overlay_children.len() == 1 {
            return;
        }
        let mut stack_st = Style::column();
        stack_st.width = Some(Length::Fraction(1.0));
        stack_st.height = Some(Length::Fraction(1.0));
        stack_st.min_height = Some(Length::Px(0.0));
        stack_st.grow = Some(1.0);
        stack_st.shrink = Some(1.0);
        let wrapped = b.div_box(Some(true), Some(&stack_st), None, overlay_children);
        if holds_element((&raw const wrapped) as usize) {
            std::ptr::write_unaligned(sret as *mut AnySlot, wrapped);
            if mounted_modal {
                let n = MODAL_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
                if n <= 10 {
                    crate::abi_log(format!(
                        "[overlay] mounted global modal layer (#{n}) id={modal_id} deferred={used_deferred} deferred_vt={:#x} orig={} wrapped={}",
                        build::current().rva_deferred_vt,
                        format_any_slot(&orig_elem),
                        format_any_slot(&wrapped),
                    ));
                }
                pv_log!(
                    LogCategory::Modal,
                    LogLevel::Debug,
                    "pv-loader/overlay",
                    "mounted global modal layer frame=#{n} sret={sret:#x}"
                );
            }
        } else {
            crate::abi_log(format!(
                "[overlay] ERROR wrapped element failed holds_element wrapped={}",
                format_any_slot(&wrapped)
            ));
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

fn on_modal_changed(reason: &str) {
    crate::abi_log(format!(
        "[overlay] modal_changed {reason} has_redraw_ctx={} overlay_installed={} root_hits={}",
        super::gpui::has_redraw_context(),
        is_installed(),
        HOOK_HITS.load(Ordering::Relaxed)
    ));
    super::gpui::notify_redraw();
}

pub fn install(base: usize) -> Result<(), String> {
    let prof = build::current();
    if prof.rva_layer_host_render == 0 {
        return Err("layer_host_render: unavailable on this build".into());
    }
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    // Register the host callback so `show_message_box` / `open_modal` always trigger
    // an immediate redraw, even when called while Settings is closed.
    crate::abi_log(format!(
        "[overlay] modal_change_hook registered (rva_deferred_vt={:#x})",
        prof.rva_deferred_vt
    ));
    pv_core::set_modal_change_hook(on_modal_changed);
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
