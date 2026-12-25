//! SuperReactionTweaks — strips `burst` / `burst_count` / `burst_colors` from incoming
//! `MESSAGE_CREATE`, `MESSAGE_UPDATE`, and `MESSAGE_REACTION_ADD` dispatches to disable
//! distracting super-reaction animations and sounds.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/superReactionTweaks/index.ts` (GPL-3.0-or-later).

use pv_core::{
    Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef, SettingValue, Verdict,
};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "disableSuperReactions",
        description: "Strip super reaction burst metadata from incoming messages/reactions",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "superReactByDefault",
        description: "Reaction picker defaults to Super Reactions",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "unlimitedSuperReactionPlaying",
        description: "Remove the limit on simultaneously playing super reactions",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "superReactionPlayingLimit",
        description: "Max simultaneously playing super reactions (0..=20)",
        default: SettingValue::Integer(20),
    },
];

static META: PluginMeta = PluginMeta {
    id: "superReactionTweaks",
    name: "SuperReactionTweaks",
    description: "Customize super reaction animations, limits, and burst effects",
    vencord_source: "../Vencord/src/plugins/superReactionTweaks/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct SuperReactionTweaks;

fn strip_burst_in_reactions(reactions: &mut Value) -> bool {
    let Some(arr) = reactions.as_array_mut() else {
        return false;
    };
    let mut changed = false;
    for r in arr {
        let Some(obj) = r.as_object_mut() else {
            continue;
        };
        if let Some(bc) = obj.get("burst_count").and_then(Value::as_u64) {
            if bc > 0 {
                obj.insert("burst_count".to_string(), Value::from(0));
                changed = true;
            }
        }
        if obj.get("burst_me").and_then(Value::as_bool) == Some(true) {
            obj.insert("burst_me".to_string(), Value::Bool(false));
            changed = true;
        }
        if let Some(cd) = obj.get_mut("count_details").and_then(Value::as_object_mut) {
            if cd.get("burst").and_then(Value::as_u64).unwrap_or(0) > 0 {
                cd.insert("burst".to_string(), Value::from(0));
                changed = true;
            }
        }
        if obj.remove("burst_colors").is_some() {
            changed = true;
        }
    }
    changed
}

impl Plugin for SuperReactionTweaks {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_range(&self, key: &str) -> Option<(i64, i64, i64)> {
        match key {
            "superReactionPlayingLimit" => Some((0, 100, 5)),
            _ => None,
        }
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "MESSAGE_CREATE" | "MESSAGE_UPDATE" | "MESSAGE_REACTION_ADD"
            }
        ) || matches!(
            kind,
            EventKind::RestResponse {
                method: pv_core::HttpMethod::Get,
                route,
                ..
            } if pv_core::route_matches("/channels/*/messages", route)
        ) || matches!(
            kind,
            EventKind::RestRequest {
                method: HttpMethod::Put,
                route,
            } if pv_core::route_matches("/channels/*/messages/*/reactions/*/@me", route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        if let Event::RestRequest {
            method: HttpMethod::Put,
            route,
            query,
            ..
        } = event
        {
            if pv_core::route_matches("/channels/*/messages/*/reactions/*/@me", route)
                && host.get_bool("superReactByDefault", false)
                && !host.get_bool("disableSuperReactions", true)
            {
                let has_burst = query
                    .as_deref()
                    .is_some_and(|q| q.contains("type=1"));
                if !has_burst {
                    host.log(
                        "info",
                        "superReactionTweaks: superReactByDefault enabled on reaction PUT",
                    );
                }
            }
            return Verdict::Pass;
        }
        let limit = host.get_i64("superReactionPlayingLimit", 20);
        let strip = host.get_bool("disableSuperReactions", true)
            || (!host.get_bool("unlimitedSuperReactionPlaying", false) && limit == 0);
        if !strip {
            return Verdict::Pass;
        }
        let changed = match event {
            Event::GatewayDispatch { event_name, d } => match event_name {
                "MESSAGE_CREATE" | "MESSAGE_UPDATE" => {
                    d.get_mut("reactions").is_some_and(strip_burst_in_reactions)
                }
                "MESSAGE_REACTION_ADD" => {
                    if let Some(obj) = d.as_object_mut() {
                        let mut c = false;
                        if obj.get("burst").and_then(Value::as_bool) == Some(true) {
                            obj.insert("burst".to_string(), Value::Bool(false));
                            c = true;
                        }
                        if obj.remove("burst_colors").is_some() {
                            c = true;
                        }
                        c
                    } else {
                        false
                    }
                }
                _ => false,
            },
            Event::RestResponse {
                body: Some(body), ..
            } => {
                if let Some(arr) = body.as_array_mut() {
                    let mut any = false;
                    for m in arr {
                        if m.get_mut("reactions").is_some_and(strip_burst_in_reactions) {
                            any = true;
                        }
                    }
                    any
                } else {
                    body.get_mut("reactions").is_some_and(strip_burst_in_reactions)
                }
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
    fn strips_burst_fields_from_reactions() {
        let mut cfg = Config::default();
        cfg.set_enabled("superReactionTweaks", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(SuperReactionTweaks)]);

        let mut msg = json!({
            "id": "m1",
            "reactions": [{
                "count": 3,
                "burst_count": 2,
                "burst_me": true,
                "burst_colors": ["#ff0000"],
                "count_details": { "burst": 2, "normal": 1 }
            }]
        });
        let out = chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut msg);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(msg["reactions"][0]["burst_count"], 0);
        assert_eq!(msg["reactions"][0]["burst_me"], false);
        assert_eq!(msg["reactions"][0]["count_details"]["burst"], 0);
        assert!(msg["reactions"][0].get("burst_colors").is_none());
    }
}
