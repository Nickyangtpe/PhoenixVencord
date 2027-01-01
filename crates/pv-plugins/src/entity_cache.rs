//! Bounded in-memory cache of Discord entities (users, guilds, channels, messages)
//! populated from Gateway dispatches and REST responses so context-menu plugins
//! (`ViewRaw`, `ViewIcons`, `UnsuppressEmbeds`) can inspect real Discord data.

use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};

const MAX_MESSAGES: usize = 512;
const MAX_USERS: usize = 512;
const MAX_CHANNELS: usize = 256;
const MAX_GUILDS: usize = 128;

#[derive(Default)]
struct BoundedMap {
    map: HashMap<String, Value>,
    order: VecDeque<String>,
    cap: usize,
}

impl BoundedMap {
    fn new(cap: usize) -> Self {
        Self {
            map: HashMap::new(),
            order: VecDeque::new(),
            cap,
        }
    }

    fn insert(&mut self, id: String, val: Value) {
        if id.is_empty() {
            return;
        }
        if !self.map.contains_key(&id) {
            while self.order.len() >= self.cap {
                if let Some(old) = self.order.pop_front() {
                    self.map.remove(&old);
                } else {
                    break;
                }
            }
            self.order.push_back(id.clone());
        }
        self.map.insert(id, val);
    }

    fn merge_object(&mut self, id: String, patch: &Value) {
        if id.is_empty() {
            return;
        }
        if let Some(existing) = self.map.get_mut(&id) {
            if let (Some(dst), Some(src)) = (existing.as_object_mut(), patch.as_object()) {
                for (k, v) in src {
                    dst.insert(k.clone(), v.clone());
                }
                return;
            }
        }
        self.insert(id, patch.clone());
    }

    fn get(&self, id: &str) -> Option<Value> {
        self.map.get(id).cloned()
    }
}

struct EntityCache {
    messages: BoundedMap,
    users: BoundedMap,
    channels: BoundedMap,
    guilds: BoundedMap,
    member_avatars: BoundedMap,
    self_user_id: Option<String>,
}

impl Default for EntityCache {
    fn default() -> Self {
        Self {
            messages: BoundedMap::new(MAX_MESSAGES),
            users: BoundedMap::new(MAX_USERS),
            channels: BoundedMap::new(MAX_CHANNELS),
            guilds: BoundedMap::new(MAX_GUILDS),
            member_avatars: BoundedMap::new(MAX_USERS),
            self_user_id: None,
        }
    }
}

static CACHE: OnceLock<Mutex<EntityCache>> = OnceLock::new();

fn cache() -> &'static Mutex<EntityCache> {
    CACHE.get_or_init(|| Mutex::new(EntityCache::default()))
}

fn id_str(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn record_user(c: &mut EntityCache, user: &Value) {
    if let Some(uid) = id_str(user, "id") {
        c.users.merge_object(uid, user);
    }
}

fn record_message(c: &mut EntityCache, msg: &Value, is_update: bool) {
    let Some(mid) = id_str(msg, "id") else {
        return;
    };
    if is_update {
        c.messages.merge_object(mid, msg);
    } else {
        c.messages.insert(mid, msg.clone());
    }
    if let Some(author) = msg.get("author") {
        record_user(c, author);
        if let (Some(gid), Some(uid), Some(avatar)) = (
            id_str(msg, "guild_id"),
            id_str(author, "id"),
            msg.pointer("/member/avatar").and_then(Value::as_str),
        ) {
            if !avatar.is_empty() {
                c.member_avatars
                    .insert(format!("{gid}:{uid}"), Value::String(avatar.to_string()));
            }
        }
    }
}

fn record_channel(c: &mut EntityCache, ch: &Value, fallback_guild_id: Option<&str>) {
    let Some(cid) = id_str(ch, "id") else {
        return;
    };
    let mut entry = ch.clone();
    if let Some(gid) = fallback_guild_id {
        if let Some(obj) = entry.as_object_mut() {
            obj.entry("guild_id".to_string())
                .or_insert_with(|| Value::String(gid.to_string()));
        }
    }
    c.channels.merge_object(cid, &entry);
    if let Some(recipients) = ch.get("recipients").and_then(Value::as_array) {
        for u in recipients {
            record_user(c, u);
        }
    }
}

fn record_guild(c: &mut EntityCache, guild: &Value) {
    let Some(gid) = id_str(guild, "id") else {
        return;
    };
    c.guilds.merge_object(gid.clone(), guild);
    if let Some(channels) = guild.get("channels").and_then(Value::as_array) {
        for ch in channels {
            record_channel(c, ch, Some(&gid));
        }
    }
    if let Some(threads) = guild.get("threads").and_then(Value::as_array) {
        for ch in threads {
            record_channel(c, ch, Some(&gid));
        }
    }
    if let Some(members) = guild.get("members").and_then(Value::as_array) {
        for m in members {
            if let Some(u) = m.get("user") {
                record_user(c, u);
                if let (Some(uid), Some(av)) =
                    (id_str(u, "id"), m.get("avatar").and_then(Value::as_str))
                {
                    if !av.is_empty() {
                        c.member_avatars
                            .insert(format!("{gid}:{uid}"), Value::String(av.to_string()));
                    }
                }
            }
        }
    }
}

pub fn ingest_dispatch(event_name: &str, d: &Value) {
    let Ok(mut c) = cache().lock() else {
        return;
    };
    match event_name {
        "READY" => {
            if let Some(me) = d.get("user") {
                if let Some(uid) = id_str(me, "id") {
                    c.self_user_id = Some(uid);
                }
                record_user(&mut c, me);
            }
            if let Some(users) = d.get("users").and_then(Value::as_array) {
                for u in users {
                    record_user(&mut c, u);
                }
            }
            if let Some(pcs) = d.get("private_channels").and_then(Value::as_array) {
                for ch in pcs {
                    record_channel(&mut c, ch, None);
                }
            }
            if let Some(guilds) = d.get("guilds").and_then(Value::as_array) {
                for g in guilds {
                    record_guild(&mut c, g);
                }
            }
        }
        "USER_UPDATE" => record_user(&mut c, d),
        "USER_PROFILE_UPDATE" => {
            if let Some(u) = d.get("user") {
                record_user(&mut c, u);
            }
        }
        "GUILD_CREATE" | "GUILD_UPDATE" => record_guild(&mut c, d),
        "CHANNEL_CREATE" | "CHANNEL_UPDATE" | "THREAD_CREATE" | "THREAD_UPDATE" => {
            record_channel(&mut c, d, None);
        }
        "GUILD_MEMBERS_CHUNK" => {
            if let Some(gid) = id_str(d, "guild_id") {
                if let Some(members) = d.get("members").and_then(Value::as_array) {
                    for m in members {
                        if let Some(u) = m.get("user") {
                            record_user(&mut c, u);
                            if let (Some(uid), Some(av)) = (
                                id_str(u, "id"),
                                m.get("avatar").and_then(Value::as_str),
                            ) {
                                if !av.is_empty() {
                                    c.member_avatars.insert(
                                        format!("{gid}:{uid}"),
                                        Value::String(av.to_string()),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        "MESSAGE_CREATE" => record_message(&mut c, d, false),
        "MESSAGE_UPDATE" => record_message(&mut c, d, true),
        "GUILD_MEMBER_ADD" | "GUILD_MEMBER_UPDATE" => {
            if let Some(u) = d.get("user") {
                record_user(&mut c, u);
                if let (Some(gid), Some(uid), Some(av)) = (
                    id_str(d, "guild_id"),
                    id_str(u, "id"),
                    d.get("avatar").and_then(Value::as_str),
                ) {
                    if !av.is_empty() {
                        c.member_avatars
                            .insert(format!("{gid}:{uid}"), Value::String(av.to_string()));
                    }
                }
            }
        }
        _ => {}
    }
}

pub fn ingest_rest_messages(body: &Value) {
    let Ok(mut c) = cache().lock() else {
        return;
    };
    if let Some(arr) = body.as_array() {
        for m in arr {
            record_message(&mut c, m, false);
        }
    } else if body.get("id").is_some() {
        record_message(&mut c, body, false);
    }
}

pub fn ingest_user(user: &Value) {
    if let Ok(mut c) = cache().lock() {
        record_user(&mut c, user);
    }
}

pub fn get_message(id: u64) -> Option<Value> {
    if id == 0 {
        return None;
    }
    cache().lock().ok()?.messages.get(&id.to_string())
}

pub fn get_user(id: u64) -> Option<Value> {
    let c = cache().lock().ok()?;
    let key = if id == 0 {
        c.self_user_id.clone()?
    } else {
        id.to_string()
    };
    c.users.get(&key)
}

pub fn get_channel(id: u64) -> Option<Value> {
    if id == 0 {
        return None;
    }
    cache().lock().ok()?.channels.get(&id.to_string())
}

pub fn get_guild(id: u64) -> Option<Value> {
    if id == 0 {
        return None;
    }
    cache().lock().ok()?.guilds.get(&id.to_string())
}

pub fn get_member_avatar(guild_id: u64, user_id: u64) -> Option<String> {
    if guild_id == 0 || user_id == 0 {
        return None;
    }
    cache()
        .lock()
        .ok()?
        .member_avatars
        .get(&format!("{guild_id}:{user_id}"))
        .and_then(|v| v.as_str().map(str::to_string))
}

pub fn set_message_flags(msg_id: u64, flags: u64) {
    if msg_id == 0 {
        return;
    }
    if let Ok(mut c) = cache().lock() {
        let key = msg_id.to_string();
        if let Some(existing) = c.messages.map.get_mut(&key) {
            if let Some(obj) = existing.as_object_mut() {
                obj.insert("flags".to_string(), Value::from(flags));
            }
        }
    }
}

pub fn strip_message_media(msg_id: u64) -> Option<Value> {
    if msg_id == 0 {
        return None;
    }
    let mut c = cache().lock().ok()?;
    let existing = c.messages.map.get_mut(&msg_id.to_string())?;
    let obj = existing.as_object_mut()?;
    let mut saved = serde_json::Map::new();
    for key in [
        "attachments",
        "embeds",
        "sticker_items",
        "components",
        "message_snapshots",
    ] {
        if let Some(value) = obj.remove(key) {
            saved.insert(key.to_string(), value);
        }
    }
    if saved.is_empty() {
        None
    } else {
        Some(Value::Object(saved))
    }
}

pub fn restore_message_media(msg_id: u64, saved: &Value) {
    if msg_id == 0 {
        return;
    }
    let Ok(mut c) = cache().lock() else {
        return;
    };
    let Some(existing) = c.messages.map.get_mut(&msg_id.to_string()) else {
        return;
    };
    let Some(obj) = existing.as_object_mut() else {
        return;
    };
    if let Some(saved_obj) = saved.as_object() {
        for (key, value) in saved_obj {
            obj.insert(key.clone(), value.clone());
        }
    }
}

#[cfg(test)]
pub fn seed_for_test(event_name: &str, d: &Value) {
    ingest_dispatch(event_name, d);
}
