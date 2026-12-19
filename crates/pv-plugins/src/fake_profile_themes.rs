//! FakeProfileThemes — decodes `[#primary,#accent]` encoded with Unicode Tag characters
//! (`U+E0000..U+E007F`) in `USER_PROFILE_UPDATE` bios and applies `theme_colors` so Phoenix
//! renders custom 2-color profile themes without Nitro.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/fakeProfileThemes/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord also adds a UI color picker in User Profile settings.
//! - Here we decode incoming `bio` tag sequences into `user_profile.theme_colors` and strip
//!   the invisible tag characters from `bio`.

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::{json, Value};

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "nitroFirst",
    description: "Prefer real Nitro theme_colors if already present",
    default: SettingValue::Bool(true),
}];

static META: PluginMeta = PluginMeta {
    id: "fakeProfileThemes",
    name: "FakeProfileThemes",
    description: "Decode [#primary,#accent] profile themes encoded in user bios",
    vencord_source: "../Vencord/src/plugins/fakeProfileThemes/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct FakeProfileThemes;

pub fn decode_profile_theme(bio: &str) -> Option<(String, [u32; 2])> {
    let mut ascii = String::new();
    let mut stripped = String::with_capacity(bio.len());
    for ch in bio.chars() {
        let cp = ch as u32;
        if (0xE0000..=0xE007F).contains(&cp) {
            if cp >= 0xE0020 {
                if let Some(c) = char::from_u32(cp - 0xE0000) {
                    ascii.push(c);
                }
            }
        } else {
            stripped.push(ch);
        }
    }
    let start = ascii.find("[#")?;
    let end = ascii[start..].find(']')? + start;
    let inner = &ascii[start + 1..end];
    let (p_str, a_str) = inner.split_once(',')?;
    let p = u32::from_str_radix(p_str.trim().trim_start_matches('#'), 16).ok()?;
    let a = u32::from_str_radix(a_str.trim().trim_start_matches('#'), 16).ok()?;
    Some((stripped.trim_end().to_string(), [p, a]))
}

impl Plugin for FakeProfileThemes {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "USER_PROFILE_UPDATE"
            }
        ) || matches!(
            kind,
            EventKind::RestResponse {
                method: pv_core::HttpMethod::Get,
                route,
                ..
            } if pv_core::route_matches("/users/*/profile", route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let root = match event {
            Event::GatewayDispatch {
                event_name: "USER_PROFILE_UPDATE",
                d,
            } => d,
            Event::RestResponse {
                body: Some(body), ..
            } => body,
            _ => return Verdict::Pass,
        };
        let nitro_first = host.get_bool("nitroFirst", true);
        let Some(profile) = root.get_mut("user_profile").and_then(Value::as_object_mut) else {
            return Verdict::Pass;
        };
        if nitro_first && profile.get("theme_colors").is_some_and(|v| !v.is_null()) {
            return Verdict::Pass;
        }
        let Some(bio) = profile.get("bio").and_then(Value::as_str) else {
            return Verdict::Pass;
        };
        let Some((clean_bio, colors)) = decode_profile_theme(bio) else {
            return Verdict::Pass;
        };
        profile.insert("bio".to_string(), Value::String(clean_bio));
        profile.insert("theme_colors".to_string(), json!(colors));
        Verdict::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    fn encode_tags(s: &str) -> String {
        s.chars()
            .filter_map(|c| char::from_u32(c as u32 + 0xE0000))
            .collect()
    }

    #[test]
    fn decodes_tag_encoded_theme_colors_in_user_profile_update() {
        let mut cfg = Config::default();
        cfg.set_enabled("fakeProfileThemes", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(FakeProfileThemes)]);

        let bio = format!("Hello {}", encode_tags("[#112233,#445566]"));
        let mut d = json!({
            "user_profile": { "bio": bio }
        });
        let out = chain.run_dispatch(&mut host, "USER_PROFILE_UPDATE", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["user_profile"]["bio"], "Hello");
        assert_eq!(d["user_profile"]["theme_colors"], json!([0x112233, 0x445566]));
    }
}
