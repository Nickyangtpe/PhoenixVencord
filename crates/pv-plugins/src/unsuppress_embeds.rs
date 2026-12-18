//! UnsuppressEmbeds — clears `SUPPRESS_EMBEDS` (`1 << 2 = 4`) from incoming
//! `MESSAGE_CREATE` / `MESSAGE_UPDATE` dispatches so embeds remain visible.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/unsuppressEmbeds/index.tsx` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

const SUPPRESS_EMBEDS_FLAG: u64 = 1 << 2;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "autoUnsuppress",
    description: "Automatically clear SUPPRESS_EMBEDS flag on incoming messages",
    default: SettingValue::Bool(true),
}];

static META: PluginMeta = PluginMeta {
    id: "unsuppressEmbeds",
    name: "UnsuppressEmbeds",
    description: "Keep embeds visible on messages where embeds were suppressed",
    vencord_source: "../Vencord/src/plugins/unsuppressEmbeds/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct UnsuppressEmbeds;

impl Plugin for UnsuppressEmbeds {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "MESSAGE_CREATE" | "MESSAGE_UPDATE"
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch { d, .. } = event else {
            return Verdict::Pass;
        };
        if !host.get_bool("autoUnsuppress", true) {
            return Verdict::Pass;
        }
        let Some(obj) = d.as_object_mut() else {
            return Verdict::Pass;
        };
        let Some(flags) = obj.get("flags").and_then(Value::as_u64) else {
            return Verdict::Pass;
        };
        if flags & SUPPRESS_EMBEDS_FLAG == 0 {
            return Verdict::Pass;
        }
        obj.insert(
            "flags".to_string(),
            Value::from(flags & !SUPPRESS_EMBEDS_FLAG),
        );
        Verdict::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn clears_suppress_embeds_flag() {
        let mut cfg = Config::default();
        cfg.set_enabled("unsuppressEmbeds", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(UnsuppressEmbeds)]);

        let mut d = json!({ "flags": 4 | 64 });
        let out = chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["flags"], 64);
    }
}
