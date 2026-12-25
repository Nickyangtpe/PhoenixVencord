//! Plugin trait, metadata, settings schema, and host interface.

use crate::chain::NotificationKind;
use crate::event::{Event, EventKind, HttpMethod, Verdict};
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

#[derive(Debug, Clone, Copy)]
pub struct PluginAction {
    pub id: &'static str,
    pub label: &'static str,
    pub danger: bool,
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
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| default.to_string())
    }
    fn get_i64(&self, key: &str, default: i64) -> i64 {
        self.get_setting(key).and_then(|v| v.as_i64()).unwrap_or(default)
    }
    fn kv_get(&self, key: &str) -> Option<&Value>;
    fn kv_set(&mut self, key: String, value: Value);
    fn kv_remove(&mut self, key: &str) -> Option<Value>;
    fn log(&mut self, level: &str, msg: &str);
    fn notify(&mut self, _title: &str, _body: &str, _kind: NotificationKind) {}
    fn queue_rest(&mut self, _method: HttpMethod, _route: &str, _body: Option<Value>) {}
}

pub trait Plugin: Send + Sync {
    fn meta(&self) -> &PluginMeta;
    /// Optional discrete choices for a String setting key (rendered as clickable pills in UI).
    fn setting_choices(&self, _key: &str) -> &'static [&'static str] {
        &[]
    }
    /// Optional display labels corresponding to `setting_choices(key)` (e.g. `"Red text"` for `"text"`).
    fn setting_choice_labels(&self, _key: &str) -> &'static [&'static str] {
        &[]
    }
    /// Whether changing `key` requires a restart to take full effect.
    fn setting_restart_needed(&self, _key: &str) -> bool {
        false
    }
    /// Optional `(min, max, step)` bounds for an Integer setting key (rendered as `[-]` / `[+]`).
    fn setting_range(&self, _key: &str) -> Option<(i64, i64, i64)> {
        None
    }
    /// Optional interactive UI action buttons shown in this plugin's settings card.
    fn plugin_actions(&self) -> Vec<PluginAction> {
        Vec::new()
    }
    /// Handles a click on a `PluginAction` button from the plugin settings card.
    fn on_plugin_action(&self, _host: &mut dyn Host, _action_id: &str) {}
    fn wants(&self, kind: &EventKind<'_>) -> bool;
    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict;

    /// Optional context menu items contributed by this plugin.
    fn context_menu_items(&self, _target: &crate::ui::ContextMenuTarget) -> Vec<crate::ui::ContextMenuItem> {
        Vec::new()
    }
    /// Optional handler for context menu item clicks with full `Host` access.
    /// Returns `true` if handled (suppresses fallback `item.on_click`).
    fn on_context_menu_action(
        &self,
        _host: &mut dyn Host,
        _action_id: &str,
        _target: &crate::ui::ContextMenuTarget,
    ) -> bool {
        false
    }
}
