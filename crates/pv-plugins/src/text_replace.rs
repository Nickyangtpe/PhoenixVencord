//! TextReplace — applies user-configured `stringRules` and `regexRules` (including
//! `onlyIfIncludes` conditions and `/pattern/flags` matching) to outgoing messages.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/textReplace/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "stringRules",
        description: "Semicolon/newline-separated `find=replace` (optional `@include` suffix: `find=replace@onlyIfIncludes`)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "regexRules",
        description: "Semicolon/newline-separated `/pattern/flags=replace` rules (supports /i and /g)",
        default: SettingValue::String(String::new()),
    },
];

static META: PluginMeta = PluginMeta {
    id: "textReplace",
    name: "TextReplace",
    description: "Replace text in your messages",
    vencord_source: "../Vencord/src/plugins/textReplace/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct TextReplace;

fn split_rule(raw: &str) -> Option<(&str, &str, Option<&str>)> {
    let (find, rhs) = raw.split_once('=')?;
    if find.is_empty() {
        return None;
    }
    if let Some((rep, inc)) = rhs.rsplit_once('@') {
        let inc = inc.trim();
        if !inc.is_empty() {
            return Some((find, rep, Some(inc)));
        }
    }
    Some((find, rhs, None))
}

pub fn apply_string_rules(input: &str, rules_spec: &str) -> String {
    let mut out = input.to_string();
    for raw_rule in rules_spec.split(['\n', ';']) {
        let rule = raw_rule.trim();
        if rule.is_empty() {
            continue;
        }
        let Some((find, replace, only_if)) = split_rule(rule) else {
            continue;
        };
        if let Some(req) = only_if {
            if !out.contains(req) {
                continue;
            }
        }
        out = out.replace(find, &replace.replace("\\n", "\n"));
    }
    out.trim().to_string()
}

fn parse_regex_spec(spec: &str) -> (&str, bool, bool) {
    if let Some(rest) = spec.strip_prefix('/') {
        if let Some(last_slash) = rest.rfind('/') {
            let pat = &rest[..last_slash];
            let flags = &rest[last_slash + 1..];
            let ci = flags.contains('i');
            let global = flags.contains('g') || flags.is_empty();
            return (pat, ci, global);
        }
    }
    (spec, false, true)
}

fn replace_literal_ci(input: &str, pat: &str, replacement: &str, global: bool) -> String {
    if pat.is_empty() {
        return input.to_string();
    }
    let lower_in = input.to_ascii_lowercase();
    let lower_pat = pat.to_ascii_lowercase();
    if lower_in.len() != input.len() || lower_pat.len() != pat.len() {
        // Fallback for non-ASCII case folding length mismatch.
        return if global {
            input.replace(pat, replacement)
        } else {
            input.replacen(pat, replacement, 1)
        };
    }
    let mut out = String::with_capacity(input.len());
    let mut pos = 0;
    while let Some(found) = lower_in[pos..].find(&lower_pat) {
        let abs = pos + found;
        out.push_str(&input[pos..abs]);
        out.push_str(replacement);
        pos = abs + pat.len();
        if !global {
            break;
        }
    }
    out.push_str(&input[pos..]);
    out
}

pub fn apply_regex_rules(input: &str, rules_spec: &str) -> String {
    let mut out = input.to_string();
    for raw_rule in rules_spec.split(['\n', ';']) {
        let rule = raw_rule.trim();
        if rule.is_empty() {
            continue;
        }
        let Some((find, replace, only_if)) = split_rule(rule) else {
            continue;
        };
        if let Some(req) = only_if {
            if !out.contains(req) {
                continue;
            }
        }
        let (pat, ci, global) = parse_regex_spec(find);
        if pat.is_empty() {
            continue;
        }
        let rep = replace.replace("\\n", "\n");
        out = if ci {
            replace_literal_ci(&out, pat, &rep, global)
        } else if global {
            out.replace(pat, &rep)
        } else {
            out.replacen(pat, &rep, 1)
        };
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

        let str_rules = host.get_str("stringRules", "");
        let rx_rules = host.get_str("regexRules", "");
        if str_rules.trim().is_empty() && rx_rules.trim().is_empty() {
            return Verdict::Pass;
        }

        let Some(Value::Object(map)) = body.as_mut() else {
            return Verdict::Pass;
        };
        let Some(Value::String(content)) = map.get_mut("content") else {
            return Verdict::Pass;
        };

        let mut updated = content.clone();
        if !str_rules.trim().is_empty() {
            updated = apply_string_rules(&updated, &str_rules);
        }
        if !rx_rules.trim().is_empty() {
            updated = apply_regex_rules(&updated, &rx_rules);
        }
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
    fn applies_multiple_string_and_regex_rules_in_order() {
        let mut cfg = Config::default();
        cfg.set_enabled("textReplace", true);
        cfg.set_setting(
            "textReplace",
            "stringRules",
            SettingValue::String("brb=be right back;omw=on my way@right".into()),
        );
        cfg.set_setting(
            "textReplace",
            "regexRules",
            SettingValue::String("/HELLO/gi=hi".into()),
        );
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(TextReplace)]);

        let mut body = Some(json!({ "content": "Hello brb omw" }));
        let out = chain.run_rest_request(
            &mut host,
            HttpMethod::Post,
            "/channels/123/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(body.unwrap()["content"], "hi be right back on my way");
    }
}
