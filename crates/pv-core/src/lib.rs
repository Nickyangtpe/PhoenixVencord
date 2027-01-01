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
pub mod media_library;
pub mod plugin;
pub mod route;
pub mod themepack;
pub mod ui;

pub use chain::{
    set_notification_listener, Chain, ChainOutcome, HostState, NotificationEntry,
    NotificationKind, NotificationListener, PendingRestRequest,
};
pub use config::{
    parse_css_backdrop_config, parse_css_color_value, parse_css_color_vars,
    parse_css_color_vars_for_theme, parse_css_tint_surface_config, parse_hex_rgba, BackdropConfig,
    Config, NitroCustomThemeConfig, NotificationsConfig, PluginConfig, ThemeConfig,
    TintSurfaceConfig, VideoBehaviorConfig,
};
pub use logging::{LogCategory, LogEvent, LogLevel, LoggingConfig};
pub use event::{Event, EventKind, HttpMethod, Verdict};
pub use i18n::{current_lang, detected_discord_lang, set_discord_locale, set_manual_language, Lang};
pub use plugin::{Host, Plugin, PluginAction, PluginMeta, SettingDef, SettingKind, SettingValue};
pub use route::{normalize_route, route_matches, split_query};
pub use themepack::{
    create_theme_pack, is_theme_pack_path, load_theme_pack, pack_theme_workspace, path_to_file_uri,
    read_store_zip, rewrite_css_asset_urls, scaffold_theme_workspace, unpack_theme_pack,
    write_store_zip, LoadedThemePack, ThemePackManifest,
};
pub use ui::{
    close_modal, collect_context_menu_items, copy_to_clipboard, dismiss_top_modal, get_top_modal,
    has_active_modal, open_external_url, open_modal, register_context_menu_provider,
    set_modal_change_hook, set_url_opener, show_confirm_dialog, show_message_box,
    ContextMenuItem, ContextMenuKind, ContextMenuProvider, ContextMenuTarget, ModalAction,
    ModalActionVariant, ModalDef, ModalResult, ModalTab,
};
