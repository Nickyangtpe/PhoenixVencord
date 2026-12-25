//! NoBlockedMessages — drops incoming `MESSAGE_CREATE` / `MESSAGE_UPDATE` dispatches from
//! blocked (and optionally ignored) users tracked from `READY` / `RELATIONSHIP_ADD` / `RELATIONSHIP_REMOVE`.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/noBlockedMessages/index.ts` (GPL-3.0-or-later).

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::{json, Value};

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "ignoreMessages",
        description: "Completely ignore incoming messages from blocked and ignored users",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "applyToIgnoredUsers",
        description: "Additionally apply to 'ignored' users",
        default: SettingValue::Bool(true),
    },
];

static META: PluginMeta = PluginMeta {
    id: "noBlockedMessages",
    name: "NoBlockedMessages",
    description: "Hide all messages from blocked/ignored users",
    vencord_source: "../Vencord/src/plugins/noBlockedMessages/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct NoBlockedMessages;

fn in_list(host: &dyn Host, bucket: &str, user_id: &str) -> bool {
    host.kv_get(bucket)
        .and_then(Value::as_array)
        .is_some_and(|arr| arr.iter().any(|v| v.as_str() == Some(user_id)))
}

fn set_in_list(host: &mut dyn Host, bucket: &str, user_id: &str, present: bool) {
    let mut list: Vec<String> = host
        .kv_get(bucket)
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if present {
        if !list.iter().any(|id| id == user_id) {
            list.push(user_id.to_string());
        }
    } else {
        list.retain(|id| id != user_id);
    }
    host.kv_set(bucket.to_string(), json!(list));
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
                    | "RELATIONSHIP_UPDATE"
                    | "RELATIONSHIP_REMOVE"
                    | "MESSAGE_CREATE"
                    | "MESSAGE_UPDATE"
            }
        ) || matches!(
            kind,
            EventKind::RestResponse {
                method: HttpMethod::Get,
                route,
                ..
            } if route_matches("/channels/*/messages", route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        if let Event::RestResponse {
            method: HttpMethod::Get,
            route,
            body: Some(body),
            ..
        } = event
        {
            if !route_matches("/channels/*/messages", route)
                || !host.get_bool("ignoreMessages", false)
            {
                return Verdict::Pass;
            }
            let apply_ignored = host.get_bool("applyToIgnoredUsers", true);
            let Some(arr) = body.as_array_mut() else {
                return Verdict::Pass;
            };
            let before = arr.len();
            arr.retain(|m| {
                let Some(author_id) = m.pointer("/author/id").and_then(Value::as_str) else {
                    return true;
                };
                !(in_list(host, "blocked_ids", author_id)
                    || (apply_ignored && in_list(host, "ignored_ids", author_id)))
            });
            return if arr.len() != before {
                Verdict::Changed
            } else {
                Verdict::Pass
            };
        }

        let Event::GatewayDispatch { event_name, d } = event else {
            return Verdict::Pass;
        };
        match event_name {
            "READY" => {
                if let Some(rels) = d.get("relationships").and_then(Value::as_array) {
                    let mut blocked = Vec::new();
                    let mut ignored = Vec::new();
                    for r in rels {
                        let Some(id) = r
                            .get("id")
                            .or_else(|| r.get("user").and_then(|u| u.get("id")))
                            .and_then(Value::as_str)
                            .map(str::to_string)
                        else {
                            continue;
                        };
                        let rtype = r.get("type").and_then(Value::as_u64);
                        if rtype == Some(2) {
                            blocked.push(id.clone());
                        }
                        if rtype == Some(6) || r.get("user_ignored").and_then(Value::as_bool) == Some(true) {
                            ignored.push(id);
                        }
                    }
                    host.kv_set("blocked_ids".to_string(), json!(blocked));
                    host.kv_set("ignored_ids".to_string(), json!(ignored));
                }
                Verdict::Pass
            }
            "RELATIONSHIP_ADD" | "RELATIONSHIP_UPDATE" => {
                if let Some(id) = d
                    .get("id")
                    .or_else(|| d.get("user").and_then(|u| u.get("id")))
                    .and_then(Value::as_str)
                {
                    let rtype = d.get("type").and_then(Value::as_u64);
                    set_in_list(host, "blocked_ids", id, rtype == Some(2));
                    let is_ign = rtype == Some(6)
                        || d.get("user_ignored").and_then(Value::as_bool) == Some(true);
                    set_in_list(host, "ignored_ids", id, is_ign);
                }
                Verdict::Pass
            }
            "RELATIONSHIP_REMOVE" => {
                if let Some(id) = d
                    .get("id")
                    .or_else(|| d.get("user").and_then(|u| u.get("id")))
                    .and_then(Value::as_str)
                {
                    set_in_list(host, "blocked_ids", id, false);
                    set_in_list(host, "ignored_ids", id, false);
                }
                Verdict::Pass
            }
            "MESSAGE_CREATE" | "MESSAGE_UPDATE" => {
                if !host.get_bool("ignoreMessages", false) {
                    return Verdict::Pass;
                }
                let Some(author_id) = d.pointer("/author/id").and_then(Value::as_str) else {
                    return Verdict::Pass;
                };
                if in_list(host, "blocked_ids", author_id)
                    || (host.get_bool("applyToIgnoredUsers", true)
                        && in_list(host, "ignored_ids", author_id))
                {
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
    use serde_json::json;

    #[test]
    fn drops_messages_from_blocked_and_ignored_users_when_enabled() {
        let mut cfg = Config::default();
        cfg.set_enabled("noBlockedMessages", true);
        cfg.set_setting("noBlockedMessages", "ignoreMessages", SettingValue::Bool(true));
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoBlockedMessages)]);

        let mut ready = json!({
            "relationships": [
                { "id": "u_blocked", "type": 2 },
                { "id": "u_ignored", "type": 6, "user_ignored": true },
                { "id": "u_friend", "type": 1 }
            ]
        });
        chain.run_dispatch(&mut host, "READY", &mut ready);

        let mut msg_blk = json!({ "id": "m1", "author": { "id": "u_blocked" } });
        assert_eq!(chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut msg_blk), ChainOutcome::Drop);

        let mut msg_ign = json!({ "id": "m2", "author": { "id": "u_ignored" } });
        assert_eq!(chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut msg_ign), ChainOutcome::Drop);

        let mut msg_ok = json!({ "id": "m3", "author": { "id": "u_friend" } });
        assert_eq!(chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut msg_ok), ChainOutcome::Pass);
    }
}
