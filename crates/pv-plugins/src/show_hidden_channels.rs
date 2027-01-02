//! ShowHiddenChannels — clears `VIEW_CHANNEL` (`1 << 10 = 1024`) from `permission_overwrites[*].deny`
//! on incoming `READY`, `GUILD_CREATE`, `CHANNEL_CREATE`, and `CHANNEL_UPDATE` dispatches so
//! Phoenix displays channels you cannot read in the sidebar.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/showHiddenChannels/index.ts` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord patches `PermissionStore.can` and renders a custom locked-channel banner/message.
//! - On the Gateway dispatch layer, clearing the `VIEW_CHANNEL` deny bit in `permission_overwrites`
//!   makes Phoenix's native channel list show hidden channels (server still enforces read access).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

const VIEW_CHANNEL_BIT: u64 = 1 << 10;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "showInReady",
    description: "Show hidden channels in the server channel list",
    default: SettingValue::Bool(true),
}];

static META: PluginMeta = PluginMeta {
    id: "showHiddenChannels",
    name: "ShowHiddenChannels",
    description: "Show channels that are normally hidden from your role",
    vencord_source: "../Vencord/src/plugins/showHiddenChannels/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct ShowHiddenChannels;

fn clear_view_deny_in_channel(ch: &mut Value) -> bool {
    let Some(overwrites) = ch
        .get_mut("permission_overwrites")
        .and_then(Value::as_array_mut)
    else {
        return false;
    };
    let mut changed = false;
    for ow in overwrites {
        let Some(obj) = ow.as_object_mut() else {
            continue;
        };
        let deny_val = match obj.get("deny") {
            Some(Value::String(s)) => s.parse::<u64>().ok(),
            Some(Value::Number(n)) => n.as_u64(),
            _ => None,
        };
        if let Some(deny) = deny_val {
            if deny & VIEW_CHANNEL_BIT != 0 {
                let next = deny & !VIEW_CHANNEL_BIT;
                obj.insert("deny".to_string(), Value::String(next.to_string()));
                changed = true;
            }
        }
    }
    changed
}

fn ensure_everyone_view_channel(guild: &mut Value) -> bool {
    let Some(guild_id) = guild.get("id").and_then(Value::as_str).map(str::to_string) else {
        return false;
    };
    let Some(roles) = guild.get_mut("roles").and_then(Value::as_array_mut) else {
        return false;
    };
    let mut changed = false;
    for role in roles {
        let Some(obj) = role.as_object_mut() else {
            continue;
        };
        if obj.get("id").and_then(Value::as_str) != Some(guild_id.as_str()) {
            continue;
        }
        let perms_val = match obj.get("permissions") {
            Some(Value::String(s)) => s.parse::<u64>().ok(),
            Some(Value::Number(n)) => n.as_u64(),
            _ => None,
        };
        if let Some(perms) = perms_val {
            if perms & VIEW_CHANNEL_BIT == 0 {
                obj.insert(
                    "permissions".to_string(),
                    Value::String((perms | VIEW_CHANNEL_BIT).to_string()),
                );
                changed = true;
            }
        }
    }
    changed
}

fn clear_in_channels_array(channels: &mut Value) -> bool {
    let Some(arr) = channels.as_array_mut() else {
        return false;
    };
    let mut changed = false;
    for ch in arr {
        if clear_view_deny_in_channel(ch) {
            changed = true;
        }
    }
    changed
}

impl Plugin for ShowHiddenChannels {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY" | "GUILD_CREATE" | "CHANNEL_CREATE" | "CHANNEL_UPDATE"
            }
        ) || matches!(
            kind,
            EventKind::RestResponse {
                method: pv_core::HttpMethod::Get,
                route,
                ..
            } if pv_core::route_matches("/guilds/*/channels", route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        if !host.get_bool("showInReady", true) {
            return Verdict::Pass;
        }
        // When the native `sub_14BE9F2F0` permission hook is active, leave raw
        // `permission_overwrites` untouched so `libdiscord` computes the exact
        // `list_id` matching server `GUILD_MEMBER_LIST_UPDATE` frames.
        if host
            .kv_get("_pv_native_ui")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            return Verdict::Pass;
        }

        let changed = match event {
            Event::RestResponse {
                body: Some(body), ..
            } => clear_in_channels_array(body),
            Event::GatewayDispatch { event_name, d } => match event_name {
                "READY" => {
                    let Some(guilds) = d.get_mut("guilds").and_then(Value::as_array_mut) else {
                        return Verdict::Pass;
                    };
                    let mut any = false;
                    for g in guilds {
                        if ensure_everyone_view_channel(g) {
                            any = true;
                        }
                        if let Some(chs) = g.get_mut("channels") {
                            if clear_in_channels_array(chs) {
                                any = true;
                            }
                        }
                    }
                    any
                }
                "GUILD_CREATE" => {
                    let mut any = ensure_everyone_view_channel(d);
                    if let Some(chs) = d.get_mut("channels") {
                        if clear_in_channels_array(chs) {
                            any = true;
                        }
                    }
                    any
                }
                "CHANNEL_CREATE" | "CHANNEL_UPDATE" => clear_view_deny_in_channel(d),
                _ => false,
            },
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
    fn clears_view_channel_deny_overwrite() {
        let mut cfg = Config::default();
        cfg.set_enabled("showHiddenChannels", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(ShowHiddenChannels)]);

        let mut d = json!({
            "id": "999",
            "roles": [
                { "id": "999", "permissions": "0" }
            ],
            "channels": [{
                "id": "10",
                "permission_overwrites": [
                    { "id": "1", "type": 0, "allow": "0", "deny": "1024" }
                ]
            }]
        });
        let out = chain.run_dispatch(&mut host, "GUILD_CREATE", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["roles"][0]["permissions"], "1024");
        assert_eq!(d["channels"][0]["permission_overwrites"][0]["deny"], "0");
    }

    #[test]
    fn passes_through_when_native_hook_is_installed() {
        let mut cfg = Config::default();
        cfg.set_enabled("showHiddenChannels", true);
        let mut host = HostState::new(cfg);
        host.kv
            .entry("showHiddenChannels".to_string())
            .or_default()
            .insert("_pv_native_ui".to_string(), Value::Bool(true));
        let chain = Chain::new(vec![Box::new(ShowHiddenChannels)]);

        let mut d = json!({
            "id": "999",
            "roles": [
                { "id": "999", "permissions": "0" }
            ],
            "channels": [{
                "id": "10",
                "permission_overwrites": [
                    { "id": "1", "type": 0, "allow": "0", "deny": "1024" }
                ]
            }]
        });
        let out = chain.run_dispatch(&mut host, "GUILD_CREATE", &mut d);
        assert_eq!(out, ChainOutcome::Pass);
        assert_eq!(d["roles"][0]["permissions"], "0");
        assert_eq!(d["channels"][0]["permission_overwrites"][0]["deny"], "1024");
    }
}
