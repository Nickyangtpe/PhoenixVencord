//! NoPendingCount — clears pending friend-request badge count on `READY` so the
//! pending notifications badge stays quiet.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/noPendingCount/index.ts` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "hideFriendRequestsCount",
    description: "Hide pending incoming friend request relationships in READY",
    default: SettingValue::Bool(true),
}];

static META: PluginMeta = PluginMeta {
    id: "noPendingCount",
    name: "NoPendingCount",
    description: "Removes the unread badge count for pending friend requests",
    vencord_source: "../Vencord/src/plugins/noPendingCount/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct NoPendingCount;

impl Plugin for NoPendingCount {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(kind, EventKind::GatewayDispatch { event_name: "READY" })
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch {
            event_name: "READY",
            d,
        } = event
        else {
            return Verdict::Pass;
        };
        if !host.get_bool("hideFriendRequestsCount", true) {
            return Verdict::Pass;
        }
        let Some(rels) = d.get_mut("relationships").and_then(Value::as_array_mut) else {
            return Verdict::Pass;
        };
        let before = rels.len();
        rels.retain(|r| r.get("type").and_then(Value::as_u64) != Some(3));
        if rels.len() != before {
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
    fn filters_incoming_pending_friend_requests() {
        let mut cfg = Config::default();
        cfg.set_enabled("noPendingCount", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoPendingCount)]);

        let mut d = json!({
            "relationships": [
                { "id": "1", "type": 1 },
                { "id": "2", "type": 3 }
            ]
        });
        let out = chain.run_dispatch(&mut host, "READY", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["relationships"].as_array().unwrap().len(), 1);
    }
}
