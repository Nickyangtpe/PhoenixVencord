//! SuperReactionTweaks — strips `burst` / `burst_count` / `burst_colors` from incoming
//! `MESSAGE_CREATE`, `MESSAGE_UPDATE`, and `MESSAGE_REACTION_ADD` dispatches to disable
//! distracting super-reaction animations and sounds.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/superReactionTweaks/index.ts` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "disableSuperReactions",
    description: "Strip super reaction burst metadata from incoming messages/reactions",
    default: SettingValue::Bool(true),
}];

static META: PluginMeta = PluginMeta {
    id: "superReactionTweaks",
    name: "SuperReactionTweaks",
    description: "Disable super reaction animations and burst effects",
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
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        if !host.get_bool("disableSuperReactions", true) {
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
    fn strips_burst_metadata_from_reaction_add() {
        let mut cfg = Config::default();
        cfg.set_enabled("superReactionTweaks", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(SuperReactionTweaks)]);

        let mut d = json!({ "burst": true, "burst_colors": ["#ff0000"] });
        let out = chain.run_dispatch(&mut host, "MESSAGE_REACTION_ADD", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["burst"], false);
        assert!(d.get("burst_colors").is_none());
    }
}
