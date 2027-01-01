//! ReverseImageSearch — adds reverse image search actions (Google Lens, SauceNAO,
//! Yandex, TinEye, Bing, IQDB, ImgOps) to the message context menu for messages
//! with image attachments or embeds.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/reverseImageSearch/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    open_external_url, ContextMenuItem, ContextMenuKind, ContextMenuTarget, Event, EventKind, Host,
    NotificationKind, Plugin, PluginMeta, SettingDef, SettingValue, Verdict,
};
use serde_json::Value;
use std::sync::Arc;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "engine",
    description: "Reverse image search engine",
    default: SettingValue::String(String::new()),
}];

static META: PluginMeta = PluginMeta {
    id: "reverseImageSearch",
    name: "ReverseImageSearch",
    description: "Adds ImageSearch to image context menus",
    vencord_source: "../Vencord/src/plugins/reverseImageSearch/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct ReverseImageSearch;

fn engine_prefix(engine: &str) -> (&'static str, &'static str) {
    match engine.trim().to_ascii_lowercase().as_str() {
        "saucenao" => ("SauceNAO", "https://saucenao.com/search.php?url="),
        "yandex" => ("Yandex", "https://yandex.com/images/search?rpt=imageview&url="),
        "tineye" => ("TinEye", "https://www.tineye.com/search?url="),
        "bing" => (
            "Bing",
            "https://www.bing.com/images/search?view=detailv2&iss=sbi&q=imgurl:",
        ),
        "iqdb" => ("IQDB", "https://iqdb.org/?url="),
        "imgops" => ("ImgOps", "https://imgops.com/start?url="),
        _ => ("Google Lens", "https://lens.google.com/uploadbyurl?url="),
    }
}

fn percent_encode_url(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() * 2);
    for &b in raw.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(
                char::from_digit((b >> 4) as u32, 16)
                    .unwrap_or('0')
                    .to_ascii_uppercase(),
            );
            out.push(
                char::from_digit((b & 0x0F) as u32, 16)
                    .unwrap_or('0')
                    .to_ascii_uppercase(),
            );
        }
    }
    out
}

fn has_image_extension(url: &str) -> bool {
    let path = url.split('?').next().unwrap_or(url).to_ascii_lowercase();
    [
        ".png", ".jpg", ".jpeg", ".gif", ".webp", ".avif", ".bmp", ".jfif",
    ]
    .iter()
    .any(|ext| path.ends_with(ext))
}

pub fn first_image_url_in_message(msg: &Value) -> Option<String> {
    if let Some(atts) = msg.get("attachments").and_then(Value::as_array) {
        for att in atts {
            let url = att
                .get("url")
                .and_then(Value::as_str)
                .filter(|s| s.starts_with("http"));
            let proxy_url = att
                .get("proxy_url")
                .and_then(Value::as_str)
                .filter(|s| s.starts_with("http"));
            let filename = att.get("filename").and_then(Value::as_str);
            let ext_is_img = url
                .or(proxy_url)
                .is_some_and(has_image_extension)
                || filename.is_some_and(has_image_extension);
            let is_img = match att
                .get("content_type")
                .and_then(Value::as_str)
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty())
            {
                Some(ct) if ct.starts_with("image/") => true,
                Some(ct) if ct.starts_with("video/") || ct.starts_with("audio/") => false,
                Some(_) => ext_is_img,
                None => ext_is_img,
            };
            if !is_img {
                continue;
            }
            if let Some(u) = url.filter(|u| has_image_extension(u)).or(url).or(proxy_url) {
                return Some(u.to_string());
            }
        }
    }
    if let Some(embeds) = msg.get("embeds").and_then(Value::as_array) {
        for emb in embeds {
            let is_video = emb.get("type").and_then(Value::as_str) == Some("video");
            let candidates: &[&str] = if is_video {
                &["/image/url", "/image/proxy_url"]
            } else {
                &[
                    "/image/url",
                    "/image/proxy_url",
                    "/thumbnail/url",
                    "/thumbnail/proxy_url",
                ]
            };
            for ptr in candidates {
                if let Some(u) = emb
                    .pointer(ptr)
                    .and_then(Value::as_str)
                    .filter(|s| s.starts_with("http"))
                {
                    return Some(u.to_string());
                }
            }
        }
    }
    None
}

impl Plugin for ReverseImageSearch {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_choices(&self, key: &str) -> &'static [&'static str] {
        match key {
            "engine" => &[
                "google", "saucenao", "yandex", "tineye", "bing", "iqdb", "imgops",
            ],
            _ => &[],
        }
    }

    fn setting_choice_labels(&self, key: &str) -> &'static [&'static str] {
        match key {
            "engine" => &[
                "Google Lens",
                "SauceNAO",
                "Yandex",
                "TinEye",
                "Bing",
                "IQDB",
                "ImgOps",
            ],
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
        if target.kind != ContextMenuKind::Message {
            return Vec::new();
        }
        let Some(msg_id) = target.id.filter(|&id| id != 0) else {
            return Vec::new();
        };
        let Some(msg) = crate::entity_cache::get_message(msg_id) else {
            return Vec::new();
        };
        let Some(img_url) = first_image_url_in_message(&msg) else {
            return Vec::new();
        };
        vec![ContextMenuItem {
            id: "vc_search_image",
            label: crate::i18n::tr_ctx_search_image().to_string(),
            danger: false,
            on_click: Arc::new(move |_| {
                let (_, prefix) = engine_prefix("google");
                let _ = open_external_url(&format!("{prefix}{}", percent_encode_url(&img_url)));
            }),
        }]
    }

    fn on_context_menu_action(
        &self,
        host: &mut dyn Host,
        action_id: &str,
        target: &ContextMenuTarget,
    ) -> bool {
        if action_id != "vc_search_image" || target.kind != ContextMenuKind::Message {
            return false;
        }
        let Some(msg_id) = target.id.filter(|&id| id != 0) else {
            return false;
        };
        let Some(msg) = crate::entity_cache::get_message(msg_id) else {
            return false;
        };
        let Some(img_url) = first_image_url_in_message(&msg) else {
            return false;
        };
        let pref = host.get_str("engine", "google");
        let (name, prefix) = engine_prefix(&pref);
        let search_url = format!("{prefix}{}", percent_encode_url(&img_url));
        let opened = open_external_url(&search_url);
        if opened {
            host.notify(
                crate::i18n::plugin_name("reverseImageSearch", "ReverseImageSearch"),
                &crate::i18n::tr_reverse_img_opened(name),
                NotificationKind::Info,
            );
        } else {
            host.notify(
                crate::i18n::plugin_name("reverseImageSearch", "ReverseImageSearch"),
                &crate::i18n::tr_search_open_failed(name),
                NotificationKind::Warning,
            );
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn finds_image_url_from_attachment_or_embed() {
        let att_msg = json!({
            "attachments": [{"content_type": "image/png", "url": "https://cdn.discordapp.com/a.png"}]
        });
        assert_eq!(
            first_image_url_in_message(&att_msg).as_deref(),
            Some("https://cdn.discordapp.com/a.png")
        );

        let emb_msg = json!({
            "embeds": [{"thumbnail": {"url": "https://example.com/thumb.jpg"}}]
        });
        assert_eq!(
            first_image_url_in_message(&emb_msg).as_deref(),
            Some("https://example.com/thumb.jpg")
        );
    }

    #[test]
    fn ignores_video_attachments_and_video_embed_thumbnails() {
        let vid_msg = json!({
            "attachments": [{"content_type": "video/mp4", "width": 1280, "height": 720, "url": "https://cdn.discordapp.com/clip.mp4"}]
        });
        assert_eq!(first_image_url_in_message(&vid_msg), None);

        let vid_emb = json!({
            "embeds": [{"type": "video", "thumbnail": {"url": "https://example.com/poster.jpg"}}]
        });
        assert_eq!(first_image_url_in_message(&vid_emb), None);
    }

    #[test]
    fn handles_empty_content_type_and_filename_extension() {
        let empty_ct = json!({
            "attachments": [{"content_type": "", "url": "https://cdn.discordapp.com/attachments/1/2/pic.png?ex=1"}]
        });
        assert_eq!(
            first_image_url_in_message(&empty_ct).as_deref(),
            Some("https://cdn.discordapp.com/attachments/1/2/pic.png?ex=1")
        );

        let filename_only = json!({
            "attachments": [{"filename": "photo.JPG", "url": "https://cdn.discordapp.com/asset/123"}]
        });
        assert_eq!(
            first_image_url_in_message(&filename_only).as_deref(),
            Some("https://cdn.discordapp.com/asset/123")
        );

        let upper_ct = json!({
            "attachments": [{"content_type": "IMAGE/WEBP", "url": "https://cdn.discordapp.com/asset/456"}]
        });
        assert_eq!(
            first_image_url_in_message(&upper_ct).as_deref(),
            Some("https://cdn.discordapp.com/asset/456")
        );
    }

    #[test]
    fn builds_encoded_search_url() {
        let (_, prefix) = engine_prefix("saucenao");
        let url = format!("{prefix}{}", percent_encode_url("https://a.com/x y.png?a=1"));
        assert_eq!(
            url,
            "https://saucenao.com/search.php?url=https%3A%2F%2Fa.com%2Fx%20y.png%3Fa%3D1"
        );
    }
}
