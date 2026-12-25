//! CustomCommands — expands user-defined `/tag` or `!tag` templates in outgoing
//! `POST /channels/<id>/messages` requests, supporting `{{arg=default}}` argument
//! interpolation and `\n` newline escaping.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/customCommands/index.ts` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord registers Discord client-side slash commands in `@api/Commands` autocomplete.
//! - On Phoenix's network layer, we expand matching command triggers (`!tag` / `/tag`)
//!   with optional trailing arguments and `{{arg=default}}` placeholders before sending.

use pv_core::{
    Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef, SettingValue, Verdict,
};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "tags",
    description: "Semicolon/newline-separated `trigger=expansion` pairs (supports {{arg=default}} and \\n)",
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

/// Expand `{{arg=default}}` or `{{arg}}` placeholders using named argument mapping
/// (first appearance of each name consumes the next whitespace argument from `args_str`),
/// and unescape `\n`.
pub fn expand_template(template: &str, args_str: &str) -> String {
    let args: Vec<&str> = args_str.split_whitespace().collect();
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    let mut arg_idx = 0usize;
    let mut named: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();

    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            out.push_str("{{");
            rest = after;
            continue;
        };
        let inner = after[..end].trim();
        let (name, default_val) = match inner.split_once('=') {
            Some((n, d)) => (n.trim(), d.trim()),
            None => (inner, ""),
        };
        let value = if let Some(&prev) = named.get(name) {
            prev
        } else {
            let v = args.get(arg_idx).copied().unwrap_or(default_val);
            arg_idx += 1;
            if !name.is_empty() {
                named.insert(name, v);
            }
            v
        };
        out.push_str(value);
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out.replace("\\n", "\n")
}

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
        for pair in raw.split([';', '\n']) {
            let Some((trigger, expansion)) = pair.split_once('=') else {
                continue;
            };
            let trigger = trigger.trim();
            if trigger.is_empty() {
                continue;
            }
            let args_opt = if trimmed == trigger {
                Some("")
            } else {
                trimmed
                    .strip_prefix(trigger)
                    .and_then(|tail| tail.strip_prefix(char::is_whitespace))
            };
            if let Some(args_str) = args_opt {
                let expanded = expand_template(expansion.trim(), args_str);
                if let Some(obj) = body.as_mut().and_then(Value::as_object_mut) {
                    obj.insert("content".to_string(), Value::String(expanded));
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
    fn reuses_named_args_and_handles_missing_defaults() {
        let out = expand_template("Hi {{user=friend}}, welcome {{user=stranger}}!\\nRole: {{role=member}}", "Alice");
        assert_eq!(out, "Hi Alice, welcome Alice!\nRole: member");
    }

    #[test]
    fn expands_matching_custom_command_trigger() {
        let mut cfg = Config::default();
        cfg.set_enabled("customCommands", true);
        cfg.set_setting(
            "customCommands",
            "tags",
            SettingValue::String("!shrug=¯\\_(ツ)_/¯;!hello=Hi {{user=friend}}!\\nWelcome".into()),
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

        let mut body2 = Some(json!({ "content": "!hello Alice" }));
        let out2 = chain.run_rest_request(
            &mut host,
            HttpMethod::Post,
            "/channels/123/messages",
            None,
            &mut body2,
        );
        assert_eq!(out2, ChainOutcome::Changed);
        assert_eq!(body2.unwrap()["content"], "Hi Alice!\nWelcome");
    }
}
