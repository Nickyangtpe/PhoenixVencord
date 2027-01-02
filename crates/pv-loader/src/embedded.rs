//! Embedded native GPUI settings for Discord Phoenix 2.0.101652.
//!
//! PhoenixVencord implementation, designed from the observed ABI/layout facts
//! in `docs/technical/embedded-gpui-settings-2.0.101652.md` and
//! `local/notes/embedded-ui-2.0.101652.md`. Upstream Vencord
//! (`../Vencord/src/plugins/_core/settings.tsx`, GPL-3.0-or-later) defines the
//! sidebar/pages behaviour this module reproduces.
//!
//! Install entry point: `install(base)` — validates target bytes/prologues
//! fail-closed before patching `settings_sidebar` list call (`0x157393`) and
//! `settings_section` (`0x128bb8`).

#![allow(dead_code)]

// Core GPUI ABI, stubs, styling, memory, and AccessKit
#[path = "embedded/core/gpui.rs"]
pub mod gpui;
#[path = "embedded/core/keys.rs"]
pub mod keys;
#[path = "embedded/core/memory.rs"]
pub mod memory;
#[path = "embedded/core/stub.rs"]
pub mod stub;
#[path = "embedded/core/style.rs"]
pub mod style;
#[path = "embedded/core/ui_accesskit.rs"]
pub mod ui_accesskit;

// Settings shell and overlay chrome
#[path = "embedded/chrome/context_menu.rs"]
pub mod context_menu;
#[path = "embedded/chrome/modal.rs"]
pub mod modal;
#[path = "embedded/chrome/notifications.rs"]
pub mod notifications;
#[path = "embedded/chrome/overlay_host.rs"]
pub mod overlay_host;
#[path = "embedded/chrome/section.rs"]
pub mod section;
#[path = "embedded/chrome/selection.rs"]
pub mod selection;
#[path = "embedded/chrome/sidebar.rs"]
pub mod sidebar;

// Per-plugin embedded UI hooks
#[path = "embedded/plugin_ui/composer_buttons_ui.rs"]
pub mod composer_buttons_ui;
#[path = "embedded/plugin_ui/force_owner_crown_ui.rs"]
pub mod force_owner_crown_ui;
#[path = "embedded/plugin_ui/hide_attachments_ui.rs"]
pub mod hide_attachments_ui;
#[path = "embedded/plugin_ui/message_logger_ui.rs"]
pub mod message_logger_ui;
#[path = "embedded/plugin_ui/no_server_emojis_ui.rs"]
pub mod no_server_emojis_ui;
#[path = "embedded/plugin_ui/show_hidden_channels_ui.rs"]
pub mod show_hidden_channels_ui;
#[path = "embedded/plugin_ui/user_panel_buttons_ui.rs"]
pub mod user_panel_buttons_ui;
#[path = "embedded/plugin_ui/valid_user_ui.rs"]
pub mod valid_user_ui;
#[path = "embedded/plugin_ui/view_raw_ui.rs"]
pub mod view_raw_ui;

// Structured submodules
pub mod i18n;
pub mod mcp;
pub mod pages;
pub mod widgets;

use pv_core::{pv_log, LogCategory, LogLevel};
use std::sync::atomic::{AtomicBool, Ordering};

static INSTALLED: AtomicBool = AtomicBool::new(false);

pub(crate) fn sync_plugin_ui_config(plugin_id: &str, cfg: &pv_core::config::Config) {
    match plugin_id {
        "messageLogger" => message_logger_ui::sync_config_from_host(cfg),
        "showHiddenChannels" => show_hidden_channels_ui::sync_config_from_host(cfg),
        "validUser" => valid_user_ui::sync_config_from_host(cfg),
        _ => {}
    }
}

pub(crate) fn sync_all_plugin_ui_configs(cfg: &pv_core::config::Config) {
    message_logger_ui::sync_config_from_host(cfg);
    show_hidden_channels_ui::sync_config_from_host(cfg);
    valid_user_ui::sync_config_from_host(cfg);
}

/// Installs the embedded GPUI settings and UI modification hooks once (fail-closed
/// on any prologue or byte mismatch).
pub fn install(base: usize) -> Result<(), String> {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Debug,
            "pv-loader/embedded",
            "install skipped: already installed base={base:#x}"
        );
        return Ok(());
    }
    pv_log!(
        LogCategory::Hook,
        LogLevel::Info,
        "pv-loader/embedded",
        "installing embedded hooks base={base:#x}"
    );
    if let Err(e) = sidebar::install(base) {
        INSTALLED.store(false, Ordering::Release);
        pv_log!(
            LogCategory::Hook,
            LogLevel::Error,
            "pv-loader/embedded",
            "sidebar install failed: {e}"
        );
        return Err(e);
    }
    pv_log!(
        LogCategory::Hook,
        LogLevel::Info,
        "pv-loader/embedded",
        "sidebar hook installed"
    );
    if let Err(e) = section::install(base) {
        // Sidebar hook is already installed; log section failure clearly.
        pv_log!(
            LogCategory::Hook,
            LogLevel::Error,
            "pv-loader/embedded",
            "section install failed: {e}"
        );
        return Err(e);
    }
    pv_log!(
        LogCategory::Hook,
        LogLevel::Info,
        "pv-loader/embedded",
        "section hook installed"
    );
    if let Err(e) = context_menu::install(base) {
        crate::early_log(format!("context_menu hook install note: {e}"));
        pv_log!(
            LogCategory::Hook,
            LogLevel::Warn,
            "pv-loader/embedded",
            "context_menu hook install note: {e}"
        );
    } else {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/embedded",
            "context_menu hook installed"
        );
    }
    if let Err(e) = message_logger_ui::install(base) {
        crate::early_log(format!("message_logger_ui hook install note: {e}"));
        pv_log!(
            LogCategory::Hook,
            LogLevel::Warn,
            "pv-loader/embedded",
            "message_logger_ui hook install note: {e}"
        );
    } else {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/embedded",
            "message_logger_ui hooks installed"
        );
    }
    if let Err(e) = overlay_host::install(base) {
        crate::early_log(format!("overlay_host hook install note: {e}"));
        pv_log!(
            LogCategory::Hook,
            LogLevel::Warn,
            "pv-loader/embedded",
            "overlay_host hook install note: {e}"
        );
    } else {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/embedded",
            "overlay_host hook installed"
        );
    }
    if let Err(e) = ui_accesskit::install(base) {
        crate::early_log(format!("ui_accesskit hook install note: {e}"));
        pv_log!(
            LogCategory::Hook,
            LogLevel::Warn,
            "pv-loader/embedded",
            "ui_accesskit hook install note: {e}"
        );
    } else {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/embedded",
            "ui_accesskit hook installed"
        );
    }
    if let Err(e) = force_owner_crown_ui::install(base) {
        crate::early_log(format!("force_owner_crown_ui hook install note: {e}"));
        pv_log!(
            LogCategory::Hook,
            LogLevel::Warn,
            "pv-loader/embedded",
            "force_owner_crown_ui hook install note: {e}"
        );
    } else {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/embedded",
            "force_owner_crown_ui hook installed"
        );
    }
    if let Err(e) = no_server_emojis_ui::install(base) {
        crate::early_log(format!("no_server_emojis_ui hook install note: {e}"));
        pv_log!(
            LogCategory::Hook,
            LogLevel::Warn,
            "pv-loader/embedded",
            "no_server_emojis_ui hook install note: {e}"
        );
    } else {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/embedded",
            "no_server_emojis_ui hook installed"
        );
    }
    if let Err(e) = hide_attachments_ui::install(base) {
        crate::early_log(format!("hide_attachments_ui hook install note: {e}"));
        pv_log!(
            LogCategory::Hook,
            LogLevel::Warn,
            "pv-loader/embedded",
            "hide_attachments_ui hook install note: {e}"
        );
    } else {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/embedded",
            "hide_attachments_ui hook installed"
        );
    }
    if let Err(e) = composer_buttons_ui::install(base) {
        crate::early_log(format!("composer_buttons_ui hook install note: {e}"));
        pv_log!(
            LogCategory::Hook,
            LogLevel::Warn,
            "pv-loader/embedded",
            "composer_buttons_ui hook install note: {e}"
        );
    } else {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/embedded",
            "composer_buttons_ui hook installed"
        );
    }
    if let Err(e) = user_panel_buttons_ui::install(base) {
        crate::early_log(format!("user_panel_buttons_ui hook install note: {e}"));
        pv_log!(
            LogCategory::Hook,
            LogLevel::Warn,
            "pv-loader/embedded",
            "user_panel_buttons_ui hook install note: {e}"
        );
    } else {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/embedded",
            "user_panel_buttons_ui hook installed"
        );
    }
    if let Err(e) = show_hidden_channels_ui::install(base) {
        crate::early_log(format!("show_hidden_channels_ui hook install note: {e}"));
        pv_log!(
            LogCategory::Hook,
            LogLevel::Warn,
            "pv-loader/embedded",
            "show_hidden_channels_ui hook install note: {e}"
        );
    } else {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/embedded",
            "show_hidden_channels_ui hook installed"
        );
    }
    if let Err(e) = valid_user_ui::install(base) {
        crate::early_log(format!("valid_user_ui hook install note: {e}"));
        pv_log!(
            LogCategory::Hook,
            LogLevel::Warn,
            "pv-loader/embedded",
            "valid_user_ui hook install note: {e}"
        );
    } else {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/embedded",
            "valid_user_ui hook installed"
        );
    }
    pv_log!(
        LogCategory::Hook,
        LogLevel::Info,
        "pv-loader/embedded",
        "embedded hook installation complete"
    );
    Ok(())
}
