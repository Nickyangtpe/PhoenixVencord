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
use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};

const MAX_CACHE_ENTRIES: usize = 512;

#[derive(Default)]
struct BoundedStrMap {
    map: HashMap<String, String>,
    order: VecDeque<String>,
}

impl BoundedStrMap {
    fn insert(&mut self, key: String, val: String) {
        if !self.map.contains_key(&key) {
            while self.order.len() >= MAX_CACHE_ENTRIES {
                if let Some(old) = self.order.pop_front() {
                    self.map.remove(&old);
                } else {
                    break;
                }
            }
            self.order.push_back(key.clone());
        }
        self.map.insert(key, val);
    }

    fn get(&self, key: &str) -> Option<String> {
        self.map.get(key).cloned()
    }
}

#[derive(Default)]
struct BoundedRolesMap {
    map: HashMap<String, Vec<String>>,
    order: VecDeque<String>,
}

impl BoundedRolesMap {
    fn insert(&mut self, key: String, val: Vec<String>) {
        if !self.map.contains_key(&key) {
            while self.order.len() >= MAX_CACHE_ENTRIES {
                if let Some(old) = self.order.pop_front() {
                    self.map.remove(&old);
                } else {
                    break;
                }
            }
            self.order.push_back(key.clone());
        }
        self.map.insert(key, val);
    }

    fn get(&self, key: &str) -> Option<Vec<String>> {
        self.map.get(key).cloned()
    }
}

#[derive(Default)]
struct ReplyMentionCache {
    msg_authors: BoundedStrMap,
    member_roles: BoundedRolesMap,
}

static CACHE: OnceLock<Mutex<ReplyMentionCache>> = OnceLock::new();

fn cache() -> &'static Mutex<ReplyMentionCache> {
    CACHE.get_or_init(|| Mutex::new(ReplyMentionCache::default()))
}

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

fn cache_member_roles(gid: &str, uid: &str, roles: &[Value]) {
    let role_ids: Vec<String> = roles
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    if let Ok(mut c) = cache().lock() {
        c.member_roles.insert(format!("{gid}:{uid}"), role_ids);
    }
}

fn cache_msg_author(msg: &Value) {
    if let (Some(mid), Some(aid)) = (
        msg.get("id").and_then(Value::as_str),
        msg.pointer("/author/id").and_then(Value::as_str),
    ) {
        if let Ok(mut c) = cache().lock() {
            c.msg_authors.insert(mid.to_string(), aid.to_string());
        }
    }
    if let (Some(gid), Some(aid), Some(roles)) = (
        msg.get("guild_id").and_then(Value::as_str),
        msg.pointer("/author/id").and_then(Value::as_str),
        msg.pointer("/member/roles").and_then(Value::as_array),
    ) {
        cache_member_roles(gid, aid, roles);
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
                cache_msg_author(d);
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
                            cache_member_roles(gid, uid, roles);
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
                    cache_member_roles(gid, uid, roles);
                }
                return Verdict::Pass;
            }
            Event::RestResponse {
                body: Some(body), ..
            } => {
                if let Some(arr) = body.as_array() {
                    for m in arr {
                        cache_msg_author(m);
                    }
                } else {
                    cache_msg_author(body);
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
            .and_then(|mid| cache().lock().ok().and_then(|c| c.msg_authors.get(mid)));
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
                        if let Some(roles) = cache()
                            .lock()
                            .ok()
                            .and_then(|c| c.member_roles.get(&format!("{gid}:{uid}")))
                        {
                            is_listed = roles.iter().any(|rid| {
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
