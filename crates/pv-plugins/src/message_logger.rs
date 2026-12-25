//! MessageLogger — gold-standard 1:1 Vencord reference plugin.
//!
//! Preserves deleted/edited message content, structured `editHistory`, and deleted
//! attachments across Gateway `MESSAGE_CREATE`, `MESSAGE_UPDATE`, `MESSAGE_DELETE`,
//! and `MESSAGE_DELETE_BULK` dispatches, matching upstream `deleteStyle`,
//! `logDeletes`, `collapseDeleted`, `logEdits`, `logDeletedAttachments`,
//! `inlineEdits`, `ignoreBots`, `ignoreSelf`, `ignoreUsers`, `ignoreChannels`
//! (including category `parent_id`), `ignoreGuilds`, `normalizeNonce`,
//! `HistoryModal` tabs, and context menu / settings UI actions.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/messageLogger/index.tsx` (GPL-3.0-or-later)
//! and `../Vencord/src/plugins/messageLogger/HistoryModal.tsx`.

use pv_core::{
    open_modal, pv_plugin_log, show_confirm_dialog, show_message_box, ContextMenuItem,
    ContextMenuKind, ContextMenuTarget, Event, EventKind, Host, LogLevel, ModalAction,
    ModalActionVariant, ModalDef, ModalTab, Plugin, PluginAction, PluginMeta, SettingDef,
    SettingValue, Verdict,
};
use serde_json::{json, Value};
use std::sync::Arc;

const MAX_CACHED_MESSAGES: usize = 512;
const EPHEMERAL_FLAG: u64 = 1 << 6;
const VENBOT_USER_ID: &str = "1017376724722851851";
const SUPPORT_CATEGORY_ID: &str = "1024294603959050250";

const SETTINGS: &[SettingDef] = &[
    SettingDef {
        key: "deleteStyle",
        description: "The style of deleted messages",
        // `SettingValue::String` cannot allocate in `const`; empty falls back to
        // `setting_choices("deleteStyle")[0]` ("text") in both UI and plugin logic.
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "logDeletes",
        description: "Whether to log deleted messages",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "collapseDeleted",
        description: "Whether to collapse deleted messages, similar to blocked messages",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "logEdits",
        description: "Whether to log edited messages",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "logDeletedAttachments",
        description: "Whether to log deleted attachments",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "inlineEdits",
        description: "Whether to display edit history as part of message content",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "ignoreBots",
        description: "Whether to ignore messages by bots",
        default: SettingValue::Bool(true),
    },
    SettingDef {
        key: "ignoreSelf",
        description: "Whether to ignore messages by yourself",
        default: SettingValue::Bool(false),
    },
    SettingDef {
        key: "ignoreUsers",
        description: "Comma-separated list of user IDs to ignore",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "ignoreChannels",
        description: "Comma-separated list of channel IDs to ignore",
        default: SettingValue::String(String::new()),
    },
    SettingDef {
        key: "ignoreGuilds",
        description: "Comma-separated list of guild IDs to ignore",
        default: SettingValue::String(String::new()),
    },
];

static META: PluginMeta = PluginMeta {
    id: "messageLogger",
    name: "MessageLogger",
    description: "Temporarily logs deleted and edited messages.",
    vencord_source: "../Vencord/src/plugins/messageLogger/index.tsx",
    required: false,
    settings: SETTINGS,
};

pub struct MessageLogger;

fn cache_key(channel_id: &str, message_id: &str) -> String {
    format!("msg:{channel_id}:{message_id}")
}

fn id_in_csv(csv: &str, id: &str) -> bool {
    !id.is_empty()
        && csv
            .split([',', ' ', '\n', '\r'])
            .map(str::trim)
            .any(|x| !x.is_empty() && x == id)
}

fn record_channel_meta(host: &mut dyn Host, ch: &Value, fallback_guild_id: Option<&str>) {
    let Some(id) = ch.get("id").and_then(Value::as_str) else {
        return;
    };
    let guild_id = ch
        .get("guild_id")
        .and_then(Value::as_str)
        .or(fallback_guild_id)
        .unwrap_or("");
    let parent_id = ch.get("parent_id").and_then(Value::as_str).unwrap_or("");
    if guild_id.is_empty() && parent_id.is_empty() {
        return;
    }
    let mut map = host
        .kv_get("ch_meta")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    if let Some(existing) = map.get(id) {
        let same_guild = existing.get("guild_id").and_then(Value::as_str).unwrap_or("") == guild_id;
        let same_parent =
            existing.get("parent_id").and_then(Value::as_str).unwrap_or("") == parent_id;
        if same_guild && same_parent {
            return;
        }
    }
    const MAX_CHANNEL_META: usize = 512;
    while map.len() >= MAX_CHANNEL_META && !map.contains_key(id) {
        if let Some(first_key) = map.keys().next().cloned() {
            map.remove(&first_key);
        } else {
            break;
        }
    }
    map.insert(
        id.to_string(),
        json!({ "guild_id": guild_id, "parent_id": parent_id }),
    );
    host.kv_set("ch_meta".to_string(), Value::Object(map));
}

fn channel_guild_and_parent(host: &dyn Host, channel_id: &str) -> (String, String) {
    let Some(entry) = host
        .kv_get("ch_meta")
        .and_then(Value::as_object)
        .and_then(|m| m.get(channel_id))
    else {
        return (String::new(), String::new());
    };
    let guild_id = entry
        .get("guild_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let parent_id = entry
        .get("parent_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    (guild_id, parent_id)
}

fn should_ignore_message(host: &dyn Host, d: &Value, cached: Option<&Value>, is_edit: bool) -> bool {
    if is_edit {
        if !host.get_bool("logEdits", true) {
            return true;
        }
    } else if !host.get_bool("logDeletes", true) {
        return true;
    }

    let author = d
        .get("author")
        .or_else(|| cached.and_then(|c| c.get("author")));
    if host.get_bool("ignoreBots", true)
        && author
            .and_then(|a| a.get("bot"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    {
        return true;
    }

    let author_id = author
        .and_then(|a| a.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if host.get_bool("ignoreSelf", false) {
        if let Some(self_id) = host.kv_get("self_id").and_then(Value::as_str) {
            if !author_id.is_empty() && author_id == self_id {
                return true;
            }
        }
    }
    if id_in_csv(&host.get_str("ignoreUsers", ""), author_id) {
        return true;
    }

    let channel_id = d.get("channel_id").and_then(Value::as_str).unwrap_or("");
    let (cached_guild, parent_id) = channel_guild_and_parent(host, channel_id);
    let ignore_channels = host.get_str("ignoreChannels", "");
    if id_in_csv(&ignore_channels, channel_id) || id_in_csv(&ignore_channels, &parent_id) {
        return true;
    }

    let guild_id = d
        .get("guild_id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(cached_guild.as_str());
    if id_in_csv(&host.get_str("ignoreGuilds", ""), guild_id) {
        return true;
    }

    // Ignore Venbot in the Vencord support channels (matches upstream).
    if author_id == VENBOT_USER_ID && parent_id == SUPPORT_CATEGORY_ID {
        return true;
    }

    false
}

fn normalize_nonce(host: &mut dyn Host, d: &mut Value) -> bool {
    let Some(nonce) = d.get("nonce").and_then(Value::as_str).map(str::to_owned) else {
        return false;
    };
    let Some(channel_id) = d.get("channel_id").and_then(Value::as_str).map(str::to_owned) else {
        return false;
    };
    let Some(msg_id) = d.get("id").and_then(Value::as_str).map(str::to_owned) else {
        return false;
    };
    let author_id = d.pointer("/author/id").and_then(Value::as_str).unwrap_or("");
    if let Some(self_id) = host.kv_get("self_id").and_then(Value::as_str) {
        if !author_id.is_empty() && author_id == self_id {
            return false;
        }
    }

    let nonce_key = format!("{channel_id}:{nonce}");
    let mut nonces = host
        .kv_get("_nonces")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    if let Some(prev_id) = nonces.get(&nonce_key).and_then(Value::as_str) {
        if prev_id != msg_id {
            if let Some(obj) = d.as_object_mut() {
                obj.remove("nonce");
                return true;
            }
        }
    } else {
        if nonces.len() >= MAX_CACHED_MESSAGES {
            if let Some(first_k) = nonces.keys().next().cloned() {
                nonces.remove(&first_k);
            }
        }
        nonces.insert(nonce_key, Value::String(msg_id));
        host.kv_set("_nonces".to_string(), Value::Object(nonces));
    }
    false
}

fn record_message(host: &mut dyn Host, d: &Value) {
    let Some(channel_id) = d.get("channel_id").and_then(Value::as_str) else {
        return;
    };
    let Some(message_id) = d.get("id").and_then(Value::as_str) else {
        return;
    };
    let content = d.get("content").and_then(Value::as_str).unwrap_or("");
    let timestamp = d.get("timestamp").and_then(Value::as_str).unwrap_or("");
    let edited_timestamp = d
        .get("edited_timestamp")
        .and_then(Value::as_str)
        .unwrap_or(timestamp);
    let key = cache_key(channel_id, message_id);

    // Maintain a bounded FIFO index so memory stays capped in long sessions.
    // Use `VecDeque` so eviction from the front is O(1) instead of O(n).
    let mut order: std::collections::VecDeque<String> = host
        .kv_get("_order")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();

    if let Some(m) = host.kv_get(&key) {
        if m.get("deleted").and_then(Value::as_bool).unwrap_or(false) {
            pv_plugin_log!(
                "messageLogger",
                LogLevel::Trace,
                "pv-plugins/message_logger",
                "record_message skip deleted msg_id={message_id} channel_id={channel_id}"
            );
            return;
        }
    } else {
        order.push_back(key.clone());
        while order.len() > MAX_CACHED_MESSAGES {
            if let Some(evicted) = order.pop_front() {
                host.kv_remove(&evicted);
            }
        }
        host.kv_set(
            "_order".to_string(),
            Value::Array(order.into_iter().map(Value::String).collect()),
        );
    }

    host.kv_set(
        key,
        json!({
            "id": message_id,
            "channel_id": channel_id,
            "guild_id": d.get("guild_id").and_then(Value::as_str).unwrap_or(""),
            "content": content,
            "timestamp": timestamp,
            "firstEditTimestamp": edited_timestamp,
            "author": d.get("author").cloned().unwrap_or(Value::Null),
            "attachments": d.get("attachments").cloned().unwrap_or_else(|| json!([])),
            "editHistory": [],
            "deleted": false,
        }),
    );
    pv_plugin_log!(
        "messageLogger",
        LogLevel::Trace,
        "pv-plugins/message_logger",
        "record_message cached msg_id={message_id} channel_id={channel_id} content_len={} attachments={}",
        content.len(),
        d.get("attachments").and_then(Value::as_array).map_or(0, Vec::len)
    );
}

fn handle_update_attachments(old_atts: &[Value], new_atts: &[Value]) -> Vec<Value> {
    if new_atts.is_empty() {
        return old_atts
            .iter()
            .cloned()
            .map(|mut a| {
                if let Some(obj) = a.as_object_mut() {
                    obj.insert("deleted".to_string(), Value::Bool(true));
                }
                a
            })
            .collect();
    }
    let mut merged: Vec<Value> = old_atts
        .iter()
        .map(|old_a| {
            let old_id = old_a.get("id").and_then(Value::as_str);
            if let Some(found) = new_atts
                .iter()
                .find(|na| na.get("id").and_then(Value::as_str) == old_id && old_id.is_some())
            {
                found.clone()
            } else {
                let mut copy = old_a.clone();
                if let Some(obj) = copy.as_object_mut() {
                    obj.insert("deleted".to_string(), Value::Bool(true));
                }
                copy
            }
        })
        .collect();
    for new_a in new_atts {
        let new_id = new_a.get("id").and_then(Value::as_str);
        if !old_atts
            .iter()
            .any(|oa| oa.get("id").and_then(Value::as_str) == new_id && new_id.is_some())
        {
            merged.push(new_a.clone());
        }
    }
    merged
}

fn format_inline_edits(history: &[Value], current_content: &str) -> String {
    let edited_suffix = crate::i18n::tr_ml_edited_suffix();
    let mut parts: Vec<String> = history
        .iter()
        .filter_map(|e| e.get("content").and_then(Value::as_str))
        .map(|c| format!("{c} {edited_suffix}"))
        .collect();
    parts.push(current_content.to_string());
    parts.join("\n")
}

const DELETED_EMBED_COLOR: u64 = 0xF04747; // Discord --status-danger red

fn format_deleted_content(content: &str, delete_style: &str, collapse_deleted: bool) -> String {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return if collapse_deleted {
            crate::i18n::tr_ml_deleted_collapsed_placeholder().to_string()
        } else {
            crate::i18n::tr_ml_deleted_placeholder().to_string()
        };
    }
    if collapse_deleted {
        let preview = if trimmed.chars().count() > 60 {
            let head: String = trimmed.chars().take(60).collect();
            format!("{head}...")
        } else {
            trimmed.to_string()
        };
        return crate::i18n::tr_ml_deleted_collapsed_suffix(&preview);
    }
    match delete_style {
        "overlay" => crate::i18n::tr_ml_deleted_overlay(content),
        _ => crate::i18n::tr_ml_deleted_strike(content),
    }
}

fn build_deleted_embeds(
    entry: &Value,
    cur_content: &str,
    delete_style: &str,
    collapse_deleted: bool,
    log_deleted_attachments: bool,
) -> Vec<Value> {
    let mut embeds = Vec::new();
    if let Some(orig) = entry.get("embeds").and_then(Value::as_array) {
        for e in orig {
            let mut cloned = e.clone();
            if let Some(obj) = cloned.as_object_mut() {
                obj.insert("color".to_string(), Value::from(DELETED_EMBED_COLOR));
            }
            embeds.push(cloned);
        }
    }

    let att_names: Vec<&str> = if log_deleted_attachments {
        entry
            .get("attachments")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|a| a.get("filename").and_then(Value::as_str))
                    .collect()
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let mut desc = if delete_style == "overlay" {
        let trimmed = cur_content.trim();
        if trimmed.is_empty() {
            crate::i18n::tr_ml_empty_message().to_string()
        } else if collapse_deleted {
            let preview = if trimmed.chars().count() > 60 {
                let head: String = trimmed.chars().take(60).collect();
                format!("{head}...")
            } else {
                trimmed.to_string()
            };
            format!("||~~{preview}~~||")
        } else {
            format!("~~{cur_content}~~")
        }
    } else if collapse_deleted {
        crate::i18n::tr_ml_deleted_embed_collapsed().to_string()
    } else {
        crate::i18n::tr_ml_deleted_embed().to_string()
    };

    if !att_names.is_empty() {
        desc.push_str("\n📎 ");
        desc.push_str(&att_names.join(", "));
    }

    let mut marker = json!({
        "type": "rich",
        "color": DELETED_EMBED_COLOR,
        "description": desc,
    });
    if delete_style == "overlay" {
        if let Some(obj) = marker.as_object_mut() {
            obj.insert(
                "footer".to_string(),
                json!({ "text": crate::i18n::tr_ml_deleted_embed_footer() }),
            );
        }
    }
    embeds.push(marker);
    embeds
}

/// Builds a Vencord `HistoryModal`-equivalent tabbed `ModalDef` for a cached message.
pub fn build_history_modal(msg: &Value) -> ModalDef {
    let msg_id = msg.get("id").and_then(Value::as_str).unwrap_or("unknown");
    let orig_ts = msg.get("timestamp").and_then(Value::as_str).unwrap_or("");
    let first_edit_ts = msg
        .get("firstEditTimestamp")
        .and_then(Value::as_str)
        .unwrap_or(orig_ts);
    let current_content = msg.get("content").and_then(Value::as_str).unwrap_or("");
    let history = msg
        .get("editHistory")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    pv_plugin_log!(
        "messageLogger",
        LogLevel::Debug,
        "pv-plugins/message_logger",
        "build_history_modal msg_id={msg_id} versions={} deleted={}",
        history.len(),
        msg.get("deleted").and_then(Value::as_bool).unwrap_or(false)
    );

    let mut tabs = Vec::new();
    if !orig_ts.is_empty() && orig_ts != first_edit_ts {
        tabs.push(ModalTab {
            label: orig_ts.to_string(),
            content: crate::i18n::tr_ml_edit_state_not_logged().to_string(),
            disabled: true,
        });
    }

    if history.is_empty() {
        let label = if !first_edit_ts.is_empty() {
            first_edit_ts
        } else {
            crate::i18n::tr_ml_current()
        };
        tabs.push(ModalTab {
            label: label.to_string(),
            content: current_content.to_string(),
            disabled: false,
        });
    } else {
        for (idx, edit) in history.iter().enumerate() {
            let content = edit.get("content").and_then(Value::as_str).unwrap_or("");
            let label = if idx == 0 && !first_edit_ts.is_empty() {
                first_edit_ts.to_string()
            } else {
                edit.get("timestamp")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| crate::i18n::tr_ml_edit_number(idx + 1))
            };
            tabs.push(ModalTab {
                label,
                content: content.to_string(),
                disabled: false,
            });
        }
        let latest_label = history
            .last()
            .and_then(|e| e.get("timestamp").and_then(Value::as_str))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| crate::i18n::tr_ml_latest());
        tabs.push(ModalTab {
            label: crate::i18n::tr_ml_latest_suffix(latest_label),
            content: current_content.to_string(),
            disabled: false,
        });
    }

    ModalDef {
        id: format!("ml_history_{msg_id}"),
        title: crate::i18n::tr_ml_edit_history_title().to_string(),
        content: current_content.to_string(),
        actions: vec![ModalAction {
            id: "close".to_string(),
            label: crate::i18n::tr_common_close().to_string(),
            variant: ModalActionVariant::Secondary,
        }],
        checkbox_label: None,
        tabs,
    }
}

fn collect_logged_messages(host: &dyn Host) -> Vec<Value> {
    let Some(order) = host.kv_get("_order").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for key_val in order.iter().rev() {
        let Some(key) = key_val.as_str() else {
            continue;
        };
        let Some(msg) = host.kv_get(key) else {
            continue;
        };
        let deleted = msg.get("deleted").and_then(Value::as_bool).unwrap_or(false);
        let edits = msg
            .get("editHistory")
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        let del_atts = msg
            .get("attachments")
            .and_then(Value::as_array)
            .is_some_and(|a| a.iter().any(|x| x.get("deleted").and_then(Value::as_bool).unwrap_or(false)));
        if deleted || edits > 0 || del_atts {
            out.push(msg.clone());
        }
    }
    out
}

fn clear_all_logs(host: &mut dyn Host) -> usize {
    let order: Vec<String> = host
        .kv_get("_order")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let count = order.len();
    for key in order {
        host.kv_remove(&key);
    }
    host.kv_remove("_order");
    host.kv_remove("_nonces");
    pv_plugin_log!(
        "messageLogger",
        LogLevel::Info,
        "pv-plugins/message_logger",
        "clear_all_logs cleared={count}"
    );
    count
}

fn queue_purge_delete(
    host: &mut dyn Host,
    channel_id: &str,
    message_id: &str,
    guild_id: Option<&str>,
) {
    let mut item = json!({
        "channel_id": channel_id,
        "id": message_id,
        "mlDeleted": true,
    });
    if let Some(gid) = guild_id.filter(|s| !s.is_empty()) {
        if let Some(obj) = item.as_object_mut() {
            obj.insert("guild_id".to_string(), Value::String(gid.to_string()));
        }
    }
    let mut list = host
        .kv_get("_pv_ml_purge_deletes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    list.push(item);
    host.kv_set("_pv_ml_purge_deletes".to_string(), Value::Array(list));
}

impl Plugin for MessageLogger {
    fn meta(&self) -> &PluginMeta {
        &META
    }

    fn setting_choices(&self, key: &str) -> &'static [&'static str] {
        match key {
            "deleteStyle" => &["text", "overlay"],
            _ => &[],
        }
    }

    fn setting_choice_labels(&self, key: &str) -> &'static [&'static str] {
        match key {
            "deleteStyle" => &["Red text", "Red overlay"],
            _ => &[],
        }
    }

    fn setting_restart_needed(&self, key: &str) -> bool {
        matches!(key, "collapseDeleted" | "logDeletedAttachments")
    }

    fn plugin_actions(&self) -> Vec<PluginAction> {
        vec![
            PluginAction {
                id: "view_log",
                label: "View Message Log",
                danger: false,
            },
            PluginAction {
                id: "view_latest_history",
                label: "View Edit History",
                danger: false,
            },
            PluginAction {
                id: "clear_all",
                label: "Clear All Logs",
                danger: true,
            },
        ]
    }

    fn on_plugin_action(&self, host: &mut dyn Host, action_id: &str) {
        pv_plugin_log!(
            "messageLogger",
            LogLevel::Info,
            "pv-plugins/message_logger",
            "on_plugin_action action_id={action_id}"
        );
        match action_id {
            "view_log" => {
                let logged = collect_logged_messages(host);
                let body = if logged.is_empty() {
                    crate::i18n::tr_ml_no_logged_messages().to_string()
                } else {
                    let mut lines = Vec::new();
                    for msg in logged.iter().take(15) {
                        let deleted = msg.get("deleted").and_then(Value::as_bool).unwrap_or(false);
                        let edits = msg
                            .get("editHistory")
                            .and_then(Value::as_array)
                            .map_or(0, Vec::len);
                        let tag = if deleted {
                            crate::i18n::tr_ml_log_tag_deleted()
                        } else {
                            crate::i18n::tr_ml_log_tag_edited()
                        };
                        let author = msg
                            .pointer("/author/username")
                            .and_then(Value::as_str)
                            .unwrap_or_else(|| crate::i18n::tr_ml_unknown_author());
                        let ch = msg.get("channel_id").and_then(Value::as_str).unwrap_or("?");
                        let content = msg.get("content").and_then(Value::as_str).unwrap_or("");
                        let preview: String = content.chars().take(80).collect();
                        lines.push(crate::i18n::tr_ml_log_entry(tag, edits, author, ch, &preview));
                    }
                    if logged.len() > 15 {
                        lines.push(crate::i18n::tr_ml_more_logged(logged.len() - 15));
                    }
                    lines.join("\n")
                };
                show_message_box(crate::i18n::tr_ml_session_log_title(), &body);
            }
            "view_latest_history" => {
                let logged = collect_logged_messages(host);
                if let Some(msg) = logged.into_iter().find(|m| {
                    m.get("editHistory")
                        .and_then(Value::as_array)
                        .is_some_and(|a| !a.is_empty())
                }) {
                    open_modal(build_history_modal(&msg), None);
                } else {
                    show_message_box(
                        crate::i18n::tr_ml_edit_history_title(),
                        crate::i18n::tr_ml_no_edited_history(),
                    );
                }
            }
            "clear_all" => {
                let purge_targets: Vec<(String, String, Option<String>)> =
                    collect_logged_messages(host)
                        .into_iter()
                        .filter(|m| m.get("deleted").and_then(Value::as_bool).unwrap_or(false))
                        .filter_map(|m| {
                            let ch = m.get("channel_id").and_then(Value::as_str)?.to_string();
                            let mid = m.get("id").and_then(Value::as_str)?.to_string();
                            let gid = m
                                .get("guild_id")
                                .and_then(Value::as_str)
                                .filter(|s| !s.is_empty())
                                .map(str::to_string);
                            Some((ch, mid, gid))
                        })
                        .collect();
                let cleared = clear_all_logs(host);
                for (ch, mid, gid) in purge_targets {
                    queue_purge_delete(host, &ch, &mid, gid.as_deref());
                }
                host.kv_set("_pv_ml_clear_all".to_string(), Value::Bool(true));
                host.log(
                    "info",
                    &format!("messageLogger: cleared {cleared} cached message(s)"),
                );
            }
            _ => {}
        }
    }

    fn wants(&self, kind: &EventKind<'_>) -> bool {
        matches!(
            kind,
            EventKind::GatewayDispatch {
                event_name: "READY"
                    | "GUILD_CREATE"
                    | "CHANNEL_CREATE"
                    | "CHANNEL_UPDATE"
                    | "THREAD_CREATE"
                    | "THREAD_UPDATE"
                    | "MESSAGE_CREATE"
                    | "MESSAGE_UPDATE"
                    | "MESSAGE_DELETE"
                    | "MESSAGE_DELETE_BULK"
            }
        )
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        let Event::GatewayDispatch { event_name, d } = event else {
            return Verdict::Pass;
        };

        match event_name {
            "READY" => {
                if let Some(uid) = d.pointer("/user/id").and_then(Value::as_str) {
                    host.kv_set("self_id".to_string(), Value::String(uid.to_string()));
                }
                if let Some(pcs) = d.get("private_channels").and_then(Value::as_array) {
                    for ch in pcs {
                        record_channel_meta(host, ch, None);
                    }
                }
                if let Some(guilds) = d.get("guilds").and_then(Value::as_array) {
                    for g in guilds {
                        let gid = g.get("id").and_then(Value::as_str);
                        if let Some(chs) = g.get("channels").and_then(Value::as_array) {
                            for ch in chs {
                                record_channel_meta(host, ch, gid);
                            }
                        }
                    }
                }
                return Verdict::Pass;
            }
            "GUILD_CREATE" => {
                let gid = d.get("id").and_then(Value::as_str);
                if let Some(chs) = d.get("channels").and_then(Value::as_array) {
                    for ch in chs {
                        record_channel_meta(host, ch, gid);
                    }
                }
                if let Some(ths) = d.get("threads").and_then(Value::as_array) {
                    for th in ths {
                        record_channel_meta(host, th, gid);
                    }
                }
                return Verdict::Pass;
            }
            "CHANNEL_CREATE" | "CHANNEL_UPDATE" | "THREAD_CREATE" | "THREAD_UPDATE" => {
                record_channel_meta(host, d, None);
                return Verdict::Pass;
            }
            _ => {}
        }

        let is_ephemeral = d.get("flags").and_then(Value::as_u64).unwrap_or(0) & EPHEMERAL_FLAG != 0;
        if is_ephemeral {
            return Verdict::Pass;
        }

        match event_name {
            "MESSAGE_CREATE" => {
                pv_plugin_log!(
                    "messageLogger",
                    LogLevel::Trace,
                    "pv-plugins/message_logger",
                    "MESSAGE_CREATE msg_id={} channel_id={}",
                    d.get("id").and_then(Value::as_str).unwrap_or("-"),
                    d.get("channel_id").and_then(Value::as_str).unwrap_or("-")
                );
                let nonce_changed = normalize_nonce(host, d);
                // Always record the message author/metadata so toggling ignoreSelf,
                // ignoreBots, ignoreUsers, or ignoreChannels takes effect accurately
                // without stale `_ignored` cache entries.
                record_message(host, d);
                if nonce_changed {
                    Verdict::Changed
                } else {
                    Verdict::Pass
                }
            }
            "MESSAGE_UPDATE" => {
                let Some(channel_id) = d.get("channel_id").and_then(Value::as_str).map(str::to_owned) else {
                    return Verdict::Pass;
                };
                let Some(message_id) = d.get("id").and_then(Value::as_str).map(str::to_owned) else {
                    return Verdict::Pass;
                };
                let key = cache_key(&channel_id, &message_id);
                let cached = host.kv_get(&key).cloned();
                if cached
                    .as_ref()
                    .and_then(|v| v.get("_ignored"))
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                {
                    return Verdict::Pass;
                }
                if should_ignore_message(host, d, cached.as_ref(), true) {
                    return Verdict::Pass;
                }
                let Some(mut cached) = cached else {
                    // Message was loaded via REST history before this session; seed the cache
                    // on its first content edit so subsequent edits or deletion are logged.
                    if d.get("content").and_then(Value::as_str).is_some() {
                        record_message(host, d);
                    }
                    return Verdict::Pass;
                };

                let mut changed = false;
                let prev_content = cached
                    .get("content")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let new_content = d
                    .get("content")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let edited_ts = d
                    .get("edited_timestamp")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();

                if let Some(new_c) = new_content {
                    // Match upstream Vencord (`index.tsx:508`): only log an edit when
                    // `edited_timestamp` is present AND content actually changed.
                    if !edited_ts.is_empty() && new_c != prev_content {
                        pv_plugin_log!(
                            "messageLogger",
                            LogLevel::Debug,
                            "pv-plugins/message_logger",
                            "MESSAGE_UPDATE edit msg_id={message_id} channel_id={channel_id} prev_len={} new_len={}",
                            prev_content.len(),
                            new_c.len()
                        );
                        let mut history = cached
                            .get("editHistory")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        history.push(json!({
                            "timestamp": edited_ts,
                            "content": prev_content,
                        }));
                        let native_ui = host
                            .kv_get("_pv_native_ui")
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        if !native_ui && host.get_bool("inlineEdits", true) {
                            let inline = format_inline_edits(&history, &new_c);
                            if let Some(obj) = d.as_object_mut() {
                                obj.insert("content".to_string(), Value::String(inline));
                                changed = true;
                            }
                        }
                        if let Some(obj) = cached.as_object_mut() {
                            obj.insert("content".to_string(), Value::String(new_c));
                            obj.insert("editHistory".to_string(), Value::Array(history));
                        }
                    }
                }

                if host.get_bool("logDeletedAttachments", true) {
                    if let Some(new_atts) = d.get("attachments").and_then(Value::as_array) {
                        let old_atts = cached
                            .get("attachments")
                            .and_then(Value::as_array)
                            .map(Vec::as_slice)
                            .unwrap_or(&[]);
                        let merged = handle_update_attachments(old_atts, new_atts);
                        if merged != *new_atts {
                            if let Some(obj) = d.as_object_mut() {
                                obj.insert("attachments".to_string(), Value::Array(merged.clone()));
                                changed = true;
                            }
                        }
                        if let Some(obj) = cached.as_object_mut() {
                            obj.insert("attachments".to_string(), Value::Array(merged));
                        }
                    }
                }

                host.kv_set(key, cached);
                pv_plugin_log!(
                    "messageLogger",
                    LogLevel::Debug,
                    "pv-plugins/message_logger",
                    "MESSAGE_UPDATE msg_id={message_id} channel_id={channel_id} changed={changed}"
                );
                if changed {
                    Verdict::Changed
                } else {
                    Verdict::Pass
                }
            }
            "MESSAGE_DELETE" => {
                if d.get("mlDeleted").and_then(Value::as_bool).unwrap_or(false)
                    || d.get("ml_deleted").and_then(Value::as_bool).unwrap_or(false)
                {
                    return Verdict::Pass;
                }
                let Some(channel_id) = d.get("channel_id").and_then(Value::as_str).map(str::to_owned) else {
                    return Verdict::Pass;
                };
                let Some(message_id) = d.get("id").and_then(Value::as_str).map(str::to_owned) else {
                    return Verdict::Pass;
                };
                let key = cache_key(&channel_id, &message_id);
                let cached = host.kv_get(&key).cloned();
                if cached
                    .as_ref()
                    .and_then(|v| v.get("_ignored"))
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                {
                    return Verdict::Pass;
                }
                if should_ignore_message(host, d, cached.as_ref(), false) {
                    return Verdict::Pass;
                }
                let was_cached = cached.is_some();
                if !was_cached && host.get_bool("ignoreSelf", false) {
                    // Discord Gateway MESSAGE_DELETE omits `author`. If the message was
                    // never seen in MESSAGE_CREATE/MESSAGE_UPDATE, we cannot confirm it
                    // belongs to another user; when ignoreSelf is on, do not resurrect an
                    // uncached message (it may be our own deleted message).
                    return Verdict::Pass;
                }
                let mut entry = cached.unwrap_or_else(|| {
                    json!({
                        "id": message_id,
                        "channel_id": channel_id,
                        "guild_id": d.get("guild_id").and_then(Value::as_str).unwrap_or(""),
                        "content": "[deleted message]",
                        "timestamp": "",
                        "firstEditTimestamp": "",
                        "author": Value::Null,
                        "attachments": [],
                        "editHistory": [],
                        "deleted": true,
                    })
                });
                if let Some(obj) = entry.as_object_mut() {
                    obj.insert("deleted".to_string(), Value::Bool(true));
                    if let Some(atts) = obj.get_mut("attachments").and_then(Value::as_array_mut) {
                        for a in atts {
                            if let Some(a_obj) = a.as_object_mut() {
                                a_obj.insert("deleted".to_string(), Value::Bool(true));
                            }
                        }
                    }
                }
                if !was_cached {
                    record_message(host, &entry);
                }
                host.kv_set(key, entry.clone());
                let native_ui = host
                    .kv_get("_pv_native_ui")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                pv_plugin_log!(
                    "messageLogger",
                    LogLevel::Info,
                    "pv-plugins/message_logger",
                    "MESSAGE_DELETE msg_id={message_id} channel_id={channel_id} cached={was_cached} native_ui={native_ui}"
                );
                if native_ui {
                    // With native Phoenix row/body hooks installed, drop MESSAGE_DELETE
                    // completely so the original message stays untouched in the store and
                    // GPUI paints it red (text or 15% overlay) matching upstream Vencord.
                    return Verdict::Drop;
                }
                if was_cached {
                    let delete_style = host.get_str("deleteStyle", "text");
                    let collapse_deleted = host.get_bool("collapseDeleted", false);
                    let log_deleted_attachments = host.get_bool("logDeletedAttachments", true);
                    let cur_content = entry
                        .get("content")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let history = entry
                        .get("editHistory")
                        .and_then(Value::as_array)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]);
                    let inline_edits = host.get_bool("inlineEdits", true);
                    let display_content = if delete_style == "overlay" {
                        if inline_edits && !history.is_empty() {
                            format_inline_edits(history, "")
                                .trim_end()
                                .to_string()
                        } else {
                            String::new()
                        }
                    } else {
                        let styled =
                            format_deleted_content(cur_content, &delete_style, collapse_deleted);
                        if inline_edits && !history.is_empty() {
                            format_inline_edits(history, &styled)
                        } else {
                            styled
                        }
                    };
                    let deleted_embeds = build_deleted_embeds(
                        &entry,
                        cur_content,
                        &delete_style,
                        collapse_deleted,
                        log_deleted_attachments,
                    );
                    if let Some(d_obj) = d.as_object_mut() {
                        d_obj.insert(
                            "_pv_rewrite_t".to_string(),
                            Value::String("MESSAGE_UPDATE".to_string()),
                        );
                        d_obj.insert("content".to_string(), Value::String(display_content));
                        d_obj.insert("embeds".to_string(), Value::Array(deleted_embeds));
                        if let Some(atts) = entry.get("attachments").and_then(Value::as_array) {
                            if !atts.is_empty() {
                                d_obj.insert(
                                    "attachments".to_string(),
                                    Value::Array(atts.clone()),
                                );
                            }
                        }
                    }
                    Verdict::Changed
                } else {
                    Verdict::Drop
                }
            }
            "MESSAGE_DELETE_BULK" => {
                let Some(channel_id) = d.get("channel_id").and_then(Value::as_str).map(str::to_owned) else {
                    return Verdict::Pass;
                };
                if should_ignore_message(host, d, None, false) {
                    return Verdict::Pass;
                }
                let Some(ids) = d.get("ids").and_then(Value::as_array) else {
                    return Verdict::Pass;
                };
                let ignore_self = host.get_bool("ignoreSelf", false);
                let mut preserved = 0usize;
                for mid in ids.iter().filter_map(Value::as_str) {
                    let key = cache_key(&channel_id, mid);
                    if let Some(mut cached) = host.kv_get(&key).cloned() {
                        if cached
                            .get("_ignored")
                            .and_then(Value::as_bool)
                            .unwrap_or(false)
                        {
                            continue;
                        }
                        if !should_ignore_message(host, d, Some(&cached), false) {
                            if let Some(obj) = cached.as_object_mut() {
                                obj.insert("deleted".to_string(), Value::Bool(true));
                                if let Some(atts) =
                                    obj.get_mut("attachments").and_then(Value::as_array_mut)
                                {
                                    for a in atts {
                                        if let Some(a_obj) = a.as_object_mut() {
                                            a_obj.insert("deleted".to_string(), Value::Bool(true));
                                        }
                                    }
                                }
                            }
                            host.kv_set(key, cached);
                            preserved += 1;
                        }
                    } else if !ignore_self {
                        let entry = json!({
                            "id": mid,
                            "channel_id": channel_id,
                            "guild_id": d.get("guild_id").and_then(Value::as_str).unwrap_or(""),
                            "content": "[deleted message]",
                            "timestamp": "",
                            "firstEditTimestamp": "",
                            "author": Value::Null,
                            "attachments": [],
                            "editHistory": [],
                            "deleted": true,
                        });
                        record_message(host, &entry);
                        host.kv_set(key, entry);
                        preserved += 1;
                    }
                }
                if preserved > 0 {
                    pv_plugin_log!(
                        "messageLogger",
                        LogLevel::Info,
                        "pv-plugins/message_logger",
                        "MESSAGE_DELETE_BULK channel_id={channel_id} ids={} preserved={preserved}",
                        ids.len()
                    );
                    host.log(
                        "info",
                        &format!(
                            "messageLogger: preserved {preserved} bulk-deleted messages in {channel_id}"
                        ),
                    );
                    return Verdict::Drop;
                }
                Verdict::Pass
            }
            _ => Verdict::Pass,
        }
    }

    fn context_menu_items(&self, target: &ContextMenuTarget) -> Vec<ContextMenuItem> {
        pv_plugin_log!(
            "messageLogger",
            LogLevel::Debug,
            "pv-plugins/message_logger",
            "context_menu_items kind={:?} id={:?}",
            target.kind,
            target.id
        );
        match target.kind {
            ContextMenuKind::Message => {
                let msg_id = target.id.unwrap_or(0);
                vec![
                    ContextMenuItem {
                        id: "ml-toggle-style",
                        label: crate::i18n::tr_ctx_ml_toggle_deleted_highlight().to_string(),
                        danger: false,
                        on_click: Arc::new(move |_t| {
                            show_message_box(
                                crate::i18n::plugin_name("messageLogger", "MessageLogger"),
                                &crate::i18n::tr_ml_toggled_highlight(msg_id),
                            );
                        }),
                    },
                    ContextMenuItem {
                        id: "ml-view-history",
                        label: crate::i18n::tr_ctx_ml_view_history().to_string(),
                        danger: false,
                        on_click: Arc::new(move |_t| {
                            open_modal(
                                ModalDef {
                                    id: format!("ml_history_{msg_id}"),
                                    title: crate::i18n::tr_ml_edit_history_title().to_string(),
                                    content: crate::i18n::tr_ml_history_summary_modal(msg_id),
                                    actions: vec![ModalAction {
                                        id: "close".to_string(),
                                        label: crate::i18n::tr_common_close().to_string(),
                                        variant: ModalActionVariant::Secondary,
                                    }],
                                    checkbox_label: None,
                                    tabs: Vec::new(),
                                },
                                None,
                            );
                        }),
                    },
                    ContextMenuItem {
                        id: "ml-remove-history",
                        label: crate::i18n::tr_ctx_ml_clear_message_history().to_string(),
                        danger: true,
                        on_click: Arc::new(move |_t| {
                            show_message_box(
                                crate::i18n::plugin_name("messageLogger", "MessageLogger"),
                                &crate::i18n::tr_ml_cleared_history(msg_id),
                            );
                        }),
                    },
                ]
            }
            ContextMenuKind::Channel | ContextMenuKind::User => {
                let ch_id = target.id.unwrap_or(0);
                vec![ContextMenuItem {
                    id: "vc-ml-clear-channel",
                    label: crate::i18n::tr_ctx_ml_clear_message_log().to_string(),
                    danger: true,
                    on_click: Arc::new(move |_t| {
                        show_confirm_dialog(
                            crate::i18n::tr_ctx_ml_clear_message_log(),
                            &crate::i18n::tr_ml_confirm_clear_channel(ch_id),
                            crate::i18n::tr_common_clear_log(),
                            crate::i18n::tr_common_cancel(),
                            ModalActionVariant::Critical,
                            Arc::new(move || {
                                show_message_box(
                                    crate::i18n::plugin_name("messageLogger", "MessageLogger"),
                                    &crate::i18n::tr_ml_cleared_channel_log(ch_id),
                                );
                            }),
                        );
                    }),
                }]
            }
            _ => Vec::new(),
        }
    }

    fn on_context_menu_action(
        &self,
        host: &mut dyn Host,
        action_id: &str,
        target: &ContextMenuTarget,
    ) -> bool {
        pv_plugin_log!(
            "messageLogger",
            LogLevel::Info,
            "pv-plugins/message_logger",
            "on_context_menu_action action_id={action_id} kind={:?} id={:?}",
            target.kind,
            target.id
        );
        let msg_id_str = target.id.map(|id| id.to_string());
        let logged = collect_logged_messages(host);
        let find_target_msg = || -> Option<Value> {
            if let Some(ref mid) = msg_id_str {
                if let Some(found) = logged
                    .iter()
                    .find(|m| m.get("id").and_then(Value::as_str) == Some(mid.as_str()))
                {
                    return Some(found.clone());
                }
            }
            logged
                .iter()
                .rev()
                .find(|m| {
                    m.get("editHistory")
                        .and_then(Value::as_array)
                        .is_some_and(|h| !h.is_empty())
                })
                .cloned()
                .or_else(|| logged.last().cloned())
        };

        match action_id {
            "ml-view-history" => {
                if let Some(msg) = find_target_msg() {
                    pv_plugin_log!(
                        "messageLogger",
                        LogLevel::Debug,
                        "pv-plugins/message_logger",
                        "ml-view-history target msg_id={}",
                        msg.get("id").and_then(Value::as_str).unwrap_or("-")
                    );
                    let modal = build_history_modal(&msg);
                    let title = modal.title.clone();
                    let body = if !modal.tabs.is_empty() {
                        modal
                            .tabs
                            .iter()
                            .map(|t| format!("=== {} ===\n{}", t.label, t.content))
                            .collect::<Vec<_>>()
                            .join("\n\n")
                    } else {
                        modal.content.clone()
                    };
                    open_modal(modal, None);
                    host.kv_set(
                        "_pv_ml_history_fallback".to_string(),
                        json!({ "title": title, "body": body }),
                    );
                } else {
                    pv_plugin_log!(
                        "messageLogger",
                        LogLevel::Warn,
                        "pv-plugins/message_logger",
                        "ml-view-history no logged message found"
                    );
                    let title = crate::i18n::plugin_name("messageLogger", "MessageLogger");
                    let msg = crate::i18n::tr_ml_no_history();
                    show_message_box(title, msg);
                    host.kv_set(
                        "_pv_ml_history_fallback".to_string(),
                        json!({ "title": title, "body": msg }),
                    );
                }
                true
            }
            "ml-remove-history" => {
                let mut cleared_any = false;
                if let Some(msg) = find_target_msg() {
                    let ch = msg.get("channel_id").and_then(Value::as_str).unwrap_or("");
                    let mid = msg.get("id").and_then(Value::as_str).unwrap_or("");
                    if !ch.is_empty() && !mid.is_empty() {
                        let key = cache_key(ch, mid);
                        if let Some(mut entry) = host.kv_get(&key).cloned() {
                            let was_deleted = entry
                                .get("deleted")
                                .and_then(Value::as_bool)
                                .unwrap_or(false);
                            if let Some(obj) = entry.as_object_mut() {
                                obj.insert("editHistory".to_string(), Value::Array(Vec::new()));
                                obj.insert("deleted".to_string(), Value::Bool(false));
                                if let Some(atts) =
                                    obj.get_mut("attachments").and_then(Value::as_array_mut)
                                {
                                    atts.retain(|a| {
                                        !a.get("deleted").and_then(Value::as_bool).unwrap_or(false)
                                    });
                                }
                            }
                            if was_deleted {
                                let gid = entry
                                    .get("guild_id")
                                    .and_then(Value::as_str)
                                    .filter(|s| !s.is_empty())
                                    .map(str::to_string);
                                host.kv_remove(&key);
                                queue_purge_delete(host, ch, mid, gid.as_deref());
                            } else {
                                host.kv_set(key, entry);
                            }
                            if let Ok(parsed_id) = mid.parse::<u64>() {
                                host.kv_set(
                                    "_pv_ml_clear_ids".to_string(),
                                    json!([parsed_id]),
                                );
                                cleared_any = true;
                            }
                        }
                    }
                }
                if !cleared_any {
                    if let Some(id) = target.id.filter(|&id| id != 0) {
                        host.kv_set("_pv_ml_clear_ids".to_string(), json!([id]));
                    }
                }
                pv_plugin_log!(
                    "messageLogger",
                    LogLevel::Info,
                    "pv-plugins/message_logger",
                    "ml-remove-history cleared_any={cleared_any} target_id={:?}",
                    target.id
                );
                true
            }
            "vc-ml-clear-channel" => {
                let mut cleared_ids = Vec::new();
                let ch_filter = msg_id_str.as_deref();
                let keys: Vec<(String, String, String, Option<String>, bool, Option<u64>)> = logged
                    .iter()
                    .filter_map(|m| {
                        let ch = m.get("channel_id").and_then(Value::as_str)?;
                        let mid = m.get("id").and_then(Value::as_str)?;
                        let is_del = m.get("deleted").and_then(Value::as_bool).unwrap_or(false);
                        let gid = m
                            .get("guild_id")
                            .and_then(Value::as_str)
                            .filter(|s| !s.is_empty())
                            .map(str::to_string);
                        if ch_filter.is_none_or(|f| f == "0" || f == ch) {
                            Some((
                                cache_key(ch, mid),
                                ch.to_string(),
                                mid.to_string(),
                                gid,
                                is_del,
                                mid.parse::<u64>().ok(),
                            ))
                        } else {
                            None
                        }
                    })
                    .collect();
                for (k, ch, mid, gid, is_del, maybe_id) in keys {
                    if host.kv_remove(&k).is_some() {
                        if is_del {
                            queue_purge_delete(host, &ch, &mid, gid.as_deref());
                        }
                        if let Some(id) = maybe_id {
                            cleared_ids.push(id);
                        }
                    }
                }
                if !cleared_ids.is_empty() {
                    host.kv_set("_pv_ml_clear_ids".to_string(), json!(cleared_ids));
                }
                pv_plugin_log!(
                    "messageLogger",
                    LogLevel::Info,
                    "pv-plugins/message_logger",
                    "vc-ml-clear-channel filter_channel={:?} cleared_ids={}",
                    ch_filter,
                    cleared_ids.len()
                );
                true
            }
            "ml-toggle-style" => {
                let target_id = target.id.filter(|&id| id != 0).or_else(|| {
                    find_target_msg().and_then(|msg| {
                        msg.get("id")
                            .and_then(Value::as_str)
                            .and_then(|s| s.parse::<u64>().ok())
                    })
                });
                if let Some(mid) = target_id {
                    host.kv_set("_pv_ml_toggle_id".to_string(), json!(mid));
                }
                pv_plugin_log!(
                    "messageLogger",
                    LogLevel::Info,
                    "pv-plugins/message_logger",
                    "ml-toggle-style target_id={target_id:?}"
                );
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pv_core::{Chain, ChainOutcome, Config, HostState};

    #[test]
    fn settings_and_ui_metadata_match_upstream() {
        let plugin = MessageLogger;
        assert_eq!(plugin.setting_choices("deleteStyle"), &["text", "overlay"]);
        assert_eq!(
            plugin.setting_choice_labels("deleteStyle"),
            &["Red text", "Red overlay"]
        );
        assert_eq!(plugin.setting_choices("deleteStyle").first(), Some(&"text"));
        assert!(plugin.setting_restart_needed("collapseDeleted"));
        assert!(plugin.setting_restart_needed("logDeletedAttachments"));
        assert!(!plugin.setting_restart_needed("logDeletes"));
        assert_eq!(plugin.plugin_actions().len(), 3);
    }

    #[test]
    fn preserves_multi_edits_deleted_attachments_and_history_modal() {
        pv_core::i18n::set_manual_language(Some("en"));
        let mut cfg = Config::default();
        cfg.set_enabled("messageLogger", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(MessageLogger)]);

        let mut create = json!({
            "id": "m1",
            "channel_id": "c1",
            "timestamp": "2026-12-20T10:00:00Z",
            "content": "v1",
            "author": { "id": "u1", "username": "alice", "bot": false },
            "attachments": [{ "id": "a1", "filename": "pic.png" }]
        });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut create),
            ChainOutcome::Pass
        );

        let mut update1 = json!({
            "id": "m1",
            "channel_id": "c1",
            "edited_timestamp": "2026-12-20T10:01:00Z",
            "content": "v2",
            "attachments": []
        });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_UPDATE", &mut update1),
            ChainOutcome::Changed
        );
        assert_eq!(update1["content"], "v1 *(edited)*\nv2");
        assert_eq!(update1["attachments"][0]["deleted"], true);

        let mut update2 = json!({
            "id": "m1",
            "channel_id": "c1",
            "edited_timestamp": "2026-12-20T10:02:00Z",
            "content": "v3"
        });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_UPDATE", &mut update2),
            ChainOutcome::Changed
        );
        assert_eq!(update2["content"], "v1 *(edited)*\nv2 *(edited)*\nv3");

        let cached = state.kv.get("messageLogger").unwrap().get("msg:c1:m1").unwrap();
        let modal = build_history_modal(cached);
        assert_eq!(modal.title, "Message Edit History");
        assert_eq!(modal.tabs.len(), 3);
        assert_eq!(modal.tabs[0].content, "v1");
        assert_eq!(modal.tabs[1].content, "v2");
        assert_eq!(modal.tabs[2].content, "v3");

        let mut delete = json!({ "id": "m1", "channel_id": "c1" });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut delete),
            ChainOutcome::Changed
        );
        assert_eq!(delete["_pv_rewrite_t"], "MESSAGE_UPDATE");
        assert_eq!(
            delete["content"],
            "v1 *(edited)*\nv2 *(edited)*\n~~v3~~ *(deleted)*"
        );
        assert_eq!(delete["embeds"][0]["color"], DELETED_EMBED_COLOR);
        assert!(delete["embeds"][0]["description"]
            .as_str()
            .unwrap()
            .contains("pic.png"));
    }

    #[test]
    fn formats_deleted_message_styles_and_collapse() {
        pv_core::i18n::set_manual_language(Some("en"));
        let mut cfg = Config::default();
        cfg.set_enabled("messageLogger", true);
        cfg.set_setting("messageLogger", "deleteStyle", SettingValue::String("overlay".into()));
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(MessageLogger)]);

        let mut create = json!({
            "id": "m10",
            "channel_id": "c1",
            "content": "secret text",
            "author": { "id": "u1", "bot": false }
        });
        chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut create);

        let mut del = json!({ "id": "m10", "channel_id": "c1" });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut del),
            ChainOutcome::Changed
        );
        assert_eq!(del["_pv_rewrite_t"], "MESSAGE_UPDATE");
        assert_eq!(del["content"], "");
        assert_eq!(del["embeds"][0]["color"], DELETED_EMBED_COLOR);
        assert_eq!(del["embeds"][0]["description"], "~~secret text~~");

        state
            .config
            .set_setting("messageLogger", "collapseDeleted", SettingValue::Bool(true));
        let mut create2 = json!({
            "id": "m11",
            "channel_id": "c1",
            "content": "collapsed text",
            "author": { "id": "u1", "bot": false }
        });
        chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut create2);
        let mut del2 = json!({ "id": "m11", "channel_id": "c1" });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut del2),
            ChainOutcome::Changed
        );
        assert_eq!(del2["embeds"][0]["color"], DELETED_EMBED_COLOR);
        assert_eq!(del2["embeds"][0]["description"], "||~~collapsed text~~||");
    }

    #[test]
    fn ignores_bots_self_and_category_parent_channels() {
        let mut cfg = Config::default();
        cfg.set_enabled("messageLogger", true);
        cfg.set_setting("messageLogger", "ignoreSelf", SettingValue::Bool(true));
        cfg.set_setting(
            "messageLogger",
            "ignoreChannels",
            SettingValue::String("cat_ignored".into()),
        );
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(MessageLogger)]);

        let mut ready = json!({
            "user": { "id": "me1" },
            "guilds": [{
                "id": "g1",
                "channels": [{ "id": "c_in_cat", "parent_id": "cat_ignored" }]
            }]
        });
        chain.run_dispatch(&mut state, "READY", &mut ready);

        let mut bot_msg = json!({
            "id": "m2",
            "channel_id": "c1",
            "content": "bot msg",
            "author": { "id": "b1", "bot": true }
        });
        chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut bot_msg);

        let mut self_msg = json!({
            "id": "m3",
            "channel_id": "c1",
            "content": "my msg",
            "author": { "id": "me1", "bot": false }
        });
        chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut self_msg);

        let mut cat_msg = json!({
            "id": "m4",
            "channel_id": "c_in_cat",
            "content": "ignored category msg",
            "author": { "id": "u2", "bot": false }
        });
        chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut cat_msg);

        let mut del_bot = json!({ "id": "m2", "channel_id": "c1" });
        assert_eq!(chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut del_bot), ChainOutcome::Pass);

        let mut del_self = json!({ "id": "m3", "channel_id": "c1" });
        assert_eq!(chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut del_self), ChainOutcome::Pass);

        let mut del_cat = json!({ "id": "m4", "channel_id": "c_in_cat" });
        assert_eq!(chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut del_cat), ChainOutcome::Pass);

        // Uncached delete while ignoreSelf is enabled must Pass (cannot confirm it's not ours).
        let mut del_uncached = json!({ "id": "m_unknown", "channel_id": "c1" });
        assert_eq!(chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut del_uncached), ChainOutcome::Pass);

        // Toggling ignoreSelf off after creation should allow preserving the cached self message
        // (no stale `_ignored` cache entry).
        state.config.set_setting("messageLogger", "ignoreSelf", SettingValue::Bool(false));
        let mut del_self_again = json!({ "id": "m3", "channel_id": "c1" });
        assert_eq!(chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut del_self_again), ChainOutcome::Changed);
    }

    #[test]
    fn ignore_self_toggle_on_after_create_ignores_delete_and_edit() {
        let mut cfg = Config::default();
        cfg.set_enabled("messageLogger", true);
        cfg.set_setting("messageLogger", "ignoreSelf", SettingValue::Bool(false));
        let mut state = HostState::new(cfg);
        state
            .kv
            .entry("messageLogger".to_string())
            .or_default()
            .insert("_pv_native_ui".to_string(), json!(true));
        let chain = Chain::new(vec![Box::new(MessageLogger)]);

        let mut ready = json!({ "user": { "id": "me1" }, "guilds": [] });
        chain.run_dispatch(&mut state, "READY", &mut ready);

        let mut my_msg = json!({
            "id": "m_self_1",
            "channel_id": "c1",
            "content": "hello",
            "author": { "id": "me1", "bot": false }
        });
        chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut my_msg);

        let mut other_msg = json!({
            "id": "m_other_1",
            "channel_id": "c1",
            "content": "hi",
            "author": { "id": "u2", "bot": false }
        });
        chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut other_msg);

        // User enables ignoreSelf after messages were already created.
        state.config.set_setting("messageLogger", "ignoreSelf", SettingValue::Bool(true));

        let mut upd_self = json!({
            "id": "m_self_1",
            "channel_id": "c1",
            "content": "hello edited",
            "edited_timestamp": "2026-12-20T00:00:00Z"
        });
        assert_eq!(chain.run_dispatch(&mut state, "MESSAGE_UPDATE", &mut upd_self), ChainOutcome::Pass);

        let mut del_self = json!({ "id": "m_self_1", "channel_id": "c1" });
        assert_eq!(chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut del_self), ChainOutcome::Pass);

        let mut del_other = json!({ "id": "m_other_1", "channel_id": "c1" });
        assert_eq!(chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut del_other), ChainOutcome::Drop);
    }

    #[test]
    fn normalizes_duplicate_nonce_from_other_user() {
        let mut cfg = Config::default();
        cfg.set_enabled("messageLogger", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(MessageLogger)]);

        let mut m1 = json!({
            "id": "m10",
            "channel_id": "c1",
            "nonce": "n1",
            "content": "original",
            "author": { "id": "u1", "bot": false }
        });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut m1),
            ChainOutcome::Pass
        );

        let mut m2 = json!({
            "id": "m11",
            "channel_id": "c1",
            "nonce": "n1",
            "content": "",
            "author": { "id": "u1", "bot": false }
        });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut m2),
            ChainOutcome::Changed
        );
        assert!(m2.get("nonce").is_none());
    }

    #[test]
    fn provides_context_menu_items_for_message_and_channel() {
        pv_core::i18n::set_manual_language(Some("en"));
        let plugin = MessageLogger;
        let msg_items = plugin.context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::Message,
            id: Some(12345),
            secondary_id: None,
        });
        assert_eq!(msg_items.len(), 3);
        assert_eq!(msg_items[0].label, "Toggle Deleted Highlight");
        assert_eq!(msg_items[1].label, "View Edit History");
        assert_eq!(msg_items[2].label, "Clear Message History");
        assert!(msg_items[2].danger);

        let ch_items = plugin.context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::Channel,
            id: Some(67890),
            secondary_id: None,
        });
        assert_eq!(ch_items.len(), 1);
        assert_eq!(ch_items[0].label, "Clear Message Log");
        assert!(ch_items[0].danger);
    }

    #[test]
    fn preserves_uncached_delete_and_seeds_uncached_update() {
        let mut cfg = Config::default();
        cfg.set_enabled("messageLogger", true);
        let mut state = HostState::new(cfg);
        let chain = Chain::new(vec![Box::new(MessageLogger)]);

        // Uncached REST-history message deleted before any MESSAGE_CREATE was seen.
        let mut del_uncached = json!({ "id": "m_rest_1", "channel_id": "c1" });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_DELETE", &mut del_uncached),
            ChainOutcome::Drop
        );

        // Uncached REST-history message edited once, then edited again -> inlineEdits triggers.
        let mut upd1 = json!({
            "id": "m_rest_2",
            "channel_id": "c1",
            "content": "first seen edit",
            "edited_timestamp": "2026-12-20T00:00:00Z",
            "author": { "id": "u9", "bot": false }
        });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_UPDATE", &mut upd1),
            ChainOutcome::Pass
        );
        let mut upd2 = json!({
            "id": "m_rest_2",
            "channel_id": "c1",
            "content": "second edit",
            "edited_timestamp": "2026-12-20T00:01:00Z",
            "author": { "id": "u9", "bot": false }
        });
        assert_eq!(
            chain.run_dispatch(&mut state, "MESSAGE_UPDATE", &mut upd2),
            ChainOutcome::Changed
        );
        assert!(upd2["content"]
            .as_str()
            .unwrap()
            .contains("first seen edit"));
    }
}
