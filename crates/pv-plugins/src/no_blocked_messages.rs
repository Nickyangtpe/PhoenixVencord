//! NoBlockedMessages — drops incoming `MESSAGE_CREATE` / `MESSAGE_UPDATE` dispatches from
//! blocked (and optionally ignored) users tracked from `READY` / `RELATIONSHIP_ADD` / `RELATIONSHIP_REMOVE`.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/noBlockedMessages/index.ts` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord hides the "N blocked messages" collapsed divider in React and optionally ignores
//!   incoming messages in `MessageStore`.
//! - Here we track `type == 2` (Blocked) relationships from Gateway dispatches and drop
//!   `MESSAGE_CREATE` / `MESSAGE_UPDATE` from blocked authors when `ignoreMessages` is enabled.

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::{json, Value};

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "ignoreMessages",
    description: "Completely ignore incoming messages from blocked users",
    default: SettingValue::Bool(false),
}];

static META: PluginMeta = PluginMeta {
    id: "noBlockedMessages",
    name: "NoBlockedMessages",
    description: "Hide all messages from blocked users",
    vencord_source: "../Vencord/src/plugins/noBlockedMessages/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct NoBlockedMessages;

fn is_blocked(host: &dyn Host, user_id: &str) -> bool {
    host.kv_get("blocked_ids")
        .and_then(Value::as_array)
        .is_some_and(|arr| arr.iter().any(|v| v.as_str() == Some(user_id)))
}

fn set_blocked(host: &mut dyn Host, user_id: &str, blocked: bool) {
    let mut list: Vec<String> = host
        .kv_get("blocked_ids")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if blocked {
        if !list.iter().any(|id| id == user_id) {
            list.push(user_id.to_string());
        }
    } else {
        list.retain(|id| id != user_id);
    }
    host.kv_set("blocked_ids".to_string(), json!(list));
}

impl Plugin for NoBlockedMessages {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY"
                    | "RELATIONSHIP_ADD"
                    | "RELATIONSHIP_REMOVE"
                    | "MESSAGE_CREATE"
                    | "MESSAGE_UPDATE"
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch { event_name, d } = event else {
            return Verdict::Pass;
        };
        match event_name {
            "READY" => {
                if let Some(rels) = d.get("relationships").and_then(Value::as_array) {
                    let blocked: Vec<String> = rels
                        .iter()
                        .filter(|r| {
                            r.get("type").and_then(Value::as_u64) == Some(2)
                                || r.get("user_ignored").and_then(Value::as_bool) == Some(true)
                        })
                        .filter_map(|r| {
                            r.get("id")
                                .or_else(|| r.get("user").and_then(|u| u.get("id")))
                                .and_then(Value::as_str)
                                .map(str::to_string)
                        })
                        .collect();
                    host.kv_set("blocked_ids".to_string(), json!(blocked));
                }
                Verdict::Pass
            }
            "RELATIONSHIP_ADD" => {
                if let Some(id) = d
                    .get("id")
                    .or_else(|| d.get("user").and_then(|u| u.get("id")))
                    .and_then(Value::as_str)
                {
                    let is_blk = d.get("type").and_then(Value::as_u64) == Some(2)
                        || d.get("user_ignored").and_then(Value::as_bool) == Some(true);
                    set_blocked(host, id, is_blk);
                }
                Verdict::Pass
            }
            "RELATIONSHIP_REMOVE" => {
                if let Some(id) = d
                    .get("id")
                    .or_else(|| d.get("user").and_then(|u| u.get("id")))
                    .and_then(Value::as_str)
                {
                    set_blocked(host, id, false);
                }
                Verdict::Pass
            }
            "MESSAGE_CREATE" | "MESSAGE_UPDATE" => {
                if !host.get_bool("ignoreMessages", false) {
                    return Verdict::Pass;
                }
                let Some(author_id) = d
                    .get("author")
                    .and_then(|a| a.get("id"))
                    .and_then(Value::as_str)
                else {
                    return Verdict::Pass;
                };
                if is_blocked(host, author_id) {
                    Verdict::Drop
                } else {
                    Verdict::Pass
                }
            }
            _ => Verdict::Pass,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn drops_messages_from_blocked_users() {
        let mut cfg = Config::default();
        cfg.set_enabled("noBlockedMessages", true);
        cfg.set_setting(
            "noBlockedMessages",
            "ignoreMessages",
            SettingValue::Bool(true),
        );
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoBlockedMessages)]);

        let mut ready = json!({
            "relationships": [
                { "id": "999", "type": 2 },
                { "id": "111", "type": 1 }
            ]
        });
        assert_eq!(
            chain.run_dispatch(&mut host, "READY", &mut ready),
            ChainOutcome::Pass
        );

        let mut blocked_msg = json!({ "author": { "id": "999" }, "content": "spam" });
        assert_eq!(
            chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut blocked_msg),
            ChainOutcome::Drop
        );

        let mut friend_msg = json!({ "author": { "id": "111" }, "content": "hi" });
        assert_eq!(
            chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut friend_msg),
            ChainOutcome::Pass
        );
    }
}
