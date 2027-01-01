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
const CHROME_EXPECTED_PROLOGUE: [u8; 19] = [
    0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xa8,
    0x04, 0x00, 0x00,
];

type RootRenderFn = unsafe extern "C" fn(usize, usize, usize, usize) -> usize;

static BASE_ADDR: AtomicU64 = AtomicU64::new(0);
static TRAMPOLINE: AtomicU64 = AtomicU64::new(0);
static INSTALLED: AtomicBool = AtomicBool::new(false);
static CHROME_TRAMPOLINE: AtomicU64 = AtomicU64::new(0);
static CHROME_INSTALLED: AtomicBool = AtomicBool::new(false);
static CHROME_HITS: AtomicU64 = AtomicU64::new(0);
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
        // NOTE: Do NOT call `flush_due_studio_live_apply()` inside `layer_host_render_detour`
        // because GPUI's `App` / `ManaTheme` globals are already borrowed during `Root::render`,
        // and mutating them via `apply_theme_now()` panics with `exit_code=0x00000065`.
        // It is flushed safely from top-level Win32 message dispatch in `win32_input.rs`.

        // Only wrap when a modal, raw viewer, or toast is present so idle frames have zero overhead.
        // NOTE: `layer_host_render` (`0x0894_7000`) returns an empty overlay host layered *above* the
        // main Discord UI, so backdrop images are mounted in `window_chrome_render_detour` instead.
        let top_modal = pv_core::get_top_modal();
        let has_media_lib = super::modal::is_media_library_modal_open();
        let has_perf_warn = super::modal::is_perf_warn_modal_open();
        let has_studio_close = super::modal::is_studio_close_modal_open();
        let has_timestamp_picker = super::modal::is_timestamp_modal_open();
        let has_toasts = super::notifications::has_active_toasts();
        let has_view_raw = super::view_raw_ui::is_open();
        if top_modal.is_none()
            && !has_media_lib
            && !has_perf_warn
            && !has_studio_close
            && !has_timestamp_picker
            && !has_toasts
            && !has_view_raw
        {
            return;
        }
        if !is_writable(sret, std::mem::size_of::<AnySlot>()) || !holds_element(sret) {
            return;
        }
        let b = Builders::from_base(base);
        let orig_elem = std::ptr::read_unaligned(sret as *const AnySlot);
        let mut overlay_children: Vec<AnySlot> = vec![orig_elem];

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
        if top_modal.is_some() || has_media_lib || has_perf_warn || has_studio_close || has_timestamp_picker {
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
            } else {
                modal_id = if has_studio_close {
                    "pv_studio_close".to_string()
                } else if has_perf_warn {
                    "pv_perf_warn".to_string()
                } else if has_timestamp_picker {
                    "pv_timestamp_picker".to_string()
                } else {
                    "pv_media_library".to_string()
                };
            }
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

/// Top-level window chrome render hook (`0x08da_49ed` on 2.0.101989 / 2.0.102170).
///
/// Unlike `layer_host_render` (`0x0894_7000`), which only returns an overlay host above
/// the main UI, `window_chrome_render` wraps Discord's main window content (`ChromeView`,
/// server rail, sidebar, workspace). Mounting the FrostedGlass backdrop `Img` as child 0
/// and the original element as child 1 keeps the blurred wallpaper strictly behind the
/// translucent Discord panels.
///
/// Calling convention (Windows x64): `(sret: *mut AnySlot, self, window, cx) -> sret`.
unsafe extern "C" fn window_chrome_render_detour(
    sret: usize,
    self_ptr: usize,
    window: usize,
    cx: usize,
) -> usize {
    let tramp = CHROME_TRAMPOLINE.load(Ordering::Acquire);
    let orig: RootRenderFn = std::mem::transmute(tramp);
    let ret = orig(sret, self_ptr, window, cx);

    let _ = std::panic::catch_unwind(|| {
        let hit = CHROME_HITS.fetch_add(1, Ordering::Relaxed) + 1;
        if hit <= 3 {
            crate::abi_log(format!(
                "[chrome] window_chrome_render #{hit} sret={sret:#x} ret={ret:#x} cx={cx:#x}"
            ));
        }
        let base = BASE_ADDR.load(Ordering::Relaxed) as usize;
        if base == 0 {
            return;
        }
        super::gpui::record_chrome_redraw_context(base, cx);
        if !super::pages::win32_input::has_search_wndproc_installed() {
            super::pages::win32_input::ensure_search_wndproc_installed();
        }
        let _ = hit;
        // Backdrop image is mounted in `window_root_detour` (`0x0661_bf7f`), which spans
        // the full window (titlebar, rail, sidebar, workspace, and activity wall).
        // When a theme requests `--window-padding` / `--window-roundness` (FrostedGlass),
        // apply that inner framing ONLY around `ChromeView` (below the native Win32 caption
        // buttons / titlebar) so the outer frame stays flush and buttons never float outside
        // the rounded corner.
        let cfg = crate::backdrop::active_config();
        let pad = cfg
            .as_ref()
            .map(|c| c.window_padding_px.clamp(0.0, 48.0))
            .unwrap_or(0.0);
        let round = cfg
            .as_ref()
            .map(|c| c.window_roundness_px.clamp(0.0, 28.0))
            .unwrap_or(0.0);
        let liquid_active = false;
        // NOTE: In Discord 2.0.102170, `window_chrome_render` renders ONLY the thin
        // top titlebar strip (with native caption buttons `- [] X`), NOT the main
        // workspace content below it. Wrapping it with `radius=20` / glass bevel rings
        // produces a broken rounded capsule bar across the titlebar. Skip bevel/frame
        // wrapping here until hooked onto the true workspace container inside `window_root_detour`.
        let _ = (pad, round, liquid_active);
        if false && is_writable(sret, std::mem::size_of::<AnySlot>()) && holds_element(sret) {
            let b = Builders::from_base(base);
            let content = std::ptr::read_unaligned(sret as *const AnySlot);

            let mut inner_st = Style::column();
            inner_st.width = Some(Length::Fraction(1.0));
            inner_st.height = Some(Length::Fraction(1.0));
            inner_st.min_height = Some(Length::Px(0.0));
            inner_st.grow = Some(1.0);
            inner_st.shrink = Some(1.0);
            let liquid = false;
            if round > 0.0 || liquid {
                let r = if round > 0.0 { round } else { 20.0 };
                inner_st.radius = Some(r);
                inner_st.clip = true;
                // Optical glass bevel inspired by kube.io squircle refraction & the-best-liquid-glass:
                // 1) Crisp hairline outer specular rim (high contrast against backdrop)
                // 2) Inner curved thickness ring (refracted contact shadow making the edge read thick)
                // 3) Asymmetric light-facing Fresnel top-edge sheen + cool far-side internal reflection
                // Single-pass GPUI primitives: zero per-frame shader or blur cost.
                inner_st.border = Some(if liquid {
                    (1.0, super::style::Hsla::rgba(0xffff_ff80))
                } else {
                    (1.0, super::style::Hsla::rgba(0xffff_ff22))
                });
            }
            let inner = if liquid {
                let r = if round > 0.0 { round } else { 20.0 };
                // Layer A: Outer refracted thickness ring (subtle cool-grey inner bevel shadow)
                let mut thickness_st = Style::default();
                thickness_st.inset = Some([Some(1.0), Some(1.0), Some(1.0), Some(1.0)]);
                thickness_st.radius = Some((r - 1.0).max(0.0));
                thickness_st.border = Some((2.5, super::style::Hsla::rgba(0x0b12_2046)));
                let thickness_ring = b.div_box(Some(false), Some(&thickness_st), None, Vec::new());

                // Layer B: Secondary inner crisp highlight line (Fresnel edge reflection inside bezel)
                let mut inner_rim_st = Style::default();
                inner_rim_st.inset = Some([Some(3.0), Some(3.0), Some(3.0), Some(3.0)]);
                inner_rim_st.radius = Some((r - 3.0).max(0.0));
                inner_rim_st.border = Some((1.0, super::style::Hsla::rgba(0xe8f4_ff42)));
                let inner_rim = b.div_box(Some(false), Some(&inner_rim_st), None, Vec::new());

                // Layer C: Light-facing top bevel specular hairline (fades inward from curved corners)
                let mut top_spec_st = Style::default();
                top_spec_st.inset = Some([Some(0.5), Some(r * 0.8), None, Some(r * 0.8)]);
                top_spec_st.height = Some(Length::Px(1.5));
                top_spec_st.background = Some(super::style::Hsla::rgba(0xffff_ffa8));
                let top_spec = b.div_box(Some(false), Some(&top_spec_st), None, Vec::new());

                // Layer D: Soft cool bottom internal reflection hairline
                let mut bot_spec_st = Style::default();
                bot_spec_st.inset = Some([None, Some(r * 1.0), Some(0.5), Some(r * 1.0)]);
                bot_spec_st.height = Some(Length::Px(1.0));
                bot_spec_st.background = Some(super::style::Hsla::rgba(0x9fd0_ff58));
                let bot_spec = b.div_box(Some(false), Some(&bot_spec_st), None, Vec::new());

                // Layer E: Chromatic dispersion edge fringes (LiquidLens §03 Layer 5:
                // faint cool blue on top-left and warm pink on bottom-right edge).
                let mut chroma_cool_st = Style::default();
                chroma_cool_st.inset = Some([Some(2.0), Some(r * 0.6), None, Some(2.0)]);
                chroma_cool_st.height = Some(Length::Px(1.0));
                chroma_cool_st.background = Some(super::style::Hsla::rgba(0x88cc_ff34));
                let chroma_cool = b.div_box(Some(false), Some(&chroma_cool_st), None, Vec::new());

                let mut chroma_warm_st = Style::default();
                chroma_warm_st.inset = Some([None, Some(2.0), Some(2.0), Some(r * 0.6)]);
                chroma_warm_st.height = Some(Length::Px(1.0));
                chroma_warm_st.background = Some(super::style::Hsla::rgba(0xff9a_cc2e));
                let chroma_warm = b.div_box(Some(false), Some(&chroma_warm_st), None, Vec::new());

                b.div_box(
                    Some(true),
                    Some(&inner_st),
                    None,
                    vec![
                        content,
                        thickness_ring,
                        inner_rim,
                        top_spec,
                        bot_spec,
                        chroma_cool,
                        chroma_warm,
                    ],
                )
            } else {
                b.div_box(Some(true), Some(&inner_st), None, vec![content])
            };

            let mut frame_st = Style::column();
            frame_st.width = Some(Length::Fraction(1.0));
            frame_st.height = Some(Length::Fraction(1.0));
            frame_st.min_height = Some(Length::Px(0.0));
            frame_st.grow = Some(1.0);
            frame_st.shrink = Some(1.0);
            if pad > 0.0 {
                frame_st.padding = Some([pad, pad, pad, pad]);
            }
            let framed = b.div_box(Some(true), Some(&frame_st), None, vec![inner]);
            if holds_element((&raw const framed) as usize) {
                static LOGGED_CHROME_FRAME: AtomicBool = AtomicBool::new(false);
                if !LOGGED_CHROME_FRAME.swap(true, Ordering::AcqRel) {
                    crate::abi_log(format!(
                        "[chrome] inner frame applied pad={pad} round={round}"
                    ));
                }
                std::ptr::write_unaligned(sret as *mut AnySlot, framed);
            }
        }
    });

    ret
}

const WROOT_RVA_102170: usize = 0x0661_bf7f;
const WROOT_EXPECTED_PROLOGUE: [u8; 15] = [
    0x55, 0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x38, 0x02, 0x00, 0x00,
];
const WROOT_SIG_102170: &str =
    "55 41 57 41 56 56 57 53 48 81 ec 38 02 00 00 48 8d ac 24 80 00 00 00 48 c7 85 b0 01 00 00 fe ff ff ff 4d 89 ce 4c 89 c3 48 89 d7 48 89 ce";
static WROOT_TRAMPOLINE: AtomicU64 = AtomicU64::new(0);
static WROOT_INSTALLED: AtomicBool = AtomicBool::new(false);
static WROOT_HITS: AtomicU64 = AtomicU64::new(0);
static WROOT_BACKDROP_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Returns true once `window_root_detour` has mounted the full-window
/// dark/backdrop `bg_wrap` behind Discord's main workspace.
pub(crate) fn is_wroot_backdrop_active() -> bool {
    WROOT_BACKDROP_ACTIVE.load(Ordering::Acquire)
}

unsafe extern "C" fn window_root_detour(
    sret: usize,
    app: usize,
    entity_ptr: usize,
    window: usize,
) -> usize {
    let tramp = WROOT_TRAMPOLINE.load(Ordering::Acquire);
    let orig: RootRenderFn = std::mem::transmute(tramp);
    let ret = orig(sret, app, entity_ptr, window);

    let _ = std::panic::catch_unwind(|| {
        let hit = WROOT_HITS.fetch_add(1, Ordering::Relaxed) + 1;
        let base = BASE_ADDR.load(Ordering::Relaxed) as usize;
        if base == 0 {
            return;
        }
        if !super::pages::win32_input::has_search_wndproc_installed() {
            super::pages::win32_input::ensure_search_wndproc_installed();
        }
        // Note: `window_root_render` (0x0661_bf7f) does NOT receive `(app, entity_id_ptr)`
        // in `(rdx, r8)` — `rdx` is a struct whose `[rdx+0x580]` is not `App`'s notify table,
        // and calling `rva_app_notify` with it crashes with 0xC0000005 at +0xb9293d4.
        // Do NOT call `record_wroot_app_entity(base, app, entity_ptr)` here!
        let path_opt = crate::backdrop::cached_path();
        if path_opt.is_none() && crate::backdrop::active_config().is_none() {
            WROOT_BACKDROP_ACTIVE.store(false, Ordering::Release);
            return;
        }
        if !is_writable(sret, std::mem::size_of::<AnySlot>()) || !holds_element(sret) {
            return;
        }
        let b = Builders::from_base(base);
        let mut bg_children = Vec::new();
        if let Some(ref path) = path_opt {
            let mut img_st = Style::default();
            img_st.width = Some(Length::Fraction(1.0));
            img_st.height = Some(Length::Fraction(1.0));
            if let Some(bg_img) = b.img_from_path(path, Some(&img_st), crate::backdrop::bg_fit()) {
                bg_children.push(bg_img);
            }
        }
        let mut bg_wrap_st = Style::column();
        bg_wrap_st.inset = Some([Some(0.0), Some(0.0), Some(0.0), Some(0.0)]);
        bg_wrap_st.width = Some(Length::Fraction(1.0));
        bg_wrap_st.height = Some(Length::Fraction(1.0));
        bg_wrap_st.background = Some(super::style::Hsla::rgba(0x0b0c_10ff));
        let bg_wrap = b.div_box(Some(true), Some(&bg_wrap_st), None, bg_children);
        let path = path_opt.unwrap_or_else(|| "<pending-backdrop>".to_string());

        // Keep the root wrapper flush with the OS window bounds (no outer padding/rounding)
        // so Discord's native Win32 caption buttons (`— □ ×`) and titlebar never float
        // outside a clipped inner rounded corner.
        let content = std::ptr::read_unaligned(sret as *const AnySlot);
        let cfg = crate::backdrop::active_config();
        let pad = cfg
            .as_ref()
            .map(|c| c.window_padding_px.clamp(0.0, 48.0))
            .unwrap_or(0.0);
        let round = cfg
            .as_ref()
            .map(|c| c.window_roundness_px.clamp(0.0, 28.0))
            .unwrap_or(0.0);

        // Keep `bg_wrap` as the outermost flush full-window layer (0px padding,
        // 0px radius) so `--window-padding` and `--window-roundness` never expose
        // an unrendered white OS border around the window edges.
        let inner = if pad > 0.0 || round > 0.0 {
            let mut content_st = Style::column();
            content_st.width = Some(Length::Fraction(1.0));
            content_st.height = Some(Length::Fraction(1.0));
            content_st.min_height = Some(Length::Px(0.0));
            content_st.grow = Some(1.0);
            content_st.shrink = Some(1.0);
            if round > 0.0 {
                content_st.radius = Some(round);
                content_st.clip = true;
            }
            let rounded = b.div_box(Some(true), Some(&content_st), None, vec![content]);
            if pad > 0.0 {
                let mut frame_st = Style::column();
                frame_st.width = Some(Length::Fraction(1.0));
                frame_st.height = Some(Length::Fraction(1.0));
                frame_st.min_height = Some(Length::Px(0.0));
                frame_st.grow = Some(1.0);
                frame_st.shrink = Some(1.0);
                frame_st.padding = Some([pad, pad, pad, pad]);
                b.div_box(Some(true), Some(&frame_st), None, vec![rounded])
            } else {
                rounded
            }
        } else {
            content
        };
        let mut stack_st = Style::column();
        stack_st.width = Some(Length::Fraction(1.0));
        stack_st.height = Some(Length::Fraction(1.0));
        stack_st.min_height = Some(Length::Px(0.0));
        stack_st.grow = Some(1.0);
        stack_st.shrink = Some(1.0);
        let wrapped = b.div_box(Some(true), Some(&stack_st), None, vec![bg_wrap, inner]);
        let ok_w = holds_element((&raw const wrapped) as usize);
        static LOGGED_WRAP: AtomicBool = AtomicBool::new(false);
        if !LOGGED_WRAP.swap(true, Ordering::AcqRel) {
            crate::abi_log(format!(
                "[wroot] wrap path={path} hit={hit} ok_w={ok_w} flush=true"
            ));
        }
        if ok_w {
            std::ptr::write_unaligned(sret as *mut AnySlot, wrapped);
            if !WROOT_BACKDROP_ACTIVE.swap(true, Ordering::AcqRel) {
                crate::theme_overlay::refresh_theme_overlay_from_host();
                crate::theme_overlay::mark_theme_dirty();
                let _ = crate::theme_overlay::apply_theme_now();
            }
        }
    });

    ret
}

fn install_window_root_probe(base: usize) {
    if WROOT_INSTALLED.swap(true, Ordering::AcqRel) {
        return;
    }
    let target = match crate::sigscan::resolve_hook(
        base,
        WROOT_RVA_102170,
        &WROOT_EXPECTED_PROLOGUE,
        Some(WROOT_SIG_102170),
    ) {
        Ok(addr) => {
            crate::hook_registry::record_ok(
                "window_root_render",
                WROOT_RVA_102170,
                addr.saturating_sub(base),
            );
            addr
        }
        Err(e) => {
            crate::hook_registry::record_err("window_root_render", WROOT_RVA_102170, &e);
            WROOT_INSTALLED.store(false, Ordering::Release);
            crate::abi_log(format!("[wroot] resolve failed: {e}"));
            return;
        }
    };
    let resolved_rva = target.saturating_sub(base);
    if resolved_rva != WROOT_RVA_102170 {
        crate::abi_log(format!(
            "[wroot] auto-relocated window_root_render {WROOT_RVA_102170:#x} -> {resolved_rva:#x}"
        ));
    }
    let page = match unsafe { detour::alloc_exec_page() } {
        Some(p) => p,
        None => {
            WROOT_INSTALLED.store(false, Ordering::Release);
            return;
        }
    };
    let trampoline = detour::encode_trampoline(
        &WROOT_EXPECTED_PROLOGUE,
        (target + WROOT_EXPECTED_PROLOGUE.len()) as u64,
    );
    unsafe {
        std::ptr::copy_nonoverlapping(trampoline.as_ptr(), page as *mut u8, trampoline.len());
    }
    let patch = detour::encode_abs_jmp_rax(window_root_detour as *const () as u64);
    if let Err(e) = crate::apply_patch(target, &patch) {
        WROOT_INSTALLED.store(false, Ordering::Release);
        crate::abi_log(format!("[wroot] patch failed: {e}"));
        return;
    }
    WROOT_TRAMPOLINE.store(page as usize as u64, Ordering::Release);
    crate::abi_log(format!(
        "[wroot] installed at rva={resolved_rva:#x}"
    ));
}

fn install_window_chrome(base: usize) {
    let prof = build::current();
    if prof.rva_window_chrome_render == 0 {
        return;
    }
    if CHROME_INSTALLED.swap(true, Ordering::AcqRel) {
        return;
    }
    let target = match crate::sigscan::resolve_hook(
        base,
        prof.rva_window_chrome_render,
        &CHROME_EXPECTED_PROLOGUE,
        prof.window_chrome_render_sig,
    ) {
        Ok(addr) => {
            crate::hook_registry::record_ok(
                "window_chrome_render",
                prof.rva_window_chrome_render,
                addr.saturating_sub(base),
            );
            addr
        }
        Err(e) => {
            crate::hook_registry::record_err(
                "window_chrome_render",
                prof.rva_window_chrome_render,
                &e,
            );
            CHROME_INSTALLED.store(false, Ordering::Release);
            crate::abi_log(format!("[chrome] window_chrome_render resolve failed: {e}"));
            return;
        }
    };
    let page = match unsafe { detour::alloc_exec_page() } {
        Some(p) => p,
        None => {
            CHROME_INSTALLED.store(false, Ordering::Release);
            return;
        }
    };
    let trampoline = detour::encode_trampoline(
        &CHROME_EXPECTED_PROLOGUE,
        (target + CHROME_EXPECTED_PROLOGUE.len()) as u64,
    );
    unsafe {
        std::ptr::copy_nonoverlapping(trampoline.as_ptr(), page as *mut u8, trampoline.len());
    }
    let patch = detour::encode_abs_jmp_rax(window_chrome_render_detour as *const () as u64);
    if let Err(e) = crate::apply_patch(target, &patch) {
        CHROME_INSTALLED.store(false, Ordering::Release);
        crate::abi_log(format!("[chrome] window_chrome_render patch failed: {e}"));
        return;
    }
    CHROME_TRAMPOLINE.store(page as usize as u64, Ordering::Release);
    crate::abi_log(format!(
        "[chrome] window_chrome_render installed at rva={:#x}",
        target.saturating_sub(base)
    ));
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
    install_window_chrome(base);
    install_window_root_probe(base);
    crate::video_atlas_sink::install(base);
    Ok(())
}
