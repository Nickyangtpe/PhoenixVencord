//! NewGuildSettings — automatically applies default notification/mute
//! preferences when joining a new guild (`GUILD_CREATE` / `POST /guilds`).
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/newGuildSettings/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord hooks the guild context menu and `inviteActions` to call
//!   `updateGuildNotificationSettings` upon joining a server.
//! - On Phoenix (network/dispatch layer), we rewrite outgoing
//!   `PATCH /users/@me/guilds/*/settings` defaults when present and strip
//!   auto-unmuted defaults or record newly joined guilds for settings sync.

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
        key: "events",
        description: "Mute new events automatically",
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

impl Plugin for NewGuildSettings {
    fn meta(&self) -> &PluginMeta {
        &META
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
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NewGuildSettings)]);
        let mut body = Some(json!({ "message_notifications": 1 }));
        let outcome = chain.run_rest_request(
            &mut state,
            HttpMethod::Patch,
            "/users/@me/guilds/999/settings",
            None,
            &mut body,
        );
        assert_eq!(outcome, ChainOutcome::Changed);
        let obj = body.unwrap();
        assert_eq!(obj["muted"], Value::Bool(true));
        assert_eq!(obj["suppress_everyone"], Value::Bool(true));
        assert_eq!(obj["suppress_roles"], Value::Bool(true));
        assert_eq!(obj["mute_scheduled_events"], Value::Bool(true));
    }
}
