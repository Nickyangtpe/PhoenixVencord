//! FixImagesQuality — rewrites `media.discordapp.net` attachment/embed URLs in incoming
//! `MESSAGE_CREATE` / `MESSAGE_UPDATE` dispatches to `cdn.discordapp.com` without
//! downscaling query parameters (`width`, `height`, `format=webp`).
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/fixImagesQuality/index.tsx` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "originalImagesInChat",
    description: "Rewrite media.discordapp.net URLs to full-resolution cdn.discordapp.com",
    default: SettingValue::Bool(true),
}];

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
    let base = replaced.split('?').next().unwrap_or(&replaced);
    Some(base.to_string())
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
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch { d, .. } = event else {
            return Verdict::Pass;
        };
        if !host.get_bool("originalImagesInChat", true) {
            return Verdict::Pass;
        }
        let mut changed = false;
        if let Some(atts) = d.get_mut("attachments").and_then(Value::as_array_mut) {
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
    fn rewrites_media_proxy_urls_to_original_cdn() {
        let mut cfg = Config::default();
        cfg.set_enabled("fixImagesQuality", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(FixImagesQuality)]);

        let mut d = json!({
            "attachments": [{
                "proxy_url": "https://media.discordapp.net/attachments/1/2/pic.png?format=webp&width=400"
            }]
        });
        let out = chain.run_dispatch(&mut host, "MESSAGE_CREATE", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(
            d["attachments"][0]["proxy_url"],
            "https://cdn.discordapp.com/attachments/1/2/pic.png"
        );
    }
}
