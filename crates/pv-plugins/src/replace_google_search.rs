//! ReplaceGoogleSearch — adds a "Search Message" context menu action that searches
//! the message text using your preferred search engine (DuckDuckGo, Brave, Bing, etc.).
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/replaceGoogleSearch/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    open_external_url, ContextMenuItem, ContextMenuKind, ContextMenuTarget, Event, EventKind, Host,
    NotificationKind, Plugin, PluginMeta, SettingDef, SettingValue, Verdict,
};
use serde_json::Value;
use std::sync::Arc;

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "engine",
        description: "Search engine to open",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "customEngineUrl",
        description: "Custom search engine URL prefix (optional)",
        default: SettingValue::String(String::new()),
    },
];

static META: PluginMeta = PluginMeta {
    id: "replaceGoogleSearch",
    name: "ReplaceGoogleSearch",
    description: "Adds a message context menu search action with configurable search engine",
    vencord_source: "../Vencord/src/plugins/replaceGoogleSearch/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct ReplaceGoogleSearch;

pub fn search_engine_prefix(engine: &str) -> (&'static str, &'static str) {
    match engine.trim().to_ascii_lowercase().as_str() {
        "google" => ("Google", "https://www.google.com/search?q="),
        "brave" => ("Brave", "https://search.brave.com/search?q="),
        "bing" => ("Bing", "https://www.bing.com/search?q="),
        "yahoo" => ("Yahoo", "https://search.yahoo.com/search?p="),
        "yandex" => ("Yandex", "https://yandex.com/search/?text="),
        "github" => ("GitHub", "https://github.com/search?q="),
        "reddit" => ("Reddit", "https://www.reddit.com/search?q="),
        "wikipedia" => ("Wikipedia", "https://wikipedia.org/w/index.php?search="),
        "startpage" => ("Startpage", "https://www.startpage.com/sp/search?query="),
        "kagi" => ("Kagi", "https://kagi.com/search?q="),
        _ => ("DuckDuckGo", "https://duckduckgo.com/?q="),
    }
}

fn encode_query(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() * 2);
    for &b in raw.trim().as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push('%');
            out.push(char::from_digit((b >> 4) as u32, 16).unwrap_or('0').to_ascii_uppercase());
            out.push(char::from_digit((b & 0x0F) as u32, 16).unwrap_or('0').to_ascii_uppercase());
        }
    }
    out
}

impl Plugin for ReplaceGoogleSearch {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_choices(&self, key: &str) -> &'static [&'static str] {
        match key {
            "engine" => &[
                "duckduckgo",
                "google",
                "brave",
                "bing",
                "yahoo",
                "yandex",
                "github",
                "reddit",
                "wikipedia",
                "startpage",
                "kagi",
            ],
            _ => &[],
        }
    }

    fn setting_choice_labels(&self, key: &str) -> &'static [&'static str] {
        match key {
            "engine" => &[
                "DuckDuckGo",
                "Google",
                "Brave",
                "Bing",
                "Yahoo",
                "Yandex",
                "GitHub",
                "Reddit",
                "Wikipedia",
                "Startpage",
                "Kagi",
            ],
            _ => &[],
        }
    }

    fn wants(&self, _kind: &EventKind<'_>) -> bool {
        false
    }

    fn on_event(&self, _host: &mut dyn Host, _event: Event<'_>) -> Verdict {
        Verdict::Pass
    }

    fn context_menu_items(&self, target: &ContextMenuTarget) -> Vec<ContextMenuItem> {
        if target.kind != ContextMenuKind::Message {
            return Vec::new();
        }
        let Some(msg_id) = target.id.filter(|&id| id != 0) else {
            return Vec::new();
        };
        let Some(msg) = crate::entity_cache::get_message(msg_id) else {
            return Vec::new();
        };
        let Some(text) = msg
            .get("content")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            return Vec::new();
        };
        let query = text.to_string();
        vec![ContextMenuItem {
            id: "vc_search_text",
            label: crate::i18n::tr_ctx_search_text().to_string(),
            danger: false,
            on_click: Arc::new(move |_| {
                let (_, prefix) = search_engine_prefix("duckduckgo");
                let _ = open_external_url(&format!("{prefix}{}", encode_query(&query)));
            }),
        }]
    }

    fn on_context_menu_action(
        &self,
        host: &mut dyn Host,
        action_id: &str,
        target: &ContextMenuTarget,
    ) -> bool {
        if action_id != "vc_search_text" || target.kind != ContextMenuKind::Message {
            return false;
        }
        let Some(msg_id) = target.id.filter(|&id| id != 0) else {
            return false;
        };
        let Some(msg) = crate::entity_cache::get_message(msg_id) else {
            return false;
        };
        let Some(text) = msg
            .get("content")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            return false;
        };
        let custom = host.get_str("customEngineUrl", "");
        let (name, url) = if custom.trim().starts_with("http") {
            ("Custom", format!("{}{}", custom.trim(), encode_query(text)))
        } else {
            let pref = host.get_str("engine", "duckduckgo");
            let (n, prefix) = search_engine_prefix(&pref);
            (n, format!("{prefix}{}", encode_query(text)))
        };
        if open_external_url(&url) {
            host.notify(
                crate::i18n::plugin_name("replaceGoogleSearch", "ReplaceGoogleSearch"),
                &crate::i18n::tr_search_text_opened(name),
                NotificationKind::Info,
            );
        } else {
            host.notify(
                crate::i18n::plugin_name("replaceGoogleSearch", "ReplaceGoogleSearch"),
                &crate::i18n::tr_search_open_failed(name),
                NotificationKind::Warning,
            );
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_query_with_selected_engine() {
        let (name, prefix) = search_engine_prefix("brave");
        assert_eq!(name, "Brave");
        assert_eq!(
            format!("{prefix}{}", encode_query("hello world!")),
            "https://search.brave.com/search?q=hello+world%21"
        );
    }
}
