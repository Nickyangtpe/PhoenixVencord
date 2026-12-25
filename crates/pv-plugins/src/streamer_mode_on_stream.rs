//! StreamerModeOnStream — tracks own stream lifecycle (`STREAM_CREATE` /
//! `STREAM_DELETE`) on the Gateway and records streamer-mode state.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/streamerModeOnStream/index.ts` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord dispatches `STREAMER_MODE_UPDATE` on the internal FluxDispatcher.
//! - On Phoenix (Gateway layer), we track `READY` `d.user.id` and monitor
//!   `STREAM_CREATE` / `STREAM_DELETE` whose `stream_key` ends with that user ID,
//!   persisting `streamer_mode` in host KV and logging transitions.

use pv_core::{Event, EventKind, Host, NotificationKind, Plugin, PluginMeta, SettingDef, Verdict};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[];

static META: PluginMeta = PluginMeta {
    id: "streamerModeOnStream",
    name: "StreamerModeOnStream",
    description: "Automatically enables streamer mode when you start streaming in Discord",
    vencord_source: "../Vencord/src/plugins/streamerModeOnStream/index.ts",
    required: false,
    settings: SETTINGS,
};

pub struct StreamerModeOnStream;

impl Plugin for StreamerModeOnStream {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY" | "STREAM_CREATE" | "STREAM_DELETE"
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch { event_name, d } = event else {
            return Verdict::Pass;
        };
        match event_name {
            "READY" => {
                if let Some(uid) = d
                    .get("user")
                    .and_then(|u| u.get("id"))
                    .and_then(Value::as_str)
                {
                    host.kv_set("self_user_id".to_string(), Value::String(uid.to_string()));
                }
                Verdict::Pass
            }
            "STREAM_CREATE" | "STREAM_DELETE" => {
                let Some(stream_key) = d.get("stream_key").and_then(Value::as_str) else {
                    return Verdict::Pass;
                };
                let Some(self_id) = host
                    .kv_get("self_user_id")
                    .and_then(|v| v.as_str().map(str::to_string))
                else {
                    return Verdict::Pass;
                };
                if stream_key.rsplit(':').next() != Some(self_id.as_str()) {
                    return Verdict::Pass;
                }
                let active = event_name == "STREAM_CREATE";
                host.kv_set("streamer_mode".to_string(), Value::Bool(active));
                let msg = format!(
                    "streamerModeOnStream: streamer_mode={active} for stream_key={stream_key}"
                );
                host.log("info", &msg);
                host.notify(
                    crate::i18n::tr_streamer_mode_title(),
                    if active {
                        crate::i18n::tr_streamer_mode_started()
                    } else {
                        crate::i18n::tr_streamer_mode_ended()
                    },
                    NotificationKind::Info,
                );
                Verdict::Pass
            }
            _ => Verdict::Pass,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, Config, HostState};
    use serde_json::json;

    #[test]
    fn toggles_streamer_mode_state_for_own_stream() {
        let mut cfg = Config::default();
        cfg.set_enabled("streamerModeOnStream", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(StreamerModeOnStream)]);

        let mut ready = json!({ "user": { "id": "424242" } });
        chain.run_dispatch(&mut state, "READY", &mut ready);

        let mut create = json!({ "stream_key": "guild:1:2:424242" });
        chain.run_dispatch(&mut state, "STREAM_CREATE", &mut create);
        assert_eq!(
            state.kv["streamerModeOnStream"]["streamer_mode"],
            Value::Bool(true)
        );

        let mut del = json!({ "stream_key": "guild:1:2:424242" });
        chain.run_dispatch(&mut state, "STREAM_DELETE", &mut del);
        assert_eq!(
            state.kv["streamerModeOnStream"]["streamer_mode"],
            Value::Bool(false)
        );
    }
}
