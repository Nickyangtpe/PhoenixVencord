//! OnePingPerDM — suppresses duplicate mention/notification triggers for consecutive
//! unread DMs in the same channel until a `MESSAGE_ACK` is sent for that channel,
//! matching upstream `channelToAffect`, `allowMentions`, and `allowEveryone` options.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/onePingPerDM/index.ts` (GPL-3.0-or-later).

use pv_core::{
    Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef, SettingValue, Verdict,
};
use serde_json::{json, Value};

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "channelToAffect",
        description: "DM types to affect: both_dms, user_dm, or group_dm",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "allowMentions",
        description: "Receive audio pings for @mentions",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "allowEveryone",
        description: "Receive audio pings for @everyone and @here in group DMs",
        default: SettingValue::Bool(false),
    },
];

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

fn record_dm_channel_type(host: &mut dyn Host, ch: &Value) {
    let Some(id) = ch.get("id").and_then(Value::as_str) else {
        return;
    };
    let Some(ctype) = ch.get("type").and_then(Value::as_u64) else {
        return;
    };
    if ctype == 1 || ctype == 3 {
        let mut map = host
            .kv_get("dm_types")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        map.insert(id.to_string(), Value::from(ctype));
        host.kv_set("dm_types".to_string(), Value::Object(map));
    }
}

impl Plugin for OnePingPerDM {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_choices(&self, key: &str) -> &'static [&'static str] {
        match key {
            "channelToAffect" => &["both_dms", "user_dm", "group_dm"],
            _ => &[],
        }
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY" | "CHANNEL_CREATE" | "MESSAGE_CREATE" | "MESSAGE_ACK"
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
                if let Some(pcs) = d.get("private_channels").and_then(Value::as_array) {
                    let mut map = host
                        .kv_get("dm_types")
                        .and_then(Value::as_object)
                        .cloned()
                        .unwrap_or_default();
                    let mut updated = false;
                    for ch in pcs {
                        if let (Some(id), Some(ctype)) = (
                            ch.get("id").and_then(Value::as_str),
                            ch.get("type").and_then(Value::as_u64),
                        ) {
                            if ctype == 1 || ctype == 3 {
                                map.insert(id.to_string(), Value::from(ctype));
                                updated = true;
                            }
                        }
                    }
                    if updated {
                        host.kv_set("dm_types".to_string(), Value::Object(map));
                    }
                }
                Verdict::Pass
            }
            Event::GatewayDispatch {
                event_name: "CHANNEL_CREATE",
                d,
            } => {
                record_dm_channel_type(host, d);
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
                if d.get("guild_id").is_some_and(|v| !v.is_null()) {
                    return Verdict::Pass;
                }
                let self_id = host
                    .kv_get("self_id")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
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
                let ctype = host
                    .kv_get("dm_types")
                    .and_then(|m| m.get(&ch))
                    .and_then(Value::as_u64);
                let affect = host.get_str("channelToAffect", "both_dms");
                if (affect == "group_dm" && ctype == Some(1))
                    || (affect == "user_dm" && ctype == Some(3))
                {
                    return Verdict::Pass;
                }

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
                    if host.get_bool("allowEveryone", false)
                        && d.get("mention_everyone").and_then(Value::as_bool) == Some(true)
                    {
                        return Verdict::Pass;
                    }
                    if let Some(obj) = d.as_object_mut() {
                        let mut changed = false;
                        if obj.get("mention_everyone").and_then(Value::as_bool) != Some(false) {
                            obj.insert("mention_everyone".to_string(), Value::Bool(false));
                            changed = true;
                        }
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
