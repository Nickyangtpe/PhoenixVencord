//! ViewIcons — adds "View Avatar", "View Banner", and "View Icon" options to
//! User, Server, and Channel context menus, opening a modal preview and copying to clipboard.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/viewIcons/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    copy_to_clipboard, open_modal, ContextMenuItem, ContextMenuKind, ContextMenuTarget,
    Event, EventKind, Host, ModalAction, ModalActionVariant, ModalDef, Plugin, PluginMeta,
    SettingDef, SettingValue, Verdict,
};
use std::sync::Arc;

const SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "format",
        description: "Preferred image format (png, webp, jpg)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "imgSize",
        description: "Preferred image size: 1024, 2048, 4096",
        default: SettingValue::String(String::new()),
    },
];

static META: PluginMeta = PluginMeta {
    id: "viewIcons",
    name: "ViewIcons",
    description: "Adds options to view and copy user avatars, server icons, and banners directly from context menus",
    vencord_source: "../Vencord/src/plugins/viewIcons/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct ViewIcons;

impl Plugin for ViewIcons {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_choices(&self, key: &str) -> &'static [&'static str] {
        match key {
            "format" => &["webp", "png", "jpg"],
            "imgSize" => &["1024", "128", "256", "512", "2048", "4096"],
            _ => &[],
        }
    }

    fn wants(&self, _kind: &EventKind<'_>) -> bool {
        false
    }

    fn on_event(&self, _host: &mut dyn Host, _event: Event<'_>) -> Verdict {
        Verdict::Pass
    }

    fn context_menu_items(&self, target: &ContextMenuTarget) -> Vec<ContextMenuItem> {
        match target.kind {
            ContextMenuKind::User => {
                let user_id = target.id.unwrap_or(0);
                vec![
                    ContextMenuItem {
                        id: "vc_view_avatar",
                        label: "View Avatar".to_string(),
                        danger: false,
                        on_click: Arc::new(move |_t| {
                            let url = if user_id != 0 {
                                format!("https://cdn.discordapp.com/avatars/{user_id}/avatar.png?size=1024")
                            } else {
                                "https://cdn.discordapp.com/embed/avatars/0.png".to_string()
                            };
                            let copy_url = url.clone();
                            copy_to_clipboard(&url);
                            open_modal(
                                ModalDef {
                                    id: format!("view_avatar_{user_id}"),
                                    title: "User Avatar".to_string(),
                                    content: format!("Avatar URL (copied to clipboard):\n{url}"),
                                    actions: vec![
                                        ModalAction {
                                            id: "copy".to_string(),
                                            label: "Copy Link".to_string(),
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
                                },
                                Some(Arc::new(move |res| {
                                    if res.action_id.as_deref() == Some("copy") {
                                        copy_to_clipboard(&copy_url);
                                    }
                                })),
                            );
                        }),
                    },
                    ContextMenuItem {
                        id: "vc_view_banner",
                        label: "View Banner".to_string(),
                        danger: false,
                        on_click: Arc::new(move |_t| {
                            let url = format!("https://cdn.discordapp.com/banners/{user_id}/banner.png?size=1024");
                            let copy_url = url.clone();
                            copy_to_clipboard(&url);
                            open_modal(
                                ModalDef {
                                    id: format!("view_banner_{user_id}"),
                                    title: "User Banner".to_string(),
                                    content: format!("Banner URL (copied to clipboard):\n{url}"),
                                    actions: vec![
                                        ModalAction {
                                            id: "copy".to_string(),
                                            label: "Copy Link".to_string(),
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
                                },
                                Some(Arc::new(move |res| {
                                    if res.action_id.as_deref() == Some("copy") {
                                        copy_to_clipboard(&copy_url);
                                    }
                                })),
                            );
                        }),
                    },
                ]
            }
            ContextMenuKind::Guild => {
                let guild_id = target.id.unwrap_or(0);
                vec![
                    ContextMenuItem {
                        id: "vc_view_server_icon",
                        label: "View Server Icon".to_string(),
                        danger: false,
                        on_click: Arc::new(move |_t| {
                            let url = format!("https://cdn.discordapp.com/icons/{guild_id}/icon.png?size=1024");
                            let copy_url = url.clone();
                            copy_to_clipboard(&url);
                            open_modal(
                                ModalDef {
                                    id: format!("view_server_icon_{guild_id}"),
                                    title: "Server Icon".to_string(),
                                    content: format!("Server Icon URL (copied to clipboard):\n{url}"),
                                    actions: vec![
                                        ModalAction {
                                            id: "copy".to_string(),
                                            label: "Copy Link".to_string(),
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
                                },
                                Some(Arc::new(move |res| {
                                    if res.action_id.as_deref() == Some("copy") {
                                        copy_to_clipboard(&copy_url);
                                    }
                                })),
                            );
                        }),
                    },
                    ContextMenuItem {
                        id: "vc_view_server_banner",
                        label: "View Server Banner".to_string(),
                        danger: false,
                        on_click: Arc::new(move |_t| {
                            let url = format!("https://cdn.discordapp.com/banners/{guild_id}/banner.png?size=1024");
                            let copy_url = url.clone();
                            copy_to_clipboard(&url);
                            open_modal(
                                ModalDef {
                                    id: format!("view_server_banner_{guild_id}"),
                                    title: "Server Banner".to_string(),
                                    content: format!("Server Banner URL (copied to clipboard):\n{url}"),
                                    actions: vec![
                                        ModalAction {
                                            id: "copy".to_string(),
                                            label: "Copy Link".to_string(),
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
                                },
                                Some(Arc::new(move |res| {
                                    if res.action_id.as_deref() == Some("copy") {
                                        copy_to_clipboard(&copy_url);
                                    }
                                })),
                            );
                        }),
                    },
                ]
            }
            ContextMenuKind::Channel => {
                let chan_id = target.id.unwrap_or(0);
                vec![ContextMenuItem {
                    id: "vc_view_channel_icon",
                    label: "View Icon".to_string(),
                    danger: false,
                    on_click: Arc::new(move |_t| {
                        let url = format!("https://cdn.discordapp.com/channel-icons/{chan_id}/icon.png?size=1024");
                        let copy_url = url.clone();
                        copy_to_clipboard(&url);
                        open_modal(
                            ModalDef {
                                id: format!("view_channel_icon_{chan_id}"),
                                title: "Channel Icon".to_string(),
                                content: format!("Channel Icon URL (copied to clipboard):\n{url}"),
                                actions: vec![
                                    ModalAction {
                                        id: "copy".to_string(),
                                        label: "Copy Link".to_string(),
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
                            },
                            Some(Arc::new(move |res| {
                                if res.action_id.as_deref() == Some("copy") {
                                    copy_to_clipboard(&copy_url);
                                }
                            })),
                        );
                    }),
                }]
            }
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provides_avatar_and_banner_items_for_user() {
        let plugin = ViewIcons;
        let items = plugin.context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::User,
            id: Some(112233),
            secondary_id: None,
        });
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].label, "View Avatar");
        assert_eq!(items[1].label, "View Banner");
    }

    #[test]
    fn provides_icon_and_banner_items_for_guild() {
        let plugin = ViewIcons;
        let items = plugin.context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::Guild,
            id: Some(445566),
            secondary_id: None,
        });
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].label, "View Server Icon");
        assert_eq!(items[1].label, "View Server Banner");
    }
}
