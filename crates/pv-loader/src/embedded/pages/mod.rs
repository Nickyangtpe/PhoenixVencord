//! Settings page builders for the 7 Vencord embedded GPUI tabs.
//!
//! Mirrors upstream Vencord (`../Vencord/src/plugins/_core/settings.tsx` and
//! `../Vencord/src/components/settings/tabs/`, GPL-3.0-or-later), wired to
//! `pv-core` and `pv-plugins` (`host_state()`, `plugin_chain()`,
//! `save_config_to_env()`, `mark_theme_dirty()`).

mod logging;
mod mcp;
mod misc;
mod ml_views;
mod notif_views;
mod plugins;
mod themes;
mod click_dispatch;
mod click_mcp;
mod click_subviews;
mod switch_dispatch;
mod vencord;

use super::gpui::{
    notify_redraw, register_anim_pump_start, register_handlers, AnySlot, Builders, SharedString,
};
use super::selection::{VencordPage, SELECTION};
use super::style::{Hsla, Length, Style};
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum MlLogFilter {
    All,
    Deleted,
    Edited,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PluginsSubView {
    Grid,
    MessageLog,
    EditHistory,
}

/// Extra page contributed under the `Plugins` sidebar group by an enabled plugin.
#[derive(Clone, Copy)]
pub(crate) struct PluginExtraPage {
    pub subview: u8,
    pub label: &'static str,
    pub id: &'static str,
}

/// Collapsible group of extra pages owned by one plugin. Shown in the sidebar
/// only while the owning plugin is enabled.
#[derive(Clone, Copy)]
pub(crate) struct PluginExtraGroup {
    pub plugin_id: &'static str,
    pub label: &'static str,
    pub pages: &'static [PluginExtraPage],
}

const MESSAGE_LOGGER_EXTRA_PAGES: &[PluginExtraPage] = &[PluginExtraPage {
    subview: 1,
    label: "MessageLogger",
    id: "vencord_plugin_ml",
}];

pub(crate) const PLUGIN_EXTRA_GROUPS: &[PluginExtraGroup] = &[PluginExtraGroup {
    plugin_id: "messageLogger",
    label: "MessageLogger",
    pages: MESSAGE_LOGGER_EXTRA_PAGES,
}];

pub(crate) const PLUGIN_EXTRA_GROUP_MAX: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum VencordSubView {
    Home,
    NotifSettings,
    NotifLog,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NotifLogFilter {
    All,
    Plugin,
    System,
}

static HANDLERS_INIT: AtomicBool = AtomicBool::new(false);
static PLUGIN_FILTER: AtomicU8 = AtomicU8::new(0);
static PLUGIN_TAG_FILTER: AtomicU8 = AtomicU8::new(0);
static PLUGINS_SUBVIEW: AtomicU8 = AtomicU8::new(0); // 0 = Grid, 1 = MessageLog, 2 = EditHistory
static VENCORD_SUBVIEW: AtomicU8 = AtomicU8::new(0); // 0 = Home, 1 = NotifSettings, 2 = NotifLog
static NOTIF_LOG_FILTER: AtomicU8 = AtomicU8::new(0); // 0 = All, 1 = Plugin, 2 = System
static ML_LOG_FILTER: AtomicU8 = AtomicU8::new(0); // 0 = All, 1 = Deleted, 2 = Edited
static ML_HIST_SELECTED_MSG_ID: Mutex<Option<String>> = Mutex::new(None);
static ML_HIST_VER_IDX: AtomicUsize = AtomicUsize::new(0);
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
/// HWND the animation `WM_TIMER` is currently running on (0 = no timer).
static ANIM_TIMER_HWND: AtomicUsize = AtomicUsize::new(0);
static ANIM_TIMER_TICKS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
static ANIM_TIMER_LAST_REQUEST_MS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

fn now_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

const GWLP_WNDPROC: i32 = -4;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;
const WM_TIMER: u32 = 0x0113;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_RBUTTONDOWN: u32 = 0x0204;
const ANIM_TIMER_ID: usize = 0x5056_414E;
const ANIM_TIMER_INTERVAL_MS: u32 = 8; // ~120 Hz frame pump during active animations
const ANIM_TIMER_IDLE_GRACE_MS: u64 = 220; // keep pumping while the next GPUI frame is pending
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
    fn SetTimer(
        hwnd: *mut std::ffi::c_void,
        n_id_event: usize,
        u_elapse: u32,
        lp_timer_func: *const std::ffi::c_void,
    ) -> usize;
    fn KillTimer(hwnd: *mut std::ffi::c_void, u_id_event: usize) -> i32;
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

#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(u_period: u32) -> u32;
    fn timeEndPeriod(u_period: u32) -> u32;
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

/// Resets transient page/sub-view state whenever the user navigates in the
/// Settings sidebar (including re-clicking the already-active page).
pub(super) fn reset_view_state() {
    unfocus_text_inputs();
    PLUGINS_SUBVIEW.store(0, Ordering::Release);
    VENCORD_SUBVIEW.store(0, Ordering::Release);
    FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
    TAG_DROPDOWN_OPEN.store(false, Ordering::Release);
    PLUGIN_FILTER.store(0, Ordering::Release);
    PLUGIN_TAG_FILTER.store(0, Ordering::Release);
    ML_LOG_FILTER.store(0, Ordering::Release);
    ML_HIST_VER_IDX.store(0, Ordering::Release);
    NOTIF_LOG_FILTER.store(0, Ordering::Release);
    if let Ok(mut g) = ML_HIST_SELECTED_MSG_ID.lock() {
        *g = None;
    }
    if let Ok(mut g) = SELECTED_PLUGIN.lock() {
        *g = None;
    }
    plugins::reset_modal_anim();
    if let Ok(mut g) = PLUGIN_SEARCH_QUERY.lock() {
        g.clear();
    }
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
    if msg == WM_TIMER && wparam == ANIM_TIMER_ID {
        let now = now_ms();
        if super::gpui::take_anim_frame_request() {
            ANIM_TIMER_LAST_REQUEST_MS.store(now, Ordering::Release);
            let tick = ANIM_TIMER_TICKS.fetch_add(1, Ordering::Relaxed) + 1;
            if tick <= 5 || tick % 60 == 0 {
                crate::abi_log(format!("[emb] anim_timer tick #{tick} -> notify_redraw"));
            }
            notify_redraw();
        } else if now.saturating_sub(ANIM_TIMER_LAST_REQUEST_MS.load(Ordering::Acquire))
            >= ANIM_TIMER_IDLE_GRACE_MS
        {
            // Only stop after an idle grace period: a GPUI render may still be
            // in flight and only request the next animation frame once it ends.
            let _ = KillTimer(hwnd, ANIM_TIMER_ID);
            if ANIM_TIMER_HWND
                .compare_exchange(hwnd as usize, 0, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                timeEndPeriod(1);
            }
        }
        return 0;
    }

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

fn start_anim_timer_on_ui_thread() {
    let hwnd_addr = ensure_search_wndproc_installed();
    if hwnd_addr == 0 {
        return;
    }
    ANIM_TIMER_LAST_REQUEST_MS.store(now_ms(), Ordering::Release);
    let prev = ANIM_TIMER_HWND.load(Ordering::Acquire);
    if prev == hwnd_addr {
        return;
    }
    if prev != 0 {
        // Ensure the previous window's timer is gone before moving the pump.
        ANIM_TIMER_HWND.store(0, Ordering::Release);
    }
    unsafe {
        if prev != 0 {
            KillTimer(prev as *mut std::ffi::c_void, ANIM_TIMER_ID);
        } else {
            timeBeginPeriod(1);
        }
        let ok = SetTimer(
            hwnd_addr as *mut std::ffi::c_void,
            ANIM_TIMER_ID,
            ANIM_TIMER_INTERVAL_MS,
            std::ptr::null(),
        );
        if ok == 0 {
            timeEndPeriod(1);
        } else {
            ANIM_TIMER_HWND.store(hwnd_addr, Ordering::Release);
        }
    }
}

fn ensure_search_wndproc_installed() -> usize {
    unsafe {
        let mut hwnd = GetActiveWindow();
        if hwnd.is_null() {
            hwnd = GetForegroundWindow();
        }
        if hwnd.is_null() {
            return 0;
        }
        let hwnd_addr = hwnd as usize;
        let stored = SEARCH_SUBCLASS_HWND.load(Ordering::Acquire);
        if stored == hwnd_addr {
            return hwnd_addr;
        }
        if stored != 0 {
            // The active window changed (e.g. a new Discord window). Restore the
            // old window procedure and move the subclass/timer to the new HWND.
            let timer_hwnd = ANIM_TIMER_HWND.swap(0, Ordering::AcqRel);
            if timer_hwnd != 0 {
                KillTimer(timer_hwnd as *mut std::ffi::c_void, ANIM_TIMER_ID);
                timeEndPeriod(1);
            }
            let old_orig = SEARCH_ORIG_WNDPROC.load(Ordering::Acquire);
            if old_orig != 0 {
                SetWindowLongPtrW(stored as *mut std::ffi::c_void, GWLP_WNDPROC, old_orig);
            }
            SEARCH_ORIG_WNDPROC.store(0, Ordering::Release);
            SEARCH_SUBCLASS_HWND.store(0, Ordering::Release);
        }
        let prev = SetWindowLongPtrW(
            hwnd,
            GWLP_WNDPROC,
            search_wnd_proc as *const () as usize as isize,
        );
        if prev != 0 {
            SEARCH_ORIG_WNDPROC.store(prev, Ordering::Release);
            SEARCH_SUBCLASS_HWND.store(hwnd_addr, Ordering::Release);
            hwnd_addr
        } else {
            SEARCH_SUBCLASS_HWND.store(0, Ordering::Release);
            0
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
        register_anim_pump_start(start_anim_timer_on_ui_thread);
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

fn current_plugins_subview() -> PluginsSubView {
    match PLUGINS_SUBVIEW.load(Ordering::Acquire) {
        1 => PluginsSubView::MessageLog,
        2 => PluginsSubView::EditHistory,
        _ => PluginsSubView::Grid,
    }
}

/// Returns the extra-page groups whose owning plugin is currently enabled.
pub(crate) fn enabled_plugin_extra_groups() -> Vec<&'static PluginExtraGroup> {
    let plugins = plugin_chain().plugins();
    let Ok(host) = host_state().lock() else {
        return Vec::new();
    };
    select_enabled_extra_groups(
        PLUGIN_EXTRA_GROUPS,
        |id| {
            plugins
                .iter()
                .find(|p| p.meta().id == id)
                .map(|p| p.meta().required)
        },
        |id, required| host.config.is_enabled(id, required),
    )
}

fn select_enabled_extra_groups<'a>(
    groups: &'a [PluginExtraGroup],
    mut required_of: impl FnMut(&str) -> Option<bool>,
    mut is_enabled: impl FnMut(&str, bool) -> bool,
) -> Vec<&'a PluginExtraGroup> {
    groups
        .iter()
        .filter(|group| {
            let required = required_of(group.plugin_id).unwrap_or(false);
            is_enabled(group.plugin_id, required)
        })
        .collect()
}

/// Flattens enabled plugin extra groups into the ordered child list rendered
/// in the sidebar directly under `Plugins`.
pub(crate) fn enabled_plugin_extra_pages() -> Vec<&'static PluginExtraPage> {
    flatten_plugin_extra_pages(&enabled_plugin_extra_groups())
}

fn flatten_plugin_extra_pages<'a>(
    groups: &[&'a PluginExtraGroup],
) -> Vec<&'a PluginExtraPage> {
    let mut pages = Vec::new();
    for group in groups {
        for page in group.pages {
            if page.subview != 0 {
                pages.push(page);
            }
        }
    }
    pages
}

/// Whether `subview` is still provided by an enabled plugin.
/// A plugin with a single merged sidebar entry (e.g. `messageLogger` with
/// `Message Log` = 1 and `Edit History` = 2) keeps all of its internal tab
/// subviews available while that plugin is enabled.
pub(crate) fn plugin_extra_subview_available(subview: u8) -> bool {
    subview != 0 && subview_available_in_groups(&enabled_plugin_extra_groups(), subview)
}

fn subview_available_in_groups(groups: &[&PluginExtraGroup], subview: u8) -> bool {
    groups.iter().any(|group| {
        if group.plugin_id == "messageLogger" {
            matches!(subview, 1 | 2)
        } else {
            group.pages.iter().any(|p| p.subview == subview)
        }
    })
}

/// Maps an active `PLUGINS_SUBVIEW` (including internal tab subviews like
/// `EditHistory = 2`) to the single merged sidebar entry subview ID that should
/// be highlighted for that plugin.
pub(crate) fn canonical_plugin_extra_subview(subview: u8) -> u8 {
    match subview {
        2 => 1,
        other => other,
    }
}

/// Whether `subview` is the currently displayed `Plugins` extra page.
pub(crate) fn plugin_extra_subview_is_active(subview: u8) -> bool {
    SELECTION.current() == Some(VencordPage::Plugins)
        && PLUGINS_SUBVIEW.load(Ordering::Acquire) == subview
}

fn evict_unavailable_subview(subview: u8, available: impl FnOnce(u8) -> bool) -> u8 {
    if subview != 0 && !available(subview) {
        0
    } else {
        subview
    }
}

/// If the user is viewing a plugin extra page whose plugin was just disabled,
/// fall back to the Plugins grid so no removed page stays on screen.
pub(crate) fn ensure_plugins_subview_available() {
    let subview = PLUGINS_SUBVIEW.load(Ordering::Acquire);
    let next = evict_unavailable_subview(subview, plugin_extra_subview_available);
    if next != subview {
        PLUGINS_SUBVIEW.store(next, Ordering::Release);
    }
}

pub(crate) fn current_plugins_subview_id() -> u8 {
    PLUGINS_SUBVIEW.load(Ordering::Acquire)
}

pub(crate) fn current_vencord_subview_id() -> u8 {
    VENCORD_SUBVIEW.load(Ordering::Acquire)
}

fn current_vencord_subview() -> VencordSubView {
    match VENCORD_SUBVIEW.load(Ordering::Acquire) {
        1 => VencordSubView::NotifSettings,
        2 => VencordSubView::NotifLog,
        _ => VencordSubView::Home,
    }
}

fn current_notif_log_filter() -> NotifLogFilter {
    match NOTIF_LOG_FILTER.load(Ordering::Acquire) {
        1 => NotifLogFilter::Plugin,
        2 => NotifLogFilter::System,
        _ => NotifLogFilter::All,
    }
}

fn current_ml_log_filter() -> MlLogFilter {
    match ML_LOG_FILTER.load(Ordering::Acquire) {
        1 => MlLogFilter::Deleted,
        2 => MlLogFilter::Edited,
        _ => MlLogFilter::All,
    }
}

fn current_ml_history_msg_id() -> Option<String> {
    ML_HIST_SELECTED_MSG_ID.lock().ok().and_then(|g| g.clone())
}

fn current_ml_history_ver_idx() -> usize {
    ML_HIST_VER_IDX.load(Ordering::Acquire)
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
    click_dispatch::handle_click(key);
}

fn handle_switch(key: u64, on: bool) {
    switch_dispatch::handle_switch(key, on);
}

// Native Discord Dark / Ash palette (aligned to Discord Desktop CSS variables:
// --background-base-low, --background-base-lower, --background-surface-high,
// --border-subtle, --brand-500, --text-primary, --text-muted).
pub(crate) const BG_SURFACE: Hsla = Hsla { h: 0.63, s: 0.05, l: 0.105, a: 1.0 }; // #1a1b1e (Discord settings content canvas)
pub(crate) const BG_CARD: Hsla = Hsla { h: 0.63, s: 0.05, l: 0.145, a: 1.0 }; // #232428 (--card-primary-bg)
pub(crate) const BG_CARD_ALT: Hsla = Hsla { h: 0.63, s: 0.05, l: 0.13, a: 1.0 }; // #1f2024 (--background-base-lower)
pub(crate) const BG_MODAL: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.17, a: 1.0 }; // #292b2f (--background-surface-high)
pub(crate) const BG_SCRIM: Hsla = Hsla { h: 0.0, s: 0.0, l: 0.0, a: 0.72 };
pub(crate) const BG_SPECIAL: Hsla = Hsla { h: 0.78, s: 0.30, l: 0.68, a: 1.0 };
pub(crate) const BORDER_SPECIAL: Hsla = Hsla { h: 0.78, s: 0.30, l: 0.58, a: 1.0 };
pub(crate) const TEXT_ON_SPECIAL: Hsla = Hsla { h: 0.64, s: 0.15, l: 0.12, a: 1.0 };
pub(crate) const BG_WARN: Hsla = Hsla { h: 0.11, s: 0.86, l: 0.57, a: 0.12 }; // #f0b232 @ 12%
pub(crate) const BORDER_WARN: Hsla = Hsla { h: 0.11, s: 0.86, l: 0.57, a: 0.45 }; // #f0b232
pub(crate) const BG_WARN_BTN: Hsla = Hsla { h: 0.11, s: 0.82, l: 0.46, a: 1.0 };
pub(crate) const BG_INFO_GREEN: Hsla = Hsla { h: 0.42, s: 0.28, l: 0.14, a: 1.0 };
pub(crate) const BORDER_INFO_GREEN: Hsla = Hsla { h: 0.42, s: 0.35, l: 0.25, a: 1.0 };
pub(crate) const BG_ACCENT: Hsla = Hsla { h: 0.65, s: 0.86, l: 0.65, a: 1.0 }; // #5865f2 (--brand-500)
pub(crate) const BG_SUCCESS: Hsla = Hsla { h: 0.40, s: 0.62, l: 0.36, a: 1.0 }; // #23a559
pub(crate) const BG_DANGER: Hsla = Hsla { h: 0.99, s: 0.66, l: 0.52, a: 1.0 }; // #da373c
pub(crate) const BG_PILL: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.21, a: 1.0 }; // #32343a (--button-secondary-background)
pub(crate) const BG_INPUT: Hsla = Hsla { h: 0.63, s: 0.06, l: 0.10, a: 1.0 }; // #18191c (--input-background)
pub(crate) const BORDER_SUBTLE: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.22, a: 1.0 }; // #35373d (--border-subtle)
pub(crate) const TEXT_PRIMARY: Hsla = Hsla { h: 0.60, s: 0.10, l: 0.95, a: 1.0 }; // #f2f3f5
pub(crate) const TEXT_MUTED: Hsla = Hsla { h: 0.60, s: 0.06, l: 0.60, a: 1.0 }; // #949ba4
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
        VencordPage::Vencord => match current_vencord_subview() {
            VencordSubView::Home => children.push(build_vencord_tab(b)),
            VencordSubView::NotifSettings => children.push(notif_views::build_notif_settings_view(b)),
            VencordSubView::NotifLog => children.push(notif_views::build_notif_log_view(b)),
        },
        VencordPage::Plugins => {
            ensure_plugins_subview_available();
            match current_plugins_subview() {
                PluginsSubView::Grid => children.push(build_plugins_tab(b)),
                PluginsSubView::MessageLog => children.push(ml_views::build_ml_log_view(b)),
                PluginsSubView::EditHistory => children.push(ml_views::build_ml_history_view(b)),
            }
        }
        VencordPage::Mcp => children.push(build_mcp_tab(b)),
        VencordPage::Logging => children.push(build_logging_tab(b)),
        VencordPage::Themes => children.push(build_themes_tab(b)),
        VencordPage::Updater => children.push(build_updater_tab(b)),
        VencordPage::Cloud => children.push(build_cloud_tab(b)),
        VencordPage::Backup => children.push(build_backup_tab(b)),
        VencordPage::PatchHelper => children.push(build_patch_helper_tab(b)),
    }

    let mut page_st = Style::column();
    page_st.gap = Some(14.0);
    page_st.width = Some(Length::Fraction(1.0));
    let page_inner = b.div_box(Some(true), Some(&page_st), None, children);

    let mut root_st = Style::column();
    root_st.padding = Some([24.0, 32.0, 48.0, 32.0]);
    root_st.width = Some(Length::Fraction(1.0));
    root_st.height = Some(Length::Fraction(1.0));
    root_st.min_height = Some(Length::Px(0.0));
    root_st.background = Some(BG_SURFACE);
    root_st.scroll_y = true;
    root_st.clip = true;
    let page_content = b.div_scroll_box("pv_settings_page_scroll", &root_st, vec![page_inner]);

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
    super::widgets::card(b, title, body, bg, border, extra)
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
    super::widgets::button(b, SharedString::from_owned(label), key, elem_id, bg)
}

pub(crate) unsafe fn build_styled_button(
    b: &Builders,
    label: &'static str,
    key: u64,
    elem_id: &'static str,
    bg: Hsla,
) -> AnySlot {
    super::widgets::button(b, SharedString::of(label), key, elem_id, bg)
}

pub(crate) unsafe fn build_icon_button(
    b: &Builders,
    icon_path: &'static str,
    label: &'static str,
    key: u64,
    elem_id: &'static str,
    bg: Hsla,
) -> AnySlot {
    super::widgets::icon_button(b, icon_path, label, key, elem_id, bg)
}

pub(crate) unsafe fn build_icon_only_button(
    b: &Builders,
    icon_path: &'static str,
    size: f32,
    icon_color: Hsla,
    key: u64,
    elem_id: &'static str,
    bg: Hsla,
) -> AnySlot {
    super::widgets::icon_only_button(b, icon_path, size, icon_color, key, elem_id, bg)
}

pub(crate) unsafe fn label_text(b: &Builders, text: &'static str, size: f32, color: Hsla) -> AnySlot {
    super::widgets::label_text(b, text, size, color)
}

unsafe fn label_text_bold(b: &Builders, text: &'static str, size: f32, color: Hsla) -> AnySlot {
    super::widgets::label_text_bold(b, text, size, color)
}

unsafe fn label_text_semibold(b: &Builders, text: &'static str, size: f32, color: Hsla) -> AnySlot {
    super::widgets::label_text_semibold(b, text, size, color)
}

pub(crate) unsafe fn styled_text(b: &Builders, ss: SharedString, size: f32, color: Hsla) -> AnySlot {
    super::widgets::text_styled(b, ss, size, color, None)
}

unsafe fn styled_text_weighted(
    b: &Builders,
    ss: SharedString,
    size: f32,
    color: Hsla,
    weight: Option<f32>,
) -> AnySlot {
    super::widgets::text_styled(b, ss, size, color, weight)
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
    use super::*;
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

    const TEST_PAGES_A: &[PluginExtraPage] = &[PluginExtraPage {
        subview: 1,
        label: "A1",
        id: "a1",
    }];
    const TEST_PAGES_B: &[PluginExtraPage] = &[
        PluginExtraPage {
            subview: 2,
            label: "B1",
            id: "b1",
        },
        PluginExtraPage {
            subview: 3,
            label: "B2",
            id: "b2",
        },
    ];
    const TEST_EXTRA_GROUPS: &[PluginExtraGroup] = &[
        PluginExtraGroup {
            plugin_id: "alpha",
            label: "Alpha",
            pages: TEST_PAGES_A,
        },
        PluginExtraGroup {
            plugin_id: "beta",
            label: "Beta",
            pages: TEST_PAGES_B,
        },
    ];

    #[test]
    fn enabled_extra_groups_filter_by_plugin_config_and_required_flag() {
        let groups = select_enabled_extra_groups(
            TEST_EXTRA_GROUPS,
            |id| match id {
                "alpha" => Some(true),
                "beta" => Some(false),
                _ => None,
            },
            |id, required| required || id == "beta",
        );
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].plugin_id, "alpha");
        assert_eq!(groups[1].plugin_id, "beta");

        // Only the required group stays when beta is disabled (required=false).
        let groups = select_enabled_extra_groups(
            TEST_EXTRA_GROUPS,
            |id| match id {
                "alpha" => Some(true),
                "beta" => Some(false),
                _ => None,
            },
            |_, required| required,
        );
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].plugin_id, "alpha");

        let groups = select_enabled_extra_groups(
            TEST_EXTRA_GROUPS,
            |_| None,
            |id, required| !required && id == "beta",
        );
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].plugin_id, "beta");

        let none = select_enabled_extra_groups(TEST_EXTRA_GROUPS, |_| None, |_, _| false);
        assert!(none.is_empty());
    }

    #[test]
    fn flatten_plugin_extra_pages_preserves_order_and_skips_grid_sentinel() {
        const PAGES_WITH_SENTINEL: &[PluginExtraPage] = &[
            PluginExtraPage {
                subview: 4,
                label: "Four",
                id: "four",
            },
            PluginExtraPage {
                subview: 0,
                label: "Grid",
                id: "grid",
            },
            PluginExtraPage {
                subview: 5,
                label: "Five",
                id: "five",
            },
        ];
        const GROUPS: &[PluginExtraGroup] = &[
            PluginExtraGroup {
                plugin_id: "beta",
                label: "Beta",
                pages: TEST_PAGES_B,
            },
            PluginExtraGroup {
                plugin_id: "gamma",
                label: "Gamma",
                pages: PAGES_WITH_SENTINEL,
            },
        ];
        let groups: Vec<&PluginExtraGroup> = GROUPS.iter().collect();
        let pages = flatten_plugin_extra_pages(&groups);
        let subviews: Vec<u8> = pages.iter().map(|p| p.subview).collect();
        assert_eq!(subviews, vec![2, 3, 4, 5]);
        let labels: Vec<&str> = pages.iter().map(|p| p.label).collect();
        assert_eq!(labels, vec!["B1", "B2", "Four", "Five"]);
    }

    #[test]
    fn message_logger_extra_pages_are_merged_to_one_sidebar_entry() {
        let groups: Vec<&PluginExtraGroup> = PLUGIN_EXTRA_GROUPS.iter().collect();
        let pages = flatten_plugin_extra_pages(&groups);
        let subviews: Vec<u8> = pages.iter().map(|p| p.subview).collect();
        assert_eq!(subviews, vec![1]);
        let labels: Vec<&str> = pages.iter().map(|p| p.label).collect();
        assert_eq!(labels, vec!["MessageLogger"]);
        assert_eq!(pages[0].id, "vencord_plugin_ml");
        // Both internal MessageLogger tabs remain available while the plugin is enabled.
        assert!(subview_available_in_groups(&groups, 1));
        assert!(subview_available_in_groups(&groups, 2));
        assert!(!subview_available_in_groups(&groups, 3));
        assert_eq!(canonical_plugin_extra_subview(1), 1);
        assert_eq!(canonical_plugin_extra_subview(2), 1);
        assert_eq!(canonical_plugin_extra_subview(0), 0);
    }

    #[test]
    fn evict_unavailable_subview_falls_back_to_grid_only_when_needed() {
        assert_eq!(evict_unavailable_subview(0, |_| false), 0);
        assert_eq!(evict_unavailable_subview(1, |_| false), 0);
        assert_eq!(evict_unavailable_subview(1, |s| s == 1), 1);
        assert_eq!(evict_unavailable_subview(2, |s| s == 1), 0);
    }
}
