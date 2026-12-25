//! Collapse animation easing and rail-thumb tracking for the sidebar.

use super::*;

pub(super) struct AnimState {
    target: bool,
    start_ms: u64,
    from_h: f32,
    from_o: f32,
    cur_h: f32,
    cur_o: f32,
}

impl AnimState {
    pub(super) const fn zero() -> Self {
        Self {
            target: false,
            start_ms: 0,
            from_h: 0.0,
            from_o: 0.0,
            cur_h: 0.0,
            cur_o: 0.0,
        }
    }
}

/// Animates the left-rail thumb `(top_px, animating)` using Discord's native
/// spring parameters from `xmmword_1572F0190` (`stiffness=300.0, damping=20.0,
/// precision=0.1` in `sub_14964DFCD` -> `sub_14B1B87A0`).
pub(super) fn rail_thumb_top_and_step(
    cat: SidebarCategory,
    active_idx: Option<usize>,
    row_step: f32,
) -> (Option<f32>, bool) {
    let lock = match cat {
        SidebarCategory::Appearance => &RAIL_APPEARANCE_ANIM,
        SidebarCategory::Other => &RAIL_OTHER_ANIM,
    };
    rail_thumb_step_state(lock, active_idx, row_step)
}

pub(super) fn rail_thumb_step_state(
    lock: &Mutex<RailThumbState>,
    active_idx: Option<usize>,
    row_step: f32,
) -> (Option<f32>, bool) {
    let Ok(mut st) = lock.lock() else {
        return (active_idx.map(|i| (i as f32) * row_step), false);
    };
    let Some(idx) = active_idx else {
        st.initialized = false;
        st.animating = false;
        st.last_ms = 0;
        return (None, false);
    };
    let target = (idx as f32) * row_step;
    let now = now_ms();
    if !st.initialized {
        st.initialized = true;
        st.target = target;
        st.pos = target;
        st.vel = 0.0;
        st.last_ms = now;
        st.animating = false;
        return (Some(target), false);
    }
    if (st.target - target).abs() > 0.01 {
        st.target = target;
        st.animating = true;
        if st.last_ms == 0 {
            st.last_ms = now;
        }
    }
    if !st.animating {
        st.pos = target;
        st.vel = 0.0;
        st.last_ms = now;
        return (Some(target), false);
    }
    let dt = ((now.saturating_sub(st.last_ms)) as f32 / 1000.0).clamp(0.001, 0.05);
    st.last_ms = now;
    // Semi-implicit Euler integration of Discord's spring (k=300, c=20, threshold=0.1).
    let steps = ((dt / 0.004).ceil() as usize).clamp(1, 16);
    let sub_dt = dt / (steps as f32);
    for _ in 0..steps {
        let acc = 300.0 * (st.target - st.pos) - 20.0 * st.vel;
        st.vel += acc * sub_dt;
        st.pos += st.vel * sub_dt;
    }
    if (st.target - st.pos).abs() < 0.1 && st.vel.abs() < 0.5 {
        st.pos = target;
        st.vel = 0.0;
        st.animating = false;
        return (Some(target), false);
    }
    (Some(st.pos), true)
}

#[derive(Clone, Copy)]
pub(super) struct RailThumbState {
    initialized: bool,
    target: f32,
    pos: f32,
    vel: f32,
    last_ms: u64,
    animating: bool,
}

impl RailThumbState {
    pub(super) const fn zero() -> Self {
        Self {
            initialized: false,
            target: 0.0,
            pos: 0.0,
            vel: 0.0,
            last_ms: 0,
            animating: false,
        }
    }
}

pub(super) static RAIL_APPEARANCE_ANIM: Mutex<RailThumbState> = Mutex::new(RailThumbState::zero());
pub(super) static RAIL_OTHER_ANIM: Mutex<RailThumbState> = Mutex::new(RailThumbState::zero());
pub(super) static CAT_APPEARANCE_ANIM: Mutex<AnimState> = Mutex::new(AnimState::zero());
pub(super) static CAT_OTHER_ANIM: Mutex<AnimState> = Mutex::new(AnimState::zero());
pub(super) static PLUGINS_EXTRA_ANIM: Mutex<AnimState> = Mutex::new(AnimState::zero());
pub(super) static PLUGINS_EXTRA_RAIL_ANIM: Mutex<RailThumbState> = Mutex::new(RailThumbState::zero());
pub(super) static VENCORD_EXTRA_ANIM: Mutex<AnimState> = Mutex::new(AnimState::zero());
pub(super) static VENCORD_EXTRA_RAIL_ANIM: Mutex<RailThumbState> = Mutex::new(RailThumbState::zero());

pub(super) fn now_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

pub(super) fn ease_in_out_cubic(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Computes `(height_progress, opacity_progress, still_animating)` matching
/// Discord's native `sub_14017299A` accordion transition:
/// - Height: `200ms` cubic ease-in-out (`0x0bebc200` ns at `0x15412af28`)
/// - Opacity: `150ms` cubic ease-in-out with `80ms` delay on expand
///   (`0x08f0d180` / `0x04c4b400` ns at `0x15412af88`)
pub(super) fn anim_progress_and_step(cat: SidebarCategory, expanded: bool) -> (f32, f32, bool) {
    let lock = match cat {
        SidebarCategory::Appearance => &CAT_APPEARANCE_ANIM,
        SidebarCategory::Other => &CAT_OTHER_ANIM,
    };
    anim_progress_and_step_lock(lock, expanded)
}

pub(super) fn anim_progress_and_step_lock(
    lock: &Mutex<AnimState>,
    expanded: bool,
) -> (f32, f32, bool) {
    let target_f = if expanded { 1.0 } else { 0.0 };
    let Ok(mut st) = lock.lock() else {
        return (target_f, target_f, false);
    };
    let now = now_ms();
    if st.target != expanded {
        st.target = expanded;
        st.start_ms = now;
        st.from_h = st.cur_h;
        st.from_o = st.cur_o;
    }
    if st.start_ms == 0 {
        st.cur_h = target_f;
        st.cur_o = target_f;
        return (target_f, target_f, false);
    }
    let elapsed = now.saturating_sub(st.start_ms) as f32;
    let raw_h = (elapsed / 200.0).clamp(0.0, 1.0);
    let eased_h = ease_in_out_cubic(raw_h);
    let h = st.from_h + (target_f - st.from_h) * eased_h;

    let raw_o = if expanded {
        ((elapsed - 80.0) / 150.0).clamp(0.0, 1.0)
    } else {
        (elapsed / 120.0).clamp(0.0, 1.0)
    };
    let eased_o = ease_in_out_cubic(raw_o);
    let o = st.from_o + (target_f - st.from_o) * eased_o;

    st.cur_h = h;
    st.cur_o = o;
    let total_ms = if expanded { 230.0 } else { 200.0 };
    let animating = elapsed < total_ms;
    if !animating {
        st.start_ms = 0;
        st.cur_h = target_f;
        st.cur_o = target_f;
        return (target_f, target_f, false);
    }
    (h, o, true)
}

/// Standalone top-level Vencord entries (always visible, never collapsed).
pub(super) const STANDALONE_PAGES: [VencordPage; 4] = [
    VencordPage::Vencord,
    VencordPage::Plugins,
    VencordPage::Mcp,
    VencordPage::Updater,
];
/// Collapsible category groups rendered under `Vencord Settings`.
pub(super) const SIDEBAR_CATEGORIES: [SidebarCategory; 2] =
    [SidebarCategory::Appearance, SidebarCategory::Other];
/// Cached `(best_priority_idx, icon_id)` per `VencordPage` (indexed by `page.number() - 1`).
/// Prevents 1-frame icon flicker when Settings temporarily rebuilds a partial/reordered
/// sidebar list where a preferred client row or the first `donor` row differs.
pub(super) static CACHED_ICONS: [std::sync::atomic::AtomicU32; 9] = [
    std::sync::atomic::AtomicU32::new(0),
    std::sync::atomic::AtomicU32::new(0),
    std::sync::atomic::AtomicU32::new(0),
    std::sync::atomic::AtomicU32::new(0),
    std::sync::atomic::AtomicU32::new(0),
    std::sync::atomic::AtomicU32::new(0),
    std::sync::atomic::AtomicU32::new(0),
    std::sync::atomic::AtomicU32::new(0),
    std::sync::atomic::AtomicU32::new(0),
];

