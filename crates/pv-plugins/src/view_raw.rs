//! ViewRaw — adds a "View Raw" option to message, user, channel, and server context menus,
//! opening an in-process modal dialog showing the raw data with instant clipboard copy.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/viewRaw/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    copy_to_clipboard, open_modal, ContextMenuItem, ContextMenuKind, ContextMenuTarget,
    Event, EventKind, Host, ModalAction, ModalActionVariant, ModalDef, Plugin, PluginMeta,
    SettingDef, SettingValue, Verdict,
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
        let type_name = match target.kind {
            ContextMenuKind::Message => "Message",
            ContextMenuKind::User => "User",
            ContextMenuKind::Channel => "Channel",
            ContextMenuKind::Guild => "Server",
            ContextMenuKind::Attachment => "Attachment",
            ContextMenuKind::Unknown(_) => "Object",
        };

        let label = format!("View Raw {type_name}");
        let target_clone = target.clone();
        let type_name_str = type_name.to_string();

        vec![ContextMenuItem {
            id: "vc_view_raw",
            label,
            danger: false,
            on_click: Arc::new(move |_t| {
                let id_val = target_clone.id.unwrap_or(0);
                let secondary_val = target_clone.secondary_id.unwrap_or(0);
                let data = json!({
                    "target_type": type_name_str,
                    "target_id": id_val.to_string(),
                    "secondary_id": secondary_val.to_string(),
                    "source": "PhoenixVencord ViewRaw plugin",
                });

                let pretty_json = serde_json::to_string_pretty(&data).unwrap_or_default();
                let copy_data = pretty_json.clone();

                let modal = ModalDef {
                    id: format!("view_raw_{id_val}"),
                    title: format!("Raw {type_name_str} Data"),
                    content: pretty_json,
                    actions: vec![
                        ModalAction {
                            id: "copy".to_string(),
                            label: "Copy Raw Data".to_string(),
                            variant: ModalActionVariant::Primary,
                        },
                        ModalAction {
                            id: "close".to_string(),
                            label: "Close".to_string(),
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
                        }
                    })),
                );
            }),
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{get_top_modal, has_active_modal};

    #[test]
    fn adds_item_for_context_menu_targets() {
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
    }

    #[test]
    fn clicking_item_opens_view_raw_modal() {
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
