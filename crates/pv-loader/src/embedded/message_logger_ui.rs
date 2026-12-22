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
use super::memory::{is_readable, is_writable};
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
/// Primary text color offsets chosen by `0x14a0a247d` (cases 0..3) and `0x14a0a9126` (incl. `0x08`, `0x34`).
const PRIMARY_COLOR_OFFSETS: &[usize] = &[
    0x04, 0x08, 0x10, 0x1c, 0x20, 0x28, 0x2c, 0x34, 0x38, 0x3c, 0x40,
];
/// Secondary/accent color offsets paired with primary colors in `0x147f7ca2e..0x147f7ca57`.
const ACCENT_COLOR_OFFSETS: &[usize] = &[0x0c, 0x18, 0x24, 0x30];

/// `DivInner.children` small-vec layout (observed in `vec_push_any` `0x0ae2_e1a0`):
/// element storage starts at `div_inner + 0xb0`, `len` lives at `+0xb8` and is only
/// meaningful when `cap >= 2`, and `cap` lives at `+0xd0`. When `cap < 2` the single
/// element is stored inline at `+0xb0..+0xd0` and is **not** dropped by writing `+0xb8`.
const CHILDREN_VEC_OFFSET: usize = 0xb0;
const CHILDREN_LEN_OFFSET: usize = 0xb8;
const CHILDREN_CAP_OFFSET: usize = 0xd0;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EditEntry {
    pub content: String,
    pub timestamp: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageMark {
    pub deleted: bool,
    pub highlight_hidden: bool,
    pub expanded: bool,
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
static MESSAGE_CONTENT_TRAMP: AtomicU64 = AtomicU64::new(0);
static MESSAGE_HEADER_TRAMP: AtomicU64 = AtomicU64::new(0);
static INNER_LAYOUT_TRAMP: AtomicU64 = AtomicU64::new(0);
static HOVER_BAR_TRAMP: AtomicU64 = AtomicU64::new(0);
static ROW_HOOK_HITS: AtomicU64 = AtomicU64::new(0);
static BODY_COLOR_HITS: AtomicU64 = AtomicU64::new(0);
static DELETED_ROW_PAINTS: AtomicU64 = AtomicU64::new(0);
static DELETED_COLOR_PAINTS: AtomicU64 = AtomicU64::new(0);
static EDITED_ROW_PAINTS: AtomicU64 = AtomicU64::new(0);
static EDIT_CLICK_MAP: OnceLock<std::sync::Mutex<HashMap<u64, u64>>> = OnceLock::new();
static EDIT_CLICK_NEXT: AtomicU64 = AtomicU64::new(0);
static HOVER_CLEAR_MAP: OnceLock<std::sync::Mutex<HashMap<u64, u64>>> = OnceLock::new();
static HOVER_CLEAR_NEXT: AtomicU64 = AtomicU64::new(0);

fn edit_click_map() -> &'static std::sync::Mutex<HashMap<u64, u64>> {
    EDIT_CLICK_MAP.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

fn hover_clear_map() -> &'static std::sync::Mutex<HashMap<u64, u64>> {
    HOVER_CLEAR_MAP.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

fn alloc_edit_click_key(msg_id: u64) -> u64 {
    let slot = EDIT_CLICK_NEXT.fetch_add(1, Ordering::Relaxed) % 64;
    let key = super::keys::KEY_ML_EDIT_HISTORY_BASE + slot;
    if let Ok(mut m) = edit_click_map().lock() {
        m.insert(key, msg_id);
    }
    key
}

fn alloc_hover_clear_key(msg_id: u64) -> u64 {
    let slot = HOVER_CLEAR_NEXT.fetch_add(1, Ordering::Relaxed) % 36;
    let key = super::keys::KEY_ML_HOVER_CLEAR_BASE + slot;
    if let Ok(mut m) = hover_clear_map().lock() {
        m.insert(key, msg_id);
    }
    key
}

pub fn is_deleted(message_id: u64) -> bool {
    lookup_mark(message_id).is_some_and(|(_, m)| m.deleted)
}

pub fn has_edits(message_id: u64) -> bool {
    lookup_mark(message_id).is_some_and(|(_, m)| !m.edit_history.is_empty())
}

pub fn has_history(message_id: u64) -> bool {
    lookup_mark(message_id).is_some_and(|(_, m)| m.deleted || !m.edit_history.is_empty())
}

pub fn handle_click_key(key: u64) -> bool {
    if (super::keys::KEY_ML_EDIT_HISTORY_BASE..super::keys::KEY_ML_EDIT_HISTORY_BASE + 64)
        .contains(&key)
    {
        let msg_id = edit_click_map()
            .lock()
            .ok()
            .and_then(|m| m.get(&key).copied())
            .unwrap_or(0);
        if msg_id != 0 {
            open_edit_history_modal(msg_id);
        }
        return true;
    }
    if (super::keys::KEY_ML_HOVER_CLEAR_BASE..super::keys::KEY_ML_HOVER_CLEAR_BASE + 36)
        .contains(&key)
    {
        let msg_id = hover_clear_map()
            .lock()
            .ok()
            .and_then(|m| m.get(&key).copied())
            .unwrap_or(0);
        if msg_id != 0 {
            if let Ok(mut hs) = crate::host_state().lock() {
                let target = pv_core::ContextMenuTarget {
                    kind: pv_core::ContextMenuKind::Message,
                    id: Some(msg_id),
                    secondary_id: None,
                };
                let _ = crate::plugin_chain().dispatch_context_menu_action(
                    &mut hs,
                    "messageLogger",
                    "ml-remove-history",
                    &target,
                );
                drain_host_ui_signals(&mut hs);
            } else {
                clear_mark(msg_id);
                super::gpui::notify_redraw();
            }
        }
        return true;
    }
    false
}

fn open_edit_history_modal(msg_id: u64) {
    let id_str = msg_id.to_string();
    let cached_msg = crate::host_state().try_lock().ok().and_then(|hs| {
        hs.kv
            .get("messageLogger")
            .and_then(|map| {
                map.iter()
                    .filter(|(k, _)| k.starts_with("msg:"))
                    .map(|(_, v)| v)
                    .find(|v| v.get("id").and_then(serde_json::Value::as_str) == Some(id_str.as_str()))
            })
            .cloned()
    });
    let modal_msg = cached_msg.unwrap_or_else(|| {
        let history: Vec<serde_json::Value> = lookup_mark(msg_id)
            .map(|(_, m)| {
                m.edit_history
                    .iter()
                    .map(|e| {
                        serde_json::json!({
                            "content": e.content,
                            "timestamp": e.timestamp,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        serde_json::json!({
            "id": id_str,
            "content": "",
            "timestamp": "",
            "edited_timestamp": "",
            "editHistory": history,
        })
    });
    pv_core::open_modal(pv_plugins::message_logger::build_history_modal(&modal_msg), None);
    super::gpui::notify_redraw();
}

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

/// Toggles the deleted highlight (red text / red overlay) for a single message,
/// matching upstream Vencord's `Toggle Deleted Highlight` context menu action.
pub fn toggle_deleted_highlight(message_id: u64) -> Option<bool> {
    if message_id == 0 {
        return None;
    }
    let hidden = {
        let mut s = state().write().ok()?;
        let entry = s.marks.get_mut(&message_id)?;
        entry.highlight_hidden = !entry.highlight_hidden;
        entry.highlight_hidden
    };
    super::gpui::notify_redraw();
    Some(hidden)
}

/// Toggles whether a collapsed deleted message row is expanded.
pub fn toggle_deleted_expanded(message_id: u64) -> Option<bool> {
    if message_id == 0 {
        return None;
    }
    let expanded = {
        let mut s = state().write().ok()?;
        let entry = s.marks.get_mut(&message_id)?;
        entry.expanded = !entry.expanded;
        entry.expanded
    };
    super::gpui::notify_redraw();
    Some(expanded)
}

/// Drains pending MessageLogger UI sync signals emitted by `pv-plugins`
/// (`_pv_ml_clear_all`, `_pv_ml_clear_ids`, `_pv_ml_toggle_id`) and triggers redraw.
pub fn drain_host_ui_signals(hs: &mut pv_core::HostState) {
    let mut dirty = false;
    if let Some(ml_kv) = hs.kv.get_mut("messageLogger") {
        if ml_kv
            .remove("_pv_ml_clear_all")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            clear_all_marks();
            dirty = true;
        }
        if let Some(ids) = ml_kv
            .remove("_pv_ml_clear_ids")
            .and_then(|v| v.as_array().cloned())
        {
            for id_val in ids {
                if let Some(id) = id_val.as_u64() {
                    clear_mark(id);
                    dirty = true;
                }
            }
        }
        if let Some(id) = ml_kv.remove("_pv_ml_toggle_id").and_then(|v| v.as_u64()) {
            let _ = toggle_deleted_highlight(id);
            dirty = true;
        }
    }
    if dirty {
        super::gpui::notify_redraw();
    }
}

static LAST_HOVERED_MSG_ID: AtomicU64 = AtomicU64::new(0);

pub fn last_hovered_message_id() -> u64 {
    LAST_HOVERED_MSG_ID.load(Ordering::Acquire)
}

unsafe fn read_msg_id_at(ptr: usize, offset: usize) -> u64 {
    if ptr < 0x10000 || offset == 0 || !is_readable(ptr + offset, 8) {
        return 0;
    }
    std::ptr::read_unaligned((ptr + offset) as *const u64)
}

unsafe fn build_inline_edits_column(
    b: &Builders,
    msg_id: u64,
    mark: &MessageMark,
    use_overlay: bool,
) -> AnySlot {
    let edit_color = if mark.deleted && !mark.highlight_hidden && !use_overlay {
        Hsla::rgb(DELETED_TEXT_RGB, 0.78)
    } else {
        Hsla::rgb(EDITED_HISTORY_RGB, EDITED_HISTORY_ALPHA)
    };
    let tag_color = if mark.deleted && !mark.highlight_hidden && !use_overlay {
        Hsla::rgb(DELETED_TEXT_RGB, 0.62)
    } else {
        Hsla::rgb(EDITED_HISTORY_RGB, 0.50)
    };

    let mut lines: Vec<AnySlot> = Vec::with_capacity(mark.edit_history.len());
    for edit in &mark.edit_history {
        let mut line_st = Style::row();
        line_st.align = Some(style::ALIGN_CENTER);
        line_st.gap = Some(4.0);
        line_st.width = Some(style::Length::Fraction(1.0));
        line_st.padding = Some([1.0, 0.0, 1.0, 0.0]);

        let content_txt = build_text(b, &edit.content, edit_color, 14.0);
        let edited_tag = build_text(b, "(已編輯)", tag_color, 11.5);
        let click_key = alloc_edit_click_key(msg_id);
        lines.push(b.div_box(
            Some(false),
            Some(&line_st),
            Some((click_key, "ml_inline_edit")),
            vec![content_txt, edited_tag],
        ));
    }

    let mut col_st = Style::column();
    col_st.width = Some(style::Length::Fraction(1.0));
    col_st.padding = Some([0.0, 0.0, 2.0, 0.0]);
    b.div_box(Some(true), Some(&col_st), None, lines)
}

unsafe fn build_hover_clear_button(b: &Builders, msg_id: u64) -> AnySlot {
    let mut btn_st = Style::row();
    btn_st.align = Some(style::ALIGN_CENTER);
    btn_st.padding = Some([3.0, 8.0, 3.0, 8.0]);
    btn_st.radius = Some(4.0);
    btn_st.background = Some(Hsla::rgb(0x2B2D31, 0.96));
    btn_st.border = Some((1.0, Hsla::rgb(DELETED_TEXT_RGB, 0.45)));
    let label = build_text(b, "Clear history", Hsla::rgb(DELETED_TEXT_RGB, 0.98), 12.0);
    let click_key = alloc_hover_clear_key(msg_id);
    b.div_box(
        Some(false),
        Some(&btn_st),
        Some((click_key, "ml_hover_clear")),
        vec![label],
    )
}

type MessageContentFn = unsafe extern "C" fn(
    usize,
    usize,
    f32,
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

#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn message_content_detour(
    msg_ptr: usize,
    ctx_ptr: usize,
    a3: f32,
    a4: usize,
    a5: usize,
    a6: usize,
    a7: usize,
    a8: usize,
    a9: usize,
    a10: usize,
    a11: usize,
    a12: usize,
    a13: usize,
    a14: usize,
) -> usize {
    let tramp = MESSAGE_CONTENT_TRAMP.load(Ordering::Acquire);
    let orig: MessageContentFn = std::mem::transmute(tramp);

    let prof = build::current();
    let msg_id = read_msg_id_at(msg_ptr, prof.message_content_msg_id_offset);
    let should_tint = lookup_mark(msg_id).is_some_and(|(cfg, mark)| {
        mark.deleted
            && !mark.highlight_hidden
            && cfg.delete_style != "overlay"
            && !cfg.collapse_deleted
    });

    if should_tint && ctx_ptr > 0x10000 && !prof.ctx_text_color_offsets.is_empty() {
        let mut saved: Vec<(usize, u32)> = Vec::with_capacity(prof.ctx_text_color_offsets.len());
        for &off in prof.ctx_text_color_offsets {
            let addr = ctx_ptr.wrapping_add(off);
            if is_writable(addr, 4) {
                let orig_col = std::ptr::read_unaligned(addr as *const u32);
                saved.push((addr, orig_col));
                let rgb = if off == 0xd54 {
                    DELETED_ACCENT_RGB
                } else {
                    DELETED_TEXT_RGB
                };
                let tinted = replace_rgb_keep_alpha(orig_col, rgb);
                std::ptr::write_unaligned(addr as *mut u32, tinted);
            }
        }
        let ret = orig(msg_ptr, ctx_ptr, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14);
        for (addr, orig_col) in &saved {
            std::ptr::write_unaligned(*addr as *mut u32, *orig_col);
        }
        let n = DELETED_COLOR_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 10 {
            let summary: Vec<String> = saved
                .iter()
                .zip(prof.ctx_text_color_offsets.iter())
                .map(|((_, c), off)| format!("{off:#x}={c:#010x}"))
                .collect();
            crate::abi_log(format!(
                "[ml-ui] tinted message_content msg_id={msg_id} orig=[{}] (#{n})",
                summary.join(",")
            ));
        }
        return ret;
    }

    orig(msg_ptr, ctx_ptr, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14)
}

type DivMutFn = unsafe extern "C" fn(usize) -> usize;
type VecPushAnyFn = unsafe extern "C" fn(usize, *const AnySlot);
type MessageInnerLayoutFn = unsafe extern "C" fn(usize, usize) -> usize;

unsafe extern "C" fn message_inner_layout_detour(sret_div: usize, args_ptr: usize) -> usize {
    let tramp = INNER_LAYOUT_TRAMP.load(Ordering::Acquire);
    let orig: MessageInnerLayoutFn = std::mem::transmute(tramp);
    let ret = orig(sret_div, args_ptr);

    let prof = build::current();
    let base = BASE_ADDR.load(Ordering::Relaxed) as usize;
    if base == 0 || prof.rva_div_mut == 0 || prof.rva_vec_push_any == 0 || !is_readable(args_ptr, 0x40) {
        return ret;
    }
    let msg_ptr = std::ptr::read_unaligned((args_ptr + 0x08) as *const usize);
    let msg_id = read_msg_id_at(msg_ptr, prof.message_content_msg_id_offset);
    let Some((cfg, mark)) = lookup_mark(msg_id) else {
        return ret;
    };
    if !cfg.inline_edits || mark.edit_history.is_empty() {
        return ret;
    }
    if !is_readable(sret_div, 8) || std::ptr::read_unaligned(sret_div as *const usize) < 0x10000 {
        return ret;
    }

    let b = Builders::from_base(base);
    let use_overlay = mark.deleted && !mark.highlight_hidden && cfg.delete_style == "overlay";
    let edits_slot = build_inline_edits_column(&b, msg_id, &mark, use_overlay);

    let div_mut: DivMutFn = std::mem::transmute(base + prof.rva_div_mut);
    let vec_push_any: VecPushAnyFn = std::mem::transmute(base + prof.rva_vec_push_any);
    let div_inner = div_mut(sret_div);
    if div_inner < 0x10000 || !is_writable(div_inner + 0xb0, 0x28) {
        return ret;
    }

    // Inline children vec: `cap` at `+0xd0` decides whether `+0xb8` is a length.
    let orig_cap = std::ptr::read_unaligned((div_inner + CHILDREN_CAP_OFFSET) as *const usize);
    let orig_len = if orig_cap >= 2 {
        std::ptr::read_unaligned((div_inner + CHILDREN_LEN_OFFSET) as *const usize)
    } else {
        // cap < 2: the element is stored inline and `+0xb8` is element data; push appends it
        // as the last child, which is already the right order (before nothing).
        0
    };
    // `vec_push_any` takes the `DivInner*` base (not `&children`), so pass `div_inner`, not `div_inner + 0xb0`.
    vec_push_any(div_inner, &edits_slot as *const AnySlot);
    let new_cap = std::ptr::read_unaligned((div_inner + CHILDREN_CAP_OFFSET) as *const usize);
    let new_ptr = std::ptr::read_unaligned((div_inner + CHILDREN_VEC_OFFSET) as *const usize);
    let new_len = if new_cap >= 2 {
        std::ptr::read_unaligned((div_inner + CHILDREN_LEN_OFFSET) as *const usize)
    } else {
        0
    };
    if orig_cap >= 2
        && new_cap >= 2
        && new_len == orig_len + 1
        && orig_len >= 1
        && new_ptr > 0x10000
        && is_writable(new_ptr, new_len * 32)
    {
        // Place inline edits immediately before the final child (`content`), i.e. below `header`.
        let insert_idx = orig_len - 1;
        let last_ptr = (new_ptr + orig_len * 32) as *const AnySlot;
        let target_ptr = (new_ptr + insert_idx * 32) as *mut AnySlot;
        let pushed_slot = std::ptr::read_unaligned(last_ptr);
        let content_slot = std::ptr::read_unaligned(target_ptr);
        std::ptr::write_unaligned(target_ptr, pushed_slot);
        std::ptr::write_unaligned((new_ptr + orig_len * 32) as *mut AnySlot, content_slot);
        let n = EDITED_ROW_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 10 {
            crate::abi_log(format!(
                "[ml-ui] inserted inline edits msg_id={msg_id} versions={} insert_idx={insert_idx}/{new_len} (#{n})",
                mark.edit_history.len()
            ));
        }
    } else if orig_cap < 2
        && new_cap >= 2
        && new_len == 2
        && new_ptr > 0x10000
        && is_writable(new_ptr, new_len * 32)
    {
        // Grew from a single inline child (`[child]` -> `[child, edits]`): put edits first.
        let first_ptr = new_ptr as *mut AnySlot;
        let last_ptr = (new_ptr + 32) as *mut AnySlot;
        let child_slot = std::ptr::read_unaligned(first_ptr);
        let edits_slot_copy = std::ptr::read_unaligned(last_ptr);
        std::ptr::write_unaligned(first_ptr, edits_slot_copy);
        std::ptr::write_unaligned(last_ptr, child_slot);
        let n = EDITED_ROW_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 10 {
            crate::abi_log(format!(
                "[ml-ui] inserted inline edits msg_id={msg_id} versions={} insert_idx=0/{new_len} (#{n})",
                mark.edit_history.len()
            ));
        }
    }

    ret
}

type HoverBar2Fn = unsafe extern "C" fn(usize, usize) -> usize;

unsafe extern "C" fn hover_bar_detour(sret_div: usize, args_ptr: usize) -> usize {
    let tramp = HOVER_BAR_TRAMP.load(Ordering::Acquire);
    let orig: HoverBar2Fn = std::mem::transmute(tramp);

    let prof = build::current();
    let msg_id = if is_readable(args_ptr, 0x30) {
        let flag_ptr = std::ptr::read_unaligned(args_ptr as *const usize);
        let msg_ptr = std::ptr::read_unaligned((args_ptr + 0x28) as *const usize);
        let mid = read_msg_id_at(msg_ptr, prof.message_content_msg_id_offset);
        if mid != 0 && flag_ptr > 0x10000 && is_readable(flag_ptr, 1) && *(flag_ptr as *const u8) == 1 {
            LAST_HOVERED_MSG_ID.store(mid, Ordering::Release);
        }
        mid
    } else {
        0
    };

    let ret = orig(sret_div, args_ptr);

    let base = BASE_ADDR.load(Ordering::Relaxed) as usize;
    if msg_id == 0
        || !is_deleted(msg_id)
        || base == 0
        || prof.rva_div_mut == 0
        || prof.rva_vec_push_any == 0
        || !is_readable(sret_div, 8)
    {
        return ret;
    }

    let rc_ptr = std::ptr::read_unaligned(sret_div as *const usize);
    if rc_ptr < 0x10000 {
        return ret;
    }

    let div_mut: DivMutFn = std::mem::transmute(base + prof.rva_div_mut);
    let vec_push_any: VecPushAnyFn = std::mem::transmute(base + prof.rva_vec_push_any);
    let div_inner = div_mut(sret_div);
    if div_inner < 0x10000 || !is_writable(div_inner + CHILDREN_VEC_OFFSET, 0x28) {
        return ret;
    }
    // Never write `+0xb8` when `cap < 2`: there the field is part of the inline element
    // (zeroing it corrupted the `AnyElement` and crashed later in CFG dispatch).
    let cap = std::ptr::read_unaligned((div_inner + CHILDREN_CAP_OFFSET) as *const usize);
    let b = Builders::from_base(base);
    if cap >= 2 {
        let orig_len = std::ptr::read_unaligned((div_inner + CHILDREN_LEN_OFFSET) as *const usize);
        if orig_len > 0 {
            // Hide native reaction/reply/forward/edit/more buttons on deleted messages, keeping only Clear history.
            std::ptr::write_unaligned((div_inner + CHILDREN_LEN_OFFSET) as *mut usize, 0);
        }
        let clear_btn = build_hover_clear_button(&b, msg_id);
        // `vec_push_any` expects `DivInner*` base, not `div_inner + 0xb0`.
        vec_push_any(div_inner, &clear_btn as *const AnySlot);
    } else if cap == 1 {
        // Single inline child (`cap == 1`): overwrite the inline slot in place; `len` is `cap`.
        let clear_btn = build_hover_clear_button(&b, msg_id);
        std::ptr::write_unaligned((div_inner + CHILDREN_VEC_OFFSET) as *mut AnySlot, clear_btn);
    } else {
        // No native children (`cap == 0`): push stores the button inline and sets `cap = 1`.
        let clear_btn = build_hover_clear_button(&b, msg_id);
        // `vec_push_any` expects `DivInner*` base, not `div_inner + 0xb0`.
        vec_push_any(div_inner, &clear_btn as *const AnySlot);
    }

    ret
}
fn format_short_timestamp(ts: &str) -> String {
    let trimmed = ts.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Some(t_pos) = trimmed.find('T') {
        let rest = &trimmed[t_pos + 1..];
        if rest.len() >= 5 {
            return rest[..5].to_string();
        }
    }
    trimmed.to_string()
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
        mark.deleted
            && !mark.highlight_hidden
            && cfg.delete_style != "overlay"
            && !cfg.collapse_deleted
    });

    if should_tint_text && prof.body_colors_row_colors_offset != 0 {
        let colors_ptr = ctx_ptr.wrapping_add(prof.body_colors_row_colors_offset) as *mut u8;
        if is_writable(colors_ptr as usize, ROW_COLORS_LEN) {
            let mut saved = [0u8; ROW_COLORS_LEN];
            std::ptr::copy_nonoverlapping(colors_ptr, saved.as_mut_ptr(), ROW_COLORS_LEN);
            let mut patched = saved;
            apply_deleted_text_palette(&mut patched);
            std::ptr::copy_nonoverlapping(patched.as_ptr(), colors_ptr, ROW_COLORS_LEN);
            let ret = orig(msg_ptr, ctx_ptr, a3, a4, a5, a6, a7, a8);
            std::ptr::copy_nonoverlapping(saved.as_ptr(), colors_ptr, ROW_COLORS_LEN);
            let n = DELETED_COLOR_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
            if n <= 10 {
                let sample0 = u32::from_le_bytes(saved[0x10..0x14].try_into().unwrap());
                let sample1 = u32::from_le_bytes(saved[0x18..0x1c].try_into().unwrap());
                let sample2 = u32::from_le_bytes(saved[0x04..0x08].try_into().unwrap());
                crate::abi_log(format!(
                    "[ml-ui] tinted deleted message body text msg_id={msg_id} orig=[0x04={sample2:#010x},0x10={sample0:#010x},0x18={sample1:#010x}] (#{n})"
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
    f32,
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
    let use_overlay = mark.deleted && !mark.highlight_hidden && cfg.delete_style == "overlay";
    if mark.deleted && cfg.collapse_deleted && !mark.expanded {
        return build_collapsed_deleted_row(b, use_overlay);
    }

    let show_edits = cfg.inline_edits
        && !mark.edit_history.is_empty()
        && build::current().rva_message_inner_layout == 0;
    if !use_overlay && !show_edits {
        return orig_elem;
    }

    let mut children: Vec<AnySlot> = Vec::with_capacity(mark.edit_history.len() + 1);
    if show_edits {
        let edit_color = if mark.deleted && !mark.highlight_hidden && !use_overlay {
            Hsla::rgb(DELETED_TEXT_RGB, 0.72)
        } else {
            Hsla::rgb(EDITED_HISTORY_RGB, EDITED_HISTORY_ALPHA)
        };
        for edit in &mark.edit_history {
            let mut line_st = Style::row();
            line_st.width = Some(style::Length::Fraction(1.0));
            line_st.padding = Some([1.0, 16.0, 1.0, 72.0]);
            let label = format!("{} (已編輯)", edit.content);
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
    a6: f32,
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
        let inline_handled_by_inner = prof.rva_message_inner_layout != 0;
        let needs_wrap = (mark.deleted
            && ((cfg.delete_style == "overlay" && !mark.highlight_hidden)
                || (cfg.collapse_deleted && !mark.expanded)))
            || (!inline_handled_by_inner && cfg.inline_edits && !mark.edit_history.is_empty());
        if base != 0 && needs_wrap && is_writable(sret, std::mem::size_of::<AnySlot>()) {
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

    if prof.rva_message_content != 0 {
        match install_single_detour(
            base,
            prof.rva_message_content,
            prof.message_content_prologue,
            None,
            message_content_detour as *const () as usize,
            "message_content",
        ) {
            Ok((resolved_rva, tramp)) => {
                MESSAGE_CONTENT_TRAMP.store(tramp, Ordering::Release);
                installed.push(format!("message_content={resolved_rva:#x}"));
            }
            Err(e) => errors.push(e),
        }
    }

    if prof.rva_message_inner_layout != 0 {
        match install_single_detour(
            base,
            prof.rva_message_inner_layout,
            prof.message_inner_layout_prologue,
            None,
            message_inner_layout_detour as *const () as usize,
            "message_inner_layout",
        ) {
            Ok((resolved_rva, tramp)) => {
                INNER_LAYOUT_TRAMP.store(tramp, Ordering::Release);
                installed.push(format!("message_inner_layout={resolved_rva:#x}"));
            }
            Err(e) => errors.push(e),
        }
    }

    if prof.rva_hover_bar_2 != 0 {
        match install_single_detour(
            base,
            prof.rva_hover_bar_2,
            prof.hover_bar_2_prologue,
            None,
            hover_bar_detour as *const () as usize,
            "hover_bar_2",
        ) {
            Ok((resolved_rva, tramp)) => {
                HOVER_BAR_TRAMP.store(tramp, Ordering::Release);
                installed.push(format!("hover_bar_2={resolved_rva:#x}"));
            }
            Err(e) => errors.push(e),
        }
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

    #[test]
    fn toggle_highlight_expand_and_drain_signals() {
        let id = 223456789012345678u64;
        clear_mark(id);
        mark_deleted(id);

        assert_eq!(toggle_deleted_highlight(id), Some(true));
        let (_, m) = lookup_mark(id).expect("mark should still exist");
        assert!(m.highlight_hidden);
        assert_eq!(toggle_deleted_highlight(id), Some(false));

        assert_eq!(toggle_deleted_expanded(id), Some(true));
        let (_, m) = lookup_mark(id).expect("mark should still exist");
        assert!(m.expanded);

        let mut hs = pv_core::HostState::new(pv_core::Config::default());
        hs.kv
            .entry("messageLogger".to_string())
            .or_default()
            .insert("_pv_ml_toggle_id".to_string(), serde_json::json!(id));
        drain_host_ui_signals(&mut hs);
        assert!(lookup_mark(id).unwrap().1.highlight_hidden);

        hs.kv
            .entry("messageLogger".to_string())
            .or_default()
            .insert("_pv_ml_clear_ids".to_string(), serde_json::json!([id]));
        drain_host_ui_signals(&mut hs);
        assert!(lookup_mark(id).is_none());

        assert_eq!(format_short_timestamp("2026-12-22T14:35:09Z"), "14:35");
        assert_eq!(format_short_timestamp(""), "");
    }
}
