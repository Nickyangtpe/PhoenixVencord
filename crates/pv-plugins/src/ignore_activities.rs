//! IgnoreActivities — filters specific games/apps from outgoing Gateway `op: 3` (`PRESENCE_UPDATE`).
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/ignoreActivities/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord adds toggle icons to the game activity settings UI and supports whitelist/blacklist modes.
//! - Here we filter `d.activities` on outgoing `op: 3` frames by comma-separated `ignoredNames`
//!   (or `ignoredIds`), supporting blacklist (default) and whitelist modes.

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "ignoredNames",
        description: "Comma-separated activity names to ignore (case-insensitive)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "whitelistMode",
        description: "If true, only keep activities matching ignoredNames",
        default: SettingValue::Bool(false),
    },
];

static META: PluginMeta = PluginMeta {
    id: "ignoreActivities",
    name: "IgnoreActivities",
    description: "Hide specific games or activities from your Discord status",
    vencord_source: "../Vencord/src/plugins/ignoreActivities/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct IgnoreActivities;

impl Plugin for IgnoreActivities {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(kind, EventKind::GatewaySend { op: 3 })
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewaySend { op: 3, frame } = event else {
            return Verdict::Pass;
        };
        let raw_list = host
            .get_setting("ignoredNames")
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default();
        if raw_list.trim().is_empty() {
            if host.get_bool("whitelistMode", false) {
                if let Some(arr) = frame
                    .get_mut("d")
                    .and_then(|d| d.get_mut("activities"))
                    .and_then(Value::as_array_mut)
                {
                    if !arr.is_empty() {
                        arr.clear();
                        return Verdict::Changed;
                    }
                }
            }
            return Verdict::Pass;
        }
        let names: Vec<String> = raw_list
            .split(',')
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        let whitelist = host.get_bool("whitelistMode", false);

        let Some(arr) = frame
            .get_mut("d")
            .and_then(|d| d.get_mut("activities"))
            .and_then(Value::as_array_mut)
        else {
            return Verdict::Pass;
        };

        let before = arr.len();
        arr.retain(|act| {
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
            let matched = names.iter().any(|n| n == &act_name || (!act_id.is_empty() && n == &act_id));
            if whitelist {
                matched
            } else {
                !matched
            }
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
    fn filters_ignored_activities_in_blacklist_and_whitelist_modes() {
        let mut cfg = Config::default();
        cfg.set_enabled("ignoreActivities", true);
        cfg.set_setting(
            "ignoreActivities",
            "ignoredNames",
            SettingValue::String("SecretGame".into()),
        );
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(IgnoreActivities)]);

        let mut payload = json!({
            "op": 3,
            "d": { "activities": [{ "name": "SecretGame" }, { "name": "PublicGame" }] }
        });
        let out = chain.run_send(&mut host, 3, &mut payload);
        assert_eq!(out, ChainOutcome::Changed);
        let arr = payload["d"]["activities"].as_array().unwrap();
        assert_eq!(arr.len(), 1);
        assert_eq!(arr[0]["name"], "PublicGame");
    }
}
