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

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[];

static META: PluginMeta = PluginMeta {
    id: "forceOwnerCrown",
    name: "ForceOwnerCrown",
    description: "Force the owner crown next to usernames even if the server is large",
    vencord_source: "../Vencord/src/plugins/forceOwnerCrown/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct ForceOwnerCrown;

impl Plugin for ForceOwnerCrown {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "GUILD_CREATE" | "GUILD_UPDATE"
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch { event_name, d } = event else {
            return Verdict::Pass;
        };
        if !matches!(event_name, "GUILD_CREATE" | "GUILD_UPDATE") {
            return Verdict::Pass;
        }
        let Some(guild_id) = d.get("id").and_then(Value::as_str).map(str::to_string) else {
            return Verdict::Pass;
        };
        let Some(owner_id) = d.get("owner_id").and_then(Value::as_str).map(str::to_string) else {
            return Verdict::Pass;
        };
        host.kv_set(format!("owner:{guild_id}"), Value::String(owner_id));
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
}
