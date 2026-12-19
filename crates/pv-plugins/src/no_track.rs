//! NoTrack — blocks Discord analytics (`/science`), metrics, and error-reporting proxy calls.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/_core/noTrack.ts` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord stubs `AnalyticsTrackingStore`, `.METRICS_V2`, `hasClientMods()`, and Sentry's Webpack
//!   instance inside the Electron renderer.
//! - On Phoenix's network layer, we intercept `POST /science`, `POST /metrics`, and
//!   `POST /error-reporting-proxy*` and answer locally with HTTP 204.
//! - `allowBadgeTracking`: when enabled, `/science` payloads with an `events` array are filtered
//!   to keep only badge-related events (`launch_game`, `running_game_heartbeat`, and outgoing
//!   stream session events) instead of dropping the whole request; if no events remain, we reply 204.
//! - Direct Sentry ingestion (`*.ingest.sentry.io`) and `has_client_mods` are not handled here
//!   yet (requires proxy-level host blocking or native hook).

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;

const SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "disableAnalytics",
        description: "Block Discord's tracking analytics",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "allowBadgeTracking",
        description: "Still send events needed for badges (hours played / streamed)",
        default: SettingValue::Bool(true),
    },
];

static META: PluginMeta = PluginMeta {
    id: "noTrack",
    name: "NoTrack",
    description: "Disable Discord's tracking (analytics/'science'), metrics and error-reporting proxy",
    vencord_source: "../Vencord/src/plugins/_core/noTrack.ts",
    required: true,
    settings: SETTINGS,
};

pub struct NoTrack;

fn is_badge_event(ev: &Value) -> bool {
    let Some(event_type) = ev.get("type").and_then(Value::as_str) else {
        return false;
    };
    if matches!(event_type, "launch_game" | "running_game_heartbeat") {
        return true;
    }
    if matches!(
        event_type,
        "media_session_joined" | "video_stream_started" | "video_stream_ended"
    ) {
        let props = ev.get("properties");
        let ctx_ok = props
            .and_then(|p| p.get("context"))
            .and_then(Value::as_str)
            == Some("stream");
        let not_receiver = props
            .and_then(|p| p.get("participant_type"))
            .and_then(Value::as_str)
            != Some("receiver");
        return ctx_ok && not_receiver;
    }
    false
}

fn is_tracking_route(route: &str) -> bool {
    route_matches("/science", route)
        || route_matches("/metrics", route)
        || route_matches("/error-reporting-proxy*", route)
}

impl Plugin for NoTrack {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest {
                method: HttpMethod::Post,
                route
            } if is_tracking_route(route)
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

        if !is_tracking_route(route) || !host.get_bool("disableAnalytics", true) {
            return Verdict::Pass;
        }

        if route_matches("/science", route) && host.get_bool("allowBadgeTracking", true) {
            if let Some(Value::Object(obj)) = body.as_mut() {
                if let Some(Value::Array(events)) = obj.get_mut("events") {
                    let before = events.len();
                    events.retain(is_badge_event);
                    if !events.is_empty() {
                        return if events.len() != before {
                            Verdict::Changed
                        } else {
                            Verdict::Pass
                        };
                    }
                }
            }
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
    use serde_json::json;

    #[test]
    fn blocks_science_and_error_reporting_when_badge_tracking_disabled() {
        let mut cfg = Config::default();
        cfg.set_setting("noTrack", "allowBadgeTracking", SettingValue::Bool(false));
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(NoTrack)]);

        let mut body = Some(json!({ "events": [{ "type": "launch_game" }] }));
        let out = chain.run_rest_request(&mut state, HttpMethod::Post, "/science", None, &mut body);
        assert_eq!(
            out,
            ChainOutcome::Reply {
                status: 204,
                body: None
            }
        );

        let mut empty = None;
        let out2 = chain.run_rest_request(
            &mut state,
            HttpMethod::Post,
            "/error-reporting-proxy/web",
            None,
            &mut empty,
        );
        assert_eq!(
            out2,
            ChainOutcome::Reply {
                status: 204,
                body: None
            }
        );
    }

    #[test]
    fn keeps_only_badge_events_when_allow_badge_tracking_is_on() {
        let mut state = HostState::new(Config::default());
        let chain = Chain::new(vec![Box::new(NoTrack)]);

        let mut body = Some(json!({
            "events": [
                { "type": "app_opened" },
                { "type": "launch_game" },
                {
                    "type": "video_stream_started",
                    "properties": { "context": "stream", "participant_type": "sender" }
                },
                {
                    "type": "video_stream_started",
                    "properties": { "context": "stream", "participant_type": "receiver" }
                }
            ]
        }));
        let out = chain.run_rest_request(&mut state, HttpMethod::Post, "/science", None, &mut body);
        assert_eq!(out, ChainOutcome::Changed);
        let kept = body.unwrap()["events"].as_array().unwrap().clone();
        assert_eq!(kept.len(), 2);
        assert_eq!(kept[0]["type"], "launch_game");
        assert_eq!(kept[1]["type"], "video_stream_started");
    }
}
