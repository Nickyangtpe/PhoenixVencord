//! Offline guild owner injection for `GUILD_MEMBER_LIST_UPDATE`.
//!
//! Tracks each `(guild_id, list_id)` view's authoritative raw server `groups`
//! and `items`, then deterministically merges the offline owner into their
//! highest hoisted role group (or `online`) without disturbing other users,
//! role counts, or list indices.

use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

const MAX_TRACKED_INDEX: usize = 10_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleMeta {
    pub id: String,
    pub position: i64,
    pub hoist: bool,
}

#[derive(Debug, Clone, Default)]
struct ServerListState {
    has_initial_sync: bool,
    groups: Vec<(String, u64)>,
    items: Vec<Option<Value>>,
    was_injected: bool,
    last_injected_shift: usize,
    last_emitted_prefix_len: usize,
}

#[derive(Debug, Clone, Default)]
struct GuildCrownInfo {
    owner_id: String,
    hoisted_roles: Vec<RoleMeta>,
    owner_member: Option<Value>,
    role_positions: HashMap<String, i64>,
    lists: HashMap<String, ServerListState>,
}

#[derive(Debug, Default)]
struct OfflineOwnerState {
    guilds: HashMap<String, GuildCrownInfo>,
    fetch_attempted: HashSet<String>,
    fetch_failures: HashMap<String, u32>,
}

static STATE: OnceLock<Mutex<OfflineOwnerState>> = OnceLock::new();

fn state() -> &'static Mutex<OfflineOwnerState> {
    STATE.get_or_init(|| Mutex::new(OfflineOwnerState::default()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InjectResult {
    Injected {
        guild_id: String,
        owner_id: String,
        group_id: String,
        created_group: bool,
    },
    Shifted {
        guild_id: String,
    },
    AlreadyPresent,
    MissingOwnerMember {
        guild_id: String,
        owner_id: String,
    },
    NoChange,
}

fn snowflake_u64(id: &str) -> u64 {
    id.parse::<u64>().unwrap_or(0)
}

fn extract_owner_id(guild: &Value) -> Option<String> {
    guild
        .get("owner_id")
        .or_else(|| guild.pointer("/properties/owner_id"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn extract_roles_array(guild: &Value) -> Option<&Vec<Value>> {
    guild
        .get("roles")
        .or_else(|| guild.pointer("/properties/roles"))
        .and_then(Value::as_array)
}

fn member_user_id(member: &Value) -> Option<&str> {
    member
        .pointer("/user/id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

fn list_view_id(d: &Value) -> String {
    d.get("id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or("everyone")
        .to_string()
}

fn update_roles(info: &mut GuildCrownInfo, roles: &[Value]) {
    let mut hoisted = Vec::new();
    let mut positions = HashMap::new();
    for r in roles {
        let Some(id) = r.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) else {
            continue;
        };
        let position = r.get("position").and_then(Value::as_i64).unwrap_or(0);
        let hoist = r.get("hoist").and_then(Value::as_bool).unwrap_or(false);
        positions.insert(id.to_string(), position);
        if hoist {
            hoisted.push(RoleMeta {
                id: id.to_string(),
                position,
                hoist,
            });
        }
    }
    hoisted.sort_by(|a, b| {
        b.position
            .cmp(&a.position)
            .then_with(|| snowflake_u64(&b.id).cmp(&snowflake_u64(&a.id)))
    });
    info.hoisted_roles = hoisted;
    info.role_positions = positions;
}

pub fn record_guild(guild: &Value) -> Option<(String, String)> {
    let guild_id = guild
        .get("id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())?;
    let mut st = state().lock().ok()?;
    let info = st.guilds.entry(guild_id.to_string()).or_default();
    if let Some(owner_id) = extract_owner_id(guild) {
        info.owner_id = owner_id;
    }
    if let Some(roles) = extract_roles_array(guild) {
        update_roles(info, roles);
    }
    if !info.owner_id.is_empty() {
        if let Some(members) = guild.get("members").and_then(Value::as_array) {
            for m in members {
                if member_user_id(m) == Some(info.owner_id.as_str()) {
                    info.owner_member = Some(m.clone());
                    break;
                }
            }
        }
        Some((guild_id.to_string(), info.owner_id.clone()))
    } else {
        None
    }
}

pub fn record_members_chunk(d: &Value) {
    let Some(guild_id) = d.get("guild_id").and_then(Value::as_str) else {
        return;
    };
    let Some(members) = d.get("members").and_then(Value::as_array) else {
        return;
    };
    let Ok(mut st) = state().lock() else {
        return;
    };
    let Some(info) = st.guilds.get_mut(guild_id) else {
        return;
    };
    if info.owner_id.is_empty() {
        return;
    }
    for m in members {
        if member_user_id(m) == Some(info.owner_id.as_str()) {
            info.owner_member = Some(m.clone());
            break;
        }
    }
}

pub fn record_member_event(d: &Value) {
    let Some(guild_id) = d.get("guild_id").and_then(Value::as_str) else {
        return;
    };
    let Some(uid) = member_user_id(d) else {
        return;
    };
    let Ok(mut st) = state().lock() else {
        return;
    };
    let Some(info) = st.guilds.get_mut(guild_id) else {
        return;
    };
    if !info.owner_id.is_empty() && uid == info.owner_id {
        info.owner_member = Some(d.clone());
    }
}

pub fn set_fetched_owner_member(guild_id: &str, member: Value) {
    if let Ok(mut st) = state().lock() {
        let info = st.guilds.entry(guild_id.to_string()).or_default();
        if info.owner_id.is_empty() {
            if let Some(uid) = member_user_id(&member) {
                info.owner_id = uid.to_string();
            }
        }
        info.owner_member = Some(member);
    }
}

pub fn claim_owner_fetch(guild_id: &str) -> Option<String> {
    let mut st = state().lock().ok()?;
    let owner_id = {
        let info = st.guilds.get(guild_id)?;
        if info.owner_id.is_empty() || info.owner_member.is_some() {
            return None;
        }
        info.owner_id.clone()
    };
    if st.fetch_failures.get(guild_id).copied().unwrap_or(0) >= 5 {
        return None;
    }
    if st.fetch_attempted.insert(guild_id.to_string()) {
        Some(owner_id)
    } else {
        None
    }
}

pub fn release_owner_fetch(guild_id: &str) {
    if let Ok(mut st) = state().lock() {
        st.fetch_attempted.remove(guild_id);
        let count = st.fetch_failures.entry(guild_id.to_string()).or_insert(0);
        *count += 1;
    }
}

fn target_group_id(info: &GuildCrownInfo, owner_member: &Value) -> String {
    let role_set: HashSet<&str> = owner_member
        .get("roles")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();

    for role in &info.hoisted_roles {
        if role_set.contains(role.id.as_str()) {
            return role.id.clone();
        }
    }
    "online".to_string()
}

fn build_offline_member_item(owner_id: &str, base_member: &Value) -> Value {
    let mut member = base_member.clone();
    if let Some(obj) = member.as_object_mut() {
        obj.remove("guild_id");
        obj.entry("roles".to_string()).or_insert_with(|| json!([]));
        obj.entry("deaf".to_string()).or_insert(Value::Bool(false));
        obj.entry("mute".to_string()).or_insert(Value::Bool(false));
        obj.insert(
            "presence".to_string(),
            json!({
                "user": { "id": owner_id },
                "status": "offline",
                "activities": [],
                "client_status": {}
            }),
        );
    }
    json!({ "member": member })
}

fn group_comes_after(info: &GuildCrownInfo, existing_id: &str, target_id: &str) -> bool {
    if target_id == "online" {
        return existing_id == "offline";
    }
    if existing_id == "online" || existing_id == "offline" {
        return true;
    }
    let existing_pos = info.role_positions.get(existing_id).copied().unwrap_or(i64::MIN);
    let target_pos = info.role_positions.get(target_id).copied().unwrap_or(i64::MIN);
    if existing_pos != target_pos {
        target_pos > existing_pos
    } else {
        snowflake_u64(target_id) > snowflake_u64(existing_id)
    }
}

fn parse_groups(groups: Option<&Value>) -> Option<Vec<(String, u64)>> {
    let arr = groups?.as_array()?;
    let mut out = Vec::with_capacity(arr.len());
    for g in arr {
        let Some(id) = g.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) else {
            continue;
        };
        let count = g.get("count").and_then(Value::as_u64).unwrap_or(0);
        out.push((id.to_string(), count));
    }
    Some(out)
}

fn groups_to_json(groups: &[(String, u64)]) -> Value {
    Value::Array(
        groups
            .iter()
            .map(|(id, count)| json!({ "id": id, "count": count }))
            .collect(),
    )
}

fn compute_merged_groups(
    raw_groups: &[(String, u64)],
    info: &GuildCrownInfo,
    target_id: &str,
) -> (Vec<(String, u64)>, bool) {
    let mut merged = raw_groups.to_vec();
    if let Some(entry) = merged.iter_mut().find(|(id, _)| id == target_id) {
        entry.1 += 1;
        return (merged, false);
    }
    let insert_at = merged
        .iter()
        .position(|(id, _)| group_comes_after(info, id, target_id))
        .unwrap_or(merged.len());
    merged.insert(insert_at, (target_id.to_string(), 1));
    (merged, true)
}

fn apply_raw_ops(list: &mut ServerListState, d: &Value, owner_id: &str) -> (Option<Value>, bool) {
    let mut captured_owner = None;
    let mut touches_top_sync = false;

    if let Some(parsed) = parse_groups(d.get("groups")) {
        list.groups = parsed;
    }

    let Some(ops) = d.get("ops").and_then(Value::as_array) else {
        return (None, false);
    };

    for op in ops {
        let kind = op.get("op").and_then(Value::as_str).unwrap_or("");
        match kind {
            "SYNC" => {
                let r0 = op.pointer("/range/0").and_then(Value::as_u64).unwrap_or(0) as usize;
                let r1 = op.pointer("/range/1").and_then(Value::as_u64).unwrap_or(0) as usize;
                if r0 == 0 {
                    list.has_initial_sync = true;
                    touches_top_sync = true;
                }
                if let Some(items) = op.get("items").and_then(Value::as_array) {
                    let end = (r0 + items.len()).min(MAX_TRACKED_INDEX);
                    let clear_end = (r1.saturating_add(1)).min(MAX_TRACKED_INDEX);
                    if r0 < MAX_TRACKED_INDEX && list.items.len() < end {
                        list.items.resize(end, None);
                    }
                    for (offset, item) in items.iter().enumerate() {
                        let idx = r0 + offset;
                        if idx >= MAX_TRACKED_INDEX {
                            break;
                        }
                        if let Some(m) = item.get("member") {
                            if member_user_id(m) == Some(owner_id) {
                                captured_owner = Some(m.clone());
                            }
                        }
                        list.items[idx] = Some(item.clone());
                    }
                    if end < clear_end && end < list.items.len() {
                        let actual_clear = clear_end.min(list.items.len());
                        for slot in &mut list.items[end..actual_clear] {
                            *slot = None;
                        }
                    }
                }
            }
            "INVALIDATE" => {
                let r0 = op.pointer("/range/0").and_then(Value::as_u64).unwrap_or(0) as usize;
                let r1 = op.pointer("/range/1").and_then(Value::as_u64).unwrap_or(0) as usize;
                if r0 == 0 {
                    list.has_initial_sync = false;
                }
                let end = (r1.saturating_add(1)).min(list.items.len());
                if r0 < end {
                    for slot in &mut list.items[r0..end] {
                        *slot = None;
                    }
                }
            }
            "UPDATE" => {
                if let Some(idx_u64) = op.get("index").and_then(Value::as_u64) {
                    let idx = idx_u64 as usize;
                    if let Some(item) = op.get("item") {
                        if let Some(m) = item.get("member") {
                            if member_user_id(m) == Some(owner_id) {
                                captured_owner = Some(m.clone());
                            }
                        }
                        if idx < MAX_TRACKED_INDEX {
                            if list.items.len() <= idx {
                                list.items.resize(idx + 1, None);
                            }
                            list.items[idx] = Some(item.clone());
                        }
                    }
                }
            }
            "INSERT" => {
                if let Some(idx_u64) = op.get("index").and_then(Value::as_u64) {
                    let idx = idx_u64 as usize;
                    if let Some(item) = op.get("item") {
                        if let Some(m) = item.get("member") {
                            if member_user_id(m) == Some(owner_id) {
                                captured_owner = Some(m.clone());
                            }
                        }
                        if idx < MAX_TRACKED_INDEX {
                            if list.items.len() < idx {
                                list.items.resize(idx, None);
                            }
                            list.items.insert(idx, Some(item.clone()));
                            if list.items.len() > MAX_TRACKED_INDEX {
                                list.items.truncate(MAX_TRACKED_INDEX);
                            }
                        }
                    }
                }
            }
            "DELETE" => {
                if let Some(idx_u64) = op.get("index").and_then(Value::as_u64) {
                    let idx = idx_u64 as usize;
                    if idx < list.items.len() {
                        list.items.remove(idx);
                    }
                }
            }
            _ => {}
        }
    }

    (captured_owner, touches_top_sync)
}

fn contiguous_prefix(items: &[Option<Value>]) -> Vec<Value> {
    let mut out = Vec::new();
    for slot in items {
        match slot {
            Some(v) => out.push(v.clone()),
            None => break,
        }
    }
    out
}

fn raw_list_contains_owner(list: &ServerListState, owner_id: &str) -> bool {
    list.items.iter().any(|slot| {
        slot.as_ref()
            .and_then(|item| item.get("member"))
            .and_then(member_user_id)
            .is_some_and(|uid| uid == owner_id)
    })
}

fn build_merged_prefix(
    prefix: Vec<Value>,
    info: &GuildCrownInfo,
    group_id: &str,
    owner_item: Value,
) -> (Vec<Value>, usize, bool) {
    let mut items = prefix;
    if let Some(header_pos) = items
        .iter()
        .position(|it| it.pointer("/group/id").and_then(Value::as_str) == Some(group_id))
    {
        if let Some(count_val) = items[header_pos].pointer("/group/count").and_then(Value::as_u64) {
            if let Some(obj) = items[header_pos].get_mut("group").and_then(Value::as_object_mut) {
                obj.insert("count".to_string(), Value::from(count_val + 1));
            }
        }
        items.insert(header_pos + 1, owner_item);
        (items, 1, false)
    } else {
        let insert_at = items
            .iter()
            .position(|it| {
                it.pointer("/group/id")
                    .and_then(Value::as_str)
                    .is_some_and(|id| group_comes_after(info, id, group_id))
            })
            .unwrap_or(items.len());
        items.insert(insert_at, json!({ "group": { "id": group_id, "count": 1 } }));
        items.insert(insert_at + 1, owner_item);
        (items, 2, true)
    }
}

fn emit_sync_op(d: &mut Value, groups: &[(String, u64)], items: Vec<Value>, prev_len: usize) -> usize {
    let new_len = items.len();
    let range_end = new_len.max(prev_len).saturating_sub(1);
    if let Some(obj) = d.as_object_mut() {
        obj.insert("groups".to_string(), groups_to_json(groups));
        obj.insert(
            "ops".to_string(),
            json!([{
                "op": "SYNC",
                "range": [0, range_end],
                "items": items
            }]),
        );
    }
    new_len
}

fn is_tail_only_update(d: &Value, raw_prefix_len: usize) -> bool {
    let Some(ops) = d.get("ops").and_then(Value::as_array) else {
        return false;
    };
    if ops.is_empty() {
        return false;
    }
    ops.iter().all(|op| {
        let kind = op.get("op").and_then(Value::as_str).unwrap_or("");
        match kind {
            "UPDATE" | "INSERT" | "DELETE" => op
                .get("index")
                .and_then(Value::as_u64)
                .is_some_and(|idx| (idx as usize) >= raw_prefix_len),
            "SYNC" => op
                .pointer("/range/0")
                .and_then(Value::as_u64)
                .is_some_and(|r0| (r0 as usize) >= raw_prefix_len),
            _ => false,
        }
    })
}

fn shift_tail_ops(d: &mut Value, groups: &[(String, u64)], shift: usize) {
    let s = shift as u64;
    if let Some(obj) = d.as_object_mut() {
        obj.insert("groups".to_string(), groups_to_json(groups));
    }
    if let Some(ops) = d.get_mut("ops").and_then(Value::as_array_mut) {
        for op in ops.iter_mut() {
            let kind = op.get("op").and_then(Value::as_str).unwrap_or("").to_string();
            match kind.as_str() {
                "UPDATE" | "INSERT" | "DELETE" => {
                    if let Some(idx) = op.get("index").and_then(Value::as_u64) {
                        if let Some(obj) = op.as_object_mut() {
                            obj.insert("index".to_string(), Value::from(idx + s));
                        }
                    }
                }
                "SYNC" => {
                    if let Some(range) = op.get_mut("range").and_then(Value::as_array_mut) {
                        if range.len() == 2 {
                            let r0 = range[0].as_u64().unwrap_or(0);
                            let r1 = range[1].as_u64().unwrap_or(0);
                            range[0] = Value::from(r0 + s);
                            range[1] = Value::from(r1 + s);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

pub fn inject_offline_owner_in_list_update(d: &mut Value) -> InjectResult {
    let Some(guild_id) = d.get("guild_id").and_then(Value::as_str).map(str::to_string) else {
        return InjectResult::NoChange;
    };
    let list_id = list_view_id(d);

    let Ok(mut st) = state().lock() else {
        return InjectResult::NoChange;
    };
    let Some(info) = st.guilds.get_mut(&guild_id) else {
        return InjectResult::NoChange;
    };
    if info.owner_id.is_empty() {
        return InjectResult::NoChange;
    }

    let owner_id = info.owner_id.clone();
    let list_snapshot = {
        let list = info.lists.entry(list_id.clone()).or_default();
        let (captured_owner, touches_top_sync) = apply_raw_ops(list, d, &owner_id);
        if let Some(m) = captured_owner {
            info.owner_member = Some(m);
        }
        if !list.has_initial_sync {
            return InjectResult::NoChange;
        }
        (list.clone(), touches_top_sync)
    };
    let (raw_list, touches_top_sync) = list_snapshot;
    let raw_prefix = contiguous_prefix(&raw_list.items);

    if raw_list_contains_owner(&raw_list, &owner_id) {
        if raw_list.was_injected {
            let emitted = emit_sync_op(
                d,
                &raw_list.groups,
                raw_prefix,
                raw_list.last_emitted_prefix_len,
            );
            if let Some(list) = info.lists.get_mut(&list_id) {
                list.was_injected = false;
                list.last_injected_shift = 0;
                list.last_emitted_prefix_len = emitted;
            }
        }
        return InjectResult::AlreadyPresent;
    }

    let Some(owner_member) = info.owner_member.clone() else {
        return InjectResult::MissingOwnerMember { guild_id, owner_id };
    };

    let group_id = target_group_id(info, &owner_member);
    let (merged_groups, created_in_groups) = compute_merged_groups(&raw_list.groups, info, &group_id);

    if !touches_top_sync && raw_list.was_injected && is_tail_only_update(d, raw_prefix.len()) {
        let shift = if created_in_groups { 2 } else { 1 };
        if shift == raw_list.last_injected_shift {
            shift_tail_ops(d, &merged_groups, shift);
            return InjectResult::Shifted { guild_id };
        }
    }

    let owner_item = build_offline_member_item(&owner_id, &owner_member);
    if raw_prefix.is_empty() {
        return InjectResult::NoChange;
    }
    let (merged_items, item_shift, created_in_items) =
        build_merged_prefix(raw_prefix, info, &group_id, owner_item);
    if merged_items.is_empty() {
        return InjectResult::NoChange;
    }
    let prev_len = if raw_list.was_injected {
        raw_list.last_emitted_prefix_len
    } else {
        0
    };
    let emitted = emit_sync_op(d, &merged_groups, merged_items, prev_len);

    if let Some(list) = info.lists.get_mut(&list_id) {
        list.was_injected = true;
        list.last_injected_shift = item_shift;
        list.last_emitted_prefix_len = emitted;
    }

    if touches_top_sync {
        InjectResult::Injected {
            guild_id,
            owner_id,
            group_id,
            created_group: created_in_groups || created_in_items,
        }
    } else {
        InjectResult::Shifted { guild_id }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reset_guild(gid: &str) {
        if let Ok(mut st) = state().lock() {
            st.guilds.remove(gid);
            st.fetch_attempted.remove(gid);
        }
    }

    #[test]
    fn injects_offline_owner_into_existing_hoisted_role_group() {
        let gid = "900001";
        reset_guild(gid);
        record_guild(&json!({
            "id": gid,
            "properties": { "owner_id": "555" },
            "roles": [
                { "id": "r_admin", "position": 10, "hoist": true },
                { "id": "r_mod", "position": 5, "hoist": true },
                { "id": "r_unhoisted", "position": 20, "hoist": false }
            ]
        }));
        set_fetched_owner_member(
            gid,
            json!({
                "user": { "id": "555", "username": "Owner" },
                "roles": ["r_unhoisted", "r_mod", "r_admin"]
            }),
        );
        let mut update = json!({
            "guild_id": gid,
            "id": "everyone",
            "groups": [{ "id": "r_admin", "count": 1 }, { "id": "r_mod", "count": 2 }],
            "ops": [{
                "op": "SYNC",
                "range": [0, 99],
                "items": [
                    { "group": { "id": "r_admin", "count": 1 } },
                    { "member": { "user": { "id": "111" }, "roles": ["r_admin"] } },
                    { "group": { "id": "r_mod", "count": 2 } }
                ]
            }]
        });
        let res = inject_offline_owner_in_list_update(&mut update);
        assert_eq!(
            res,
            InjectResult::Injected {
                guild_id: gid.into(),
                owner_id: "555".into(),
                group_id: "r_admin".into(),
                created_group: false
            }
        );
        assert_eq!(update["groups"][0]["count"], 2);
        assert_eq!(update["ops"][0]["items"][0]["group"]["count"], 2);
        assert_eq!(update["ops"][0]["items"][1]["member"]["user"]["id"], "555");
        assert_eq!(
            update["ops"][0]["items"][1]["member"]["presence"]["status"],
            "offline"
        );
        assert_eq!(update["ops"][0]["items"][2]["member"]["user"]["id"], "111");
    }

    #[test]
    fn incremental_updates_never_double_count_or_corrupt_other_groups() {
        let gid = "900003";
        reset_guild(gid);
        record_guild(&json!({
            "id": gid,
            "owner_id": "777",
            "roles": [
                { "id": "r_owner", "position": 50, "hoist": true },
                { "id": "r_creator", "position": 40, "hoist": true },
                { "id": "r_bots", "position": 10, "hoist": true }
            ],
            "members": [{ "user": { "id": "777", "username": "Owner" }, "roles": ["r_owner"] }]
        }));

        let mut sync = json!({
            "guild_id": gid,
            "id": "list-a",
            "groups": [
                { "id": "r_creator", "count": 1 },
                { "id": "r_bots", "count": 1 }
            ],
            "ops": [{
                "op": "SYNC",
                "range": [0, 3],
                "items": [
                    { "group": { "id": "r_creator", "count": 1 } },
                    { "member": { "user": { "id": "200" }, "roles": ["r_creator"] } },
                    { "group": { "id": "r_bots", "count": 1 } },
                    { "member": { "user": { "id": "300" }, "roles": ["r_bots"] } }
                ]
            }]
        });
        let r1 = inject_offline_owner_in_list_update(&mut sync);
        assert!(matches!(r1, InjectResult::Injected { created_group: true, .. }));
        assert_eq!(sync["groups"][0], json!({ "id": "r_owner", "count": 1 }));
        assert_eq!(sync["groups"][1], json!({ "id": "r_creator", "count": 1 }));
        assert_eq!(sync["groups"][2], json!({ "id": "r_bots", "count": 1 }));
        assert_eq!(sync["ops"][0]["items"].as_array().unwrap().len(), 6);

        let mut upd = json!({
            "guild_id": gid,
            "id": "list-a",
            "groups": [
                { "id": "r_creator", "count": 1 },
                { "id": "r_bots", "count": 1 }
            ],
            "ops": [{
                "op": "UPDATE",
                "index": 3,
                "item": { "member": { "user": { "id": "300", "username": "BotRenamed" }, "roles": ["r_bots"] } }
            }]
        });
        let r2 = inject_offline_owner_in_list_update(&mut upd);
        assert!(matches!(r2, InjectResult::Shifted { .. }));
        assert_eq!(upd["groups"][0], json!({ "id": "r_owner", "count": 1 }));
        assert_eq!(upd["ops"][0]["op"], "SYNC");
        assert_eq!(upd["ops"][0]["range"], json!([0, 5]));
        assert_eq!(upd["ops"][0]["items"][1]["member"]["user"]["id"], "777");
        assert_eq!(upd["ops"][0]["items"][3]["member"]["user"]["id"], "200");
        assert_eq!(upd["ops"][0]["items"][5]["member"]["user"]["username"], "BotRenamed");

        let mut other_list = json!({
            "guild_id": gid,
            "id": "list-b",
            "groups": [{ "id": "r_bots", "count": 1 }],
            "ops": [{ "op": "UPDATE", "index": 1, "item": { "member": { "user": { "id": "999" } } } }]
        });
        assert_eq!(inject_offline_owner_in_list_update(&mut other_list), InjectResult::NoChange);
        assert_eq!(other_list["ops"][0]["index"], 1);
    }

    #[test]
    fn creates_missing_hoisted_role_group_before_lower_roles_and_offline() {
        let gid = "900002";
        reset_guild(gid);
        record_guild(&json!({
            "id": gid,
            "owner_id": "777",
            "roles": [
                { "id": "r_owner", "position": 50, "hoist": true },
                { "id": "r_staff", "position": 10, "hoist": true }
            ],
            "members": [{ "user": { "id": "777", "username": "Boss" }, "roles": ["r_owner"] }]
        }));
        let mut update = json!({
            "guild_id": gid,
            "id": "everyone",
            "groups": [{ "id": "r_staff", "count": 1 }, { "id": "online", "count": 5 }],
            "ops": [{
                "op": "SYNC",
                "range": [0, 99],
                "items": [
                    { "group": { "id": "r_staff", "count": 1 } },
                    { "member": { "user": { "id": "222" }, "roles": ["r_staff"] } },
                    { "group": { "id": "online", "count": 5 } }
                ]
            }]
        });
        let res = inject_offline_owner_in_list_update(&mut update);
        assert_eq!(
            res,
            InjectResult::Injected {
                guild_id: gid.into(),
                owner_id: "777".into(),
                group_id: "r_owner".into(),
                created_group: true
            }
        );
        assert_eq!(update["groups"][0]["id"], "r_owner");
        assert_eq!(update["groups"][0]["count"], 1);
        assert_eq!(update["ops"][0]["items"][0]["group"]["id"], "r_owner");
        assert_eq!(update["ops"][0]["items"][1]["member"]["user"]["id"], "777");
        assert_eq!(
            update["ops"][0]["items"][1]["member"]["presence"]["status"],
            "offline"
        );
    }
}
