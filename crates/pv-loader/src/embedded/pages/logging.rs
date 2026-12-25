//! Embedded GPUI Logging settings tab.
//!
//! Exposes the runtime logging configuration stored under `[logging]` in
//! `config.toml`: master switch, payload previews, global level, per-category
//! level overrides and per-plugin log level overrides. Changes are applied to
//! `pv_core::logging` immediately and persisted via `save_config_to_env()`.

use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::style::{Style, ALIGN_CENTER};
use crate::{host_state, plugin_chain};
use pv_core::{LogCategory, LogLevel, LoggingConfig};

use super::{
    build_divider, build_icon_only_button, build_owned_button, build_styled_button, label_text,
    label_text_semibold, styled_text, BG_PILL, BG_SUCCESS, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY,
};

const LOG_CATEGORY_COUNT: usize = pv_core::logging::CATEGORY_COUNT;

/// Cycles a category/plugin level override:
/// inherit -> off -> error -> warn -> info -> debug -> trace -> inherit.
pub(super) fn cycle_level_override(current: Option<&str>) -> Option<&'static str> {
    match current {
        None => Some("off"),
        Some(v) => match v.trim().to_ascii_lowercase().as_str() {
            "off" => Some("error"),
            "error" | "err" => Some("warn"),
            "warn" | "warning" => Some("info"),
            "info" => Some("debug"),
            "debug" => Some("trace"),
            _ => None,
        },
    }
}

fn override_display(current: Option<&str>, inherited: LogLevel) -> String {
    match current.and_then(LogLevel::parse) {
        Some(level) => level.as_str().to_string(),
        None => format!("inherit ({})", inherited.as_str()),
    }
}

fn level_title(level: LogLevel) -> &'static str {
    match level {
        LogLevel::Off => "Off",
        LogLevel::Error => "Error",
        LogLevel::Warn => "Warn",
        LogLevel::Info => "Info",
        LogLevel::Debug => "Debug",
        LogLevel::Trace => "Trace",
    }
}

unsafe fn build_section(
    b: &Builders,
    title: &'static str,
    body: Option<SharedString>,
    children: Vec<AnySlot>,
) -> AnySlot {
    let mut all = Vec::with_capacity(children.len() + 2);
    all.push(label_text_semibold(b, title, 14.5, TEXT_PRIMARY));
    if let Some(ss) = body {
        all.push(styled_text(b, ss, 12.5, TEXT_MUTED));
    }
    all.extend(children);
    let mut st = Style::column();
    st.gap = Some(10.0);
    st.padding = Some([16.0, 18.0, 16.0, 18.0]);
    st.radius = Some(8.0);
    st.background = Some(super::BG_CARD);
    st.border = Some((1.0, BORDER_SUBTLE));
    b.div_box(Some(true), Some(&st), None, all)
}

pub(super) unsafe fn build_logging_tab(b: &Builders) -> AnySlot {
    let logging_cfg = host_state()
        .lock()
        .map(|h| h.config.logging.clone())
        .unwrap_or_default();
    let global_level = logging_cfg.level_enum();
    let override_level = if logging_cfg.enabled {
        global_level
    } else {
        LogLevel::Off
    };

    // --- Master controls -------------------------------------------------
    let sw_enabled = b.switch_row(
        "pv_log_enabled",
        "Enable File Logging",
        Some("Master switch for structured project-wide logs written to pv-loader.log."),
        logging_cfg.enabled,
        KEY_LOG_TOGGLE_ENABLED,
    );
    let sw_payloads = b.switch_row(
        "pv_log_payloads",
        "Include Redacted Payload Previews",
        Some("Adds up to 512 chars of redacted REST/Gateway bodies at Trace level. Tokens, Authorization and Cookie values are always redacted."),
        logging_cfg.log_payloads,
        KEY_LOG_PAYLOADS,
    );
    let master_section = build_section(
        b,
        "Detailed Project-Wide Logging",
        Some(SharedString::of(
            "Covers startup, config, hooks, REST, Gateway, plugins, UI/settings, context menus, modals, MessageLogger, MCP, themes, access gate, memory and crash diagnostics. Verbose categories are opt-in.",
        )),
        vec![sw_enabled, sw_payloads],
    );

    // --- Global level ----------------------------------------------------
    let level_row = {
        let mut row_st = Style::row();
        row_st.align = Some(ALIGN_CENTER);
        row_st.gap = Some(10.0);
        let prev = build_icon_only_button(
            b,
            "icons/Minus.svg",
            14.0,
            TEXT_PRIMARY,
            KEY_LOG_LEVEL_PREV,
            "pv_log_level_prev",
            BG_PILL,
        );
        let cur = label_text(b, level_title(global_level), 13.0, TEXT_PRIMARY);
        let next = build_icon_only_button(
            b,
            "icons/PlusSmall.svg",
            14.0,
            TEXT_PRIMARY,
            KEY_LOG_LEVEL_NEXT,
            "pv_log_level_next",
            BG_PILL,
        );
        let row = b.div_box(
            Some(false),
            Some(&row_st),
            None,
            vec![prev, cur, next],
        );
        let mut col_st = Style::column();
        col_st.gap = Some(6.0);
        b.div_box(
            Some(true),
            Some(&col_st),
            None,
            vec![
                label_text(b, "Global Log Level", 14.0, TEXT_PRIMARY),
                label_text(
                    b,
                    "Error < Warn < Info < Debug < Trace. Info is the default; Debug/Trace enable per-event hook, chain and UI detail.",
                    12.0,
                    TEXT_MUTED,
                ),
                row,
            ],
        )
    };

    let actions_row = {
        let mut row_st = Style::row();
        row_st.wrap = true;
        row_st.gap = Some(8.0);
        let inner = b.div_box(
            Some(false),
            Some(&row_st),
            None,
            vec![
                build_styled_button(
                    b,
                    "Open Settings Folder",
                    KEY_LOG_OPEN_FOLDER,
                    "pv_log_open_folder",
                    BG_PILL,
                ),
                build_styled_button(
                    b,
                    "Show Log Paths",
                    KEY_LOG_SHOW_PATH,
                    "pv_log_show_paths",
                    BG_PILL,
                ),
                build_styled_button(
                    b,
                    "Reset Logging Defaults",
                    KEY_LOG_RESET,
                    "pv_log_reset",
                    BG_PILL,
                ),
            ],
        );
        build_section(
            b,
            "Log Controls",
            Some(SharedString::of(
                "Logs are appended to PV_LOG (default: %LOCALAPPDATA%\\PhoenixVencord\\pv-loader.log). Injector and crash-watcher lines use the same file and format.",
            )),
            vec![level_row, inner],
        )
    };

    // --- Category overrides ---------------------------------------------
    let mut cat_rows: Vec<AnySlot> = Vec::new();
    for (idx, &cat) in LogCategory::ALL.iter().enumerate().take(LOG_CATEGORY_COUNT) {
        let current = logging_cfg.categories.get(cat.as_str()).map(String::as_str);
        let display = override_display(current, global_level);
        let inherited = override_level;
        let effective = logging_cfg
            .categories
            .get(cat.as_str())
            .and_then(|v| LogLevel::parse(v))
            .unwrap_or(inherited);
        let button_label = format!("{}: {}", cat.as_str(), display);
        let key = KEY_LOG_CATEGORY_BASE + idx as u64;
        let btn = build_owned_button(
            b,
            button_label,
            key,
            "pv_log_cat_btn",
            if effective == LogLevel::Off {
                BG_PILL
            } else {
                BG_SUCCESS
            },
        );
        let mut row_st = Style::row();
        row_st.align = Some(ALIGN_CENTER);
        row_st.gap = Some(10.0);
        let info_col_st = {
            let mut st = Style::column();
            st.gap = Some(2.0);
            st.grow = Some(1.0);
            st
        };
        let info = b.div_box(
            Some(true),
            Some(&info_col_st),
            None,
            vec![
                label_text(b, cat.title(), 13.0, TEXT_PRIMARY),
                label_text(b, cat.description(), 11.0, TEXT_MUTED),
            ],
        );
        let row = b.div_box(
            Some(false),
            Some(&row_st),
            None,
            vec![info, btn],
        );
        cat_rows.push(row);
    }
    let categories_section = build_section(
        b,
        "Categories (click to cycle Inherit / Off / Error / Warn / Info / Debug / Trace)",
        Some(SharedString::of(
            "Inherit uses the global level. Off disables the category even when the global level is Trace. Defaults keep verbose categories quiet unless the global level or an override enables them.",
        )),
        cat_rows,
    );

    // --- Per-plugin overrides -------------------------------------------
    let plugin_ids: Vec<(&'static str, &'static str)> = plugin_chain()
        .plugins()
        .iter()
        .map(|p| {
            let meta = p.meta();
            (meta.id, meta.name)
        })
        .collect();
    let mut plugin_rows: Vec<AnySlot> = Vec::new();
    for (idx, (id, name)) in plugin_ids.iter().enumerate().take(64) {
        let current = logging_cfg.plugins.get(*id).map(String::as_str);
        let display = override_display(current, global_level);
        let label = format!("{id} ({name}): {display}");
        let key = KEY_LOG_PLUGIN_BASE + idx as u64;
        plugin_rows.push(build_owned_button(
            b,
            label,
            key,
            "pv_log_plugin_btn",
            BG_PILL,
        ));
    }
    let plugin_wrap = {
        let mut wrap_st = Style::row();
        wrap_st.wrap = true;
        wrap_st.gap = Some(8.0);
        b.div_box(Some(false), Some(&wrap_st), None, plugin_rows)
    };
    let plugins_section = build_section(
        b,
        "Per-Plugin Log Levels (click to cycle Inherit / Off / Error / Warn / Info / Debug / Trace)",
        Some(SharedString::of(
            "Overrides the plugin chain log level for one plugin id. Inherit uses the global level for plugin events.",
        )),
        vec![plugin_wrap],
    );

    let mut col_st = Style::column();
    col_st.gap = Some(16.0);
    b.div_box(
        Some(true),
        Some(&col_st),
        None,
        vec![
            master_section,
            build_divider(b),
            actions_row,
            build_divider(b),
            categories_section,
            build_divider(b),
            plugins_section,
        ],
    )
}

/// Formats the current logging configuration for the status line / message box.
pub(super) fn logging_summary(cfg: &LoggingConfig) -> String {
    format!(
        "enabled={} level={} payloads={} category_overrides={} plugin_overrides={}",
        cfg.enabled,
        cfg.level,
        cfg.log_payloads,
        cfg.categories.len(),
        cfg.plugins.len()
    )
}
