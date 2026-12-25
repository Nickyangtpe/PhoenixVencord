//! Experiments — enables Discord's built-in Experiments / Developer Options / Build Overrides
//! tabs in User Settings by setting the `STAFF` flag (`1 << 0`) on `READY` `d.user.flags`.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/experiments/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord patches `ExperimentStore.isDeveloper` and `UserStore.getCurrentUser().flags |= STAFF`.
//! - On the network/dispatch layer, we set `d.user.flags |= 1` (and `public_flags |= 1`) in the
//!   incoming `READY` Gateway dispatch so Phoenix unlocks its native `Experiments` and
//!   `Developer Options` settings pages.

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;

const STAFF_FLAG: u64 = 1 << 0;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "enableStaffFlag",
    description: "Set STAFF flag on READY user object to unlock Experiments & Developer Options",
    default: SettingValue::Bool(true),
}];

static META: PluginMeta = PluginMeta {
    id: "experiments",
    name: "Experiments",
    description: "Enable Discord Experiments and Developer Options in User Settings",
    vencord_source: "../Vencord/src/plugins/experiments/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct Experiments;

impl Plugin for Experiments {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY" | "USER_UPDATE"
            }
        ) || matches!(
            kind,
            EventKind::RestResponse {
                method: HttpMethod::Get,
                route,
                ..
            } if route_matches("/users/@me", route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        if !host.get_bool("enableStaffFlag", true) {
            return Verdict::Pass;
        }

        let user = match event {
            Event::GatewayDispatch {
                event_name: "READY",
                d,
            } => d.get_mut("user").and_then(Value::as_object_mut),
            Event::GatewayDispatch {
                event_name: "USER_UPDATE",
                d,
            } => d.as_object_mut(),
            Event::RestResponse {
                method: HttpMethod::Get,
                route,
                body: Some(body),
                ..
            } if route_matches("/users/@me", route) => body.as_object_mut(),
            _ => return Verdict::Pass,
        };

        let Some(user) = user else {
            return Verdict::Pass;
        };

        let cur = user.get("flags").and_then(Value::as_u64).unwrap_or(0);
        let cur_pub = user.get("public_flags").and_then(Value::as_u64).unwrap_or(0);
        if (cur & STAFF_FLAG != 0) && (cur_pub & STAFF_FLAG != 0) {
            return Verdict::Pass;
        }
        if cur & STAFF_FLAG == 0 {
            user.insert("flags".to_string(), Value::from(cur | STAFF_FLAG));
        }
        if cur_pub & STAFF_FLAG == 0 {
            user.insert(
                "public_flags".to_string(),
                Value::from(cur_pub | STAFF_FLAG),
            );
        }
        host.log("info", "experiments: enabled STAFF flag on user payload");
        Verdict::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn sets_staff_flag_on_ready() {
        let mut cfg = Config::default();
        cfg.set_enabled("experiments", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(Experiments)]);

        let mut d = json!({ "user": { "id": "1", "flags": 0, "public_flags": 0 } });
        let out = chain.run_dispatch(&mut host, "READY", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["user"]["flags"], 1);
        assert_eq!(d["user"]["public_flags"], 1);
    }
}
