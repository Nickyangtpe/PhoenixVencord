//! Project-wide structured logging with runtime configuration.
//!
//! Every crate in PhoenixVencord funnels diagnostics through this module:
//! - `pv-loader` installs a sink that timestamps, stores and flushes log lines
//!   to the per-run log file (`PV_LOG`).
//! - `pv-plugins` emits through `Host::log` and through the generic plugin
//!   chain instrumentation in `chain.rs`.
//! - `pv-inject` installs its own file sink so launcher and crash watcher
//!   diagnostics share the same format and configuration (`config.toml`
//!   `[logging]`, toggled from the Logging settings page).
//!
//! Defaults are intentionally conservative: file logging is on at `info`
//! level, verbose categories and per-plugin debug logging are opt-in.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// Number of categories in [`LogCategory`]. Keep in sync with the enum.
pub const CATEGORY_COUNT: usize = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum LogLevel {
    Off = 0,
    Error = 1,
    Warn = 2,
    Info = 3,
    Debug = 4,
    Trace = 5,
}

impl LogLevel {
    pub const SELECTABLE: [LogLevel; 5] = [
        LogLevel::Error,
        LogLevel::Warn,
        LogLevel::Info,
        LogLevel::Debug,
        LogLevel::Trace,
    ];

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "off" => Some(Self::Off),
            "error" | "err" => Some(Self::Error),
            "warn" | "warning" => Some(Self::Warn),
            "info" => Some(Self::Info),
            "debug" => Some(Self::Debug),
            "trace" => Some(Self::Trace),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
            Self::Debug => "debug",
            Self::Trace => "trace",
        }
    }

    pub fn rank(self) -> u8 {
        self as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LogCategory {
    Core = 0,
    Startup = 1,
    Config = 2,
    Plugin = 3,
    Rest = 4,
    Gateway = 5,
    Hook = 6,
    Ui = 7,
    Settings = 8,
    ContextMenu = 9,
    Modal = 10,
    MessageLogger = 11,
    Mcp = 12,
    Theme = 13,
    Inject = 14,
    Crash = 15,
    AccessGate = 16,
    Memory = 17,
}

impl LogCategory {
    pub const ALL: [LogCategory; CATEGORY_COUNT] = [
        LogCategory::Core,
        LogCategory::Startup,
        LogCategory::Config,
        LogCategory::Plugin,
        LogCategory::Rest,
        LogCategory::Gateway,
        LogCategory::Hook,
        LogCategory::Ui,
        LogCategory::Settings,
        LogCategory::ContextMenu,
        LogCategory::Modal,
        LogCategory::MessageLogger,
        LogCategory::Mcp,
        LogCategory::Theme,
        LogCategory::Inject,
        LogCategory::Crash,
        LogCategory::AccessGate,
        LogCategory::Memory,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Core => "core",
            Self::Startup => "startup",
            Self::Config => "config",
            Self::Plugin => "plugin",
            Self::Rest => "rest",
            Self::Gateway => "gateway",
            Self::Hook => "hook",
            Self::Ui => "ui",
            Self::Settings => "settings",
            Self::ContextMenu => "context_menu",
            Self::Modal => "modal",
            Self::MessageLogger => "message_logger",
            Self::Mcp => "mcp",
            Self::Theme => "theme",
            Self::Inject => "inject",
            Self::Crash => "crash",
            Self::AccessGate => "access_gate",
            Self::Memory => "memory",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Core => "Loader lifecycle, worker loop and general diagnostics",
            Self::Startup => "Process attach, PE detection, config bootstrap and hook installation",
            Self::Config => "config.toml / mcp-settings load, save and migration events",
            Self::Plugin => "Plugin chain dispatch and per-plugin events",
            Self::Rest => "Discord REST HTTP send/poll interception and chain outcomes",
            Self::Gateway => "Discord Gateway send, inflate, frame decode and dispatch outcome",
            Self::Hook => "Detour entry/exit/arguments and hover/hook observations",
            Self::Ui => "Embedded GPUI settings, sidebar/section hooks, overlay and notification UI",
            Self::Settings => "Settings page interactions: clicks, switches, navigation and status",
            Self::ContextMenu => "Native context menu inspection, injection and filtering",
            Self::Modal => "Modal stack, View Edit History and confirm dialogs",
            Self::MessageLogger => "MessageLogger actions, deleted/edited row handling and edit history",
            Self::Mcp => "MCP server lifecycle, requests, tool calls and approvals",
            Self::Theme => "ManaTheme global/sync, QuickCSS and palette application",
            Self::Inject => "pv-inject launcher steps, injection and crash watcher events",
            Self::Crash => "Vectored exception handler and crash report diagnostics",
            Self::AccessGate => "Access gate anchor discovery, bypass patches and verification",
            Self::Memory => "Periodic memory usage and MessageLogger render counters",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Core => "Core",
            Self::Startup => "Startup",
            Self::Config => "Config",
            Self::Plugin => "Plugin Chain",
            Self::Rest => "REST",
            Self::Gateway => "Gateway",
            Self::Hook => "Hooks",
            Self::Ui => "Embedded UI",
            Self::Settings => "Settings Page",
            Self::ContextMenu => "Context Menu",
            Self::Modal => "Modals",
            Self::MessageLogger => "MessageLogger",
            Self::Mcp => "MCP Server",
            Self::Theme => "Themes",
            Self::Inject => "Injector",
            Self::Crash => "Crash Diagnostics",
            Self::AccessGate => "Access Gate",
            Self::Memory => "Memory",
        }
    }

    pub fn from_str_lossy(s: &str) -> Option<Self> {
        let s = s.trim().to_ascii_lowercase();
        Self::ALL.into_iter().find(|c| c.as_str() == s)
    }

    fn index(self) -> usize {
        (self as usize).min(CATEGORY_COUNT - 1)
    }
}

fn default_true() -> bool {
    true
}

fn default_level() -> String {
    "info".to_string()
}

/// Persistent logging configuration stored under `[logging]` in `config.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// Master switch for the log file sink.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Global minimum level: `off` | `error` | `warn` | `info` | `debug` | `trace`.
    #[serde(default = "default_level")]
    pub level: String,
    /// Per-category overrides (`category -> level`, including `off`).
    #[serde(default)]
    pub categories: BTreeMap<String, String>,
    /// Per-plugin overrides (`plugin id -> level`, including `off`).
    #[serde(default)]
    pub plugins: BTreeMap<String, String>,
    /// Include bounded, redacted payload previews in REST/Gateway log lines.
    #[serde(default)]
    pub log_payloads: bool,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            level: default_level(),
            categories: BTreeMap::new(),
            plugins: BTreeMap::new(),
            log_payloads: false,
        }
    }
}

impl LoggingConfig {
    pub fn level_enum(&self) -> LogLevel {
        LogLevel::parse(&self.level).unwrap_or(LogLevel::Info)
    }

    pub fn category_level_enum(&self, category: LogCategory) -> LogLevel {
        if !self.enabled {
            return LogLevel::Off;
        }
        self.categories
            .get(category.as_str())
            .and_then(|value| LogLevel::parse(value))
            .unwrap_or_else(|| self.level_enum())
    }

    pub fn plugin_level_enum(&self, plugin_id: &str) -> LogLevel {
        if !self.enabled {
            return LogLevel::Off;
        }
        self.plugins
            .get(plugin_id)
            .and_then(|value| LogLevel::parse(value))
            .unwrap_or_else(|| self.category_level_enum(LogCategory::Plugin))
    }

    pub fn category_enabled(&self, category: LogCategory) -> bool {
        self.category_level_enum(category) != LogLevel::Off
    }

    pub fn plugin_enabled(&self, plugin_id: &str) -> bool {
        self.plugin_level_enum(plugin_id) != LogLevel::Off
    }
}

/// One emitted log record passed to the registered sink.
#[derive(Debug, Clone)]
pub struct LogEvent {
    pub unix_ms: u64,
    pub seq: u64,
    pub category: &'static str,
    pub level: &'static str,
    pub source: &'static str,
    pub plugin: Option<String>,
    pub message: String,
}

pub type LogSink = dyn Fn(&LogEvent) + Send + Sync;

/// Sentinel stored in `CATEGORY_LEVELS` when a category inherits the global level.
/// Must differ from `LogLevel::Off as u8` (0) so an explicit `off` override works.
const CATEGORY_INHERIT: u8 = 0xFF;

static ENABLED: AtomicBool = AtomicBool::new(true);
static DEFAULT_LEVEL: AtomicU8 = AtomicU8::new(LogLevel::Info as u8);
static CATEGORY_LEVELS: [AtomicU8; CATEGORY_COUNT] = [const { AtomicU8::new(CATEGORY_INHERIT) }; CATEGORY_COUNT];
static PAYLOADS: AtomicBool = AtomicBool::new(false);
static PLUGIN_LEVELS: OnceLock<Mutex<BTreeMap<String, u8>>> = OnceLock::new();
static SINK: OnceLock<Mutex<Option<Box<LogSink>>>> = OnceLock::new();
static EVENT_COUNTER: AtomicU64 = AtomicU64::new(0);

fn plugin_levels() -> &'static Mutex<BTreeMap<String, u8>> {
    PLUGIN_LEVELS.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn sink_slot() -> &'static Mutex<Option<Box<LogSink>>> {
    SINK.get_or_init(|| Mutex::new(None))
}

/// Registers (or replaces) the process-wide output sink.
pub fn set_sink(sink: Box<LogSink>) {
    if let Ok(mut guard) = sink_slot().lock() {
        *guard = Some(sink);
    }
}

/// Applies a [`LoggingConfig`] to the live atomic filters.
pub fn apply_config(config: &LoggingConfig) {
    ENABLED.store(config.enabled, Ordering::Release);
    DEFAULT_LEVEL.store(config.level_enum().rank(), Ordering::Release);
    for category in LogCategory::ALL {
        let level = config
            .categories
            .get(category.as_str())
            .and_then(|value| LogLevel::parse(value))
            .map(LogLevel::rank)
            .unwrap_or(CATEGORY_INHERIT);
        CATEGORY_LEVELS[category.index()].store(level, Ordering::Release);
    }
    if let Ok(mut guard) = plugin_levels().lock() {
        guard.clear();
        for (plugin_id, value) in &config.plugins {
            if let Some(level) = LogLevel::parse(value) {
                guard.insert(plugin_id.clone(), level.rank());
            }
        }
    }
    PAYLOADS.store(config.log_payloads, Ordering::Release);
}

/// Effective level currently applied for a category (`Off` = disabled).
pub fn effective_category_level(category: LogCategory) -> LogLevel {
    if !ENABLED.load(Ordering::Acquire) {
        return LogLevel::Off;
    }
    let override_level = CATEGORY_LEVELS[category.index()].load(Ordering::Acquire);
    let rank = if override_level == CATEGORY_INHERIT {
        DEFAULT_LEVEL.load(Ordering::Acquire)
    } else {
        override_level
    };
    rank_to_level(rank)
}

fn rank_to_level(rank: u8) -> LogLevel {
    match rank {
        0 => LogLevel::Off,
        1 => LogLevel::Error,
        2 => LogLevel::Warn,
        3 => LogLevel::Info,
        4 => LogLevel::Debug,
        _ => LogLevel::Trace,
    }
}

/// Effective level for a plugin id (falls back to the `plugin` category level).
pub fn effective_plugin_level(plugin_id: &str) -> LogLevel {
    if !ENABLED.load(Ordering::Acquire) {
        return LogLevel::Off;
    }
    if let Ok(guard) = plugin_levels().lock() {
        if let Some(&rank) = guard.get(plugin_id) {
            return rank_to_level(rank);
        }
    }
    effective_category_level(LogCategory::Plugin)
}

/// Whether the file log sink master switch is enabled.
pub fn file_enabled() -> bool {
    ENABLED.load(Ordering::Acquire)
}

/// Whether payload previews should be included in detailed log lines.
pub fn payloads_enabled() -> bool {
    ENABLED.load(Ordering::Acquire) && PAYLOADS.load(Ordering::Acquire)
}

/// Fast filter check used at every call site before formatting a message.
#[inline]
pub fn enabled(category: LogCategory, level: LogLevel) -> bool {
    if level == LogLevel::Off {
        return false;
    }
    effective_category_level(category) >= level
}

#[inline]
pub fn plugin_enabled(plugin_id: &str, level: LogLevel) -> bool {
    if level == LogLevel::Off {
        return false;
    }
    effective_plugin_level(plugin_id) >= level
}

fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn dispatch(event: LogEvent) {
    if let Ok(guard) = sink_slot().lock() {
        if let Some(sink) = guard.as_ref() {
            sink(&event);
        }
    }
}

/// Emits an already-filtered log message for `category`/`level`.
pub fn emit(category: LogCategory, level: LogLevel, source: &'static str, message: String) {
    if !enabled(category, level) {
        return;
    }
    dispatch(LogEvent {
        unix_ms: now_unix_ms(),
        seq: EVENT_COUNTER.fetch_add(1, Ordering::Relaxed),
        category: category.as_str(),
        level: level.as_str(),
        source,
        plugin: None,
        message,
    });
}

/// Emits a plugin-scoped message, checking the per-plugin level first.
pub fn emit_plugin(plugin_id: &str, level: LogLevel, source: &'static str, message: String) {
    if !plugin_enabled(plugin_id, level) {
        return;
    }
    dispatch(LogEvent {
        unix_ms: now_unix_ms(),
        seq: EVENT_COUNTER.fetch_add(1, Ordering::Relaxed),
        category: LogCategory::Plugin.as_str(),
        level: level.as_str(),
        source,
        plugin: Some(plugin_id.to_string()),
        message,
    });
}

/// Emits a message tagged with the JSON payload preview setting.
pub fn payload_order() -> bool {
    payloads_enabled()
}

/// Resolves the default persistent log file path used by the launcher,
/// loader and crash watcher when `PV_LOG` is not set.
pub fn default_log_file() -> std::path::PathBuf {
    if let Some(path) = std::env::var_os("PV_LOG") {
        if !path.is_empty() {
            return std::path::PathBuf::from(path);
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return std::path::PathBuf::from(local)
            .join("PhoenixVencord")
            .join("pv-loader.log");
    }
    std::path::PathBuf::from("pv-loader.log")
}

/// Resolves the persistent config file path (`PV_CONFIG` overrides).
pub fn default_config_file() -> std::path::PathBuf {
    if let Some(path) = std::env::var_os("PV_CONFIG") {
        if !path.is_empty() {
            return std::path::PathBuf::from(path);
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return std::path::PathBuf::from(local)
            .join("PhoenixVencord")
            .join("config.toml");
    }
    std::path::PathBuf::from("config.toml")
}

/// Formats a UNIX timestamp (ms) as `YYYY-MM-DDTHH:MM:SS.mmmZ`.
pub fn format_utc_timestamp(unix_ms: u64) -> String {
    let total_secs = (unix_ms / 1000) as i64;
    let millis = (unix_ms % 1000) as u32;
    let days = total_secs.div_euclid(86_400);
    let secs_of_day = total_secs.rem_euclid(86_400);
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z"
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year, m as u32, d as u32)
}

/// Formats a log event on one line with UTC timestamp, level, category, source,
/// sequence number, optional plugin id and message.
pub fn format_event(ev: &LogEvent) -> String {
    let ts = format_utc_timestamp(ev.unix_ms);
    let lvl = ev.level.to_ascii_uppercase();
    match &ev.plugin {
        Some(plugin) => format!(
            "{ts} {lvl:<5} [{:<13}] {:<22} seq={:<6} plugin={} {}",
            ev.category, ev.source, ev.seq, plugin, ev.message
        ),
        None => format!(
            "{ts} {lvl:<5} [{:<13}] {:<22} seq={:<6} {}",
            ev.category, ev.source, ev.seq, ev.message
        ),
    }
}

/// Installs a simple append-to-file sink at `path` (used by `pv-inject`).
/// Uses a bounded channel and dedicated writer thread so callers on UI or
/// Gateway threads never block on synchronous disk I/O or per-line flushes.
pub fn install_file_sink(path: &std::path::Path) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let Some(file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .ok()
    else {
        return;
    };
    const LOG_QUEUE_CAP: usize = 4096;
    let (tx, rx) = std::sync::mpsc::sync_channel::<String>(LOG_QUEUE_CAP);
    let _ = std::thread::Builder::new()
        .name("pv-log-writer".into())
        .spawn(move || {
            use std::io::Write;
            let mut writer = std::io::BufWriter::with_capacity(64 * 1024, file);
            loop {
                match rx.recv_timeout(std::time::Duration::from_millis(250)) {
                    Ok(line) => {
                        let _ = writeln!(writer, "{line}");
                        let mut batched = 1usize;
                        while batched < 128 {
                            match rx.try_recv() {
                                Ok(next) => {
                                    let _ = writeln!(writer, "{next}");
                                    batched += 1;
                                }
                                Err(_) => break,
                            }
                        }
                        let _ = writer.flush();
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                        let _ = writer.flush();
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                        let _ = writer.flush();
                        break;
                    }
                }
            }
        });
    set_sink(Box::new(move |ev| {
        let _ = tx.try_send(format_event(ev));
    }));
}

/// Loads `[logging]` from a `config.toml`-style file and applies it to the
/// live filters. Returns the applied config when the file parsed successfully.
pub fn apply_from_config_file(path: &std::path::Path) -> Option<LoggingConfig> {
    let text = std::fs::read_to_string(path).ok()?;
    let cfg = crate::Config::from_toml(&text).ok()?;
    apply_config(&cfg.logging);
    Some(cfg.logging)
}

/// Convenience macro: lazily formats and emits a category log line.
#[macro_export]
macro_rules! pv_log {
    ($cat:expr, $lvl:expr, $src:expr, $($arg:tt)*) => {{
        if $crate::logging::enabled($cat, $lvl) {
            $crate::logging::emit(
                $cat,
                $lvl,
                $src,
                format!($($arg)*),
            );
        }
    }};
}

/// Convenience macro: lazily formats and emits a plugin-scoped log line.
#[macro_export]
macro_rules! pv_plugin_log {
    ($plugin:expr, $lvl:expr, $src:expr, $($arg:tt)*) => {{
        if $crate::logging::plugin_enabled($plugin, $lvl) {
            $crate::logging::emit_plugin(
                $plugin,
                $lvl,
                $src,
                format!($($arg)*),
            );
        }
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_levels_and_defaults() {
        let cfg = LoggingConfig::default();
        assert!(cfg.enabled);
        assert_eq!(cfg.level_enum(), LogLevel::Info);
        assert_eq!(cfg.category_level_enum(LogCategory::Gateway), LogLevel::Info);
        assert_eq!(LogLevel::parse("TRACE"), Some(LogLevel::Trace));
        assert_eq!(LogLevel::parse("off"), Some(LogLevel::Off));
        assert_eq!(LogLevel::parse("nope"), None);
    }

    #[test]
    fn category_and_plugin_overrides_apply() {
        let mut cfg = LoggingConfig::default();
        cfg.categories.insert("gateway".into(), "trace".into());
        cfg.categories.insert("memory".into(), "off".into());
        cfg.plugins.insert("messageLogger".into(), "debug".into());
        assert_eq!(cfg.category_level_enum(LogCategory::Gateway), LogLevel::Trace);
        assert_eq!(cfg.category_level_enum(LogCategory::Memory), LogLevel::Off);
        assert_eq!(cfg.plugin_level_enum("messageLogger"), LogLevel::Debug);
        assert_eq!(cfg.plugin_level_enum("clearURLs"), LogLevel::Info);
        cfg.enabled = false;
        assert_eq!(cfg.category_level_enum(LogCategory::Gateway), LogLevel::Off);
        assert_eq!(cfg.plugin_level_enum("messageLogger"), LogLevel::Off);
    }

    #[test]
    fn runtime_filters_and_sink_capture() {
        let captured: std::sync::Arc<Mutex<Vec<String>>> =
            std::sync::Arc::new(Mutex::new(Vec::new()));
        let sink_capture = captured.clone();
        set_sink(Box::new(move |ev| {
            sink_capture
                .lock()
                .unwrap()
                .push(format!("{}|{}|{:?}|{}", ev.level, ev.category, ev.plugin, ev.message));
        }));

        let mut cfg = LoggingConfig::default();
        cfg.level = "info".into();
        cfg.categories.insert("hook".into(), "trace".into());
        cfg.categories.insert("memory".into(), "off".into());
        cfg.plugins.insert("demo".into(), "debug".into());
        apply_config(&cfg);

        assert!(enabled(LogCategory::Core, LogLevel::Info));
        assert!(!enabled(LogCategory::Core, LogLevel::Debug));
        assert!(enabled(LogCategory::Hook, LogLevel::Trace));
        assert!(!enabled(LogCategory::Memory, LogLevel::Error));
        assert!(plugin_enabled("demo", LogLevel::Debug));
        assert!(!plugin_enabled("other", LogLevel::Debug));

        emit(LogCategory::Core, LogLevel::Debug, "test", "hidden".into());
        emit(LogCategory::Hook, LogLevel::Trace, "test", "visible".into());
        emit(LogCategory::Memory, LogLevel::Error, "test", "memory-off".into());
        emit_plugin("demo", LogLevel::Debug, "test", "plugin-line".into());
        emit_plugin("other", LogLevel::Debug, "test", "plugin-hidden".into());

        let lines = captured.lock().unwrap().clone();
        assert_eq!(lines.len(), 2, "unexpected lines: {lines:?}");
        assert!(lines.iter().any(|l| l.contains("visible")));
        assert!(lines.iter().any(|l| l.contains("plugin-line")));
    }

    #[test]
    fn timestamps_format_known_dates() {
        assert_eq!(format_utc_timestamp(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(
            format_utc_timestamp(1_767_225_600_123),
            "2026-01-01T00:00:00.123Z"
        );
    }

    #[test]
    fn event_format_contains_structured_fields() {
        let ev = LogEvent {
            unix_ms: 0,
            seq: 7,
            category: LogCategory::Gateway.as_str(),
            level: LogLevel::Debug.as_str(),
            source: "pv-core/chain",
            plugin: Some("messageLogger".into()),
            message: "dispatch event=MESSAGE_UPDATE".into(),
        };
        let line = format_event(&ev);
        assert!(line.starts_with("1970-01-01T00:00:00.000Z DEBUG"));
        assert!(line.contains("[gateway"));
        assert!(line.contains("seq=7"));
        assert!(line.contains("plugin=messageLogger"));
        assert!(line.contains("dispatch event=MESSAGE_UPDATE"));
    }
}
