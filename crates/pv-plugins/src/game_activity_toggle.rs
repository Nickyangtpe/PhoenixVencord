//! GameActivityToggle — strips game/playing activities from outgoing Gateway `PRESENCE_UPDATE`
//! (`op: 3`) frames so your current game activity is hidden.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/gameActivityToggle/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord toggles Discord's `ShowCurrentGame` user setting and adds an account-panel button.
//! - On the network layer, when `hideActivity` is enabled, we strip game activities (`type == 0`)
//!   in outgoing Gateway `op: 3` (`PRESENCE_UPDATE`) frames.
//! - On Discord Phoenix `2.0.102170`, `embedded/user_panel_buttons_ui.rs` adds a native GPUI
//!   `GameController.svg` toggle button next to the bottom-left account-panel Settings Cog.

use pv_core::{
    Event, EventKind, Host, Plugin, PluginMeta, SettingDef, SettingValue, Verdict,
};
use serde_json::Value;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "hideActivity",
    description: "Hide your current game or app activity from your status",
    default: SettingValue::Bool(true),
}];

static META: PluginMeta = PluginMeta {
    id: "gameActivityToggle",
    name: "GameActivityToggle",
    description: "Hide your current game activity in outgoing presence updates",
    vencord_source: "../Vencord/src/plugins/gameActivityToggle/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct GameActivityToggle;

impl Plugin for GameActivityToggle {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(kind, EventKind::GatewaySend { op: 3 })
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewaySend { op: 3, frame } = event else {
            return Verdict::Pass;
        };

        if !host.get_bool("hideActivity", true) {
            return Verdict::Pass;
        }

        let Some(d) = frame.get_mut("d").and_then(Value::as_object_mut) else {
            return Verdict::Pass;
        };
        let Some(Value::Array(activities)) = d.get_mut("activities") else {
            return Verdict::Pass;
        };

        let before = activities.len();
        // Only strip game activities (type == 0); preserve Custom Status (4), Listening (2), etc.
        activities.retain(|act| act.get("type").and_then(Value::as_u64) != Some(0));
        if activities.len() != before {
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
    fn clears_activities_in_presence_update() {
        let mut cfg = Config::default();
        cfg.set_enabled("gameActivityToggle", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(GameActivityToggle)]);

        let mut frame = json!({
            "op": 3,
            "d": {
                "status": "online",
                "activities": [{ "name": "Some Game", "type": 0 }],
                "afk": false
            }
        });
        let out = chain.run_send(&mut host, 3, &mut frame);
        assert_eq!(out, ChainOutcome::Changed);
        assert_eq!(frame["d"]["activities"], json!([]));
    }
}
