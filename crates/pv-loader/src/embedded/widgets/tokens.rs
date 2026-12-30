//! Dynamic theme-aware palette and typography tokens for embedded GPUI UI.
//!
//! Derives colors from Discord's active `ManaTheme` / `ManaThemeColors` snapshot
//! (including Dark, Light, Midnight, Darker, and Nitro client themes) with
//! per-`base_theme` fallbacks when a slot is unavailable.

use super::super::style::Hsla;
use crate::theme_overlay::LiveThemeColors;

pub const WEIGHT_MEDIUM: f32 = 500.0;
pub const WEIGHT_SEMIBOLD: f32 = 600.0;
pub const WEIGHT_BOLD: f32 = 700.0;

/// Resolved HSLA palette matching Discord's currently active theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemePalette {
    pub is_light: bool,
    pub bg_surface: Hsla,
    pub bg_card: Hsla,
    pub bg_card_alt: Hsla,
    pub bg_modal: Hsla,
    pub bg_input: Hsla,
    pub bg_pill: Hsla,
    pub bg_accent: Hsla,
    pub bg_success: Hsla,
    pub bg_danger: Hsla,
    pub bg_warn: Hsla,
    pub bg_warn_btn: Hsla,
    pub bg_info_green: Hsla,
    pub border_subtle: Hsla,
    pub border_warn: Hsla,
    pub border_info_green: Hsla,
    pub text_primary: Hsla,
    pub text_muted: Hsla,
    pub text_link: Hsla,
    pub text_favorite: Hsla,
    pub text_on_accent: Hsla,
    pub bg_scrim: Hsla,
    pub bg_special: Hsla,
    pub border_special: Hsla,
    pub text_on_special: Hsla,
}

fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

fn shift_l(c: Hsla, delta: f32) -> Hsla {
    Hsla {
        l: clamp01(c.l + delta),
        ..c
    }
}

fn hsl_to_rgb(c: Hsla) -> (f32, f32, f32) {
    let s = clamp01(c.s);
    let l = clamp01(c.l);
    if s == 0.0 {
        return (l, l, l);
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let h = c.h.rem_euclid(1.0);
    let hue_to_rgb = |t: f32| -> f32 {
        let t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 1.0 / 2.0 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    (
        hue_to_rgb(h + 1.0 / 3.0),
        hue_to_rgb(h),
        hue_to_rgb(h - 1.0 / 3.0),
    )
}

/// Converts an `Hsla` color into 8-bit `(r, g, b)` components.
pub fn hsla_to_rgb_u8(c: Hsla) -> (u8, u8, u8) {
    let (r, g, b) = hsl_to_rgb(c);
    (
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
    )
}

/// Alpha-composites a potentially translucent `fg` token over an opaque `bg`
/// surface so semi-transparent Mana colors never turn into solid dark slabs
/// when painted onto opaque GPUI widgets.
fn composite_over(fg: Hsla, bg: Hsla) -> Hsla {
    let a = clamp01(fg.a);
    if a >= 0.99 {
        return fg.with_alpha(1.0);
    }
    let (fr, fg_g, fb) = hsl_to_rgb(fg);
    let (br, bg_g, bb) = hsl_to_rgb(bg);
    let r = (fr * a + br * (1.0 - a)).clamp(0.0, 1.0);
    let g = (fg_g * a + bg_g * (1.0 - a)).clamp(0.0, 1.0);
    let b = (fb * a + bb * (1.0 - a)).clamp(0.0, 1.0);
    let packed = (((r * 255.0).round() as u32) << 16)
        | (((g * 255.0).round() as u32) << 8)
        | ((b * 255.0).round() as u32);
    Hsla::rgb(packed, 1.0)
}

/// Resolves an optional Mana surface color over `base`, rejecting tokens whose
/// luminance clashes harshly with the active Light/Dark polarity (e.g. a dark
/// translucent overlay slot mistakenly flattened on a Light canvas).
fn resolve_surface_token(raw: Option<u32>, base: Hsla, is_light: bool) -> Option<Hsla> {
    let c = Hsla::rgba(raw?);
    let blended = composite_over(c, base);
    if is_light && blended.l < 0.68 {
        return None;
    }
    if !is_light && blended.l > 0.55 {
        return None;
    }
    Some(blended)
}

fn fallback_palette(base_theme: u8) -> ThemePalette {
    match base_theme {
        // Light (1)
        1 => ThemePalette {
            is_light: true,
            bg_surface: Hsla::rgb(0xf2f3f5, 1.0),
            bg_card: Hsla::rgb(0xffffff, 1.0),
            bg_card_alt: Hsla::rgb(0xe8eaed, 1.0),
            bg_modal: Hsla::rgb(0xffffff, 1.0),
            bg_input: Hsla::rgb(0xe3e5e8, 1.0),
            bg_pill: Hsla::rgb(0xe3e5e8, 1.0),
            bg_accent: Hsla::rgb(0x5865f2, 1.0),
            bg_success: Hsla::rgb(0x23a559, 1.0),
            bg_danger: Hsla::rgb(0xda373c, 1.0),
            bg_warn: Hsla { h: 0.11, s: 0.86, l: 0.45, a: 0.12 },
            bg_warn_btn: Hsla { h: 0.11, s: 0.82, l: 0.44, a: 1.0 },
            bg_info_green: Hsla { h: 0.42, s: 0.45, l: 0.90, a: 1.0 },
            border_subtle: Hsla::rgb(0xd4d7dc, 1.0),
            border_warn: Hsla { h: 0.11, s: 0.86, l: 0.45, a: 0.50 },
            border_info_green: Hsla { h: 0.42, s: 0.42, l: 0.72, a: 1.0 },
            text_primary: Hsla::rgb(0x060607, 1.0),
            text_muted: Hsla::rgb(0x4e5058, 1.0),
            text_link: Hsla::rgb(0x006ce7, 1.0),
            text_favorite: Hsla::rgb(0xc88a00, 1.0),
            text_on_accent: Hsla::rgb(0xffffff, 1.0),
            bg_scrim: Hsla { h: 0.0, s: 0.0, l: 0.0, a: 0.55 },
            bg_special: Hsla { h: 0.78, s: 0.35, l: 0.72, a: 1.0 },
            border_special: Hsla { h: 0.78, s: 0.35, l: 0.58, a: 1.0 },
            text_on_special: Hsla { h: 0.64, s: 0.15, l: 0.12, a: 1.0 },
        },
        // Midnight / Onyx (2)
        2 => ThemePalette {
            is_light: false,
            bg_surface: Hsla::rgb(0x070709, 1.0),
            bg_card: Hsla::rgb(0x111114, 1.0),
            bg_card_alt: Hsla::rgb(0x18181d, 1.0),
            bg_modal: Hsla::rgb(0x16161b, 1.0),
            bg_input: Hsla::rgb(0x0b0b0e, 1.0),
            bg_pill: Hsla::rgb(0x202026, 1.0),
            bg_accent: Hsla::rgb(0x5865f2, 1.0),
            bg_success: Hsla::rgb(0x23a559, 1.0),
            bg_danger: Hsla::rgb(0xda373c, 1.0),
            bg_warn: Hsla { h: 0.11, s: 0.86, l: 0.57, a: 0.14 },
            bg_warn_btn: Hsla { h: 0.11, s: 0.82, l: 0.46, a: 1.0 },
            bg_info_green: Hsla { h: 0.42, s: 0.32, l: 0.10, a: 1.0 },
            border_subtle: Hsla::rgb(0x24242b, 1.0),
            border_warn: Hsla { h: 0.11, s: 0.86, l: 0.57, a: 0.45 },
            border_info_green: Hsla { h: 0.42, s: 0.38, l: 0.22, a: 1.0 },
            text_primary: Hsla::rgb(0xf2f3f5, 1.0),
            text_muted: Hsla::rgb(0x949ba4, 1.0),
            text_link: Hsla::rgb(0x00a8fc, 1.0),
            text_favorite: Hsla::rgb(0xf0b232, 1.0),
            text_on_accent: Hsla::rgb(0xffffff, 1.0),
            bg_scrim: Hsla { h: 0.0, s: 0.0, l: 0.0, a: 0.80 },
            bg_special: Hsla { h: 0.78, s: 0.30, l: 0.68, a: 1.0 },
            border_special: Hsla { h: 0.78, s: 0.30, l: 0.58, a: 1.0 },
            text_on_special: Hsla { h: 0.64, s: 0.15, l: 0.12, a: 1.0 },
        },
        // Darker / Ash (3)
        3 => ThemePalette {
            is_light: false,
            bg_surface: Hsla::rgb(0x16161a, 1.0),
            bg_card: Hsla::rgb(0x1e1f24, 1.0),
            bg_card_alt: Hsla::rgb(0x25262c, 1.0),
            bg_modal: Hsla::rgb(0x24252b, 1.0),
            bg_input: Hsla::rgb(0x121216, 1.0),
            bg_pill: Hsla::rgb(0x2c2e35, 1.0),
            bg_accent: Hsla::rgb(0x5865f2, 1.0),
            bg_success: Hsla::rgb(0x23a559, 1.0),
            bg_danger: Hsla::rgb(0xda373c, 1.0),
            bg_warn: Hsla { h: 0.11, s: 0.86, l: 0.57, a: 0.12 },
            bg_warn_btn: Hsla { h: 0.11, s: 0.82, l: 0.46, a: 1.0 },
            bg_info_green: Hsla { h: 0.42, s: 0.28, l: 0.12, a: 1.0 },
            border_subtle: Hsla::rgb(0x30323a, 1.0),
            border_warn: Hsla { h: 0.11, s: 0.86, l: 0.57, a: 0.45 },
            border_info_green: Hsla { h: 0.42, s: 0.35, l: 0.24, a: 1.0 },
            text_primary: Hsla::rgb(0xf2f3f5, 1.0),
            text_muted: Hsla::rgb(0x949ba4, 1.0),
            text_link: Hsla::rgb(0x00a8fc, 1.0),
            text_favorite: Hsla::rgb(0xf0b232, 1.0),
            text_on_accent: Hsla::rgb(0xffffff, 1.0),
            bg_scrim: Hsla { h: 0.0, s: 0.0, l: 0.0, a: 0.76 },
            bg_special: Hsla { h: 0.78, s: 0.30, l: 0.68, a: 1.0 },
            border_special: Hsla { h: 0.78, s: 0.30, l: 0.58, a: 1.0 },
            text_on_special: Hsla { h: 0.64, s: 0.15, l: 0.12, a: 1.0 },
        },
        // Dark (0) default
        _ => ThemePalette {
            is_light: false,
            bg_surface: Hsla { h: 0.63, s: 0.05, l: 0.105, a: 1.0 },
            bg_card: Hsla { h: 0.63, s: 0.05, l: 0.145, a: 1.0 },
            bg_card_alt: Hsla { h: 0.63, s: 0.05, l: 0.17, a: 1.0 },
            bg_modal: Hsla { h: 0.62, s: 0.05, l: 0.17, a: 1.0 },
            bg_input: Hsla { h: 0.63, s: 0.06, l: 0.10, a: 1.0 },
            bg_pill: Hsla { h: 0.62, s: 0.05, l: 0.22, a: 1.0 },
            bg_accent: Hsla { h: 0.65, s: 0.86, l: 0.65, a: 1.0 },
            bg_success: Hsla { h: 0.40, s: 0.62, l: 0.36, a: 1.0 },
            bg_danger: Hsla { h: 0.99, s: 0.66, l: 0.52, a: 1.0 },
            bg_warn: Hsla { h: 0.11, s: 0.86, l: 0.57, a: 0.12 },
            bg_warn_btn: Hsla { h: 0.11, s: 0.82, l: 0.46, a: 1.0 },
            bg_info_green: Hsla { h: 0.42, s: 0.28, l: 0.14, a: 1.0 },
            border_subtle: Hsla { h: 0.62, s: 0.05, l: 0.22, a: 1.0 },
            border_warn: Hsla { h: 0.11, s: 0.86, l: 0.57, a: 0.45 },
            border_info_green: Hsla { h: 0.42, s: 0.35, l: 0.25, a: 1.0 },
            text_primary: Hsla { h: 0.60, s: 0.10, l: 0.95, a: 1.0 },
            text_muted: Hsla { h: 0.60, s: 0.06, l: 0.60, a: 1.0 },
            text_link: Hsla { h: 0.55, s: 0.98, l: 0.48, a: 1.0 },
            text_favorite: Hsla { h: 0.12, s: 0.90, l: 0.58, a: 1.0 },
            text_on_accent: Hsla::rgb(0xffffff, 1.0),
            bg_scrim: Hsla { h: 0.0, s: 0.0, l: 0.0, a: 0.72 },
            bg_special: Hsla { h: 0.78, s: 0.30, l: 0.68, a: 1.0 },
            border_special: Hsla { h: 0.78, s: 0.30, l: 0.58, a: 1.0 },
            text_on_special: Hsla { h: 0.64, s: 0.15, l: 0.12, a: 1.0 },
        },
    }
}

/// Resolves a `ThemePalette` from a `LiveThemeColors` snapshot, deriving
/// harmonious surfaces from the active Nitro/custom base color whenever
/// individual semantic tokens are not present.
pub(crate) fn palette_from_live(live: LiveThemeColors) -> ThemePalette {
    let table_bg = live.table_bg_c0.map(Hsla::rgba);
    let is_light = live
        .bg_surface
        .map(Hsla::rgba)
        .or(table_bg)
        .map(|c| c.l > 0.55)
        .unwrap_or(live.base_theme == 1);

    let mut p = fallback_palette(if is_light { 1 } else { live.base_theme });
    p.is_light = is_light;

    if let Some(bg) = live.bg_surface.map(Hsla::rgba).or(table_bg) {
        // Blend toward a calm canvas while preserving the active hue/saturation
        // so Nitro client themes visibly tint the Vencord settings UI.
        let opaque = bg.with_alpha(1.0);
        p.bg_surface = if is_light {
            shift_l(opaque, -0.03)
        } else {
            shift_l(opaque, -0.035)
        };
        p.bg_card = if is_light {
            shift_l(opaque, 0.03)
        } else {
            shift_l(opaque, 0.03)
        };
        p.bg_card_alt = if is_light {
            shift_l(opaque, -0.06)
        } else {
            shift_l(opaque, 0.065)
        };
        p.bg_modal = p.bg_card;
        p.bg_input = if is_light {
            shift_l(opaque, -0.08)
        } else {
            shift_l(opaque, -0.06)
        };
        p.bg_pill = if is_light {
            shift_l(opaque, -0.09)
        } else {
            shift_l(opaque, 0.095)
        };
        if live.border_subtle.is_none() {
            p.border_subtle = if is_light {
                shift_l(opaque, -0.14)
            } else {
                shift_l(opaque, 0.11)
            };
        }
    }
    let canvas = p.bg_surface;
    if let Some(c) = resolve_surface_token(live.bg_card, canvas, is_light) {
        p.bg_card = c;
    }
    let card_base = p.bg_card;
    if let Some(c) = resolve_surface_token(live.bg_card_alt, card_base, is_light) {
        p.bg_card_alt = c;
    }
    if let Some(c) = resolve_surface_token(live.bg_modal, canvas, is_light) {
        p.bg_modal = c;
    }
    if let Some(c) = resolve_surface_token(live.bg_input, card_base, is_light) {
        p.bg_input = c;
    }
    if let Some(c) = resolve_surface_token(live.bg_pill, card_base, is_light) {
        p.bg_pill = c;
    }
    if let Some(c) = live.border_subtle.map(Hsla::rgba) {
        p.border_subtle = c;
    }
    if let Some(c) = live.text_primary.map(Hsla::rgba) {
        p.text_primary = c;
    }
    if let Some(c) = live.text_muted.map(Hsla::rgba) {
        p.text_muted = c;
    }
    if let Some(c) = live.text_link.map(Hsla::rgba) {
        p.text_link = c;
    }
    if let Some(c) = live.accent.map(Hsla::rgba) {
        p.bg_accent = c.with_alpha(1.0);
    }
    if let Some(c) = live.success.map(Hsla::rgba) {
        p.bg_success = c.with_alpha(1.0);
    }
    if let Some(c) = live.danger.map(Hsla::rgba) {
        p.bg_danger = c.with_alpha(1.0);
    }
    if let Some(c) = live.warning.map(Hsla::rgba) {
        p.border_warn = c.with_alpha(0.50);
        p.bg_warn = c.with_alpha(0.14);
    }
    p.text_on_accent = if perceived_luma(p.bg_accent) > 0.56 {
        Hsla::rgb(0x111214, 1.0)
    } else {
        Hsla::rgb(0xffffff, 1.0)
    };
    if p.is_light && perceived_luma(p.text_primary) > 0.55 {
        p.text_primary = Hsla::rgb(0x060607, 1.0);
    } else if !p.is_light && perceived_luma(p.text_primary) < 0.45 {
        p.text_primary = Hsla::rgb(0xf2f3f5, 1.0);
    }
    if p.is_light && perceived_luma(p.text_muted) > 0.65 {
        p.text_muted = Hsla::rgb(0x4e5058, 1.0);
    } else if !p.is_light && perceived_luma(p.text_muted) < 0.35 {
        p.text_muted = Hsla::rgb(0xb5bac1, 1.0);
    }
    p
}

/// Returns the live resolved `ThemePalette` for the current frame,
/// applying explicit user customizations on top of Discord's live theme.
pub fn current_palette() -> ThemePalette {
    let mut p = palette_from_live(crate::live_theme_colors());
    let ov = crate::theme_overlay::custom_color_overrides();
    if let Some(v) = ov.bg_surface {
        let c = Hsla::rgba(v).with_alpha(1.0);
        let old_light = p.is_light;
        p.bg_surface = c;
        p.is_light = c.l > 0.55;
        if p.is_light != old_light {
            let base = fallback_palette(if p.is_light { 1 } else { 0 });
            p.bg_card = base.bg_card;
            p.bg_card_alt = base.bg_card_alt;
            p.bg_modal = base.bg_modal;
            p.bg_input = base.bg_input;
            p.bg_pill = base.bg_pill;
            p.border_subtle = base.border_subtle;
            p.text_primary = base.text_primary;
            p.text_muted = base.text_muted;
        }
    }
    if let Some(v) = ov.bg_card {
        let c = Hsla::rgba(v).with_alpha(1.0);
        p.bg_card = c;
        p.bg_modal = c;
        p.bg_card_alt = if p.is_light {
            shift_l(c, -0.05)
        } else {
            shift_l(c, 0.045)
        };
    }
    if let Some(v) = ov.bg_input {
        let c = Hsla::rgba(v).with_alpha(1.0);
        p.bg_input = c;
        p.bg_pill = if p.is_light {
            shift_l(c, -0.04)
        } else {
            shift_l(c, 0.05)
        };
    }
    if let Some(v) = ov.border_subtle {
        p.border_subtle = Hsla::rgba(v);
    }
    if let Some(v) = ov.text_primary {
        p.text_primary = Hsla::rgba(v);
    }
    if let Some(v) = ov.text_muted {
        p.text_muted = Hsla::rgba(v);
    }
    if let Some(v) = ov.text_link {
        p.text_link = Hsla::rgba(v);
    }
    if let Some(v) = ov.accent {
        p.bg_accent = Hsla::rgba(v).with_alpha(1.0);
        p.text_on_accent = if perceived_luma(p.bg_accent) > 0.56 {
            Hsla::rgb(0x111214, 1.0)
        } else {
            Hsla::rgb(0xffffff, 1.0)
        };
    }
    p
}

pub fn is_light_theme() -> bool { current_palette().is_light }
pub fn bg_surface() -> Hsla { current_palette().bg_surface }
pub fn bg_card() -> Hsla { current_palette().bg_card }
pub fn bg_card_alt() -> Hsla { current_palette().bg_card_alt }
pub fn bg_modal() -> Hsla { current_palette().bg_modal }
pub fn bg_input() -> Hsla { current_palette().bg_input }
pub fn bg_pill() -> Hsla { current_palette().bg_pill }
pub fn bg_accent() -> Hsla { current_palette().bg_accent }
pub fn bg_success() -> Hsla { current_palette().bg_success }
pub fn bg_danger() -> Hsla { current_palette().bg_danger }
pub fn bg_warn() -> Hsla { current_palette().bg_warn }
pub fn bg_warn_btn() -> Hsla { current_palette().bg_warn_btn }
pub fn bg_info_green() -> Hsla { current_palette().bg_info_green }
pub fn border_subtle() -> Hsla { current_palette().border_subtle }
pub fn border_warn() -> Hsla { current_palette().border_warn }
pub fn border_info_green() -> Hsla { current_palette().border_info_green }
pub fn text_primary() -> Hsla { current_palette().text_primary }
pub fn text_muted() -> Hsla { current_palette().text_muted }
pub fn text_link() -> Hsla { current_palette().text_link }
pub fn text_favorite() -> Hsla { current_palette().text_favorite }
pub fn text_on_accent() -> Hsla { current_palette().text_on_accent }
pub fn bg_scrim() -> Hsla { current_palette().bg_scrim }
pub fn bg_special() -> Hsla { current_palette().bg_special }
pub fn border_special() -> Hsla { current_palette().border_special }
pub fn text_on_special() -> Hsla { current_palette().text_on_special }

pub fn perceived_luma(c: Hsla) -> f32 {
    let (r, g, b) = hsl_to_rgb(c);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Returns white/dark text with readable contrast against `bg` (composited over
/// the active card canvas when `bg` is translucent).
pub fn text_on_bg(bg: Hsla) -> Hsla {
    let effective = if bg.a < 0.99 {
        composite_over(bg, current_palette().bg_card)
    } else {
        bg
    };
    if perceived_luma(effective) > 0.54 {
        Hsla::rgb(0x111214, 1.0)
    } else {
        Hsla::rgb(0xffffff, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_palettes_distinguish_light_dark_midnight_darker() {
        let dark = fallback_palette(0);
        let light = fallback_palette(1);
        let midnight = fallback_palette(2);
        let darker = fallback_palette(3);
        assert!(!dark.is_light);
        assert!(light.is_light);
        assert!(midnight.bg_surface.l < darker.bg_surface.l);
        assert!(darker.bg_surface.l < dark.bg_surface.l);
        assert!(light.text_primary.l < 0.1);
        assert!(dark.text_primary.l > 0.9);
    }

    #[test]
    fn nitro_table_bg_tints_derived_surfaces() {
        let live = LiveThemeColors {
            base_theme: 0,
            grad_tag: 2,
            table_bg_c0: Some(0x3a20_4eff),
            accent: Some(0xe91e_8cff),
            ..LiveThemeColors::default()
        };
        let p = palette_from_live(live);
        assert!(!p.is_light);
        // Hue should follow the Nitro purple background rather than default gray.
        assert!(p.bg_surface.h > 0.65 && p.bg_surface.h < 0.85);
        assert!(p.bg_card.h > 0.65 && p.bg_card.h < 0.85);
        assert_eq!(p.bg_accent, Hsla::rgb(0xe91e8c, 1.0));
    }

    #[test]
    fn light_surface_forces_light_palette_even_with_default_base() {
        let live = LiveThemeColors {
            base_theme: 0,
            table_bg_c0: Some(0xfafafa_ff),
            ..LiveThemeColors::default()
        };
        let p = palette_from_live(live);
        assert!(p.is_light);
        assert!(p.text_primary.l < 0.1);
    }

    #[test]
    fn translucent_and_clashing_tokens_preserve_light_button_contrast() {
        let live = LiveThemeColors {
            base_theme: 1,
            bg_surface: Some(0xfbfbfb_ff),
            bg_card: Some(0xffffff_ff),
            // Semi-transparent dark tint that used to flatten to solid mid-dark gray.
            bg_pill: Some(0x4e5058_26),
            // Opaque dark slot clashing with Light canvas.
            bg_card_alt: Some(0x505259_ff),
            ..LiveThemeColors::default()
        };
        let p = palette_from_live(live);
        assert!(p.is_light);
        assert!(p.bg_pill.l > 0.80, "expected light pill, got l={}", p.bg_pill.l);
        assert!(p.bg_card_alt.l > 0.80, "expected light card_alt, got l={}", p.bg_card_alt.l);
        assert!((p.bg_pill.a - 1.0).abs() < f32::EPSILON);
    }
}
