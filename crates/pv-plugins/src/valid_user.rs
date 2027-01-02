//! ValidUser — automatically fetches unknown mentioned user IDs (`<@id>` / `<@!id>`)
//! via Discord's `/users/{id}` REST endpoint, caches the returned user objects
//! (matching upstream Vencord's `USER_UPDATE` / user-store population), and injects
//! resolved users into message `mentions` arrays so Discord renders `@username`
//! instead of `@unknown-user`.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/validUser/index.tsx` (GPL-3.0-or-later).

use pv_core::{
    route_matches, Event, EventKind, Host, HttpMethod, Plugin, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Mutex, OnceLock};

const MAX_CACHED_USERS: usize = 512;
const MAX_IN_FLIGHT_IDS: usize = 512;

static SETTINGS: &[SettingDef] = &[SettingDef {
    key: "autoFix",
    description: "Automatically fetch unknown mentioned users in messages (default off)",
    default: SettingValue::Bool(false),
}];

static META: PluginMeta = PluginMeta {
    id: "validUser",
    name: "ValidUser",
    description: "Fix mentions for unknown users showing up as '@unknown-user'",
    vencord_source: "../Vencord/src/plugins/validUser/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct ValidUser;

#[derive(Default)]
struct ValidUserCache {
    in_flight: HashSet<String>,
    in_flight_order: VecDeque<String>,
    resolved: HashMap<String, Value>,
    resolved_order: VecDeque<String>,
}

fn cache() -> &'static Mutex<ValidUserCache> {
    static CACHE: OnceLock<Mutex<ValidUserCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(ValidUserCache::default()))
}

fn mark_in_flight(id: &str) -> bool {
    let Ok(mut g) = cache().lock() else {
        return false;
    };
    if g.resolved.contains_key(id) || g.in_flight.contains(id) {
        return false;
    }
    while g.in_flight_order.len() >= MAX_IN_FLIGHT_IDS {
        if let Some(old) = g.in_flight_order.pop_front() {
            g.in_flight.remove(&old);
        } else {
            break;
        }
    }
    g.in_flight.insert(id.to_string());
    g.in_flight_order.push_back(id.to_string());
    true
}

fn clear_in_flight(id: &str) {
    if let Ok(mut g) = cache().lock() {
        g.in_flight.remove(id);
    }
}

fn store_resolved_user(user: &Value) {
    let Some(uid) = user.get("id").and_then(Value::as_str) else {
        return;
    };
    if uid.is_empty() || user.get("username").and_then(Value::as_str).is_none() {
        return;
    }
    crate::entity_cache::ingest_user(user);
    let Ok(mut g) = cache().lock() else {
        return;
    };
    g.in_flight.remove(uid);
    if !g.resolved.contains_key(uid) {
        while g.resolved_order.len() >= MAX_CACHED_USERS {
            if let Some(old) = g.resolved_order.pop_front() {
                g.resolved.remove(&old);
            } else {
                break;
            }
        }
        g.resolved_order.push_back(uid.to_string());
    }
    g.resolved.insert(uid.to_string(), user.clone());
}

fn lookup_resolved_user(uid: &str) -> Option<Value> {
    if let Ok(g) = cache().lock() {
        if let Some(u) = g.resolved.get(uid) {
            return Some(u.clone());
        }
    }
    if let Ok(num) = uid.parse::<u64>() {
        if let Some(u) = crate::entity_cache::get_user(num) {
            if u.get("username").and_then(Value::as_str).is_some() {
                return Some(u);
            }
        }
    }
    None
}

/// Returns `true` if `uid` is already cached in `validUser` or `entity_cache`.
pub fn has_resolved_user(uid: &str) -> bool {
    lookup_resolved_user(uid).is_some()
}

/// Marks `uid` as in-flight for a prioritized fetch (e.g. hover), returning
/// `true` if the caller should issue a REST fetch for it.
pub fn mark_in_flight_if_needed(uid: &str) -> bool {
    mark_in_flight(uid)
}

/// Extracts all Discord user snowflake IDs from `<@id>` and `<@!id>` mention syntax.
pub fn extract_mention_user_ids(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = content.as_bytes();
    let mut i = 0usize;
    while i + 3 < bytes.len() {
        if bytes[i] == b'<' && bytes[i + 1] == b'@' {
            let mut j = i + 2;
            if j < bytes.len() && bytes[j] == b'!' {
                j += 1;
            }
            let start = j;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            let len = j.saturating_sub(start);
            if (17..=20).contains(&len) && j < bytes.len() && bytes[j] == b'>' {
                out.push(content[start..j].to_string());
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn collect_ids_from_text(text: &str, out: &mut Vec<String>, seen: &mut HashSet<String>) {
    for uid in extract_mention_user_ids(text) {
        if seen.insert(uid.clone()) {
            out.push(uid);
        }
    }
}

fn collect_ids_from_components(val: &Value, out: &mut Vec<String>, seen: &mut HashSet<String>) {
    match val {
        Value::Array(arr) => {
            for item in arr {
                collect_ids_from_components(item, out, seen);
            }
        }
        Value::Object(map) => {
            for key in ["content", "label", "description"] {
                if let Some(s) = map.get(key).and_then(Value::as_str) {
                    collect_ids_from_text(s, out, seen);
                }
            }
            if let Some(children) = map.get("components") {
                collect_ids_from_components(children, out, seen);
            }
        }
        _ => {}
    }
}

fn collect_ids_from_message_value(
    msg: &Value,
    out: &mut Vec<String>,
    seen: &mut HashSet<String>,
    depth: u8,
) {
    if depth > 2 {
        return;
    }
    if let Some(content) = msg.get("content").and_then(Value::as_str) {
        collect_ids_from_text(content, out, seen);
    }
    if let Some(embeds) = msg.get("embeds").and_then(Value::as_array) {
        for emb in embeds {
            for key in ["title", "description"] {
                if let Some(s) = emb.get(key).and_then(Value::as_str) {
                    collect_ids_from_text(s, out, seen);
                }
            }
            if let Some(s) = emb.pointer("/author/name").and_then(Value::as_str) {
                collect_ids_from_text(s, out, seen);
            }
            if let Some(s) = emb.pointer("/footer/text").and_then(Value::as_str) {
                collect_ids_from_text(s, out, seen);
            }
            if let Some(fields) = emb.get("fields").and_then(Value::as_array) {
                for field in fields {
                    for key in ["name", "value"] {
                        if let Some(s) = field.get(key).and_then(Value::as_str) {
                            collect_ids_from_text(s, out, seen);
                        }
                    }
                }
            }
        }
    }
    if let Some(comps) = msg.get("components") {
        collect_ids_from_components(comps, out, seen);
    }
    if let Some(snaps) = msg.get("message_snapshots").and_then(Value::as_array) {
        for snap in snaps {
            if let Some(inner) = snap.get("message") {
                collect_ids_from_message_value(inner, out, seen, depth + 1);
            }
        }
    }
    if let Some(ref_msg) = msg.get("referenced_message") {
        collect_ids_from_message_value(ref_msg, out, seen, depth + 1);
    }
}

/// Collects unique Discord user snowflake IDs from `<@id>` / `<@!id>` mentions in
/// message text, embeds, components, forwarded snapshots, and referenced messages.
pub fn collect_mention_user_ids_in_message(msg: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    collect_ids_from_message_value(msg, &mut out, &mut seen, 0);
    out
}

fn inspect_and_patch_message(host: &mut dyn Host, msg: &mut Value) -> bool {
    let ids = collect_mention_user_ids_in_message(msg);
    if ids.is_empty() {
        return false;
    }

    let mut existing_ids: HashSet<String> = msg
        .get("mentions")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|u| u.get("id").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    let auto_fix = host.get_bool("autoFix", false);
    let mut to_inject: Vec<Value> = Vec::new();
    for uid in ids {
        if existing_ids.contains(&uid) {
            continue;
        }
        if let Some(user_obj) = lookup_resolved_user(&uid) {
            existing_ids.insert(uid);
            to_inject.push(user_obj);
        } else if auto_fix && mark_in_flight(&uid) {
            // Match upstream Vencord (`GET /users/{id}`): WinHTTP with HTTP/2 enabled
            // (`WINHTTP_OPTION_ENABLE_HTTP_PROTOCOL = 133`) passes Discord's edge check.
            host.queue_rest(
                HttpMethod::Get,
                &format!("/users/{uid}"),
                None,
            );
        }
    }

    if to_inject.is_empty() {
        return false;
    }

    let Some(obj) = msg.as_object_mut() else {
        return false;
    };
    let entry = obj
        .entry("mentions".to_string())
        .or_insert_with(|| Value::Array(Vec::new()));
    if let Some(arr) = entry.as_array_mut() {
        arr.extend(to_inject);
        true
    } else {
        false
    }
}

fn strip_query(route: &str) -> &str {
    route.split('?').next().unwrap_or(route)
}

impl Plugin for ValidUser {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY" | "USER_UPDATE" | "MESSAGE_CREATE" | "MESSAGE_UPDATE",
            } | EventKind::RestResponse {
                method: HttpMethod::Get,
                ..
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        match event {
            Event::GatewayDispatch {
                event_name: "READY",
                d,
            } => {
                if let Some(users) = d.get("users").and_then(Value::as_array) {
                    for u in users {
                        store_resolved_user(u);
                    }
                }
                Verdict::Pass
            }
            Event::GatewayDispatch {
                event_name: "USER_UPDATE",
                d,
            } => {
                store_resolved_user(d);
                Verdict::Pass
            }
            Event::GatewayDispatch {
                event_name: "MESSAGE_CREATE" | "MESSAGE_UPDATE",
                d,
            } => {
                if inspect_and_patch_message(host, d) {
                    Verdict::Changed
                } else {
                    Verdict::Pass
                }
            }
            Event::RestResponse {
                method: HttpMethod::Get,
                route,
                status,
                body,
            } => {
                let path = strip_query(route);
                let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
                let is_snowflake = |s: &str| {
                    (17..=20).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
                };
                let is_user_profile =
                    segs.len() == 3 && segs[0] == "users" && segs[2] == "profile" && is_snowflake(segs[1]);
                let is_user_direct =
                    segs.len() == 2 && segs[0] == "users" && is_snowflake(segs[1]);
                if is_user_profile || is_user_direct {
                    let uid = segs[1];
                    if (200..=299).contains(&status) {
                        if let Some(raw) = body.as_ref() {
                            let u = if is_user_profile {
                                raw.get("user").unwrap_or(raw)
                            } else {
                                raw
                            };
                            store_resolved_user(u);
                            if let Some(uname) = u.get("username").and_then(Value::as_str) {
                                host.log(
                                    "info",
                                    &format!("[validUser] resolved uid={uid} username={uname}"),
                                );
                            }
                        }
                    } else if status == 429 || status >= 500 {
                        // Only retry transient errors; keep 401/403/404 marked in-flight
                        // to prevent hammering Discord's API on repeated message updates.
                        if !uid.is_empty() {
                            clear_in_flight(uid);
                        }
                    } else {
                        host.log(
                            "warn",
                            &format!("[validUser] giving up uid={uid} status={status}"),
                        );
                    }
                    Verdict::Pass
                } else if (200..=299).contains(&status) && route_matches("/channels/*/messages", path) {
                    let mut changed = false;
                    if let Some(Value::Array(arr)) = body.as_mut() {
                        for m in arr {
                            if inspect_and_patch_message(host, m) {
                                changed = true;
                            }
                        }
                    }
                    if changed {
                        Verdict::Changed
                    } else {
                        Verdict::Pass
                    }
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
    fn extracts_standard_and_nickname_mentions() {
        let ids = extract_mention_user_ids(
            "hi <@123456789012345678> and <@!987654321098765432> and <@123>",
        );
        assert_eq!(
            ids,
            vec![
                "123456789012345678".to_string(),
                "987654321098765432".to_string()
            ]
        );
    }

    #[test]
    fn fetches_unknown_user_then_injects_into_mentions() {
        let mut cfg = Config::default();
        cfg.set_enabled("validUser", true);
        cfg.set_setting("validUser", "autoFix", SettingValue::Bool(true));
        let mut hs = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(ValidUser)]);

        let unknown_id = "33333333333333333";
        let known_id = "11111111111111111";
        let mut msg = json!({
            "content": format!("ping <@{known_id}> and <@{unknown_id}>"),
            "mentions": [{"id": known_id, "username": "known"}]
        });
        let out = chain.run_dispatch(&mut hs, "MESSAGE_CREATE", &mut msg);
        assert_eq!(out, ChainOutcome::Pass);
        let rest = hs.drain_pending_rest();
        assert_eq!(rest.len(), 1);
        assert_eq!(
            rest[0].route,
            format!("/users/{unknown_id}")
        );

        // Second dispatch while in-flight should not re-fetch.
        chain.run_dispatch(&mut hs, "MESSAGE_CREATE", &mut msg);
        assert!(hs.drain_pending_rest().is_empty());

        // Feed back the REST response for GET /users/{id}/profile.
        let mut user_body = Some(json!({
            "user": {
                "id": unknown_id,
                "username": "resolved_user",
                "discriminator": "0"
            }
        }));
        chain.run_rest_response(
            &mut hs,
            HttpMethod::Get,
            &format!("/users/{unknown_id}/profile?with_mutual_guilds=false&with_mutual_friends_count=false"),
            200,
            &mut user_body,
        );

        // Next message mentioning the resolved user should inject it into `mentions`.
        let out2 = chain.run_dispatch(&mut hs, "MESSAGE_CREATE", &mut msg);
        assert_eq!(out2, ChainOutcome::Changed);
        let mentions = msg["mentions"].as_array().unwrap();
        assert_eq!(mentions.len(), 2);
        assert_eq!(mentions[1]["id"], unknown_id);
        assert_eq!(mentions[1]["username"], "resolved_user");
    }

    #[test]
    fn auto_fix_defaults_off_but_still_injects_cached_users() {
        let mut cfg = Config::default();
        cfg.set_enabled("validUser", true);
        let mut hs = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(ValidUser)]);

        let uncached_id = "44444444444444444";
        let mut msg = json!({
            "content": format!("ping <@{uncached_id}>"),
            "mentions": []
        });
        let out = chain.run_dispatch(&mut hs, "MESSAGE_CREATE", &mut msg);
        assert_eq!(out, ChainOutcome::Pass);
        assert!(hs.drain_pending_rest().is_empty());

        let cached_id = "55555555555555555";
        store_resolved_user(&json!({
            "id": cached_id,
            "username": "cached_user",
            "discriminator": "0"
        }));
        let mut msg2 = json!({
            "content": format!("ping <@{cached_id}>"),
            "mentions": []
        });
        let out2 = chain.run_dispatch(&mut hs, "MESSAGE_CREATE", &mut msg2);
        assert_eq!(out2, ChainOutcome::Changed);
        assert_eq!(msg2["mentions"][0]["username"], "cached_user");
    }

    #[test]
    fn ignores_non_snowflake_user_routes_on_404() {
        let mut cfg = Config::default();
        cfg.set_enabled("validUser", true);
        let mut hs = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(ValidUser)]);

        let mut empty: Option<Value> = None;
        chain.run_rest_response(
            &mut hs,
            HttpMethod::Get,
            "/users/@me/quests/eligibility",
            404,
            &mut empty,
        );
        assert!(hs.logs.is_empty());
    }

    #[test]
    fn collects_mentions_from_embeds_components_and_snapshots() {
        let msg = json!({
            "content": "",
            "embeds": [{
                "title": "Welcome <@11111111111111111>",
                "description": "Hi <@!22222222222222222>",
                "fields": [{"name": "By", "value": "<@33333333333333333>"}],
                "footer": {"text": "Ref <@44444444444444444>"}
            }],
            "components": [{
                "type": 17,
                "components": [{"type": 10, "content": "Notice <@55555555555555555>"}]
            }],
            "message_snapshots": [{
                "message": {"content": "Fwd <@66666666666666666>"}
            }]
        });
        assert_eq!(
            collect_mention_user_ids_in_message(&msg),
            vec![
                "11111111111111111",
                "22222222222222222",
                "44444444444444444",
                "33333333333333333",
                "55555555555555555",
                "66666666666666666",
            ]
        );
    }
}