//! NoServerEmojis — matches upstream Vencord's `NoServerEmojis` setting
//! (`shownEmojis`: `onlyUnicode`, `currentServer`, `all`).
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/noServerEmojis/index.ts` (GPL-3.0-or-later).
//!
//! Differences from upstream:
//! - On Discord Phoenix `2.0.102170`, `pv-loader`'s native `no_server_emojis_ui`
//!   hook intercepts `sub_14E89B36D` (RVA `0x0e89_b36d`) to filter custom server
//!   emojis at render/autocomplete time for both `onlyUnicode` and `currentServer`.
//! - When `shownEmojis = "onlyUnicode"`, this plugin also strips custom server
//!   emojis from `READY` / `GUILD_CREATE` / `GUILD_EMOJIS_UPDATE` dispatches as a
//!   network-layer fallback when the native UI hook is unavailable.

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "shownEmojis",
    description: "The types of emojis to show in the autocomplete menu.",
    default: SettingValue::String(String::new()),
}];

const CHOICES: &[&str] = &["onlyUnicode", "currentServer", "all"];
const CHOICE_LABELS: &[&str] = &[
    "Only unicode emojis",
    "Unicode emojis and server emojis from current server",
    "Unicode emojis and all server emojis (Discord default)",
];

static META: PluginMeta = PluginMeta {
    id: "noServerEmojis",
    name: "NoServerEmojis",
    description: "Do not show server emojis in the autocomplete menu.",
    vencord_source: "../Vencord/src/plugins/noServerEmojis/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct NoServerEmojis;

/// Mirrors upstream `shouldSkip(channel, emoji)` for custom guild emojis.
pub fn should_skip(shown_emojis: &str, emoji_type: u8, emoji_guild_id: Option<&str>, channel_guild_id: Option<&str>) -> bool {
    if emoji_type != 1 {
        return false;
    }
    match shown_emojis {
        "onlyUnicode" => true,
        "currentServer" => emoji_guild_id != channel_guild_id,
        _ => false,
    }
}

fn clear_emojis(obj: &mut serde_json::Map<String, Value>) -> bool {
    let Some(arr) = obj.get_mut("emojis").and_then(Value::as_array_mut) else {
        return false;
    };
    if arr.is_empty() {
        return false;
    }
    arr.clear();
    true
}

impl Plugin for NoServerEmojis {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_choices(&self, key: &str) -> &'static [&'static str] {
        match key {
            "shownEmojis" => CHOICES,
            _ => &[],
        }
    }

    fn setting_choice_labels(&self, key: &str) -> &'static [&'static str] {
        match key {
            "shownEmojis" => CHOICE_LABELS,
            _ => &[],
        }
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY" | "GUILD_CREATE" | "GUILD_EMOJIS_UPDATE"
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch { event_name, d } = event else {
            return Verdict::Pass;
        };
        let shown = host.get_str("shownEmojis", "onlyUnicode");
        let only_unicode = shown.is_empty() || shown.eq_ignore_ascii_case("onlyUnicode");
        if !only_unicode {
            return Verdict::Pass;
        }
        let changed = match event_name {
            "READY" => {
                let Some(guilds) = d.get_mut("guilds").and_then(Value::as_array_mut) else {
                    return Verdict::Pass;
                };
                let mut any = false;
                for g in guilds {
                    if let Some(obj) = g.as_object_mut() {
                        if clear_emojis(obj) {
                            any = true;
                        }
                    }
                }
                any
            }
            "GUILD_CREATE" | "GUILD_EMOJIS_UPDATE" => {
                d.as_object_mut().is_some_and(clear_emojis)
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
    fn clears_guild_emojis_on_dispatch_in_only_unicode_mode() {
        let mut cfg = Config::default();
        cfg.set_enabled("noServerEmojis", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoServerEmojis)]);

        let mut d = json!({ "emojis": [{ "id": "1", "name": "test" }] });
        let out = chain.run_dispatch(&mut host, "GUILD_EMOJIS_UPDATE", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["emojis"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn all_mode_preserves_guild_emojis() {
        let mut cfg = Config::default();
        cfg.set_enabled("noServerEmojis", true);
        cfg.set_setting(
            "noServerEmojis",
            "shownEmojis",
            SettingValue::String("all".into()),
        );
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoServerEmojis)]);

        let mut d = json!({ "emojis": [{ "id": "1", "name": "test" }] });
        let out = chain.run_dispatch(&mut host, "GUILD_EMOJIS_UPDATE", &mut d);
        assert_eq!(out, ChainOutcome::Pass);
        assert_eq!(d["emojis"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn should_skip_matches_upstream_semantics() {
        assert!(!should_skip("onlyUnicode", 0, Some("1"), Some("1")));
        assert!(should_skip("onlyUnicode", 1, Some("1"), Some("1")));
        assert!(!should_skip("currentServer", 1, Some("1"), Some("1")));
        assert!(should_skip("currentServer", 1, Some("2"), Some("1")));
        assert!(!should_skip("all", 1, Some("2"), Some("1")));
    }
}
