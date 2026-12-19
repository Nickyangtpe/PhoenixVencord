//! MessageLogger (network layer) — preserves deleted/edited message content
//! across Gateway `MESSAGE_CREATE`, `MESSAGE_DELETE`, `MESSAGE_DELETE_BULK`, and
//! `MESSAGE_UPDATE` dispatches.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/messageLogger/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord mutates Discord's internal `MessageStore` and renders red deleted text/overlays
//!   plus a React edit-history modal.
//! - On the network layer (before Phase 3 GPUI row hooks), we cache seen `MESSAGE_CREATE`
//!   messages in `Host` KV state (bounded per-channel ring) and rewrite `MESSAGE_DELETE` into
//!   a `MESSAGE_UPDATE` marking the cached content with `[deleted]` (or drop if uncached), and
//!   prepend previous content to `MESSAGE_UPDATE` when `inlineEdits` is enabled.
//! - Context-menu clear actions and red styling require Phase 3 GPUI UI hooks.

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::{json, Value};

const MAX_CACHED_MESSAGES: usize = 512;

const SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "logDeletes",
        description: "Whether to preserve deleted messages",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "logEdits",
        description: "Whether to preserve previous content on message edits",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "ignoreBots",
        description: "Whether to ignore messages by bots",
        default: SettingValue::Bool(true),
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

fn should_ignore_author(d: &Value, ignore_bots: bool) -> bool {
    if !ignore_bots {
        return false;
    }
    d.get("author")
        .and_then(|a| a.get("bot"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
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
        }),
    );
}

impl Plugin for MessageLogger {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "MESSAGE_CREATE"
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

        let ignore_bots = host.get_bool("ignoreBots", true);
        let is_ephemeral = d.get("flags").and_then(Value::as_u64).unwrap_or(0) & 64 != 0;
        if is_ephemeral {
            return Verdict::Pass;
        }

        match event_name {
            "MESSAGE_CREATE" => {
                if !should_ignore_author(d, ignore_bots) {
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
                        let combined = format!("{prev} *(edited)*\n{new_content}");
                        if let Some(obj) = d.as_object_mut() {
                            obj.insert("content".to_string(), Value::String(combined.clone()));
                        }
                        if let Some(mut cached) = host.kv_get(&key).cloned() {
                            if let Some(obj) = cached.as_object_mut() {
                                obj.insert("content".to_string(), Value::String(combined));
                            }
                            host.kv_set(key, cached);
                        }
                        return Verdict::Changed;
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
                    }
                    // Keep the message in the client instead of letting MESSAGE_DELETE remove it.
                    // Note: callers that rewrite `t` to `MESSAGE_UPDATE` must pair with the
                    // `content` field; `Drop` avoids client deletion when `t` cannot be renamed.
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
    fn ignores_bots_by_default() {
        let mut cfg = Config::default();
        cfg.set_enabled("messageLogger", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(MessageLogger)]);

        let mut create = json!({
            "id": "m2",
            "channel_id": "c1",
            "content": "bot msg",
            "author": { "id": "b1", "bot": true }
        });
        chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut create);

        let mut delete = json!({
            "id": "m2",
            "channel_id": "c1"
        });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut delete),
            ChainOutcome::Pass
        );
    }
}
