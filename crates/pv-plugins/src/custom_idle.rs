//! CustomIdle — prevents or delays Discord's automatic idle status on outgoing
//! Gateway `op: 3` (`PRESENCE_UPDATE`) frames.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/customIdle/index.ts` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord patches the JS `setInterval` idle timer (`6e5` ms) and shows a notice
//!   before leaving idle when `remainInIdle` is enabled.
//! - On Phoenix (Gateway layer), we intercept outgoing `op: 3` (`PRESENCE_UPDATE`)
//!   frames when `idleTimeout == 0` (or `preventAutoIdle` is true) to keep status
//!   `"online"` and `afk: false`, and if `remainInIdle` is true we preserve an
//!   active idle state until explicitly cleared.

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "idleTimeout",
        description: "Minutes before Discord goes idle (0 = disable auto-idle)",
        default: SettingValue::Integer(10),
    },
    SettingDef {
        key: "remainInIdle",
        description: "Remain idle when returning until manually changed",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "preventAutoIdle",
        description: "Rewrite outgoing Gateway auto-idle presence updates to online",
        default: SettingValue::Bool(true),
    },
];

static META: PluginMeta = PluginMeta {
    id: "customIdle",
    name: "CustomIdle",
    description: "Allows you to set the time before Discord goes idle (or disable auto-idle)",
    vencord_source: "../Vencord/src/plugins/customIdle/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct CustomIdle;

impl Plugin for CustomIdle {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_range(&self, key: &str) -> Option<(i64, i64, i64)> {
        match key {
            "idleTimeout" => Some((0, 60, 5)),
            _ => None,
        }
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(kind, EventKind::GatewaySend { op: 3 })
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewaySend { op: 3, frame } = event else {
            return Verdict::Pass;
        };
        let timeout = host.get_i64("idleTimeout", 10);
        let prevent = host.get_bool("preventAutoIdle", true) && timeout == 0;
        let remain_in_idle = host.get_bool("remainInIdle", true);

        let Some(obj) = frame.get_mut("d").and_then(Value::as_object_mut) else {
            return Verdict::Pass;
        };
        let status = obj.get("status").and_then(Value::as_str);
        let is_idle = status == Some("idle");
        let is_afk = obj.get("afk").and_then(Value::as_bool) == Some(true);

        if prevent && (is_idle || is_afk) {
            if is_idle {
                obj.insert("status".to_string(), Value::String("online".into()));
            }
            if is_afk {
                obj.insert("afk".to_string(), Value::Bool(false));
            }
            host.log("info", "customIdle: kept presence online instead of idle");
            return Verdict::Changed;
        }

        if remain_in_idle && is_idle {
            host.kv_set("was_idle".to_string(), Value::Bool(true));
        } else if remain_in_idle && matches!(status, Some("dnd" | "invisible")) {
            // Clear sticky idle when the user explicitly chooses another non-online status.
            host.kv_set("was_idle".to_string(), Value::Bool(false));
        } else if remain_in_idle
            && status == Some("online")
            && host.kv_get("was_idle").and_then(Value::as_bool) == Some(true)
        {
            // Keep idle until user clears remainInIdle or manually sets another status.
            obj.insert("status".to_string(), Value::String("idle".into()));
            return Verdict::Changed;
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
    fn rewrites_idle_presence_to_online() {
        let mut cfg = Config::default();
        cfg.set_enabled("customIdle", true);
        cfg.set_setting("customIdle", "idleTimeout", SettingValue::Integer(0));
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(CustomIdle)]);
        let mut frame = json!({ "op": 3, "d": { "status": "idle", "afk": true, "activities": [] } });
        let outcome = chain.run_send(&mut state, 3, &mut frame);
        assert_eq!(outcome, ChainOutcome::Changed);
        assert_eq!(frame["d"]["status"], Value::String("online".into()));
        assert_eq!(frame["d"]["afk"], Value::Bool(false));
    }
}
