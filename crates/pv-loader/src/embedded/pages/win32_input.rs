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
static UI_REDRAW_POSTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static UI_REDRAW_POSTED_MS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
static SLIDER_REDRAW_PENDING: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static LAST_DRAW_DONE_MS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
static LAST_FORCE_RENDER_DURATION_MS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
static FORCE_RENDER_CALLS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
static FORCE_RENDER_TOTAL_US: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
static FORCE_RENDER_MAX_US: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
/// Duration buckets for `0x82B7`: <200us, <1ms, <3ms, <10ms, <30ms, >=30ms.
const FORCE_RENDER_BUCKET_EDGES_US: [u64; 5] = [200, 1_000, 3_000, 10_000, 30_000];
static FORCE_RENDER_BUCKET_CALLS: [std::sync::atomic::AtomicU64; 6] = [
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
];
static FORCE_RENDER_BUCKET_TOTAL_US: [std::sync::atomic::AtomicU64; 6] = [
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
];
static OWN_FORCE_RENDER_POSTS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
/// Diagnostic counters for video-frame redraw scheduling:
/// [direct_posted, fallback, skipped_input, busy, post_fail,
///  direct_ok, direct_skip, direct_fail]
static VIDEO_POST_STATS: [std::sync::atomic::AtomicU64; 8] = [
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
];

/// Handler `can_try` skip reasons: [iconic, sizemove, input, studio, anim, build, direct_block].
static VIDEO_SKIP_REASONS: [std::sync::atomic::AtomicU64; 7] = [
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
];
/// Direct draw block code counts (codes 1..=7).
static VIDEO_BLOCK_CODES: [std::sync::atomic::AtomicU64; 8] = [
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
];

pub(crate) fn take_video_post_stats() -> Vec<u64> {
    let mut out = Vec::with_capacity(22);
    for slot in VIDEO_POST_STATS.iter() {
        out.push(slot.swap(0, Ordering::AcqRel));
    }
    for slot in VIDEO_SKIP_REASONS.iter() {
        out.push(slot.swap(0, Ordering::AcqRel));
    }
    for slot in VIDEO_BLOCK_CODES.iter() {
        out.push(slot.swap(0, Ordering::AcqRel));
    }
    out
}

/// Snapshot of `0x82B7` force-render timing since the previous video-sink log.
pub(crate) struct ForceRenderStats {
    pub calls: u64,
    pub total_us: u64,
    pub max_us: u64,
    pub bucket_calls: [u64; 6],
    pub bucket_total_us: [u64; 6],
    pub own_posts: u64,
}
static LAST_USER_INPUT_MS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
static IN_WINDOW_SIZE_MOVE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

fn slider_target_from_key(key: u64) -> Option<(u8, usize)> {
    if (KEY_THEME_STUDIO_TRACK_BASE..KEY_THEME_STUDIO_TRACK_BASE + STUDIO_PARAM_COUNT as u64)
        .contains(&key)
    {
        return Some((1, (key - KEY_THEME_STUDIO_TRACK_BASE) as usize));
    }
    if (KEY_THEME_RGB_TRACK_BASE..KEY_THEME_RGB_TRACK_BASE + 3).contains(&key) {
        return Some((2, (key - KEY_THEME_RGB_TRACK_BASE) as usize));
    }
    if (KEY_THEME_RGB_EXTRA_TRACK_BASE..KEY_THEME_RGB_EXTRA_TRACK_BASE + 3).contains(&key) {
        return Some((3, (key - KEY_THEME_RGB_EXTRA_TRACK_BASE) as usize));
    }
    if (KEY_THEME_STUDIO_OBJ_TRACK_BASE..KEY_THEME_STUDIO_OBJ_TRACK_BASE + 4).contains(&key) {
        return Some((4, (key - KEY_THEME_STUDIO_OBJ_TRACK_BASE) as usize));
    }
    if key == KEY_THEME_VIDEO_TIMELINE_TRACK {
        return Some((5, 0));
    }
    None
}

pub(crate) fn handle_track_click_from_cursor(key: u64) {
    let hwnd = SEARCH_SUBCLASS_HWND.load(Ordering::Acquire);
    let target = if hwnd != 0 {
        hwnd
    } else {
        crate::embedded::ui_accesskit::last_hwnd()
    };
    if target == 0 {
        return;
    }
    let mut pt = WinPoint { x: 0, y: 0 };
    unsafe {
        if GetCursorPos(&mut pt) == 0 || ScreenToClient(target as isize, &mut pt) == 0 {
            return;
        }
    }
    let explicit = slider_target_from_key(key);
    let Some((kind, idx)) = explicit else {
        return;
    };
    let hit = find_track_bounds_for_target(kind, idx, pt.y)
        .filter(|(x0, x1)| pt.x >= x0 - 4 && pt.x <= x1 + 4);
    if let Some((x0, x1)) = hit {
        let nodes = crate::embedded::ui_accesskit::cached_nodes();
        let scale = accesskit_to_client_scale(target, &nodes);
        SLIDER_DRAG_KIND.store(kind, Ordering::Release);
        SLIDER_DRAG_IDX.store(idx, Ordering::Release);
        SLIDER_DRAG_X0.store(x0, Ordering::Release);
        SLIDER_DRAG_X1.store(x1, Ordering::Release);
        SLIDER_DRAG_KNOB_HALF.store(slider_knob_half_for_kind(kind, scale), Ordering::Release);
        if kind == 5 {
            TIMELINE_SCRUB_ACTIVE.store(true, Ordering::Release);
            crate::video_audio::set_scrubbing(true);
        }
        apply_slider_drag_x(pt.x);
        // If the left mouse button is still held down, enter live drag mode with
        // capture so dragging continues smoothly without ever hijacking other buttons.
        let still_down = unsafe { (GetKeyState(0x01) as u16 & 0x8000) != 0 };
        if still_down {
            let _ = unsafe { SetCapture(target as *mut std::ffi::c_void) };
        } else {
            SLIDER_DRAG_KIND.store(0, Ordering::Release);
            if kind == 5 {
                let target_ms = TIMELINE_SCRUB_POS_MS.load(Ordering::Acquire);
                TIMELINE_SCRUB_ACTIVE.store(false, Ordering::Release);
                crate::video_backdrop::seek_to_ms(target_ms);
                crate::video_audio::set_scrubbing(false);
                notify_redraw();
            }
        }
    }
}

fn find_track_bounds_for_target(kind: u8, idx: usize, y_client: i32) -> Option<(i32, i32)> {
    let nodes = crate::embedded::ui_accesskit::cached_nodes();
    let scale = accesskit_to_client_scale(active_input_hwnd(), &nodes);
    let target_key: Option<u64> = match kind {
        1 => Some(KEY_THEME_STUDIO_TRACK_BASE + idx as u64),
        2 => Some(KEY_THEME_RGB_TRACK_BASE + idx as u64),
        3 => Some(KEY_THEME_RGB_EXTRA_TRACK_BASE + idx as u64),
        4 => Some(KEY_THEME_STUDIO_OBJ_TRACK_BASE + idx as u64),
        5 => Some(KEY_THEME_VIDEO_TIMELINE_TRACK),
        _ => None,
    };
    if let Some(tkey) = target_key {
        let max_dy = (36.0 * scale).round() as i32;
        let mut best_exact: Option<(i32, i32, i32)> = None;
        for n in &nodes {
            let Some(b) = n.bounds else { continue };
            if b.width() < 40.0 || b.height() > 40.0 {
                continue;
            }
            let cy_px = (((b.y0 + b.y1) * 0.5) * scale).round() as i32;
            let dy = (y_client - cy_px).abs();
            if dy > max_dy {
                continue;
            }
            for cand in [n.author_id.as_str(), n.name.as_str()] {
                if let Some(rest) = cand.strip_prefix("pv_") {
                    if let Some((key_str, _)) = rest.split_once('_') {
                        if key_str.parse::<u64>().ok() == Some(tkey) {
                            let x0 = (b.x0 * scale).round() as i32;
                            let x1 = (b.x1 * scale).round() as i32;
                            if best_exact.map_or(true, |(bd, ..)| dy < bd) {
                                best_exact = Some((dy, x0, x1));
                            }
                        }
                    }
                }
            }
        }
        if let Some((_, x0, x1)) = best_exact {
            return Some((x0, x1));
        }
    }
    let target_label: &str = match kind {
        1 => crate::embedded::i18n::tr_studio_param(idx),
        2 | 3 => match idx {
            0 => "R",
            1 => "G",
            _ => "B",
        },
        4 => match idx {
            0 => crate::embedded::i18n::tr_studio_obj_opacity(),
            1 => crate::embedded::i18n::tr_studio_obj_border_opacity(),
            2 => crate::embedded::i18n::tr_studio_obj_accent_opacity(),
            _ => crate::embedded::i18n::tr_studio_obj_text_opacity(),
        },
        5 => crate::embedded::i18n::tr_studio_video_timeline(),
        _ => return None,
    };
    let mut best: Option<(i32, i32, i32)> = None;
    for n in &nodes {
        let Some(b) = n.bounds else { continue };
        if b.x0 < 220.0 || n.name.as_str() != target_label {
            continue;
        }
        if (kind == 2 || kind == 3) && b.width() > 24.0 {
            continue;
        }
        let cy = (b.y0 + b.y1) * 0.5;
        let dy = (y_client as f64 - cy * scale).abs().round() as i32;
        if dy > (28.0 * scale).round() as i32 {
            continue;
        }
        if let Some((track_left, track_right)) =
            resolve_track_bounds_from_label(&nodes, kind, b.x0, b.y0, b.x1, b.y1, scale)
        {
            if best.map_or(true, |(bd, ..)| dy < bd) {
                best = Some((dy, track_left, track_right));
            }
        }
    }
    best.map(|(_, x0, x1)| (x0, x1))
}

pub(crate) fn clear_active_drag_state() {
    let was_timeline = SLIDER_DRAG_KIND.swap(0, Ordering::AcqRel) == 5;
    if was_timeline {
        let target_ms = TIMELINE_SCRUB_POS_MS.load(Ordering::Acquire);
        TIMELINE_SCRUB_ACTIVE.store(false, Ordering::Release);
        crate::video_backdrop::seek_to_ms(target_ms);
        crate::video_audio::set_scrubbing(false);
        notify_redraw();
    }
    PLUGINS_SB_DRAGGING.store(false, Ordering::Release);
    unsafe {
        let _ = ReleaseCapture();
    }
}

/// Clears the in-flight redraw gate once `DirectXRenderer::draw` actually runs
/// (fallback only when `search_wnd_proc` has not subclassed the window yet).
pub(crate) fn notify_draw_completed() {
    if !has_search_wndproc_installed() {
        LAST_DRAW_DONE_MS.store(now_ms(), Ordering::Release);
        UI_REDRAW_POSTED.store(false, Ordering::Release);
    }
}

/// Clears the in-flight redraw gate after `WM_GPUI_FORCE_RENDER_102170` (`0x82B7`)
/// finishes layout, paint, `DirectXRenderer::draw`, and `Present` on the UI thread.
/// `duration_us` is the measured `CallWindowProcW` time in microseconds.
/// `seq_start` is `video_atlas_sink::pending_seq()` captured when the message
/// began; a new frame staged during the render is replayed once, while idle
/// `0x82B7` wakes no longer self-post a feedback storm.
fn notify_force_render_completed(duration_us: u64, seq_start: u64) {
    LAST_FORCE_RENDER_DURATION_MS.store(duration_us / 1000, Ordering::Release);
    FORCE_RENDER_CALLS.fetch_add(1, Ordering::Relaxed);
    FORCE_RENDER_TOTAL_US.fetch_add(duration_us, Ordering::Relaxed);
    FORCE_RENDER_MAX_US.fetch_max(duration_us, Ordering::Relaxed);
    let mut bucket = 5;
    for (i, edge) in FORCE_RENDER_BUCKET_EDGES_US.iter().enumerate() {
        if duration_us < *edge {
            bucket = i;
            break;
        }
    }
    FORCE_RENDER_BUCKET_CALLS[bucket].fetch_add(1, Ordering::Relaxed);
    FORCE_RENDER_BUCKET_TOTAL_US[bucket].fetch_add(duration_us, Ordering::Relaxed);
    LAST_DRAW_DONE_MS.store(now_ms(), Ordering::Release);
    UI_REDRAW_POSTED.store(false, Ordering::Release);
    if SLIDER_REDRAW_PENDING.swap(false, Ordering::AcqRel) {
        post_slider_force_render(false);
    } else if crate::video_atlas_sink::has_pending_frame()
        && crate::video_atlas_sink::pending_seq() != seq_start
    {
        post_video_frame_redraw_from_worker_inner();
    }
}

/// Returns the `0x82B7` timing snapshot accumulated since the previous call and resets it.
pub(crate) fn take_force_render_stats() -> ForceRenderStats {
    let mut bucket_calls = [0u64; 6];
    let mut bucket_total_us = [0u64; 6];
    for i in 0..6 {
        bucket_calls[i] = FORCE_RENDER_BUCKET_CALLS[i].swap(0, Ordering::AcqRel);
        bucket_total_us[i] = FORCE_RENDER_BUCKET_TOTAL_US[i].swap(0, Ordering::AcqRel);
    }
    ForceRenderStats {
        calls: FORCE_RENDER_CALLS.swap(0, Ordering::AcqRel),
        total_us: FORCE_RENDER_TOTAL_US.swap(0, Ordering::AcqRel),
        max_us: FORCE_RENDER_MAX_US.swap(0, Ordering::AcqRel),
        bucket_calls,
        bucket_total_us,
        own_posts: OWN_FORCE_RENDER_POSTS.swap(0, Ordering::AcqRel),
    }
}

/// Returns `true` when the main Discord window is known and minimized.
pub(crate) fn is_window_minimized() -> bool {
    let hwnd = SEARCH_SUBCLASS_HWND.load(Ordering::Acquire);
    let target = if hwnd != 0 {
        hwnd
    } else {
        crate::embedded::ui_accesskit::last_hwnd()
    };
    if target == 0 {
        return false;
    }
    unsafe { IsIconic(target as *mut std::ffi::c_void) != 0 }
}

/// Returns `true` when the main Discord window is minimized or not the foreground window.
pub(crate) fn is_window_unfocused() -> bool {
    let hwnd = SEARCH_SUBCLASS_HWND.load(Ordering::Acquire);
    let target = if hwnd != 0 {
        hwnd
    } else {
        crate::embedded::ui_accesskit::last_hwnd()
    };
    if target == 0 {
        return false;
    }
    unsafe {
        IsIconic(target as *mut std::ffi::c_void) != 0
            || (GetForegroundWindow() as usize) != target
    }
}

/// Returns `true` if background video should suspend according to `auto_pause_mode`
/// (`0` = never, `1` = minimized, `2` = unfocused or minimized).
pub(crate) fn should_suspend_video(auto_pause_mode: u8) -> bool {
    match auto_pause_mode {
        0 => false,
        2 => is_window_unfocused(),
        _ => is_window_minimized(),
    }
}

pub(crate) fn now_ms_pub() -> u64 {
    now_ms()
}

use crate::win32::{now_ms, RegisterClassExW, WinPoint, WinRect, WndClassExW};

const GWLP_WNDPROC: i32 = -4;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;
const WM_TIMER: u32 = 0x0113;
const WM_SIZE: u32 = 0x0005;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_CAPTURECHANGED: u32 = 0x0215;
const WM_ENTERSIZEMOVE: u32 = 0x0231;
const WM_EXITSIZEMOVE: u32 = 0x0232;
const WM_PV_VIDEO_REDRAW: u32 = 0x8056; // WM_APP + 0x56: thread-safe UI-thread redraw request
pub(crate) const WM_PV_UI_NOTIFY_REDRAW: u32 = 0x8057; // WM_APP + 0x57: cross-thread GPUI App::notify trampoline
const WM_PV_DCOMP_CREATE_CHILD: u32 = 0x8058; // WM_APP + 0x58: create DComp bottom child HWND on UI thread
const WM_PV_DCOMP_DESTROY_CHILD: u32 = 0x8059; // WM_APP + 0x59: destroy DComp child HWND on UI thread
const WM_PV_VIDEO_DIRECT_DRAW: u32 = 0x805A; // WM_APP + 0x5A: replay cached GPUI scene for a video frame
/// GPUI `gpui_platform_windows` (`sub_14F095000` @ `0x14f095bc5` in `2.0.102170`)
/// internal wake message (`33463` = `0x82B7`) that calls `sub_14F071FF0(..., a3 = 1)`
/// with `force_render = true`, bypassing `WM_PAINT`'s `v50[24]` / `dirty_views` skip.
const WM_GPUI_FORCE_RENDER_102170: u32 = 0x82B7;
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
    fn SendMessageW(hwnd: *mut std::ffi::c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn InvalidateRect(hwnd: *mut std::ffi::c_void, lp_rect: *const WinRect, erase: i32) -> i32;
        fn IsIconic(hwnd: *mut std::ffi::c_void) -> i32;
    fn IsWindow(hwnd: *mut std::ffi::c_void) -> i32;
    fn GetForegroundWindow() -> *mut std::ffi::c_void;
    fn SetCapture(hwnd: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    fn ReleaseCapture() -> i32;
    fn GetCursorPos(lp_point: *mut WinPoint) -> i32;
    fn DefWindowProcW(hwnd: *mut std::ffi::c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn CreateWindowExW(
        dw_ex_style: u32,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: u32,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: *mut std::ffi::c_void,
        h_menu: *mut std::ffi::c_void,
        h_instance: *mut std::ffi::c_void,
        lp_param: *mut std::ffi::c_void,
    ) -> *mut std::ffi::c_void;
    fn DestroyWindow(h_wnd: *mut std::ffi::c_void) -> i32;
    fn SetWindowPos(
        h_wnd: *mut std::ffi::c_void,
        h_wnd_insert_after: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        u_flags: u32,
    ) -> i32;
}



static DCOMP_CHILD_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
static DCOMP_CLASS_REG: AtomicBool = AtomicBool::new(false);

pub(crate) fn get_client_size(hwnd: usize) -> Option<(u32, u32)> {
    if hwnd == 0 {
        return None;
    }
    let mut rc = WinRect { left: 0, top: 0, right: 0, bottom: 0 };
    if unsafe { GetClientRect(hwnd as *mut std::ffi::c_void, &mut rc) } == 0 {
        return None;
    }
    let w = (rc.right - rc.left).max(1) as u32;
    let h = (rc.bottom - rc.top).max(1) as u32;
    Some((w, h))
}

pub(crate) fn create_dcomp_child_hwnd(parent: usize, w: u32, h: u32) -> isize {
    if parent == 0 || w == 0 || h == 0 {
        return 0;
    }
    unsafe { SendMessageW(parent as *mut std::ffi::c_void, WM_PV_DCOMP_CREATE_CHILD, w as usize, h as isize) }
}

pub(crate) fn destroy_dcomp_child_hwnd(parent: usize, child: isize) {
    if child == 0 {
        return;
    }
    if parent != 0 {
        unsafe { let _ = SendMessageW(parent as *mut std::ffi::c_void, WM_PV_DCOMP_DESTROY_CHILD, child as usize, 0); }
    }
}



static SB_DRAG_ANCHOR_TOP: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static SB_DRAG_ANCHOR_H: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(220);
static SLIDER_DRAG_KIND: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0); // 0=none, 1=studio, 2=rgb
static SLIDER_DRAG_IDX: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static SLIDER_DRAG_X0: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static SLIDER_DRAG_X1: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(100);
static SLIDER_DRAG_KNOB_HALF: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(7);
static TIMELINE_SCRUB_ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static TIMELINE_SCRUB_POS_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub(crate) fn active_slider_track_key() -> Option<u64> {
    let kind = SLIDER_DRAG_KIND.load(Ordering::Acquire);
    if kind == 0 {
        return None;
    }
    let idx = SLIDER_DRAG_IDX.load(Ordering::Acquire);
    match kind {
        1 => Some(KEY_THEME_STUDIO_TRACK_BASE + idx as u64),
        2 => Some(KEY_THEME_RGB_TRACK_BASE + idx as u64),
        3 => Some(KEY_THEME_RGB_EXTRA_TRACK_BASE + idx as u64),
        4 => Some(KEY_THEME_STUDIO_OBJ_TRACK_BASE + idx as u64),
        5 => Some(KEY_THEME_VIDEO_TIMELINE_TRACK),
        _ => None,
    }
}

pub(crate) fn timeline_scrub_preview() -> Option<u64> {
    if TIMELINE_SCRUB_ACTIVE.load(Ordering::Acquire) {
        Some(TIMELINE_SCRUB_POS_MS.load(Ordering::Acquire))
    } else {
        None
    }
}

/// Posts Escape to Discord's main HWND (no focus steal) to close the Settings overlay.
pub(super) fn post_escape_to_close_settings() {
    let hwnd = active_input_hwnd();
    if hwnd == 0 {
        return;
    }
    const WM_KEYDOWN: u32 = 0x0100;
    const WM_KEYUP: u32 = 0x0101;
    unsafe {
        let _ = PostMessageW(hwnd as isize, WM_KEYDOWN, VK_ESCAPE, 0);
        let _ = PostMessageW(hwnd as isize, WM_KEYUP, VK_ESCAPE, 0);
    }
}

pub(super) fn active_input_hwnd() -> usize {
    let hwnd = SEARCH_SUBCLASS_HWND.load(Ordering::Acquire);
    if hwnd != 0 {
        hwnd
    } else {
        crate::embedded::ui_accesskit::last_hwnd()
    }
}

fn accesskit_to_client_scale(
    hwnd: usize,
    nodes: &[crate::embedded::ui_accesskit::CachedNode],
) -> f64 {
    if hwnd == 0 {
        return 1.0;
    }
    let mut rc = WinRect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if unsafe { GetClientRect(hwnd as *mut std::ffi::c_void, &mut rc) } == 0 || rc.right <= 200 {
        return 1.0;
    }
    // Use the root window node (`role == 0x85`) width rather than `max_w` across
    // arbitrary child nodes (an overflowing row or clipped container must never
    // skew the coordinate scale!).
    let root_w = nodes
        .iter()
        .find(|n| n.role == 0x85)
        .and_then(|n| n.bounds)
        .map(|b| b.width())
        .filter(|&w| w > 200.0)
        .unwrap_or(0.0);
    if root_w <= 200.0 {
        return 1.0;
    }
    let ratio = (rc.right as f64) / root_w;
    if (ratio - 1.0).abs() <= 0.03 {
        1.0
    } else if (0.5..=4.0).contains(&ratio) {
        ratio
    } else {
        1.0
    }
}

fn slider_knob_half_for_kind(kind: u8, scale: f64) -> i32 {
    match kind {
        // `studio_slider_track` renders `knob_sz = 18.0` while `is_dragging` is true.
        1 | 4 | 5 => (9.0 * scale).round() as i32,
        _ => 0,
    }
}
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
    let mut header_b: Option<crate::embedded::ui_accesskit::NodeBounds> = None;
    let mut required_b: Option<crate::embedded::ui_accesskit::NodeBounds> = None;
    let mut collapse_b: Option<crate::embedded::ui_accesskit::NodeBounds> = None;
    let mut max_right = 0.0_f64;
    let mut min_left = f64::MAX;
    for n in &nodes {
        let Some(b) = n.bounds else { continue };
        let name = n.name.as_str();
        if b.x0 > 250.0 && b.width() > 160.0 {
            if b.x1 > max_right {
                max_right = b.x1;
            }
            if b.x0 < min_left {
                min_left = b.x0;
            }
        }
        if name == header_name && b.x0 > 250.0 {
            if header_b.map_or(true, |cur| b.width() > cur.width()) {
                header_b = Some(b);
            }
        } else if name == required_name && b.x0 > 250.0 {
            if required_b.map_or(true, |cur| b.width() > cur.width()) {
                required_b = Some(b);
            }
        } else if collapse_b.is_none() && name == collapse_name && b.x0 > 250.0 {
            collapse_b = Some(b);
        }
    }
    let x_ref = header_b.or(required_b)?;
    let left = if x_ref.width() > 200.0 {
        x_ref.x0.round() as i32
    } else if min_left < f64::MAX {
        min_left.min(x_ref.x0).round() as i32
    } else {
        x_ref.x0.round() as i32
    };
    let right = if x_ref.width() > 200.0 {
        x_ref.x1.round() as i32
    } else if max_right > x_ref.x0 + 200.0 {
        max_right.round() as i32
    } else {
        (x_ref.x0 + 700.0).round() as i32
    };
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

fn is_any_modal_open() -> bool {
    pv_core::get_top_modal().is_some()
        || crate::embedded::modal::is_media_library_modal_open()
        || crate::embedded::modal::is_perf_warn_modal_open()
        || crate::embedded::modal::is_studio_close_modal_open()
        || crate::embedded::modal::is_timestamp_modal_open()
        || crate::embedded::view_raw_ui::is_open()
}

fn is_on_plugins_grid() -> bool {
    if SELECTION.current() != Some(VencordPage::Plugins)
        || current_plugins_subview() != PluginsSubView::Grid
        || SELECTED_PLUGIN.lock().ok().and_then(|g| *g).is_some()
    {
        return false;
    }
    // Verify the Plugins settings page is actually visible in the live
    // AccessKit tree so closing Settings never leaves `WM_MOUSEWHEEL` eating
    // chat-list scroll events. Use the same markers that `plugins_list_geometry`
    // uses (localized heading / collapse / required label) rather than relying
    // solely on `author_id` (AccessKit doesn't expose GPUI element IDs).
    let nodes = crate::embedded::ui_accesskit::cached_nodes();
    if nodes.is_empty() {
        return false;
    }
    let has_chat = nodes
        .iter()
        .any(|n| n.author_id == "chat-composer" || n.author_id.starts_with("chat-messages-"));
    if has_chat {
        // Discord keeps channel `chat-composer` / `chat-messages-*` nodes reachable
        // in the live AccessKit tree behind the Settings overlay (especially after
        // opening or right-clicking in a channel). Only reject when Settings/Plugins
        // markers are absent so closing Settings still hands wheel scroll back to chat.
        let header_name = crate::embedded::i18n::tr_page_label(
            crate::embedded::selection::VencordPage::Plugins.number(),
        );
        let required_name = crate::embedded::i18n::tr_required_plugins();
        let collapse_name = crate::embedded::i18n::tr_collapse_plugins();
        let settings_heading = crate::embedded::i18n::tr_vencord_settings_heading();
        let has_heading = nodes
            .iter()
            .any(|n| n.name == header_name && n.bounds.is_some_and(|b| b.x0 > 250.0));
        let has_required = nodes
            .iter()
            .any(|n| n.name == required_name && n.bounds.is_some_and(|b| b.x0 > 250.0));
        let has_collapse = nodes
            .iter()
            .any(|n| n.name == collapse_name && n.bounds.is_some_and(|b| b.x0 > 250.0));
        let has_settings_heading = nodes.iter().any(|n| n.name == settings_heading);
        let settings_plugins_visible = has_settings_heading
            || (has_required && has_collapse)
            || (has_heading && has_required);
        if !settings_plugins_visible {
            return false;
        }
    }
    plugins_list_geometry().is_some()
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

fn is_on_themes_slider_page() -> bool {
    let Some(page) = SELECTION.current() else {
        return false;
    };
    if !matches!(page, VencordPage::Themes | VencordPage::ThemeStudio) {
        return false;
    }
    // Verify the Theme / Studio settings page is actually visible in the current
    // AccessKit tree: when the user closes Settings and returns to Discord's main
    // window (chat/VC), `SELECTION` remains `Some(ThemeStudio)`! Without this check,
    // `WM_LBUTTONDOWN` anywhere inside the main Discord window could accidentally
    // match stale slider coordinates, call `SetCapture(hwnd)`, and swallow clicks!
    let nodes = crate::embedded::ui_accesskit::cached_nodes();
    if nodes.is_empty() {
        return false;
    }
    nodes.iter().any(|n| {
        n.author_id.contains("pv_studio_")
            || n.author_id.contains("pv_rgb_")
            || n.name == crate::embedded::i18n::tr_studio_controls_title()
            || n.name == crate::embedded::i18n::tr_studio_obj_global()
            || n.name == crate::embedded::i18n::tr_studio_video_timeline()
    })
}

fn is_slider_value_text(kind: u8, name: &str) -> bool {
    if kind == 1 || kind == 4 {
        name.ends_with("px")
            || name.ends_with('%')
            || name == crate::embedded::i18n::tr_studio_obj_auto()
    } else if kind == 2 || kind == 3 {
        !name.is_empty() && name.len() <= 3 && name.bytes().all(|b| b.is_ascii_digit())
    } else {
        false
    }
}

fn hit_test_slider_track(x_client: i32, y_client: i32) -> Option<(u8, usize, i32, i32)> {
    hit_test_slider_track_mode(x_client, y_client, true)
}

fn settings_viewport_y_range(
    hwnd: usize,
    nodes: &[crate::embedded::ui_accesskit::CachedNode],
    scale: f64,
) -> (i32, i32) {
    let min_y = (100.0 * scale).round() as i32;
    let mut rc = WinRect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let client_bottom = if hwnd != 0
        && unsafe { GetClientRect(hwnd as *mut std::ffi::c_void, &mut rc) } != 0
        && rc.bottom > 160
    {
        rc.bottom
    } else {
        i32::MAX
    };
    let footer_y0 = nodes
        .iter()
        .filter_map(|n| {
            let b = n.bounds?;
            if b.x0 >= 300.0
                && b.y0 > 400.0
                && n.name.starts_with("PhoenixVencord ")
                && n.name.contains("Build #")
            {
                Some(b.y0)
            } else {
                None
            }
        })
        .min_by(|a, b| a.total_cmp(b));
    let max_y = if let Some(fy0) = footer_y0 {
        ((fy0 - 14.0) * scale).round() as i32
    } else if client_bottom < i32::MAX {
        client_bottom - (56.0 * scale).round() as i32
    } else {
        i32::MAX
    };
    let max_y = if client_bottom < i32::MAX {
        max_y.min(client_bottom - (40.0 * scale).round() as i32)
    } else {
        max_y
    };
    (min_y, max_y)
}

fn is_point_inside_settings_viewport(
    hwnd: usize,
    nodes: &[crate::embedded::ui_accesskit::CachedNode],
    scale: f64,
    x_client: i32,
    y_client: i32,
) -> bool {
    if hwnd == 0 {
        return true;
    }
    let mut rc = WinRect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if unsafe { GetClientRect(hwnd as *mut std::ffi::c_void, &mut rc) } == 0 || rc.right <= 200 {
        return true;
    }
    // Reject clicks in window titlebar / bottom footer / far-left server+nav sidebar.
    let min_x = (300.0 * scale).round() as i32;
    let (min_y, max_y) = settings_viewport_y_range(hwnd, nodes, scale);
    if x_client < min_x || x_client > rc.right - 20 || y_client < min_y || y_client > max_y {
        return false;
    }
    true
}

/// Resolves `(track_left_px, track_right_px)` from a slider row's AccessKit label
/// and matching value text node using exact `themes.rs` layout widths/gaps.
fn resolve_track_bounds_from_label(
    nodes: &[crate::embedded::ui_accesskit::CachedNode],
    kind: u8,
    lx0: f64,
    ly0: f64,
    lx1: f64,
    ly1: f64,
    scale: f64,
) -> Option<(i32, i32)> {
    let cy = (ly0 + ly1) * 0.5;
    // Layout math from `themes.rs`:
    // - kind 1 (`studio_stepper_row`): label(192) + gap(8) + dec(24) + gap(8) = +232
    // - kind 4 (`build_obj_slider_row`): label(165) + gap(8) + dec(24) + gap(8) = +205
    // - kind 2/3 (`rgb_slider_row_with_keys`): label(16) + gap(8) + dec(24) + gap(8) = +56
    // - kind 5 (`vfx_timeline_row`): label_x1 + gap(8)
    let track_left_dip = match kind {
        1 => lx0 + 232.0,
        4 => lx0 + 205.0,
        5 => lx1 + 8.0,
        2 | 3 => lx0 + 56.0,
        _ => return None,
    };
    let min_val_x0 = match kind {
        1 => lx0 + 280.0,
        4 => lx0 + 260.0,
        _ => lx0 + 120.0,
    };
    let mut track_right_dip = track_left_dip + 160.0;
    let mut found_val = false;
    let mut best_val: Option<(f64, f64, f64)> = None;
    for n in nodes {
        let Some(vb) = n.bounds else { continue };
        let vname = n.name.as_str();
        if vname.is_empty() {
            continue;
        }
        let vcy = (vb.y0 + vb.y1) * 0.5;
        if kind == 5 {
            if (vcy - cy).abs() <= 14.0
                && vb.x0 > lx1 + 30.0
                && vb.width() <= 140.0
                && vname.contains('/')
            {
                track_right_dip = vb.x0 - 8.0;
                found_val = true;
                break;
            }
        } else if (vcy - cy).abs() <= 10.0
            && vb.x0 > min_val_x0
            && vb.width() <= 72.0
            && is_slider_value_text(kind, vname)
        {
            let vdy = (vcy - cy).abs();
            let vc = (vb.x0 + vb.x1) * 0.5;
            let right_cand = if kind == 1 || kind == 4 {
                // `val_box`(46/2=23) + gap(8) + `inc_btn`(24) + gap(8) = 63
                vc - 63.0
            } else {
                // `val_box`(32/2=16) + gap(8) + `inc_btn`(24) + gap(8) = 56
                vc - 56.0
            };
            let better = match best_val {
                None => true,
                Some((b_dy, b_x0, _)) => {
                    vdy + 2.0 < b_dy || ((vdy - b_dy).abs() <= 2.0 && vb.x0 > b_x0)
                }
            };
            if better {
                best_val = Some((vdy, vb.x0, right_cand));
            }
        }
    }
    if let Some((_, _, r_dip)) = best_val {
        track_right_dip = r_dip;
        found_val = true;
    }
    if !found_val {
        return None;
    }
    let track_left = (track_left_dip * scale).round() as i32;
    let track_right = (track_right_dip * scale).round() as i32;
    if track_right > track_left + 40 {
        Some((track_left, track_right))
    } else {
        None
    }
}

fn hit_test_slider_track_mode(
    x_client: i32,
    y_client: i32,
    allow_label_fallback: bool,
) -> Option<(u8, usize, i32, i32)> {
    if !is_on_themes_slider_page() {
        return None;
    }
    let hwnd = active_input_hwnd();
    let nodes = crate::embedded::ui_accesskit::cached_nodes();
    let scale = accesskit_to_client_scale(hwnd, &nodes);
    if !is_point_inside_settings_viewport(hwnd, &nodes, scale, x_client, y_client) {
        return None;
    }
    for n in &nodes {
        let Some(b) = n.bounds else { continue };
        let w = b.width();
        let h = b.height();
        // Slider track bounds: horizontal track (>= 60px wide, <= 34px tall)
        if w < 60.0 || h > 36.0 {
            continue;
        }
        let x0 = (b.x0 * scale).round() as i32;
        let x1 = (b.x1 * scale).round() as i32;
        let y0 = (b.y0 * scale).round() as i32;
        let y1 = (b.y1 * scale).round() as i32;
        if x_client < x0 || x_client > x1 || y_client < y0 || y_client > y1 {
            continue;
        }
        if !is_point_inside_settings_viewport(hwnd, &nodes, scale, x0, y0)
            || !is_point_inside_settings_viewport(hwnd, &nodes, scale, x1, y1)
        {
            continue;
        }
        for cand in [n.author_id.as_str(), n.name.as_str()] {
            if let Some(rest) = cand.strip_prefix("pv_") {
                if let Some((key_str, prefix)) = rest.split_once('_') {
                    if let Ok(key) = key_str.parse::<u64>() {
                        if prefix == "pv_studio_track"
                            && (KEY_THEME_STUDIO_TRACK_BASE
                                ..KEY_THEME_STUDIO_TRACK_BASE + STUDIO_PARAM_COUNT as u64)
                                .contains(&key)
                        {
                            return Some((1, (key - KEY_THEME_STUDIO_TRACK_BASE) as usize, x0, x1));
                        }
                        if prefix == "pv_rgb_track"
                            && (KEY_THEME_RGB_TRACK_BASE..KEY_THEME_RGB_TRACK_BASE + 3).contains(&key)
                        {
                            return Some((2, (key - KEY_THEME_RGB_TRACK_BASE) as usize, x0, x1));
                        }
                        if prefix == "pv_rgb_track"
                            && (KEY_THEME_RGB_EXTRA_TRACK_BASE..KEY_THEME_RGB_EXTRA_TRACK_BASE + 3)
                                .contains(&key)
                        {
                            return Some((
                                3,
                                (key - KEY_THEME_RGB_EXTRA_TRACK_BASE) as usize,
                                x0,
                                x1,
                            ));
                        }
                        if prefix == "pv_studio_obj_track"
                            && (KEY_THEME_STUDIO_OBJ_TRACK_BASE..KEY_THEME_STUDIO_OBJ_TRACK_BASE + 4)
                                .contains(&key)
                        {
                            return Some((
                                4,
                                (key - KEY_THEME_STUDIO_OBJ_TRACK_BASE) as usize,
                                x0,
                                x1,
                            ));
                        }
                        if prefix == "pv_video_timeline_track"
                            && key == KEY_THEME_VIDEO_TIMELINE_TRACK
                        {
                            return Some((5, 0, x0, x1));
                        }
                    }
                }
            }
        }
    }
    if !allow_label_fallback {
        return None;
    }
    // Fallback: locate Studio/RGB slider tracks from their AccessKit label & value text bounds.
    let mut labels: Vec<(u8, usize, f64, f64, f64, f64)> = Vec::new();
    for n in &nodes {
        let Some(b) = n.bounds else { continue };
        let name = n.name.as_str();
        if b.x0 < 220.0 || name.is_empty() {
            continue;
        }
        if name == crate::embedded::i18n::tr_studio_video_timeline() {
            labels.push((5, 0, b.x0, b.y0, b.x1, b.y1));
            continue;
        }
        let is_studio = SELECTION.current() == Some(VencordPage::ThemeStudio);
        if is_studio {
            let target_raw = STUDIO_OBJECT_TARGET.load(Ordering::Acquire);
            if target_raw == 255 {
                for idx in 0..STUDIO_PARAM_COUNT {
                    if name == crate::embedded::i18n::tr_studio_param(idx) {
                        labels.push((1, idx, b.x0, b.y0, b.x1, b.y1));
                        break;
                    }
                }
            } else {
                let obj_labels = [
                    (0usize, crate::embedded::i18n::tr_studio_obj_opacity()),
                    (1, crate::embedded::i18n::tr_studio_obj_border_opacity()),
                    (2, crate::embedded::i18n::tr_studio_obj_accent_opacity()),
                    (3, crate::embedded::i18n::tr_studio_obj_text_opacity()),
                ];
                for (oi, lbl) in obj_labels {
                    if name == lbl {
                        labels.push((4, oi, b.x0, b.y0, b.x1, b.y1));
                        break;
                    }
                }
            }
        }
        // Always support R/G/B sliders on both Themes (kind=2) and ThemeStudio (kind=3).
        let ch = match name {
            "R" => Some(0usize),
            "G" => Some(1usize),
            "B" => Some(2usize),
            _ => None,
        };
        if let Some(c) = ch {
            if b.width() <= 24.0 {
                labels.push((if is_studio { 3 } else { 2 }, c, b.x0, b.y0, b.x1, b.y1));
            }
        }
    }
    let mut best: Option<(i32, u8, usize, i32, i32)> = None;
    let max_dy = (10.0 * scale).round() as i32;
    let (vp_min_y, vp_max_y) = settings_viewport_y_range(hwnd, &nodes, scale);
    for (kind, idx, lx0, ly0, lx1, ly1) in labels {
        let cy = (ly0 + ly1) * 0.5;
        let dy = (y_client as f64 - cy * scale).abs().round() as i32;
        if dy > max_dy {
            continue;
        }
        // Require the label itself to sit inside the visible settings viewport so
        // offscreen/scrolled or clipped labels can never hijack clicks in blank space.
        let label_cy_px = (cy * scale).round() as i32;
        if label_cy_px < vp_min_y || label_cy_px > vp_max_y {
            continue;
        }
        let Some((track_left, track_right)) =
            resolve_track_bounds_from_label(&nodes, kind, lx0, ly0, lx1, ly1, scale)
        else {
            continue;
        };
        if x_client >= track_left && x_client <= track_right {
            if best.map_or(true, |(best_dy, ..)| dy < best_dy) {
                best = Some((dy, kind, idx, track_left, track_right));
            }
        }
    }
    best.map(|(_, kind, idx, x0, x1)| (kind, idx, x0, x1))
}

fn slider_drag_fraction(x_client: i32, x0: i32, x1: i32, knob_half: i32) -> f32 {
    let kh = if x1 - x0 > knob_half * 2 + 6 {
        knob_half
    } else {
        0
    };
    let eff_x0 = x0 + kh;
    let eff_x1 = x1 - kh;
    let span = (eff_x1 - eff_x0).max(1) as f32;
    ((x_client - eff_x0) as f32 / span).clamp(0.0, 1.0)
}

fn post_slider_force_render(immediate: bool) {
    if crate::build::current().build != crate::build::PhoenixBuild::V2_0_102170 {
        return;
    }
    let target = active_input_hwnd();
    if target == 0 {
        return;
    }
    let now = now_ms();
    let prev_ms = UI_REDRAW_POSTED_MS.load(Ordering::Acquire);
    if !immediate {
        if now.saturating_sub(prev_ms) < 16 {
            SLIDER_REDRAW_PENDING.store(true, Ordering::Release);
            return;
        }
        if UI_REDRAW_POSTED
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            SLIDER_REDRAW_PENDING.store(true, Ordering::Release);
            return;
        }
    } else {
        SLIDER_REDRAW_PENDING.store(false, Ordering::Release);
        UI_REDRAW_POSTED.store(true, Ordering::Release);
    }
    UI_REDRAW_POSTED_MS.store(now, Ordering::Release);
    unsafe {
        if IsIconic(target as *mut std::ffi::c_void) != 0
            || PostMessageW(target as isize, WM_GPUI_FORCE_RENDER_102170, 0, 0) == 0
        {
            UI_REDRAW_POSTED.store(false, Ordering::Release);
        }
    }
}

fn apply_slider_drag_x(x_client: i32) {
    let kind = SLIDER_DRAG_KIND.load(Ordering::Acquire);
    let idx = SLIDER_DRAG_IDX.load(Ordering::Acquire);
    let x0 = SLIDER_DRAG_X0.load(Ordering::Acquire);
    let x1 = SLIDER_DRAG_X1.load(Ordering::Acquire);
    let kh = SLIDER_DRAG_KNOB_HALF.load(Ordering::Acquire);
    let frac = slider_drag_fraction(x_client, x0, x1, kh);
    if kind == 1 {
        let min_v = StudioDraft::min_for(idx) as f32;
        let max_v = StudioDraft::max_for(idx) as f32;
        let val = (min_v + frac * (max_v - min_v)).round().clamp(min_v, max_v) as u8;
        let mut changed = false;
        if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
            if let Some(f) = d.field_mut(idx) {
                if *f != val {
                    *f = val;
                    changed = true;
                }
            }
            if changed {
                d.mark_edited(idx);
            }
        }
        if changed {
            schedule_studio_live_apply();
            notify_redraw();
            post_slider_force_render(false);
        }
    } else if kind == 2 {
        let val = (frac * 255.0).round().clamp(0.0, 255.0) as u8;
        click_dispatch::set_theme_target_channel(idx, val);
        notify_redraw();
        post_slider_force_render(false);
    } else if kind == 3 {
        let val = (frac * 255.0).round().clamp(0.0, 255.0) as u8;
        click_dispatch::set_extra_picker_channel(idx, val);
        notify_redraw();
        post_slider_force_render(false);
    } else if kind == 4 {
        if !click_dispatch::require_studio_project() {
            return;
        }
        let val = (frac * 100.0).round().clamp(0.0, 100.0) as u8;
        let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
            .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
        let mut changed = false;
        if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
            let ov = &mut d.panel_overrides[obj_idx];
            let slot = match idx {
                0 => &mut ov.opacity_pct,
                1 => &mut ov.border_alpha_pct,
                2 => &mut ov.accent_alpha_pct,
                _ => &mut ov.text_alpha_pct,
            };
            if *slot != Some(val) {
                *slot = Some(val);
                changed = true;
            }
        }
        if changed {
            schedule_studio_live_apply();
            notify_redraw();
            post_slider_force_render(false);
        }
    } else if kind == 5 {
        let (_pos_ms, dur_ms) = crate::video_backdrop::playback_timeline();
        if dur_ms > 0 {
            let target_ms = (((frac as f64) * (dur_ms as f64)).round() as u64).min(dur_ms);
            TIMELINE_SCRUB_POS_MS.store(target_ms, Ordering::Release);
            notify_redraw();
            post_slider_force_render(false);
        }
    }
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

fn append_theme_hex_char(ch: char) {
    if let Ok(mut q) = THEME_HEX_INPUT.lock() {
        if q.len() < 9 && (ch.is_ascii_hexdigit() || (ch == '#' && q.is_empty())) {
            q.push(ch);
        }
    }
}

fn paste_into_theme_hex(clip: &str) {
    if let Ok(mut q) = THEME_HEX_INPUT.lock() {
        q.clear();
        for ch in clip.trim().chars() {
            if q.len() < 9 && (ch.is_ascii_hexdigit() || (ch == '#' && q.is_empty())) {
                q.push(ch);
            }
        }
    }
}

fn append_studio_rename_char(ch: char) {
    if !ch.is_control() {
        if let Ok(mut q) = STUDIO_RENAME_INPUT.lock() {
            if q.chars().count() < 48 {
                q.push(ch);
            }
        }
    }
}

fn paste_into_studio_rename(clip: &str) {
    if let Ok(mut q) = STUDIO_RENAME_INPUT.lock() {
        for ch in clip.trim().chars() {
            if !ch.is_control() && q.chars().count() < 48 {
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
    THEME_HEX_INPUT_FOCUSED.store(false, Ordering::Release);
    STUDIO_RENAME_FOCUSED.store(false, Ordering::Release);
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
        crate::embedded::sync_plugin_ui_config(meta.id, &host.config);
    }
    if plugin.setting_restart_needed(def.key) {
        RESTART_REQUIRED.store(true, Ordering::Release);
    }
    save_config_to_env();
}

unsafe extern "system" fn dcomp_child_wnd_proc(
    hwnd: *mut std::ffi::c_void,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    const WM_ERASEBKGND: u32 = 0x0014;
    const WM_NCHITTEST: u32 = 0x0084;
    match msg {
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => -1, // HTTRANSPARENT
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn search_wnd_proc(
    hwnd: *mut std::ffi::c_void,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    let orig = SEARCH_ORIG_WNDPROC.load(Ordering::Acquire);
    if msg == WM_PV_DCOMP_CREATE_CHILD {
        let prev = DCOMP_CHILD_HWND.swap(0, Ordering::AcqRel);
        if prev != 0 {
            let _ = DestroyWindow(prev as *mut std::ffi::c_void);
        }
        let cls = crate::win32::wide_z("PvDcompVideoLayer");
        if !DCOMP_CLASS_REG.swap(true, Ordering::AcqRel) {
            let wc = WndClassExW {
                cb_size: std::mem::size_of::<WndClassExW>() as u32,
                style: 0,
                lpfn_wnd_proc: Some(dcomp_child_wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: std::ptr::null_mut(),
                h_icon: std::ptr::null_mut(),
                h_cursor: std::ptr::null_mut(),
                h_br_background: std::ptr::null_mut(),
                lpsz_menu_name: std::ptr::null(),
                lpsz_class_name: cls.as_ptr(),
                h_icon_sm: std::ptr::null_mut(),
            };
            let _ = RegisterClassExW(&wc);
        }
        let empty = crate::win32::wide_z("");
        let w = (wparam as i32).max(1);
        let h = (lparam as i32).max(1);
        const WS_CHILD: u32 = 0x4000_0000;
        const WS_VISIBLE: u32 = 0x1000_0000;
        const WS_DISABLED: u32 = 0x0800_0000;
        const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
        const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
        const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
        const WS_EX_NOPARENTNOTIFY: u32 = 0x0000_0004;
        const HWND_BOTTOM: isize = 1;
        const SWP_NOACTIVATE: u32 = 0x0010;
        let child = CreateWindowExW(
            WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_NOPARENTNOTIFY,
            cls.as_ptr(),
            empty.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_DISABLED | WS_CLIPSIBLINGS,
            0,
            0,
            w,
            h,
            hwnd,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        if !child.is_null() {
            let _ = SetWindowPos(child, HWND_BOTTOM, 0, 0, w, h, SWP_NOACTIVATE);
            DCOMP_CHILD_HWND.store(child as isize, Ordering::Release);
        }
        return child as isize;
    }
    if msg == WM_PV_DCOMP_DESTROY_CHILD {
        let target = wparam as *mut std::ffi::c_void;
        if !target.is_null() {
            if DCOMP_CHILD_HWND.load(Ordering::Acquire) == target as isize {
                DCOMP_CHILD_HWND.store(0, Ordering::Release);
            }
            let _ = DestroyWindow(target);
        }
        return 0;
    }
    if msg == WM_SIZE {
        crate::video_atlas_sink::invalidate_direct_scene();
        let child = DCOMP_CHILD_HWND.load(Ordering::Acquire);
        if child != 0 {
            let cw = ((lparam as usize) & 0xFFFF) as i32;
            let ch = (((lparam as usize) >> 16) & 0xFFFF) as i32;
            if cw > 0 && ch > 0 {
                const HWND_BOTTOM: isize = 1;
                const SWP_NOACTIVATE: u32 = 0x0010;
                let _ = SetWindowPos(child as *mut std::ffi::c_void, HWND_BOTTOM, 0, 0, cw, ch, SWP_NOACTIVATE);
            }
        }
    }
    if msg == WM_ENTERSIZEMOVE {
        IN_WINDOW_SIZE_MOVE.store(true, Ordering::Release);
    } else if msg == WM_EXITSIZEMOVE {
        IN_WINDOW_SIZE_MOVE.store(false, Ordering::Release);
        UI_REDRAW_POSTED.store(false, Ordering::Release);
        notify_redraw();
        post_ui_redraw_from_worker();
    }
    if msg == WM_GPUI_FORCE_RENDER_102170 {
        if IN_WINDOW_SIZE_MOVE.load(Ordering::Acquire) {
            UI_REDRAW_POSTED.store(false, Ordering::Release);
            return 0;
        }
        flush_due_studio_live_apply();
        let t0 = std::time::Instant::now();
        let seq_start = crate::video_atlas_sink::pending_seq();
        let ret = if orig != 0 {
            CallWindowProcW(orig, hwnd, msg, wparam, lparam)
        } else {
            0
        };
        notify_force_render_completed(t0.elapsed().as_micros() as u64, seq_start);
        return ret;
    }
    if msg == WM_PV_VIDEO_DIRECT_DRAW {
        UI_REDRAW_POSTED.store(false, Ordering::Release);
        LAST_DRAW_DONE_MS.store(now_ms(), Ordering::Release);
        let recent_input =
            now_ms().saturating_sub(LAST_USER_INPUT_MS.load(Ordering::Acquire)) < 180;
        let mut skip_reason = 0usize;
        let mut block_code = 0u8;
        if IsIconic(hwnd) != 0 {
            skip_reason = 1;
        } else if IN_WINDOW_SIZE_MOVE.load(Ordering::Acquire) {
            skip_reason = 2;
        } else if recent_input {
            skip_reason = 3;
        } else if studio_live_apply_pending() {
            skip_reason = 4;
        } else if crate::embedded::gpui::anim_frame_pending() {
            skip_reason = 5;
        } else if crate::build::current().build != crate::build::PhoenixBuild::V2_0_102170 {
            skip_reason = 6;
        } else {
            block_code = crate::video_atlas_sink::direct_draw_block_code();
            if block_code != 0 {
                skip_reason = 7;
            }
        }
        if skip_reason != 0 {
            VIDEO_POST_STATS[6].fetch_add(1, Ordering::Relaxed);
            VIDEO_SKIP_REASONS[skip_reason - 1].fetch_add(1, Ordering::Relaxed);
            if block_code != 0 {
                VIDEO_BLOCK_CODES[(block_code as usize).min(7)].fetch_add(1, Ordering::Relaxed);
            }
            // Block code 4 means a concurrent GPUI draw already consumed and
            // uploaded the pending frame; no extra `0x82B7` wake is needed.
            if block_code != 4 {
                post_ui_redraw_from_worker_inner(true);
            }
            return 0;
        }
        let seq_start = crate::video_atlas_sink::pending_seq();
        if crate::video_atlas_sink::try_direct_scene_draw() {
            VIDEO_POST_STATS[5].fetch_add(1, Ordering::Relaxed);
            if crate::video_atlas_sink::has_pending_frame()
                && crate::video_atlas_sink::pending_seq() != seq_start
            {
                post_video_frame_redraw_from_worker_inner();
            }
            return 0;
        }
        VIDEO_POST_STATS[7].fetch_add(1, Ordering::Relaxed);
        post_ui_redraw_from_worker_inner(true);
        return 0;
    }
    if matches!(
        msg,
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | 0x0205 /* WM_RBUTTONUP */ | WM_MOUSEWHEEL | WM_KEYDOWN | WM_CHAR
    ) || (msg == WM_MOUSEMOVE && (wparam & 0x0001) != 0)
    {
        LAST_USER_INPUT_MS.store(now_ms(), Ordering::Release);
    }
    if msg == WM_PV_UI_NOTIFY_REDRAW {
        crate::embedded::gpui::clear_ui_notify_posted();
        crate::embedded::gpui::notify_redraw();
        return 0;
    }
    if msg == WM_PV_VIDEO_REDRAW {
        if IsIconic(hwnd) == 0 && !IN_WINDOW_SIZE_MOVE.load(Ordering::Acquire) {
            static VIDEO_REDRAW_COUNT: std::sync::atomic::AtomicU64 =
                std::sync::atomic::AtomicU64::new(0);
            let n = VIDEO_REDRAW_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
            if n <= 3 || n % 300 == 0 {
                crate::abi_log(format!("[video-ui] WM_PV_VIDEO_REDRAW #{n} hwnd={hwnd:#?}"));
            }
            // Always post asynchronously: calling `orig` synchronously inside
            // `search_wnd_proc` can re-enter GPUI `RefCell` borrows and panic
            // with exit_code=0x65. On 2.0.102170, `0x82B7` (`sub_14F071FF0`)
            // already calls `ValidateRect`, so do not also call `InvalidateRect`.
            if crate::build::current().build == crate::build::PhoenixBuild::V2_0_102170 {
                let _ = PostMessageW(hwnd as isize, WM_GPUI_FORCE_RENDER_102170, 0, 0);
                return 0;
            } else if !crate::embedded::gpui::notify_root_only() {
                let _ = InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        UI_REDRAW_POSTED.store(false, Ordering::Release);
        return 0;
    }
    if msg == WM_TIMER && wparam == ANIM_TIMER_ID {
        if IN_WINDOW_SIZE_MOVE.load(Ordering::Acquire) {
            return 0;
        }
        flush_due_studio_live_apply();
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

    if msg == WM_RBUTTONDOWN {
        let x = (lparam as u16) as i16 as i32;
        let y = ((lparam >> 16) as u16) as i16 as i32;
        let nodes = crate::embedded::ui_accesskit::cached_nodes();
        let scale = accesskit_to_client_scale(hwnd as usize, &nodes);
        let mut hit_msg_id = 0u64;
        let mut best_area = f64::MAX;
        for n in &nodes {
            let Some(rest) = n.author_id.strip_prefix("chat-messages-") else {
                continue;
            };
            let Some((_, msg_str)) = rest.split_once('-') else {
                continue;
            };
            let Ok(mid) = msg_str.parse::<u64>() else {
                continue;
            };
            let Some(b) = n.bounds else { continue };
            let x0 = (b.x0 * scale).round() as i32;
            let y0 = (b.y0 * scale).round() as i32;
            let x1 = (b.x1 * scale).round() as i32;
            let y1 = (b.y1 * scale).round() as i32;
            if x >= x0 && x <= x1 && y >= y0 && y <= y1 {
                let area = b.width() * b.height();
                if area < best_area {
                    best_area = area;
                    hit_msg_id = mid;
                }
            }
        }
        crate::embedded::context_menu::reset_locked_message_menu();
        crate::embedded::message_logger_ui::set_right_clicked_message_id(hit_msg_id);
    }

    if msg == WM_LBUTTONDOWN {
        if SLIDER_DRAG_KIND.load(Ordering::Acquire) != 0
            || PLUGINS_SB_DRAGGING.load(Ordering::Acquire)
        {
            clear_active_drag_state();
        }
    }

    if msg == WM_LBUTTONDOWN && is_on_themes_slider_page() && !is_any_modal_open() {
        let x = (lparam as u16) as i16 as i32;
        let y = ((lparam >> 16) as u16) as i16 as i32;
        // GPUI does not expose `ElementId` (`pv_*_track`) through AccessKit's
        // `author_id`/`name`, so `WM_LBUTTONDOWN` must allow the strict label+value
        // bounds resolver (`allow_label_fallback = true`) in order for live dragging
        // to engage immediately on mouse-down instead of only jumping on release.
        // The fallback strictly requires `found_val`, `in_viewport`, and tight `y`/`x`
        // matching to the track strip so buttons and blank areas are never hijacked.
        if let Some((kind, idx, x0, x1)) = hit_test_slider_track_mode(x, y, true) {
            let nodes = crate::embedded::ui_accesskit::cached_nodes();
            let scale = accesskit_to_client_scale(hwnd as usize, &nodes);
            unfocus_text_inputs();
            SLIDER_DRAG_KIND.store(kind, Ordering::Release);
            SLIDER_DRAG_IDX.store(idx, Ordering::Release);
            SLIDER_DRAG_X0.store(x0, Ordering::Release);
            SLIDER_DRAG_X1.store(x1, Ordering::Release);
            SLIDER_DRAG_KNOB_HALF.store(slider_knob_half_for_kind(kind, scale), Ordering::Release);
            if kind == 5 {
                TIMELINE_SCRUB_ACTIVE.store(true, Ordering::Release);
                crate::video_audio::set_scrubbing(true);
            }
            let _ = SetCapture(hwnd);
            apply_slider_drag_x(x);
            return 0;
        }
    }

    if msg == WM_MOUSEMOVE && SLIDER_DRAG_KIND.load(Ordering::Acquire) != 0 {
        if (wparam & 0x0001) == 0 || !is_on_themes_slider_page() || is_any_modal_open() {
            clear_active_drag_state();
        } else {
            let x = (lparam as u16) as i16 as i32;
            apply_slider_drag_x(x);
            return 0;
        }
    }

    if (msg == WM_LBUTTONUP || msg == WM_CAPTURECHANGED || msg == WM_KILLFOCUS)
        && SLIDER_DRAG_KIND.load(Ordering::Acquire) != 0
    {
        if msg == WM_LBUTTONUP {
            let x = (lparam as u16) as i16 as i32;
            apply_slider_drag_x(x);
        }
        let prev_kind = SLIDER_DRAG_KIND.swap(0, Ordering::AcqRel);
        let was_timeline = prev_kind == 5;
        if was_timeline {
            let target_ms = TIMELINE_SCRUB_POS_MS.load(Ordering::Acquire);
            TIMELINE_SCRUB_ACTIVE.store(false, Ordering::Release);
            crate::video_backdrop::seek_to_ms(target_ms);
            crate::video_audio::set_scrubbing(false);
        } else if matches!(prev_kind, 1 | 3 | 4)
            && SELECTION.current() == Some(VencordPage::ThemeStudio)
        {
            super::flush_studio_live_apply_now();
        }
        if msg == WM_LBUTTONUP {
            let _ = ReleaseCapture();
            notify_redraw();
            post_slider_force_render(true);
            return 0;
        }
        notify_redraw();
        post_slider_force_render(true);
    }

    if msg == WM_LBUTTONDOWN
        && is_on_plugins_grid()
        && PLUGINS_SHOW_SCROLLBAR.load(Ordering::Acquire)
        && !is_any_modal_open()
    {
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
        if (wparam & 0x0001) == 0 || !is_on_plugins_grid() || is_any_modal_open() {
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

    if msg == WM_MOUSEMOVE && !is_any_modal_open() {
        let x = (lparam as u16) as i16 as i32;
        let y = ((lparam >> 16) as u16) as i16 as i32;
        crate::embedded::valid_user_ui::on_hover_unknown_mention_at(x, y);
    }

    if msg == WM_MOUSEWHEEL
        && is_on_plugins_grid()
        && PLUGINS_SHOW_SCROLLBAR.load(Ordering::Acquire)
        && !is_any_modal_open()
    {
        let mut pt = WinPoint {
            x: (lparam as u16) as i16 as i32,
            y: ((lparam >> 16) as u16) as i16 as i32,
        };
        if ScreenToClient(hwnd as isize, &mut pt) != 0 {
            let wheel_delta = ((wparam >> 16) as u16) as i16 as f32;
            let max_scroll = PLUGINS_EST_MAX_SCROLL_PX.load(Ordering::Acquire).max(1) as f32;
            let cur_ratio =
                (PLUGINS_SCROLL_RATIO_MILLI.load(Ordering::Acquire) as f32 / 1000.0).clamp(0.0, 1.0);
            // Only intercept the wheel when the cursor is actually over the
            // plugin list viewport so the outer Settings page and plugin list
            // scroll independently (use DPI scale matching `plugins_list_geometry`).
            let nodes = crate::embedded::ui_accesskit::cached_nodes();
            let scale = accesskit_to_client_scale(hwnd as usize, &nodes);
            let over_list = plugins_list_geometry()
                .map(|geo| {
                    let l = (geo.left as f64 * scale).round() as i32;
                    let t = (geo.top as f64 * scale).round() as i32;
                    let r = ((geo.right as f64 + 16.0) * scale).round() as i32;
                    let b = (geo.bottom as f64 * scale).round() as i32;
                    pt.x >= l && pt.x <= r && pt.y >= t && pt.y <= b
                })
                .unwrap_or(false);
            if over_list {
                let dy_px = -(wheel_delta / 120.0) * WHEEL_PX_PER_NOTCH;
                let next_ratio = (cur_ratio + dy_px / max_scroll).clamp(0.0, 1.0);
                if (next_ratio - cur_ratio).abs() > 0.0001 {
                    PLUGINS_SCROLL_RATIO_MILLI.store((next_ratio * 1000.0).round() as u32, Ordering::Release);
                    PLUGINS_SCROLL_SEGMENT.store(((next_ratio * 7.0).round() as u8).min(7), Ordering::Release);
                    notify_redraw();
                }
                // Always consume wheel events inside the plugin list so reaching
                // the top/bottom never drags the outer Settings page along.
                return 0;
            }
        }
    }

    let search_focused = PLUGIN_SEARCH_FOCUSED.load(Ordering::Acquire);
    let mcp_focused = MCP_PHRASE_FOCUSED.load(Ordering::Acquire);
    let scope_focused = MCP_SCOPE_INPUT_FOCUSED.load(Ordering::Acquire);
    let hex_focused = THEME_HEX_INPUT_FOCUSED.load(Ordering::Acquire);
    let rename_focused = STUDIO_RENAME_FOCUSED.load(Ordering::Acquire);
    let plugin_str_focused = current_focused_plugin_str_idx().is_some();
    if !search_focused
        && !mcp_focused
        && !scope_focused
        && !hex_focused
        && !rename_focused
        && !plugin_str_focused
    {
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
                if wparam == VK_RETURN && hex_focused {
                    click_dispatch::apply_theme_hex_input();
                } else if wparam == VK_RETURN && rename_focused {
                    click_dispatch::save_studio_project_rename();
                }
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
                    } else if hex_focused {
                        paste_into_theme_hex(&clip);
                    } else if rename_focused {
                        paste_into_studio_rename(&clip);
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
                } else if hex_focused {
                    if let Ok(mut q) = THEME_HEX_INPUT.lock() {
                        q.pop();
                    }
                } else if rename_focused {
                    if let Ok(mut q) = STUDIO_RENAME_INPUT.lock() {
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
            if hex_focused {
                if let Some(ch) = char::from_u32(code) {
                    append_theme_hex_char(ch);
                    notify_redraw();
                }
                return 0;
            }
            if !search_focused && !plugin_str_focused && !rename_focused {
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
                } else if rename_focused {
                    append_studio_rename_char(ch);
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

pub(super) fn post_ui_redraw_from_worker() {
    post_ui_redraw_from_worker_inner(false);
}

/// Requests a redraw caused solely by a newly decoded video frame. Prefers the
/// direct cached-scene replay (`sub_1519F1660`) on the UI thread and falls back
/// to GPUI's full `0x82B7` force render whenever the cache is invalid, resizing,
/// studio live-apply, or user input is active.
pub(super) fn post_video_frame_redraw_from_worker() {
    if IN_WINDOW_SIZE_MOVE.load(Ordering::Acquire) {
        return;
    }
    let now = now_ms();
    let last_input_ms = LAST_USER_INPUT_MS.load(Ordering::Acquire);
    if now.saturating_sub(last_input_ms) < 180 {
        VIDEO_POST_STATS[2].fetch_add(1, Ordering::Relaxed);
        return;
    }
    let hwnd = SEARCH_SUBCLASS_HWND.load(Ordering::Acquire);
    let hwnd_live = hwnd != 0 && unsafe { IsWindow(hwnd as *mut std::ffi::c_void) != 0 };
    let use_direct = hwnd_live
        && crate::build::current().build == crate::build::PhoenixBuild::V2_0_102170
        && !studio_live_apply_pending()
        && !crate::embedded::gpui::anim_frame_pending()
        && crate::video_atlas_sink::can_direct_draw()
        && unsafe { IsIconic(hwnd as *mut std::ffi::c_void) == 0 };
    if !use_direct {
        VIDEO_POST_STATS[1].fetch_add(1, Ordering::Relaxed);
        post_ui_redraw_from_worker_inner(false);
        return;
    }
    if UI_REDRAW_POSTED
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        if now.saturating_sub(UI_REDRAW_POSTED_MS.load(Ordering::Acquire)) < 250 {
            VIDEO_POST_STATS[3].fetch_add(1, Ordering::Relaxed);
            return;
        }
        // Recover from a lost completion callback instead of wedging forever.
        UI_REDRAW_POSTED.store(true, Ordering::Release);
    }
    UI_REDRAW_POSTED_MS.store(now, Ordering::Release);
    unsafe {
        if PostMessageW(hwnd as isize, WM_PV_VIDEO_DIRECT_DRAW, 0, 0) == 0 {
            UI_REDRAW_POSTED.store(false, Ordering::Release);
            VIDEO_POST_STATS[4].fetch_add(1, Ordering::Relaxed);
            post_ui_redraw_from_worker_inner(false);
        } else {
            VIDEO_POST_STATS[0].fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Like `post_video_frame_redraw_from_worker` but used after a render completes
/// (when `UI_REDRAW_POSTED` was already cleared) and with the input guard applied.
fn post_video_frame_redraw_from_worker_inner() {
    post_video_frame_redraw_from_worker();
}

fn post_ui_redraw_from_worker_inner(bypass_done_gap: bool) {
    if IN_WINDOW_SIZE_MOVE.load(Ordering::Acquire) {
        return;
    }
    let now = now_ms();
    let prev_ms = UI_REDRAW_POSTED_MS.load(Ordering::Acquire);
    let last_done_ms = LAST_DRAW_DONE_MS.load(Ordering::Acquire);
    let last_input_ms = LAST_USER_INPUT_MS.load(Ordering::Acquire);
    // Give active user input (clicks, popout opens, wheel scrolling, typing) a clean
    // 180ms UI-thread window so `0x82B7` force-renders never interrupt GPUI hitboxes
    // or popout/VC menu state between mouse-down, mouse-up, and popout mount.
    if now.saturating_sub(last_input_ms) < 180 {
        return;
    }
    let _ = (bypass_done_gap, last_done_ms);
    if UI_REDRAW_POSTED
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        // Backpressure: keep at most one `0x82B7` render in flight until
        // `DirectXRenderer::draw` calls `notify_draw_completed()`, with a
        // 250ms safety timeout so hidden/minimized windows never wedge.
        if now.saturating_sub(prev_ms) < 250 {
            return;
        }
    }
    UI_REDRAW_POSTED_MS.store(now, Ordering::Release);
    let hwnd = SEARCH_SUBCLASS_HWND.load(Ordering::Acquire);
    let hwnd_live = hwnd != 0 && unsafe { IsWindow(hwnd as *mut std::ffi::c_void) != 0 };
    let target = if hwnd_live {
        hwnd
    } else {
        let ak = crate::embedded::ui_accesskit::last_hwnd();
        if ak != 0 && unsafe { IsWindow(ak as *mut std::ffi::c_void) != 0 } {
            ak
        } else {
            crate::d3d11_video::find_self_main_hwnd()
        }
    };
    if target == 0 {
        UI_REDRAW_POSTED.store(false, Ordering::Release);
        return;
    }
    unsafe {
        let h = target as *mut std::ffi::c_void;
        if IsIconic(h) != 0 {
            UI_REDRAW_POSTED.store(false, Ordering::Release);
            return;
        }
        if crate::build::current().build == crate::build::PhoenixBuild::V2_0_102170 {
            // Post `0x82B7` asynchronously directly to the window queue:
            // no redundant `InvalidateRect`, no synchronous wndproc re-entry.
            if PostMessageW(target as isize, WM_GPUI_FORCE_RENDER_102170, 0, 0) == 0 {
                UI_REDRAW_POSTED.store(false, Ordering::Release);
                VIDEO_POST_STATS[4].fetch_add(1, Ordering::Relaxed);
            } else {
                OWN_FORCE_RENDER_POSTS.fetch_add(1, Ordering::Relaxed);
            }
        } else if hwnd_live {
            if PostMessageW(hwnd as isize, WM_PV_VIDEO_REDRAW, 0, 0) == 0 {
                UI_REDRAW_POSTED.store(false, Ordering::Release);
            }
        } else {
            let _ = InvalidateRect(h, std::ptr::null(), 0);
            UI_REDRAW_POSTED.store(false, Ordering::Release);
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

pub(crate) fn has_search_wndproc_installed() -> bool {
    SEARCH_SUBCLASS_HWND.load(Ordering::Acquire) != 0
}

pub(crate) fn current_hwnd() -> isize {
    SEARCH_SUBCLASS_HWND.load(Ordering::Acquire) as isize
}

pub(crate) fn ensure_search_wndproc_installed() -> usize {
    unsafe {
        let mut hwnd = GetActiveWindow();
        if hwnd.is_null() {
            let last = crate::embedded::ui_accesskit::last_hwnd();
            if last != 0 {
                hwnd = last as *mut std::ffi::c_void;
            }
        }
        if hwnd.is_null() {
            // Isolated test clients run with `PV_NO_ACTIVATE=1` and never become
            // the active window, so `GetActiveWindow()` can stay NULL. Fall back
            // to enumerating our own visible top-level window.
            let own = crate::d3d11_video::find_self_main_hwnd();
            if own != 0 {
                hwnd = own as *mut std::ffi::c_void;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::embedded::ui_accesskit::{CachedNode, NodeBounds};

    fn make_node(name: &str, x0: f64, y0: f64, x1: f64, y1: f64) -> CachedNode {
        CachedNode {
            name: name.to_string(),
            bounds: Some(NodeBounds { x0, y0, x1, y1 }),
            ..Default::default()
        }
    }

    #[test]
    fn slider_drag_fraction_accounts_for_knob_half_and_clamps_overshoot() {
        // Studio slider track [581, 1058] with knob_half = 9 => effective [590, 1049]
        assert_eq!(slider_drag_fraction(590, 581, 1058, 9), 0.0);
        assert_eq!(slider_drag_fraction(500, 581, 1058, 9), 0.0);
        assert_eq!(slider_drag_fraction(-200, 581, 1058, 9), 0.0);
        assert_eq!(slider_drag_fraction(1049, 581, 1058, 9), 1.0);
        assert_eq!(slider_drag_fraction(1400, 581, 1058, 9), 1.0);
        let mid = slider_drag_fraction(819, 581, 1058, 9);
        assert!((mid - 0.5).abs() < 0.005, "mid={mid}");
        // RGB discrete bar [456, 1040] with knob_half = 0
        assert_eq!(slider_drag_fraction(456, 456, 1040, 0), 0.0);
        assert_eq!(slider_drag_fraction(1040, 456, 1040, 0), 1.0);
    }

    #[test]
    fn resolve_track_bounds_from_label_matches_studio_and_rgb_layouts() {
        let nodes = vec![
            make_node("背景模糊強度 (px)", 349.0, 355.0, 447.0, 375.0),
            make_node("4px", 1112.0, 355.0, 1130.0, 375.0),
            make_node("R", 360.0, 620.0, 370.0, 636.0),
            make_node("128", 1100.0, 620.0, 1124.0, 636.0),
        ];
        // kind 1: lx0(349) + 232 = 581; vc(1121) - 63 = 1058
        assert_eq!(
            resolve_track_bounds_from_label(&nodes, 1, 349.0, 355.0, 447.0, 375.0, 1.0),
            Some((581, 1058))
        );
        // kind 2: lx0(360) + 56 = 416; vc(1112) - 56 = 1056
        assert_eq!(
            resolve_track_bounds_from_label(&nodes, 2, 360.0, 620.0, 370.0, 636.0, 1.0),
            Some((416, 1056))
        );
        // 1.5x DPI scale
        assert_eq!(
            resolve_track_bounds_from_label(&nodes, 1, 349.0, 355.0, 447.0, 375.0, 1.5),
            Some((872, 1587))
        );
        assert_eq!(slider_knob_half_for_kind(1, 1.0), 9);
        assert_eq!(slider_knob_half_for_kind(2, 1.0), 0);
        assert_eq!(slider_knob_half_for_kind(5, 1.5), 14);
    }
}
