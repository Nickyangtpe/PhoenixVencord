//! CustomRPC — injects a configurable Rich Presence activity into outgoing
//! Gateway `op: 3` (`PRESENCE_UPDATE`) payloads.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/customRPC/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord dispatches local `LOCAL_ACTIVITY_UPDATE` actions via Flux and provides
//!   image asset resolution; here we inject the configured `Activity` directly into
//!   outgoing Gateway `op: 3` `d.activities`.

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::{json, Value};

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "appID",
        description: "Application ID (optional)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "appName",
        description: "Activity name shown in profile (defaults to PhoenixVencord)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "details",
        description: "First line of activity details",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "state",
        description: "Second line of activity state",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "type",
        description: "Activity type (0=Playing, 1=Streaming, 2=Listening, 3=Watching, 5=Competing)",
        default: SettingValue::Integer(0),
    },
];

static META: PluginMeta = PluginMeta {
    id: "customRPC",
    name: "CustomRPC",
    description: "Add a custom Rich Presence activity to your Discord status",
    vencord_source: "../Vencord/src/plugins/customRPC/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct CustomRpc;

impl Plugin for CustomRpc {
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
        let app_name = host
            .get_setting("appName")
            .and_then(|v| v.as_str().map(str::to_owned))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "PhoenixVencord".to_string());

        let mut activity_type = host
            .get_setting("type")
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
            .clamp(0, 5);
        if activity_type == 4 {
            activity_type = 0;
        }

        let mut act = serde_json::Map::new();
        act.insert("name".to_string(), Value::String(app_name));
        act.insert("type".to_string(), Value::from(activity_type));
        act.insert("flags".to_string(), Value::from(1));

        let app_id = host
            .get_setting("appID")
            .and_then(|v| v.as_str().map(str::to_owned))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "0".to_string());
        act.insert("application_id".to_string(), Value::String(app_id));
        if let Some(details) = host
            .get_setting("details")
            .and_then(|v| v.as_str().map(str::to_owned))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
        {
            act.insert("details".to_string(), Value::String(details));
        }
        if let Some(state) = host
            .get_setting("state")
            .and_then(|v| v.as_str().map(str::to_owned))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
        {
            act.insert("state".to_string(), Value::String(state));
        }

        let Some(d) = frame.get_mut("d").and_then(Value::as_object_mut) else {
            return Verdict::Pass;
        };
        let activities = d
            .entry("activities")
            .or_insert_with(|| Value::Array(Vec::new()));
        let Some(arr) = activities.as_array_mut() else {
            return Verdict::Pass;
        };
        arr.push(json!(act));
        Verdict::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn injects_custom_activity_into_presence_update() {
        let mut cfg = Config::default();
        cfg.set_enabled("customRPC", true);
        cfg.set_setting(
            "customRPC",
            "appName",
            SettingValue::String("Rust + GPUI".into()),
        );
        cfg.set_setting(
            "customRPC",
            "details",
            SettingValue::String("Porting Vencord".into()),
        );
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(CustomRpc)]);

        let mut payload = json!({ "op": 3, "d": { "status": "online", "activities": [] } });
        let out = chain.run_send(&mut host, 3, &mut payload);
        assert_eq!(out, ChainOutcome::Changed);
        let arr = payload["d"]["activities"].as_array().unwrap();
        assert_eq!(arr.len(), 1);
        assert_eq!(arr[0]["name"], "Rust + GPUI");
        assert_eq!(arr[0]["details"], "Porting Vencord");
        assert_eq!(arr[0]["type"], 0);
    }
}
