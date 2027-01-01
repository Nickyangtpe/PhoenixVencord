//! ValidUser — automatically fetches unknown mentioned user IDs (`<@id>` / `<@!id>`)
//! in incoming messages via Discord's `/users/{id}` REST endpoint so mentions resolve
//! cleanly instead of showing `@unknown-user`.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/validUser/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef, Verdict,
};
use serde_json::Value;
use std::collections::{HashSet, VecDeque};
use std::sync::{Mutex, OnceLock};

const MAX_FETCHED_IDS: usize = 512;

static META: PluginMeta = PluginMeta {
    id: "validUser",
    name: "ValidUser",
    description: "Fix mentions for unknown users showing up as '@unknown-user'",
    vencord_source: "../Vencord/src/plugins/validUser/index.tsx",
    required: false,
    settings: &[] as &[SettingDef],
};

pub struct ValidUser;

fn fetched_cache() -> &'static Mutex<(HashSet<String>, VecDeque<String>)> {
    static CACHE: OnceLock<Mutex<(HashSet<String>, VecDeque<String>)>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new((HashSet::new(), VecDeque::new())))
}

fn mark_fetched(id: &str) -> bool {
    let Ok(mut guard) = fetched_cache().lock() else {
        return false;
    };
    if guard.0.contains(id) {
        return false;
    }
    while guard.1.len() >= MAX_FETCHED_IDS {
        if let Some(old) = guard.1.pop_front() {
            guard.0.remove(&old);
        } else {
            break;
        }
    }
    guard.0.insert(id.to_string());
    guard.1.push_back(id.to_string());
    true
}

/// Extracts all Discord user snowflake IDs from `<@id>` and `<@!id>` mention syntax.
pub fn extract_mention_user_ids(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = content.as_bytes();
    let mut i = 0usize;
    while i + 3 < bytes.len() {
        if bytes[i] == b'<' && bytes[i + 1] == b'@' {
            let mut j = i + 2;
            if j < bytes.len() && bytes[j] == b'!' {
                j += 1;
            }
            let start = j;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            let len = j.saturating_sub(start);
            if (17..=20).contains(&len) && j < bytes.len() && bytes[j] == b'>' {
                out.push(content[start..j].to_string());
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn inspect_message(host: &mut dyn Host, msg: &Value) {
    let Some(content) = msg.get("content").and_then(Value::as_str) else {
        return;
    };
    let mention_ids: HashSet<&str> = msg
        .get("mentions")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|u| u.get("id").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();

    for uid in extract_mention_user_ids(content) {
        if mention_ids.contains(uid.as_str()) {
            continue;
        }
        if let Ok(num) = uid.parse::<u64>() {
            if crate::entity_cache::get_user(num).is_some() {
                continue;
            }
        }
        if mark_fetched(&uid) {
            host.queue_rest(HttpMethod::Get, &format!("/users/{uid}"), None);
        }
    }
}

impl Plugin for ValidUser {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "MESSAGE_CREATE" | "MESSAGE_UPDATE",
            } | EventKind::RestResponse {
                method: HttpMethod::Get,
                ..
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        match event {
            Event::GatewayDispatch {
                event_name: "MESSAGE_CREATE" | "MESSAGE_UPDATE",
                d,
            } => {
                inspect_message(host, d);
            }
            Event::RestResponse {
                method: HttpMethod::Get,
                route,
                status: 200..=299,
                body: Some(body),
            } => {
                if route_matches(route, "/channels/*/messages") {
                    if let Some(arr) = body.as_array() {
                        for m in arr {
                            inspect_message(host, m);
                        }
                    }
                } else if route_matches(route, "/users/*") {
                    if let Some(uid) = body.get("id").and_then(Value::as_str) {
                        let _ = mark_fetched(uid);
                    }
                }
            }
            _ => {}
        }
        Verdict::Pass
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, Config, HostState};
    use serde_json::json;

    #[test]
    fn extracts_standard_and_nickname_mentions() {
        let ids = extract_mention_user_ids(
            "hi <@123456789012345678> and <@!987654321098765432> and <@123>",
        );
        assert_eq!(
            ids,
            vec![
                "123456789012345678".to_string(),
                "987654321098765432".to_string()
            ]
        );
    }

    #[test]
    fn queues_rest_fetch_only_for_unknown_mentions() {
        let mut cfg = Config::default();
        cfg.set_enabled("validUser", true);
        let mut hs = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(ValidUser)]);
        let mut msg = json!({
            "content": "ping <@11111111111111111> and <@22222222222222222>",
            "mentions": [{"id": "11111111111111111", "username": "known"}]
        });
        chain.run_dispatch(&mut hs, "MESSAGE_CREATE", &mut msg);
        let rest = hs.drain_pending_rest();
        assert_eq!(rest.len(), 1);
        assert_eq!(rest[0].route, "/users/22222222222222222");

        // Second dispatch mentioning the same unknown user should not re-fetch.
        chain.run_dispatch(&mut hs, "MESSAGE_CREATE", &mut msg);
        assert!(hs.drain_pending_rest().is_empty());
    }
}
