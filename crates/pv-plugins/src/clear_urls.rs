//! ClearURLs — strips common tracking query parameters from URLs in outgoing messages.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/clearURLs/index.ts` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord fetches the full ClearURLs `data.min.json` rule list from GitHub at startup and
//!   runs regexes on `onBeforeMessageSend` / `onBeforeMessageEdit`.
//! - To avoid runtime network dependencies and regex crate bloat in the core proxy, this
//!   network-layer implementation uses a curated built-in set of standard tracking query
//!   parameters (`utm_*`, `fbclid`, `gclid`, `dclid`, `msclkid`, `mc_cid`, `mc_eid`,
//!   `igshid`, `igsh`, `si`, `feature` on youtube/youtu.be, `ref_src`, `ref_url`, `spm`,
//!   `yclid`, `_hsenc`, `_hsmi`). Full dynamic ClearURLs ruleset loading can be added later.

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, Verdict,
};
use serde_json::Value;

static META: PluginMeta = PluginMeta {
    id: "clearURLs",
    name: "ClearURLs",
    description: "Automatically removes tracking elements from URLs you send",
    vencord_source: "../Vencord/src/plugins/clearURLs/index.ts",
    required: false,
    settings: &[],
};

pub struct ClearUrls;

const TRACKING_PARAMS: &[&str] = &[
    "fbclid",
    "gclid",
    "dclid",
    "gbraid",
    "wbraid",
    "msclkid",
    "mc_cid",
    "mc_eid",
    "igshid",
    "igsh",
    "si",
    "feature",
    "yclid",
    "rb_clickid",
    "s_kwcid",
    "ref_src",
    "ref_url",
    "_hsenc",
    "_hsmi",
    "vero_id",
    "wickedid",
];

fn is_tracking_param(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    lower.starts_with("utm_") || TRACKING_PARAMS.contains(&lower.as_str())
}

pub fn clean_url(raw: &str) -> String {
    let (without_frag, frag) = match raw.split_once('#') {
        Some((before, f)) => (before, Some(f)),
        None => (raw, None),
    };
    let Some((base, query)) = without_frag.split_once('?') else {
        return raw.to_string();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| {
            let key = pair.split('=').next().unwrap_or("");
            !key.is_empty() && !is_tracking_param(key)
        })
        .collect();

    let mut out = String::with_capacity(raw.len());
    out.push_str(base);
    if !kept.is_empty() {
        out.push('?');
        out.push_str(&kept.join("&"));
    }
    if let Some(f) = frag {
        out.push('#');
        out.push_str(f);
    }
    out
}

pub fn clean_message_urls(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    let mut i = 0;
    let bytes = content.as_bytes();

    while i < bytes.len() {
        let rest = &content[i..];
        if rest.starts_with("https://") || rest.starts_with("http://") {
            let mut end_rel = rest
                .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | ')' | ']'))
                .unwrap_or(rest.len());
            while end_rel > 0
                && matches!(
                    rest.as_bytes()[end_rel - 1],
                    b'.' | b',' | b';' | b':' | b'!' | b'?'
                )
            {
                end_rel -= 1;
            }
            let url = &rest[..end_rel];
            out.push_str(&clean_url(url));
            i += end_rel;
        } else {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

fn is_message_mutation(method: HttpMethod, route: &str) -> bool {
    (method == HttpMethod::Post && route_matches("/channels/*/messages", route))
        || (method == HttpMethod::Patch && route_matches("/channels/*/messages/*", route))
}

impl Plugin for ClearUrls {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest { method, route } if is_message_mutation(*method, route)
        )
    }

    fn on_event(&self, _host: &mut dyn Host, event: Event<'_>) -> Verdict {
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

        let Some(Value::Object(obj)) = body.as_mut() else {
            return Verdict::Pass;
        };
        let Some(Value::String(content)) = obj.get_mut("content") else {
            return Verdict::Pass;
        };

        let cleaned = clean_message_urls(content);
        if cleaned != *content {
            *content = cleaned;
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
    fn strips_tracking_params_and_preserves_legit_params() {
        let input = "check https://youtu.be/dQw4w9WgXcQ?si=abc123&t=42 and https://example.com/?utm_source=x&id=9#top";
        let expected = "check https://youtu.be/dQw4w9WgXcQ?t=42 and https://example.com/?id=9#top";
        assert_eq!(clean_message_urls(input), expected);
    }

    #[test]
    fn removes_trailing_question_mark_when_all_params_stripped() {
        assert_eq!(
            clean_url("https://example.com/page?fbclid=123&utm_medium=social"),
            "https://example.com/page"
        );
    }

    #[test]
    fn rewrites_outgoing_message_body() {
        let mut cfg = Config::default();
        cfg.set_enabled("clearURLs", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(ClearUrls)]);

        let mut body = Some(json!({ "content": "https://example.com/?gclid=abc" }));
        let out = chain.run_rest_request(
            &mut state,
            HttpMethod::Post,
            "/channels/1/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(body.unwrap()["content"], "https://example.com/");
    }
}
