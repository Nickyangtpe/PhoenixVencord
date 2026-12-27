//! Win32 window subclass for text inputs, clipboard paste, and animation WM_TIMER pumping.

use super::*;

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
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_CAPTURECHANGED: u32 = 0x0215;
const ANIM_TIMER_ID: usize = 0x5056_414E;
const ANIM_TIMER_INTERVAL_MS: u32 = 16; // ~60 Hz frame pump during active animations
const ANIM_TIMER_IDLE_GRACE_MS: u64 = 220; // keep pumping while the next GPUI frame is pending
const VK_RETURN: usize = 0x0D;
const VK_ESCAPE: usize = 0x1B;
const VK_CONTROL: i32 = 0x11;
const VK_V: usize = 0x56;
const CF_UNICODETEXT: u32 = 13;

#[link(name = "user32")]
extern "system" {
    fn GetActiveWindow() -> *mut std::ffi::c_void;
    fn ScreenToClient(hwnd: isize, lp_point: *mut WinPoint) -> i32;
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
    fn GetClientRect(hwnd: *mut std::ffi::c_void, lp_rect: *mut WinRect) -> i32;
    fn ClientToScreen(hwnd: isize, lp_point: *mut WinPoint) -> i32;
    fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
    fn SetCapture(hwnd: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    fn ReleaseCapture() -> i32;
}

#[repr(C)]
struct WinPoint {
    x: i32,
    y: i32,
}

#[repr(C)]
struct WinRect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

static SB_DRAG_ANCHOR_TOP: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static SB_DRAG_ANCHOR_H: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(220);
static LAST_OBSERVED_COLLAPSE_BOTTOM: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(i32::MIN);
static PENDING_OUTER_SCROLL_PX: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(0);
static PENDING_OUTER_SCROLL_MS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

const WHEEL_PX_PER_NOTCH: f32 = 78.0;
const PENDING_OUTER_SCROLL_TTL_MS: u64 = 250;

struct PluginsListGeometry {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    collapse_bottom: Option<i32>,
}

/// Returns the expanded plugin list viewport bounds (and the collapse button
/// bottom edge) in client coordinates by reading live AccessKit node bounds.
fn plugins_list_geometry() -> Option<PluginsListGeometry> {
    let nodes = crate::embedded::ui_accesskit::cached_nodes();
    let header_name = crate::embedded::i18n::tr_page_label(
        crate::embedded::selection::VencordPage::Plugins.number(),
    );
    let required_name = crate::embedded::i18n::tr_required_plugins();
    let collapse_name = crate::embedded::i18n::tr_collapse_plugins();
    let mut header_b = None;
    let mut required_b = None;
    let mut collapse_b = None;
    for n in &nodes {
        let Some(b) = n.bounds else { continue };
        let name = n.name.as_str();
        if header_b.is_none() && name == header_name && b.x0 > 250.0 && b.width() > 200.0 {
            header_b = Some(b);
        } else if required_b.is_none() && name == required_name && b.x0 > 250.0 && b.width() > 200.0 {
            required_b = Some(b);
        } else if collapse_b.is_none() && name == collapse_name && b.x0 > 250.0 {
            collapse_b = Some(b);
        }
    }
    let x_ref = header_b.or(required_b)?;
    let left = x_ref.x0.round() as i32;
    let right = x_ref.x1.round() as i32;
    let list_h = plugins::SB_LIST_HEIGHT as f64;
    let (top, bottom, collapse_bottom) = if let Some(cb) = collapse_b {
        let b = cb.y0 - 20.0;
        (
            (b - list_h).round() as i32,
            b.round() as i32,
            // Include the settings modal bottom frame inset so the collapse
            // button sits cleanly inside the visible panel with breathing room.
            Some((cb.y1 + 88.0).round() as i32),
        )
    } else if let Some(hb) = header_b {
        let t = hb.y1 + 16.0;
        (t.round() as i32, (t + list_h).round() as i32, None)
    } else {
        return None;
    };
    Some(PluginsListGeometry {
        left,
        top,
        right,
        bottom,
        collapse_bottom,
    })
}

fn is_on_plugins_grid() -> bool {
    SELECTION.current() == Some(VencordPage::Plugins)
        && current_plugins_subview() == PluginsSubView::Grid
        && SELECTED_PLUGIN.lock().ok().and_then(|g| *g).is_none()
}

/// Returns `(hit_left, track_top, hit_right, track_bottom)` in client coordinates
/// matching the scrollbar rail embedded on the right edge of the plugin list.
unsafe fn plugins_scrollbar_rect(_hwnd: *mut std::ffi::c_void) -> Option<(i32, i32, i32, i32)> {
    let geo = plugins_list_geometry()?;
    let (gt, gr, gb) = (geo.top, geo.right, geo.bottom);
    let list_h = (gb - gt).max(1);
    let track_h = (plugins::SB_TRACK_H.round() as i32).min((list_h - 16).max(60));
    let center_y = (gt + gb) / 2;
    let top = center_y - track_h / 2;
    let bottom = top + track_h;
    let left = gr - (plugins::SB_HIT_W.round() as i32) - 12;
    let right = gr + 16;
    Some((left, top, right, bottom))
}

unsafe fn apply_scrollbar_drag_y(y_client: i32) {
    let top = SB_DRAG_ANCHOR_TOP.load(Ordering::Acquire);
    let track_h = SB_DRAG_ANCHOR_H.load(Ordering::Acquire).max(1) as f32;
    let usable = (track_h - plugins::SB_THUMB_H).max(1.0);
    let target_ratio = (((y_client as f32) - (top as f32) - plugins::SB_THUMB_H * 0.5) / usable)
        .clamp(0.0, 1.0);
    PLUGINS_SCROLL_RATIO_MILLI.store((target_ratio * 1000.0).round() as u32, Ordering::Release);
    PLUGINS_SCROLL_SEGMENT.store(((target_ratio * 7.0).round() as u8).min(7), Ordering::Release);
    notify_redraw();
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

pub(super) fn current_mcp_scope_input() -> String {
    MCP_SCOPE_INPUT
        .lock()
        .map(|s| s.clone())
        .unwrap_or_default()
}

pub(super) fn unfocus_text_inputs() {
    PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
    MCP_PHRASE_FOCUSED.store(false, Ordering::Release);
    MCP_SCOPE_INPUT_FOCUSED.store(false, Ordering::Release);
    if let Ok(mut g) = FOCUSED_PLUGIN_STR_IDX.lock() {
        *g = None;
    }
    SEARCH_HIGH_SURROGATE.store(0, Ordering::Release);
}

pub(super) fn current_focused_plugin_str_idx() -> Option<usize> {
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
            crate::embedded::message_logger_ui::sync_config_from_host(&host.config);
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
        let (need_frame, need_full) = crate::embedded::gpui::take_anim_frame_request();
        if need_frame {
            ANIM_TIMER_LAST_REQUEST_MS.store(now, Ordering::Release);
            let tick = ANIM_TIMER_TICKS.fetch_add(1, Ordering::Relaxed) + 1;
            if tick <= 5 || tick % 60 == 0 {
                crate::abi_log(format!(
                    "[emb] anim_timer tick #{tick} -> {}",
                    if need_full {
                        "notify_redraw"
                    } else {
                        "notify_sidebar_only_redraw"
                    }
                ));
            }
            if need_full {
                notify_redraw();
            } else {
                crate::embedded::gpui::notify_sidebar_only_redraw();
            }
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
                end_high_res_timer();
            }
        }
        return 0;
    }

    if msg == WM_LBUTTONDOWN && is_on_plugins_grid() && PLUGINS_SHOW_SCROLLBAR.load(Ordering::Acquire) {
        let x = (lparam as u16) as i16 as i32;
        let y = ((lparam >> 16) as u16) as i16 as i32;
        if let Some((left, top, right, bottom)) = plugins_scrollbar_rect(hwnd) {
            if x >= left && x <= right && y >= top - 8 && y <= bottom + 8 {
                unfocus_text_inputs();
                SB_DRAG_ANCHOR_TOP.store(top, Ordering::Release);
                SB_DRAG_ANCHOR_H.store((bottom - top).max(1), Ordering::Release);
                PLUGINS_SB_DRAGGING.store(true, Ordering::Release);
                let _ = SetCapture(hwnd);
                apply_scrollbar_drag_y(y);
                return 0;
            }
        }
    }

    if msg == WM_MOUSEMOVE && PLUGINS_SB_DRAGGING.load(Ordering::Acquire) {
        if !is_on_plugins_grid() {
            PLUGINS_SB_DRAGGING.store(false, Ordering::Release);
            let _ = ReleaseCapture();
            notify_redraw();
        } else {
            let y = ((lparam >> 16) as u16) as i16 as i32;
            apply_scrollbar_drag_y(y);
            return 0;
        }
    }

    if (msg == WM_LBUTTONUP || msg == WM_CAPTURECHANGED || msg == WM_KILLFOCUS)
        && PLUGINS_SB_DRAGGING.load(Ordering::Acquire)
    {
        PLUGINS_SB_DRAGGING.store(false, Ordering::Release);
        if msg == WM_LBUTTONUP {
            let _ = ReleaseCapture();
        }
        notify_redraw();
        if msg == WM_LBUTTONUP {
            return 0;
        }
    }

    if msg == WM_MOUSEWHEEL && is_on_plugins_grid() && PLUGINS_SHOW_SCROLLBAR.load(Ordering::Acquire) {
        let mut pt = WinPoint {
            x: (lparam as u16) as i16 as i32,
            y: ((lparam >> 16) as u16) as i16 as i32,
        };
        if ScreenToClient(hwnd as isize, &mut pt) != 0 {
            if let Some(geo) = plugins_list_geometry() {
                let in_plugin_list =
                    pt.x >= geo.left && pt.x <= geo.right + 16 && pt.y >= geo.top && pt.y <= geo.bottom;
                if in_plugin_list {
                    let wheel_delta = ((wparam >> 16) as u16) as i16 as f32;
                    // When scrolling down before the collapse button is visible,
                    // let the outer page scroll first until the collapse button
                    // sits cleanly inside the bottom of the viewport.
                    // Track pending in-flight outer scroll synchronously so fast
                    // wheel bursts cannot overshoot while AccessKit lags a frame,
                    // and clamp the final wheel step to the exact remaining pixels.
                    if wheel_delta < 0.0 {
                        let mut rc = WinRect { left: 0, top: 0, right: 0, bottom: 0 };
                        if GetClientRect(hwnd, &mut rc) != 0 {
                            let client_h = rc.bottom - rc.top;
                            if let Some(obs_cb) = geo.collapse_bottom {
                                let now = now_ms();
                                let last_obs = LAST_OBSERVED_COLLAPSE_BOTTOM.load(Ordering::Acquire);
                                let last_ms = PENDING_OUTER_SCROLL_MS.load(Ordering::Acquire);
                                let mut pending = if obs_cb != last_obs
                                    || now.saturating_sub(last_ms) > PENDING_OUTER_SCROLL_TTL_MS
                                {
                                    LAST_OBSERVED_COLLAPSE_BOTTOM.store(obs_cb, Ordering::Release);
                                    PENDING_OUTER_SCROLL_PX.store(0, Ordering::Release);
                                    0
                                } else {
                                    PENDING_OUTER_SCROLL_PX.load(Ordering::Acquire)
                                };
                                let remaining_px = (obs_cb - pending) - client_h;
                                if remaining_px > 0 {
                                    let step_px = ((-wheel_delta) / 120.0 * WHEEL_PX_PER_NOTCH)
                                        .round() as i32;
                                    let send_px = step_px.min(remaining_px).max(1);
                                    pending = pending.saturating_add(send_px);
                                    PENDING_OUTER_SCROLL_PX.store(pending, Ordering::Release);
                                    PENDING_OUTER_SCROLL_MS.store(now, Ordering::Release);
                                    let clamped_units = -((send_px as f32)
                                        * (120.0 / WHEEL_PX_PER_NOTCH))
                                        .round()
                                        .clamp(1.0, 32767.0) as i16;
                                    let clamped_wparam =
                                        ((clamped_units as u16 as usize) << 16) | (wparam & 0xFFFF);
                                    return if orig != 0 {
                                        CallWindowProcW(orig, hwnd, msg, clamped_wparam, lparam)
                                    } else {
                                        0
                                    };
                                }
                            }
                        }
                    } else if wheel_delta > 0.0 {
                        PENDING_OUTER_SCROLL_PX.store(0, Ordering::Release);
                    }
                    let max_scroll = PLUGINS_EST_MAX_SCROLL_PX.load(Ordering::Acquire).max(1) as f32;
                    let cur_ratio = (PLUGINS_SCROLL_RATIO_MILLI.load(Ordering::Acquire) as f32 / 1000.0).clamp(0.0, 1.0);
                    let at_top_going_up = wheel_delta > 0.0 && cur_ratio <= 0.0005;
                    let at_bot_going_down = wheel_delta < 0.0 && cur_ratio >= 0.9995;
                    if !at_top_going_up && !at_bot_going_down {
                        let dy_px = -(wheel_delta / 120.0) * WHEEL_PX_PER_NOTCH;
                        let next_ratio = (cur_ratio + dy_px / max_scroll).clamp(0.0, 1.0);
                        PLUGINS_SCROLL_RATIO_MILLI.store((next_ratio * 1000.0).round() as u32, Ordering::Release);
                        PLUGINS_SCROLL_SEGMENT.store(((next_ratio * 7.0).round() as u8).min(7), Ordering::Release);
                        notify_redraw();
                        return 0;
                    }
                }
            }
        }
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

static TIME_PERIOD_ACTIVE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

fn begin_high_res_timer() {
    if TIME_PERIOD_ACTIVE
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
    {
        unsafe {
            timeBeginPeriod(1);
        }
    }
}

fn end_high_res_timer() {
    if TIME_PERIOD_ACTIVE
        .compare_exchange(true, false, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
    {
        unsafe {
            timeEndPeriod(1);
        }
    }
}

pub(super) fn start_anim_timer_on_ui_thread() {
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
            begin_high_res_timer();
        }
        let ok = SetTimer(
            hwnd_addr as *mut std::ffi::c_void,
            ANIM_TIMER_ID,
            ANIM_TIMER_INTERVAL_MS,
            std::ptr::null(),
        );
        if ok == 0 {
            end_high_res_timer();
        } else {
            ANIM_TIMER_HWND.store(hwnd_addr, Ordering::Release);
        }
    }
}

pub(super) fn ensure_search_wndproc_installed() -> usize {
    unsafe {
        let mut hwnd = GetActiveWindow();
        if hwnd.is_null() {
            let last = crate::embedded::ui_accesskit::last_hwnd();
            if last != 0 {
                hwnd = last as *mut std::ffi::c_void;
            }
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
                end_high_res_timer();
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
