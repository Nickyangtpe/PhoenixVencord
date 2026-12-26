//! HideMedia (folder `hideAttachments`) — hide attachments, embeds, stickers and
//! components for individual messages via the message context menu, matching
//! upstream Vencord's per-message toggle behavior.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/hideAttachments/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from upstream:
//! - Phoenix cannot patch the GPUI message renderer from the plugin layer yet, so
//!   hidden media is stripped from incoming gateway dispatches and from the local
//!   entity cache (saved for restoring when toggled back on).
//! - The upstream hover-bar popover button is exposed here as a message context-menu
//!   item (`Hide Media` / `Show Media`).
//! - Hidden message IDs live in the plugin's in-memory state for the session instead
//!   of Vencord's persistent DataStore.

use pv_core::{
    ContextMenuItem, ContextMenuKind, ContextMenuTarget, Event, EventKind, Host, Plugin,
    PluginMeta, Verdict,
};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};

static META: PluginMeta = PluginMeta {
    id: "hideAttachments",
    name: "HideMedia",
    description: "Hide attachments and embeds for individual messages via hover button",
    vencord_source: "../Vencord/src/plugins/hideAttachments/index.tsx",
    required: false,
    settings: &[],
};

pub struct HideAttachments;

fn hidden_ids() -> &'static Mutex<HashSet<String>> {
    static HIDDEN: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    HIDDEN.get_or_init(|| Mutex::new(HashSet::new()))
}

fn saved_media() -> &'static Mutex<HashMap<String, Value>> {
    static SAVED: OnceLock<Mutex<HashMap<String, Value>>> = OnceLock::new();
    SAVED.get_or_init(|| Mutex::new(HashMap::new()))
}

fn is_hidden(id: &str) -> bool {
    hidden_ids()
        .lock()
        .map(|set| set.contains(id))
        .unwrap_or(false)
}

fn has_media(msg: &Value) -> bool {
    let has_any = |key: &str| {
        msg.get(key)
            .and_then(Value::as_array)
            .is_some_and(|a| !a.is_empty())
    };
    if ["attachments", "embeds", "sticker_items", "components"]
        .iter()
        .any(|key| has_any(key))
    {
        return true;
    }
    msg.get("message_snapshots")
        .and_then(Value::as_array)
        .is_some_and(|snaps| snaps.iter().any(|s| has_media(s.get("message").unwrap_or(s))))
}

fn strip_media_from_object(obj: &mut Map<String, Value>) -> Option<Map<String, Value>> {
    let mut stripped = Map::new();
    for key in ["attachments", "embeds", "sticker_items", "components"] {
        let Some(value) = obj.get(key) else {
            continue;
        };
        let non_empty = value.as_array().is_some_and(|a| !a.is_empty());
        if non_empty {
            if let Some(removed) = obj.remove(key) {
                stripped.insert(key.to_string(), removed);
            }
        }
    }
    if let Some(snaps) = obj.get("message_snapshots").and_then(Value::as_array) {
        if snaps.iter().any(|s| has_media(s.get("message").unwrap_or(s))) {
            if let Some(removed) = obj.remove("message_snapshots") {
                stripped.insert("message_snapshots".to_string(), removed);
            }
        }
    }
    if stripped.is_empty() {
        None
    } else {
        Some(stripped)
    }
}

fn merge_saved_media(id: &str, stripped: Map<String, Value>) {
    if let Ok(mut saved) = saved_media().lock() {
        let entry = saved
            .entry(id.to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if let Some(obj) = entry.as_object_mut() {
            for (k, v) in stripped {
                obj.insert(k, v);
            }
        }
    }
}

fn message_id(target: &ContextMenuTarget) -> Option<String> {
    target.id.filter(|&id| id != 0).map(|id| id.to_string())
}

impl Plugin for HideAttachments {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "MESSAGE_CREATE" | "MESSAGE_UPDATE"
            }
        )
    }

    fn on_event(&self, _host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch { d, .. } = event else {
            return Verdict::Pass;
        };
        let Some(id) = d
            .get("id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
        else {
            return Verdict::Pass;
        };
        if !is_hidden(&id) {
            return Verdict::Pass;
        }
        let Some(obj) = d.as_object_mut() else {
            return Verdict::Pass;
        };
        if let Some(stripped) = strip_media_from_object(obj) {
            merge_saved_media(&id, stripped);
            Verdict::Changed
        } else {
            Verdict::Pass
        }
    }

    fn context_menu_items(&self, target: &ContextMenuTarget) -> Vec<ContextMenuItem> {
        if target.kind != ContextMenuKind::Message {
            return Vec::new();
        }
        let Some(id) = message_id(target) else {
            return Vec::new();
        };
        let hidden = is_hidden(&id);
        if !hidden {
            let Some(msg) = crate::entity_cache::get_message(id.parse().unwrap_or(0)) else {
                return Vec::new();
            };
            if !has_media(&msg) {
                return Vec::new();
            }
        }
        vec![ContextMenuItem {
            id: "vc_hide_media",
            label: if hidden {
                crate::i18n::tr_ctx_show_media().to_string()
            } else {
                crate::i18n::tr_ctx_hide_media().to_string()
            },
            danger: false,
            on_click: Arc::new(|_| {}),
        }]
    }

    fn on_context_menu_action(
        &self,
        _host: &mut dyn Host,
        action_id: &str,
        target: &ContextMenuTarget,
    ) -> bool {
        if action_id != "vc_hide_media" || target.kind != ContextMenuKind::Message {
            return false;
        }
        let Some(id) = message_id(target) else {
            return true;
        };
        let was_hidden = if let Ok(mut set) = hidden_ids().lock() {
            if set.contains(&id) {
                set.remove(&id);
                true
            } else {
                set.insert(id.clone());
                false
            }
        } else {
            return true;
        };

        let numeric_id = id.parse::<u64>().unwrap_or(0);
        if was_hidden {
            if let Ok(mut saved) = saved_media().lock() {
                if let Some(media) = saved.remove(&id) {
                    crate::entity_cache::restore_message_media(numeric_id, &media);
                }
            }
        } else if let Some(media) = crate::entity_cache::strip_message_media(numeric_id) {
            if let Ok(mut saved) = saved_media().lock() {
                saved.insert(id, media);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn hides_only_marked_messages_on_dispatch() {
        hidden_ids().lock().unwrap().insert("777".to_string());
        let mut cfg = Config::default();
        cfg.set_enabled("hideAttachments", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(HideAttachments)]);

        let mut hidden = json!({
            "id": "777",
            "attachments": [{ "id": "1", "filename": "a.png" }],
            "embeds": [{ "title": "x" }]
        });
        let out = chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut hidden);
        assert_eq!(out, ChainOutcome::Changed);
        assert!(hidden.get("attachments").is_none());
        assert!(hidden.get("embeds").is_none());

        let mut visible = json!({
            "id": "888",
            "attachments": [{ "id": "2", "filename": "b.png" }]
        });
        let out = chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut visible);
        assert_eq!(out, ChainOutcome::Pass);
        assert_eq!(visible["attachments"].as_array().unwrap().len(), 1);
        hidden_ids().lock().unwrap().remove("777");
    }

    #[test]
    fn context_menu_toggles_media_and_restores_cache() {
        pv_core::i18n::set_manual_language(Some("en"));
        crate::entity_cache::seed_for_test(
            "MESSAGE_CREATE",
            &json!({
                "id": "777002",
                "channel_id": "444002",
                "attachments": [{ "id": "1", "filename": "a.png" }]
            }),
        );
        let plugin = HideAttachments;
        let target = ContextMenuTarget {
            kind: ContextMenuKind::Message,
            id: Some(777002),
            secondary_id: Some(444002),
        };
        let items = plugin.context_menu_items(&target);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label, "Hide Media");

        let mut cfg = Config::default();
        cfg.set_enabled("hideAttachments", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(HideAttachments)]);
        assert!(chain.dispatch_context_menu_action(
            &mut state,
            "hideAttachments",
            "vc_hide_media",
            &target
        ));
        assert!(crate::entity_cache::get_message(777002)
            .unwrap()
            .get("attachments")
            .is_none());
        assert!(chain.dispatch_context_menu_action(
            &mut state,
            "hideAttachments",
            "vc_hide_media",
            &target
        ));
        assert_eq!(
            crate::entity_cache::get_message(777002)
                .unwrap()["attachments"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn message_update_merges_saved_media_and_uncached_hidden_shows_unhide() {
        pv_core::i18n::set_manual_language(Some("en"));
        let msg_id = "777999";
        hidden_ids().lock().unwrap().insert(msg_id.to_string());

        let mut cfg = Config::default();
        cfg.set_enabled("hideAttachments", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(HideAttachments)]);

        let mut update = json!({
            "id": msg_id,
            "embeds": [{ "title": "added later" }]
        });
        assert_eq!(
            chain.run_dispatch(&mut host, "MESSAGE_UPDATE", &mut update),
            ChainOutcome::Changed
        );
        assert!(update.get("embeds").is_none());

        let saved = saved_media().lock().unwrap().get(msg_id).cloned().unwrap();
        assert_eq!(saved["embeds"].as_array().unwrap().len(), 1);

        // Uncached hidden message still offers Show Media so the user can unhide it.
        let target = ContextMenuTarget {
            kind: ContextMenuKind::Message,
            id: Some(777999),
            secondary_id: None,
        };
        let items = HideAttachments.context_menu_items(&target);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label, "Show Media");

        hidden_ids().lock().unwrap().remove(msg_id);
        saved_media().lock().unwrap().remove(msg_id);
    }
}
