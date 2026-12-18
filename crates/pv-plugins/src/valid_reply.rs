//! ValidReply — tracks incoming `MESSAGE_CREATE` messages in an in-memory LRU cache and
//! populates missing `referenced_message` on replies when the referenced message was seen.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/validReply/index.ts` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, Verdict};
use serde_json::{json, Value};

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
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch { d, .. } = event else {
            return Verdict::Pass;
        };
        if let Some(id) = d.get("id").and_then(Value::as_str) {
            let mut map = host
                .kv_get("msg_cache")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            if map.len() > 500 {
                if let Some(first_key) = map.keys().next().cloned() {
                    map.remove(&first_key);
                }
            }
            map.insert(id.to_string(), d.clone());
            host.kv_set("msg_cache".to_string(), Value::Object(map));
        }

        let needs_fill = d.get("message_reference").is_some()
            && d.get("referenced_message").is_none_or(Value::is_null);
        if !needs_fill {
            return Verdict::Pass;
        }
        let Some(ref_id) = d
            .get("message_reference")
            .and_then(|r| r.get("message_id"))
            .and_then(Value::as_str)
        else {
            return Verdict::Pass;
        };
        let Some(cached) = host
            .kv_get("msg_cache")
            .and_then(|m| m.get(ref_id))
            .cloned()
        else {
            return Verdict::Pass;
        };
        if let Some(obj) = d.as_object_mut() {
            obj.insert("referenced_message".to_string(), json!(cached));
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
