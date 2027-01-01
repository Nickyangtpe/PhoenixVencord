//! TOML configuration for PhoenixVencord plugins.

use crate::logging::LoggingConfig;
use crate::plugin::SettingValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NitroCustomThemeConfig {
    pub color1: String,
    pub color2: String,
    pub angle_deg: f32,
    pub intensity: f32,
    pub dark: bool,
}

impl Default for NitroCustomThemeConfig {
    fn default() -> Self {
        Self {
            color1: "#5348ca".to_string(),
            color2: "#140730".to_string(),
            angle_deg: 135.0,
            intensity: 50.0,
            dark: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThemeConfig {
    /// Optional base theme override: "dark", "light", "darker", or "midnight".
    #[serde(default)]
    pub base_theme: Option<String>,
    /// Optional forced Discord Nitro preset ID (`0..=23`).
    #[serde(default)]
    pub nitro_preset: Option<u32>,
    /// Optional forced custom Nitro gradient theme.
    #[serde(default)]
    pub nitro_custom: Option<NitroCustomThemeConfig>,
    /// Optional primary accent hex color (e.g. "#5865f2" or "#5865f2ff").
    #[serde(default)]
    pub accent_hex: Option<String>,
    /// Optional per-token ManaThemeColors overrides (token name -> "#RRGGBB" or "#RRGGBBAA").
    #[serde(default)]
    pub colors: BTreeMap<String, String>,
    /// Optional CSS snippet / `.theme.css` content whose `--token: #hex;` variables are mapped to ManaThemeColors.
    #[serde(default)]
    pub css: Option<String>,
    /// Optional path to a `.theme.css` file on disk.
    #[serde(default)]
    pub css_file: Option<String>,
}

/// Parse `#RGB`, `#RGBA`, `#RRGGBB`, or `#RRGGBBAA` (leading `#` optional) into packed `0xRRGGBBAA`.
pub fn parse_hex_rgba(input: &str) -> Option<u32> {
    let trimmed = input.trim();
    let has_hash = trimmed.starts_with('#');
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    match hex.len() {
        3 if has_hash => {
            let mut chars = hex.chars();
            let r = chars.next()?.to_digit(16)?;
            let g = chars.next()?.to_digit(16)?;
            let b = chars.next()?.to_digit(16)?;
            Some(((r * 17) << 24) | ((g * 17) << 16) | ((b * 17) << 8) | 0xFF)
        }
        4 if has_hash => {
            let mut chars = hex.chars();
            let r = chars.next()?.to_digit(16)?;
            let g = chars.next()?.to_digit(16)?;
            let b = chars.next()?.to_digit(16)?;
            let a = chars.next()?.to_digit(16)?;
            Some(((r * 17) << 24) | ((g * 17) << 16) | ((b * 17) << 8) | (a * 17))
        }
        6 => {
            let rgb = u32::from_str_radix(hex, 16).ok()?;
            Some((rgb << 8) | 0xFF)
        }
        8 => u32::from_str_radix(hex, 16).ok(),
        _ => None,
    }
}

fn parse_alpha_byte(s: &str) -> Option<u8> {
    let s = s.trim();
    if let Some(pct) = s.strip_suffix('%') {
        let v = pct.trim().parse::<f32>().ok()?;
        return Some(((v / 100.0).clamp(0.0, 1.0) * 255.0).round() as u8);
    }
    let v = s.parse::<f32>().ok()?;
    if !(0.0..=1.0).contains(&v) && v <= 255.0 {
        Some(v.round() as u8)
    } else {
        Some((v.clamp(0.0, 1.0) * 255.0).round() as u8)
    }
}

fn parse_rgb_channel(s: &str) -> Option<u8> {
    let s = s.trim();
    if let Some(pct) = s.strip_suffix('%') {
        let v = pct.trim().parse::<f32>().ok()?;
        return Some(((v / 100.0).clamp(0.0, 1.0) * 255.0).round() as u8);
    }
    let v = s.parse::<f32>().ok()?;
    if !(0.0..=255.0).contains(&v) {
        return None;
    }
    Some(v.round() as u8)
}

fn hsl_to_rgb_u8(h_deg: f32, s_pct: f32, l_pct: f32) -> (u8, u8, u8) {
    let h = ((h_deg % 360.0) + 360.0) % 360.0;
    let s = (s_pct / 100.0).clamp(0.0, 1.0);
    let l = (l_pct / 100.0).clamp(0.0, 1.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    (
        ((r1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((g1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((b1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

fn split_css_func_args(args: &str) -> Vec<&str> {
    if args.contains(',') {
        args.split(',').map(str::trim).filter(|s| !s.is_empty()).collect()
    } else {
        let mut out = Vec::new();
        for part in args.split('/') {
            for tok in part.split_whitespace() {
                if !tok.is_empty() {
                    out.push(tok);
                }
            }
        }
        out
    }
}

/// Parse a CSS color value into packed `0xRRGGBBAA`.
///
/// Supports:
/// - `#RGB`, `#RGBA`, `#RRGGBB`, `#RRGGBBAA`
/// - `rgb(r, g, b)` / `rgba(r, g, b, a)` (comma or space/slash syntax)
/// - `hsl(h, s%, l%)` / `hsla(h, s%, l%, a)`
/// - Bare BetterDiscord RGB/RGBA triplets such as `88, 101, 242` or `151, 151, 159, 0.121`
pub fn parse_css_color_value(input: &str) -> Option<u32> {
    let s = input.trim().trim_end_matches("!important").trim();
    if s.is_empty() {
        return None;
    }
    if s.starts_with('#') {
        return parse_hex_rgba(s);
    }
    let lower = s.to_ascii_lowercase();
    match lower.as_str() {
        "transparent" => return Some(0x0000_0000),
        "black" => return Some(0x0000_00ff),
        "white" => return Some(0xffff_ffff),
        "red" => return Some(0xff00_00ff),
        "green" => return Some(0x0080_00ff),
        "lime" => return Some(0x00ff_00ff),
        "blue" => return Some(0x0000_ffff),
        "yellow" => return Some(0xffff_00ff),
        "cyan" | "aqua" => return Some(0x00ff_ffff),
        "magenta" | "fuchsia" => return Some(0xff00_ffff),
        "purple" => return Some(0x8000_80ff),
        "violet" => return Some(0xee82_eeff),
        "indigo" => return Some(0x4b00_82ff),
        "orange" => return Some(0xffa5_00ff),
        "pink" => return Some(0xffc0_cbff),
        "gray" | "grey" => return Some(0x8080_80ff),
        "silver" => return Some(0xc0c0_c0ff),
        "navy" => return Some(0x0000_80ff),
        "teal" => return Some(0x0080_80ff),
        "maroon" => return Some(0x8000_00ff),
        "olive" => return Some(0x8080_00ff),
        "none" => return None,
        _ => {}
    }
    if let Some(inner) = lower
        .strip_prefix("rgba(")
        .or_else(|| lower.strip_prefix("rgb("))
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let parts = split_css_func_args(inner);
        if parts.len() == 3 || parts.len() == 4 {
            let r = parse_rgb_channel(parts[0])?;
            let g = parse_rgb_channel(parts[1])?;
            let b = parse_rgb_channel(parts[2])?;
            let a = if parts.len() == 4 {
                parse_alpha_byte(parts[3])?
            } else {
                255
            };
            return Some(u32::from_be_bytes([r, g, b, a]));
        }
        return None;
    }
    if let Some(inner) = lower
        .strip_prefix("hsla(")
        .or_else(|| lower.strip_prefix("hsl("))
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let parts = split_css_func_args(inner);
        if parts.len() == 3 || parts.len() == 4 {
            let h = parts[0]
                .trim_end_matches("deg")
                .trim()
                .parse::<f32>()
                .ok()?;
            let sat = parts[1].trim_end_matches('%').trim().parse::<f32>().ok()?;
            let lit = parts[2].trim_end_matches('%').trim().parse::<f32>().ok()?;
            let (r, g, b) = hsl_to_rgb_u8(h, sat, lit);
            let a = if parts.len() == 4 {
                parse_alpha_byte(parts[3])?
            } else {
                255
            };
            return Some(u32::from_be_bytes([r, g, b, a]));
        }
        return None;
    }
    // Bare BetterDiscord RGB/RGBA triplet: "88,101,242" or "151, 151, 159, 0.121".
    if s.contains(',') && !s.contains('(') && !s.contains(')') {
        let parts: Vec<&str> = s.split(',').map(str::trim).collect();
        if parts.len() == 3 || parts.len() == 4 {
            let r = parts[0].parse::<u16>().ok()?;
            let g = parts[1].parse::<u16>().ok()?;
            let b = parts[2].parse::<u16>().ok()?;
            if r <= 255 && g <= 255 && b <= 255 {
                let a = if parts.len() == 4 {
                    parse_alpha_byte(parts[3])?
                } else {
                    255
                };
                return Some(u32::from_be_bytes([r as u8, g as u8, b as u8, a]));
            }
        }
    }
    // Allow bare 6/8-digit hex without `#` for compatibility with older snippets.
    parse_hex_rgba(s)
}

fn strip_css_comments(css: &str) -> String {
    let mut clean = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        clean.push_str(&rest[..start]);
        if let Some(end) = rest[start + 2..].find("*/") {
            rest = &rest[start + 2 + end + 2..];
        } else {
            rest = "";
            break;
        }
    }
    clean.push_str(rest);
    clean
}

fn selector_matches_base(selector: &str, active_base: &str) -> bool {
    let sel = selector.trim().to_ascii_lowercase();
    if sel.is_empty() {
        return true;
    }
    // Unwrap `@media` conditions that match the active color scheme.
    if sel.starts_with("@media") {
        if sel.contains("prefers-color-scheme: dark") || sel.contains("prefers-color-scheme:dark") {
            return active_base != "light";
        }
        if sel.contains("prefers-color-scheme: light") || sel.contains("prefers-color-scheme:light") {
            return active_base == "light";
        }
        return false;
    }
    let has_theme_scope = sel.contains(".theme-light")
        || sel.contains(".theme-dark")
        || sel.contains(".theme-darker")
        || sel.contains(".theme-midnight")
        || sel.contains("[data-theme=");
    if !has_theme_scope {
        return sel.contains(":root")
            || sel.contains("html")
            || sel.contains("body")
            || sel.contains(".app-mount")
            || sel.contains(".appmount")
            || sel.contains(".visual-refresh")
            || sel == "*";
    }
    let (wanted_cls, wanted_attr) = match active_base {
        "light" => (".theme-light", "data-theme=\"light\""),
        "darker" | "amoled" => (".theme-darker", "data-theme=\"darker\""),
        "midnight" => (".theme-midnight", "data-theme=\"midnight\""),
        _ => (".theme-dark", "data-theme=\"dark\""),
    };
    let inner = sel
        .strip_prefix(":is(")
        .and_then(|r| r.strip_suffix(')'))
        .unwrap_or(&sel);
    inner.split(',').any(|branch| {
        let b = branch.trim();
        if b.contains(wanted_attr) || b.contains(&wanted_attr.replace('"', "'")) {
            return true;
        }
        b.split_whitespace()
            .last()
            .is_some_and(|tok| tok.trim() == wanted_cls)
    })
}

/// Extract CSS custom properties (`--<token>: <value>;`) matching `base_theme`
/// into a `token -> 0xRRGGBBAA` map, supporting `#hex`, `rgb()/rgba()`,
/// `hsl()/hsla()`, bare BetterDiscord RGB triplets, and simple `var(--x)` refs.
pub fn parse_css_color_vars_for_theme(
    css: &str,
    base_theme: Option<&str>,
) -> BTreeMap<String, u32> {
    let active_base = base_theme
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| "dark".to_string());
    let clean = strip_css_comments(css);
    let mut raw_vars: BTreeMap<String, String> = BTreeMap::new();

    let mut collect_block = |block: &str| {
        for decl in block.split(';') {
            let Some(pos) = decl.find("--") else {
                continue;
            };
            let after = &decl[pos + 2..];
            let Some((name, val)) = after.split_once(':') else {
                continue;
            };
            let name = name.trim();
            let val = val.trim().trim_end_matches("!important").trim();
            if !name.is_empty() && !val.is_empty() && !name.contains(char::is_whitespace) {
                raw_vars.insert(name.to_string(), val.to_string());
            }
        }
    };

    if clean.contains('{') && clean.contains('}') {
        let bytes = clean.as_bytes();
        let mut i = 0usize;
        let mut sel_start = 0usize;
        while i < bytes.len() {
            if bytes[i] == b'{' {
                let selector = &clean[sel_start..i];
                // Skip @import/@keyframes outer wrappers carefully by matching braces.
                let mut depth = 1usize;
                let body_start = i + 1;
                i += 1;
                while i < bytes.len() && depth > 0 {
                    if bytes[i] == b'{' {
                        depth += 1;
                    } else if bytes[i] == b'}' {
                        depth -= 1;
                    }
                    i += 1;
                }
                let body_end = i.saturating_sub(1);
                let body = &clean[body_start..body_end];
                if selector_matches_base(selector, &active_base) {
                    collect_block(body);
                }
                sel_start = i;
            } else if bytes[i] == b';' {
                // Skip top-level statements like `@import url(...);` before selectors.
                if !clean[sel_start..i].contains('{') {
                    sel_start = i + 1;
                }
                i += 1;
            } else {
                i += 1;
            }
        }
    } else {
        collect_block(&clean);
    }

    let mut out = BTreeMap::new();
    for (name, raw_val) in &raw_vars {
        let mut cur = raw_val.as_str();
        let mut resolved = None;
        for _ in 0..4 {
            if let Some(v) = parse_css_color_value(cur) {
                resolved = Some(v);
                break;
            }
            if let Some(inner) = cur
                .trim()
                .strip_prefix("var(")
                .and_then(|r| r.strip_suffix(')'))
            {
                let mut parts = inner.splitn(2, ',');
                let ref_name = parts
                    .next()
                    .unwrap_or("")
                    .trim()
                    .strip_prefix("--")
                    .unwrap_or("");
                let fallback = parts.next().map(str::trim);
                if let Some(next_val) = raw_vars.get(ref_name) {
                    cur = next_val.as_str();
                    continue;
                } else if let Some(fb) = fallback {
                    cur = fb;
                    continue;
                }
            }
            break;
        }
        if let Some(rgba) = resolved {
            out.insert(name.clone(), rgba);
        }
    }
    out
}

/// Extract `--<token>: <color>;` CSS custom properties into a `token -> 0xRRGGBBAA` map.
pub fn parse_css_color_vars(css: &str) -> BTreeMap<String, u32> {
    parse_css_color_vars_for_theme(css, None)
}

/// Backdrop / FrostedGlass metadata extracted from CSS custom properties.
#[derive(Debug, Clone, PartialEq)]
pub struct BackdropConfig {
    pub image_url: String,
    pub blur_px: f32,
    pub blur_mode: u8, // 0 = Gaussian, 1 = Frosted Acrylic, 2 = Soft Bloom, 3 = Off/Crisp
    pub background_brightness: f32,
    pub background_contrast: f32,
    pub background_saturation: f32,
    pub serverlist_brightness: f32,
    pub left_brightness: f32,
    pub middle_brightness: f32,
    pub right_brightness: f32,
    pub overlay_brightness: f32,
    pub card_opacity: f32,
    pub msg_opacity: f32,
    pub composer_opacity: f32,
    pub user_panel_opacity: f32,
    pub header_opacity: f32,
    pub border_opacity: f32,
    pub divider_opacity: f32,
    pub hover_opacity: f32,
    pub gradient_primary: Option<u32>,
    pub gradient_secondary: Option<u32>,
    pub window_padding_px: f32,
    pub window_roundness_px: f32,
    pub tint_colour: Option<u32>,
    pub tint_brightness: f32,
    pub video_loop_mode: u8, // 0 = repeat, 1 = bounce/ping-pong, 2 = once
    pub video_speed: f32,
    pub video_paused: bool,
    pub video_grayscale: bool,
    pub video_mirror: bool,
    pub video_vignette: f32,
    /// True only when the CSS explicitly defines at least one visual glass /
    /// surface variable. A bare `--background-image` leaves stock Discord
    /// colors untouched (from-scratch Studio projects).
    pub glass_enabled: bool,
}

impl Default for BackdropConfig {
    fn default() -> Self {
        Self {
            image_url: String::new(),
            blur_px: 0.0,
            blur_mode: 0,
            background_brightness: 1.0,
            background_contrast: 1.0,
            background_saturation: 1.0,
            serverlist_brightness: 0.8,
            left_brightness: 0.8,
            middle_brightness: 0.6,
            right_brightness: 0.0,
            overlay_brightness: 0.75,
            card_opacity: 0.35,
            msg_opacity: 0.0,
            composer_opacity: 0.45,
            user_panel_opacity: 0.75,
            header_opacity: 0.0,
            border_opacity: 0.16,
            divider_opacity: 0.08,
            hover_opacity: 0.08,
            gradient_primary: None,
            gradient_secondary: None,
            window_padding_px: 0.0,
            window_roundness_px: 0.0,
            tint_colour: None,
            tint_brightness: 0.0,
            video_loop_mode: 0,
            video_speed: 1.0,
            video_paused: false,
            video_grayscale: false,
            video_mirror: false,
            video_vignette: 0.0,
            glass_enabled: false,
        }
    }
}

fn extract_css_url(val: &str) -> Option<String> {
    let s = val.trim().trim_end_matches("!important").trim();
    let lower = s.to_ascii_lowercase();
    // Support both direct `url(...)` and stacked values such as `linear-gradient(...), url(...)`.
    let start = lower.find("url(")?;
    let after = &s[start + 4..];
    let end = after.find(')')?;
    let inner = &after[..end];
    let unquoted = inner
        .trim()
        .trim_matches('\'')
        .trim_matches('"')
        .trim();
    if unquoted.is_empty() || unquoted.eq_ignore_ascii_case("none") {
        None
    } else {
        Some(unquoted.to_string())
    }
}

fn parse_css_px(val: &str) -> Option<f32> {
    let s = val.trim().trim_end_matches("!important").trim();
    let lower = s.to_ascii_lowercase();
    let num = lower
        .strip_suffix("px")
        .or_else(|| lower.strip_suffix("rem"))
        .unwrap_or(&lower)
        .trim();
    let v = num.parse::<f32>().ok()?;
    if v.is_finite() && v >= 0.0 {
        Some(v)
    } else {
        None
    }
}

fn parse_css_unit_f32(val: &str) -> Option<f32> {
    let s = val.trim().trim_end_matches("!important").trim();
    let v = s.parse::<f32>().ok()?;
    if v.is_finite() {
        Some(v.clamp(0.0, 1.0))
    } else {
        None
    }
}

/// Extract FrostedGlass / backdrop CSS custom properties from a `.theme.css` file
/// or inline CSS snippet. Returns `None` when no valid `--background-image: url(...)`
/// is present.
pub fn parse_css_backdrop_config(
    css: &str,
    base_theme: Option<&str>,
) -> Option<BackdropConfig> {
    let active_base = base_theme
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| "dark".to_string());
    let clean = strip_css_comments(css);
    let mut raw_vars: BTreeMap<String, String> = BTreeMap::new();

    let mut collect_block = |block: &str| {
        for decl in block.split(';') {
            let Some(pos) = decl.find("--") else {
                continue;
            };
            let after = &decl[pos + 2..];
            let Some((name, val)) = after.split_once(':') else {
                continue;
            };
            let name = name.trim().to_ascii_lowercase();
            let val = val.trim().trim_end_matches("!important").trim();
            if !name.is_empty() && !val.is_empty() && !name.contains(char::is_whitespace) {
                raw_vars.insert(name, val.to_string());
            }
        }
    };

    if clean.contains('{') && clean.contains('}') {
        let bytes = clean.as_bytes();
        let mut i = 0usize;
        let mut sel_start = 0usize;
        while i < bytes.len() {
            if bytes[i] == b'{' {
                let selector = &clean[sel_start..i];
                let mut depth = 1usize;
                let body_start = i + 1;
                i += 1;
                while i < bytes.len() && depth > 0 {
                    if bytes[i] == b'{' {
                        depth += 1;
                    } else if bytes[i] == b'}' {
                        depth -= 1;
                    }
                    i += 1;
                }
                let body_end = i.saturating_sub(1);
                let body = &clean[body_start..body_end];
                if selector_matches_base(selector, &active_base) {
                    collect_block(body);
                }
                sel_start = i;
            } else if bytes[i] == b';' {
                if !clean[sel_start..i].contains('{') {
                    sel_start = i + 1;
                }
                i += 1;
            } else {
                i += 1;
            }
        }
    } else {
        collect_block(&clean);
    }

    let raw_img = raw_vars
        .get("background-image")
        .or_else(|| raw_vars.get("background"))
        .or_else(|| raw_vars.get("app-bg"))
        .or_else(|| raw_vars.get("wallpaper"))
        .or_else(|| raw_vars.get("backdrop-image"))
        .or_else(|| raw_vars.get("bg-image"))?;
    let mut resolved_img = raw_img.as_str();
    for _ in 0..4 {
        if let Some(inner) = resolved_img
            .trim()
            .strip_prefix("var(")
            .and_then(|r| r.strip_suffix(')'))
        {
            let mut parts = inner.splitn(2, ',');
            let ref_name = parts
                .next()
                .unwrap_or("")
                .trim()
                .strip_prefix("--")
                .unwrap_or("")
                .to_ascii_lowercase();
            let fallback = parts.next().map(str::trim);
            if let Some(next_val) = raw_vars.get(&ref_name) {
                resolved_img = next_val.as_str();
                continue;
            } else if let Some(fb) = fallback {
                resolved_img = fb;
                continue;
            }
        }
        break;
    }
    let image_url = extract_css_url(resolved_img)?;
    let mut cfg = BackdropConfig {
        image_url,
        ..BackdropConfig::default()
    };
    if let Some(v) = raw_vars
        .get("background-image-brightness")
        .or_else(|| raw_vars.get("background-brightness"))
        .or_else(|| raw_vars.get("app-brightness"))
        .and_then(|s| s.trim().trim_end_matches("!important").trim().trim_end_matches('%').parse::<f32>().ok().map(|n| if s.contains('%') { n / 100.0 } else { n }))
    {
        if v.is_finite() {
            cfg.background_brightness = v.clamp(0.15, 2.0);
        }
    }
    if let Some(v) = raw_vars.get("background-image-blur").and_then(|s| parse_css_px(s)) {
        cfg.blur_px = v.min(64.0);
    } else if let Some(v) = raw_vars.get("app-blur").and_then(|s| parse_css_px(s)) {
        // Translucence (`--app-blur`)
        cfg.blur_px = v.min(64.0);
    } else if let Some(v) = raw_vars.get("backgroundblur").and_then(|s| parse_css_px(s)) {
        // BasicBackground (`--backgroundblur`)
        cfg.blur_px = v.min(64.0);
    }
    let mut has_transparency_alpha = false;
    if let Some(v) = raw_vars.get("serverlist-brightness").and_then(|s| parse_css_unit_f32(s)) {
        cfg.serverlist_brightness = v;
    } else if let Some(v) = raw_vars.get("guildlist-brightness").and_then(|s| parse_css_unit_f32(s)) {
        cfg.serverlist_brightness = v;
    } else if let Some(v) = raw_vars.get("guildslayer-brightness").and_then(|s| parse_css_unit_f32(s)) {
        cfg.serverlist_brightness = v;
    } else if let Some(v) = raw_vars.get("transparencyalpha").and_then(|s| parse_css_unit_f32(s)) {
        // BasicBackground (`--transparencyalpha`)
        has_transparency_alpha = true;
        cfg.serverlist_brightness = v;
        cfg.left_brightness = v;
        cfg.middle_brightness = (v * 0.85).clamp(0.0, 1.0);
    }
    if let Some(v) = raw_vars.get("left-brightness").and_then(|s| parse_css_unit_f32(s)) {
        cfg.left_brightness = v;
    } else if let Some(v) = raw_vars.get("guildchanneltransparency").and_then(|s| parse_css_unit_f32(s)) {
        cfg.left_brightness = v;
    } else if let Some(v) = raw_vars.get("guildbrightness").and_then(|s| parse_css_unit_f32(s)) {
        cfg.left_brightness = v;
    }
    if let Some(v) = raw_vars.get("middle-brightness").and_then(|s| parse_css_unit_f32(s)) {
        cfg.middle_brightness = v;
    } else if !has_transparency_alpha {
        if let Some(v) = raw_vars.get("messagetransparency").and_then(|s| parse_css_unit_f32(s)) {
            cfg.middle_brightness = v;
        } else if let Some(v) = raw_vars.get("messagedarkness").and_then(|s| parse_css_unit_f32(s)) {
            cfg.middle_brightness = v;
        }
    }
    if let Some(v) = raw_vars.get("right-brightness").and_then(|s| parse_css_unit_f32(s)) {
        cfg.right_brightness = v;
    } else if let Some(v) = raw_vars.get("memberlisttransparency").and_then(|s| parse_css_unit_f32(s)) {
        cfg.right_brightness = v;
    }
    if let Some(v) = raw_vars.get("overlay-brightness").and_then(|s| parse_css_unit_f32(s)) {
        cfg.overlay_brightness = v;
    }
    if let Some(v) = raw_vars
        .get("gradient-primary")
        .and_then(|s| parse_css_color_value(s))
    {
        cfg.gradient_primary = Some(v);
    }
    if let Some(v) = raw_vars
        .get("gradient-secondary")
        .and_then(|s| parse_css_color_value(s))
    {
        cfg.gradient_secondary = Some(v);
    }
    if let Some(v) = raw_vars
        .get("window-padding")
        .or_else(|| raw_vars.get("app-margin"))
        .and_then(|s| parse_css_px(s))
    {
        cfg.window_padding_px = v.min(64.0);
    }
    if let Some(v) = raw_vars
        .get("window-roundness")
        .or_else(|| raw_vars.get("app-radius"))
        .and_then(|s| parse_css_px(s))
    {
        cfg.window_roundness_px = v.min(48.0);
    }
    if let Some(v) = raw_vars
        .get("tint-colour")
        .or_else(|| raw_vars.get("tint-color"))
        .and_then(|s| parse_css_color_value(s))
    {
        cfg.tint_colour = Some(v);
    }
    if let Some(v) = raw_vars.get("tint-brightness").and_then(|s| parse_css_unit_f32(s)) {
        cfg.tint_brightness = v;
    }
    if let Some(v) = raw_vars.get("pv-blur-mode").map(|s| s.trim().to_ascii_lowercase()) {
        cfg.blur_mode = match v.as_str() {
            "acrylic" | "frosted" | "1" => 1,
            "bloom" | "soft" | "2" => 2,
            "off" | "none" | "crisp" | "3" => 3,
            _ => 0,
        };
    }
    if let Some(v) = raw_vars.get("pv-card-opacity").and_then(|s| parse_css_unit_f32(s)) {
        cfg.card_opacity = v;
    }
    if let Some(v) = raw_vars
        .get("pv-msg-opacity")
        .or_else(|| raw_vars.get("messagetransparency"))
        .and_then(|s| parse_css_unit_f32(s))
    {
        cfg.msg_opacity = v;
    }
    if let Some(v) = raw_vars.get("pv-composer-opacity").and_then(|s| parse_css_unit_f32(s)) {
        cfg.composer_opacity = v;
    }
    if let Some(v) = raw_vars.get("pv-user-panel-opacity").and_then(|s| parse_css_unit_f32(s)) {
        cfg.user_panel_opacity = v;
    }
    if let Some(v) = raw_vars.get("pv-header-opacity").and_then(|s| parse_css_unit_f32(s)) {
        cfg.header_opacity = v;
    }
    if let Some(v) = raw_vars
        .get("pv-background-contrast")
        .or_else(|| raw_vars.get("background-contrast"))
        .and_then(|s| {
            s.trim()
                .trim_end_matches("!important")
                .trim()
                .trim_end_matches('%')
                .parse::<f32>()
                .ok()
                .map(|n| if s.contains('%') { n / 100.0 } else { n })
        })
    {
        if v.is_finite() {
            cfg.background_contrast = v.clamp(0.5, 1.5);
        }
    }
    if let Some(v) = raw_vars
        .get("pv-background-saturation")
        .or_else(|| raw_vars.get("background-saturation"))
        .and_then(|s| {
            s.trim()
                .trim_end_matches("!important")
                .trim()
                .trim_end_matches('%')
                .parse::<f32>()
                .ok()
                .map(|n| if s.contains('%') { n / 100.0 } else { n })
        })
    {
        if v.is_finite() {
            cfg.background_saturation = v.clamp(0.0, 2.0);
        }
    }
    if let Some(v) = raw_vars.get("pv-border-opacity").and_then(|s| parse_css_unit_f32(s)) {
        cfg.border_opacity = v;
    }
    if let Some(v) = raw_vars
        .get("pv-divider-opacity")
        .or_else(|| raw_vars.get("divider-opacity"))
        .and_then(|s| parse_css_unit_f32(s))
    {
        cfg.divider_opacity = v.clamp(0.0, 0.6);
    }
    if let Some(v) = raw_vars.get("pv-hover-opacity").and_then(|s| parse_css_unit_f32(s)) {
        cfg.hover_opacity = v;
    }
    if let Some(v) = raw_vars.get("pv-video-loop").map(|s| s.trim().to_ascii_lowercase()) {
        cfg.video_loop_mode = match v.as_str() {
            "pingpong" | "bounce" | "1" => 1,
            "once" | "2" => 2,
            _ => 0,
        };
    }
    if let Some(v) = raw_vars
        .get("pv-video-speed")
        .and_then(|s| s.trim().trim_end_matches('x').parse::<f32>().ok())
    {
        if v.is_finite() {
            cfg.video_speed = v.clamp(0.25, 2.5);
        }
    }
    if let Some(v) = raw_vars.get("pv-video-paused").map(|s| s.trim().to_ascii_lowercase()) {
        cfg.video_paused = v == "1" || v == "true" || v == "yes";
    }
    if let Some(v) = raw_vars.get("pv-video-grayscale").map(|s| s.trim().to_ascii_lowercase()) {
        cfg.video_grayscale = v == "1" || v == "true" || v == "yes";
    }
    if let Some(v) = raw_vars.get("pv-video-mirror").map(|s| s.trim().to_ascii_lowercase()) {
        cfg.video_mirror = v == "1" || v == "true" || v == "yes";
    }
    if let Some(v) = raw_vars.get("pv-video-vignette").and_then(|s| parse_css_unit_f32(s)) {
        cfg.video_vignette = v.clamp(0.0, 1.0);
    }
    const GLASS_VARS: &[&str] = &[
        "background-image-blur",
        "app-blur",
        "backgroundblur",
        "background-image-brightness",
        "background-brightness",
        "app-brightness",
        "serverlist-brightness",
        "guildlist-brightness",
        "guildslayer-brightness",
        "transparencyalpha",
        "left-brightness",
        "guildchanneltransparency",
        "guildbrightness",
        "middle-brightness",
        "messagetransparency",
        "messagedarkness",
        "right-brightness",
        "overlay-brightness",
        "pv-blur-mode",
        "tint-colour",
        "tint-color",
        "tint-brightness",
        "pv-msg-opacity",
        "pv-card-opacity",
        "pv-composer-opacity",
        "pv-user-panel-opacity",
        "pv-header-opacity",
        "pv-background-contrast",
        "background-contrast",
        "pv-background-saturation",
        "background-saturation",
        "pv-border-opacity",
        "pv-divider-opacity",
        "divider-opacity",
        "pv-hover-opacity",
        "pv-user-panel-bg",
        "window-padding",
        "window-roundness",
    ];
    cfg.glass_enabled = GLASS_VARS.iter().any(|k| raw_vars.contains_key(*k));
    Some(cfg)
}

/// Opaque/tinted visual surface configuration extracted from CSS custom properties.
/// Used by Studio themes and tint-based `.theme.css` files even when no
/// `--background-image` URL is provided, so real Discord surfaces match the
/// Studio live preview.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct PanelObjectOverride {
    pub bg_rgba: Option<u32>,
    pub opacity_pct: Option<u8>,
    pub border_rgba: Option<u32>,
    pub border_alpha_pct: Option<u8>,
    pub accent_rgba: Option<u32>,
    pub accent_alpha_pct: Option<u8>,
    pub text_rgba: Option<u32>,
    pub text_alpha_pct: Option<u8>,
}

impl PanelObjectOverride {
    pub fn is_empty(&self) -> bool {
        self.bg_rgba.is_none()
            && self.opacity_pct.is_none()
            && self.border_rgba.is_none()
            && self.border_alpha_pct.is_none()
            && self.accent_rgba.is_none()
            && self.accent_alpha_pct.is_none()
            && self.text_rgba.is_none()
            && self.text_alpha_pct.is_none()
    }
}

pub const STUDIO_OBJECT_COUNT: usize = 14;

pub const STUDIO_OBJECT_SLUGS: [&str; STUDIO_OBJECT_COUNT] = [
    "servers",
    "channels",
    "chat",
    "members",
    "user-panel",
    "messages",
    "composer",
    "header",
    "modals",
    "buttons",
    "reactions",
    "scrollbar",
    "voice",
    "text",
];

#[derive(Debug, Clone, PartialEq)]
pub struct TintSurfaceConfig {
    pub has_global_tint: bool,
    pub tint_colour: u32,
    pub tint_brightness: f32,
    pub serverlist_brightness: f32,
    pub left_brightness: f32,
    pub middle_brightness: f32,
    pub right_brightness: f32,
    pub overlay_brightness: f32,
    pub border_opacity: f32,
    pub composer_opacity: f32,
    pub message_opacity: f32,
    pub card_opacity: f32,
    pub header_opacity: f32,
    pub hover_opacity: f32,
    pub user_panel_bg: Option<u32>,
    pub user_panel_opacity: f32,
    pub panel_overrides: [PanelObjectOverride; STUDIO_OBJECT_COUNT],
}

pub fn parse_css_tint_surface_config(
    css: &str,
    base_theme: Option<&str>,
) -> Option<TintSurfaceConfig> {
    let active_base = base_theme
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| "dark".to_string());
    let clean = strip_css_comments(css);
    let mut raw_vars: BTreeMap<String, String> = BTreeMap::new();
    let mut rest = clean.as_str();
    while let Some(open) = rest.find('{') {
        let selector = &rest[..open];
        let after_open = &rest[open + 1..];
        let Some(close) = after_open.find('}') else {
            break;
        };
        let body = &after_open[..close];
        if selector_matches_base(selector, &active_base) {
            for decl in body.split(';') {
                let Some(pos) = decl.find("--") else {
                    continue;
                };
                let after = &decl[pos + 2..];
                let Some((name, val)) = after.split_once(':') else {
                    continue;
                };
                let name = name.trim().to_ascii_lowercase();
                let val = val.trim().trim_end_matches("!important").trim();
                if !name.is_empty() && !val.is_empty() {
                    raw_vars.insert(name, val.to_string());
                }
            }
        }
        rest = &after_open[close + 1..];
    }

    let has_global_tint = raw_vars.contains_key("tint-colour")
        || raw_vars.contains_key("tint-color")
        || raw_vars.contains_key("pv-user-panel-bg")
        || raw_vars.contains_key("pv-composer-opacity")
        || raw_vars.contains_key("pv-border-opacity")
        || raw_vars.contains_key("pv-liquid-glass");
    let has_obj_overrides = raw_vars.keys().any(|k| k.starts_with("pv-obj-"));
    if !has_global_tint && !has_obj_overrides {
        return None;
    }

    let tint_colour = raw_vars
        .get("tint-colour")
        .or_else(|| raw_vars.get("tint-color"))
        .and_then(|s| parse_css_color_value(s))
        .unwrap_or(0x0000_00ff);
    let tint_brightness = raw_vars
        .get("tint-brightness")
        .and_then(|s| parse_css_unit_f32(s))
        .unwrap_or(0.0);
    let serverlist_brightness = raw_vars
        .get("serverlist-brightness")
        .and_then(|s| parse_css_unit_f32(s))
        .unwrap_or(0.6);
    let left_brightness = raw_vars
        .get("left-brightness")
        .and_then(|s| parse_css_unit_f32(s))
        .unwrap_or(0.55);
    let middle_brightness = raw_vars
        .get("middle-brightness")
        .and_then(|s| parse_css_unit_f32(s))
        .unwrap_or(0.45);
    let right_brightness = raw_vars
        .get("right-brightness")
        .and_then(|s| parse_css_unit_f32(s))
        .unwrap_or(0.35);
    let overlay_brightness = raw_vars
        .get("overlay-brightness")
        .and_then(|s| parse_css_unit_f32(s))
        .unwrap_or(0.75);
    let border_opacity = raw_vars
        .get("pv-border-opacity")
        .and_then(|s| parse_css_unit_f32(s))
        .unwrap_or(0.16);
    let composer_opacity = raw_vars
        .get("pv-composer-opacity")
        .and_then(|s| parse_css_unit_f32(s))
        .unwrap_or(0.65);
    let message_opacity = raw_vars
        .get("messagetransparency")
        .and_then(|s| parse_css_unit_f32(s))
        .unwrap_or(0.18);
    let card_opacity = raw_vars
        .get("pv-card-opacity")
        .and_then(|s| parse_css_unit_f32(s))
        .unwrap_or(0.35);
    let header_opacity = raw_vars
        .get("pv-header-opacity")
        .and_then(|s| parse_css_unit_f32(s))
        .unwrap_or(0.0);
    let hover_opacity = raw_vars
        .get("pv-hover-opacity")
        .and_then(|s| parse_css_unit_f32(s))
        .unwrap_or(0.10);
    let user_panel_bg = raw_vars
        .get("pv-user-panel-bg")
        .and_then(|s| parse_css_color_value(s));
    let user_panel_opacity = raw_vars
        .get("pv-user-panel-opacity")
        .and_then(|s| parse_css_unit_f32(s))
        .unwrap_or(1.0);

    let mut panel_overrides = [PanelObjectOverride::default(); STUDIO_OBJECT_COUNT];
    for (idx, slug) in STUDIO_OBJECT_SLUGS.iter().enumerate() {
        let bg_key = format!("pv-obj-{slug}-bg");
        let alpha_key = format!("pv-obj-{slug}-alpha");
        let border_key = format!("pv-obj-{slug}-border");
        let border_alpha_key = format!("pv-obj-{slug}-border-alpha");
        let accent_key = format!("pv-obj-{slug}-accent");
        let accent_alpha_key = format!("pv-obj-{slug}-accent-alpha");
        let text_key = format!("pv-obj-{slug}-text");
        let text_alpha_key = format!("pv-obj-{slug}-text-alpha");
        let parse_pct = |k: &str| {
            raw_vars
                .get(k)
                .and_then(|s| parse_css_unit_f32(s))
                .map(|v| (v * 100.0).round().clamp(0.0, 100.0) as u8)
        };
        panel_overrides[idx] = PanelObjectOverride {
            bg_rgba: raw_vars.get(&bg_key).and_then(|s| parse_css_color_value(s)),
            opacity_pct: parse_pct(&alpha_key),
            border_rgba: raw_vars.get(&border_key).and_then(|s| parse_css_color_value(s)),
            border_alpha_pct: parse_pct(&border_alpha_key),
            accent_rgba: raw_vars.get(&accent_key).and_then(|s| parse_css_color_value(s)),
            accent_alpha_pct: parse_pct(&accent_alpha_key),
            text_rgba: raw_vars.get(&text_key).and_then(|s| parse_css_color_value(s)),
            text_alpha_pct: parse_pct(&text_alpha_key),
        };
    }

    Some(TintSurfaceConfig {
        has_global_tint,
        tint_colour,
        tint_brightness,
        serverlist_brightness,
        left_brightness,
        middle_brightness,
        right_brightness,
        overlay_brightness,
        border_opacity,
        composer_opacity,
        message_opacity,
        card_opacity,
        header_opacity,
        hover_opacity,
        user_panel_bg,
        user_panel_opacity,
        panel_overrides,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NotificationsConfig {
    /// "not-focused" | "always" | "never"
    pub style: String,
    /// "bottom-right" | "top-right"
    pub position: String,
    /// Timeout in milliseconds (`0` = never auto-timeout).
    pub timeout_ms: u64,
    /// Maximum entries kept in Notification Log (`0` = disabled, `200` = unlimited).
    pub log_limit: usize,
    /// Show notifications for `NotificationKind::Info` events.
    pub kind_info: bool,
    /// Show notifications for `NotificationKind::Success` events.
    pub kind_success: bool,
    /// Show notifications for `NotificationKind::Warning` events.
    pub kind_warning: bool,
    /// Show notifications for `NotificationKind::Error` events.
    pub kind_error: bool,
}

impl NotificationsConfig {
    pub fn kind_enabled(&self, kind: crate::NotificationKind) -> bool {
        match kind {
            crate::NotificationKind::Info => self.kind_info,
            crate::NotificationKind::Success => self.kind_success,
            crate::NotificationKind::Warning => self.kind_warning,
            crate::NotificationKind::Error => self.kind_error,
        }
    }
}

impl Default for NotificationsConfig {
    fn default() -> Self {
        Self {
            style: "not-focused".to_string(),
            position: "bottom-right".to_string(),
            timeout_ms: 5000,
            log_limit: 50,
            kind_info: true,
            kind_success: true,
            kind_warning: true,
            kind_error: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoBehaviorConfig {
    /// Whether background video audio playback is enabled.
    pub audio_enabled: bool,
    /// Audio volume percentage (`0..=100`).
    pub audio_volume: u8,
    /// Behavior when in a Discord voice channel:
    /// `0` = keep playing & audio, `1` = mute audio only, `2` = pause video & audio.
    pub vc_behavior: u8,
    /// Behavior when other applications are playing audio:
    /// `0` = keep playing & audio, `1` = mute audio only, `2` = pause video & audio.
    pub other_audio_behavior: u8,
    /// Auto-pause mode to save CPU/GPU:
    /// `0` = never, `1` = when minimized, `2` = when unfocused or minimized.
    pub auto_pause_mode: u8,
    /// When enabled, caps background video FPS to 15 whenever the Discord window
    /// is not the foreground window.
    pub unfocused_low_fps: bool,
    /// When enabled, pauses background video playback while watching a VC livestream.
    pub pause_on_vc_stream: bool,
    /// Background image/video scaling mode (`0` = Fill, `1` = Contain, `2` = Cover, `3` = ScaleDown).
    pub bg_fit: u8,
    /// Whether the user dismissed the video performance warning modal.
    pub perf_warn_video_dismissed: bool,
    /// Whether the user dismissed the QuickCSS Beta warning modal.
    pub perf_warn_quickcss_dismissed: bool,
}

impl Default for VideoBehaviorConfig {
    fn default() -> Self {
        Self {
            audio_enabled: false,
            audio_volume: 50,
            vc_behavior: 1,
            other_audio_behavior: 1,
            auto_pause_mode: 1,
            unfocused_low_fps: false,
            pause_on_vc_stream: false,
            bg_fit: 2,
            perf_warn_video_dismissed: false,
            perf_warn_quickcss_dismissed: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub plugins: BTreeMap<String, PluginConfig>,
    #[serde(default)]
    pub theme: ThemeConfig,
    #[serde(default)]
    pub logging: LoggingConfig,
    #[serde(default)]
    pub notifications: NotificationsConfig,
    #[serde(default)]
    pub video: VideoBehaviorConfig,
    #[serde(default)]
    pub show_plugin_tags: bool,
    #[serde(default)]
    pub show_verified_badges: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub settings: BTreeMap<String, SettingValue>,
}

impl Config {
    pub fn from_toml(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn is_enabled(&self, id: &str, required: bool) -> bool {
        if required {
            return true;
        }
        self.plugins.get(id).is_some_and(|p| p.enabled)
    }

    pub fn set_enabled(&mut self, id: impl Into<String>, enabled: bool) {
        self.plugins.entry(id.into()).or_default().enabled = enabled;
    }

    pub fn set_setting(&mut self, id: impl Into<String>, key: impl Into<String>, value: SettingValue) {
        self.plugins
            .entry(id.into())
            .or_default()
            .settings
            .insert(key.into(), value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_toml_config() {
        let mut cfg = Config::default();
        cfg.set_enabled("silentTyping", true);
        cfg.set_setting(
            "silentTyping",
            "showTypingIn",
            SettingValue::String("123,456".into()),
        );
        let s = cfg.to_toml().unwrap();
        let parsed = Config::from_toml(&s).unwrap();
        assert!(parsed.is_enabled("silentTyping", false));
        assert!(!parsed.is_enabled("unindent", false));
        assert!(parsed.is_enabled("noTrack", true));
        assert_eq!(
            parsed.plugins["silentTyping"].settings["showTypingIn"].as_str(),
            Some("123,456")
        );
    }

    #[test]
    fn parses_frosted_glass_backdrop_config() {
        let css = r#"
            @import url('https://discordstyles.github.io/FrostedGlass/FrostedGlass.css');
            :root {
                --background-image: url('https://i.imgur.com/kYW2H5C.jpg');
                --background-image-blur: 5px;
                --serverlist-brightness: 0.8;
                --left-brightness: 0.8;
                --middle-brightness: 0.6;
                --right-brightness: 0;
                --overlay-brightness: 0.75;
                --gradient-primary: 103,58,183;
                --gradient-secondary: 63,81,181;
                --tint-colour: 255,51,159;
                --tint-brightness: 0;
                --window-padding: 20px;
                --window-roundness: 10px;
            }
        "#;
        let b = parse_css_backdrop_config(css, Some("dark")).expect("backdrop");
        assert_eq!(b.image_url, "https://i.imgur.com/kYW2H5C.jpg");
        assert_eq!(b.blur_px, 5.0);
        assert_eq!(b.serverlist_brightness, 0.8);
        assert_eq!(b.left_brightness, 0.8);
        assert_eq!(b.middle_brightness, 0.6);
        assert_eq!(b.right_brightness, 0.0);
        assert_eq!(b.overlay_brightness, 0.75);
        assert_eq!(b.gradient_primary, Some(0x673ab7ff));
        assert_eq!(b.gradient_secondary, Some(0x3f51b5ff));
        assert_eq!(b.tint_colour, Some(0xff339fff));
        assert_eq!(b.tint_brightness, 0.0);
        assert_eq!(b.window_padding_px, 20.0);
        assert_eq!(b.window_roundness_px, 10.0);
    }

    #[test]
    fn roundtrips_notifications_config() {
        let mut cfg = Config::default();
        assert_eq!(cfg.notifications.style, "not-focused");
        assert_eq!(cfg.notifications.position, "bottom-right");
        assert_eq!(cfg.notifications.timeout_ms, 5000);
        assert_eq!(cfg.notifications.log_limit, 50);

        cfg.notifications.style = "never".to_string();
        cfg.notifications.position = "top-right".to_string();
        cfg.notifications.timeout_ms = 10_000;
        cfg.notifications.log_limit = 200;

        let s = cfg.to_toml().unwrap();
        let parsed = Config::from_toml(&s).unwrap();
        assert_eq!(parsed.notifications, cfg.notifications);
    }

    #[test]
    fn roundtrips_json_config() {
        let mut cfg = Config::default();
        cfg.set_enabled("clearURLs", true);
        cfg.set_setting("noTrack", "disableAnalytics", SettingValue::Bool(true));
        cfg.theme.base_theme = Some("midnight".into());
        cfg.theme.accent_hex = Some("#5865f2".into());
        let json = cfg.to_json_pretty().unwrap();
        let parsed = Config::from_json(&json).unwrap();
        assert!(parsed.is_enabled("clearURLs", false));
        assert_eq!(parsed.theme.base_theme.as_deref(), Some("midnight"));
        assert_eq!(parsed.theme.accent_hex.as_deref(), Some("#5865f2"));
        assert_eq!(
            parsed.plugins["noTrack"].settings["disableAnalytics"].as_bool(),
            Some(true)
        );
    }

    #[test]
    fn parses_hex_rgba_colors() {
        assert_eq!(parse_hex_rgba("#5865f2"), Some(0x5865_f2ff));
        assert_eq!(parse_hex_rgba("1e1f22cc"), Some(0x1e1f_22cc));
        assert_eq!(parse_hex_rgba("bad"), None);
    }

    #[test]
    fn roundtrips_logging_config() {
        let mut cfg = Config::default();
        cfg.logging.level = "debug".into();
        cfg.logging.log_payloads = true;
        cfg.logging
            .categories
            .insert("gateway".into(), "trace".into());
        cfg.logging.plugins.insert("messageLogger".into(), "debug".into());
        let s = cfg.to_toml().unwrap();
        let parsed = Config::from_toml(&s).unwrap();
        assert_eq!(parsed.logging.level, "debug");
        assert!(parsed.logging.log_payloads);
        assert_eq!(
            parsed.logging.categories.get("gateway").map(String::as_str),
            Some("trace")
        );
        assert_eq!(
            parsed.logging.plugins.get("messageLogger").map(String::as_str),
            Some("debug")
        );
        // Old configs without [logging] fall back to defaults.
        let legacy = Config::from_toml("[plugins.x]\nenabled = true\n").unwrap();
        assert!(legacy.logging.enabled);
        assert_eq!(legacy.logging.level, "info");
    }

    #[test]
    fn parses_css_custom_properties() {
        let css = r#"
            /* comment --ignored: #000000; */
            :root {
                --chat-background-default: #101218;
                --text-brand: #ff55aa !important;
                --not-a-color: 12px;
            }
        "#;
        let vars = parse_css_color_vars(css);
        assert_eq!(vars.get("chat-background-default"), Some(&0x1012_18ff));
        assert_eq!(vars.get("text-brand"), Some(&0xff55_aaff));
        assert!(!vars.contains_key("ignored"));
        assert!(!vars.contains_key("not-a-color"));
    }

    #[test]
    fn parses_bdeditor_css_color_formats_and_theme_scopes() {
        assert_eq!(parse_css_color_value("#0f8"), Some(0x00ff_88ff));
        assert_eq!(parse_css_color_value("#0f8a"), Some(0x00ff_88aa));
        assert_eq!(parse_css_color_value("rgb(88, 101, 242)"), Some(0x5865_f2ff));
        assert_eq!(parse_css_color_value("rgba(255, 0, 128, 0.5)"), Some(0xff00_8080));
        assert_eq!(parse_css_color_value("hsl(0, 100%, 50%)"), Some(0xff00_00ff));
        assert_eq!(parse_css_color_value("88, 101, 242"), Some(0x5865_f2ff));
        assert_eq!(parse_css_color_value("20, 22, 30, 1"), Some(0x1416_1eff));

        let css = r#"
            @import url("https://example.com/theme.css");
            :root {
                --main-color: #2780e6;
                --hover-color: var(--main-color);
                --accentcolor: 235, 69, 158;
                --backgroundprimary: rgb(30, 25, 45);
                --linkcolor: hsl(195, 100%, 50%);
            }
            .theme-dark {
                --surface: #111214;
            }
            .theme-light {
                --surface: #f2f3f5;
            }
        "#;
        let dark = parse_css_color_vars_for_theme(css, Some("dark"));
        assert_eq!(dark.get("main-color"), Some(&0x2780_e6ff));
        assert_eq!(dark.get("hover-color"), Some(&0x2780_e6ff));
        assert_eq!(dark.get("accentcolor"), Some(&0xeb45_9eff));
        assert_eq!(dark.get("backgroundprimary"), Some(&0x1e19_2dff));
        assert_eq!(dark.get("linkcolor"), Some(&0x00bf_ffff));
        assert_eq!(dark.get("surface"), Some(&0x1112_14ff));

        let light = parse_css_color_vars_for_theme(css, Some("light"));
        assert_eq!(light.get("surface"), Some(&0xf2f3_f5ff));
    }

    #[test]
    fn parses_named_colors_var_fallbacks_media_and_stacked_backdrop_urls() {
        let css = r#"
            :root {
                --brand: var(--missing-accent, orange);
                --bg-image: linear-gradient(rgba(0,0,0,0.4), rgba(0,0,0,0.4)), url("https://example.com/bg.png");
                --background-image-brightness: 120%;
            }
            @media (prefers-color-scheme: dark) {
                :root { --panel-color: transparent; }
            }
            @media (prefers-color-scheme: light) {
                :root { --panel-color: white; }
            }
        "#;
        let dark = parse_css_color_vars_for_theme(css, Some("dark"));
        assert_eq!(dark.get("brand"), Some(&0xffa5_00ff));
        assert_eq!(dark.get("panel-color"), Some(&0x0000_0000));

        let light = parse_css_color_vars_for_theme(css, Some("light"));
        assert_eq!(light.get("panel-color"), Some(&0xffff_ffff));

        let bg = parse_css_backdrop_config(css, Some("dark")).unwrap();
        assert_eq!(bg.image_url, "https://example.com/bg.png");
        assert!((bg.background_brightness - 1.2).abs() < 0.01);
    }

    #[test]
    fn parses_studio_tint_surface_config_without_background_image() {
        let css = r#"
            :root {
                --tint-colour: 190, 24, 93;
                --tint-brightness: 0.20;
                --pv-user-panel-bg: #3b162c;
                --pv-user-panel-opacity: 1.00;
                --pv-border-opacity: 0.22;
                --accent-color: #eb459e;
            }
        "#;
        let t = parse_css_tint_surface_config(css, Some("dark")).unwrap();
        assert_eq!(t.tint_colour, 0xbe18_5dff);
        assert!((t.tint_brightness - 0.20).abs() < 0.001);
        assert_eq!(t.user_panel_bg, Some(0x3b16_2cff));
        assert!((t.user_panel_opacity - 1.0).abs() < 0.001);
        assert!((t.border_opacity - 0.22).abs() < 0.001);
    }
}
