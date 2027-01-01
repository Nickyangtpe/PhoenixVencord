//! ForceOwnerCrown — ensures the guild owner's ID is consistently exposed and
//! noted in Gateway guild payloads, matching Vencord's ForceOwnerCrown intent.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/forceOwnerCrown/index.ts` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord patches the React member-list decorator `isOwner` check to compare
//!   against `GuildStore.getGuild(guildId)?.ownerId`.
//! - On Phoenix (network/dispatch layer), Discord already delivers `owner_id` in
//!   `GUILD_CREATE` / `GUILD_UPDATE`, but large guilds or partial syncs can omit
//!   or desync crown hints on member objects. We normalize `owner_id` /
//!   `d.owner_id` tracking in host KV and mark `owner_id` presence when
//!   available.

pub mod offline_owner;

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "showOfflineOwner",
    description: "Force showing the guild owner with the owner crown even when offline",
    default: SettingValue::Bool(true),
}];

static META: PluginMeta = PluginMeta {
    id: "forceOwnerCrown",
    name: "ForceOwnerCrown",
    description: "Force the owner crown next to usernames even if the server is large",
    vencord_source: "../Vencord/src/plugins/forceOwnerCrown/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct ForceOwnerCrown;

fn record_guild_owner(host: &mut dyn Host, guild: &Value) {
    if let Some((guild_id, owner_id)) = offline_owner::record_guild(guild) {
        host.kv_set(format!("owner:{guild_id}"), Value::String(owner_id));
    }
}

impl Plugin for ForceOwnerCrown {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY"
                    | "GUILD_CREATE"
                    | "GUILD_UPDATE"
                    | "GUILD_MEMBERS_CHUNK"
                    | "GUILD_MEMBER_ADD"
                    | "GUILD_MEMBER_UPDATE"
                    | "GUILD_MEMBER_LIST_UPDATE"
            }
        ) || matches!(
            kind,
            EventKind::RestResponse {
                method: pv_core::HttpMethod::Get,
                route,
                ..
            } if pv_core::route_matches("/guilds/*/members/*", route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        match event {
            Event::RestResponse {
                method: pv_core::HttpMethod::Get,
                route,
                status: 200..=299,
                body: Some(body),
                ..
            } => {
                let parts: Vec<&str> = route.split('/').filter(|s| !s.is_empty()).collect();
                // /guilds/{guild_id}/members/{user_id}
                if parts.len() == 4 && parts[0] == "guilds" && parts[2] == "members" {
                    let guild_id = parts[1];
                    offline_owner::set_fetched_owner_member(guild_id, body.clone());
                    host.log(
                        "info",
                        &format!("[foc-offline] successfully fetched owner member guild={guild_id}"),
                    );
                }
            }
            Event::RestResponse {
                method: pv_core::HttpMethod::Get,
                route,
                status,
                ..
            } if status >= 400 => {
                let parts: Vec<&str> = route.split('/').filter(|s| !s.is_empty()).collect();
                if parts.len() == 4 && parts[0] == "guilds" && parts[2] == "members" {
                    let guild_id = parts[1];
                    offline_owner::release_owner_fetch(guild_id);
                }
            }
            Event::GatewayDispatch { event_name, d } => match event_name {
                "READY" => {
                    if let Some(guilds) = d.get("guilds").and_then(Value::as_array) {
                        for guild in guilds {
                            record_guild_owner(host, guild);
                        }
                    }
                }
                "GUILD_CREATE" | "GUILD_UPDATE" => {
                    record_guild_owner(host, d);
                }
                "GUILD_MEMBERS_CHUNK" => {
                    offline_owner::record_members_chunk(d);
                }
                "GUILD_MEMBER_ADD" | "GUILD_MEMBER_UPDATE" => {
                    offline_owner::record_member_event(d);
                }
                "GUILD_MEMBER_LIST_UPDATE" => {
                    if host.get_bool("showOfflineOwner", true) {
                        match offline_owner::inject_offline_owner_in_list_update(d) {
                            offline_owner::InjectResult::Injected {
                                guild_id,
                                owner_id,
                                group_id,
                                created_group,
                            } => {
                                host.log(
                                    "info",
                                    &format!(
                                        "[foc-offline] injected owner={owner_id} guild={guild_id} group={group_id} created_group={created_group}"
                                    ),
                                );
                                return Verdict::Changed;
                            }
                            offline_owner::InjectResult::Shifted { .. } => {
                                return Verdict::Changed;
                            }
                            offline_owner::InjectResult::AlreadyPresent => {
                                let gid = d.get("guild_id").and_then(Value::as_str).unwrap_or("?");
                                host.log(
                                    "info",
                                    &format!("[foc-offline] already present guild={gid}"),
                                );
                            }
                            offline_owner::InjectResult::MissingOwnerMember {
                                guild_id,
                                owner_id,
                            } => {
                                host.log(
                                    "info",
                                    &format!(
                                        "[foc-offline] missing owner member guild={guild_id} owner={owner_id}"
                                    ),
                                );
                                if let Some(target_owner) = offline_owner::claim_owner_fetch(&guild_id) {
                                    host.queue_rest(
                                        pv_core::HttpMethod::Get,
                                        &format!("/guilds/{guild_id}/members/{target_owner}"),
                                        None,
                                    );
                                    host.log(
                                        "info",
                                        &format!(
                                            "[foc-offline] queued REST member fetch guild={guild_id} owner={target_owner}"
                                        ),
                                    );
                                }
                            }
                            offline_owner::InjectResult::NoChange => {}
                        }
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Verdict::Pass
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, Config, HostState};
    use serde_json::json;

    #[test]
    fn records_guild_owner_id_on_guild_create() {
        let mut cfg = Config::default();
        cfg.set_enabled("forceOwnerCrown", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(ForceOwnerCrown)]);
        let mut d = json!({ "id": "111", "owner_id": "222" });
        chain.run_dispatch(&mut state, "GUILD_CREATE", &mut d);
        assert_eq!(
            state.kv["forceOwnerCrown"]["owner:111"],
            Value::String("222".into())
        );
    }

    #[test]
    fn records_guild_owners_from_ready() {
        let mut cfg = Config::default();
        cfg.set_enabled("forceOwnerCrown", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(ForceOwnerCrown)]);
        let mut d = json!({
            "guilds": [
                { "id": "10", "owner_id": "20" },
                { "id": "30", "properties": { "owner_id": "40" } }
            ]
        });
        chain.run_dispatch(&mut state, "READY", &mut d);
        assert_eq!(
            state.kv["forceOwnerCrown"]["owner:10"],
            Value::String("20".into())
        );
        assert_eq!(
            state.kv["forceOwnerCrown"]["owner:30"],
            Value::String("40".into())
        );
    }

    #[test]
    fn show_offline_owner_defaults_to_true() {
        let def = ForceOwnerCrown
            .meta()
            .settings
            .iter()
            .find(|s| s.key == "showOfflineOwner")
            .expect("showOfflineOwner setting");
        assert_eq!(def.default.as_bool(), Some(true));
    }
}
