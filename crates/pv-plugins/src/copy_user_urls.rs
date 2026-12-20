//! CopyUserURLs — adds a "Copy User URL" option to user context menus.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/copyUserURLs/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    copy_to_clipboard, show_message_box, ContextMenuItem, ContextMenuKind, ContextMenuTarget,
    Event, EventKind, Host, Plugin, PluginMeta, SettingDef, Verdict,
};
use std::sync::Arc;

const SETTINGS: &[SettingDef] = &[];

static META: PluginMeta = PluginMeta {
    id: "copyUserUrls",
    name: "CopyUserURLs",
    description: "Adds a 'Copy User URL' option to the user context menu",
    vencord_source: "../Vencord/src/plugins/copyUserURLs/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct CopyUserUrls;

impl Plugin for CopyUserUrls {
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
        if target.kind == ContextMenuKind::User {
            let user_id = target.id;
            vec![ContextMenuItem {
                id: "vc_copy_user_url",
                label: "Copy User URL".to_string(),
                danger: false,
                on_click: Arc::new(move |t| {
                    let id = t.id.or(user_id).unwrap_or(0);
                    let url = if id != 0 {
                        format!("<https://discord.com/users/{id}>")
                    } else {
                        "<https://discord.com/users/@me>".to_string()
                    };
                    copy_to_clipboard(&url);
                    show_message_box("PhoenixVencord", &format!("Copied user URL to clipboard:\n{url}"));
                }),
            }]
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_item_for_user_context_menu_only() {
        let plugin = CopyUserUrls;
        let user_items = plugin.context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::User,
            id: Some(123456789),
            secondary_id: None,
        });
        assert_eq!(user_items.len(), 1);
        assert_eq!(user_items[0].label, "Copy User URL");

        let msg_items = plugin.context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::Message,
            id: Some(123456789),
            secondary_id: None,
        });
        assert!(msg_items.is_empty());
    }
}
