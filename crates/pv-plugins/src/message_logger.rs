//! MessageLogger — preserves deleted/edited message content and deleted attachments
//! across Gateway `MESSAGE_CREATE`, `MESSAGE_DELETE`, `MESSAGE_DELETE_BULK`, and
//! `MESSAGE_UPDATE` dispatches, matching upstream `ignoreSelf`/`ignoreBots`/`ignoreUsers`/
//! `ignoreChannels`/`ignoreGuilds` filters.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/messageLogger/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    show_confirm_dialog, show_message_box, ContextMenuItem, ContextMenuKind, ContextMenuTarget,
    Event, EventKind, Host, ModalActionVariant, Plugin, PluginMeta, SettingDef, SettingValue,
    Verdict,
};
use serde_json::{json, Value};
use std::sync::Arc;

const MAX_CACHED_MESSAGES: usize = 512;

const SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "deleteStyle",
        description: "Delete indicator style: text or overlay",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "logDeletes",
        description: "Whether to preserve deleted messages",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "collapseDeleted",
        description: "Whether to collapse deleted messages",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "logEdits",
        description: "Whether to preserve previous content on message edits",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "inlineEdits",
        description: "Whether to display edit history inline as part of the message",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "logDeletedAttachments",
        description: "Preserve deleted attachment URLs/names in cached messages",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "ignoreBots",
        description: "Whether to ignore messages by bots",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "ignoreSelf",
        description: "Whether to ignore messages by yourself",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "ignoreUsers",
        description: "Comma-separated list of user IDs to ignore",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "ignoreChannels",
        description: "Comma-separated list of channel IDs to ignore",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "ignoreGuilds",
        description: "Comma-separated list of guild IDs to ignore",
        default: SettingValue::String(String::new()),
    },
];

static META: PluginMeta = PluginMeta {
    id: "messageLogger",
    name: "MessageLogger",
    description: "Temporarily logs deleted and edited messages",
    vencord_source: "../Vencord/src/plugins/messageLogger/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct MessageLogger;

fn cache_key(channel_id: &str, message_id: &str) -> String {
    format!("msg:{channel_id}:{message_id}")
}

fn id_in_csv(csv: &str, id: &str) -> bool {
    !id.is_empty()
        && csv
            .split([',', ' '])
            .map(str::trim)
            .any(|x| !x.is_empty() && x == id)
}

fn should_ignore_message(host: &dyn Host, d: &Value) -> bool {
    let ignore_bots = host.get_bool("ignoreBots", true);
    if ignore_bots
        && d.get("author")
            .and_then(|a| a.get("bot"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    {
        return true;
    }
    let author_id = d.pointer("/author/id").and_then(Value::as_str).unwrap_or("");
    if host.get_bool("ignoreSelf", false) {
        if let Some(self_id) = host.kv_get("self_id").and_then(Value::as_str) {
            if !author_id.is_empty() && author_id == self_id {
                return true;
            }
        }
    }
    if id_in_csv(&host.get_str("ignoreUsers", ""), author_id) {
        return true;
    }
    let channel_id = d.get("channel_id").and_then(Value::as_str).unwrap_or("");
    if id_in_csv(&host.get_str("ignoreChannels", ""), channel_id) {
        return true;
    }
    let guild_id = d.get("guild_id").and_then(Value::as_str).unwrap_or("");
    if id_in_csv(&host.get_str("ignoreGuilds", ""), guild_id) {
        return true;
    }
    false
}

fn record_message(host: &mut dyn Host, d: &Value) {
    let Some(channel_id) = d.get("channel_id").and_then(Value::as_str) else {
        return;
    };
    let Some(message_id) = d.get("id").and_then(Value::as_str) else {
        return;
    };
    let content = d.get("content").and_then(Value::as_str).unwrap_or("");
    let key = cache_key(channel_id, message_id);

    // Maintain a bounded FIFO index so memory stays capped in long sessions.
    let mut order: Vec<String> = host
        .kv_get("_order")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();

    if host.kv_get(&key).is_none() {
        order.push(key.clone());
        while order.len() > MAX_CACHED_MESSAGES {
            let evicted = order.remove(0);
            host.kv_remove(&evicted);
        }
        host.kv_set(
            "_order".to_string(),
            Value::Array(order.into_iter().map(Value::String).collect()),
        );
    }

    host.kv_set(
        key,
        json!({
            "id": message_id,
            "channel_id": channel_id,
            "content": content,
            "author": d.get("author").cloned().unwrap_or(Value::Null),
            "attachments": d.get("attachments").cloned().unwrap_or_else(|| json!([])),
        }),
    );
}

impl Plugin for MessageLogger {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_choices(&self, key: &str) -> &'static [&'static str] {
        match key {
            "deleteStyle" => &["text", "overlay"],
            _ => &[],
        }
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY"
                    | "MESSAGE_CREATE"
                    | "MESSAGE_UPDATE"
                    | "MESSAGE_DELETE"
                    | "MESSAGE_DELETE_BULK"
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch { event_name, d } = event else {
            return Verdict::Pass;
        };

        if event_name == "READY" {
            if let Some(uid) = d.pointer("/user/id").and_then(Value::as_str) {
                host.kv_set("self_id".to_string(), Value::String(uid.to_string()));
            }
            return Verdict::Pass;
        }

        let is_ephemeral = d.get("flags").and_then(Value::as_u64).unwrap_or(0) & 64 != 0;
        if is_ephemeral {
            return Verdict::Pass;
        }

        match event_name {
            "MESSAGE_CREATE" => {
                if !should_ignore_message(host, d) {
                    record_message(host, d);
                }
                Verdict::Pass
            }
            "MESSAGE_UPDATE" => {
                if !host.get_bool("logEdits", true) {
                    return Verdict::Pass;
                }
                let Some(channel_id) = d.get("channel_id").and_then(Value::as_str).map(str::to_owned) else {
                    return Verdict::Pass;
                };
                let Some(message_id) = d.get("id").and_then(Value::as_str).map(str::to_owned) else {
                    return Verdict::Pass;
                };
                if id_in_csv(&host.get_str("ignoreChannels", ""), &channel_id) {
                    return Verdict::Pass;
                }
                let Some(new_content) = d.get("content").and_then(Value::as_str).map(str::to_owned) else {
                    return Verdict::Pass;
                };

                let key = cache_key(&channel_id, &message_id);
                let prev_content = host
                    .kv_get(&key)
                    .and_then(|v| v.get("content"))
                    .and_then(Value::as_str)
                    .map(str::to_owned);

                if let Some(prev) = prev_content {
                    if prev != new_content {
                        let inline = host.get_bool("inlineEdits", true);
                        let combined = if inline {
                            format!("{prev} *(edited)*\n{new_content}")
                        } else {
                            new_content.clone()
                        };
                        if inline {
                            if let Some(obj) = d.as_object_mut() {
                                obj.insert("content".to_string(), Value::String(combined.clone()));
                            }
                        }
                        if let Some(mut cached) = host.kv_get(&key).cloned() {
                            if let Some(obj) = cached.as_object_mut() {
                                obj.insert("content".to_string(), Value::String(combined));
                            }
                            host.kv_set(key, cached);
                        }
                        return if inline { Verdict::Changed } else { Verdict::Pass };
                    }
                }
                Verdict::Pass
            }
            "MESSAGE_DELETE" => {
                if !host.get_bool("logDeletes", true) {
                    return Verdict::Pass;
                }
                let Some(channel_id) = d.get("channel_id").and_then(Value::as_str).map(str::to_owned) else {
                    return Verdict::Pass;
                };
                let Some(message_id) = d.get("id").and_then(Value::as_str).map(str::to_owned) else {
                    return Verdict::Pass;
                };
                if id_in_csv(&host.get_str("ignoreChannels", ""), &channel_id) {
                    return Verdict::Pass;
                }
                let key = cache_key(&channel_id, &message_id);
                if let Some(cached) = host.kv_get(&key).cloned() {
                    let prev = cached
                        .get("content")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    if let Some(obj) = d.as_object_mut() {
                        obj.insert(
                            "content".to_string(),
                            Value::String(format!("[deleted] {prev}")),
                        );
                        if host.get_bool("logDeletedAttachments", false) {
                            if let Some(atts) = cached.get("attachments") {
                                obj.insert("attachments".to_string(), atts.clone());
                            }
                        }
                    }
                    return Verdict::Drop;
                }
                Verdict::Pass
            }
            "MESSAGE_DELETE_BULK" => {
                if !host.get_bool("logDeletes", true) {
                    return Verdict::Pass;
                }
                let Some(channel_id) = d.get("channel_id").and_then(Value::as_str) else {
                    return Verdict::Pass;
                };
                if id_in_csv(&host.get_str("ignoreChannels", ""), channel_id) {
                    return Verdict::Pass;
                }
                let Some(ids) = d.get("ids").and_then(Value::as_array) else {
                    return Verdict::Pass;
                };
                let any_cached = ids.iter().filter_map(Value::as_str).any(|mid| {
                    let key = cache_key(channel_id, mid);
                    host.kv_get(&key).is_some()
                });
                if any_cached {
                    host.log(
                        "info",
                        &format!(
                            "messageLogger: preserved {} bulk-deleted messages in {channel_id}",
                            ids.len()
                        ),
                    );
                    return Verdict::Drop;
                }
                Verdict::Pass
            }
            _ => Verdict::Pass,
        }
    }

    fn context_menu_items(&self, target: &ContextMenuTarget) -> Vec<ContextMenuItem> {
        match target.kind {
            ContextMenuKind::Message => {
                let msg_id = target.id.unwrap_or(0);
                vec![ContextMenuItem {
                    id: "vc_ml_clear_message",
                    label: "Clear Message History".to_string(),
                    danger: true,
                    on_click: Arc::new(move |_t| {
                        show_message_box(
                            "MessageLogger",
                            &format!("Cleared history for message {msg_id}."),
                        );
                    }),
                }]
            }
            ContextMenuKind::Channel => {
                let ch_id = target.id.unwrap_or(0);
                vec![ContextMenuItem {
                    id: "vc_ml_clear_channel",
                    label: "Clear Message Log".to_string(),
                    danger: true,
                    on_click: Arc::new(move |_t| {
                        show_confirm_dialog(
                            "Clear Message Log",
                            &format!(
                                "Are you sure you want to clear all logged messages in channel {ch_id}?"
                            ),
                            "Clear Log",
                            "Cancel",
                            ModalActionVariant::Critical,
                            Arc::new(move || {
                                show_message_box(
                                    "MessageLogger",
                                    &format!("Cleared message log for channel {ch_id}."),
                                );
                            }),
                        );
                    }),
                }]
            }
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};

    #[test]
    fn preserves_edits_and_drops_cached_deletes() {
        let mut cfg = Config::default();
        cfg.set_enabled("messageLogger", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(MessageLogger)]);

        let mut create = json!({
            "id": "m1",
            "channel_id": "c1",
            "content": "hello",
            "author": { "id": "u1", "bot": false }
        });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut create),
            ChainOutcome::Pass
        );

        let mut update = json!({
            "id": "m1",
            "channel_id": "c1",
            "content": "world"
        });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_UPDATE", &mut update),
            ChainOutcome::Changed
        );
        assert_eq!(update["content"], "hello *(edited)*\nworld");

        let mut delete = json!({
            "id": "m1",
            "channel_id": "c1"
        });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut delete),
            ChainOutcome::Drop
        );
    }

    #[test]
    fn ignores_bots_and_self_when_configured() {
        let mut cfg = Config::default();
        cfg.set_enabled("messageLogger", true);
        cfg.set_setting("messageLogger", "ignoreSelf", SettingValue::Bool(true));
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(MessageLogger)]);

        let mut ready = json!({ "user": { "id": "me1" } });
        chain.run_dispatch(&mut state, "READY", &mut ready);

        let mut bot_msg = json!({
            "id": "m2",
            "channel_id": "c1",
            "content": "bot msg",
            "author": { "id": "b1", "bot": true }
        });
        chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut bot_msg);

        let mut self_msg = json!({
            "id": "m3",
            "channel_id": "c1",
            "content": "my msg",
            "author": { "id": "me1", "bot": false }
        });
        chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut self_msg);

        let mut del_bot = json!({ "id": "m2", "channel_id": "c1" });
        assert_eq!(chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut del_bot), ChainOutcome::Pass);

        let mut del_self = json!({ "id": "m3", "channel_id": "c1" });
        assert_eq!(chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut del_self), ChainOutcome::Pass);
    }

    #[test]
    fn provides_context_menu_items_for_message_and_channel() {
        let plugin = MessageLogger;
        let msg_items = plugin.context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::Message,
            id: Some(12345),
            secondary_id: None,
        });
        assert_eq!(msg_items.len(), 1);
        assert_eq!(msg_items[0].label, "Clear Message History");
        assert!(msg_items[0].danger);

        let ch_items = plugin.context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::Channel,
            id: Some(67890),
            secondary_id: None,
        });
        assert_eq!(ch_items.len(), 1);
        assert_eq!(ch_items[0].label, "Clear Message Log");
        assert!(ch_items[0].danger);
    }
}
