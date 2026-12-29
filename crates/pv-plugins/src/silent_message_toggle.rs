//! SilentMessageToggle — adds `SUPPRESS_NOTIFICATIONS` (`flags |= 4096`) to outgoing messages
//! so recipients are not pinged.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/silentMessageToggle/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord adds a chat-bar toggle button and optionally auto-disables after one message (`autoDisable`).
//! - On the network layer, we set `flags |= (1 << 12)` (`4096`) on `POST /channels/*/messages`
//!   when the plugin is enabled; native GPUI composer toggle button is implemented in
//!   `pv-loader/src/embedded/composer_buttons_ui.rs`.

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;

const SUPPRESS_NOTIFICATIONS: u64 = 1 << 12; // 4096

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "enabled",
        description: "Send messages silently (toggled by chat bar button)",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "autoDisable",
        description: "Automatically disable silent mode after sending one message",
        default: SettingValue::Bool(false),
    },
];

static META: PluginMeta = PluginMeta {
    id: "silentMessageToggle",
    name: "SilentMessageToggle",
    description: "Send messages silently without triggering notifications",
    vencord_source: "../Vencord/src/plugins/silentMessageToggle/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct SilentMessageToggle;

impl Plugin for SilentMessageToggle {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest { method: HttpMethod::Post, route }
                if route_matches("/channels/*/messages", route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::RestRequest {
            method: HttpMethod::Post,
            route,
            body,
            ..
        } = event
        else {
            return Verdict::Pass;
        };

        if !route_matches("/channels/*/messages", route) {
            return Verdict::Pass;
        }

        if !host.get_bool("enabled", true) {
            return Verdict::Pass;
        }

        let auto_disable = host.get_bool("autoDisable", false);
        if auto_disable && host.kv_get("auto_disabled").and_then(Value::as_bool) == Some(true) {
            return Verdict::Pass;
        } else if !auto_disable {
            host.kv_remove("auto_disabled");
        }

        let Some(Value::Object(map)) = body.as_mut() else {
            return Verdict::Pass;
        };

        let cur = map.get("flags").and_then(|v| v.as_u64()).unwrap_or(0);
        if cur & SUPPRESS_NOTIFICATIONS != 0 {
            return Verdict::Pass;
        }
        map.insert(
            "flags".to_string(),
            Value::from(cur | SUPPRESS_NOTIFICATIONS),
        );
        if auto_disable {
            host.kv_set("auto_disabled".to_string(), Value::Bool(true));
            host.log(
                "info",
                "silentMessageToggle: applied flags|=4096 and auto-disabled for subsequent messages",
            );
        }
        Verdict::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn sets_suppress_notifications_flag_on_outgoing_message() {
        let mut cfg = Config::default();
        cfg.set_enabled("silentMessageToggle", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(SilentMessageToggle)]);

        let mut body = Some(json!({ "content": "hey" }));
        let out = chain.run_rest_request(
            &mut host,
            HttpMethod::Post,
            "/channels/123/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(body.unwrap()["flags"], 4096);
    }

    #[test]
    fn disabled_toggle_passes_through() {
        let mut cfg = Config::default();
        cfg.set_enabled("silentMessageToggle", true);
        cfg.set_setting(
            "silentMessageToggle",
            "enabled",
            SettingValue::Bool(false),
        );
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(SilentMessageToggle)]);

        let mut body = Some(json!({ "content": "hey" }));
        let out = chain.run_rest_request(
            &mut host,
            HttpMethod::Post,
            "/channels/123/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Pass);
        assert!(body.unwrap().get("flags").is_none());
    }
}
