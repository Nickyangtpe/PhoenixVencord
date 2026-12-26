//! `pv-core`: core plugin contract, route normalization, settings/config,
//! and execution chain for PhoenixVencord.
//!
//! Designed and implemented from scratch for PhoenixVencord (GPL-3.0-or-later).
//! Event semantics follow upstream Vencord (`../Vencord/src/`), adapted to
//! Discord's REST + Gateway wire protocol.

pub mod chain;
pub mod config;
pub mod event;
pub mod i18n;
pub mod logging;
pub mod plugin;
pub mod route;
pub mod ui;

pub use chain::{
    set_notification_listener, Chain, ChainOutcome, HostState, NotificationEntry,
    NotificationKind, NotificationListener, PendingRestRequest,
};
pub use config::{
    parse_css_color_vars, parse_hex_rgba, Config, NotificationsConfig, PluginConfig, ThemeConfig,
};
pub use logging::{LogCategory, LogEvent, LogLevel, LoggingConfig};
pub use event::{Event, EventKind, HttpMethod, Verdict};
pub use i18n::{current_lang, detected_discord_lang, set_discord_locale, set_manual_language, Lang};
pub use plugin::{Host, Plugin, PluginAction, PluginMeta, SettingDef, SettingKind, SettingValue};
pub use route::{normalize_route, route_matches, split_query};
pub use ui::{
    close_modal, collect_context_menu_items, copy_to_clipboard, dismiss_top_modal, get_top_modal,
    has_active_modal, open_modal, register_context_menu_provider, set_modal_change_hook,
    show_confirm_dialog, show_message_box, ContextMenuKind, ContextMenuItem, ContextMenuProvider,
    ContextMenuTarget, ModalAction, ModalActionVariant, ModalDef, ModalResult, ModalTab,
};
