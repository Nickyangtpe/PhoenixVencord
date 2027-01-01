//! Sidebar list-call hook for User Settings (`sub_14015341E` @ `0x157393`).
//!
//! Validates the call-site bytes (`FF 15 DF FA 35 19`), CFG slot (`0x1594b6e78`),
//! list header, client row vtable (`0x1530bd410`), and donor captures before
//! writing anything. Appends a divider, `"Vencord Settings"` heading, and our
//! 7 Vencord pages at the end of the sidebar list (see
//! `docs/technical/embedded-gpui-settings-2.0.101652.md` §1 for differences from
//! upstream Vencord's `aboveNitro` placement).

use super::gpui::{current_click_ctx, AnySlot, Builders, SharedString};
use super::keys::{KEY_PLUGIN_EXTRA_SUBVIEW_BASE, KEY_TAB_BASE, KEY_VENCORD_SUBVIEW_BASE};
use super::memory::{is_readable, read_u16, read_u32, read_u8, read_word};
use super::selection::{
    invoke_client_row_click, read_and_validate_row_vtable, wrapper_vtable, RowVtable, VencordPage,
    CAPTURES_SIZE, CARRIER, CLIENT_PAGES, SELECTION,
};
use super::style::{Length, Style, ALIGN_CENTER, WEIGHT_MEDIUM};
use std::sync::Mutex;
use super::stub::{
    alloc_near, encode_call_patch, encode_list_call_entry, encode_list_call_entry_direct,
};
use crate::build::{self, ListCallMode};
use crate::detour::apply_patch;
use pv_core::{pv_log, LogCategory, LogLevel};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

// Observed 2.0.101652 RVAs & expected bytes.
pub const RVA_LIST_CALL: usize = 0x0015_7393;
pub const EXPECTED_LIST_CALL: [u8; 6] = [0xFF, 0x15, 0xDF, 0xFA, 0x35, 0x19];
pub const RVA_CFG_SLOT: usize = 0x194b_6e78;
pub const RVA_GROW_LIST: usize = 0x0034_f2f0;
pub const RVA_ROW_BUILDER: usize = 0x002a_0592;
pub const RVA_ROW_VTABLE: usize = 0x130b_d410;
pub const RVA_CLONE_WEAK: usize = 0x0a8d_8bd0;

const ITEM_LEN: usize = 0xa8;
const MAX_ITEMS: usize = 512;
const KIND_PAGE_0: u32 = 0;
const KIND_PAGE_1: u32 = 1;
const KIND_HEADING: u32 = 2;
const KIND_ELEMENT: u32 = 4;
const KIND_OPEN_ROW: u32 = 5;
const KIND_DIVIDER: u32 = 7;

const ROW_BOX_OFFSET: usize = 0x50;
const ROW_VTABLE_OFFSET: usize = 0x58;
const ROW_ICON_OFFSET: usize = 0xa0;
const ROW_SELECTED_OFFSET: usize = 0xa2;

const CAP_COUNTED_OFFSETS: [usize; 3] = [0x08, 0x20, 0x28];
const CAP_WEAK_OFFSET: usize = 0x38;
const CAP_PAGE_OFFSET: usize = 0x58;

#[repr(C)]
struct RustString {
    capacity: usize,
    text: *const u8,
    len: usize,
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct ListItem([u8; ITEM_LEN]);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct CapturesBuf([u8; CAPTURES_SIZE]);

type GrowFn = unsafe extern "C-unwind" fn(usize);
type RowBuilderFn =
    unsafe extern "C-unwind" fn(usize, usize, usize, u16, u8, u8, usize);
type CloneWeakFn = unsafe extern "C-unwind" fn(usize, usize) -> usize;

static BASE_ADDR: AtomicUsize = AtomicUsize::new(0);
static LOGGED_ONCE: AtomicBool = AtomicBool::new(false);
/// Lifetime-safe owned copy of a `CARRIER` `CapturesBuf` so clicking a `kind = 4`
/// tree child row can switch Discord's Settings view to `CARRIER = 17` even when
/// the user is currently viewing a native Discord page.
/// Only re-cloned when the source `donor.captures` pointer changes to avoid bumping
/// Arc refcounts on every render frame.
static CARRIER_CAPTURES: Mutex<Option<(usize, Box<CapturesBuf>)>> = Mutex::new(None);

fn cache_carrier_captures(base: usize, donor_captures: usize) {
    let Ok(mut guard) = CARRIER_CAPTURES.lock() else {
        return;
    };
    if guard.as_ref().is_some_and(|(src, _)| *src == donor_captures) {
        return;
    }
    let mut buf = Box::new(CapturesBuf([0u8; CAPTURES_SIZE]));
    if clone_captures(base, donor_captures, &mut buf) {
        *guard = Some((donor_captures, buf));
    }
}

/// Switches Discord's Settings view to `CARRIER = 17` using an explicit `(window, app)` pair.
pub fn try_switch_to_carrier_with_window_app(window: usize, app: usize) {
    if window == 0 || app == 0 {
        return;
    }
    let cap_ptr = CARRIER_CAPTURES
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|(_, b)| (b.as_ref() as *const CapturesBuf) as usize))
        .unwrap_or(0);
    if cap_ptr == 0 {
        return;
    }
    unsafe {
        let _ = invoke_client_row_click(cap_ptr, window, app);
    }
}

/// Switches Discord's Settings view to `CARRIER = 17` if called from a `kind = 4`
/// sidebar tree child row click handler (`current_click_ctx()` is `Some`).
pub fn try_switch_to_carrier_from_click() {
    let Some((_event, window, app)) = current_click_ctx() else {
        return;
    };
    try_switch_to_carrier_with_window_app(window, app);
}
/// Default collapsed state for each collapsible Settings sidebar category.
/// Standalone rows (`Vencord`, `Plugins`) are never collapsed.
static CAT_APPEARANCE_EXPANDED: AtomicBool = AtomicBool::new(false);
static CAT_OTHER_EXPANDED: AtomicBool = AtomicBool::new(false);

pub fn is_vencord_expanded() -> bool {
    CAT_OTHER_EXPANDED.load(Ordering::Acquire)
}

#[allow(dead_code)]
pub fn set_vencord_expanded(expanded: bool) {
    CAT_OTHER_EXPANDED.store(expanded, Ordering::Release);
}

pub fn toggle_vencord_expanded() -> bool {
    let next = !CAT_OTHER_EXPANDED.load(Ordering::Acquire);
    CAT_OTHER_EXPANDED.store(next, Ordering::Release);
    next
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SidebarCategory {
    Appearance = 0,
    Other = 1,
}

impl SidebarCategory {
    pub fn label(self) -> &'static str {
        crate::embedded::i18n::tr_sidebar_category(self as u8)
    }

    pub const fn id(self) -> &'static str {
        match self {
            SidebarCategory::Appearance => "vencord_cat_appearance",
            SidebarCategory::Other => "vencord_cat_other",
        }
    }

    pub const fn icon_priorities(self) -> &'static [u8] {
        match self {
            SidebarCategory::Appearance => &[11, 16, CARRIER],
            SidebarCategory::Other => &[16, CARRIER],
        }
    }

    pub const fn pages(self) -> &'static [VencordPage] {
        match self {
            SidebarCategory::Appearance => &[
                VencordPage::Themes,
                VencordPage::ThemeStudio,
                VencordPage::ThemeQuickCss,
            ],
            SidebarCategory::Other => &[
                VencordPage::Logging,
                VencordPage::Cloud,
                VencordPage::Backup,
                VencordPage::PatchHelper,
            ],
        }
    }

    pub fn is_expanded(self) -> bool {
        match self {
            SidebarCategory::Appearance => CAT_APPEARANCE_EXPANDED.load(Ordering::Acquire),
            SidebarCategory::Other => CAT_OTHER_EXPANDED.load(Ordering::Acquire),
        }
    }

    pub fn set_expanded(self, expanded: bool) {
        match self {
            SidebarCategory::Appearance => CAT_APPEARANCE_EXPANDED.store(expanded, Ordering::Release),
            SidebarCategory::Other => CAT_OTHER_EXPANDED.store(expanded, Ordering::Release),
        }
    }

    pub fn toggle(self) -> bool {
        let next = !self.is_expanded();
        self.set_expanded(next);
        if next {
            collapse_other_categories(self);
            collapse_plugins_extra();
            collapse_vencord_extra();
        }
        next
    }

    pub const fn of_number(n: u8) -> Option<Self> {
        match n {
            0 => Some(SidebarCategory::Appearance),
            1 => Some(SidebarCategory::Other),
            _ => None,
        }
    }
}

/// Collapses all sidebar categories and the dynamic `Vencord` / `Plugins` extra blocks
/// (used when selecting a standalone/native page).
pub fn collapse_all_categories() {
    CAT_APPEARANCE_EXPANDED.store(false, Ordering::Release);
    CAT_OTHER_EXPANDED.store(false, Ordering::Release);
    PLUGINS_EXTRA_EXPANDED.store(false, Ordering::Release);
    VENCORD_EXTRA_EXPANDED.store(false, Ordering::Release);
}

/// Expanded state of the native `Vencord` child block (`Notification Settings`,
/// `View Notification Log`).
static VENCORD_EXTRA_EXPANDED: AtomicBool = AtomicBool::new(false);

pub fn vencord_extra_expanded() -> bool {
    VENCORD_EXTRA_EXPANDED.load(Ordering::Acquire)
}

pub fn toggle_vencord_extra() -> bool {
    let next = !VENCORD_EXTRA_EXPANDED.load(Ordering::Acquire);
    VENCORD_EXTRA_EXPANDED.store(next, Ordering::Release);
    next
}

/// Collapses the `Vencord` extra block without touching other sections.
pub fn collapse_vencord_extra() {
    VENCORD_EXTRA_EXPANDED.store(false, Ordering::Release);
}

/// Expands the `Vencord` extra block (e.g. when opening `Notification Settings`
/// or `View Notification Log`) and collapses all other sections.
pub fn expand_vencord_extra() {
    CAT_APPEARANCE_EXPANDED.store(false, Ordering::Release);
    CAT_OTHER_EXPANDED.store(false, Ordering::Release);
    PLUGINS_EXTRA_EXPANDED.store(false, Ordering::Release);
    VENCORD_EXTRA_EXPANDED.store(true, Ordering::Release);
}

/// Expanded state of the single dynamic `Plugins` extra-pages child block.
/// The block is omitted entirely when no extra pages are currently enabled.
static PLUGINS_EXTRA_EXPANDED: AtomicBool = AtomicBool::new(false);
/// Whether the previous sidebar render had at least one enabled plugin extra page.
/// Used to auto-expand the block when a plugin with extra pages is re-enabled
/// while the user is actively viewing the `Plugins` page.
static PLUGINS_EXTRA_HAD_PAGES: AtomicBool = AtomicBool::new(false);

pub fn plugins_extra_expanded() -> bool {
    PLUGINS_EXTRA_EXPANDED.load(Ordering::Acquire)
}

pub fn toggle_plugins_extra() -> bool {
    let next = !PLUGINS_EXTRA_EXPANDED.load(Ordering::Acquire);
    PLUGINS_EXTRA_EXPANDED.store(next, Ordering::Release);
    next
}

/// Collapses the `Plugins` extra block without touching the categories.
pub fn collapse_plugins_extra() {
    PLUGINS_EXTRA_EXPANDED.store(false, Ordering::Release);
}

/// Expands the `Plugins` extra block (e.g. when a plugin action or in-page tab
/// opens `Message Log` / `Edit History`) and collapses the categories so the
/// sidebar behaves like the native accordion.
pub fn expand_plugins_extra() {
    CAT_APPEARANCE_EXPANDED.store(false, Ordering::Release);
    CAT_OTHER_EXPANDED.store(false, Ordering::Release);
    VENCORD_EXTRA_EXPANDED.store(false, Ordering::Release);
    PLUGINS_EXTRA_EXPANDED.store(true, Ordering::Release);
}

/// Immediately collapses all sidebar groups and snaps their animation states
/// to closed (used when Settings is closed and reopened).
fn reset_all_sidebar_collapse_states() {
    collapse_all_categories();
    for lock in [
        &CAT_APPEARANCE_ANIM,
        &CAT_OTHER_ANIM,
        &PLUGINS_EXTRA_ANIM,
        &VENCORD_EXTRA_ANIM,
    ] {
        if let Ok(mut st) = lock.lock() {
            *st = AnimState::zero();
        }
    }
    for lock in [
        &RAIL_APPEARANCE_ANIM,
        &RAIL_OTHER_ANIM,
        &PLUGINS_EXTRA_RAIL_ANIM,
        &VENCORD_EXTRA_RAIL_ANIM,
    ] {
        if let Ok(mut st) = lock.lock() {
            *st = RailThumbState::zero();
        }
    }
}

/// Clears the `Plugins` extra expanded block and its animation state when no
/// extra pages are enabled, so re-enabling a plugin starts collapsed again.
fn reset_plugins_extra_state() {
    PLUGINS_EXTRA_EXPANDED.store(false, Ordering::Release);
    if let Ok(mut st) = PLUGINS_EXTRA_ANIM.lock() {
        *st = AnimState::zero();
    }
    if let Ok(mut st) = PLUGINS_EXTRA_RAIL_ANIM.lock() {
        *st = RailThumbState::zero();
    }
}

/// Collapses every category except `keep` (accordion auto-collapse).
pub fn collapse_other_categories(keep: SidebarCategory) {
    for cat in SIDEBAR_CATEGORIES {
        if cat != keep {
            cat.set_expanded(false);
        }
    }
}

struct AnimState {
    target: bool,
    start_ms: u64,
    from_h: f32,
    from_o: f32,
    cur_h: f32,
    cur_o: f32,
}

impl AnimState {
    const fn zero() -> Self {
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
fn rail_thumb_top_and_step(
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

fn rail_thumb_step_state(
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
struct RailThumbState {
    initialized: bool,
    target: f32,
    pos: f32,
    vel: f32,
    last_ms: u64,
    animating: bool,
}

impl RailThumbState {
    const fn zero() -> Self {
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

static RAIL_APPEARANCE_ANIM: Mutex<RailThumbState> = Mutex::new(RailThumbState::zero());
static RAIL_OTHER_ANIM: Mutex<RailThumbState> = Mutex::new(RailThumbState::zero());
static CAT_APPEARANCE_ANIM: Mutex<AnimState> = Mutex::new(AnimState::zero());
static CAT_OTHER_ANIM: Mutex<AnimState> = Mutex::new(AnimState::zero());
static PLUGINS_EXTRA_ANIM: Mutex<AnimState> = Mutex::new(AnimState::zero());
static PLUGINS_EXTRA_RAIL_ANIM: Mutex<RailThumbState> = Mutex::new(RailThumbState::zero());
static VENCORD_EXTRA_ANIM: Mutex<AnimState> = Mutex::new(AnimState::zero());
static VENCORD_EXTRA_RAIL_ANIM: Mutex<RailThumbState> = Mutex::new(RailThumbState::zero());

use crate::win32::{ease_in_out_cubic, now_ms};

/// Computes `(height_progress, opacity_progress, still_animating)` matching
/// Discord's native `sub_14017299A` accordion transition:
/// - Height: `200ms` cubic ease-in-out (`0x0bebc200` ns at `0x15412af28`)
/// - Opacity: `150ms` cubic ease-in-out with `80ms` delay on expand
///   (`0x08f0d180` / `0x04c4b400` ns at `0x15412af88`)
fn anim_progress_and_step(cat: SidebarCategory, expanded: bool) -> (f32, f32, bool) {
    let lock = match cat {
        SidebarCategory::Appearance => &CAT_APPEARANCE_ANIM,
        SidebarCategory::Other => &CAT_OTHER_ANIM,
    };
    anim_progress_and_step_lock(lock, expanded)
}

fn anim_progress_and_step_lock(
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
const STANDALONE_PAGES: [VencordPage; 4] = [
    VencordPage::Vencord,
    VencordPage::Plugins,
    VencordPage::Mcp,
    VencordPage::Updater,
];
/// Collapsible category groups rendered under `Vencord Settings`.
const SIDEBAR_CATEGORIES: [SidebarCategory; 2] =
    [SidebarCategory::Appearance, SidebarCategory::Other];
/// Cached `(best_priority_idx, icon_id)` per `VencordPage` (indexed by `page.number() - 1`).
/// Prevents 1-frame icon flicker when Settings temporarily rebuilds a partial/reordered
/// sidebar list where a preferred client row or the first `donor` row differs.
static CACHED_ICONS: [std::sync::atomic::AtomicU32; 9] = [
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

fn pick_and_cache_icon(
    page: VencordPage,
    icons: &[(u8, u16)],
    fallback: u16,
) -> u16 {
    if let Some(fixed) = page.fixed_icon() {
        return fixed;
    }
    let slot_idx = (page.number() as usize).saturating_sub(1);
    let Some(slot) = CACHED_ICONS.get(slot_idx) else {
        return pick_icon(icons, page.icon_priorities(), fallback);
    };
    let prev = slot.load(Ordering::Acquire);
    let prev_rank = (prev >> 16) as u16; // 0 = empty, 1.. = priority_idx + 1, u16::MAX = fallback
    let prev_icon = (prev & 0xffff) as u16;

    // Find best matching priority in this snapshot (lower rank = higher priority).
    let mut best_rank = u16::MAX;
    let mut best_icon = fallback;
    for (idx, &wanted) in page.icon_priorities().iter().enumerate() {
        if let Some(&(_, icon)) = icons.iter().find(|&&(p, _)| p == wanted) {
            best_rank = (idx as u16).saturating_add(1);
            best_icon = icon;
            break;
        }
    }

    if prev_rank == 0 || best_rank < prev_rank {
        let packed = ((best_rank as u32) << 16) | (best_icon as u32);
        slot.store(packed, Ordering::Release);
        best_icon
    } else {
        prev_icon
    }
}

pub fn install(base: usize) -> Result<(), String> {
    let prof = build::current();
    let call_va = match crate::sigscan::resolve_hook(
        base,
        prof.rva_list_call,
        &prof.expected_list_call,
        prof.list_call_sig,
    ) {
        Ok(va) => {
            crate::hook_registry::record_ok(
                "sidebar_list_call",
                prof.rva_list_call,
                va.saturating_sub(base),
            );
            va
        }
        Err(e) => {
            crate::hook_registry::record_err("sidebar_list_call", prof.rva_list_call, &e);
            return Err(format!("sidebar list call: {e}"));
        }
    };
    if call_va != base + prof.rva_list_call {
        crate::early_log(format!(
            "sidebar: auto-relocated list_call RVA {:#x} -> {:#x}",
            prof.rva_list_call,
            call_va.saturating_sub(base)
        ));
    }

    let client_vt = read_and_validate_row_vtable(base + prof.rva_row_vtable)
        .ok_or_else(|| "sidebar client row vtable validation failed".to_string())?;
    for page in 0..=9u8 {
        if wrapper_vtable(client_vt, page).is_none() {
            return Err(format!("failed to build wrapper vtable {page}"));
        }
    }

    let stub = match prof.list_call_mode {
        ListCallMode::IndirectCfgSlot { cfg_slot_rva } => {
            let cfg_slot = base + cfg_slot_rva;
            let cfg_target = read_word(cfg_slot).unwrap_or(0);
            if cfg_target == 0 {
                return Err(format!("sidebar CFG slot empty at {:#x}", cfg_slot_rva));
            }
            encode_list_call_entry(on_list_call as *const () as usize as u64, cfg_slot as u64)
        }
        ListCallMode::DirectWrapper { target_rva } => encode_list_call_entry_direct(
            on_list_call as *const () as usize as u64,
            (base + target_rva) as u64,
        ),
    };
    let stub_addr = alloc_near(call_va, 4096)?;
    let patch = encode_call_patch(call_va, stub_addr)
        .ok_or_else(|| "sidebar stub out of rel32 range".to_string())?;

    BASE_ADDR.store(base, Ordering::Release);
    unsafe {
        std::ptr::copy_nonoverlapping(stub.as_ptr(), stub_addr as *mut u8, stub.len());
    }
    apply_patch(call_va, &patch)?;
    crate::early_log(format!(
        "embedded sidebar hook installed ({}) at rva={:#x} stub={stub_addr:#x}",
        prof.build.as_str(),
        prof.rva_list_call
    ));
    pv_log!(
        LogCategory::Ui,
        LogLevel::Info,
        "pv-loader/sidebar",
        "sidebar hook installed build={} rva={:#x} call_va={call_va:#x} stub={stub_addr:#x}",
        prof.build.as_str(),
        prof.rva_list_call
    );
    Ok(())
}

/// Validates that `at` looks like a boxed page-row captures struct (`0x60` bytes).
pub fn looks_like_captures(at: usize) -> bool {
    let Some(tag) = read_u32(at) else {
        return false;
    };
    if tag > 1 {
        return false;
    }
    for &off in &CAP_COUNTED_OFFSETS {
        let Some(p) = read_word(at + off) else {
            return false;
        };
        if p == 0 || p % 8 != 0 {
            return false;
        }
    }
    let Some(weak_ext) = read_word(at + CAP_WEAK_OFFSET + 8) else {
        return false;
    };
    if weak_ext == 0 || weak_ext % 8 != 0 {
        return false;
    }
    let Some(page_word) = read_word(at + CAP_PAGE_OFFSET) else {
        return false;
    };
    (page_word as u8) < CLIENT_PAGES
}

struct Donor {
    captures: usize,
    icon: u16,
}

unsafe extern "C" fn on_list_call(list_ptr: usize) {
    let _ = std::panic::catch_unwind(|| {
        extend_sidebar_list(list_ptr);
    });
}

fn extend_sidebar_list(list_ptr: usize) {
    let base = BASE_ADDR.load(Ordering::Acquire);
    if base == 0 || list_ptr == 0 {
        return;
    }

    // Read Vec header { cap@0, ptr@8, len@16 }.
    let cap = read_word(list_ptr);
    let items_ptr = read_word(list_ptr + 8);
    let len = read_word(list_ptr + 16);
    static SEEN_LIST: AtomicBool = AtomicBool::new(false);
    if !SEEN_LIST.swap(true, Ordering::AcqRel) {
        crate::abi_log(format!(
            "[emb] on_list_call: list={list_ptr:#x} cap={cap:?} ptr={items_ptr:?} len={len:?}"
        ));
    }
    let (Some(cap), Some(items_ptr), Some(len)) = (cap, items_ptr, len) else {
        return;
    };
    if items_ptr == 0 || items_ptr % 8 != 0 || len == 0 || len > cap || len > MAX_ITEMS {
        static BAD_LIST: AtomicBool = AtomicBool::new(false);
        if !BAD_LIST.swap(true, Ordering::AcqRel) {
            crate::abi_log(format!(
                "[emb] sidebar list rejected: cap={cap} ptr={items_ptr:#x} len={len}"
            ));
            pv_log!(
                LogCategory::Ui,
                LogLevel::Warn,
                "pv-loader/sidebar",
                "sidebar list rejected cap={cap} ptr={items_ptr:#x} len={len}"
            );
        }
        return;
    }
    if !is_readable(items_ptr, len * ITEM_LEN) {
        crate::abi_log(format!(
            "[emb] sidebar items unreadable: ptr={items_ptr:#x} bytes={}",
            len * ITEM_LEN
        ));
        pv_log!(
            LogCategory::Ui,
            LogLevel::Warn,
            "pv-loader/sidebar",
            "sidebar items unreadable ptr={items_ptr:#x} len={len} bytes={}",
            len * ITEM_LEN
        );
        return;
    }

    let expected_vt = base + build::current().rva_row_vtable;
    let Some(client_vt) = read_and_validate_row_vtable(expected_vt) else {
        crate::abi_log("[emb] sidebar client_vt validation failed at runtime".into());
        return;
    };
    let Some(wrap0) = wrapper_vtable(client_vt, 0) else {
        return;
    };

    let mut donor: Option<Donor> = None;
    let mut page_icons: [(u8, u16); 64] = [(0, 0); 64];
    let mut icon_count = 0usize;
    let mut row_addrs: [usize; MAX_ITEMS] = [0; MAX_ITEMS];
    let mut row_count = 0usize;
    let mut skipped_vt = 0usize;
    let mut skipped_cap = 0usize;
    let mut selected_client_page: Option<u8> = None;

    for i in 0..len {
        let item = items_ptr + i * ITEM_LEN;
        let Some(kind) = read_u32(item) else {
            continue;
        };
        let row = match kind {
            KIND_PAGE_0 | KIND_PAGE_1 => item,
            KIND_OPEN_ROW => {
                let Some(boxed) = read_word(item + ROW_BOX_OFFSET) else {
                    continue;
                };
                if boxed == 0 || !is_readable(boxed, ITEM_LEN) {
                    continue;
                }
                boxed
            }
            _ => continue,
        };
        let Some(vt) = read_word(row + ROW_VTABLE_OFFSET) else {
            continue;
        };
        if vt != expected_vt {
            skipped_vt += 1;
            continue;
        }
        let Some(captures) = read_word(row + ROW_BOX_OFFSET) else {
            continue;
        };
        if !looks_like_captures(captures) {
            skipped_cap += 1;
            continue;
        }
        let page = read_word(captures + CAP_PAGE_OFFSET).unwrap_or(0) as u8;
        let icon = read_u16(row + ROW_ICON_OFFSET).unwrap_or(0);
        if read_u8(row + ROW_SELECTED_OFFSET).unwrap_or(0) != 0 {
            selected_client_page = Some(page);
        }
        if icon_count < page_icons.len() {
            page_icons[icon_count] = (page, icon);
            icon_count += 1;
        }
        if donor.is_none() {
            donor = Some(Donor { captures, icon });
        }
        row_addrs[row_count] = row;
        row_count += 1;
    }

    let Some(donor) = donor else {
        static NO_DONOR: AtomicBool = AtomicBool::new(false);
        if !NO_DONOR.swap(true, Ordering::AcqRel) {
            crate::abi_log(format!(
                "[emb] sidebar no donor: len={len} skipped_vt={skipped_vt} skipped_cap={skipped_cap} expected_vt={expected_vt:#x}"
            ));
        }
        return;
    };

    // Record the Settings sidebar entity (`WeakEntity` at `captures + 0x38`) so
    // `notify_redraw()` directly marks the sidebar view dirty during animations.
    // When this entity changes, Settings was closed and reopened: reset every
    // collapsible group back to closed so nothing stays stuck open across reopens.
    let mut sidebar_reopened = false;
    if let Some(sidebar_entity) = read_word(donor.captures + CAP_WEAK_OFFSET) {
        if (sidebar_entity >> 32) != 0 {
            sidebar_reopened = super::gpui::record_sidebar_entity(base, sidebar_entity);
        }
    }

    // If the client reopened Settings (or navigated) onto any non-carrier page,
    // clear any stale Vencord selection, collapse all groups, and close transient
    // MCP warning modal so nothing persists across closing and reopening Settings.
    let mut active_ours = SELECTION.current();
    if sidebar_reopened || (active_ours.is_some() && selected_client_page.is_some_and(|p| p != CARRIER))
    {
        super::context_menu::reset_locked_message_menu();
        let _ = pv_core::close_modal("mcp_enable_risk_warning");
        reset_all_sidebar_collapse_states();
        if active_ours.is_some() && selected_client_page.is_some_and(|p| p != CARRIER) {
            SELECTION.select(None);
            active_ours = None;
        } else if sidebar_reopened {
            SELECTION.select(None);
            active_ours = None;
        }
    }

    // Wrap all client rows with wrapper[0] and clear client selection if ours is active.
    let wrap0_addr = (wrap0 as *const RowVtable) as usize;
    unsafe {
        for &row in &row_addrs[..row_count] {
            std::ptr::write_unaligned((row + ROW_VTABLE_OFFSET) as *mut usize, wrap0_addr);
            if active_ours.is_some() {
                std::ptr::write((row + ROW_SELECTED_OFFSET) as *mut u8, 0);
            }
        }
    }

    // Build and append divider, heading, standalone rows, and native collapsible
    // tree groups matching Discord's Settings sidebar (`sub_14017299A` +
    // `sub_14964DFCD` + `sub_14E73FEDD` + `sub_14E78FB1B`):
    // - `Vencord` and `Plugins` stay top-level (always visible, never collapsed).
    // - `Appearance` (`Themes`) and `Other` (`MCP`, `Logging`, `Updater`, `Cloud`,
    //   `Backup & Restore`, `Patch Helper`):
    //   - Parent row: native `rva_row_builder` `ListItem` (`category_toggle_wrapper_vtable`),
    //     identical to Discord's native rows (NO right-side chevron arrow).
    //   - Child block when expanded: a single `kind = 4` `sub_14964DFCD`-matched container
    //     with left `2px` rail + active thumb and `{}-rows` text-only child rows.
    super::pages::ensure_handlers_registered();
    cache_carrier_captures(base, donor.captures);

    let old_len = len;
    let first_divider_idx = (0..old_len).find(|&i| read_u32(items_ptr + i * ITEM_LEN) == Some(KIND_DIVIDER));

    let divider = make_divider();
    push_item(base, list_ptr, &divider);

    let heading = make_heading(super::i18n::tr_vencord_settings_heading());
    push_item(base, list_ptr, &heading);

    let mut need_anim_redraw = false;
    // Keep the visible extra pages in sync with the plugin config: hide the
    // sub-view if its owning plugin was disabled since the last render.
    // When extra pages transition from empty -> non-empty while the user is
    // actively viewing the `Plugins` page, auto-expand the block so the newly
    // enabled plugin's option appears immediately without an extra click.
    let extra_pages = super::pages::enabled_plugin_extra_pages();
    super::pages::ensure_plugins_subview_available();
    let had_extra_pages = PLUGINS_EXTRA_HAD_PAGES.swap(!extra_pages.is_empty(), Ordering::AcqRel);
    if extra_pages.is_empty() {
        reset_plugins_extra_state();
    } else if !had_extra_pages && active_ours == Some(VencordPage::Plugins) {
        expand_plugins_extra();
    }
    let active_subview = if active_ours == Some(VencordPage::Plugins) {
        super::pages::canonical_plugin_extra_subview(super::pages::current_plugins_subview_id())
    } else {
        0
    };

    let active_vencord_subview = if active_ours == Some(VencordPage::Vencord) {
        super::pages::current_vencord_subview_id()
    } else {
        0
    };

    for page in STANDALONE_PAGES {
        let icon = pick_and_cache_icon(page, &page_icons[..icon_count], donor.icon);
        let selected = active_ours == Some(page);
        if let Some(item) = build_page_row(base, donor.captures, icon, page, selected, &client_vt) {
            push_item(base, list_ptr, &item);
        }
        if page == VencordPage::Vencord {
            let expanded = vencord_extra_expanded();
            let (h_prog, o_prog, animating) =
                anim_progress_and_step_lock(&VENCORD_EXTRA_ANIM, expanded);
            if animating {
                need_anim_redraw = true;
            }
            let active_idx = VENCORD_EXTRA_PAGES
                .iter()
                .position(|p| p.subview == active_vencord_subview);
            let (thumb_opt, thumb_animating) =
                rail_thumb_step_state(&VENCORD_EXTRA_RAIL_ANIM, active_idx, 36.0);
            if thumb_animating {
                need_anim_redraw = true;
            }
            if h_prog > 0.001 {
                let entries = vencord_extra_children(active_ours, active_vencord_subview);
                let children =
                    build_sidebar_children_item(base, &entries, thumb_opt, h_prog, o_prog);
                push_item(base, list_ptr, &children);
            }
        }
        if page == VencordPage::Plugins && !extra_pages.is_empty() {
            let expanded = plugins_extra_expanded();
            let (h_prog, o_prog, animating) =
                anim_progress_and_step_lock(&PLUGINS_EXTRA_ANIM, expanded);
            if animating {
                need_anim_redraw = true;
            }
            let active_idx = extra_pages
                .iter()
                .position(|p| p.subview == active_subview);
            let (thumb_opt, thumb_animating) =
                rail_thumb_step_state(&PLUGINS_EXTRA_RAIL_ANIM, active_idx, 36.0);
            if thumb_animating {
                need_anim_redraw = true;
            }
            if h_prog > 0.001 {
                let entries = plugin_extra_children(&extra_pages, active_ours, active_subview);
                let children =
                    build_sidebar_children_item(base, &entries, thumb_opt, h_prog, o_prog);
                push_item(base, list_ptr, &children);
            }
        }
    }

    for cat in SIDEBAR_CATEGORIES {
        let cat_pages = cat.pages();
        let contains_active = active_ours.is_some_and(|p| cat_pages.contains(&p));
        let expanded = cat.is_expanded();
        let (h_prog, o_prog, animating) = anim_progress_and_step(cat, expanded);
        if animating {
            need_anim_redraw = true;
        }
        let icon = pick_icon(&page_icons[..icon_count], cat.icon_priorities(), donor.icon);
        if let Some(header) = build_category_row(
            base,
            donor.captures,
            icon,
            cat,
            contains_active,
            &client_vt,
        ) {
            push_item(base, list_ptr, &header);
        }

        let active_idx = active_ours.and_then(|ap| cat_pages.iter().position(|&p| p == ap));
        let (thumb_top_opt, thumb_animating) =
            rail_thumb_top_and_step(cat, active_idx, 36.0);
        if thumb_animating {
            need_anim_redraw = true;
        }
        if h_prog > 0.001 {
            let entries = category_children(cat_pages, active_ours);
            let children = build_sidebar_children_item(
                base,
                &entries,
                thumb_top_opt,
                h_prog,
                o_prog,
            );
            push_item(base, list_ptr, &children);
        }
    }
    if need_anim_redraw {
        super::gpui::request_sidebar_anim_frame();
    }

    // Move our newly appended Vencord section right after the first native
    // Settings group (Account / Data & Privacy / Messaging / Notifications).
    // Note: `ListItem` is `align(16)` so `size_of::<ListItem>() == 0xb0`, NOT `ITEM_LEN` (`0xa8`);
    // rotate raw bytes at stride `ITEM_LEN` to avoid corrupting the Vec.
    if let Some(insert_idx) = first_divider_idx {
        if let (Some(new_ptr), Some(new_len)) = (read_word(list_ptr + 8), read_word(list_ptr + 16)) {
            let added = new_len.saturating_sub(old_len);
            if added > 0 && insert_idx < old_len && new_ptr != 0 {
                let total_bytes = new_len * ITEM_LEN;
                let start_byte = insert_idx * ITEM_LEN;
                let rotate_bytes = added * ITEM_LEN;
                if is_readable(new_ptr, total_bytes) {
                    unsafe {
                        std::slice::from_raw_parts_mut(new_ptr as *mut u8, total_bytes)
                            [start_byte..]
                            .rotate_right(rotate_bytes);
                    }
                }
            }
        }
    }

    if !LOGGED_ONCE.swap(true, Ordering::AcqRel) {
        crate::abi_log(format!(
            "[emb] sidebar extended: client_rows={row_count} donor_icon={} new_len={:?}",
            donor.icon,
            read_word(list_ptr + 16)
        ));
        pv_log!(
            LogCategory::Ui,
            LogLevel::Info,
            "pv-loader/sidebar",
            "sidebar extended client_rows={row_count} skipped_vt={skipped_vt} skipped_cap={skipped_cap} donor_icon={} new_len={:?}",
            donor.icon,
            read_word(list_ptr + 16)
        );
    }
}

fn pick_icon(icons: &[(u8, u16)], priorities: &[u8], fallback: u16) -> u16 {
    for &wanted in priorities {
        if let Some(&(_, icon)) = icons.iter().find(|&&(p, _)| p == wanted) {
            return icon;
        }
    }
    fallback
}

fn make_divider() -> ListItem {
    let mut item = ListItem([0u8; ITEM_LEN]);
    unsafe {
        std::ptr::write_unaligned(item.0.as_mut_ptr() as *mut u32, KIND_DIVIDER);
    }
    item
}

fn make_heading(title: &'static str) -> ListItem {
    let mut item = ListItem([0u8; ITEM_LEN]);
    unsafe {
        std::ptr::write_unaligned(item.0.as_mut_ptr() as *mut u32, KIND_HEADING);
        std::ptr::write_unaligned(
            item.0.as_mut_ptr().add(8) as *mut SharedString,
            SharedString::of(title),
        );
    }
    item
}

fn make_element(slot: AnySlot) -> ListItem {
    let mut item = ListItem([0u8; ITEM_LEN]);
    unsafe {
        std::ptr::write_unaligned(item.0.as_mut_ptr() as *mut u32, KIND_ELEMENT);
        std::ptr::write_unaligned(item.0.as_mut_ptr().add(8) as *mut AnySlot, slot);
    }
    item
}

/// Builds a native `ListItem` (`rva_row_builder`) for a collapsible category parent row
/// (`Appearance`, `Other`), using `category_toggle_wrapper_vtable` so it renders with
/// Discord's exact native icon, font, padding, hover, and active pill highlight.
fn build_category_row(
    base: usize,
    donor_captures: usize,
    icon: u16,
    cat: SidebarCategory,
    selected: bool,
    client_vt: &RowVtable,
) -> Option<ListItem> {
    let wrap = super::selection::category_toggle_wrapper_vtable(*client_vt, cat as u8)?;
    let mut cap_copy = CapturesBuf([0u8; CAPTURES_SIZE]);
    if !clone_captures(base, donor_captures, &mut cap_copy) {
        return None;
    }

    let id_str = cat.id();
    let mut rust_id = RustString {
        capacity: 0,
        text: id_str.as_ptr(),
        len: id_str.len(),
    };
    let mut label = SharedString::of(cat.label());
    let mut out = ListItem([0u8; ITEM_LEN]);

    unsafe {
        let builder: RowBuilderFn = std::mem::transmute(base + build::current().rva_row_builder);
        builder(
            (&raw mut out) as usize,
            (&raw mut rust_id) as usize,
            (&raw mut label) as usize,
            icon,
            selected as u8,
            0,
            (&raw mut cap_copy) as usize,
        );
        let wrap_addr = (wrap as *const RowVtable) as usize;
        std::ptr::write_unaligned(
            out.0.as_mut_ptr().add(ROW_VTABLE_OFFSET) as *mut usize,
            wrap_addr,
        );
    }
    Some(out)
}

/// One child row inside a native sidebar `kind = 4` child block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SidebarChildEntry {
    label: &'static str,
    id: &'static str,
    click_key: u64,
    selected: bool,
}

fn category_children(
    pages: &[VencordPage],
    active_ours: Option<VencordPage>,
) -> Vec<SidebarChildEntry> {
    pages
        .iter()
        .map(|&page| SidebarChildEntry {
            label: page.label(),
            id: page.id(),
            click_key: KEY_TAB_BASE + page.number() as u64,
            selected: active_ours == Some(page),
        })
        .collect()
}

struct VencordExtraPageSpec {
    subview: u8,
    label: &'static str,
    id: &'static str,
}

const VENCORD_EXTRA_PAGES: &[VencordExtraPageSpec] = &[
    VencordExtraPageSpec {
        subview: 1,
        label: "Notification Settings",
        id: "vencord_notif_settings",
    },
    VencordExtraPageSpec {
        subview: 2,
        label: "View Notification Log",
        id: "vencord_notif_log",
    },
];

fn vencord_extra_children(
    active_ours: Option<VencordPage>,
    active_subview: u8,
) -> Vec<SidebarChildEntry> {
    let vencord_active = active_ours == Some(VencordPage::Vencord);
    VENCORD_EXTRA_PAGES
        .iter()
        .map(|page| SidebarChildEntry {
            label: match page.subview {
                1 => crate::embedded::i18n::tr_notif_settings(),
                2 => crate::embedded::i18n::tr_notif_log(),
                _ => page.label,
            },
            id: page.id,
            click_key: KEY_VENCORD_SUBVIEW_BASE + page.subview as u64,
            selected: vencord_active && active_subview != 0 && page.subview == active_subview,
        })
        .collect()
}

fn plugin_extra_children(
    pages: &[&'static super::pages::PluginExtraPage],
    active_ours: Option<VencordPage>,
    active_subview: u8,
) -> Vec<SidebarChildEntry> {
    let plugins_active = active_ours == Some(VencordPage::Plugins);
    pages
        .iter()
        .map(|page| SidebarChildEntry {
            label: page.label,
            id: page.id,
            click_key: KEY_PLUGIN_EXTRA_SUBVIEW_BASE + page.subview as u64,
            selected: plugins_active && active_subview != 0 && page.subview == active_subview,
        })
        .collect()
}

/// Builds a single `kind = 4` (`ListItem::Element(AnyElement)`) child block matching
/// Discord's native `sub_14964DFCD` + `sub_14E73FEDD` + `sub_14E78FB1B` layout:
/// - Outer row: `margin_left = 17`, `padding = [4, 0, 12, 0]`, `gap = 17`, `min_w = 0`.
/// - Left rail (`{}-thumb-height`): `2px` wide, `rounded_full` (`1px`), dark gray track,
///   with an absolute-positioned bright white `2px x 20px` thumb over the active child.
/// - Right column (`{}-rows`): `flex_1`, `min_w = 0`, `gap = 16`, containing text-only
///   `20px`-tall child rows (`text_size = 16`, `WEIGHT_MEDIUM`).
fn build_sidebar_children_item(
    base: usize,
    entries: &[SidebarChildEntry],
    thumb_top_opt: Option<f32>,
    h_prog: f32,
    o_prog: f32,
) -> ListItem {
    const ROW_H: f32 = 20.0;
    const ROW_GAP: f32 = 16.0;
    const RAIL_MARGIN_LEFT: f32 = 17.0;
    const RAIL_GAP: f32 = 17.0;
    const PAD_TOP: f32 = 4.0;
    const PAD_BOTTOM: f32 = 12.0;

    let n = entries.len();
    let total_h = if n == 0 {
        0.0
    } else {
        (n as f32) * ROW_H + ((n - 1) as f32) * ROW_GAP
    };
    let full_outer_h = PAD_TOP + total_h + PAD_BOTTOM;

    unsafe {
        let b = Builders::from_base(base);

        let p = super::widgets::tokens::current_palette();
        let mut rail_st = Style::column();
        rail_st.width = Some(Length::Px(2.0));
        rail_st.height = Some(Length::Px(total_h));
        rail_st.min_width = Some(Length::Px(0.0));
        rail_st.shrink = Some(0.0);
        rail_st.radius = Some(1.0);
        rail_st.background = Some(p.border_subtle);
        let rail_children = if let Some(thumb_top) = thumb_top_opt {
            let mut thumb_st = Style::row();
            thumb_st.inset = Some([Some(thumb_top), None, None, Some(0.0)]);
            thumb_st.width = Some(Length::Px(2.0));
            thumb_st.height = Some(Length::Px(ROW_H));
            thumb_st.radius = Some(1.0);
            thumb_st.background = Some(p.text_primary);
            vec![b.div_box(Some(false), Some(&thumb_st), None, vec![])]
        } else {
            vec![]
        };
        let rail = b.div_box(Some(false), Some(&rail_st), None, rail_children);

        let mut rows = Vec::with_capacity(n);
        for entry in entries {
            let text_color = if entry.selected {
                p.text_primary
            } else {
                p.text_muted
            };
            let lbl_text = b.text(SharedString::of(entry.label));
            let mut row_st = Style::row();
            row_st.align = Some(ALIGN_CENTER);
            row_st.width = Some(Length::Fraction(1.0));
            row_st.height = Some(Length::Px(ROW_H));
            row_st.text_color = Some(text_color);
            row_st.text_size = Some(16.0);
            row_st.font_weight = Some(WEIGHT_MEDIUM);
            row_st.pointer = true;
            rows.push(b.div_box(
                Some(false),
                Some(&row_st),
                Some((entry.click_key, entry.id)),
                vec![lbl_text],
            ));
        }

        let mut rows_col_st = Style::column();
        rows_col_st.grow = Some(1.0);
        rows_col_st.shrink = Some(1.0);
        rows_col_st.min_width = Some(Length::Px(0.0));
        rows_col_st.gap = Some(ROW_GAP);
        let rows_col = b.div_box(Some(false), Some(&rows_col_st), None, rows);

        let mut inner_st = Style::row();
        inner_st.margin = Some([0.0, 0.0, 0.0, RAIL_MARGIN_LEFT]);
        inner_st.padding = Some([PAD_TOP, 0.0, PAD_BOTTOM, 0.0]);
        inner_st.min_width = Some(Length::Px(0.0));
        inner_st.gap = Some(RAIL_GAP);
        let inner = b.div_box(Some(false), Some(&inner_st), None, vec![rail, rows_col]);

        let mut outer_st = Style::column();
        outer_st.clip = true;
        if h_prog < 0.999 {
            outer_st.height = Some(Length::Px((full_outer_h * h_prog).max(0.0)));
        }
        if o_prog < 0.999 {
            outer_st.opacity = Some(o_prog);
        }
        let elem = b.div_box(Some(false), Some(&outer_st), None, vec![inner]);
        make_element(elem)
    }
}

fn clone_captures(base: usize, donor: usize, out: &mut CapturesBuf) -> bool {
    if !is_readable(donor, CAPTURES_SIZE) {
        return false;
    }
    // Increment strong counts of the 3 counted Arcs before copying.
    for &off in &CAP_COUNTED_OFFSETS {
        let Some(arc_ptr) = read_word(donor + off) else {
            return false;
        };
        if !is_readable(arc_ptr, 8) {
            return false;
        }
        unsafe {
            let atomic = &*(arc_ptr as *const std::sync::atomic::AtomicUsize);
            let old = atomic.fetch_add(1, Ordering::Relaxed);
            if old > isize::MAX as usize {
                return false;
            }
        }
    }

    unsafe {
        std::ptr::copy_nonoverlapping(
            donor as *const u8,
            out.0.as_mut_ptr(),
            CAP_WEAK_OFFSET,
        );
        let clone_weak: CloneWeakFn = std::mem::transmute(base + build::current().rva_clone_weak);
        clone_weak(
            out.0.as_mut_ptr().add(CAP_WEAK_OFFSET) as usize,
            donor + CAP_WEAK_OFFSET,
        );
        std::ptr::write_unaligned(
            out.0.as_mut_ptr().add(CAP_PAGE_OFFSET) as *mut usize,
            CARRIER as usize,
        );
    }
    true
}

#[allow(dead_code)]
fn build_toggle_row(
    base: usize,
    donor_captures: usize,
    icon: u16,
    label_text: &'static str,
    selected: bool,
    client_vt: &RowVtable,
) -> Option<ListItem> {
    let wrap = super::selection::toggle_wrapper_vtable(*client_vt)?;
    let mut cap_copy = CapturesBuf([0u8; CAPTURES_SIZE]);
    if !clone_captures(base, donor_captures, &mut cap_copy) {
        return None;
    }
    let id_str = "vencord_section_toggle";
    let mut rust_id = RustString {
        capacity: 0,
        text: id_str.as_ptr(),
        len: id_str.len(),
    };
    let mut label = SharedString::of(label_text);
    let mut out = ListItem([0u8; ITEM_LEN]);
    unsafe {
        let builder: RowBuilderFn = std::mem::transmute(base + build::current().rva_row_builder);
        builder(
            (&raw mut out) as usize,
            (&raw mut rust_id) as usize,
            (&raw mut label) as usize,
            icon,
            selected as u8,
            0,
            (&raw mut cap_copy) as usize,
        );
        let wrap_addr = (wrap as *const RowVtable) as usize;
        std::ptr::write_unaligned(
            out.0.as_mut_ptr().add(ROW_VTABLE_OFFSET) as *mut usize,
            wrap_addr,
        );
    }
    Some(out)
}

fn build_page_row(
    base: usize,
    donor_captures: usize,
    icon: u16,
    page: VencordPage,
    selected: bool,
    client_vt: &RowVtable,
) -> Option<ListItem> {
    let wrap = wrapper_vtable(*client_vt, page.number())?;
    let mut cap_copy = CapturesBuf([0u8; CAPTURES_SIZE]);
    if !clone_captures(base, donor_captures, &mut cap_copy) {
        return None;
    }

    let id_str = page.id();
    let mut rust_id = RustString {
        capacity: 0,
        text: id_str.as_ptr(),
        len: id_str.len(),
    };
    let mut label = SharedString::of(page.label());
    let mut out = ListItem([0u8; ITEM_LEN]);

    unsafe {
        let builder: RowBuilderFn = std::mem::transmute(base + build::current().rva_row_builder);
        builder(
            (&raw mut out) as usize,
            (&raw mut rust_id) as usize,
            (&raw mut label) as usize,
            icon,
            selected as u8,
            0,
            (&raw mut cap_copy) as usize,
        );
        let wrap_addr = (wrap as *const RowVtable) as usize;
        std::ptr::write_unaligned(
            out.0.as_mut_ptr().add(ROW_VTABLE_OFFSET) as *mut usize,
            wrap_addr,
        );
    }
    Some(out)
}

fn push_item(base: usize, list_ptr: usize, item: &ListItem) {
    let Some(cap) = read_word(list_ptr) else {
        return;
    };
    let Some(len) = read_word(list_ptr + 16) else {
        return;
    };
    if len == cap {
        unsafe {
            let grow: GrowFn = std::mem::transmute(base + build::current().rva_grow_list);
            grow(list_ptr);
        }
    }
    let Some(new_cap) = read_word(list_ptr) else {
        return;
    };
    let Some(ptr) = read_word(list_ptr + 8) else {
        return;
    };
    let Some(new_len) = read_word(list_ptr + 16) else {
        return;
    };
    if ptr == 0 || new_len >= new_cap {
        return;
    }
    unsafe {
        let dst = (ptr + new_len * ITEM_LEN) as *mut u8;
        std::ptr::copy_nonoverlapping(item.0.as_ptr(), dst, ITEM_LEN);
        std::ptr::write_unaligned((list_ptr + 16) as *mut usize, new_len + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_like_captures_validates_fields() {
        let mut buf = [0usize; CAPTURES_SIZE / 8];
        let dummy_arc: usize = 1;
        let arc_addr = &dummy_arc as *const usize as usize;
        buf[0] = 0; // tag <= 1
        buf[1] = arc_addr; // +0x08
        buf[4] = arc_addr; // +0x20
        buf[5] = arc_addr; // +0x28
        buf[8] = arc_addr; // +0x40 (weak + 8)
        buf[11] = 16; // +0x58 (< 30)
        assert!(looks_like_captures(buf.as_ptr() as usize));

        buf[11] = 99; // >= 30
        assert!(!looks_like_captures(buf.as_ptr() as usize));
    }

    #[test]
    fn pick_icon_follows_priority_then_fallback() {
        let icons = [(21, 50), (11, 60)];
        assert_eq!(pick_icon(&icons, &[23, 21], 9), 50);
        assert_eq!(pick_icon(&icons, &[1], 9), 9);
    }

    #[test]
    fn plugins_uses_fixed_puzzle_piece_icon() {
        let icons = [(21, 702), (23, 531)];
        assert_eq!(pick_and_cache_icon(VencordPage::Plugins, &icons, 659), 513);
        assert_eq!(pick_and_cache_icon(VencordPage::Plugins, &[], 659), 513);
    }

    #[test]
    fn category_children_use_page_tab_keys_and_selection() {
        let entries = category_children(
            &[VencordPage::Logging, VencordPage::Cloud],
            Some(VencordPage::Cloud),
        );
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].label, VencordPage::Logging.label());
        assert_eq!(entries[0].id, VencordPage::Logging.id());
        assert_eq!(
            entries[0].click_key,
            KEY_TAB_BASE + VencordPage::Logging.number() as u64
        );
        assert!(!entries[0].selected);
        assert_eq!(entries[1].label, VencordPage::Cloud.label());
        assert_eq!(entries[1].id, VencordPage::Cloud.id());
        assert_eq!(
            entries[1].click_key,
            KEY_TAB_BASE + VencordPage::Cloud.number() as u64
        );
        assert!(entries[1].selected);
    }

    #[test]
    fn plugin_extra_children_follow_declaration_order_and_subview_selection() {
        let group = &crate::embedded::pages::PLUGIN_EXTRA_GROUPS[0];
        let pages: Vec<&'static crate::embedded::pages::PluginExtraPage> =
            group.pages.iter().collect();
        assert_eq!(pages.len(), 1);

        let entries = plugin_extra_children(&pages, Some(VencordPage::Plugins), 1);
        assert_eq!(entries[0].label, "MessageLogger");
        assert_eq!(entries[0].id, "vencord_plugin_ml");
        assert_eq!(
            entries[0].click_key,
            KEY_PLUGIN_EXTRA_SUBVIEW_BASE + pages[0].subview as u64
        );
        assert!(entries[0].selected);

        // Extra children are only selected while the Plugins page itself is active.
        for entry in plugin_extra_children(&pages, Some(VencordPage::Themes), 1) {
            assert!(!entry.selected);
        }
        for entry in plugin_extra_children(&pages, Some(VencordPage::Plugins), 0) {
            assert!(!entry.selected);
        }
    }

    #[test]
    fn mixed_page_and_plugin_subview_child_keys_do_not_collide() {
        let mut mixed = category_children(
            &[VencordPage::Logging, VencordPage::Themes],
            Some(VencordPage::Logging),
        );
        let group = &crate::embedded::pages::PLUGIN_EXTRA_GROUPS[0];
        let pages: Vec<&'static crate::embedded::pages::PluginExtraPage> =
            group.pages.iter().collect();
        mixed.extend(plugin_extra_children(&pages, Some(VencordPage::Plugins), 1));

        assert_eq!(mixed.len(), 3);
        assert_eq!(
            mixed[0].click_key,
            KEY_TAB_BASE + VencordPage::Logging.number() as u64
        );
        assert_eq!(
            mixed[1].click_key,
            KEY_TAB_BASE + VencordPage::Themes.number() as u64
        );
        assert_eq!(mixed[2].click_key, KEY_PLUGIN_EXTRA_SUBVIEW_BASE + 1);
        for i in 0..mixed.len() {
            for j in (i + 1)..mixed.len() {
                assert_ne!(mixed[i].click_key, mixed[j].click_key);
            }
        }
        assert_eq!(mixed.iter().filter(|e| e.selected).count(), 2);
    }

    #[test]
    fn plugins_extra_state_toggles_and_resets_to_collapsed() {
        reset_plugins_extra_state();
        assert!(!plugins_extra_expanded());
        assert!(toggle_plugins_extra());
        assert!(plugins_extra_expanded());
        assert!(!toggle_plugins_extra());
        assert!(!plugins_extra_expanded());

        reset_plugins_extra_state();
        assert!(!vencord_extra_expanded());
        assert!(toggle_vencord_extra());
        assert!(vencord_extra_expanded());
        collapse_all_categories();
        assert!(!vencord_extra_expanded());

        let entries = vencord_extra_children(Some(VencordPage::Vencord), 2);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].label, crate::embedded::i18n::tr_notif_settings());
        assert_eq!(entries[0].click_key, KEY_VENCORD_SUBVIEW_BASE + 1);
        assert!(!entries[0].selected);
        assert_eq!(entries[1].label, crate::embedded::i18n::tr_notif_log());
        assert_eq!(entries[1].click_key, KEY_VENCORD_SUBVIEW_BASE + 2);
        assert!(entries[1].selected);
        for entry in vencord_extra_children(Some(VencordPage::Plugins), 2) {
            assert!(!entry.selected);
        }

        expand_plugins_extra();
        assert!(plugins_extra_expanded());
        assert!(!SidebarCategory::Appearance.is_expanded());
        assert!(!SidebarCategory::Other.is_expanded());
        collapse_plugins_extra();
        assert!(!plugins_extra_expanded());

        assert!(toggle_plugins_extra());
        reset_plugins_extra_state();
        assert!(!plugins_extra_expanded());
    }
}
