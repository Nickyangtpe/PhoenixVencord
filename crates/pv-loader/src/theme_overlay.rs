//! Mana theme overlay management and UI observer hooks.
//!
//! Pre-parses configured base themes, accent overrides, inline CSS variables,
//! and `.theme.css` files into an immutable snapshot, then safely applies or
//! restores color slots inside `ManaThemeColors` from `observe_mana_set_global`
//! and `observe_mana_theme_sync`.

use crate::{
    abi_log, build, host_state, looks_like_user_ptr, memory_range_accessible, GetModuleHandleW,
    MANA_SET_HITS, MANA_SYNC_HITS, NET_ACTIVE_MODE, OVERLAY_RENDER_HITS,
};
use pv_core::{
    parse_css_backdrop_config, parse_css_color_vars_for_theme, parse_css_tint_surface_config,
    parse_hex_rgba, pv_log, BackdropConfig, Config, LogCategory, LogLevel, TintSurfaceConfig,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

const MANA_THEME_SIZE: usize = 0xc0;
const MANA_COLORS_SIZE: usize = 0xbc0;
const MANA_COLORS_REF_OFFSET: usize = 0x10;
const MANA_BASE_THEME_OFFSET: usize = 0xb8;
const ARC_THEME_COLORS_DATA_OFFSET: usize = 0x70;
const ARC_COLORS_DATA_OFFSET: usize = 0x10;

const ACCENT_TOKENS: &[&str] = &[
    "text-brand",
    "icon-brand",
    "control-brand-foreground-new",
    "brand-background-hover",
    "brand-border-active",
];

static THEME_DIRTY: AtomicBool = AtomicBool::new(false);
/// Packed `(base_theme, grad_tag, table_bg_c0)` fingerprint from the last
/// observed live `ManaTheme` so changes made in Discord's Appearance page,
/// Nitro theme picker, or OS dark/light mode immediately trigger a Vencord redraw.
static LAST_OBSERVED_VISUAL: AtomicU64 = AtomicU64::new(0);
static THEME_OVERLAY: Mutex<Option<ThemeOverlay>> = Mutex::new(None);
static THEME_TABLES: Mutex<Vec<ThemeTableState>> = Mutex::new(Vec::new());
/// Original `ManaTheme.base_theme` byte for the most recently overridden theme object.
static THEME_BASE_ORIGINAL: Mutex<Option<(usize, u8)>> = Mutex::new(None);
/// Last Nitro target actually applied via `call_set_nitro_theme` so repeated
/// syncs and slider tweaks do not spam native theme rebuilds.
static LAST_APPLIED_NITRO: Mutex<Option<NitroOverlayTarget>> = Mutex::new(None);
/// Most recent `ManaTheme` heap singleton pointer returned by `mana_get_global`.
static LAST_THEME_PTR: AtomicUsize = AtomicUsize::new(0);
/// Most recent appearance context pointer (`cx`), used with
/// `rva_mana_get_global` / `rva_mana_set_base_theme` to apply theme changes.
static LAST_CX: AtomicUsize = AtomicUsize::new(0);
/// Packed `0xRRGGBBAA` accent override from config (`0` when unset).
static ACCENT_OVERRIDE: AtomicU32 = AtomicU32::new(0);
static CUSTOM_SURFACE_OV: AtomicU32 = AtomicU32::new(0);
static CUSTOM_CARD_OV: AtomicU32 = AtomicU32::new(0);
static CUSTOM_INPUT_OV: AtomicU32 = AtomicU32::new(0);
static CUSTOM_TEXT_OV: AtomicU32 = AtomicU32::new(0);
static CUSTOM_MUTED_OV: AtomicU32 = AtomicU32::new(0);
static CUSTOM_LINK_OV: AtomicU32 = AtomicU32::new(0);
static CUSTOM_BORDER_OV: AtomicU32 = AtomicU32::new(0);

/// Explicit per-token color overrides configured in `config.theme.colors`
/// (packed `0xRRGGBBAA`, `None` when unset).
#[derive(Clone, Copy, Default)]
pub(crate) struct CustomColorOverrides {
    pub accent: Option<u32>,
    pub bg_surface: Option<u32>,
    pub bg_card: Option<u32>,
    pub bg_input: Option<u32>,
    pub text_primary: Option<u32>,
    pub text_muted: Option<u32>,
    pub text_link: Option<u32>,
    pub border_subtle: Option<u32>,
}

pub(crate) fn custom_color_overrides() -> CustomColorOverrides {
    let opt = |a: &AtomicU32| {
        let v = a.load(Ordering::Acquire);
        (v != 0).then_some(v)
    };
    CustomColorOverrides {
        accent: opt(&ACCENT_OVERRIDE),
        bg_surface: opt(&CUSTOM_SURFACE_OV),
        bg_card: opt(&CUSTOM_CARD_OV),
        bg_input: opt(&CUSTOM_INPUT_OV),
        text_primary: opt(&CUSTOM_TEXT_OV),
        text_muted: opt(&CUSTOM_MUTED_OV),
        text_link: opt(&CUSTOM_LINK_OV),
        border_subtle: opt(&CUSTOM_BORDER_OV),
    }
}
/// Incremented whenever the observed theme pointer, sync hook, or overlay changes.
static PALETTE_EPOCH: AtomicU64 = AtomicU64::new(1);
/// Cached live color snapshot read from Discord's active `ManaThemeColors`.
static LIVE_COLORS: Mutex<Option<CachedLiveColors>> = Mutex::new(None);
/// Re-entrancy guard while invoking Discord's `mana_gpui::set_base_theme` or
/// `mana_theme_sync` so our own observer hooks do not recurse.
static IN_SET_BASE_THEME: AtomicBool = AtomicBool::new(false);

/// Packed `0xRRGGBBAA` semantic colors read directly from Discord's active `ManaThemeColors`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct LiveThemeColors {
    pub base_theme: u8,
    pub grad_tag: u8,
    pub table_bg_c0: Option<u32>,
    pub bg_surface: Option<u32>,
    pub bg_card: Option<u32>,
    pub bg_card_alt: Option<u32>,
    pub bg_modal: Option<u32>,
    pub bg_input: Option<u32>,
    pub bg_pill: Option<u32>,
    pub border_subtle: Option<u32>,
    pub text_primary: Option<u32>,
    pub text_muted: Option<u32>,
    pub text_link: Option<u32>,
    pub accent: Option<u32>,
    pub success: Option<u32>,
    pub danger: Option<u32>,
    pub warning: Option<u32>,
}

impl LiveThemeColors {
    /// Returns `true` when Discord has a Nitro gradient client theme active
    /// (`ManaTheme` gradient tag at `+0xa0` is not `2` / `None`).
    pub fn is_nitro_gradient(&self) -> bool {
        self.table_bg_c0.is_some() && self.grad_tag != 2
    }
}

#[derive(Clone, Copy, Debug)]
struct CachedLiveColors {
    theme_ptr: usize,
    table_at: usize,
    base_theme: u8,
    grad_tag: u8,
    epoch: u64,
    colors: LiveThemeColors,
}

const TABLE_BASE_BG_OFFSET: usize = 0xc0;

fn bump_palette_epoch() {
    PALETTE_EPOCH.fetch_add(1, Ordering::AcqRel);
    if let Ok(mut guard) = LIVE_COLORS.try_lock() {
        *guard = None;
    }
}

/// Fetches the active heap `ManaTheme` singleton pointer from Discord via `rva_mana_get_global`.
fn get_global_theme_ptr(cx: usize) -> Option<usize> {
    let rva = build::current().rva_mana_get_global;
    if rva == 0 || cx == 0 || !looks_like_user_ptr(cx) {
        return None;
    }
    let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    if base == 0 {
        return None;
    }
    let get_global: extern "C" fn(usize) -> usize = unsafe { std::mem::transmute(base + rva) };
    let ptr = get_global(cx);
    if ptr != 0 && ptr % 8 == 0 && looks_like_user_ptr(ptr) {
        Some(ptr)
    } else {
        None
    }
}

/// Reads the first valid non-transparent `0xRRGGBBAA` slot matching `candidates`.
unsafe fn read_mana_color(
    table_at: usize,
    get_mut: extern "C" fn(usize, *const u8, usize) -> *mut u32,
    candidates: &[&str],
) -> Option<u32> {
    for tok in candidates {
        let slot = get_mut(table_at, tok.as_ptr(), tok.len());
        if slot.is_null() {
            continue;
        }
        let Some(offset) = (slot as usize).checked_sub(table_at) else {
            continue;
        };
        if offset % 4 != 0 || offset + 4 > MANA_COLORS_SIZE {
            continue;
        }
        let at = table_at + offset;
        if !memory_range_accessible(at, 4, false) {
            continue;
        }
        let raw = std::slice::from_raw_parts(at as *const u8, 4);
        let rgba = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
        if (rgba & 0xFF) == 0 {
            continue;
        }
        return Some(rgba);
    }
    None
}

/// Returns a cached snapshot of Discord's active `ManaTheme` / `ManaThemeColors`.
/// Safe to call per frame from embedded GPUI builders.
pub(crate) fn live_theme_colors() -> LiveThemeColors {
    let mut theme_ptr = LAST_THEME_PTR.load(Ordering::Acquire);
    if theme_ptr == 0 || theme_ptr % 8 != 0 || !looks_like_user_ptr(theme_ptr) {
        let cx = LAST_CX.load(Ordering::Acquire);
        if let Some(current) = get_global_theme_ptr(cx) {
            LAST_THEME_PTR.store(current, Ordering::Release);
            theme_ptr = current;
        }
    }
    let epoch = PALETTE_EPOCH.load(Ordering::Acquire);
    let accent_override = ACCENT_OVERRIDE.load(Ordering::Acquire);
    let accent_opt = (accent_override != 0).then_some(accent_override);
    if theme_ptr == 0 || theme_ptr % 8 != 0 || !looks_like_user_ptr(theme_ptr) {
        return LiveThemeColors {
            accent: accent_opt,
            ..LiveThemeColors::default()
        };
    }
    if !memory_range_accessible(theme_ptr, MANA_THEME_SIZE, false) {
        return LiveThemeColors {
            accent: accent_opt,
            ..LiveThemeColors::default()
        };
    }
    let (base_theme, grad_tag) = unsafe {
        (
            *(theme_ptr.wrapping_add(MANA_BASE_THEME_OFFSET) as *const u8),
            *(theme_ptr.wrapping_add(0xa0) as *const u8),
        )
    };
    let Some((table_at, _, _)) = (unsafe { colors_table_for_theme(theme_ptr) }) else {
        return LiveThemeColors {
            base_theme,
            grad_tag,
            accent: accent_opt,
            ..LiveThemeColors::default()
        };
    };
    if let Ok(guard) = LIVE_COLORS.try_lock() {
        if let Some(c) = *guard {
            if c.theme_ptr == theme_ptr
                && c.table_at == table_at
                && c.base_theme == base_theme
                && c.grad_tag == grad_tag
                && c.epoch == epoch
            {
                return c.colors;
            }
        }
    }
    let mut colors = LiveThemeColors {
        base_theme,
        grad_tag,
        ..LiveThemeColors::default()
    };
    let bg_at = table_at.wrapping_add(TABLE_BASE_BG_OFFSET);
    if memory_range_accessible(bg_at, 4, false) {
        let raw = unsafe { std::slice::from_raw_parts(bg_at as *const u8, 4) };
        let rgba = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
        if (rgba & 0xFF) != 0 {
            colors.table_bg_c0 = Some(rgba);
        }
    }
    let rva = build::current().rva_mana_theme_get_mut;
    let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    if base != 0 && rva != 0 {
        let get_mut: extern "C" fn(usize, *const u8, usize) -> *mut u32 =
            unsafe { std::mem::transmute(base + rva) };
        unsafe {
            colors.bg_surface = read_mana_color(
                table_at,
                get_mut,
                &[
                    "background-base-low",
                    "bg-base-primary",
                    "background-primary",
                    "app-frame-background",
                    "bg-surface-overlay",
                ],
            );
            colors.bg_card = read_mana_color(
                table_at,
                get_mut,
                &[
                    "card-primary-bg",
                    "background-surface-high",
                    "bg-base-secondary",
                    "background-secondary",
                    "background-base-lower",
                ],
            );
            colors.bg_card_alt = read_mana_color(
                table_at,
                get_mut,
                &[
                    "card-secondary-bg",
                    "background-base-lower",
                    "bg-base-tertiary",
                    "background-secondary-alt",
                ],
            );
            colors.bg_modal = read_mana_color(
                table_at,
                get_mut,
                &[
                    "background-surface-high",
                    "modal-background",
                    "bg-surface-raised",
                    "background-floating",
                ],
            );
            colors.bg_input = read_mana_color(
                table_at,
                get_mut,
                &[
                    "input-background",
                    "background-base-lowest",
                    "bg-base-tertiary",
                    "background-tertiary",
                ],
            );
            colors.bg_pill = read_mana_color(
                table_at,
                get_mut,
                &[
                    "button-secondary-background",
                    "control-secondary-background-default",
                    "background-modifier-selected",
                    "background-accent",
                ],
            );
            colors.border_subtle = read_mana_color(
                table_at,
                get_mut,
                &[
                    "border-subtle",
                    "border-faint",
                    "background-modifier-accent",
                    "border-strong",
                ],
            );
            colors.text_primary = read_mana_color(
                table_at,
                get_mut,
                &["text-primary", "text-default", "text-normal", "header-primary"],
            );
            colors.text_muted = read_mana_color(
                table_at,
                get_mut,
                &["text-muted", "text-subtle", "header-secondary", "text-secondary"],
            );
            colors.text_link = read_mana_color(
                table_at,
                get_mut,
                &["text-link", "text-brand", "icon-brand"],
            );
            colors.accent = read_mana_color(
                table_at,
                get_mut,
                &[
                    "brand-500",
                    "text-brand",
                    "icon-brand",
                    "control-brand-foreground-new",
                    "brand-background-hover",
                    "brand-border-active",
                ],
            );
            colors.success = read_mana_color(
                table_at,
                get_mut,
                &["status-positive", "text-positive", "status-positive-background"],
            );
            colors.danger = read_mana_color(
                table_at,
                get_mut,
                &["status-danger", "text-danger", "status-danger-background"],
            );
            colors.warning = read_mana_color(
                table_at,
                get_mut,
                &["status-warning", "text-warning", "status-warning-background"],
            );
        }
    }
    if let Some(ov) = accent_opt {
        colors.accent = Some(ov);
    }
    let should_log = if let Ok(mut guard) = LIVE_COLORS.try_lock() {
        let changed = guard.map_or(true, |prev| {
            prev.base_theme != base_theme
                || prev.grad_tag != grad_tag
                || prev.colors.table_bg_c0 != colors.table_bg_c0
                || prev.colors.bg_surface != colors.bg_surface
                || prev.colors.accent != colors.accent
        });
        *guard = Some(CachedLiveColors {
            theme_ptr,
            table_at,
            base_theme,
            grad_tag,
            epoch,
            colors,
        });
        changed
    } else {
        false
    };
    if should_log {
        let fmt_opt = |v: Option<u32>| match v {
            Some(x) => format!("{x:#010x}"),
            None => "-".to_string(),
        };
        abi_log(format!(
            "[ui] live_theme_colors: base={base_theme} grad={grad_tag} c0={} surf={} card={} alt={} input={} pill={} border={} text={} muted={} accent={}",
            fmt_opt(colors.table_bg_c0),
            fmt_opt(colors.bg_surface),
            fmt_opt(colors.bg_card),
            fmt_opt(colors.bg_card_alt),
            fmt_opt(colors.bg_input),
            fmt_opt(colors.bg_pill),
            fmt_opt(colors.border_subtle),
            fmt_opt(colors.text_primary),
            fmt_opt(colors.text_muted),
            fmt_opt(colors.accent),
        ));
    }
    colors
}

struct ReentryGuard(&'static AtomicBool);

impl ReentryGuard {
    fn try_acquire(flag: &'static AtomicBool) -> Option<Self> {
        flag.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| Self(flag))
    }
}

impl Drop for ReentryGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[derive(Clone, PartialEq)]
pub(crate) enum NitroOverlayTarget {
    Preset(u32),
    Custom {
        color1: u32,
        color2: u32,
        angle_deg: f32,
        intensity: f32,
        dark: bool,
    },
}

#[derive(Clone, Copy)]
pub(crate) struct NitroPresetInfo {
    pub id: u32,
    pub table_index: usize,
    #[allow(dead_code)]
    pub key: &'static str,
    pub name: &'static str,
    #[allow(dead_code)]
    pub is_dark: bool,
    pub c0: u32,
    pub c1: u32,
}

pub(crate) const NITRO_PRESETS: &[NitroPresetInfo] = &[
    NitroPresetInfo { id: 0, table_index: 0, key: "mint_apple", name: "Mint Apple", is_dark: false, c0: 0x56b69fff, c1: 0x63bc61ff },
    NitroPresetInfo { id: 1, table_index: 1, key: "citrus_sherbert", name: "Citrus Sherbert", is_dark: false, c0: 0xf3b336ff, c1: 0xee8558ff },
    NitroPresetInfo { id: 2, table_index: 2, key: "retro_raincloud", name: "Retro Raincloud", is_dark: false, c0: 0x3a7ca1ff, c1: 0x7f7eb9ff },
    NitroPresetInfo { id: 3, table_index: 3, key: "hanami", name: "Hanami", is_dark: false, c0: 0xefaab3ff, c1: 0xefd696ff },
    NitroPresetInfo { id: 4, table_index: 4, key: "sunrise", name: "Sunrise", is_dark: false, c0: 0x9f4175ff, c1: 0xc49064ff },
    NitroPresetInfo { id: 5, table_index: 5, key: "cotton_candy", name: "Cotton Candy", is_dark: false, c0: 0xf4abb8ff, c1: 0xb1c2fcff },
    NitroPresetInfo { id: 6, table_index: 6, key: "lofi_vibes", name: "LoFi Vibes", is_dark: false, c0: 0xa4c0f7ff, c1: 0xa9e4e8ff },
    NitroPresetInfo { id: 7, table_index: 7, key: "desert_khaki", name: "Desert Khaki", is_dark: false, c0: 0xe7dbd0ff, c1: 0xdfd0b2ff },
    NitroPresetInfo { id: 8, table_index: 8, key: "sunset", name: "Sunset", is_dark: true, c0: 0x48288cff, c1: 0xdb7f4bff },
    NitroPresetInfo { id: 9, table_index: 9, key: "chroma_glow", name: "Chroma Glow", is_dark: true, c0: 0x0eb5bfff, c1: 0x4c0ce0ff },
    NitroPresetInfo { id: 10, table_index: 10, key: "forest", name: "Forest", is_dark: true, c0: 0x142215ff, c1: 0x2d4d39ff },
    NitroPresetInfo { id: 11, table_index: 11, key: "crimson_moon", name: "Crimson Moon", is_dark: true, c0: 0x950909ff, c1: 0x190202ff },
    NitroPresetInfo { id: 12, table_index: 12, key: "midnight_blurple", name: "Midnight Blurple", is_dark: true, c0: 0x5348caff, c1: 0x140730ff },
    NitroPresetInfo { id: 13, table_index: 13, key: "mars", name: "Mars", is_dark: true, c0: 0x895240ff, c1: 0x8f4343ff },
    NitroPresetInfo { id: 14, table_index: 14, key: "dusk", name: "Dusk", is_dark: true, c0: 0x665069ff, c1: 0x91a3d1ff },
    NitroPresetInfo { id: 15, table_index: 15, key: "under_the_sea", name: "Under the Sea", is_dark: true, c0: 0x647962ff, c1: 0x588575ff },
    NitroPresetInfo { id: 17, table_index: 16, key: "retro_storm", name: "Retro Storm", is_dark: true, c0: 0x3a7ca1ff, c1: 0x58579aff },
    NitroPresetInfo { id: 18, table_index: 17, key: "neon_nights", name: "Neon Nights", is_dark: true, c0: 0x01a89eff, c1: 0x7d60baff },
    NitroPresetInfo { id: 20, table_index: 18, key: "strawberry_lemonade", name: "Strawberry Lemonade", is_dark: true, c0: 0xaf1a6cff, c1: 0xc26b20ff },
    NitroPresetInfo { id: 21, table_index: 19, key: "aurora", name: "Aurora", is_dark: true, c0: 0x062053ff, c1: 0x191fbbff },
    NitroPresetInfo { id: 19, table_index: 20, key: "sepia", name: "Sepia", is_dark: true, c0: 0x857664ff, c1: 0x5b4421ff },
    NitroPresetInfo { id: 22, table_index: 21, key: "blurple_twilight", name: "Blurple Twilight", is_dark: true, c0: 0x2c3fe7ff, c1: 0x261d83ff },
    NitroPresetInfo { id: 16, table_index: 22, key: "easter_egg", name: "Memory Lane", is_dark: false, c0: 0x7289daff, c1: 0x4e5d94ff },
    NitroPresetInfo { id: 23, table_index: 23, key: "hexagon", name: "Hexagon", is_dark: true, c0: 0x4645ffff, c1: 0xaf01f3ff },
];

#[derive(Clone, Default)]
struct ThemeOverlay {
    base_theme: Option<u8>,
    nitro: Option<NitroOverlayTarget>,
    palette: BTreeMap<String, u32>,
}

struct ThemeTableState {
    addr: usize,
    /// Slot offsets we have written, mapped to the original 4 bytes so a theme
    /// edit or config clear restores only the slots we touched.
    saved: BTreeMap<u32, [u8; 4]>,
}

pub(crate) fn mark_theme_dirty() {
    THEME_DIRTY.store(true, Ordering::Release);
}

pub(crate) fn refresh_theme_overlay_from_host() {
    let cfg = host_state()
        .lock()
        .map(|g| g.config.clone())
        .unwrap_or_default();
    let accent_ov = cfg
        .theme
        .accent_hex
        .as_deref()
        .and_then(parse_hex_rgba)
        .unwrap_or(0);
    ACCENT_OVERRIDE.store(accent_ov, Ordering::Release);
    let color_ov = |k: &str| {
        cfg.theme
            .colors
            .get(k)
            .and_then(|v| parse_hex_rgba(v))
            .unwrap_or(0)
    };
    CUSTOM_SURFACE_OV.store(color_ov("background-base-low"), Ordering::Release);
    CUSTOM_CARD_OV.store(color_ov("card-primary-bg"), Ordering::Release);
    CUSTOM_INPUT_OV.store(color_ov("input-background"), Ordering::Release);
    CUSTOM_TEXT_OV.store(color_ov("text-primary"), Ordering::Release);
    CUSTOM_MUTED_OV.store(color_ov("text-muted"), Ordering::Release);
    CUSTOM_LINK_OV.store(color_ov("text-link"), Ordering::Release);
    CUSTOM_BORDER_OV.store(color_ov("border-subtle"), Ordering::Release);
    let backdrop = extract_backdrop_config(&cfg);
    crate::backdrop::update_config(backdrop.clone());
    let overlay = build_theme_overlay(&cfg, backdrop.as_ref());
    if let Ok(mut guard) = THEME_OVERLAY.lock() {
        *guard = Some(overlay);
    }
    bump_palette_epoch();
}

/// Saves the current native `ManaTheme.base_theme` (`+0xb8`) before applying
/// a Nitro preset/custom gradient, only when no original is already saved and
/// the current theme is not already a Nitro gradient (`grad_tag == 2`).
fn preserve_base_theme_before_nitro(theme_ptr: usize) {
    if theme_ptr == 0 || theme_ptr % 8 != 0 {
        return;
    }
    let bt_slot = theme_ptr.wrapping_add(MANA_BASE_THEME_OFFSET);
    let grad_slot = theme_ptr.wrapping_add(0xa0);
    if !memory_range_accessible(bt_slot, 1, false) || !memory_range_accessible(grad_slot, 1, false)
    {
        return;
    }
    let grad_tag = unsafe { *(grad_slot as *const u8) };
    if grad_tag != 2 {
        return;
    }
    let cur = unsafe { *(bt_slot as *const u8) };
    if let Ok(mut saved) = THEME_BASE_ORIGINAL.lock() {
        if saved.is_none() {
            *saved = Some((theme_ptr, cur));
        }
    }
}

/// Determines whether a full `mana_gpui::set_base_theme(target, cx)` call is
/// needed for `theme_ptr`, while tracking the original native `base_theme`
/// byte in `THEME_BASE_ORIGINAL`.
/// Returns `Some((target_code, is_restore))` when a swap should be invoked.
fn resolve_base_theme_swap(theme_ptr: usize, desired: Option<u8>) -> Option<(u8, bool)> {
    let slot = theme_ptr.wrapping_add(MANA_BASE_THEME_OFFSET);
    if theme_ptr == 0 || !memory_range_accessible(slot, 1, false) {
        return None;
    }
    let cur = unsafe { *(slot as *const u8) };
    let Ok(mut saved) = THEME_BASE_ORIGINAL.lock() else {
        return None;
    };
    match desired {
        Some(code) => {
            if saved.is_none() {
                *saved = Some((theme_ptr, cur));
            }
            if cur != code {
                Some((code, false))
            } else {
                None
            }
        }
        None => {
            let (_, orig) = (*saved)?;
            *saved = None;
            if cur != orig {
                Some((orig, true))
            } else {
                None
            }
        }
    }
}

fn call_set_nitro_theme(cx: usize, target: &NitroOverlayTarget) -> bool {
    let prof = build::current();
    if prof.rva_mana_set_nitro_theme == 0 || cx == 0 || !looks_like_user_ptr(cx) {
        return false;
    }
    let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    if base == 0 {
        return false;
    }
    let Some(_guard) = ReentryGuard::try_acquire(&IN_SET_BASE_THEME) else {
        return false;
    };
    let set_nitro: extern "C" fn(usize, usize) -> usize =
        unsafe { std::mem::transmute(base + prof.rva_mana_set_nitro_theme) };
    match target {
        NitroOverlayTarget::Preset(id) => {
            if prof.rva_nitro_presets_table == 0 {
                return false;
            }
            let Some(info) = NITRO_PRESETS.iter().find(|p| p.id == *id) else {
                return false;
            };
            let entry_ptr = base + prof.rva_nitro_presets_table + info.table_index * 104;
            let _ = set_nitro(entry_ptr, cx);
            true
        }
        NitroOverlayTarget::Custom {
            color1,
            color2,
            angle_deg,
            intensity,
            dark,
        } => {
            if prof.rva_mana_build_custom_theme == 0 {
                return false;
            }
            let build_custom: extern "C" fn(
                *mut u8,
                *const u32,
                usize,
                f32,
                i32,
                u8,
            ) -> *mut u8 = unsafe { std::mem::transmute(base + prof.rva_mana_build_custom_theme) };
            let mut buf = [0u8; 104];
            // `build_custom_theme` (0x14d3bd606) expects packed 0x00RRGGBB u32 colors
            // (fallback 0x5865f2), not 0xRRGGBBFF RGBA.
            let colors = [(*color1 >> 8) & 0x00ff_ffff, (*color2 >> 8) & 0x00ff_ffff];
            let _ = build_custom(
                buf.as_mut_ptr(),
                colors.as_ptr(),
                colors.len(),
                angle_deg.clamp(0.0, 360.0),
                intensity.round().clamp(0.0, 100.0) as i32,
                u8::from(*dark),
            );
            let _ = set_nitro(buf.as_ptr() as usize, cx);
            true
        }
    }
}

fn nitro_needs_apply(theme_ptr: usize, target: &NitroOverlayTarget) -> bool {
    if theme_ptr == 0 || !memory_range_accessible(theme_ptr, MANA_THEME_SIZE, false) {
        return true;
    }
    let grad_tag = unsafe { *(theme_ptr.wrapping_add(0xa0) as *const u8) };
    if grad_tag == 2 {
        return true;
    }
    if let Ok(last) = LAST_APPLIED_NITRO.lock() {
        if last.as_ref() != Some(target) {
            return true;
        }
    }
    match target {
        NitroOverlayTarget::Preset(id) => {
            let cur_id = unsafe { *(theme_ptr.wrapping_add(0x60) as *const u32) };
            cur_id != *id
        }
        NitroOverlayTarget::Custom { .. } => false,
    }
}

fn call_set_base_theme(cx: usize, code: u8) -> bool {
    let rva = build::current().rva_mana_set_base_theme;
    if rva == 0 || cx == 0 || !looks_like_user_ptr(cx) {
        return false;
    }
    let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    if base == 0 {
        return false;
    }
    let Some(_guard) = ReentryGuard::try_acquire(&IN_SET_BASE_THEME) else {
        return false;
    };
    let set_base_theme: extern "C" fn(u8, usize) -> usize =
        unsafe { std::mem::transmute(base + rva) };
    let _ = set_base_theme(code, cx);
    true
}

fn call_mana_theme_sync(cx: usize) -> bool {
    let rva = build::current().mana_theme_sync.rva;
    if rva == 0 || cx == 0 || !looks_like_user_ptr(cx) {
        return false;
    }
    let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    if base == 0 {
        return false;
    }
    let Some(_guard) = ReentryGuard::try_acquire(&IN_SET_BASE_THEME) else {
        return false;
    };
    let sync_theme: extern "C" fn(usize) -> usize =
        unsafe { std::mem::transmute(base + rva) };
    let _ = sync_theme(cx);
    true
}

/// Restores every saved slot across all tracked `ManaThemeColors` tables and
/// clears the saved snapshot maps. Returns the number of bytes-slots restored.
fn restore_all_saved_tables() -> usize {
    let Ok(mut tables) = THEME_TABLES.lock() else {
        return 0;
    };
    let mut restored = 0usize;
    for table in tables.iter_mut() {
        if !memory_range_accessible(table.addr, MANA_COLORS_SIZE, false) {
            continue;
        }
        let stale: Vec<u32> = table.saved.keys().copied().collect();
        for off in stale {
            let Some(orig) = table.saved.get(&off).copied() else {
                continue;
            };
            let at = table.addr + off as usize;
            if memory_range_accessible(at, 4, true) {
                let cur = unsafe { std::slice::from_raw_parts(at as *const u8, 4) };
                if cur != orig {
                    unsafe {
                        std::ptr::copy_nonoverlapping(orig.as_ptr(), at as *mut u8, 4);
                    }
                    restored += 1;
                }
            }
            table.saved.remove(&off);
        }
    }
    restored
}

fn has_saved_theme_slots() -> bool {
    THEME_TABLES
        .lock()
        .map(|tables| tables.iter().any(|t| !t.saved.is_empty()))
        .unwrap_or(false)
}

/// Applies the current overlay snapshot to the last observed `ManaTheme`
/// singleton immediately. On profiles with `rva_mana_set_base_theme`, invokes
/// Discord's own `set_base_theme(code, cx)` so the static palette, GPUI theme,
/// window themes, and UI repaint all update together.
pub(crate) fn apply_theme_now() -> String {
    let cx = LAST_CX.load(Ordering::Acquire);
    let mut theme_ptr = LAST_THEME_PTR.load(Ordering::Acquire);
    if let Some(current) = get_global_theme_ptr(cx) {
        LAST_THEME_PTR.store(current, Ordering::Release);
        theme_ptr = current;
    }
    let overlay = current_theme_overlay();
    let mut applied = String::new();
    // When all custom colors are cleared, restore every mutated static/Arc
    // palette slot BEFORE calling `set_base_theme` so Discord reads pristine
    // original colors from its static palette tables.
    if overlay.palette.is_empty() {
        let restored = restore_all_saved_tables();
        if restored > 0 {
            applied.push_str(&format!(" [theme-restored tables={restored}]"));
        }
    }
    let has_native_setter = build::current().rva_mana_set_base_theme != 0;
    let mut _swapped_native = false;
    if cx != 0 && looks_like_user_ptr(cx) {
        if let Some(ref nitro) = overlay.nitro {
            if nitro_needs_apply(theme_ptr, nitro) {
                preserve_base_theme_before_nitro(theme_ptr);
                if call_set_nitro_theme(cx, nitro) {
                    _swapped_native = true;
                    if let Ok(mut last) = LAST_APPLIED_NITRO.lock() {
                        *last = Some(nitro.clone());
                    }
                    if let Some(updated) = get_global_theme_ptr(cx) {
                        LAST_THEME_PTR.store(updated, Ordering::Release);
                        theme_ptr = updated;
                    }
                    applied.push_str(" [nitro-applied-native]");
                }
            }
        } else {
            if let Ok(mut last) = LAST_APPLIED_NITRO.lock() {
                *last = None;
            }
            let cur_grad_tag = if theme_ptr != 0
                && theme_ptr % 8 == 0
                && memory_range_accessible(theme_ptr.wrapping_add(0xa0), 1, false)
            {
                Some(unsafe { *(theme_ptr.wrapping_add(0xa0) as *const u8) })
            } else {
                None
            };
            let has_stale_nitro = matches!(cur_grad_tag, Some(g) if g != 2);
            if has_stale_nitro
                && theme_ptr != 0
                && theme_ptr % 8 == 0
                && memory_range_accessible(theme_ptr.wrapping_add(0xa0), 1, true)
            {
                // `set_base_theme_impl` (0x0b568b67) copies the active Nitro gradient
                // unless `ManaTheme.grad_tag` (+0xa0) is `2` (None). Clear the tag
                // before invoking `set_base_theme` so switching back to a base theme
                // or Default (None) genuinely removes the Nitro gradient.
                unsafe {
                    *(theme_ptr.wrapping_add(0xa0) as *mut u8) = 2;
                }
                applied.push_str(" [nitro-tag-cleared]");
            }
            if has_native_setter && theme_ptr != 0 {
                if let Some((target, is_restore)) =
                    resolve_base_theme_swap(theme_ptr, overlay.base_theme)
                {
                    if call_set_base_theme(cx, target) {
                        _swapped_native = true;
                        if let Some(updated) = get_global_theme_ptr(cx) {
                            LAST_THEME_PTR.store(updated, Ordering::Release);
                            theme_ptr = updated;
                        }
                        applied.push_str(if is_restore {
                            " [base_theme-restored-native]"
                        } else {
                            " [base_theme-applied-native]"
                        });
                    }
                } else if has_stale_nitro
                    || (overlay.palette.is_empty() && overlay.base_theme.is_none())
                {
                    // Bounce `set_base_theme` when clearing overrides or leaving a
                    // Nitro gradient so cached GPUI view colors are rebuilt cleanly.
                    let cur_bt = if theme_ptr % 8 == 0
                        && memory_range_accessible(
                            theme_ptr.wrapping_add(MANA_BASE_THEME_OFFSET),
                            1,
                            false,
                        )
                    {
                        Some(unsafe {
                            *(theme_ptr.wrapping_add(MANA_BASE_THEME_OFFSET) as *const u8)
                        })
                    } else {
                        None
                    };
                    if let Some(code) = cur_bt {
                        let bounce = if code == 0 { 3 } else { 0 };
                        let _ = call_set_base_theme(cx, bounce);
                        if call_set_base_theme(cx, code) {
                            _swapped_native = true;
                            if let Some(updated) = get_global_theme_ptr(cx) {
                                LAST_THEME_PTR.store(updated, Ordering::Release);
                                theme_ptr = updated;
                            }
                            applied.push_str(" [base_theme-refreshed-native]");
                        }
                    }
                }
            }
        }
    }
    if theme_ptr != 0 && looks_like_user_ptr(theme_ptr) {
        if has_native_setter {
            if !overlay.palette.is_empty() {
                let pal = apply_palette_to_ptr(theme_ptr, &overlay);
                applied.push_str(&pal);
            } else if has_saved_theme_slots() {
                let restored = restore_all_saved_tables();
                if restored > 0 {
                    applied.push_str(&format!(" [theme-restored tables={restored}]"));
                }
            }
            if (_swapped_native || !applied.is_empty()) && cx != 0 && looks_like_user_ptr(cx) {
                let _ = call_mana_theme_sync(cx);
            }
        } else {
            applied.push_str(&apply_theme_to_ptr(theme_ptr));
        }
    }
    THEME_DIRTY.store(false, Ordering::Release);
    if _swapped_native || !applied.is_empty() {
        bump_palette_epoch();
        abi_log(format!(
            "[ui] apply_theme_now: cx={cx:#x} theme={theme_ptr:#x}{applied}"
        ));
    }
    pv_log!(
        LogCategory::Theme,
        LogLevel::Debug,
        "pv-loader/theme",
        "apply_theme_now cx={cx:#x} theme={theme_ptr:#x}{applied}"
    );
    applied
}

/// Maps config base-theme names to the binary `ManaTheme.base_theme` byte.
/// Verified in `2.0.102170` via `sub_14D3BB942` (`0x160568638`, stride `3112`)
/// and live memory (`+3108` byte, bg at table `+0xc0`):
/// `0 = dark (#393a41)`, `1 = light (#ffffff)`, `2 = midnight (#0a0a0c)`,
/// `3 = darker (#242429)`.
fn base_theme_code(name: &str) -> Option<u8> {
    match name.to_ascii_lowercase().as_str() {
        "dark" => Some(0),
        "light" => Some(1),
        "midnight" => Some(2),
        // Legacy alias: AMOLED is the darkest/black variant in our config UI.
        "darker" | "amoled" => Some(3),
        _ => None,
    }
}

fn insert_css_vars_with_aliases(
    vars: BTreeMap<String, u32>,
    out: &mut BTreeMap<String, u32>,
    allow_translucent: bool,
) -> bool {
    let mut has_accent = false;
    // 1. Map well-known BetterDiscord / bdeditor.dev theme variables onto
    //    Discord Phoenix `ManaThemeColors` semantic tokens.
    let insert_surface = |map: &mut BTreeMap<String, u32>, tok: &str, rgba: u32| {
        if allow_translucent || (rgba & 0xFF) == 0xFF {
            map.insert(tok.to_string(), rgba);
        }
    };
    for (name, rgba) in &vars {
        let key = name.to_ascii_lowercase();
        match key.as_str() {
            // Accent / brand (includes FrostedGlass, ClearVision, BasicBackground, Midnight, Catppuccin & British spellings)
            "accentcolor" | "accentcolour" | "accent-color" | "accent-colour" | "main-color"
            | "main-colour" | "brand-color" | "brand-colour" | "accent" | "blurple"
            | "highlight" | "gradient-primary" | "accent-1" | "accent-2" | "accent-3"
            | "accent-new" | "accent-alt" | "primary-color" | "theme-color" | "brand"
            | "hue-accent" | "main-accent" => {
                has_accent = true;
                for tok in ACCENT_TOKENS {
                    out.insert((*tok).to_string(), *rgba);
                }
                out.insert("brand-500".to_string(), *rgba);
                out.insert("background-brand".to_string(), *rgba);
                out.insert("control-primary-background-default".to_string(), *rgba);
            }
            "gradient-secondary" | "accent-4" | "accent-5" | "hover-color" | "main-hover" => {
                out.insert("brand-600".to_string(), *rgba);
                out.insert("brand-border-active".to_string(), *rgba);
                out.insert("control-primary-background-hover".to_string(), *rgba);
                out.insert("control-primary-background-active".to_string(), *rgba);
            }
            // Links (includes British spellings)
            "linkcolor" | "linkcolour" | "link-color" | "link-colour" | "url-color"
            | "url-colour" | "text-link" | "link" => {
                out.insert("text-link".to_string(), *rgba);
            }
            // Status colors
            "successcolor" | "success-color" | "online-color" | "status-online" | "green"
            | "online" => {
                out.insert("status-positive".to_string(), *rgba);
                out.insert("text-positive".to_string(), *rgba);
            }
            "warningcolor" | "warning-color" | "idle-color" | "mentioncolor" | "status-idle"
            | "yellow" | "idle" | "streaming-color" => {
                out.insert("status-warning".to_string(), *rgba);
                out.insert("text-warning".to_string(), *rgba);
            }
            "dangercolor" | "danger-color" | "dnd-color" | "status-dnd" | "red" | "dnd" => {
                out.insert("status-danger".to_string(), *rgba);
                out.insert("text-danger".to_string(), *rgba);
            }
            // Surfaces (allow translucent shading layers when a backdrop image is active)
            "backgroundprimary" | "background-primary" | "bg-primary" | "background-shading"
            | "main-color-bg" | "middle-color" | "bg-4" | "bg-3" | "bg-overlay-1"
            | "bg-overlay-app-frame" | "chat-color" | "main-bg" | "app-background" => {
                insert_surface(out, "background-base-low", *rgba);
                insert_surface(out, "bg-base-primary", *rgba);
                insert_surface(out, "chat-background", *rgba);
                insert_surface(out, "chat-background-default", *rgba);
                insert_surface(out, "home-background", *rgba);
                insert_surface(out, "channel-background-default", *rgba);
                insert_surface(out, "standalone-channel-content-background", *rgba);
            }
            "backgroundsecondary" | "background-secondary" | "bg-secondary" | "card-shading"
            | "card-color" | "bg-2" | "bg-surface-1" | "secondary-bg" | "panel-color" => {
                insert_surface(out, "card-primary-bg", *rgba);
                insert_surface(out, "card-background-default", *rgba);
                insert_surface(out, "background-surface-high", *rgba);
                insert_surface(out, "background-surface-higher", *rgba);
                insert_surface(out, "background-surface-highest", *rgba);
                insert_surface(out, "bg-surface-raised", *rgba);
            }
            "backgroundsecondaryalt" | "background-secondary-alt" | "sidebar-color"
            | "bg-1" | "user-panel-color" | "pv-user-panel-bg" => {
                insert_surface(out, "card-secondary-bg", *rgba);
                insert_surface(out, "card-secondary-background-default", *rgba);
                insert_surface(out, "background-base-lower", *rgba);
                insert_surface(out, "background-secondary-alt", *rgba);
                insert_surface(out, "panel-bg", *rgba);
            }
            "backgroundtertiary" | "background-tertiary" | "app-bg" | "bg-0"
            | "serverlist-color" | "guilds-color" => {
                insert_surface(out, "background-base-lowest", *rgba);
            }
            "input-shading" | "backgroundaccent" | "background-accent" | "textarea-color"
            | "chat-input-color" | "input-color" | "channeltextarea-background"
            | "pv-composer-bg" => {
                insert_surface(out, "input-background-default", *rgba);
                insert_surface(out, "chat-input-background", *rgba);
                insert_surface(out, "redesign-chat-input-background", *rgba);
            }
            "backgroundfloating" | "background-floating" | "modal-shading" | "popout-shading"
            | "popout-color" | "modal-color" | "popout-bg" | "modal-bg" | "overlay-color" => {
                insert_surface(out, "modal-background", *rgba);
                insert_surface(out, "modal-footer-background", *rgba);
                insert_surface(out, "background-floating", *rgba);
                insert_surface(out, "bg-surface-overlay", *rgba);
            }
            // Text
            "textbrightest" | "textbrighter" | "normal-text" | "text-normal" | "text-1"
            | "text-2" | "text-3" | "pv-text-primary" => {
                out.insert("text-primary".to_string(), *rgba);
                out.insert("text-default".to_string(), *rgba);
            }
            "textbright" | "textdark" | "textdarker" | "muted-text" | "text-4" | "text-5"
            | "text-muted" | "pv-text-muted" => {
                out.insert("text-muted".to_string(), *rgba);
                out.insert("text-subtle".to_string(), *rgba);
            }
            // Borders
            "framecolor" | "border-color" | "border-light" | "border" | "divider-color"
            | "pv-border-color" => {
                out.insert("border-subtle".to_string(), *rgba);
            }
            _ => {}
        }
    }
    // 2. Direct native `ManaThemeColors` tokens always take precedence over aliases.
    for (tok, rgba) in vars {
        out.insert(tok, rgba);
    }
    has_accent
}

fn read_theme_source_css(path_str: &str) -> Option<String> {
    let path = std::path::Path::new(path_str);
    if pv_core::is_theme_pack_path(path) {
        let cache_root = crate::config_file_path()
            .parent()
            .map(|p| p.join("cache").join("themepacks"))
            .unwrap_or_else(|| std::env::temp_dir().join("pv_themepacks"));
        match pv_core::load_theme_pack(path, &cache_root) {
            Ok(pack) => Some(pack.css_text),
            Err(e) => {
                abi_log(format!("[ui] failed to load theme pack {}: {e}", path.display()));
                None
            }
        }
    } else if path.is_dir() {
        let css_path = path.join("theme.css");
        let raw = std::fs::read_to_string(&css_path).ok()?;
        Some(pv_core::rewrite_css_asset_urls(&raw, path))
    } else {
        let raw = std::fs::read_to_string(path).ok()?;
        if let Some(parent) = path.parent() {
            Some(pv_core::rewrite_css_asset_urls(&raw, parent))
        } else {
            Some(raw)
        }
    }
}

fn extract_backdrop_config(cfg: &Config) -> Option<BackdropConfig> {
    let base_ref = cfg.theme.base_theme.as_deref();
    let mut out = None;
    if let Some(ref css_path) = cfg.theme.css_file {
        if let Some(css_text) = read_theme_source_css(css_path) {
            if let Some(b) = parse_css_backdrop_config(&css_text, base_ref) {
                out = Some(b);
            }
        }
    }
    if let Some(ref css) = cfg.theme.css {
        if let Some(b) = parse_css_backdrop_config(css, base_ref) {
            out = Some(b);
        }
    }
    out
}

fn extract_tint_surface_config(cfg: &Config) -> Option<TintSurfaceConfig> {
    let base_ref = cfg.theme.base_theme.as_deref();
    let mut out = None;
    if let Some(ref css_path) = cfg.theme.css_file {
        if let Some(css_text) = read_theme_source_css(css_path) {
            if let Some(t) = parse_css_tint_surface_config(&css_text, base_ref) {
                out = Some(t);
            }
        }
    }
    if let Some(ref css) = cfg.theme.css {
        if let Some(t) = parse_css_tint_surface_config(css, base_ref) {
            out = Some(t);
        }
    }
    out
}

fn blend_tint_rgba(base_rgb: u32, tint_rgba: u32, tint_amt: f32, out_alpha: u8) -> u32 {
    let t = tint_amt.clamp(0.0, 1.0);
    let br = ((base_rgb >> 16) & 0xFF) as f32;
    let bg = ((base_rgb >> 8) & 0xFF) as f32;
    let bb = (base_rgb & 0xFF) as f32;
    let tr = ((tint_rgba >> 24) & 0xFF) as f32;
    let tg = ((tint_rgba >> 16) & 0xFF) as f32;
    let tb = ((tint_rgba >> 8) & 0xFF) as f32;
    let r = (br * (1.0 - t) + tr * t).round().clamp(0.0, 255.0) as u32;
    let g = (bg * (1.0 - t) + tg * t).round().clamp(0.0, 255.0) as u32;
    let b = (bb * (1.0 - t) + tb * t).round().clamp(0.0, 255.0) as u32;
    (r << 24) | (g << 16) | (b << 8) | (out_alpha as u32)
}

fn apply_panel_object_overrides(
    overrides: &[pv_core::config::PanelObjectOverride; pv_core::config::STUDIO_OBJECT_COUNT],
    out: &mut BTreeMap<String, u32>,
) {
    const N: usize = pv_core::config::STUDIO_OBJECT_COUNT;
    const BG_TOKENS: [&[&str]; N] = [
        // 0: servers
        &["background-base-lowest"],
        // 1: channels
        &["background-base-lower"],
        // 2: chat
        &[
            "background-base-low",
            "bg-base-primary",
            "background-primary",
            "background-default",
            "chat-background",
            "chat-background-default",
            "channel-background-default",
            "channel-content-background",
            "standalone-channel-content-background",
        ],
        // 3: members
        &["home-background"],
        // 4: user-panel
        &["panel-bg", "background-secondary-alt"],
        // 5: messages & cards
        &[
            "card-primary-bg",
            "card-muted-bg",
            "card-secondary-bg",
            "card-secondary-background",
            "card-secondary-background-default",
            "card-background-default",
            "background-surface-high",
            "background-surface-higher",
            "background-surface-highest",
            "bg-surface-raised",
            "bg-base-secondary",
            "background-secondary",
            "background-accent",
            "embed-background",
            "embed-background-alternate",
            "background-code",
            "user-profile-activity-toolbar-background",
        ],
        // 6: composer
        &[
            "input-background-default",
            "channeltextarea-background",
            "chat-input-background",
            "redesign-chat-input-background",
            "share-chat-input-background",
        ],
        // 7: header
        &[
            "header-background",
            "tab-bar-background",
            "navigator-header-tint",
            "app-frame-background",
        ],
        // 8: modals & popouts (2.0.102170 Mana tokens)
        &[
            "modal-background",
            "modal-footer-background",
            "background-floating",
            "bg-surface-overlay",
            "user-profile-container-background",
            "user-profile-toolbar-background",
        ],
        // 9: buttons & controls (2.0.102170 Mana tokens)
        &[
            "interactive-accent-background-default",
            "background-brand",
            "switch-background-selected-default",
            "checkbox-background-selected-default",
            "interactive-background-default",
        ],
        // 10: reactions & badges (2.0.102170 Mana tokens)
        &[
            "reaction-background-default",
            "reaction-background-reacted-default",
            "badge-primary-background",
            "badge-secondary-background",
        ],
        // 11: scrollbar (2.0.102170 Mana tokens)
        &[
            "scrollbar-auto-track",
            "scrollbar-thin-track",
            "scrollbar-auto-scrollbar-color-track",
            "slider-track-background",
        ],
        // 12: voice & video tiles (2.0.102170 Mana tokens)
        &[
            "voice-video-video-tile-background",
            "voice-channel-user-limit-background",
            "background-voice-muted",
        ],
        // 13: global text & icons (2.0.102170 Mana tokens)
        &["text-default", "text-normal"],
    ];
    const BORDER_TOKENS: [&[&str]; N] = [
        &["app-frame-border"],
        &["thread-channel-spine", "spine-default"],
        &["chat-border"],
        &["border-muted"],
        &["user-profile-border", "user-profile-toolbar-border"],
        &["card-border-default", "border-subtle"],
        &["input-border-default", "input-border-hover", "input-border-active", "border-normal"],
        &["standalone-channel-header-border"],
        &["border-strong"],
        &["border-focus", "switch-border-default", "button-outline-brand-border-active"],
        &["reaction-border-default", "reaction-border-reacted-default", "badge-primary-border"],
        &[],
        &["border-voice-muted"],
        &["text-muted"],
    ];
    const ACCENT_TOKENS: [&[&str]; N] = [
        &["guild-folder-background", "guild-notifications-bottom-sheet-pill-background"],
        &["interactive-background-hover", "interactive-background-selected", "interactive-background-active"],
        &["chat-swipe-to-reply-background", "chat-swipe-to-reply-gradient-background"],
        &[],
        &["user-profile-overlay-background", "user-profile-overlay-background-hover"],
        &["message-background-hover", "message-mentioned-background-default", "message-mentioned-background-hover"],
        &["chat-input-action-button-background", "chat-input-send-button-active-background"],
        &["tabs-indicator-default", "tabs-indicator-overlay"],
        &["background-scrim", "background-scrim-lightbox"],
        &["interactive-accent-background-hover", "interactive-accent-background-active", "interactive-accent-background-selected", "slider-indicator-background"],
        &["reaction-background-active", "reaction-background-reacted-hover", "reaction-border-hover"],
        &["scrollbar-auto-thumb", "scrollbar-thin-thumb", "scrollbar-auto-scrollbar-color-thumb"],
        &["voice-channel-user-limit-accent-background", "status-speaking"],
        &["text-link", "text-brand", "icon-link"],
    ];
    const TEXT_TOKENS: [&[&str]; N] = [
        &[],
        &["channels-default", "channel-icon", "redesign-channel-name-text"],
        &["chat-text-muted"],
        &[],
        &["user-profile-about-me-heading-text"],
        &["text-code"],
        &["input-text-default", "input-placeholder-text-default", "channel-text-area-placeholder", "chat-input-icon-default-tint"],
        &["tab-label-text-default", "tab-label-text-focused"],
        &[],
        &["interactive-text-default", "interactive-text-hover", "interactive-text-active"],
        &["reaction-text-default", "reaction-text-active", "reaction-text-hover"],
        &[],
        &["icon-voice-connected", "icon-voice-speaking", "icon-voice-muted", "text-voice-connected"],
        &["icon-default", "icon-muted", "icon-strong"],
    ];

    let apply_channel = |tokens: &[&str], col: Option<u32>, alpha_pct: Option<u8>, fallback: u32, out: &mut BTreeMap<String, u32>| {
        if col.is_some() || alpha_pct.is_some() {
            for tok in tokens {
                let base = col.unwrap_or_else(|| out.get(*tok).copied().unwrap_or(fallback));
                let alpha = alpha_pct
                    .map(|p| ((p.min(100) as f32 / 100.0) * 255.0).round() as u32)
                    .unwrap_or(base & 0xff);
                out.insert((*tok).to_string(), (base & 0xffff_ff00) | alpha);
            }
        }
    };

    for (idx, ov) in overrides.iter().enumerate() {
        apply_channel(BG_TOKENS[idx], ov.bg_rgba, ov.opacity_pct, 0x1b1c_22ff, out);
        apply_channel(BORDER_TOKENS[idx], ov.border_rgba, ov.border_alpha_pct, 0xffff_ff29, out);
        apply_channel(ACCENT_TOKENS[idx], ov.accent_rgba, ov.accent_alpha_pct, 0x5865_f2cc, out);
        apply_channel(TEXT_TOKENS[idx], ov.text_rgba, ov.text_alpha_pct, 0xf2f3_f5ff, out);
    }
}

fn apply_tint_surfaces(t: &TintSurfaceConfig, out: &mut BTreeMap<String, u32>) {
    if !t.has_global_tint {
        apply_panel_object_overrides(&t.panel_overrides, out);
        return;
    }
    // Rich dark tinted surfaces matching the Studio live preview (even without a wallpaper image).
    let amt = (t.tint_brightness * 0.85).clamp(0.08, 0.45);
    let shade = |b: f32| -> u32 {
        let v = (14.0 + b.clamp(0.0, 1.0) * 26.0).round() as u32;
        (v << 16) | (v << 8) | (v + 4).min(255)
    };
    let surface_a: u8 = 0xFF;
    let card_a: u8 = ((t.card_opacity.clamp(0.20, 1.0)) * 255.0).round() as u8;
    let ov_a: u8 = ((t.overlay_brightness.clamp(0.40, 1.0)) * 255.0).round() as u8;
    let input_a: u8 = ((t.composer_opacity.clamp(0.30, 1.0)) * 255.0).round() as u8;
    let base_deep = blend_tint_rgba(0x1110_14, t.tint_colour, amt * 1.15, surface_a);
    let base_srv = blend_tint_rgba(shade(t.serverlist_brightness), t.tint_colour, amt * 0.95, surface_a);
    let base_left = blend_tint_rgba(shade(t.left_brightness), t.tint_colour, amt * 0.90, surface_a);
    let base_mid = blend_tint_rgba(shade(t.middle_brightness), t.tint_colour, amt * 0.78, surface_a);
    let base_right = blend_tint_rgba(shade(t.right_brightness), t.tint_colour, amt * 0.82, surface_a);
    let base_card = blend_tint_rgba(0x2119_26, t.tint_colour, amt * 0.75, card_a);
    let base_input = blend_tint_rgba(0x0f0d_12, t.tint_colour, amt * 0.65, input_a);
    let base_ov = blend_tint_rgba(0x1b15_20, t.tint_colour, amt * 0.95, ov_a);
    let border_a = (t.border_opacity.clamp(0.0, 0.72) * 255.0).round() as u32;
    let border_col = 0xffff_ff00 | border_a;
    let hov_a = (t.hover_opacity.clamp(0.0, 0.50) * 255.0).round() as u32;
    out.insert("interactive-background-hover".to_string(), 0xffff_ff00 | hov_a);
    out.insert("interactive-background-active".to_string(), 0xffff_ff00 | ((hov_a * 3 / 2).min(180)));
    out.insert("interactive-background-selected".to_string(), 0xffff_ff00 | ((hov_a * 5 / 4).min(160)));
    let msg_hov_a = (t.message_opacity.clamp(0.0, 0.80) * 255.0).round() as u32;
    out.insert("message-background-hover".to_string(), (t.tint_colour & 0xffff_ff00) | msg_hov_a);

    // Bottom-left user panel: follow `--pv-user-panel-bg` (or tinted deep surface) and `--pv-user-panel-opacity`.
    let up_a = (t.user_panel_opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
    let user_panel_bg = match t.user_panel_bg {
        Some(c) => (c & 0xffff_ff00) | (up_a as u32),
        None => blend_tint_rgba(0x1b12_1a, t.tint_colour, (amt * 1.45).clamp(0.18, 0.48), up_a),
    };
    let hdr_a = (t.header_opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
    let header_bg = blend_tint_rgba(0x1110_14, t.tint_colour, amt * 1.05, hdr_a);

    for tok in ["app-frame-background", "bg-base-tertiary", "background-tertiary", "tab-bar-background", "navigator-header-tint"] {
        out.insert(tok.to_string(), base_deep);
    }
    out.insert("header-background".to_string(), header_bg);
    out.insert("background-base-lowest".to_string(), base_srv);
    out.insert("background-base-lower".to_string(), base_left);
    for tok in [
        "background-base-low",
        "bg-base-primary",
        "background-primary",
        "background-default",
        "chat-background",
        "chat-background-default",
        "channel-background-default",
        "standalone-channel-content-background",
    ] {
        out.insert(tok.to_string(), base_mid);
    }
    out.insert("home-background".to_string(), base_right);
    for tok in ["panel-bg", "background-secondary-alt"] {
        out.insert(tok.to_string(), user_panel_bg);
    }
    for tok in [
        "card-primary-bg",
        "card-muted-bg",
        "card-secondary-bg",
        "card-secondary-background",
        "card-secondary-background-default",
        "card-background-default",
        "background-surface-high",
        "background-surface-higher",
        "background-surface-highest",
        "bg-surface-raised",
        "bg-base-secondary",
        "background-secondary",
        "background-accent",
        "embed-background",
        "embed-background-alternate",
        "background-code",
        "guild-folder-background",
        "user-profile-activity-toolbar-background",
    ] {
        out.insert(tok.to_string(), base_card);
    }
    for tok in [
        "input-background-default",
        "channeltextarea-background",
        "chat-input-background",
        "redesign-chat-input-background",
        "share-chat-input-background",
    ] {
        out.insert(tok.to_string(), base_input);
    }
    for tok in [
        "modal-background",
        "modal-footer-background",
        "background-floating",
        "bg-surface-overlay",
        "user-profile-container-background",
        "user-profile-overlay-background",
        "user-profile-toolbar-background",
    ] {
        out.insert(tok.to_string(), base_ov);
    }
    for tok in ["app-frame-border", "chat-border", "standalone-channel-header-border", "border-subtle"] {
        out.entry(tok.to_string()).or_insert(border_col);
    }
    apply_panel_object_overrides(&t.panel_overrides, out);
}

fn apply_frosted_glass_surfaces(
    b: &BackdropConfig,
    tint: Option<&TintSurfaceConfig>,
    out: &mut BTreeMap<String, u32>,
) {
    // Discord Phoenix nests `app-frame-background` -> `background-base-lowest`
    // -> `background-base-lower` -> `background-base-low` -> `card-*`.
    // Keep outer containers completely transparent so the blurred backdrop
    // image shows cleanly through every region without double-darkening.
    // Match FrostedGlass reference semantics:
    // - `--serverlist-brightness` (default 0.8)  -> left guild rail (`background-base-lowest`)
    // - `--left-brightness` (default 0.8)        -> DM/channel sidebar (`background-base-lower`)
    // - `--middle-brightness` (default 0.6)      -> main workspace / chat / friends list (`chat-*`, `home-*`, `background-base-low`)
    // - `--right-brightness` (default 0.0)       -> right activity / members pane (clear so backdrop shines through!)
    // - `--overlay-brightness` (default 0.75)    -> modals / floating popouts / menus
    // In Discord Phoenix's GPUI layout tree, `app-frame-background` and
    // `background-base-lowest` / `background-base-lower` wrap nested child
    // panes (friends list, chat, activity wall). Giving outer wrappers a high
    // alpha compounds multiplicatively (e.g. 0.8 * 0.8 = 96% black!).
    // Keep outer wrappers clear or very light so the blurred backdrop shines
    // through cleanly like BetterDiscord/FrostedGlass, while giving inner
    // sidebars, workspace, cards, and inputs crisp, balanced glass opacity.
    let clear = 0x0000_0000u32;
    // Match authentic FrostedGlass balance (`pasted-image-1.png` preview target):
    // - Outer wrappers stay completely transparent so nested GPUI panes never stack into mud.
    // - Left sidebar stays translucent dark glass (~0.52-0.62) so the wallpaper glows softly behind DMs.
    // - Middle friends/chat pane stays bright & airy (~0.20-0.28) so the background scene reads clearly.
    // - Right activity wall cards stay frosted dark glass (~0.24-0.34), never solid black rectangles.
    let _ = tint;
    let has_blur = b.blur_px >= 0.5 && b.blur_mode != 3;
    let tint_col = b.tint_colour.unwrap_or(0xe8f0_ffffu32);
    let tint_amt = b.tint_brightness.clamp(0.0, 1.0);
    let mix = if tint_amt > 0.01 {
        tint_amt * 0.65
    } else if has_blur {
        0.10
    } else {
        0.0
    };

    let to_a = |v: f32| -> u8 { (v.clamp(0.0, 0.96) * 255.0).round() as u8 };
    let make_glass = |base_rgb: u32, opacity: f32| -> u32 {
        let a = to_a(opacity);
        if a == 0 {
            return 0x0000_0000;
        }
        if mix > 0.005 {
            blend_tint_rgba(base_rgb, tint_col, mix, a)
        } else {
            ((base_rgb & 0x00ff_ffff) << 8) | (a as u32)
        }
    };

    let srv = make_glass(0x1215_1c, b.serverlist_brightness * 0.85);
    let left = make_glass(0x161a_24, b.left_brightness * 0.88);
    let mid = make_glass(0x1418_20, b.middle_brightness * 0.82);
    let right = make_glass(0x1519_22, b.right_brightness * 0.82);
    let card = make_glass(0x1e24_30, b.card_opacity * 0.88);
    let input = make_glass(0x1216_1f, b.composer_opacity * 0.92);
    let header_col = make_glass(0x1418_22, b.header_opacity * 0.85);
    let ov = make_glass(0x1a20_2c, b.overlay_brightness.clamp(0.25, 0.96));

    // Completely transparent outer frame / chrome / nested wrapper surfaces so
    // overlapping layers NEVER double-darken at the same screen coordinates.
    for tok in [
        "app-frame-background",
        "bg-base-tertiary",
        "background-tertiary",
        "tab-bar-background",
        "main-surface",
        "layer-surface",
        "content-background",
        "navigator-header-tint",
        // Inner chat/channel wrappers must stay clear so they never stack on `background-base-low`
        "background-primary",
        "background-default",
        "chat-background",
        "chat-background-default",
        "channel-background-default",
        "standalone-channel-content-background",
        // Nested card wrappers stay clear so they never double-darken `card-primary-bg`
        "card-secondary-bg",
        "card-secondary-background",
        "card-secondary-background-default",
        "background-surface-higher",
        "background-surface-highest",
        "bg-base-secondary",
        "background-secondary",
        "bg-surface-raised",
    ] {
        out.insert(tok.to_string(), clear);
    }
    out.insert("header-background".to_string(), header_col);

    // Borders controlled directly by `border_opacity`
    let border_a = (b.border_opacity.clamp(0.0, 0.75) * 255.0).round() as u32;
    let rim_col = 0xffff_ff00 | border_a;
    let subtle_border = 0xffff_ff00 | ((border_a * 2) / 3);
    out.insert("app-frame-border".to_string(), rim_col);
    out.insert("chat-border".to_string(), subtle_border);
    out.insert("standalone-channel-header-border".to_string(), subtle_border);
    out.insert("border-subtle".to_string(), subtle_border);
    out.insert("border-normal".to_string(), rim_col);

    // Single-layer region backgrounds (no overlapping sibling/child alpha!)
    out.insert("background-base-lowest".to_string(), srv);
    out.insert("background-base-lower".to_string(), left);

    // Bottom-left user panel: respect `--pv-user-panel-opacity` (defaults to 1.0 opaque)
    // and `--pv-user-panel-bg` when set.
    let up_a = (b.user_panel_opacity.clamp(0.0, 1.0) * 255.0).round() as u32;
    let user_panel_bg = if let Some(t) = tint {
        match t.user_panel_bg {
            Some(c) => (c & 0xffff_ff00) | up_a,
            None => 0x1b1c_2200 | up_a,
        }
    } else {
        0x1b1c_2200 | up_a
    };
    for tok in ["panel-bg", "background-secondary-alt"] {
        out.insert(tok.to_string(), user_panel_bg);
    }

    // Right activity / members pane
    out.insert("home-background".to_string(), right);

    // Voice & video call tiles (keep translucent so background video stays visible behind VC streams)
    let vc_tile = make_glass(0x0d10_18, (b.middle_brightness * 0.72).clamp(0.0, 0.78));
    out.entry("voice-video-video-tile-background".to_string())
        .or_insert(vc_tile);
    out.entry("voice-video-video-tile-blur-fallback".to_string())
        .or_insert(vc_tile);

    // Middle workspace (single layer only)
    for tok in ["background-base-low", "bg-base-primary"] {
        out.insert(tok.to_string(), mid);
    }

    // Cards / embeds (single layer only)
    for tok in [
        "card-primary-bg",
        "card-muted-bg",
        "card-background-default",
        "background-surface-high",
        "background-accent",
        "embed-background",
        "embed-background-alternate",
        "background-code",
        "guild-folder-background",
        "user-profile-activity-toolbar-background",
    ] {
        out.insert(tok.to_string(), card);
    }

    // Inputs / search / chat composer
    for tok in [
        "input-background-default",
        "channeltextarea-background",
        "chat-input-background",
        "redesign-chat-input-background",
        "share-chat-input-background",
    ] {
        out.insert(tok.to_string(), input);
    }

    // Modals / popouts / floating overlays
    for tok in [
        "modal-background",
        "modal-footer-background",
        "background-floating",
        "bg-surface-overlay",
        "user-profile-container-background",
        "user-profile-overlay-background",
        "user-profile-toolbar-background",
    ] {
        out.insert(tok.to_string(), ov);
    }

    // Interactive states controlled by `hover_opacity`
    let hov_a = (b.hover_opacity.clamp(0.0, 0.50) * 255.0).round() as u32;
    let act_a = ((b.hover_opacity * 1.45).clamp(0.0, 0.65) * 255.0).round() as u32;
    let sel_a = ((b.hover_opacity * 1.25).clamp(0.0, 0.55) * 255.0).round() as u32;
    out.insert("interactive-background-hover".to_string(), 0xffff_ff00 | hov_a);
    out.insert("interactive-background-active".to_string(), 0xffff_ff00 | act_a);
    out.insert("interactive-background-selected".to_string(), 0xffff_ff00 | sel_a);
    let msg_hov_a = (b.msg_opacity.clamp(0.0, 0.80) * 255.0).round() as u32;
    out.entry("message-background-hover".to_string())
        .or_insert(0x0000_0000 | msg_hov_a);
    let div_a = (b.divider_opacity.clamp(0.0, 0.60) * 255.0).round() as u32;
    let div_muted_a = ((div_a * 3) / 2).min(190);
    let div_normal_a = (div_a * 2).min(220);
    out.entry("background-mod-subtle".to_string())
        .or_insert(0xffff_ff00 | div_a);
    out.entry("background-mod-muted".to_string())
        .or_insert(0xffff_ff00 | div_muted_a);
    out.entry("background-mod-normal".to_string())
        .or_insert(0xffff_ff00 | div_normal_a);
    if let Some(t) = tint {
        apply_panel_object_overrides(&t.panel_overrides, out);
    }
}

/// Prevents outer window/chrome surface tokens from becoming transparent or
/// translucent when `window_root_detour` has not mounted a full-window dark
/// backdrop behind them (e.g. on the Login / Account Switcher screen or when
/// no backdrop is active), which otherwise exposes the raw light-gray/white
/// Win32/DirectComposition window background.
fn sanitize_unbacked_chrome_surfaces(palette: &mut BTreeMap<String, u32>, wroot_backed: bool) {
    if wroot_backed {
        return;
    }
    const OUTER_CHROME_TOKENS: &[&str] = &[
        "app-frame-background",
        "bg-base-tertiary",
        "background-tertiary",
        "tab-bar-background",
        "header-background",
        "navigator-header-tint",
        "main-surface",
        "layer-surface",
        "content-background",
        "background-base-lowest",
        "background-base-lower",
        "background-base-low",
    ];
    for tok in OUTER_CHROME_TOKENS {
        if let Some(&rgba) = palette.get(*tok) {
            let a = rgba & 0xff;
            if a == 0 {
                palette.remove(*tok);
            } else if a < 0xff {
                palette.insert((*tok).to_string(), (rgba & 0xffff_ff00) | 0xff);
            }
        }
    }
}

fn build_theme_overlay(cfg: &Config, backdrop: Option<&BackdropConfig>) -> ThemeOverlay {
    let mut overlay = ThemeOverlay::default();
    if let Some(pid) = cfg.theme.nitro_preset {
        overlay.nitro = Some(NitroOverlayTarget::Preset(pid));
    } else if let Some(ref custom) = cfg.theme.nitro_custom {
        let c1 = parse_hex_rgba(&custom.color1).unwrap_or(0x5348_caff);
        let c2 = parse_hex_rgba(&custom.color2).unwrap_or(0x1407_30ff);
        overlay.nitro = Some(NitroOverlayTarget::Custom {
            color1: c1,
            color2: c2,
            angle_deg: custom.angle_deg,
            intensity: custom.intensity,
            dark: custom.dark,
        });
    } else if let Some(ref bt) = cfg.theme.base_theme {
        overlay.base_theme = base_theme_code(bt);
    }
    let tint_cfg = extract_tint_surface_config(cfg);
    let wroot_backed = crate::embedded::overlay_host::is_wroot_backdrop_active();
    let allow_translucent = backdrop.is_some() && wroot_backed;
    // Precedence (lowest -> highest):
    // 1. Selected local `.theme.css` file
    // 2. Inline QuickCSS snippet
    // 3. Synthesized FrostedGlass translucent glass surfaces (if backdrop active)
    //    OR Studio tinted opaque surfaces (if tint/Studio vars active without wallpaper)
    // 4. Explicit per-token overrides (`config.theme.colors`)
    // 5. Explicit accent color override (`config.theme.accent_hex`), except default
    //    blurple (`#5865f2`) yields to an explicit accent in `.theme.css` / QuickCSS.
    let base_ref = cfg.theme.base_theme.as_deref();
    let mut has_css_accent = false;
    if let Some(ref css_path) = cfg.theme.css_file {
        if let Some(css_text) = read_theme_source_css(css_path) {
            has_css_accent |= insert_css_vars_with_aliases(
                parse_css_color_vars_for_theme(&css_text, base_ref),
                &mut overlay.palette,
                allow_translucent,
            );
        }
    }
    if let Some(ref css) = cfg.theme.css {
        has_css_accent |= insert_css_vars_with_aliases(
            parse_css_color_vars_for_theme(css, base_ref),
            &mut overlay.palette,
            allow_translucent,
        );
    }
    if let Some(b) = backdrop {
        if b.glass_enabled && wroot_backed {
            apply_frosted_glass_surfaces(b, tint_cfg.as_ref(), &mut overlay.palette);
        } else if let Some(ref t) = tint_cfg {
            apply_tint_surfaces(t, &mut overlay.palette);
        }
    } else if let Some(ref t) = tint_cfg {
        apply_tint_surfaces(t, &mut overlay.palette);
    }
    for (tok, hex) in &cfg.theme.colors {
        if let Some(rgba) = parse_hex_rgba(hex) {
            overlay.palette.insert(tok.clone(), rgba);
        }
    }
    if let Some(ref hex) = cfg.theme.accent_hex {
        let is_default_blurple = hex.trim().eq_ignore_ascii_case("#5865f2")
            || hex.trim().eq_ignore_ascii_case("#5865f2ff");
        if !(has_css_accent && is_default_blurple) {
            if let Some(rgba) = parse_hex_rgba(hex) {
                for tok in ACCENT_TOKENS {
                    overlay.palette.insert((*tok).to_string(), rgba);
                }
            }
        }
    }
    sanitize_unbacked_chrome_surfaces(&mut overlay.palette, wroot_backed);
    overlay
}

fn current_theme_overlay() -> ThemeOverlay {
    if let Ok(guard) = THEME_OVERLAY.lock() {
        if let Some(overlay) = guard.as_ref() {
            return overlay.clone();
        }
    }
    if let Ok(host) = host_state().try_lock() {
        let backdrop = extract_backdrop_config(&host.config);
        crate::backdrop::update_config(backdrop.clone());
        let overlay = build_theme_overlay(&host.config, backdrop.as_ref());
        if let Ok(mut guard) = THEME_OVERLAY.lock() {
            *guard = Some(overlay.clone());
        }
        return overlay;
    }
    ThemeOverlay::default()
}

/// Decodes `ManaTheme.colors_ref`: a `(tag, pointer)` pair where tag 0 points
/// directly at `ManaThemeColors`, tag 1 is an `Arc` whose data sits at +0x70,
/// and tag 2 is an `Arc` whose data sits at +0x10.
fn decode_colors_table_ptr(tag: u64, ptr: usize) -> Option<usize> {
    if ptr == 0 || ptr % 8 != 0 {
        return None;
    }
    let offset = match tag {
        0 => 0usize,
        1 => ARC_THEME_COLORS_DATA_OFFSET,
        2 => ARC_COLORS_DATA_OFFSET,
        _ => return None,
    };
    let at = ptr.checked_add(offset)?;
    if at % 4 != 0 {
        return None;
    }
    Some(at)
}

unsafe fn colors_table_for_theme(theme_ptr: usize) -> Option<(usize, usize, u64)> {
    if theme_ptr % 8 != 0 || !memory_range_accessible(theme_ptr, MANA_THEME_SIZE, false) {
        return None;
    }
    let colors_ref = theme_ptr + MANA_COLORS_REF_OFFSET;
    let tag = std::ptr::read(colors_ref as *const u64);
    let ptr = std::ptr::read((colors_ref + 8) as *const usize);
    let table_at = decode_colors_table_ptr(tag, ptr)?;
    if !memory_range_accessible(table_at, MANA_COLORS_SIZE, false) {
        return None;
    }
    Some((table_at, ptr, tag))
}

unsafe fn ensure_table_state(addr: usize, arc_ptr: usize, tag: u64) {
    let Ok(mut tables) = THEME_TABLES.lock() else {
        return;
    };
    if tables.iter().any(|t| t.addr == addr) || tables.len() >= 8 {
        return;
    }
    if !memory_range_accessible(addr, MANA_COLORS_SIZE, true) {
        return;
    }
    // Keep one strong reference for Arc-backed tables so the address cannot be
    // recycled while we hold slot snapshots. Bounded to 8 tables per process.
    // Validate the Arc strong/weak counters before touching them; if they look
    // wrong, skip this table entirely instead of writing through a bad pointer.
    if matches!(tag, 1 | 2) {
        if arc_ptr % 8 != 0
            || !memory_range_accessible(arc_ptr, 16, true)
            || !memory_range_accessible(arc_ptr, 16, false)
        {
            return;
        }
        let strong = std::ptr::read(arc_ptr as *const usize);
        let weak = std::ptr::read((arc_ptr + 8) as *const usize);
        if strong == 0 || strong > (1usize << 48) || weak == 0 || weak > (1usize << 48) {
            return;
        }
        let counter = &*(arc_ptr as *const AtomicU64);
        counter.fetch_add(1, Ordering::Relaxed);
    } else if tag != 0 {
        return;
    }
    tables.push(ThemeTableState {
        addr,
        saved: BTreeMap::new(),
    });
}

unsafe fn apply_palette(
    palette: &BTreeMap<String, u32>,
    table_at: usize,
    arc_ptr: usize,
    tag: u64,
) -> (usize, usize) {
    let base = GetModuleHandleW(std::ptr::null()) as usize;
    if base == 0 {
        return (0, 0);
    }
    let get_mut: extern "C" fn(usize, *const u8, usize) -> *mut u32 =
        std::mem::transmute(base + build::current().rva_mana_theme_get_mut);
    ensure_table_state(table_at, arc_ptr, tag);
    let Ok(mut tables) = THEME_TABLES.lock() else {
        return (0, 0);
    };
    let mut hits = 0usize;
    let mut painted = 0usize;
    // Resolve token offsets on the current table only. `get_mut` is called for
    // lookup; we never write through the returned pointer without re-checking
    // that the slot lies inside the validated 0xbc0-byte table.
    let mut desired: BTreeMap<u32, [u8; 4]> = BTreeMap::new();
    static LOGGED_MAP: AtomicBool = AtomicBool::new(false);
    let do_log = !LOGGED_MAP.swap(true, Ordering::AcqRel);
    let mut log_pairs: Vec<String> = Vec::new();
    for (tok, rgba) in palette {
        if tok.is_empty() || tok.len() > 256 {
            continue;
        }
        let slot = get_mut(table_at, tok.as_ptr(), tok.len());
        if slot.is_null() {
            continue;
        }
        let Some(offset) = (slot as usize).checked_sub(table_at) else {
            continue;
        };
        if offset % 4 != 0 || offset + 4 > MANA_COLORS_SIZE {
            continue;
        }
        if do_log {
            let orig = u32::from_le_bytes(std::ptr::read_unaligned(slot as *const [u8; 4]));
            log_pairs.push(format!("{tok}@{offset:#x}:{orig:#010x}->{rgba:#010x}"));
        }
        desired.insert(offset as u32, rgba.to_le_bytes());
        hits += 1;
    }
    if do_log && !log_pairs.is_empty() {
        abi_log(format!("[ui] palette_map ({}): {}", log_pairs.len(), log_pairs.join(", ")));
    }
    for table in tables.iter_mut() {
        let is_current = table.addr == table_at;
        if !memory_range_accessible(table.addr, MANA_COLORS_SIZE, false) {
            continue;
        }
        if is_current {
            // Restore slots that are no longer overridden.
            let stale: Vec<u32> = table
                .saved
                .keys()
                .copied()
                .filter(|off| !desired.contains_key(off))
                .collect();
            for off in stale {
                let Some(orig) = table.saved.get(&off).copied() else {
                    continue;
                };
                let at = table.addr + off as usize;
                if memory_range_accessible(at, 4, true) {
                    let cur = std::slice::from_raw_parts(at as *const u8, 4);
                    if cur != orig {
                        std::ptr::copy_nonoverlapping(orig.as_ptr(), at as *mut u8, 4);
                        painted += 1;
                    }
                    table.saved.remove(&off);
                }
            }
            for (off, bytes) in &desired {
                let at = table.addr + *off as usize;
                if !memory_range_accessible(at, 4, true) {
                    continue;
                }
                if !table.saved.contains_key(off) {
                    let cur = std::slice::from_raw_parts(at as *const u8, 4);
                    let mut orig = [0u8; 4];
                    orig.copy_from_slice(cur);
                    table.saved.insert(*off, orig);
                }
                let cur = std::slice::from_raw_parts(at as *const u8, 4);
                if cur != bytes.as_slice() {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), at as *mut u8, 4);
                    painted += 1;
                }
            }
        } else {
            // A previous table (e.g. after a base-theme swap): restore any
            // slots we had overridden so stale colors don't linger.
            let stale: Vec<u32> = table.saved.keys().copied().collect();
            for off in stale {
                let Some(orig) = table.saved.get(&off).copied() else {
                    continue;
                };
                let at = table.addr + off as usize;
                if memory_range_accessible(at, 4, true) {
                    std::ptr::copy_nonoverlapping(orig.as_ptr(), at as *mut u8, 4);
                    painted += 1;
                }
                table.saved.remove(&off);
            }
        }
    }
    (hits, painted)
}

/// Applies or restores `ManaTheme.base_theme` at `+0xb8`.
/// Returns `(wrote_override, restored_original)`.
fn apply_base_theme_override(theme_ptr: usize, code: Option<u8>) -> (bool, bool) {
    let slot = theme_ptr.wrapping_add(MANA_BASE_THEME_OFFSET);
    if theme_ptr == 0 || !memory_range_accessible(slot, 1, true) {
        return (false, false);
    }
    let Ok(mut saved) = THEME_BASE_ORIGINAL.lock() else {
        return (false, false);
    };
    match code {
        Some(code) => {
            let cur = unsafe { *(slot as *const u8) };
            let same_ptr = matches!(*saved, Some((ptr, _)) if ptr == theme_ptr);
            if !same_ptr {
                // The theme object moved; remember this object's native byte.
                *saved = Some((theme_ptr, cur));
            }
            if cur != code {
                unsafe { *(slot as *mut u8) = code };
                (true, false)
            } else {
                (false, false)
            }
        }
        None => {
            let Some((ptr, orig)) = *saved else {
                return (false, false);
            };
            *saved = None;
            let old_slot = ptr.wrapping_add(MANA_BASE_THEME_OFFSET);
            let mut restored = false;
            if ptr != 0 && memory_range_accessible(old_slot, 1, true) {
                let old_cur = unsafe { *(old_slot as *const u8) };
                if old_cur != orig {
                    unsafe { *(old_slot as *mut u8) = orig };
                    restored = ptr == theme_ptr;
                }
            }
            (false, restored)
        }
    }
}

fn apply_palette_to_ptr(theme_ptr: usize, overlay: &ThemeOverlay) -> String {
    let mut applied = String::new();
    if theme_ptr % 8 != 0 || !memory_range_accessible(theme_ptr, MANA_THEME_SIZE, false) {
        return applied;
    }
    if let Some((table_at, arc_ptr, tag)) = unsafe { colors_table_for_theme(theme_ptr) } {
        let (hits, painted) =
            unsafe { apply_palette(&overlay.palette, table_at, arc_ptr, tag) };
        if hits > 0 {
            applied.push_str(&format!(" [colors={hits} tables_painted={painted}]"));
        } else if overlay.palette.is_empty() && painted > 0 {
            applied.push_str(&format!(" [theme-restored tables={painted}]"));
        }
    }
    applied
}

fn apply_theme_to_ptr(theme_ptr: usize) -> String {
    let mut applied = String::new();
    if theme_ptr % 8 != 0 || !memory_range_accessible(theme_ptr, MANA_THEME_SIZE, false) {
        return applied;
    }
    let overlay = current_theme_overlay();
    let (base_wrote, base_restored) = apply_base_theme_override(theme_ptr, overlay.base_theme);
    if base_wrote {
        applied.push_str(" [base_theme-applied]");
    } else if base_restored {
        applied.push_str(" [base_theme-restored]");
    }
    applied.push_str(&apply_palette_to_ptr(theme_ptr, &overlay));
    applied
}

pub(crate) extern "C" fn observe_mana_set_global(
    cx: usize,
    theme_ptr: usize,
    _r8: usize,
    _r9: usize,
) {
    let n = MANA_SET_HITS.fetch_add(1, Ordering::Relaxed);
    if !looks_like_user_ptr(theme_ptr) {
        return;
    }
    // Note: `theme_ptr` passed to `mana_set_global` is often a stack temporary;
    // only refresh `LAST_THEME_PTR` from the live heap singleton via
    // `get_global_theme_ptr(cx)` in `apply_theme_now` / `observe_mana_theme_sync`.
    if looks_like_user_ptr(cx) {
        LAST_CX.store(cx, Ordering::Release);
    }
    bump_palette_epoch();
    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    let in_reentry = IN_SET_BASE_THEME.load(Ordering::Acquire);
    let has_native_setter = build::current().rva_mana_set_base_theme != 0;
    let applied = if active {
        let overlay = current_theme_overlay();
        if in_reentry {
            apply_palette_to_ptr(theme_ptr, &overlay)
        } else if has_native_setter {
            // Defer full base-theme swap to `observe_mana_theme_sync` so we
            // invoke Discord's own `set_base_theme` after the global settles.
            let cur_bt = if theme_ptr % 8 == 0
                && memory_range_accessible(theme_ptr.wrapping_add(MANA_BASE_THEME_OFFSET), 1, false)
            {
                Some(unsafe { *(theme_ptr.wrapping_add(MANA_BASE_THEME_OFFSET) as *const u8) })
            } else {
                None
            };
            if matches!((overlay.base_theme, cur_bt), (Some(want), Some(cur)) if want != cur) {
                THEME_DIRTY.store(true, Ordering::Release);
            }
            apply_palette_to_ptr(theme_ptr, &overlay)
        } else {
            THEME_DIRTY.store(false, Ordering::Release);
            apply_theme_to_ptr(theme_ptr)
        }
    } else {
        String::new()
    };
    if n < 10 || !applied.is_empty() {
        let mut base_theme = 0u8;
        let mut grad_tag = 0u8;
        let mut colors_arc = 0usize;
        if theme_ptr % 8 == 0 && memory_range_accessible(theme_ptr, MANA_THEME_SIZE, false) {
            unsafe {
                base_theme = *(theme_ptr.wrapping_add(0xb8) as *const u8);
                grad_tag = *(theme_ptr.wrapping_add(0xa0) as *const u8);
                colors_arc = *(theme_ptr.wrapping_add(0x10 + 8) as *const usize);
            }
        }
        abi_log(format!(
            "[ui] mana_set_global #{n}: cx={cx:#x} theme={theme_ptr:#x} base_theme={base_theme} grad_tag={grad_tag} colors_arc={colors_arc:#x}{applied}"
        ));
        pv_log!(
            LogCategory::Theme,
            LogLevel::Debug,
            "pv-loader/theme",
            "mana_set_global #{n} cx={cx:#x} theme={theme_ptr:#x} base_theme={base_theme} grad_tag={grad_tag}{applied}"
        );
    }
}

pub(crate) extern "C" fn observe_mana_theme_sync(
    cx: usize,
    _r2: usize,
    _r3: usize,
    _r4: usize,
) {
    let n = MANA_SYNC_HITS.fetch_add(1, Ordering::Relaxed);
    if looks_like_user_ptr(cx) {
        LAST_CX.store(cx, Ordering::Release);
        if let Some(current) = get_global_theme_ptr(cx) {
            let prev = LAST_THEME_PTR.swap(current, Ordering::AcqRel);
            if prev != current {
                bump_palette_epoch();
            }
        }
    }
    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    let mut applied = String::new();
    let entry_ptr = get_global_theme_ptr(cx).unwrap_or(0);
    let entry_bt = (entry_ptr != 0
        && memory_range_accessible(entry_ptr.wrapping_add(MANA_BASE_THEME_OFFSET), 1, false))
        .then(|| unsafe { *(entry_ptr.wrapping_add(MANA_BASE_THEME_OFFSET) as *const u8) });
    let entry_grad = (entry_ptr != 0
        && memory_range_accessible(entry_ptr.wrapping_add(0xa0), 1, false))
        .then(|| unsafe { *(entry_ptr.wrapping_add(0xa0) as *const u8) });
    let entry_bg = if entry_ptr != 0 {
        unsafe { colors_table_for_theme(entry_ptr) }.and_then(|(table_at, _, _)| {
            let bg_at = table_at.wrapping_add(TABLE_BASE_BG_OFFSET);
            if memory_range_accessible(bg_at, 4, false) {
                let raw = unsafe { std::slice::from_raw_parts(bg_at as *const u8, 4) };
                Some(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
            } else {
                None
            }
        })
    } else {
        None
    };
    let mut external_changed = false;
    if active && !IN_SET_BASE_THEME.load(Ordering::Acquire) && looks_like_user_ptr(cx) {
        let dirty = THEME_DIRTY.swap(false, Ordering::AcqRel);
        let overlay = current_theme_overlay();
        let has_native_setter = build::current().rva_mana_set_base_theme != 0;
        if dirty {
            if overlay.palette.is_empty() {
                let restored = restore_all_saved_tables();
                if restored > 0 {
                    applied.push_str(&format!(" [theme-restored tables={restored}]"));
                }
            }
            if entry_ptr != 0 {
                let mut swapped_native = false;
                if let Some(ref nitro) = overlay.nitro {
                    if nitro_needs_apply(entry_ptr, nitro) {
                        preserve_base_theme_before_nitro(entry_ptr);
                        if call_set_nitro_theme(cx, nitro) {
                            swapped_native = true;
                            if let Ok(mut last) = LAST_APPLIED_NITRO.lock() {
                                *last = Some(nitro.clone());
                            }
                            if let Some(updated) = get_global_theme_ptr(cx) {
                                LAST_THEME_PTR.store(updated, Ordering::Release);
                            }
                            applied.push_str(" [nitro-applied-native]");
                        }
                    }
                } else if has_native_setter {
                    if let Ok(mut last) = LAST_APPLIED_NITRO.lock() {
                        *last = None;
                    }
                    if let Some((target, is_restore)) =
                        resolve_base_theme_swap(entry_ptr, overlay.base_theme)
                    {
                        if call_set_base_theme(cx, target) {
                            swapped_native = true;
                            if let Some(updated) = get_global_theme_ptr(cx) {
                                LAST_THEME_PTR.store(updated, Ordering::Release);
                            }
                            applied.push_str(if is_restore {
                                " [base_theme-restored-native]"
                            } else {
                                " [base_theme-applied-native]"
                            });
                        }
                    }
                }
                if has_native_setter {
                    if !overlay.palette.is_empty() {
                        let target_ptr = get_global_theme_ptr(cx).unwrap_or(entry_ptr);
                        applied.push_str(&apply_palette_to_ptr(target_ptr, &overlay));
                    } else if !swapped_native && has_saved_theme_slots() {
                        let restored = restore_all_saved_tables();
                        if restored > 0 {
                            applied.push_str(&format!(" [theme-restored tables={restored}]"));
                        }
                    }
                } else {
                    applied = apply_theme_to_ptr(entry_ptr);
                }
            }
        } else if entry_ptr != 0 {
            // Respect changes made in Discord's own Appearance settings, Nitro
            // client theme picker, or OS theme switch — only re-apply custom
            // palette overrides so they stay in sync across theme switches.
            if !overlay.palette.is_empty() {
                applied = apply_palette_to_ptr(entry_ptr, &overlay);
            } else if has_saved_theme_slots() {
                let restored = restore_all_saved_tables();
                if restored > 0 {
                    applied.push_str(&format!(" [theme-restored tables={restored}]"));
                }
            }
            let sig = ((entry_bt.unwrap_or(0xFF) as u64) << 40)
                | ((entry_grad.unwrap_or(0xFF) as u64) << 32)
                | (entry_bg.unwrap_or(0) as u64);
            let prev_sig = LAST_OBSERVED_VISUAL.swap(sig, Ordering::AcqRel);
            if prev_sig != sig {
                external_changed = true;
            }
        }
    }
    if !applied.is_empty() || external_changed {
        bump_palette_epoch();
        crate::embedded::gpui::notify_redraw();
    }
    if n < 10 || !applied.is_empty() {
        let live_ptr = get_global_theme_ptr(cx).unwrap_or(0);
        let live_bt = (live_ptr != 0
            && memory_range_accessible(live_ptr.wrapping_add(MANA_BASE_THEME_OFFSET), 1, false))
            .then(|| unsafe { *(live_ptr.wrapping_add(MANA_BASE_THEME_OFFSET) as *const u8) });
        abi_log(format!("[ui] mana_theme_sync #{n}: cx={cx:#x} entry_ptr={entry_ptr:#x} entry_bt={entry_bt:?} live_ptr={live_ptr:#x} live_bt={live_bt:?}{applied}"));
        pv_log!(
            LogCategory::Theme,
            LogLevel::Debug,
            "pv-loader/theme",
            "mana_theme_sync #{n} cx={cx:#x} entry_ptr={entry_ptr:#x} entry_bt={entry_bt:?} live_ptr={live_ptr:#x} live_bt={live_bt:?}{applied}"
        );
    }
}

pub(crate) extern "C" fn observe_overlay_render(
    sret: usize,
    cx: usize,
    r8: usize,
    r9: usize,
) {
    let n = OVERLAY_RENDER_HITS.fetch_add(1, Ordering::Relaxed);
    if n < 5 {
        abi_log(format!(
            "[ui] overlay_render #{n}: sret={sret:#x} cx={cx:#x} r8={r8:#x} r9={r9:#x}"
        ));
    }
    pv_log!(
        LogCategory::Ui,
        LogLevel::Trace,
        "pv-loader/ui",
        "overlay_render #{n} sret={sret:#x} cx={cx:#x} r8={r8:#x} r9={r9:#x}"
    );
}

#[cfg(test)]
mod tests {
    use super::{apply_base_theme_override, base_theme_code, resolve_base_theme_swap};

    #[test]
    fn resolve_base_theme_swap_tracks_original_and_restores() {
        #[repr(align(8))]
        struct AlignedTheme([u8; 0xc0]);
        let mut theme = Box::new(AlignedTheme([0u8; 0xc0]));
        theme.0[0xb8] = 0; // native dark
        let ptr = (&mut theme.0) as *mut [u8; 0xc0] as usize;
        assert_eq!(resolve_base_theme_swap(ptr, Some(1)), Some((1, false)));
        // Simulate Discord's native setter updating +0xb8 to 1.
        theme.0[0xb8] = 1;
        assert_eq!(resolve_base_theme_swap(ptr, Some(1)), None);
        // Switch to midnight (2): still returns (2, false).
        assert_eq!(resolve_base_theme_swap(ptr, Some(2)), Some((2, false)));
        theme.0[0xb8] = 2;
        // Clearing restores original 0.
        assert_eq!(resolve_base_theme_swap(ptr, None), Some((0, true)));
        theme.0[0xb8] = 0;
        // Second clear is a no-op.
        assert_eq!(resolve_base_theme_swap(ptr, None), None);
    }

    #[test]
    fn base_theme_codes_match_102170_enum() {
        assert_eq!(base_theme_code("dark"), Some(0));
        assert_eq!(base_theme_code("light"), Some(1));
        assert_eq!(base_theme_code("midnight"), Some(2));
        assert_eq!(base_theme_code("darker"), Some(3));
        assert_eq!(base_theme_code("amoled"), Some(3));
        assert_eq!(base_theme_code("unknown"), None);
    }

    #[test]
    fn base_theme_override_round_trips_original_byte() {
        #[repr(align(8))]
        struct AlignedTheme([u8; 0xc0]);
        let mut theme = Box::new(AlignedTheme([0u8; 0xc0]));
        theme.0[0xb8] = 3; // native "darker"
        let ptr = (&mut theme.0) as *mut [u8; 0xc0] as usize;
        // Apply "light" (1).
        let (wrote, restored) = apply_base_theme_override(ptr, Some(1));
        assert!(wrote);
        assert!(!restored);
        assert_eq!(theme.0[0xb8], 1);
        // Re-applying the same code is a no-op.
        let (wrote, restored) = apply_base_theme_override(ptr, Some(1));
        assert!(!wrote);
        assert!(!restored);
        // Switch to "midnight" (2) keeps the original 3 saved.
        let (wrote, restored) = apply_base_theme_override(ptr, Some(2));
        assert!(wrote);
        assert!(!restored);
        assert_eq!(theme.0[0xb8], 2);
        // Clearing (None) restores the native byte.
        let (wrote, restored) = apply_base_theme_override(ptr, None);
        assert!(!wrote);
        assert!(restored);
        assert_eq!(theme.0[0xb8], 3);
        // Second clear is a no-op.
        let (wrote, restored) = apply_base_theme_override(ptr, None);
        assert!(!wrote);
        assert!(!restored);
    }

    #[test]
    fn restore_all_saved_tables_restores_bytes_and_clears_map() {
        use super::{restore_all_saved_tables, ThemeTableState, MANA_COLORS_SIZE, THEME_TABLES};
        use std::collections::BTreeMap;

        #[repr(align(8))]
        struct AlignedTable([u8; MANA_COLORS_SIZE]);
        let mut tbl = Box::new(AlignedTable([0u8; MANA_COLORS_SIZE]));
        let addr = (&mut tbl.0) as *mut [u8; MANA_COLORS_SIZE] as usize;
        // Simulate a mutated slot at 0x4c (original 0x25262aff, painted 0x282340ff).
        let orig = 0x2526_2affu32.to_le_bytes();
        let painted = 0x2823_40ffu32.to_le_bytes();
        tbl.0[0x4c..0x50].copy_from_slice(&painted);
        let mut saved = BTreeMap::new();
        saved.insert(0x4c, orig);
        THEME_TABLES.lock().unwrap().push(ThemeTableState { addr, saved });

        let count = restore_all_saved_tables();
        assert_eq!(count, 1);
        assert_eq!(&tbl.0[0x4c..0x50], &orig);
        assert!(!super::has_saved_theme_slots());
        THEME_TABLES.lock().unwrap().retain(|t| t.addr != addr);
    }

    #[test]
    fn unbacked_chrome_tokens_never_stay_transparent() {
        use super::sanitize_unbacked_chrome_surfaces;
        use std::collections::BTreeMap;

        let mut pal = BTreeMap::new();
        pal.insert("app-frame-background".to_string(), 0x0000_0000);
        pal.insert("header-background".to_string(), 0x1418_2200);
        pal.insert("background-base-lowest".to_string(), 0x1215_1c80);
        pal.insert("card-primary-bg".to_string(), 0x1e24_3080);

        sanitize_unbacked_chrome_surfaces(&mut pal, false);
        assert!(!pal.contains_key("app-frame-background"));
        assert!(!pal.contains_key("header-background"));
        assert_eq!(pal.get("background-base-lowest").copied(), Some(0x1215_1cff));
        assert_eq!(pal.get("card-primary-bg").copied(), Some(0x1e24_3080));

        let mut backed = BTreeMap::new();
        backed.insert("app-frame-background".to_string(), 0x0000_0000);
        sanitize_unbacked_chrome_surfaces(&mut backed, true);
        assert_eq!(backed.get("app-frame-background").copied(), Some(0x0000_0000));
    }
}
