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
use pv_core::{pv_log, LogCategory, LogLevel};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};

/// Slightly muted/darker red for deleted message text (red + subtle gray, darker).
/// Requested by user on 2026-12-23: shifted from bright `#f04747` to `#b55656`.
const DELETED_TEXT_RGB: u32 = 0xB55656;
/// Darker muted-red accent for links/titles/strong text inside deleted messages.
const DELETED_ACCENT_RGB: u32 = 0x944343;
/// Muted gray text color when deleted highlight is toggled off (`#80848e`).
const DELETED_MUTED_GRAY_RGB: u32 = 0x80848E;
/// Upstream Vencord `deleteStyleOverlay.css`: `hsl(0 85% 61% / 15%)`.
const DELETED_OVERLAY_ALPHA: f32 = 0.15;
/// Muted text colour for inline edit history lines (upstream `.messagelogger-edited`).
const EDITED_HISTORY_RGB: u32 = 0xB5BAC1;
const EDITED_HISTORY_ALPHA: f32 = 0.65;

/// Observed `u32` RGBA (`0xRRGGBBAA`) color slots inside `row_colors` (`0x48` bytes
/// at `[rdx + 0x170]` in `body_colors.build` on 2.0.101989).
const ROW_COLORS_LEN: usize = 0x48;
/// Primary text color offsets in `row_colors` (`0x48` bytes at `[rdx + 0x170]`).
/// Live Build #91 dump on 2.0.101989 showed `0x00=0xefeff1ff` is the main message body text;
/// low-alpha slots (`< 0x80`) are background tints and are skipped by `apply_text_palette`.
const PRIMARY_COLOR_OFFSETS: &[usize] = &[
    0x00, 0x04, 0x08, 0x10, 0x1c, 0x20, 0x28, 0x2c, 0x34, 0x38, 0x3c, 0x40,
];
/// Secondary/accent color offsets paired with primary colors in `0x147f7ca2e..0x147f7ca57`.
/// Live Build #91 dump showed `0x14=0x798df9ff` is the link/mention accent color.
const ACCENT_COLOR_OFFSETS: &[usize] = &[0x0c, 0x14, 0x18, 0x24, 0x30];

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
    pub has_deleted_attachments: bool,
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
    /// Deleted message IDs that the user explicitly cleared via `Clear Message History`
    /// or the hover `Clear history` button. Hidden in `message_row_render_detour`.
    cleared_deleted: std::collections::HashSet<u64>,
}

impl Default for SharedState {
    fn default() -> Self {
        Self {
            config: LoggerUiConfig::default(),
            marks: HashMap::new(),
            cleared_deleted: std::collections::HashSet::new(),
        }
    }
}

fn state() -> &'static RwLock<SharedState> {
    static STATE: OnceLock<RwLock<SharedState>> = OnceLock::new();
    STATE.get_or_init(|| RwLock::new(SharedState::default()))
}

static BASE_ADDR: AtomicU64 = AtomicU64::new(0);
static BODY_COLORS_TRAMP: AtomicU64 = AtomicU64::new(0);
static COZY_APPEND_BODY_TRAMP: AtomicU64 = AtomicU64::new(0);
static ROW_RENDER_TRAMP: AtomicU64 = AtomicU64::new(0);
static MESSAGE_CONTENT_TRAMP: AtomicU64 = AtomicU64::new(0);
static MESSAGE_HEADER_TRAMP: AtomicU64 = AtomicU64::new(0);
static INNER_LAYOUT_TRAMP: AtomicU64 = AtomicU64::new(0);
static HOVER_BAR_TRAMP: AtomicU64 = AtomicU64::new(0);
static HOVER_BAR_CONTAINER_TRAMP: AtomicU64 = AtomicU64::new(0);
static ROW_HOOK_HITS: AtomicU64 = AtomicU64::new(0);
static BODY_COLOR_HITS: AtomicU64 = AtomicU64::new(0);
static COZY_APPEND_BODY_HITS: AtomicU64 = AtomicU64::new(0);
static INNER_LAYOUT_HITS: AtomicU64 = AtomicU64::new(0);
static HOVER_BAR_HITS: AtomicU64 = AtomicU64::new(0);
static HOVER_BAR_CONTAINER_HITS: AtomicU64 = AtomicU64::new(0);
static HOVER_BAR_FILTERED: AtomicU64 = AtomicU64::new(0);
static MESSAGE_CONTENT_HITS: AtomicU64 = AtomicU64::new(0);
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
    lookup_mark(message_id).is_some_and(|(_, m)| {
        m.deleted || m.has_deleted_attachments || !m.edit_history.is_empty()
    })
}

pub fn mark_deleted_attachments(message_id: u64) {
    if message_id == 0 {
        return;
    }
    if let Ok(mut s) = state().write() {
        let entry = s.marks.entry(message_id).or_default();
        entry.has_deleted_attachments = true;
    }
    pv_log!(
        LogCategory::MessageLogger,
        LogLevel::Debug,
        "pv-loader/message_logger_ui",
        "mark_deleted_attachments msg_id={message_id}"
    );
}

pub fn is_enabled() -> bool {
    state().read().ok().is_some_and(|s| s.config.enabled)
}

pub fn has_any_marks() -> bool {
    state()
        .read()
        .ok()
        .is_some_and(|s| s.config.enabled && !s.marks.is_empty())
}

pub fn is_cleared_deleted(message_id: u64) -> bool {
    if message_id == 0 {
        return false;
    }
    state()
        .read()
        .ok()
        .is_some_and(|s| s.cleared_deleted.contains(&message_id))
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
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Debug,
            "pv-loader/message_logger_ui",
            "click edit-history key={key} msg_id={msg_id}"
        );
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
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Debug,
            "pv-loader/message_logger_ui",
            "click hover-clear key={key} msg_id={msg_id}"
        );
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
    let modal_msg = cached_msg.clone().unwrap_or_else(|| {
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
    pv_log!(
        LogCategory::MessageLogger,
        LogLevel::Info,
        "pv-loader/message_logger_ui",
        "open_edit_history_modal msg_id={msg_id} source={}",
        if cached_msg.is_some() { "kv-cache" } else { "mark-fallback" }
    );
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
    let changed = state()
        .read()
        .map(|s| {
            s.config.enabled != cfg.enabled
                || s.config.delete_style != cfg.delete_style
                || s.config.collapse_deleted != cfg.collapse_deleted
                || s.config.inline_edits != cfg.inline_edits
        })
        .unwrap_or(true);
    let snap = LoggerUiConfig {
        enabled: cfg.enabled,
        delete_style: cfg.delete_style.clone(),
        collapse_deleted: cfg.collapse_deleted,
        inline_edits: cfg.inline_edits,
    };
    if let Ok(mut s) = state().write() {
        s.config = cfg;
    }
    if changed {
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Info,
            "pv-loader/message_logger_ui",
            "sync_config enabled={} delete_style={} collapse_deleted={} inline_edits={}",
            snap.enabled,
            snap.delete_style,
            snap.collapse_deleted,
            snap.inline_edits
        );
    }
}

pub fn mark_deleted(message_id: u64) {
    if message_id == 0 {
        return;
    }
    if let Ok(mut s) = state().write() {
        let entry = s.marks.entry(message_id).or_default();
        entry.deleted = true;
        s.cleared_deleted.remove(&message_id);
    }
    pv_log!(
        LogCategory::MessageLogger,
        LogLevel::Debug,
        "pv-loader/message_logger_ui",
        "mark_deleted msg_id={message_id}"
    );
    super::gpui::notify_redraw();
}

pub fn mark_deleted_batch(message_ids: &[u64]) {
    let mut marked = 0usize;
    if let Ok(mut s) = state().write() {
        for &message_id in message_ids {
            if message_id == 0 {
                continue;
            }
            let entry = s.marks.entry(message_id).or_default();
            entry.deleted = true;
            s.cleared_deleted.remove(&message_id);
            marked += 1;
        }
    }
    if marked > 0 {
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Debug,
            "pv-loader/message_logger_ui",
            "mark_deleted_batch count={marked}"
        );
        super::gpui::notify_redraw();
    }
}

pub fn set_edit_history(message_id: u64, edits: Vec<EditEntry>) {
    if message_id == 0 {
        return;
    }
    let count = edits.len();
    if let Ok(mut s) = state().write() {
        let entry = s.marks.entry(message_id).or_default();
        entry.edit_history = edits;
    }
    crate::abi_log(format!(
        "[ml-ui] set_edit_history msg_id={message_id} versions={count}"
    ));
    pv_log!(
        LogCategory::MessageLogger,
        LogLevel::Debug,
        "pv-loader/message_logger_ui",
        "set_edit_history msg_id={message_id} versions={count}"
    );
    super::gpui::notify_redraw();
}

pub fn clear_mark(message_id: u64) {
    let removed_deleted = if let Ok(mut s) = state().write() {
        if let Some(m) = s.marks.remove(&message_id) {
            if m.deleted {
                s.cleared_deleted.insert(message_id);
                true
            } else {
                false
            }
        } else {
            false
        }
    } else {
        false
    };
    pv_log!(
        LogCategory::MessageLogger,
        LogLevel::Debug,
        "pv-loader/message_logger_ui",
        "clear_mark msg_id={message_id} removed_deleted={removed_deleted}"
    );
}

pub fn clear_all_marks() {
    let cleared = if let Ok(mut s) = state().write() {
        let deleted_ids: Vec<u64> = s
            .marks
            .drain()
            .filter_map(|(id, m)| if m.deleted { Some(id) } else { None })
            .collect();
        let count = deleted_ids.len();
        for id in deleted_ids {
            s.cleared_deleted.insert(id);
        }
        count
    } else {
        0
    };
    pv_log!(
        LogCategory::MessageLogger,
        LogLevel::Info,
        "pv-loader/message_logger_ui",
        "clear_all_marks cleared_deleted={cleared}"
    );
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
    pv_log!(
        LogCategory::MessageLogger,
        LogLevel::Debug,
        "pv-loader/message_logger_ui",
        "toggle_deleted_highlight msg_id={message_id} hidden={hidden}"
    );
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
    pv_log!(
        LogCategory::MessageLogger,
        LogLevel::Debug,
        "pv-loader/message_logger_ui",
        "toggle_deleted_expanded msg_id={message_id} expanded={expanded}"
    );
    Some(expanded)
}

static PENDING_PURGE_DELETES: OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();

fn pending_purge_queue() -> &'static Mutex<VecDeque<String>> {
    PENDING_PURGE_DELETES.get_or_init(|| Mutex::new(VecDeque::new()))
}

/// Queues a synthetic `MESSAGE_DELETE` (`mlDeleted: true`, no sequence number `"s"`)
/// to be injected on the gateway thread so Discord's `MessageStore` actually removes
/// a previously intercepted deleted message and re-groups subsequent messages properly.
pub fn enqueue_purge_delete_json(json: String) {
    if let Ok(mut q) = pending_purge_queue().lock() {
        q.push_back(json);
    }
}

/// Pops one queued synthetic `MESSAGE_DELETE` JSON frame for injection on the gateway thread.
pub fn pop_pending_purge_delete_json() -> Option<String> {
    let mut q = pending_purge_queue().lock().ok()?;
    q.pop_front()
}

/// Drains pending MessageLogger UI sync signals emitted by `pv-plugins`
/// (`_pv_ml_clear_all`, `_pv_ml_clear_ids`, `_pv_ml_purge_deletes`, `_pv_ml_toggle_id`, `_pv_ml_history_fallback`)
/// and triggers redraw.
pub fn drain_host_ui_signals(hs: &mut pv_core::HostState) {
    let mut dirty = false;
    let mut history_fallback: Option<(String, String)> = None;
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
        if let Some(items) = ml_kv
            .remove("_pv_ml_purge_deletes")
            .and_then(|v| v.as_array().cloned())
        {
            for item in items {
                let ch = item.get("channel_id").and_then(|v| v.as_str()).unwrap_or("");
                let mid = item.get("id").and_then(|v| v.as_str()).unwrap_or("");
                if ch.is_empty() || mid.is_empty() {
                    continue;
                }
                let mut d = serde_json::Map::new();
                d.insert("channel_id".to_string(), serde_json::Value::String(ch.to_string()));
                d.insert("id".to_string(), serde_json::Value::String(mid.to_string()));
                if let Some(gid) = item.get("guild_id").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
                    d.insert("guild_id".to_string(), serde_json::Value::String(gid.to_string()));
                }
                d.insert("mlDeleted".to_string(), serde_json::Value::Bool(true));
                let frame = serde_json::json!({
                    "op": 0,
                    "t": "MESSAGE_DELETE",
                    "d": serde_json::Value::Object(d),
                });
                let json = frame.to_string();
                // Try instant (<1ms) native `local_delete_apply` using the
                // dereferenced heap `StoreInner*` captured from Discord's own
                // delete hook. Falls back to the async gateway `MESSAGE_DELETE`
                // queue if no valid `StoreInner*` is available yet.
                let native_purged = match (ch.parse::<u64>(), mid.parse::<u64>()) {
                    (Ok(ch_u64), Ok(mid_u64)) => {
                        crate::delete_hooks::apply_native_local_delete(ch_u64, mid_u64)
                    }
                    _ => false,
                };
                if native_purged {
                    if let Ok(mid_u64) = mid.parse::<u64>() {
                        if let Ok(mut s) = state().write() {
                            s.cleared_deleted.remove(&mid_u64);
                        }
                    }
                    crate::abi_log(format!(
                        "[ml-ui] native local_delete_apply purged ch={ch} id={mid}"
                    ));
                } else {
                    crate::abi_log(format!(
                        "[ml-ui] queued synthetic MESSAGE_DELETE purge ch={ch} id={mid}"
                    ));
                    enqueue_purge_delete_json(json);
                }
                dirty = true;
            }
        }
        if let Some(id) = ml_kv.remove("_pv_ml_toggle_id").and_then(|v| v.as_u64()) {
            let res = toggle_deleted_highlight(id);
            crate::abi_log(format!("[ml-ui] toggle_deleted_highlight id={id} -> {res:?}"));
            dirty = true;
        }
        if let Some(val) = ml_kv.remove("_pv_ml_history_fallback") {
            let title = val
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or(crate::embedded::i18n::tr_ml_edit_history_title())
                .to_string();
            let body = val
                .get("body")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            history_fallback = Some((title, body));
        }
    }
    if dirty {
        super::gpui::notify_redraw();
    }
    // When the global `layer_host_render` overlay host is installed, `modal::build_modal_layer`
    // renders directly on top of the entire Discord window, so we skip the Win32 `MessageBoxW`
    // fallback. If the overlay hook is unavailable on a build, keep the Win32 fallback so users
    // still get immediate visible feedback.
    if let Some((title, body)) = history_fallback {
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Debug,
            "pv-loader/message_logger_ui",
            "history_fallback title={title:?} body_len={} overlay_installed={}",
            body.len(),
            super::overlay_host::is_installed()
        );
        if super::overlay_host::is_installed() {
            crate::abi_log(format!(
                "[ml-ui] skipping Win32 fallback (global overlay host active) title={title}"
            ));
        } else {
            crate::abi_log(format!(
                "[ml-ui] showing history fallback dialog title={title}"
            ));
            let _ = std::thread::spawn(move || {
                super::modal::show_native_win32_messagebox(
                    &title,
                    &body,
                    super::modal::MB_OK | super::modal::MB_ICONINFORMATION,
                );
            });
        }
    }
}

static LAST_HOVERED_MSG_ID: AtomicU64 = AtomicU64::new(0);
static RIGHT_CLICK_MSG_ID: AtomicU64 = AtomicU64::new(0);
static RIGHT_CLICK_MSG_MS: AtomicU64 = AtomicU64::new(0);

pub fn last_hovered_message_id() -> u64 {
    LAST_HOVERED_MSG_ID.load(Ordering::Acquire)
}

/// Records the exact `msg_id` hit-tested at the cursor during `WM_RBUTTONDOWN`
/// so `context_menu` never picks a stale/nearby `LAST_HOVERED_MSG_ID`.
pub fn set_right_clicked_message_id(msg_id: u64) {
    RIGHT_CLICK_MSG_ID.store(msg_id, Ordering::Release);
    RIGHT_CLICK_MSG_MS.store(crate::win32::now_ms(), Ordering::Release);
    if msg_id != 0 {
        LAST_HOVERED_MSG_ID.store(msg_id, Ordering::Release);
    }
}

/// Returns the `msg_id` captured from the most recent `WM_RBUTTONDOWN` if it
/// happened within `max_age_ms`, otherwise `0`.
pub fn recent_right_clicked_message_id(max_age_ms: u64) -> u64 {
    let id = RIGHT_CLICK_MSG_ID.load(Ordering::Acquire);
    if id == 0 {
        return 0;
    }
    let ts = RIGHT_CLICK_MSG_MS.load(Ordering::Acquire);
    if crate::win32::now_ms().saturating_sub(ts) <= max_age_ms {
        id
    } else {
        0
    }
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
        if mark.deleted && !use_overlay {
            line_st.font_weight = Some(style::WEIGHT_LIGHT);
        }

        let edit_click_key = alloc_edit_click_key(msg_id);
        let content_txt = build_text(b, &edit.content, edit_color, 14.0);
        // Localized "(edited)" tag from the shared i18n module.
        let edited_tag = build_text(
            b,
            crate::embedded::i18n::tr_ml_edited_tag(),
            tag_color,
            10.5,
        );
        // Keep `content_txt` in its own container and make the `(edited)` tag clickable
        // via `KEY_ML_EDIT_HISTORY_BASE` (dispatched in `message_logger_ui::handle_click_key`).
        let clickable_tag = b.div_box(
            Some(false),
            None,
            Some((edit_click_key, "ml_inline_edit")),
            vec![edited_tag],
        );
        lines.push(b.div_box(
            Some(false),
            Some(&line_st),
            None,
            vec![content_txt, clickable_tag],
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
    btn_st.background = Some(crate::embedded::widgets::tokens::bg_card().with_alpha(0.96));
    btn_st.border = Some((1.0, Hsla::rgb(DELETED_TEXT_RGB, 0.45)));
    let label = build_text(
        b,
        crate::embedded::i18n::tr_ml_clear_history(),
        Hsla::rgb(DELETED_TEXT_RGB, 0.98),
        12.0,
    );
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
    let mc_hit = MESSAGE_CONTENT_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    if mc_hit <= 8 {
        crate::abi_log(format!(
            "[ml-ui] message_content #{mc_hit} msg_ptr={msg_ptr:#x} msg_id={msg_id}"
        ));
    }
    pv_log!(
        LogCategory::MessageLogger,
        LogLevel::Trace,
        "pv-loader/message_logger_ui",
        "message_content #{mc_hit} msg_ptr={msg_ptr:#x} msg_id={msg_id} ctx={ctx_ptr:#x}"
    );
    let tint_mode = lookup_mark(msg_id).and_then(|(cfg, mark)| {
        if mark.deleted && cfg.delete_style != "overlay" && !cfg.collapse_deleted {
            Some(if mark.highlight_hidden {
                DELETED_MUTED_GRAY_RGB
            } else {
                DELETED_TEXT_RGB
            })
        } else {
            None
        }
    });

    if let Some(base_rgb) = tint_mode {
        if ctx_ptr > 0x10000 && !prof.ctx_text_color_offsets.is_empty() {
            let is_gray = base_rgb == DELETED_MUTED_GRAY_RGB;
            let mut saved: Vec<(usize, u32)> = Vec::with_capacity(prof.ctx_text_color_offsets.len());
            for &off in prof.ctx_text_color_offsets {
                let addr = ctx_ptr.wrapping_add(off);
                if is_writable(addr, 4) {
                    let orig_col = std::ptr::read_unaligned(addr as *const u32);
                    saved.push((addr, orig_col));
                    let rgb = if off == 0xd54 && !is_gray {
                        DELETED_ACCENT_RGB
                    } else {
                        base_rgb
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
                    "[ml-ui] tinted message_content msg_id={msg_id} mode={} orig=[{}] (#{n})",
                    if is_gray { "gray" } else { "red" },
                    summary.join(",")
                ));
                pv_log!(
                    LogCategory::MessageLogger,
                    LogLevel::Debug,
                    "pv-loader/message_logger_ui",
                    "tinted message_content msg_id={msg_id} mode={} offsets={} (#{n})",
                    if is_gray { "gray" } else { "red" },
                    summary.join(",")
                );
            }
            return ret;
        }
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
    let il_hit = INNER_LAYOUT_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    if il_hit <= 8 {
        let f0 = std::ptr::read_unaligned(args_ptr as *const usize);
        let f0_byte = if f0 > 0x10000 && is_readable(f0, 1) {
            *(f0 as *const u8) as i32
        } else {
            -1
        };
        let msg_id_28 = read_msg_id_at(
            std::ptr::read_unaligned((args_ptr + 0x28) as *const usize),
            prof.message_content_msg_id_offset,
        );
        crate::abi_log(format!(
            "[ml-ui] inner_layout #{il_hit} f0_byte={f0_byte} msg_ptr+08={msg_ptr:#x} id@08={msg_id} id@28={msg_id_28}"
        ));
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Trace,
            "pv-loader/message_logger_ui",
            "inner_layout #{il_hit} f0_byte={f0_byte} msg_id={msg_id} id@28={msg_id_28}"
        );
    }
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

type HoverBarContainerFn = unsafe extern "C" fn(usize, usize, u8) -> usize;

/// Safe hover-bar button filtering on deleted messages via `hover_bar_container_2`'s
/// internal byte flags (`a1 + 100/101/102/105/50/51/129/137/52/53` verified in
/// `local/notes/decompiled_hover_bar_real.c`).
///
/// Instead of mutating the opaque return value (which corrupted `rax` and crashed in
/// `Discord-original.exe+0xac9d104` in Build #90), we temporarily zero the non-local
/// action flags before calling `orig(a1, a2, a3)` and restore them immediately after.
/// Verified action-control byte offsets inside `hover_bar_container_2`'s `a1` struct
/// (from `local/notes/decompiled_hover_btns.c` on Discord Phoenix 2.0.101989):
/// - `49`: quick-reaction emoji bar (`!= 0` shows)
/// - `100` (`sub_147E659AA`): Add Reaction (`== 1` shows)
/// - `101` (`sub_147E65ADD`): Edit (`== 1` shows)
/// - `102` (`sub_147E65C02`): Reply (`== 1` shows)
/// - `105` (`sub_147E65D42`): Forward (`== 1` shows)
/// - `50`  (`sub_147E65E82`): Create Thread (`== 1` shows)
/// - `51`  (`sub_147E65FA8`): View Thread (`== 1` shows)
/// - `129` (`sub_147E660CE`): Mark/Unmark as Official (`== 1` shows)
/// - `137` (`sub_147E7532C`): Publish/Published (`!= 2` shows! Setting `0` leaves it visible)
/// - `52`  (`sub_147E662A0`): Delete (icon 648 Trash, `== 1` shows)
/// - `53`  (`sub_147E663C5`): More (icon 423, `== 1` shows)
const HOVER_BAR_HIDE_FLAGS: &[(usize, u8)] = &[
    (49, 0),
    (50, 0),
    (51, 0),
    (52, 0),
    (53, 0),
    (100, 0),
    (101, 0),
    (102, 0),
    (105, 0),
    (129, 0),
    (137, 2),
];

/// Real Cozy-mode hover bar builder (`0x07dd_6d1f` on 2.0.101989).
/// `a1 + 0x58` (`88`) holds the hovered message's snowflake ID.
unsafe extern "C" fn hover_bar_container_detour(a1: usize, a2: usize, a3: u8) -> usize {
    let tramp = HOVER_BAR_CONTAINER_TRAMP.load(Ordering::Acquire);
    let orig: HoverBarContainerFn = std::mem::transmute(tramp);

    let msg_id = read_msg_id_at(a1, 0x58);
    let hit = HOVER_BAR_CONTAINER_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    if hit <= 10 {
        crate::abi_log(format!(
            "[ml-ui] hover_bar_container #{hit} a1={a1:#x} msg_id={msg_id} a3={a3}"
        ));
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Trace,
            "pv-loader/message_logger_ui",
            "hover_bar_container #{hit} a1={a1:#x} msg_id={msg_id} a3={a3}"
        );
    }
    if msg_id != 0 {
        LAST_HOVERED_MSG_ID.store(msg_id, Ordering::Release);
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Trace,
            "pv-loader/message_logger_ui",
            "last_hovered_msg_id updated to {msg_id}"
        );
    }

    if msg_id != 0 && is_deleted(msg_id) && a1 > 0x10000 {
        let mut saved: [(usize, u8); 11] = [(0, 0); 11];
        let mut saved_len = 0usize;
        for &(off, hide_val) in HOVER_BAR_HIDE_FLAGS {
            let addr = a1.wrapping_add(off);
            if is_writable(addr, 1) {
                let prev = std::ptr::read_unaligned(addr as *const u8);
                if prev != hide_val {
                    saved[saved_len] = (addr, prev);
                    saved_len += 1;
                    std::ptr::write_unaligned(addr as *mut u8, hide_val);
                }
            }
        }
        let ret = orig(a1, a2, a3);
        for &(addr, prev) in &saved[..saved_len] {
            std::ptr::write_unaligned(addr as *mut u8, prev);
        }
        if saved_len > 0 {
            let fhit = HOVER_BAR_FILTERED.fetch_add(1, Ordering::Relaxed) + 1;
            if fhit <= 10 {
                crate::abi_log(format!(
                    "[ml-ui] filtered {saved_len} hover bar flag(s) for deleted msg_id={msg_id} (#{fhit})"
                ));
                pv_log!(
                    LogCategory::MessageLogger,
                    LogLevel::Debug,
                    "pv-loader/message_logger_ui",
                    "filtered {saved_len} hover bar flag(s) for deleted msg_id={msg_id} (#{fhit})"
                );
            }
        }
        return ret;
    }

    orig(a1, a2, a3)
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
        let flag_byte = if flag_ptr > 0x10000 && is_readable(flag_ptr, 1) {
            *(flag_ptr as *const u8) as i32
        } else {
            -1
        };
        let hb_hit = HOVER_BAR_HITS.fetch_add(1, Ordering::Relaxed) + 1;
        if hb_hit <= 12 || (flag_byte == 1 && mid != 0) {
            if hb_hit <= 25 {
                crate::abi_log(format!(
                    "[ml-ui] hover_bar #{hb_hit} flag={flag_byte} msg_ptr={msg_ptr:#x} mid={mid}"
                ));
            }
        }
        if mid != 0 && flag_byte == 1 {
            LAST_HOVERED_MSG_ID.store(mid, Ordering::Release);
            pv_log!(
                LogCategory::MessageLogger,
                LogLevel::Trace,
                "pv-loader/message_logger_ui",
                "hover_bar msg_id={mid} flag={flag_byte} updated last_hovered"
            );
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
    // Never turn transparent/zero-alpha slots (e.g. unset backgrounds) into opaque colors.
    if alpha == 0 {
        return orig_rgba;
    }
    ((rgb & 0xFF_FFFF) << 8) | alpha
}

/// Replaces RGB channels of `row_colors` text slots while leaving transparent/low-alpha
/// background slots (such as mention/reply highlights) untouched so deleted messages
/// show tinted text rather than a solid red background.
fn apply_text_palette(row_colors: &mut [u8; ROW_COLORS_LEN], primary_rgb: u32, accent_rgb: u32) {
    // Low-alpha entries (< 0x80) in row_colors are background tints (e.g. 0x5865f229),
    // not foreground text colors.
    const MIN_TEXT_ALPHA: u32 = 0x80;
    for &off in PRIMARY_COLOR_OFFSETS {
        if off + 4 <= ROW_COLORS_LEN {
            let orig = u32::from_le_bytes(row_colors[off..off + 4].try_into().unwrap());
            if (orig & 0xFF) >= MIN_TEXT_ALPHA {
                let tinted = replace_rgb_keep_alpha(orig, primary_rgb);
                row_colors[off..off + 4].copy_from_slice(&tinted.to_le_bytes());
            }
        }
    }
    for &off in ACCENT_COLOR_OFFSETS {
        if off + 4 <= ROW_COLORS_LEN {
            let orig = u32::from_le_bytes(row_colors[off..off + 4].try_into().unwrap());
            if (orig & 0xFF) >= MIN_TEXT_ALPHA {
                let tinted = replace_rgb_keep_alpha(orig, accent_rgb);
                row_colors[off..off + 4].copy_from_slice(&tinted.to_le_bytes());
            }
        }
    }
}

fn apply_deleted_text_palette(row_colors: &mut [u8; ROW_COLORS_LEN]) {
    apply_text_palette(row_colors, DELETED_TEXT_RGB, DELETED_ACCENT_RGB);
}

fn apply_deleted_muted_palette(row_colors: &mut [u8; ROW_COLORS_LEN]) {
    apply_text_palette(row_colors, DELETED_MUTED_GRAY_RGB, DELETED_MUTED_GRAY_RGB);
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
    let b_hit = BODY_COLOR_HITS.fetch_add(1, Ordering::Relaxed) + 1;

    let prof = build::current();
    let msg_id = if prof.body_colors_msg_id_offset != 0
        && is_readable(msg_ptr + prof.body_colors_msg_id_offset, 8)
    {
        std::ptr::read_unaligned((msg_ptr + prof.body_colors_msg_id_offset) as *const u64)
    } else {
        0
    };
    if b_hit <= 5 {
        crate::abi_log(format!(
            "[ml-ui] body_colors #{b_hit} msg_ptr={msg_ptr:#x} msg_id={msg_id}"
        ));
    }

    let tint_mode = lookup_mark(msg_id).and_then(|(cfg, mark)| {
        if mark.deleted && cfg.delete_style != "overlay" && !cfg.collapse_deleted {
            Some(mark.highlight_hidden)
        } else {
            None
        }
    });

    if let Some(is_gray) = tint_mode {
        if prof.body_colors_row_colors_offset != 0 {
            let colors_ptr = ctx_ptr.wrapping_add(prof.body_colors_row_colors_offset) as *mut u8;
            if is_writable(colors_ptr as usize, ROW_COLORS_LEN) {
                let mut saved = [0u8; ROW_COLORS_LEN];
                std::ptr::copy_nonoverlapping(colors_ptr, saved.as_mut_ptr(), ROW_COLORS_LEN);
                let mut patched = saved;
                if is_gray {
                    apply_deleted_muted_palette(&mut patched);
                } else {
                    apply_deleted_text_palette(&mut patched);
                }
                std::ptr::copy_nonoverlapping(patched.as_ptr(), colors_ptr, ROW_COLORS_LEN);
                let ret = orig(msg_ptr, ctx_ptr, a3, a4, a5, a6, a7, a8);
                std::ptr::copy_nonoverlapping(saved.as_ptr(), colors_ptr, ROW_COLORS_LEN);
                let n = DELETED_COLOR_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
                if n <= 5 {
                    let mut slots = Vec::with_capacity(ROW_COLORS_LEN / 4);
                    for off in (0..ROW_COLORS_LEN).step_by(4) {
                        let v = u32::from_le_bytes(saved[off..off + 4].try_into().unwrap());
                        slots.push(format!("{off:#04x}={v:#010x}"));
                    }
                    crate::abi_log(format!(
                        "[ml-ui] row_colors dump msg_id={msg_id} mode={} (#{n}): {}",
                        if is_gray { "gray" } else { "red" },
                        slots.join(" ")
                    ));
                    pv_log!(
                        LogCategory::MessageLogger,
                        LogLevel::Debug,
                        "pv-loader/message_logger_ui",
                        "row_colors dump msg_id={msg_id} mode={} (#{n}): {}",
                        if is_gray { "gray" } else { "red" },
                        slots.join(" ")
                    );
                }
                return ret;
            }
        }
    }

    orig(msg_ptr, ctx_ptr, a3, a4, a5, a6, a7, a8)
}

/// Returns whether the native `cozy_append_body` hook is active, in which case
/// inline edit history is inserted inside Cozy's header/body column rather than
/// above the entire message row in `message_row_render_detour`.
fn inline_handled_by_cozy_append() -> bool {
    COZY_APPEND_BODY_TRAMP.load(Ordering::Acquire) != 0
}

type CozyAppendBodyFn = unsafe extern "C" fn(usize, usize) -> usize;
type ArcDivNewFn = unsafe extern "C" fn() -> usize;
type ArcDivStyleMutFn = unsafe extern "C" fn(*mut usize) -> *mut u8;
type ArcDivPushTextFn = unsafe extern "C" fn(usize, *const SharedString) -> usize;
type ArcDivPushDivFn = unsafe extern "C" fn(usize, usize) -> usize;

unsafe fn apply_arc_div_style(
    style_mut_fn: ArcDivStyleMutFn,
    arc_div: &mut usize,
    style: &Style,
) {
    let ptr = style_mut_fn(arc_div as *mut usize);
    if ptr as usize >= 0x10000 && is_writable(ptr as usize, style::SIZE) {
        let _ = style::write(ptr, style);
    }
}

unsafe fn build_arc_inline_edits_column(
    base: usize,
    prof: &build::BuildProfile,
    _msg_id: u64,
    mark: &MessageMark,
    use_overlay: bool,
) -> usize {
    let arc_div_new: ArcDivNewFn = std::mem::transmute(base + prof.rva_arc_div_new);
    let style_mut_fn: ArcDivStyleMutFn = std::mem::transmute(base + prof.rva_arc_div_style_mut);
    let push_text: ArcDivPushTextFn = std::mem::transmute(base + prof.rva_arc_div_push_text);
    let push_div: ArcDivPushDivFn = std::mem::transmute(base + prof.rva_arc_div_push_div);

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

    let mut col_div = arc_div_new();
    let mut col_st = Style::column();
    col_st.width = Some(style::Length::Fraction(1.0));
    col_st.padding = Some([0.0, 0.0, 2.0, 0.0]);
    apply_arc_div_style(style_mut_fn, &mut col_div, &col_st);

    for edit in &mark.edit_history {
        let mut line_div = arc_div_new();
        let mut line_st = Style::row();
        line_st.align = Some(style::ALIGN_CENTER);
        line_st.gap = Some(4.0);
        line_st.width = Some(style::Length::Fraction(1.0));
        line_st.padding = Some([1.0, 0.0, 1.0, 0.0]);
        if mark.deleted && !use_overlay {
            line_st.font_weight = Some(style::WEIGHT_LIGHT);
        }
        apply_arc_div_style(style_mut_fn, &mut line_div, &line_st);

        let mut content_div = arc_div_new();
        let mut content_st = Style::default();
        content_st.text_color = Some(edit_color);
        content_st.text_size = Some(14.0);
        apply_arc_div_style(style_mut_fn, &mut content_div, &content_st);
        let content_ss = SharedString::from_owned(edit.content.clone());
        content_div = push_text(content_div, &content_ss as *const SharedString);

        let mut tag_div = arc_div_new();
        let mut tag_st = Style::default();
        tag_st.text_color = Some(tag_color);
        tag_st.text_size = Some(10.5);
        apply_arc_div_style(style_mut_fn, &mut tag_div, &tag_st);
        let tag_ss = SharedString::of(crate::embedded::i18n::tr_ml_edited_tag());
        tag_div = push_text(tag_div, &tag_ss as *const SharedString);

        line_div = push_div(line_div, content_div);
        line_div = push_div(line_div, tag_div);
        col_div = push_div(col_div, line_div);
    }

    col_div
}

/// Cozy-mode body builder (`0x07eb_e770` on 2.0.101989).
/// `args_ptr + 0x00` holds `*const Message` (`msg_id` at `prof.cozy_append_body_msg_id_offset`),
/// and `col_div_ptr` (`rdx`) is `*mut ArcInner<DivInner>` which already contains any Cozy
/// header child (`0x147e4081f`) pushed before `cozy_append_body`.
/// Reading the pre-`orig` `DivInner.children` SmallVec count (`pre_len`) and rotating the
/// appended inline edits column to `insert_idx = pre_len` places it strictly below
/// username/avatar and above message body/embeds.
unsafe extern "C" fn cozy_append_body_detour(args_ptr: usize, col_div_ptr: usize) -> usize {
    let tramp = COZY_APPEND_BODY_TRAMP.load(Ordering::Acquire);
    let orig: CozyAppendBodyFn = std::mem::transmute(tramp);

    let prof = build::current();
    let base = BASE_ADDR.load(Ordering::Relaxed) as usize;
    let msg_ptr = if is_readable(args_ptr, 8) {
        std::ptr::read_unaligned(args_ptr as *const usize)
    } else {
        0
    };

    // `col_div_ptr` is `*mut ArcInner<DivInner>`, so `DivInner` starts at `col_div_ptr + 0x10`.
    // `DivInner.children` SmallVec: `cap` at `+0xd0`, `len` at `+0xb8` (only valid when `cap >= 2`;
    // when `cap < 2`, `len = cap` inline).
    let pre_len = if col_div_ptr >= 0x10000
        && is_readable(col_div_ptr + 0x10 + CHILDREN_VEC_OFFSET, 0x28)
    {
        let div_inner_pre = col_div_ptr + 0x10;
        let cap = std::ptr::read_unaligned((div_inner_pre + CHILDREN_CAP_OFFSET) as *const usize);
        if cap < 2 {
            cap
        } else {
            std::ptr::read_unaligned((div_inner_pre + CHILDREN_LEN_OFFSET) as *const usize)
        }
    } else {
        0
    };
    let has_header = pre_len > 0;

    let msg_id = read_msg_id_at(msg_ptr, prof.cozy_append_body_msg_id_offset);
    let hit = COZY_APPEND_BODY_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    if hit <= 8 {
        crate::abi_log(format!(
            "[ml-ui] cozy_append_body #{hit} args={args_ptr:#x} col_div={col_div_ptr:#x} msg_ptr={msg_ptr:#x} msg_id={msg_id} pre_len={pre_len} hdr={has_header}"
        ));
    }
    pv_log!(
        LogCategory::MessageLogger,
        LogLevel::Trace,
        "pv-loader/message_logger_ui",
        "cozy_append_body #{hit} args={args_ptr:#x} col_div={col_div_ptr:#x} msg_ptr={msg_ptr:#x} msg_id={msg_id} pre_len={pre_len} hdr={has_header}"
    );

    let mut ret = orig(args_ptr, col_div_ptr);

    if msg_id != 0
        && base != 0
        && prof.rva_div_mut != 0
        && prof.rva_arc_div_new != 0
        && prof.rva_arc_div_push_text != 0
        && prof.rva_arc_div_push_div != 0
        && prof.rva_arc_div_style_mut != 0
        && ret >= 0x10000
        && is_readable(ret, 0x18)
    {
        if let Some((cfg, mark)) = lookup_mark(msg_id) {
            if cfg.inline_edits && !mark.edit_history.is_empty() {
                let use_overlay =
                    mark.deleted && !mark.highlight_hidden && cfg.delete_style == "overlay";
                let edits_div =
                    build_arc_inline_edits_column(base, prof, msg_id, &mark, use_overlay);
                let push_div: ArcDivPushDivFn =
                    std::mem::transmute(base + prof.rva_arc_div_push_div);
                let div_mut: DivMutFn = std::mem::transmute(base + prof.rva_div_mut);
                ret = push_div(ret, edits_div);
                let div_inner = div_mut((&raw mut ret) as usize);
                if div_inner >= 0x10000 && is_writable(div_inner + CHILDREN_VEC_OFFSET, 0x28) {
                    // `orig` already appended `[body, ...]`; rotate the newly pushed
                    // `inline_edits` to `insert_idx = pre_len` (right after any Cozy header).
                    let insert_idx = pre_len;
                    let len = std::ptr::read_unaligned(
                        (div_inner + CHILDREN_LEN_OFFSET) as *const usize,
                    );
                    let cap = std::ptr::read_unaligned(
                        (div_inner + CHILDREN_CAP_OFFSET) as *const usize,
                    );
                    if cap >= 2 && len > insert_idx + 1 {
                        let vec_ptr = std::ptr::read_unaligned(
                            (div_inner + CHILDREN_VEC_OFFSET) as *const usize,
                        ) as *mut AnySlot;
                        if vec_ptr as usize >= 0x10000
                            && is_writable(vec_ptr as usize, len * std::mem::size_of::<AnySlot>())
                        {
                            std::slice::from_raw_parts_mut(vec_ptr, len)[insert_idx..]
                                .rotate_right(1);
                        }
                    }
                    let n = EDITED_ROW_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
                    if n <= 10 {
                        crate::abi_log(format!(
                            "[ml-ui] cozy_append_body inserted native Arc<DivInner> inline edits msg_id={msg_id} versions={} pre_len={pre_len} len={len} (#{n})",
                            mark.edit_history.len()
                        ));
                        pv_log!(
                            LogCategory::MessageLogger,
                            LogLevel::Debug,
                            "pv-loader/message_logger_ui",
                            "cozy_append_body inserted inline edits msg_id={msg_id} versions={} pre_len={pre_len} len={len} (#{n})",
                            mark.edit_history.len()
                        );
                    }
                } else {
                    static LOGGED_FAIL: std::sync::atomic::AtomicBool =
                        std::sync::atomic::AtomicBool::new(false);
                    if !LOGGED_FAIL.swap(true, Ordering::AcqRel) {
                        crate::abi_log(format!(
                            "[ml-ui] cozy_append_body div_inner not writable: msg_id={msg_id} div_inner={div_inner:#x}"
                        ));
                        pv_log!(
                            LogCategory::MessageLogger,
                            LogLevel::Warn,
                            "pv-loader/message_logger_ui",
                            "cozy_append_body div_inner not writable msg_id={msg_id} div_inner={div_inner:#x}"
                        );
                    }
                }
            }
        }
    }

    ret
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
    let txt = build_text(
        b,
        crate::embedded::i18n::tr_ml_one_deleted_message(),
        Hsla::rgb(DELETED_TEXT_RGB, 0.9),
        13.0,
    );
    b.div_box(Some(false), Some(&row_st), None, vec![txt])
}

unsafe fn wrap_row_element(
    b: &Builders,
    msg_id: u64,
    orig_elem: AnySlot,
    cfg: &LoggerUiConfig,
    mark: &MessageMark,
) -> AnySlot {
    let use_overlay = mark.deleted && !mark.highlight_hidden && cfg.delete_style == "overlay";
    let use_thin_deleted = mark.deleted && !use_overlay;
    if mark.deleted && cfg.collapse_deleted && !mark.expanded {
        return build_collapsed_deleted_row(b, use_overlay);
    }

    let show_edits =
        !inline_handled_by_cozy_append() && cfg.inline_edits && !mark.edit_history.is_empty();
    if !use_overlay && !use_thin_deleted && !show_edits {
        return orig_elem;
    }

    let mut children: Vec<AnySlot> = Vec::with_capacity(2);
    // Place inline edit history ABOVE the message row so previous edits always appear
    // before the current message content (never below it).
    if show_edits {
        let mut edits_wrap_st = Style::column();
        edits_wrap_st.width = Some(style::Length::Fraction(1.0));
        edits_wrap_st.padding = Some([2.0, 16.0, 0.0, 72.0]);
        let edits_col = build_inline_edits_column(b, msg_id, mark, use_overlay);
        children.push(b.div_box(Some(true), Some(&edits_wrap_st), None, vec![edits_col]));
    }
    children.push(orig_elem);

    // `message_row_render` wraps the entire message row in a vertical column when
    // overlay background, thin deleted text styling, or inline edit history is needed.
    let mut wrapper_st = Style::column();
    wrapper_st.width = Some(style::Length::Fraction(1.0));
    if use_overlay {
        wrapper_st.background = Some(Hsla::rgb(DELETED_TEXT_RGB, DELETED_OVERLAY_ALPHA));
    }
    if use_thin_deleted {
        wrapper_st.font_weight = Some(style::WEIGHT_LIGHT);
    }
    b.div_box(Some(true), Some(&wrapper_st), None, children)
}

unsafe fn build_hidden_row(b: &Builders) -> AnySlot {
    let mut st = Style::default();
    st.width = Some(style::Length::Px(0.0));
    st.height = Some(style::Length::Px(0.0));
    b.div_box(Some(false), Some(&st), None, Vec::new())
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
    let r_hit = ROW_HOOK_HITS.fetch_add(1, Ordering::Relaxed) + 1;

    let ret = orig(sret, row_ptr, a3, a4, a5, a6, a7, a8, a9, a10, a11);

    let prof = build::current();
    let msg_id = read_row_message_id(row_ptr, prof);
    if r_hit <= 5 {
        crate::abi_log(format!(
            "[ml-ui] row_render #{r_hit} row_ptr={row_ptr:#x} msg_id={msg_id}"
        ));
    }
    if is_cleared_deleted(msg_id) {
        let base = BASE_ADDR.load(Ordering::Relaxed) as usize;
        if base != 0
            && is_writable(sret, std::mem::size_of::<AnySlot>())
            && super::gpui::holds_element(sret)
        {
            let b = Builders::from_base(base);
            let hidden = build_hidden_row(&b);
            std::ptr::write_unaligned(sret as *mut AnySlot, hidden);
            crate::abi_log(format!(
                "[ml-ui] hiding cleared deleted row msg_id={msg_id}"
            ));
            pv_log!(
                LogCategory::MessageLogger,
                LogLevel::Debug,
                "pv-loader/message_logger_ui",
                "hiding cleared deleted row msg_id={msg_id}"
            );
        }
        return ret;
    }
    if let Some((cfg, mark)) = lookup_mark(msg_id) {
        let base = BASE_ADDR.load(Ordering::Relaxed) as usize;
        let row_inline_edits =
            !inline_handled_by_cozy_append() && cfg.inline_edits && !mark.edit_history.is_empty();
        let needs_wrap = mark.deleted || row_inline_edits;
        if base != 0 && needs_wrap && is_writable(sret, std::mem::size_of::<AnySlot>()) {
            let orig_elem = std::ptr::read_unaligned(sret as *const AnySlot);
            if super::gpui::holds_element(sret) {
                let b = Builders::from_base(base);
                let wrapped = wrap_row_element(&b, msg_id, orig_elem, &cfg, &mark);
                std::ptr::write_unaligned(sret as *mut AnySlot, wrapped);
                if mark.deleted {
                    let n = DELETED_ROW_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
                    if n <= 10 {
                        crate::abi_log(format!(
                            "[ml-ui] wrapped deleted row msg_id={msg_id} style={} collapse={} (#{n})",
                            cfg.delete_style, cfg.collapse_deleted
                        ));
                        pv_log!(
                            LogCategory::MessageLogger,
                            LogLevel::Debug,
                            "pv-loader/message_logger_ui",
                            "wrapped deleted row msg_id={msg_id} style={} collapse={} (#{n})",
                            cfg.delete_style,
                            cfg.collapse_deleted
                        );
                    }
                }
                if row_inline_edits {
                    let n = EDITED_ROW_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
                    if n <= 10 {
                        crate::abi_log(format!(
                            "[ml-ui] rendered inline edit history msg_id={msg_id} versions={} (#{n})",
                            mark.edit_history.len()
                        ));
                        pv_log!(
                            LogCategory::MessageLogger,
                            LogLevel::Debug,
                            "pv-loader/message_logger_ui",
                            "rendered inline edit history msg_id={msg_id} versions={} (#{n})",
                            mark.edit_history.len()
                        );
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
    match detour::install_relocatable_detour(base, name, rva, expected, fallback_sig, detour_fn) {
        Ok((resolved_rva, tramp)) => {
            if resolved_rva != rva {
                crate::early_log(format!(
                    "message_logger_ui: auto-relocated {name} RVA {rva:#x} -> {resolved_rva:#x}"
                ));
                pv_log!(
                    LogCategory::Hook,
                    LogLevel::Warn,
                    "pv-loader/message_logger_ui",
                    "auto-relocated {name} rva={rva:#x} -> {resolved_rva:#x}"
                );
            }
            Ok((resolved_rva, tramp))
        }
        Err(e) => {
            pv_log!(
                LogCategory::Hook,
                LogLevel::Warn,
                "pv-loader/message_logger_ui",
                "hook {name} resolve failed rva={rva:#x} error={e}"
            );
            Err(e)
        }
    }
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

    if prof.rva_cozy_append_body != 0 {
        match install_single_detour(
            base,
            prof.rva_cozy_append_body,
            prof.cozy_append_body_prologue,
            prof.cozy_append_body_sig,
            cozy_append_body_detour as *const () as usize,
            "cozy_append_body",
        ) {
            Ok((resolved_rva, tramp)) => {
                COZY_APPEND_BODY_TRAMP.store(tramp, Ordering::Release);
                installed.push(format!("cozy_append_body={resolved_rva:#x}"));
            }
            Err(e) => errors.push(e),
        }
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
            prof.message_content_sig,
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
            prof.message_inner_layout_sig,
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
            prof.hover_bar_2_sig,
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

    if prof.rva_hover_bar_container != 0 {
        match install_single_detour(
            base,
            prof.rva_hover_bar_container,
            prof.hover_bar_container_prologue,
            prof.hover_bar_container_sig,
            hover_bar_container_detour as *const () as usize,
            "hover_bar_container",
        ) {
            Ok((resolved_rva, tramp)) => {
                HOVER_BAR_CONTAINER_TRAMP.store(tramp, Ordering::Release);
                installed.push(format!("hover_bar_container={resolved_rva:#x}"));
            }
            Err(e) => errors.push(e),
        }
    }

    if !installed.is_empty() {
        crate::early_log(format!(
            "message_logger_ui hooks installed: {}",
            installed.join(", ")
        ));
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Info,
            "pv-loader/message_logger_ui",
            "hooks installed: {}",
            installed.join(", ")
        );
    }
    if !errors.is_empty() {
        crate::early_log(format!(
            "message_logger_ui hook notes: {}",
            errors.join("; ")
        ));
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Warn,
            "pv-loader/message_logger_ui",
            "hook notes: {}",
            errors.join("; ")
        );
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
    fn deleted_text_palette_preserves_alpha_skips_bg_and_sets_red_or_gray() {
        let mut buf = [0u8; ROW_COLORS_LEN];
        // Main body text at +0x00 and link accent at +0x14 (observed in Build #91 live dump).
        buf[0x00..0x04].copy_from_slice(&0xEFEF_F1FFu32.to_le_bytes());
        buf[0x14..0x18].copy_from_slice(&0x798D_F9FFu32.to_le_bytes());
        // Normal opaque white at +0x10 and semi-transparent text at +0x18.
        buf[0x10..0x14].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        buf[0x18..0x1c].copy_from_slice(&0xDBDE_E180u32.to_le_bytes());
        // Zero alpha at +0x04 and low-alpha mention/reply background at +0x08 must be skipped.
        buf[0x04..0x08].copy_from_slice(&0x0000_0000u32.to_le_bytes());
        buf[0x08..0x0c].copy_from_slice(&0x5865_F229u32.to_le_bytes());

        let mut red_buf = buf;
        apply_deleted_text_palette(&mut red_buf);
        assert_eq!(
            u32::from_le_bytes(red_buf[0x00..0x04].try_into().unwrap()),
            0xB556_56FF
        );
        assert_eq!(
            u32::from_le_bytes(red_buf[0x14..0x18].try_into().unwrap()),
            0x9443_43FF
        );
        assert_eq!(
            u32::from_le_bytes(red_buf[0x10..0x14].try_into().unwrap()),
            0xB556_56FF
        );
        assert_eq!(
            u32::from_le_bytes(red_buf[0x18..0x1c].try_into().unwrap()),
            0x9443_4380
        );
        assert_eq!(
            u32::from_le_bytes(red_buf[0x04..0x08].try_into().unwrap()),
            0x0000_0000
        );
        assert_eq!(
            u32::from_le_bytes(red_buf[0x08..0x0c].try_into().unwrap()),
            0x5865_F229
        );

        let mut gray_buf = buf;
        apply_deleted_muted_palette(&mut gray_buf);
        assert_eq!(
            u32::from_le_bytes(gray_buf[0x10..0x14].try_into().unwrap()),
            0x8084_8EFF
        );
        assert_eq!(
            u32::from_le_bytes(gray_buf[0x18..0x1c].try_into().unwrap()),
            0x8084_8E80
        );
        assert_eq!(
            u32::from_le_bytes(gray_buf[0x04..0x08].try_into().unwrap()),
            0x0000_0000
        );
        assert_eq!(
            u32::from_le_bytes(gray_buf[0x08..0x0c].try_into().unwrap()),
            0x5865_F229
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
