//! Context menu injection and customization for Discord Phoenix 2.0.101652.
//!
//! Intercepts `RVA_OPEN_CONTEXT_MENU` (`0x0549_781d`), inspects existing menu items,
//! classifies the menu kind (`Message`, `User`, `Channel`, `Guild`, etc.), and appends
//! custom menu items registered via `pv_core::register_context_menu_provider`.

use crate::build::{self, MenuVecArg};
use crate::detour::{apply_patch, encode_abs_jmp_rax, encode_trampoline};
use crate::embedded::gpui::SharedString;
use crate::embedded::memory::{is_readable, is_writable};
use pv_core::{
    collect_context_menu_items, pv_log, ContextMenuItem, ContextMenuKind, ContextMenuTarget,
    LogCategory, LogLevel,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// Shared offsets inside `MenuItem`.
pub const OFFSET_TAG: usize = 0x00;
pub const OFFSET_SLOT_KIND: usize = 0x08;
pub const OFFSET_CLOSURE_DATA: usize = 0x10;
pub const OFFSET_VTABLE: usize = 0x18;
pub const OFFSET_LABEL: usize = 0xb0;
pub const OFFSET_ELEMENT_ID: usize = 0xc8;

/// In-memory representation of Rust's standard `Vec<MenuItem>` in Phoenix.
#[repr(C)]
pub struct MenuVec {
    pub cap: usize,
    pub ptr: *mut u8,
    pub len: usize,
}

/// Custom closure payload stored inside `MenuItemRcBox` (value size: 16 bytes, align: 8).
#[repr(C)]
pub struct CustomActionClosure {
    pub key: u64,
    pub _pad: u64,
}

/// Trampoline box holding the custom menu item click closure.
/// Matches standard Rust `RcBox<CustomActionClosure>` ABI.
#[repr(C)]
pub struct MenuItemRcBox {
    pub strong: AtomicUsize,
    pub weak: AtomicUsize,
    pub closure: CustomActionClosure,
}

type GrowOneFn = unsafe extern "C" fn(*mut MenuVec);
static GROW_ONE: OnceLock<GrowOneFn> = OnceLock::new();
static TRAMPOLINE: OnceLock<usize> = OnceLock::new();
static INSTALLED: AtomicBool = AtomicBool::new(false);

static LOCKED_MENU_MSG_ID: AtomicU64 = AtomicU64::new(0);

/// Clears the latched context-menu `msg_id` when a new right-click or menu
/// dismissal starts, so the next message menu resolves cleanly.
pub fn reset_locked_message_menu() {
    LOCKED_MENU_MSG_ID.store(0, Ordering::Release);
}

static ACTION_REGISTRY: OnceLock<
    Mutex<HashMap<u64, (Option<&'static str>, ContextMenuItem, ContextMenuTarget)>>,
> = OnceLock::new();
static KEY_COUNTER: AtomicU64 = AtomicU64::new(1);

fn action_registry(
) -> &'static Mutex<HashMap<u64, (Option<&'static str>, ContextMenuItem, ContextMenuTarget)>> {
    ACTION_REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

unsafe extern "C-unwind" fn no_op_drop(_closure_data: *mut CustomActionClosure) {}

unsafe extern "C-unwind" fn on_menu_item_click(
    closure_data: *const CustomActionClosure,
    _event: usize,
    _window: usize,
    _app: usize,
) {
    let _ = std::panic::catch_unwind(|| {
        if closure_data.is_null() {
            return;
        }
        let key = unsafe { (*closure_data).key };
        pv_log!(
            LogCategory::ContextMenu,
            LogLevel::Debug,
            "pv-loader/context_menu",
            "menu item click key={key}"
        );
        let entry = {
            let mut guard = action_registry().lock().unwrap_or_else(|e| e.into_inner());
            guard.remove(&key)
        };
        match entry {
            Some((plugin_id, item, target)) => {
                crate::abi_log(format!(
                    "[ctx] click key={key} plugin={plugin_id:?} item={} target_kind={:?} target_id={:?}",
                    item.id, target.kind, target.id
                ));
                pv_log!(
                    LogCategory::ContextMenu,
                    LogLevel::Info,
                    "pv-loader/context_menu",
                    "click key={key} plugin={plugin_id:?} item={} target_kind={:?} target_id={:?}",
                    item.id,
                    target.kind,
                    target.id
                );
                let handled = if let Some(pid) = plugin_id {
                    if pid == "viewRaw" && item.id == "vc_view_raw" {
                        crate::embedded::view_raw_ui::open(&target);
                        true
                    } else {
                        match crate::host_state().lock() {
                            Ok(mut hs) => {
                                let ok = crate::plugin_chain().dispatch_context_menu_action(
                                    &mut hs,
                                    pid,
                                    item.id,
                                    &target,
                                );
                            if pid == "messageLogger" {
                                crate::embedded::message_logger_ui::drain_host_ui_signals(&mut hs);
                            } else if pid == "hideAttachments" && item.id == "vc_hide_media" {
                                if let Some(msg_id) = target.id.filter(|&id| id != 0) {
                                    let now_hidden = !crate::embedded::hide_attachments_ui::is_message_hidden(msg_id);
                                    crate::embedded::hide_attachments_ui::set_message_hidden(msg_id, now_hidden);
                                    crate::abi_log(format!(
                                        "[ha-ui] toggle msg_id={msg_id} now_hidden={now_hidden}"
                                    ));
                                    super::gpui::notify_redraw();
                                    let _ = super::ui_accesskit::dispatch_gpui_notify_chat_pane();
                                }
                            }
                            let pending = hs.drain_pending_rest();
                            drop(hs);
                            crate::dispatch_pending_rest(pending);
                            ok
                        }
                        Err(e) => {
                            crate::abi_log(format!("[ctx] click host_state lock error: {e}"));
                            pv_log!(
                                LogCategory::ContextMenu,
                                LogLevel::Error,
                                "pv-loader/context_menu",
                                "click host_state lock error key={key} error={e}"
                            );
                            false
                        }
                    }
                    }
                } else {
                    false
                };
                crate::abi_log(format!(
                    "[ctx] click done key={key} item={} handled={handled}",
                    item.id
                ));
                pv_log!(
                    LogCategory::ContextMenu,
                    LogLevel::Info,
                    "pv-loader/context_menu",
                    "click done key={key} item={} plugin={plugin_id:?} handled={handled}",
                    item.id
                );
                if !handled {
                    pv_log!(
                        LogCategory::ContextMenu,
                        LogLevel::Debug,
                        "pv-loader/context_menu",
                        "fallback local on_click key={key} item={}",
                        item.id
                    );
                    (item.on_click)(target);
                }
            }
            None => {
                crate::abi_log(format!("[ctx] click key={key} missing from ACTION_REGISTRY"));
                pv_log!(
                    LogCategory::ContextMenu,
                    LogLevel::Warn,
                    "pv-loader/context_menu",
                    "click key={key} missing from ACTION_REGISTRY"
                );
            }
        }
    });
}

static MENU_ITEM_VTABLE: OnceLock<[usize; 6]> = OnceLock::new();

fn menu_item_vtable() -> &'static [usize; 6] {
    MENU_ITEM_VTABLE.get_or_init(|| [
        no_op_drop as *const () as usize,
        16, // size of CustomActionClosure in bytes
        8,  // alignment of CustomActionClosure
        on_menu_item_click as *const () as usize,
        on_menu_item_click as *const () as usize,
        on_menu_item_click as *const () as usize,
    ])
}

/// Inspects the label of a `MenuItem` at `offset 0xb0`.
pub unsafe fn read_item_label(item_ptr: *const u8) -> Option<String> {
    let item_size = build::current().menu_item_size;
    if !is_readable(item_ptr as usize, item_size) {
        return None;
    }
    let label_ptr = item_ptr.add(OFFSET_LABEL);
    let form = *(label_ptr as *const u8);
    if form == 0x18 {
        // Static or heap-allocated pointer at +8, len at +16
        let text_ptr = *(label_ptr.add(8) as *const *const u8);
        let len = *(label_ptr.add(16) as *const usize);
        if !text_ptr.is_null() && len > 0 && len < 256 && is_readable(text_ptr as usize, len) {
            let slice = std::slice::from_raw_parts(text_ptr, len);
            return std::str::from_utf8(slice).ok().map(str::to_string);
        }
    } else if (form & 1) == 0 && form <= 23 {
        // Small inline string: length is form / 2, bytes follow form at +1
        let len = (form >> 1) as usize;
        if len > 0 && is_readable(label_ptr.add(1) as usize, len) {
            let slice = std::slice::from_raw_parts(label_ptr.add(1), len);
            return std::str::from_utf8(slice).ok().map(str::to_string);
        }
    }
    None
}

/// Classifies context menu based on item labels present (English & Traditional Chinese).
/// Checks User/DM and Channel indicators before generic Message indicators so DM menus
/// containing "\u{91d8}\u{9078}" / "Pin" are not misclassified as Message menus.
pub fn classify_menu(labels: &[String]) -> ContextMenuTarget {
    let has_any = |keys: &[&str]| {
        labels.iter().any(|l| {
            let low = l.to_lowercase();
            keys.iter().any(|k| low.contains(k))
        })
    };
    let kind = if has_any(&[
        "\u{95dc}\u{9589}\u{79c1}\u{4eba}\u{8a0a}\u{606f}",
        "\u{79fb}\u{9664}\u{597d}\u{53cb}",
        "\u{958b}\u{59cb}\u{901a}\u{8a71}",
        "\u{52a0}\u{5165}\u{5099}\u{8a3b}",
        "close dm",
        "remove friend",
        "start call",
        "add note",
        "add friend nickname",
        "\u{65b0}\u{589e}\u{597d}\u{53cb}\u{66b1}\u{7a31}",
    ]) {
        ContextMenuKind::User
    } else if has_any(&[
        "reply",
        "forward",
        "copy text",
        "report message",
        "add reaction",
        "create thread",
        "copy message link",
        "\u{56de}\u{8986}",
        "\u{8f49}\u{5bc4}",
        "\u{8f49}\u{767c}",
        "\u{8907}\u{88fd}\u{6587}\u{5b57}",
        "\u{6aa2}\u{8209}\u{8a0a}\u{606f}",
        "\u{52a0}\u{5165}\u{8868}\u{60c5}\u{7b26}\u{865f}",
        "\u{5efa}\u{7acb}\u{8a0e}\u{8ad6}\u{4e32}",
        "\u{8907}\u{88fd}\u{8a0a}\u{606f}\u{9023}\u{7d50}",
        "\u{8a9e}\u{97f3}\u{8a0a}\u{606f}",
    ]) {
        ContextMenuKind::Message
    } else if has_any(&[
        "user",
        "profile",
        "mention",
        "\u{4f7f}\u{7528}\u{8005}",
        "\u{500b}\u{4eba}\u{8cc7}\u{6599}",
        "\u{63d0}\u{53ca}",
        "\u{50b3}\u{9001}\u{8a0a}\u{606f}",
    ]) {
        ContextMenuKind::User
    } else if has_any(&[
        "channel",
        "mark as read",
        "mute channel",
        "join voice",
        "voice",
        "\u{983b}\u{9053}",
        "\u{8a9e}\u{97f3}",
        "\u{6a19}\u{793a}\u{70ba}\u{5df2}\u{8b80}",
        "\u{975c}\u{97f3}\u{983b}\u{9053}",
        "\u{7de8}\u{8f2f}\u{983b}\u{9053}",
        "\u{522a}\u{9664}\u{983b}\u{9053}",
        "\u{8a0e}\u{8ad6}\u{4e32}",
        "\u{52a0}\u{5165}\u{8a9e}\u{97f3}",
    ]) {
        ContextMenuKind::Channel
    } else if has_any(&[
        "server",
        "guild",
        "\u{4f3a}\u{670d}\u{5668}",
        "\u{9080}\u{8acb}\u{81f3}\u{4f3a}\u{670d}\u{5668}",
        "\u{96e2}\u{958b}\u{4f3a}\u{670d}\u{5668}",
    ]) {
        ContextMenuKind::Guild
    } else if has_any(&["message", "pin", "\u{8a0a}\u{606f}", "\u{91d8}\u{9078}"]) {
        ContextMenuKind::Message
    } else if has_any(&["link", "\u{9023}\u{7d50}"]) {
        ContextMenuKind::Attachment
    } else {
        ContextMenuKind::Unknown("generic".into())
    };
    ContextMenuTarget {
        kind,
        id: None,
        secondary_id: None,
    }
}

fn is_non_local_message_button(label: &str) -> bool {
    let low = label.trim().to_lowercase();
    const SUBSTRINGS: &[&str] = &[
        "reply",
        "forward",
        "thread",
        "mark-unread",
        "edit message",
        "delete message",
        "pin message",
        "unpin message",
        "add reaction",
        "add super reaction",
        "view reactions",
        "reaction",
        "emoji",
        "create thread",
        "mark unread",
        "report message",
        "publish",
        "apps",
        "bookmark",
        "reminder",
        "remind me",
        "create reminder",
        "\u{56de}\u{8986}",
        "\u{8f49}\u{5bc4}",
        "\u{8f49}\u{767c}",
        "\u{7de8}\u{8f2f}\u{8a0a}\u{606f}",
        "\u{522a}\u{9664}\u{8a0a}\u{606f}",
        "\u{91d8}\u{9078}\u{8a0a}\u{606f}",
        "\u{53d6}\u{6d88}\u{91d8}\u{9078}\u{8a0a}\u{606f}",
        "\u{65b0}\u{589e}\u{53cd}\u{61c9}",
        "\u{5c07}\u{8a0a}\u{606f}\u{65b0}\u{589e}\u{70ba}\u{53cd}\u{61c9}",
        "\u{6aa2}\u{8996}\u{53cd}\u{61c9}",
        "\u{53cd}\u{61c9}",
        "\u{8868}\u{60c5}",
        "\u{52a0}\u{5165}\u{8868}\u{60c5}\u{7b26}\u{865f}",
        "\u{52a0}\u{5165}\u{8d85}\u{7d1a}\u{53cd}\u{61c9}",
        "\u{5efa}\u{7acb}\u{8a0e}\u{8ad6}\u{4e32}",
        "\u{6a19}\u{793a}\u{70ba}\u{672a}\u{8b80}",
        "\u{6aa2}\u{8209}\u{8a0a}\u{606f}",
        "\u{767c}\u{4f48}",
        "\u{61c9}\u{7528}\u{7a0b}\u{5f0f}",
        "\u{66f8}\u{7c64}",
        "\u{63d0}\u{9192}",
    ];
    low == "edit" || low == "delete" || low == "pin" || low == "unpin" || SUBSTRINGS.iter().any(|k| low.contains(k))
}

/// Checks if an item at `item_ptr` is a `MenuItem::Separator` (tag 4).
unsafe fn is_separator_item(item_ptr: *const u8) -> bool {
    is_readable(item_ptr as usize, 8) && *(item_ptr.add(OFFSET_TAG) as *const u64) == 4
}

unsafe fn remove_non_local_message_buttons(vec: &mut MenuVec, item_size: usize) {
    let mut i = 0usize;
    while i < vec.len {
        let item_ptr = vec.ptr.add(i * item_size);
        let tag = if is_readable(item_ptr as usize, 8) {
            *(item_ptr.add(OFFSET_TAG) as *const u64)
        } else {
            u64::MAX
        };
        let label = read_item_label(item_ptr);
        // Strip non-local Action items (by label) AND tag-1 quick-reaction/submenu widgets
        // on deleted messages (live 2.0.101989 logs showed `#0:t1:`, `#5:t1:`, `#6:t1:`
        // remain with empty `+0xb0` label after label-only filtering).
        let should_remove = tag == 1 || label.as_deref().is_some_and(is_non_local_message_button);
        if should_remove {
            let remaining = vec.len - i - 1;
            if remaining > 0 {
                std::ptr::copy(
                    vec.ptr.add((i + 1) * item_size),
                    item_ptr,
                    remaining * item_size,
                );
            }
            vec.len -= 1;
        } else {
            i += 1;
        }
    }
    // Collapse leading, trailing, and consecutive separators left behind by filtering.
    let mut i = 0usize;
    while i < vec.len {
        let is_sep = is_separator_item(vec.ptr.add(i * item_size));
        let prev_is_sep = i > 0 && is_separator_item(vec.ptr.add((i - 1) * item_size));
        let is_edge = i == 0 || i + 1 == vec.len;
        if is_sep && (is_edge || prev_is_sep) {
            let remaining = vec.len - i - 1;
            if remaining > 0 {
                std::ptr::copy(
                    vec.ptr.add((i + 1) * item_size),
                    vec.ptr.add(i * item_size),
                    remaining * item_size,
                );
            }
            vec.len -= 1;
        } else {
            i += 1;
        }
    }
}

/// Native `MenuVec` item injection is re-enabled with canonical `MenuItem::Action`
/// record synthesis. The record has Tag 2, a leaked `RcBox<CustomActionClosure>`,
/// a 6-slot vtable with size 16 and align 8, a static `SharedString` at +0xb0,
/// an inline element ID at +0xc8, and zeroed nested props fields so drop glue safely skips them.
const NATIVE_CONTEXT_MENU_INJECTION_ENABLED: bool = true;

/// Injects custom items into `vec` by synthesizing verified `MenuItem::Action` records.
/// Maps known injected menu item IDs to Discord Phoenix 2.0.101989 native `Icon` enum
/// indices (verified from `off_160565890` 713-entry table in `Discord-original.exe`).
/// Returns `0xFFFF` (`None`) for items without a mapped native icon.
fn icon_index_for_menu_item(id: &str) -> u16 {
    match id {
        "ml-toggle-style" => 287,    // Eye
        "ml-view-history" => 449,    // PaperClock
        "ml-remove-history" => 138,  // ClockX
        "vc-ml-clear-channel" => 648, // Trash
        "vc_view_raw" => 448,         // Paper
        "vc_hide_media" => 287,       // Eye
        "vc_search_image" => 356,     // Image
        "vc_search_text" => 395,      // MagnifyingGlass
        _ => 0xFFFF,                 // None
    }
}

pub unsafe fn inject_custom_items(vec: &mut MenuVec) {
    let prof = build::current();
    let item_size = prof.menu_item_size;
    let offset_variant = prof.menu_offset_variant;
    if vec.ptr.is_null() || vec.len == 0 {
        return;
    }

    // Collect labels of existing items to identify menu kind
    let mut labels = Vec::with_capacity(vec.len);
    for i in 0..vec.len {
        let item_ptr = vec.ptr.add(i * item_size);
        if let Some(lbl) = read_item_label(item_ptr) {
            labels.push(lbl);
        }
    }

    let mut target = classify_menu(&labels);
    let hovered_msg_id = if target.kind == ContextMenuKind::Message {
        // Priority:
        // 1) Fresh hit-tested `msg_id` from `WM_RBUTTONDOWN` (exact cursor row,
        //    never confused with a nearby message or missing hover_bar).
        // 2) Already-latched `LOCKED_MENU_MSG_ID` for this open menu (prevents
        //    flickering or reverting when losing window focus / hovering items).
        // 3) Fallback to `last_hovered_message_id()`.
        let fresh_rc = crate::embedded::message_logger_ui::recent_right_clicked_message_id(600);
        let locked = LOCKED_MENU_MSG_ID.load(Ordering::Acquire);
        let id = if fresh_rc != 0 {
            LOCKED_MENU_MSG_ID.store(fresh_rc, Ordering::Release);
            fresh_rc
        } else if locked != 0 {
            locked
        } else {
            let hov = crate::embedded::message_logger_ui::last_hovered_message_id();
            if hov != 0 {
                LOCKED_MENU_MSG_ID.store(hov, Ordering::Release);
            }
            hov
        };
        if id != 0 {
            target.id = Some(id);
        }
        id
    } else {
        0
    };
    pv_log!(
        LogCategory::ContextMenu,
        LogLevel::Debug,
        "pv-loader/context_menu",
        "classified kind={:?} id={:?} labels={} hovered={hovered_msg_id}",
        target.kind,
        target.id,
        labels.len()
    );

    // Match upstream Vencord (`index.tsx:187`): strip non-local action buttons ONLY on
    // deleted messages. Edited messages are still live messages on Discord and must keep
    // their normal reply/react/edit/pin/forward/delete actions.
    if target.kind == ContextMenuKind::Message
        && hovered_msg_id != 0
        && crate::embedded::message_logger_ui::is_deleted(hovered_msg_id)
    {
        let before = vec.len;
        remove_non_local_message_buttons(vec, item_size);
        let removed = before.saturating_sub(vec.len);
        if removed > 0 {
            crate::abi_log(format!(
                "[ctx] filtered {removed} non-local item(s) for deleted msg_id={hovered_msg_id} (before={before} after={})",
                vec.len
            ));
            pv_log!(
                LogCategory::ContextMenu,
                LogLevel::Debug,
                "pv-loader/context_menu",
                "filtered {removed} non-local item(s) for deleted msg_id={hovered_msg_id} before={before} after={}",
                vec.len
            );
            let kept_summary: Vec<String> = (0..vec.len)
                .map(|i| {
                    let p = vec.ptr.add(i * item_size);
                    let tag = if is_readable(p as usize, 8) {
                        *(p.add(OFFSET_TAG) as *const u64)
                    } else {
                        u64::MAX
                    };
                    let lbl = read_item_label(p).unwrap_or_default();
                    format!("#{i}:t{tag}:{lbl}")
                })
                .collect();
            crate::abi_log(format!(
                "[ctx] deleted menu pre={before} kept={kept_summary:?}"
            ));
        }
    }
    // Log the actual labels when `labels` are present on a menu that was classified as
    // `Unknown("generic")` and has 4+ items so we can catch channel/DM/voice menus.
    let target_kind_log = format!("{:?}", target.kind);
    if !NATIVE_CONTEXT_MENU_INJECTION_ENABLED {
        crate::abi_log(format!(
            "[ctx] menu labels={} kind={target_kind_log} injected=0 (native injection disabled)",
            labels.len()
        ));
        return;
    }
    let mut custom_items: Vec<(Option<&'static str>, ContextMenuItem)> =
        collect_context_menu_items(&target)
            .into_iter()
            .map(|item| (None, item))
            .collect();

    // Also collect context menu items from enabled plugins.
    // Avoid `try_lock()` silently falling back to `meta.required` (`false` for
    // `messageLogger`) when another thread briefly holds `host_state()`.
    let (enabled_flags, view_raw_msg_menu): (Vec<bool>, bool) = {
        let plugins = crate::plugin_chain().plugins();
        match crate::host_state().lock() {
            Ok(h) => (
                plugins
                    .iter()
                    .map(|p| {
                        let meta = p.meta();
                        h.config.is_enabled(meta.id, meta.required)
                    })
                    .collect(),
                h.config
                    .plugins
                    .get("viewRaw")
                    .and_then(|p| p.settings.get("messageContextMenu"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true),
            ),
            Err(_) => (
                plugins
                    .iter()
                    .map(|p| {
                        let meta = p.meta();
                        if meta.id == "messageLogger" {
                            crate::embedded::message_logger_ui::is_enabled()
                        } else {
                            meta.required
                        }
                    })
                    .collect(),
                true,
            ),
        }
    };
    for (plugin, enabled) in crate::plugin_chain().plugins().iter().zip(enabled_flags) {
        if enabled {
            let meta = plugin.meta();
            let mut items = plugin.context_menu_items(&target);
            if meta.id == "hideAttachments"
                && target.kind == ContextMenuKind::Message
                && items.is_empty()
                && hovered_msg_id != 0
                && (crate::embedded::hide_attachments_ui::has_observed_media(hovered_msg_id)
                    || crate::embedded::hide_attachments_ui::is_message_hidden(hovered_msg_id))
            {
                let label = if crate::embedded::hide_attachments_ui::is_message_hidden(hovered_msg_id) {
                    pv_plugins::i18n::tr_ctx_show_media().to_string()
                } else {
                    pv_plugins::i18n::tr_ctx_hide_media().to_string()
                };
                items.push(ContextMenuItem {
                    id: "vc_hide_media",
                    label,
                    danger: false,
                    on_click: std::sync::Arc::new(|_| {}),
                });
            }
            for item in items {
                if meta.id == "viewRaw"
                    && target.kind == ContextMenuKind::Message
                    && !view_raw_msg_menu
                {
                    continue;
                }
                if meta.id == "messageLogger" {
                    if target.kind == ContextMenuKind::Message && hovered_msg_id != 0 {
                        let keep = match item.id {
                            "ml-toggle-style" => {
                                crate::embedded::message_logger_ui::is_deleted(hovered_msg_id)
                            }
                            "ml-view-history" => {
                                crate::embedded::message_logger_ui::has_edits(hovered_msg_id)
                            }
                            "ml-remove-history" => {
                                crate::embedded::message_logger_ui::has_history(hovered_msg_id)
                            }
                            _ => true,
                        };
                        if !keep {
                            continue;
                        }
                    } else if matches!(
                        target.kind,
                        ContextMenuKind::Channel | ContextMenuKind::User
                    ) && item.id == "vc-ml-clear-channel"
                        && !crate::embedded::message_logger_ui::has_any_marks()
                    {
                        continue;
                    }
                }
                custom_items.push((Some(meta.id), item));
            }
        }
    }
    let injected_ids: Vec<&str> = custom_items.iter().map(|(_, it)| it.id).collect();
    crate::abi_log(format!(
        "[ctx] menu labels={} kind={target_kind_log} hovered={hovered_msg_id} injected={} ids={injected_ids:?}",
        labels.len(),
        custom_items.len()
    ));
    pv_log!(
        LogCategory::ContextMenu,
        LogLevel::Debug,
        "pv-loader/context_menu",
        "menu labels={} kind={target_kind_log} hovered={hovered_msg_id} injected={}",
        labels.len(),
        custom_items.len()
    );
    if custom_items.is_empty() && !labels.is_empty() {
        let max_show = if labels.len() >= 4 { labels.len().min(16) } else { labels.len().min(6) };
        crate::abi_log(format!("[ctx] sample_labels={:?}", &labels[..max_show]));
        pv_log!(
            LogCategory::ContextMenu,
            LogLevel::Trace,
            "pv-loader/context_menu",
            "sample_labels={:?}",
            &labels[..max_show]
        );
    }

    if custom_items.is_empty() {
        return;
    }

    for (plugin_id, item) in custom_items {
        // Ensure capacity
        if vec.len >= vec.cap {
            if let Some(grow_fn) = GROW_ONE.get() {
                grow_fn(vec as *mut MenuVec);
            }
        }
        if vec.len >= vec.cap {
            break;
        }

        let dest = vec.ptr.add(vec.len * item_size);

        // Zero-initialize the full item buffer so no uncounted Rc/SharedString/Vec pointers
        // are ever copied from vec[0] (which would cause double-free in sub_148BCEDAC).
        std::ptr::write_bytes(dest, 0, item_size);

        // 1. Force Tag = 2 (MenuItem::Action)
        *(dest.add(OFFSET_TAG) as *mut u64) = 2;

        // 2. Slot kind = 0
        *(dest.add(OFFSET_SLOT_KIND) as *mut u64) = 0;

        // 3. Allocate callback box
        let key = KEY_COUNTER.fetch_add(1, Ordering::Relaxed);
        let rc_box = Box::leak(Box::new(MenuItemRcBox {
            strong: AtomicUsize::new(1 << 60),
            weak: AtomicUsize::new(1),
            closure: CustomActionClosure { key, _pad: 0 },
        }));
        *(dest.add(OFFSET_CLOSURE_DATA) as *mut *const MenuItemRcBox) = rc_box;

        // 4. Set vtable: [noop_drop, 16, 8, on_click, on_click, on_click]
        *(dest.add(OFFSET_VTABLE) as *mut *const usize) = menu_item_vtable().as_ptr();

        // 5. Set all Option/enum None sentinels verified in sub_148BCEDAC (drop) and
        //    sub_148D4D1DC (render_props) on Discord 2.0.101989:
        //    - `+0x20`  (props+0):   -2i64 (None enum tag; skips sub_148BD7C08)
        //    - `+0x88`  (props+104): 2u8   (None)
        //    - `+0xa8`  (props+136): 0xff  (None; skips unk_1400770F0)
        //    - `+0xe0`, `+0xf8`, `+0x110`, `+0x128`, `+0x140`, `+0x158`: 0xff (None::<SharedString>)
        //    - `+0x178` (props+344): 0xff  (None<SubStruct>; skips sub_1401E00FB & +0x1a8 read)
        //    - `+0x1f8..+0x200` (props+472..480): 0xffff (None<Icon> for left/right icons; 0 = 'A' glyph!)
        *(dest.add(0x20) as *mut i64) = -2;
        *(dest.add(0x88) as *mut u8) = 2;
        *(dest.add(0xa8) as *mut u8) = 0xff;
        for &off in &[0xe0usize, 0xf8, 0x110, 0x128, 0x140, 0x158, 0x178] {
            if off < item_size {
                *(dest.add(off) as *mut u8) = 0xff;
            }
        }
        if 0x1f8 + 8 <= item_size {
            *(dest.add(0x1f8) as *mut u64) = u64::MAX;
            *(dest.add(0x1f8) as *mut u16) = icon_index_for_menu_item(&item.id);
        }

        // 6. Set label SharedString at +0xb0 (static form: tag 0x18, ptr, len)
        let label_shared = SharedString::from_owned(item.label.clone());
        *(dest.add(OFFSET_LABEL) as *mut SharedString) = label_shared;

        // 7. Set inline element_id at +0xc8 ([u8; 16]: byte 0 = len, byte 1..=len = ASCII id)
        let id_bytes = item.id.as_bytes();
        let id_len = id_bytes.len().min(15);
        let mut inline_id_buf = [0u8; 16];
        inline_id_buf[0] = id_len as u8;
        inline_id_buf[1..=id_len].copy_from_slice(&id_bytes[..id_len]);
        std::ptr::copy_nonoverlapping(inline_id_buf.as_ptr(), dest.add(OFFSET_ELEMENT_ID), 16);

        // 8. Set variant byte (2 = destructive/danger, 0 = default)
        if offset_variant < item_size {
            *(dest.add(offset_variant) as *mut u8) = if item.danger { 2 } else { 0 };
        }

        // 9. Register into action registry
        action_registry()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(key, (plugin_id, item, target.clone()));

        vec.len += 1;
    }
}

/// The detour hook for `open_context_menu`.
///
/// Windows x64 ABI: `arg5` (`*mut MenuVec`) is located at `[rsp + 0x28]` on entry.
unsafe extern "C" fn open_context_menu_detour(
    rcx: usize,
    rdx: usize,
    r8: usize,
    r9: usize,
) -> usize {
    let menu_vec_addr = match build::current().menu_vec_arg {
        MenuVecArg::Arg5Stack => {
            let sp: usize;
            std::arch::asm!("mov {}, rsp", out(reg) sp);
            let arg5_ptr = (sp + 0x28) as *const usize;
            if is_readable(arg5_ptr as usize, 8) {
                *arg5_ptr
            } else {
                0
            }
        }
        MenuVecArg::Arg2Rdx => rdx,
    };
    pv_log!(
        LogCategory::ContextMenu,
        LogLevel::Trace,
        "pv-loader/context_menu",
        "open_context_menu detour rcx={rcx:#x} rdx={rdx:#x} r8={r8:#x} r9={r9:#x} vec_addr={menu_vec_addr:#x}"
    );
    if menu_vec_addr != 0 && is_writable(menu_vec_addr, std::mem::size_of::<MenuVec>()) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let vec = &mut *(menu_vec_addr as *mut MenuVec);
            pv_log!(
                LogCategory::ContextMenu,
                LogLevel::Trace,
                "pv-loader/context_menu",
                "menu vec ptr={:?} len={} cap={}",
                vec.ptr,
                vec.len,
                vec.cap
            );
            inject_custom_items(vec);
        }));
    } else {
        pv_log!(
            LogCategory::ContextMenu,
            LogLevel::Warn,
            "pv-loader/context_menu",
            "open_context_menu detour could not access menu vec addr={menu_vec_addr:#x}"
        );
    }

    if let Some(&tramp_addr) = TRAMPOLINE.get() {
        // `0x0633_bf23` writes `[rcx]` and returns the sret pointer in `rax`; pass it through.
        let orig_fn: unsafe extern "C" fn(usize, usize, usize, usize) -> usize =
            std::mem::transmute(tramp_addr);
        let ret = orig_fn(rcx, rdx, r8, r9);
        pv_log!(
            LogCategory::ContextMenu,
            LogLevel::Trace,
            "pv-loader/context_menu",
            "open_context_menu orig returned {ret:#x}"
        );
        return ret;
    }
    pv_log!(
        LogCategory::ContextMenu,
        LogLevel::Error,
        "pv-loader/context_menu",
        "open_context_menu detour missing trampoline"
    );
    0
}

/// Installs the context menu hook on Phoenix 2.0.101652.
pub fn install(base: usize) -> Result<(), String> {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }

    let prof = build::current();
    let expected = &prof.open_context_menu_prologue;
    let target = match crate::sigscan::resolve_hook(
        base,
        prof.rva_open_context_menu,
        expected,
        prof.open_context_menu_sig,
    ) {
        Ok(addr) => {
            crate::hook_registry::record_ok(
                "open_context_menu",
                prof.rva_open_context_menu,
                addr.saturating_sub(base),
            );
            if addr != base + prof.rva_open_context_menu {
                crate::early_log(format!(
                    "context_menu: auto-relocated open_context_menu RVA {:#x} -> {:#x}",
                    prof.rva_open_context_menu,
                    addr.saturating_sub(base)
                ));
            }
            addr
        }
        Err(e) => {
            crate::hook_registry::record_err(
                "open_context_menu",
                prof.rva_open_context_menu,
                &e,
            );
            INSTALLED.store(false, Ordering::Release);
            pv_log!(
                LogCategory::Hook,
                LogLevel::Error,
                "pv-loader/context_menu",
                "open_context_menu resolve failed rva={:#x} error={e}",
                prof.rva_open_context_menu
            );
            return Err(format!("open_context_menu: {e}"));
        }
    };
    let grow_target = base + prof.rva_vec_menu_grow_one;

    // Set grow_one helper
    let grow_fn: GrowOneFn = unsafe { std::mem::transmute(grow_target) };
    let _ = GROW_ONE.set(grow_fn);

    // Allocate page for detour & trampoline
    let page = match crate::detour::alloc_exec_page_err("context menu detour") {
        Ok(p) => p,
        Err(e) => {
            INSTALLED.store(false, Ordering::Release);
            return Err(e);
        }
    };

    let page_addr = page as usize;
    let trampoline_addr = page_addr + 0x80;

    let trampoline = encode_trampoline(expected, (target + expected.len()) as u64);
    unsafe {
        std::ptr::copy_nonoverlapping(
            trampoline.as_ptr(),
            trampoline_addr as *mut u8,
            trampoline.len(),
        );
    }
    let _ = TRAMPOLINE.set(trampoline_addr);

    // Patch function entry with 12-byte absolute jump to open_context_menu_detour
    let patch = encode_abs_jmp_rax(open_context_menu_detour as *const () as usize as u64);
    apply_patch(target, &patch)?;

    pv_log!(
        LogCategory::Hook,
        LogLevel::Info,
        "pv-loader/context_menu",
        "open_context_menu hook installed target={target:#x} rva={:#x} grow_fn={grow_target:#x} page={page_addr:#x}",
        target.saturating_sub(base)
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_message_menu_correctly() {
        let labels = vec![
            "Reply".to_string(),
            "Pin Message".to_string(),
            "Copy Message Link".to_string(),
        ];
        let target = classify_menu(&labels);
        assert_eq!(target.kind, ContextMenuKind::Message);
    }

    #[test]
    fn classifies_zh_tw_menus_correctly() {
        let dm = vec![
            "\u{6a19}\u{793a}\u{70ba}\u{5df2}\u{8b80}".to_string(),
            "\u{91d8}\u{9078}".to_string(),
            "\u{500b}\u{4eba}\u{8cc7}\u{6599}".to_string(),
            "\u{95dc}\u{9589}\u{79c1}\u{4eba}\u{8a0a}\u{606f}".to_string(),
        ];
        // Note: "\u{91d8}\u{9078}" is also on Message menus, so verify a pure DM/user menu:
        let user_dm = vec![
            "\u{500b}\u{4eba}\u{8cc7}\u{6599}".to_string(),
            "\u{958b}\u{59cb}\u{901a}\u{8a71}".to_string(),
            "\u{95dc}\u{9589}\u{79c1}\u{4eba}\u{8a0a}\u{606f}".to_string(),
        ];
        assert_eq!(classify_menu(&user_dm).kind, ContextMenuKind::User);
        assert_eq!(classify_menu(&dm).kind, ContextMenuKind::User);

        let msg = vec![
            "\u{56de}\u{8986}".to_string(),
            "\u{8907}\u{88fd}\u{6587}\u{5b57}".to_string(),
            "\u{6aa2}\u{8209}\u{8a0a}\u{606f}".to_string(),
        ];
        assert_eq!(classify_menu(&msg).kind, ContextMenuKind::Message);

        let ch = vec!["\u{6a19}\u{793a}\u{70ba}\u{5df2}\u{8b80}".to_string(), "\u{975c}\u{97f3}\u{983b}\u{9053}".to_string()];
        assert_eq!(classify_menu(&ch).kind, ContextMenuKind::Channel);
    }

    #[test]
    fn non_local_message_button_filter_strips_reactions_and_keeps_local() {
        const SAMPLES: &[&str] = &[
            "Edit Message",
            "Reply",
            "Forward",
            "Copy Text",
            "Pin Message",
            "Add Reaction",
            "View Reactions",
            "Add Emoji",
            "Create Thread",
            "Mark Unread",
            "Report Message",
            "Publish",
            "Apps",
            "Bookmark",
            "Create Reminder",
            "Delete Message",
            "Copy Message ID",
        ];
        assert!(is_non_local_message_button("View Reactions"));
        assert!(is_non_local_message_button("Add Reaction"));
        assert!(is_non_local_message_button("Add Emoji"));
        assert!(is_non_local_message_button("\u{65b0}\u{589e}\u{53cd}\u{61c9}"));
        assert!(is_non_local_message_button("\u{6aa2}\u{8996}\u{53cd}\u{61c9}"));
        assert!(is_non_local_message_button("\u{52a0}\u{5165}\u{8868}\u{60c5}\u{7b26}\u{865f}"));
        assert!(is_non_local_message_button("\u{66f8}\u{7c64}"));
        assert!(is_non_local_message_button("\u{63d0}\u{9192}"));
        assert!(is_non_local_message_button("\u{8f49}\u{767c}"));
        assert!(!is_non_local_message_button("Copy Text"));
        assert!(!is_non_local_message_button("Copy Message ID"));
        assert!(!is_non_local_message_button("\u{8907}\u{88fd}\u{6587}\u{5b57}"));
        assert!(!is_non_local_message_button("\u{8907}\u{88fd}\u{8a0a}\u{606f} ID"));
        let kept: Vec<&&str> = SAMPLES.iter().filter(|s| !is_non_local_message_button(s)).collect();
        assert_eq!(kept, vec![&"Copy Text", &"Copy Message ID"]);
    }

    #[test]
    fn classifies_user_menu_correctly() {
        let labels = vec![
            "Profile".to_string(),
            "Mention".to_string(),
            "Call".to_string(),
        ];
        let target = classify_menu(&labels);
        assert_eq!(target.kind, ContextMenuKind::User);
    }

    #[test]
    fn menu_item_size_and_offsets_match_abi() {
        assert_eq!(build::PROFILE_101652.menu_item_size, 0x218);
        assert_eq!(build::PROFILE_101989.menu_item_size, 0x220);
        assert_eq!(OFFSET_TAG, 0x00);
        assert_eq!(OFFSET_SLOT_KIND, 0x08);
        assert_eq!(OFFSET_CLOSURE_DATA, 0x10);
        assert_eq!(OFFSET_VTABLE, 0x18);
        assert_eq!(OFFSET_LABEL, 0xb0);
        assert_eq!(OFFSET_ELEMENT_ID, 0xc8);
        assert_eq!(build::PROFILE_101652.menu_offset_variant, 0x206);
        assert_eq!(build::PROFILE_101989.menu_offset_variant, 0x20e);

        let vt = menu_item_vtable();
        assert_eq!(vt[1], 16, "vtable slot 1 must be size of CustomActionClosure");
        assert_eq!(vt[2], 8, "vtable slot 2 must be align of CustomActionClosure");
        assert_eq!(vt[3], vt[4], "call_once and call_mut must match");
        assert_eq!(vt[4], vt[5], "call_mut and call must match");
    }

    #[test]
    fn synthesized_menu_action_item_layout_valid() {
        let item_size = build::current().menu_item_size;
        let mut buf = vec![0xccu8; item_size * 6];

        // `inject_custom_items` reads plugin enable flags from `host_state()`, which
        // loads `PV_CONFIG`/the user's local config. Keep this unit test deterministic
        // regardless of the machine's config.toml by enabling messageLogger for the test.
        let prev_enabled = {
            let mut hs = crate::host_state().lock().unwrap();
            let prev = hs.config.is_enabled("messageLogger", false);
            hs.config.set_enabled("messageLogger", true);
            prev
        };

        unsafe {
            let mut vec = MenuVec {
                cap: 6,
                ptr: buf.as_mut_ptr(),
                len: 1, // simulates 1 existing item
            };

            // Set up existing item label as Message menu so classify_menu works
            let existing_item = vec.ptr;
            std::ptr::write_bytes(existing_item, 0, item_size);
            let sample_lbl = SharedString::from_owned("Reply".to_string());
            *(existing_item.add(OFFSET_LABEL) as *mut SharedString) = sample_lbl;

            inject_custom_items(&mut vec);

            if let Ok(mut hs) = crate::host_state().lock() {
                hs.config.set_enabled("messageLogger", prev_enabled);
            }

            // Verify injected items
            assert!(vec.len > 1, "custom items should be injected into message menu");
            for i in 1..vec.len {
                let item = vec.ptr.add(i * item_size);
                // 1. Tag == 2 (MenuItem::Action)
                let tag = *(item.add(OFFSET_TAG) as *const u64);
                assert_eq!(tag, 2, "item {i} tag must be MenuItem::Action (2)");

                // 2. Slot kind == 0
                let slot_kind = *(item.add(OFFSET_SLOT_KIND) as *const u64);
                assert_eq!(slot_kind, 0, "item {i} slot kind must be 0");

                // 3. RcBox pointer
                let rc_ptr = *(item.add(OFFSET_CLOSURE_DATA) as *const usize);
                assert_ne!(rc_ptr, 0, "closure RcBox pointer must be non-null");

                // 4. Vtable pointer
                let vt_ptr = *(item.add(OFFSET_VTABLE) as *const usize);
                assert_eq!(vt_ptr, menu_item_vtable().as_ptr() as usize);

                // 5. SharedString static form (form == 0x18)
                let form = *item.add(OFFSET_LABEL);
                assert_eq!(form, 0x18, "SharedString form byte must be 0x18 (static)");

                // 6. Element ID prefix
                let id_len = *item.add(OFFSET_ELEMENT_ID);
                assert!(id_len > 0 && id_len <= 15, "element_id len must be 1..=15");

                // 7. Verify None sentinels for optional props fields
                assert_eq!(*(item.add(0x20) as *const i64), -2, "item+0x20 must be -2 (None)");
                assert_eq!(*item.add(0x88), 2, "item+0x88 must be 2 (None)");
                assert_eq!(*item.add(0xa8), 0xff, "item+0xa8 must be 0xff (None)");
                for &off in &[0xe0usize, 0xf8, 0x110, 0x128, 0x140, 0x158, 0x178] {
                    if off < item_size {
                        assert_eq!(*item.add(off), 0xff, "item+{off:#x} must be 0xff (None)");
                    }
                }
                if 0x1a8 + 8 <= item_size {
                    assert_eq!(*(item.add(0x1a8) as *const u64), 0, "item+0x1a8 must be 0");
                }
                if 0x1f0 + 8 <= item_size {
                    assert_eq!(*(item.add(0x1f0) as *const u64), 0, "item+0x1f0 must be 0");
                }
                if 0x1f8 + 8 <= item_size {
                    let left_icon = *(item.add(0x1f8) as *const u16);
                    let right_icon = *(item.add(0x1fe) as *const u16);
                    assert!(
                        left_icon == 0xFFFF || left_icon < 713,
                        "item+0x1f8 left icon index must be None (0xFFFF) or < 713, got {left_icon}"
                    );
                    assert_eq!(right_icon, 0xFFFF, "item+0x1fe right icon must be 0xFFFF (None)");
                }
            }
        }
    }
}
