//! Cache, filtering, formatting, and history-modal helpers for MessageLogger.

use super::*;

pub(super) fn cache_key(channel_id: &str, message_id: &str) -> String {
    format!("msg:{channel_id}:{message_id}")
}

pub(super) fn id_in_csv(csv: &str, id: &str) -> bool {
    !id.is_empty()
        && csv
            .split([',', ' ', '\n', '\r'])
            .map(str::trim)
            .any(|x| !x.is_empty() && x == id)
}

pub(super) fn record_channel_meta(host: &mut dyn Host, ch: &Value, fallback_guild_id: Option<&str>) {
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

pub(super) fn channel_guild_and_parent(host: &dyn Host, channel_id: &str) -> (String, String) {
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

pub(super) fn should_ignore_message(host: &dyn Host, d: &Value, cached: Option<&Value>, is_edit: bool) -> bool {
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

pub(super) fn normalize_nonce(host: &mut dyn Host, d: &mut Value) -> bool {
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

pub(super) fn record_message(host: &mut dyn Host, d: &Value) {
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

pub(super) fn handle_update_attachments(old_atts: &[Value], new_atts: &[Value]) -> Vec<Value> {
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

pub(super) fn format_inline_edits(history: &[Value], current_content: &str) -> String {
    let edited_suffix = crate::i18n::tr_ml_edited_suffix();
    let mut parts: Vec<String> = history
        .iter()
        .filter_map(|e| e.get("content").and_then(Value::as_str))
        .map(|c| format!("{c} {edited_suffix}"))
        .collect();
    parts.push(current_content.to_string());
    parts.join("\n")
}

pub(super) const DELETED_EMBED_COLOR: u64 = 0xF04747; // Discord --status-danger red

pub(super) fn format_deleted_content(content: &str, delete_style: &str, collapse_deleted: bool) -> String {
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

pub(super) fn build_deleted_embeds(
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

pub(super) fn collect_logged_messages(host: &dyn Host) -> Vec<Value> {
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

pub(super) fn clear_all_logs(host: &mut dyn Host) -> usize {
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

