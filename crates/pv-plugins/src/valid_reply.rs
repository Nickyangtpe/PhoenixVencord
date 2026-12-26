//! ValidReply — tracks incoming `MESSAGE_CREATE` messages in an in-memory LRU cache and
//! populates missing `referenced_message` on replies when the referenced message was seen.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/validReply/index.ts` (GPL-3.0-or-later).

use pv_core::{route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef, Verdict};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};

const MAX_CACHED_MESSAGES: usize = 512;

#[derive(Default)]
struct MsgCache {
    map: HashMap<String, Value>,
    order: VecDeque<String>,
}

impl MsgCache {
    fn upsert(&mut self, msg: &Value, is_update: bool) {
        let Some(id) = msg.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) else {
            return;
        };
        if is_update {
            if let Some(Value::Object(existing)) = self.map.get_mut(id) {
                if let Some(patch) = msg.as_object() {
                    for (k, v) in patch {
                        existing.insert(k.clone(), v.clone());
                    }
                }
                return;
            }
            // Don't insert partial MESSAGE_UPDATE without author as a fresh full message.
            if msg.get("author").is_none() {
                return;
            }
        }
        if !self.map.contains_key(id) {
            while self.order.len() >= MAX_CACHED_MESSAGES {
                if let Some(old) = self.order.pop_front() {
                    self.map.remove(&old);
                } else {
                    break;
                }
            }
            self.order.push_back(id.to_string());
        }
        self.map.insert(id.to_string(), msg.clone());
    }

    fn get(&self, id: &str) -> Option<Value> {
        self.map.get(id).cloned()
    }
}

static MSG_CACHE: OnceLock<Mutex<MsgCache>> = OnceLock::new();

fn msg_cache() -> &'static Mutex<MsgCache> {
    MSG_CACHE.get_or_init(|| Mutex::new(MsgCache::default()))
}

static SETTINGS: &[SettingDef] = &[];

static META: PluginMeta = PluginMeta {
    id: "validReply",
    name: "ValidReply",
    description: "Fixes 'Message could not be loaded' on replies using cached dispatches",
    vencord_source: "../Vencord/src/plugins/validReply/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct ValidReply;

fn cache_message(msg: &Value, is_update: bool) {
    if let Ok(mut cache) = msg_cache().lock() {
        cache.upsert(msg, is_update);
    }
}

fn fill_reply(msg: &mut Value) -> bool {
    let needs_fill = msg.get("message_reference").is_some()
        && msg.get("referenced_message").is_none_or(Value::is_null);
    if !needs_fill {
        return false;
    }
    let Some(ref_id) = msg
        .get("message_reference")
        .and_then(|r| r.get("message_id"))
        .and_then(Value::as_str)
    else {
        return false;
    };
    let cached = msg_cache()
        .lock()
        .ok()
        .and_then(|c| c.get(ref_id))
        .or_else(|| ref_id.parse::<u64>().ok().and_then(crate::entity_cache::get_message));
    let Some(cached) = cached else {
        return false;
    };
    if let Some(obj) = msg.as_object_mut() {
        obj.insert("referenced_message".to_string(), json!(cached));
        return true;
    }
    false
}

impl Plugin for ValidReply {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "MESSAGE_CREATE" | "MESSAGE_UPDATE"
            }
        ) || matches!(
            kind,
            EventKind::RestResponse {
                method: HttpMethod::Get,
                route,
                ..
            } if route_matches("/channels/*/messages", route)
        )
    }

    fn on_event(&self, _host: &mut dyn Host, event: Event<'_>) -> Verdict {
        match event {
            Event::GatewayDispatch { event_name, d } => {
                cache_message(d, event_name == "MESSAGE_UPDATE");
                if fill_reply(d) {
                    Verdict::Changed
                } else {
                    Verdict::Pass
                }
            }
            Event::RestResponse {
                body: Some(body), ..
            } => {
                let mut changed = false;
                if let Some(arr) = body.as_array_mut() {
                    for m in arr.iter() {
                        cache_message(m, false);
                    }
                    for m in arr.iter_mut() {
                        if fill_reply(m) {
                            changed = true;
                        }
                    }
                } else {
                    cache_message(body, false);
                    changed = fill_reply(body);
                }
                if changed {
                    Verdict::Changed
                } else {
                    Verdict::Pass
                }
            }
            _ => Verdict::Pass,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn fills_missing_referenced_message_from_cache() {
        let mut cfg = Config::default();
        cfg.set_enabled("validReply", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(ValidReply)]);

        let mut orig = json!({ "id": "m1", "content": "hello" });
        chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut orig);

        let mut reply = json!({
            "id": "m2",
            "content": "reply",
            "message_reference": { "message_id": "m1" },
            "referenced_message": null
        });
        let out = chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut reply);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(reply["referenced_message"]["content"], "hello");
    }
}
