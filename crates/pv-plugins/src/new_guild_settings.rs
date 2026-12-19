//! NewGuildSettings — automatically applies default notification/mute
//! preferences when joining a new guild (`PATCH /users/@me/guilds/*/settings`).
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/newGuildSettings/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;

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
        default: SettingValue::Bool(false),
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
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::RestRequest {
            method: HttpMethod::Patch,
            route,
            body: Some(body),
            ..
        } = event
        else {
            return Verdict::Pass;
        };
        if !route_matches("/users/@me/guilds/*/settings", route) {
            return Verdict::Pass;
        }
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
        if !obj.contains_key("notify_highlights") {
            let hl = if host.get_bool("highlights", true) { 1 } else { 0 };
            obj.insert("notify_highlights".to_string(), Value::from(hl));
            changed = true;
        }
        let msg_notif = host.get_i64("messages", 3);
        if (0..=2).contains(&msg_notif) && !obj.contains_key("message_notifications") {
            obj.insert("message_notifications".to_string(), Value::from(msg_notif));
            changed = true;
        }
        if changed {
            host.log("info", "newGuildSettings: applied default guild notification flags");
            Verdict::Changed
        } else {
            Verdict::Pass
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn injects_default_mute_and_suppress_flags_on_guild_settings_patch() {
        let mut cfg = Config::default();
        cfg.set_enabled("newGuildSettings", true);
        cfg.set_setting("newGuildSettings", "messages", SettingValue::Integer(1));
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NewGuildSettings)]);
        let mut body = Some(json!({}));
        let out = chain.run_rest_request(
            &mut state,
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
    }
}
