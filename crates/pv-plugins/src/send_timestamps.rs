//! SendTimestamps — converts backticked `` `HH:MM` `` / `` `H:MM AM/PM` `` shortcuts in outgoing
//! messages into Discord `<t:UNIX:t>` timestamps.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/sendTimestamps/index.tsx` (GPL-3.0-or-later).
//!
//! Differences from Vencord:
//! - Vencord also adds a chat-bar button and modal timestamp picker in the React UI.
//! - On the network layer, we implement the `replaceMessageContents` shortcut conversion on
//!   `POST /channels/*/messages` and `PATCH /channels/*/messages/*` (chat-bar UI is Phase 3).

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "replaceMessageContents",
    description: "Replace backticked `HH:MM` timestamps in outgoing message contents",
    default: SettingValue::Bool(true),
}];

static META: PluginMeta = PluginMeta {
    id: "sendTimestamps",
    name: "SendTimestamps",
    description: "Send timestamps easily via `HH:MM` text shortcuts",
    vencord_source: "../Vencord/src/plugins/sendTimestamps/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct SendTimestamps;

/// Parses `12:00`, `3:51:20`, `12:00 AM`, `0:13PM` (without backticks) into
/// `(hour24, minute, second, has_seconds)`.
fn parse_hh_mm_ss(inner: &str) -> Option<(u32, u32, u32, bool)> {
    if inner != inner.trim() {
        return None;
    }
    let lower = inner.to_ascii_lowercase();
    let (time_part, am_pm) = if let Some(rest) = lower.strip_suffix("am") {
        (rest.trim(), Some(false))
    } else if let Some(rest) = lower.strip_suffix("pm") {
        (rest.trim(), Some(true))
    } else {
        (lower.as_str(), None)
    };

    let mut parts = time_part.split(':');
    let h_str = parts.next()?;
    let m_str = parts.next()?;
    let s_opt = parts.next();
    if parts.next().is_some() {
        return None;
    }
    if !(1..=2).contains(&h_str.len()) || m_str.len() != 2 {
        return None;
    }
    let mut hour: u32 = h_str.parse().ok()?;
    let minute: u32 = m_str.parse().ok()?;
    let (second, has_seconds) = match s_opt {
        Some(s_str) => {
            if s_str.len() != 2 {
                return None;
            }
            let s: u32 = s_str.parse().ok()?;
            if s > 59 {
                return None;
            }
            (s, true)
        }
        None => (0, false),
    };
    if minute > 59 {
        return None;
    }
    match am_pm {
        Some(false) => {
            if hour == 0 || hour > 12 {
                return None;
            }
            if hour == 12 {
                hour = 0;
            }
        }
        Some(true) => {
            if hour == 0 || hour > 12 {
                return None;
            }
            if hour < 12 {
                hour += 12;
            }
        }
        None => {
            if hour > 24 {
                return None;
            }
            if hour == 24 {
                if minute != 0 || second != 0 {
                    return None;
                }
                hour = 0;
            }
        }
    }
    Some((hour, minute, second, has_seconds))
}

/// Computes `<t:UNIX:t>` (or `:T` when seconds are specified) relative to `now_unix` (UTC day boundary),
/// advancing by 24h if the target time has already passed today.
pub fn replace_timestamps_at(content: &str, now_unix: u64, utc_offset_secs: i64) -> String {
    let mut out = String::with_capacity(content.len());
    let mut rest = content;

    while let Some(open) = rest.find('`') {
        out.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        let Some(close) = after_open.find('`') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let inner = &after_open[..close];
        if let Some((hour, minute, second, has_seconds)) = parse_hh_mm_ss(inner) {
            let local_now = now_unix as i64 + utc_offset_secs;
            let day_start_local = local_now.div_euclid(86_400) * 86_400;
            let mut target_local =
                day_start_local + (hour as i64) * 3600 + (minute as i64) * 60 + (second as i64);
            if local_now > target_local {
                target_local += 86_400;
            }
            let target_unix = target_local - utc_offset_secs;
            let fmt = if has_seconds { 'T' } else { 't' };
            out.push_str(&format!("<t:{target_unix}:{fmt}>"));
        } else {
            out.push('`');
            out.push_str(inner);
            out.push('`');
        }
        rest = &after_open[close + 1..];
    }
    out.push_str(rest);
    out
}

fn local_utc_offset_secs() -> i64 {
    #[cfg(windows)]
    {
        #[repr(C)]
        struct SystemTime {
            year: u16,
            month: u16,
            dow: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            ms: u16,
        }
        #[repr(C)]
        struct TimeZoneInformation {
            bias: i32,
            standard_name: [u16; 32],
            standard_date: SystemTime,
            standard_bias: i32,
            daylight_name: [u16; 32],
            daylight_date: SystemTime,
            daylight_bias: i32,
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GetTimeZoneInformation(lp_tzi: *mut TimeZoneInformation) -> u32;
        }
        let mut tzi = std::mem::MaybeUninit::<TimeZoneInformation>::zeroed();
        let mode = unsafe { GetTimeZoneInformation(tzi.as_mut_ptr()) };
        if mode != u32::MAX {
            let tzi = unsafe { tzi.assume_init() };
            let extra = match mode {
                1 => tzi.standard_bias,
                2 => tzi.daylight_bias,
                _ => 0,
            };
            // Windows Bias is UTC = local + bias (minutes), so local = UTC - bias.
            return -((tzi.bias + extra) as i64) * 60;
        }
    }
    0
}

fn current_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn is_message_mutation(method: HttpMethod, route: &str) -> bool {
    (method == HttpMethod::Post && route_matches("/channels/*/messages", route))
        || (method == HttpMethod::Patch && route_matches("/channels/*/messages/*", route))
}

impl Plugin for SendTimestamps {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::RestRequest { method, route } if is_message_mutation(*method, route)
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::RestRequest {
            method,
            route,
            body,
            ..
        } = event
        else {
            return Verdict::Pass;
        };

        if !is_message_mutation(method, route) {
            return Verdict::Pass;
        }

        if !host.get_bool("replaceMessageContents", true) {
            return Verdict::Pass;
        }

        let Some(Value::Object(map)) = body.as_mut() else {
            return Verdict::Pass;
        };
        let Some(Value::String(content)) = map.get_mut("content") else {
            return Verdict::Pass;
        };

        let updated = replace_timestamps_at(content, current_unix_secs(), local_utc_offset_secs());
        if updated != *content {
            *content = updated;
            return Verdict::Changed;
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
    fn converts_24h_and_12h_backticked_times() {
        let now = 1_767_261_600u64;
        assert_eq!(
            replace_timestamps_at("meet at `15:30`", now, 0),
            "meet at <t:1767281400:t>"
        );
        assert_eq!(
            replace_timestamps_at("at `9:00 AM` sharp", now, 0),
            "at <t:1767344400:t> sharp"
        );
        assert_eq!(
            replace_timestamps_at("`1:15PM`", now, 0),
            "<t:1767273300:t>"
        );
        assert_eq!(
            replace_timestamps_at("`15:30:45`", now, 0),
            "<t:1767281445:T>"
        );
    }

    #[test]
    fn leaves_invalid_or_non_time_backticks_alone() {
        assert_eq!(
            replace_timestamps_at("code `foo:bar` and `25:00`", 1_767_261_600, 0),
            "code `foo:bar` and `25:00`"
        );
    }

    #[test]
    fn rewrites_outgoing_message_payload() {
        let mut cfg = Config::default();
        cfg.set_enabled("sendTimestamps", true);
        let mut host = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(SendTimestamps)]);

        let mut body = Some(json!({ "content": "ping at `23:59`" }));
        let out = chain.run_rest_request(
            &mut host,
            HttpMethod::Post,
            "/channels/123/messages",
            None,
            &mut body,
        );
        assert_eq!(out, ChainOutcome::Changed);
        let content = body.unwrap()["content"].as_str().unwrap().to_string();
        assert!(content.starts_with("ping at <t:"));
        assert!(content.ends_with(":t>"));
    }
}
