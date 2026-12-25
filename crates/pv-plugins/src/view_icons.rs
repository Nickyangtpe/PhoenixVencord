//! ViewIcons — adds "View Avatar", "View Banner", and "View Icon" options to
//! User, Server, and Channel context menus, opening a modal preview and copying to clipboard.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/viewIcons/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    copy_to_clipboard, open_modal, ContextMenuItem, ContextMenuKind, ContextMenuTarget, Event,
    EventKind, Host, ModalAction, ModalActionVariant, ModalDef, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;
use std::sync::Arc;

const SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "format",
        description: "Preferred image format (webp, png, jpg)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "imgSize",
        description: "Preferred image size: 128, 256, 512, 1024, 2048, 4096",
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

fn pick_ext(hash: &str, pref_format: &str) -> String {
    if hash.starts_with("a_") {
        return "webp".to_string();
    }
    match pref_format.trim().to_ascii_lowercase().as_str() {
        "png" => "png".to_string(),
        "jpg" | "jpeg" => "jpg".to_string(),
        _ => "webp".to_string(),
    }
}

fn pick_size(pref_size: &str) -> &str {
    match pref_size.trim() {
        "128" | "256" | "512" | "1024" | "2048" | "4096" => pref_size.trim(),
        _ => "1024",
    }
}

fn default_avatar_url(user_id: u64) -> String {
    let idx = (user_id >> 22) % 6;
    format!("https://cdn.discordapp.com/embed/avatars/{idx}.png")
}

fn resolve_icon_url(
    action_id: &str,
    target: &ContextMenuTarget,
    pref_format: &str,
    pref_size: &str,
) -> Option<(String, &'static str)> {
    let id = target.id.unwrap_or(0);
    let size = pick_size(pref_size);
    match action_id {
        "vc_view_avatar" => {
            if id == 0 {
                return Some((default_avatar_url(0), crate::i18n::tr_view_icons_title_user_avatar()));
            }
            let user = crate::entity_cache::get_user(id);
            if let Some(hash) = user
                .as_ref()
                .and_then(|u| u.get("avatar").and_then(Value::as_str))
                .filter(|s| !s.is_empty())
            {
                let ext = pick_ext(hash, pref_format);
                Some((
                    format!("https://cdn.discordapp.com/avatars/{id}/{hash}.{ext}?size={size}"),
                    crate::i18n::tr_view_icons_title_user_avatar(),
                ))
            } else {
                Some((default_avatar_url(id), crate::i18n::tr_view_icons_title_user_avatar()))
            }
        }
        "vc_view_server_avatar" => {
            let gid = target.secondary_id.unwrap_or(0);
            let hash = crate::entity_cache::get_member_avatar(gid, id)?;
            let ext = pick_ext(&hash, pref_format);
            Some((
                format!(
                    "https://cdn.discordapp.com/guilds/{gid}/users/{id}/avatars/{hash}.{ext}?size={size}"
                ),
                crate::i18n::tr_view_icons_title_server_avatar(),
            ))
        }
        "vc_view_banner" => {
            let user = crate::entity_cache::get_user(id)?;
            let hash = user
                .get("banner")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())?;
            let ext = pick_ext(hash, pref_format);
            Some((
                format!("https://cdn.discordapp.com/banners/{id}/{hash}.{ext}?size={size}"),
                crate::i18n::tr_view_icons_title_user_banner(),
            ))
        }
        "vc_view_server_icon" => {
            let guild = crate::entity_cache::get_guild(id)?;
            let hash = guild
                .get("icon")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())?;
            let ext = pick_ext(hash, pref_format);
            Some((
                format!("https://cdn.discordapp.com/icons/{id}/{hash}.{ext}?size={size}"),
                crate::i18n::tr_view_icons_title_server_icon(),
            ))
        }
        "vc_view_server_banner" => {
            let guild = crate::entity_cache::get_guild(id)?;
            let hash = guild
                .get("banner")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())?;
            let ext = pick_ext(hash, pref_format);
            Some((
                format!("https://cdn.discordapp.com/banners/{id}/{hash}.{ext}?size={size}"),
                crate::i18n::tr_view_icons_title_server_banner(),
            ))
        }
        "vc_view_channel_icon" => {
            let ch = crate::entity_cache::get_channel(id)?;
            let hash = ch
                .get("icon")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())?;
            let ext = pick_ext(hash, pref_format);
            Some((
                format!("https://cdn.discordapp.com/channel-icons/{id}/{hash}.{ext}?size={size}"),
                crate::i18n::tr_view_icons_title_channel_icon(),
            ))
        }
        _ => None,
    }
}

fn open_icon_modal(
    action_id: &str,
    target: &ContextMenuTarget,
    pref_format: &str,
    pref_size: &str,
) {
    let id = target.id.unwrap_or(0);
    let Some((url, title)) = resolve_icon_url(action_id, target, pref_format, pref_size) else {
        open_modal(
            ModalDef {
                id: format!("{action_id}_{id}"),
                title: crate::i18n::tr_view_icons_image_unavailable().to_string(),
                content: crate::i18n::tr_view_icons_no_cached_hash().to_string(),
                actions: vec![ModalAction {
                    id: "close".to_string(),
                    label: crate::i18n::tr_common_close().to_string(),
                    variant: ModalActionVariant::Secondary,
                }],
                checkbox_label: None,
                tabs: Vec::new(),
            },
            None,
        );
        return;
    };

    let copy_url = url.clone();
    copy_to_clipboard(&url);
    open_modal(
        ModalDef {
            id: format!("{action_id}_{id}"),
            title: title.to_string(),
            content: crate::i18n::tr_view_icons_url_copied(title, &url),
            actions: vec![
                ModalAction {
                    id: "copy".to_string(),
                    label: crate::i18n::tr_common_copy_link().to_string(),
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
        },
        Some(Arc::new(move |res| {
            if res.action_id.as_deref() == Some("copy") {
                copy_to_clipboard(&copy_url);
            }
        })),
    );
}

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
        let id = target.id.unwrap_or(0);
        match target.kind {
            ContextMenuKind::User => {
                let mut items = vec![ContextMenuItem {
                    id: "vc_view_avatar",
                    label: crate::i18n::tr_ctx_view_avatar().to_string(),
                    danger: false,
                    on_click: {
                        let t = target.clone();
                        Arc::new(move |_| open_icon_modal("vc_view_avatar", &t, "webp", "1024"))
                    },
                }];
                if let Some(gid) = target.secondary_id {
                    if crate::entity_cache::get_member_avatar(gid, id).is_some() {
                        let t = target.clone();
                        items.push(ContextMenuItem {
                            id: "vc_view_server_avatar",
                            label: crate::i18n::tr_ctx_view_server_avatar().to_string(),
                            danger: false,
                            on_click: Arc::new(move |_| {
                                open_icon_modal("vc_view_server_avatar", &t, "webp", "1024")
                            }),
                        });
                    }
                }
                if crate::entity_cache::get_user(id)
                    .and_then(|u| u.get("banner").and_then(Value::as_str).map(|s| !s.is_empty()))
                    .unwrap_or(false)
                {
                    let t = target.clone();
                    items.push(ContextMenuItem {
                        id: "vc_view_banner",
                        label: crate::i18n::tr_ctx_view_banner().to_string(),
                        danger: false,
                        on_click: Arc::new(move |_| {
                            open_icon_modal("vc_view_banner", &t, "webp", "1024")
                        }),
                    });
                }
                items
            }
            ContextMenuKind::Guild => {
                let mut items = Vec::new();
                let guild = crate::entity_cache::get_guild(id);
                let has_icon = guild
                    .as_ref()
                    .and_then(|g| g.get("icon").and_then(Value::as_str))
                    .is_some_and(|s| !s.is_empty());
                let has_banner = guild
                    .as_ref()
                    .and_then(|g| g.get("banner").and_then(Value::as_str))
                    .is_some_and(|s| !s.is_empty());
                if has_icon || guild.is_none() {
                    let t = target.clone();
                    items.push(ContextMenuItem {
                        id: "vc_view_server_icon",
                        label: crate::i18n::tr_ctx_view_server_icon().to_string(),
                        danger: false,
                        on_click: Arc::new(move |_| {
                            open_icon_modal("vc_view_server_icon", &t, "webp", "1024")
                        }),
                    });
                }
                if has_banner {
                    let t = target.clone();
                    items.push(ContextMenuItem {
                        id: "vc_view_server_banner",
                        label: crate::i18n::tr_ctx_view_server_banner().to_string(),
                        danger: false,
                        on_click: Arc::new(move |_| {
                            open_icon_modal("vc_view_server_banner", &t, "webp", "1024")
                        }),
                    });
                }
                items
            }
            ContextMenuKind::Channel => {
                let has_icon = crate::entity_cache::get_channel(id)
                    .and_then(|c| c.get("icon").and_then(Value::as_str).map(|s| !s.is_empty()))
                    .unwrap_or(false);
                if has_icon {
                    let t = target.clone();
                    vec![ContextMenuItem {
                        id: "vc_view_channel_icon",
                        label: crate::i18n::tr_ctx_view_channel_icon().to_string(),
                        danger: false,
                        on_click: Arc::new(move |_| {
                            open_icon_modal("vc_view_channel_icon", &t, "webp", "1024")
                        }),
                    }]
                } else {
                    Vec::new()
                }
            }
            _ => Vec::new(),
        }
    }

    fn on_context_menu_action(
        &self,
        host: &mut dyn Host,
        action_id: &str,
        target: &ContextMenuTarget,
    ) -> bool {
        if !matches!(
            action_id,
            "vc_view_avatar"
                | "vc_view_server_avatar"
                | "vc_view_banner"
                | "vc_view_server_icon"
                | "vc_view_server_banner"
                | "vc_view_channel_icon"
        ) {
            return false;
        }
        let fmt = host.get_str("format", "webp");
        let size = host.get_str("imgSize", "1024");
        open_icon_modal(action_id, target, &fmt, &size);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resolves_real_avatar_hash_with_format_and_size() {
        crate::entity_cache::seed_for_test(
            "MESSAGE_CREATE",
            &json!({
                "id": "9001",
                "channel_id": "8001",
                "guild_id": "7001",
                "author": { "id": "12345", "username": "alice", "avatar": "a_deadbeef" },
                "member": { "avatar": "srvhash" }
            }),
        );
        let t = ContextMenuTarget {
            kind: ContextMenuKind::User,
            id: Some(12345),
            secondary_id: Some(7001),
        };
        let (url, _) = resolve_icon_url("vc_view_avatar", &t, "png", "2048").unwrap();
        assert_eq!(
            url,
            "https://cdn.discordapp.com/avatars/12345/a_deadbeef.webp?size=2048"
        );
        let (srv_url, _) = resolve_icon_url("vc_view_server_avatar", &t, "png", "512").unwrap();
        assert_eq!(
            srv_url,
            "https://cdn.discordapp.com/guilds/7001/users/12345/avatars/srvhash.png?size=512"
        );
    }

    #[test]
    fn resolves_default_avatar_when_user_has_no_hash() {
        let t = ContextMenuTarget {
            kind: ContextMenuKind::User,
            id: Some(999999999999),
            secondary_id: None,
        };
        let (url, _) = resolve_icon_url("vc_view_avatar", &t, "webp", "1024").unwrap();
        assert!(url.starts_with("https://cdn.discordapp.com/embed/avatars/"));
    }
}
