//! RelationshipNotifier — tracks friends, pending friend requests, DM groups, and
//! guilds from Gateway dispatches and logs when a friend, request, group chat, or server
//! removes you.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/relationshipNotifier/index.ts` (GPL-3.0-or-later).

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, NotificationKind, Plugin, PluginMeta,
    SettingDef, SettingValue, Verdict,
};
use serde_json::Value;

const KEY_FRIENDS: &str = "friends";
const KEY_REQUESTS: &str = "requests";
const KEY_GUILDS: &str = "guilds";
const KEY_GROUPS: &str = "groups";

fn emit_removal(host: &mut dyn Host, title: &str, body: &str) {
    let kind = if host.get_bool("notices", false) {
        NotificationKind::Warning
    } else {
        NotificationKind::Info
    };
    host.log("info", &format!("relationshipNotifier: {body}"));
    host.notify(title, body, kind);
}

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "notices",
        description: "Also log high-visibility removal notices",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "offlineRemovals",
        description: "Notify when you log in if someone removed you while you were offline",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "friends",
        description: "Notify when a friend removes you",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "friendRequestCancels",
        description: "Notify when a friend request is cancelled",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "servers",
        description: "Notify when removed from a server",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "groups",
        description: "Notify when removed from a group chat",
        default: SettingValue::Bool(true),
    },
];

static META: PluginMeta = PluginMeta {
    id: "relationshipNotifier",
    name: "RelationshipNotifier",
    description: "Notifies you when a friend, group chat, or server removes you",
    vencord_source: "../Vencord/src/plugins/relationshipNotifier/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct RelationshipNotifier;

fn record_name(host: &mut dyn Host, bucket: &str, id: &str, label: &str) {
    let mut map = host
        .kv_get(bucket)
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    map.insert(id.to_string(), Value::String(label.to_string()));
    host.kv_set(bucket.to_string(), Value::Object(map));
}

fn take_name(host: &mut dyn Host, bucket: &str, id: &str) -> Option<String> {
    let mut map = host.kv_get(bucket).and_then(|v| v.as_object().cloned())?;
    let removed = map.remove(id).and_then(|v| v.as_str().map(str::to_string));
    host.kv_set(bucket.to_string(), Value::Object(map));
    removed
}

impl Plugin for RelationshipNotifier {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch { event_name }
                if matches!(
                    *event_name,
                    "READY"
                        | "GUILD_CREATE"
                        | "GUILD_DELETE"
                        | "CHANNEL_CREATE"
                        | "CHANNEL_DELETE"
                        | "RELATIONSHIP_ADD"
                        | "RELATIONSHIP_UPDATE"
                        | "RELATIONSHIP_REMOVE"
                )
        ) || matches!(
            kind,
            EventKind::RestRequest {
                method: HttpMethod::Delete,
                route,
            } if route_matches("/users/@me/relationships/*", route)
                || route_matches("/users/@me/guilds/*", route)
                || route_matches("/channels/*", route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        if let Event::RestRequest {
            method: HttpMethod::Delete,
            route,
            ..
        } = event
        {
            if let Some(id) = route.rsplit('/').next() {
                if route_matches("/users/@me/relationships/*", route) {
                    take_name(host, KEY_FRIENDS, id);
                    take_name(host, KEY_REQUESTS, id);
                } else if route_matches("/users/@me/guilds/*", route) {
                    take_name(host, KEY_GUILDS, id);
                } else if route_matches("/channels/*", route) {
                    take_name(host, KEY_GROUPS, id);
                }
            }
            return Verdict::Pass;
        }
        let Event::GatewayDispatch {
            event_name,
            d: data,
        } = event
        else {
            return Verdict::Pass;
        };

        let offline = host.get_bool("offlineRemovals", true);
        match event_name {
            "READY" => {
                if let Some(guilds) = data.get("guilds").and_then(Value::as_array) {
                    let mut map = serde_json::Map::new();
                    for g in guilds {
                        if let (Some(id), Some(name)) = (
                            g.get("id").and_then(Value::as_str),
                            g.get("name").and_then(Value::as_str),
                        ) {
                            map.insert(id.to_string(), Value::String(name.to_string()));
                        }
                    }
                    if offline && host.get_bool("servers", true) {
                        if let Some(prev) = host.kv_get(KEY_GUILDS).and_then(Value::as_object).cloned() {
                            for (id, name_val) in prev {
                                if !map.contains_key(&id) {
                                    let name = name_val.as_str().unwrap_or(&id);
                                    emit_removal(
                                        host,
                                        crate::i18n::tr_relationship_title_removed_server(),
                                        &crate::i18n::tr_relationship_body_removed_server_offline(name, &id),
                                    );
                                }
                            }
                        }
                    }
                    host.kv_set(KEY_GUILDS.to_string(), Value::Object(map));
                }
                if let Some(rels) = data.get("relationships").and_then(Value::as_array) {
                    let mut f_map = serde_json::Map::new();
                    let mut r_map = serde_json::Map::new();
                    for r in rels {
                        let rtype = r.get("type").and_then(Value::as_u64);
                        if let Some(id) = r.get("id").and_then(Value::as_str) {
                            let name = r
                                .pointer("/user/username")
                                .and_then(Value::as_str)
                                .unwrap_or(id);
                            if rtype == Some(1) {
                                f_map.insert(id.to_string(), Value::String(name.to_string()));
                            } else if rtype == Some(3) || rtype == Some(4) {
                                r_map.insert(id.to_string(), Value::String(name.to_string()));
                            }
                        }
                    }
                    if offline && host.get_bool("friends", true) {
                        if let Some(prev) = host.kv_get(KEY_FRIENDS).and_then(Value::as_object).cloned() {
                            for (id, name_val) in prev {
                                if !f_map.contains_key(&id) {
                                    let name = name_val.as_str().unwrap_or(&id);
                                    emit_removal(
                                        host,
                                        crate::i18n::tr_relationship_title_friend_removed(),
                                        &crate::i18n::tr_relationship_body_friend_removed_offline(name, &id),
                                    );
                                }
                            }
                        }
                    }
                    host.kv_set(KEY_FRIENDS.to_string(), Value::Object(f_map));
                    host.kv_set(KEY_REQUESTS.to_string(), Value::Object(r_map));
                }
                if let Some(pcs) = data.get("private_channels").and_then(Value::as_array) {
                    let mut map = serde_json::Map::new();
                    for ch in pcs {
                        if ch.get("type").and_then(Value::as_u64) == Some(3) {
                            if let Some(id) = ch.get("id").and_then(Value::as_str) {
                                let name = ch
                                    .get("name")
                                    .and_then(Value::as_str)
                                    .unwrap_or_else(|| crate::i18n::tr_relationship_group_dm_fallback());
                                map.insert(id.to_string(), Value::String(name.to_string()));
                            }
                        }
                    }
                    host.kv_set(KEY_GROUPS.to_string(), Value::Object(map));
                }
            }
            "GUILD_CREATE" => {
                if let (Some(id), Some(name)) = (
                    data.get("id").and_then(Value::as_str),
                    data.get("name").and_then(Value::as_str),
                ) {
                    record_name(host, KEY_GUILDS, id, name);
                }
            }
            "GUILD_DELETE" if host.get_bool("servers", true) => {
                if data.get("unavailable").and_then(Value::as_bool) != Some(true) {
                    if let Some(id) = data.get("id").and_then(Value::as_str) {
                        if let Some(name) = take_name(host, KEY_GUILDS, id) {
                            emit_removal(
                                host,
                                crate::i18n::tr_relationship_title_removed_server(),
                                &crate::i18n::tr_relationship_body_removed_server(&name, id),
                            );
                        }
                    }
                }
            }
            "CHANNEL_CREATE" => {
                if data.get("type").and_then(Value::as_u64) == Some(3) {
                    if let Some(id) = data.get("id").and_then(Value::as_str) {
                        let name = data
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or_else(|| crate::i18n::tr_relationship_group_dm_fallback());
                        record_name(host, KEY_GROUPS, id, name);
                    }
                }
            }
            "CHANNEL_DELETE" if host.get_bool("groups", true) => {
                if let Some(id) = data.get("id").and_then(Value::as_str) {
                    if let Some(name) = take_name(host, KEY_GROUPS, id) {
                        emit_removal(
                            host,
                            crate::i18n::tr_relationship_title_removed_group(),
                            &crate::i18n::tr_relationship_body_removed_group(&name, id),
                        );
                    }
                }
            }
            "RELATIONSHIP_ADD" | "RELATIONSHIP_UPDATE" => {
                let rtype = data.get("type").and_then(Value::as_u64);
                if let Some(id) = data.get("id").and_then(Value::as_str) {
                    let name = r_username(data, id);
                    if rtype == Some(1) {
                        take_name(host, KEY_REQUESTS, id);
                        record_name(host, KEY_FRIENDS, id, &name);
                    } else if rtype == Some(3) || rtype == Some(4) {
                        record_name(host, KEY_REQUESTS, id, &name);
                    }
                }
            }
            "RELATIONSHIP_REMOVE" => {
                let rtype = data.get("type").and_then(Value::as_u64);
                if rtype == Some(1) && host.get_bool("friends", true) {
                    if let Some(id) = data.get("id").and_then(Value::as_str) {
                        let name =
                            take_name(host, KEY_FRIENDS, id).unwrap_or_else(|| id.to_string());
                        emit_removal(
                            host,
                            crate::i18n::tr_relationship_title_friend_removed(),
                            &crate::i18n::tr_relationship_body_friend_removed(&name, id),
                        );
                    }
                } else if (rtype == Some(3) || rtype == Some(4))
                    && host.get_bool("friendRequestCancels", true)
                {
                    if let Some(id) = data.get("id").and_then(Value::as_str) {
                        let name =
                            take_name(host, KEY_REQUESTS, id).unwrap_or_else(|| id.to_string());
                        emit_removal(
                            host,
                            crate::i18n::tr_relationship_title_request_cancelled(),
                            &crate::i18n::tr_relationship_body_request_cancelled(&name, id),
                        );
                    }
                }
            }
            _ => {}
        }
        Verdict::Pass
    }
}

fn r_username(data: &Value, fallback: &str) -> String {
    data.pointer("/user/username")
        .and_then(Value::as_str)
        .unwrap_or(fallback)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, Config, HostState};
    use serde_json::json;

    #[test]
    fn logs_friend_and_guild_removals() {
        let mut cfg = Config::default();
        cfg.set_enabled("relationshipNotifier", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(RelationshipNotifier)]);

        let mut ready = json!({
            "guilds": [{ "id": "g1", "name": "TestGuild" }],
            "relationships": [
                { "id": "u1", "type": 1, "user": { "username": "alice" } },
                { "id": "u2", "type": 3, "user": { "username": "bob" } }
            ]
        });
        chain.run_dispatch(&mut state, "READY", &mut ready);

        let mut del_rel = json!({ "id": "u1", "type": 1 });
        chain.run_dispatch(&mut state, "RELATIONSHIP_REMOVE", &mut del_rel);

        let mut del_req = json!({ "id": "u2", "type": 3 });
        chain.run_dispatch(&mut state, "RELATIONSHIP_REMOVE", &mut del_req);

        let mut del_guild = json!({ "id": "g1" });
        chain.run_dispatch(&mut state, "GUILD_DELETE", &mut del_guild);

        let logs = &state.logs;
        assert!(logs.iter().any(|l| l.contains("Unfriended by 'alice'")));
        assert!(logs.iter().any(|l| l.contains("Friend request from 'bob'")));
        assert!(logs.iter().any(|l| l.contains("Removed from guild 'TestGuild'")));
        assert_eq!(state.notifications.len(), 3);
    }
}
