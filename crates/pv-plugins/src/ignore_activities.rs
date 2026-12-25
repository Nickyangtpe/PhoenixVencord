//! IgnoreActivities — filters specific games/apps and activity types from outgoing
//! Gateway `op: 3` (`PRESENCE_UPDATE`).
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/ignoreActivities/index.tsx` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "listMode",
        description: "Filter mode: Whitelist (keep listed even if type is ignored) or Blacklist (hide listed)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "idsList",
        description: "Comma-separated application IDs to filter",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "ignoredNames",
        description: "Comma-separated activity names to filter (case-insensitive)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "whitelistMode",
        description: "Legacy alias for listMode=Whitelist",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "ignorePlaying",
        description: "Ignore all Playing (type 0) activities",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "ignoreStreaming",
        description: "Ignore all Streaming (type 1) activities",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "ignoreListening",
        description: "Ignore all Listening (type 2) activities",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "ignoreWatching",
        description: "Ignore all Watching (type 3) activities",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "ignoreCompeting",
        description: "Ignore all Competing (type 5) activities",
        default: SettingValue::Bool(false),
    },
];

static META: PluginMeta = PluginMeta {
    id: "ignoreActivities",
    name: "IgnoreActivities",
    description: "Hide specific games, apps, or activity types from your Discord status",
    vencord_source: "../Vencord/src/plugins/ignoreActivities/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct IgnoreActivities;

impl Plugin for IgnoreActivities {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_choices(&self, key: &str) -> &'static [&'static str] {
        match key {
            "listMode" => &["Whitelist", "Blacklist"],
            _ => &[],
        }
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(kind, EventKind::GatewaySend { op: 3 })
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewaySend { op: 3, frame } = event else {
            return Verdict::Pass;
        };

        let mode_str = host.get_str("listMode", "");
        let whitelist = if mode_str.eq_ignore_ascii_case("Blacklist") {
            false
        } else if mode_str.eq_ignore_ascii_case("Whitelist") {
            true
        } else if host.get_bool("whitelistMode", false) {
            true
        } else {
            // Upstream Vencord defaults `listMode` to FilterMode.Whitelist.
            true
        };

        let ignore_playing = host.get_bool("ignorePlaying", false);
        let ignore_streaming = host.get_bool("ignoreStreaming", false);
        let ignore_listening = host.get_bool("ignoreListening", false);
        let ignore_watching = host.get_bool("ignoreWatching", false);
        let ignore_competing = host.get_bool("ignoreCompeting", false);

        let raw_names = host.get_str("ignoredNames", "");
        let raw_ids = host.get_str("idsList", "");
        let filters: Vec<String> = raw_names
            .split(',')
            .chain(raw_ids.split(','))
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect();

        let Some(arr) = frame
            .get_mut("d")
            .and_then(|d| d.get_mut("activities"))
            .and_then(Value::as_array_mut)
        else {
            return Verdict::Pass;
        };

        let before = arr.len();
        arr.retain(|act| {
            let act_type = act.get("type").and_then(Value::as_u64).unwrap_or(0);
            // Never filter Custom Status (type 4).
            if act_type == 4 {
                return true;
            }
            let act_name = act
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_ascii_lowercase();
            let act_id = act
                .get("application_id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_ascii_lowercase();
            let matched = !filters.is_empty()
                && filters
                    .iter()
                    .any(|n| n == &act_name || (!act_id.is_empty() && n == &act_id));
            if matched {
                // Upstream Vencord `isActivityTypeIgnored`:
                // - Whitelist: listed IDs/names are exempted from type filters.
                // - Blacklist: listed IDs/names are always ignored.
                return whitelist;
            }
            let type_ignored = match act_type {
                0 => ignore_playing,
                1 => ignore_streaming,
                2 => ignore_listening,
                3 => ignore_watching,
                5 => ignore_competing,
                _ => false,
            };
            !type_ignored
        });
        if arr.len() != before {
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
    fn filters_ignored_activities_by_name_id_and_type() {
        let mut cfg = Config::default();
        cfg.set_enabled("ignoreActivities", true);
        cfg.set_setting(
            "ignoreActivities",
            "listMode",
            SettingValue::String("Blacklist".into()),
        );
        cfg.set_setting(
            "ignoreActivities",
            "ignoredNames",
            SettingValue::String("SecretGame".into()),
        );
        cfg.set_setting(
            "ignoreActivities",
            "ignoreListening",
            SettingValue::Bool(true),
        );
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(IgnoreActivities)]);

        let mut payload = json!({
            "op": 3,
            "d": {
                "activities": [
                    { "name": "SecretGame", "type": 0 },
                    { "name": "Spotify", "type": 2 },
                    { "name": "AllowedGame", "type": 0 }
                ]
            }
        });
        assert_eq!(chain.run_send(&mut host, 3, &mut payload), ChainOutcome::Changed);
        assert_eq!(payload["d"]["activities"].as_array().unwrap().len(), 1);
        assert_eq!(payload["d"]["activities"][0]["name"], "AllowedGame");
    }

    #[test]
    fn whitelist_default_keeps_activities_when_filters_empty() {
        let mut cfg = Config::default();
        cfg.set_enabled("ignoreActivities", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(IgnoreActivities)]);

        let mut payload = json!({
            "op": 3,
            "d": {
                "activities": [{ "name": "AllowedGame", "type": 0 }]
            }
        });
        assert_eq!(chain.run_send(&mut host, 3, &mut payload), ChainOutcome::Pass);
        assert_eq!(payload["d"]["activities"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn whitelist_exempts_listed_app_when_type_is_ignored() {
        let mut cfg = Config::default();
        cfg.set_enabled("ignoreActivities", true);
        cfg.set_setting("ignoreActivities", "ignorePlaying", SettingValue::Bool(true));
        cfg.set_setting(
            "ignoreActivities",
            "idsList",
            SettingValue::String("12345".into()),
        );
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(IgnoreActivities)]);

        let mut payload = json!({
            "op": 3,
            "d": {
                "activities": [
                    { "name": "AllowedApp", "application_id": "12345", "type": 0 },
                    { "name": "OtherGame", "application_id": "99999", "type": 0 },
                    { "name": "My Status", "type": 4 }
                ]
            }
        });
        assert_eq!(chain.run_send(&mut host, 3, &mut payload), ChainOutcome::Changed);
        let acts = payload["d"]["activities"].as_array().unwrap();
        assert_eq!(acts.len(), 2);
        assert_eq!(acts[0]["name"], "AllowedApp");
        assert_eq!(acts[1]["name"], "My Status");
    }
}
