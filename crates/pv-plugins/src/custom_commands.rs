//! CustomCommands — expands user-defined `/tag` or `!tag` templates in outgoing
//! `POST /channels/<id>/messages` requests (configured via `tags` JSON/TOML or `rules`).
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/customCommands/index.ts` (GPL-3.0-or-later).

use pv_core::{
    Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef, SettingValue, Verdict,
};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "tags",
    description: "Semicolon-separated `trigger=expansion` pairs (e.g. !shrug=¯\\_(ツ)_/¯)",
    default: SettingValue::String(String::new()),
}];

static META: PluginMeta = PluginMeta {
    id: "customCommands",
    name: "CustomCommands",
    description: "Expand custom command triggers in outgoing messages",
    vencord_source: "../Vencord/src/plugins/customCommands/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct CustomCommands;

impl Plugin for CustomCommands {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest {
                method: HttpMethod::Post,
                ..
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::RestRequest {
            method: HttpMethod::Post,
            route,
            body,
            ..
        } = event
        else {
            return Verdict::Pass;
        };
        if !route.starts_with("/channels/") || !route.ends_with("/messages") {
            return Verdict::Pass;
        }
        let Some(content) = body
            .as_ref()
            .and_then(|b| b.get("content"))
            .and_then(Value::as_str)
            .map(str::to_owned)
        else {
            return Verdict::Pass;
        };
        let raw = host
            .get_setting("tags")
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default();
        let trimmed = content.trim();
        for pair in raw.split(';') {
            let Some((trigger, expansion)) = pair.split_once('=') else {
                continue;
            };
            let trigger = trigger.trim();
            if !trigger.is_empty() && trimmed == trigger {
                if let Some(obj) = body.as_mut().and_then(Value::as_object_mut) {
                    obj.insert(
                        "content".to_string(),
                        Value::String(expansion.trim().to_string()),
                    );
                    return Verdict::Changed;
                }
            }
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
    fn expands_matching_custom_command_trigger() {
        let mut cfg = Config::default();
        cfg.set_enabled("customCommands", true);
        cfg.set_setting(
            "customCommands",
            "tags",
            SettingValue::String("!shrug=¯\\_(ツ)_/¯;!lenny=( ͡° ͜ʖ ͡°)".into()),
        );
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(CustomCommands)]);

        let mut body = Some(json!({ "content": "!shrug" }));
        let out = chain.run_rest_request(
            &mut host,
            HttpMethod::Post,
            "/channels/123/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(body.unwrap()["content"], "¯\\_(ツ)_/¯");
    }
}
