//! NoServerEmojis — removes custom server emojis from `READY` / `GUILD_CREATE` /
//! `GUILD_EMOJIS_UPDATE` dispatches so autocomplete only shows Unicode emojis.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/noServerEmojis/index.ts` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "shownEmojis",
        description: "Emojis to show: onlyUnicode, currentServer, or all",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "stripInGateway",
        description: "Strip custom server emojis from READY/GUILD_CREATE/GUILD_EMOJIS_UPDATE",
        default: SettingValue::Bool(true),
    },
];

static META: PluginMeta = PluginMeta {
    id: "noServerEmojis",
    name: "NoServerEmojis",
    description: "Do not show custom server emojis in the emoji picker/autocomplete",
    vencord_source: "../Vencord/src/plugins/noServerEmojis/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct NoServerEmojis;

fn clear_emojis(obj: &mut serde_json::Map<String, Value>) -> bool {
    let Some(arr) = obj.get_mut("emojis").and_then(Value::as_array_mut) else {
        return false;
    };
    if arr.is_empty() {
        return false;
    }
    arr.clear();
    true
}

impl Plugin for NoServerEmojis {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_choices(&self, key: &str) -> &'static [&'static str] {
        match key {
            "shownEmojis" => &["onlyUnicode", "currentServer", "all"],
            _ => &[],
        }
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY" | "GUILD_CREATE" | "GUILD_EMOJIS_UPDATE"
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch { event_name, d } = event else {
            return Verdict::Pass;
        };
        if !host.get_bool("stripInGateway", true)
            || host.get_str("shownEmojis", "onlyUnicode").eq_ignore_ascii_case("all")
        {
            return Verdict::Pass;
        }
        let changed = match event_name {
            "READY" => {
                let Some(guilds) = d.get_mut("guilds").and_then(Value::as_array_mut) else {
                    return Verdict::Pass;
                };
                let mut any = false;
                for g in guilds {
                    if let Some(obj) = g.as_object_mut() {
                        if clear_emojis(obj) {
                            any = true;
                        }
                    }
                }
                any
            }
            "GUILD_CREATE" | "GUILD_EMOJIS_UPDATE" => {
                d.as_object_mut().is_some_and(clear_emojis)
            }
            _ => false,
        };
        if changed {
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
    fn clears_guild_emojis_on_dispatch() {
        let mut cfg = Config::default();
        cfg.set_enabled("noServerEmojis", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoServerEmojis)]);

        let mut d = json!({ "emojis": [{ "id": "1", "name": "test" }] });
        let out = chain.run_dispatch(&mut host, "GUILD_EMOJIS_UPDATE", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["emojis"].as_array().unwrap().len(), 0);
    }
}
