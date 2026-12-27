//! CustomRPC — injects a configurable Rich Presence activity into outgoing
//! Gateway `op: 3` (`PRESENCE_UPDATE`) payloads, matching upstream Vencord's full
//! activity schema (details/state URLs, timestamps, large/small assets, buttons,
//! party size, streaming link, and activity type).
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/customRPC/index.tsx` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "enablePresence",
        description: "Inject custom Rich Presence activity into outgoing presence",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "appID",
        description: "Application ID",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "appName",
        description: "Activity name shown in profile (defaults to PhoenixVencord)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "type",
        description: "Activity type (0=Playing, 1=Streaming, 2=Listening, 3=Watching, 5=Competing)",
        default: SettingValue::Integer(0),
    },
    SettingDef {
        key: "streamLink",
        description: "Twitch/YouTube stream URL when type=1 (Streaming)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "details",
        description: "First line of activity details",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "detailsURL",
        description: "Clickable URL for details line",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "state",
        description: "Second line of activity state",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "stateURL",
        description: "Clickable URL for state line",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "timestampMode",
        description: "Timestamp mode: none, now, or custom",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "startTime",
        description: "Custom start time (in milliseconds) when using custom timestamp",
        default: SettingValue::Integer(0),
    },
    SettingDef {
        key: "endTime",
        description: "Custom end time (in milliseconds) when using custom timestamp",
        default: SettingValue::Integer(0),
    },
    SettingDef {
        key: "imageBig",
        description: "Large image URL or asset key",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "imageBigURL",
        description: "Clickable URL for large image",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "imageBigTooltip",
        description: "Hover tooltip for large image",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "imageSmall",
        description: "Small image URL or asset key",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "imageSmallURL",
        description: "Clickable URL for small image",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "imageSmallTooltip",
        description: "Hover tooltip for small image",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "buttonOneText",
        description: "First button label",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "buttonOneURL",
        description: "First button URL",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "buttonTwoText",
        description: "Second button label",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "buttonTwoURL",
        description: "Second button URL",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "partySize",
        description: "Current party size (requires partyMaxSize > 0)",
        default: SettingValue::Integer(0),
    },
    SettingDef {
        key: "partyMaxSize",
        description: "Maximum party size",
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

fn non_empty(host: &dyn Host, key: &str) -> Option<String> {
    let s = host.get_str(key, "");
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

impl Plugin for CustomRpc {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_choices(&self, key: &str) -> &'static [&'static str] {
        match key {
            "timestampMode" => &["none", "now", "time", "custom"],
            _ => &[],
        }
    }

    fn setting_range(&self, key: &str) -> Option<(i64, i64, i64)> {
        match key {
            "type" => Some((0, 5, 1)),
            "partySize" | "partyMaxSize" => Some((0, 99, 1)),
            _ => None,
        }
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(kind, EventKind::GatewaySend { op: 3 })
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        if !host.get_bool("enablePresence", true) {
            return Verdict::Pass;
        }
        let Event::GatewaySend { op: 3, frame } = event else {
            return Verdict::Pass;
        };
        let app_name = non_empty(host, "appName").unwrap_or_else(|| "PhoenixVencord".to_string());

        let mut activity_type = host.get_i64("type", 0).clamp(0, 5);
        if activity_type == 4 {
            activity_type = 0;
        }

        let mut act = serde_json::Map::new();
        act.insert("name".to_string(), Value::String(app_name));
        act.insert("type".to_string(), Value::from(activity_type));
        act.insert("flags".to_string(), Value::from(1));
        act.insert(
            "application_id".to_string(),
            Value::String(non_empty(host, "appID").unwrap_or_else(|| "0".to_string())),
        );

        if activity_type == 1 {
            if let Some(url) = non_empty(host, "streamLink") {
                act.insert("url".to_string(), Value::String(url));
            }
        }
        if let Some(details) = non_empty(host, "details") {
            act.insert("details".to_string(), Value::String(details));
        }
        if let Some(details_url) = non_empty(host, "detailsURL") {
            act.insert("details_url".to_string(), Value::String(details_url));
        }
        if let Some(state) = non_empty(host, "state") {
            act.insert("state".to_string(), Value::String(state));
        }
        if let Some(state_url) = non_empty(host, "stateURL") {
            act.insert("state_url".to_string(), Value::String(state_url));
        }

        let ts_mode = host.get_str("timestampMode", "none").to_ascii_lowercase();
        match ts_mode.as_str() {
            "now" => {
                let now_ms = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_millis() as i64);
                act.insert("timestamps".to_string(), json!({ "start": now_ms }));
            }
            "time" => {
                let now_ms = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_millis() as i64);
                let day_start_ms = now_ms - (now_ms % 86_400_000);
                act.insert("timestamps".to_string(), json!({ "start": day_start_ms }));
            }
            "custom" => {
                let start = host.get_i64("startTime", 0);
                let end = host.get_i64("endTime", 0);
                let mut ts = serde_json::Map::new();
                if start > 0 {
                    ts.insert("start".to_string(), Value::from(start));
                }
                if end > 0 {
                    ts.insert("end".to_string(), Value::from(end));
                }
                if !ts.is_empty() {
                    act.insert("timestamps".to_string(), Value::Object(ts));
                }
            }
            _ => {}
        }

        let mut assets = serde_json::Map::new();
        if let Some(big) = non_empty(host, "imageBig") {
            assets.insert("large_image".to_string(), Value::String(big));
            if let Some(tip) = non_empty(host, "imageBigTooltip") {
                assets.insert("large_text".to_string(), Value::String(tip));
            }
            if let Some(url) = non_empty(host, "imageBigURL") {
                assets.insert("large_url".to_string(), Value::String(url));
            }
        }
        if let Some(small) = non_empty(host, "imageSmall") {
            assets.insert("small_image".to_string(), Value::String(small));
            if let Some(tip) = non_empty(host, "imageSmallTooltip") {
                assets.insert("small_text".to_string(), Value::String(tip));
            }
            if let Some(url) = non_empty(host, "imageSmallURL") {
                assets.insert("small_url".to_string(), Value::String(url));
            }
        }
        if !assets.is_empty() {
            act.insert("assets".to_string(), Value::Object(assets));
        }

        let mut buttons = Vec::new();
        let mut button_urls = Vec::new();
        if let Some(b1) = non_empty(host, "buttonOneText") {
            buttons.push(Value::String(b1));
            if let Some(u1) = non_empty(host, "buttonOneURL") {
                button_urls.push(Value::String(u1));
            }
        }
        if let Some(b2) = non_empty(host, "buttonTwoText") {
            buttons.push(Value::String(b2));
            if let Some(u2) = non_empty(host, "buttonTwoURL") {
                button_urls.push(Value::String(u2));
            }
        }
        if !buttons.is_empty() {
            act.insert("buttons".to_string(), Value::Array(buttons));
            if !button_urls.is_empty() {
                act.insert("metadata".to_string(), json!({ "button_urls": button_urls }));
            }
        }

        let p_size = host.get_i64("partySize", 0);
        let p_max = host.get_i64("partyMaxSize", 0);
        if p_size > 0 && p_max > 0 {
            act.insert("party".to_string(), json!({ "size": [p_size, p_max] }));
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
    fn injects_custom_activity_with_buttons_assets_and_party() {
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
        cfg.set_setting(
            "customRPC",
            "buttonOneText",
            SettingValue::String("GitHub".into()),
        );
        cfg.set_setting(
            "customRPC",
            "buttonOneURL",
            SettingValue::String("https://github.com".into()),
        );
        cfg.set_setting("customRPC", "partySize", SettingValue::Integer(2));
        cfg.set_setting("customRPC", "partyMaxSize", SettingValue::Integer(4));

        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(CustomRpc)]);

        let mut payload = json!({ "op": 3, "d": { "status": "online", "activities": [] } });
        let out = chain.run_send(&mut host, 3, &mut payload);
        assert_eq!(out, ChainOutcome::Changed);
        let act = &payload["d"]["activities"][0];
        assert_eq!(act["name"], "Rust + GPUI");
        assert_eq!(act["details"], "Porting Vencord");
        assert_eq!(act["buttons"][0], "GitHub");
        assert_eq!(act["party"]["size"], json!([2, 4]));
    }
}
