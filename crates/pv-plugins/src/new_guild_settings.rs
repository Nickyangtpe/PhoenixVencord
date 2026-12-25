//! NewGuildSettings — automatically applies default notification/mute
//! preferences when joining a new guild (`GUILD_CREATE` after `READY` or
//! `GUILD_JOIN_REQUEST_UPDATE`) or via the guild context menu ("Apply NewGuildSettings").
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/newGuildSettings/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    route_matches, ContextMenuItem, ContextMenuKind, ContextMenuTarget, Event, EventKind, Host,
    HttpMethod, NotificationKind, Plugin, PluginMeta, SettingDef, SettingValue, Verdict,
};
use serde_json::{json, Value};
use std::sync::Arc;

const KEY_KNOWN_GUILDS: &str = "known_guilds";
const KEY_SELF_ID: &str = "self_user_id";
const GUILD_SETTINGS_OPT_IN_SHOW_ALL: u64 = 1 << 14;

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "guild",
        description: "Mute newly joined guilds automatically",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "messages",
        description: "Default message notifications (0=All, 1=Only @mentions, 2=Nothing, 3=Server Default)",
        default: SettingValue::Integer(3),
    },
    SettingDef {
        key: "everyone",
        description: "Suppress @everyone and @here by default",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "role",
        description: "Suppress all role @mentions by default",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "highlights",
        description: "Mute highlights automatically",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "events",
        description: "Mute new events automatically",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "showAllChannels",
        description: "Automatically enable Show All Channels when joining",
        default: SettingValue::Bool(true),
    },
];

static META: PluginMeta = PluginMeta {
    id: "newGuildSettings",
    name: "NewGuildSettings",
    description: "Automatically mute new servers and suppress @everyone / role pings",
    vencord_source: "../Vencord/src/plugins/newGuildSettings/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct NewGuildSettings;

fn build_guild_settings_body(host: &dyn Host) -> Value {
    let mut obj = serde_json::Map::new();
    obj.insert("muted".to_string(), Value::Bool(host.get_bool("guild", true)));
    obj.insert(
        "suppress_everyone".to_string(),
        Value::Bool(host.get_bool("everyone", true)),
    );
    obj.insert(
        "suppress_roles".to_string(),
        Value::Bool(host.get_bool("role", true)),
    );
    obj.insert(
        "mute_scheduled_events".to_string(),
        Value::Bool(host.get_bool("events", true)),
    );
    obj.insert(
        "notify_highlights".to_string(),
        Value::from(if host.get_bool("highlights", true) { 1 } else { 0 }),
    );
    let msg = host.get_i64("messages", 3);
    if (0..=2).contains(&msg) {
        obj.insert("message_notifications".to_string(), Value::from(msg));
    }
    if host.get_bool("showAllChannels", true) {
        obj.insert(
            "flags".to_string(),
            Value::from(GUILD_SETTINGS_OPT_IN_SHOW_ALL),
        );
    }
    Value::Object(obj)
}

fn queue_apply_settings(host: &mut dyn Host, guild_id: &str) {
    if guild_id.is_empty() || guild_id == "@me" || guild_id == "null" {
        return;
    }
    let body = build_guild_settings_body(host);
    host.queue_rest(
        HttpMethod::Patch,
        &format!("/users/@me/guilds/{guild_id}/settings"),
        Some(body),
    );
    host.log(
        "info",
        &format!("newGuildSettings: queued default settings PATCH for guild {guild_id}"),
    );
}

impl Plugin for NewGuildSettings {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_range(&self, key: &str) -> Option<(i64, i64, i64)> {
        match key {
            "messages" => Some((0, 3, 1)),
            _ => None,
        }
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest { method: HttpMethod::Patch, route }
                if route_matches("/users/@me/guilds/*/settings", route)
        ) || matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY" | "GUILD_CREATE" | "GUILD_JOIN_REQUEST_UPDATE"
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
                    host.kv_set(KEY_SELF_ID.to_string(), Value::String(uid.to_string()));
                }
                if let Some(guilds) = d.get("guilds").and_then(Value::as_array) {
                    let mut map = serde_json::Map::new();
                    for g in guilds {
                        if let Some(gid) = g.get("id").and_then(Value::as_str) {
                            map.insert(gid.to_string(), Value::Bool(true));
                        }
                    }
                    host.kv_set(KEY_KNOWN_GUILDS.to_string(), Value::Object(map));
                }
                Verdict::Pass
            }
            Event::GatewayDispatch {
                event_name: "GUILD_CREATE",
                d,
            } => {
                let Some(gid) = d.get("id").and_then(Value::as_str) else {
                    return Verdict::Pass;
                };
                let mut known = host
                    .kv_get(KEY_KNOWN_GUILDS)
                    .and_then(Value::as_object)
                    .cloned();
                if let Some(ref mut map) = known {
                    if !map.contains_key(gid) {
                        map.insert(gid.to_string(), Value::Bool(true));
                        host.kv_set(KEY_KNOWN_GUILDS.to_string(), Value::Object(map.clone()));
                        queue_apply_settings(host, gid);
                    }
                }
                Verdict::Pass
            }
            Event::GatewayDispatch {
                event_name: "GUILD_JOIN_REQUEST_UPDATE",
                d,
            } => {
                let status = d.get("status").and_then(Value::as_str);
                let req_uid = d.pointer("/request/user_id").and_then(Value::as_str);
                let self_uid = host
                    .kv_get(KEY_SELF_ID)
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                if status == Some("APPROVED") && req_uid == self_uid.as_deref() {
                    if let Some(gid) = d.get("guild_id").and_then(Value::as_str) {
                        queue_apply_settings(host, gid);
                    }
                }
                Verdict::Pass
            }
            Event::RestRequest {
                method: HttpMethod::Patch,
                route,
                body: Some(body),
                ..
            } if route_matches("/users/@me/guilds/*/settings", route) => {
                let Some(obj) = body.as_object_mut() else {
                    return Verdict::Pass;
                };
                let mut changed = false;
                if host.get_bool("guild", true) && !obj.contains_key("muted") {
                    obj.insert("muted".to_string(), Value::Bool(true));
                    changed = true;
                }
                if host.get_bool("everyone", true) && !obj.contains_key("suppress_everyone") {
                    obj.insert("suppress_everyone".to_string(), Value::Bool(true));
                    changed = true;
                }
                if host.get_bool("role", true) && !obj.contains_key("suppress_roles") {
                    obj.insert("suppress_roles".to_string(), Value::Bool(true));
                    changed = true;
                }
                if host.get_bool("events", true) && !obj.contains_key("mute_scheduled_events") {
                    obj.insert("mute_scheduled_events".to_string(), Value::Bool(true));
                    changed = true;
                }
                if host.get_bool("highlights", true) && !obj.contains_key("notify_highlights") {
                    obj.insert("notify_highlights".to_string(), json!(1));
                    changed = true;
                }
                let msg = host.get_i64("messages", 3);
                if (0..=2).contains(&msg) && !obj.contains_key("message_notifications") {
                    obj.insert("message_notifications".to_string(), json!(msg));
                    changed = true;
                }
                if host.get_bool("showAllChannels", true) && !obj.contains_key("flags") {
                    obj.insert("flags".to_string(), json!(GUILD_SETTINGS_OPT_IN_SHOW_ALL));
                    changed = true;
                }
                if changed {
                    Verdict::Changed
                } else {
                    Verdict::Pass
                }
            }
            _ => Verdict::Pass,
        }
    }

    fn context_menu_items(&self, target: &ContextMenuTarget) -> Vec<ContextMenuItem> {
        if target.kind != ContextMenuKind::Guild {
            return Vec::new();
        }
        vec![ContextMenuItem {
            id: "vc_newguildsettings_apply",
            label: crate::i18n::tr_ctx_apply_new_guild_settings().to_string(),
            danger: false,
            on_click: Arc::new(|_| {}),
        }]
    }

    fn on_context_menu_action(
        &self,
        host: &mut dyn Host,
        action_id: &str,
        target: &ContextMenuTarget,
    ) -> bool {
        if action_id != "vc_newguildsettings_apply" || target.kind != ContextMenuKind::Guild {
            return false;
        }
        if let Some(gid) = target.id.filter(|&id| id != 0) {
            queue_apply_settings(host, &gid.to_string());
            host.notify(
                crate::i18n::plugin_name("newGuildSettings", "NewGuildSettings"),
                crate::i18n::tr_new_guild_settings_applied(),
                NotificationKind::Success,
            );
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};

    #[test]
    fn injects_default_mute_and_suppress_flags_on_guild_settings_patch() {
        let mut cfg = Config::default();
        cfg.set_enabled("newGuildSettings", true);
        cfg.set_setting("newGuildSettings", "messages", SettingValue::Integer(1));
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NewGuildSettings)]);

        let mut body = Some(json!({}));
        let out = chain.run_rest_request(
            &mut host,
            HttpMethod::Patch,
            "/users/@me/guilds/999/settings",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Changed);
        let b = body.unwrap();
        assert_eq!(b["muted"], true);
        assert_eq!(b["suppress_everyone"], true);
        assert_eq!(b["suppress_roles"], true);
        assert_eq!(b["mute_scheduled_events"], true);
        assert_eq!(b["notify_highlights"], 1);
        assert_eq!(b["message_notifications"], 1);
        assert_eq!(b["flags"], GUILD_SETTINGS_OPT_IN_SHOW_ALL);
    }

    #[test]
    fn queues_patch_when_joining_new_guild_after_ready() {
        let mut cfg = Config::default();
        cfg.set_enabled("newGuildSettings", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NewGuildSettings)]);

        let mut ready = json!({ "user": { "id": "u1" }, "guilds": [{ "id": "g_old" }] });
        chain.run_dispatch(&mut host, "READY", &mut ready);
        assert!(host.drain_pending_rest().is_empty());

        let mut new_guild = json!({ "id": "g_new", "name": "New Server" });
        chain.run_dispatch(&mut host, "GUILD_CREATE", &mut new_guild);
        let pending = host.drain_pending_rest();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].method, HttpMethod::Patch);
        assert_eq!(pending[0].route, "/users/@me/guilds/g_new/settings");
        assert_eq!(pending[0].body.as_ref().unwrap()["muted"], true);
    }
}
