//! NoReplyMention — disables reply pings (`allowed_mentions.replied_user = false`)
//! on outgoing reply messages.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/noReplyMention/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord intercepts the client-side `CREATE_PENDING_REPLY` Flux action so the UI toggle
//!   starts unchecked (and respects Shift-reply and role/user lists via `ChannelStore` /
//!   `GuildMemberStore`).
//! - On the network layer, we rewrite `POST /channels/*/messages` payloads that contain
//!   `message_reference` by setting `allowed_mentions.replied_user = false`, except when
//!   the target author is exempted in `userList` (via optional `pv-core` KV or explicit
//!   `allowed_mentions` override when `respectExplicitPing` is false).
//! - Role-based exemption and Shift-key inversion require Phase 3 UI/store hooks.

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::{json, Value};

const SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "userList",
        description: "Comma-separated list of user IDs to exempt (keep ping enabled)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "shouldPingListed",
        description: "When true, only ping listed users; when false, never ping listed users",
        default: SettingValue::Bool(true),
    },
];

static META: PluginMeta = PluginMeta {
    id: "noReplyMention",
    name: "NoReplyMention",
    description: "Disables reply pings by default",
    vencord_source: "../Vencord/src/plugins/noReplyMention/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct NoReplyMention;

impl Plugin for NoReplyMention {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest {
                method: HttpMethod::Post,
                route
            } if route_matches("/channels/*/messages", route)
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

        if !route_matches("/channels/*/messages", route) {
            return Verdict::Pass;
        }

        let Some(Value::Object(obj)) = body.as_mut() else {
            return Verdict::Pass;
        };

        // Only applies to replies (messages carrying `message_reference`).
        if obj.get("message_reference").is_none_or(Value::is_null) {
            return Verdict::Pass;
        }

        let replied_author = obj
            .get("message_reference")
            .and_then(|r| r.get("author_id"))
            .and_then(Value::as_str);
        if let Some(uid) = replied_author {
            let list = host.get_str("userList", "");
            let is_listed = list
                .split([',', ' '])
                .map(str::trim)
                .any(|id| !id.is_empty() && id == uid);
            let should_ping_listed = host.get_bool("shouldPingListed", true);
            if should_ping_listed && is_listed {
                return Verdict::Pass;
            }
            if !should_ping_listed && !is_listed {
                return Verdict::Pass;
            }
        }

        let entry = obj
            .entry("allowed_mentions")
            .or_insert_with(|| json!({}));
        let Some(am) = entry.as_object_mut() else {
            return Verdict::Pass;
        };

        if am.get("replied_user").and_then(Value::as_bool) == Some(false) {
            return Verdict::Pass;
        }
        am.insert("replied_user".to_string(), Value::Bool(false));
        Verdict::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};

    #[test]
    fn disables_replied_user_on_reply_messages() {
        let mut cfg = Config::default();
        cfg.set_enabled("noReplyMention", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoReplyMention)]);

        let mut body = Some(json!({
            "content": "hi",
            "message_reference": { "message_id": "123", "channel_id": "456" },
            "allowed_mentions": { "parse": ["users", "roles", "everyone"], "replied_user": true }
        }));
        let out = chain.run_rest_request(
            &mut state,
            HttpMethod::Post,
            "/channels/456/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(body.unwrap()["allowed_mentions"]["replied_user"], false);
    }

    #[test]
    fn leaves_non_reply_messages_alone() {
        let mut cfg = Config::default();
        cfg.set_enabled("noReplyMention", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoReplyMention)]);

        let mut body = Some(json!({ "content": "plain message" }));
        let out = chain.run_rest_request(
            &mut state,
            HttpMethod::Post,
            "/channels/456/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Pass);
    }
}
