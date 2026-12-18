//! HideAttachments — removes `attachments` from incoming `MESSAGE_CREATE` /
//! `MESSAGE_UPDATE` dispatches so file/media attachments are hidden in chat.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/hideAttachments/index.tsx` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "hideAll",
    description: "Hide all incoming message attachments",
    default: SettingValue::Bool(true),
}];

static META: PluginMeta = PluginMeta {
    id: "hideAttachments",
    name: "HideAttachments",
    description: "Hide attachments on incoming messages",
    vencord_source: "../Vencord/src/plugins/hideAttachments/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct HideAttachments;

impl Plugin for HideAttachments {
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
        if !host.get_bool("hideAll", true) {
            return Verdict::Pass;
        }
        let Some(arr) = d.get_mut("attachments").and_then(Value::as_array_mut) else {
            return Verdict::Pass;
        };
        if arr.is_empty() {
            return Verdict::Pass;
        }
        arr.clear();
        Verdict::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn clears_incoming_attachments() {
        let mut cfg = Config::default();
        cfg.set_enabled("hideAttachments", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(HideAttachments)]);

        let mut d = json!({ "attachments": [{ "id": "1", "filename": "a.png" }] });
        let out = chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["attachments"].as_array().unwrap().len(), 0);
    }
}
