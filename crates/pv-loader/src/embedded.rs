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

pub mod gpui;
pub mod keys;
pub mod mcp;
pub mod memory;
pub mod message_logger_ui;
pub mod modal;
pub mod pages;
pub mod section;
pub mod selection;
pub mod sidebar;
pub mod stub;
pub mod style;
pub mod context_menu;
pub mod ui_accesskit;
pub mod widgets;

use std::sync::atomic::{AtomicBool, Ordering};

static INSTALLED: AtomicBool = AtomicBool::new(false);

/// Installs the embedded GPUI settings and UI modification hooks once (fail-closed
/// on any prologue or byte mismatch).
pub fn install(base: usize) -> Result<(), String> {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    if let Err(e) = sidebar::install(base) {
        INSTALLED.store(false, Ordering::Release);
        return Err(e);
    }
    if let Err(e) = section::install(base) {
        // Sidebar hook is already installed; log section failure clearly.
        return Err(e);
    }
    if let Err(e) = context_menu::install(base) {
        crate::early_log(format!("context_menu hook install note: {e}"));
    }
    if let Err(e) = message_logger_ui::install(base) {
        crate::early_log(format!("message_logger_ui hook install note: {e}"));
    }
    if let Err(e) = ui_accesskit::install(base) {
        crate::early_log(format!("ui_accesskit hook install note: {e}"));
    }
    Ok(())
}
