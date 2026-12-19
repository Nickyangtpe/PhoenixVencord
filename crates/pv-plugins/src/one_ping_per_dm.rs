//! OnePingPerDM — suppresses duplicate mention/notification triggers for consecutive
//! unread DMs in the same channel until a `MESSAGE_ACK` is sent for that channel.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/onePingPerDM/index.ts` (GPL-3.0-or-later).

use pv_core::{
    Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef, SettingValue, Verdict,
};
use serde_json::{json, Value};

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "allowMentions",
    description: "Still allow pings when explicitly mentioned",
    default: SettingValue::Bool(false),
}];

static META: PluginMeta = PluginMeta {
    id: "onePingPerDM",
    name: "OnePingPerDM",
    description: "Receive only one ping per unread DM channel until you read it",
    vencord_source: "../Vencord/src/plugins/onePingPerDM/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct OnePingPerDM;

fn is_pinged_channel(host: &dyn Host, ch_id: &str) -> bool {
    host.kv_get("pinged_dms")
        .and_then(Value::as_array)
        .is_some_and(|arr| arr.iter().any(|v| v.as_str() == Some(ch_id)))
}

fn set_pinged_channel(host: &mut dyn Host, ch_id: &str, pinged: bool) {
    let mut list: Vec<String> = host
        .kv_get("pinged_dms")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if pinged {
        if !list.iter().any(|id| id == ch_id) {
            list.push(ch_id.to_string());
        }
    } else {
        list.retain(|id| id != ch_id);
    }
    host.kv_set("pinged_dms".to_string(), json!(list));
}

impl Plugin for OnePingPerDM {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY" | "MESSAGE_CREATE" | "MESSAGE_ACK"
            } | EventKind::RestRequest {
                method: HttpMethod::Post,
                ..
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        match event {
            Event::GatewayDispatch {
                event_name: "READY",
                d,
            } => {
                if let Some(uid) = d.pointer("/user/id").and_then(Value::as_str) {
                    host.kv_set("self_id".to_string(), Value::String(uid.to_string()));
                }
                Verdict::Pass
            }
            Event::GatewayDispatch {
                event_name: "MESSAGE_ACK",
                d,
            } => {
                if let Some(ch) = d.get("channel_id").and_then(Value::as_str) {
                    set_pinged_channel(host, ch, false);
                }
                Verdict::Pass
            }
            Event::RestRequest {
                method: HttpMethod::Post,
                route,
                ..
            } => {
                if let Some(rest) = route.strip_prefix("/channels/") {
                    if let Some((ch, tail)) = rest.split_once('/') {
                        if tail == "messages/ack" || tail.starts_with("messages/") && tail.ends_with("/ack") {
                            set_pinged_channel(host, ch, false);
                        }
                    }
                }
                Verdict::Pass
            }
            Event::GatewayDispatch {
                event_name: "MESSAGE_CREATE",
                d,
            } => {
                // Only affect DM messages (no guild_id).
                if d.get("guild_id").is_some_and(|v| !v.is_null()) {
                    return Verdict::Pass;
                }
                let self_id = host
                    .kv_get("self_id")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                // Skip own messages.
                if let (Some(sid), Some(aid)) = (
                    self_id.as_deref(),
                    d.pointer("/author/id").and_then(Value::as_str),
                ) {
                    if sid == aid {
                        return Verdict::Pass;
                    }
                }
                let Some(ch) = d.get("channel_id").and_then(Value::as_str).map(str::to_owned) else {
                    return Verdict::Pass;
                };
                if is_pinged_channel(host, &ch) {
                    if host.get_bool("allowMentions", false) {
                        let mentioned_me = d
                            .get("mentions")
                            .and_then(Value::as_array)
                            .is_some_and(|m| match self_id.as_deref() {
                                Some(sid) => m
                                    .iter()
                                    .any(|u| u.get("id").and_then(Value::as_str) == Some(sid)),
                                None => !m.is_empty(),
                            });
                        if mentioned_me {
                            return Verdict::Pass;
                        }
                    }
                    if let Some(obj) = d.as_object_mut() {
                        let mut changed = false;
                        if obj.get("mention_everyone").and_then(Value::as_bool) != Some(false) {
                            obj.insert("mention_everyone".to_string(), Value::Bool(false));
                            changed = true;
                        }
                        // Mark message flags with SUPPRESS_NOTIFICATIONS (1 << 12 = 4096)
                        let flags = obj.get("flags").and_then(Value::as_u64).unwrap_or(0);
                        if flags & (1 << 12) == 0 {
                            obj.insert("flags".to_string(), Value::from(flags | (1 << 12)));
                            changed = true;
                        }
                        if changed {
                            return Verdict::Changed;
                        }
                    }
                } else {
                    set_pinged_channel(host, &ch, true);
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
    fn suppresses_second_dm_notification_until_ack() {
        let mut cfg = Config::default();
        cfg.set_enabled("onePingPerDM", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(OnePingPerDM)]);

        let mut m1 = json!({ "channel_id": "dm1", "flags": 0 });
        assert_eq!(chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut m1), ChainOutcome::Pass);

        let mut m2 = json!({ "channel_id": "dm1", "flags": 0 });
        assert_eq!(chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut m2), ChainOutcome::Changed);
        assert_eq!(m2["flags"], 1 << 12);

        let mut ack = json!({ "channel_id": "dm1" });
        chain.run_dispatch(&mut host, "MESSAGE_ACK", &mut ack);

        let mut m3 = json!({ "channel_id": "dm1", "flags": 0 });
        assert_eq!(chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut m3), ChainOutcome::Pass);
    }
}
