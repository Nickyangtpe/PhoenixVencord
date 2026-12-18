//! TOML configuration for PhoenixVencord plugins.

use crate::plugin::SettingValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThemeConfig {
    /// Optional base theme override: "dark", "light", "darker", or "midnight".
    #[serde(default)]
    pub base_theme: Option<String>,
    /// Optional primary accent hex color (e.g. "#5865f2").
    #[serde(default)]
    pub accent_hex: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub plugins: BTreeMap<String, PluginConfig>,
    #[serde(default)]
    pub theme: ThemeConfig,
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
}
