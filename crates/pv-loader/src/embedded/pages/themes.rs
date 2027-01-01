//! Themes / QuickCSS embedded GPUI settings tab.
//!
//! Redesigned to follow Discord's native appearance hierarchy and dynamically
//! adapt to Dark, Light, Midnight, Darker, and Nitro client themes via
//! `widgets::tokens::current_palette()`.

use std::path::Path;
use std::sync::Mutex;

use crate::embedded::gpui::{request_anim_frame, AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::style::{
    Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_SPACE_BETWEEN,
};
use crate::embedded::widgets::tokens::{
    current_palette, hsla_to_rgb_u8, text_on_bg, ThemePalette, WEIGHT_BOLD, WEIGHT_MEDIUM,
    WEIGHT_SEMIBOLD,
};
use crate::{host_state, list_local_themes, live_theme_colors, themes_dir};
use std::sync::atomic::Ordering;

/// Returns the active backdrop media filename from the in-memory studio cache,
/// falling back to scanning `custom-workspace/assets` (and caching the result)
/// so FPS/quality controls remain clickable immediately after a client restart.
pub(super) fn resolve_active_media_name() -> Option<String> {
    if let Some(name) = super::THEME_STUDIO_MEDIA.lock().ok().and_then(|g| g.clone()) {
        return Some(name);
    }
    let assets = super::studio_workspace_dir().join("assets");
    let found = std::fs::read_dir(assets).ok().and_then(|rd| {
        rd.flatten().find_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let l = name.to_ascii_lowercase();
            if l.ends_with(".png")
                || l.ends_with(".jpg")
                || l.ends_with(".jpeg")
                || l.ends_with(".webp")
                || l.ends_with(".bmp")
                || l.ends_with(".gif")
                || crate::video_backdrop::is_video_extension(&l)
            {
                Some(name)
            } else {
                None
            }
        })
    });
    if let Some(ref name) = found {
        if let Ok(mut m) = super::THEME_STUDIO_MEDIA.lock() {
            if m.is_none() {
                *m = Some(name.clone());
            }
        }
    }
    found
}

pub(super) fn resolve_active_media_display_name() -> Option<String> {
    let manifest_path = super::studio_workspace_dir().join("manifest.json");
    if let Ok(raw) = std::fs::read_to_string(&manifest_path) {
        if let Ok(manifest) = serde_json::from_str::<pv_core::ThemePackManifest>(&raw) {
            if let Some(disp) = manifest.background_display_name.filter(|s| !s.trim().is_empty()) {
                return Some(disp);
            }
        }
    }
    resolve_active_media_name().map(|s| {
        let fname = Path::new(&s)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&s)
            .to_string();
        // If manifest.json lacked `background_display_name`, look up the human-friendly
        // display_name from the shared Media Library by matching the workspace asset prefix
        // (`<id>_<hash8>.<ext>`).
        let items = pv_core::media_library::list_media_library(&crate::media_library_dir());
        for it in items {
            let short_hash = &it.hash[..it.hash.len().min(8)];
            if fname.starts_with(&format!("{}_{}.", it.id, short_hash))
                || fname == it.file_name
            {
                return it.display_name;
            }
        }
        fname
    })
}

use super::{
    build_icon_button, build_styled_button, label_text, label_text_semibold, styled_text, styled_text_weighted,
    StudioDraft, NITRO_CUSTOM_DRAFT, NITRO_PALETTE_TARGET, SECTION_NITRO_OPEN,
    SECTION_STUDIO_SLIDERS_OPEN, SECTION_VIDEO_VFX_OPEN, STUDIO_PALETTE_TARGET,
    STUDIO_PRESET_COUNT, THEME_COLOR_TARGETS, THEME_HEX_INPUT, THEME_HEX_INPUT_FOCUSED,
    THEME_PICKER_SWATCHES, THEME_PICKER_TARGET, THEME_PRESETS, THEME_STUDIO_DRAFT,
};

fn accent_matches(active: Option<&str>, hex: &str) -> bool {
    let Some(active) = active else {
        return false;
    };
    let normalized = active.trim().trim_start_matches('#').to_ascii_lowercase();
    let candidate = hex.trim_start_matches('#').to_ascii_lowercase();
    normalized.len() >= 6 && candidate.len() >= 6 && normalized[..6] == candidate[..6]
}

fn preset_index(base_theme: Option<&str>) -> usize {
    match base_theme.map(|s| s.to_ascii_lowercase()) {
        Some(ref name) if name == "dark" => 1,
        Some(ref name) if name == "light" => 2,
        Some(ref name) if name == "midnight" => 3,
        Some(ref name) if name == "darker" || name == "amoled" => 4,
        _ => 0,
    }
}

fn preset_preview_color(idx: usize, p: ThemePalette) -> Hsla {
    match idx {
        1 => Hsla::rgb(0x313338, 1.0), // Dark
        2 => Hsla::rgb(0xf2f3f5, 1.0), // Light
        3 => Hsla::rgb(0x0a0a0c, 1.0), // Midnight
        4 => Hsla::rgb(0x1e1f24, 1.0), // Darker
        _ => p.bg_accent,              // Default (native Discord)
    }
}

/// Compact card shell that follows the active Discord theme palette.
unsafe fn theme_card(
    b: &Builders,
    p: ThemePalette,
    title: &'static str,
    desc: Option<SharedString>,
    header_right: Option<AnySlot>,
    body: Vec<AnySlot>,
) -> AnySlot {
    let mut header_st = Style::row();
    header_st.align = Some(ALIGN_CENTER);
    header_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    header_st.gap = Some(12.0);
    header_st.width = Some(Length::Fraction(1.0));
    header_st.min_width = Some(Length::Px(0.0));

    let mut title_col_st = Style::column();
    title_col_st.gap = Some(3.0);
    title_col_st.grow = Some(1.0);
    title_col_st.shrink = Some(1.0);
    title_col_st.min_width = Some(Length::Px(0.0));
    let mut title_items = vec![label_text_semibold(b, title, 14.5, p.text_primary)];
    if let Some(d) = desc {
        title_items.push(styled_text(b, d, 12.0, p.text_muted));
    }
    let title_col = b.div_box(Some(true), Some(&title_col_st), None, title_items);

    let mut header_items = vec![title_col];
    if let Some(right) = header_right {
        header_items.push(right);
    }
    let header = b.div_box(Some(false), Some(&header_st), None, header_items);

    let mut all = Vec::with_capacity(body.len() + 1);
    all.push(header);
    all.extend(body);

    let mut card_st = Style::column();
    card_st.gap = Some(14.0);
    card_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
    card_st.radius = Some(10.0);
    card_st.background = Some(p.bg_card);
    card_st.border = Some((1.0, p.border_subtle));
    card_st.width = Some(Length::Fraction(1.0));
    card_st.min_width = Some(Length::Px(0.0));
    b.div_box(Some(true), Some(&card_st), None, all)
}

/// Subtle 1px horizontal divider inside cards to separate logical sections.
unsafe fn soft_divider(b: &Builders, p: ThemePalette) -> AnySlot {
    let mut st = Style::default();
    st.width = Some(Length::Fraction(1.0));
    st.height = Some(Length::Px(1.0));
    st.background = Some(p.border_subtle);
    b.div_box(None, Some(&st), None, Vec::new())
}

/// Small muted uppercase-style section label used inside multi-group cards.
unsafe fn sub_section_label(b: &Builders, p: ThemePalette, text: &'static str) -> AnySlot {
    styled_text_weighted(
        b,
        SharedString::of(text),
        11.5,
        p.text_muted,
        Some(WEIGHT_SEMIBOLD),
    )
}

fn now_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

#[derive(Clone, Copy)]
struct SectionAnimState {
    open: bool,
    start_ms: u64,
    from: f32,
    cur: f32,
}

impl SectionAnimState {
    const fn closed() -> Self {
        Self {
            open: false,
            start_ms: 0,
            from: 0.0,
            cur: 0.0,
        }
    }
}

static NITRO_SECTION_ANIM: Mutex<SectionAnimState> = Mutex::new(SectionAnimState::closed());
static STUDIO_SLIDERS_ANIM: Mutex<SectionAnimState> = Mutex::new(SectionAnimState::closed());
static VIDEO_VFX_ANIM: Mutex<SectionAnimState> = Mutex::new(SectionAnimState::closed());

fn section_anim_step(state: &Mutex<SectionAnimState>, open: bool) -> f32 {
    let target = if open { 1.0 } else { 0.0 };
    let Ok(mut st) = state.lock() else {
        return target;
    };
    let now = now_ms();
    if st.open != open {
        st.open = open;
        st.start_ms = now;
        st.from = st.cur;
    }
    if st.start_ms == 0 {
        st.cur = target;
        return target;
    }
    let elapsed = now.saturating_sub(st.start_ms) as f32;
    let duration = if open { 220.0 } else { 170.0 };
    let raw = (elapsed / duration).clamp(0.0, 1.0);
    let eased = ease_out_cubic(raw);
    st.cur = st.from + (target - st.from) * eased;
    if raw >= 1.0 {
        st.start_ms = 0;
        st.cur = target;
        return target;
    }
    request_anim_frame();
    st.cur
}

/// Compact inline expand/collapse toggle for long multi-option lists/grids.
unsafe fn multi_option_toggle(
    b: &Builders,
    p: ThemePalette,
    toggle_key: u64,
    expanded: bool,
    hidden_count: usize,
) -> AnySlot {
    let mut btn_st = Style::row();
    btn_st.align = Some(ALIGN_CENTER);
    btn_st.gap = Some(4.0);
    btn_st.padding = Some([4.0, 9.0, 4.0, 9.0]);
    btn_st.radius = Some(6.0);
    btn_st.background = Some(p.bg_input);
    btn_st.border = Some((1.0, p.border_subtle));
    btn_st.pointer = true;
    let label = if expanded {
        SharedString::of(crate::embedded::i18n::tr_collapse_all())
    } else {
        SharedString::from_owned(format!(
            "{} (+{})",
            crate::embedded::i18n::tr_expand_all(),
            hidden_count
        ))
    };
    let chev = if expanded {
        "icons/ChevronSmallUp.svg"
    } else {
        "icons/ChevronSmallDown.svg"
    };
    let mut items = vec![styled_text_weighted(
        b,
        label,
        11.5,
        p.text_muted,
        Some(WEIGHT_MEDIUM),
    )];
    if let Some(ic) = b.icon(chev, 14.0, p.text_muted) {
        items.push(ic);
    }
    b.div_box(
        Some(false),
        Some(&btn_st),
        Some((toggle_key, "pv_multi_opt_toggle")),
        items,
    )
}

/// Compact status tile used in the overview grid.
unsafe fn status_tile(
    b: &Builders,
    p: ThemePalette,
    label: &'static str,
    value: String,
    value_color: Hsla,
    swatch: Option<Hsla>,
) -> AnySlot {
    let mut st = Style::column();
    st.gap = Some(4.0);
    st.padding = Some([9.0, 12.0, 9.0, 12.0]);
    st.radius = Some(8.0);
    st.background = Some(p.bg_input);
    st.border = Some((1.0, p.border_subtle));
    st.grow = Some(1.0);
    st.shrink = Some(1.0);
    st.width = Some(Length::Fraction(0.5));
    st.min_width = Some(Length::Px(0.0));

    let lbl = label_text(b, label, 11.0, p.text_muted);

    let mut val_row_st = Style::row();
    val_row_st.align = Some(ALIGN_CENTER);
    val_row_st.gap = Some(6.0);
    let mut val_items = Vec::with_capacity(2);
    if let Some(dot_col) = swatch {
        let mut dot_st = Style::default();
        dot_st.width = Some(Length::Px(10.0));
        dot_st.height = Some(Length::Px(10.0));
        dot_st.min_width = Some(Length::Px(10.0));
        dot_st.min_height = Some(Length::Px(10.0));
        dot_st.radius = Some(5.0);
        dot_st.background = Some(dot_col);
        dot_st.border = Some((1.0, p.border_subtle));
        val_items.push(b.div_box(None, Some(&dot_st), None, Vec::new()));
    }
    val_items.push(styled_text_weighted(
        b,
        SharedString::from_owned(value),
        12.5,
        value_color,
        Some(WEIGHT_SEMIBOLD),
    ));
    let val_row = b.div_box(Some(false), Some(&val_row_st), None, val_items);

    b.div_box(Some(true), Some(&st), None, vec![lbl, val_row])
}

/// Selectable horizontal preset chip with live surface color preview dot.
unsafe fn preset_chip(
    b: &Builders,
    p: ThemePalette,
    idx: usize,
    label: &'static str,
    active: bool,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.gap = Some(8.0);
    st.padding = Some([8.0, 12.0, 8.0, 12.0]);
    st.radius = Some(8.0);
    st.background = Some(if active { p.bg_card_alt } else { p.bg_input });
    st.border = Some((
        if active { 1.5 } else { 1.0 },
        if active { p.bg_accent } else { p.border_subtle },
    ));
    st.pointer = true;

    let mut dot_st = Style::default();
    dot_st.width = Some(Length::Px(14.0));
    dot_st.height = Some(Length::Px(14.0));
    dot_st.min_width = Some(Length::Px(14.0));
    dot_st.min_height = Some(Length::Px(14.0));
    dot_st.radius = Some(7.0);
    dot_st.background = Some(preset_preview_color(idx, p));
    dot_st.border = Some((1.0, p.border_subtle));
    let dot = b.div_box(None, Some(&dot_st), None, Vec::new());

    let txt = styled_text_weighted(
        b,
        SharedString::of(label),
        12.5,
        if active { p.text_primary } else { p.text_muted },
        Some(if active { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM }),
    );

    let mut children = vec![dot, txt];
    if active {
        if let Some(ic) = b.icon("icons/CheckmarkSmallBold.svg", 13.0, p.bg_accent) {
            children.push(ic);
        }
    }
    b.div_box(
        Some(false),
        Some(&st),
        Some((KEY_THEME_PRESET_BASE + idx as u64, "pv_theme_preset")),
        children,
    )
}

/// Parsed metadata + visual preview parameters for a `.theme.css` / `.pvtheme` file.
#[derive(Clone)]
struct CachedThemePreviewMeta {
    modified_secs: u64,
    preview_epoch: u64,
    display_name: String,
    author: Option<String>,
    file_name: String,
    accent_rgba: u32,
    tint_rgba: u32,
    tint_alpha_pct: u8,
    panel_rgba: u32,
    blur_px: u8,
    padding_px: u8,
    roundness_px: u8,
    serverlist_pct: u8,
    left_pct: u8,
    middle_pct: u8,
    right_pct: u8,
    overlay_pct: u8,
    msg_alpha_pct: u8,
    composer_alpha_pct: u8,
    user_panel_pct: u8,
    border_alpha_pct: u8,
    is_video_bg: bool,
    video_url: Option<String>,
    bg_image_path: Option<String>,
}

static THEME_META_CACHE: std::sync::OnceLock<
    Mutex<std::collections::HashMap<String, CachedThemePreviewMeta>>,
> = std::sync::OnceLock::new();

fn parse_bd_header_tag(css: &str, tag: &str) -> Option<String> {
    for line in css.lines().take(48) {
        let trimmed = line.trim().trim_start_matches("/*").trim_start_matches('*').trim();
        if let Some(rest) = trimmed.strip_prefix(tag) {
            if rest.is_empty() || rest.starts_with(char::is_whitespace) {
                let val = rest.trim().trim_end_matches("*/").trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

fn cached_theme_preview_meta(path: &Path, p: ThemePalette) -> CachedThemePreviewMeta {
    let key = path.to_string_lossy().to_string();
    let modified_secs = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let lock = THEME_META_CACHE.get_or_init(|| Mutex::new(std::collections::HashMap::new()));
    let preview_epoch = crate::backdrop::preview_ready_epoch();
    if let Ok(guard) = lock.lock() {
        if let Some(hit) = guard.get(&key) {
            if hit.modified_secs == modified_secs && hit.preview_epoch == preview_epoch {
                return hit.clone();
            }
        }
    }

    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("theme.css")
        .to_string();
    let mut display_name = file_name
        .trim_end_matches(".pvtheme.zip")
        .trim_end_matches(".pvtheme")
        .trim_end_matches(".theme.css")
        .trim_end_matches(".css")
        .to_string();
    let mut author = None;
    let mut css_text = String::new();

    if pv_core::is_theme_pack_path(path) {
        let pack_cache = crate::backdrop::cache_dir().join("themepacks");
        if let Ok(pack) = pv_core::load_theme_pack(path, &pack_cache) {
            if !pack.manifest.name.trim().is_empty() {
                display_name = pack.manifest.name.trim().to_string();
            }
            if !pack.manifest.author.trim().is_empty() {
                author = Some(pack.manifest.author.trim().to_string());
            }
            css_text = pack.css_text;
        }
    } else if let Ok(raw) = std::fs::read_to_string(path) {
        if let Some(n) = parse_bd_header_tag(&raw, "@name") {
            display_name = n;
        }
        author = parse_bd_header_tag(&raw, "@author");
        css_text = if let Some(parent) = path.parent() {
            pv_core::rewrite_css_asset_urls(&raw, parent)
        } else {
            raw
        };
    }

    let vars = pv_core::parse_css_color_vars_for_theme(&css_text, Some("dark"));
    let bd = pv_core::parse_css_backdrop_config(&css_text, Some("dark"));
    let tint = pv_core::parse_css_tint_surface_config(&css_text, Some("dark"));

    let default_accent = crate::embedded::widgets::tokens::hsla_to_rgb_u8(p.bg_accent);
    let default_accent_rgba = ((default_accent.0 as u32) << 24)
        | ((default_accent.1 as u32) << 16)
        | ((default_accent.2 as u32) << 8)
        | 0xff;
    let accent_rgba = vars
        .get("accent-color")
        .or_else(|| vars.get("accentcolor"))
        .or_else(|| vars.get("accentcolour"))
        .or_else(|| vars.get("accent-colour"))
        .or_else(|| vars.get("main-color"))
        .or_else(|| vars.get("main-colour"))
        .or_else(|| vars.get("gradient-primary"))
        .or_else(|| vars.get("brand-experiment"))
        .or_else(|| vars.get("brand-500"))
        .or_else(|| vars.get("accent-1"))
        .or_else(|| vars.get("primary-color"))
        .or_else(|| vars.get("theme-color"))
        .copied()
        .unwrap_or(default_accent_rgba);

    let is_video_bg = bd
        .as_ref()
        .is_some_and(|b| crate::video_backdrop::is_video_extension(&b.image_url));
    let video_url = if is_video_bg {
        bd.as_ref().map(|b| b.image_url.clone())
    } else {
        None
    };
    let bg_image_path = bd
        .as_ref()
        .and_then(crate::backdrop::ensure_cached_preview_image);

    let solid_bg = vars
        .get("background-base-low")
        .or_else(|| vars.get("background-primary"))
        .or_else(|| vars.get("background-base-lowest"))
        .or_else(|| vars.get("background-secondary"))
        .copied()
        .unwrap_or(0x2b2d_31ff);

    let tint_rgba = bd
        .as_ref()
        .and_then(|b| b.tint_colour)
        .or_else(|| tint.as_ref().map(|t| t.tint_colour))
        .unwrap_or_else(|| if bg_image_path.is_some() { 0x1e29_3bff } else { solid_bg });
    let tint_alpha_pct = if bd.is_some() {
        if bg_image_path.is_some() {
            bd.as_ref()
                .map(|b| (b.tint_brightness * 100.0).round().clamp(0.0, 85.0) as u8)
                .unwrap_or(0)
        } else {
            95
        }
    } else {
        tint.as_ref()
            .map(|t| (t.tint_brightness * 100.0).round().clamp(75.0, 100.0) as u8)
            .unwrap_or(100)
    };

    let meta = CachedThemePreviewMeta {
        modified_secs,
        preview_epoch,
        display_name,
        author,
        file_name,
        accent_rgba,
        tint_rgba,
        tint_alpha_pct,
        panel_rgba: tint
            .as_ref()
            .and_then(|t| t.user_panel_bg)
            .or_else(|| vars.get("pv-user-panel-bg").copied())
            .or_else(|| vars.get("background-secondary-alt").copied())
            .unwrap_or(0x1617_1cff),
        blur_px: bd.as_ref().map(|b| b.blur_px.round().clamp(0.0, 30.0) as u8).unwrap_or(4),
        padding_px: bd.as_ref().map(|b| b.window_padding_px.round().clamp(0.0, 32.0) as u8).unwrap_or(6),
        roundness_px: bd.as_ref().map(|b| b.window_roundness_px.round().clamp(0.0, 24.0) as u8).unwrap_or(8),
        serverlist_pct: bd
            .as_ref()
            .map(|b| (b.serverlist_brightness * 65.0).round().clamp(0.0, 92.0) as u8)
            .or_else(|| tint.as_ref().map(|t| (t.serverlist_brightness * 65.0).round().clamp(0.0, 92.0) as u8))
            .unwrap_or(52),
        left_pct: bd
            .as_ref()
            .map(|b| (b.left_brightness * 58.0).round().clamp(0.0, 88.0) as u8)
            .or_else(|| tint.as_ref().map(|t| (t.left_brightness * 58.0).round().clamp(0.0, 88.0) as u8))
            .unwrap_or(44),
        middle_pct: bd
            .as_ref()
            .map(|b| (b.middle_brightness * 28.0).round().clamp(0.0, 72.0) as u8)
            .or_else(|| tint.as_ref().map(|t| (t.middle_brightness * 28.0).round().clamp(0.0, 72.0) as u8))
            .unwrap_or(28),
        right_pct: bd
            .as_ref()
            .map(|b| (b.right_brightness * 28.0).round().clamp(0.0, 72.0) as u8)
            .or_else(|| tint.as_ref().map(|t| (t.right_brightness * 28.0).round().clamp(0.0, 72.0) as u8))
            .unwrap_or(18),
        overlay_pct: bd
            .as_ref()
            .map(|b| (b.overlay_brightness * 100.0).round().clamp(0.0, 100.0) as u8)
            .or_else(|| tint.as_ref().map(|t| (t.overlay_brightness * 100.0).round().clamp(0.0, 100.0) as u8))
            .unwrap_or(75),
        msg_alpha_pct: tint
            .as_ref()
            .map(|t| (t.message_opacity * 100.0).round().clamp(0.0, 80.0) as u8)
            .unwrap_or(18),
        composer_alpha_pct: tint
            .as_ref()
            .map(|t| (t.composer_opacity * 100.0).round().clamp(0.0, 100.0) as u8)
            .unwrap_or(65),
        user_panel_pct: tint
            .as_ref()
            .map(|t| (t.user_panel_opacity * 100.0).round().clamp(0.0, 100.0) as u8)
            .unwrap_or(95),
        border_alpha_pct: tint
            .as_ref()
            .map(|t| (t.border_opacity * 100.0).round().clamp(0.0, 60.0) as u8)
            .unwrap_or(16),
        is_video_bg,
        video_url,
        bg_image_path,
    };

    if let Ok(mut guard) = lock.lock() {
        guard.insert(key, meta.clone());
    }
    meta
}

/// Grid card for `.theme.css` / `.pvtheme` with a live miniature Discord preview.
unsafe fn theme_file_grid_card(
    b: &Builders,
    p: ThemePalette,
    path: &Path,
    active: bool,
    key: u64,
) -> AnySlot {
    let meta = cached_theme_preview_meta(path, p);
    let is_pack = pv_core::is_theme_pack_path(path);
    let mut card_st = Style::column();
    card_st.width = Some(Length::Px(292.0));
    card_st.min_width = Some(Length::Px(250.0));
    card_st.grow = Some(1.0);
    card_st.padding = Some([12.0, 12.0, 12.0, 12.0]);
    card_st.gap = Some(10.0);
    card_st.radius = Some(12.0);
    card_st.background = Some(if active { p.bg_card_alt } else { p.bg_card });
    card_st.border = Some((
        if active { 2.0 } else { 1.0 },
        if active { p.bg_accent } else { p.border_subtle },
    ));
    card_st.pointer = true;

    let spec = MiniPreviewSpec {
        width: 266.0,
        height: 152.0,
        scale: 0.46,
        padding_px: meta.padding_px,
        roundness_px: meta.roundness_px,
        border_alpha_pct: meta.border_alpha_pct,
        serverlist_pct: meta.serverlist_pct,
        left_pct: meta.left_pct,
        middle_pct: meta.middle_pct,
        right_pct: meta.right_pct,
        overlay_pct: meta.overlay_pct,
        msg_alpha_pct: meta.msg_alpha_pct,
        composer_alpha_pct: meta.composer_alpha_pct,
        user_panel_pct: meta.user_panel_pct,
        msg_spacing_px: 6,
        avatar_round_pct: 50,
        tint_rgba: meta.tint_rgba,
        tint_alpha_pct: meta.tint_alpha_pct,
        panel_rgba: meta.panel_rgba,
        accent_rgba: meta.accent_rgba,
        bg_image_path: if meta.is_video_bg {
            meta.video_url
                .as_deref()
                .and_then(crate::video_backdrop::ensure_video_poster_preview)
                .or(meta.bg_image_path)
        } else {
            meta.bg_image_path
        },
        nitro_gradient: None,
        highlight_target: None,
        panel_overrides: None,
        card_alpha_pct: None,
        header_alpha_pct: None,
        hover_alpha_pct: None,
        interactive: false,
    };
    let preview = render_discord_mini_preview(b, p, spec);

    let mut preview_wrap_st = Style::row();
    preview_wrap_st.width = Some(Length::Fraction(1.0));
    preview_wrap_st.justify = Some(JUSTIFY_CENTER);
    preview_wrap_st.align = Some(ALIGN_CENTER);
    preview_wrap_st.radius = Some(8.0);
    preview_wrap_st.clip = true;
    let preview_wrap = b.div_box(Some(false), Some(&preview_wrap_st), None, vec![preview]);

    let mut tags_row_st = Style::row();
    tags_row_st.align = Some(ALIGN_CENTER);
    tags_row_st.gap = Some(5.0);
    let mut tag_pills = Vec::new();
    let kind_label = if is_pack { "PACK" } else { "CSS" };
    let mut kind_st = Style::row();
    kind_st.padding = Some([2.0, 6.0, 2.0, 6.0]);
    kind_st.radius = Some(4.0);
    kind_st.background = Some(p.bg_pill);
    tag_pills.push(b.div_box(
        Some(false),
        Some(&kind_st),
        None,
        vec![styled_text_weighted(
            b,
            SharedString::of(kind_label),
            9.5,
            p.text_muted,
            Some(WEIGHT_BOLD),
        )],
    ));
    if meta.is_video_bg {
        let mut vid_st = Style::row();
        vid_st.padding = Some([2.0, 6.0, 2.0, 6.0]);
        vid_st.radius = Some(4.0);
        vid_st.background = Some(p.bg_accent.with_alpha(0.22));
        tag_pills.push(b.div_box(
            Some(false),
            Some(&vid_st),
            None,
            vec![styled_text_weighted(
                b,
                SharedString::of("VIDEO"),
                9.5,
                p.bg_accent,
                Some(WEIGHT_BOLD),
            )],
        ));
    }
    let tags_row = b.div_box(Some(false), Some(&tags_row_st), None, tag_pills);

    let mut foot_st = Style::row();
    foot_st.align = Some(ALIGN_CENTER);
    foot_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    foot_st.gap = Some(8.0);
    foot_st.width = Some(Length::Fraction(1.0));

    let mut info_st = Style::column();
    info_st.gap = Some(3.0);
    info_st.grow = Some(1.0);
    info_st.shrink = Some(1.0);
    info_st.min_width = Some(Length::Px(0.0));
    let sub_text = if let Some(ref auth) = meta.author {
        format!("{auth} · {}", meta.file_name)
    } else {
        meta.file_name
    };
    let info = b.div_box(
        Some(true),
        Some(&info_st),
        None,
        vec![
            tags_row,
            styled_text_weighted(
                b,
                SharedString::from_owned(meta.display_name),
                13.5,
                p.text_primary,
                Some(WEIGHT_SEMIBOLD),
            ),
            styled_text(b, SharedString::from_owned(sub_text), 11.0, p.text_muted),
        ],
    );

    let mut badge_st = Style::row();
    badge_st.align = Some(ALIGN_CENTER);
    badge_st.gap = Some(4.0);
    badge_st.padding = Some([5.0, 10.0, 5.0, 10.0]);
    badge_st.radius = Some(7.0);
    badge_st.background = Some(if active { p.bg_accent } else { p.bg_pill });
    badge_st.shrink = Some(0.0);
    let mut badge_items = Vec::with_capacity(2);
    if active {
        if let Some(ic) = b.icon("icons/CheckmarkSmallBold.svg", 12.0, p.text_on_accent) {
            badge_items.push(ic);
        }
    }
    badge_items.push(styled_text_weighted(
        b,
        SharedString::of(if active {
            crate::embedded::i18n::tr_theme_card_active_badge()
        } else {
            crate::embedded::i18n::tr_theme_card_click_apply()
        }),
        11.0,
        if active {
            p.text_on_accent
        } else {
            p.text_primary
        },
        Some(WEIGHT_SEMIBOLD),
    ));
    let badge = b.div_box(Some(false), Some(&badge_st), None, badge_items);
    let foot = b.div_box(Some(false), Some(&foot_st), None, vec![info, badge]);

    b.div_box(
        Some(true),
        Some(&card_st),
        Some((key, "pv_theme_file")),
        vec![preview_wrap, foot],
    )
}

fn target_color_pair(
    target_idx: usize,
    p: ThemePalette,
    accent_hex: Option<&str>,
    colors: &std::collections::BTreeMap<String, String>,
) -> (Option<String>, Hsla) {
    let slot = THEME_COLOR_TARGETS.get(target_idx).copied().flatten();
    let configured = match slot {
        None => accent_hex.map(|s| s.to_string()),
        Some(tok) => colors.get(tok).cloned(),
    };
    let effective = configured
        .as_deref()
        .and_then(pv_core::config::parse_hex_rgba)
        .map(|rgba| Hsla::rgba(rgba).with_alpha(1.0))
        .unwrap_or(match target_idx {
            1 => p.bg_surface,
            2 => p.bg_card,
            3 => p.bg_input,
            4 => p.text_primary,
            5 => p.text_muted,
            6 => p.text_link,
            7 => p.border_subtle,
            _ => p.bg_accent,
        });
    (configured, effective)
}

/// Selectable target chip for the custom color picker.
unsafe fn target_chip(
    b: &Builders,
    p: ThemePalette,
    idx: usize,
    label: &'static str,
    active: bool,
    dot_color: Hsla,
    has_override: bool,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.gap = Some(6.0);
    st.padding = Some([6.0, 10.0, 6.0, 10.0]);
    st.radius = Some(7.0);
    st.background = Some(if active { p.bg_card_alt } else { p.bg_input });
    st.border = Some((
        if active { 1.5 } else { 1.0 },
        if active {
            p.bg_accent
        } else if has_override {
            p.text_muted
        } else {
            p.border_subtle
        },
    ));
    st.pointer = true;

    let mut dot_st = Style::default();
    dot_st.width = Some(Length::Px(11.0));
    dot_st.height = Some(Length::Px(11.0));
    dot_st.min_width = Some(Length::Px(11.0));
    dot_st.min_height = Some(Length::Px(11.0));
    dot_st.radius = Some(6.0);
    dot_st.background = Some(dot_color);
    dot_st.border = Some((1.0, p.border_subtle));
    let dot = b.div_box(None, Some(&dot_st), None, Vec::new());

    let txt = styled_text_weighted(
        b,
        SharedString::of(label),
        12.0,
        if active { p.text_primary } else { p.text_muted },
        Some(if active { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM }),
    );
    let mut children = vec![dot, txt];
    if has_override && !active {
        if let Some(ic) = b.icon("icons/CheckmarkSmallBold.svg", 11.0, p.bg_accent) {
            children.push(ic);
        }
    }
    b.div_box(
        Some(false),
        Some(&st),
        Some((KEY_THEME_TARGET_BASE + idx as u64, "pv_theme_target")),
        children,
    )
}

/// Row of clickable curated color swatches (Discord + Nitro hues).
unsafe fn picker_swatches_with_key(
    b: &Builders,
    p: ThemePalette,
    active_hex: Option<&str>,
    key_base: u64,
) -> AnySlot {
    let mut row_st = Style::row();
    row_st.wrap = true;
    row_st.align = Some(ALIGN_CENTER);
    row_st.gap = Some(8.0);
    let mut items = Vec::with_capacity(THEME_PICKER_SWATCHES.len());
    for (idx, hex) in THEME_PICKER_SWATCHES.iter().enumerate() {
        let active = accent_matches(active_hex, hex);
        let rgb = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
        let swatch_bg = Hsla::rgb(rgb, 1.0);
        let mut st = Style::row();
        st.align = Some(ALIGN_CENTER);
        st.justify = Some(JUSTIFY_CENTER);
        st.width = Some(Length::Px(30.0));
        st.height = Some(Length::Px(30.0));
        st.min_width = Some(Length::Px(30.0));
        st.min_height = Some(Length::Px(30.0));
        st.radius = Some(15.0);
        st.background = Some(swatch_bg);
        st.border = Some(if active {
            (2.5, p.text_primary)
        } else {
            (1.0, p.border_subtle)
        });
        st.pointer = true;
        let mut children = Vec::new();
        if active {
            if let Some(ic) = b.icon("icons/CheckmarkSmallBold.svg", 14.0, text_on_bg(swatch_bg)) {
                children.push(ic);
            }
        }
        items.push(b.div_box(
            Some(false),
            Some(&st),
            Some((key_base + idx as u64, "pv_picker_swatch")),
            children,
        ));
    }
    b.div_box(Some(false), Some(&row_st), None, items)
}

unsafe fn picker_swatches(b: &Builders, p: ThemePalette, active_hex: Option<&str>) -> AnySlot {
    picker_swatches_with_key(b, p, active_hex, KEY_THEME_PICKER_SWATCH_BASE)
}

/// Interactive 16-segment color-ramp slider row for a single RGB channel.
unsafe fn rgb_slider_row_with_keys(
    b: &Builders,
    p: ThemePalette,
    ch: usize,
    label: &'static str,
    rgb: (u8, u8, u8),
    dec_base: u64,
    inc_base: u64,
    step_base: u64,
    track_base: u64,
) -> AnySlot {
    let (r, g, bl) = rgb;
    let cur_val = match ch {
        0 => r,
        1 => g,
        _ => bl,
    };
    let active_seg = ((cur_val as u16 + 8) / 17).min(15) as usize;

    let mut row_st = Style::row();
    row_st.align = Some(ALIGN_CENTER);
    row_st.gap = Some(8.0);
    row_st.width = Some(Length::Fraction(1.0));
    row_st.min_width = Some(Length::Px(0.0));

    let mut lbl_st = Style::row();
    lbl_st.width = Some(Length::Px(16.0));
    lbl_st.min_width = Some(Length::Px(16.0));
    let lbl = b.div_box(
        Some(false),
        Some(&lbl_st),
        None,
        vec![styled_text_weighted(
            b,
            SharedString::of(label),
            12.0,
            p.text_muted,
            Some(WEIGHT_SEMIBOLD),
        )],
    );

    let step_btn = |key: u64, icon: &'static str, eid: &'static str| -> AnySlot {
        let mut bst = Style::row();
        bst.align = Some(ALIGN_CENTER);
        bst.justify = Some(JUSTIFY_CENTER);
        bst.width = Some(Length::Px(24.0));
        bst.height = Some(Length::Px(24.0));
        bst.min_width = Some(Length::Px(24.0));
        bst.min_height = Some(Length::Px(24.0));
        bst.radius = Some(6.0);
        bst.background = Some(p.bg_input);
        bst.border = Some((1.0, p.border_subtle));
        bst.pointer = true;
        let children = b.icon(icon, 12.0, p.text_primary).into_iter().collect();
        b.div_box(Some(false), Some(&bst), Some((key, eid)), children)
    };

    let dec_btn = step_btn(dec_base + ch as u64, "icons/Minus.svg", "pv_rgb_dec");
    let inc_btn = step_btn(inc_base + ch as u64, "icons/PlusSmall.svg", "pv_rgb_inc");

    let mut track_st = Style::row();
    track_st.align = Some(ALIGN_CENTER);
    track_st.gap = Some(2.0);
    track_st.grow = Some(1.0);
    track_st.shrink = Some(1.0);
    track_st.height = Some(Length::Px(26.0));
    track_st.min_width = Some(Length::Px(0.0));
    track_st.pointer = true;
    let mut segs = Vec::with_capacity(16);
    for seg in 0..16usize {
        let v = (seg * 17) as u8;
        let (sr, sg, sb) = match ch {
            0 => (v, g, bl),
            1 => (r, v, bl),
            _ => (r, g, v),
        };
        let packed = ((sr as u32) << 16) | ((sg as u32) << 8) | (sb as u32);
        let selected = seg == active_seg;
        let mut sst = Style::default();
        sst.grow = Some(1.0);
        sst.shrink = Some(1.0);
        sst.height = Some(Length::Px(if selected { 22.0 } else { 16.0 }));
        sst.min_width = Some(Length::Px(8.0));
        sst.radius = Some(if selected { 4.0 } else { 3.0 });
        sst.background = Some(Hsla::rgb(packed, 1.0));
        sst.border = Some(if selected {
            (2.0, p.text_primary)
        } else {
            (0.5, p.border_subtle)
        });
        sst.pointer = true;
        let key = step_base + (ch * 16 + seg) as u64;
        segs.push(b.div_box(None, Some(&sst), Some((key, "pv_rgb_seg")), Vec::new()));
    }
    let track = b.div_box(
        Some(false),
        Some(&track_st),
        Some((track_base + ch as u64, "pv_rgb_track")),
        segs,
    );

    let mut val_st = Style::row();
    val_st.justify = Some(JUSTIFY_CENTER);
    val_st.width = Some(Length::Px(32.0));
    val_st.min_width = Some(Length::Px(32.0));
    let val_box = b.div_box(
        Some(false),
        Some(&val_st),
        None,
        vec![styled_text_weighted(
            b,
            SharedString::from_owned(cur_val.to_string()),
            11.5,
            p.text_primary,
            Some(WEIGHT_MEDIUM),
        )],
    );

    b.div_box(
        Some(false),
        Some(&row_st),
        None,
        vec![lbl, dec_btn, track, inc_btn, val_box],
    )
}

unsafe fn rgb_slider_row(
    b: &Builders,
    p: ThemePalette,
    ch: usize,
    label: &'static str,
    rgb: (u8, u8, u8),
) -> AnySlot {
    rgb_slider_row_with_keys(
        b,
        p,
        ch,
        label,
        rgb,
        KEY_THEME_RGB_DEC_BASE,
        KEY_THEME_RGB_INC_BASE,
        KEY_THEME_RGB_STEP_BASE,
        KEY_THEME_RGB_TRACK_BASE,
    )
}

/// Compact switch pill without a wrapping row box, suitable for card headers.
unsafe fn themed_switch_pill(
    b: &Builders,
    p: ThemePalette,
    on: bool,
    key: u64,
    elem_id: &'static str,
) -> AnySlot {
    let mut pill_st = Style::row();
    pill_st.align = Some(ALIGN_CENTER);
    pill_st.width = Some(Length::Px(42.0));
    pill_st.height = Some(Length::Px(24.0));
    pill_st.min_width = Some(Length::Px(42.0));
    pill_st.min_height = Some(Length::Px(24.0));
    pill_st.radius = Some(12.0);
    pill_st.padding = Some([3.0, 3.0, 3.0, 3.0]);
    pill_st.background = Some(if on { p.bg_accent } else { p.bg_pill });
    pill_st.border = Some((1.0, if on { p.bg_accent } else { p.border_subtle }));
    pill_st.shrink = Some(0.0);
    pill_st.pointer = true;

    let mut knob_st = Style::default();
    knob_st.width = Some(Length::Px(16.0));
    knob_st.height = Some(Length::Px(16.0));
    knob_st.min_width = Some(Length::Px(16.0));
    knob_st.min_height = Some(Length::Px(16.0));
    knob_st.radius = Some(8.0);
    knob_st.background = Some(if on { p.text_on_accent } else { p.text_muted });
    if on {
        knob_st.margin = Some([0.0, 0.0, 0.0, 18.0]);
    }
    let knob = b.div_box(None, Some(&knob_st), None, Vec::new());
    b.div_box(Some(false), Some(&pill_st), Some((key, elem_id)), vec![knob])
}

/// Custom theme-aware toggle switch so Light/Dark/Nitro contrast is always sharp.
unsafe fn themed_toggle_row(
    b: &Builders,
    p: ThemePalette,
    label: &'static str,
    on: bool,
    key: u64,
    elem_id: &'static str,
) -> AnySlot {
    let mut row_st = Style::row();
    row_st.align = Some(ALIGN_CENTER);
    row_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    row_st.gap = Some(12.0);
    row_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
    row_st.radius = Some(8.0);
    row_st.background = Some(p.bg_input);
    row_st.border = Some((1.0, p.border_subtle));
    row_st.width = Some(Length::Fraction(1.0));
    row_st.min_width = Some(Length::Px(0.0));
    row_st.pointer = true;

    let lbl = styled_text_weighted(
        b,
        SharedString::of(label),
        13.0,
        p.text_primary,
        Some(WEIGHT_MEDIUM),
    );

    let mut pill_st = Style::row();
    pill_st.align = Some(ALIGN_CENTER);
    pill_st.width = Some(Length::Px(42.0));
    pill_st.height = Some(Length::Px(24.0));
    pill_st.min_width = Some(Length::Px(42.0));
    pill_st.min_height = Some(Length::Px(24.0));
    pill_st.radius = Some(12.0);
    pill_st.padding = Some([3.0, 3.0, 3.0, 3.0]);
    pill_st.background = Some(if on { p.bg_accent } else { p.bg_pill });
    pill_st.border = Some((1.0, if on { p.bg_accent } else { p.border_subtle }));
    pill_st.shrink = Some(0.0);

    let mut knob_st = Style::default();
    knob_st.width = Some(Length::Px(16.0));
    knob_st.height = Some(Length::Px(16.0));
    knob_st.min_width = Some(Length::Px(16.0));
    knob_st.min_height = Some(Length::Px(16.0));
    knob_st.radius = Some(8.0);
    knob_st.background = Some(if on { p.text_on_accent } else { p.text_muted });
    if on {
        knob_st.margin = Some([0.0, 0.0, 0.0, 18.0]);
    }
    let knob = b.div_box(None, Some(&knob_st), None, Vec::new());
    let pill = b.div_box(Some(false), Some(&pill_st), None, vec![knob]);

    b.div_box(Some(false), Some(&row_st), Some((key, elem_id)), vec![lbl, pill])
}

unsafe fn segmented_subtab(
    b: &Builders,
    p: ThemePalette,
    label: &'static str,
    active: bool,
    key: u64,
    elem_id: &'static str,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.justify = Some(JUSTIFY_CENTER);
    st.padding = Some([7.0, 16.0, 7.0, 16.0]);
    st.radius = Some(6.0);
    st.background = Some(if active { p.bg_accent } else { p.bg_input });
    st.pointer = true;
    let fg = if active { p.text_on_accent } else { p.text_muted };
    let txt = styled_text_weighted(
        b,
        SharedString::of(label),
        12.5,
        fg,
        Some(if active { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM }),
    );
    b.div_box(Some(false), Some(&st), Some((key, elem_id)), vec![txt])
}

#[derive(Clone, Copy)]
struct SliderAnimState {
    cur: f32,
    target: f32,
    last_ms: u64,
    dragging: bool,
}

static SLIDER_ANIM_MAP: Mutex<Option<std::collections::HashMap<u64, SliderAnimState>>> =
    Mutex::new(None);

fn slider_anim_step(track_key: u64, target: f32, is_dragging: bool) -> f32 {
    let tgt = target.clamp(0.0, 1.0);
    let now = now_ms();
    let Ok(mut guard) = SLIDER_ANIM_MAP.lock() else {
        return tgt;
    };
    let map = guard.get_or_insert_with(std::collections::HashMap::new);
    let st = map.entry(track_key).or_insert(SliderAnimState {
        cur: tgt,
        target: tgt,
        last_ms: now,
        dragging: is_dragging,
    });
    if is_dragging {
        // Keep the knob locked smoothly to the pointer during active drags.
        st.cur = tgt;
        st.target = tgt;
        st.last_ms = now;
        st.dragging = true;
        return tgt;
    }
    st.dragging = false;
    let dt = now.saturating_sub(st.last_ms).clamp(1, 50) as f32;
    st.last_ms = now;
    st.target = tgt;
    let diff = tgt - st.cur;
    if diff.abs() <= 0.002 {
        st.cur = tgt;
        return tgt;
    }
    // Exponential ease-out (~110ms settle) for crisp, fluid knob motion.
    let alpha = (1.0 - (-dt / 42.0).exp()).clamp(0.08, 0.85);
    st.cur += diff * alpha;
    if (tgt - st.cur).abs() <= 0.002 {
        st.cur = tgt;
        return tgt;
    }
    request_anim_frame();
    st.cur
}

unsafe fn studio_slider_track(
    b: &Builders,
    p: ThemePalette,
    frac: f32,
    active: bool,
    track_key: u64,
    elem_id: &'static str,
) -> AnySlot {
    let is_dragging = super::win32_input::active_slider_track_key() == Some(track_key);
    let f = slider_anim_step(track_key, frac, is_dragging);
    let mut track_st = Style::row();
    track_st.align = Some(ALIGN_CENTER);
    track_st.grow = Some(1.0);
    track_st.shrink = Some(1.0);
    track_st.height = Some(Length::Px(26.0));
    track_st.min_width = Some(Length::Px(80.0));
    track_st.pointer = true;

    let bar_h = if is_dragging { 8.0 } else { 6.0 };
    let bar_r = bar_h * 0.5;
    let mut left_st = Style::default();
    left_st.width = Some(Length::Px(0.0));
    left_st.grow = Some(f.max(0.001));
    left_st.shrink = Some(1.0);
    left_st.height = Some(Length::Px(bar_h));
    left_st.corners = Some([bar_r, 0.0, 0.0, bar_r]);
    left_st.background = Some(if active || is_dragging { p.bg_accent } else { p.text_muted });

    let knob_sz = if is_dragging { 18.0 } else { 14.0 };
    let mut knob_st = Style::default();
    knob_st.width = Some(Length::Px(knob_sz));
    knob_st.height = Some(Length::Px(knob_sz));
    knob_st.min_width = Some(Length::Px(knob_sz));
    knob_st.min_height = Some(Length::Px(knob_sz));
    knob_st.shrink = Some(0.0);
    knob_st.radius = Some(knob_sz * 0.5);
    knob_st.background = Some(p.text_primary);
    knob_st.border = Some((
        if is_dragging { 3.0 } else { 2.0 },
        if active || is_dragging { p.bg_accent } else { p.text_muted },
    ));

    let mut right_st = Style::default();
    right_st.width = Some(Length::Px(0.0));
    right_st.grow = Some((1.0 - f).max(0.001));
    right_st.shrink = Some(1.0);
    right_st.height = Some(Length::Px(bar_h));
    right_st.corners = Some([0.0, bar_r, bar_r, 0.0]);
    right_st.background = Some(p.bg_input);
    right_st.border = Some((0.5, p.border_subtle));

    b.div_box(
        Some(false),
        Some(&track_st),
        Some((track_key, elem_id)),
        vec![
            b.div_box(None, Some(&left_st), None, Vec::new()),
            b.div_box(None, Some(&knob_st), None, Vec::new()),
            b.div_box(None, Some(&right_st), None, Vec::new()),
        ],
    )
}

unsafe fn studio_reset_icon_btn(
    b: &Builders,
    p: ThemePalette,
    key: u64,
    elem_id: &'static str,
    edited: bool,
) -> AnySlot {
    let mut bst = Style::row();
    bst.align = Some(ALIGN_CENTER);
    bst.justify = Some(JUSTIFY_CENTER);
    bst.width = Some(Length::Px(24.0));
    bst.height = Some(Length::Px(24.0));
    bst.min_width = Some(Length::Px(24.0));
    bst.min_height = Some(Length::Px(24.0));
    bst.radius = Some(6.0);
    bst.background = Some(if edited { p.bg_pill } else { p.bg_input });
    bst.border = Some((1.0, if edited { p.bg_accent } else { p.border_subtle }));
    bst.pointer = true;
    let tint = if edited { p.text_primary } else { p.text_muted };
    let children = b.icon("icons/Undo.svg", 12.0, tint).into_iter().collect();
    b.div_box(Some(false), Some(&bst), Some((key, elem_id)), children)
}

unsafe fn studio_stepper_row(
    b: &Builders,
    p: ThemePalette,
    idx: usize,
    value: u8,
    min_val: u8,
    max_val: u8,
    unit: &'static str,
    edited: bool,
) -> AnySlot {
    let mut row_st = Style::row();
    row_st.align = Some(ALIGN_CENTER);
    row_st.gap = Some(8.0);
    row_st.width = Some(Length::Fraction(1.0));
    row_st.min_width = Some(Length::Px(0.0));

    let mut lbl_st = Style::row();
    lbl_st.width = Some(Length::Px(192.0));
    lbl_st.min_width = Some(Length::Px(192.0));
    lbl_st.shrink = Some(0.0);
    let lbl = b.div_box(
        Some(false),
        Some(&lbl_st),
        None,
        vec![styled_text_weighted(
            b,
            SharedString::of(crate::embedded::i18n::tr_studio_param(idx)),
            12.5,
            if edited { p.text_primary } else { p.text_muted },
            Some(WEIGHT_MEDIUM),
        )],
    );

    let step_btn = |key: u64, icon: &'static str, eid: &'static str| -> AnySlot {
        let mut bst = Style::row();
        bst.align = Some(ALIGN_CENTER);
        bst.justify = Some(JUSTIFY_CENTER);
        bst.width = Some(Length::Px(24.0));
        bst.height = Some(Length::Px(24.0));
        bst.min_width = Some(Length::Px(24.0));
        bst.min_height = Some(Length::Px(24.0));
        bst.radius = Some(6.0);
        bst.background = Some(p.bg_input);
        bst.border = Some((1.0, p.border_subtle));
        bst.pointer = true;
        let children = b.icon(icon, 12.0, p.text_primary).into_iter().collect();
        b.div_box(Some(false), Some(&bst), Some((key, eid)), children)
    };

    let dec_btn = step_btn(
        studio_dec_key(idx),
        "icons/Minus.svg",
        "pv_studio_dec",
    );
    let inc_btn = step_btn(
        studio_inc_key(idx),
        "icons/PlusSmall.svg",
        "pv_studio_inc",
    );

    let span = (max_val.saturating_sub(min_val)).max(1) as f32;
    let frac = ((value.saturating_sub(min_val)) as f32 / span).clamp(0.0, 1.0);
    let track = studio_slider_track(
        b,
        p,
        frac,
        true,
        KEY_THEME_STUDIO_TRACK_BASE + idx as u64,
        "pv_studio_track",
    );

    let is_dragging = super::win32_input::active_slider_track_key()
        == Some(KEY_THEME_STUDIO_TRACK_BASE + idx as u64);
    let mut val_st = Style::row();
    val_st.justify = Some(JUSTIFY_CENTER);
    val_st.align = Some(ALIGN_CENTER);
    val_st.width = Some(Length::Px(46.0));
    val_st.min_width = Some(Length::Px(46.0));
    val_st.height = Some(Length::Px(22.0));
    val_st.radius = Some(6.0);
    if is_dragging {
        val_st.background = Some(p.bg_accent);
    }
    let val_box = b.div_box(
        Some(false),
        Some(&val_st),
        None,
        vec![styled_text_weighted(
            b,
            SharedString::from_owned(format!("{value}{unit}")),
            12.0,
            if is_dragging { p.text_on_accent } else { p.text_primary },
            Some(WEIGHT_SEMIBOLD),
        )],
    );
    let reset_btn = studio_reset_icon_btn(
        b,
        p,
        KEY_THEME_STUDIO_RESET_PARAM_BASE + idx as u64,
        "pv_studio_param_reset",
        edited,
    );

    b.div_box(
        Some(false),
        Some(&row_st),
        None,
        vec![lbl, dec_btn, track, inc_btn, val_box, reset_btn],
    )
}

struct MiniPreviewSpec {
    width: f32,
    height: f32,
    scale: f32,
    padding_px: u8,
    roundness_px: u8,
    border_alpha_pct: u8,
    serverlist_pct: u8,
    left_pct: u8,
    middle_pct: u8,
    right_pct: u8,
    overlay_pct: u8,
    msg_alpha_pct: u8,
    composer_alpha_pct: u8,
    user_panel_pct: u8,
    msg_spacing_px: u8,
    avatar_round_pct: u8,
    tint_rgba: u32,
    tint_alpha_pct: u8,
    panel_rgba: u32,
    accent_rgba: u32,
    bg_image_path: Option<String>,
    nitro_gradient: Option<(u32, u32, f32)>,
    highlight_target: Option<u8>,
    panel_overrides: Option<[pv_core::config::PanelObjectOverride; pv_core::config::STUDIO_OBJECT_COUNT]>,
    card_alpha_pct: Option<u8>,
    header_alpha_pct: Option<u8>,
    hover_alpha_pct: Option<u8>,
    interactive: bool,
}

/// Realistic miniature Discord window preview shared by Theme Studio and the
/// QuickCSS installed-theme grid cards.
unsafe fn render_discord_mini_preview(
    b: &Builders,
    p: ThemePalette,
    spec: MiniPreviewSpec,
) -> AnySlot {
    let sc = spec.scale.clamp(0.35, 1.2);
    let pad = (spec.padding_px as f32 * 0.45 * sc).clamp(0.0, 14.0 * sc);
    let rad = (spec.roundness_px as f32 * 0.65 * sc).clamp(0.0, 14.0 * sc);
    let dark_a = |pct: u8| Hsla::rgba(0x0000_0000 | ((pct as u32 * 255) / 100));

    let has_bg = spec.bg_image_path.is_some();
    let has_nitro = !has_bg && spec.nitro_gradient.is_some();
    let tint_alpha = if has_bg {
        (spec.tint_alpha_pct as f32 / 100.0).clamp(0.0, 0.85)
    } else {
        (spec.tint_alpha_pct as f32 / 100.0).clamp(0.0, 1.0)
    };
    let tint_col = Hsla::rgba(spec.tint_rgba).with_alpha(tint_alpha);

    let mut outer_st = Style::row();
    outer_st.width = Some(Length::Px(spec.width));
    outer_st.height = Some(Length::Px(spec.height));
    outer_st.padding = Some([pad, pad, pad, pad]);
    outer_st.radius = Some((10.0 * sc).max(6.0));
    outer_st.background = Some(if has_bg {
        Hsla::rgba(0x1112_14ff)
    } else if let Some((c1, _, _)) = spec.nitro_gradient {
        Hsla::rgba(c1 | 0xff)
    } else {
        tint_col
    });
    outer_st.border = Some((1.0, p.border_subtle));
    outer_st.clip = true;

    let mut outer_children: Vec<AnySlot> = Vec::with_capacity(if has_nitro { 12 } else { 4 });
    if let Some((c1, c2, angle_deg)) = spec.nitro_gradient.filter(|_| !has_bg) {
        let lerp_u8 = |a: u8, b: u8, t: f32| {
            (a as f32 + (b as f32 - a as f32) * t)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        // Render a 2D directional gradient grid so every 45° angle step
        // (0°, 45°, 90°, 135°, 180°, 225°, 270°, 315°) is visually distinct.
        let cols = 8usize;
        let rows = 6usize;
        let rad = (angle_deg - 90.0).to_radians();
        let dx = rad.cos();
        let dy = rad.sin();
        let mut grad_st = Style::column();
        grad_st.inset = Some([Some(0.0), Some(0.0), Some(0.0), Some(0.0)]);
        grad_st.width = Some(Length::Fraction(1.0));
        grad_st.height = Some(Length::Fraction(1.0));
        grad_st.gap = Some(0.0);
        let mut row_slots = Vec::with_capacity(rows);
        for ry in 0..rows {
            let ny = if rows > 1 {
                (ry as f32 / (rows - 1) as f32) * 2.0 - 1.0
            } else {
                0.0
            };
            let mut row_st = Style::row();
            row_st.width = Some(Length::Fraction(1.0));
            row_st.height = Some(Length::Fraction(1.0 / rows as f32));
            row_st.gap = Some(0.0);
            let mut cell_slots = Vec::with_capacity(cols);
            for cx_i in 0..cols {
                let nx = if cols > 1 {
                    (cx_i as f32 / (cols - 1) as f32) * 2.0 - 1.0
                } else {
                    0.0
                };
                let proj = (nx * dx + ny * dy) / (dx.abs() + dy.abs()).max(1e-4);
                let t = (proj * 0.5 + 0.5).clamp(0.0, 1.0);
                let r = lerp_u8(((c1 >> 24) & 0xff) as u8, ((c2 >> 24) & 0xff) as u8, t) as u32;
                let g = lerp_u8(((c1 >> 16) & 0xff) as u8, ((c2 >> 16) & 0xff) as u8, t) as u32;
                let bl = lerp_u8(((c1 >> 8) & 0xff) as u8, ((c2 >> 8) & 0xff) as u8, t) as u32;
                let mut cst = Style::default();
                cst.width = Some(Length::Fraction(1.0 / cols as f32));
                cst.height = Some(Length::Fraction(1.0));
                cst.background = Some(Hsla::rgba((r << 24) | (g << 16) | (bl << 8) | 0xff));
                cell_slots.push(b.div_box(Some(false), Some(&cst), None, Vec::new()));
            }
            row_slots.push(b.div_box(Some(false), Some(&row_st), None, cell_slots));
        }
        outer_children.push(b.div_box(Some(false), Some(&grad_st), None, row_slots));
    }
    if let Some(ref bg_path) = spec.bg_image_path {
        let mut img_st = Style::default();
        img_st.width = Some(Length::Fraction(1.0));
        img_st.height = Some(Length::Fraction(1.0));
        if let Some(bg_img) = b.img_from_path(bg_path, Some(&img_st), crate::backdrop::bg_fit()) {
            let mut bg_wrap_st = Style::column();
            bg_wrap_st.inset = Some([Some(0.0), Some(0.0), Some(0.0), Some(0.0)]);
            bg_wrap_st.width = Some(Length::Fraction(1.0));
            bg_wrap_st.height = Some(Length::Fraction(1.0));
            outer_children.push(b.div_box(Some(true), Some(&bg_wrap_st), None, vec![bg_img]));
        }
        if tint_alpha > 0.01 {
            let mut tint_ov_st = Style::default();
            tint_ov_st.inset = Some([Some(0.0), Some(0.0), Some(0.0), Some(0.0)]);
            tint_ov_st.width = Some(Length::Fraction(1.0));
            tint_ov_st.height = Some(Length::Fraction(1.0));
            tint_ov_st.background = Some(tint_col);
            outer_children.push(b.div_box(Some(false), Some(&tint_ov_st), None, Vec::new()));
        }
    }

    let mut win_st = Style::row();
    win_st.width = Some(Length::Fraction(1.0));
    win_st.height = Some(Length::Fraction(1.0));
    win_st.radius = Some(rad);
    let border_a = ((spec.border_alpha_pct as u32 * 255) / 100).min(255);
    win_st.border = Some((1.0, Hsla::rgba(0xffff_ff00 | border_a)));
    win_st.clip = true;
    win_st.gap = Some(0.0);

    let accent_hsla = Hsla::rgba(spec.accent_rgba);
    let av_rad_fn = |sz: f32| (sz * (spec.avatar_round_pct as f32 / 100.0)).clamp(0.0, sz * 0.5);
    let ov_at = |idx: usize| -> pv_core::config::PanelObjectOverride {
        spec.panel_overrides
            .as_ref()
            .and_then(|arr| arr.get(idx))
            .copied()
            .unwrap_or_default()
    };
    let resolve_bg = |idx: usize, fallback_rgb: u32, fallback_pct: u8| -> Hsla {
        let ov = ov_at(idx);
        let pct = ov.opacity_pct.unwrap_or(fallback_pct);
        let a = ((pct as u32 * 255) / 100).min(255);
        let rgb = ov.bg_rgba.map(|c| c & 0xffff_ff00).unwrap_or(fallback_rgb & 0xffff_ff00);
        Hsla::rgba(rgb | a)
    };
    let resolve_border = |idx: usize, fallback_a: u32| -> Option<(f32, Hsla)> {
        if spec.highlight_target == Some(idx as u8) {
            return Some((2.0, Hsla::rgba(0xffe0_66ff)));
        }
        let ov = ov_at(idx);
        if ov.border_rgba.is_some() || ov.border_alpha_pct.is_some() {
            let a = ((ov.border_alpha_pct.unwrap_or(45) as u32 * 255) / 100).min(255);
            let rgb = ov.border_rgba.map(|c| c & 0xffff_ff00).unwrap_or(0xffff_ff00);
            Some((1.0, Hsla::rgba(rgb | a)))
        } else if fallback_a > 0 {
            Some((1.0, Hsla::rgba(0xffff_ff00 | fallback_a)))
        } else {
            None
        }
    };
    let resolve_text = |idx: usize, fallback: Hsla| -> Hsla {
        if spec.highlight_target == Some(idx as u8) {
            return Hsla::rgba(0xffe0_66ff);
        }
        let ov = ov_at(idx);
        if let Some(c) = ov.text_rgba {
            let a = ((ov.text_alpha_pct.unwrap_or(100) as u32 * 255) / 100).min(255);
            Hsla::rgba((c & 0xffff_ff00) | a)
        } else if let Some(a_pct) = ov.text_alpha_pct {
            fallback.with_alpha((a_pct as f32 / 100.0).clamp(0.0, 1.0))
        } else {
            fallback
        }
    };
    let click_for = |idx: usize| -> Option<(u64, &'static str)> {
        if spec.interactive {
            Some((KEY_STUDIO_OBJ_SELECT_BASE + idx as u64, "pv_preview_obj"))
        } else {
            None
        }
    };
    let border_a = ((spec.border_alpha_pct as u32 * 255) / 100).min(255);
    let hl_col = |idx: u8, base: Hsla| -> Hsla { resolve_text(idx as usize, base) };
    let resolve_accent = |idx: usize, fallback: Hsla| -> Hsla {
        let ov = ov_at(idx);
        if let Some(c) = ov.accent_rgba {
            let a = ((ov.accent_alpha_pct.unwrap_or(100) as u32 * 255) / 100).min(255);
            Hsla::rgba((c & 0xffff_ff00) | a)
        } else if let Some(a_pct) = ov.accent_alpha_pct {
            fallback.with_alpha((a_pct as f32 / 100.0).clamp(0.0, 1.0))
        } else {
            fallback
        }
    };

    // 1. Server Rail
    let mut srv_st = Style::column();
    srv_st.width = Some(Length::Px((44.0 * sc).round()));
    srv_st.min_width = Some(Length::Px((34.0 * sc).round()));
    srv_st.height = Some(Length::Fraction(1.0));
    srv_st.align = Some(ALIGN_CENTER);
    srv_st.padding = Some([10.0 * sc, 0.0, 10.0 * sc, 0.0]);
    srv_st.gap = Some(7.0 * sc);
    srv_st.background = Some(resolve_bg(0, 0x1215_1c00, spec.serverlist_pct));
    srv_st.border = resolve_border(0, 0);
    srv_st.pointer = spec.interactive;

    let guild_btn = |bg: Hsla, radius: f32, icon_path: Option<&'static str>, label: Option<&'static str>| -> AnySlot {
        let sz = (28.0 * sc).max(12.0);
        let mut gst = Style::row();
        gst.align = Some(ALIGN_CENTER);
        gst.justify = Some(JUSTIFY_CENTER);
        gst.width = Some(Length::Px(sz));
        gst.height = Some(Length::Px(sz));
        gst.radius = Some(radius * sc);
        gst.background = Some(bg);
        let ch = if let Some(ic) = icon_path {
            b.icon(ic, (15.0 * sc).max(7.0), text_on_bg(bg)).into_iter().collect()
        } else if let Some(t) = label {
            vec![styled_text_weighted(b, SharedString::of(t), (10.5 * sc).max(6.0), text_on_bg(bg), Some(WEIGHT_BOLD))]
        } else {
            Vec::new()
        };
        b.div_box(Some(false), Some(&gst), None, ch)
    };
    let mut sep_st = Style::default();
    sep_st.width = Some(Length::Px(20.0 * sc));
    sep_st.height = Some(Length::Px(1.0));
    sep_st.background = Some(Hsla::rgba(0xffff_ff28));

    let srv_pane = if spec.interactive {
        b.div_box_occlude(
            Some(true),
            Some(&srv_st),
            click_for(0),
            vec![
                guild_btn(resolve_accent(9, accent_hsla), 9.0, Some("icons/Clyde.svg"), None),
                b.div_box(None, Some(&sep_st), None, Vec::new()),
                guild_btn(Hsla::rgba(0x4f54_5cff), 14.0, None, Some("PV")),
                guild_btn(Hsla::rgba(0x2d7d_46ff), 14.0, None, Some("D")),
                guild_btn(Hsla::rgba(0x7458_c4ff), 14.0, None, Some("T")),
            ],
        )
    } else {
        b.div_box(
            Some(true),
            Some(&srv_st),
            None,
            vec![
                guild_btn(resolve_accent(9, accent_hsla), 9.0, Some("icons/Clyde.svg"), None),
                b.div_box(None, Some(&sep_st), None, Vec::new()),
                guild_btn(Hsla::rgba(0x4f54_5cff), 14.0, None, Some("PV")),
                guild_btn(Hsla::rgba(0x2d7d_46ff), 14.0, None, Some("D")),
                guild_btn(Hsla::rgba(0x7458_c4ff), 14.0, None, Some("T")),
            ],
        )
    };

    // 2. Left Channels Sidebar + Opaque Bottom User Panel
    let mut left_st = Style::column();
    left_st.width = Some(Length::Px((136.0 * sc).round()));
    left_st.min_width = Some(Length::Px((60.0 * sc).round()));
    left_st.height = Some(Length::Fraction(1.0));
    left_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    left_st.background = Some(resolve_bg(1, 0x161a_2400, spec.left_pct));
    left_st.border = resolve_border(1, 0);
    left_st.pointer = spec.interactive;

    let mut ch_top_st = Style::column();
    ch_top_st.width = Some(Length::Fraction(1.0));
    ch_top_st.padding = Some([9.0 * sc, 7.0 * sc, 5.0 * sc, 7.0 * sc]);
    ch_top_st.gap = Some(3.5 * sc);

    let mut hdr_st = Style::row();
    hdr_st.align = Some(ALIGN_CENTER);
    hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    hdr_st.padding = Some([0.0, 4.0 * sc, 5.0 * sc, 4.0 * sc]);
    let ch_hdr = b.div_box(
        Some(false),
        Some(&hdr_st),
        None,
        vec![styled_text_weighted(
            b,
            SharedString::of("Phoenix"),
            (11.5 * sc).max(6.5),
            p.text_primary,
            Some(WEIGHT_SEMIBOLD),
        )],
    );

    let ch_row = |name: &'static str, active: bool| -> AnySlot {
        let mut rst = Style::row();
        rst.align = Some(ALIGN_CENTER);
        rst.gap = Some(4.5 * sc);
        rst.padding = Some([3.0 * sc, 5.0 * sc, 3.0 * sc, 5.0 * sc]);
        rst.radius = Some(4.0 * sc);
        if active {
            let hov_a = spec.hover_alpha_pct.unwrap_or(18);
            rst.background = Some(resolve_accent(1, Hsla::rgba(0xffff_ff00 | ((hov_a as u32 * 255) / 100).min(255))));
        }
        let col = if active {
            resolve_text(13, resolve_text(1, p.text_primary))
        } else {
            resolve_text(1, p.text_muted)
        };
        b.div_box(
            Some(false),
            Some(&rst),
            None,
            vec![
                styled_text_weighted(b, SharedString::of("#"), (10.5 * sc).max(6.0), p.text_muted, Some(WEIGHT_MEDIUM)),
                styled_text(b, SharedString::of(name), (10.5 * sc).max(6.0), col),
            ],
        )
    };
    let ch_list = if spec.interactive {
        b.div_box_occlude(
            Some(true),
            Some(&ch_top_st),
            click_for(1),
            vec![
                ch_hdr,
                styled_text_weighted(
                    b,
                    SharedString::of("CHANNELS"),
                    (8.5 * sc).max(5.5),
                    p.text_muted,
                    Some(WEIGHT_SEMIBOLD),
                ),
                ch_row("general", true),
                ch_row("themes", false),
                ch_row("showcase", false),
            ],
        )
    } else {
        b.div_box(
            Some(true),
            Some(&ch_top_st),
            None,
            vec![
                ch_hdr,
                styled_text_weighted(
                    b,
                    SharedString::of("CHANNELS"),
                    (8.5 * sc).max(5.5),
                    p.text_muted,
                    Some(WEIGHT_SEMIBOLD),
                ),
                ch_row("general", true),
                ch_row("themes", false),
                ch_row("showcase", false),
            ],
        )
    };

    let mut user_bar_st = Style::row();
    user_bar_st.align = Some(ALIGN_CENTER);
    user_bar_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    user_bar_st.width = Some(Length::Fraction(1.0));
    user_bar_st.padding = Some([5.5 * sc, 7.0 * sc, 5.5 * sc, 7.0 * sc]);
    user_bar_st.background = Some(resolve_bg(4, spec.panel_rgba, spec.user_panel_pct));
    user_bar_st.border = resolve_border(4, 0);
    user_bar_st.pointer = spec.interactive;
    let av_sz = (20.0 * sc).max(10.0);
    let mut av_st = Style::row();
    av_st.align = Some(ALIGN_CENTER);
    av_st.justify = Some(JUSTIFY_CENTER);
    av_st.width = Some(Length::Px(av_sz));
    av_st.height = Some(Length::Px(av_sz));
    av_st.radius = Some(av_rad_fn(av_sz));
    av_st.background = Some(accent_hsla);
    let mut u_info_st = Style::row();
    u_info_st.align = Some(ALIGN_CENTER);
    u_info_st.gap = Some(5.0 * sc);
    let user_left = b.div_box(
        Some(false),
        Some(&u_info_st),
        None,
        vec![
            b.div_box(
                Some(false),
                Some(&av_st),
                None,
                vec![styled_text_weighted(b, SharedString::of("P"), (9.0 * sc).max(5.5), p.text_on_accent, Some(WEIGHT_BOLD))],
            ),
            styled_text_weighted(b, SharedString::of("User"), (9.5 * sc).max(6.0), p.text_primary, Some(WEIGHT_SEMIBOLD)),
        ],
    );
    let user_bar = if spec.interactive {
        b.div_box_occlude(
            Some(false),
            Some(&user_bar_st),
            click_for(4),
            vec![
                user_left,
                b.icon("icons/Settings.svg", (11.5 * sc).max(7.0), p.text_muted).unwrap_or_else(|| {
                    styled_text(b, SharedString::of(""), 1.0, p.text_muted)
                }),
            ],
        )
    } else {
        b.div_box(
            Some(false),
            Some(&user_bar_st),
            None,
            vec![
                user_left,
                b.icon("icons/Settings.svg", (11.5 * sc).max(7.0), p.text_muted).unwrap_or_else(|| {
                    styled_text(b, SharedString::of(""), 1.0, p.text_muted)
                }),
            ],
        )
    };
    // Keep `click_for(1)` on `ch_list` (sibling of `user_bar`) so clicking the user bar
    // never bubbles up into a Channel Sidebar click.
    let left_pane = b.div_box(Some(true), Some(&left_st), None, vec![ch_list, user_bar]);

    // 3. Middle Chat Area (header + sample messages + composer)
    let mut mid_st = Style::column();
    mid_st.grow = Some(1.0);
    mid_st.shrink = Some(1.0);
    mid_st.min_width = Some(Length::Px(0.0));
    mid_st.height = Some(Length::Fraction(1.0));
    mid_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    mid_st.background = Some(resolve_bg(2, 0x1418_2000, spec.middle_pct));
    mid_st.border = resolve_border(2, 0);
    mid_st.pointer = spec.interactive;

    let mut top_bar_st = Style::row();
    top_bar_st.align = Some(ALIGN_CENTER);
    top_bar_st.gap = Some(5.0 * sc);
    top_bar_st.width = Some(Length::Fraction(1.0));
    top_bar_st.padding = Some([8.0 * sc, 10.0 * sc, 8.0 * sc, 10.0 * sc]);
    top_bar_st.background = Some(resolve_bg(7, 0x1418_2200, spec.header_alpha_pct.unwrap_or(28)));
    top_bar_st.border = resolve_border(7, border_a);
    top_bar_st.pointer = spec.interactive;
    let top_bar = if spec.interactive {
        b.div_box_occlude(
            Some(false),
            Some(&top_bar_st),
            click_for(7),
            vec![
                styled_text_weighted(b, SharedString::of("#"), (12.0 * sc).max(7.0), hl_col(13, p.text_muted), Some(WEIGHT_BOLD)),
                styled_text_weighted(b, SharedString::of("general"), (11.0 * sc).max(6.5), hl_col(13, p.text_primary), Some(WEIGHT_SEMIBOLD)),
            ],
        )
    } else {
        b.div_box(
            Some(false),
            Some(&top_bar_st),
            None,
            vec![
                styled_text_weighted(b, SharedString::of("#"), (12.0 * sc).max(7.0), hl_col(13, p.text_muted), Some(WEIGHT_BOLD)),
                styled_text_weighted(b, SharedString::of("general"), (11.0 * sc).max(6.5), hl_col(13, p.text_primary), Some(WEIGHT_SEMIBOLD)),
            ],
        )
    };

    let msg_row = |initial: &'static str, av_col: Hsla, name: &'static str, time: &'static str, body: &'static str| -> AnySlot {
        let mut mr_st = Style::row();
        mr_st.gap = Some(6.5 * sc);
        mr_st.width = Some(Length::Fraction(1.0));
        mr_st.padding = Some([3.5 * sc, 5.5 * sc, 3.5 * sc, 5.5 * sc]);
        mr_st.radius = Some(5.5 * sc);
        let msg_fallback = spec.card_alpha_pct.unwrap_or(spec.msg_alpha_pct);
        mr_st.background = Some(resolve_bg(5, 0x1e24_3000, msg_fallback));
        mr_st.border = resolve_border(5, 0);
        mr_st.pointer = spec.interactive;

        let msz = (22.0 * sc).max(10.0);
        let mut mav = Style::row();
        mav.align = Some(ALIGN_CENTER);
        mav.justify = Some(JUSTIFY_CENTER);
        mav.width = Some(Length::Px(msz));
        mav.height = Some(Length::Px(msz));
        mav.min_width = Some(Length::Px(msz));
        mav.radius = Some(av_rad_fn(msz));
        mav.background = Some(av_col);

        let mut meta_st = Style::row();
        meta_st.align = Some(ALIGN_CENTER);
        meta_st.gap = Some(5.0 * sc);
        let mut col_m = Style::column();
        col_m.gap = Some(1.5 * sc);
        col_m.grow = Some(1.0);
        col_m.min_width = Some(Length::Px(0.0));
        b.div_box(
            Some(false),
            Some(&mr_st),
            click_for(5),
            vec![
                b.div_box(
                    Some(false),
                    Some(&mav),
                    None,
                    vec![styled_text_weighted(b, SharedString::of(initial), (9.5 * sc).max(5.5), text_on_bg(av_col), Some(WEIGHT_BOLD))],
                ),
                b.div_box(
                    Some(true),
                    Some(&col_m),
                    None,
                    vec![
                        b.div_box(
                            Some(false),
                            Some(&meta_st),
                            None,
                            vec![
                                styled_text_weighted(b, SharedString::of(name), (10.0 * sc).max(6.0), av_col, Some(WEIGHT_SEMIBOLD)),
                                styled_text(b, SharedString::of(time), (8.5 * sc).max(5.0), p.text_muted),
                            ],
                        ),
                        styled_text(b, SharedString::of(body), (10.0 * sc).max(5.5), p.text_primary),
                    ],
                ),
            ],
        )
    };

    let mut msgs_st = Style::column();
    msgs_st.grow = Some(1.0);
    msgs_st.padding = Some([6.0 * sc, 10.0 * sc, 5.0 * sc, 10.0 * sc]);
    msgs_st.gap = Some(spec.msg_spacing_px as f32 * sc);
    let msgs_area = b.div_box(
        Some(true),
        Some(&msgs_st),
        None,
        vec![
            msg_row("N", accent_hsla, "Nicky", "21:00", "Theme preview!"),
            msg_row("P", Hsla::rgba(0x3ba5_5dff), "Phoenix", "21:01", "Glass & blur."),
        ],
    );

    let mut comp_wrap_st = Style::row();
    comp_wrap_st.width = Some(Length::Fraction(1.0));
    comp_wrap_st.padding = Some([0.0, 10.0 * sc, 8.0 * sc, 10.0 * sc]);
    let mut comp_st = Style::row();
    comp_st.align = Some(ALIGN_CENTER);
    comp_st.width = Some(Length::Fraction(1.0));
    comp_st.padding = Some([5.0 * sc, 9.0 * sc, 5.0 * sc, 9.0 * sc]);
    comp_st.radius = Some(6.5 * sc);
    comp_st.background = Some(resolve_bg(6, 0x1216_1f00, spec.composer_alpha_pct));
    comp_st.border = resolve_border(6, border_a);
    comp_st.pointer = spec.interactive;
    let composer = b.div_box(
        Some(false),
        Some(&comp_wrap_st),
        None,
        vec![if spec.interactive {
            b.div_box_occlude(
                Some(false),
                Some(&comp_st),
                click_for(6),
                vec![styled_text(b, SharedString::of("Message #general"), (9.5 * sc).max(5.5), resolve_text(6, p.text_muted))],
            )
        } else {
            b.div_box(
                Some(false),
                Some(&comp_st),
                None,
                vec![styled_text(b, SharedString::of("Message #general"), (9.5 * sc).max(5.5), resolve_text(6, p.text_muted))],
            )
        }],
    );

    // Keep `click_for(2)` on the inner chat pane without wrapping `top_bar`/`composer`
    // in a competing parent click listener that would steal clicks from children.
    let mid_pane = b.div_box(Some(true), Some(&mid_st), None, vec![top_bar, msgs_area, composer]);

    // 4. Right Members List
    let mut right_st = Style::column();
    right_st.width = Some(Length::Px((100.0 * sc).round()));
    right_st.min_width = Some(Length::Px((44.0 * sc).round()));
    right_st.height = Some(Length::Fraction(1.0));
    right_st.padding = Some([9.0 * sc, 7.0 * sc, 7.0 * sc, 7.0 * sc]);
    right_st.gap = Some(5.0 * sc);
    right_st.background = Some(resolve_bg(3, 0x1519_2200, spec.right_pct));
    right_st.border = resolve_border(3, 0);
    right_st.pointer = spec.interactive;

    let member_row = |initial: &'static str, col: Hsla, name: &'static str| -> AnySlot {
        let mut rst = Style::row();
        rst.align = Some(ALIGN_CENTER);
        rst.gap = Some(5.0 * sc);
        rst.padding = Some([2.5 * sc, 4.5 * sc, 2.5 * sc, 4.5 * sc]);
        rst.radius = Some(4.5 * sc);
        rst.background = Some(dark_a((spec.overlay_pct / 4).min(35)));
        let msz = (17.0 * sc).max(9.0);
        let mut mav = Style::row();
        mav.align = Some(ALIGN_CENTER);
        mav.justify = Some(JUSTIFY_CENTER);
        mav.width = Some(Length::Px(msz));
        mav.height = Some(Length::Px(msz));
        mav.radius = Some(av_rad_fn(msz));
        mav.background = Some(col);
        b.div_box(
            Some(false),
            Some(&rst),
            None,
            vec![
                b.div_box(
                    Some(false),
                    Some(&mav),
                    None,
                    vec![styled_text_weighted(b, SharedString::of(initial), (8.0 * sc).max(5.0), text_on_bg(col), Some(WEIGHT_BOLD))],
                ),
                styled_text(b, SharedString::of(name), (9.5 * sc).max(5.5), p.text_primary),
            ],
        )
    };
    let right_pane = b.div_box(
        Some(true),
        Some(&right_st),
        click_for(3),
        vec![
            styled_text_weighted(b, SharedString::of("ONLINE"), (8.5 * sc).max(5.0), resolve_text(3, p.text_muted), Some(WEIGHT_SEMIBOLD)),
            member_row("N", p.bg_accent, "Nicky"),
            member_row("P", Hsla::rgba(0x3ba5_5dff), "Phoenix"),
        ],
    );

    let win = b.div_box(
        Some(false),
        Some(&win_st),
        None,
        vec![srv_pane, left_pane, mid_pane, right_pane],
    );
    outer_children.push(win);
    b.div_box(Some(false), Some(&outer_st), None, outer_children)
}

/// Realistic miniature Discord window preview reflecting the Studio draft values
/// (actual background image or live video frame if present in `custom-workspace/assets/` or backdrop cache).
unsafe fn studio_mini_preview(b: &Builders, p: ThemePalette, draft: StudioDraft) -> AnySlot {
    let preview_bg_path: Option<String> = crate::backdrop::cached_path().or_else(|| {
        let assets = super::studio_workspace_dir().join("assets");
        std::fs::read_dir(assets).ok().and_then(|rd| {
            rd.flatten().find_map(|e| {
                let path = e.path();
                let s = path.to_string_lossy().to_string();
                let l = s.to_ascii_lowercase();
                if crate::video_backdrop::is_video_extension(&s) {
                    crate::video_backdrop::ensure_video_poster_preview(&s)
                } else if l.ends_with(".png")
                    || l.ends_with(".jpg")
                    || l.ends_with(".jpeg")
                    || l.ends_with(".webp")
                    || l.ends_with(".bmp")
                {
                    Some(s)
                } else {
                    None
                }
            })
        })
    });

    let mut center_wrap_st = Style::row();
    center_wrap_st.width = Some(Length::Fraction(1.0));
    center_wrap_st.justify = Some(JUSTIFY_CENTER);
    center_wrap_st.align = Some(ALIGN_CENTER);

    let accent_rgba = draft.accent_rgba;
    let frame = render_discord_mini_preview(
        b,
        p,
        MiniPreviewSpec {
            width: 580.0,
            height: 340.0,
            scale: 1.0,
            padding_px: draft.padding_px,
            roundness_px: draft.roundness_px,
            border_alpha_pct: draft.border_alpha_pct,
            serverlist_pct: draft.serverlist_pct,
            left_pct: draft.left_pct,
            middle_pct: draft.middle_pct,
            right_pct: draft.right_pct,
            overlay_pct: draft.overlay_pct,
            msg_alpha_pct: draft.msg_alpha_pct,
            composer_alpha_pct: draft.composer_alpha_pct,
            user_panel_pct: draft.user_panel_pct,
            msg_spacing_px: draft.msg_spacing_px,
            avatar_round_pct: draft.avatar_round_pct,
            tint_rgba: draft.tint_rgb(),
            tint_alpha_pct: draft.tint_alpha_pct,
            panel_rgba: draft.panel_rgb(),
            accent_rgba,
            bg_image_path: preview_bg_path,
            nitro_gradient: None,
            highlight_target: {
                let t = super::STUDIO_OBJECT_TARGET.load(Ordering::Acquire);
                if t == 255 { None } else { Some(t) }
            },
            panel_overrides: Some(draft.panel_overrides),
            card_alpha_pct: Some(draft.card_alpha_pct),
            header_alpha_pct: Some(draft.header_alpha_pct),
            hover_alpha_pct: Some(draft.hover_alpha_pct),
            interactive: true,
        },
    );
    b.div_box(Some(false), Some(&center_wrap_st), None, vec![frame])
}

/// Original-style swatch + 16-segment RGB slider color picker shared by Studio and Custom Nitro.
unsafe fn render_original_color_picker(
    b: &Builders,
    p: ThemePalette,
    targets: &[(&'static str, u32, bool)],
    active_idx: usize,
    target_key_base: u64,
    show_auto_btn: bool,
) -> AnySlot {
    let mut wrap_st = Style::column();
    wrap_st.width = Some(Length::Fraction(1.0));
    wrap_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
    wrap_st.radius = Some(8.0);
    wrap_st.background = Some(p.bg_card_alt);
    wrap_st.border = Some((1.0, p.border_subtle));
    wrap_st.gap = Some(10.0);

    // Target selector pills
    let mut tgt_row_st = Style::row();
    tgt_row_st.wrap = true;
    tgt_row_st.align = Some(ALIGN_CENTER);
    tgt_row_st.gap = Some(6.0);
    let mut tgt_pills = Vec::with_capacity(targets.len());
    for (i, &(label, rgba, is_auto)) in targets.iter().enumerate() {
        let sel = i == active_idx;
        let mut pst = Style::row();
        pst.align = Some(ALIGN_CENTER);
        pst.gap = Some(6.0);
        pst.padding = Some([5.0, 10.0, 5.0, 10.0]);
        pst.radius = Some(7.0);
        pst.background = Some(if sel { p.bg_card } else { p.bg_input });
        pst.border = Some((
            if sel { 1.5 } else { 1.0 },
            if sel { p.bg_accent } else { p.border_subtle },
        ));
        pst.pointer = true;

        let mut dot_st = Style::default();
        dot_st.width = Some(Length::Px(12.0));
        dot_st.height = Some(Length::Px(12.0));
        dot_st.radius = Some(6.0);
        dot_st.background = Some(Hsla::rgba(rgba));
        dot_st.border = Some((1.0, p.border_subtle));

        let hex_lbl = if is_auto {
            "Auto".to_string()
        } else {
            format!("#{:06x}", (rgba >> 8) & 0xFF_FFFF)
        };
        tgt_pills.push(b.div_box(
            Some(false),
            Some(&pst),
            Some((target_key_base + i as u64, "pv_pal_target")),
            vec![
                b.div_box(None, Some(&dot_st), None, Vec::new()),
                styled_text_weighted(
                    b,
                    SharedString::of(label),
                    11.5,
                    p.text_primary,
                    if sel { Some(WEIGHT_SEMIBOLD) } else { None },
                ),
                styled_text(b, SharedString::from_owned(hex_lbl), 10.5, p.text_muted),
            ],
        ));
    }
    let tgt_row = b.div_box(Some(false), Some(&tgt_row_st), None, tgt_pills);

    let cur_rgba = targets.get(active_idx).map(|t| t.1).unwrap_or(0x5865_f2ff);
    let cur_hex = format!("#{:06x}", (cur_rgba >> 8) & 0xFF_FFFF);
    let cur_rgb = (
        ((cur_rgba >> 24) & 0xFF) as u8,
        ((cur_rgba >> 16) & 0xFF) as u8,
        ((cur_rgba >> 8) & 0xFF) as u8,
    );

    let swatches_row =
        picker_swatches_with_key(b, p, Some(cur_hex.as_str()), KEY_COLOR_SWATCH_EXTRA_BASE);

    let mut sliders_st = Style::column();
    sliders_st.gap = Some(6.0);
    sliders_st.width = Some(Length::Fraction(1.0));
    let sliders = b.div_box(
        Some(true),
        Some(&sliders_st),
        None,
        vec![
            rgb_slider_row_with_keys(
                b,
                p,
                0,
                "R",
                cur_rgb,
                KEY_COLOR_RGB_DEC_EXTRA_BASE,
                KEY_COLOR_RGB_INC_EXTRA_BASE,
                KEY_COLOR_RGB_STEP_EXTRA_BASE,
                KEY_THEME_RGB_EXTRA_TRACK_BASE,
            ),
            rgb_slider_row_with_keys(
                b,
                p,
                1,
                "G",
                cur_rgb,
                KEY_COLOR_RGB_DEC_EXTRA_BASE,
                KEY_COLOR_RGB_INC_EXTRA_BASE,
                KEY_COLOR_RGB_STEP_EXTRA_BASE,
                KEY_THEME_RGB_EXTRA_TRACK_BASE,
            ),
            rgb_slider_row_with_keys(
                b,
                p,
                2,
                "B",
                cur_rgb,
                KEY_COLOR_RGB_DEC_EXTRA_BASE,
                KEY_COLOR_RGB_INC_EXTRA_BASE,
                KEY_COLOR_RGB_STEP_EXTRA_BASE,
                KEY_THEME_RGB_EXTRA_TRACK_BASE,
            ),
        ],
    );

    let mut foot_st = Style::row();
    foot_st.align = Some(ALIGN_CENTER);
    foot_st.gap = Some(8.0);
    let mut prev_st = Style::default();
    prev_st.width = Some(Length::Px(22.0));
    prev_st.height = Some(Length::Px(22.0));
    prev_st.radius = Some(6.0);
    prev_st.background = Some(Hsla::rgba(cur_rgba));
    prev_st.border = Some((1.0, p.border_subtle));
    let mut foot_items = vec![
        b.div_box(None, Some(&prev_st), None, Vec::new()),
        styled_text_weighted(
            b,
            SharedString::from_owned(cur_hex),
            12.0,
            p.text_primary,
            Some(WEIGHT_SEMIBOLD),
        ),
    ];
    if show_auto_btn {
        foot_items.push(build_styled_button(
            b,
            crate::embedded::i18n::tr_palette_auto_follow(),
            KEY_PALETTE_PANEL_AUTO,
            "pv_pal_auto",
            p.bg_pill,
        ));
    }
    let foot = b.div_box(Some(false), Some(&foot_st), None, foot_items);

    b.div_box(
        Some(true),
        Some(&wrap_st),
        None,
        vec![tgt_row, swatches_row, sliders, foot],
    )
}

unsafe fn build_custom_colors_card(
    b: &Builders,
    p: ThemePalette,
    accent_hex: Option<&str>,
    custom_colors: &std::collections::BTreeMap<String, String>,
) -> AnySlot {
    let sel_target = (THEME_PICKER_TARGET.load(Ordering::Acquire) as usize).min(THEME_COLOR_TARGETS.len() - 1);
    let (sel_configured, sel_effective) =
        target_color_pair(sel_target, p, accent_hex, custom_colors);
    let sel_rgb = hsla_to_rgb_u8(sel_effective);
    let sel_hex_display = format!("#{:02x}{:02x}{:02x}", sel_rgb.0, sel_rgb.1, sel_rgb.2);
    let hex_focused = THEME_HEX_INPUT_FOCUSED.load(Ordering::Acquire);
    let hex_buf = THEME_HEX_INPUT
        .lock()
        .map(|s| s.clone())
        .unwrap_or_default();

    let mut target_row_st = Style::row();
    target_row_st.wrap = true;
    target_row_st.align = Some(ALIGN_CENTER);
    target_row_st.gap = Some(6.0);
    let mut target_chips = Vec::with_capacity(THEME_COLOR_TARGETS.len());
    for idx in 0..THEME_COLOR_TARGETS.len() {
        let (cfg_hex, eff_col) =
            target_color_pair(idx, p, accent_hex, custom_colors);
        target_chips.push(target_chip(
            b,
            p,
            idx,
            crate::embedded::i18n::tr_theme_target(idx),
            idx == sel_target,
            eff_col,
            cfg_hex.is_some(),
        ));
    }
    let target_row = b.div_box(Some(false), Some(&target_row_st), None, target_chips);

    let swatches_row = picker_swatches(b, p, sel_configured.as_deref().or(Some(sel_hex_display.as_str())));

    let mut hex_row_st = Style::row();
    hex_row_st.wrap = true;
    hex_row_st.align = Some(ALIGN_CENTER);
    hex_row_st.gap = Some(8.0);
    hex_row_st.width = Some(Length::Fraction(1.0));

    let mut preview_st = Style::default();
    preview_st.width = Some(Length::Px(36.0));
    preview_st.height = Some(Length::Px(34.0));
    preview_st.min_width = Some(Length::Px(36.0));
    preview_st.min_height = Some(Length::Px(34.0));
    preview_st.radius = Some(7.0);
    preview_st.background = Some(sel_effective);
    preview_st.border = Some((1.0, p.border_subtle));
    let preview_swatch = b.div_box(None, Some(&preview_st), None, Vec::new());

    let mut input_st = Style::row();
    input_st.align = Some(ALIGN_CENTER);
    input_st.padding = Some([7.0, 11.0, 7.0, 11.0]);
    input_st.radius = Some(7.0);
    input_st.min_width = Some(Length::Px(140.0));
    input_st.grow = Some(1.0);
    input_st.shrink = Some(1.0);
    input_st.background = Some(p.bg_input);
    input_st.border = Some((
        if hex_focused { 1.5 } else { 1.0 },
        if hex_focused { p.bg_accent } else { p.border_subtle },
    ));
    input_st.pointer = true;
    let (shown_text, shown_col) = if !hex_buf.is_empty() {
        let t = if hex_focused {
            format!("{hex_buf}|")
        } else {
            hex_buf.clone()
        };
        (SharedString::from_owned(t), p.text_primary)
    } else if hex_focused {
        (SharedString::of("|"), p.text_primary)
    } else {
        (
            SharedString::from_owned(sel_hex_display.clone()),
            p.text_muted,
        )
    };
    let hex_input_box = b.div_box(
        Some(false),
        Some(&input_st),
        Some((KEY_THEME_HEX_FOCUS, "pv_theme_hex_input")),
        vec![styled_text_weighted(
            b,
            shown_text,
            12.5,
            shown_col,
            Some(WEIGHT_MEDIUM),
        )],
    );
    let hex_row = b.div_box(
        Some(false),
        Some(&hex_row_st),
        None,
        vec![
            preview_swatch,
            hex_input_box,
            build_styled_button(
                b,
                crate::embedded::i18n::tr_theme_apply_hex(),
                KEY_THEME_HEX_APPLY,
                "pv_theme_hex_apply",
                p.bg_accent,
            ),
        ],
    );

    let mut sliders_st = Style::column();
    sliders_st.gap = Some(6.0);
    sliders_st.width = Some(Length::Fraction(1.0));
    let sliders = b.div_box(
        Some(true),
        Some(&sliders_st),
        None,
        vec![
            rgb_slider_row(b, p, 0, "R", sel_rgb),
            rgb_slider_row(b, p, 1, "G", sel_rgb),
            rgb_slider_row(b, p, 2, "B", sel_rgb),
        ],
    );

    let clear_target_btn = build_styled_button(
        b,
        crate::embedded::i18n::tr_theme_clear_target(),
        KEY_THEME_HEX_CLEAR,
        "pv_clear_theme_target",
        p.bg_pill,
    );
    theme_card(
        b,
        p,
        crate::embedded::i18n::tr_theme_picker_title(),
        Some(SharedString::of(crate::embedded::i18n::tr_theme_picker_desc())),
        Some(clear_target_btn),
        vec![target_row, swatches_row, hex_row, sliders],
    )
}

pub(super) unsafe fn build_themes_tab(b: &Builders, subtab: u8) -> AnySlot {
    let p = current_palette();
    let subtab = subtab.min(3);

    let mut header_row_st = Style::row();
    header_row_st.align = Some(ALIGN_CENTER);
    header_row_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    header_row_st.wrap = true;
    header_row_st.gap = Some(12.0);
    header_row_st.width = Some(Length::Fraction(1.0));

    let page_title_text = match subtab {
        2 => crate::embedded::i18n::tr_theme_subtab_studio(),
        3 => crate::embedded::i18n::tr_theme_subtab_quickcss(),
        _ => crate::embedded::i18n::tr_theme_subtab_base(),
    };
    let page_title = styled_text_weighted(
        b,
        SharedString::of(page_title_text),
        18.0,
        p.text_primary,
        Some(WEIGHT_BOLD),
    );
    let header_bar = b.div_box(Some(false), Some(&header_row_st), None, vec![page_title]);

    let mut banner_st = Style::row();
    banner_st.align = Some(ALIGN_CENTER);
    banner_st.gap = Some(8.0);
    banner_st.padding = Some([9.0, 12.0, 9.0, 12.0]);
    banner_st.radius = Some(8.0);
    banner_st.background = Some(p.bg_info_green);
    banner_st.border = Some((1.0, p.border_info_green));
    banner_st.width = Some(Length::Fraction(1.0));
    let mut banner_items = Vec::with_capacity(2);
    if let Some(ic) = b.icon("icons/CircleInformation.svg", 15.0, p.text_primary) {
        banner_items.push(ic);
    }
    banner_items.push(styled_text(
        b,
        SharedString::of(crate::embedded::i18n::tr_theme_perf_desc()),
        12.0,
        p.text_primary,
    ));
    let warn_banner = b.div_box(Some(false), Some(&banner_st), None, banner_items);

    let mut col_st = Style::column();
    col_st.gap = Some(16.0);
    col_st.width = Some(Length::Fraction(1.0));

    let (css_file, base_theme, accent_hex, quickcss_on, cached_quickcss_bytes, custom_colors, nitro_preset, nitro_custom, video_cfg) =
        host_state()
            .lock()
            .map(|h| {
                (
                    h.config.theme.css_file.clone(),
                    h.config.theme.base_theme.clone(),
                    h.config.theme.accent_hex.clone(),
                    h.config.theme.css.is_some(),
                    h.config.theme.css.as_ref().map(|s| s.len()).unwrap_or(0),
                    h.config.theme.colors.clone(),
                    h.config.theme.nitro_preset,
                    h.config.theme.nitro_custom.clone(),
                    h.config.video.clone(),
                )
            })
            .unwrap_or_default();
    let quickcss_bytes = if quickcss_on { cached_quickcss_bytes } else { 0 };
    let is_active_pvtheme = css_file
        .as_deref()
        .is_some_and(|s| pv_core::is_theme_pack_path(Path::new(s)));

    // Subtab 3: QuickCSS & Local `.theme.css` / `.pvtheme` themes
    if subtab == 3 {
        let active_css_name = css_file
            .as_deref()
            .and_then(|s| std::path::Path::new(s).file_name())
            .and_then(|n| n.to_str())
            .map(|s| s.to_string());
        let mut overview_row_st = Style::row();
        overview_row_st.gap = Some(8.0);
        overview_row_st.width = Some(Length::Fraction(1.0));
        let overview_row = b.div_box(
            Some(false),
            Some(&overview_row_st),
            None,
            vec![
                status_tile(
                    b,
                    p,
                    crate::embedded::i18n::tr_themes_status_quickcss(),
                    crate::embedded::i18n::tr_quickcss_value(quickcss_on, quickcss_bytes),
                    if quickcss_on { p.text_primary } else { p.text_muted },
                    Some(if quickcss_on { p.bg_accent } else { p.bg_pill }),
                ),
                status_tile(
                    b,
                    p,
                    crate::embedded::i18n::tr_themes_status_local_theme(),
                    active_css_name
                        .clone()
                        .unwrap_or_else(|| crate::embedded::i18n::tr_none().to_string()),
                    if active_css_name.is_some() { p.text_primary } else { p.text_muted },
                    Some(if active_css_name.is_some() { p.bg_accent } else { p.bg_pill }),
                ),
            ],
        );

        let quickcss_switch = themed_switch_pill(
            b,
            p,
            quickcss_on,
            KEY_ENABLE_CSS,
            "pv_theme_quickcss_switch",
        );

        let quickcss_card = theme_card(
            b,
            p,
            crate::embedded::i18n::tr_themes_quickcss_title(),
            None,
            Some(quickcss_switch),
            Vec::new(),
        );

        // Installed `.theme.css` / `.pvtheme` files (moved here from Themes tab).
        let folder = themes_dir().display().to_string();
        let local_files = list_local_themes();
        let local_body = SharedString::from_owned(if local_files.is_empty() {
            crate::embedded::i18n::tr_themes_empty(&folder)
        } else {
            crate::embedded::i18n::tr_themes_found(local_files.len())
        });
        let mut local_actions_st = Style::row();
        local_actions_st.wrap = true;
        local_actions_st.align = Some(ALIGN_CENTER);
        local_actions_st.gap = Some(8.0);
        let local_actions = b.div_box(
            Some(false),
            Some(&local_actions_st),
            None,
            vec![
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_open_themes_folder(),
                    KEY_OPEN_THEMES_DIR,
                    "pv_open_themes_dir",
                    p.bg_pill,
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_load_missing_themes(),
                    KEY_RELOAD_THEMES,
                    "pv_reload_themes",
                    p.bg_pill,
                ),
            ],
        );
        let mut file_list_st = Style::row();
        file_list_st.wrap = true;
        file_list_st.gap = Some(12.0);
        file_list_st.width = Some(Length::Fraction(1.0));
        let mut local_children = Vec::with_capacity(local_files.len().max(1));
        if local_files.is_empty() {
            let mut empty_st = Style::row();
            empty_st.align = Some(ALIGN_CENTER);
            empty_st.gap = Some(8.0);
            empty_st.padding = Some([12.0, 14.0, 12.0, 14.0]);
            empty_st.radius = Some(8.0);
            empty_st.background = Some(p.bg_input);
            empty_st.border = Some((1.0, p.border_subtle));
            empty_st.width = Some(Length::Fraction(1.0));
            let mut empty_items = Vec::with_capacity(2);
            if let Some(ic) = b.icon("icons/CircleInformation.svg", 14.0, p.text_muted) {
                empty_items.push(ic);
            }
            empty_items.push(styled_text(
                b,
                SharedString::from_owned(crate::embedded::i18n::tr_themes_empty(&folder)),
                12.0,
                p.text_muted,
            ));
            local_children.push(b.div_box(Some(false), Some(&empty_st), None, empty_items));
        } else {
            for (idx, path) in local_files.iter().take(64).enumerate() {
                let is_active = css_file.as_deref() == Some(path.to_string_lossy().as_ref());
                local_children.push(theme_file_grid_card(
                    b,
                    p,
                    path,
                    is_active,
                    KEY_THEME_FILE_BASE + idx as u64,
                ));
            }
        }
        let local_list = b.div_box(Some(true), Some(&file_list_st), None, local_children);
        let local_card = theme_card(
            b,
            p,
            crate::embedded::i18n::tr_installed_themes_title(),
            Some(local_body),
            Some(local_actions),
            vec![local_list],
        );

        let mut steps_box_st = Style::row();
        steps_box_st.align = Some(ALIGN_CENTER);
        steps_box_st.gap = Some(10.0);
        steps_box_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
        steps_box_st.radius = Some(8.0);
        steps_box_st.background = Some(p.bg_input);
        steps_box_st.border = Some((1.0, p.border_subtle));
        steps_box_st.width = Some(Length::Fraction(1.0));
        let mut steps_items = Vec::with_capacity(2);
        if let Some(ic) = b.icon("icons/CircleInformation.svg", 15.0, p.text_muted) {
            steps_items.push(ic);
        }
        steps_items.push(styled_text(
            b,
            SharedString::from_owned(crate::embedded::i18n::tr_themes_online_steps(&folder)),
            12.0,
            p.text_muted,
        ));
        let steps_box = b.div_box(Some(false), Some(&steps_box_st), None, steps_items);
        let online_card = theme_card(
            b,
            p,
            crate::embedded::i18n::tr_online_themes(),
            Some(SharedString::of(crate::embedded::i18n::tr_online_themes_desc())),
            None,
            vec![steps_box],
        );
        let mut ro_banner_st = Style::row();
        ro_banner_st.align = Some(ALIGN_CENTER);
        ro_banner_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        ro_banner_st.gap = Some(10.0);
        ro_banner_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
        ro_banner_st.radius = Some(8.0);
        ro_banner_st.background = Some(p.bg_card_alt);
        ro_banner_st.border = Some((1.0, p.bg_accent));
        ro_banner_st.width = Some(Length::Fraction(1.0));
        let mut ro_left_st = Style::row();
        ro_left_st.align = Some(ALIGN_CENTER);
        ro_left_st.gap = Some(8.0);
        ro_left_st.grow = Some(1.0);
        ro_left_st.shrink = Some(1.0);
        let mut ro_left_items = Vec::with_capacity(2);
        if let Some(ic) = b.icon("icons/Warning.svg", 15.0, p.bg_accent) {
            ro_left_items.push(ic);
        }
        ro_left_items.push(styled_text(
            b,
            SharedString::of(crate::embedded::i18n::tr_quickcss_readonly_note()),
            12.0,
            p.text_primary,
        ));
        let mut ro_items = vec![b.div_box(Some(false), Some(&ro_left_st), None, ro_left_items)];
        if is_active_pvtheme {
            ro_items.push(build_styled_button(
                b,
                crate::embedded::i18n::tr_pack_unpack_btn(),
                KEY_THEME_PACK_UNPACK,
                "pv_theme_pack_unpack_qc",
                p.bg_accent,
            ));
        }
        let readonly_banner = b.div_box(Some(false), Some(&ro_banner_st), None, ro_items);

        return b.div_box(
            Some(true),
            Some(&col_st),
            None,
            vec![
                header_bar,
                overview_row,
                readonly_banner,
                warn_banner,
                quickcss_card,
                local_card,
                online_card,
            ],
        );
    }

    // Subtab 2: PV Studio (Visual `.pvtheme` editor with live mini preview)
    if subtab == 2 {
        if let Some(view) = super::studio_non_editable_project() {
            let display_name = if view.meta.name.trim().is_empty() {
                view.meta.id.clone()
            } else {
                view.meta.name.clone()
            };
            let mut info_st = Style::row();
            info_st.align = Some(ALIGN_CENTER);
            info_st.gap = Some(12.0);
            info_st.padding = Some([12.0, 14.0, 12.0, 14.0]);
            info_st.radius = Some(8.0);
            info_st.background = Some(p.bg_warn);
            info_st.border = Some((1.0, p.border_warn));
            info_st.width = Some(Length::Fraction(1.0));
            let mut info_items: Vec<AnySlot> = Vec::new();
            if let Some(ic) = b.icon("icons/Warning.svg", 18.0, p.text_primary) {
                info_items.push(ic);
            }
            let mut info_text_st = Style::column();
            info_text_st.gap = Some(4.0);
            info_text_st.grow = Some(1.0);
            info_text_st.shrink = Some(1.0);
            info_text_st.min_width = Some(Length::Px(0.0));
            info_text_st.width = Some(Length::Fraction(1.0));
            let mut info_text_items = vec![
                styled_text_weighted(
                    b,
                    SharedString::from_owned(display_name),
                    14.0,
                    p.text_primary,
                    Some(WEIGHT_SEMIBOLD),
                ),
                styled_text(
                    b,
                    SharedString::from_owned(format!(
                        "{}: {}",
                        crate::embedded::i18n::tr_studio_project_non_editable_badge(),
                        view.reason.message()
                    )),
                    12.0,
                    p.text_primary,
                ),
            ];
            if !view.meta.source.trim().is_empty() {
                info_text_items.push(styled_text(
                    b,
                    SharedString::from_owned(view.meta.source.clone()),
                    11.0,
                    p.text_muted,
                ));
            }
            info_items.push(b.div_box(
                Some(true),
                Some(&info_text_st),
                None,
                info_text_items,
            ));
            let info_box = b.div_box(Some(false), Some(&info_st), None, info_items);

            let mut actions_st = Style::row();
            actions_st.wrap = true;
            actions_st.align = Some(ALIGN_CENTER);
            actions_st.gap = Some(8.0);
            let mut action_items: Vec<AnySlot> = Vec::new();
            if view.unpack_pack.is_some() {
                action_items.push(build_styled_button(
                    b,
                    crate::embedded::i18n::tr_pack_unpack_btn(),
                    KEY_STUDIO_PROJECT_NON_EDITABLE_UNPACK,
                    "pv_studio_noneditable_unpack",
                    p.bg_accent,
                ));
            }
            action_items.push(build_styled_button(
                b,
                crate::embedded::i18n::tr_studio_project_back(),
                KEY_STUDIO_PROJECT_NON_EDITABLE_BACK,
                "pv_studio_noneditable_back",
                if view.unpack_pack.is_some() { p.bg_pill } else { p.bg_accent },
            ));
            if view.deletable {
                action_items.push(build_icon_button(
                    b,
                    "icons/Trash.svg",
                    crate::embedded::i18n::tr_studio_project_delete_btn(),
                    KEY_STUDIO_PROJECT_NON_EDITABLE_DELETE,
                    "pv_studio_noneditable_delete",
                    p.bg_danger,
                ));
            }
            let actions = b.div_box(Some(false), Some(&actions_st), None, action_items);
            let non_editable_card = theme_card(
                b,
                p,
                crate::embedded::i18n::tr_studio_project_non_editable_title(),
                Some(SharedString::of(
                    crate::embedded::i18n::tr_studio_project_non_editable_desc(),
                )),
                None,
                vec![info_box, actions],
            );
            return b.div_box(
                Some(true),
                Some(&col_st),
                None,
                vec![header_bar, non_editable_card],
            );
        }
        let Some(project_source) = super::studio_project_source() else {
            let mut start_row_st = Style::row();
            start_row_st.wrap = true;
            start_row_st.align = Some(ALIGN_CENTER);
            start_row_st.gap = Some(10.0);
            let start_row = b.div_box(
                Some(false),
                Some(&start_row_st),
                None,
                vec![
                    build_styled_button(
                        b,
                        crate::embedded::i18n::tr_studio_project_btn_original(),
                        KEY_THEME_STUDIO_PROJECT_ORIGINAL,
                        "pv_studio_proj_original",
                        p.bg_accent,
                    ),
                    build_styled_button(
                        b,
                        crate::embedded::i18n::tr_studio_project_btn_css(),
                        KEY_THEME_STUDIO_PROJECT_CSS,
                        "pv_studio_proj_css",
                        p.bg_pill,
                    ),
                ],
            );

            let installed = list_local_themes();
            let mut installed_items: Vec<AnySlot> = Vec::new();
            if installed.is_empty() {
                installed_items.push(styled_text(
                    b,
                    SharedString::of(crate::embedded::i18n::tr_studio_project_installed_none()),
                    12.0,
                    p.text_muted,
                ));
            } else {
                for (idx, path) in installed.iter().take(20).enumerate() {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("theme")
                        .to_string();
                    let mut bst = Style::row();
                    bst.align = Some(ALIGN_CENTER);
                    bst.padding = Some([7.0, 12.0, 7.0, 12.0]);
                    bst.radius = Some(7.0);
                    bst.background = Some(p.bg_input);
                    bst.border = Some((1.0, p.border_subtle));
                    bst.pointer = true;
                    installed_items.push(b.div_box(
                        Some(false),
                        Some(&bst),
                        Some((
                            KEY_THEME_STUDIO_PROJECT_INSTALLED_BASE + idx as u64,
                            "pv_studio_proj_installed",
                        )),
                        vec![styled_text(b, SharedString::from_owned(name), 12.0, p.text_primary)],
                    ));
                }
            }
            let mut inst_row_st = Style::row();
            inst_row_st.wrap = true;
            inst_row_st.gap = Some(8.0);
            let inst_row = b.div_box(Some(false), Some(&inst_row_st), None, installed_items);

            let saved_projects = super::studio_list_projects();
            let mut card_children = vec![
                start_row,
                soft_divider(b, p),
                sub_section_label(
                    b,
                    p,
                    crate::embedded::i18n::tr_studio_project_installed_label(),
                ),
                inst_row,
            ];
            if !saved_projects.is_empty() {
                let mut saved_col_st = Style::column();
                saved_col_st.gap = Some(6.0);
                saved_col_st.width = Some(Length::Fraction(1.0));
                let mut saved_rows = Vec::new();
                for (idx, meta) in saved_projects.iter().take(30).enumerate() {
                    let blocked = super::studio_project_editability(meta).is_err();
                    let mut row_st = Style::row();
                    row_st.align = Some(ALIGN_CENTER);
                    row_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
                    row_st.gap = Some(8.0);
                    row_st.width = Some(Length::Fraction(1.0));
                    let mut sel_st = Style::row();
                    sel_st.align = Some(ALIGN_CENTER);
                    sel_st.gap = Some(6.0);
                    sel_st.grow = Some(1.0);
                    sel_st.shrink = Some(1.0);
                    sel_st.padding = Some([7.0, 12.0, 7.0, 12.0]);
                    sel_st.radius = Some(7.0);
                    sel_st.background = Some(if blocked { p.bg_warn } else { p.bg_input });
                    sel_st.border = Some((
                        1.0,
                        if blocked { p.border_warn } else { p.border_subtle },
                    ));
                    sel_st.pointer = true;
                    let mut sel_children: Vec<AnySlot> = Vec::new();
                    if blocked {
                        if let Some(ic) = b.icon("icons/Warning.svg", 13.0, p.text_primary) {
                            sel_children.push(ic);
                        }
                    }
                    let label = if blocked {
                        format!(
                            "{} ({})",
                            meta.name,
                            crate::embedded::i18n::tr_studio_project_non_editable_badge()
                        )
                    } else {
                        format!("{} ({})", meta.name, meta.source)
                    };
                    sel_children.push(styled_text(
                        b,
                        SharedString::from_owned(label),
                        12.0,
                        p.text_primary,
                    ));
                    let sel_btn = b.div_box(
                        Some(false),
                        Some(&sel_st),
                        Some((KEY_STUDIO_PROJECT_SWITCH_BASE + idx as u64, "pv_studio_proj_open")),
                        sel_children,
                    );
                    let mut del_st = Style::row();
                    del_st.align = Some(ALIGN_CENTER);
                    del_st.justify = Some(JUSTIFY_CENTER);
                    del_st.width = Some(Length::Px(28.0));
                    del_st.height = Some(Length::Px(28.0));
                    del_st.radius = Some(7.0);
                    del_st.background = Some(p.bg_input);
                    del_st.border = Some((1.0, p.border_subtle));
                    del_st.pointer = true;
                    let del_children = b.icon("icons/Trash.svg", 12.0, p.text_muted).into_iter().collect();
                    let del_btn = b.div_box(
                        Some(false),
                        Some(&del_st),
                        Some((KEY_STUDIO_PROJECT_DELETE_BASE + idx as u64, "pv_studio_proj_del")),
                        del_children,
                    );
                    saved_rows.push(b.div_box(Some(false), Some(&row_st), None, vec![sel_btn, del_btn]));
                }
                card_children.push(soft_divider(b, p));
                card_children.push(sub_section_label(
                    b,
                    p,
                    crate::embedded::i18n::tr_studio_project_saved_list(),
                ));
                card_children.push(b.div_box(Some(false), Some(&saved_col_st), None, saved_rows));
            }
            let project_card = theme_card(
                b,
                p,
                crate::embedded::i18n::tr_studio_project_title(),
                Some(SharedString::of(crate::embedded::i18n::tr_studio_project_desc())),
                None,
                card_children,
            );
            return b.div_box(Some(true), Some(&col_st), None, vec![header_bar, project_card]);
        };

        let mut proj_bar_st = Style::column();
        proj_bar_st.gap = Some(10.0);
        proj_bar_st.padding = Some([10.0, 14.0, 10.0, 14.0]);
        proj_bar_st.radius = Some(8.0);
        proj_bar_st.background = Some(p.bg_card);
        proj_bar_st.border = Some((1.0, p.border_subtle));
        proj_bar_st.width = Some(Length::Fraction(1.0));

        let mut proj_top_st = Style::row();
        proj_top_st.align = Some(ALIGN_CENTER);
        proj_top_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        proj_top_st.wrap = true;
        proj_top_st.gap = Some(8.0);
        proj_top_st.width = Some(Length::Fraction(1.0));

        let proj_name = super::studio_active_project_name();
        let rename_focused = super::STUDIO_RENAME_FOCUSED.load(Ordering::Acquire);
        let mut name_row_st = Style::row();
        name_row_st.align = Some(ALIGN_CENTER);
        name_row_st.gap = Some(8.0);
        let mut name_items: Vec<AnySlot> = Vec::new();
        if rename_focused {
            let input_val = super::STUDIO_RENAME_INPUT
                .lock()
                .map(|s| s.clone())
                .unwrap_or_default();
            let mut inp_st = Style::row();
            inp_st.align = Some(ALIGN_CENTER);
            inp_st.width = Some(Length::Px(190.0));
            inp_st.padding = Some([5.0, 10.0, 5.0, 10.0]);
            inp_st.radius = Some(6.0);
            inp_st.background = Some(p.bg_input);
            inp_st.border = Some((1.5, p.bg_accent));
            inp_st.pointer = true;
            name_items.push(b.div_box(
                Some(false),
                Some(&inp_st),
                Some((KEY_STUDIO_PROJECT_RENAME_FOCUS, "pv_studio_rename_inp")),
                vec![styled_text(b, SharedString::from_owned(input_val), 12.5, p.text_primary)],
            ));
            name_items.push(build_styled_button(
                b,
                crate::embedded::i18n::tr_studio_project_save_name(),
                KEY_STUDIO_PROJECT_RENAME_SAVE,
                "pv_studio_rename_save",
                p.bg_accent,
            ));
        } else {
            let display_title = if proj_name.is_empty() {
                crate::embedded::i18n::tr_studio_project_active(project_source.label())
            } else {
                format!("{proj_name} ({})", project_source.label())
            };
            name_items.push(styled_text_weighted(
                b,
                SharedString::from_owned(display_title),
                13.0,
                p.text_primary,
                Some(WEIGHT_SEMIBOLD),
            ));
            name_items.push(build_styled_button(
                b,
                crate::embedded::i18n::tr_studio_project_rename(),
                KEY_STUDIO_PROJECT_RENAME_FOCUS,
                "pv_studio_rename_btn",
                p.bg_pill,
            ));
        }
        let name_block = b.div_box(Some(false), Some(&name_row_st), None, name_items);

        let mut proj_btns_st = Style::row();
        proj_btns_st.align = Some(ALIGN_CENTER);
        proj_btns_st.wrap = true;
        proj_btns_st.gap = Some(6.0);
        let picker_open = super::STUDIO_PROJECT_PICKER_OPEN.load(Ordering::Acquire);
        let switcher_open = super::STUDIO_PROJECT_SWITCHER_OPEN.load(Ordering::Acquire);
        let proj_btns = b.div_box(
            Some(false),
            Some(&proj_btns_st),
            None,
            vec![
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_project_new(),
                    KEY_STUDIO_PROJECT_NEW,
                    "pv_studio_proj_new",
                    if picker_open { p.bg_accent } else { p.bg_pill },
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_project_switch(),
                    KEY_STUDIO_PROJECT_SWITCH_TOGGLE,
                    "pv_studio_proj_switch",
                    if switcher_open { p.bg_accent } else { p.bg_pill },
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_project_export(),
                    KEY_STUDIO_PROJECT_EXPORT,
                    "pv_studio_proj_export",
                    p.bg_accent,
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_project_open_css(),
                    KEY_THEME_PACK_EDIT_CSS,
                    "pv_studio_open_css",
                    p.bg_pill,
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_project_close(),
                    KEY_THEME_STUDIO_PROJECT_CLOSE,
                    "pv_studio_proj_close",
                    p.bg_pill,
                ),
            ],
        );
        let mut proj_bar_children = vec![b.div_box(
            Some(false),
            Some(&proj_top_st),
            None,
            vec![name_block, proj_btns],
        )];
        if picker_open {
            let mut pk_st = Style::row();
            pk_st.wrap = true;
            pk_st.align = Some(ALIGN_CENTER);
            pk_st.gap = Some(8.0);
            let mut pk_items = vec![
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_project_btn_original(),
                    KEY_THEME_STUDIO_PROJECT_ORIGINAL,
                    "pv_studio_proj_original",
                    p.bg_accent,
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_project_btn_css(),
                    KEY_THEME_STUDIO_PROJECT_CSS,
                    "pv_studio_proj_css",
                    p.bg_pill,
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_close_cancel(),
                    KEY_STUDIO_PROJECT_NEW_CANCEL,
                    "pv_studio_proj_new_cancel",
                    p.bg_input,
                ),
            ];
            for (idx, path) in list_local_themes().iter().take(12).enumerate() {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("theme")
                    .to_string();
                let mut bst = Style::row();
                bst.align = Some(ALIGN_CENTER);
                bst.padding = Some([6.0, 10.0, 6.0, 10.0]);
                bst.radius = Some(6.0);
                bst.background = Some(p.bg_input);
                bst.border = Some((1.0, p.border_subtle));
                bst.pointer = true;
                pk_items.push(b.div_box(
                    Some(false),
                    Some(&bst),
                    Some((
                        KEY_THEME_STUDIO_PROJECT_INSTALLED_BASE + idx as u64,
                        "pv_studio_proj_installed",
                    )),
                    vec![styled_text(b, SharedString::from_owned(name), 12.0, p.text_primary)],
                ));
            }
            proj_bar_children.push(soft_divider(b, p));
            proj_bar_children.push(b.div_box(Some(false), Some(&pk_st), None, pk_items));
        }
        if switcher_open {
            let saved = super::studio_list_projects();
            let active_id = super::studio_active_project_id();
            let mut sw_col_st = Style::column();
            sw_col_st.gap = Some(6.0);
            sw_col_st.width = Some(Length::Fraction(1.0));
            let mut sw_items: Vec<AnySlot> = vec![styled_text_weighted(
                b,
                SharedString::of(crate::embedded::i18n::tr_studio_project_saved_list()),
                12.0,
                p.text_muted,
                Some(WEIGHT_SEMIBOLD),
            )];
            if saved.is_empty() {
                sw_items.push(styled_text(
                    b,
                    SharedString::of(crate::embedded::i18n::tr_studio_project_none_saved()),
                    12.0,
                    p.text_muted,
                ));
            } else {
                for (idx, meta) in saved.iter().take(30).enumerate() {
                    let is_cur = active_id.as_deref() == Some(meta.id.as_str());
                    let blocked = super::studio_project_editability(meta).is_err();
                    let mut row_st = Style::row();
                    row_st.align = Some(ALIGN_CENTER);
                    row_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
                    row_st.gap = Some(8.0);
                    row_st.width = Some(Length::Fraction(1.0));
                    let mut sel_st = Style::row();
                    sel_st.align = Some(ALIGN_CENTER);
                    sel_st.gap = Some(6.0);
                    sel_st.grow = Some(1.0);
                    sel_st.shrink = Some(1.0);
                    sel_st.padding = Some([6.0, 10.0, 6.0, 10.0]);
                    sel_st.radius = Some(6.0);
                    sel_st.background = Some(if blocked {
                        p.bg_warn
                    } else if is_cur {
                        p.bg_accent
                    } else {
                        p.bg_input
                    });
                    sel_st.border = Some((
                        1.0,
                        if blocked { p.border_warn } else { p.border_subtle },
                    ));
                    sel_st.pointer = true;
                    let mut sel_children: Vec<AnySlot> = Vec::new();
                    if blocked {
                        if let Some(ic) = b.icon("icons/Warning.svg", 13.0, p.text_primary) {
                            sel_children.push(ic);
                        }
                    }
                    let label = if blocked {
                        format!(
                            "{} ({})",
                            meta.name,
                            crate::embedded::i18n::tr_studio_project_non_editable_badge()
                        )
                    } else {
                        format!("{} ({})", meta.name, meta.source)
                    };
                    sel_children.push(styled_text(
                        b,
                        SharedString::from_owned(label),
                        12.0,
                        if is_cur && !blocked {
                            p.text_on_accent
                        } else {
                            p.text_primary
                        },
                    ));
                    let sel_btn = b.div_box(
                        Some(false),
                        Some(&sel_st),
                        Some((KEY_STUDIO_PROJECT_SWITCH_BASE + idx as u64, "pv_studio_proj_sw_item")),
                        sel_children,
                    );
                    let mut del_st = Style::row();
                    del_st.align = Some(ALIGN_CENTER);
                    del_st.justify = Some(JUSTIFY_CENTER);
                    del_st.width = Some(Length::Px(26.0));
                    del_st.height = Some(Length::Px(26.0));
                    del_st.radius = Some(6.0);
                    del_st.background = Some(p.bg_input);
                    del_st.border = Some((1.0, p.border_subtle));
                    del_st.pointer = true;
                    let del_children = b.icon("icons/Trash.svg", 12.0, p.text_muted).into_iter().collect();
                    let del_btn = b.div_box(
                        Some(false),
                        Some(&del_st),
                        Some((KEY_STUDIO_PROJECT_DELETE_BASE + idx as u64, "pv_studio_proj_del")),
                        del_children,
                    );
                    sw_items.push(b.div_box(Some(false), Some(&row_st), None, vec![sel_btn, del_btn]));
                }
            }
            proj_bar_children.push(soft_divider(b, p));
            proj_bar_children.push(b.div_box(Some(false), Some(&sw_col_st), None, sw_items));
        }
        let project_status_bar = b.div_box(Some(false), Some(&proj_bar_st), None, proj_bar_children);

        let draft = THEME_STUDIO_DRAFT.lock().map(|d| *d).unwrap_or_default();
        let mut preview_wrap_st = Style::row();
        preview_wrap_st.width = Some(Length::Fraction(1.0));
        preview_wrap_st.justify = Some(JUSTIFY_CENTER);
        preview_wrap_st.align = Some(ALIGN_CENTER);
        let preview_wrap = b.div_box(
            Some(false),
            Some(&preview_wrap_st),
            None,
            vec![studio_mini_preview(b, p, draft)],
        );

        let preview_card = theme_card(
            b,
            p,
            crate::embedded::i18n::tr_studio_preview_title(),
            None,
            None,
            vec![preview_wrap],
        );

        // Quick Style Presets card (separated cleanly from sliders/colors)
        let mut preset_row_st = Style::row();
        preset_row_st.wrap = true;
        preset_row_st.align = Some(ALIGN_CENTER);
        preset_row_st.gap = Some(8.0);
        let preset_btns: Vec<AnySlot> = (0..STUDIO_PRESET_COUNT)
            .map(|idx| {
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_preset_name(idx),
                    KEY_THEME_STUDIO_PRESET_BASE + idx as u64,
                    "pv_studio_preset",
                    p.bg_pill,
                )
            })
            .collect();
        let presets_card = theme_card(
            b,
            p,
            crate::embedded::i18n::tr_studio_presets_label(),
            None,
            None,
            vec![b.div_box(Some(false), Some(&preset_row_st), None, preset_btns)],
        );

        let studio_target = (STUDIO_PALETTE_TARGET.load(Ordering::Acquire) as usize).min(2);
        let studio_targets = [
            (
                crate::embedded::i18n::tr_studio_accent_label(),
                draft.accent_rgba,
                false,
            ),
            (
                crate::embedded::i18n::tr_studio_tint_label(),
                draft.tint_rgba,
                false,
            ),
            (
                crate::embedded::i18n::tr_studio_panel_color_label(),
                draft.panel_rgb(),
                draft.panel_rgba.is_none(),
            ),
        ];
        let studio_colors_picker = render_original_color_picker(
            b,
            p,
            &studio_targets,
            studio_target,
            KEY_PALETTE_TARGET_BASE,
            studio_target == 2,
        );

        let mut blur_mode_items = vec![styled_text(
            b,
            SharedString::of(crate::embedded::i18n::tr_studio_blur_mode_label()),
            12.5,
            p.text_muted,
        )];
        for mode in 0..4u8 {
            blur_mode_items.push(build_styled_button(
                b,
                crate::embedded::i18n::tr_studio_blur_mode_opt(mode),
                KEY_THEME_STUDIO_BLUR_MODE_BASE + mode as u64,
                "pv_studio_blur_mode",
                if draft.blur_mode == mode { p.bg_accent } else { p.bg_pill },
            ));
        }
        let mut blur_mode_row_st = Style::row();
        blur_mode_row_st.align = Some(ALIGN_CENTER);
        blur_mode_row_st.gap = Some(6.0);
        blur_mode_row_st.wrap = true;
        let blur_mode_row = b.div_box(Some(false), Some(&blur_mode_row_st), None, blur_mode_items);

        let srow = |idx: usize, val: u8, unit: &'static str| -> AnySlot {
            studio_stepper_row(
                b,
                p,
                idx,
                val,
                StudioDraft::min_for(idx),
                StudioDraft::max_for(idx),
                unit,
                draft.is_edited(idx),
            )
        };
        let target_raw = super::STUDIO_OBJECT_TARGET.load(Ordering::Acquire);
        let is_global = target_raw == 255;
        let mut target_sel_st = Style::row();
        target_sel_st.wrap = true;
        target_sel_st.align = Some(ALIGN_CENTER);
        target_sel_st.gap = Some(6.0);
        let mut target_btns = Vec::with_capacity(pv_core::config::STUDIO_OBJECT_COUNT + 1);
        target_btns.push(build_styled_button(
            b,
            crate::embedded::i18n::tr_studio_obj_global(),
            KEY_STUDIO_OBJ_SELECT_GLOBAL,
            "pv_studio_obj_global",
            if is_global { p.bg_accent } else { p.bg_pill },
        ));
        for i in 0..pv_core::config::STUDIO_OBJECT_COUNT {
            let active = !is_global && target_raw as usize == i;
            let has_ov = !draft.panel_overrides[i].is_empty();
            let bg = if active {
                p.bg_accent
            } else {
                p.bg_pill
            };
            let border = if active {
                (1.5, p.bg_accent)
            } else if has_ov {
                (1.5, p.bg_accent.with_alpha(0.75))
            } else {
                (1.0, p.border_subtle)
            };
            let mut bst = Style::row();
            bst.align = Some(ALIGN_CENTER);
            bst.justify = Some(JUSTIFY_CENTER);
            bst.padding = Some([6.0, 12.0, 6.0, 12.0]);
            bst.radius = Some(7.0);
            bst.background = Some(bg);
            bst.border = Some(border);
            bst.pointer = true;
            let fg = if active { p.text_on_accent } else { p.text_primary };
            target_btns.push(b.div_box(
                Some(false),
                Some(&bst),
                Some((KEY_STUDIO_OBJ_SELECT_BASE + i as u64, "pv_studio_obj_sel")),
                vec![styled_text_weighted(
                    b,
                    SharedString::of(crate::embedded::i18n::tr_studio_obj_name(i)),
                    12.0,
                    fg,
                    Some(if active || has_ov { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM }),
                )],
            ));
        }
        let target_selector = b.div_box(Some(false), Some(&target_sel_st), None, target_btns);

        // Live target indicator banner so users immediately see which region is selected
        // and where it maps inside Discord (paired with the yellow highlight in the mini preview).
        let mut body: Vec<AnySlot> = vec![target_selector];
        if !is_global {
            let idx = (target_raw as usize).min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            let mut ind_st = Style::row();
            ind_st.align = Some(ALIGN_CENTER);
            ind_st.gap = Some(8.0);
            ind_st.width = Some(Length::Fraction(1.0));
            ind_st.padding = Some([7.0, 10.0, 7.0, 10.0]);
            ind_st.radius = Some(7.0);
            ind_st.background = Some(Hsla::rgba(0xffe0_661e));
            ind_st.border = Some((1.0, Hsla::rgba(0xffe0_66aa)));
            let mut dot_st = Style::default();
            dot_st.width = Some(Length::Px(8.0));
            dot_st.height = Some(Length::Px(8.0));
            dot_st.radius = Some(4.0);
            dot_st.background = Some(Hsla::rgba(0xffe0_66ff));
            let dot = b.div_box(None, Some(&dot_st), None, Vec::new());
            let loc_txt = format!(
                "{} — {}",
                crate::embedded::i18n::tr_studio_obj_name(idx),
                crate::embedded::i18n::tr_studio_obj_location(idx)
            );
            body.push(b.div_box(
                Some(false),
                Some(&ind_st),
                None,
                vec![
                    dot,
                    styled_text_weighted(
                        b,
                        SharedString::from_owned(loc_txt),
                        12.0,
                        p.text_primary,
                        Some(WEIGHT_MEDIUM),
                    ),
                ],
            ));
        }
        // Keep the single top interactive preview (`studio_mini_preview`) without duplicating a second preview below.
        body.push(soft_divider(b, p));
        if is_global {
            let rows = vec![
                // 1) 背景圖片與染色
                srow(0, draft.blur_px, "px"),
                srow(8, draft.bg_brightness_pct, "%"),
                srow(19, draft.bg_contrast_pct, "%"),
                srow(20, draft.bg_saturation_pct, "%"),
                srow(9, draft.tint_alpha_pct, "%"),
                // 2) 視窗外框
                srow(1, draft.padding_px, "px"),
                srow(2, draft.roundness_px, "px"),
                srow(13, draft.border_alpha_pct, "%"),
                srow(21, draft.divider_alpha_pct, "%"),
                // 3) 各區域不透明度
                srow(3, draft.serverlist_pct, "%"),
                srow(4, draft.left_pct, "%"),
                srow(5, draft.middle_pct, "%"),
                srow(6, draft.right_pct, "%"),
                srow(17, draft.header_alpha_pct, "%"),
                srow(12, draft.user_panel_pct, "%"),
                srow(7, draft.overlay_pct, "%"),
                // 4) 元件與互動
                srow(16, draft.card_alpha_pct, "%"),
                srow(11, draft.composer_alpha_pct, "%"),
                srow(10, draft.msg_alpha_pct, "%"),
                srow(18, draft.hover_alpha_pct, "%"),
            ];
            let studio_sliders_open = SECTION_STUDIO_SLIDERS_OPEN.load(Ordering::Acquire);
            let sliders_t = section_anim_step(&STUDIO_SLIDERS_ANIM, studio_sliders_open);
            let total_sliders = rows.len();
            let extra_sliders = total_sliders.saturating_sub(5);
            let shown_sliders = 5 + ((extra_sliders as f32 * sliders_t).ceil() as usize).min(extra_sliders);
            body.push(studio_colors_picker);
            body.push(soft_divider(b, p));
            body.push(blur_mode_row);
            body.extend(rows.into_iter().take(shown_sliders));
            if total_sliders > 5 {
                body.push(multi_option_toggle(
                    b,
                    p,
                    KEY_SECTION_STUDIO_SLIDERS_TOGGLE,
                    studio_sliders_open,
                    extra_sliders,
                ));
            }
        } else {
            let obj_idx = (target_raw as usize).min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            let ov = draft.panel_overrides[obj_idx];
            let build_obj_swatch_row = |label: &'static str,
                                        cur_rgba: Option<u32>,
                                        swatch_base: u64,
                                        swatch_eid: &'static str,
                                        auto_key: u64,
                                        auto_eid: &'static str| -> AnySlot {
                let mut r_st = Style::row();
                r_st.wrap = true;
                r_st.align = Some(ALIGN_CENTER);
                r_st.gap = Some(6.0);
                let mut lbl_st = Style::row();
                lbl_st.width = Some(Length::Px(120.0));
                lbl_st.min_width = Some(Length::Px(110.0));
                let lbl = b.div_box(
                    Some(false),
                    Some(&lbl_st),
                    None,
                    vec![styled_text_weighted(
                        b,
                        SharedString::of(label),
                        12.0,
                        p.text_primary,
                        Some(WEIGHT_MEDIUM),
                    )],
                );
                let mut items = Vec::with_capacity(10);
                items.push(lbl);
                for (s, hex) in THEME_PICKER_SWATCHES.iter().take(8).enumerate() {
                    let rgb = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0x5865f2);
                    let rgba = (rgb << 8) | 0xFF;
                    let selected = cur_rgba == Some(rgba);
                    let mut sw_st = Style::default();
                    sw_st.width = Some(Length::Px(22.0));
                    sw_st.height = Some(Length::Px(22.0));
                    sw_st.min_width = Some(Length::Px(22.0));
                    sw_st.min_height = Some(Length::Px(22.0));
                    sw_st.radius = Some(11.0);
                    sw_st.background = Some(Hsla::rgb(rgb, 1.0));
                    sw_st.border = Some((
                        if selected { 2.0 } else { 1.0 },
                        if selected { p.text_primary } else { p.border_subtle },
                    ));
                    sw_st.pointer = true;
                    items.push(b.div_box(
                        Some(false),
                        Some(&sw_st),
                        Some((swatch_base + s as u64, swatch_eid)),
                        Vec::new(),
                    ));
                }
                items.push(build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_obj_auto(),
                    auto_key,
                    auto_eid,
                    if cur_rgba.is_none() { p.bg_accent } else { p.bg_pill },
                ));
                b.div_box(Some(false), Some(&r_st), None, items)
            };
            body.push(build_obj_swatch_row(
                crate::embedded::i18n::tr_studio_obj_bg_color(),
                ov.bg_rgba,
                KEY_STUDIO_OBJ_BG_SWATCH_BASE,
                "pv_studio_obj_bg_swatch",
                KEY_STUDIO_OBJ_BG_AUTO,
                "pv_studio_obj_bg_auto",
            ));
            body.push(build_obj_swatch_row(
                crate::embedded::i18n::tr_studio_obj_border_color(),
                ov.border_rgba,
                KEY_STUDIO_OBJ_BORDER_SWATCH_BASE,
                "pv_studio_obj_border_swatch",
                KEY_STUDIO_OBJ_BORDER_AUTO,
                "pv_studio_obj_border_auto",
            ));
            body.push(build_obj_swatch_row(
                crate::embedded::i18n::tr_studio_obj_accent_color(),
                ov.accent_rgba,
                KEY_STUDIO_OBJ_ACCENT_SWATCH_BASE,
                "pv_studio_obj_accent_swatch",
                KEY_STUDIO_OBJ_ACCENT_AUTO,
                "pv_studio_obj_accent_auto",
            ));
            body.push(build_obj_swatch_row(
                crate::embedded::i18n::tr_studio_obj_text_color(),
                ov.text_rgba,
                KEY_STUDIO_OBJ_TEXT_SWATCH_BASE,
                "pv_studio_obj_text_swatch",
                KEY_STUDIO_OBJ_TEXT_AUTO,
                "pv_studio_obj_text_auto",
            ));
            body.push(soft_divider(b, p));
            let build_obj_slider_row = |label: &'static str,
                                        val_opt: Option<u8>,
                                        dec_key: u64,
                                        inc_key: u64,
                                        track_key: u64,
                                        reset_key: u64| -> AnySlot {
                let mut r_st = Style::row();
                r_st.align = Some(ALIGN_CENTER);
                r_st.gap = Some(8.0);
                r_st.width = Some(Length::Fraction(1.0));
                r_st.min_width = Some(Length::Px(0.0));
                let mut lbl_st = Style::row();
                lbl_st.width = Some(Length::Px(165.0));
                lbl_st.min_width = Some(Length::Px(145.0));
                let lbl = b.div_box(
                    Some(false),
                    Some(&lbl_st),
                    None,
                    vec![styled_text_weighted(
                        b,
                        SharedString::of(label),
                        12.5,
                        if val_opt.is_some() { p.text_primary } else { p.text_muted },
                        Some(WEIGHT_MEDIUM),
                    )],
                );
                let step_btn = |key: u64, icon: &'static str, eid: &'static str| -> AnySlot {
                    let mut bst = Style::row();
                    bst.align = Some(ALIGN_CENTER);
                    bst.justify = Some(JUSTIFY_CENTER);
                    bst.width = Some(Length::Px(24.0));
                    bst.height = Some(Length::Px(24.0));
                    bst.min_width = Some(Length::Px(24.0));
                    bst.min_height = Some(Length::Px(24.0));
                    bst.radius = Some(6.0);
                    bst.background = Some(p.bg_input);
                    bst.border = Some((1.0, p.border_subtle));
                    bst.pointer = true;
                    let children = b.icon(icon, 12.0, p.text_primary).into_iter().collect();
                    b.div_box(Some(false), Some(&bst), Some((key, eid)), children)
                };
                let dec_btn = step_btn(dec_key, "icons/Minus.svg", "pv_studio_obj_dec");
                let inc_btn = step_btn(inc_key, "icons/PlusSmall.svg", "pv_studio_obj_inc");
                let frac = (val_opt.unwrap_or(50) as f32 / 100.0).clamp(0.0, 1.0);
                let track = studio_slider_track(
                    b,
                    p,
                    frac,
                    val_opt.is_some(),
                    track_key,
                    "pv_studio_obj_track",
                );
                let val_txt = match val_opt {
                    Some(v) => SharedString::from_owned(format!("{v}%")),
                    None => SharedString::of(crate::embedded::i18n::tr_studio_obj_auto()),
                };
                let is_dragging = super::win32_input::active_slider_track_key() == Some(track_key);
                let mut val_st = Style::row();
                val_st.justify = Some(JUSTIFY_CENTER);
                val_st.align = Some(ALIGN_CENTER);
                val_st.width = Some(Length::Px(46.0));
                val_st.min_width = Some(Length::Px(46.0));
                val_st.height = Some(Length::Px(22.0));
                val_st.radius = Some(6.0);
                if is_dragging {
                    val_st.background = Some(p.bg_accent);
                }
                let val_box = b.div_box(
                    Some(false),
                    Some(&val_st),
                    None,
                    vec![styled_text_weighted(
                        b,
                        val_txt,
                        12.0,
                        if is_dragging { p.text_on_accent } else { p.text_primary },
                        Some(WEIGHT_SEMIBOLD),
                    )],
                );
                let reset_btn = studio_reset_icon_btn(
                    b,
                    p,
                    reset_key,
                    "pv_studio_obj_param_reset",
                    val_opt.is_some(),
                );
                b.div_box(
                    Some(false),
                    Some(&r_st),
                    None,
                    vec![lbl, dec_btn, track, inc_btn, val_box, reset_btn],
                )
            };
            body.push(build_obj_slider_row(
                crate::embedded::i18n::tr_studio_obj_opacity(),
                ov.opacity_pct,
                KEY_STUDIO_OBJ_ALPHA_DEC,
                KEY_STUDIO_OBJ_ALPHA_INC,
                KEY_THEME_STUDIO_OBJ_TRACK_BASE,
                KEY_STUDIO_OBJ_ALPHA_RESET,
            ));
            body.push(build_obj_slider_row(
                crate::embedded::i18n::tr_studio_obj_border_opacity(),
                ov.border_alpha_pct,
                KEY_STUDIO_OBJ_BORDER_ALPHA_DEC,
                KEY_STUDIO_OBJ_BORDER_ALPHA_INC,
                KEY_THEME_STUDIO_OBJ_TRACK_BASE + 1,
                KEY_STUDIO_OBJ_BORDER_ALPHA_RESET,
            ));
            body.push(build_obj_slider_row(
                crate::embedded::i18n::tr_studio_obj_accent_opacity(),
                ov.accent_alpha_pct,
                KEY_STUDIO_OBJ_ACCENT_ALPHA_DEC,
                KEY_STUDIO_OBJ_ACCENT_ALPHA_INC,
                KEY_THEME_STUDIO_OBJ_TRACK_BASE + 2,
                KEY_STUDIO_OBJ_ACCENT_ALPHA_RESET,
            ));
            body.push(build_obj_slider_row(
                crate::embedded::i18n::tr_studio_obj_text_opacity(),
                ov.text_alpha_pct,
                KEY_STUDIO_OBJ_TEXT_ALPHA_DEC,
                KEY_STUDIO_OBJ_TEXT_ALPHA_INC,
                KEY_THEME_STUDIO_OBJ_TRACK_BASE + 3,
                KEY_STUDIO_OBJ_TEXT_ALPHA_RESET,
            ));
            let mut obj_foot_st = Style::row();
            obj_foot_st.align = Some(ALIGN_CENTER);
            obj_foot_st.gap = Some(8.0);
            body.push(b.div_box(
                Some(false),
                Some(&obj_foot_st),
                None,
                vec![build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_obj_reset(),
                    KEY_STUDIO_OBJ_RESET,
                    "pv_studio_obj_reset",
                    p.bg_pill,
                )],
            ));
        }
        let controls_card = theme_card(
            b,
            p,
            crate::embedded::i18n::tr_studio_controls_title(),
            Some(SharedString::of(crate::embedded::i18n::tr_studio_controls_desc())),
            None,
            body,
        );

        // Backdrop Media (Media Library Modal) & Video Effects card
        let active_media_name: Option<String> = resolve_active_media_name();
        let active_media_display: Option<String> = resolve_active_media_display_name();
        let mut media_info_st = Style::row();
        media_info_st.align = Some(ALIGN_CENTER);
        media_info_st.gap = Some(8.0);
        media_info_st.padding = Some([8.0, 12.0, 8.0, 12.0]);
        media_info_st.radius = Some(7.0);
        media_info_st.background = Some(p.bg_input);
        media_info_st.border = Some((1.0, p.border_subtle));
        let mut media_info_items = Vec::with_capacity(2);
        if let Some(ic) = b.icon("icons/Image.svg", 14.0, p.text_muted) {
            media_info_items.push(ic);
        }
        media_info_items.push(styled_text(
            b,
            SharedString::from_owned(
                active_media_display
                    .unwrap_or_else(|| crate::embedded::i18n::tr_studio_media_none().to_string()),
            ),
            12.0,
            if active_media_name.is_some() { p.text_primary } else { p.text_muted },
        ));
        let mut media_btns_st = Style::row();
        media_btns_st.wrap = false;
        media_btns_st.shrink = Some(0.0);
        media_btns_st.align = Some(ALIGN_CENTER);
        media_btns_st.gap = Some(8.0);
        let media_btns = b.div_box(
            Some(false),
            Some(&media_btns_st),
            None,
            vec![
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_media_lib_open_btn(),
                    KEY_THEME_STUDIO_UPLOAD_MEDIA,
                    "pv_studio_upload_media",
                    p.bg_accent,
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_clear_media(),
                    KEY_THEME_STUDIO_CLEAR_MEDIA,
                    "pv_studio_clear_media",
                    p.bg_pill,
                ),
            ],
        );

        let mut vfx_row_st = Style::row();
        vfx_row_st.wrap = true;
        vfx_row_st.align = Some(ALIGN_CENTER);
        vfx_row_st.gap = Some(8.0);
        let loop_btn = |mode: u8| -> AnySlot {
            let active = draft.video_loop_mode == mode;
            build_styled_button(
                b,
                crate::embedded::i18n::tr_studio_video_loop(mode),
                KEY_THEME_VIDEO_LOOP_BASE + mode as u64,
                "pv_video_loop",
                if active { p.bg_accent } else { p.bg_pill },
            )
        };
        let vfx_playback_row = b.div_box(
            Some(false),
            Some(&vfx_row_st),
            None,
            vec![
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_video_seek_back_10s(),
                    KEY_THEME_VIDEO_SEEK_BACK_10S,
                    "pv_video_seek_back_10s",
                    p.bg_pill,
                ),
                build_styled_button(
                    b,
                    if draft.video_paused {
                        crate::embedded::i18n::tr_studio_video_play()
                    } else {
                        crate::embedded::i18n::tr_studio_video_pause()
                    },
                    KEY_THEME_VIDEO_PLAY_PAUSE,
                    "pv_video_play_pause",
                    if draft.video_paused { p.bg_pill } else { p.bg_accent },
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_video_seek_fwd_10s(),
                    KEY_THEME_VIDEO_SEEK_FWD_10S,
                    "pv_video_seek_fwd_10s",
                    p.bg_pill,
                ),
                loop_btn(0),
                loop_btn(1),
                loop_btn(2),
                build_styled_button(
                    b,
                    "-",
                    KEY_THEME_VIDEO_SPEED_DEC,
                    "pv_video_speed_dec",
                    p.bg_pill,
                ),
                styled_text(
                    b,
                    SharedString::from_owned(format!(
                        "{} {:.2}x",
                        crate::embedded::i18n::tr_studio_video_speed(),
                        draft.video_speed_pct as f32 / 100.0
                    )),
                    12.0,
                    p.text_primary,
                ),
                build_styled_button(
                    b,
                    "+",
                    KEY_THEME_VIDEO_SPEED_INC,
                    "pv_video_speed_inc",
                    p.bg_pill,
                ),
            ],
        );
        let vfx_filter_row = b.div_box(
            Some(false),
            Some(&vfx_row_st),
            None,
            vec![
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_video_mirror(),
                    KEY_THEME_VIDEO_MIRROR,
                    "pv_video_mirror",
                    if draft.video_mirror { p.bg_accent } else { p.bg_pill },
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_studio_video_grayscale(),
                    KEY_THEME_VIDEO_GRAYSCALE,
                    "pv_video_gray",
                    if draft.video_grayscale { p.bg_accent } else { p.bg_pill },
                ),
                build_styled_button(
                    b,
                    "-",
                    KEY_THEME_VIDEO_VIGNETTE_DEC,
                    "pv_video_vig_dec",
                    p.bg_pill,
                ),
                styled_text(
                    b,
                    SharedString::from_owned(format!(
                        "{} {}%",
                        crate::embedded::i18n::tr_studio_video_vignette(),
                        draft.video_vignette_pct
                    )),
                    12.0,
                    p.text_primary,
                ),
                build_styled_button(
                    b,
                    "+",
                    KEY_THEME_VIDEO_VIGNETTE_INC,
                    "pv_video_vig_inc",
                    p.bg_pill,
                ),
            ],
        );
        let mut media_file_row_st = Style::row();
        media_file_row_st.align = Some(ALIGN_CENTER);
        media_file_row_st.gap = Some(10.0);
        media_file_row_st.width = Some(Length::Fraction(1.0));
        let mut media_pill_flex = media_info_st.clone();
        media_pill_flex.grow = Some(1.0);
        media_pill_flex.shrink = Some(1.0);
        media_pill_flex.min_width = Some(Length::Px(0.0));
        let media_info_pill = b.div_box(Some(false), Some(&media_pill_flex), None, media_info_items);
        let media_file_row = b.div_box(
            Some(false),
            Some(&media_file_row_st),
            None,
            vec![media_info_pill, media_btns],
        );
        let active_media_ref = active_media_name.as_deref();
        let is_video_media = active_media_ref.is_some_and(crate::video_backdrop::is_video_extension);
        let is_image_media = active_media_ref.is_some() && !is_video_media;
        let vfx_open = SECTION_VIDEO_VFX_OPEN.load(Ordering::Acquire);

        let build_opt_btn = |label: &'static str,
                             key: u64,
                             id: &'static str,
                             active: bool,
                             enabled: bool|
         -> AnySlot {
            if enabled {
                build_styled_button(
                    b,
                    label,
                    key,
                    id,
                    if active { p.bg_accent } else { p.bg_pill },
                )
            } else {
                let mut dis_st = Style::row();
                dis_st.align = Some(ALIGN_CENTER);
                dis_st.justify = Some(JUSTIFY_CENTER);
                dis_st.padding = Some([6.0, 12.0, 6.0, 12.0]);
                dis_st.radius = Some(6.0);
                dis_st.background = Some(Hsla {
                    a: (p.bg_input.a * 0.55).clamp(0.0, 1.0),
                    ..p.bg_input
                });
                dis_st.border = Some((
                    1.0,
                    Hsla {
                        a: (p.border_subtle.a * 0.6).clamp(0.0, 1.0),
                        ..p.border_subtle
                    },
                ));
                b.div_box(
                    Some(false),
                    Some(&dis_st),
                    None,
                    vec![styled_text(
                        b,
                        SharedString::of(label),
                        12.0,
                        Hsla {
                            a: 0.42,
                            ..p.text_muted
                        },
                    )],
                )
            }
        };

        const FPS_OPTIONS: [(u8, &str); 8] = [
            (0, ""),
            (15, "15"),
            (24, "24"),
            (30, "30"),
            (60, "60"),
            (120, "120"),
            (144, "144"),
            (240, "240"),
        ];
        let mut fps_items: Vec<AnySlot> = Vec::with_capacity(9);
        fps_items.push(styled_text(
            b,
            SharedString::of(crate::embedded::i18n::tr_studio_video_fps_label()),
            12.0,
            p.text_muted,
        ));
        let effective_fps = crate::video_backdrop::clamp_fps_for_media(draft.video_fps_limit, active_media_ref);
        let effective_quality = crate::video_backdrop::clamp_quality_for_media(draft.video_quality, active_media_ref);
        if (effective_fps != draft.video_fps_limit || effective_quality != draft.video_quality)
            && active_media_ref.is_some_and(crate::video_backdrop::is_video_extension)
            && crate::video_backdrop::source_info().is_some()
        {
            if let Ok(mut d) = THEME_STUDIO_DRAFT.try_lock() {
                d.video_fps_limit = effective_fps;
                d.video_quality = effective_quality;
            }
            crate::video_backdrop::set_playback_state(|s| {
                s.fps_limit = effective_fps;
                s.quality = effective_quality;
            });
        }
        for (idx, (val, lbl)) in FPS_OPTIONS.iter().enumerate() {
            let active = effective_fps == *val;
            let allowed = crate::video_backdrop::is_fps_allowed(*val, active_media_ref);
            let text = if *val == 0 {
                crate::embedded::i18n::tr_studio_video_fps_auto()
            } else {
                lbl
            };
            fps_items.push(build_opt_btn(
                text,
                KEY_THEME_VIDEO_FPS_BASE + idx as u64,
                "pv_video_fps",
                active && allowed,
                allowed,
            ));
        }
        let vfx_fps_row = b.div_box(Some(false), Some(&vfx_row_st), None, fps_items);

        let mut quality_items: Vec<AnySlot> = Vec::with_capacity(8);
        quality_items.push(styled_text(
            b,
            SharedString::of(crate::embedded::i18n::tr_studio_video_quality_label()),
            12.0,
            p.text_muted,
        ));
        for q in 0..7u8 {
            let active = effective_quality == q;
            let allowed = crate::video_backdrop::is_quality_allowed(q, active_media_ref);
            quality_items.push(build_opt_btn(
                crate::embedded::i18n::tr_studio_video_quality(q),
                KEY_THEME_VIDEO_QUALITY_BASE + q as u64,
                "pv_video_quality",
                active && allowed,
                allowed,
            ));
        }
        let vfx_quality_row = b.div_box(Some(false), Some(&vfx_row_st), None, quality_items);

        let mut fit_items: Vec<AnySlot> = Vec::with_capacity(5);
        fit_items.push(styled_text(
            b,
            SharedString::of(crate::embedded::i18n::tr_video_bg_fit_label()),
            12.0,
            p.text_muted,
        ));
        for fit in [2u8, 1u8, 0u8, 3u8] {
            fit_items.push(build_styled_button(
                b,
                crate::embedded::i18n::tr_video_bg_fit_mode(fit),
                KEY_VIDEO_BG_FIT_BASE + fit as u64,
                "pv_video_bg_fit",
                if video_cfg.bg_fit == fit { p.bg_accent } else { p.bg_pill },
            ));
        }
        let vfx_fit_row = b.div_box(Some(false), Some(&vfx_row_st), None, fit_items);

        let mut vfx_hdr_st = Style::row();
        vfx_hdr_st.width = Some(Length::Fraction(1.0));
        vfx_hdr_st.align = Some(ALIGN_CENTER);
        vfx_hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        vfx_hdr_st.padding = Some([6.0, 10.0, 6.0, 10.0]);
        vfx_hdr_st.radius = Some(7.0);
        vfx_hdr_st.background = Some(p.bg_input);
        vfx_hdr_st.border = Some((1.0, p.border_subtle));
        vfx_hdr_st.pointer = true;
        let mut vfx_hdr_items = vec![sub_section_label(
            b,
            p,
            crate::embedded::i18n::tr_studio_video_effects_label(),
        )];
        if let Some(ic) = b.icon(
            if vfx_open {
                "icons/ChevronSmallUp.svg"
            } else {
                "icons/ChevronSmallDown.svg"
            },
            16.0,
            p.text_muted,
        ) {
            vfx_hdr_items.push(ic);
        }
        let vfx_toggle_hdr = b.div_box(
            Some(false),
            Some(&vfx_hdr_st),
            Some((KEY_SECTION_VIDEO_VFX_TOGGLE, "pv_video_vfx_toggle")),
            vfx_hdr_items,
        );

        let audio_items = vec![
            build_styled_button(
                b,
                crate::embedded::i18n::tr_video_audio_enable(),
                KEY_VIDEO_AUDIO_TOGGLE,
                "pv_video_audio_toggle",
                if video_cfg.audio_enabled { p.bg_accent } else { p.bg_pill },
            ),
            styled_text(
                b,
                SharedString::from_owned(format!(
                    "{}: {}%",
                    crate::embedded::i18n::tr_video_audio_volume(),
                    video_cfg.audio_volume
                )),
                12.0,
                p.text_muted,
            ),
            build_styled_button(
                b,
                "-",
                KEY_VIDEO_AUDIO_VOL_DEC,
                "pv_video_vol_dec",
                p.bg_pill,
            ),
            build_styled_button(
                b,
                "+",
                KEY_VIDEO_AUDIO_VOL_INC,
                "pv_video_vol_inc",
                p.bg_pill,
            ),
        ];
        let vfx_audio_row = b.div_box(Some(false), Some(&vfx_row_st), None, audio_items);

        let mut vc_items = vec![styled_text(
            b,
            SharedString::of(crate::embedded::i18n::tr_video_vc_rule()),
            12.0,
            p.text_muted,
        )];
        for mode in 0..3u8 {
            vc_items.push(build_styled_button(
                b,
                crate::embedded::i18n::tr_video_rule_mode(mode),
                KEY_VIDEO_VC_MODE_BASE + mode as u64,
                "pv_video_vc_mode",
                if video_cfg.vc_behavior == mode { p.bg_accent } else { p.bg_pill },
            ));
        }
        vc_items.push(build_styled_button(
            b,
            crate::embedded::i18n::tr_video_vc_stream_pause(),
            KEY_VIDEO_VC_STREAM_PAUSE,
            "pv_video_vc_stream_pause",
            if video_cfg.pause_on_vc_stream { p.bg_accent } else { p.bg_pill },
        ));
        let vfx_vc_row = b.div_box(Some(false), Some(&vfx_row_st), None, vc_items);

        let mut other_app_items = vec![styled_text(
            b,
            SharedString::of(crate::embedded::i18n::tr_video_other_app_rule()),
            12.0,
            p.text_muted,
        )];
        for mode in 0..3u8 {
            other_app_items.push(build_styled_button(
                b,
                crate::embedded::i18n::tr_video_rule_mode(mode),
                KEY_VIDEO_OTHER_APP_BASE + mode as u64,
                "pv_video_other_app_mode",
                if video_cfg.other_audio_behavior == mode { p.bg_accent } else { p.bg_pill },
            ));
        }
        let vfx_other_app_row = b.div_box(Some(false), Some(&vfx_row_st), None, other_app_items);

        let mut autopause_items = vec![styled_text(
            b,
            SharedString::of(crate::embedded::i18n::tr_video_autopause_label()),
            12.0,
            p.text_muted,
        )];
        for mode in 0..3u8 {
            autopause_items.push(build_styled_button(
                b,
                crate::embedded::i18n::tr_video_autopause_mode(mode),
                KEY_VIDEO_AUTOPAUSE_BASE + mode as u64,
                "pv_video_autopause_mode",
                if video_cfg.auto_pause_mode == mode { p.bg_accent } else { p.bg_pill },
            ));
        }
        autopause_items.push(build_styled_button(
            b,
            crate::embedded::i18n::tr_video_unfocused_low_fps(),
            KEY_VIDEO_UNFOCUSED_LOW_FPS,
            "pv_video_unfocused_low_fps",
            if video_cfg.unfocused_low_fps { p.bg_accent } else { p.bg_pill },
        ));
        let vfx_autopause_row = b.div_box(Some(false), Some(&vfx_row_st), None, autopause_items);

        let vfx_timeline_row = if !is_image_media {
            let (live_pos_ms, dur_ms) = crate::video_backdrop::playback_timeline();
            let pos_ms = super::win32_input::timeline_scrub_preview()
                .unwrap_or(live_pos_ms)
                .min(if dur_ms > 0 { dur_ms } else { u64::MAX });
            let tl_frac = if dur_ms > 0 {
                (pos_ms as f32 / dur_ms as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let fmt_time = |ms: u64| -> String {
                let total_s = ms / 1000;
                let h = total_s / 3600;
                let m = (total_s % 3600) / 60;
                let s = total_s % 60;
                if h > 0 {
                    format!("{h}:{m:02}:{s:02}")
                } else {
                    format!("{m:02}:{s:02}")
                }
            };
            let time_label = if dur_ms > 0 {
                format!("{} / {}", fmt_time(pos_ms), fmt_time(dur_ms))
            } else {
                format!("{} / --:--", fmt_time(pos_ms))
            };
            let mut tl_row_st = Style::row();
            tl_row_st.align = Some(ALIGN_CENTER);
            tl_row_st.gap = Some(8.0);
            tl_row_st.width = Some(Length::Fraction(1.0));
            let mut tl_val_st = Style::default();
            tl_val_st.min_width = Some(Length::Px(82.0));
            tl_val_st.shrink = Some(0.0);
            let tl_val_box = b.div_box(
                Some(false),
                Some(&tl_val_st),
                None,
                vec![styled_text(
                    b,
                    SharedString::from_owned(time_label),
                    11.5,
                    p.text_muted,
                )],
            );
            Some(b.div_box(
                Some(false),
                Some(&tl_row_st),
                None,
                vec![
                    styled_text(
                        b,
                        SharedString::of(crate::embedded::i18n::tr_studio_video_timeline()),
                        12.0,
                        p.text_muted,
                    ),
                    studio_slider_track(
                        b,
                        p,
                        tl_frac,
                        dur_ms > 0,
                        KEY_THEME_VIDEO_TIMELINE_TRACK,
                        "pv_video_timeline_track",
                    ),
                    tl_val_box,
                ],
            ))
        } else {
            None
        };

        let mut vfx_rows: Vec<AnySlot> = Vec::new();
        if is_image_media {
            vfx_rows.push(styled_text(
                b,
                SharedString::of(crate::embedded::i18n::tr_studio_media_image_hint()),
                11.5,
                p.text_muted,
            ));
        }
        vfx_rows.push(vfx_filter_row);
        vfx_rows.push(soft_divider(b, p));
        vfx_rows.push(vfx_audio_row);
        vfx_rows.push(vfx_vc_row);
        vfx_rows.push(vfx_other_app_row);
        vfx_rows.push(vfx_autopause_row);

        let vfx_t = section_anim_step(&VIDEO_VFX_ANIM, vfx_open);
        let shown_vfx = ((vfx_rows.len() as f32) * vfx_t).ceil() as usize;
        let mut media_children = vec![
            media_file_row,
            soft_divider(b, p),
            vfx_fps_row,
            vfx_quality_row,
            vfx_fit_row,
            vfx_playback_row,
        ];
        if let Some(tl_row) = vfx_timeline_row {
            media_children.push(tl_row);
        }
        media_children.push(vfx_toggle_hdr);
        media_children.extend(vfx_rows.into_iter().take(shown_vfx));

        let media_card = theme_card(
            b,
            p,
            crate::embedded::i18n::tr_studio_media_title(),
            Some(SharedString::of(crate::embedded::i18n::tr_studio_media_desc())),
            None,
            media_children,
        );
        let mut pack_btns = vec![
            build_styled_button(
                b,
                crate::embedded::i18n::tr_theme_pack_new(),
                KEY_THEME_PACK_NEW,
                "pv_theme_pack_new",
                p.bg_pill,
            ),
            build_styled_button(
                b,
                crate::embedded::i18n::tr_theme_pack_edit_css(),
                KEY_THEME_PACK_EDIT_CSS,
                "pv_theme_pack_edit_css",
                p.bg_pill,
            ),
            build_styled_button(
                b,
                crate::embedded::i18n::tr_pack_export_btn(),
                KEY_THEME_PACK_BUILD,
                "pv_theme_pack_build",
                p.bg_accent,
            ),
            build_styled_button(
                b,
                crate::embedded::i18n::tr_theme_pack_import(),
                KEY_THEME_PACK_IMPORT,
                "pv_theme_pack_import",
                p.bg_pill,
            ),
        ];
        if is_active_pvtheme {
            pack_btns.push(build_styled_button(
                b,
                crate::embedded::i18n::tr_pack_unpack_btn(),
                KEY_THEME_PACK_UNPACK,
                "pv_theme_pack_unpack",
                p.bg_accent,
            ));
        }
        let mut pack_actions_st = Style::row();
        pack_actions_st.wrap = true;
        pack_actions_st.align = Some(ALIGN_CENTER);
        pack_actions_st.gap = Some(8.0);
        let pack_actions = b.div_box(Some(false), Some(&pack_actions_st), None, pack_btns);
        let pack_card = theme_card(
            b,
            p,
            crate::embedded::i18n::tr_theme_pack_title(),
            Some(SharedString::of(crate::embedded::i18n::tr_pack_workspace_note())),
            None,
            vec![pack_actions],
        );
        let custom_colors_card = build_custom_colors_card(b, p, accent_hex.as_deref(), &custom_colors);
        return b.div_box(
            Some(true),
            Some(&col_st),
            None,
            vec![
                header_bar,
                project_status_bar,
                preview_card,
                presets_card,
                media_card,
                controls_card,
                custom_colors_card,
                pack_card,
            ],
        );
    }
    let color_overrides = custom_colors.len();
    let live_colors = live_theme_colors();
    let nitro_active = live_colors.is_nitro_gradient();

    let none_label = crate::embedded::i18n::tr_none();
    let active_preset_idx = preset_index(base_theme.as_deref());
    let base_value = if active_preset_idx == 0 {
        none_label.to_string()
    } else {
        crate::embedded::i18n::tr_theme_preset(active_preset_idx).to_string()
    };
    let local_value = css_file
        .as_deref()
        .and_then(|p| std::path::Path::new(p).file_name().and_then(|n| n.to_str()))
        .unwrap_or(none_label)
        .to_string();
    let accent_value = accent_hex.clone().unwrap_or_else(|| none_label.to_string());
    let accent_dot = accent_hex
        .as_deref()
        .and_then(|h| u32::from_str_radix(h.trim().trim_start_matches('#'), 16).ok())
        .map(|rgb| Hsla::rgb(rgb, 1.0));

    // Compact 2-column status overview card.
    let mut grid_row_st = Style::row();
    grid_row_st.gap = Some(8.0);
    grid_row_st.width = Some(Length::Fraction(1.0));
    grid_row_st.min_width = Some(Length::Px(0.0));
    let row1 = b.div_box(
        Some(false),
        Some(&grid_row_st),
        None,
        vec![
            status_tile(
                b,
                p,
                crate::embedded::i18n::tr_themes_status_base_theme(),
                base_value,
                p.text_primary,
                Some(preset_preview_color(active_preset_idx, p)),
            ),
            status_tile(
                b,
                p,
                crate::embedded::i18n::tr_themes_status_accent(),
                accent_value,
                p.text_primary,
                accent_dot,
            ),
        ],
    );
    let row2 = b.div_box(
        Some(false),
        Some(&grid_row_st),
        None,
        vec![
            status_tile(
                b,
                p,
                crate::embedded::i18n::tr_themes_status_quickcss(),
                crate::embedded::i18n::tr_quickcss_value(quickcss_on, quickcss_bytes),
                if quickcss_on { p.bg_accent } else { p.text_muted },
                None,
            ),
            status_tile(
                b,
                p,
                crate::embedded::i18n::tr_themes_status_local_theme(),
                local_value,
                if css_file.is_some() { p.text_primary } else { p.text_muted },
                None,
            ),
        ],
    );
    let nitro_badge = if nitro_active {
        let mut nst = Style::row();
        nst.align = Some(ALIGN_CENTER);
        nst.gap = Some(5.0);
        nst.padding = Some([4.0, 9.0, 4.0, 9.0]);
        nst.radius = Some(6.0);
        nst.background = Some(p.bg_card_alt);
        nst.border = Some((1.0, p.bg_accent));
        let mut items = Vec::with_capacity(2);
        if let Some(ic) = b.icon("icons/Star.svg", 12.0, p.bg_accent) {
            items.push(ic);
        }
        items.push(styled_text_weighted(
            b,
            SharedString::of(crate::embedded::i18n::tr_theme_nitro_active()),
            11.5,
            p.text_primary,
            Some(WEIGHT_SEMIBOLD),
        ));
        Some(b.div_box(Some(false), Some(&nst), None, items))
    } else {
        None
    };
    let status_card = theme_card(
        b,
        p,
        crate::embedded::i18n::tr_themes_status_title(),
        Some(SharedString::from_owned(format!(
            "{}: {color_overrides}",
            crate::embedded::i18n::tr_themes_status_colors()
        ))),
        nitro_badge,
        vec![row1, row2],
    );

    // Base theme horizontal chips.
    let mut preset_row_st = Style::row();
    preset_row_st.wrap = true;
    preset_row_st.align = Some(ALIGN_CENTER);
    preset_row_st.gap = Some(8.0);
    let mut preset_items = Vec::with_capacity(THEME_PRESETS.len());
    for idx in 0..THEME_PRESETS.len() {
        preset_items.push(preset_chip(
            b,
            p,
            idx,
            crate::embedded::i18n::tr_theme_preset(idx),
            idx == active_preset_idx,
        ));
    }
    let preset_row = b.div_box(Some(false), Some(&preset_row_st), None, preset_items);
    let base_card = theme_card(
        b,
        p,
        crate::embedded::i18n::tr_themes_base_title(),
        Some(SharedString::of(crate::embedded::i18n::tr_themes_base_desc())),
        None,
        vec![preset_row],
    );

    // Compact reset footer card.
    let reset_card = theme_card(
        b,
        p,
        crate::embedded::i18n::tr_themes_reset_title(),
        Some(SharedString::of(crate::embedded::i18n::tr_themes_reset_desc())),
        Some(build_styled_button(
            b,
            crate::embedded::i18n::tr_clear_theme_overrides(),
            KEY_CLEAR_THEME,
            "pv_clear_theme",
            p.bg_pill,
        )),
        Vec::new(),
    );

    // Forced Nitro Base Themes card (24 official presets + custom gradient).
    let mut nitro_grid_st = Style::row();
    nitro_grid_st.wrap = true;
    nitro_grid_st.align = Some(ALIGN_CENTER);
    nitro_grid_st.gap = Some(6.0);
    let nitro_expanded = SECTION_NITRO_OPEN.load(Ordering::Acquire);
    let nitro_t = section_anim_step(&NITRO_SECTION_ANIM, nitro_expanded);
    let total_nitro = crate::theme_overlay::NITRO_PRESETS.len();
    let shown_nitro: Vec<_> = if nitro_expanded || nitro_t >= 0.999 {
        crate::theme_overlay::NITRO_PRESETS.iter().collect()
    } else {
        let base_nitro: Vec<_> = crate::theme_overlay::NITRO_PRESETS
            .iter()
            .enumerate()
            .filter(|(idx, np)| *idx < 6 || nitro_preset == Some(np.id))
            .map(|(_, np)| np)
            .collect();
        let extra_nitro: Vec<_> = crate::theme_overlay::NITRO_PRESETS
            .iter()
            .enumerate()
            .filter(|(idx, np)| *idx >= 6 && nitro_preset != Some(np.id))
            .map(|(_, np)| np)
            .collect();
        let extra_shown =
            ((extra_nitro.len() as f32 * nitro_t).ceil() as usize).min(extra_nitro.len());
        base_nitro
            .into_iter()
            .chain(extra_nitro.into_iter().take(extra_shown))
            .collect()
    };
    let hidden_nitro = total_nitro.saturating_sub(shown_nitro.len());
    let mut nitro_chips = Vec::with_capacity(shown_nitro.len() + 1);
    for np in shown_nitro {
        let is_sel = nitro_preset == Some(np.id);
        let mut nst = Style::row();
        nst.align = Some(ALIGN_CENTER);
        nst.gap = Some(5.0);
        nst.padding = Some([5.0, 9.0, 5.0, 9.0]);
        nst.radius = Some(7.0);
        nst.background = Some(if is_sel { p.bg_card_alt } else { p.bg_input });
        nst.border = Some((
            if is_sel { 1.5 } else { 1.0 },
            if is_sel { p.bg_accent } else { p.border_subtle },
        ));
        nst.pointer = true;
        let dot = |rgba: u32| {
            let mut dst = Style::default();
            dst.width = Some(Length::Px(10.0));
            dst.height = Some(Length::Px(10.0));
            dst.radius = Some(5.0);
            dst.background = Some(Hsla::rgba(rgba));
            b.div_box(None, Some(&dst), None, Vec::new())
        };
        nitro_chips.push(b.div_box(
            Some(false),
            Some(&nst),
            Some((KEY_THEME_NITRO_PRESET_BASE + np.id as u64, "pv_nitro_preset")),
            vec![
                dot(np.c0),
                dot(np.c1),
                styled_text_weighted(
                    b,
                    SharedString::of(np.name),
                    11.5,
                    p.text_primary,
                    if is_sel { Some(WEIGHT_SEMIBOLD) } else { None },
                ),
            ],
        ));
    }
    if hidden_nitro > 0 || nitro_expanded {
        nitro_chips.push(multi_option_toggle(
            b,
            p,
            KEY_SECTION_NITRO_TOGGLE,
            nitro_expanded,
            hidden_nitro,
        ));
    }
    let nitro_presets_grid = b.div_box(Some(false), Some(&nitro_grid_st), None, nitro_chips);

    // Custom Nitro Gradient builder
    let nc_draft = NITRO_CUSTOM_DRAFT
        .lock()
        .map(|g| {
            if g.color1.is_empty() {
                nitro_custom.clone().unwrap_or_default()
            } else {
                g.clone()
            }
        })
        .unwrap_or_default();
    let nc1 = pv_core::parse_hex_rgba(&nc_draft.color1).unwrap_or(0x5348_caff);
    let nc2 = pv_core::parse_hex_rgba(&nc_draft.color2).unwrap_or(0x1407_30ff);
    let nitro_target = (NITRO_PALETTE_TARGET.load(Ordering::Acquire) as usize).min(1);
    let nitro_targets = [
        (crate::embedded::i18n::tr_nitro_color1(), nc1, false),
        (crate::embedded::i18n::tr_nitro_color2(), nc2, false),
    ];
    let nitro_palette = render_original_color_picker(
        b,
        p,
        &nitro_targets,
        nitro_target,
        KEY_THEME_NITRO_CUSTOM_TARGET_C1,
        false,
    );

    let mut angle_row_st = Style::row();
    angle_row_st.wrap = true;
    angle_row_st.align = Some(ALIGN_CENTER);
    angle_row_st.gap = Some(6.0);
    let mut angle_items = Vec::with_capacity(9);
    angle_items.push(styled_text(
        b,
        SharedString::of(crate::embedded::i18n::tr_nitro_angle()),
        12.0,
        p.text_muted,
    ));
    const ANGLES: [(i32, &str); 8] = [
        (0, "0°"),
        (45, "45°"),
        (90, "90°"),
        (135, "135°"),
        (180, "180°"),
        (225, "225°"),
        (270, "270°"),
        (315, "315°"),
    ];
    for (ai, (deg, lbl)) in ANGLES.iter().enumerate() {
        let sel = (nc_draft.angle_deg.round() as i32 - *deg).abs() <= 10;
        angle_items.push(build_styled_button(
            b,
            lbl,
            KEY_THEME_NITRO_CUSTOM_ANGLE_BASE + ai as u64,
            "pv_nc_angle",
            if sel { p.bg_accent } else { p.bg_pill },
        ));
    }
    let angle_row = b.div_box(Some(false), Some(&angle_row_st), None, angle_items);

    let mut nc_ctrl_st = Style::row();
    nc_ctrl_st.wrap = true;
    nc_ctrl_st.align = Some(ALIGN_CENTER);
    nc_ctrl_st.gap = Some(8.0);
    let nc_controls = b.div_box(
        Some(false),
        Some(&nc_ctrl_st),
        None,
        vec![
            build_styled_button(
                b,
                if nc_draft.dark {
                    crate::embedded::i18n::tr_nitro_dark_mode()
                } else {
                    crate::embedded::i18n::tr_nitro_light_mode()
                },
                KEY_THEME_NITRO_CUSTOM_DARK_TOGGLE,
                "pv_nc_dark",
                p.bg_pill,
            ),
            styled_text(
                b,
                SharedString::from_owned(format!(
                    "{}: {}%",
                    crate::embedded::i18n::tr_nitro_intensity(),
                    nc_draft.intensity.round() as i32
                )),
                12.0,
                p.text_muted,
            ),
            build_styled_button(
                b,
                "-10%",
                KEY_THEME_NITRO_CUSTOM_INTENSITY_DEC,
                "pv_nc_int_dec",
                p.bg_pill,
            ),
            build_styled_button(
                b,
                "+10%",
                KEY_THEME_NITRO_CUSTOM_INTENSITY_INC,
                "pv_nc_int_inc",
                p.bg_pill,
            ),
            build_styled_button(
                b,
                crate::embedded::i18n::tr_nitro_apply_custom(),
                KEY_THEME_NITRO_CUSTOM_APPLY,
                "pv_nc_apply",
                p.bg_accent,
            ),
        ],
    );

    let nitro_preview_grad = if let Some(pid) = nitro_preset {
        crate::theme_overlay::NITRO_PRESETS
            .iter()
            .find(|np| np.id == pid)
            .map(|np| (np.c0, np.c1, 135.0))
    } else {
        Some((nc1, nc2, nc_draft.angle_deg))
    };
    let nitro_preview = render_discord_mini_preview(
        b,
        p,
        MiniPreviewSpec {
            width: 580.0,
            height: 340.0,
            scale: 1.0,
            padding_px: 4,
            roundness_px: 10,
            border_alpha_pct: 18,
            serverlist_pct: 28,
            left_pct: 36,
            middle_pct: 42,
            right_pct: 34,
            overlay_pct: 48,
            msg_alpha_pct: 16,
            composer_alpha_pct: 38,
            user_panel_pct: 42,
            msg_spacing_px: 5,
            avatar_round_pct: 50,
            tint_rgba: nitro_preview_grad.map(|(c0, _, _)| c0).unwrap_or(0x1112_14ff),
            tint_alpha_pct: 0,
            panel_rgba: 0x1819_1cff,
            accent_rgba: nitro_preview_grad.map(|(c0, _, _)| c0).unwrap_or(0x5865_f2ff),
            bg_image_path: None,
            nitro_gradient: nitro_preview_grad,
            highlight_target: None,
            panel_overrides: None,
            card_alpha_pct: None,
            header_alpha_pct: None,
            hover_alpha_pct: None,
            interactive: false,
        },
    );
    let mut nitro_prev_wrap_st = Style::row();
    nitro_prev_wrap_st.width = Some(Length::Fraction(1.0));
    nitro_prev_wrap_st.justify = Some(JUSTIFY_CENTER);
    nitro_prev_wrap_st.align = Some(ALIGN_CENTER);
    let nitro_preview_box = b.div_box(Some(false), Some(&nitro_prev_wrap_st), None, vec![nitro_preview]);

    let nitro_header_right = if nitro_preset.is_some() || nitro_custom.is_some() {
        Some(build_styled_button(
            b,
            crate::embedded::i18n::tr_nitro_clear(),
            KEY_THEME_NITRO_CLEAR,
            "pv_nitro_clear",
            p.bg_pill,
        ))
    } else {
        None
    };

    let mut nitro_body = vec![
        nitro_preview_box,
        soft_divider(b, p),
        sub_section_label(b, p, crate::embedded::i18n::tr_nitro_presets_label()),
        nitro_presets_grid,
        soft_divider(b, p),
        sub_section_label(b, p, crate::embedded::i18n::tr_nitro_custom_label()),
    ];
    if nitro_preset.is_some() {
        let mut hint_st = Style::row();
        hint_st.width = Some(Length::Fraction(1.0));
        hint_st.align = Some(ALIGN_CENTER);
        hint_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        hint_st.gap = Some(10.0);
        hint_st.padding = Some([8.0, 12.0, 8.0, 12.0]);
        hint_st.radius = Some(7.0);
        hint_st.background = Some(p.bg_input);
        hint_st.border = Some((1.0, p.border_subtle));
        nitro_body.push(b.div_box(
            Some(false),
            Some(&hint_st),
            None,
            vec![
                styled_text(
                    b,
                    SharedString::of(crate::embedded::i18n::tr_nitro_custom_locked_hint()),
                    12.0,
                    p.text_muted,
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_nitro_clear(),
                    KEY_THEME_NITRO_CLEAR,
                    "pv_nitro_clear_inline",
                    p.bg_accent,
                ),
            ],
        ));
    } else {
        nitro_body.push(nitro_palette);
        nitro_body.push(angle_row);
        nitro_body.push(nc_controls);
    }

    let nitro_card = theme_card(
        b,
        p,
        crate::embedded::i18n::tr_nitro_force_title(),
        Some(SharedString::of(crate::embedded::i18n::tr_nitro_force_desc())),
        nitro_header_right,
        nitro_body,
    );

    // Subtab 0 (default): Base theme, forced Nitro themes, status overview, reset
    // (Custom Colors moved into Theme Studio; `.theme.css` / `.pvtheme` live in QuickCSS.)
    b.div_box(
        Some(true),
        Some(&col_st),
        None,
        vec![
            header_bar,
            warn_banner,
            status_card,
            base_card,
            nitro_card,
            reset_card,
        ],
    )
}
