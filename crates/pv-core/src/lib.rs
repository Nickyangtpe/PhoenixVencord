//! `pv-core`: core plugin contract, route normalization, settings/config,
//! and execution chain for PhoenixVencord.
//!
//! Designed and implemented from scratch for PhoenixVencord (GPL-3.0-or-later).
//! Event semantics follow upstream Vencord (`../Vencord/src/`), adapted to
//! Discord's REST + Gateway wire protocol.

pub mod chain;
pub mod config;
pub mod event;
pub mod plugin;
pub mod route;

pub use chain::{Chain, ChainOutcome, HostState};
pub use config::{parse_css_color_vars, parse_hex_rgba, Config, PluginConfig, ThemeConfig};
pub use event::{Event, EventKind, HttpMethod, Verdict};
pub use plugin::{Host, Plugin, PluginMeta, SettingDef, SettingKind, SettingValue};
pub use route::{normalize_route, route_matches, split_query};
