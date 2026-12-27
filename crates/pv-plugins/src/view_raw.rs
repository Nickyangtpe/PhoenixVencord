//! ViewRaw — adds a "View Raw" option to message, user, channel, and server context menus,
//! opening an in-process modal dialog showing the raw data with instant clipboard copy.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/viewRaw/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    copy_to_clipboard, open_modal, pv_plugin_log, ContextMenuItem, ContextMenuKind,
    ContextMenuTarget, Event, EventKind, Host, LogLevel, ModalAction, ModalActionVariant,
    ModalDef, Plugin, PluginMeta, SettingDef, SettingValue, Verdict,
};
use serde_json::json;
use std::sync::Arc;

const SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "messageContextMenu",
        description: "Show 'View Raw' in message context menu",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "sortKeys",
        description: "Alphabetically sort the keys of the raw data",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "stripSensitiveData",
        description: "Remove sensitive fields (email, phone) from the raw view",
        default: SettingValue::Bool(true),
    },
];

static META: PluginMeta = PluginMeta {
    id: "viewRaw",
    name: "ViewRaw",
    description: "Adds a 'View Raw' option to context menus to inspect and copy raw objects",
    vencord_source: "../Vencord/src/plugins/viewRaw/index.tsx",
    required: false,
    settings: SETTINGS,
};

/// Strip MessageLogger-added properties before displaying raw message JSON,
/// matching upstream `cleanMessage` (`../Vencord/src/plugins/viewRaw/index.tsx:90-99`).
pub fn strip_message_logger_fields(msg: &mut serde_json::Value) {
    if let Some(obj) = msg.as_object_mut() {
        obj.remove("editHistory");
        obj.remove("deleted");
        obj.remove("firstEditTimestamp");
        if let Some(atts) = obj.get_mut("attachments").and_then(serde_json::Value::as_array_mut) {
            for a in atts {
                if let Some(a_obj) = a.as_object_mut() {
                    a_obj.remove("deleted");
                }
            }
        }
    }
}

fn strip_sensitive_fields(val: &mut serde_json::Value) {
    match val {
        serde_json::Value::Object(map) => {
            map.remove("email");
            map.remove("phone");
            map.remove("storeCountry");
            map.remove("store_country");
            map.remove("personalConnectionId");
            map.remove("personal_connection_id");
            for v in map.values_mut() {
                strip_sensitive_fields(v);
            }
        }
        serde_json::Value::Array(arr) => {
            for v in arr {
                strip_sensitive_fields(v);
            }
        }
        _ => {}
    }
}

fn sort_json_keys(val: serde_json::Value) -> serde_json::Value {
    match val {
        serde_json::Value::Object(map) => {
            let mut btree = std::collections::BTreeMap::new();
            for (k, v) in map {
                btree.insert(k, sort_json_keys(v));
            }
            let mut sorted = serde_json::Map::new();
            for (k, v) in btree {
                sorted.insert(k, v);
            }
            serde_json::Value::Object(sorted)
        }
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.into_iter().map(sort_json_keys).collect())
        }
        other => other,
    }
}

pub fn resolve_raw_data(
    target: &ContextMenuTarget,
    sort_keys: bool,
    strip_sensitive: bool,
) -> serde_json::Value {
    let id_val = target.id.unwrap_or(0);
    let secondary_val = target.secondary_id.unwrap_or(0);
    let cached = match target.kind {
        ContextMenuKind::Message => crate::entity_cache::get_message(id_val).map(|mut m| {
            strip_message_logger_fields(&mut m);
            m
        }),
        ContextMenuKind::User => crate::entity_cache::get_user(id_val),
        ContextMenuKind::Channel => crate::entity_cache::get_channel(id_val),
        ContextMenuKind::Guild => crate::entity_cache::get_guild(id_val),
        _ => None,
    };

    let mut data = cached.unwrap_or_else(|| {
        let type_name = match target.kind {
            ContextMenuKind::Message => "Message",
            ContextMenuKind::User => "User",
            ContextMenuKind::Channel => "Channel",
            ContextMenuKind::Guild => "Server",
            ContextMenuKind::Attachment => "Attachment",
            ContextMenuKind::Unknown(_) => "Object",
        };
        json!({
            "target_type": type_name,
            "target_id": id_val.to_string(),
            "secondary_id": secondary_val.to_string(),
            "cached": false,
            "note": crate::i18n::tr_raw_note_not_cached(),
        })
    });

    if strip_sensitive {
        strip_sensitive_fields(&mut data);
    }
    if sort_keys {
        data = sort_json_keys(data);
    }
    data
}

pub fn localized_type_name(kind: &ContextMenuKind) -> &'static str {
    match kind {
        ContextMenuKind::Message => crate::i18n::tr_raw_type_message(),
        ContextMenuKind::User => crate::i18n::tr_raw_type_user(),
        ContextMenuKind::Channel => crate::i18n::tr_raw_type_channel(),
        ContextMenuKind::Guild => crate::i18n::tr_raw_type_guild(),
        ContextMenuKind::Attachment => crate::i18n::tr_raw_type_attachment(),
        ContextMenuKind::Unknown(_) => crate::i18n::tr_raw_type_object(),
    }
}

fn open_raw_modal(target: &ContextMenuTarget, sort_keys: bool, strip_sensitive: bool) {
    let type_name = localized_type_name(&target.kind);
    let id_val = target.id.unwrap_or(0);
    let secondary_val = target.secondary_id.unwrap_or(0);
    pv_plugin_log!(
        "viewRaw",
        LogLevel::Info,
        "pv-plugins/view_raw",
        "open view raw target_type={type_name} id={id_val} secondary_id={secondary_val}"
    );
    let data = resolve_raw_data(target, sort_keys, strip_sensitive);
    let pretty_json = serde_json::to_string_pretty(&data).unwrap_or_default();
    let copy_data = pretty_json.clone();

    let modal = ModalDef {
        id: format!("view_raw_{id_val}"),
        title: crate::i18n::tr_raw_title(type_name),
        content: pretty_json,
        actions: vec![
            ModalAction {
                id: "copy".to_string(),
                label: crate::i18n::tr_common_copy_raw_data().to_string(),
                variant: ModalActionVariant::Primary,
            },
            ModalAction {
                id: "close".to_string(),
                label: crate::i18n::tr_common_close().to_string(),
                variant: ModalActionVariant::Secondary,
            },
        ],
        checkbox_label: None,
        tabs: Vec::new(),
    };

    open_modal(
        modal,
        Some(Arc::new(move |res| {
            if res.action_id.as_deref() == Some("copy") {
                copy_to_clipboard(&copy_data);
                pv_plugin_log!(
                    "viewRaw",
                    LogLevel::Debug,
                    "pv-plugins/view_raw",
                    "view raw copy action id={id_val}"
                );
            }
        })),
    );
}

pub struct ViewRaw;

impl Plugin for ViewRaw {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, _kind: &EventKind<'_>) -> bool {
        false
    }

    fn on_event(&self, _host: &mut dyn Host, _event: Event<'_>) -> Verdict {
        Verdict::Pass
    }

    fn context_menu_items(&self, target: &ContextMenuTarget) -> Vec<ContextMenuItem> {
        if !matches!(
            target.kind,
            ContextMenuKind::Message
                | ContextMenuKind::User
                | ContextMenuKind::Channel
                | ContextMenuKind::Guild
        ) {
            return Vec::new();
        }
        let type_name = localized_type_name(&target.kind);
        let label = crate::i18n::tr_ctx_view_raw(type_name);
        let target_clone = target.clone();

        vec![ContextMenuItem {
            id: "vc_view_raw",
            label,
            danger: false,
            on_click: Arc::new(move |_t| {
                open_raw_modal(&target_clone, true, true);
            }),
        }]
    }

    fn on_context_menu_action(
        &self,
        host: &mut dyn Host,
        action_id: &str,
        target: &ContextMenuTarget,
    ) -> bool {
        if action_id != "vc_view_raw" {
            return false;
        }
        let sort_keys = host.get_bool("sortKeys", true);
        let strip_sensitive = host.get_bool("stripSensitiveData", true);
        open_raw_modal(target, sort_keys, strip_sensitive);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{get_top_modal, has_active_modal};

    #[test]
    fn adds_item_for_context_menu_targets() {
        pv_core::i18n::set_manual_language(Some("en"));
        let plugin = ViewRaw;
        let msg_items = plugin.context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::Message,
            id: Some(101010),
            secondary_id: None,
        });
        assert_eq!(msg_items.len(), 1);
        assert_eq!(msg_items[0].label, "View Raw Message");

        let guild_items = plugin.context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::Guild,
            id: Some(202020),
            secondary_id: None,
        });
        assert_eq!(guild_items.len(), 1);
        assert_eq!(guild_items[0].label, "View Raw Server");

        let unknown_items = plugin.context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::Unknown("generic".into()),
            id: None,
            secondary_id: None,
        });
        assert!(unknown_items.is_empty());
    }

    #[test]
    fn clicking_item_opens_view_raw_modal() {
        pv_core::i18n::set_manual_language(Some("en"));
        let plugin = ViewRaw;
        let items = plugin.context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::Message,
            id: Some(999888),
            secondary_id: None,
        });
        (items[0].on_click)(ContextMenuTarget {
            kind: ContextMenuKind::Message,
            id: Some(999888),
            secondary_id: None,
        });

        assert!(has_active_modal());
        let top = get_top_modal().expect("modal opened");
        assert_eq!(top.title, "Raw Message Data");
        assert!(top.actions.iter().any(|a| a.id == "copy"));
    }
}
