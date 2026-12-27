//! UnsuppressEmbeds — adds "Unsuppress Embeds" / "Suppress Embeds" to the message
//! context menu (calling `PATCH /channels/{channel_id}/messages/{message_id}`), and
//! optionally strips `SUPPRESS_EMBEDS` (`1 << 2`) on incoming dispatches when
//! `autoUnsuppress` is enabled.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/unsuppressEmbeds/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    ContextMenuItem, ContextMenuKind, ContextMenuTarget, Event, EventKind, Host, HttpMethod,
    NotificationKind, Plugin, PluginMeta, SettingDef, SettingValue, Verdict,
};
use serde_json::{json, Value};
use std::sync::Arc;

const SUPPRESS_EMBEDS_FLAG: u64 = 1 << 2;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "autoUnsuppress",
    description: "Automatically restore hidden link previews on incoming messages",
    default: SettingValue::Bool(false),
}];

static META: PluginMeta = PluginMeta {
    id: "unsuppressEmbeds",
    name: "UnsuppressEmbeds",
    description: "Allows you to unsuppress or suppress embeds in messages",
    vencord_source: "../Vencord/src/plugins/unsuppressEmbeds/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct UnsuppressEmbeds;

fn message_embed_state(msg_id: u64) -> Option<(u64, String, bool)> {
    let msg = crate::entity_cache::get_message(msg_id)?;
    let flags = msg.get("flags").and_then(Value::as_u64).unwrap_or(0);
    let is_suppressed = (flags & SUPPRESS_EMBEDS_FLAG) != 0;
    let has_embeds = msg
        .get("embeds")
        .and_then(Value::as_array)
        .is_some_and(|a| !a.is_empty());
    let has_snapshot_embeds = msg
        .get("message_snapshots")
        .and_then(Value::as_array)
        .is_some_and(|snaps| {
            snaps.iter().any(|s| {
                s.pointer("/message/embeds")
                    .and_then(Value::as_array)
                    .is_some_and(|a| !a.is_empty())
            })
        });
    if !is_suppressed && !has_embeds && !has_snapshot_embeds {
        return None;
    }
    let channel_id = msg
        .get("channel_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    Some((flags, channel_id, is_suppressed))
}

impl Plugin for UnsuppressEmbeds {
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
        if !host.get_bool("autoUnsuppress", false) {
            return Verdict::Pass;
        }
        let Some(obj) = d.as_object_mut() else {
            return Verdict::Pass;
        };
        let Some(flags) = obj.get("flags").and_then(Value::as_u64) else {
            return Verdict::Pass;
        };
        if flags & SUPPRESS_EMBEDS_FLAG == 0 {
            return Verdict::Pass;
        }
        obj.insert(
            "flags".to_string(),
            Value::from(flags & !SUPPRESS_EMBEDS_FLAG),
        );
        Verdict::Changed
    }

    fn context_menu_items(&self, target: &ContextMenuTarget) -> Vec<ContextMenuItem> {
        if target.kind != ContextMenuKind::Message {
            return Vec::new();
        }
        let msg_id = target.id.unwrap_or(0);
        let is_suppressed = if let Some((_, _, sup)) = message_embed_state(msg_id) {
            sup
        } else if crate::entity_cache::get_message(msg_id).is_some() {
            // Message is cached and has neither suppressed flag nor embeds.
            return Vec::new();
        } else {
            // Message not yet in cache: offer Unsuppress Embeds as fallback.
            true
        };
        vec![ContextMenuItem {
            id: "vc_unsuppress_embeds",
            label: if is_suppressed {
                crate::i18n::tr_ctx_unsuppress_embeds().to_string()
            } else {
                crate::i18n::tr_ctx_suppress_embeds().to_string()
            },
            danger: !is_suppressed,
            on_click: Arc::new(|_| {}),
        }]
    }

    fn on_context_menu_action(
        &self,
        host: &mut dyn Host,
        action_id: &str,
        target: &ContextMenuTarget,
    ) -> bool {
        if action_id != "vc_unsuppress_embeds" || target.kind != ContextMenuKind::Message {
            return false;
        }
        let Some(msg_id) = target.id.filter(|&id| id != 0) else {
            return true;
        };
        let (flags, ch_from_cache, is_suppressed) =
            message_embed_state(msg_id).unwrap_or((SUPPRESS_EMBEDS_FLAG, String::new(), true));
        let channel_id = if !ch_from_cache.is_empty() {
            ch_from_cache
        } else if let Some(sec) = target.secondary_id.filter(|&id| id != 0) {
            sec.to_string()
        } else {
            host.notify(
                crate::i18n::plugin_name("unsuppressEmbeds", "UnsuppressEmbeds"),
                crate::i18n::tr_unsuppress_embeds_no_channel(),
                NotificationKind::Warning,
            );
            return true;
        };

        let new_flags = if is_suppressed {
            flags & !SUPPRESS_EMBEDS_FLAG
        } else {
            flags | SUPPRESS_EMBEDS_FLAG
        };
        crate::entity_cache::set_message_flags(msg_id, new_flags);
        host.queue_rest(
            HttpMethod::Patch,
            &format!("/channels/{channel_id}/messages/{msg_id}"),
            Some(json!({ "flags": new_flags })),
        );
        host.notify(
            crate::i18n::plugin_name("unsuppressEmbeds", "UnsuppressEmbeds"),
            if is_suppressed {
                crate::i18n::tr_unsuppress_embeds_requested_unsuppress()
            } else {
                crate::i18n::tr_unsuppress_embeds_requested_suppress()
            },
            NotificationKind::Info,
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn context_menu_queues_patch_to_unsuppress_embeds() {
        pv_core::i18n::set_manual_language(Some("en"));
        crate::entity_cache::seed_for_test(
            "MESSAGE_CREATE",
            &json!({
                "id": "555001",
                "channel_id": "444001",
                "flags": 4 | 64,
                "embeds": []
            }),
        );
        let plugin = UnsuppressEmbeds;
        let target = ContextMenuTarget {
            kind: ContextMenuKind::Message,
            id: Some(555001),
            secondary_id: None,
        };
        let items = plugin.context_menu_items(&target);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label, "Unsuppress Embeds");
        assert!(!items[0].danger);

        let mut cfg = Config::default();
        cfg.set_enabled("unsuppressEmbeds", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(UnsuppressEmbeds)]);
        assert!(chain.dispatch_context_menu_action(&mut state, "unsuppressEmbeds", "vc_unsuppress_embeds", &target));
        let pending = state.drain_pending_rest();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].method, HttpMethod::Patch);
        assert_eq!(pending[0].route, "/channels/444001/messages/555001");
        assert_eq!(pending[0].body, Some(json!({ "flags": 64 })));
    }

    #[test]
    fn auto_unsuppress_clears_flag_when_enabled() {
        let mut cfg = Config::default();
        cfg.set_enabled("unsuppressEmbeds", true);
        cfg.set_setting("unsuppressEmbeds", "autoUnsuppress", SettingValue::Bool(true));
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(UnsuppressEmbeds)]);

        let mut d = json!({ "flags": 4 | 64 });
        let out = chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["flags"], 64);
    }
}
