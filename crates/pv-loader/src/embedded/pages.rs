//! Settings page builders for the 7 Vencord embedded GPUI tabs.
//!
//! Mirrors upstream Vencord (`../Vencord/src/plugins/_core/settings.tsx` and
//! `../Vencord/src/components/settings/tabs/`, GPL-3.0-or-later), wired to
//! `pv-core` and `pv-plugins` (`host_state()`, `plugin_chain()`,
//! `save_config_to_env()`, `mark_theme_dirty()`).

use super::gpui::{notify_redraw, register_handlers, AnySlot, Builders, SharedString};
use super::selection::{VencordPage, SELECTION};
use super::style::{
    Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_SPACE_BETWEEN, WEIGHT_BOLD,
    WEIGHT_SEMIBOLD,
};
use crate::{
    build, ensure_quickcss_file, export_settings_json, host_state, import_settings_json,
    list_local_themes, mark_theme_dirty, open_path_in_shell, plugin_chain,
    refresh_theme_overlay_from_host, reload_quickcss, save_config_to_env, settings_dir, themes_dir,
};
use pv_core::{
    show_confirm_dialog, show_message_box, ModalActionVariant, SettingValue,
};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

// Callback key spaces (disjoint, <= MAX_CALLBACKS = 4096 total).
const KEY_TAB_BASE: u64 = 100; // + 1..=8
const KEY_QUICK_LOG: u64 = 200;
const KEY_QUICK_WIN32_UI: u64 = 201;
const KEY_QUICK_ANALYTICS: u64 = 202;
const KEY_QUICK_BADGE_TRACK: u64 = 203;
const KEY_ENABLE_CSS: u64 = 204;
const KEY_DONATE_INFO: u64 = 205;
const KEY_OPEN_SOURCE: u64 = 206;
const KEY_NOTIF_SETTINGS: u64 = 207;
const KEY_UPDATER_BUILD_INFO: u64 = 208;
const KEY_CLOUD_INFO: u64 = 209;
const KEY_FILTER_ALL: u64 = 210;
const KEY_FILTER_ENABLED: u64 = 211;
const KEY_FILTER_DISABLED: u64 = 212;
const KEY_PLUGIN_UI_ELEMENTS: u64 = 213;
const KEY_PLUGIN_RESTART_NOTICE: u64 = 214;
const KEY_FILTER_DROPDOWN_TOGGLE: u64 = 215;
const KEY_FILTER_FAVORITES: u64 = 216;
const KEY_PLUGIN_MODAL_CLOSE: u64 = 217;
const KEY_PLUGIN_MODAL_FAVORITE: u64 = 218;
const KEY_PLUGIN_MODAL_SOURCE: u64 = 219;
const KEY_CLEAR_THEME: u64 = 220;
const KEY_THEME_TAB_LOCAL: u64 = 221;
const KEY_THEME_TAB_ONLINE: u64 = 222;
const KEY_OPEN_SETTINGS_DIR: u64 = 223;
const KEY_OPEN_THEMES_DIR: u64 = 224;
const KEY_EDIT_QUICKCSS: u64 = 225;
const KEY_RELOAD_THEMES: u64 = 226;
const KEY_BACKUP_EXPORT: u64 = 227;
const KEY_BACKUP_IMPORT: u64 = 228;
const KEY_PLUGIN_SEARCH_FOCUS: u64 = 229;
const KEY_PLUGIN_SEARCH_CLEAR: u64 = 230;
const KEY_MCP_TOGGLE_SERVER: u64 = 240;
const KEY_MCP_MODE_UI: u64 = 241;
const KEY_MCP_MODE_API: u64 = 242;
const KEY_MCP_TOGGLE_READONLY: u64 = 243;
const KEY_MCP_TOGGLE_APPROVAL: u64 = 244;
const KEY_MCP_TOGGLE_AUDIT: u64 = 245;
const KEY_MCP_TTL_DEC: u64 = 246;
const KEY_MCP_TTL_INC: u64 = 247;
const KEY_MCP_PORT_DEC: u64 = 248;
const KEY_MCP_PORT_INC: u64 = 249;
const KEY_MCP_TEST_QUEUED_APPROVAL: u64 = 250;
const KEY_MCP_CLEAR_AUDIT: u64 = 251;
const KEY_MCP_PHRASE_FOCUS: u64 = 252;
const KEY_MCP_PHRASE_CLEAR: u64 = 253;
const KEY_MCP_APPROVE_BASE: u64 = 700; // + idx (max 50)
const KEY_MCP_DENY_BASE: u64 = 760; // + idx (max 50)
const KEY_THEME_PRESET_BASE: u64 = 300; // + idx
const KEY_THEME_FILE_BASE: u64 = 600; // + idx in list_local_themes() (disjoint from modal.rs 500..582)
const KEY_PLUGIN_TOGGLE_BASE: u64 = 1000; // + plugin index
const KEY_PLUGIN_SELECT_BASE: u64 = 2000; // + plugin index
const KEY_SETTING_TOGGLE_BASE: u64 = 3000; // + setting idx for selected plugin
const KEY_SETTING_INT_DEC_BASE: u64 = 3200; // + setting idx
const KEY_SETTING_INT_INC_BASE: u64 = 3300; // + setting idx
const KEY_SETTING_CHOICE_BASE: u64 = 3400; // + setting_idx * 16 + choice_idx (max 32 settings * 16 choices)
const KEY_PLUGIN_ACTION_BASE: u64 = 4000; // + action_idx for selected plugin (max 32 actions)

const THEME_PRESETS: [&str; 4] = ["Default (None)", "Dark", "Light", "Midnight"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum PluginFilter {
    All,
    Favorites,
    Enabled,
    Disabled,
}

impl PluginFilter {
    fn label(self) -> &'static str {
        match self {
            Self::All => "Show All",
            Self::Favorites => "Show Favorites",
            Self::Enabled => "Show Enabled",
            Self::Disabled => "Show Disabled",
        }
    }
}

static HANDLERS_INIT: AtomicBool = AtomicBool::new(false);
static PLUGIN_FILTER: AtomicU8 = AtomicU8::new(0);
static FILTER_DROPDOWN_OPEN: AtomicBool = AtomicBool::new(false);
static THEME_SUBTAB: AtomicU8 = AtomicU8::new(0); // 0 = Local, 1 = Online
static RESTART_REQUIRED: AtomicBool = AtomicBool::new(false);
static SELECTED_PLUGIN: Mutex<Option<usize>> = Mutex::new(None);
static LAST_ACTION_STATUS: Mutex<Option<String>> = Mutex::new(None);
static PLUGIN_SEARCH_FOCUSED: AtomicBool = AtomicBool::new(false);
static PLUGIN_SEARCH_QUERY: Mutex<String> = Mutex::new(String::new());
static MCP_APPROVE_PHRASE: Mutex<String> = Mutex::new(String::new());
static MCP_PHRASE_FOCUSED: AtomicBool = AtomicBool::new(false);
static MCP_FEEDBACK: Mutex<Option<String>> = Mutex::new(None);
static SEARCH_SUBCLASS_HWND: AtomicUsize = AtomicUsize::new(0);
static SEARCH_ORIG_WNDPROC: AtomicIsize = AtomicIsize::new(0);
static SEARCH_HIGH_SURROGATE: std::sync::atomic::AtomicU16 =
    std::sync::atomic::AtomicU16::new(0);

const GWLP_WNDPROC: i32 = -4;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_RBUTTONDOWN: u32 = 0x0204;
const VK_RETURN: usize = 0x0D;
const VK_ESCAPE: usize = 0x1B;
const VK_CONTROL: i32 = 0x11;
const VK_V: usize = 0x56;
const CF_UNICODETEXT: u32 = 13;

#[link(name = "user32")]
extern "system" {
    fn GetActiveWindow() -> *mut std::ffi::c_void;
    fn GetForegroundWindow() -> *mut std::ffi::c_void;
    fn SetWindowLongPtrW(
        hwnd: *mut std::ffi::c_void,
        n_index: i32,
        new_long: isize,
    ) -> isize;
    fn CallWindowProcW(
        prev: isize,
        hwnd: *mut std::ffi::c_void,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize;
    fn GetKeyState(n_virt_key: i32) -> i16;
    fn OpenClipboard(hwnd: *mut std::ffi::c_void) -> i32;
    fn GetClipboardData(format: u32) -> *mut std::ffi::c_void;
    fn CloseClipboard() -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GlobalLock(hmem: *mut std::ffi::c_void) -> *const u16;
    fn GlobalUnlock(hmem: *mut std::ffi::c_void) -> i32;
}

unsafe fn read_clipboard_text() -> Option<String> {
    if OpenClipboard(std::ptr::null_mut()) == 0 {
        return None;
    }
    let h = GetClipboardData(CF_UNICODETEXT);
    let out = if !h.is_null() {
        let ptr = GlobalLock(h);
        if !ptr.is_null() {
            let mut len = 0usize;
            while *ptr.add(len) != 0 && len < 4096 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let s = String::from_utf16_lossy(slice);
            GlobalUnlock(h);
            Some(s)
        } else {
            None
        }
    } else {
        None
    };
    CloseClipboard();
    out
}

fn append_search_char(ch: char) {
    if let Ok(mut q) = PLUGIN_SEARCH_QUERY.lock() {
        if q.chars().count() < 120 {
            q.push(ch);
        }
    }
}

fn append_mcp_phrase_char(ch: char) {
    if let Ok(mut q) = MCP_APPROVE_PHRASE.lock() {
        if q.chars().count() < 16 && !ch.is_control() {
            q.push(ch.to_ascii_uppercase());
        }
    }
}

fn paste_into_search(clip: &str) {
    if let Ok(mut q) = PLUGIN_SEARCH_QUERY.lock() {
        for ch in clip.chars() {
            if !ch.is_control() && q.chars().count() < 120 {
                q.push(ch);
            }
        }
    }
}

fn paste_into_mcp_phrase(clip: &str) {
    if let Ok(mut q) = MCP_APPROVE_PHRASE.lock() {
        for ch in clip.chars() {
            if !ch.is_control() && q.chars().count() < 16 {
                q.push(ch.to_ascii_uppercase());
            }
        }
    }
}

fn unfocus_text_inputs() {
    PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
    MCP_PHRASE_FOCUSED.store(false, Ordering::Release);
    SEARCH_HIGH_SURROGATE.store(0, Ordering::Release);
}

unsafe extern "system" fn search_wnd_proc(
    hwnd: *mut std::ffi::c_void,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    let orig = SEARCH_ORIG_WNDPROC.load(Ordering::Acquire);
    let search_focused = PLUGIN_SEARCH_FOCUSED.load(Ordering::Acquire);
    let mcp_focused = MCP_PHRASE_FOCUSED.load(Ordering::Acquire);
    if !search_focused && !mcp_focused {
        return if orig != 0 {
            CallWindowProcW(orig, hwnd, msg, wparam, lparam)
        } else {
            0
        };
    }

    match msg {
        WM_KILLFOCUS | WM_LBUTTONDOWN | WM_RBUTTONDOWN => {
            unfocus_text_inputs();
            notify_redraw();
        }
        WM_KEYDOWN => {
            if wparam == VK_ESCAPE || wparam == VK_RETURN {
                unfocus_text_inputs();
                notify_redraw();
                return 0;
            }
            if wparam == VK_V && GetKeyState(VK_CONTROL) < 0 {
                if let Some(clip) = read_clipboard_text() {
                    if search_focused {
                        paste_into_search(&clip);
                    } else {
                        paste_into_mcp_phrase(&clip);
                    }
                    notify_redraw();
                }
                return 0;
            }
        }
        WM_CHAR => {
            let code = wparam as u32;
            if code == 0x08 {
                SEARCH_HIGH_SURROGATE.store(0, Ordering::Release);
                if search_focused {
                    if let Ok(mut q) = PLUGIN_SEARCH_QUERY.lock() {
                        q.pop();
                    }
                } else if let Ok(mut q) = MCP_APPROVE_PHRASE.lock() {
                    q.pop();
                }
                notify_redraw();
                return 0;
            }
            if code == 0x0D || code == 0x1B || code < 0x20 || code == 0x7F {
                return 0;
            }
            if !search_focused {
                if let Some(ch) = char::from_u32(code) {
                    append_mcp_phrase_char(ch);
                    notify_redraw();
                }
                return 0;
            }
            let unit = code as u16;
            if (0xD800..=0xDBFF).contains(&unit) {
                SEARCH_HIGH_SURROGATE.store(unit, Ordering::Release);
                return 0;
            }
            let ch_opt = if (0xDC00..=0xDFFF).contains(&unit) {
                let hi = SEARCH_HIGH_SURROGATE.swap(0, Ordering::AcqRel);
                if (0xD800..=0xDBFF).contains(&hi) {
                    let cp = 0x10000 + (((hi as u32 - 0xD800) << 10) | (unit as u32 - 0xDC00));
                    char::from_u32(cp)
                } else {
                    None
                }
            } else {
                SEARCH_HIGH_SURROGATE.store(0, Ordering::Release);
                char::from_u32(code)
            };
            if let Some(ch) = ch_opt {
                append_search_char(ch);
                notify_redraw();
            }
            return 0;
        }
        _ => {}
    }

    if orig != 0 {
        CallWindowProcW(orig, hwnd, msg, wparam, lparam)
    } else {
        0
    }
}

fn ensure_search_wndproc_installed() {
    unsafe {
        let mut hwnd = GetActiveWindow();
        if hwnd.is_null() {
            hwnd = GetForegroundWindow();
        }
        if hwnd.is_null() {
            return;
        }
        let hwnd_addr = hwnd as usize;
        if SEARCH_SUBCLASS_HWND.load(Ordering::Acquire) == hwnd_addr {
            return;
        }
        if SEARCH_SUBCLASS_HWND
            .compare_exchange(0, hwnd_addr, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            let prev = SetWindowLongPtrW(
                hwnd,
                GWLP_WNDPROC,
                search_wnd_proc as *const () as usize as isize,
            );
            if prev != 0 {
                SEARCH_ORIG_WNDPROC.store(prev, Ordering::Release);
            } else {
                SEARCH_SUBCLASS_HWND.store(0, Ordering::Release);
            }
        }
    }
}

fn current_search_query() -> String {
    PLUGIN_SEARCH_QUERY
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

fn current_mcp_phrase() -> String {
    MCP_APPROVE_PHRASE
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

fn set_mcp_feedback(msg: impl Into<String>) {
    if let Ok(mut g) = MCP_FEEDBACK.lock() {
        *g = Some(msg.into());
    }
}

fn current_mcp_feedback() -> Option<String> {
    MCP_FEEDBACK.lock().ok().and_then(|g| g.clone())
}

fn clip_chars(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(max).collect();
        out.push_str("...");
        out
    }
}

fn compact_json(value: &serde_json::Value, max: usize) -> String {
    let text = serde_json::to_string(value).unwrap_or_default();
    clip_chars(&text, max)
}

unsafe fn build_badge(b: &Builders, text: String, bg: Hsla) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.padding = Some([4.0, 10.0, 4.0, 10.0]);
    st.radius = Some(10.0);
    st.background = Some(bg);
    let txt = styled_text(b, SharedString::from_owned(text), 12.0, TEXT_PRIMARY);
    b.div_box(Some(false), Some(&st), None, vec![txt])
}

/// Pending approval ids newest first (capped to the 10 rows shown in the UI),
/// used by both the GPUI builder and its click handlers so indices stay aligned.
fn mcp_pending_ids(state: &super::mcp::McpState) -> Vec<String> {
    state
        .approval_order
        .iter()
        .rev()
        .filter(|id| {
            state
                .approvals
                .get(*id)
                .is_some_and(|r| r.status == super::mcp::ApprovalStatus::Pending)
        })
        .take(10)
        .cloned()
        .collect()
}

pub(crate) fn plugin_matches_query(meta: &pv_core::PluginMeta, query_lower: &str) -> bool {
    if query_lower.is_empty() {
        return true;
    }
    meta.name.to_lowercase().contains(query_lower)
        || meta.id.to_lowercase().contains(query_lower)
        || meta.description.to_lowercase().contains(query_lower)
}

pub fn ensure_handlers_registered() {
    if !HANDLERS_INIT.swap(true, Ordering::AcqRel) {
        register_handlers(handle_click, handle_switch);
    }
}

fn set_status(msg: impl Into<String>) {
    if let Ok(mut g) = LAST_ACTION_STATUS.lock() {
        *g = Some(msg.into());
    }
}

fn current_filter() -> PluginFilter {
    match PLUGIN_FILTER.load(Ordering::Acquire) {
        1 => PluginFilter::Enabled,
        2 => PluginFilter::Disabled,
        3 => PluginFilter::Favorites,
        _ => PluginFilter::All,
    }
}

fn is_plugin_favorite(config: &pv_core::Config, plugin_id: &str) -> bool {
    config
        .plugins
        .get(plugin_id)
        .and_then(|p| p.settings.get("isFavorite"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

fn handle_click(key: u64) {
    if super::modal::handle_modal_click(key) {
        return;
    }
    if key != KEY_PLUGIN_SEARCH_FOCUS && key != KEY_PLUGIN_SEARCH_CLEAR {
        PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
    }
    if key != KEY_MCP_PHRASE_FOCUS && key != KEY_MCP_PHRASE_CLEAR {
        MCP_PHRASE_FOCUSED.store(false, Ordering::Release);
    }
    match key {
        KEY_PLUGIN_SEARCH_FOCUS => {
            ensure_search_wndproc_installed();
            PLUGIN_SEARCH_FOCUSED.store(true, Ordering::Release);
            notify_redraw();
        }
        KEY_PLUGIN_SEARCH_CLEAR => {
            if let Ok(mut q) = PLUGIN_SEARCH_QUERY.lock() {
                q.clear();
            }
            ensure_search_wndproc_installed();
            PLUGIN_SEARCH_FOCUSED.store(true, Ordering::Release);
            notify_redraw();
        }
        k if (KEY_TAB_BASE + 1..=KEY_TAB_BASE + 8).contains(&k) => {
            if let Some(page) = VencordPage::of_number((k - KEY_TAB_BASE) as u8) {
                FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
                SELECTION.select(Some(page));
                notify_redraw();
            }
        }
        KEY_MCP_TOGGLE_SERVER => {
            if super::mcp::is_server_running() {
                super::mcp::stop_server();
                set_status("MCP server stopped.");
                set_mcp_feedback("MCP server stopped.");
            } else {
                match super::mcp::start_server() {
                    Ok(port) => {
                        set_status(format!(
                            "MCP server listening on 127.0.0.1:{port}/mcp (no HTML)."
                        ));
                        set_mcp_feedback(format!(
                            "MCP server listening on http://127.0.0.1:{port}/mcp (JSON-RPC 2.0, loopback only)."
                        ));
                    }
                    Err(e) => {
                        if let Ok(mut s) = super::mcp::mcp_state().lock() {
                            s.last_error = Some(e.clone());
                        }
                        set_status(format!("MCP start failed: {e}"));
                        set_mcp_feedback(format!("MCP start failed: {e}"));
                    }
                }
            }
            notify_redraw();
        }
        KEY_MCP_MODE_UI => {
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                s.config.mode = super::mcp::McpMode::UiInteraction;
                s.push_audit("mode_changed", serde_json::json!({"mode": "ui_interaction"}));
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback("Interaction method: UI Interaction (Recommended). API tools are disabled until you switch back; the GUI backend is queued for TODO E3.");
            notify_redraw();
        }
        KEY_MCP_MODE_API => {
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                s.config.mode = super::mcp::McpMode::ApiRequest;
                s.push_audit("mode_changed", serde_json::json!({"mode": "api_request"}));
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback("Interaction method: API Requests (Risky). Mutating calls still stop at the approval gate.");
            notify_redraw();
        }
        KEY_MCP_TOGGLE_READONLY => {
            let mut ro = false;
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                s.config.read_only = !s.config.read_only;
                ro = s.config.read_only;
                s.push_audit(
                    "setting_changed",
                    serde_json::json!({"setting": "read_only", "value": ro}),
                );
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(format!(
                "Read-Only mode {}.",
                if ro { "ON (mutating tools blocked)" } else { "OFF (mutating tools need approval)" }
            ));
            notify_redraw();
        }
        KEY_MCP_TOGGLE_APPROVAL => {
            let mut ra = false;
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                s.config.require_approval = !s.config.require_approval;
                ra = s.config.require_approval;
                s.push_audit(
                    "setting_changed",
                    serde_json::json!({"setting": "require_approval", "value": ra}),
                );
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(format!(
                "Require Approval {}.",
                if ra { "ON (recommended)" } else { "OFF (mutating tools execute immediately)" }
            ));
            notify_redraw();
        }
        KEY_MCP_TOGGLE_AUDIT => {
            let mut ae = false;
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                s.config.audit_enabled = !s.config.audit_enabled;
                ae = s.config.audit_enabled;
                s.push_audit(
                    "setting_changed",
                    serde_json::json!({"setting": "audit_enabled", "value": ae}),
                );
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(format!("Audit Log {}.", if ae { "ON" } else { "OFF" }));
            notify_redraw();
        }
        KEY_MCP_TTL_DEC => {
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                let cur = s.config.clamped_ttl();
                s.config.approval_ttl_secs = cur
                    .saturating_sub(30)
                    .max(super::mcp::MIN_APPROVAL_TTL_SECS);
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            notify_redraw();
        }
        KEY_MCP_TTL_INC => {
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                let cur = s.config.clamped_ttl();
                s.config.approval_ttl_secs = cur
                    .saturating_add(30)
                    .min(super::mcp::MAX_APPROVAL_TTL_SECS);
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            notify_redraw();
        }
        KEY_MCP_PORT_DEC => {
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                if s.config.bind_port > 1025 {
                    s.config.bind_port -= 1;
                    let _ = super::mcp::save_mcp_config(&s.config);
                }
            }
            notify_redraw();
        }
        KEY_MCP_PORT_INC => {
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                if s.config.bind_port < 65534 {
                    s.config.bind_port += 1;
                    let _ = super::mcp::save_mcp_config(&s.config);
                }
            }
            notify_redraw();
        }
        KEY_MCP_TEST_QUEUED_APPROVAL => {
            let mut queued_id = None;
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let req = s.create_approval(
                    "send_message",
                    "POST",
                    "/channels/{channel_id}/messages",
                    super::mcp::RiskLevel::Write,
                    "synthetic test approval (no channel_id; cannot send)".to_string(),
                    serde_json::json!({ "content": "[test] approval gate check", "dry_run": true }),
                    now,
                );
                queued_id = Some(req.id);
            }
            set_mcp_feedback(match queued_id {
                Some(id) => format!("Queued synthetic test approval {id}. Approving it only produces a validation error."),
                None => "Unable to queue test approval (state lock unavailable).".to_string(),
            });
            notify_redraw();
        }
        KEY_MCP_CLEAR_AUDIT => {
            super::mcp::clear_audit_log();
            set_mcp_feedback("Audit log cleared.");
            notify_redraw();
        }
        KEY_MCP_PHRASE_FOCUS => {
            ensure_search_wndproc_installed();
            PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
            MCP_PHRASE_FOCUSED.store(true, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_PHRASE_CLEAR => {
            if let Ok(mut p) = MCP_APPROVE_PHRASE.lock() {
                p.clear();
            }
            ensure_search_wndproc_installed();
            PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
            MCP_PHRASE_FOCUSED.store(true, Ordering::Release);
            notify_redraw();
        }
        k if (KEY_MCP_APPROVE_BASE..KEY_MCP_APPROVE_BASE + 50).contains(&k) => {
            let idx = (k - KEY_MCP_APPROVE_BASE) as usize;
            let target = super::mcp::mcp_state()
                .lock()
                .ok()
                .and_then(|s| mcp_pending_ids(&s).get(idx).cloned());
            if let Some(id) = target {
                let phrase = current_mcp_phrase();
                match super::mcp::ui_approve(&id, Some(phrase.trim())) {
                    Ok(req) => {
                        if let Ok(mut p) = MCP_APPROVE_PHRASE.lock() {
                            p.clear();
                        }
                        set_mcp_feedback(format!(
                            "Approved {} ({}). Executing in the background; see history below.",
                            req.id, req.tool
                        ));
                    }
                    Err(code) => {
                        let msg = super::mcp::approval_error_message(&code);
                        set_mcp_feedback(format!("Cannot approve {id}: {msg}"));
                    }
                }
            }
            notify_redraw();
        }
        k if (KEY_MCP_DENY_BASE..KEY_MCP_DENY_BASE + 50).contains(&k) => {
            let idx = (k - KEY_MCP_DENY_BASE) as usize;
            let target = super::mcp::mcp_state()
                .lock()
                .ok()
                .and_then(|s| mcp_pending_ids(&s).get(idx).cloned());
            if let Some(id) = target {
                match super::mcp::ui_deny(&id) {
                    Ok(req) => set_mcp_feedback(format!("Denied {} ({}).", req.id, req.tool)),
                    Err(code) => {
                        let msg = super::mcp::approval_error_message(&code);
                        set_mcp_feedback(format!("Cannot deny {id}: {msg}"));
                    }
                }
            }
            notify_redraw();
        }
        KEY_QUICK_WIN32_UI => {
            crate::ui::spawn_settings_ui_thread();
            set_status("Opened standalone Vencord Settings window (Ctrl+Shift+V).");
            notify_redraw();
        }
        KEY_QUICK_LOG => {
            let body = host_state()
                .lock()
                .map(|h| {
                    if h.logs.is_empty() {
                        "No notifications or plugin events have been logged in this session yet.\n\nLoader log file: %LOCALAPPDATA%\\DiscordPhoenix\\pv-loader.log".to_string()
                    } else {
                        let start = h.logs.len().saturating_sub(30);
                        h.logs[start..].join("\n")
                    }
                })
                .unwrap_or_else(|_| "Unable to read session log buffer.".to_string());
            show_message_box("Notification Log", &body);
            notify_redraw();
        }
        KEY_DONATE_INFO => {
            show_message_box(
                "Support Vencord / PhoenixVencord",
                "PhoenixVencord is an independent native Rust + GPUI port inspired by upstream Vencord (GPL-3.0-or-later).\n\nUpstream Vencord: https://github.com/Vendicated/Vencord\nPhoenixVencord: https://github.com/Nickyangtpe/PhoenixVencord",
            );
            notify_redraw();
        }
        KEY_OPEN_SOURCE => {
            let url = std::path::Path::new("https://github.com/Nickyangtpe/PhoenixVencord");
            open_path_in_shell(url);
            set_status("Opened PhoenixVencord GitHub repository.");
            notify_redraw();
        }
        KEY_NOTIF_SETTINGS => {
            show_message_box(
                "Notification Settings",
                "In-app notifications on Discord Phoenix use native GPUI modal dialogs.\n\nUse 'View Notification Log' to inspect recent plugin & loader events.",
            );
            notify_redraw();
        }
        KEY_UPDATER_BUILD_INFO => {
            let prof = build::current();
            let (en, total) = host_state()
                .lock()
                .map(|h| {
                    let plugins = plugin_chain().plugins();
                    let en = plugins
                        .iter()
                        .filter(|p| h.config.is_enabled(p.meta().id, p.meta().required))
                        .count();
                    (en, plugins.len())
                })
                .unwrap_or((0, 0));
            show_message_box(
                "Build Information",
                &format!(
                    "PhoenixVencord Native (pv-loader)\nTarget Client: Discord Phoenix {}\nPE TimeDateStamp: {:#010x}\nPE SizeOfImage: {:#010x}\nEnabled Plugins: {}/{}\nSidebar Hook RVA: {:#x}\nSettings Section RVA: {:#x}",
                    prof.build.as_str(),
                    prof.timestamp,
                    prof.size_of_image,
                    en,
                    total,
                    prof.rva_list_call,
                    prof.rva_settings_section
                ),
            );
            notify_redraw();
        }
        KEY_CLOUD_INFO => {
            show_message_box(
                "Cloud Integrations",
                "Vencord Cloud sync is not yet active on native Discord Phoenix builds.\n\nUse 'Backup & Restore' to export or import your settings as JSON locally.",
            );
            notify_redraw();
        }
        KEY_FILTER_ALL => {
            PLUGIN_FILTER.store(0, Ordering::Release);
            FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_FILTER_ENABLED => {
            PLUGIN_FILTER.store(1, Ordering::Release);
            FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_FILTER_DISABLED => {
            PLUGIN_FILTER.store(2, Ordering::Release);
            FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_FILTER_FAVORITES => {
            PLUGIN_FILTER.store(3, Ordering::Release);
            FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_FILTER_DROPDOWN_TOGGLE => {
            let cur = FILTER_DROPDOWN_OPEN.load(Ordering::Acquire);
            FILTER_DROPDOWN_OPEN.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_PLUGIN_MODAL_CLOSE => {
            if let Ok(mut sel) = SELECTED_PLUGIN.lock() {
                *sel = None;
            }
            notify_redraw();
        }
        KEY_PLUGIN_MODAL_FAVORITE => {
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let meta = plugin.meta();
                    if let Ok(mut host) = host_state().lock() {
                        let cur = is_plugin_favorite(&host.config, meta.id);
                        host.config.set_setting(
                            meta.id,
                            "isFavorite",
                            SettingValue::Bool(!cur),
                        );
                    }
                    save_config_to_env();
                    notify_redraw();
                }
            }
        }
        KEY_PLUGIN_MODAL_SOURCE => {
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let src = plugin.meta().vencord_source;
                    let url = format!("https://github.com/Vendicated/Vencord/tree/main/{src}");
                    open_path_in_shell(std::path::Path::new(&url));
                    notify_redraw();
                }
            }
        }
        KEY_PLUGIN_UI_ELEMENTS => {
            show_message_box(
                "Manage plugin UI elements",
                "Chatbar Buttons & Message Popover Buttons\n\nOn Discord Phoenix (native Rust + GPUI), plugin UI actions are integrated directly into native context menus and the Plugins tab.\n\nNo extra chatbar or hover popover buttons are currently registered.",
            );
            notify_redraw();
        }
        KEY_PLUGIN_RESTART_NOTICE => {
            RESTART_REQUIRED.store(false, Ordering::Release);
            show_message_box(
                "Restart Required",
                "One or more changed plugin settings require restarting Discord Phoenix to take full effect.\n\nPlease close and reopen Discord Phoenix when ready.",
            );
            notify_redraw();
        }
        KEY_THEME_TAB_LOCAL => {
            THEME_SUBTAB.store(0, Ordering::Release);
            notify_redraw();
        }
        KEY_THEME_TAB_ONLINE => {
            THEME_SUBTAB.store(1, Ordering::Release);
            notify_redraw();
        }
        KEY_OPEN_SETTINGS_DIR => {
            let dir = settings_dir();
            let _ = std::fs::create_dir_all(&dir);
            open_path_in_shell(&dir);
            set_status(format!("Opened settings folder: {}", dir.display()));
            notify_redraw();
        }
        KEY_OPEN_THEMES_DIR => {
            let dir = themes_dir();
            let _ = std::fs::create_dir_all(&dir);
            open_path_in_shell(&dir);
            set_status(format!("Opened themes folder: {}", dir.display()));
            notify_redraw();
        }
        KEY_EDIT_QUICKCSS => {
            let p = ensure_quickcss_file();
            open_path_in_shell(&p);
            set_status(format!("Opened QuickCSS: {}", p.display()));
            notify_redraw();
        }
        KEY_RELOAD_THEMES => {
            let css_len = reload_quickcss();
            let count = list_local_themes().len();
            set_status(format!(
                "Reloaded {count} local theme(s) & QuickCSS ({css_len} bytes)."
            ));
            notify_redraw();
        }
        KEY_BACKUP_EXPORT => {
            match export_settings_json() {
                Ok(p) => {
                    set_status(format!("Exported settings JSON to {}", p.display()));
                    show_message_box(
                        "Backup Exported",
                        &format!("Settings successfully exported to:\n{}", p.display()),
                    );
                }
                Err(e) => {
                    set_status(format!("Export failed: {e}"));
                    show_message_box("Export Failed", &format!("Failed to export settings:\n{e}"));
                }
            }
            notify_redraw();
        }
        KEY_BACKUP_IMPORT => {
            show_confirm_dialog(
                "Restore Settings Backup",
                "Are you sure you want to restore settings from vencord-backup.json? Current settings will be overwritten.",
                "Restore",
                "Cancel",
                ModalActionVariant::Critical,
                Arc::new(|| {
                    match import_settings_json() {
                        Ok(p) => {
                            set_status(format!("Imported settings JSON from {}", p.display()));
                            show_message_box(
                                "Settings Restored",
                                &format!("Settings successfully restored from:\n{}", p.display()),
                            );
                        }
                        Err(e) => {
                            set_status(format!("Import failed: {e}"));
                            show_message_box(
                                "Restore Failed",
                                &format!("Failed to restore settings:\n{e}"),
                            );
                        }
                    }
                    notify_redraw();
                }),
            );
            notify_redraw();
        }
        KEY_CLEAR_THEME => {
            if let Ok(mut host) = host_state().lock() {
                host.config.theme.base_theme = None;
                host.config.theme.accent_hex = None;
                host.config.theme.colors.clear();
                host.config.theme.css = None;
                host.config.theme.css_file = None;
            }
            save_config_to_env();
            refresh_theme_overlay_from_host();
            mark_theme_dirty();
            set_status("Cleared active theme overrides.");
            notify_redraw();
        }
        k if (KEY_THEME_PRESET_BASE..KEY_THEME_PRESET_BASE + 4).contains(&k) => {
            let idx = (k - KEY_THEME_PRESET_BASE) as usize;
            let preset = match idx {
                1 => Some("dark".to_string()),
                2 => Some("light".to_string()),
                3 => Some("midnight".to_string()),
                _ => None,
            };
            if let Ok(mut host) = host_state().lock() {
                host.config.theme.base_theme = preset;
            }
            save_config_to_env();
            refresh_theme_overlay_from_host();
            mark_theme_dirty();
            set_status(format!("ManaTheme preset set to {}", THEME_PRESETS[idx]));
            notify_redraw();
        }
        k if (KEY_THEME_FILE_BASE..KEY_THEME_FILE_BASE + 128).contains(&k) => {
            let idx = (k - KEY_THEME_FILE_BASE) as usize;
            let themes = list_local_themes();
            if let Some(path) = themes.get(idx) {
                let path_str = path.to_string_lossy().to_string();
                let mut active_now = false;
                if let Ok(mut host) = host_state().lock() {
                    if host.config.theme.css_file.as_deref() == Some(path_str.as_str()) {
                        host.config.theme.css_file = None;
                        active_now = false;
                    } else {
                        host.config.theme.css_file = Some(path_str);
                        active_now = true;
                    }
                }
                save_config_to_env();
                refresh_theme_overlay_from_host();
                mark_theme_dirty();
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("theme");
                set_status(format!(
                    "{} local theme: {name}",
                    if active_now { "Enabled" } else { "Disabled" }
                ));
                notify_redraw();
            }
        }
        k if (KEY_PLUGIN_SELECT_BASE..KEY_PLUGIN_SELECT_BASE + 512).contains(&k) => {
            let idx = (k - KEY_PLUGIN_SELECT_BASE) as usize;
            FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
            if let Ok(mut sel) = SELECTED_PLUGIN.lock() {
                *sel = if *sel == Some(idx) { None } else { Some(idx) };
            }
            notify_redraw();
        }
        k if (KEY_SETTING_INT_DEC_BASE..KEY_SETTING_INT_DEC_BASE + 100).contains(&k)
            || (KEY_SETTING_INT_INC_BASE..KEY_SETTING_INT_INC_BASE + 100).contains(&k) =>
        {
            let is_inc = k >= KEY_SETTING_INT_INC_BASE;
            let s_idx = if is_inc {
                (k - KEY_SETTING_INT_INC_BASE) as usize
            } else {
                (k - KEY_SETTING_INT_DEC_BASE) as usize
            };
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let meta = plugin.meta();
                    if let Some(def) = meta.settings.get(s_idx) {
                        if let SettingValue::Integer(default_i) = def.default {
                            let (min_v, max_v, step) =
                                plugin.setting_range(def.key).unwrap_or((i64::MIN, i64::MAX, 1));
                            if let Ok(mut host) = host_state().lock() {
                                let cur = host
                                    .config
                                    .plugins
                                    .get(meta.id)
                                    .and_then(|p| p.settings.get(def.key))
                                    .and_then(|v| v.as_i64())
                                    .unwrap_or(default_i);
                                let next = if is_inc {
                                    cur.saturating_add(step).clamp(min_v, max_v)
                                } else {
                                    cur.saturating_sub(step).clamp(min_v, max_v)
                                };
                                host.config
                                    .set_setting(meta.id, def.key, SettingValue::Integer(next));
                            }
                            if plugin.setting_restart_needed(def.key) {
                                RESTART_REQUIRED.store(true, Ordering::Release);
                            }
                            save_config_to_env();
                            notify_redraw();
                        }
                    }
                }
            }
        }
        k if (KEY_SETTING_CHOICE_BASE..KEY_SETTING_CHOICE_BASE + 512).contains(&k) => {
            let rel = (k - KEY_SETTING_CHOICE_BASE) as usize;
            let s_idx = rel / 16;
            let c_idx = rel % 16;
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let meta = plugin.meta();
                    if let Some(def) = meta.settings.get(s_idx) {
                        let choices = plugin.setting_choices(def.key);
                        if let Some(&choice) = choices.get(c_idx) {
                            if let Ok(mut host) = host_state().lock() {
                                host.config.set_setting(
                                    meta.id,
                                    def.key,
                                    SettingValue::String(choice.to_string()),
                                );
                                if meta.id == "messageLogger" {
                                    super::message_logger_ui::sync_config_from_host(&host.config);
                                }
                            }
                            if plugin.setting_restart_needed(def.key) {
                                RESTART_REQUIRED.store(true, Ordering::Release);
                            }
                            save_config_to_env();
                            set_status(format!("{}.{}: {choice}", meta.name, def.key));
                            notify_redraw();
                        }
                    }
                }
            }
        }
        k if (KEY_PLUGIN_ACTION_BASE..KEY_PLUGIN_ACTION_BASE + 32).contains(&k) => {
            let a_idx = (k - KEY_PLUGIN_ACTION_BASE) as usize;
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    if let Some(action) = plugin.plugin_actions().get(a_idx) {
                        if let Ok(mut host) = host_state().lock() {
                            host.run_plugin_action(plugin.as_ref(), action.id);
                        }
                        save_config_to_env();
                        notify_redraw();
                    }
                }
            }
        }
        _ => {}
    }
}

fn handle_switch(key: u64, on: bool) {
    if key == KEY_ENABLE_CSS {
        if let Ok(mut host) = host_state().lock() {
            if on {
                let p = ensure_quickcss_file();
                host.config.theme.css_file = Some(p.to_string_lossy().to_string());
                let _ = reload_quickcss();
            } else {
                host.config.theme.css_file = None;
                host.config.theme.css = None;
            }
        }
        save_config_to_env();
        refresh_theme_overlay_from_host();
        mark_theme_dirty();
        notify_redraw();
        return;
    }
    if key == KEY_CLOUD_INFO {
        show_message_box(
            "Cloud Integrations",
            "Vencord Cloud sync is not yet active on native Discord Phoenix builds.\n\nUse 'Backup & Restore' to export or import your settings as JSON locally.",
        );
        notify_redraw();
        return;
    }
    if key == KEY_QUICK_ANALYTICS {
        if let Ok(mut host) = host_state().lock() {
            host.config
                .set_setting("noTrack", "disableAnalytics", SettingValue::Bool(on));
        }
        save_config_to_env();
        notify_redraw();
        return;
    }
    if key == KEY_QUICK_BADGE_TRACK {
        if let Ok(mut host) = host_state().lock() {
            host.config
                .set_setting("noTrack", "allowBadgeTracking", SettingValue::Bool(on));
        }
        save_config_to_env();
        notify_redraw();
        return;
    }
    if (KEY_PLUGIN_TOGGLE_BASE..KEY_PLUGIN_TOGGLE_BASE + 512).contains(&key) {
        let idx = (key - KEY_PLUGIN_TOGGLE_BASE) as usize;
        let plugins = plugin_chain().plugins();
        if let Some(plugin) = plugins.get(idx) {
            if plugin.meta().required {
                notify_redraw();
                return;
            }
            let id = plugin.meta().id.to_string();
            let name = plugin.meta().name.to_string();
            if let Ok(mut host) = host_state().lock() {
                host.config.set_enabled(&id, on);
                if id == "messageLogger" {
                    super::message_logger_ui::sync_config_from_host(&host.config);
                }
            }
            save_config_to_env();
            set_status(format!(
                "{} {}",
                name,
                if on { "enabled" } else { "disabled" }
            ));
            notify_redraw();
        }
        return;
    }

    if (KEY_SETTING_TOGGLE_BASE..KEY_SETTING_TOGGLE_BASE + 128).contains(&key) {
        let s_idx = (key - KEY_SETTING_TOGGLE_BASE) as usize;
        let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
        if let Some(p_idx) = sel_idx {
            let plugins = plugin_chain().plugins();
            if let Some(plugin) = plugins.get(p_idx) {
                let meta = plugin.meta();
                if let Some(def) = meta.settings.get(s_idx) {
                    if let Ok(mut host) = host_state().lock() {
                        host.config
                            .set_setting(meta.id, def.key, SettingValue::Bool(on));
                        if meta.id == "messageLogger" {
                            super::message_logger_ui::sync_config_from_host(&host.config);
                        }
                    }
                    if plugin.setting_restart_needed(def.key) {
                        RESTART_REQUIRED.store(true, Ordering::Release);
                    }
                    save_config_to_env();
                    notify_redraw();
                }
            }
        }
    }
}

// Exact Discord dark-theme palette matching upstream Vencord CSS variables
// (--card-background-default, --background-floating, --border-subtle, --brand-500, etc.).
const BG_SURFACE: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.11, a: 1.0 }; // #1a1b1f (matches Phoenix dark settings surface)
const BG_CARD: Hsla = Hsla { h: 0.62, s: 0.06, l: 0.18, a: 1.0 }; // #2b2d31
const BG_CARD_ALT: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.16, a: 1.0 }; // #27282c
const BG_MODAL: Hsla = Hsla { h: 0.61, s: 0.05, l: 0.20, a: 1.0 }; // #313338
const BG_SCRIM: Hsla = Hsla { h: 0.0, s: 0.0, l: 0.0, a: 0.72 };
const BG_SPECIAL: Hsla = Hsla { h: 0.80, s: 0.34, l: 0.72, a: 1.0 };
const BORDER_SPECIAL: Hsla = Hsla { h: 0.80, s: 0.34, l: 0.64, a: 1.0 };
const TEXT_ON_SPECIAL: Hsla = Hsla { h: 0.64, s: 0.15, l: 0.14, a: 1.0 };
const BG_WARN: Hsla = Hsla { h: 0.11, s: 0.86, l: 0.57, a: 0.14 }; // #f0b232 @ 14%
const BORDER_WARN: Hsla = Hsla { h: 0.11, s: 0.86, l: 0.57, a: 0.65 }; // #f0b232
const BG_WARN_BTN: Hsla = Hsla { h: 0.11, s: 0.86, l: 0.50, a: 1.0 }; // --icon-status-idle
const BG_INFO_GREEN: Hsla = Hsla { h: 0.42, s: 0.32, l: 0.15, a: 1.0 };
const BORDER_INFO_GREEN: Hsla = Hsla { h: 0.42, s: 0.40, l: 0.28, a: 1.0 };
const BG_ACCENT: Hsla = Hsla { h: 0.65, s: 0.85, l: 0.65, a: 1.0 }; // #5865f2
const BG_SUCCESS: Hsla = Hsla { h: 0.40, s: 0.65, l: 0.39, a: 1.0 }; // #23a559
const BG_DANGER: Hsla = Hsla { h: 0.99, s: 0.69, l: 0.54, a: 1.0 }; // #da373c
const BG_PILL: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.24, a: 1.0 }; // #383a40
const BG_INPUT: Hsla = Hsla { h: 0.63, s: 0.06, l: 0.125, a: 1.0 }; // #1e1f22
const BORDER_SUBTLE: Hsla = Hsla { h: 0.62, s: 0.06, l: 0.26, a: 1.0 }; // #3f4147
const TEXT_PRIMARY: Hsla = Hsla { h: 0.60, s: 0.11, l: 0.95, a: 1.0 }; // #f2f3f5
const TEXT_MUTED: Hsla = Hsla { h: 0.60, s: 0.06, l: 0.61, a: 1.0 }; // #949ba4
const TEXT_LINK: Hsla = Hsla { h: 0.55, s: 0.98, l: 0.48, a: 1.0 }; // #00a8fc
const TEXT_FAVORITE: Hsla = Hsla { h: 0.12, s: 0.90, l: 0.58, a: 1.0 }; // #f0b232

pub unsafe fn build_page(b: &Builders, page: VencordPage) -> AnySlot {
    ensure_handlers_registered();

    let mut children = Vec::new();
    match page {
        VencordPage::Vencord => children.push(build_vencord_tab(b)),
        VencordPage::Plugins => children.push(build_plugins_tab(b)),
        VencordPage::Mcp => children.push(build_mcp_tab(b)),
        VencordPage::Themes => children.push(build_themes_tab(b)),
        VencordPage::Updater => children.push(build_updater_tab(b)),
        VencordPage::Cloud => children.push(build_cloud_tab(b)),
        VencordPage::Backup => children.push(build_backup_tab(b)),
        VencordPage::PatchHelper => children.push(build_patch_helper_tab(b)),
    }

    let mut root_st = Style::column();
    root_st.gap = Some(14.0);
    root_st.padding = Some([20.0, 28.0, 48.0, 28.0]);
    root_st.width = Some(Length::Fraction(1.0));
    root_st.height = Some(Length::Fraction(1.0));
    root_st.min_height = Some(Length::Px(0.0));
    root_st.background = Some(BG_SURFACE);
    root_st.scroll_y = true;
    root_st.clip = true;
    let page_content = b.div_scroll_box("pv_settings_page_scroll", &root_st, children);

    let overlay = super::modal::build_modal_layer(b).or_else(|| {
        if page == VencordPage::Plugins {
            build_plugin_modal_layer(b)
        } else {
            None
        }
    });

    if let Some(modal_overlay) = overlay {
        let mut stack_st = Style::column();
        stack_st.width = Some(Length::Fraction(1.0));
        stack_st.height = Some(Length::Fraction(1.0));
        stack_st.min_height = Some(Length::Px(0.0));
        b.div_box(Some(true), Some(&stack_st), None, vec![page_content, modal_overlay])
    } else {
        page_content
    }
}

unsafe fn build_divider(b: &Builders) -> AnySlot {
    let mut st = Style::default();
    st.width = Some(Length::Fraction(1.0));
    st.height = Some(Length::Px(1.0));
    st.background = Some(BORDER_SUBTLE);
    b.div_box(None, Some(&st), None, Vec::new())
}

unsafe fn build_vencord_tab(b: &Builders) -> AnySlot {
    let (enabled_count, total_count, theme_name, disable_analytics, allow_badge_tracking, css_on) =
        host_state()
            .lock()
            .map(|h| {
                let total = plugin_chain().plugins().len();
                let en = plugin_chain()
                    .plugins()
                    .iter()
                    .filter(|p| h.config.is_enabled(p.meta().id, p.meta().required))
                    .count();
                let th = h
                    .config
                    .theme
                    .base_theme
                    .clone()
                    .unwrap_or_else(|| "default".to_string());
                let da = h
                    .config
                    .plugins
                    .get("noTrack")
                    .and_then(|p| p.settings.get("disableAnalytics"))
                    .and_then(|v| match v {
                        SettingValue::Bool(b) => Some(*b),
                        _ => None,
                    })
                    .unwrap_or(true);
                let bt = h
                    .config
                    .plugins
                    .get("noTrack")
                    .and_then(|p| p.settings.get("allowBadgeTracking"))
                    .and_then(|v| match v {
                        SettingValue::Bool(b) => Some(*b),
                        _ => None,
                    })
                    .unwrap_or(true);
                let css = h.config.theme.css_file.is_some() || h.config.theme.css.is_some();
                (en, total, th, da, bt, css)
            })
            .unwrap_or((0, 0, "default".to_string(), true, true, false));

    // SpecialCard matching upstream Vencord's lavender-pink "Support the Project" banner.
    let support_card = {
        let donate_btn = {
            let mut st = Style::row();
            st.align = Some(ALIGN_CENTER);
            st.padding = Some([6.0, 14.0, 6.0, 14.0]);
            st.radius = Some(6.0);
            st.background = Some(TEXT_PRIMARY);
            st.pointer = true;
            let txt = label_text(b, "Donate / Info", 12.0, TEXT_ON_SPECIAL);
            b.div_box(Some(false), Some(&st), Some((KEY_DONATE_INFO, "pv_btn_donate")), vec![txt])
        };
        let mut btn_row = Style::row();
        btn_row.gap = Some(8.0);
        let btn_wrap = b.div_box(Some(false), Some(&btn_row), None, vec![donate_btn]);

        let mut card_st = Style::column();
        card_st.gap = Some(8.0);
        card_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(BG_SPECIAL);
        card_st.border = Some((1.0, BORDER_SPECIAL));
        b.div_box(
            Some(true),
            Some(&card_st),
            None,
            vec![
                label_text(b, "Support the Project", 15.0, TEXT_ON_SPECIAL),
                label_text(
                    b,
                    "Please consider supporting the development of Vencord by donating! (PhoenixVencord native port)",
                    13.0,
                    TEXT_ON_SPECIAL,
                ),
                btn_wrap,
            ],
        )
    };

    // Quick Actions section: heading outside card, dark container with 5 action buttons.
    let quick_actions_section = {
        let mut grid_st = Style::row();
        grid_st.wrap = true;
        grid_st.gap = Some(8.0);
        let grid = b.div_box(
            Some(false),
            Some(&grid_st),
            None,
            vec![
                build_styled_button(b, "Notification Log", KEY_QUICK_LOG, "pv_qa_log", BG_PILL),
                build_styled_button(
                    b,
                    "Edit QuickCSS",
                    KEY_EDIT_QUICKCSS,
                    "pv_qa_quickcss",
                    BG_PILL,
                ),
                build_styled_button(
                    b,
                    "Open Settings Folder",
                    KEY_OPEN_SETTINGS_DIR,
                    "pv_qa_folder",
                    BG_PILL,
                ),
                build_styled_button(
                    b,
                    "View Source Code",
                    KEY_OPEN_SOURCE,
                    "pv_qa_source",
                    BG_PILL,
                ),
                build_styled_button(
                    b,
                    "Win32 Settings (Ctrl+Shift+V)",
                    KEY_QUICK_WIN32_UI,
                    "pv_qa_win32",
                    BG_PILL,
                ),
            ],
        );

        let mut bar_st = Style::column();
        bar_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
        bar_st.radius = Some(8.0);
        bar_st.background = Some(BG_CARD_ALT);
        let bar = b.div_box(Some(true), Some(&bar_st), None, vec![grid]);

        let mut sec_st = Style::column();
        sec_st.gap = Some(8.0);
        b.div_box(
            Some(true),
            Some(&sec_st),
            None,
            vec![label_text(b, "Quick Actions", 14.0, TEXT_PRIMARY), bar],
        )
    };

    // Settings switches section (flat directly on surface, matching upstream Vencord).
    let settings_section = {
        let sw_css = b.switch_row(
            "pv_enable_css",
            "Enable Custom CSS",
            Some("Apply your configured QuickCSS / ManaTheme overrides."),
            css_on,
            KEY_ENABLE_CSS,
        );
        let sw_analytics = b.switch_row(
            "pv_notrack_analytics",
            "Block Discord Analytics",
            Some("Block Discord's tracking analytics (/science). Disable this if you want badges to track your progress."),
            disable_analytics,
            KEY_QUICK_ANALYTICS,
        );
        let sw_badge = b.switch_row(
            "pv_notrack_badge",
            "Allow Badge Tracking",
            Some("Still send events needed for badges (hours played / streamed)."),
            allow_badge_tracking,
            KEY_QUICK_BADGE_TRACK,
        );

        let mut sec_st = Style::column();
        sec_st.gap = Some(10.0);
        b.div_box(
            Some(true),
            Some(&sec_st),
            None,
            vec![
                label_text(b, "Settings", 14.0, TEXT_PRIMARY),
                styled_text(
                    b,
                    SharedString::from_owned(format!(
                        "Hint: Changes save immediately to PV_CONFIG. Built-in plugins: {enabled_count}/{total_count} enabled | Theme: {theme_name}"
                    )),
                    12.0,
                    TEXT_MUTED,
                ),
                sw_css,
                sw_analytics,
                sw_badge,
            ],
        )
    };

    // Notifications section at bottom (matching upstream Vencord).
    let notifications_section = {
        let mut btn_row = Style::row();
        btn_row.gap = Some(10.0);
        let btns = b.div_box(
            Some(false),
            Some(&btn_row),
            None,
            vec![
                build_styled_button(
                    b,
                    "Notification Settings",
                    KEY_NOTIF_SETTINGS,
                    "pv_notif_settings",
                    BG_ACCENT,
                ),
                build_styled_button(
                    b,
                    "View Notification Log",
                    KEY_QUICK_LOG,
                    "pv_notif_log",
                    BG_ACCENT,
                ),
            ],
        );

        let mut sec_st = Style::column();
        sec_st.gap = Some(6.0);
        b.div_box(
            Some(true),
            Some(&sec_st),
            None,
            vec![
                label_text(b, "Notifications", 14.0, TEXT_PRIMARY),
                label_text(
                    b,
                    "Settings for Notifications sent by Vencord. This does NOT include Discord notifications (messages, etc)",
                    12.0,
                    TEXT_MUTED,
                ),
                btns,
            ],
        )
    };

    let mut col_st = Style::column();
    col_st.gap = Some(18.0);
    b.div_box(
        Some(true),
        Some(&col_st),
        None,
        vec![
            support_card,
            quick_actions_section,
            build_divider(b),
            settings_section,
            build_divider(b),
            notifications_section,
        ],
    )
}

unsafe fn build_plugin_card(
    b: &Builders,
    idx: usize,
    plugin: &dyn pv_core::Plugin,
    enabled: bool,
    is_required: bool,
    is_favorite: bool,
) -> AnySlot {
    let meta = plugin.meta();

    // Direct translation of AddonCard.tsx + AddonCard.css:
    //   .vc-addon-header { display: flex; align-items: center; gap: 8px; margin-bottom: 0.5em; }
    //   [ title (+ ★ badge if favorite) ] [ 24×24 ⚙/i button ] [ Switch ]
    let mut name_row_st = Style::row();
    name_row_st.align = Some(ALIGN_CENTER);
    name_row_st.gap = Some(6.0);
    name_row_st.grow = Some(1.0);
    name_row_st.shrink = Some(1.0);
    name_row_st.min_width = Some(Length::Px(0.0));
    let title_color = if is_required { TEXT_MUTED } else { TEXT_PRIMARY };
    let mut name_items = vec![label_text_bold(b, meta.name, 14.5, title_color)];
    if is_favorite {
        name_items.push(icon_or_text(b, "icons/Star.svg", 14.0, TEXT_FAVORITE, "★"));
    }
    let name_col = b.div_box(Some(false), Some(&name_row_st), None, name_items);

    // .vc-plugins-info-button { width: 24px; height: 24px; padding: 0; background: transparent; }
    let (icon_path, fallback_glyph) = if !meta.settings.is_empty() {
        ("icons/Settings.svg", "⚙")
    } else {
        ("icons/CircleInformation.svg", "ⓘ")
    };
    let mut info_btn_st = Style::row();
    info_btn_st.align = Some(ALIGN_CENTER);
    info_btn_st.justify = Some(JUSTIFY_CENTER);
    info_btn_st.width = Some(Length::Px(24.0));
    info_btn_st.height = Some(Length::Px(24.0));
    info_btn_st.radius = Some(4.0);
    info_btn_st.shrink = Some(0.0);
    info_btn_st.pointer = true;
    let info_btn = b.div_box(
        Some(false),
        Some(&info_btn_st),
        Some((KEY_PLUGIN_SELECT_BASE + idx as u64, meta.name)),
        vec![icon_or_text(b, icon_path, 20.0, TEXT_MUTED, fallback_glyph)],
    );

    let sw = b.switch_only(meta.name, enabled, KEY_PLUGIN_TOGGLE_BASE + idx as u64);

    let mut right_st = Style::row();
    right_st.align = Some(ALIGN_CENTER);
    right_st.gap = Some(8.0);
    right_st.shrink = Some(0.0);
    let right = b.div_box(Some(false), Some(&right_st), None, vec![info_btn, sw]);

    let mut header_st = Style::row();
    header_st.align = Some(ALIGN_CENTER);
    header_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    header_st.gap = Some(8.0);
    header_st.width = Some(Length::Fraction(1.0));
    header_st.min_width = Some(Length::Px(0.0));
    let header = b.div_box(Some(false), Some(&header_st), None, vec![name_col, right]);

    // .vc-addon-note { height: 36px; overflow: hidden; }
    // Clamp description text length in Rust rather than using nested `overflow: clip`
    // so every card keeps uniform 2-line height without GPUI clip-mask thrashing.
    let mut note_st = Style::column();
    note_st.height = Some(Length::Px(36.0));
    note_st.width = Some(Length::Fraction(1.0));
    note_st.min_width = Some(Length::Px(0.0));
    let desc_color = if is_required {
        Hsla { a: 0.6, ..TEXT_MUTED }
    } else {
        TEXT_MUTED
    };
    let desc = b.div_box(
        Some(true),
        Some(&note_st),
        None,
        vec![styled_text(b, truncate_card_desc(meta.description), 13.8, desc_color)],
    );

    // .vc-addon-card { background: --card-background-default; border: 1px solid --border-subtle;
    //                  border-radius: 8px; padding: 12px; width: 100%; }
    let mut card_st = Style::column();
    card_st.gap = Some(8.0);
    card_st.padding = Some([12.0, 12.0, 12.0, 12.0]);
    card_st.radius = Some(8.0);
    card_st.background = Some(if is_required { BG_CARD_ALT } else { BG_CARD });
    card_st.border = Some((1.0, BORDER_SUBTLE));
    card_st.grow = Some(1.0);
    card_st.shrink = Some(1.0);
    card_st.width = Some(Length::Fraction(0.5));
    card_st.min_width = Some(Length::Px(0.0));
    b.div_box(Some(true), Some(&card_st), None, vec![header, desc])
}

/// Direct translation of upstream PluginModal.tsx + PluginModal.css.
/// Floats above the Plugins tab when a user clicks the cogwheel / info icon.
unsafe fn build_plugin_modal_layer(b: &Builders) -> Option<AnySlot> {
    let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g)?;
    let plugins = plugin_chain().plugins();
    let plugin = plugins.get(sel_idx)?;
    let meta = plugin.meta();
    let config_snap = host_state()
        .lock()
        .map(|h| h.config.clone())
        .unwrap_or_default();
    let is_fav = is_plugin_favorite(&config_snap, meta.id);

    // 1. Header: title (left) + [Favorite ★] [Source] [Close ×] (right).
    let mut title_wrap_st = Style::row();
    title_wrap_st.grow = Some(1.0);
    title_wrap_st.shrink = Some(1.0);
    title_wrap_st.min_width = Some(Length::Px(0.0));
    let title = b.div_box(
        Some(false),
        Some(&title_wrap_st),
        None,
        vec![label_text_bold(b, meta.name, 20.0, TEXT_PRIMARY)],
    );

    let fav_btn = build_styled_button(
        b,
        if is_fav { "★ Favorited" } else { "☆ Favorite" },
        KEY_PLUGIN_MODAL_FAVORITE,
        "pv_plugin_modal_fav",
        if is_fav { BG_WARN_BTN } else { BG_PILL },
    );
    let src_btn = build_styled_button(
        b,
        "Source",
        KEY_PLUGIN_MODAL_SOURCE,
        "pv_plugin_modal_src",
        BG_PILL,
    );
    let close_btn = build_styled_button(
        b,
        "×",
        KEY_PLUGIN_MODAL_CLOSE,
        "pv_plugin_modal_close",
        BG_PILL,
    );

    let mut actions_st = Style::row();
    actions_st.align = Some(ALIGN_CENTER);
    actions_st.gap = Some(8.0);
    actions_st.shrink = Some(0.0);
    let actions = b.div_box(
        Some(false),
        Some(&actions_st),
        None,
        vec![fav_btn, src_btn, close_btn],
    );

    let mut hdr_st = Style::row();
    hdr_st.align = Some(ALIGN_CENTER);
    hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    hdr_st.gap = Some(12.0);
    hdr_st.width = Some(Length::Fraction(1.0));
    let header = b.div_box(Some(false), Some(&hdr_st), None, vec![title, actions]);

    // 2. Subtitle: description + .vc-plugin-modal-tag pill.
    let mut tag_st = Style::row();
    tag_st.align = Some(ALIGN_CENTER);
    tag_st.padding = Some([4.0, 12.0, 4.0, 12.0]);
    tag_st.radius = Some(999.0);
    tag_st.border = Some((1.0, BORDER_SUBTLE));
    let source_tag = b.div_box(
        Some(false),
        Some(&tag_st),
        None,
        vec![styled_text(
            b,
            SharedString::from_owned(meta.vencord_source.to_string()),
            12.0,
            TEXT_PRIMARY,
        )],
    );
    let mut tags_row_st = Style::row();
    tags_row_st.wrap = true;
    tags_row_st.gap = Some(6.0);
    let mut tag_items = vec![source_tag];
    if meta.required {
        let mut req_tag_st = Style::row();
        req_tag_st.align = Some(ALIGN_CENTER);
        req_tag_st.padding = Some([4.0, 12.0, 4.0, 12.0]);
        req_tag_st.radius = Some(999.0);
        req_tag_st.background = Some(BG_ACCENT);
        tag_items.push(b.div_box(
            Some(false),
            Some(&req_tag_st),
            None,
            vec![label_text(b, "Required", 12.0, TEXT_PRIMARY)],
        ));
    }
    let tags_row = b.div_box(Some(false), Some(&tags_row_st), None, tag_items);

    let mut sub_st = Style::column();
    sub_st.gap = Some(8.0);
    sub_st.width = Some(Length::Fraction(1.0));
    let subtitle = b.div_box(
        Some(true),
        Some(&sub_st),
        None,
        vec![label_text(b, meta.description, 14.0, TEXT_MUTED), tags_row],
    );

    // 3. Scrollable Settings section (.vc-plugins-settings { gap: 1.25em (20px) }).
    let mut settings_items = vec![label_text(b, "Settings", 16.0, TEXT_PRIMARY)];
    if meta.settings.is_empty() {
        settings_items.push(label_text(
            b,
            "There are no settings for this plugin.",
            13.5,
            TEXT_MUTED,
        ));
    } else {
        for (s_idx, def) in meta.settings.iter().enumerate() {
            let stored = config_snap
                .plugins
                .get(meta.id)
                .and_then(|p| p.settings.get(def.key));
            let restart_note = if plugin.setting_restart_needed(def.key) {
                format!("{} (Restart needed)", def.description)
            } else {
                def.description.to_string()
            };
            match &def.default {
                SettingValue::Bool(default_b) => {
                    let cur = stored.and_then(|v| v.as_bool()).unwrap_or(*default_b);
                    settings_items.push(b.switch_row(
                        def.key,
                        def.key,
                        Some(def.description),
                        cur,
                        KEY_SETTING_TOGGLE_BASE + s_idx as u64,
                    ));
                    if plugin.setting_restart_needed(def.key) {
                        settings_items.push(label_text(
                            b,
                            "Restart needed for this setting",
                            11.5,
                            TEXT_FAVORITE,
                        ));
                    }
                }
                SettingValue::Integer(default_i) => {
                    let cur = stored.and_then(|v| v.as_i64()).unwrap_or(*default_i);
                    let mut left_col = Style::column();
                    left_col.gap = Some(2.0);
                    left_col.grow = Some(1.0);
                    left_col.min_width = Some(Length::Px(0.0));
                    let left = b.div_box(
                        Some(true),
                        Some(&left_col),
                        None,
                        vec![
                            label_text(b, def.key, 13.5, TEXT_PRIMARY),
                            styled_text(
                                b,
                                SharedString::from_owned(restart_note.clone()),
                                12.0,
                                TEXT_MUTED,
                            ),
                        ],
                    );
                    let mut ctrl_st = Style::row();
                    ctrl_st.align = Some(ALIGN_CENTER);
                    ctrl_st.gap = Some(8.0);
                    ctrl_st.shrink = Some(0.0);
                    let ctrls = b.div_box(
                        Some(false),
                        Some(&ctrl_st),
                        None,
                        vec![
                            build_styled_button(
                                b,
                                "-",
                                KEY_SETTING_INT_DEC_BASE + s_idx as u64,
                                "pv_int_dec",
                                BG_PILL,
                            ),
                            styled_text(
                                b,
                                SharedString::from_owned(cur.to_string()),
                                13.5,
                                TEXT_PRIMARY,
                            ),
                            build_styled_button(
                                b,
                                "+",
                                KEY_SETTING_INT_INC_BASE + s_idx as u64,
                                "pv_int_inc",
                                BG_PILL,
                            ),
                        ],
                    );
                    let mut row_st = Style::row();
                    row_st.align = Some(ALIGN_CENTER);
                    row_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
                    row_st.gap = Some(10.0);
                    settings_items.push(b.div_box(
                        Some(false),
                        Some(&row_st),
                        None,
                        vec![left, ctrls],
                    ));
                }
                SettingValue::String(default_s) => {
                    let cur = stored
                        .and_then(|v| v.as_str())
                        .unwrap_or(default_s.as_str());
                    let choices = plugin.setting_choices(def.key);
                    let choice_labels = plugin.setting_choice_labels(def.key);
                    let mut box_st = Style::column();
                    box_st.gap = Some(6.0);
                    let mut inner = vec![
                        label_text(b, def.key, 13.5, TEXT_PRIMARY),
                        styled_text(
                            b,
                            SharedString::from_owned(restart_note.clone()),
                            12.0,
                            TEXT_MUTED,
                        ),
                    ];
                    if !choices.is_empty() && s_idx < 32 {
                        let effective = if cur.is_empty() { choices[0] } else { cur };
                        let mut pill_row = Style::row();
                        pill_row.wrap = true;
                        pill_row.gap = Some(6.0);
                        let mut pills = Vec::new();
                        for (c_idx, &choice) in choices.iter().take(16).enumerate() {
                            let active = effective.eq_ignore_ascii_case(choice);
                            let bg = if active { BG_ACCENT } else { BG_PILL };
                            let label = choice_labels.get(c_idx).copied().unwrap_or(choice);
                            pills.push(build_styled_button(
                                b,
                                label,
                                KEY_SETTING_CHOICE_BASE + (s_idx * 16 + c_idx) as u64,
                                "pv_choice_pill",
                                bg,
                            ));
                        }
                        inner.push(b.div_box(Some(false), Some(&pill_row), None, pills));
                    } else {
                        let display_val = if cur.is_empty() {
                            "(empty — edit via Ctrl+Shift+V)".to_string()
                        } else {
                            cur.to_string()
                        };
                        let mut val_row = Style::row();
                        val_row.align = Some(ALIGN_CENTER);
                        val_row.justify = Some(JUSTIFY_SPACE_BETWEEN);
                        val_row.gap = Some(8.0);
                        val_row.padding = Some([8.0, 12.0, 8.0, 12.0]);
                        val_row.radius = Some(6.0);
                        val_row.background = Some(BG_INPUT);
                        val_row.border = Some((1.0, BORDER_SUBTLE));
                        inner.push(b.div_box(
                            Some(false),
                            Some(&val_row),
                            None,
                            vec![
                                styled_text(
                                    b,
                                    SharedString::from_owned(display_val),
                                    12.5,
                                    TEXT_MUTED,
                                ),
                                build_styled_button(
                                    b,
                                    "Edit",
                                    KEY_QUICK_WIN32_UI,
                                    "pv_edit_str_win32",
                                    BG_PILL,
                                ),
                            ],
                        ));
                    }
                    settings_items.push(b.div_box(Some(true), Some(&box_st), None, inner));
                }
            }
        }
    }

    let plugin_actions = plugin.plugin_actions();
    if !plugin_actions.is_empty() {
        settings_items.push(build_divider(b));
        let mut act_row = Style::row();
        act_row.wrap = true;
        act_row.gap = Some(8.0);
        let mut act_btns = Vec::new();
        for (a_idx, act) in plugin_actions.iter().take(32).enumerate() {
            let bg = if act.danger { BG_DANGER } else { BG_ACCENT };
            act_btns.push(build_styled_button(
                b,
                act.label,
                KEY_PLUGIN_ACTION_BASE + a_idx as u64,
                "pv_plugin_action",
                bg,
            ));
        }
        settings_items.push(b.div_box(Some(false), Some(&act_row), None, act_btns));
    }

    let mut body_st = Style::column();
    body_st.gap = Some(16.0);
    body_st.width = Some(Length::Fraction(1.0));
    body_st.min_height = Some(Length::Px(0.0));
    body_st.max_height = Some(Length::Px(420.0));
    body_st.shrink = Some(1.0);
    body_st.scroll_y = true;
    body_st.clip = true;
    body_st.padding = Some([4.0, 4.0, 4.0, 0.0]);
    let body = b.div_scroll_box("pv_plugin_modal_scroll", &body_st, settings_items);

    // 4. Modal card (size="lg": 620px wide, rounded 8px).
    let mut card_st = Style::column();
    card_st.background = Some(BG_MODAL);
    card_st.border = Some((1.0, BORDER_SUBTLE));
    card_st.radius = Some(8.0);
    card_st.padding = Some([24.0, 24.0, 24.0, 24.0]);
    card_st.gap = Some(16.0);
    card_st.width = Some(Length::Px(620.0));
    card_st.max_height = Some(Length::Px(660.0));
    let card = b.div_box_occlude(
        Some(true),
        Some(&card_st),
        None,
        vec![header, subtitle, build_divider(b), body],
    );

    // 5. Full-screen floating overlay: backdrop is a sibling behind `card` so
    //    clicks inside `card` never bubble to the backdrop close handler.
    let mut backdrop_st = Style::default();
    backdrop_st.inset = Some([Some(0.0); 4]);
    backdrop_st.background = Some(BG_SCRIM);
    backdrop_st.width = Some(Length::Fraction(1.0));
    backdrop_st.height = Some(Length::Fraction(1.0));
    backdrop_st.pointer = true;
    let backdrop = b.div_box(
        None,
        Some(&backdrop_st),
        Some((KEY_PLUGIN_MODAL_CLOSE, "pv_plugin_modal_scrim")),
        Vec::new(),
    );

    let mut overlay_st = Style::column();
    overlay_st.inset = Some([Some(0.0); 4]);
    overlay_st.align = Some(ALIGN_CENTER);
    overlay_st.justify = Some(JUSTIFY_CENTER);
    overlay_st.width = Some(Length::Fraction(1.0));
    overlay_st.height = Some(Length::Fraction(1.0));
    Some(b.div_box(
        Some(true),
        Some(&overlay_st),
        None,
        vec![backdrop, card],
    ))
}

unsafe fn build_plugin_grid_rows(b: &Builders, cards: Vec<AnySlot>) -> Vec<AnySlot> {
    let mut grid_rows = Vec::new();
    let mut iter = cards.into_iter();
    while let Some(c1) = iter.next() {
        if let Some(c2) = iter.next() {
            let mut pair_st = Style::row();
            pair_st.gap = Some(16.0);
            pair_st.width = Some(Length::Fraction(1.0));
            pair_st.min_width = Some(Length::Px(0.0));
            grid_rows.push(b.div_box(Some(false), Some(&pair_st), None, vec![c1, c2]));
        } else {
            // Keep single trailing card half-width matching a 2-column CSS grid.
            let mut spacer_st = Style::default();
            spacer_st.grow = Some(1.0);
            spacer_st.shrink = Some(1.0);
            spacer_st.width = Some(Length::Fraction(0.5));
            spacer_st.min_width = Some(Length::Px(0.0));
            let spacer = b.div_box(None, Some(&spacer_st), None, Vec::new());
            let mut pair_st = Style::row();
            pair_st.gap = Some(16.0);
            pair_st.width = Some(Length::Fraction(1.0));
            pair_st.min_width = Some(Length::Px(0.0));
            grid_rows.push(b.div_box(Some(false), Some(&pair_st), None, vec![c1, spacer]));
        }
    }
    grid_rows
}

unsafe fn build_plugins_tab(b: &Builders) -> AnySlot {
    // 1. ReloadRequiredCard (direct translation of index.tsx + styles.css .vc-plugins-info-card).
    let restart_needed = RESTART_REQUIRED.load(Ordering::Acquire);
    let info_card = {
        let mut st = Style::column();
        st.gap = Some(4.0);
        st.padding = Some([16.0, 16.0, 16.0, 16.0]);
        st.radius = Some(8.0);
        st.width = Some(Length::Fraction(1.0));
        if restart_needed {
            st.background = Some(BG_WARN);
            st.border = Some((1.0, BORDER_WARN));
            b.div_box(
                Some(true),
                Some(&st),
                None,
                vec![
                    label_text_bold(b, "Restart required!", 16.0, TEXT_PRIMARY),
                    label_text(
                        b,
                        "Restart now to apply new plugins and their settings",
                        13.5,
                        TEXT_PRIMARY,
                    ),
                    build_styled_button(
                        b,
                        "Restart",
                        KEY_PLUGIN_RESTART_NOTICE,
                        "pv_plugins_restart",
                        BG_WARN_BTN,
                    ),
                ],
            )
        } else {
            st.background = Some(BG_CARD);
            st.border = Some((1.0, BORDER_SUBTLE));
            b.div_box(
                Some(true),
                Some(&st),
                None,
                vec![
                    label_text_bold(b, "Plugin Management", 16.0, TEXT_PRIMARY),
                    label_text(
                        b,
                        "Press the cog wheel or info icon to get more info on a plugin",
                        13.5,
                        TEXT_PRIMARY,
                    ),
                    label_text(
                        b,
                        "Plugins with a cog wheel have settings you can modify!",
                        13.5,
                        TEXT_PRIMARY,
                    ),
                ],
            )
        }
    };

    // 2. UIElementsButton card (direct translation of UIElements.tsx).
    let ui_elements_card = {
        let mut left_st = Style::column();
        left_st.gap = Some(2.0);
        left_st.grow = Some(1.0);
        let left = b.div_box(
            Some(true),
            Some(&left_st),
            None,
            vec![
                label_text_semibold(b, "Manage plugin UI elements", 14.0, TEXT_PRIMARY),
                label_text(
                    b,
                    "Allows you to hide buttons you don't like",
                    12.0,
                    TEXT_MUTED,
                ),
            ],
        );
        let arrow = icon_or_text(b, "icons/ChevronSmallRight.svg", 22.0, TEXT_MUTED, ">");
        let mut card_st = Style::row();
        card_st.align = Some(ALIGN_CENTER);
        card_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        card_st.padding = Some([16.0, 16.0, 16.0, 16.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(BG_CARD);
        card_st.border = Some((1.0, BORDER_SUBTLE));
        card_st.width = Some(Length::Fraction(1.0));
        card_st.pointer = true;
        b.div_box(
            Some(false),
            Some(&card_st),
            Some((KEY_PLUGIN_UI_ELEMENTS, "pv_ui_elements")),
            vec![left, arrow],
        )
    };

    let plugins = plugin_chain().plugins();
    let config_snap = host_state()
        .lock()
        .map(|h| h.config.clone())
        .unwrap_or_default();

    // 3. Filters section (direct translation of index.tsx lines 267-308 + .vc-plugins-filter-controls).
    let filter = current_filter();
    let dropdown_open = FILTER_DROPDOWN_OPEN.load(Ordering::Acquire);
    let search_focused = PLUGIN_SEARCH_FOCUSED.load(Ordering::Acquire);
    let search_query = current_search_query();
    let search_query_lower = search_query.trim().to_lowercase();
    let filter_section = {
        let mut search_st = Style::row();
        search_st.align = Some(ALIGN_CENTER);
        search_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        search_st.height = Some(Length::Px(40.0));
        search_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
        search_st.radius = Some(8.0);
        search_st.background = Some(BG_INPUT);
        search_st.border = Some((1.0, if search_focused { BG_ACCENT } else { BORDER_SUBTLE }));
        search_st.width = Some(Length::Fraction(1.0));
        search_st.pointer = true;
        let search_text = if search_query.is_empty() {
            if search_focused {
                styled_text(b, SharedString::of("|"), 14.0, TEXT_PRIMARY)
            } else {
                label_text(b, "Search for a plugin...", 14.0, TEXT_MUTED)
            }
        } else {
            let display = if search_focused {
                format!("{search_query}|")
            } else {
                search_query.clone()
            };
            styled_text(b, SharedString::from_owned(display), 14.0, TEXT_PRIMARY)
        };
        let mut search_children = vec![search_text];
        if !search_query.is_empty() {
            let mut clear_st = Style::row();
            clear_st.align = Some(ALIGN_CENTER);
            clear_st.justify = Some(JUSTIFY_CENTER);
            clear_st.padding = Some([2.0, 6.0, 2.0, 6.0]);
            clear_st.radius = Some(4.0);
            clear_st.pointer = true;
            search_children.push(b.div_box(
                Some(false),
                Some(&clear_st),
                Some((KEY_PLUGIN_SEARCH_CLEAR, "pv_plugin_search_clear")),
                vec![label_text(b, "×", 16.0, TEXT_MUTED)],
            ));
        }
        let search_box = b.div_box(
            Some(false),
            Some(&search_st),
            Some((KEY_PLUGIN_SEARCH_FOCUS, "pv_plugin_search_box")),
            search_children,
        );

        // Left half: Select dropdown matching upstream Select ("Show All ▾").
        let mut select_st = Style::row();
        select_st.align = Some(ALIGN_CENTER);
        select_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        select_st.height = Some(Length::Px(40.0));
        select_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
        select_st.radius = Some(8.0);
        select_st.background = Some(BG_INPUT);
        select_st.border = Some((1.0, if dropdown_open { BG_ACCENT } else { BORDER_SUBTLE }));
        select_st.grow = Some(1.0);
        select_st.shrink = Some(1.0);
        select_st.width = Some(Length::Fraction(0.5));
        select_st.min_width = Some(Length::Px(0.0));
        select_st.pointer = true;
        let select_box = b.div_box(
            Some(false),
            Some(&select_st),
            Some((KEY_FILTER_DROPDOWN_TOGGLE, "pv_filter_select")),
            vec![
                label_text(b, filter.label(), 13.5, TEXT_PRIMARY),
                icon_or_text(
                    b,
                    if dropdown_open {
                        "icons/ChevronSmallUp.svg"
                    } else {
                        "icons/ChevronSmallDown.svg"
                    },
                    18.0,
                    TEXT_MUTED,
                    if dropdown_open { "▴" } else { "▾" },
                ),
            ],
        );

        // Right half: SearchableSelect placeholder ("Filter by Tags ▾").
        let mut tags_box_st = Style::row();
        tags_box_st.align = Some(ALIGN_CENTER);
        tags_box_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        tags_box_st.height = Some(Length::Px(40.0));
        tags_box_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
        tags_box_st.radius = Some(8.0);
        tags_box_st.background = Some(BG_INPUT);
        tags_box_st.border = Some((1.0, BORDER_SUBTLE));
        tags_box_st.grow = Some(1.0);
        tags_box_st.shrink = Some(1.0);
        tags_box_st.width = Some(Length::Fraction(0.5));
        tags_box_st.min_width = Some(Length::Px(0.0));
        let tags_box = b.div_box(
            Some(false),
            Some(&tags_box_st),
            None,
            vec![
                label_text(b, "Filter by Tags", 13.5, TEXT_MUTED),
                icon_or_text(b, "icons/ChevronSmallDown.svg", 18.0, TEXT_MUTED, "▾"),
            ],
        );

        let mut ctrl_row_st = Style::row();
        ctrl_row_st.gap = Some(10.0);
        ctrl_row_st.width = Some(Length::Fraction(1.0));
        let ctrl_row =
            b.div_box(Some(false), Some(&ctrl_row_st), None, vec![select_box, tags_box]);

        let mut sec_items = vec![
            label_text_bold(b, "Filters", 16.0, TEXT_PRIMARY),
            search_box,
            ctrl_row,
        ];

        if dropdown_open {
            let options = [
                (PluginFilter::All, KEY_FILTER_ALL, "pv_opt_all"),
                (PluginFilter::Favorites, KEY_FILTER_FAVORITES, "pv_opt_fav"),
                (PluginFilter::Enabled, KEY_FILTER_ENABLED, "pv_opt_en"),
                (PluginFilter::Disabled, KEY_FILTER_DISABLED, "pv_opt_dis"),
            ];
            let mut menu_items = Vec::new();
            for (opt, key, elem_id) in options {
                let active = filter == opt;
                let mut item_st = Style::row();
                item_st.align = Some(ALIGN_CENTER);
                item_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
                item_st.height = Some(Length::Px(34.0));
                item_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
                item_st.radius = Some(6.0);
                item_st.width = Some(Length::Fraction(1.0));
                item_st.pointer = true;
                if active {
                    item_st.background = Some(BG_PILL);
                }
                menu_items.push(b.div_box(
                    Some(false),
                    Some(&item_st),
                    Some((key, elem_id)),
                    vec![
                        label_text(b, opt.label(), 13.0, TEXT_PRIMARY),
                        if active {
                            icon_or_text(b, "icons/CheckmarkSmallBold.svg", 16.0, BG_ACCENT, "✓")
                        } else {
                            label_text(b, "", 13.0, BG_ACCENT)
                        },
                    ],
                ));
            }
            let mut menu_st = Style::column();
            menu_st.padding = Some([4.0, 4.0, 4.0, 4.0]);
            menu_st.gap = Some(2.0);
            menu_st.radius = Some(8.0);
            menu_st.background = Some(BG_MODAL);
            menu_st.border = Some((1.0, BORDER_SUBTLE));
            menu_st.width = Some(Length::Fraction(0.5));
            sec_items.push(b.div_box(Some(true), Some(&menu_st), None, menu_items));
        }

        let mut sec_st = Style::column();
        sec_st.gap = Some(8.0);
        sec_st.padding = Some([4.0, 0.0, 4.0, 0.0]);
        b.div_box(Some(true), Some(&sec_st), None, sec_items)
    };

    // 4. Split plugins into optional & required, sorted alphabetically like upstream index.tsx
    //    with favorites floated to the top.
    let mut optional_entries = Vec::new();
    let mut required_entries = Vec::new();
    for (idx, plugin) in plugins.iter().enumerate() {
        let meta = plugin.meta();
        let enabled = config_snap.is_enabled(meta.id, meta.required);
        let is_fav = is_plugin_favorite(&config_snap, meta.id);
        match filter {
            PluginFilter::Favorites if !is_fav => continue,
            PluginFilter::Enabled if !enabled => continue,
            PluginFilter::Disabled if enabled => continue,
            _ => {}
        }
        if !plugin_matches_query(meta, &search_query_lower) {
            continue;
        }
        if meta.required {
            required_entries.push((is_fav, meta.name, idx, plugin, enabled));
        } else {
            optional_entries.push((is_fav, meta.name, idx, plugin, enabled));
        }
    }
    optional_entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    required_entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));

    let optional_cards: Vec<AnySlot> = optional_entries
        .into_iter()
        .map(|(is_fav, _, idx, plugin, enabled)| {
            build_plugin_card(b, idx, plugin.as_ref(), enabled, false, is_fav)
        })
        .collect();
    let required_cards: Vec<AnySlot> = required_entries
        .into_iter()
        .map(|(is_fav, _, idx, plugin, enabled)| {
            build_plugin_card(b, idx, plugin.as_ref(), enabled, true, is_fav)
        })
        .collect();

    let mut top_cards_st = Style::column();
    top_cards_st.gap = Some(8.0);
    top_cards_st.width = Some(Length::Fraction(1.0));
    let top_cards = b.div_box(Some(true), Some(&top_cards_st), None, vec![info_card, ui_elements_card]);

    let mut children = vec![
        top_cards,
        filter_section,
        label_text_bold(b, "Plugins", 16.0, TEXT_PRIMARY),
    ];
    if optional_cards.is_empty() {
        children.push(label_text(
            b,
            "No plugins meet the search criteria.",
            13.5,
            TEXT_MUTED,
        ));
    } else {
        children.extend(build_plugin_grid_rows(b, optional_cards));
    }

    // 5. Divider + Required Plugins section matching upstream.
    children.push(build_divider(b));
    children.push(label_text_bold(b, "Required Plugins", 16.0, TEXT_PRIMARY));
    if required_cards.is_empty() {
        children.push(label_text(
            b,
            "No plugins meet the search criteria.",
            13.5,
            TEXT_MUTED,
        ));
    } else {
        children.extend(build_plugin_grid_rows(b, required_cards));
    }

    let mut col_st = Style::column();
    col_st.gap = Some(16.0);
    b.div_box(Some(true), Some(&col_st), None, children)
}

unsafe fn build_themes_tab(b: &Builders) -> AnySlot {
    let subtab = THEME_SUBTAB.load(Ordering::Acquire);
    let tab_row = {
        let mut st = Style::row();
        st.gap = Some(12.0);
        let b_local = build_styled_button(
            b,
            "Local Themes",
            KEY_THEME_TAB_LOCAL,
            "pv_theme_local",
            if subtab == 0 { BG_INFO_GREEN } else { BG_CARD_ALT },
        );
        let b_online = build_styled_button(
            b,
            "Online Themes",
            KEY_THEME_TAB_ONLINE,
            "pv_theme_online",
            if subtab == 1 { BG_INFO_GREEN } else { BG_CARD_ALT },
        );
        b.div_box(Some(false), Some(&st), None, vec![b_local, b_online])
    };

    let warn_card = build_colored_card(
        b,
        "Theme Performance",
        Some(SharedString::of(
            "Themes and custom CSS have the potential to cause major lag! If you experience performance issues, try disabling your themes and CSS to see if they're the cause.",
        )),
        BG_INFO_GREEN,
        BORDER_INFO_GREEN,
        Vec::new(),
    );

    if subtab == 0 {
        let find_card = build_card(
            b,
            "Find Themes:",
            Some(SharedString::of(
                "— BetterDiscord theme list\n— GitHub\n\nIf using the BD site, click on \"Download\" and place the downloaded .theme.css file into your themes folder.",
            )),
            Vec::new(),
        );

        let ext_card = build_card(
            b,
            "External Resources",
            Some(SharedString::of(
                "For security reasons, loading resources (styles, fonts, images, ...) from most sites is blocked.\nMake sure all your assets are hosted on GitHub, GitLab, Codeberg, Imgur, Discord or Google Fonts.",
            )),
            Vec::new(),
        );

        let (css_file, base_theme, accent) = host_state()
            .lock()
            .map(|h| {
                (
                    h.config
                        .theme
                        .css_file
                        .clone()
                        .unwrap_or_else(|| "none".to_string()),
                    h.config
                        .theme
                        .base_theme
                        .clone()
                        .unwrap_or_else(|| "none".to_string()),
                    h.config
                        .theme
                        .accent_hex
                        .clone()
                        .unwrap_or_else(|| "none".to_string()),
                )
            })
            .unwrap_or_default();

        let local_actions_bar = {
            let mut row_st = Style::row();
            row_st.wrap = true;
            row_st.gap = Some(8.0);
            let row = b.div_box(
                Some(false),
                Some(&row_st),
                None,
                vec![
                    build_styled_button(
                        b,
                        "Open Themes Folder",
                        KEY_OPEN_THEMES_DIR,
                        "pv_open_themes_dir",
                        BG_PILL,
                    ),
                    build_styled_button(
                        b,
                        "Load missing Themes",
                        KEY_RELOAD_THEMES,
                        "pv_reload_themes",
                        BG_PILL,
                    ),
                    build_styled_button(
                        b,
                        "Edit QuickCSS",
                        KEY_EDIT_QUICKCSS,
                        "pv_themes_quickcss",
                        BG_PILL,
                    ),
                ],
            );
            let mut bar_st = Style::column();
            bar_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
            bar_st.radius = Some(8.0);
            bar_st.background = Some(BG_CARD_ALT);
            let bar = b.div_box(Some(true), Some(&bar_st), None, vec![row]);

            let mut sec_st = Style::column();
            sec_st.gap = Some(8.0);
            b.div_box(
                Some(true),
                Some(&sec_st),
                None,
                vec![label_text(b, "Local Themes", 14.0, TEXT_PRIMARY), bar],
            )
        };

        let active_idx = match base_theme.as_str() {
            "dark" => 1,
            "light" => 2,
            "midnight" => 3,
            _ => 0,
        };
        let mut preset_btns = Vec::new();
        for (idx, name) in THEME_PRESETS.iter().enumerate() {
            preset_btns.push(build_styled_button(
                b,
                name,
                KEY_THEME_PRESET_BASE + idx as u64,
                name,
                if idx == active_idx { BG_ACCENT } else { BG_PILL },
            ));
        }
        preset_btns.push(build_styled_button(
            b,
            "Clear Theme Overrides",
            KEY_CLEAR_THEME,
            "pv_clear_theme",
            BG_PILL,
        ));
        let local_files = list_local_themes();
        let mut theme_file_btns = Vec::new();
        for (idx, path) in local_files.iter().take(64).enumerate() {
            let file_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("theme.css");
            let is_active = css_file == path.to_string_lossy();
            theme_file_btns.push(build_owned_button(
                b,
                if is_active {
                    format!("✓ {file_name}")
                } else {
                    file_name.to_string()
                },
                KEY_THEME_FILE_BASE + idx as u64,
                "pv_theme_file",
                if is_active { BG_ACCENT } else { BG_PILL },
            ));
        }
        let local_files_card = build_card(
            b,
            "Installed .theme.css Files",
            Some(SharedString::from_owned(if local_files.is_empty() {
                format!(
                    "No .theme.css files found yet. Place files in {} and click \"Load missing Themes\".",
                    themes_dir().display()
                )
            } else {
                format!("Found {} theme file(s). Click one to toggle it active.", local_files.len())
            })),
            theme_file_btns,
        );

        let overrides_card = build_card(
            b,
            "ManaTheme Overrides (Phoenix)",
            Some(SharedString::from_owned(format!(
                "Theme CSS file: {css_file} | Base theme: {base_theme} | Accent: {accent}"
            ))),
            preset_btns,
        );

        let mut col_st = Style::column();
        col_st.gap = Some(12.0);
        b.div_box(
            Some(true),
            Some(&col_st),
            None,
            vec![
                tab_row,
                warn_card,
                find_card,
                ext_card,
                local_actions_bar,
                local_files_card,
                overrides_card,
            ],
        )
    } else {
        let online_card = build_card(
            b,
            "Online Themes",
            Some(SharedString::of(
                "Remote @import / CSS theme links are not fetched inside the native GPUI sandbox. Download a .theme.css file locally and load it from the Local Themes tab or Win32 Settings window.",
            )),
            Vec::new(),
        );
        let mut col_st = Style::column();
        col_st.gap = Some(12.0);
        b.div_box(
            Some(true),
            Some(&col_st),
            None,
            vec![tab_row, warn_card, online_card],
        )
    }
}

unsafe fn build_updater_tab(b: &Builders) -> AnySlot {
    let prof = build::current();
    let repo_card = build_card(
        b,
        "Repo",
        Some(SharedString::from_owned(format!(
            "Nickyangtpe/PhoenixVencord — Native Rust/GPUI build (pv-loader / pv-proxy). Target client: Discord Phoenix {}.",
            prof.build.as_str()
        ))),
        Vec::new(),
    );
    let updates_card = build_card(
        b,
        "Updates",
        Some(SharedString::of(
            "Automatic JS-bundle hot-updating from upstream Vencord is not applicable on native Phoenix builds. Update by rebuilding or replacing the Beta package.",
        )),
        vec![build_styled_button(
            b,
            "Show Build Info",
            KEY_UPDATER_BUILD_INFO,
            "pv_updater_log",
            BG_ACCENT,
        )],
    );
    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(Some(true), Some(&col_st), None, vec![repo_card, updates_card])
}

unsafe fn build_cloud_tab(b: &Builders) -> AnySlot {
    let setup_section = {
        let sw_cloud = b.switch_row(
            "pv_cloud_enable",
            "Enable Cloud Integrations",
            Some("This will request authorization if you have not yet set up cloud integrations (not active in PhoenixVencord yet)."),
            false,
            KEY_CLOUD_INFO,
        );

        let backend_box = {
            let mut st = Style::column();
            st.padding = Some([10.0, 14.0, 10.0, 14.0]);
            st.radius = Some(6.0);
            st.background = Some(BG_INPUT);
            st.border = Some((1.0, BORDER_SUBTLE));
            b.div_box(
                Some(true),
                Some(&st),
                None,
                vec![label_text(b, "https://api.vencord.dev/", 13.0, TEXT_PRIMARY)],
            )
        };

        let mut sec_st = Style::column();
        sec_st.gap = Some(10.0);
        b.div_box(
            Some(true),
            Some(&sec_st),
            None,
            vec![
                label_text(b, "Cloud Integrations", 15.0, TEXT_PRIMARY),
                label_text(
                    b,
                    "Vencord comes with a cloud integration that adds goodies like settings sync across devices. It respects your privacy, and the source code is AGPL 3.0 licensed so you can host it yourself.",
                    13.0,
                    TEXT_MUTED,
                ),
                sw_cloud,
                label_text(b, "Backend URL", 13.0, TEXT_PRIMARY),
                backend_box,
                build_styled_button(
                    b,
                    "Reauthorise (Not yet active on Phoenix)",
                    KEY_CLOUD_INFO,
                    "pv_cloud_reauth",
                    BG_ACCENT,
                ),
            ],
        )
    };

    let sync_section = {
        let sw_sync = b.switch_row(
            "pv_cloud_sync",
            "Enable Settings Sync",
            Some("Save your Vencord settings to the cloud so you can easily keep them the same on all your devices."),
            false,
            KEY_CLOUD_INFO,
        );
        let mut row_st = Style::row();
        row_st.gap = Some(10.0);
        let sync_btns = b.div_box(
            Some(false),
            Some(&row_st),
            None,
            vec![
                build_styled_button(
                    b,
                    "Upload Settings",
                    KEY_TAB_BASE + VencordPage::Backup.number() as u64,
                    "pv_cloud_upload",
                    BG_SUCCESS,
                ),
                build_styled_button(
                    b,
                    "Download Settings",
                    KEY_TAB_BASE + VencordPage::Backup.number() as u64,
                    "pv_cloud_download",
                    BG_DANGER,
                ),
            ],
        );

        let mut sec_st = Style::column();
        sec_st.gap = Some(10.0);
        b.div_box(
            Some(true),
            Some(&sec_st),
            None,
            vec![
                label_text(b, "Settings Sync", 15.0, TEXT_PRIMARY),
                sw_sync,
                sync_btns,
            ],
        )
    };

    let reset_section = {
        let mut row_st = Style::row();
        row_st.gap = Some(10.0);
        let reset_btns = b.div_box(
            Some(false),
            Some(&row_st),
            None,
            vec![
                build_styled_button(
                    b,
                    "Delete Settings from Cloud",
                    KEY_CLOUD_INFO,
                    "pv_cloud_del_settings",
                    BG_DANGER,
                ),
                build_styled_button(
                    b,
                    "Delete your Cloud Account",
                    KEY_CLOUD_INFO,
                    "pv_cloud_del_acct",
                    BG_DANGER,
                ),
            ],
        );
        let mut sec_st = Style::column();
        sec_st.gap = Some(8.0);
        b.div_box(
            Some(true),
            Some(&sec_st),
            None,
            vec![label_text(b, "Reset Cloud Data", 15.0, TEXT_PRIMARY), reset_btns],
        )
    };

    let mut col_st = Style::column();
    col_st.gap = Some(18.0);
    b.div_box(
        Some(true),
        Some(&col_st),
        None,
        vec![setup_section, sync_section, reset_section],
    )
}

unsafe fn build_patch_helper_tab(b: &Builders) -> AnySlot {
    let prof = build::current();
    let info_card = build_card(
        b,
        "Patch Helper",
        Some(SharedString::of(
            "Upstream Vencord webpack Patch Helper applies to JS bundles. On Discord Phoenix (native Rust + GPUI), PhoenixVencord uses RVA/prologue-verified native detours and REST/Gateway observers.",
        )),
        Vec::new(),
    );
    let dev_rva_str = prof
        .rva_developer_render
        .map(|r| format!("{r:#x}"))
        .unwrap_or_else(|| "none".to_string());
    let hooks_body = format!(
        "— http_send ({:#x}) / gateway_send_text ({:#x}) / gateway_inflate ({:#x}) / gateway_frame ({:#x})\n— mana_set_global ({:#x}) / mana_theme_sync ({:#x})\n— settings_sidebar ({:#x})\n— settings_section ({:#x})\n— developer_render ({dev_rva_str})\n— settings_title ({:#x})",
        prof.http_send.rva,
        prof.gateway_send_text.rva,
        prof.gateway_inflate.rva,
        prof.gateway_frame.rva,
        prof.mana_set_global.rva,
        prof.mana_theme_sync.rva,
        prof.rva_list_call,
        prof.rva_settings_section,
        prof.rva_settings_title,
    );
    let hooks_card = build_card(
        b,
        "Active Native Hooks",
        Some(SharedString::from_owned(format!(
            "Target build: Discord Phoenix {}\n{hooks_body}",
            prof.build.as_str()
        ))),
        Vec::new(),
    );
    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(Some(true), Some(&col_st), None, vec![info_card, hooks_card])
}

unsafe fn build_backup_tab(b: &Builders) -> AnySlot {
    let json_len = host_state()
        .lock()
        .ok()
        .and_then(|h| serde_json::to_string(&h.config).ok())
        .map(|s| s.len())
        .unwrap_or(0);
    let warn_card = build_colored_card(
        b,
        "Warning",
        Some(SharedString::of(
            "Importing a settings file will overwrite your current settings.",
        )),
        BG_INFO_GREEN,
        BORDER_INFO_GREEN,
        Vec::new(),
    );
    let desc = format!(
        "You can import and export your Vencord settings as a JSON file. This allows you to easily transfer your settings to another device, or recover your settings after reinstalling Vencord or Discord.\nCurrent serialized PV_CONFIG size: {json_len} bytes."
    );
    let list_text = "— Custom QuickCSS\n— Theme Links\n— Plugin Settings";

    let mut btn_row = Style::row();
    btn_row.gap = Some(10.0);
    let btns = b.div_box(
        Some(false),
        Some(&btn_row),
        None,
        vec![
            build_styled_button(
                b,
                "Import Settings",
                KEY_BACKUP_IMPORT,
                "pv_backup_import",
                BG_ACCENT,
            ),
            build_styled_button(
                b,
                "Export Settings",
                KEY_BACKUP_EXPORT,
                "pv_backup_export",
                BG_ACCENT,
            ),
        ],
    );

    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(
        Some(true),
        Some(&col_st),
        None,
        vec![
            warn_card,
            styled_text(b, SharedString::from_owned(desc), 13.0, TEXT_MUTED),
            label_text(b, "Settings Export contains:", 13.0, TEXT_PRIMARY),
            label_text(b, list_text, 13.0, TEXT_MUTED),
            btns,
        ],
    )
}

unsafe fn build_mcp_section(
    b: &Builders,
    title: &'static str,
    body: Option<SharedString>,
    children: Vec<AnySlot>,
) -> AnySlot {
    let mut all = Vec::with_capacity(children.len() + 2);
    all.push(label_text(b, title, 15.0, TEXT_PRIMARY));
    if let Some(ss) = body {
        all.push(styled_text(b, ss, 13.0, TEXT_MUTED));
    }
    all.extend(children);
    let mut st = Style::column();
    st.gap = Some(8.0);
    st.padding = Some([14.0, 14.0, 14.0, 14.0]);
    st.radius = Some(8.0);
    st.background = Some(BG_CARD);
    st.border = Some((1.0, BORDER_SUBTLE));
    b.div_box(Some(true), Some(&st), None, all)
}

unsafe fn build_mcp_tab(b: &Builders) -> AnySlot {
    use super::mcp::{is_server_running, bound_port, mcp_state, ApprovalStatus, McpMode};
    use serde_json::Value;

    let running = is_server_running();
    let active_port = bound_port();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let (cfg, pending, history, audit_rows, last_err) = mcp_state()
        .lock()
        .map(|mut s| {
            s.expire_stale(now);
            let pending: Vec<super::mcp::PendingApproval> = mcp_pending_ids(&s)
                .iter()
                .filter_map(|id| s.approvals.get(id).cloned())
                .collect();
            let history: Vec<super::mcp::PendingApproval> = s
                .approval_order
                .iter()
                .rev()
                .filter_map(|id| s.approvals.get(id))
                .filter(|r| r.status != ApprovalStatus::Pending)
                .take(10)
                .cloned()
                .collect();
            let audit_rows: Vec<Value> = s.audit_tail(12);
            (s.config.clone(), pending, history, audit_rows, s.last_error.clone())
        })
        .unwrap_or_default();

    let tok = super::mcp::token_status();
    let token_configured = tok["configured"].as_bool().unwrap_or(false);
    let token_fingerprint = tok["fingerprint"].as_str().unwrap_or("none");
    let token_source = tok["source"].as_str().unwrap_or("unknown");

    // --- Header: status, endpoint, badges, feedback -------------------------
    let endpoint = if running {
        format!("http://127.0.0.1:{active_port}/mcp")
    } else {
        format!("http://127.0.0.1:{}/mcp (not listening)", cfg.bind_port)
    };
    let header_body = format!(
        "Loopback-only JSON-RPC 2.0 endpoint: {endpoint}  (POST /mcp, GET /health; no HTML dashboard, no CORS).\nToken: {}. Never written to disk, logs, or audit (fingerprint only).",
        if token_configured {
            format!("captured in memory via {token_source} (fingerprint {token_fingerprint})")
        } else {
            "not captured yet — make one request in the isolated client so the loader can cache it in memory".to_string()
        }
    );
    let status_btn = build_owned_button(
        b,
        if running { "Stop MCP Server".to_string() } else { "Start MCP Server".to_string() },
        KEY_MCP_TOGGLE_SERVER,
        "pv_mcp_toggle_srv",
        if running { BG_DANGER } else { BG_SUCCESS },
    );
    let mut badge_st = Style::row();
    badge_st.wrap = true;
    badge_st.gap = Some(8.0);
    badge_st.align = Some(ALIGN_CENTER);
    let badges = b.div_box(
        Some(false),
        Some(&badge_st),
        None,
        vec![
            build_badge(
                b,
                if running { "● Running".to_string() } else { "● Stopped".to_string() },
                if running { BG_SUCCESS } else { BG_DANGER },
            ),
            build_badge(b, format!("Mode: {}", cfg.mode.short_label()), BG_ACCENT),
            build_badge(
                b,
                if cfg.read_only { "Read-Only: ON".to_string() } else { "Read-Only: OFF".to_string() },
                if cfg.read_only { BG_INFO_GREEN } else { BG_WARN_BTN },
            ),
            build_badge(
                b,
                if cfg.require_approval { "Approval Gate: ON".to_string() } else { "Approval Gate: OFF".to_string() },
                if cfg.require_approval { BG_INFO_GREEN } else { BG_WARN_BTN },
            ),
            build_badge(
                b,
                if cfg.audit_enabled { "Audit: ON".to_string() } else { "Audit: OFF".to_string() },
                if cfg.audit_enabled { BG_PILL } else { BG_WARN_BTN },
            ),
            build_badge(
                b,
                if token_configured { format!("Token: {token_fingerprint}") } else { "Token: not captured".to_string() },
                if token_configured { BG_PILL } else { BG_WARN_BTN },
            ),
            build_badge(b, format!("Tools: {}", super::mcp::tool_count()), BG_PILL),
            build_badge(b, format!("Pending: {}", pending.len()), if pending.is_empty() { BG_PILL } else { BG_WARN_BTN }),
        ],
    );
    let mut header_children = vec![badges, status_btn];
    if let Some(err) = last_err {
        header_children.push(styled_text(
            b,
            SharedString::from_owned(format!("Last error: {err}")),
            12.0,
            Hsla { h: 0.0, s: 0.85, l: 0.65, a: 1.0 },
        ));
    }
    if let Some(fb) = current_mcp_feedback() {
        header_children.push(styled_text(
            b,
            SharedString::from_owned(format!("Status: {fb}")),
            12.0,
            Hsla { h: 0.65, s: 0.85, l: 0.75, a: 1.0 },
        ));
    }
    let header_card = build_mcp_section(
        b,
        "MCP Integration (Embedded Native UI)",
        Some(SharedString::from_owned(header_body)),
        header_children,
    );

    // --- Catalog & token card ----------------------------------------------
    let cat = super::mcp::catalog_overview();
    let by_risk = &cat["by_risk"];
    let reg = &cat["registry"];
    let reg_status = &reg["by_status"];
    let categories: Vec<String> = reg["by_category"]
        .as_object()
        .map(|m| {
            m.iter()
                .take(10)
                .map(|(k, v)| format!("{k}:{}", v.as_u64().unwrap_or(0)))
                .collect()
        })
        .unwrap_or_default();
    let catalog_lines = vec![
        styled_text(
            b,
            SharedString::from_owned(format!(
                "Tool catalog: {} tools ({} local + {} Discord REST) — read {} | write {} | admin {} | destructive {} | sensitive {}",
                cat["total"].as_u64().unwrap_or(0),
                cat["local"].as_u64().unwrap_or(0),
                cat["rest"].as_u64().unwrap_or(0),
                by_risk["read"].as_u64().unwrap_or(0),
                by_risk["write"].as_u64().unwrap_or(0),
                by_risk["admin"].as_u64().unwrap_or(0),
                by_risk["destructive"].as_u64().unwrap_or(0),
                by_risk["sensitive"].as_u64().unwrap_or(0),
            )),
            12.0,
            TEXT_PRIMARY,
        ),
        styled_text(
            b,
            SharedString::from_owned(format!(
                "API registry: {} endpoints — implemented {} | documented {} | unsupported {}",
                reg["total"].as_u64().unwrap_or(0),
                reg_status["implemented"].as_u64().unwrap_or(0),
                reg_status["documented"].as_u64().unwrap_or(0),
                reg_status["unsupported"].as_u64().unwrap_or(0),
            )),
            12.0,
            TEXT_PRIMARY,
        ),
        styled_text(
            b,
            SharedString::from_owned(format!(
                "Categories: {}",
                if categories.is_empty() { "none".to_string() } else { categories.join(", ") }
            )),
            12.0,
            TEXT_MUTED,
        ),
        styled_text(
            b,
            SharedString::of("Bot tokens are not supported. Uploads/attachments are disabled (files never leave the machine)."),
            12.0,
            TEXT_MUTED,
        ),
    ];
    let catalog_card = build_mcp_section(b, "Tool Catalog & API Registry", None, catalog_lines);

    // --- Interaction method card -------------------------------------------
    let mut row_st = Style::row();
    row_st.gap = Some(8.0);
    row_st.align = Some(ALIGN_CENTER);
    row_st.wrap = true;
    let mode_row = b.div_box(
        Some(false),
        Some(&row_st),
        None,
        vec![
            build_styled_button(
                b,
                if cfg.mode == McpMode::UiInteraction {
                    "● 1. 透過介面互動（推薦）"
                } else {
                    "○ 1. 透過介面互動（推薦）"
                },
                KEY_MCP_MODE_UI,
                "pv_mcp_mode_ui",
                if cfg.mode == McpMode::UiInteraction { BG_ACCENT } else { BG_CARD_ALT },
            ),
            build_styled_button(
                b,
                if cfg.mode == McpMode::ApiRequest {
                    "● 2. API 請求（風險）"
                } else {
                    "○ 2. API 請求（風險）"
                },
                KEY_MCP_MODE_API,
                "pv_mcp_mode_api",
                if cfg.mode == McpMode::ApiRequest { BG_WARN_BTN } else { BG_CARD_ALT },
            ),
        ],
    );
    let mode_desc = match cfg.mode {
        McpMode::UiInteraction => "Recommended: drives Discord's native interface without calling self-bot REST APIs or using the raw token. The GUI interaction backend is queued for TODO E3; API tools return ui_backend_not_implemented for now.",
        McpMode::ApiRequest => "Risky (self-bot): based on the discord-user-mcp design, reimplemented in Rust — loopback JSON-RPC 2.0, hard server-side approval gate, read-only switch, allow-list scope, redacted audit. Automating a user account may violate Discord ToS.",
    };
    let mode_card = build_mcp_section(
        b,
        "Interaction Method",
        Some(SharedString::of(mode_desc)),
        vec![mode_row],
    );

    // --- Safety controls card ----------------------------------------------
    let controls_row = b.div_box(
        Some(false),
        Some(&row_st),
        None,
        vec![
            build_styled_button(
                b,
                if cfg.read_only { "Read-Only: ON" } else { "Read-Only: OFF" },
                KEY_MCP_TOGGLE_READONLY,
                "pv_mcp_ro",
                if cfg.read_only { BG_ACCENT } else { BG_CARD_ALT },
            ),
            build_styled_button(
                b,
                if cfg.require_approval { "Require Approval: ON" } else { "Require Approval: OFF" },
                KEY_MCP_TOGGLE_APPROVAL,
                "pv_mcp_ra",
                if cfg.require_approval { BG_ACCENT } else { BG_CARD_ALT },
            ),
            build_styled_button(
                b,
                if cfg.audit_enabled { "Audit Log: ON" } else { "Audit Log: OFF" },
                KEY_MCP_TOGGLE_AUDIT,
                "pv_mcp_aud",
                if cfg.audit_enabled { BG_ACCENT } else { BG_CARD_ALT },
            ),
        ],
    );
    let knobs_row = b.div_box(
        Some(false),
        Some(&row_st),
        None,
        vec![
            label_text(b, "Approval TTL:", 12.0, TEXT_MUTED),
            build_styled_button(b, "-30s", KEY_MCP_TTL_DEC, "pv_mcp_ttl_dec", BG_CARD_ALT),
            styled_text(
                b,
                SharedString::from_owned(format!("{}s", cfg.clamped_ttl())),
                13.0,
                TEXT_PRIMARY,
            ),
            build_styled_button(b, "+30s", KEY_MCP_TTL_INC, "pv_mcp_ttl_inc", BG_CARD_ALT),
            label_text(b, "Port:", 12.0, TEXT_MUTED),
            build_styled_button(b, "-", KEY_MCP_PORT_DEC, "pv_mcp_port_dec", BG_CARD_ALT),
            styled_text(
                b,
                SharedString::from_owned(format!("{}", cfg.bind_port)),
                13.0,
                TEXT_PRIMARY,
            ),
            build_styled_button(b, "+", KEY_MCP_PORT_INC, "pv_mcp_port_inc", BG_CARD_ALT),
        ],
    );
    let fmt_scope = |list: &[String]| -> String {
        if list.is_empty() {
            "unrestricted".to_string()
        } else {
            clip_chars(&list.join(", "), 140)
        }
    };
    let scope_lines = vec![
        styled_text(
            b,
            SharedString::from_owned(format!(
                "Allow-list (empty = unrestricted; enforced on every tool call):\n  Users: {}\n  Channels: {}\n  Guilds: {}",
                fmt_scope(&cfg.allowed_users),
                fmt_scope(&cfg.allowed_channels),
                fmt_scope(&cfg.allowed_guilds),
            )),
            12.0,
            TEXT_MUTED,
        ),
        styled_text(
            b,
            SharedString::of("Settings persist in %LOCALAPPDATA%\\PhoenixVencord\\mcp-settings.json. No MCP tool can approve its own request. Audit file rotates at 5 MiB."),
            12.0,
            TEXT_MUTED,
        ),
    ];
    let mut security_children = vec![controls_row, knobs_row];
    security_children.extend(scope_lines);
    let security_card = build_mcp_section(b, "API Safety Controls", None, security_children);

    // --- Pending approvals card --------------------------------------------
    let mut approval_children: Vec<AnySlot> = Vec::new();
    if pending.is_empty() {
        approval_children.push(styled_text(
            b,
            SharedString::of("No pending approval requests."),
            12.0,
            TEXT_MUTED,
        ));
    } else {
        for (idx, req) in pending.iter().enumerate() {
            let remaining = req.expires_at.saturating_sub(now);
            let high = req.risk.is_high_risk();
            let mut lines: Vec<AnySlot> = Vec::new();
            let mut tags_st = Style::row();
            tags_st.wrap = true;
            tags_st.gap = Some(6.0);
            tags_st.align = Some(ALIGN_CENTER);
            lines.push(b.div_box(
                Some(false),
                Some(&tags_st),
                None,
                vec![
                    build_badge(b, format!("{} {}", req.method, req.tool), if high { BG_DANGER } else { BG_PILL }),
                    build_badge(
                        b,
                        format!("{} ({})", req.risk.label(), req.risk.as_str()),
                        if high { BG_WARN_BTN } else { BG_PILL },
                    ),
                    build_badge(
                        b,
                        format!("expires in {remaining}s"),
                        if remaining <= 30 { BG_DANGER } else { BG_PILL },
                    ),
                    build_badge(
                        b,
                        if req.requires_typed_confirmation {
                            "typed APPROVE required".to_string()
                        } else {
                            "one-click approve".to_string()
                        },
                        if req.requires_typed_confirmation { BG_WARN_BTN } else { BG_PILL },
                    ),
                ],
            ));
            lines.push(styled_text(
                b,
                SharedString::from_owned(format!("ID: {}", req.id)),
                12.0,
                TEXT_PRIMARY,
            ));
            lines.push(styled_text(
                b,
                SharedString::from_owned(format!(
                    "{} {}   endpoint: {}",
                    req.method,
                    req.path,
                    req.endpoint.as_deref().unwrap_or("(local / synthetic)")
                )),
                12.0,
                TEXT_PRIMARY,
            ));
            lines.push(styled_text(
                b,
                SharedString::from_owned(format!("Summary: {}", req.summary)),
                12.0,
                TEXT_PRIMARY,
            ));
            lines.push(styled_text(
                b,
                SharedString::from_owned(format!("Target: {}", req.target)),
                12.0,
                TEXT_MUTED,
            ));
            lines.push(styled_text(
                b,
                SharedString::from_owned(format!("Args: {}", compact_json(&req.arguments, 260))),
                12.0,
                TEXT_MUTED,
            ));
            lines.push(styled_text(
                b,
                SharedString::from_owned(format!(
                    "Args hash: {}   Created: {}   Expires: {}",
                    req.args_hash,
                    super::mcp::iso_time(req.created_at),
                    super::mcp::iso_time(req.expires_at)
                )),
                11.0,
                TEXT_MUTED,
            ));
            if high {
                lines.push(styled_text(
                    b,
                    SharedString::of("High-risk operation: type APPROVE in the confirmation field below before clicking Approve."),
                    12.0,
                    Hsla { h: 0.11, s: 0.86, l: 0.65, a: 1.0 },
                ));
            }
            let mut btn_st = Style::row();
            btn_st.gap = Some(8.0);
            btn_st.align = Some(ALIGN_CENTER);
            lines.push(b.div_box(
                Some(false),
                Some(&btn_st),
                None,
                vec![
                    build_owned_button(
                        b,
                        if req.requires_typed_confirmation {
                            "Approve (needs APPROVE)".to_string()
                        } else {
                            "Approve".to_string()
                        },
                        KEY_MCP_APPROVE_BASE + idx as u64,
                        "pv_mcp_app",
                        if high { BG_WARN_BTN } else { BG_SUCCESS },
                    ),
                    build_owned_button(
                        b,
                        "Deny".to_string(),
                        KEY_MCP_DENY_BASE + idx as u64,
                        "pv_mcp_deny",
                        BG_DANGER,
                    ),
                ],
            ));
            let mut col = Style::column();
            col.gap = Some(6.0);
            col.padding = Some([10.0, 10.0, 10.0, 10.0]);
            col.radius = Some(6.0);
            col.background = Some(BG_CARD_ALT);
            col.border = Some((1.0, if high { BORDER_WARN } else { BORDER_SUBTLE }));
            approval_children.push(b.div_box(Some(true), Some(&col), None, lines));
        }
    }

    // Typed APPROVE confirmation input.
    let phrase_focused = MCP_PHRASE_FOCUSED.load(Ordering::Acquire);
    let phrase = current_mcp_phrase();
    let mut input_st = Style::row();
    input_st.align = Some(ALIGN_CENTER);
    input_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    input_st.height = Some(Length::Px(36.0));
    input_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
    input_st.radius = Some(8.0);
    input_st.background = Some(BG_INPUT);
    input_st.border = Some((1.0, if phrase_focused { BG_ACCENT } else { BORDER_SUBTLE }));
    input_st.width = Some(Length::Fraction(1.0));
    input_st.pointer = true;
    let phrase_text = if phrase.is_empty() {
        if phrase_focused {
            styled_text(b, SharedString::of("|"), 13.0, TEXT_PRIMARY)
        } else {
            label_text(b, "Type APPROVE here to confirm high-risk requests", 13.0, TEXT_MUTED)
        }
    } else {
        let display = if phrase_focused {
            format!("{phrase}|")
        } else {
            phrase.clone()
        };
        styled_text(b, SharedString::from_owned(display), 13.0, TEXT_PRIMARY)
    };
    let mut phrase_children = vec![phrase_text];
    if !phrase.is_empty() {
        phrase_children.push(build_styled_button(
            b,
            "Clear",
            KEY_MCP_PHRASE_CLEAR,
            "pv_mcp_phrase_clr",
            BG_CARD_ALT,
        ));
    }
    let phrase_box = b.div_box(
        Some(false),
        Some(&input_st),
        Some((KEY_MCP_PHRASE_FOCUS, "pv_mcp_phrase_box")),
        phrase_children,
    );
    approval_children.push(styled_text(
        b,
        SharedString::of("Typed confirmation (case-insensitive, max 16 chars). Click the field, type APPROVE, then click Approve on the high-risk request."),
        11.0,
        TEXT_MUTED,
    ));
    approval_children.push(phrase_box);
    let mut queue_row = Style::row();
    queue_row.gap = Some(8.0);
    queue_row.align = Some(ALIGN_CENTER);
    queue_row.wrap = true;
    approval_children.push(b.div_box(
        Some(false),
        Some(&queue_row),
        None,
        vec![
            build_styled_button(
                b,
                "Queue Test Approval",
                KEY_MCP_TEST_QUEUED_APPROVAL,
                "pv_mcp_test_app",
                BG_CARD_ALT,
            ),
            styled_text(
                b,
                SharedString::of("Synthetic request with no channel_id: approving it only produces a validation error and never sends anything."),
                11.0,
                TEXT_MUTED,
            ),
        ],
    ));
    let approvals_card = build_mcp_section(
        b,
        "Pending Approvals (In-App Gate)",
        Some(SharedString::of(
            "All mutating API tool calls stop here until you click Approve or Deny. High-risk requests require typing APPROVE first.",
        )),
        approval_children,
    );

    // --- Recent approval history / results ---------------------------------
    let mut history_children: Vec<AnySlot> = Vec::new();
    if history.is_empty() {
        history_children.push(styled_text(
            b,
            SharedString::of("No decided approvals yet."),
            12.0,
            TEXT_MUTED,
        ));
    } else {
        for req in &history {
            let mut lines: Vec<AnySlot> = Vec::new();
            let (badge_bg, status_text) = match req.status {
                ApprovalStatus::Completed => (BG_SUCCESS, "completed"),
                ApprovalStatus::Failed => (BG_DANGER, "failed"),
                ApprovalStatus::Denied => (BG_DANGER, "denied"),
                ApprovalStatus::Cancelled => (BG_PILL, "cancelled"),
                ApprovalStatus::Expired => (BG_WARN_BTN, "expired"),
                ApprovalStatus::Approved => (BG_ACCENT, "approved"),
                ApprovalStatus::Executing => (BG_ACCENT, "executing"),
                ApprovalStatus::Pending => (BG_PILL, "pending"),
            };
            let mut tags_st = Style::row();
            tags_st.wrap = true;
            tags_st.gap = Some(6.0);
            tags_st.align = Some(ALIGN_CENTER);
            tags_st.gap = Some(6.0);
            lines.push(b.div_box(
                Some(false),
                Some(&tags_st),
                None,
                vec![
                    build_badge(b, status_text.to_string(), badge_bg),
                    build_badge(b, format!("{} {}", req.method, req.tool), BG_PILL),
                    build_badge(b, req.risk.as_str().to_string(), BG_PILL),
                ],
            ));
            lines.push(styled_text(
                b,
                SharedString::from_owned(format!(
                    "{} {} — {} (target: {})",
                    req.id,
                    req.path,
                    req.summary,
                    clip_chars(&req.target, 120)
                )),
                12.0,
                TEXT_PRIMARY,
            ));
            let decided = format!(
                "Decided: {} by {}",
                req.decided_at.map(super::mcp::iso_time).unwrap_or_else(|| "—".to_string()),
                req.decided_by.as_deref().unwrap_or("—")
            );
            let executed = req
                .executed_at
                .map(super::mcp::iso_time)
                .unwrap_or_else(|| "—".to_string());
            lines.push(styled_text(
                b,
                SharedString::from_owned(format!("{decided}   Executed: {executed}")),
                11.0,
                TEXT_MUTED,
            ));
            if let Some(note) = req.decision_note.as_deref().or(req.result_note.as_deref()) {
                lines.push(styled_text(
                    b,
                    SharedString::from_owned(format!("Note: {}", clip_chars(note, 180))),
                    11.0,
                    TEXT_MUTED,
                ));
            }
            if let Some(err) = &req.error {
                let code = err.get("code").and_then(Value::as_str).unwrap_or("");
                let msg = err
                    .get("message")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| compact_json(err, 200));
                lines.push(styled_text(
                    b,
                    SharedString::from_owned(if code.is_empty() {
                        format!("Error: {msg}")
                    } else {
                        format!("Error [{code}]: {msg}")
                    }),
                    12.0,
                    Hsla { h: 0.0, s: 0.85, l: 0.65, a: 1.0 },
                ));
            }
            if let Some(result) = &req.result {
                lines.push(styled_text(
                    b,
                    SharedString::from_owned(format!("Result: {}", compact_json(result, 260))),
                    12.0,
                    TEXT_PRIMARY,
                ));
            }
            let mut col = Style::column();
            col.gap = Some(4.0);
            col.padding = Some([8.0, 10.0, 8.0, 10.0]);
            col.radius = Some(6.0);
            col.background = Some(BG_CARD_ALT);
            col.border = Some((1.0, BORDER_SUBTLE));
            history_children.push(b.div_box(Some(true), Some(&col), None, lines));
        }
    }
    let history_card = build_mcp_section(
        b,
        "Approval History & Results (Newest First)",
        Some(SharedString::of("Shows the last 10 decided requests, including execution results and errors.")),
        history_children,
    );

    // --- Audit log card -----------------------------------------------------
    let audit_lines: Vec<String> = audit_rows
        .iter()
        .rev()
        .map(|row| {
            let ts = row.get("ts").and_then(Value::as_str).unwrap_or("");
            let event = row.get("event").and_then(Value::as_str).unwrap_or("event");
            let mut rest = row.clone();
            if let Some(obj) = rest.as_object_mut() {
                obj.remove("ts");
                obj.remove("event");
            }
            format!("{}  {}  {}", ts, event, compact_json(&rest, 160))
        })
        .collect();
    let audit_body = if audit_lines.is_empty() {
        "No audit entries yet.".to_string()
    } else {
        audit_lines.join("\n")
    };
    let audit_card = build_mcp_section(
        b,
        "Audit Log (Redacted, Newest First)",
        Some(SharedString::from_owned(audit_body)),
        vec![build_styled_button(
            b,
            "Clear Audit Log",
            KEY_MCP_CLEAR_AUDIT,
            "pv_mcp_clr_aud",
            BG_CARD_ALT,
        )],
    );

    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(
        Some(true),
        Some(&col_st),
        None,
        vec![
            header_card,
            catalog_card,
            mode_card,
            security_card,
            approvals_card,
            history_card,
            audit_card,
        ],
    )
}

unsafe fn build_card(
    b: &Builders,
    title: &'static str,
    body: Option<SharedString>,
    extra: Vec<AnySlot>,
) -> AnySlot {
    build_colored_card(b, title, body, BG_CARD, BORDER_SUBTLE, extra)
}

unsafe fn build_colored_card(
    b: &Builders,
    title: &'static str,
    body: Option<SharedString>,
    bg: Hsla,
    border: Hsla,
    extra: Vec<AnySlot>,
) -> AnySlot {
    let mut children = vec![label_text(b, title, 15.0, TEXT_PRIMARY)];
    if let Some(body_ss) = body {
        children.push(styled_text(b, body_ss, 13.0, TEXT_MUTED));
    }
    if !extra.is_empty() {
        let mut row_st = Style::row();
        row_st.wrap = true;
        row_st.gap = Some(8.0);
        children.push(b.div_box(Some(false), Some(&row_st), None, extra));
    }

    let mut card_st = Style::column();
    card_st.gap = Some(8.0);
    card_st.padding = Some([14.0, 14.0, 14.0, 14.0]);
    card_st.radius = Some(8.0);
    card_st.background = Some(bg);
    card_st.border = Some((1.0, border));
    b.div_box(Some(true), Some(&card_st), None, children)
}

unsafe fn build_button(
    b: &Builders,
    label: &'static str,
    key: u64,
    elem_id: &'static str,
) -> AnySlot {
    build_styled_button(b, label, key, elem_id, BG_ACCENT)
}

unsafe fn build_owned_button(
    b: &Builders,
    label: String,
    key: u64,
    elem_id: &'static str,
    bg: Hsla,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.padding = Some([6.0, 12.0, 6.0, 12.0]);
    st.radius = Some(6.0);
    st.background = Some(bg);
    st.pointer = true;
    let txt = styled_text(b, SharedString::from_owned(label), 12.0, TEXT_PRIMARY);
    b.div_box(Some(false), Some(&st), Some((key, elem_id)), vec![txt])
}

unsafe fn build_styled_button(
    b: &Builders,
    label: &'static str,
    key: u64,
    elem_id: &'static str,
    bg: Hsla,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.padding = Some([6.0, 12.0, 6.0, 12.0]);
    st.radius = Some(6.0);
    st.background = Some(bg);
    st.pointer = true;
    let txt = label_text(b, label, 12.0, TEXT_PRIMARY);
    b.div_box(Some(false), Some(&st), Some((key, elem_id)), vec![txt])
}

unsafe fn icon_or_text(
    b: &Builders,
    path: &'static str,
    size: f32,
    color: Hsla,
    fallback: &'static str,
) -> AnySlot {
    b.icon(path, size, color)
        .unwrap_or_else(|| label_text(b, fallback, size, color))
}

unsafe fn label_text(b: &Builders, text: &'static str, size: f32, color: Hsla) -> AnySlot {
    styled_text(b, SharedString::of(text), size, color)
}

unsafe fn label_text_bold(b: &Builders, text: &'static str, size: f32, color: Hsla) -> AnySlot {
    styled_text_weighted(b, SharedString::of(text), size, color, Some(WEIGHT_BOLD))
}

unsafe fn label_text_semibold(b: &Builders, text: &'static str, size: f32, color: Hsla) -> AnySlot {
    styled_text_weighted(b, SharedString::of(text), size, color, Some(WEIGHT_SEMIBOLD))
}

unsafe fn styled_text(b: &Builders, ss: SharedString, size: f32, color: Hsla) -> AnySlot {
    styled_text_weighted(b, ss, size, color, None)
}

unsafe fn styled_text_weighted(
    b: &Builders,
    ss: SharedString,
    size: f32,
    color: Hsla,
    weight: Option<f32>,
) -> AnySlot {
    let txt = b.text(ss);
    let mut st = Style::default();
    st.text_size = Some(size);
    st.text_color = Some(color);
    st.font_weight = weight;
    b.div_box(None, Some(&st), None, vec![txt])
}

fn truncate_card_desc(desc: &'static str) -> SharedString {
    const MAX_CHARS: usize = 92;
    if desc.chars().count() <= MAX_CHARS {
        return SharedString::of(desc);
    }
    let mut end = 0;
    let mut last_space = 0;
    for (count, (idx, ch)) in desc.char_indices().enumerate() {
        if count >= MAX_CHARS - 3 {
            break;
        }
        if ch.is_whitespace() {
            last_space = idx;
        }
        end = idx + ch.len_utf8();
    }
    let cut = if last_space > end / 2 { last_space } else { end };
    SharedString::from_owned(format!("{}...", desc[..cut].trim_end()))
}

#[cfg(test)]
mod tests {
    use super::plugin_matches_query;
    use pv_core::PluginMeta;

    const TEST_META: PluginMeta = PluginMeta {
        id: "messageLogger",
        name: "MessageLogger",
        description: "Logs deleted and edited messages.",
        vencord_source: "src/plugins/messageLogger/index.tsx",
        required: false,
        settings: &[],
    };

    #[test]
    fn plugin_search_matches_name_id_and_description_case_insensitively() {
        assert!(plugin_matches_query(&TEST_META, ""));
        assert!(plugin_matches_query(&TEST_META, "messagelog"));
        assert!(plugin_matches_query(&TEST_META, "deleted"));
        assert!(!plugin_matches_query(&TEST_META, "fakenitro"));
    }
}
