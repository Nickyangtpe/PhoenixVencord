//! CustomIdle — strips or overrides `IDLE` presence updates sent over the
//! Gateway (`op: 3` Presence Update) so Discord stays online or delays auto-idle.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/customIdle/index.ts` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord patches the JS `setInterval` idle timer (`6e5` ms) and shows a notice
//!   before leaving idle.
//! - On Phoenix (Gateway layer), we intercept outgoing `op: 3` (`PRESENCE_UPDATE`)
//!   frames when `status == "idle"` and `preventAutoIdle` is enabled, keeping
//!   the user `"online"` and `afk: false`.

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "preventAutoIdle",
    description: "Rewrite outgoing Gateway auto-idle presence updates to online",
    default: SettingValue::Bool(true),
}];

static META: PluginMeta = PluginMeta {
    id: "customIdle",
    name: "CustomIdle",
    description: "Prevent Discord from automatically switching your status to idle",
    vencord_source: "../Vencord/src/plugins/customIdle/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct CustomIdle;

impl Plugin for CustomIdle {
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
        if !host.get_bool("preventAutoIdle", true) {
            return Verdict::Pass;
        }
        let Some(obj) = frame.get_mut("d").and_then(Value::as_object_mut) else {
            return Verdict::Pass;
        };
        let is_idle = obj.get("status").and_then(Value::as_str) == Some("idle");
        let is_afk = obj.get("afk").and_then(Value::as_bool) == Some(true);
        if !is_idle && !is_afk {
            return Verdict::Pass;
        }
        if is_idle {
            obj.insert("status".to_string(), Value::String("online".into()));
        }
        if is_afk {
            obj.insert("afk".to_string(), Value::Bool(false));
        }
        host.log("info", "customIdle: kept presence online instead of idle");
        Verdict::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn rewrites_idle_presence_to_online() {
        let mut cfg = Config::default();
        cfg.set_enabled("customIdle", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(CustomIdle)]);
        let mut frame = json!({ "op": 3, "d": { "status": "idle", "afk": true, "activities": [] } });
        let outcome = chain.run_send(&mut state, 3, &mut frame);
        assert_eq!(outcome, ChainOutcome::Changed);
        assert_eq!(frame["d"]["status"], Value::String("online".into()));
        assert_eq!(frame["d"]["afk"], Value::Bool(false));
    }
}
