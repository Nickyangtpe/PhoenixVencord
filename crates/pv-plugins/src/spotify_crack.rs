//! SpotifyCrack — marks Spotify connections as premium in connection payloads
//! and preserves Spotify activity when idling.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/spotifyCrack/index.ts` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord patches `SPOTIFY_PROFILE_UPDATE` (`body.product = "premium"`) and
//!   disables `SPOTIFY_AUTO_PAUSED` / idle filtering in the JS Spotify store.
//! - On Phoenix (REST/Gateway layer), we rewrite `metadata.product = "premium"` on
//!   Spotify connection objects in `GET /users/@me/connections` and
//!   `USER_CONNECTIONS_UPDATE`, and keep `afk = false` when a Spotify activity
//!   is present in outgoing `op: 3` (`PRESENCE_UPDATE`) frames.

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "noSpotifyAutoPause",
        description: "Force Spotify connection product to premium",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "keepSpotifyActivityOnIdle",
        description: "Keep Spotify activity visible by clearing idle/afk on op 3",
        default: SettingValue::Bool(false),
    },
];

static META: PluginMeta = PluginMeta {
    id: "spotifyCrack",
    name: "SpotifyCrack",
    description: "Free listen along and keep Spotify activity playing when idling",
    vencord_source: "../Vencord/src/plugins/spotifyCrack/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct SpotifyCrack;

fn patch_spotify_connections(arr: &mut [Value]) -> bool {
    let mut changed = false;
    for conn in arr.iter_mut() {
        let Some(obj) = conn.as_object_mut() else {
            continue;
        };
        if obj.get("type").and_then(Value::as_str) != Some("spotify") {
            continue;
        }
        if let Some(meta) = obj.get_mut("metadata").and_then(Value::as_object_mut) {
            if meta.get("product").and_then(Value::as_str) != Some("premium") {
                meta.insert("product".into(), Value::String("premium".into()));
                changed = true;
            }
        }
    }
    changed
}

impl Plugin for SpotifyCrack {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestResponse { method: HttpMethod::Get, route, .. }
                if route_matches("/users/@me/connections", route)
        ) || matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "USER_CONNECTIONS_UPDATE"
            }
        ) || matches!(kind, EventKind::GatewaySend { op: 3 })
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        match event {
            Event::RestResponse {
                method: HttpMethod::Get,
                route,
                body: Some(body),
                ..
            } if route_matches("/users/@me/connections", route) => {
                if !host.get_bool("noSpotifyAutoPause", true) {
                    return Verdict::Pass;
                }
                let Some(arr) = body.as_array_mut() else {
                    return Verdict::Pass;
                };
                if patch_spotify_connections(arr) {
                    host.log("info", "spotifyCrack: set Spotify connection product=premium");
                    Verdict::Changed
                } else {
                    Verdict::Pass
                }
            }
            Event::GatewayDispatch {
                event_name: "USER_CONNECTIONS_UPDATE",
                d,
            } => {
                if !host.get_bool("noSpotifyAutoPause", true) {
                    return Verdict::Pass;
                }
                let Some(arr) = d.as_array_mut() else {
                    return Verdict::Pass;
                };
                if patch_spotify_connections(arr) {
                    Verdict::Changed
                } else {
                    Verdict::Pass
                }
            }
            Event::GatewaySend { op: 3, frame } => {
                if !host.get_bool("keepSpotifyActivityOnIdle", false) {
                    return Verdict::Pass;
                }
                let Some(d) = frame.get_mut("d").and_then(Value::as_object_mut) else {
                    return Verdict::Pass;
                };
                let has_spotify = d
                    .get("activities")
                    .and_then(Value::as_array)
                    .is_some_and(|acts| {
                        acts.iter().any(|a| {
                            a.get("id").and_then(Value::as_str) == Some("spotify:1")
                                || a.get("name").and_then(Value::as_str) == Some("Spotify")
                        })
                    });
                if !has_spotify {
                    return Verdict::Pass;
                }
                let mut changed = false;
                if d.get("status").and_then(Value::as_str) == Some("idle") {
                    d.insert("status".into(), Value::String("online".into()));
                    changed = true;
                }
                if d.get("afk").and_then(Value::as_bool) == Some(true) {
                    d.insert("afk".into(), Value::Bool(false));
                    changed = true;
                }
                if changed {
                    Verdict::Changed
                } else {
                    Verdict::Pass
                }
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
    fn upgrades_spotify_connection_product_to_premium() {
        let mut cfg = Config::default();
        cfg.set_enabled("spotifyCrack", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(SpotifyCrack)]);
        let mut body = Some(json!([
            { "type": "spotify", "id": "abc", "metadata": { "product": "free" } }
        ]));
        let outcome = chain.run_rest_response(
            &mut state,
            HttpMethod::Get,
            "/users/@me/connections",
            200,
            &mut body,
        );
        assert_eq!(outcome, ChainOutcome::Changed);
        assert_eq!(
            body.unwrap()[0]["metadata"]["product"],
            Value::String("premium".into())
        );
    }

    #[test]
    fn keeps_spotify_activity_from_idling_when_enabled() {
        let mut cfg = Config::default();
        cfg.set_enabled("spotifyCrack", true);
        cfg.set_setting(
            "spotifyCrack",
            "keepSpotifyActivityOnIdle",
            SettingValue::Bool(true),
        );
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(SpotifyCrack)]);
        let mut frame = json!({
            "op": 3,
            "d": {
                "status": "idle",
                "afk": true,
                "activities": [{ "name": "Spotify", "id": "spotify:1", "type": 2 }]
            }
        });
        let outcome = chain.run_send(&mut state, 3, &mut frame);
        assert_eq!(outcome, ChainOutcome::Changed);
        assert_eq!(frame["d"]["status"], Value::String("online".into()));
        assert_eq!(frame["d"]["afk"], Value::Bool(false));
    }
}
