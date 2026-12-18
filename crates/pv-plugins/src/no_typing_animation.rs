//! NoTypingAnimation — strips incoming `TYPING_START` Gateway dispatches so the
//! typing indicator dots never animate or consume CPU.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/noTypingAnimation/index.ts` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, Verdict};

static SETTINGS: &[SettingDef] = &[];

static META: PluginMeta = PluginMeta {
    id: "noTypingAnimation",
    name: "NoTypingAnimation",
    description: "Disables incoming typing indicators and typing dots animation",
    vencord_source: "../Vencord/src/plugins/noTypingAnimation/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct NoTypingAnimation;

impl Plugin for NoTypingAnimation {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "TYPING_START"
            }
        )
    }

    fn on_event(&self, _host: &mut dyn Host, event: Event<'_>) -> Verdict {
        match event {
            Event::GatewayDispatch {
                event_name: "TYPING_START",
                ..
            } => Verdict::Drop,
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
    fn drops_incoming_typing_start_dispatch() {
        let mut cfg = Config::default();
        cfg.set_enabled("noTypingAnimation", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoTypingAnimation)]);

        let mut d = json!({ "channel_id": "1", "user_id": "2" });
        let out = chain.run_dispatch(&mut host, "TYPING_START", &mut d);
        assert_eq!(out, ChainOutcome::Drop);
    }
}
