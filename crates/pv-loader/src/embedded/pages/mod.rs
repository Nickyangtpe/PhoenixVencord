//! Settings page builders for the 7 Vencord embedded GPUI tabs.
//!
//! Mirrors upstream Vencord (`../Vencord/src/plugins/_core/settings.tsx` and
//! `../Vencord/src/components/settings/tabs/`, GPL-3.0-or-later), wired to
//! `pv-core` and `pv-plugins` (`host_state()`, `plugin_chain()`,
//! `save_config_to_env()`, `mark_theme_dirty()`).

mod logging;
mod mcp;
mod mcp_approvals;
mod mcp_audit;
mod mcp_overview;
mod mcp_tools;
mod misc;
mod ml_views;
mod notif_views;
mod plugins;
mod plugins_modal;
mod themes;
pub(super) mod click_dispatch;
mod click_mcp;
mod click_subviews;
mod switch_dispatch;
mod vencord;
pub(crate) mod win32_input;

use super::gpui::{
    notify_redraw, register_anim_pump_start, register_handlers, register_ui_redraw_poster, AnySlot,
    Builders, SharedString,
};
use super::selection::{VencordPage, SELECTION};
use super::style::{Hsla, Length, Style};
use crate::{
    apply_theme_now, build, export_settings_json, host_state,
    import_settings_json, list_local_themes, mark_theme_dirty, open_path_in_shell, plugin_chain,
    refresh_theme_overlay_from_host, save_config_to_env, set_quickcss_enabled,
    settings_dir, themes_dir,
};
use pv_core::pv_log;
use pv_core::{
    show_confirm_dialog, show_message_box, LogCategory, LogLevel, LoggingConfig,
    ModalActionVariant, SettingValue,
};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::keys::*;

/// UI preset order: 0 Default (None), 1 Dark, 2 Light, 3 Midnight, 4 Darker.
pub(super) const THEME_PRESETS: [&str; 5] =
    ["Default (None)", "Dark", "Light", "Midnight", "Darker"];

/// Accent swatch presets (index matches `KEY_THEME_ACCENT_BASE + idx` and
/// `tr_accent_preset(idx)`).
pub(super) const THEME_ACCENT_HEX: [&str; 6] = [
    "#5865f2", // Blurple
    "#23a559", // Green
    "#f0b232", // Yellow
    "#da373c", // Red
    "#eb459e", // Fuchsia
    "#00a8fc", // Cyan
];

/// Expanded curated swatches for the in-app color picker (Discord + Nitro hues).
pub(super) const THEME_PICKER_SWATCHES: [&str; 12] = [
    "#5865f2", // Blurple
    "#23a559", // Green
    "#f0b232", // Yellow
    "#da373c", // Red
    "#eb459e", // Fuchsia
    "#00a8fc", // Cyan
    "#e67e22", // Sunset Orange
    "#9b59b6", // Amethyst
    "#1abc9c", // Mint
    "#ff6b81", // Sakura Rose
    "#313338", // Charcoal
    "#f2f3f5", // Cloud White
];

/// Customizable color targets mapped to `ThemeConfig`.
/// `None` means `config.theme.accent_hex`; `Some(tok)` means `config.theme.colors[tok]`.
pub(super) const THEME_COLOR_TARGETS: [Option<&str>; 8] = [
    None,                         // 0: Accent
    Some("background-base-low"),  // 1: Surface
    Some("card-primary-bg"),      // 2: Card
    Some("input-background"),     // 3: Input / Alt
    Some("text-primary"),         // 4: Primary Text
    Some("text-muted"),           // 5: Muted Text
    Some("text-link"),            // 6: Link Text
    Some("border-subtle"),        // 7: Border
];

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
            Self::All => crate::embedded::i18n::tr_tag_filter_label(0),
            Self::HasSettings => crate::embedded::i18n::tr_tag_filter_label(1),
            Self::Required => crate::embedded::i18n::tr_tag_filter_label(2),
            Self::Optional => crate::embedded::i18n::tr_tag_filter_label(3),
            Self::Modified => crate::embedded::i18n::tr_tag_filter_label(4),
        }
    }
}

impl PluginFilter {
    fn label(self) -> &'static str {
        match self {
            Self::All => crate::embedded::i18n::tr_filter_label(0),
            Self::Favorites => crate::embedded::i18n::tr_filter_label(1),
            Self::Enabled => crate::embedded::i18n::tr_filter_label(2),
            Self::Disabled => crate::embedded::i18n::tr_filter_label(3),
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
pub(super) static PLUGINS_LIST_EXPANDED: AtomicBool = AtomicBool::new(false);
pub(super) static PLUGINS_SHOW_SCROLLBAR: AtomicBool = AtomicBool::new(false);
pub(super) static SHOW_PLUGIN_TAGS: AtomicBool = AtomicBool::new(false);
pub(super) static SHOW_VERIFIED_BADGES: AtomicBool = AtomicBool::new(false);
pub(super) static PLUGINS_SCROLL_TOP_NONCE: AtomicUsize = AtomicUsize::new(0);
pub(super) static PLUGINS_SCROLL_SEGMENT: AtomicU8 = AtomicU8::new(0);
pub(super) static PLUGINS_SCROLL_RATIO_MILLI: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(0);
pub(super) static PLUGINS_EST_MAX_SCROLL_PX: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(360);
pub(super) static PLUGINS_SYNTH_WHEEL_IGNORE: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(0);
pub(super) static PLUGINS_SB_DRAGGING: AtomicBool = AtomicBool::new(false);

static LANG_DROPDOWN_OPEN: AtomicBool = AtomicBool::new(false);
pub(super) static THEME_SUBTAB: AtomicU8 = AtomicU8::new(0); // 0 = Base/Local, 1 = Colors, 2 = PV Studio, 3 = QuickCSS
pub(super) static THEME_PICKER_TARGET: AtomicU8 = AtomicU8::new(0); // 0..=7
pub(super) static THEME_HEX_INPUT_FOCUSED: AtomicBool = AtomicBool::new(false);
pub(super) static THEME_HEX_INPUT: Mutex<String> = Mutex::new(String::new());
/// Active target in the Studio color picker: 0 = Accent, 1 = Tint, 2 = User Panel.
pub(super) static STUDIO_PALETTE_TARGET: AtomicU8 = AtomicU8::new(0);
/// Active target in the Nitro Custom color picker: 0 = Color 1, 1 = Color 2.
pub(super) static NITRO_PALETTE_TARGET: AtomicU8 = AtomicU8::new(0);
/// Collapsible section states (false = collapsed by default to keep the UI tidy).
pub(super) static SECTION_NITRO_OPEN: AtomicBool = AtomicBool::new(false);
pub(super) static SECTION_NITRO_CUSTOM_OPEN: AtomicBool = AtomicBool::new(false);
pub(super) static SECTION_COLOR_PICKER_OPEN: AtomicBool = AtomicBool::new(false);
pub(super) static SECTION_STUDIO_MEDIA_OPEN: AtomicBool = AtomicBool::new(false);
pub(super) static SECTION_STUDIO_COLORS_OPEN: AtomicBool = AtomicBool::new(false);
pub(super) static SECTION_STUDIO_SLIDERS_OPEN: AtomicBool = AtomicBool::new(false);
pub(super) static SECTION_STUDIO_OBJECTS_OPEN: AtomicBool = AtomicBool::new(false);
pub(super) static SECTION_STUDIO_PACK_OPEN: AtomicBool = AtomicBool::new(false);
pub(super) static SECTION_VIDEO_VFX_OPEN: AtomicBool = AtomicBool::new(false);
/// Active per-object target index (`255` = Global Frame & Backdrop, `0..STUDIO_OBJECT_COUNT` = specific object).
pub(super) static STUDIO_OBJECT_TARGET: AtomicU8 = AtomicU8::new(255);
/// Whether the active Studio project has unsaved edits since open/last explicit save.
pub(super) static STUDIO_DIRTY: AtomicBool = AtomicBool::new(false);
/// Whether the Studio close-confirmation modal is currently open.
pub(crate) static STUDIO_CLOSE_CONFIRM_OPEN: AtomicBool = AtomicBool::new(false);
/// Inline rename state for the active Studio project.
pub(super) static STUDIO_RENAME_FOCUSED: AtomicBool = AtomicBool::new(false);
pub(super) static STUDIO_RENAME_INPUT: Mutex<String> = Mutex::new(String::new());
/// Whether the "New Project" source picker is open while another project is active.
pub(super) static STUDIO_PROJECT_PICKER_OPEN: AtomicBool = AtomicBool::new(false);
/// Whether the "Switch Project" list is expanded.
pub(super) static STUDIO_PROJECT_SWITCHER_OPEN: AtomicBool = AtomicBool::new(false);
static STUDIO_LIVE_APPLY_DUE_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static STUDIO_APPLY_TIMER_PENDING: AtomicBool = AtomicBool::new(false);
pub(super) static NITRO_CUSTOM_DRAFT: Mutex<pv_core::NitroCustomThemeConfig> =
    Mutex::new(pv_core::NitroCustomThemeConfig {
        color1: String::new(),
        color2: String::new(),
        angle_deg: 135.0,
        intensity: 50.0,
        dark: true,
    });

/// Bit mask helpers for `StudioDraft::edited_mask`. Visual parameters 0..=18
/// use bits 0..=18; auxiliary fields use the high bits. Only edited fields are
/// emitted to CSS so an "Original Discord" project starts truly neutral.
pub(super) const STUDIO_BIT_BLUR_MODE: u32 = 1 << 19;
pub(super) const STUDIO_BIT_ACCENT: u32 = 1 << 20;
pub(super) const STUDIO_BIT_TINT: u32 = 1 << 21;
pub(super) const STUDIO_BIT_PANEL: u32 = 1 << 22;
pub(super) const STUDIO_BIT_VIDEO: u32 = 1 << 23;
/// Set when the user cleared the backdrop media in an Installed project whose
/// base CSS still contains `--background-image`; emits `--background-image: none;`.
pub(super) const STUDIO_BIT_BG_CLEAR: u32 = 1 << 24;
pub(super) const STUDIO_BIT_BG_CONTRAST: u32 = 1 << 25;
pub(super) const STUDIO_BIT_BG_SATURATION: u32 = 1 << 26;
pub(super) const STUDIO_BIT_DIVIDER_ALPHA: u32 = 1 << 27;
pub(super) const STUDIO_ALL_BITS: u32 = (1 << 28) - 1;

/// Interactive `.pvtheme` visual studio parameters (CSS-level customization, applied live & exported to CSS).
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(super) struct StudioDraft {
    pub blur_px: u8,            // 0..=30
    pub blur_mode: u8,          // 0 = Gaussian, 1 = Acrylic, 2 = Bloom, 3 = Off/Crisp
    pub padding_px: u8,         // 0..=32
    pub roundness_px: u8,       // 0..=24
    pub serverlist_pct: u8,     // 0..=100
    pub left_pct: u8,           // 0..=100
    pub middle_pct: u8,         // 0..=100
    pub right_pct: u8,          // 0..=100
    pub overlay_pct: u8,        // 0..=100
    pub bg_brightness_pct: u8,  // 20..=150
    pub tint_alpha_pct: u8,     // 0..=80
    pub msg_alpha_pct: u8,      // 0..=80
    pub composer_alpha_pct: u8, // 0..=100
    pub user_panel_pct: u8,     // 0..=100
    pub border_alpha_pct: u8,   // 0..=60
    pub msg_spacing_px: u8,     // 2..=16
    pub avatar_round_pct: u8,   // 0..=50
    pub card_alpha_pct: u8,     // 0..=100
    pub header_alpha_pct: u8,   // 0..=100
    pub hover_alpha_pct: u8,    // 0..=50
    pub bg_contrast_pct: u8,    // 50..=150
    pub bg_saturation_pct: u8,  // 0..=200
    pub divider_alpha_pct: u8,  // 0..=60
    pub accent_rgba: u32,       // --accent-color (0xRRGGBBFF)
    pub tint_rgba: u32,         // --tint-colour (0xRRGGBBFF)
    pub panel_rgba: Option<u32>, // --pv-user-panel-bg (None = follow theme)
    pub video_loop_mode: u8,    // 0 = Repeat, 1 = Bounce, 2 = Once
    pub video_speed_pct: u8,    // 25..=200
    pub video_paused: bool,
    pub video_mirror: bool,
    pub video_grayscale: bool,
    pub video_vignette_pct: u8, // 0..=100
    pub video_fps_limit: u8,    // 0 = Auto (source FPS), else 15/24/30/60/120/144/240
    pub video_quality: u8,      // 0 = 270p, 1 = 360p, 2 = 540p, 3 = 720p, 4 = 1080p, 5 = 1440p, 6 = 2160p
    pub edited_mask: u32,       // Which CSS properties the user has changed in this project
    pub panel_overrides: [pv_core::config::PanelObjectOverride; pv_core::config::STUDIO_OBJECT_COUNT],
}

pub(super) const STUDIO_PARAM_COUNT: usize = 22;
pub(super) const STUDIO_PRESET_COUNT: usize = 8;

pub(super) const STUDIO_ACCENT_SWATCHES: [&str; 8] = [
    "#5865f2", "#eb459e", "#57f287", "#fee75c",
    "#ed4245", "#00b0f4", "#9b59b6", "#f47b67",
];

pub(super) const STUDIO_TINT_SWATCHES: [u32; 8] = [
    0x0000_00ff, 0x5865_f2ff, 0x7458_c4ff, 0x0f76_6eff,
    0xbe18_5dff, 0x1e29_3bff, 0x0284_c7ff, 0xd977_06ff,
];

pub(super) const STUDIO_PANEL_SWATCHES: [u32; 8] = [
    0x1617_1cff, 0x0b0c_10ff, 0x1f22_33ff, 0x2b2d_31ff,
    0x3b16_2cff, 0x2d18_29ff, 0x0f25_37ff, 0x2b1d_0eff,
];

impl Default for StudioDraft {
    fn default() -> Self {
        Self {
            blur_px: 6,
            blur_mode: 0,
            padding_px: 12,
            roundness_px: 10,
            serverlist_pct: 80,
            left_pct: 70,
            middle_pct: 50,
            right_pct: 0,
            overlay_pct: 75,
            bg_brightness_pct: 100,
            tint_alpha_pct: 20,
            msg_alpha_pct: 18,
            composer_alpha_pct: 65,
            user_panel_pct: 100,
            border_alpha_pct: 16,
            msg_spacing_px: 7,
            avatar_round_pct: 50,
            card_alpha_pct: 35,
            header_alpha_pct: 0,
            hover_alpha_pct: 10,
            bg_contrast_pct: 100,
            bg_saturation_pct: 100,
            divider_alpha_pct: 8,
            accent_rgba: 0x5865_f2ff,
            tint_rgba: 0x5865_f2ff,
            panel_rgba: None,
            video_loop_mode: 0,
            video_speed_pct: 100,
            video_paused: false,
            video_mirror: false,
            video_grayscale: false,
            video_vignette_pct: 0,
            video_fps_limit: 30,
            video_quality: 3,
            edited_mask: 0,
            panel_overrides: [pv_core::config::PanelObjectOverride::default(); pv_core::config::STUDIO_OBJECT_COUNT],
        }
    }
}

impl StudioDraft {
    pub fn apply_preset(&mut self, preset: usize) {
        let (loop_m, speed, paused, mirror, gray, vig) = (
            self.video_loop_mode,
            self.video_speed_pct,
            self.video_paused,
            self.video_mirror,
            self.video_grayscale,
            self.video_vignette_pct,
        );
        *self = match preset {
            // 0: FrostedGlass
            0 => Self {
                blur_px: 6,
                padding_px: 12,
                roundness_px: 10,
                serverlist_pct: 80,
                left_pct: 70,
                middle_pct: 50,
                right_pct: 0,
                overlay_pct: 75,
                bg_brightness_pct: 100,
                tint_alpha_pct: 18,
                msg_alpha_pct: 18,
                composer_alpha_pct: 65,
                user_panel_pct: 100,
                border_alpha_pct: 18,
                msg_spacing_px: 7,
                avatar_round_pct: 50,
                accent_rgba: 0x5865_f2ff,
                tint_rgba: 0x5865_f2ff,
                panel_rgba: None,
                ..Default::default()
            },
            // 1: ClearVision
            1 => Self {
                blur_px: 4,
                padding_px: 0,
                roundness_px: 4,
                serverlist_pct: 60,
                left_pct: 55,
                middle_pct: 40,
                right_pct: 45,
                overlay_pct: 85,
                bg_brightness_pct: 110,
                tint_alpha_pct: 10,
                msg_alpha_pct: 28,
                composer_alpha_pct: 70,
                user_panel_pct: 100,
                border_alpha_pct: 22,
                msg_spacing_px: 8,
                avatar_round_pct: 50,
                accent_rgba: 0x00b0_f4ff,
                tint_rgba: 0x1e29_3bff,
                panel_rgba: Some(0x0b0c_10ff),
                ..Default::default()
            },
            // 2: Midnight Glass
            2 => Self {
                blur_px: 10,
                padding_px: 14,
                roundness_px: 14,
                serverlist_pct: 90,
                left_pct: 85,
                middle_pct: 75,
                right_pct: 60,
                overlay_pct: 90,
                bg_brightness_pct: 80,
                tint_alpha_pct: 25,
                msg_alpha_pct: 32,
                composer_alpha_pct: 80,
                user_panel_pct: 100,
                border_alpha_pct: 14,
                msg_spacing_px: 6,
                avatar_round_pct: 36,
                accent_rgba: 0x9b59_b6ff,
                tint_rgba: 0x7458_c4ff,
                panel_rgba: Some(0x0b0c_10ff),
                ..Default::default()
            },
            // 3: Soft Minimal (Pink)
            3 => Self {
                blur_px: 2,
                padding_px: 8,
                roundness_px: 12,
                serverlist_pct: 40,
                left_pct: 35,
                middle_pct: 25,
                right_pct: 20,
                overlay_pct: 65,
                bg_brightness_pct: 120,
                tint_alpha_pct: 16,
                msg_alpha_pct: 14,
                composer_alpha_pct: 55,
                user_panel_pct: 100,
                border_alpha_pct: 28,
                msg_spacing_px: 9,
                avatar_round_pct: 24,
                accent_rgba: 0xeb45_9eff,
                tint_rgba: 0xbe18_5dff,
                panel_rgba: Some(0x3b16_2cff),
                ..Default::default()
            },
            // 4: Cyber Neon
            4 => Self {
                blur_px: 8,
                padding_px: 10,
                roundness_px: 8,
                serverlist_pct: 85,
                left_pct: 78,
                middle_pct: 65,
                right_pct: 50,
                overlay_pct: 82,
                bg_brightness_pct: 95,
                tint_alpha_pct: 26,
                msg_alpha_pct: 24,
                composer_alpha_pct: 72,
                user_panel_pct: 95,
                border_alpha_pct: 34,
                msg_spacing_px: 7,
                avatar_round_pct: 18,
                accent_rgba: 0x00b0_f4ff,
                tint_rgba: 0x0284_c7ff,
                panel_rgba: Some(0x1f22_33ff),
                ..Default::default()
            },
            // 5: Sakura Mist
            5 => Self {
                blur_px: 12,
                padding_px: 14,
                roundness_px: 16,
                serverlist_pct: 55,
                left_pct: 48,
                middle_pct: 36,
                right_pct: 28,
                overlay_pct: 68,
                bg_brightness_pct: 115,
                tint_alpha_pct: 22,
                msg_alpha_pct: 16,
                composer_alpha_pct: 58,
                user_panel_pct: 92,
                border_alpha_pct: 26,
                msg_spacing_px: 8,
                avatar_round_pct: 50,
                accent_rgba: 0xeb45_9eff,
                tint_rgba: 0xbe18_5dff,
                panel_rgba: Some(0x2d18_29ff),
                ..Default::default()
            },
            // 6: Oceanic Deep
            6 => Self {
                blur_px: 9,
                padding_px: 10,
                roundness_px: 12,
                serverlist_pct: 75,
                left_pct: 68,
                middle_pct: 52,
                right_pct: 40,
                overlay_pct: 78,
                bg_brightness_pct: 90,
                tint_alpha_pct: 24,
                msg_alpha_pct: 20,
                composer_alpha_pct: 68,
                user_panel_pct: 96,
                border_alpha_pct: 20,
                msg_spacing_px: 7,
                avatar_round_pct: 42,
                accent_rgba: 0x57f2_87ff,
                tint_rgba: 0x0f76_6eff,
                panel_rgba: Some(0x0f25_37ff),
                ..Default::default()
            },
            // 7: Amber Dusk
            _ => Self {
                blur_px: 7,
                padding_px: 12,
                roundness_px: 10,
                serverlist_pct: 72,
                left_pct: 64,
                middle_pct: 48,
                right_pct: 32,
                overlay_pct: 76,
                bg_brightness_pct: 102,
                tint_alpha_pct: 20,
                msg_alpha_pct: 22,
                composer_alpha_pct: 66,
                user_panel_pct: 96,
                border_alpha_pct: 24,
                msg_spacing_px: 8,
                avatar_round_pct: 32,
                accent_rgba: 0xf47b_67ff,
                tint_rgba: 0xd977_06ff,
                panel_rgba: Some(0x2b1d_0eff),
                ..Default::default()
            },
        };
        self.video_loop_mode = loop_m;
        self.video_speed_pct = speed;
        self.video_paused = paused;
        self.video_mirror = mirror;
        self.video_grayscale = gray;
        self.video_vignette_pct = vig;
        self.edited_mask = STUDIO_ALL_BITS & !STUDIO_BIT_BG_CLEAR;
    }

    pub fn mask_for(idx: usize) -> u32 {
        match idx {
            0..=18 => 1u32 << idx,
            19 => STUDIO_BIT_BG_CONTRAST,
            20 => STUDIO_BIT_BG_SATURATION,
            21 => STUDIO_BIT_DIVIDER_ALPHA,
            _ => 0,
        }
    }

    pub fn mark_edited(&mut self, idx: usize) {
        self.edited_mask |= Self::mask_for(idx);
    }

    pub fn mark_bit(&mut self, bit: u32) {
        self.edited_mask |= bit;
    }

    pub fn tint_rgb(self) -> u32 {
        self.tint_rgba
    }

    pub fn panel_rgb(self) -> u32 {
        self.panel_rgba.unwrap_or(0x1617_1cff)
    }

    pub fn accent_hex_string(self) -> String {
        format!("#{:06x}", (self.accent_rgba >> 8) & 0xFF_FFFF)
    }

    pub fn to_css(self, accent_hex: Option<&str>, bg_rel: Option<&str>) -> String {
        let m = self.edited_mask;
        let mut decls: Vec<String> = Vec::new();
        if let Some(bg) = bg_rel {
            decls.push(format!("  --background-image: url(\"./{bg}\");"));
        } else if m & STUDIO_BIT_BG_CLEAR != 0 {
            decls.push("  --background-image: none;".to_string());
        }
        let blur_mode_str = match self.blur_mode {
            1 => "acrylic",
            2 => "bloom",
            3 => "off",
            _ => "gaussian",
        };
        if m & 1 != 0 {
            decls.push(format!("  --background-image-blur: {}px;", self.blur_px));
        }
        if m & STUDIO_BIT_BLUR_MODE != 0 {
            decls.push(format!("  --pv-blur-mode: {blur_mode_str};"));
        }
        if m & (1 << 8) != 0 {
            decls.push(format!(
                "  --background-image-brightness: {:.2};",
                self.bg_brightness_pct as f32 / 100.0
            ));
        }
        if m & STUDIO_BIT_BG_CONTRAST != 0 {
            decls.push(format!(
                "  --pv-background-contrast: {:.2};",
                self.bg_contrast_pct as f32 / 100.0
            ));
        }
        if m & STUDIO_BIT_BG_SATURATION != 0 {
            decls.push(format!(
                "  --pv-background-saturation: {:.2};",
                self.bg_saturation_pct as f32 / 100.0
            ));
        }
        let tint = self.tint_rgb();
        if m & (STUDIO_BIT_TINT | (1 << 9)) != 0 {
            decls.push(format!(
                "  --tint-colour: {}, {}, {};",
                (tint >> 24) & 0xFF,
                (tint >> 16) & 0xFF,
                (tint >> 8) & 0xFF
            ));
        }
        if m & (1 << 9) != 0 {
            decls.push(format!(
                "  --tint-brightness: {:.2};",
                self.tint_alpha_pct as f32 / 100.0
            ));
        }
        if m & (1 << 1) != 0 {
            decls.push(format!("  --window-padding: {}px;", self.padding_px));
        }
        if m & (1 << 2) != 0 {
            decls.push(format!("  --window-roundness: {}px;", self.roundness_px));
        }
        if m & (1 << 3) != 0 {
            decls.push(format!(
                "  --serverlist-brightness: {:.2};",
                self.serverlist_pct as f32 / 100.0
            ));
        }
        if m & (1 << 4) != 0 {
            decls.push(format!(
                "  --left-brightness: {:.2};",
                self.left_pct as f32 / 100.0
            ));
        }
        if m & (1 << 5) != 0 {
            decls.push(format!(
                "  --middle-brightness: {:.2};",
                self.middle_pct as f32 / 100.0
            ));
        }
        if m & (1 << 6) != 0 {
            decls.push(format!(
                "  --right-brightness: {:.2};",
                self.right_pct as f32 / 100.0
            ));
        }
        if m & (1 << 7) != 0 {
            decls.push(format!(
                "  --overlay-brightness: {:.2};",
                self.overlay_pct as f32 / 100.0
            ));
        }
        if m & (1 << 10) != 0 {
            decls.push(format!(
                "  --messagetransparency: {:.2};",
                self.msg_alpha_pct as f32 / 100.0
            ));
        }
        if m & (1 << 11) != 0 {
            decls.push(format!(
                "  --pv-composer-opacity: {:.2};",
                self.composer_alpha_pct as f32 / 100.0
            ));
        }
        if m & (1 << 12) != 0 {
            decls.push(format!(
                "  --pv-user-panel-opacity: {:.2};",
                self.user_panel_pct as f32 / 100.0
            ));
        }
        if m & STUDIO_BIT_PANEL != 0 {
            if let Some(panel) = self.panel_rgba {
                decls.push(format!(
                    "  --pv-user-panel-bg: #{:06x};",
                    (panel >> 8) & 0xFF_FFFF
                ));
            }
        }
        if m & (1 << 13) != 0 {
            decls.push(format!(
                "  --pv-border-opacity: {:.2};",
                self.border_alpha_pct as f32 / 100.0
            ));
        }
        if m & STUDIO_BIT_DIVIDER_ALPHA != 0 {
            decls.push(format!(
                "  --pv-divider-opacity: {:.2};",
                self.divider_alpha_pct as f32 / 100.0
            ));
        }
        if m & (1 << 16) != 0 {
            decls.push(format!(
                "  --pv-card-opacity: {:.2};",
                self.card_alpha_pct as f32 / 100.0
            ));
        }
        if m & (1 << 17) != 0 {
            decls.push(format!(
                "  --pv-header-opacity: {:.2};",
                self.header_alpha_pct as f32 / 100.0
            ));
        }
        if m & (1 << 18) != 0 {
            decls.push(format!(
                "  --pv-hover-opacity: {:.2};",
                self.hover_alpha_pct as f32 / 100.0
            ));
        }
        if m & (1 << 14) != 0 {
            decls.push(format!(
                "  --pv-message-spacing: {}px;",
                self.msg_spacing_px
            ));
        }
        if m & (1 << 15) != 0 {
            decls.push(format!(
                "  --pv-avatar-roundness: {}%;",
                self.avatar_round_pct
            ));
        }
        if m & STUDIO_BIT_ACCENT != 0 {
            let default_accent = self.accent_hex_string();
            let accent = accent_hex.unwrap_or(&default_accent);
            decls.push(format!("  --accent-color: {accent};"));
        }
        let video_touched = m & STUDIO_BIT_VIDEO != 0
            || self.video_loop_mode != 0
            || self.video_speed_pct != 100
            || self.video_paused
            || self.video_mirror
            || self.video_grayscale
            || self.video_vignette_pct > 0;
        if bg_rel.is_some_and(crate::video_backdrop::is_video_extension) && video_touched {
            let loop_str = match self.video_loop_mode {
                1 => "pingpong",
                2 => "once",
                _ => "repeat",
            };
            decls.push(format!("  --pv-video-loop: {loop_str};"));
            decls.push(format!(
                "  --pv-video-speed: {:.2};",
                self.video_speed_pct as f32 / 100.0
            ));
            decls.push(format!(
                "  --pv-video-paused: {};",
                if self.video_paused { 1 } else { 0 }
            ));
            decls.push(format!(
                "  --pv-video-mirror: {};",
                if self.video_mirror { 1 } else { 0 }
            ));
            decls.push(format!(
                "  --pv-video-grayscale: {};",
                if self.video_grayscale { 1 } else { 0 }
            ));
            decls.push(format!(
                "  --pv-video-vignette: {:.2};",
                self.video_vignette_pct as f32 / 100.0
            ));
        }
        for (idx, slug) in pv_core::config::STUDIO_OBJECT_SLUGS.iter().enumerate() {
            let ov = self.panel_overrides[idx];
            if let Some(bg) = ov.bg_rgba {
                decls.push(format!("  --pv-obj-{slug}-bg: #{:06x};", (bg >> 8) & 0x00ff_ffff));
            }
            if let Some(a) = ov.opacity_pct {
                decls.push(format!("  --pv-obj-{slug}-alpha: {:.2};", a as f32 / 100.0));
            }
            if let Some(bd) = ov.border_rgba {
                decls.push(format!("  --pv-obj-{slug}-border: #{:06x};", (bd >> 8) & 0x00ff_ffff));
            }
            if let Some(ba) = ov.border_alpha_pct {
                decls.push(format!("  --pv-obj-{slug}-border-alpha: {:.2};", ba as f32 / 100.0));
            }
            if let Some(ac) = ov.accent_rgba {
                decls.push(format!("  --pv-obj-{slug}-accent: #{:06x};", (ac >> 8) & 0x00ff_ffff));
            }
            if let Some(aa) = ov.accent_alpha_pct {
                decls.push(format!("  --pv-obj-{slug}-accent-alpha: {:.2};", aa as f32 / 100.0));
            }
            if let Some(tx) = ov.text_rgba {
                decls.push(format!("  --pv-obj-{slug}-text: #{:06x};", (tx >> 8) & 0x00ff_ffff));
            }
            if let Some(ta) = ov.text_alpha_pct {
                decls.push(format!("  --pv-obj-{slug}-text-alpha: {:.2};", ta as f32 / 100.0));
            }
        }
        if decls.is_empty() {
            return String::new();
        }
        let mut out = String::from(":root {\n");
        for d in decls {
            out.push_str(&d);
            out.push('\n');
        }
        out.push_str("}\n");
        out
    }

    pub fn field_mut(&mut self, idx: usize) -> Option<&mut u8> {
        match idx {
            0 => Some(&mut self.blur_px),
            1 => Some(&mut self.padding_px),
            2 => Some(&mut self.roundness_px),
            3 => Some(&mut self.serverlist_pct),
            4 => Some(&mut self.left_pct),
            5 => Some(&mut self.middle_pct),
            6 => Some(&mut self.right_pct),
            7 => Some(&mut self.overlay_pct),
            8 => Some(&mut self.bg_brightness_pct),
            9 => Some(&mut self.tint_alpha_pct),
            10 => Some(&mut self.msg_alpha_pct),
            11 => Some(&mut self.composer_alpha_pct),
            12 => Some(&mut self.user_panel_pct),
            13 => Some(&mut self.border_alpha_pct),
            14 => Some(&mut self.msg_spacing_px),
            15 => Some(&mut self.avatar_round_pct),
            16 => Some(&mut self.card_alpha_pct),
            17 => Some(&mut self.header_alpha_pct),
            18 => Some(&mut self.hover_alpha_pct),
            19 => Some(&mut self.bg_contrast_pct),
            20 => Some(&mut self.bg_saturation_pct),
            21 => Some(&mut self.divider_alpha_pct),
            _ => None,
        }
    }

    pub fn max_for(idx: usize) -> u8 {
        match idx {
            0 => 30,
            1 => 32,
            2 => 24,
            8 | 19 => 150,
            9 | 10 => 80,
            13 | 21 => 60,
            14 => 16,
            15 | 18 => 50,
            20 => 200,
            _ => 100,
        }
    }

    pub fn min_for(idx: usize) -> u8 {
        match idx {
            8 => 20,
            14 => 2,
            19 => 50,
            _ => 0,
        }
    }

    pub fn step_for(idx: usize) -> u8 {
        match idx {
            0 | 1 | 2 => 2,
            13 | 15 | 18 | 19 | 21 => 5,
            14 => 1,
            _ => 10,
        }
    }

    pub fn default_for(idx: usize) -> u8 {
        let def = Self::default();
        match idx {
            0 => def.blur_px,
            1 => def.padding_px,
            2 => def.roundness_px,
            3 => def.serverlist_pct,
            4 => def.left_pct,
            5 => def.middle_pct,
            6 => def.right_pct,
            7 => def.overlay_pct,
            8 => def.bg_brightness_pct,
            9 => def.tint_alpha_pct,
            10 => def.msg_alpha_pct,
            11 => def.composer_alpha_pct,
            12 => def.user_panel_pct,
            13 => def.border_alpha_pct,
            14 => def.msg_spacing_px,
            15 => def.avatar_round_pct,
            16 => def.card_alpha_pct,
            17 => def.header_alpha_pct,
            18 => def.hover_alpha_pct,
            19 => def.bg_contrast_pct,
            20 => def.bg_saturation_pct,
            21 => def.divider_alpha_pct,
            _ => 0,
        }
    }

    pub fn clear_edited(&mut self, idx: usize) {
        self.edited_mask &= !Self::mask_for(idx);
    }

    pub fn is_edited(&self, idx: usize) -> bool {
        let bit = Self::mask_for(idx);
        bit != 0 && (self.edited_mask & bit) != 0
    }
}

pub(super) static THEME_STUDIO_DRAFT: Mutex<StudioDraft> = Mutex::new(StudioDraft {
    blur_px: 6,
    blur_mode: 0,
    padding_px: 12,
    roundness_px: 10,
    serverlist_pct: 80,
    left_pct: 70,
    middle_pct: 50,
    right_pct: 0,
    overlay_pct: 75,
    bg_brightness_pct: 100,
    tint_alpha_pct: 20,
    msg_alpha_pct: 18,
    composer_alpha_pct: 65,
    user_panel_pct: 100,
    border_alpha_pct: 16,
    msg_spacing_px: 7,
    avatar_round_pct: 50,
    card_alpha_pct: 35,
    header_alpha_pct: 0,
    hover_alpha_pct: 10,
    bg_contrast_pct: 100,
    bg_saturation_pct: 100,
    divider_alpha_pct: 8,
    accent_rgba: 0x5865_f2ff,
    tint_rgba: 0x5865_f2ff,
    panel_rgba: None,
    video_loop_mode: 0,
    video_speed_pct: 100,
    video_paused: false,
    video_mirror: false,
    video_grayscale: false,
    video_vignette_pct: 0,
    video_fps_limit: 30,
    video_quality: 3,
    edited_mask: 0,
    panel_overrides: [pv_core::config::PanelObjectOverride {
        bg_rgba: None,
        opacity_pct: None,
        border_rgba: None,
        border_alpha_pct: None,
        accent_rgba: None,
        accent_alpha_pct: None,
        text_rgba: None,
        text_alpha_pct: None,
    }; pv_core::config::STUDIO_OBJECT_COUNT],
});
pub(super) static THEME_STUDIO_MEDIA: Mutex<Option<String>> = Mutex::new(None);

// ---------------------------------------------------------------------------
// Studio project state. Users must explicitly create a project before editing
// or uploading media, choosing one of:
//   - Original Discord (neutral baseline, CSS emits only edited properties)
//   - Blank/raw CSS editing
//   - Copy an installed `.theme.css` to edit; packaged `.pvtheme` files are
//     read-only until explicitly unpacked into a project.
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum StudioProjectSource {
    Original,
    Css,
    Installed,
}

impl StudioProjectSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Css => "css",
            Self::Installed => "installed",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "original" => Some(Self::Original),
            "css" => Some(Self::Css),
            "installed" => Some(Self::Installed),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Original => crate::embedded::i18n::tr_studio_source_original(),
            Self::Css => crate::embedded::i18n::tr_studio_source_css(),
            Self::Installed => crate::embedded::i18n::tr_studio_source_installed(),
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct StudioProjectMeta {
    pub id: String,
    pub name: String,
    pub source: String,
    pub updated_ms: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum StudioProjectEditBlock {
    InvalidId,
    MissingFolder,
    UnsupportedSource,
    PackagedTheme,
    Unavailable,
}

impl StudioProjectEditBlock {
    pub fn message(self) -> &'static str {
        match self {
            Self::InvalidId => crate::embedded::i18n::tr_studio_project_non_editable_invalid_id(),
            Self::MissingFolder => {
                crate::embedded::i18n::tr_studio_project_non_editable_missing_folder()
            }
            Self::UnsupportedSource => {
                crate::embedded::i18n::tr_studio_project_non_editable_invalid_source()
            }
            Self::PackagedTheme => {
                crate::embedded::i18n::tr_studio_project_non_editable_packaged()
            }
            Self::Unavailable => crate::embedded::i18n::tr_studio_project_non_editable_unavailable(),
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct StudioNonEditableProject {
    pub meta: StudioProjectMeta,
    pub reason: StudioProjectEditBlock,
    pub deletable: bool,
    pub unpack_pack: Option<std::path::PathBuf>,
}

static STUDIO_PROJECT_SOURCE: Mutex<Option<StudioProjectSource>> = Mutex::new(None);
static STUDIO_PROJECT_PERSISTED: Mutex<Option<StudioProjectSource>> = Mutex::new(None);
static STUDIO_ACTIVE_PROJECT_ID: Mutex<Option<String>> = Mutex::new(None);
static STUDIO_ACTIVE_PROJECT_NAME: Mutex<String> = Mutex::new(String::new());
static STUDIO_NON_EDITABLE_PROJECT: Mutex<Option<StudioNonEditableProject>> = Mutex::new(None);

pub(super) fn studio_projects_root() -> std::path::PathBuf {
    themes_dir().join("studio-projects")
}

fn studio_active_ptr_path() -> std::path::PathBuf {
    studio_projects_root().join(".active-project")
}

pub(super) fn studio_workspace_dir() -> std::path::PathBuf {
    if let Ok(g) = STUDIO_ACTIVE_PROJECT_ID.lock() {
        if let Some(id) = g.as_ref() {
            if !id.is_empty() {
                return studio_projects_root().join(id);
            }
        }
    }
    themes_dir().join("custom-workspace")
}

fn studio_project_marker_path() -> std::path::PathBuf {
    studio_workspace_dir().join(".pv-studio-project")
}

fn studio_draft_path() -> std::path::PathBuf {
    studio_workspace_dir().join(".pv-studio-draft.json")
}

fn studio_meta_path(dir: &std::path::Path) -> std::path::PathBuf {
    dir.join(".pv-project.json")
}

pub(super) fn studio_active_project_name() -> String {
    STUDIO_ACTIVE_PROJECT_NAME
        .lock()
        .map(|s| s.clone())
        .unwrap_or_default()
}

pub(super) fn studio_active_project_id() -> Option<String> {
    STUDIO_ACTIVE_PROJECT_ID
        .lock()
        .ok()
        .and_then(|g| g.clone())
}

fn studio_project_meta_at(dir: &std::path::Path, id: &str) -> StudioProjectMeta {
    let parsed = std::fs::read_to_string(studio_meta_path(dir))
        .ok()
        .and_then(|raw| serde_json::from_str::<StudioProjectMeta>(&raw).ok());
    let mut meta = parsed.unwrap_or_else(|| StudioProjectMeta {
        id: id.to_string(),
        name: id.to_string(),
        source: String::new(),
        updated_ms: 0,
    });
    // Always bind the project to its real directory name. Corrupt or missing
    // metadata is still shown so the UI can present it as non-editable.
    meta.id = id.to_string();
    if meta.name.trim().is_empty() {
        meta.name = meta.id.clone();
    }
    meta
}

pub(super) fn studio_list_projects() -> Vec<StudioProjectMeta> {
    let root = studio_projects_root();
    let Ok(rd) = std::fs::read_dir(&root) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for ent in rd.flatten() {
        let path = ent.path();
        if !path.is_dir() {
            continue;
        }
        let dir_name = ent.file_name().to_string_lossy().to_string();
        if dir_name.starts_with('.') || dir_name.is_empty() {
            continue;
        }
        out.push(studio_project_meta_at(&path, &dir_name));
    }
    out.sort_by(|a, b| b.updated_ms.cmp(&a.updated_ms).then_with(|| a.name.cmp(&b.name)));
    out
}

fn is_safe_studio_project_id(id: &str) -> bool {
    let trimmed = id.trim();
    !trimmed.is_empty()
        && id == trimmed
        && trimmed != "."
        && trimmed != ".."
        && !trimmed.contains(['/', '\\', ':', '\0'])
}

fn studio_project_editability_in(
    root: &std::path::Path,
    meta: &StudioProjectMeta,
) -> Result<StudioProjectSource, StudioProjectEditBlock> {
    if !is_safe_studio_project_id(&meta.id) {
        return Err(StudioProjectEditBlock::InvalidId);
    }
    if !root.join(&meta.id).is_dir() {
        return Err(StudioProjectEditBlock::MissingFolder);
    }
    StudioProjectSource::parse(&meta.source).ok_or(StudioProjectEditBlock::UnsupportedSource)
}

pub(super) fn studio_project_editability(
    meta: &StudioProjectMeta,
) -> Result<StudioProjectSource, StudioProjectEditBlock> {
    studio_project_editability_in(&studio_projects_root(), meta)
}

pub(super) fn studio_non_editable_project() -> Option<StudioNonEditableProject> {
    STUDIO_NON_EDITABLE_PROJECT
        .lock()
        .ok()
        .and_then(|g| g.clone())
}

fn studio_present_non_editable(view: StudioNonEditableProject) {
    STUDIO_RENAME_FOCUSED.store(false, Ordering::Release);
    STUDIO_PROJECT_PICKER_OPEN.store(false, Ordering::Release);
    STUDIO_PROJECT_SWITCHER_OPEN.store(false, Ordering::Release);
    if let Ok(mut g) = STUDIO_NON_EDITABLE_PROJECT.lock() {
        *g = Some(view);
    }
}

pub(super) fn studio_show_non_editable_project(
    meta: &StudioProjectMeta,
    reason: StudioProjectEditBlock,
) {
    studio_present_non_editable(StudioNonEditableProject {
        meta: meta.clone(),
        reason,
        deletable: true,
        unpack_pack: None,
    });
}

pub(super) fn studio_show_non_editable_pack(path: &std::path::Path) {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("theme.pvtheme")
        .to_string();
    let meta = StudioProjectMeta {
        id: name.clone(),
        name,
        source: "pvtheme".to_string(),
        updated_ms: 0,
    };
    studio_present_non_editable(StudioNonEditableProject {
        meta,
        reason: StudioProjectEditBlock::PackagedTheme,
        deletable: false,
        unpack_pack: Some(path.to_path_buf()),
    });
}

pub(super) fn studio_clear_non_editable_project() {
    if let Ok(mut g) = STUDIO_NON_EDITABLE_PROJECT.lock() {
        *g = None;
    }
}

fn studio_next_default_name() -> String {
    let existing: std::collections::HashSet<String> = studio_list_projects()
        .into_iter()
        .map(|m| m.name)
        .collect();
    let prefix = crate::embedded::i18n::tr_studio_default_project_prefix();
    let mut n = 1usize;
    loop {
        let cand = format!("{prefix}{n}");
        if !existing.contains(&cand) {
            return cand;
        }
        n += 1;
    }
}

fn studio_project_persisted_source() -> Option<StudioProjectSource> {
    if let Ok(g) = STUDIO_PROJECT_PERSISTED.lock() {
        if let Some(src) = *g {
            return Some(src);
        }
    }
    if let Ok(active_id) = std::fs::read_to_string(studio_active_ptr_path()) {
        let id = active_id.trim().to_string();
        if !is_safe_studio_project_id(&id) {
            let mut meta = StudioProjectMeta {
                id,
                name: String::new(),
                source: String::new(),
                updated_ms: 0,
            };
            if meta.id.is_empty() {
                meta.name = crate::embedded::i18n::tr_studio_project_non_editable_title()
                    .to_string();
            }
            let _ = std::fs::remove_file(studio_active_ptr_path());
            studio_show_non_editable_project(&meta, StudioProjectEditBlock::InvalidId);
            return None;
        }
        let dir = studio_projects_root().join(&id);
        if !dir.is_dir() {
            let meta = StudioProjectMeta {
                id: id.clone(),
                name: id,
                source: String::new(),
                updated_ms: 0,
            };
            let _ = std::fs::remove_file(studio_active_ptr_path());
            studio_show_non_editable_project(&meta, StudioProjectEditBlock::MissingFolder);
            return None;
        }
        let meta = studio_project_meta_at(&dir, &id);
        if let Some(src) = StudioProjectSource::parse(&meta.source) {
            if let Ok(mut gid) = STUDIO_ACTIVE_PROJECT_ID.lock() {
                *gid = Some(id);
            }
            if let Ok(mut gname) = STUDIO_ACTIVE_PROJECT_NAME.lock() {
                *gname = meta.name;
            }
            studio_project_load_draft(src);
            if let Ok(mut g) = STUDIO_PROJECT_PERSISTED.lock() {
                *g = Some(src);
            }
            return Some(src);
        }
        // The persisted active project is not editable. Clear the stale
        // pointer and show the read-only non-editable view instead of
        // silently falling back to another project.
        let _ = std::fs::remove_file(studio_active_ptr_path());
        studio_show_non_editable_project(&meta, StudioProjectEditBlock::UnsupportedSource);
        return None;
    }
    let raw = std::fs::read_to_string(studio_project_marker_path()).ok()?;
    let src = StudioProjectSource::parse(&raw)?;
    studio_project_load_draft(src);
    if let Ok(mut g) = STUDIO_PROJECT_PERSISTED.lock() {
        *g = Some(src);
    }
    Some(src)
}

pub(super) fn studio_project_source() -> Option<StudioProjectSource> {
    if let Ok(g) = STUDIO_PROJECT_SOURCE.lock() {
        if let Some(src) = *g {
            return Some(src);
        }
    }
    studio_project_persisted_source()
}

/// Creates a new named project in its own dedicated folder under `studio-projects/`
/// (auto-named e.g. `未命名的專案1`), resets the draft, and sets it active.
pub(super) fn studio_project_set_source(source: StudioProjectSource) -> Result<(), String> {
    let root = studio_projects_root();
    std::fs::create_dir_all(&root).map_err(|e| format!("failed to create {}: {e}", root.display()))?;
    let id = format!("proj-{}", now_epoch_ms());
    let name = studio_next_default_name();
    let ws = root.join(&id);
    std::fs::create_dir_all(&ws).map_err(|e| format!("failed to create {}: {e}", ws.display()))?;
    let meta = StudioProjectMeta {
        id: id.clone(),
        name: name.clone(),
        source: source.as_str().to_string(),
        updated_ms: now_epoch_ms(),
    };
    if let Ok(meta_json) = serde_json::to_string_pretty(&meta) {
        let _ = std::fs::write(studio_meta_path(&ws), meta_json);
    }
    let _ = std::fs::write(studio_active_ptr_path(), &id);
    if let Ok(mut gid) = STUDIO_ACTIVE_PROJECT_ID.lock() {
        *gid = Some(id);
    }
    if let Ok(mut gname) = STUDIO_ACTIVE_PROJECT_NAME.lock() {
        *gname = name;
    }
    std::fs::write(studio_project_marker_path(), source.as_str())
        .map_err(|e| format!("failed to write project marker: {e}"))?;
    if let Ok(mut g) = STUDIO_PROJECT_SOURCE.lock() {
        *g = Some(source);
    }
    if let Ok(mut g) = STUDIO_PROJECT_PERSISTED.lock() {
        *g = Some(source);
    }
    if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
        *d = StudioDraft::default();
    }
    if let Ok(mut m) = THEME_STUDIO_MEDIA.lock() {
        *m = None;
    }
    STUDIO_DIRTY.store(false, Ordering::Release);
    STUDIO_PROJECT_PICKER_OPEN.store(false, Ordering::Release);
    STUDIO_PROJECT_SWITCHER_OPEN.store(false, Ordering::Release);
    studio_clear_non_editable_project();
    studio_project_save_draft();
    Ok(())
}

pub(super) fn studio_project_switch(id: &str) -> Result<StudioProjectSource, String> {
    if !is_safe_studio_project_id(id) {
        return Err("invalid project id".to_string());
    }
    let dir = studio_projects_root().join(id);
    if !dir.is_dir() {
        return Err("project folder not found".to_string());
    }
    let meta = studio_project_meta_at(&dir, id);
    let src = StudioProjectSource::parse(&meta.source)
        .ok_or_else(|| "invalid project source".to_string())?;
    let _ = std::fs::write(studio_active_ptr_path(), id);
    if let Ok(mut gid) = STUDIO_ACTIVE_PROJECT_ID.lock() {
        *gid = Some(id.to_string());
    }
    if let Ok(mut gname) = STUDIO_ACTIVE_PROJECT_NAME.lock() {
        *gname = meta.name;
    }
    if let Ok(mut g) = STUDIO_PROJECT_SOURCE.lock() {
        *g = Some(src);
    }
    if let Ok(mut g) = STUDIO_PROJECT_PERSISTED.lock() {
        *g = Some(src);
    }
    if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
        *d = StudioDraft::default();
    }
    if let Ok(mut m) = THEME_STUDIO_MEDIA.lock() {
        *m = None;
    }
    studio_project_load_draft(src);
    STUDIO_DIRTY.store(false, Ordering::Release);
    STUDIO_PROJECT_PICKER_OPEN.store(false, Ordering::Release);
    STUDIO_PROJECT_SWITCHER_OPEN.store(false, Ordering::Release);
    studio_clear_non_editable_project();
    Ok(src)
}

pub(super) fn studio_project_rename_active(new_name: &str) -> bool {
    let trimmed = new_name.trim();
    if trimmed.is_empty() {
        return false;
    }
    let Some(id) = studio_active_project_id() else {
        return false;
    };
    let dir = studio_projects_root().join(&id);
    if let Ok(raw) = std::fs::read_to_string(studio_meta_path(&dir)) {
        if let Ok(mut meta) = serde_json::from_str::<StudioProjectMeta>(&raw) {
            meta.name = trimmed.to_string();
            meta.updated_ms = now_epoch_ms();
            if let Ok(json) = serde_json::to_string_pretty(&meta) {
                let _ = std::fs::write(studio_meta_path(&dir), json);
            }
        }
    }
    if let Ok(mut gname) = STUDIO_ACTIVE_PROJECT_NAME.lock() {
        *gname = trimmed.to_string();
    }
    true
}

pub(super) fn studio_project_delete(id: &str) {
    if is_safe_studio_project_id(id) {
        let dir = studio_projects_root().join(id);
        if dir.is_dir() {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
    if studio_active_project_id().as_deref() == Some(id) {
        studio_project_clear_source();
    }
    if studio_non_editable_project()
        .is_some_and(|view| view.meta.id == id)
    {
        studio_clear_non_editable_project();
    }
}

pub(super) fn studio_project_clear_source() {
    STUDIO_DIRTY.store(false, Ordering::Release);
    STUDIO_RENAME_FOCUSED.store(false, Ordering::Release);
    STUDIO_PROJECT_PICKER_OPEN.store(false, Ordering::Release);
    STUDIO_PROJECT_SWITCHER_OPEN.store(false, Ordering::Release);
    studio_clear_non_editable_project();
    let _ = std::fs::remove_file(studio_active_ptr_path());
    let _ = std::fs::remove_file(studio_project_marker_path());
    if let Ok(mut gid) = STUDIO_ACTIVE_PROJECT_ID.lock() {
        *gid = None;
    }
    if let Ok(mut gname) = STUDIO_ACTIVE_PROJECT_NAME.lock() {
        gname.clear();
    }
    if let Ok(mut g) = STUDIO_PROJECT_SOURCE.lock() {
        *g = None;
    }
    if let Ok(mut g) = STUDIO_PROJECT_PERSISTED.lock() {
        *g = None;
    }
    if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
        *d = StudioDraft::default();
    }
    if let Ok(mut m) = THEME_STUDIO_MEDIA.lock() {
        *m = None;
    }
}

pub(crate) fn studio_close_on_external_css() {
    if studio_project_source().is_some() {
        STUDIO_LIVE_APPLY_DUE_MS.store(0, Ordering::Release);
        studio_project_save_draft();
        studio_project_clear_source();
    }
    studio_clear_non_editable_project();
}

pub(super) fn studio_project_save_draft() {
    let draft = THEME_STUDIO_DRAFT.lock().map(|d| *d).unwrap_or_default();
    let ws = studio_workspace_dir();
    if ws.is_dir() {
        if let Ok(json) = serde_json::to_string_pretty(&draft) {
            let _ = std::fs::write(studio_draft_path(), json);
        }
    }
}

pub(super) fn studio_project_load_draft(source: StudioProjectSource) {
    if source == StudioProjectSource::Original || source == StudioProjectSource::Css || source == StudioProjectSource::Installed {
        if let Ok(raw) = std::fs::read_to_string(studio_draft_path()) {
            if let Ok(d) = serde_json::from_str::<StudioDraft>(&raw) {
                if let Ok(mut g) = THEME_STUDIO_DRAFT.lock() {
                    *g = d;
                }
            }
        }
    }
}

fn now_epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub(super) fn schedule_studio_live_apply() {
    STUDIO_DIRTY.store(true, Ordering::Release);
    STUDIO_LIVE_APPLY_DUE_MS.store(now_epoch_ms().saturating_add(75), Ordering::Release);
    if !STUDIO_APPLY_TIMER_PENDING.swap(true, Ordering::AcqRel) {
        std::thread::spawn(|| {
            // Sleep >180ms so `post_ui_redraw_from_worker()` does not suppress
            // this wakeup under its active-input quiet window.
            std::thread::sleep(std::time::Duration::from_millis(210));
            STUDIO_APPLY_TIMER_PENDING.store(false, Ordering::Release);
            // NEVER call `gpui::notify_redraw()` from a background thread: GPUI `App`
            // is not thread-safe and `RefCell` borrow collisions panic with 0x65.
            // Wake the UI thread via `request_redraw_from_worker()` instead.
            super::gpui::request_redraw_from_worker();
        });
    }
}

/// True when a Studio live apply is due and must rebuild the GPUI scene.
pub(crate) fn studio_live_apply_pending() -> bool {
    let due = STUDIO_LIVE_APPLY_DUE_MS.load(Ordering::Acquire);
    due != 0 && now_epoch_ms() >= due
}

pub(crate) fn flush_due_studio_live_apply() {
    let due = STUDIO_LIVE_APPLY_DUE_MS.load(Ordering::Acquire);
    if due != 0 && now_epoch_ms() >= due {
        if STUDIO_LIVE_APPLY_DUE_MS
            .compare_exchange(due, 0, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            studio_project_save_draft();
            click_dispatch::apply_studio_draft_live();
        }
    }
}

pub(super) fn flush_studio_live_apply_now() {
    STUDIO_LIVE_APPLY_DUE_MS.store(0, Ordering::Release);
    studio_project_save_draft();
    click_dispatch::apply_studio_draft_live();
}

pub(crate) fn studio_close_save() {
    STUDIO_LIVE_APPLY_DUE_MS.store(0, Ordering::Release);
    studio_project_save_draft();
    click_dispatch::apply_studio_draft_live();
    studio_project_clear_source();
    set_status(crate::embedded::i18n::tr_studio_project_saved());
    super::gpui::notify_redraw();
}

pub(crate) fn studio_close_discard() {
    STUDIO_LIVE_APPLY_DUE_MS.store(0, Ordering::Release);
    studio_project_clear_source();
    set_status(crate::embedded::i18n::tr_studio_project_closed());
    super::gpui::notify_redraw();
}

pub(super) const STUDIO_CSS_BEGIN: &str = "/* pv-studio-begin */";
pub(super) const STUDIO_CSS_END: &str = "/* pv-studio-end */";

/// Replaces only the managed `pv-studio` block inside `theme.css`, preserving
/// any user-authored or imported theme CSS outside it.
pub(super) fn write_studio_css_block(ws: &std::path::Path, block: &str) {
    let css_path = ws.join("theme.css");
    let existing = std::fs::read_to_string(&css_path).unwrap_or_default();
    let mut base = existing;
    if let Some(start) = base.find(STUDIO_CSS_BEGIN) {
        if let Some(rel_end) = base[start..].find(STUDIO_CSS_END) {
            let end = start + rel_end + STUDIO_CSS_END.len();
            base.replace_range(start..end, "");
        }
    }
    let trimmed = base.trim_end();
    let mut out = String::new();
    if !trimmed.is_empty() {
        out.push_str(trimmed);
        out.push_str("\n\n");
    }
    let block_trimmed = block.trim();
    if !block_trimmed.is_empty() {
        out.push_str(STUDIO_CSS_BEGIN);
        out.push_str("\n");
        out.push_str(block_trimmed);
        out.push_str("\n");
        out.push_str(STUDIO_CSS_END);
        out.push_str("\n");
    }
    let _ = std::fs::write(css_path, out);
}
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
use win32_input::{
    current_focused_plugin_str_idx, current_mcp_scope_input, ensure_search_wndproc_installed,
    post_ui_redraw_from_worker, post_video_frame_redraw_from_worker, start_anim_timer_on_ui_thread,
    unfocus_text_inputs,
};

/// Resets transient page/sub-view state whenever the user navigates in the
/// Settings sidebar (including re-clicking the already-active page).
pub(super) fn reset_view_state() {
    unfocus_text_inputs();
    PLUGINS_SUBVIEW.store(0, Ordering::Release);
    VENCORD_SUBVIEW.store(0, Ordering::Release);
    FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
    TAG_DROPDOWN_OPEN.store(false, Ordering::Release);
    PLUGINS_LIST_EXPANDED.store(false, Ordering::Release);
    PLUGINS_SHOW_SCROLLBAR.store(false, Ordering::Release);
    PLUGINS_SCROLL_SEGMENT.store(0, Ordering::Release);
    PLUGINS_SCROLL_RATIO_MILLI.store(0, Ordering::Release);
    PLUGINS_SB_DRAGGING.store(false, Ordering::Release);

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
    let loc_name = pv_plugins::i18n::plugin_name(meta.id, meta.name);
    let loc_desc = pv_plugins::i18n::plugin_desc(meta.id, meta.description);
    meta.name.to_lowercase().contains(query_lower)
        || loc_name.to_lowercase().contains(query_lower)
        || meta.id.to_lowercase().contains(query_lower)
        || meta.description.to_lowercase().contains(query_lower)
        || loc_desc.to_lowercase().contains(query_lower)
}

pub fn ensure_handlers_registered() {
    if !HANDLERS_INIT.swap(true, Ordering::AcqRel) {
        if let Ok(h) = host_state().lock() {
            SHOW_PLUGIN_TAGS.store(h.config.show_plugin_tags, Ordering::Release);
            SHOW_VERIFIED_BADGES.store(h.config.show_verified_badges, Ordering::Release);
        }
        register_handlers(handle_click, handle_switch);
        register_anim_pump_start(start_anim_timer_on_ui_thread);
        register_ui_redraw_poster(post_ui_redraw_from_worker);
        crate::embedded::gpui::register_video_frame_redraw_poster(
            post_video_frame_redraw_from_worker,
        );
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
            set_status(crate::embedded::i18n::tr_mcp_listening(port));
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_listening_http(port));
        }
        Err(e) => {
            if let Ok(mut s) = super::mcp::mcp_state().lock() {
                s.last_error = Some(e.clone());
            }
            set_status(crate::embedded::i18n::tr_mcp_start_failed(&e));
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_start_failed(&e));
        }
    }
}

fn open_mcp_risk_warning_modal() {
    use pv_core::{open_modal, ModalAction, ModalActionVariant, ModalDef};
    use std::sync::Arc;

    use crate::embedded::i18n;
    super::modal::reset_checkbox_state();
    open_modal(
        ModalDef {
            id: "mcp_enable_risk_warning".to_string(),
            title: i18n::tr_mcp_risk_title().to_string(),
            content: i18n::tr_mcp_risk_body().to_string(),
            actions: vec![
                ModalAction {
                    id: "cancel".to_string(),
                    label: i18n::tr_cancel().to_string(),
                    variant: ModalActionVariant::Secondary,
                },
                ModalAction {
                    id: "confirm".to_string(),
                    label: i18n::tr_mcp_risk_confirm().to_string(),
                    variant: ModalActionVariant::Critical,
                },
            ],
            checkbox_label: Some(i18n::tr_mcp_risk_checkbox().to_string()),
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

// Dynamic theme palette re-exports following Discord's active ManaTheme
// (Dark, Light, Midnight, Darker, and Nitro client themes).
pub(crate) use super::widgets::tokens::{
    bg_accent, bg_card, bg_card_alt, bg_danger, bg_info_green, bg_input, bg_modal, bg_pill,
    bg_scrim, bg_special, bg_surface, bg_success, bg_warn, bg_warn_btn, border_info_green,
    border_special, border_subtle, border_warn, text_favorite, text_muted,
    text_on_special, text_primary,
};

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
        VencordPage::Themes => children.push(build_themes_tab(b, 0)),
        VencordPage::ThemeStudio => children.push(build_themes_tab(b, 2)),
        VencordPage::ThemeQuickCss => children.push(build_themes_tab(b, 3)),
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
    root_st.background = Some(bg_surface());
    root_st.scroll_y = true;
    root_st.clip = true;
    let is_plugins_grid =
        page == VencordPage::Plugins && current_plugins_subview() == PluginsSubView::Grid;
    // Always keep the settings page scroll box stable (same ID) when scrolling
    // inside Plugins unless an explicit scroll-to-top nonce was bumped.
    let scroll_id = if is_plugins_grid {
        match PLUGINS_SCROLL_TOP_NONCE.load(Ordering::Acquire) % 4 {
            0 => "pv_settings_page_scroll_0",
            1 => "pv_settings_page_scroll_1",
            2 => "pv_settings_page_scroll_2",
            _ => "pv_settings_page_scroll_3",
        }
    } else {
        "pv_settings_page_scroll"
    };
    let page_content = b.div_scroll_box(scroll_id, &root_st, vec![page_inner]);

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

    if is_plugins_grid {
        ensure_search_wndproc_installed();
    }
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

unsafe fn build_themes_tab(b: &Builders, subtab: u8) -> AnySlot {
    themes::build_themes_tab(b, subtab)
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
    build_colored_card(b, title, body, bg_card(), border_subtle(), extra)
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
    build_styled_button(b, label, key, elem_id, bg_accent())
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
    fn studio_project_editability_detects_non_editable_projects() {
        let root = std::env::temp_dir().join(format!(
            "pv-studio-editability-{}-{}",
            std::process::id(),
            now_epoch_ms()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("proj-ok")).unwrap();
        std::fs::create_dir_all(root.join("proj-bad-source")).unwrap();

        let ok = StudioProjectMeta {
            id: "proj-ok".to_string(),
            name: "OK".to_string(),
            source: "original".to_string(),
            updated_ms: 1,
        };
        assert_eq!(
            studio_project_editability_in(&root, &ok).unwrap(),
            StudioProjectSource::Original
        );

        let bad_source = StudioProjectMeta {
            id: "proj-bad-source".to_string(),
            name: "Bad Source".to_string(),
            source: "external-locked".to_string(),
            updated_ms: 2,
        };
        assert_eq!(
            studio_project_editability_in(&root, &bad_source),
            Err(StudioProjectEditBlock::UnsupportedSource)
        );

        let missing = StudioProjectMeta {
            id: "proj-missing".to_string(),
            name: "Missing".to_string(),
            source: "original".to_string(),
            updated_ms: 3,
        };
        assert_eq!(
            studio_project_editability_in(&root, &missing),
            Err(StudioProjectEditBlock::MissingFolder)
        );

        for bad_id in ["", "../escape", "sub/dir", "proj\\escape", "..", " proj-ok"] {
            let invalid = StudioProjectMeta {
                id: bad_id.to_string(),
                name: "Invalid".to_string(),
                source: "original".to_string(),
                updated_ms: 4,
            };
            assert_eq!(
                studio_project_editability_in(&root, &invalid),
                Err(StudioProjectEditBlock::InvalidId),
                "id={bad_id:?}"
            );
        }

        std::fs::create_dir_all(root.join("proj-corrupt")).unwrap();
        std::fs::write(studio_meta_path(&root.join("proj-corrupt")), "{not-json").unwrap();
        let corrupt = studio_project_meta_at(&root.join("proj-corrupt"), "proj-corrupt");
        assert_eq!(corrupt.id, "proj-corrupt");
        assert_eq!(corrupt.name, "proj-corrupt");
        assert!(corrupt.source.is_empty());
        assert_eq!(
            studio_project_editability_in(&root, &corrupt),
            Err(StudioProjectEditBlock::UnsupportedSource)
        );

        std::fs::create_dir_all(root.join("proj-mismatch")).unwrap();
        std::fs::write(
            studio_meta_path(&root.join("proj-mismatch")),
            r#"{"id":"other-folder","name":"Mismatch","source":"original","updated_ms":5}"#,
        )
        .unwrap();
        let mismatch = studio_project_meta_at(&root.join("proj-mismatch"), "proj-mismatch");
        assert_eq!(mismatch.id, "proj-mismatch");
        assert_eq!(
            studio_project_editability_in(&root, &mismatch).unwrap(),
            StudioProjectSource::Original
        );

        let _ = std::fs::remove_dir_all(&root);
    }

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
