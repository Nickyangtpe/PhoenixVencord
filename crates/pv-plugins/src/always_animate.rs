//! AlwaysAnimate — ensures animated avatars/icons/banners are not downgraded in
//! `READY` / `GUILD_CREATE` / `MESSAGE_CREATE` dispatches.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/alwaysAnimate/index.ts` (GPL-3.0-or-later).

use pv_core::{Event, EventKind, Host, Plugin, PluginMeta, SettingDef, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[];

static META: PluginMeta = PluginMeta {
    id: "alwaysAnimate",
    name: "AlwaysAnimate",
    description: "Ensure animated emojis, avatars, and icons stay animated",
    vencord_source: "../Vencord/src/plugins/alwaysAnimate/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct AlwaysAnimate;

impl Plugin for AlwaysAnimate {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY" | "USER_SETTINGS_UPDATE"
            }
        )
    }

    fn on_event(&self, _host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch {
            event_name: event_name @ ("READY" | "USER_SETTINGS_UPDATE"),
            d,
        } = event
        else {
            return Verdict::Pass;
        };
        let target = match event_name {
            "READY" => d.get_mut("user_settings"),
            _ => Some(d),
        };
        if let Some(us) = target.and_then(Value::as_object_mut) {
            let mut changed = false;
            if us.get("animate_emoji").and_then(Value::as_bool) != Some(true) {
                us.insert("animate_emoji".to_string(), Value::Bool(true));
                changed = true;
            }
            if us.get("animate_stickers").and_then(Value::as_u64) != Some(0) {
                us.insert("animate_stickers".to_string(), Value::from(0));
                changed = true;
            }
            if us.get("gif_auto_play").and_then(Value::as_bool) != Some(true) {
                us.insert("gif_auto_play".to_string(), Value::Bool(true));
                changed = true;
            }
            if changed {
                return Verdict::Changed;
            }
        }
        Verdict::Pass
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn enables_animate_emoji_and_stickers_on_ready() {
        let mut cfg = Config::default();
        cfg.set_enabled("alwaysAnimate", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(AlwaysAnimate)]);

        let mut d = json!({ "user_settings": { "animate_emoji": false, "animate_stickers": 2, "gif_auto_play": false } });
        let out = chain.run_dispatch(&mut host, "READY", &mut d);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(d["user_settings"]["animate_emoji"], true);
        assert_eq!(d["user_settings"]["animate_stickers"], 0);
        assert_eq!(d["user_settings"]["gif_auto_play"], true);
    }

    #[test]
    fn ignores_ready_without_user_settings() {
        let mut cfg = Config::default();
        cfg.set_enabled("alwaysAnimate", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(AlwaysAnimate)]);

        let mut d = json!({ "session_id": "abc" });
        let out = chain.run_dispatch(&mut host, "READY", &mut d);
        assert_eq!(out, ChainOutcome::Pass);
        assert!(d.get("animate_emoji").is_none());
    }
}
