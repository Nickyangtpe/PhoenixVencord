//! SilentTyping — suppresses outgoing typing indicators (`POST /channels/{id}/typing`).
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/silentTyping/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord intercepts `startTyping` before `TYPING_START_LOCAL` and adds a chat bar icon,
//!   textarea context menu item, and `/silenttype` command.
//! - On the network layer, we intercept `POST /channels/{id}/typing` and reply locally with 204,
//!   except for channel IDs listed in `showTypingIn` (comma-separated).
//! - Native GPUI composer toggle button is implemented in
//!   `pv-loader/src/embedded/composer_buttons_ui.rs`.

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};

const SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "isEnabled",
        description: "Suppress outgoing typing indicators",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "showTypingIn",
        description: "Comma-separated list of channel IDs to always show typing in",
        default: SettingValue::String(String::new()),
    },
];

static META: PluginMeta = PluginMeta {
    id: "silentTyping",
    name: "SilentTyping",
    description: "Hide that you are typing",
    vencord_source: "../Vencord/src/plugins/silentTyping/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct SilentTyping;

fn extract_channel_id(route: &str) -> Option<&str> {
    let rest = route.strip_prefix("/channels/")?;
    let (channel_id, tail) = rest.split_once('/')?;
    if tail == "typing" && !channel_id.is_empty() && !channel_id.contains('/') {
        Some(channel_id)
    } else {
        None
    }
}

impl Plugin for SilentTyping {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest {
                method: HttpMethod::Post,
                route
            } if route_matches("/channels/*/typing", route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::RestRequest {
            method: HttpMethod::Post,
            route,
            ..
        } = event
        else {
            return Verdict::Pass;
        };

        if !host.get_bool("isEnabled", true) {
            return Verdict::Pass;
        }

        let Some(channel_id) = extract_channel_id(route) else {
            return Verdict::Pass;
        };

        let allow_list = host.get_str("showTypingIn", "");
        if allow_list
            .split(',')
            .map(str::trim)
            .any(|id| !id.is_empty() && id == channel_id)
        {
            return Verdict::Pass;
        }

        Verdict::Reply {
            status: 204,
            body: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};

    #[test]
    fn suppresses_typing_unless_whitelisted() {
        let mut cfg = Config::default();
        cfg.set_enabled("silentTyping", true);
        cfg.set_setting(
            "silentTyping",
            "showTypingIn",
            SettingValue::String("111222, 333444".into()),
        );
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(SilentTyping)]);

        let mut body = None;
        assert_eq!(
            chain.run_rest_request(
                &mut state,
                HttpMethod::Post,
                "/channels/999999/typing",
                None,
                &mut body,
            ),
            ChainOutcome::Reply {
                status: 204,
                body: None
            }
        );

        assert_eq!(
            chain.run_rest_request(
                &mut state,
                HttpMethod::Post,
                "/channels/333444/typing",
                None,
                &mut body,
            ),
            ChainOutcome::Pass
        );
    }

    #[test]
    fn disabled_plugin_passes_through() {
        let mut state = HostState::new(Config::default());
        let chain = Chain::new(vec![Box::new(SilentTyping)]);
        let mut body = None;
        assert_eq!(
            chain.run_rest_request(
                &mut state,
                HttpMethod::Post,
                "/channels/999999/typing",
                None,
                &mut body,
            ),
            ChainOutcome::Pass
        );
    }
}
