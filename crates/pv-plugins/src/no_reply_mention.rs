//! NoReplyMention — disables reply pings (`allowed_mentions.replied_user = false`)
//! on outgoing reply messages, matching upstream `userList`, `roleList`, and
//! `shouldPingListed` semantics.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/noReplyMention/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::{json, Value};

const SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "userList",
        description: "List of user IDs to allow or exempt pings for (comma/space separated)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "roleList",
        description: "List of role IDs to allow or exempt pings for (comma/space separated)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "shouldPingListed",
        description: "When true, only ping listed users/roles; when false, never ping listed users/roles",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "inverseShiftReply",
        description: "Invert Discord's shift replying behaviour (UI-side when available)",
        default: SettingValue::Bool(false),
    },
];

static META: PluginMeta = PluginMeta {
    id: "noReplyMention",
    name: "NoReplyMention",
    description: "Disables reply pings by default",
    vencord_source: "../Vencord/src/plugins/noReplyMention/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct NoReplyMention;

fn cache_member_roles(host: &mut dyn Host, gid: &str, uid: &str, roles: &[Value]) {
    let mut rcache = host
        .kv_get("member_roles")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    if rcache.len() >= 512 {
        if let Some(first) = rcache.keys().next().cloned() {
            rcache.remove(&first);
        }
    }
    rcache.insert(format!("{gid}:{uid}"), Value::Array(roles.to_vec()));
    host.kv_set("member_roles".to_string(), Value::Object(rcache));
}

fn cache_msg_author(host: &mut dyn Host, msg: &Value) {
    if let (Some(mid), Some(aid)) = (
        msg.get("id").and_then(Value::as_str),
        msg.pointer("/author/id").and_then(Value::as_str),
    ) {
        let mut cache = host
            .kv_get("msg_authors")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if cache.len() >= 512 {
            if let Some(first) = cache.keys().next().cloned() {
                cache.remove(&first);
            }
        }
        cache.insert(mid.to_string(), Value::String(aid.to_string()));
        host.kv_set("msg_authors".to_string(), Value::Object(cache));
    }
    if let (Some(gid), Some(aid), Some(roles)) = (
        msg.get("guild_id").and_then(Value::as_str),
        msg.pointer("/author/id").and_then(Value::as_str),
        msg.pointer("/member/roles").and_then(Value::as_array),
    ) {
        cache_member_roles(host, gid, aid, roles);
    }
}

impl Plugin for NoReplyMention {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest {
                method: HttpMethod::Post,
                route,
            } if route_matches("/channels/*/messages", route)
        ) || matches!(
            kind,
            EventKind::RestResponse {
                method: HttpMethod::Get,
                route,
                ..
            } if route_matches("/channels/*/messages", route)
        ) || matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "MESSAGE_CREATE"
                    | "GUILD_CREATE"
                    | "GUILD_MEMBER_ADD"
                    | "GUILD_MEMBER_UPDATE"
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        match event {
            Event::GatewayDispatch {
                event_name: "MESSAGE_CREATE",
                d,
            } => {
                cache_msg_author(host, d);
                return Verdict::Pass;
            }
            Event::GatewayDispatch {
                event_name: "GUILD_CREATE",
                d,
            } => {
                if let (Some(gid), Some(members)) = (
                    d.get("id").and_then(Value::as_str),
                    d.get("members").and_then(Value::as_array),
                ) {
                    for m in members {
                        if let (Some(uid), Some(roles)) = (
                            m.pointer("/user/id").and_then(Value::as_str),
                            m.get("roles").and_then(Value::as_array),
                        ) {
                            cache_member_roles(host, gid, uid, roles);
                        }
                    }
                }
                return Verdict::Pass;
            }
            Event::GatewayDispatch {
                event_name: "GUILD_MEMBER_ADD" | "GUILD_MEMBER_UPDATE",
                d,
            } => {
                if let (Some(gid), Some(uid), Some(roles)) = (
                    d.get("guild_id").and_then(Value::as_str),
                    d.pointer("/user/id").and_then(Value::as_str),
                    d.get("roles").and_then(Value::as_array),
                ) {
                    cache_member_roles(host, gid, uid, roles);
                }
                return Verdict::Pass;
            }
            Event::RestResponse {
                body: Some(body), ..
            } => {
                if let Some(arr) = body.as_array() {
                    for m in arr {
                        cache_msg_author(host, m);
                    }
                } else {
                    cache_msg_author(host, body);
                }
                return Verdict::Pass;
            }
            _ => {}
        }

        let Event::RestRequest {
            method: HttpMethod::Post,
            route,
            body,
            ..
        } = event
        else {
            return Verdict::Pass;
        };

        if !route_matches("/channels/*/messages", route) {
            return Verdict::Pass;
        }

        let Some(Value::Object(obj)) = body.as_mut() else {
            return Verdict::Pass;
        };

        if obj.get("message_reference").is_none_or(Value::is_null) {
            return Verdict::Pass;
        }

        let guild_id = obj
            .get("message_reference")
            .and_then(|r| r.get("guild_id"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let direct_author = obj
            .get("message_reference")
            .and_then(|r| r.get("author_id"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let cached_author = obj
            .get("message_reference")
            .and_then(|r| r.get("message_id"))
            .and_then(Value::as_str)
            .and_then(|mid| {
                host.kv_get("msg_authors")
                    .and_then(|m| m.get(mid))
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            });
        let replied_author = direct_author.or(cached_author);
        if let Some(uid) = replied_author.as_deref() {
            let user_list = host.get_str("userList", "");
            let mut is_listed = user_list
                .split([',', ' '])
                .map(str::trim)
                .any(|id| !id.is_empty() && id == uid);

            if !is_listed {
                if let Some(gid) = guild_id.as_deref() {
                    let role_list = host.get_str("roleList", "");
                    if !role_list.trim().is_empty() {
                        if let Some(roles) = host
                            .kv_get("member_roles")
                            .and_then(|m| m.get(&format!("{gid}:{uid}")))
                            .and_then(Value::as_array)
                        {
                            is_listed = roles.iter().filter_map(Value::as_str).any(|rid| {
                                role_list
                                    .split([',', ' '])
                                    .map(str::trim)
                                    .any(|r| !r.is_empty() && r == rid)
                            });
                        }
                    }
                }
            }

            let should_ping_listed = host.get_bool("shouldPingListed", true);
            if should_ping_listed && is_listed {
                return Verdict::Pass;
            }
            if !should_ping_listed && !is_listed {
                return Verdict::Pass;
            }
        } else if !host.get_bool("shouldPingListed", true) {
            return Verdict::Pass;
        }

        let entry = obj
            .entry("allowed_mentions")
            .or_insert_with(|| json!({}));
        let Some(am) = entry.as_object_mut() else {
            return Verdict::Pass;
        };

        if am.get("replied_user").and_then(Value::as_bool) == Some(false) {
            return Verdict::Pass;
        }
        am.insert("replied_user".to_string(), Value::Bool(false));
        Verdict::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};

    #[test]
    fn disables_replied_user_on_reply_messages() {
        let mut cfg = Config::default();
        cfg.set_enabled("noReplyMention", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoReplyMention)]);

        let mut body = Some(json!({
            "content": "hi",
            "message_reference": { "message_id": "123", "channel_id": "456" },
            "allowed_mentions": { "parse": ["users", "roles", "everyone"], "replied_user": true }
        }));
        let out = chain.run_rest_request(
            &mut state,
            HttpMethod::Post,
            "/channels/456/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(body.unwrap()["allowed_mentions"]["replied_user"], false);
    }

    #[test]
    fn exempts_listed_role_when_should_ping_listed_is_true() {
        let mut cfg = Config::default();
        cfg.set_enabled("noReplyMention", true);
        cfg.set_setting("noReplyMention", "roleList", SettingValue::String("r_vip".into()));
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoReplyMention)]);

        let mut msg = json!({
            "id": "m1",
            "guild_id": "g1",
            "author": { "id": "u_vip" },
            "member": { "roles": ["r_vip"] }
        });
        chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut msg);

        let mut body = Some(json!({
            "content": "hi vip",
            "message_reference": { "message_id": "m1", "channel_id": "c1", "guild_id": "g1" },
            "allowed_mentions": { "replied_user": true }
        }));
        let out = chain.run_rest_request(
            &mut state,
            HttpMethod::Post,
            "/channels/c1/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Pass);
    }
}
