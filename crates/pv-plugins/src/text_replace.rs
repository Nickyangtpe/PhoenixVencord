//! TextReplace — applies user-configured find/replace rules to outgoing messages.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/textReplace/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord provides a settings UI editor for `stringRules` and `regexRules`.
//! - On the network layer, `stringRules` are configured via TOML (`find=replace` pairs,
//!   separated by `\n` or `;`, e.g. `"brb=be right back;omw=on my way"`). Regex rules can be
//!   added once the UI settings editor is built in Phase 3.

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "stringRules",
    description: "Semicolon/newline-separated `find=replace` rules (e.g. `brb=be right back`)",
    default: SettingValue::String(String::new()),
}];

static META: PluginMeta = PluginMeta {
    id: "textReplace",
    name: "TextReplace",
    description: "Replace text in your messages",
    vencord_source: "../Vencord/src/plugins/textReplace/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct TextReplace;

pub fn apply_string_rules(input: &str, rules_spec: &str) -> String {
    let mut out = input.to_string();
    for raw_rule in rules_spec.split(['\n', ';']) {
        let rule = raw_rule.trim();
        if rule.is_empty() {
            continue;
        }
        let Some((find, replace)) = rule.split_once('=') else {
            continue;
        };
        if find.is_empty() {
            continue;
        }
        out = out.replace(find, &replace.replace("\\n", "\n"));
    }
    out.trim().to_string()
}

fn is_message_mutation(method: HttpMethod, route: &str) -> bool {
    (method == HttpMethod::Post && route_matches("/channels/*/messages", route))
        || (method == HttpMethod::Patch && route_matches("/channels/*/messages/*", route))
}

impl Plugin for TextReplace {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest { method, route } if is_message_mutation(*method, route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::RestRequest {
            method,
            route,
            body,
            ..
        } = event
        else {
            return Verdict::Pass;
        };

        if !is_message_mutation(method, route) {
            return Verdict::Pass;
        }
        // Upstream skips the TextReplace rules sharing channel.
        if route.contains("1102784112584040479") {
            return Verdict::Pass;
        }

        let rules = host.get_str("stringRules", "");
        if rules.trim().is_empty() {
            return Verdict::Pass;
        }

        let Some(Value::Object(map)) = body.as_mut() else {
            return Verdict::Pass;
        };
        let Some(Value::String(content)) = map.get_mut("content") else {
            return Verdict::Pass;
        };

        let updated = apply_string_rules(content, &rules);
        if updated != *content {
            *content = updated;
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
    fn applies_multiple_string_rules_in_order() {
        let mut cfg = Config::default();
        cfg.set_enabled("textReplace", true);
        cfg.set_setting(
            "textReplace",
            "stringRules",
            SettingValue::String("brb=be right back;ty=thank you".into()),
        );
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(TextReplace)]);

        let mut body = Some(json!({ "content": "brb, ty!" }));
        let out = chain.run_rest_request(
            &mut host,
            HttpMethod::Post,
            "/channels/123/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(body.unwrap()["content"], "be right back, thank you!");
    }
}
