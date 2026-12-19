//! AutoDndWhilePlaying — automatically sets your Discord status to `dnd` on outgoing
//! Gateway `op: 3` (`PRESENCE_UPDATE`) while an activity/game is active.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/autoDndWhilePlaying.discordDesktop/index.ts` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "statusToSet",
    description: "Status to set while playing a game (dnd, idle, invisible, online)",
    default: SettingValue::String(String::new()),
}];

static META: PluginMeta = PluginMeta {
    id: "autoDndWhilePlaying",
    name: "AutoDNDWhilePlaying",
    description: "Automatically set your status to Do Not Disturb while playing a game",
    vencord_source: "../Vencord/src/plugins/autoDndWhilePlaying.discordDesktop/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct AutoDndWhilePlaying;

impl Plugin for AutoDndWhilePlaying {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_choices(&self, key: &str) -> &'static [&'static str] {
        match key {
            "statusToSet" => &["dnd", "idle", "invisible", "online"],
            _ => &[],
        }
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(kind, EventKind::GatewaySend { op: 3 })
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewaySend { op: 3, frame } = event else {
            return Verdict::Pass;
        };
        let Some(d) = frame.get_mut("d").and_then(Value::as_object_mut) else {
            return Verdict::Pass;
        };
        let status = d.get("status").and_then(Value::as_str);
        if status == Some("invisible") {
            return Verdict::Pass;
        }
        let has_activity = d
            .get("activities")
            .and_then(Value::as_array)
            .is_some_and(|a| a.iter().any(|act| act.get("type").and_then(Value::as_u64) == Some(0)));
        if !has_activity {
            if let Some(prev) = host.kv_remove("prev_status").and_then(|v| v.as_str().map(str::to_owned)) {
                if status != Some(prev.as_str()) {
                    d.insert("status".to_string(), Value::String(prev));
                    return Verdict::Changed;
                }
            }
            return Verdict::Pass;
        }

        let target = host
            .get_setting("statusToSet")
            .and_then(|v| v.as_str().map(str::to_owned))
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| matches!(s.as_str(), "dnd" | "idle" | "invisible" | "online"))
            .unwrap_or_else(|| "dnd".to_string());

        if status == Some(target.as_str()) {
            return Verdict::Pass;
        }
        if let Some(cur) = status {
            if host.kv_get("prev_status").is_none() {
                host.kv_set("prev_status".to_string(), Value::String(cur.to_string()));
            }
        }
        d.insert("status".to_string(), Value::String(target));
        Verdict::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn switches_status_to_dnd_when_activity_present() {
        let mut cfg = Config::default();
        cfg.set_enabled("autoDndWhilePlaying", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(AutoDndWhilePlaying)]);

        let mut payload = json!({
            "op": 3,
            "d": { "status": "online", "activities": [{ "name": "TestGame", "type": 0 }] }
        });
        let out = chain.run_send(&mut host, 3, &mut payload);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(payload["d"]["status"], "dnd");
    }
}
