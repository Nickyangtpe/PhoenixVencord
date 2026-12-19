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

pub fn rewrite_media_url(url: &str) -> Option<String> {
    if !url.contains("media.discordapp.net/attachments/") {
        return None;
    }
    let replaced = url.replace("media.discordapp.net/", "cdn.discordapp.com/");
    if let Some((base, query)) = replaced.split_once('?') {
        let kept: Vec<&str> = query
            .split('&')
            .filter(|kv| {
                let k = kv.split('=').next().unwrap_or("");
                !matches!(k, "format" | "width" | "height" | "quality")
            })
            .collect();
        if kept.is_empty() {
            Some(base.to_string())
        } else {
            Some(format!("{base}?{}", kept.join("&")))
        }
    } else {
        Some(replaced)
    }
}

fn rewrite_url_field(obj: &mut serde_json::Map<String, Value>, key: &str) -> bool {
    let Some(cur) = obj.get(key).and_then(Value::as_str) else {
        return false;
    };
    let Some(next) = rewrite_media_url(cur) else {
        return false;
    };
    obj.insert(key.to_string(), Value::String(next));
    true
}

fn rewrite_message_images(msg: &mut Value) -> bool {
    let mut changed = false;
    if let Some(atts) = msg.get_mut("attachments").and_then(Value::as_array_mut) {
        for att in atts {
            if let Some(obj) = att.as_object_mut() {
                if rewrite_url_field(obj, "proxy_url") {
                    changed = true;
                }
                if rewrite_url_field(obj, "url") {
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
                        if rewrite_url_field(sub, "proxy_url") {
                            changed = true;
                        }
                        if rewrite_url_field(sub, "url") {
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
        if !host.get_bool("originalImagesInChat", false) {
            return Verdict::Pass;
        }
        let changed = match event {
            Event::GatewayDispatch { d, .. } => rewrite_message_images(d),
            Event::RestResponse {
                body: Some(body), ..
            } => {
                if let Some(arr) = body.as_array_mut() {
                    let mut any = false;
                    for m in arr {
                        if rewrite_message_images(m) {
                            any = true;
                        }
                    }
                    any
                } else {
                    rewrite_message_images(body)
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
}
