//! Settings page builders for the 7 Vencord embedded GPUI tabs.
//!
//! Mirrors upstream Vencord (`../Vencord/src/plugins/_core/settings.tsx` and
//! `../Vencord/src/components/settings/tabs/`, GPL-3.0-or-later), wired to
//! `pv-core` and `pv-plugins` (`host_state()`, `plugin_chain()`,
//! `save_config_to_env()`, `mark_theme_dirty()`).

use super::gpui::{notify_redraw, register_handlers, AnySlot, Builders, SharedString};
use super::selection::{VencordPage, SELECTION};
use super::style::{Hsla, Length, Style, ALIGN_CENTER};
use crate::{host_state, mark_theme_dirty, plugin_chain, save_config_to_env};
use pv_core::SettingValue;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::Mutex;

// Callback key spaces (disjoint, <= MAX_CALLBACKS = 4096 total).
const KEY_TAB_BASE: u64 = 100; // + 1..=7
const KEY_QUICK_LOG: u64 = 200;
const KEY_QUICK_WIN32_UI: u64 = 201;
const KEY_QUICK_ANALYTICS: u64 = 202;
const KEY_QUICK_BADGE_TRACK: u64 = 203;
const KEY_FILTER_ALL: u64 = 210;
const KEY_FILTER_ENABLED: u64 = 211;
const KEY_FILTER_DISABLED: u64 = 212;
const KEY_CLEAR_THEME: u64 = 220;
const KEY_THEME_TAB_LOCAL: u64 = 221;
const KEY_THEME_TAB_ONLINE: u64 = 222;
const KEY_THEME_PRESET_BASE: u64 = 300; // + idx
const KEY_PLUGIN_TOGGLE_BASE: u64 = 1000; // + plugin index
const KEY_PLUGIN_SELECT_BASE: u64 = 2000; // + plugin index
const KEY_SETTING_TOGGLE_BASE: u64 = 3000; // + setting idx for selected plugin

const THEME_PRESETS: [&str; 4] = ["Default (None)", "Dark", "Light", "Midnight"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum PluginFilter {
    All,
    Enabled,
    Disabled,
}

static HANDLERS_INIT: AtomicBool = AtomicBool::new(false);
static PLUGIN_FILTER: AtomicU8 = AtomicU8::new(0);
static THEME_SUBTAB: AtomicU8 = AtomicU8::new(0); // 0 = Local, 1 = Online
static SELECTED_PLUGIN: Mutex<Option<usize>> = Mutex::new(None);
static LAST_ACTION_STATUS: Mutex<Option<String>> = Mutex::new(None);

pub fn ensure_handlers_registered() {
    if !HANDLERS_INIT.swap(true, Ordering::AcqRel) {
        register_handlers(handle_click, handle_switch);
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
        _ => PluginFilter::All,
    }
}

fn handle_click(key: u64) {
    match key {
        k if (KEY_TAB_BASE + 1..=KEY_TAB_BASE + 7).contains(&k) => {
            if let Some(page) = VencordPage::of_number((k - KEY_TAB_BASE) as u8) {
                SELECTION.select(Some(page));
                notify_redraw();
            }
        }
        KEY_QUICK_WIN32_UI => {
            crate::ui::spawn_settings_ui_thread();
            set_status("Opened standalone Vencord Settings window (Ctrl+Shift+V).");
            notify_redraw();
        }
        KEY_QUICK_LOG => {
            set_status("Notification Log: check %LOCALAPPDATA%\\DiscordPhoenix\\pv-loader.log");
            notify_redraw();
        }
        KEY_FILTER_ALL => {
            PLUGIN_FILTER.store(0, Ordering::Release);
            notify_redraw();
        }
        KEY_FILTER_ENABLED => {
            PLUGIN_FILTER.store(1, Ordering::Release);
            notify_redraw();
        }
        KEY_FILTER_DISABLED => {
            PLUGIN_FILTER.store(2, Ordering::Release);
            notify_redraw();
        }
        KEY_THEME_TAB_LOCAL => {
            THEME_SUBTAB.store(0, Ordering::Release);
            notify_redraw();
        }
        KEY_THEME_TAB_ONLINE => {
            THEME_SUBTAB.store(1, Ordering::Release);
            notify_redraw();
        }
        KEY_CLEAR_THEME => {
            if let Ok(mut host) = host_state().lock() {
                host.config.theme.base_theme = None;
                host.config.theme.accent_hex = None;
                host.config.theme.colors.clear();
                host.config.theme.css = None;
                host.config.theme.css_file = None;
            }
            save_config_to_env();
            mark_theme_dirty();
            set_status("Cleared active theme overrides.");
            notify_redraw();
        }
        k if (KEY_THEME_PRESET_BASE..KEY_THEME_PRESET_BASE + 4).contains(&k) => {
            let idx = (k - KEY_THEME_PRESET_BASE) as usize;
            let preset = match idx {
                1 => Some("dark".to_string()),
                2 => Some("light".to_string()),
                3 => Some("midnight".to_string()),
                _ => None,
            };
            if let Ok(mut host) = host_state().lock() {
                host.config.theme.base_theme = preset;
            }
            save_config_to_env();
            mark_theme_dirty();
            set_status(format!("ManaTheme preset set to {}", THEME_PRESETS[idx]));
            notify_redraw();
        }
        k if (KEY_PLUGIN_SELECT_BASE..KEY_PLUGIN_SELECT_BASE + 512).contains(&k) => {
            let idx = (k - KEY_PLUGIN_SELECT_BASE) as usize;
            if let Ok(mut sel) = SELECTED_PLUGIN.lock() {
                *sel = if *sel == Some(idx) { None } else { Some(idx) };
            }
            notify_redraw();
        }
        _ => {}
    }
}

fn handle_switch(key: u64, on: bool) {
    if key == KEY_QUICK_ANALYTICS {
        if let Ok(mut host) = host_state().lock() {
            host.config
                .set_setting("NoTrack", "disableAnalytics", SettingValue::Bool(on));
        }
        save_config_to_env();
        notify_redraw();
        return;
    }
    if key == KEY_QUICK_BADGE_TRACK {
        if let Ok(mut host) = host_state().lock() {
            host.config
                .set_setting("NoTrack", "allowBadgeTracking", SettingValue::Bool(on));
        }
        save_config_to_env();
        notify_redraw();
        return;
    }
    if (KEY_PLUGIN_TOGGLE_BASE..KEY_PLUGIN_TOGGLE_BASE + 512).contains(&key) {
        let idx = (key - KEY_PLUGIN_TOGGLE_BASE) as usize;
        let plugins = plugin_chain().plugins();
        if let Some(plugin) = plugins.get(idx) {
            let name = plugin.meta().name.to_string();
            if let Ok(mut host) = host_state().lock() {
                host.config.set_enabled(&name, on);
            }
            save_config_to_env();
            set_status(format!(
                "{} {}",
                name,
                if on { "enabled" } else { "disabled" }
            ));
            notify_redraw();
        }
        return;
    }

    if (KEY_SETTING_TOGGLE_BASE..KEY_SETTING_TOGGLE_BASE + 128).contains(&key) {
        let s_idx = (key - KEY_SETTING_TOGGLE_BASE) as usize;
        let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
        if let Some(p_idx) = sel_idx {
            let plugins = plugin_chain().plugins();
            if let Some(plugin) = plugins.get(p_idx) {
                let meta = plugin.meta();
                if let Some(def) = meta.settings.get(s_idx) {
                    if let Ok(mut host) = host_state().lock() {
                        host.config
                            .set_setting(meta.name, def.key, SettingValue::Bool(on));
                    }
                    save_config_to_env();
                    notify_redraw();
                }
            }
        }
    }
}

// Color helpers (GPUI HSLA: h, s, l, a in 0.0..=1.0).
const BG_SURFACE: Hsla = Hsla { h: 0.64, s: 0.10, l: 0.14, a: 1.0 };
const BG_CARD: Hsla = Hsla { h: 0.64, s: 0.11, l: 0.18, a: 1.0 };
const BG_SPECIAL: Hsla = Hsla { h: 0.78, s: 0.22, l: 0.22, a: 1.0 };
const BORDER_SPECIAL: Hsla = Hsla { h: 0.78, s: 0.30, l: 0.42, a: 1.0 };
const BG_WARN: Hsla = Hsla { h: 0.11, s: 0.45, l: 0.18, a: 1.0 };
const BORDER_WARN: Hsla = Hsla { h: 0.11, s: 0.70, l: 0.45, a: 1.0 };
const BG_ACCENT: Hsla = Hsla { h: 0.65, s: 0.68, l: 0.56, a: 1.0 };
const BG_PILL: Hsla = Hsla { h: 0.64, s: 0.10, l: 0.24, a: 1.0 };
const BORDER_SUBTLE: Hsla = Hsla { h: 0.64, s: 0.12, l: 0.28, a: 1.0 };
const TEXT_PRIMARY: Hsla = Hsla { h: 0.0, s: 0.0, l: 0.96, a: 1.0 };
const TEXT_MUTED: Hsla = Hsla { h: 0.64, s: 0.08, l: 0.72, a: 1.0 };

pub unsafe fn build_page(b: &Builders, page: VencordPage) -> AnySlot {
    ensure_handlers_registered();

    let mut children = Vec::new();
    children.push(build_header(b, page));

    match page {
        VencordPage::Vencord => children.push(build_vencord_tab(b)),
        VencordPage::Plugins => children.push(build_plugins_tab(b)),
        VencordPage::Themes => children.push(build_themes_tab(b)),
        VencordPage::Updater => children.push(build_updater_tab(b)),
        VencordPage::Cloud => children.push(build_cloud_tab(b)),
        VencordPage::Backup => children.push(build_backup_tab(b)),
        VencordPage::PatchHelper => children.push(build_patch_helper_tab(b)),
    }

    if let Ok(g) = LAST_ACTION_STATUS.lock() {
        if let Some(ref msg) = *g {
            children.push(build_card(
                b,
                "Status",
                Some(SharedString::from_owned(msg.clone())),
                Vec::new(),
            ));
        }
    }

    let mut root_st = Style::column();
    root_st.gap = Some(12.0);
    root_st.padding = Some([20.0, 20.0, 24.0, 20.0]);
    root_st.width = Some(Length::Fraction(1.0));
    root_st.background = Some(BG_SURFACE);
    b.div_box(Some(true), Some(&root_st), None, children)
}

unsafe fn build_header(b: &Builders, active: VencordPage) -> AnySlot {
    let title = label_text(b, active.label(), 22.0, TEXT_PRIMARY);
    let subtitle = label_text(
        b,
        "PhoenixVencord — Native GPUI Settings (upstream Vencord design)",
        12.0,
        TEXT_MUTED,
    );

    let mut st = Style::column();
    st.gap = Some(6.0);
    b.div_box(Some(true), Some(&st), None, vec![title, subtitle])
}

unsafe fn build_vencord_tab(b: &Builders) -> AnySlot {
    let (enabled_count, total_count, theme_name, disable_analytics, allow_badge_tracking) =
        host_state()
            .lock()
            .map(|h| {
                let total = plugin_chain().plugins().len();
                let en = plugin_chain()
                    .plugins()
                    .iter()
                    .filter(|p| h.config.is_enabled(p.meta().name, p.meta().required))
                    .count();
                let th = h
                    .config
                    .theme
                    .base_theme
                    .clone()
                    .unwrap_or_else(|| "default".to_string());
                let da = h
                    .config
                    .plugins
                    .get("NoTrack")
                    .and_then(|p| p.settings.get("disableAnalytics"))
                    .and_then(|v| match v {
                        SettingValue::Bool(b) => Some(*b),
                        _ => None,
                    })
                    .unwrap_or(true);
                let bt = h
                    .config
                    .plugins
                    .get("NoTrack")
                    .and_then(|p| p.settings.get("allowBadgeTracking"))
                    .and_then(|v| match v {
                        SettingValue::Bool(b) => Some(*b),
                        _ => None,
                    })
                    .unwrap_or(true);
                (en, total, th, da, bt)
            })
            .unwrap_or((0, 0, "default".to_string(), true, true));

    // SpecialCard matching upstream Vencord's "Support the Project" banner.
    let support_card = build_colored_card(
        b,
        "Support the Project",
        Some(SharedString::of(
            "PhoenixVencord is an independent native Rust/GPUI port of Vencord (GPL-3.0-or-later). Upstream baseline: Vendicated/Vencord.",
        )),
        BG_SPECIAL,
        BORDER_SPECIAL,
        Vec::new(),
    );

    // Quick Actions section matching upstream Vencord's QuickActionCard grid.
    let quick_actions = build_card(
        b,
        "Quick Actions",
        Some(SharedString::from_owned(format!(
            "Built-in plugins: {enabled_count}/{total_count} enabled | ManaTheme preset: {theme_name}"
        ))),
        vec![
            build_styled_button(
                b,
                "Notification Log",
                KEY_QUICK_LOG,
                "pv_btn_log_info",
                BG_PILL,
            ),
            build_styled_button(
                b,
                "Edit QuickCSS (Win32)",
                KEY_QUICK_WIN32_UI,
                "pv_btn_quickcss",
                BG_PILL,
            ),
            build_styled_button(
                b,
                "Open Full Win32 Settings (Ctrl+Shift+V)",
                KEY_QUICK_WIN32_UI,
                "pv_btn_win32_ui",
                BG_ACCENT,
            ),
        ],
    );

    // Settings switches section matching upstream Vencord's Settings switches.
    let sw_analytics = b.switch_row(
        "pv_notrack_analytics",
        "Block Discord Analytics",
        Some("Disable Discord's tracking (analytics /science) requests."),
        disable_analytics,
        KEY_QUICK_ANALYTICS,
    );
    let sw_badge = b.switch_row(
        "pv_notrack_badge",
        "Allow Badge Tracking",
        Some("Still send events needed for badges (hours played / streamed)."),
        allow_badge_tracking,
        KEY_QUICK_BADGE_TRACK,
    );
    let settings_card = {
        let mut children = vec![
            label_text(b, "Settings", 15.0, TEXT_PRIMARY),
            label_text(
                b,
                "Hint: Changes are saved immediately to PV_CONFIG and applied to active hooks.",
                12.0,
                TEXT_MUTED,
            ),
            sw_analytics,
            sw_badge,
        ];
        let mut card_st = Style::column();
        card_st.gap = Some(8.0);
        card_st.padding = Some([14.0, 14.0, 14.0, 14.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(BG_CARD);
        card_st.border = Some((1.0, BORDER_SUBTLE));
        b.div_box(Some(true), Some(&card_st), None, children.drain(..).collect())
    };

    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(
        Some(true),
        Some(&col_st),
        None,
        vec![support_card, quick_actions, settings_card],
    )
}

unsafe fn build_plugins_tab(b: &Builders) -> AnySlot {
    let info_card = build_card(
        b,
        "Plugin Management",
        Some(SharedString::of(
            "Press Settings to configure a plugin's options. Toggle the switch to enable or disable it immediately.",
        )),
        Vec::new(),
    );

    let filter = current_filter();
    let filter_row = {
        let mut st = Style::row();
        st.gap = Some(8.0);
        let b_all = build_styled_button(
            b,
            "All",
            KEY_FILTER_ALL,
            "pv_filter_all",
            if filter == PluginFilter::All { BG_ACCENT } else { BG_PILL },
        );
        let b_en = build_styled_button(
            b,
            "Enabled",
            KEY_FILTER_ENABLED,
            "pv_filter_enabled",
            if filter == PluginFilter::Enabled { BG_ACCENT } else { BG_PILL },
        );
        let b_dis = build_styled_button(
            b,
            "Disabled",
            KEY_FILTER_DISABLED,
            "pv_filter_disabled",
            if filter == PluginFilter::Disabled { BG_ACCENT } else { BG_PILL },
        );
        b.div_box(Some(false), Some(&st), None, vec![b_all, b_en, b_dis])
    };

    let plugins = plugin_chain().plugins();
    let config_snap = host_state()
        .lock()
        .map(|h| h.config.clone())
        .unwrap_or_default();
    let selected_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);

    let mut rows = Vec::new();
    for (idx, plugin) in plugins.iter().enumerate() {
        let meta = plugin.meta();
        let enabled = config_snap.is_enabled(meta.name, meta.required);
        match filter {
            PluginFilter::Enabled if !enabled => continue,
            PluginFilter::Disabled if enabled => continue,
            _ => {}
        }

        let sw = b.switch_row(
            meta.name,
            meta.name,
            Some(meta.description),
            enabled,
            KEY_PLUGIN_TOGGLE_BASE + idx as u64,
        );

        let mut card_children = vec![sw];
        if !meta.settings.is_empty() {
            let btn_label = if selected_idx == Some(idx) {
                "Hide Settings"
            } else {
                "Settings"
            };
            let btn_bg = if selected_idx == Some(idx) {
                BG_ACCENT
            } else {
                BG_PILL
            };
            let mut btn_row_st = Style::row();
            btn_row_st.gap = Some(6.0);
            let btn = build_styled_button(
                b,
                btn_label,
                KEY_PLUGIN_SELECT_BASE + idx as u64,
                meta.name,
                btn_bg,
            );
            card_children.push(b.div_box(Some(false), Some(&btn_row_st), None, vec![btn]));
        }

        if selected_idx == Some(idx) {
            for (s_idx, def) in meta.settings.iter().enumerate() {
                if let SettingValue::Bool(default_b) = def.default {
                    let cur = config_snap
                        .plugins
                        .get(meta.name)
                        .and_then(|p| p.settings.get(def.key))
                        .and_then(|v| match v {
                            SettingValue::Bool(b) => Some(*b),
                            _ => None,
                        })
                        .unwrap_or(default_b);
                    card_children.push(b.switch_row(
                        def.key,
                        def.key,
                        Some(def.description),
                        cur,
                        KEY_SETTING_TOGGLE_BASE + s_idx as u64,
                    ));
                }
            }
        }

        let mut card_st = Style::column();
        card_st.gap = Some(6.0);
        card_st.padding = Some([12.0, 12.0, 12.0, 12.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(BG_CARD);
        card_st.border = Some((1.0, BORDER_SUBTLE));
        rows.push(b.div_box(Some(true), Some(&card_st), None, card_children));
    }

    let mut children = vec![info_card, filter_row];
    children.extend(rows);
    let mut col_st = Style::column();
    col_st.gap = Some(10.0);
    b.div_box(Some(true), Some(&col_st), None, children)
}

unsafe fn build_themes_tab(b: &Builders) -> AnySlot {
    let subtab = THEME_SUBTAB.load(Ordering::Acquire);
    let tab_row = {
        let mut st = Style::row();
        st.gap = Some(8.0);
        let b_local = build_styled_button(
            b,
            "Local Themes",
            KEY_THEME_TAB_LOCAL,
            "pv_theme_local",
            if subtab == 0 { BG_ACCENT } else { BG_PILL },
        );
        let b_online = build_styled_button(
            b,
            "Online Themes",
            KEY_THEME_TAB_ONLINE,
            "pv_theme_online",
            if subtab == 1 { BG_ACCENT } else { BG_PILL },
        );
        b.div_box(Some(false), Some(&st), None, vec![b_local, b_online])
    };

    let warn_card = build_colored_card(
        b,
        "Theme Performance",
        Some(SharedString::of(
            "Themes and custom CSS have the potential to affect performance. PhoenixVencord applies safe ManaTheme palette overrides natively on GPUI.",
        )),
        BG_WARN,
        BORDER_WARN,
        Vec::new(),
    );

    let body_card = if subtab == 0 {
        let (css_file, base_theme, accent) = host_state()
            .lock()
            .map(|h| {
                (
                    h.config
                        .theme
                        .css_file
                        .clone()
                        .unwrap_or_else(|| "none".to_string()),
                    h.config
                        .theme
                        .base_theme
                        .clone()
                        .unwrap_or_else(|| "none".to_string()),
                    h.config
                        .theme
                        .accent_hex
                        .clone()
                        .unwrap_or_else(|| "none".to_string()),
                )
            })
            .unwrap_or_default();

        let desc = format!(
            "Theme CSS file: {css_file} | Base theme: {base_theme} | Accent: {accent}"
        );

        let active_idx = match base_theme.as_str() {
            "dark" => 1,
            "light" => 2,
            "midnight" => 3,
            _ => 0,
        };
        let mut preset_btns = Vec::new();
        for (idx, name) in THEME_PRESETS.iter().enumerate() {
            preset_btns.push(build_styled_button(
                b,
                name,
                KEY_THEME_PRESET_BASE + idx as u64,
                name,
                if idx == active_idx { BG_ACCENT } else { BG_PILL },
            ));
        }
        preset_btns.push(build_styled_button(
            b,
            "Clear Theme Overrides",
            KEY_CLEAR_THEME,
            "pv_clear_theme",
            BG_PILL,
        ));
        preset_btns.push(build_styled_button(
            b,
            "Browse .theme.css (Win32 UI)",
            KEY_QUICK_WIN32_UI,
            "pv_browse_theme",
            BG_PILL,
        ));

        build_card(
            b,
            "Local Themes & ManaTheme Overrides",
            Some(SharedString::from_owned(desc)),
            preset_btns,
        )
    } else {
        build_card(
            b,
            "Online Themes",
            Some(SharedString::of(
                "Remote @import / CSS theme links are not fetched inside the native GPUI sandbox. Download a .theme.css file locally and load it from the Local Themes tab or Win32 Settings window.",
            )),
            Vec::new(),
        )
    };

    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(Some(true), Some(&col_st), None, vec![tab_row, warn_card, body_card])
}

unsafe fn build_updater_tab(b: &Builders) -> AnySlot {
    let repo_card = build_card(
        b,
        "Repo",
        Some(SharedString::of(
            "Nickyangtpe/PhoenixVencord — Native Rust/GPUI build (pv-loader / pv-proxy). Target client: Discord Phoenix 2.0.101652.",
        )),
        Vec::new(),
    );
    let updates_card = build_card(
        b,
        "Updates",
        Some(SharedString::of(
            "Automatic JS-bundle hot-updating from upstream Vencord is not applicable on native Phoenix builds. Update by rebuilding or replacing the Beta package.",
        )),
        vec![build_styled_button(
            b,
            "Log Build Info",
            KEY_QUICK_LOG,
            "pv_updater_log",
            BG_PILL,
        )],
    );
    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(Some(true), Some(&col_st), None, vec![repo_card, updates_card])
}

unsafe fn build_cloud_tab(b: &Builders) -> AnySlot {
    let setup_card = build_card(
        b,
        "Cloud Integrations",
        Some(SharedString::of(
            "Vencord Cloud settings sync is not active in PhoenixVencord yet. Local configuration is stored strictly in PV_CONFIG / host state without touching Discord account credentials.",
        )),
        Vec::new(),
    );
    let sync_card = build_card(
        b,
        "Settings Sync",
        Some(SharedString::of(
            "Use Backup & Restore to import or export your local JSON configuration between devices.",
        )),
        vec![build_styled_button(
            b,
            "Open Backup & Restore",
            KEY_TAB_BASE + VencordPage::Backup.number() as u64,
            "pv_cloud_to_backup",
            BG_PILL,
        )],
    );
    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(Some(true), Some(&col_st), None, vec![setup_card, sync_card])
}

unsafe fn build_patch_helper_tab(b: &Builders) -> AnySlot {
    let info_card = build_card(
        b,
        "Patch Helper",
        Some(SharedString::of(
            "Upstream Vencord webpack Patch Helper applies to JS bundles. On Discord Phoenix (native Rust + GPUI), PhoenixVencord uses RVA/prologue-verified native detours and REST/Gateway observers.",
        )),
        Vec::new(),
    );
    let hooks_card = build_card(
        b,
        "Active Native Hooks (2.0.101652)",
        Some(SharedString::of(
            "— http_send / gateway_send_text / gateway_inflate / gateway_frame\n— mana_set_global / mana_theme_sync\n— settings_sidebar (0x157393)\n— settings_section (0x128bb8)\n— developer_render (0x0e070dcd)\n— settings_title (0x08ea3206)",
        )),
        Vec::new(),
    );
    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(Some(true), Some(&col_st), None, vec![info_card, hooks_card])
}

unsafe fn build_backup_tab(b: &Builders) -> AnySlot {
    let json_len = host_state()
        .lock()
        .ok()
        .and_then(|h| serde_json::to_string(&h.config).ok())
        .map(|s| s.len())
        .unwrap_or(0);
    let warn_card = build_colored_card(
        b,
        "Warning",
        Some(SharedString::of(
            "Importing a settings file will overwrite your current settings.",
        )),
        BG_WARN,
        BORDER_WARN,
        Vec::new(),
    );
    let desc = format!(
        "You can import and export your PhoenixVencord settings as a JSON file. Current serialized PV_CONFIG size: {json_len} bytes.\n\nSettings Export contains:\n— Custom QuickCSS\n— Theme Overrides\n— Plugin Settings"
    );
    let main_card = build_card(
        b,
        "Backup & Restore",
        Some(SharedString::from_owned(desc)),
        vec![
            build_styled_button(
                b,
                "Import Settings (Win32)",
                KEY_QUICK_WIN32_UI,
                "pv_backup_import",
                BG_ACCENT,
            ),
            build_styled_button(
                b,
                "Export Settings (Win32)",
                KEY_QUICK_WIN32_UI,
                "pv_backup_export",
                BG_PILL,
            ),
        ],
    );
    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(Some(true), Some(&col_st), None, vec![warn_card, main_card])
}

unsafe fn build_info_tab(b: &Builders, title: &'static str, body: &'static str) -> AnySlot {
    build_card(b, title, Some(SharedString::of(body)), Vec::new())
}

unsafe fn build_card(
    b: &Builders,
    title: &'static str,
    body: Option<SharedString>,
    extra: Vec<AnySlot>,
) -> AnySlot {
    build_colored_card(b, title, body, BG_CARD, BORDER_SUBTLE, extra)
}

unsafe fn build_colored_card(
    b: &Builders,
    title: &'static str,
    body: Option<SharedString>,
    bg: Hsla,
    border: Hsla,
    extra: Vec<AnySlot>,
) -> AnySlot {
    let mut children = vec![label_text(b, title, 15.0, TEXT_PRIMARY)];
    if let Some(body_ss) = body {
        children.push(styled_text(b, body_ss, 13.0, TEXT_MUTED));
    }
    if !extra.is_empty() {
        let mut row_st = Style::row();
        row_st.wrap = true;
        row_st.gap = Some(8.0);
        children.push(b.div_box(Some(false), Some(&row_st), None, extra));
    }

    let mut card_st = Style::column();
    card_st.gap = Some(8.0);
    card_st.padding = Some([14.0, 14.0, 14.0, 14.0]);
    card_st.radius = Some(8.0);
    card_st.background = Some(bg);
    card_st.border = Some((1.0, border));
    b.div_box(Some(true), Some(&card_st), None, children)
}

unsafe fn build_button(
    b: &Builders,
    label: &'static str,
    key: u64,
    elem_id: &'static str,
) -> AnySlot {
    build_styled_button(b, label, key, elem_id, BG_ACCENT)
}

unsafe fn build_styled_button(
    b: &Builders,
    label: &'static str,
    key: u64,
    elem_id: &'static str,
    bg: Hsla,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.padding = Some([6.0, 12.0, 6.0, 12.0]);
    st.radius = Some(6.0);
    st.background = Some(bg);
    st.pointer = true;
    let txt = label_text(b, label, 12.0, TEXT_PRIMARY);
    b.div_box(Some(false), Some(&st), Some((key, elem_id)), vec![txt])
}

unsafe fn label_text(b: &Builders, text: &'static str, size: f32, color: Hsla) -> AnySlot {
    styled_text(b, SharedString::of(text), size, color)
}

unsafe fn styled_text(b: &Builders, ss: SharedString, size: f32, color: Hsla) -> AnySlot {
    let txt = b.text(ss);
    let mut st = Style::default();
    st.text_size = Some(size);
    st.text_color = Some(color);
    b.div_box(None, Some(&st), None, vec![txt])
}
