//! NoProfileThemes — strips Nitro `theme_colors` from other users' profile dispatches.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/noProfileThemes/index.ts` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord patches `UserProfile.canEditThemes` client-side.
//! - On the Gateway dispatch layer, we strip `theme_colors` from `USER_PROFILE_UPDATE` and
//!   `READY` `users[*]` for non-current users.

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[];

static META: PluginMeta = PluginMeta {
    id: "noProfileThemes",
    name: "NoProfileThemes",
    description: "Remove Nitro profile theme colors from other users",
    vencord_source: "../Vencord/src/plugins/noProfileThemes/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct NoProfileThemes;

impl Plugin for NoProfileThemes {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY" | "USER_PROFILE_UPDATE"
            }
        ) || matches!(
            kind,
            EventKind::RestResponse {
                method: pv_core::HttpMethod::Get,
                route,
                ..
            } if pv_core::route_matches("/users/*/profile", route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        if let Event::RestResponse {
            body: Some(body), ..
        } = event
        {
            let self_id = host.kv_get("self_id").and_then(Value::as_str);
            let uid = body.pointer("/user/id").and_then(Value::as_str);
            if uid.is_some() && uid == self_id {
                return Verdict::Pass;
            }
            if let Some(prof) = body.get_mut("user_profile").and_then(Value::as_object_mut) {
                if prof.remove("theme_colors").is_some() {
                    return Verdict::Changed;
                }
            }
            return Verdict::Pass;
        }
        let Event::GatewayDispatch { event_name, d } = event else {
            return Verdict::Pass;
        };

        match event_name {
            "READY" => {
                if let Some(me) = d
                    .get("user")
                    .and_then(|u| u.get("id"))
                    .and_then(Value::as_str)
                    .map(str::to_string)
                {
                    host.kv_set("self_id".to_string(), Value::String(me));
                }
                let self_id = host.kv_get("self_id").and_then(Value::as_str).map(str::to_string);
                let Some(users) = d.get_mut("users").and_then(Value::as_array_mut) else {
                    return Verdict::Pass;
                };
                let mut changed = false;
                for u in users {
                    let uid = u.get("id").and_then(Value::as_str);
                    if uid.is_some() && uid == self_id.as_deref() {
                        continue;
                    }
                    if let Some(obj) = u.as_object_mut() {
                        if obj.remove("theme_colors").is_some() {
                            changed = true;
                        }
                    }
                }
                if changed {
                    Verdict::Changed
                } else {
                    Verdict::Pass
                }
            }
            "USER_PROFILE_UPDATE" => {
                let self_id = host.kv_get("self_id").and_then(Value::as_str);
                let uid = d.get("user_id").and_then(Value::as_str);
                if uid.is_some() && uid == self_id {
                    return Verdict::Pass;
                }
                let mut changed = false;
                if let Some(obj) = d.as_object_mut() {
                    if obj.remove("theme_colors").is_some() {
                        changed = true;
                    }
                    if let Some(prof) = obj.get_mut("user_profile").and_then(Value::as_object_mut) {
                        if prof.remove("theme_colors").is_some() {
                            changed = true;
                        }
                    }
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn strips_other_users_theme_colors() {
        let mut cfg = Config::default();
        cfg.set_enabled("noProfileThemes", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoProfileThemes)]);

        let mut d = json!({
            "user": { "id": "1" },
            "users": [
                { "id": "1", "theme_colors": [1, 2] },
                { "id": "2", "theme_colors": [3, 4] }
            ]
        });
        let out = chain.run_dispatch(&mut host, "READY", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert!(d["users"][0].get("theme_colors").is_some());
        assert!(d["users"][1].get("theme_colors").is_none());
    }
}
