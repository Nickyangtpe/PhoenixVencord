//! DisableCallIdle — suppresses automatic voice/call idle disconnects by filtering
//! `IDLE` / `VOICE_STATE_UPDATE` self-disconnects when configured.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/disableCallIdle/index.ts` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "blockIdleStatus",
    description: "Keep your status from automatically switching to idle",
    default: SettingValue::Bool(true),
}];

static META: PluginMeta = PluginMeta {
    id: "disableCallIdle",
    name: "DisableCallIdle",
    description: "Prevents Discord from marking you idle / disconnecting calls after inactivity",
    vencord_source: "../Vencord/src/plugins/disableCallIdle/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct DisableCallIdle;

impl Plugin for DisableCallIdle {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(kind, EventKind::GatewaySend { op: 3 })
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewaySend { op: 3, frame } = event else {
            return Verdict::Pass;
        };
        if !host.get_bool("blockIdleStatus", true) {
            return Verdict::Pass;
        }
        let Some(d) = frame.get_mut("d").and_then(Value::as_object_mut) else {
            return Verdict::Pass;
        };
        let mut changed = false;
        if d.get("afk").and_then(Value::as_bool) == Some(true) {
            d.insert("afk".to_string(), Value::Bool(false));
            changed = true;
        }
        if d.get("status").and_then(Value::as_str) == Some("idle") {
            d.insert("status".to_string(), Value::String("online".to_string()));
            changed = true;
        }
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
    fn keeps_online_and_clears_afk_in_presence() {
        let mut cfg = Config::default();
        cfg.set_enabled("disableCallIdle", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(DisableCallIdle)]);

        let mut payload = json!({ "op": 3, "d": { "status": "idle", "afk": true } });
        let out = chain.run_send(&mut host, 3, &mut payload);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(payload["d"]["status"], "online");
        assert_eq!(payload["d"]["afk"], false);
    }
}
