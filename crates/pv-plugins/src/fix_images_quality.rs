//! FixImagesQuality — rewrites `media.discordapp.net` attachment/embed URLs in incoming
//! `MESSAGE_CREATE` / `MESSAGE_UPDATE` dispatches to `cdn.discordapp.com` without
//! downscaling query parameters (`width`, `height`, `format=webp`).
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/fixImagesQuality/index.tsx` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "originalImagesInChat",
        description: "Also load the original image in chat (default false in Vencord)",
        default: SettingValue::Bool(false),
    },
];

static META: PluginMeta = PluginMeta {
    id: "fixImagesQuality",
    name: "FixImagesQuality",
    description: "Load images at their original resolution instead of downscaled WebP proxies",
    vencord_source: "../Vencord/src/plugins/fixImagesQuality/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct FixImagesQuality;

const MAX_CHAT_PIXELS: f64 = 2000.0 * 1200.0;

pub fn rewrite_media_url_with_mode(
    url: &str,
    original_in_chat: bool,
    width: Option<u64>,
    height: Option<u64>,
) -> Option<String> {
    if !url.contains("media.discordapp.net/attachments/") {
        return None;
    }
    if original_in_chat {
        let replaced = url.replace("media.discordapp.net/", "cdn.discordapp.com/");
        if let Some((base, query)) = replaced.split_once('?') {
            let kept: Vec<&str> = query
                .split('&')
                .filter(|kv| {
                    let k = kv.split('=').next().unwrap_or("");
                    !matches!(k, "format" | "width" | "height" | "quality")
                })
                .collect();
            return if kept.is_empty() {
                Some(base.to_string())
            } else {
                Some(format!("{base}?{}", kept.join("&")))
            };
        }
        return Some(replaced);
    }

    // Default (`originalImagesInChat == false`): keep `media.discordapp.net` with `format=webp`
    // and strip downscaling `width`/`height` up to 2000x1200 px (or clamp to 2000x1200 px).
    let (base, query_opt) = match url.split_once('?') {
        Some((b, q)) => (b, Some(q)),
        None => (url, None),
    };
    let mut kept: Vec<String> = Vec::new();
    let mut q_width: Option<u64> = None;
    let mut q_height: Option<u64> = None;
    let mut has_format = false;
    if let Some(query) = query_opt {
        for kv in query.split('&') {
            if kv.is_empty() {
                continue;
            }
            let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
            match k {
                "width" => {
                    q_width = v.parse::<u64>().ok();
                }
                "height" => {
                    q_height = v.parse::<u64>().ok();
                }
                "format" => {
                    has_format = true;
                    kept.push(kv.to_string());
                }
                _ => kept.push(kv.to_string()),
            }
        }
    }
    let w = width.or(q_width);
    let h = height.or(q_height);
    if !has_format && (w.is_some() || h.is_some() || q_width.is_some() || q_height.is_some()) {
        kept.push("format=webp".to_string());
    }
    if let (Some(w), Some(h)) = (w, h) {
        let pixels = (w as f64) * (h as f64);
        if pixels > MAX_CHAT_PIXELS {
            let scale = (pixels / MAX_CHAT_PIXELS).sqrt();
            let sw = ((w as f64) / scale).round().max(1.0) as u64;
            let sh = ((h as f64) / scale).round().max(1.0) as u64;
            kept.push(format!("width={sw}"));
            kept.push(format!("height={sh}"));
        }
    }
    let next = if kept.is_empty() {
        base.to_string()
    } else {
        format!("{base}?{}", kept.join("&"))
    };
    if next != url {
        Some(next)
    } else {
        None
    }
}

pub fn rewrite_media_url(url: &str) -> Option<String> {
    rewrite_media_url_with_mode(url, true, None, None)
}

fn rewrite_url_field(
    obj: &mut serde_json::Map<String, Value>,
    key: &str,
    original_in_chat: bool,
    width: Option<u64>,
    height: Option<u64>,
) -> bool {
    let Some(cur) = obj.get(key).and_then(Value::as_str) else {
        return false;
    };
    let Some(next) = rewrite_media_url_with_mode(cur, original_in_chat, width, height) else {
        return false;
    };
    obj.insert(key.to_string(), Value::String(next));
    true
}

fn rewrite_message_images(msg: &mut Value, original_in_chat: bool) -> bool {
    let mut changed = false;
    if let Some(atts) = msg.get_mut("attachments").and_then(Value::as_array_mut) {
        for att in atts {
            if let Some(obj) = att.as_object_mut() {
                let w = obj.get("width").and_then(Value::as_u64);
                let h = obj.get("height").and_then(Value::as_u64);
                if rewrite_url_field(obj, "proxy_url", original_in_chat, w, h) {
                    changed = true;
                }
                if rewrite_url_field(obj, "url", original_in_chat, w, h) {
                    changed = true;
                }
            }
        }
    }
    if let Some(embeds) = msg.get_mut("embeds").and_then(Value::as_array_mut) {
        for emb in embeds {
            if let Some(obj) = emb.as_object_mut() {
                for field in ["image", "thumbnail"] {
                    if let Some(sub) = obj.get_mut(field).and_then(Value::as_object_mut) {
                        let w = sub.get("width").and_then(Value::as_u64);
                        let h = sub.get("height").and_then(Value::as_u64);
                        if rewrite_url_field(sub, "proxy_url", original_in_chat, w, h) {
                            changed = true;
                        }
                        if rewrite_url_field(sub, "url", original_in_chat, w, h) {
                            changed = true;
                        }
                    }
                }
            }
        }
    }
    changed
}

impl Plugin for FixImagesQuality {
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
                method: pv_core::HttpMethod::Get,
                route,
                ..
            } if pv_core::route_matches("/channels/*/messages", route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let original_in_chat = host.get_bool("originalImagesInChat", false);
        let changed = match event {
            Event::GatewayDispatch { d, .. } => rewrite_message_images(d, original_in_chat),
            Event::RestResponse {
                body: Some(body), ..
            } => {
                if let Some(arr) = body.as_array_mut() {
                    let mut any = false;
                    for m in arr {
                        if rewrite_message_images(m, original_in_chat) {
                            any = true;
                        }
                    }
                    any
                } else {
                    rewrite_message_images(body, original_in_chat)
                }
            }
            _ => false,
        };
        if changed {
            Verdict::Changed
        } else {
            Verdict::Pass
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn rewrites_media_proxy_urls_preserving_signed_tokens() {
        let mut cfg = Config::default();
        cfg.set_enabled("fixImagesQuality", true);
        cfg.set_setting(
            "fixImagesQuality",
            "originalImagesInChat",
            SettingValue::Bool(true),
        );
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(FixImagesQuality)]);

        let mut d = json!({
            "attachments": [{
                "proxy_url": "https://media.discordapp.net/attachments/1/2/pic.png?ex=abc&is=def&hm=ghi&format=webp&width=400&height=300"
            }],
            "embeds": [{
                "image": {
                    "proxy_url": "https://media.discordapp.net/attachments/1/2/emb.png?format=webp&width=200"
                }
            }]
        });
        let out = chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(
            d["attachments"][0]["proxy_url"],
            "https://cdn.discordapp.com/attachments/1/2/pic.png?ex=abc&is=def&hm=ghi"
        );
        assert_eq!(
            d["embeds"][0]["image"]["proxy_url"],
            "https://cdn.discordapp.com/attachments/1/2/emb.png"
        );
    }

    #[test]
    fn default_mode_caps_chat_images_at_2000x1200_instead_of_no_op() {
        let mut cfg = Config::default();
        cfg.set_enabled("fixImagesQuality", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(FixImagesQuality)]);

        let mut d = json!({
            "attachments": [
                {
                    "width": 1200,
                    "height": 800,
                    "proxy_url": "https://media.discordapp.net/attachments/1/2/small.png?ex=abc&format=webp&width=400&height=267"
                },
                {
                    "width": 4000,
                    "height": 2400,
                    "proxy_url": "https://media.discordapp.net/attachments/1/2/huge.png?ex=abc&width=400&height=240"
                }
            ]
        });
        let out = chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(
            d["attachments"][0]["proxy_url"],
            "https://media.discordapp.net/attachments/1/2/small.png?ex=abc&format=webp"
        );
        assert_eq!(
            d["attachments"][1]["proxy_url"],
            "https://media.discordapp.net/attachments/1/2/huge.png?ex=abc&format=webp&width=2000&height=1200"
        );
    }
}
