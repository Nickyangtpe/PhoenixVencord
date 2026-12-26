//! PauseInvitesForever — preserves `INVITES_DISABLED` feature flag in
//! incoming guild payloads and outgoing guild feature patches.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/pauseInvitesForever/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord adds a "Pause Indefinitely" link in the guild invite action sheet
//!   that PATCHes `/guilds/:id` with `INVITES_DISABLED`.
//! - On Phoenix (network layer), we ensure `PATCH /guilds/*` requests that carry
//!   `features` keep `INVITES_DISABLED` when `keepPaused` is enabled.

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "keepPaused",
    description: "Ensure INVITES_DISABLED stays present when patching guild features",
    default: SettingValue::Bool(false),
}];

static META: PluginMeta = PluginMeta {
    id: "pauseInvitesForever",
    name: "PauseInvitesForever",
    description: "Keep guild invites paused indefinitely without auto-expiring",
    vencord_source: "../Vencord/src/plugins/pauseInvitesForever/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct PauseInvitesForever;

impl Plugin for PauseInvitesForever {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest { method: HttpMethod::Patch, route }
                if route_matches("/guilds/*", route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::RestRequest {
            method: HttpMethod::Patch,
            route,
            body: Some(body),
            ..
        } = event
        else {
            return Verdict::Pass;
        };
        if !route_matches("/guilds/*", route) || !host.get_bool("keepPaused", false) {
            return Verdict::Pass;
        }
        let Some(features) = body.get_mut("features").and_then(Value::as_array_mut) else {
            return Verdict::Pass;
        };
        if features
            .iter()
            .any(|v| v.as_str() == Some("INVITES_DISABLED"))
        {
            return Verdict::Pass;
        }
        features.push(Value::String("INVITES_DISABLED".into()));
        host.log("info", "pauseInvitesForever: preserved INVITES_DISABLED feature");
        Verdict::Changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};
    use serde_json::json;

    #[test]
    fn preserves_invites_disabled_on_guild_patch_when_enabled() {
        let mut cfg = Config::default();
        cfg.set_enabled("pauseInvitesForever", true);
        cfg.set_setting("pauseInvitesForever", "keepPaused", SettingValue::Bool(true));
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(PauseInvitesForever)]);
        let mut body = Some(json!({ "features": ["COMMUNITY"] }));
        let outcome = chain.run_rest_request(
            &mut state,
            HttpMethod::Patch,
            "/guilds/12345",
            None,
            &mut body,
        );
        assert_eq!(outcome, ChainOutcome::Changed);
        let feats = body.unwrap()["features"].as_array().unwrap().clone();
        assert!(feats.iter().any(|v| v.as_str() == Some("INVITES_DISABLED")));
    }

    #[test]
    fn allows_unpausing_by_default() {
        let mut cfg = Config::default();
        cfg.set_enabled("pauseInvitesForever", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(PauseInvitesForever)]);
        let mut body = Some(json!({ "features": ["COMMUNITY"] }));
        let outcome = chain.run_rest_request(
            &mut state,
            HttpMethod::Patch,
            "/guilds/12345",
            None,
            &mut body,
        );
        assert_eq!(outcome, ChainOutcome::Pass);
        let feats = body.unwrap()["features"].as_array().unwrap().clone();
        assert!(!feats.iter().any(|v| v.as_str() == Some("INVITES_DISABLED")));
    }
}
