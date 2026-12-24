//! Settings page builders for the 7 Vencord embedded GPUI tabs.
//!
//! Mirrors upstream Vencord (`../Vencord/src/plugins/_core/settings.tsx` and
//! `../Vencord/src/components/settings/tabs/`, GPL-3.0-or-later), wired to
//! `pv-core` and `pv-plugins` (`host_state()`, `plugin_chain()`,
//! `save_config_to_env()`, `mark_theme_dirty()`).

mod logging;
mod mcp;
mod misc;
mod plugins;
mod themes;
mod vencord;

use super::gpui::{notify_redraw, register_handlers, AnySlot, Builders, SharedString};
use super::selection::{VencordPage, SELECTION};
use super::style::{
    Hsla, Length, Style, ALIGN_CENTER, WEIGHT_BOLD,
    WEIGHT_SEMIBOLD,
};
use crate::{
    build, ensure_quickcss_file, export_settings_json, host_state, import_settings_json,
    list_local_themes, mark_theme_dirty, open_path_in_shell, plugin_chain,
    refresh_theme_overlay_from_host, reload_quickcss, save_config_to_env, settings_dir, themes_dir,
};
use pv_core::pv_log;
use pv_core::{
    show_confirm_dialog, show_message_box, LogCategory, LogLevel, LoggingConfig,
    ModalActionVariant, SettingValue,
};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::keys::*;

pub(super) const THEME_PRESETS: [&str; 4] = ["Default (None)", "Dark", "Light", "Midnight"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum PluginFilter {
    All,
    Favorites,
    Enabled,
    Disabled,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PluginTagFilter {
    All,
    HasSettings,
    Required,
    Optional,
    Modified,
}

impl PluginTagFilter {
    fn label(self) -> &'static str {
        match self {
            Self::All => "Filter by Tags",
            Self::HasSettings => "Tag: Has Settings",
            Self::Required => "Tag: Required",
            Self::Optional => "Tag: Optional",
            Self::Modified => "Tag: Modified",
        }
    }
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
static PLUGIN_TAG_FILTER: AtomicU8 = AtomicU8::new(0);
static FILTER_DROPDOWN_OPEN: AtomicBool = AtomicBool::new(false);
static TAG_DROPDOWN_OPEN: AtomicBool = AtomicBool::new(false);
pub(super) static THEME_SUBTAB: AtomicU8 = AtomicU8::new(0); // 0 = Local, 1 = Online
static RESTART_REQUIRED: AtomicBool = AtomicBool::new(false);
static SELECTED_PLUGIN: Mutex<Option<usize>> = Mutex::new(None);
static FOCUSED_PLUGIN_STR_IDX: Mutex<Option<usize>> = Mutex::new(None);
static LAST_ACTION_STATUS: Mutex<Option<String>> = Mutex::new(None);
static PLUGIN_SEARCH_FOCUSED: AtomicBool = AtomicBool::new(false);
static PLUGIN_SEARCH_QUERY: Mutex<String> = Mutex::new(String::new());
static MCP_APPROVE_PHRASE: Mutex<String> = Mutex::new(String::new());
static MCP_PHRASE_FOCUSED: AtomicBool = AtomicBool::new(false);
static MCP_FEEDBACK: Mutex<Option<String>> = Mutex::new(None);
static MCP_SUBTAB: AtomicU8 = AtomicU8::new(0); // 0 = Overview, 1 = Approvals, 2 = Tools, 3 = Audit
static MCP_EXPANDED_CATS: Mutex<Option<std::collections::HashSet<String>>> = Mutex::new(None);
static MCP_UI_GROUP_EXPANDED: AtomicBool = AtomicBool::new(true);
static MCP_API_GROUP_EXPANDED: AtomicBool = AtomicBool::new(true);
static MCP_UI_EXPANDED_SUBCATS: Mutex<Option<std::collections::HashSet<String>>> = Mutex::new(None);
static MCP_SCOPE_TAB: AtomicU8 = AtomicU8::new(0); // 0 = Users, 1 = Channels, 2 = Guilds
static MCP_SCOPE_INPUT_FOCUSED: AtomicBool = AtomicBool::new(false);
static MCP_SCOPE_INPUT: Mutex<String> = Mutex::new(String::new());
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

fn append_mcp_scope_char(ch: char) {
    if ch.is_ascii_digit() {
        if let Ok(mut q) = MCP_SCOPE_INPUT.lock() {
            if q.len() < 24 {
                q.push(ch);
            }
        }
    }
}

fn paste_into_mcp_scope(clip: &str) {
    if let Ok(mut q) = MCP_SCOPE_INPUT.lock() {
        for ch in clip.chars() {
            if ch.is_ascii_digit() && q.len() < 24 {
                q.push(ch);
            }
        }
    }
}

fn current_mcp_scope_input() -> String {
    MCP_SCOPE_INPUT
        .lock()
        .map(|s| s.clone())
        .unwrap_or_default()
}

fn unfocus_text_inputs() {
    PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
    MCP_PHRASE_FOCUSED.store(false, Ordering::Release);
    MCP_SCOPE_INPUT_FOCUSED.store(false, Ordering::Release);
    if let Ok(mut g) = FOCUSED_PLUGIN_STR_IDX.lock() {
        *g = None;
    }
    SEARCH_HIGH_SURROGATE.store(0, Ordering::Release);
}

fn current_focused_plugin_str_idx() -> Option<usize> {
    FOCUSED_PLUGIN_STR_IDX.lock().ok().and_then(|g| *g)
}

fn mutate_focused_plugin_string(f: impl FnOnce(&mut String)) {
    let Some(s_idx) = current_focused_plugin_str_idx() else {
        return;
    };
    let Some(p_idx) = SELECTED_PLUGIN.lock().ok().and_then(|g| *g) else {
        return;
    };
    let plugins = plugin_chain().plugins();
    let Some(plugin) = plugins.get(p_idx) else {
        return;
    };
    let meta = plugin.meta();
    let Some(def) = meta.settings.get(s_idx) else {
        return;
    };
    let SettingValue::String(default_s) = &def.default else {
        return;
    };
    if let Ok(mut host) = host_state().lock() {
        let mut cur = host
            .config
            .plugins
            .get(meta.id)
            .and_then(|p| p.settings.get(def.key))
            .and_then(|v| v.as_str())
            .unwrap_or(default_s.as_str())
            .to_string();
        f(&mut cur);
        host.config
            .set_setting(meta.id, def.key, SettingValue::String(cur));
        if meta.id == "messageLogger" {
            super::message_logger_ui::sync_config_from_host(&host.config);
        }
    }
    if plugin.setting_restart_needed(def.key) {
        RESTART_REQUIRED.store(true, Ordering::Release);
    }
    save_config_to_env();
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
    let scope_focused = MCP_SCOPE_INPUT_FOCUSED.load(Ordering::Acquire);
    let plugin_str_focused = current_focused_plugin_str_idx().is_some();
    if !search_focused && !mcp_focused && !scope_focused && !plugin_str_focused {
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
                    if plugin_str_focused {
                        mutate_focused_plugin_string(|s| {
                            for ch in clip.chars() {
                                if !ch.is_control() && s.chars().count() < 512 {
                                    s.push(ch);
                                }
                            }
                        });
                    } else if search_focused {
                        paste_into_search(&clip);
                    } else if scope_focused {
                        paste_into_mcp_scope(&clip);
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
                if plugin_str_focused {
                    mutate_focused_plugin_string(|s| {
                        s.pop();
                    });
                } else if search_focused {
                    if let Ok(mut q) = PLUGIN_SEARCH_QUERY.lock() {
                        q.pop();
                    }
                } else if scope_focused {
                    if let Ok(mut q) = MCP_SCOPE_INPUT.lock() {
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
            if scope_focused {
                if let Some(ch) = char::from_u32(code) {
                    append_mcp_scope_char(ch);
                    notify_redraw();
                }
                return 0;
            }
            if !search_focused && !plugin_str_focused {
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
                if plugin_str_focused {
                    mutate_focused_plugin_string(|s| {
                        if s.chars().count() < 512 {
                            s.push(ch);
                        }
                    });
                } else {
                    append_search_char(ch);
                }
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
    super::widgets::badge(b, text, bg)
}

/// Custom GPUI checkbox (`checked` = filled accent box + ✓, `indeterminate` = partial `–`).
/// Delegates to `embedded::widgets::checkbox`.
unsafe fn build_checkbox(
    b: &Builders,
    checked: bool,
    indeterminate: bool,
    click: Option<(u64, &'static str)>,
) -> AnySlot {
    super::widgets::checkbox(b, checked, indeterminate, click)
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

fn current_tag_filter() -> PluginTagFilter {
    match PLUGIN_TAG_FILTER.load(Ordering::Acquire) {
        1 => PluginTagFilter::HasSettings,
        2 => PluginTagFilter::Required,
        3 => PluginTagFilter::Optional,
        4 => PluginTagFilter::Modified,
        _ => PluginTagFilter::All,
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

fn start_mcp_server_with_feedback() {
    match super::mcp::start_server() {
        Ok(port) => {
            set_status(format!(
                "MCP server listening on 127.0.0.1:{port}/mcp."
            ));
            set_mcp_feedback(format!(
                "MCP server listening on http://127.0.0.1:{port}/mcp."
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

fn open_mcp_risk_warning_modal() {
    use pv_core::{open_modal, ModalAction, ModalActionVariant, ModalDef};
    use std::sync::Arc;

    super::modal::reset_checkbox_state();
    open_modal(
        ModalDef {
            id: "mcp_enable_risk_warning".to_string(),
            title: "Enable Local MCP Server? (Self-Bot & Ban Risk)".to_string(),
            content: "Automating a user account violates Discord's Terms of Service. Using the MCP server — especially in API Requests mode — may be detected as self-botting and can result in your account being suspended or permanently banned.\n\nIn addition, local AI/MCP clients connected to 127.0.0.1 will be able to read your Discord messages, channels, and account data (and perform actions if enabled).\n\nKeep Read-Only Mode, Require Approval, and Scope Allow-List enabled, and only enable MCP if you accept these risks.".to_string(),
            actions: vec![
                ModalAction {
                    id: "cancel".to_string(),
                    label: "Cancel".to_string(),
                    variant: ModalActionVariant::Secondary,
                },
                ModalAction {
                    id: "confirm".to_string(),
                    label: "I Understand, Enable MCP".to_string(),
                    variant: ModalActionVariant::Critical,
                },
            ],
            checkbox_label: Some("Don't show this warning again".to_string()),
            tabs: Vec::new(),
        },
        Some(Arc::new(|res| {
            if res.action_id.as_deref() == Some("confirm") {
                if res.checkbox_checked {
                    if let Ok(mut s) = super::mcp::mcp_state().lock() {
                        s.config.skip_enable_warning = true;
                        s.push_audit(
                            "setting_changed",
                            serde_json::json!({"setting": "skip_enable_warning", "value": true}),
                        );
                        let _ = super::mcp::save_mcp_config(&s.config);
                    }
                }
                start_mcp_server_with_feedback();
                notify_redraw();
            }
        })),
    );
}

fn update_logging_config<F: FnOnce(&mut LoggingConfig)>(msg: String, mutate: F) {
    if let Ok(mut hs) = host_state().lock() {
        mutate(&mut hs.config.logging);
        crate::apply_logging_runtime(&hs.config.logging);
        pv_log!(
            LogCategory::Config,
            LogLevel::Debug,
            "pv-loader/logging_page",
            "logging config updated: {}",
            logging::logging_summary(&hs.config.logging)
        );
    }
    save_config_to_env();
    set_status(msg.clone());
    pv_log!(
        LogCategory::Settings,
        LogLevel::Info,
        "pv-loader/logging_page",
        "{msg}"
    );
    notify_redraw();
}

fn handle_click(key: u64) {
    if key != KEY_PLUGIN_SEARCH_FOCUS && key != KEY_PLUGIN_SEARCH_CLEAR {
        pv_log!(
            LogCategory::Settings,
            LogLevel::Debug,
            "pv-loader/settings",
            "handle_click key={key}"
        );
    }
    if super::modal::handle_modal_click(key) {
        return;
    }
    if super::message_logger_ui::handle_click_key(key) {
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
        k if (KEY_SIDEBAR_CAT_BASE..KEY_SIDEBAR_CAT_BASE + 2).contains(&k) => {
            if let Some(cat) = super::sidebar::SidebarCategory::of_number((k - KEY_SIDEBAR_CAT_BASE) as u8) {
                let next = cat.toggle();
                crate::abi_log(format!(
                    "[emb] sidebar category toggled: cat={cat:?} expanded={next}"
                ));
                notify_redraw();
            }
        }
        k if (KEY_TAB_BASE + 1..=KEY_TAB_BASE + 9).contains(&k) => {
            if let Some(page) = VencordPage::of_number((k - KEY_TAB_BASE) as u8) {
                FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
                SELECTION.select(Some(page));
                // If triggered from a sidebar `kind = 4` tree child row while on a
                // native Discord page, switch Discord's Settings view to `CARRIER`.
                super::sidebar::try_switch_to_carrier_from_click();
                pv_log!(
                    LogCategory::Settings,
                    LogLevel::Debug,
                    "pv-loader/settings",
                    "tab selected page={page:?} number={}",
                    page.number()
                );
                notify_redraw();
            }
        }
        KEY_LOG_OPEN_FOLDER => {
            let dir = settings_dir();
            let _ = std::fs::create_dir_all(&dir);
            open_path_in_shell(&dir);
            set_status(format!("Opened settings/log folder: {}", dir.display()));
            notify_redraw();
        }
        KEY_LOG_SHOW_PATH => {
            let log_path = pv_core::logging::default_log_file();
            let cfg_path = crate::config_file_path();
            let body = format!(
                "Loader log file:\n{}\n\nConfig file:\n{}\n\nInjector/crash watcher use PV_LOG when set; otherwise the loader log path above.\n\nEdit [logging] in config.toml or use this Logging tab to change the master switch, global level, categories, and per-plugin levels.",
                log_path.display(),
                cfg_path.display()
            );
            show_message_box("Logging Paths", &body);
            notify_redraw();
        }
        KEY_LOG_RESET => {
            update_logging_config(
                "Logging configuration reset to defaults.".to_string(),
                |cfg| *cfg = LoggingConfig::default(),
            );
        }
        KEY_LOG_LEVEL_PREV => {
            let cur = host_state()
                .lock()
                .map(|h| h.config.logging.level_enum())
                .unwrap_or(LogLevel::Info);
            let levels = LogLevel::SELECTABLE;
            let idx = levels.iter().position(|&l| l == cur).unwrap_or(2);
            let next = levels[(idx + levels.len() - 1) % levels.len()];
            update_logging_config(
                format!("Global log level: {}", next.as_str()),
                |cfg| cfg.level = next.as_str().to_string(),
            );
        }
        KEY_LOG_LEVEL_NEXT => {
            let cur = host_state()
                .lock()
                .map(|h| h.config.logging.level_enum())
                .unwrap_or(LogLevel::Info);
            let levels = LogLevel::SELECTABLE;
            let idx = levels.iter().position(|&l| l == cur).unwrap_or(2);
            let next = levels[(idx + 1) % levels.len()];
            update_logging_config(
                format!("Global log level: {}", next.as_str()),
                |cfg| cfg.level = next.as_str().to_string(),
            );
        }
        k if (KEY_LOG_CATEGORY_BASE..KEY_LOG_CATEGORY_BASE + 32).contains(&k) => {
            let idx = (k - KEY_LOG_CATEGORY_BASE) as usize;
            if let Some(&cat) = LogCategory::ALL.get(idx) {
                let current = host_state()
                    .lock()
                    .ok()
                    .and_then(|h| h.config.logging.categories.get(cat.as_str()).cloned());
                let next = logging::cycle_level_override(current.as_deref());
                let msg = match next {
                    Some(level) => format!("Category {} log level: {level}", cat.as_str()),
                    None => format!("Category {} log level: inherit global", cat.as_str()),
                };
                update_logging_config(msg, move |cfg| match next {
                    Some(level) => {
                        cfg.categories
                            .insert(cat.as_str().to_string(), level.to_string());
                    }
                    None => {
                        cfg.categories.remove(cat.as_str());
                    }
                });
            }
        }
        k if (KEY_LOG_PLUGIN_BASE..KEY_LOG_PLUGIN_BASE + 64).contains(&k) => {
            let idx = (k - KEY_LOG_PLUGIN_BASE) as usize;
            let plugin_id = plugin_chain()
                .plugins()
                .get(idx)
                .map(|p| p.meta().id.to_string());
            if let Some(plugin_id) = plugin_id {
                let current = host_state()
                    .lock()
                    .ok()
                    .and_then(|h| h.config.logging.plugins.get(&plugin_id).cloned());
                let next = logging::cycle_level_override(current.as_deref());
                let msg = match next {
                    Some(level) => format!("Plugin {plugin_id} log level: {level}"),
                    None => format!("Plugin {plugin_id} log level: inherit global"),
                };
                update_logging_config(msg, move |cfg| match next {
                    Some(level) => {
                        cfg.plugins.insert(plugin_id, level.to_string());
                    }
                    None => {
                        cfg.plugins.remove(&plugin_id);
                    }
                });
            }
        }
        KEY_MCP_TOGGLE_SERVER => {
            if super::mcp::is_server_running() {
                super::mcp::stop_server();
                set_status("MCP server stopped.");
                set_mcp_feedback("MCP server stopped.");
            } else {
                let skip_warning = super::mcp::mcp_state()
                    .lock()
                    .map(|s| s.config.skip_enable_warning)
                    .unwrap_or(false);
                if skip_warning {
                    start_mcp_server_with_feedback();
                } else {
                    open_mcp_risk_warning_modal();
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
            set_mcp_feedback("Interaction method set to UI Interaction (Beta).");
            notify_redraw();
        }
        KEY_MCP_MODE_API => {
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                s.config.mode = super::mcp::McpMode::ApiRequest;
                s.push_audit("mode_changed", serde_json::json!({"mode": "api_request"}));
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback("Interaction method set to API Requests (Default). Mutating actions still require approval.");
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
        KEY_MCP_SUBTAB_OVERVIEW => {
            MCP_SUBTAB.store(0, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SUBTAB_APPROVALS => {
            MCP_SUBTAB.store(1, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SUBTAB_TOOLS => {
            MCP_SUBTAB.store(2, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SUBTAB_AUDIT => {
            MCP_SUBTAB.store(3, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_TOOLS_ENABLE_ALL => {
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                s.config.disabled_tools.clear();
                s.push_audit("tools_bulk_changed", serde_json::json!({"action": "enable_all"}));
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback("All MCP tools enabled.");
            notify_redraw();
        }
        KEY_MCP_TOOLS_DISABLE_ALL => {
            let names: Vec<String> = super::mcp::catalog_categories()
                .into_iter()
                .flat_map(|(_, list)| list.into_iter().map(|t| t.name.clone()))
                .collect();
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                s.config.disabled_tools = names.into_iter().collect();
                s.push_audit("tools_bulk_changed", serde_json::json!({"action": "disable_all"}));
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback("All MCP tools disabled.");
            notify_redraw();
        }
        KEY_MCP_TOOLS_RESET_DEFAULTS => {
            let defaults = super::mcp::default_disabled_tools();
            let disabled_count = defaults.len();
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                s.config.disabled_tools = defaults;
                s.push_audit(
                    "tools_bulk_changed",
                    serde_json::json!({"action": "reset_defaults", "disabled": disabled_count}),
                );
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(format!(
                "Reset to defaults: {disabled_count} sensitive/destructive tools disabled."
            ));
            notify_redraw();
        }
        KEY_MCP_TOOLS_EXPAND_ALL => {
            MCP_UI_GROUP_EXPANDED.store(true, Ordering::Release);
            MCP_API_GROUP_EXPANDED.store(true, Ordering::Release);
            let ui_subcats: std::collections::HashSet<String> = super::mcp::catalog_categories()
                .into_iter()
                .flat_map(|(_, list)| list.into_iter())
                .filter(|t| super::mcp::ui_backend::is_supported_ui_tool(&t.name))
                .map(|t| super::mcp::ui_backend::ui_tool_subcategory(&t.name).to_string())
                .collect();
            if let Ok(mut g) = MCP_UI_EXPANDED_SUBCATS.lock() {
                *g = Some(ui_subcats);
            }
            let cats: std::collections::HashSet<String> = super::mcp::catalog_categories()
                .into_iter()
                .map(|(c, _)| c)
                .collect();
            if let Ok(mut g) = MCP_EXPANDED_CATS.lock() {
                *g = Some(cats);
            }
            notify_redraw();
        }
        KEY_MCP_TOOLS_COLLAPSE_ALL => {
            MCP_UI_GROUP_EXPANDED.store(false, Ordering::Release);
            MCP_API_GROUP_EXPANDED.store(false, Ordering::Release);
            if let Ok(mut g) = MCP_UI_EXPANDED_SUBCATS.lock() {
                *g = Some(std::collections::HashSet::new());
            }
            if let Ok(mut g) = MCP_EXPANDED_CATS.lock() {
                *g = Some(std::collections::HashSet::new());
            }
            notify_redraw();
        }
        KEY_MCP_UI_GROUP_EXPAND => {
            let cur = MCP_UI_GROUP_EXPANDED.load(Ordering::Acquire);
            MCP_UI_GROUP_EXPANDED.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_API_GROUP_EXPAND => {
            let cur = MCP_API_GROUP_EXPANDED.load(Ordering::Acquire);
            MCP_API_GROUP_EXPANDED.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_UI_GROUP_TOGGLE => {
            let ui_names: Vec<String> = super::mcp::catalog_categories()
                .into_iter()
                .flat_map(|(_, list)| list.into_iter())
                .filter(|t| super::mcp::ui_backend::is_supported_ui_tool(&t.name))
                .map(|t| t.name.clone())
                .collect();
        let mut next_on = true;
        if let Ok(mut s) = super::mcp::mcp_state().lock() {
            let all_on = !ui_names.is_empty()
                && ui_names.iter().all(|n| s.config.is_tool_enabled(n));
            next_on = !all_on;
                for name in &ui_names {
                    if next_on {
                        s.config.disabled_tools.remove(name);
                    } else {
                        s.config.disabled_tools.insert(name.clone());
                    }
                }
                s.push_audit(
                    "category_toggled",
                    serde_json::json!({"category": "ui_interaction", "enabled": next_on, "count": ui_names.len()}),
                );
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(format!(
                "UI Interaction tools {} ({} tools).",
                if next_on { "enabled" } else { "disabled" },
                ui_names.len()
            ));
            notify_redraw();
        }
        KEY_MCP_API_GROUP_TOGGLE => {
            let all_names: Vec<String> = super::mcp::catalog_categories()
                .into_iter()
                .flat_map(|(_, list)| list.into_iter().map(|t| t.name.clone()))
                .collect();
            let mut next_on = true;
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                let all_on = !all_names.is_empty()
                    && all_names.iter().all(|n| s.config.is_tool_enabled(n));
                next_on = !all_on;
                if next_on {
                    s.config.disabled_tools.clear();
                } else {
                    s.config.disabled_tools = all_names.iter().cloned().collect();
                }
                s.push_audit(
                    "category_toggled",
                    serde_json::json!({"category": "api_requests", "enabled": next_on, "count": all_names.len()}),
                );
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(format!(
                "API Request tools {} ({} tools).",
                if next_on { "enabled" } else { "disabled" },
                all_names.len()
            ));
            notify_redraw();
        }
        k if (KEY_MCP_UI_SUBCAT_TOGGLE_BASE..KEY_MCP_UI_SUBCAT_TOGGLE_BASE + 16).contains(&k) => {
            let idx = (k - KEY_MCP_UI_SUBCAT_TOGGLE_BASE) as usize;
            let ui_tools: Vec<_> = super::mcp::catalog_categories()
                .into_iter()
                .flat_map(|(_, list)| list.into_iter())
                .filter(|t| super::mcp::ui_backend::is_supported_ui_tool(&t.name))
                .collect();
            let mut subcats: Vec<String> = ui_tools
                .iter()
                .map(|t| super::mcp::ui_backend::ui_tool_subcategory(&t.name).to_string())
                .collect();
            subcats.sort();
            subcats.dedup();
            if let Some(sub_name) = subcats.get(idx) {
                let names: Vec<String> = ui_tools
                    .iter()
                    .filter(|t| super::mcp::ui_backend::ui_tool_subcategory(&t.name) == sub_name)
                    .map(|t| t.name.clone())
                    .collect();
                let mut next_on = true;
                if let Ok(mut s) = super::mcp::mcp_state().lock() {
                    let all_on = !names.is_empty()
                        && names.iter().all(|n| s.config.is_tool_enabled(n));
                    next_on = !all_on;
                    for name in &names {
                        if next_on {
                            s.config.disabled_tools.remove(name);
                        } else {
                            s.config.disabled_tools.insert(name.clone());
                        }
                    }
                    s.push_audit(
                        "category_toggled",
                        serde_json::json!({"category": format!("ui:{sub_name}"), "enabled": next_on, "count": names.len()}),
                    );
                    let _ = super::mcp::save_mcp_config(&s.config);
                }
                set_mcp_feedback(format!(
                    "UI '{sub_name}' {} ({} tools).",
                    if next_on { "enabled" } else { "disabled" },
                    names.len()
                ));
            }
            notify_redraw();
        }
        k if (KEY_MCP_UI_TOOL_TOGGLE_BASE..KEY_MCP_UI_TOOL_TOGGLE_BASE + 64).contains(&k) => {
            let idx = (k - KEY_MCP_UI_TOOL_TOGGLE_BASE) as usize;
            let ui_name: Option<String> = super::mcp::catalog_categories()
                .into_iter()
                .flat_map(|(_, list)| list.into_iter())
                .filter(|t| super::mcp::ui_backend::is_supported_ui_tool(&t.name))
                .nth(idx)
                .map(|t| t.name.clone());
            if let Some(name) = ui_name {
                let mut next_on = true;
                if let Ok(mut s) = super::mcp::mcp_state().lock() {
                    next_on = !s.config.is_tool_enabled(&name);
                    if next_on {
                        s.config.disabled_tools.remove(&name);
                    } else {
                        s.config.disabled_tools.insert(name.clone());
                    }
                    s.push_audit(
                        "tool_toggled",
                        serde_json::json!({"tool": name, "enabled": next_on}),
                    );
                    let _ = super::mcp::save_mcp_config(&s.config);
                }
                set_mcp_feedback(format!(
                    "Tool '{name}' {}.",
                    if next_on { "enabled" } else { "disabled" }
                ));
            }
            notify_redraw();
        }
        k if (KEY_MCP_CAT_TOGGLE_BASE..KEY_MCP_CAT_TOGGLE_BASE + 64).contains(&k) => {
            let idx = (k - KEY_MCP_CAT_TOGGLE_BASE) as usize;
            let cats = super::mcp::catalog_categories();
            if let Some((cat_name, tools)) = cats.get(idx) {
                let mut next_on = true;
                if let Ok(mut s) = super::mcp::mcp_state().lock() {
                    let all_on = !tools.is_empty()
                        && tools.iter().all(|t| s.config.is_tool_enabled(&t.name));
                    next_on = !all_on;
                    for t in tools {
                        if next_on {
                            s.config.disabled_tools.remove(&t.name);
                        } else {
                            s.config.disabled_tools.insert(t.name.clone());
                        }
                    }
                    s.push_audit(
                        "category_toggled",
                        serde_json::json!({"category": cat_name, "enabled": next_on, "count": tools.len()}),
                    );
                    let _ = super::mcp::save_mcp_config(&s.config);
                }
                set_mcp_feedback(format!(
                    "Category '{cat_name}' {} ({} tools).",
                    if next_on { "enabled" } else { "disabled" },
                    tools.len()
                ));
            }
            notify_redraw();
        }
        k if (KEY_MCP_TOOL_TOGGLE_BASE..KEY_MCP_TOOL_TOGGLE_BASE + 400).contains(&k) => {
            let idx = (k - KEY_MCP_TOOL_TOGGLE_BASE) as usize;
            let tools_by_cat = super::mcp::catalog_categories();
            let flat_name: Option<String> = tools_by_cat
                .into_iter()
                .flat_map(|(_, list)| list.into_iter())
                .nth(idx)
                .map(|t| t.name.clone());
            if let Some(name) = flat_name {
                let mut next_on = true;
                if let Ok(mut s) = super::mcp::mcp_state().lock() {
                    next_on = !s.config.is_tool_enabled(&name);
                    if next_on {
                        s.config.disabled_tools.remove(&name);
                    } else {
                        s.config.disabled_tools.insert(name.clone());
                    }
                    s.push_audit(
                        "tool_toggled",
                        serde_json::json!({"tool": name, "enabled": next_on}),
                    );
                    let _ = super::mcp::save_mcp_config(&s.config);
                }
                set_mcp_feedback(format!(
                    "Tool '{name}' {}.",
                    if next_on { "enabled" } else { "disabled" }
                ));
            }
            notify_redraw();
        }
        k if (KEY_MCP_UI_SUBCAT_EXPAND_BASE..KEY_MCP_UI_SUBCAT_EXPAND_BASE + 16).contains(&k) => {
            let idx = (k - KEY_MCP_UI_SUBCAT_EXPAND_BASE) as usize;
            let mut subcats: Vec<String> = super::mcp::catalog_categories()
                .into_iter()
                .flat_map(|(_, list)| list.into_iter())
                .filter(|t| super::mcp::ui_backend::is_supported_ui_tool(&t.name))
                .map(|t| super::mcp::ui_backend::ui_tool_subcategory(&t.name).to_string())
                .collect();
            subcats.sort();
            subcats.dedup();
            if let Some(name) = subcats.get(idx) {
                if let Ok(mut g) = MCP_UI_EXPANDED_SUBCATS.lock() {
                    let set = g.get_or_insert_with(|| subcats.iter().cloned().collect());
                    if !set.remove(name) {
                        set.insert(name.clone());
                    }
                }
            }
            notify_redraw();
        }
        KEY_MCP_SCOPE_USERS_TAB => {
            MCP_SCOPE_TAB.store(0, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SCOPE_CHANNELS_TAB => {
            MCP_SCOPE_TAB.store(1, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SCOPE_GUILDS_TAB => {
            MCP_SCOPE_TAB.store(2, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SCOPE_INPUT_FOCUS => {
            ensure_search_wndproc_installed();
            PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
            MCP_PHRASE_FOCUSED.store(false, Ordering::Release);
            MCP_SCOPE_INPUT_FOCUSED.store(true, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SCOPE_ADD => {
            let id = current_mcp_scope_input().trim().to_string();
            if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
                set_mcp_feedback("Enter a numeric Discord ID first.");
            } else {
                let tab = MCP_SCOPE_TAB.load(Ordering::Acquire);
                let mut added = false;
                if let Ok(mut s) = super::mcp::mcp_state().lock() {
                    let (list, label) = match tab {
                        0 => (&mut s.config.allowed_users, "allowed_users"),
                        1 => (&mut s.config.allowed_channels, "allowed_channels"),
                        _ => (&mut s.config.allowed_guilds, "allowed_guilds"),
                    };
                    if !list.iter().any(|x| x == &id) {
                        list.push(id.clone());
                        added = true;
                        s.push_audit(
                            "setting_changed",
                            serde_json::json!({"setting": label, "action": "add", "id": id}),
                        );
                        let _ = super::mcp::save_mcp_config(&s.config);
                    }
                }
                if let Ok(mut inp) = MCP_SCOPE_INPUT.lock() {
                    inp.clear();
                }
                set_mcp_feedback(if added {
                    format!("Added {id} to allow-list.")
                } else {
                    format!("{id} is already in allow-list.")
                });
            }
            notify_redraw();
        }
        KEY_MCP_SCOPE_CLEAR_LIST => {
            let tab = MCP_SCOPE_TAB.load(Ordering::Acquire);
            let label = match tab {
                0 => "Users",
                1 => "Channels",
                _ => "Guilds",
            };
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                match tab {
                    0 => s.config.allowed_users.clear(),
                    1 => s.config.allowed_channels.clear(),
                    _ => s.config.allowed_guilds.clear(),
                }
                s.push_audit(
                    "setting_changed",
                    serde_json::json!({"setting": label, "action": "clear"}),
                );
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(format!("{label} allow-list cleared (unrestricted)."));
            notify_redraw();
        }
        k if (KEY_MCP_SCOPE_REM_USER_BASE..KEY_MCP_SCOPE_REM_USER_BASE + 64).contains(&k) => {
            let idx = (k - KEY_MCP_SCOPE_REM_USER_BASE) as usize;
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                if idx < s.config.allowed_users.len() {
                    let removed = s.config.allowed_users.remove(idx);
                    s.push_audit(
                        "setting_changed",
                        serde_json::json!({"setting": "allowed_users", "action": "remove", "id": removed}),
                    );
                    let _ = super::mcp::save_mcp_config(&s.config);
                }
            }
            notify_redraw();
        }
        k if (KEY_MCP_SCOPE_REM_CHAN_BASE..KEY_MCP_SCOPE_REM_CHAN_BASE + 64).contains(&k) => {
            let idx = (k - KEY_MCP_SCOPE_REM_CHAN_BASE) as usize;
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                if idx < s.config.allowed_channels.len() {
                    let removed = s.config.allowed_channels.remove(idx);
                    s.push_audit(
                        "setting_changed",
                        serde_json::json!({"setting": "allowed_channels", "action": "remove", "id": removed}),
                    );
                    let _ = super::mcp::save_mcp_config(&s.config);
                }
            }
            notify_redraw();
        }
        k if (KEY_MCP_SCOPE_REM_GUILD_BASE..KEY_MCP_SCOPE_REM_GUILD_BASE + 64).contains(&k) => {
            let idx = (k - KEY_MCP_SCOPE_REM_GUILD_BASE) as usize;
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                if idx < s.config.allowed_guilds.len() {
                    let removed = s.config.allowed_guilds.remove(idx);
                    s.push_audit(
                        "setting_changed",
                        serde_json::json!({"setting": "allowed_guilds", "action": "remove", "id": removed}),
                    );
                    let _ = super::mcp::save_mcp_config(&s.config);
                }
            }
            notify_redraw();
        }
        k if (KEY_MCP_CAT_EXPAND_BASE..KEY_MCP_CAT_EXPAND_BASE + 64).contains(&k) => {
            let idx = (k - KEY_MCP_CAT_EXPAND_BASE) as usize;
            let cats = super::mcp::catalog_categories();
            if let Some((cat_name, _)) = cats.get(idx) {
                if let Ok(mut g) = MCP_EXPANDED_CATS.lock() {
                    let set = g.get_or_insert_with(std::collections::HashSet::new);
                    if !set.remove(cat_name) {
                        set.insert(cat_name.clone());
                    }
                }
            }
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
            TAG_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_FILTER_TAGS_TOGGLE => {
            let cur = TAG_DROPDOWN_OPEN.load(Ordering::Acquire);
            TAG_DROPDOWN_OPEN.store(!cur, Ordering::Release);
            FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        k if (KEY_FILTER_TAG_BASE..=KEY_FILTER_TAG_BASE + 4).contains(&k) => {
            PLUGIN_TAG_FILTER.store((k - KEY_FILTER_TAG_BASE) as u8, Ordering::Release);
            TAG_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_PLUGIN_MODAL_CLOSE => {
            if let Ok(mut sel) = SELECTED_PLUGIN.lock() {
                *sel = None;
            }
            if let Ok(mut f) = FOCUSED_PLUGIN_STR_IDX.lock() {
                *f = None;
            }
            notify_redraw();
        }
        KEY_PLUGIN_MODAL_TOGGLE => {
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let meta = plugin.meta();
                    if !meta.required {
                        if let Ok(mut host) = host_state().lock() {
                            let cur = host.config.is_enabled(meta.id, meta.required);
                            host.config.set_enabled(meta.id, !cur);
                            if meta.id == "messageLogger" {
                                super::message_logger_ui::sync_config_from_host(&host.config);
                            }
                        }
                        save_config_to_env();
                        notify_redraw();
                    }
                }
            }
        }
        KEY_PLUGIN_MODAL_RESET => {
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let meta = plugin.meta();
                    if let Ok(mut host) = host_state().lock() {
                        let fav = host
                            .config
                            .plugins
                            .get(meta.id)
                            .and_then(|p| p.settings.get("isFavorite"))
                            .cloned();
                        if let Some(p_cfg) = host.config.plugins.get_mut(meta.id) {
                            p_cfg.settings.clear();
                            if let Some(f) = fav {
                                p_cfg.settings.insert("isFavorite".to_string(), f);
                            }
                        }
                        if meta.id == "messageLogger" {
                            super::message_logger_ui::sync_config_from_host(&host.config);
                        }
                    }
                    if let Ok(mut f) = FOCUSED_PLUGIN_STR_IDX.lock() {
                        *f = None;
                    }
                    save_config_to_env();
                    set_status(format!("Reset {} settings to defaults.", meta.name));
                    notify_redraw();
                }
            }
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
            TAG_DROPDOWN_OPEN.store(false, Ordering::Release);
            if let Ok(mut f) = FOCUSED_PLUGIN_STR_IDX.lock() {
                *f = None;
            }
            if let Ok(mut sel) = SELECTED_PLUGIN.lock() {
                *sel = if *sel == Some(idx) { None } else { Some(idx) };
            }
            notify_redraw();
        }
        k if (KEY_SETTING_STR_FOCUS_BASE..KEY_SETTING_STR_FOCUS_BASE + 64).contains(&k) => {
            let s_idx = (k - KEY_SETTING_STR_FOCUS_BASE) as usize;
            ensure_search_wndproc_installed();
            PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
            MCP_PHRASE_FOCUSED.store(false, Ordering::Release);
            MCP_SCOPE_INPUT_FOCUSED.store(false, Ordering::Release);
            if let Ok(mut f) = FOCUSED_PLUGIN_STR_IDX.lock() {
                *f = Some(s_idx);
            }
            notify_redraw();
        }
        k if (KEY_SETTING_STR_CLEAR_BASE..KEY_SETTING_STR_CLEAR_BASE + 64).contains(&k) => {
            let s_idx = (k - KEY_SETTING_STR_CLEAR_BASE) as usize;
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let meta = plugin.meta();
                    if let Some(def) = meta.settings.get(s_idx) {
                        if let Ok(mut host) = host_state().lock() {
                            host.config.set_setting(
                                meta.id,
                                def.key,
                                SettingValue::String(String::new()),
                            );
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
                        pv_log!(
                            LogCategory::Plugin,
                            LogLevel::Debug,
                            "pv-loader/pages",
                            "settings plugin action button plugin={} action_id={}",
                            plugin.meta().id,
                            action.id
                        );
                        if let Ok(mut host) = host_state().lock() {
                            host.run_plugin_action(plugin.as_ref(), action.id);
                            if plugin.meta().id == "messageLogger" {
                                super::message_logger_ui::drain_host_ui_signals(&mut host);
                            }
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
    pv_log!(
        LogCategory::Settings,
        LogLevel::Debug,
        "pv-loader/settings",
        "handle_switch key={key} on={on}"
    );
    if key == KEY_LOG_TOGGLE_ENABLED {
        update_logging_config(
            format!("File logging {}", if on { "enabled" } else { "disabled" }),
            |cfg| cfg.enabled = on,
        );
        return;
    }
    if key == KEY_LOG_PAYLOADS {
        update_logging_config(
            format!(
                "Log payload previews {}",
                if on { "enabled (redacted)" } else { "disabled" }
            ),
            |cfg| cfg.log_payloads = on,
        );
        return;
    }
    if key == KEY_ENABLE_CSS {
        if on {
            let p = ensure_quickcss_file();
            if let Ok(mut host) = host_state().lock() {
                host.config.theme.css_file = Some(p.to_string_lossy().to_string());
            }
            // Must be called AFTER releasing host_state() lock (reload_quickcss locks it too).
            let _ = reload_quickcss();
        } else {
            if let Ok(mut host) = host_state().lock() {
                host.config.theme.css_file = None;
                host.config.theme.css = None;
            }
            save_config_to_env();
            refresh_theme_overlay_from_host();
            mark_theme_dirty();
        }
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
    if key == KEY_MCP_TOGGLE_READONLY {
        if let Ok(mut s) = super::mcp::mcp_state().lock() {
            s.config.read_only = on;
            s.push_audit(
                "setting_changed",
                serde_json::json!({"setting": "read_only", "value": on}),
            );
            let _ = super::mcp::save_mcp_config(&s.config);
        }
        set_mcp_feedback(format!(
            "Read-Only mode {}.",
            if on { "ON (mutating tools blocked)" } else { "OFF (mutating tools require approval)" }
        ));
        notify_redraw();
        return;
    }
    if key == KEY_MCP_TOGGLE_APPROVAL {
        if let Ok(mut s) = super::mcp::mcp_state().lock() {
            s.config.require_approval = on;
            s.push_audit(
                "setting_changed",
                serde_json::json!({"setting": "require_approval", "value": on}),
            );
            let _ = super::mcp::save_mcp_config(&s.config);
        }
        set_mcp_feedback(format!(
            "Require Approval {}.",
            if on { "ON (recommended)" } else { "OFF (mutating tools execute immediately)" }
        ));
        notify_redraw();
        return;
    }
    if key == KEY_MCP_TOGGLE_AUDIT {
        if let Ok(mut s) = super::mcp::mcp_state().lock() {
            s.config.audit_enabled = on;
            s.push_audit(
                "setting_changed",
                serde_json::json!({"setting": "audit_enabled", "value": on}),
            );
            let _ = super::mcp::save_mcp_config(&s.config);
        }
        set_mcp_feedback(format!("Audit Log {}.", if on { "ON" } else { "OFF" }));
        notify_redraw();
        return;
    }
    if key == KEY_MCP_API_GROUP_TOGGLE {
        let all_names: Vec<String> = super::mcp::catalog_categories()
            .into_iter()
            .flat_map(|(_, list)| list.into_iter().map(|t| t.name.clone()))
            .collect();
        if let Ok(mut s) = super::mcp::mcp_state().lock() {
            if on {
                s.config.disabled_tools.clear();
            } else {
                s.config.disabled_tools = all_names.iter().cloned().collect();
            }
            s.push_audit(
                "category_toggled",
                serde_json::json!({"category": "api_requests", "enabled": on, "count": all_names.len()}),
            );
            let _ = super::mcp::save_mcp_config(&s.config);
        }
        set_mcp_feedback(format!(
            "API Request tools {} ({} tools).",
            if on { "enabled" } else { "disabled" },
            all_names.len()
        ));
        notify_redraw();
        return;
    }
    if (KEY_MCP_UI_SUBCAT_TOGGLE_BASE..KEY_MCP_UI_SUBCAT_TOGGLE_BASE + 16).contains(&key) {
        let idx = (key - KEY_MCP_UI_SUBCAT_TOGGLE_BASE) as usize;
        let ui_tools: Vec<_> = super::mcp::catalog_categories()
            .into_iter()
            .flat_map(|(_, list)| list.into_iter())
            .filter(|t| super::mcp::ui_backend::is_supported_ui_tool(&t.name))
            .collect();
        let mut subcats: Vec<String> = ui_tools
            .iter()
            .map(|t| super::mcp::ui_backend::ui_tool_subcategory(&t.name).to_string())
            .collect();
        subcats.sort();
        subcats.dedup();
        if let Some(sub_name) = subcats.get(idx) {
            let names: Vec<String> = ui_tools
                .iter()
                .filter(|t| super::mcp::ui_backend::ui_tool_subcategory(&t.name) == sub_name)
                .map(|t| t.name.clone())
                .collect();
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                for name in &names {
                    if on {
                        s.config.disabled_tools.remove(name);
                    } else {
                        s.config.disabled_tools.insert(name.clone());
                    }
                }
                s.push_audit(
                    "category_toggled",
                    serde_json::json!({"category": format!("ui:{sub_name}"), "enabled": on, "count": names.len()}),
                );
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(format!(
                "UI '{sub_name}' {} ({} tools).",
                if on { "enabled" } else { "disabled" },
                names.len()
            ));
        }
        notify_redraw();
        return;
    }
    if key == KEY_MCP_UI_GROUP_TOGGLE {
        let ui_names: Vec<String> = super::mcp::catalog_categories()
            .into_iter()
            .flat_map(|(_, list)| list.into_iter())
            .filter(|t| super::mcp::ui_backend::is_supported_ui_tool(&t.name))
            .map(|t| t.name.clone())
            .collect();
        if let Ok(mut s) = super::mcp::mcp_state().lock() {
            for name in &ui_names {
                if on {
                    s.config.disabled_tools.remove(name);
                } else {
                    s.config.disabled_tools.insert(name.clone());
                }
            }
            s.push_audit(
                "category_toggled",
                serde_json::json!({"category": "ui_interaction", "enabled": on, "count": ui_names.len()}),
            );
            let _ = super::mcp::save_mcp_config(&s.config);
        }
        set_mcp_feedback(format!(
            "UI Interaction tools {} ({} tools).",
            if on { "enabled" } else { "disabled" },
            ui_names.len()
        ));
        notify_redraw();
        return;
    }
    if (KEY_MCP_UI_TOOL_TOGGLE_BASE..KEY_MCP_UI_TOOL_TOGGLE_BASE + 64).contains(&key) {
        let idx = (key - KEY_MCP_UI_TOOL_TOGGLE_BASE) as usize;
        let ui_name: Option<String> = super::mcp::catalog_categories()
            .into_iter()
            .flat_map(|(_, list)| list.into_iter())
            .filter(|t| super::mcp::ui_backend::is_supported_ui_tool(&t.name))
            .nth(idx)
            .map(|t| t.name.clone());
        if let Some(name) = ui_name {
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                if on {
                    s.config.disabled_tools.remove(&name);
                } else {
                    s.config.disabled_tools.insert(name.clone());
                }
                s.push_audit(
                    "tool_toggled",
                    serde_json::json!({"tool": name, "enabled": on}),
                );
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(format!(
                "Tool '{name}' {}.",
                if on { "enabled" } else { "disabled" }
            ));
        }
        notify_redraw();
        return;
    }
    if (KEY_MCP_CAT_TOGGLE_BASE..KEY_MCP_CAT_TOGGLE_BASE + 64).contains(&key) {
        let idx = (key - KEY_MCP_CAT_TOGGLE_BASE) as usize;
        let cats = super::mcp::catalog_categories();
        if let Some((cat_name, tools)) = cats.get(idx) {
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                for t in tools {
                    if on {
                        s.config.disabled_tools.remove(&t.name);
                    } else {
                        s.config.disabled_tools.insert(t.name.clone());
                    }
                }
                s.push_audit(
                    "category_toggled",
                    serde_json::json!({"category": cat_name, "enabled": on, "count": tools.len()}),
                );
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(format!(
                "Category '{cat_name}' {} ({} tools).",
                if on { "enabled" } else { "disabled" },
                tools.len()
            ));
        }
        notify_redraw();
        return;
    }
    if (KEY_MCP_TOOL_TOGGLE_BASE..KEY_MCP_TOOL_TOGGLE_BASE + 400).contains(&key) {
        let idx = (key - KEY_MCP_TOOL_TOGGLE_BASE) as usize;
        let tools_by_cat = super::mcp::catalog_categories();
        let flat_name: Option<String> = tools_by_cat
            .into_iter()
            .flat_map(|(_, list)| list.into_iter())
            .nth(idx)
            .map(|t| t.name.clone());
        if let Some(name) = flat_name {
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                if on {
                    s.config.disabled_tools.remove(&name);
                } else {
                    s.config.disabled_tools.insert(name.clone());
                }
                s.push_audit(
                    "tool_toggled",
                    serde_json::json!({"tool": name, "enabled": on}),
                );
                let _ = super::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(format!(
                "Tool '{name}' {}.",
                if on { "enabled" } else { "disabled" }
            ));
        }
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
pub(crate) const BG_SURFACE: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.11, a: 1.0 }; // #1a1b1f (matches Phoenix dark settings surface)
pub(crate) const BG_CARD: Hsla = Hsla { h: 0.62, s: 0.06, l: 0.18, a: 1.0 }; // #2b2d31
pub(crate) const BG_CARD_ALT: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.16, a: 1.0 }; // #27282c
pub(crate) const BG_MODAL: Hsla = Hsla { h: 0.61, s: 0.05, l: 0.20, a: 1.0 }; // #313338
pub(crate) const BG_SCRIM: Hsla = Hsla { h: 0.0, s: 0.0, l: 0.0, a: 0.72 };
pub(crate) const BG_SPECIAL: Hsla = Hsla { h: 0.80, s: 0.34, l: 0.72, a: 1.0 };
pub(crate) const BORDER_SPECIAL: Hsla = Hsla { h: 0.80, s: 0.34, l: 0.64, a: 1.0 };
pub(crate) const TEXT_ON_SPECIAL: Hsla = Hsla { h: 0.64, s: 0.15, l: 0.14, a: 1.0 };
pub(crate) const BG_WARN: Hsla = Hsla { h: 0.11, s: 0.86, l: 0.57, a: 0.14 }; // #f0b232 @ 14%
pub(crate) const BORDER_WARN: Hsla = Hsla { h: 0.11, s: 0.86, l: 0.57, a: 0.65 }; // #f0b232
pub(crate) const BG_WARN_BTN: Hsla = Hsla { h: 0.11, s: 0.86, l: 0.50, a: 1.0 }; // --icon-status-idle
pub(crate) const BG_INFO_GREEN: Hsla = Hsla { h: 0.42, s: 0.32, l: 0.15, a: 1.0 };
pub(crate) const BORDER_INFO_GREEN: Hsla = Hsla { h: 0.42, s: 0.40, l: 0.28, a: 1.0 };
pub(crate) const BG_ACCENT: Hsla = Hsla { h: 0.65, s: 0.85, l: 0.65, a: 1.0 }; // #5865f2
pub(crate) const BG_SUCCESS: Hsla = Hsla { h: 0.40, s: 0.65, l: 0.39, a: 1.0 }; // #23a559
pub(crate) const BG_DANGER: Hsla = Hsla { h: 0.99, s: 0.69, l: 0.54, a: 1.0 }; // #da373c
pub(crate) const BG_PILL: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.24, a: 1.0 }; // #383a40
pub(crate) const BG_INPUT: Hsla = Hsla { h: 0.63, s: 0.06, l: 0.125, a: 1.0 }; // #1e1f22
pub(crate) const BORDER_SUBTLE: Hsla = Hsla { h: 0.62, s: 0.06, l: 0.26, a: 1.0 }; // #3f4147
pub(crate) const TEXT_PRIMARY: Hsla = Hsla { h: 0.60, s: 0.11, l: 0.95, a: 1.0 }; // #f2f3f5
pub(crate) const TEXT_MUTED: Hsla = Hsla { h: 0.60, s: 0.06, l: 0.61, a: 1.0 }; // #949ba4
pub(crate) const TEXT_LINK: Hsla = Hsla { h: 0.55, s: 0.98, l: 0.48, a: 1.0 }; // #00a8fc
pub(crate) const TEXT_FAVORITE: Hsla = Hsla { h: 0.12, s: 0.90, l: 0.58, a: 1.0 }; // #f0b232

pub unsafe fn build_page(b: &Builders, page: VencordPage) -> AnySlot {
    ensure_handlers_registered();
    pv_log!(
        LogCategory::Settings,
        LogLevel::Debug,
        "pv-loader/pages",
        "build_page page={page:?} number={} overlay_installed={}",
        page.number(),
        super::overlay_host::is_installed()
    );

    let mut children = Vec::new();
    match page {
        VencordPage::Vencord => children.push(build_vencord_tab(b)),
        VencordPage::Plugins => children.push(build_plugins_tab(b)),
        VencordPage::Mcp => children.push(build_mcp_tab(b)),
        VencordPage::Logging => children.push(build_logging_tab(b)),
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

    let overlay = if super::overlay_host::is_installed() {
        // Global `layer_host_render` renders `modal::build_modal_layer` on top of the
        // entire Discord window, so avoid double-mounting it inside Settings.
        if page == VencordPage::Plugins {
            build_plugin_modal_layer(b)
        } else {
            None
        }
    } else {
        super::modal::build_modal_layer(b).or_else(|| {
            if page == VencordPage::Plugins {
                build_plugin_modal_layer(b)
            } else {
                None
            }
        })
    };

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
    super::widgets::divider(b)
}

unsafe fn build_vencord_tab(b: &Builders) -> AnySlot {
    vencord::build_vencord_tab(b)
}

unsafe fn build_plugins_tab(b: &Builders) -> AnySlot {
    plugins::build_plugins_tab(b)
}

unsafe fn build_plugin_modal_layer(b: &Builders) -> Option<AnySlot> {
    plugins::build_plugin_modal_layer(b)
}

unsafe fn build_themes_tab(b: &Builders) -> AnySlot {
    themes::build_themes_tab(b)
}

unsafe fn build_updater_tab(b: &Builders) -> AnySlot {
    misc::build_updater_tab(b)
}

unsafe fn build_cloud_tab(b: &Builders) -> AnySlot {
    misc::build_cloud_tab(b)
}

unsafe fn build_patch_helper_tab(b: &Builders) -> AnySlot {
    misc::build_patch_helper_tab(b)
}

unsafe fn build_backup_tab(b: &Builders) -> AnySlot {
    misc::build_backup_tab(b)
}


unsafe fn build_mcp_tab(b: &Builders) -> AnySlot {
    mcp::build_mcp_tab(b)
}

unsafe fn build_logging_tab(b: &Builders) -> AnySlot {
    logging::build_logging_tab(b)
}

pub(crate) unsafe fn build_card(
    b: &Builders,
    title: &'static str,
    body: Option<SharedString>,
    extra: Vec<AnySlot>,
) -> AnySlot {
    build_colored_card(b, title, body, BG_CARD, BORDER_SUBTLE, extra)
}

pub(crate) unsafe fn build_colored_card(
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

pub(crate) unsafe fn build_owned_button(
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

pub(crate) unsafe fn build_styled_button(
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

pub(crate) unsafe fn label_text(b: &Builders, text: &'static str, size: f32, color: Hsla) -> AnySlot {
    styled_text(b, SharedString::of(text), size, color)
}

unsafe fn label_text_bold(b: &Builders, text: &'static str, size: f32, color: Hsla) -> AnySlot {
    styled_text_weighted(b, SharedString::of(text), size, color, Some(WEIGHT_BOLD))
}

unsafe fn label_text_semibold(b: &Builders, text: &'static str, size: f32, color: Hsla) -> AnySlot {
    styled_text_weighted(b, SharedString::of(text), size, color, Some(WEIGHT_SEMIBOLD))
}

pub(crate) unsafe fn styled_text(b: &Builders, ss: SharedString, size: f32, color: Hsla) -> AnySlot {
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
