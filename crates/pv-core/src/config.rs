//! TOML configuration for PhoenixVencord plugins.

use crate::logging::LoggingConfig;
use crate::plugin::SettingValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThemeConfig {
    /// Optional base theme override: "dark", "light", "darker", or "midnight".
    #[serde(default)]
    pub base_theme: Option<String>,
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

/// Parse `#RRGGBB` or `#RRGGBBAA` (leading `#` optional) into packed `0xRRGGBBAA`.
pub fn parse_hex_rgba(input: &str) -> Option<u32> {
    let hex = input.trim().strip_prefix('#').unwrap_or(input.trim());
    match hex.len() {
        6 => {
            let rgb = u32::from_str_radix(hex, 16).ok()?;
            Some((rgb << 8) | 0xFF)
        }
        8 => u32::from_str_radix(hex, 16).ok(),
        _ => None,
    }
}

/// Extract `--<token>: #RRGGBB[AA];` CSS custom properties into a `token -> 0xRRGGBBAA` map.
pub fn parse_css_color_vars(css: &str) -> BTreeMap<String, u32> {
    let mut out = BTreeMap::new();
    // Strip /* ... */ block comments.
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

    for decl in clean.split(';') {
        let Some(pos) = decl.find("--") else {
            continue;
        };
        let after = &decl[pos + 2..];
        let Some((name, val)) = after.split_once(':') else {
            continue;
        };
        let name = name.trim();
        let val = val.trim().trim_end_matches("!important").trim();
        if name.is_empty() {
            continue;
        }
        if let Some(rgba) = parse_hex_rgba(val) {
            out.insert(name.to_string(), rgba);
        }
    }
    out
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
}

impl Default for NotificationsConfig {
    fn default() -> Self {
        Self {
            style: "not-focused".to_string(),
            position: "bottom-right".to_string(),
            timeout_ms: 5000,
            log_limit: 50,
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
}
