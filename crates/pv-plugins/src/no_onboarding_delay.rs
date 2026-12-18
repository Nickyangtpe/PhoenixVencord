//! NoOnboardingDelay — clears `onboarding` delay/prompts or sets `default_channel_ids`
//! flags on `GUILD_CREATE` / `READY` so server onboarding doesn't block channel access.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/noOnboardingDelay/index.ts` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[];

static META: PluginMeta = PluginMeta {
    id: "noOnboardingDelay",
    name: "NoOnboardingDelay",
    description: "Skips the slow server onboarding delay",
    vencord_source: "../Vencord/src/plugins/noOnboardingDelay/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct NoOnboardingDelay;

impl Plugin for NoOnboardingDelay {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "GUILD_CREATE"
            }
        )
    }

    fn on_event(&self, _host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch {
            event_name: "GUILD_CREATE",
            d,
        } = event
        else {
            return Verdict::Pass;
        };
        let Some(obj) = d.as_object_mut() else {
            return Verdict::Pass;
        };
        if let Some(features) = obj.get_mut("features").and_then(Value::as_array_mut) {
            let before = features.len();
            features.retain(|f| f.as_str() != Some("GUILD_ONBOARDING_EVER_ENABLED"));
            if features.len() != before {
                return Verdict::Changed;
            }
        }
        Verdict::Pass
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn removes_onboarding_gate_feature_in_guild_create() {
        let mut cfg = Config::default();
        cfg.set_enabled("noOnboardingDelay", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoOnboardingDelay)]);

        let mut d = json!({ "features": ["COMMUNITY", "GUILD_ONBOARDING_EVER_ENABLED"] });
        let out = chain.run_dispatch(&mut host, "GUILD_CREATE", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["features"], json!(["COMMUNITY"]));
    }
}
