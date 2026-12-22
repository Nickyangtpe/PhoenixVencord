//! Native GPUI UI hooks for Vencord-faithful `MessageLogger` rendering on Discord Phoenix.
//!
//! Matches upstream Vencord (`../Vencord/src/plugins/messageLogger/`):
//! - `deleteStyleText.css`:
//!   - `--text-default`, `--text-muted`, `--interactive-icon-default`: `#f04747` (`0xF047_47FF`)
//!   - `--embed-title`, `--text-link`, `--text-strong`: `#be3535` (`0xBE35_35FF`)
//!   Implemented by temporarily replacing the message's `row_colors` (`[rdx + 0x170]`,
//!   0x48 bytes) inside `body_colors.build` (`0x07f7_c7cd` on 2.0.101989), then restoring
//!   the original buffer immediately after return.
//! - `deleteStyleOverlay.css`:
//!   - `background-color: hsl(var(--red-430-hsl, 0 85% 61%) / 15%)` (`#f04747` @ 15% alpha)
//!   Implemented by wrapping the `AnyElement` returned by `message_row.render`
//!   (`0x0df3_1426` on 2.0.101989) in a full-width GPUI `Div` with that background.
//! - `inlineEdits` (`index.tsx:299-323`, `messageLogger.css:32-38`):
//!   Renders each previous version in `editHistory` above the message row as a faded/muted
//!   line ending with ` (edited)`.
//! - `collapseDeleted` (`index.tsx:632-654`):
//!   Replaces a deleted message row with a compact single-line `"1 deleted message"` bar.

use super::gpui::{AnySlot, Builders, SharedString};
use super::memory::is_readable;
use super::style::{self, Hsla, Style};
use crate::{build, detour};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{OnceLock, RwLock};

/// Upstream Vencord `--status-danger` (`#f04747`).
const DELETED_TEXT_RGB: u32 = 0xF04747;
/// Upstream Vencord `--red-460` (`#be3535`) for links/titles/strong text.
const DELETED_ACCENT_RGB: u32 = 0xBE3535;
/// Upstream Vencord `deleteStyleOverlay.css`: `hsl(0 85% 61% / 15%)`.
const DELETED_OVERLAY_ALPHA: f32 = 0.15;
/// Muted text colour for inline edit history lines (upstream `.messagelogger-edited`).
const EDITED_HISTORY_RGB: u32 = 0xB5BAC1;
const EDITED_HISTORY_ALPHA: f32 = 0.65;

/// Observed `u32` RGBA (`0xRRGGBBAA`) color slots inside `row_colors` (`0x48` bytes
/// at `[rdx + 0x170]` in `body_colors.build` on 2.0.101989).
const ROW_COLORS_LEN: usize = 0x48;
/// Primary text color offsets chosen by `0x14a0a247d` (cases 0..3) and `0x14a0a9126`.
const PRIMARY_COLOR_OFFSETS: &[usize] = &[0x04, 0x10, 0x1c, 0x20, 0x28, 0x2c, 0x38, 0x3c, 0x40];
/// Secondary/accent color offsets paired with primary colors in `0x147f7ca2e..0x147f7ca57`.
const ACCENT_COLOR_OFFSETS: &[usize] = &[0x0c, 0x18, 0x24, 0x30];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EditEntry {
    pub content: String,
    pub timestamp: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageMark {
    pub deleted: bool,
    pub edit_history: Vec<EditEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoggerUiConfig {
    pub enabled: bool,
    /// `"text"` (upstream default) or `"overlay"`.
    pub delete_style: String,
    pub collapse_deleted: bool,
    pub inline_edits: bool,
}

impl Default for LoggerUiConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            delete_style: "text".to_string(),
            collapse_deleted: false,
            inline_edits: true,
        }
    }
}

struct SharedState {
    config: LoggerUiConfig,
    marks: HashMap<u64, MessageMark>,
}

impl Default for SharedState {
    fn default() -> Self {
        Self {
            config: LoggerUiConfig::default(),
            marks: HashMap::new(),
        }
    }
}

fn state() -> &'static RwLock<SharedState> {
    static STATE: OnceLock<RwLock<SharedState>> = OnceLock::new();
    STATE.get_or_init(|| RwLock::new(SharedState::default()))
}

static BASE_ADDR: AtomicU64 = AtomicU64::new(0);
static BODY_COLORS_TRAMP: AtomicU64 = AtomicU64::new(0);
static ROW_RENDER_TRAMP: AtomicU64 = AtomicU64::new(0);
static ROW_HOOK_HITS: AtomicU64 = AtomicU64::new(0);
static BODY_COLOR_HITS: AtomicU64 = AtomicU64::new(0);
static DELETED_ROW_PAINTS: AtomicU64 = AtomicU64::new(0);
static DELETED_COLOR_PAINTS: AtomicU64 = AtomicU64::new(0);
static EDITED_ROW_PAINTS: AtomicU64 = AtomicU64::new(0);

/// Returns whether the native `message_row.render` / `body_colors.build` hooks are active.
pub fn is_native_ui_installed() -> bool {
    ROW_RENDER_TRAMP.load(Ordering::Acquire) != 0
        || BODY_COLORS_TRAMP.load(Ordering::Acquire) != 0
}

pub fn sync_config_from_host(cfg: &pv_core::config::Config) {
    if let Some(ml) = cfg.plugins.get("messageLogger") {
        let delete_style = ml
            .settings
            .get("deleteStyle")
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("text")
            .to_string();
        let collapse_deleted = ml
            .settings
            .get("collapseDeleted")
            .and_then(|x| x.as_bool())
            .unwrap_or(false);
        let inline_edits = ml
            .settings
            .get("inlineEdits")
            .and_then(|x| x.as_bool())
            .unwrap_or(true);
        sync_config(LoggerUiConfig {
            enabled: ml.enabled,
            delete_style,
            collapse_deleted,
            inline_edits,
        });
    } else {
        sync_config(LoggerUiConfig {
            enabled: false,
            ..LoggerUiConfig::default()
        });
    }
}

pub fn sync_config(cfg: LoggerUiConfig) {
    if let Ok(mut s) = state().write() {
        s.config = cfg;
    }
}

pub fn mark_deleted(message_id: u64) {
    if message_id == 0 {
        return;
    }
    if let Ok(mut s) = state().write() {
        let entry = s.marks.entry(message_id).or_default();
        entry.deleted = true;
    }
}

pub fn set_edit_history(message_id: u64, edits: Vec<EditEntry>) {
    if message_id == 0 {
        return;
    }
    if let Ok(mut s) = state().write() {
        let entry = s.marks.entry(message_id).or_default();
        entry.edit_history = edits;
    }
}

pub fn clear_mark(message_id: u64) {
    if let Ok(mut s) = state().write() {
        s.marks.remove(&message_id);
    }
}

pub fn clear_all_marks() {
    if let Ok(mut s) = state().write() {
        s.marks.clear();
    }
}

pub fn get_stats() -> (u64, u64, u64, u64, u64) {
    (
        ROW_HOOK_HITS.load(Ordering::Relaxed),
        BODY_COLOR_HITS.load(Ordering::Relaxed),
        DELETED_ROW_PAINTS.load(Ordering::Relaxed),
        DELETED_COLOR_PAINTS.load(Ordering::Relaxed),
        EDITED_ROW_PAINTS.load(Ordering::Relaxed),
    )
}

fn lookup_mark(message_id: u64) -> Option<(LoggerUiConfig, MessageMark)> {
    if message_id == 0 {
        return None;
    }
    let s = state().read().ok()?;
    if !s.config.enabled {
        return None;
    }
    let mark = s.marks.get(&message_id)?;
    if !mark.deleted && mark.edit_history.is_empty() {
        return None;
    }
    Some((s.config.clone(), mark.clone()))
}

fn replace_rgb_keep_alpha(orig_rgba: u32, rgb: u32) -> u32 {
    let alpha = orig_rgba & 0xFF;
    let effective_alpha = if alpha == 0 { 0xFF } else { alpha };
    ((rgb & 0xFF_FFFF) << 8) | effective_alpha
}

fn apply_deleted_text_palette(row_colors: &mut [u8; ROW_COLORS_LEN]) {
    for &off in PRIMARY_COLOR_OFFSETS {
        if off + 4 <= ROW_COLORS_LEN {
            let orig = u32::from_le_bytes(row_colors[off..off + 4].try_into().unwrap());
            let tinted = replace_rgb_keep_alpha(orig, DELETED_TEXT_RGB);
            row_colors[off..off + 4].copy_from_slice(&tinted.to_le_bytes());
        }
    }
    for &off in ACCENT_COLOR_OFFSETS {
        if off + 4 <= ROW_COLORS_LEN {
            let orig = u32::from_le_bytes(row_colors[off..off + 4].try_into().unwrap());
            let tinted = replace_rgb_keep_alpha(orig, DELETED_ACCENT_RGB);
            row_colors[off..off + 4].copy_from_slice(&tinted.to_le_bytes());
        }
    }
}

type BodyColorsBuildFn =
    unsafe extern "C" fn(usize, usize, u8, u32, usize, usize, usize, usize) -> usize;

unsafe extern "C" fn body_colors_detour(
    msg_ptr: usize,
    ctx_ptr: usize,
    a3: u8,
    a4: u32,
    a5: usize,
    a6: usize,
    a7: usize,
    a8: usize,
) -> usize {
    let tramp = BODY_COLORS_TRAMP.load(Ordering::Acquire);
    let orig: BodyColorsBuildFn = std::mem::transmute(tramp);
    BODY_COLOR_HITS.fetch_add(1, Ordering::Relaxed);

    let prof = build::current();
    let msg_id = if prof.body_colors_msg_id_offset != 0
        && is_readable(msg_ptr + prof.body_colors_msg_id_offset, 8)
    {
        std::ptr::read_unaligned((msg_ptr + prof.body_colors_msg_id_offset) as *const u64)
    } else {
        0
    };

    let should_tint_text = lookup_mark(msg_id).is_some_and(|(cfg, mark)| {
        mark.deleted && cfg.delete_style != "overlay" && !cfg.collapse_deleted
    });

    if should_tint_text && prof.body_colors_row_colors_offset != 0 {
        let colors_ptr = (ctx_ptr + prof.body_colors_row_colors_offset) as *mut u8;
        if is_readable(colors_ptr as usize, ROW_COLORS_LEN) {
            let mut saved = [0u8; ROW_COLORS_LEN];
            std::ptr::copy_nonoverlapping(colors_ptr, saved.as_mut_ptr(), ROW_COLORS_LEN);
            let mut patched = saved;
            apply_deleted_text_palette(&mut patched);
            std::ptr::copy_nonoverlapping(patched.as_ptr(), colors_ptr, ROW_COLORS_LEN);
            let ret = orig(msg_ptr, ctx_ptr, a3, a4, a5, a6, a7, a8);
            std::ptr::copy_nonoverlapping(saved.as_ptr(), colors_ptr, ROW_COLORS_LEN);
            let n = DELETED_COLOR_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
            if n <= 10 {
                crate::abi_log(format!(
                    "[ml-ui] tinted deleted message body text msg_id={msg_id} (#{n})"
                ));
            }
            return ret;
        }
    }

    orig(msg_ptr, ctx_ptr, a3, a4, a5, a6, a7, a8)
}

type MessageRowRenderFn = unsafe extern "C" fn(
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
) -> usize;

unsafe fn read_row_message_id(row_ptr: usize, prof: &build::BuildProfile) -> u64 {
    if prof.message_row_rc_offset == 0 || prof.message_row_msg_id_offset == 0 {
        return 0;
    }
    let rc_slot = row_ptr + prof.message_row_rc_offset;
    if !is_readable(rc_slot, 8) {
        return 0;
    }
    let rc_ptr = std::ptr::read_unaligned(rc_slot as *const usize);
    if rc_ptr < 0x10000 {
        return 0;
    }
    let id_addr = rc_ptr + prof.message_row_msg_id_offset;
    if !is_readable(id_addr, 8) {
        return 0;
    }
    std::ptr::read_unaligned(id_addr as *const u64)
}

unsafe fn build_text(b: &Builders, text: &str, color: Hsla, size: f32) -> AnySlot {
    let mut st = Style::default();
    st.text_color = Some(color);
    st.text_size = Some(size);
    let node = b.text(SharedString::from_owned(text.to_string()));
    b.div_box(Some(false), Some(&st), None, vec![node])
}

unsafe fn build_collapsed_deleted_row(b: &Builders, use_overlay: bool) -> AnySlot {
    let mut row_st = Style::row();
    row_st.align = Some(style::ALIGN_CENTER);
    row_st.width = Some(style::Length::Fraction(1.0));
    row_st.padding = Some([4.0, 16.0, 4.0, 16.0]);
    if use_overlay {
        row_st.background = Some(Hsla::rgb(DELETED_TEXT_RGB, DELETED_OVERLAY_ALPHA));
    }
    let txt = build_text(b, "1 deleted message", Hsla::rgb(DELETED_TEXT_RGB, 0.9), 13.0);
    b.div_box(Some(false), Some(&row_st), None, vec![txt])
}

unsafe fn wrap_row_element(
    b: &Builders,
    orig_elem: AnySlot,
    cfg: &LoggerUiConfig,
    mark: &MessageMark,
) -> AnySlot {
    let use_overlay = mark.deleted && cfg.delete_style == "overlay";
    if mark.deleted && cfg.collapse_deleted {
        return build_collapsed_deleted_row(b, use_overlay);
    }

    let show_edits = cfg.inline_edits && !mark.edit_history.is_empty();
    if !use_overlay && !show_edits {
        return orig_elem;
    }

    let mut children: Vec<AnySlot> = Vec::with_capacity(mark.edit_history.len() + 1);
    if show_edits {
        let edit_color = if mark.deleted && !use_overlay {
            Hsla::rgb(DELETED_TEXT_RGB, 0.72)
        } else {
            Hsla::rgb(EDITED_HISTORY_RGB, EDITED_HISTORY_ALPHA)
        };
        for edit in &mark.edit_history {
            let mut line_st = Style::row();
            line_st.width = Some(style::Length::Fraction(1.0));
            line_st.padding = Some([1.0, 16.0, 1.0, 72.0]);
            let label = format!("{} (edited)", edit.content);
            let txt = build_text(b, &label, edit_color, 14.0);
            children.push(b.div_box(Some(false), Some(&line_st), None, vec![txt]));
        }
    }
    children.push(orig_elem);

    let mut wrapper_st = Style::column();
    wrapper_st.width = Some(style::Length::Fraction(1.0));
    if use_overlay {
        wrapper_st.background = Some(Hsla::rgb(DELETED_TEXT_RGB, DELETED_OVERLAY_ALPHA));
    }
    b.div_box(Some(true), Some(&wrapper_st), None, children)
}

unsafe extern "C" fn message_row_render_detour(
    sret: usize,
    row_ptr: usize,
    a3: usize,
    a4: usize,
    a5: usize,
    a6: usize,
    a7: usize,
    a8: usize,
    a9: usize,
    a10: usize,
    a11: usize,
) -> usize {
    let tramp = ROW_RENDER_TRAMP.load(Ordering::Acquire);
    let orig: MessageRowRenderFn = std::mem::transmute(tramp);
    ROW_HOOK_HITS.fetch_add(1, Ordering::Relaxed);

    let ret = orig(sret, row_ptr, a3, a4, a5, a6, a7, a8, a9, a10, a11);

    let prof = build::current();
    let msg_id = read_row_message_id(row_ptr, prof);
    if let Some((cfg, mark)) = lookup_mark(msg_id) {
        let base = BASE_ADDR.load(Ordering::Relaxed) as usize;
        let needs_wrap = (mark.deleted && (cfg.delete_style == "overlay" || cfg.collapse_deleted))
            || (cfg.inline_edits && !mark.edit_history.is_empty());
        if base != 0 && needs_wrap && is_readable(sret, std::mem::size_of::<AnySlot>()) {
            let orig_elem = std::ptr::read_unaligned(sret as *const AnySlot);
            if super::gpui::holds_element(sret) {
                let b = Builders::from_base(base);
                let wrapped = wrap_row_element(&b, orig_elem, &cfg, &mark);
                std::ptr::write_unaligned(sret as *mut AnySlot, wrapped);
                if mark.deleted {
                    let n = DELETED_ROW_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
                    if n <= 10 {
                        crate::abi_log(format!(
                            "[ml-ui] wrapped deleted row msg_id={msg_id} style={} collapse={} (#{n})",
                            cfg.delete_style, cfg.collapse_deleted
                        ));
                    }
                }
                if cfg.inline_edits && !mark.edit_history.is_empty() {
                    let n = EDITED_ROW_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
                    if n <= 10 {
                        crate::abi_log(format!(
                            "[ml-ui] rendered inline edit history msg_id={msg_id} versions={} (#{n})",
                            mark.edit_history.len()
                        ));
                    }
                }
            }
        }
    }

    ret
}

fn install_single_detour(
    base: usize,
    rva: usize,
    expected: &[u8],
    fallback_sig: Option<&str>,
    detour_fn: usize,
    name: &str,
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
    if resolved_rva != rva {
        crate::early_log(format!(
            "message_logger_ui: auto-relocated {name} RVA {rva:#x} -> {resolved_rva:#x}"
        ));
    }
    let page = unsafe {
        detour::alloc_exec_page().ok_or_else(|| format!("{name}: VirtualAlloc failed"))?
    };
    let trampoline = detour::encode_trampoline(expected, (target + expected.len()) as u64);
    unsafe {
        std::ptr::copy_nonoverlapping(trampoline.as_ptr(), page as *mut u8, trampoline.len());
    }
    let patch = detour::encode_abs_jmp_rax(detour_fn as u64);
    crate::apply_patch(target, &patch)?;
    Ok((resolved_rva, page as usize as u64))
}

pub fn install(base: usize) -> Result<(), String> {
    let prof = build::current();
    BASE_ADDR.store(base as u64, Ordering::Relaxed);

    let mut installed = Vec::new();
    let mut errors = Vec::new();

    match install_single_detour(
        base,
        prof.rva_body_colors_build,
        prof.body_colors_build_prologue,
        prof.body_colors_build_sig,
        body_colors_detour as *const () as usize,
        "body_colors_build",
    ) {
        Ok((resolved_rva, tramp)) => {
            BODY_COLORS_TRAMP.store(tramp, Ordering::Release);
            installed.push(format!("body_colors_build={resolved_rva:#x}"));
        }
        Err(e) => errors.push(e),
    }

    match install_single_detour(
        base,
        prof.rva_message_row_render,
        prof.message_row_render_prologue,
        prof.message_row_render_sig,
        message_row_render_detour as *const () as usize,
        "message_row_render",
    ) {
        Ok((resolved_rva, tramp)) => {
            ROW_RENDER_TRAMP.store(tramp, Ordering::Release);
            installed.push(format!("message_row_render={resolved_rva:#x}"));
        }
        Err(e) => errors.push(e),
    }

    if !installed.is_empty() {
        crate::early_log(format!(
            "message_logger_ui hooks installed: {}",
            installed.join(", ")
        ));
    }
    if !errors.is_empty() {
        crate::early_log(format!(
            "message_logger_ui hook notes: {}",
            errors.join("; ")
        ));
    }
    if installed.is_empty() {
        Err(errors.join("; "))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deleted_text_palette_preserves_alpha_and_sets_upstream_red() {
        let mut buf = [0u8; ROW_COLORS_LEN];
        // Normal opaque white at +0x10 and semi-transparent gray at +0x18.
        buf[0x10..0x14].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        buf[0x18..0x1c].copy_from_slice(&0xDBDE_E180u32.to_le_bytes());
        // Zero alpha at +0x04 should become opaque red.
        buf[0x04..0x08].copy_from_slice(&0x0000_0000u32.to_le_bytes());

        apply_deleted_text_palette(&mut buf);

        assert_eq!(
            u32::from_le_bytes(buf[0x10..0x14].try_into().unwrap()),
            0xF047_47FF
        );
        assert_eq!(
            u32::from_le_bytes(buf[0x18..0x1c].try_into().unwrap()),
            0xBE35_3580
        );
        assert_eq!(
            u32::from_le_bytes(buf[0x04..0x08].try_into().unwrap()),
            0xF047_47FF
        );
    }

    #[test]
    fn mark_lifecycle_and_config_toggle() {
        let id = 123456789012345678u64;
        clear_mark(id);
        sync_config(LoggerUiConfig {
            enabled: true,
            delete_style: "text".into(),
            collapse_deleted: false,
            inline_edits: true,
        });
        assert!(lookup_mark(id).is_none());

        mark_deleted(id);
        let (cfg, mark) = lookup_mark(id).expect("deleted mark should exist");
        assert!(mark.deleted);
        assert_eq!(cfg.delete_style, "text");

        set_edit_history(
            id,
            vec![EditEntry {
                content: "old".into(),
                timestamp: "t1".into(),
            }],
        );
        let (_, mark) = lookup_mark(id).expect("edited+deleted mark should exist");
        assert_eq!(mark.edit_history.len(), 1);
        assert_eq!(mark.edit_history[0].content, "old");

        sync_config(LoggerUiConfig {
            enabled: false,
            ..cfg
        });
        assert!(lookup_mark(id).is_none());

        sync_config(LoggerUiConfig::default());
        clear_mark(id);
    }
}
