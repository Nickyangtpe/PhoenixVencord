//! Plugin trait, metadata, settings schema, and host interface.

use crate::event::{Event, EventKind, Verdict};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingKind {
    Bool,
    String,
    Integer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SettingValue {
    Bool(bool),
    Integer(i64),
    String(String),
}

impl SettingValue {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Integer(n) => Some(*n),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingDef {
    pub key: &'static str,
    pub description: &'static str,
    pub default: SettingValue,
}

#[derive(Debug, Clone)]
pub struct PluginMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub vencord_source: &'static str,
    pub required: bool,
    pub settings: &'static [SettingDef],
}

/// Host capabilities exposed to a plugin during `on_event`.
pub trait Host {
    fn get_setting(&self, key: &str) -> Option<SettingValue>;
    fn get_bool(&self, key: &str, default: bool) -> bool {
        self.get_setting(key).and_then(|v| v.as_bool()).unwrap_or(default)
    }
    fn get_str(&self, key: &str, default: &str) -> String {
        self.get_setting(key)
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_else(|| default.to_string())
    }
    fn get_i64(&self, key: &str, default: i64) -> i64 {
        self.get_setting(key).and_then(|v| v.as_i64()).unwrap_or(default)
    }
    fn kv_get(&self, key: &str) -> Option<&Value>;
    fn kv_set(&mut self, key: String, value: Value);
    fn kv_remove(&mut self, key: &str) -> Option<Value>;
    fn log(&mut self, level: &str, msg: &str);
}

pub trait Plugin: Send + Sync {
    fn meta(&self) -> &PluginMeta;
    /// Optional discrete choices for a String setting key (rendered as clickable pills in UI).
    fn setting_choices(&self, _key: &str) -> &'static [&'static str] {
        &[]
    }
    /// Optional `(min, max, step)` bounds for an Integer setting key (rendered as `[-]` / `[+]`).
    fn setting_range(&self, _key: &str) -> Option<(i64, i64, i64)> {
        None
    }
    fn wants(&self, kind: &EventKind<'_>) -> bool;
    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict;

    /// Optional context menu items contributed by this plugin.
    fn context_menu_items(&self, _target: &crate::ui::ContextMenuTarget) -> Vec<crate::ui::ContextMenuItem> {
        Vec::new()
    }
}
