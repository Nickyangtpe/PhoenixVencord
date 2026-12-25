//! FakeNitro — converts custom emoji syntax (`<:name:id>` / `<a:name:id>`) in outgoing
//! messages into CDN links (with `hyperLinkText` template support) and unlocks client-side
//! Nitro UI themes (`premium_type: 2`) on `READY`.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/fakeNitro/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "enableEmojiBypass",
        description: "Allow sending fake emojis as CDN links",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "emojiSize",
        description: "Emoji image size in pixels (e.g. 48)",
        default: SettingValue::Integer(48),
    },
    SettingDef {
        key: "enableStickerBypass",
        description: "Allow sending fake stickers as CDN links",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "stickerSize",
        description: "Sticker image size in pixels (e.g. 160)",
        default: SettingValue::Integer(160),
    },
    SettingDef {
        key: "transformEmojis",
        description: "Convert <:name:id> and <a:name:id> in outgoing messages into CDN emoji links",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "transformCompoundSentence",
        description: "Transform emojis/stickers even inside compound sentences",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "useHyperLinks",
        description: "Format fake emojis as markdown hyperlinks [name](url)",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "hyperLinkText",
        description: "Hyperlink label template ({{NAME}} = emoji name)",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "unlockClientThemes",
        description: "Set user.premium_type = 2 on READY to unlock client-side Nitro themes",
        default: SettingValue::Bool(true),
    },
];

static META: PluginMeta = PluginMeta {
    id: "fakeNitro",
    name: "FakeNitro",
    description: "Send custom emojis as CDN links and unlock client-side Nitro themes",
    vencord_source: "../Vencord/src/plugins/fakeNitro/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct FakeNitro;

fn rewrite_custom_emojis(
    input: &str,
    size: i64,
    use_hyperlinks: bool,
    hyperlink_tpl: &str,
) -> Option<String> {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    let mut changed = false;

    while let Some(start) = rest.find('<') {
        if rest[..start].ends_with('\\') {
            out.push_str(&rest[..start + 1]);
            rest = &rest[start + 1..];
            continue;
        }
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        let Some(end) = after.find('>') else {
            out.push_str(after);
            rest = "";
            break;
        };
        let token = &after[1..end];
        if let Some(url_md) = parse_emoji_token(token, size, use_hyperlinks, hyperlink_tpl) {
            out.push_str(&url_md);
            changed = true;
            rest = &after[end + 1..];
        } else {
            out.push('<');
            rest = &after[1..];
        }
    }
    out.push_str(rest);

    if changed {
        Some(out)
    } else {
        None
    }
}

fn parse_emoji_token(
    token: &str,
    size: i64,
    use_hyperlinks: bool,
    hyperlink_tpl: &str,
) -> Option<String> {
    let (animated, body) = if let Some(b) = token.strip_prefix("a:") {
        (true, b)
    } else if let Some(b) = token.strip_prefix(':') {
        (false, b)
    } else {
        return None;
    };

    let (name, id) = body.split_once(':')?;
    if name.is_empty()
        || id.is_empty()
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        || !id.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let ext = if animated { "gif" } else { "webp" };
    let url = format!("https://cdn.discordapp.com/emojis/{id}.{ext}?size={size}&name={name}&lossless=true");
    if use_hyperlinks {
        let label = if hyperlink_tpl.trim().is_empty() {
            name.to_string()
        } else {
            hyperlink_tpl.replace("{{NAME}}", name)
        };
        Some(format!("[{label}]({url})"))
    } else {
        Some(url)
    }
}

fn is_compound_sentence(input: &str) -> bool {
    let mut rest = input;
    let mut has_non_ws_outside = false;
    while let Some(start) = rest.find('<') {
        if !rest[..start].trim().is_empty() {
            has_non_ws_outside = true;
            break;
        }
        let after = &rest[start..];
        let Some(end) = after.find('>') else {
            has_non_ws_outside = true;
            break;
        };
        let token = &after[1..end];
        let is_emoji = (token.starts_with("a:") || token.starts_with(':'))
            && token.trim_start_matches('a').trim_start_matches(':').contains(':');
        if !is_emoji {
            has_non_ws_outside = true;
            break;
        }
        rest = &after[end + 1..];
    }
    has_non_ws_outside || !rest.trim().is_empty()
}

fn sticker_cdn_url(id: &str, format_type: u64, size: i64) -> String {
    match format_type {
        2 => format!("https://media.discordapp.net/stickers/{id}.png?size={size}&passthrough=true"),
        4 => format!("https://media.discordapp.net/stickers/{id}.gif?size={size}"),
        _ => format!("https://media.discordapp.net/stickers/{id}.webp?size={size}&quality=lossless"),
    }
}

fn rewrite_fake_stickers(
    map: &mut serde_json::Map<String, Value>,
    sticker_size: i64,
    use_hyperlinks: bool,
    hyperlink_tpl: &str,
) -> bool {
    let Some(ids) = map.get("sticker_ids").and_then(Value::as_array).cloned() else {
        return false;
    };
    if ids.is_empty() {
        return false;
    }
    let mut links = Vec::new();
    for id_val in &ids {
        let Some(sid) = id_val.as_str().filter(|s| !s.is_empty()) else {
            continue;
        };
        let url = sticker_cdn_url(sid, 1, sticker_size);
        if use_hyperlinks {
            let label = if hyperlink_tpl.trim().is_empty() {
                "sticker".to_string()
            } else {
                hyperlink_tpl.replace("{{NAME}}", "sticker")
            };
            links.push(format!("[{label}]({url})"));
        } else {
            links.push(url);
        }
    }
    if links.is_empty() {
        return false;
    }
    map.remove("sticker_ids");
    let existing = map
        .get("content")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim_end();
    let new_content = if existing.is_empty() {
        links.join(" ")
    } else {
        format!("{existing} {}", links.join(" "))
    };
    map.insert("content".to_string(), Value::String(new_content));
    true
}

impl Plugin for FakeNitro {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_range(&self, key: &str) -> Option<(i64, i64, i64)> {
        match key {
            "emojiSize" | "stickerSize" => Some((16, 1024, 16)),
            _ => None,
        }
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest { method: HttpMethod::Post, route }
                if route_matches("/channels/*/messages", route)
        ) || matches!(
            kind,
            EventKind::RestRequest { method: HttpMethod::Patch, route }
                if route_matches("/channels/*/messages/*", route)
        ) || matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY"
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        match event {
            Event::RestRequest { body, .. } => {
                let Some(Value::Object(map)) = body.as_mut() else {
                    return Verdict::Pass;
                };
                let hyperlinks = host.get_bool("useHyperLinks", true);
                let tpl = host.get_str("hyperLinkText", "");
                let compound = host.get_bool("transformCompoundSentence", false);
                let mut changed = false;

                if host.get_bool("enableStickerBypass", true) {
                    let has_text = map
                        .get("content")
                        .and_then(Value::as_str)
                        .is_some_and(|s| !s.trim().is_empty());
                    if compound || !has_text {
                        let ssize = host.get_i64("stickerSize", 160).clamp(16, 1024);
                        if rewrite_fake_stickers(map, ssize, hyperlinks, &tpl) {
                            changed = true;
                        }
                    }
                }

                if host.get_bool("enableEmojiBypass", true) && host.get_bool("transformEmojis", true)
                {
                    if let Some(content) = map.get("content").and_then(Value::as_str) {
                        if compound || !is_compound_sentence(content) {
                            let size = host.get_i64("emojiSize", 48).clamp(16, 1024);
                            if let Some(rewritten) =
                                rewrite_custom_emojis(content, size, hyperlinks, &tpl)
                            {
                                map.insert("content".to_string(), Value::String(rewritten));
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
            Event::GatewayDispatch {
                event_name: "READY",
                d,
            } => {
                if !host.get_bool("unlockClientThemes", true) {
                    return Verdict::Pass;
                }
                let Some(user) = d.get_mut("user").and_then(Value::as_object_mut) else {
                    return Verdict::Pass;
                };
                if user.get("premium_type").and_then(Value::as_u64) == Some(2) {
                    return Verdict::Pass;
                }
                user.insert("premium_type".to_string(), Value::from(2));
                host.log("info", "fakeNitro: unlocked client-side premium_type=2 on READY");
                Verdict::Changed
            }
            _ => Verdict::Pass,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn rewrites_custom_emojis_in_outgoing_message() {
        let mut cfg = Config::default();
        cfg.set_enabled("fakeNitro", true);
        cfg.set_setting(
            "fakeNitro",
            "transformCompoundSentence",
            SettingValue::Bool(true),
        );
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(FakeNitro)]);

        let mut body = Some(json!({ "content": "hi <a:dance:123456> and <:ok:789> \\<:esc:111>" }));
        let out = chain.run_rest_request(
            &mut host,
            HttpMethod::Post,
            "/channels/1/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(
            body.unwrap()["content"],
            "hi [dance](https://cdn.discordapp.com/emojis/123456.gif?size=48&name=dance&lossless=true) and [ok](https://cdn.discordapp.com/emojis/789.webp?size=48&name=ok&lossless=true) \\<:esc:111>"
        );
    }

    #[test]
    fn sticker_bypass_and_compound_sentence_settings() {
        let mut cfg = Config::default();
        cfg.set_enabled("fakeNitro", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(FakeNitro)]);

        // Compound sentence with text + emoji is left untouched by default (transformCompoundSentence=false)
        let mut compound = Some(json!({ "content": "hello <:ok:789>" }));
        assert_eq!(
            chain.run_rest_request(&mut host, HttpMethod::Post, "/channels/1/messages", None, &mut compound),
            ChainOutcome::Pass
        );

        // Standalone sticker_ids is converted into CDN link
        let mut sticker = Some(json!({ "content": "", "sticker_ids": ["999888"] }));
        let out = chain.run_rest_request(&mut host, HttpMethod::Post, "/channels/1/messages", None, &mut sticker);
        assert_eq!(out, ChainOutcome::Changed);
        let body = sticker.unwrap();
        assert!(body.get("sticker_ids").is_none());
        assert!(body["content"].as_str().unwrap().contains("stickers/999888.webp?size=160"));
    }

    #[test]
    fn unlocks_premium_type_on_ready() {
        let mut cfg = Config::default();
        cfg.set_enabled("fakeNitro", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(FakeNitro)]);

        let mut d = json!({ "user": { "id": "1", "premium_type": 0 } });
        let out = chain.run_dispatch(&mut host, "READY", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["user"]["premium_type"], 2);
    }
}
