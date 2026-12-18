//! iLoveSpam — clears the `HAS_SPAM` / `LIKELY_SPAM` (`1 << 20`) message flag on incoming
//! `MESSAGE_CREATE` and `MESSAGE_UPDATE` dispatches so Phoenix does not collapse messages
//! from "likely spammers".
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/iLoveSpam/index.ts` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, Verdict};
use serde_json::Value;

const LIKELY_SPAM_FLAG: u64 = 1 << 20;

static SETTINGS: &[SettingDef] = &[];

static META: PluginMeta = PluginMeta {
    id: "iLoveSpam",
    name: "iLoveSpam",
    description: "Do not hide messages from 'likely spammers'",
    vencord_source: "../Vencord/src/plugins/iLoveSpam/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct ILoveSpam;

impl Plugin for ILoveSpam {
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

    fn on_event(&self, _host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch { d, .. } = event else {
            return Verdict::Pass;
        };
        let Some(obj) = d.as_object_mut() else {
            return Verdict::Pass;
        };
        let Some(flags) = obj.get("flags").and_then(Value::as_u64) else {
            return Verdict::Pass;
        };
        if flags & LIKELY_SPAM_FLAG == 0 {
            return Verdict::Pass;
        }
        obj.insert("flags".to_string(), Value::from(flags & !LIKELY_SPAM_FLAG));
        Verdict::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn clears_likely_spam_flag() {
        let mut cfg = Config::default();
        cfg.set_enabled("iLoveSpam", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(ILoveSpam)]);

        let mut d = json!({ "flags": (1u64 << 20) | 16 });
        let out = chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["flags"], 16);
    }
}
