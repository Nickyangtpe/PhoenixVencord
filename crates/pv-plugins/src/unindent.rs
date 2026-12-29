//! Unindent — trims shared leading indentation from fenced codeblocks before sending/editing.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/unindent/index.ts` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord trims both outgoing messages (`onBeforeMessageSend` / `onBeforeMessageEdit`) and
//!   rendered codeblocks in the UI.
//! - On the network layer, we rewrite `content` in `POST /channels/*/messages` and
//!   `PATCH /channels/*/messages/*`. Incoming display-side unindenting is deferred to Phase 3 (UI).

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, Verdict,
};
use serde_json::Value;

static META: PluginMeta = PluginMeta {
    id: "unindent",
    name: "Unindent",
    description: "Trims leading indentation from codeblocks",
    vencord_source: "../Vencord/src/plugins/unindent/index.ts",
    required: false,
    settings: &[],
};

pub struct Unindent;

pub fn unindent_block(input: &str) -> String {
    let normalized = input.replace('\t', "    ");
    let min_indent = normalized
        .lines()
        .filter_map(|line| {
            let trimmed_start = line.trim_start_matches(' ');
            if trimmed_start.is_empty() {
                None
            } else {
                Some(line.len() - trimmed_start.len())
            }
        })
        .min()
        .unwrap_or(0);

    if min_indent == 0 {
        return normalized;
    }

    let mut out = String::with_capacity(normalized.len());
    for (idx, seg) in normalized.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let spaces = seg.bytes().take_while(|&b| b == b' ').count().min(min_indent);
        out.push_str(&seg[spaces..]);
    }
    out
}

pub fn unindent_message_content(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    let mut rest = content;

    while let Some(start) = rest.find("```") {
        out.push_str(&rest[..start]);
        let after_open = &rest[start + 3..];
        let Some(end) = after_open.find("```") else {
            out.push_str(&rest[start..]);
            return out;
        };

        let block = &rest[start..start + 3 + end + 3];
        rest = &after_open[end + 3..];

        let mut lines: Vec<&str> = block.split('\n').collect();
        if lines.len() < 2 {
            out.push_str(block);
            continue;
        }
        let suffix = if lines.last() == Some(&"```") {
            lines.pop().unwrap()
        } else {
            ""
        };
        let header = lines[0];
        let inner = lines[1..].join("\n");
        out.push_str(header);
        out.push('\n');
        out.push_str(&unindent_block(&inner));
        out.push('\n');
        out.push_str(suffix);
    }

    out.push_str(rest);
    out
}

fn is_message_mutation(method: HttpMethod, route: &str) -> bool {
    (method == HttpMethod::Post && route_matches("/channels/*/messages", route))
        || (method == HttpMethod::Patch && route_matches("/channels/*/messages/*", route))
}

fn is_message_fetch(method: HttpMethod, route: &str) -> bool {
    method == HttpMethod::Get && route_matches("/channels/*/messages", route)
}

fn unindent_message_obj(msg: &mut Value) -> bool {
    let Some(Value::Object(obj)) = Some(msg) else {
        return false;
    };
    let Some(Value::String(content)) = obj.get_mut("content") else {
        return false;
    };
    if !content.contains("```") {
        return false;
    }
    let updated = unindent_message_content(content);
    if updated != *content {
        *content = updated;
        true
    } else {
        false
    }
}

impl Plugin for Unindent {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest { method, route } if is_message_mutation(*method, route)
        ) || matches!(
            kind,
            EventKind::RestResponse { method, route, .. } if is_message_fetch(*method, route)
        ) || matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "MESSAGE_CREATE" | "MESSAGE_UPDATE"
            }
        )
    }

    fn on_event(&self, _host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let changed = match event {
            Event::RestRequest {
                method,
                route,
                body: Some(body),
                ..
            } if is_message_mutation(method, route) => unindent_message_obj(body),
            Event::RestResponse {
                method,
                route,
                body: Some(body),
                ..
            } if is_message_fetch(method, route) => {
                if let Some(arr) = body.as_array_mut() {
                    let mut any = false;
                    for msg in arr {
                        if unindent_message_obj(msg) {
                            any = true;
                        }
                    }
                    any
                } else {
                    unindent_message_obj(body)
                }
            }
            Event::GatewayDispatch {
                event_name: "MESSAGE_CREATE" | "MESSAGE_UPDATE",
                d,
            } => unindent_message_obj(d),
            _ => false,
        };
        if changed {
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
    fn trims_shared_indentation_in_fenced_blocks() {
        let input = "look:\n```rust\n    fn main() {\n        println!(\"hi\");\n    }\n```";
        let expected = "look:\n```rust\nfn main() {\n    println!(\"hi\");\n}\n```";
        assert_eq!(unindent_message_content(input), expected);
    }

    #[test]
    fn leaves_inline_codeblocks_untouched() {
        let input = "inline ```  hello  ``` here";
        assert_eq!(unindent_message_content(input), input);
    }

    #[test]
    fn rewrites_outgoing_message_payload() {
        let mut cfg = Config::default();
        cfg.set_enabled("unindent", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(Unindent)]);

        let mut body = Some(json!({
            "content": "```ts\n\tconst x = 1;\n\t\tconst y = 2;\n```"
        }));
        let out = chain.run_rest_request(
            &mut state,
            HttpMethod::Post,
            "/channels/123/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(
            body.unwrap()["content"],
            "```ts\nconst x = 1;\n    const y = 2;\n```"
        );
    }

    #[test]
    fn rewrites_incoming_dispatch_and_rest_messages() {
        let mut cfg = Config::default();
        cfg.set_enabled("unindent", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(Unindent)]);

        let mut dispatch = json!({
            "id": "1",
            "content": "```py\n    def f():\n        return 1\n```"
        });
        let out = chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut dispatch);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(dispatch["content"], "```py\ndef f():\n    return 1\n```");

        let mut rest_body = Some(json!([{
            "id": "2",
            "content": "```rs\n    let a = 1;\n```"
        }]));
        let out2 = chain.run_rest_response(
            &mut state,
            HttpMethod::Get,
            "/channels/123/messages",
            200,
            &mut rest_body,
        );
        assert_eq!(out2, ChainOutcome::Changed);
        assert_eq!(rest_body.unwrap()[0]["content"], "```rs\nlet a = 1;\n```");
    }
}
