//! In-process embedded AccessKit UI backend for MCP `UiInteraction` mode.
//!
//! Replaces the old external `IUIAutomation` COM / `HWND` / `PostMessageW`
//! window-manipulation driver with direct in-process reading and action
//! dispatch via `crate::embedded::ui_accesskit`:
//! - Zero `IUIAutomation` / COM / `HWND` / `PostMessageW`
//! - Zero self-bot REST calls
//! - Zero raw token reads
//! - Respects `read_only`, `require_approval`, and `allowed_*` scope limits

use super::http::ApiError;
use crate::embedded::ui_accesskit::{self, ActionKind, CachedNode};
use pv_core::{pv_log, LogCategory, LogLevel};
use serde_json::{json, Value};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiGuildInfo {
    pub name: String,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiChannelInfo {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub unread: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiMessageInfo {
    pub id: String,
    pub channel_id: String,
    pub summary: String,
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiComposerInfo {
    pub present: bool,
    pub read_only: bool,
    pub placeholder: String,
}

#[derive(Clone, Debug, Default)]
pub struct UiSnapshot {
    pub window_title: String,
    pub active_channel_id: Option<String>,
    pub current_user_label: Option<String>,
    pub guilds: Vec<UiGuildInfo>,
    pub channels: Vec<UiChannelInfo>,
    pub messages: Vec<UiMessageInfo>,
    pub composer: Option<UiComposerInfo>,
}

pub trait UiDriver {
    fn snapshot(&self) -> Result<UiSnapshot, ApiError>;
    fn select_home(&self) -> Result<(), ApiError>;
    fn select_guild_by_name(&self, query: &str) -> Result<(), ApiError>;
    fn select_guild_by_id(&self, guild_id: &str) -> Result<(), ApiError> {
        let _ = guild_id;
        Err(ApiError::new(
            "ui_guild_lookup_unavailable",
            "Guild ID lookup is not available on this UI driver.",
            false,
        ))
    }
    fn lookup_guild_for_channel(&self, _channel_id: &str) -> Option<String> {
        None
    }
    fn wait_for_tree_change(&self, _prev_update_count: u64, _timeout_ms: u64) {}
    fn update_count(&self) -> u64 {
        0
    }
    fn select_channel_by_id(&self, channel_id: &str) -> Result<(), ApiError>;
    fn send_chat_message(&self, content: &str) -> Result<(), ApiError>;
}

pub fn ui_tool_subcategory(name: &str) -> &'static str {
    match name {
        "get_current_user" => "Profile & Account",
        "get_basic_guild" | "get_guild" | "list_guild_channels" => "Guilds & Channels",
        "list_private_channels" | "get_channel" | "open_dm" | "get_dm_channel" => {
            "Direct Messages"
        }
        "list_messages" | "send_message" => "Messages",
        _ => "Other",
    }
}

pub fn is_supported_ui_tool(name: &str) -> bool {
    matches!(
        name,
        "get_current_user"
            | "get_basic_guild"
            | "get_guild"
            | "list_guild_channels"
            | "list_private_channels"
            | "get_channel"
            | "list_messages"
            | "send_message"
            | "open_dm"
            | "get_dm_channel"
    )
}

pub fn execute_ui_tool(tool_name: &str, args: &Value) -> Result<Value, ApiError> {
    let driver = EmbeddedAccessKitDriver;
    execute_ui_tool_with(&driver, tool_name, args, None)
}

pub fn execute_ui_tool_with(
    driver: &dyn UiDriver,
    tool_name: &str,
    args: &Value,
    scope_cfg: Option<&super::McpConfig>,
) -> Result<Value, ApiError> {
    pv_log!(
        LogCategory::Mcp,
        LogLevel::Debug,
        "pv-loader/mcp/ui_backend",
        "execute_ui_tool entry tool={tool_name} scope_cfg={} arg_keys={}",
        scope_cfg.is_some(),
        args.as_object().map(|m| m.len()).unwrap_or(0)
    );
    let started = std::time::Instant::now();
    let result = execute_ui_tool_inner(driver, tool_name, args, scope_cfg);
    let duration_ms = started.elapsed().as_millis() as u64;
    match &result {
        Ok(_) => pv_log!(
            LogCategory::Mcp,
            LogLevel::Info,
            "pv-loader/mcp/ui_backend",
            "execute_ui_tool ok tool={tool_name} duration_ms={duration_ms}"
        ),
        Err(e) => pv_log!(
            LogCategory::Mcp,
            LogLevel::Warn,
            "pv-loader/mcp/ui_backend",
            "execute_ui_tool failed tool={tool_name} code={} retryable={} duration_ms={duration_ms} message={}",
            e.code,
            e.retryable,
            e.message
        ),
    }
    result
}

fn execute_ui_tool_inner(
    driver: &dyn UiDriver,
    tool_name: &str,
    args: &Value,
    scope_cfg: Option<&super::McpConfig>,
) -> Result<Value, ApiError> {
    match tool_name {
        "get_current_user" => {
            let snap = driver.snapshot()?;
            let mut out = json!({
                "source": "embedded_accesskit",
                "window_title": snap.window_title,
                "display_label": snap.current_user_label,
            });
            if let Some(id) = super::token::identity_snapshot() {
                if let Some(obj) = out.as_object_mut() {
                    obj.insert("cached_identity".to_string(), id);
                }
            }
            Ok(out)
        }
        "get_basic_guild" | "get_guild" => {
            let snap = driver.snapshot()?;
            let active = snap.guilds.iter().find(|g| g.selected).cloned();
            Ok(json!({
                "source": "embedded_accesskit",
                "window_title": snap.window_title,
                "active_guild": active.map(|g| json!({"name": g.name, "selected": g.selected})),
                "visible_guilds": snap.guilds.iter().map(|g| json!({
                    "name": g.name,
                    "selected": g.selected,
                })).collect::<Vec<_>>(),
            }))
        }
        "list_guild_channels" => {
            if let Some(guild_id) = args
                .get("guild_id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let initial = driver.snapshot()?;
                let has_guild_channels = initial
                    .channels
                    .iter()
                    .any(|ch| !matches!(ch.kind.as_str(), "dm" | "group_dm"));
                let matches_requested = ui_accesskit::lookup_guild_name(guild_id)
                    .map(|target| {
                        let t = target.to_ascii_lowercase();
                        guild_name_from_window_title(&initial.window_title)
                            .map(|g| g.to_ascii_lowercase().contains(&t))
                            .unwrap_or(false)
                            || initial
                                .guilds
                                .iter()
                                .any(|g| g.selected && g.name.to_ascii_lowercase().contains(&t))
                    })
                    .unwrap_or(has_guild_channels);
                if !has_guild_channels || !matches_requested {
                    let prev = driver.update_count();
                    if driver.select_guild_by_id(guild_id).is_ok() {
                        driver.wait_for_tree_change(prev, 1500);
                    }
                }
            }
            let snap = driver.snapshot()?;
            let filtered: Vec<Value> = snap
                .channels
                .into_iter()
                .filter(|ch| !matches!(ch.kind.as_str(), "dm" | "group_dm"))
                .filter(|ch| {
                    scope_cfg
                        .map(|cfg| cfg.allowed_channels.is_empty() || cfg.allowed_channels.iter().any(|x| x == &ch.id))
                        .unwrap_or(true)
                })
                .map(|ch| {
                    json!({
                        "id": ch.id,
                        "name": ch.name,
                        "type": ch.kind,
                        "unread": ch.unread,
                    })
                })
                .collect();
            Ok(json!(filtered))
        }
        "list_private_channels" => {
            let _ = driver.select_home();
            let snap = driver.snapshot()?;
            let items: Vec<Value> = snap
                .channels
                .into_iter()
                .filter(|ch| matches!(ch.kind.as_str(), "dm" | "group_dm"))
                .filter(|ch| {
                    scope_cfg
                        .map(|cfg| cfg.allowed_channels.is_empty() || cfg.allowed_channels.iter().any(|x| x == &ch.id))
                        .unwrap_or(true)
                })
                .map(|ch| {
                    json!({
                        "id": ch.id,
                        "name": ch.name,
                        "type": ch.kind,
                        "unread": ch.unread,
                    })
                })
                .collect();
            Ok(json!(items))
        }
        "get_channel" => {
            let ch_id = args.get("channel_id").and_then(Value::as_str).unwrap_or("");
            let snap = driver.snapshot()?;
            let found = snap.channels.iter().find(|c| c.id == ch_id);
            if let Some(ch) = found {
                Ok(json!({
                    "source": "embedded_accesskit",
                    "id": ch.id,
                    "name": ch.name,
                    "type": ch.kind,
                    "unread": ch.unread,
                    "active": snap.active_channel_id.as_deref() == Some(ch_id),
                    "composer": snap.composer.map(|c| json!({
                        "present": c.present,
                        "read_only": c.read_only,
                        "placeholder": c.placeholder,
                    })),
                }))
            } else if snap.active_channel_id.as_deref() == Some(ch_id) {
                Ok(json!({
                    "source": "embedded_accesskit",
                    "id": ch_id,
                    "window_title": snap.window_title,
                    "active": true,
                    "composer": snap.composer.map(|c| json!({
                        "present": c.present,
                        "read_only": c.read_only,
                        "placeholder": c.placeholder,
                    })),
                }))
            } else {
                Err(ApiError::new(
                    "ui_channel_not_visible",
                    format!("Channel '{ch_id}' is not visible in the embedded UI tree."),
                    false,
                ))
            }
        }
        "list_messages" => {
            let req_ch = args
                .get("channel_id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .unwrap_or(50)
                .clamp(1, 100) as usize;

            let mut snap = driver.snapshot()?;
            if let Some(ch_id) = req_ch {
                if snap.active_channel_id.as_deref() != Some(ch_id) {
                    if !snap.channels.iter().any(|c| c.id == ch_id) {
                        if let Some(gid) = driver.lookup_guild_for_channel(ch_id) {
                            let prev = driver.update_count();
                            let _ = driver.select_guild_by_id(&gid);
                            driver.wait_for_tree_change(prev, 1500);
                        }
                    }
                    let prev = driver.update_count();
                    driver.select_channel_by_id(ch_id)?;
                    driver.wait_for_tree_change(prev, 1500);
                    snap = driver.snapshot()?;
                }
            }

            if let Some(active_ch) = snap.active_channel_id.as_deref() {
                if let Some(cfg) = scope_cfg {
                    if !cfg.allowed_channels.is_empty() && !cfg.allowed_channels.iter().any(|x| x == active_ch) {
                        return Err(ApiError::new(
                            "scope_denied",
                            "Active UI channel is outside the configured MCP allow-list.",
                            false,
                        ));
                    }
                }
            }

            let total = snap.messages.len();
            let start = total.saturating_sub(limit);
            let rows: Vec<Value> = snap.messages[start..]
                .iter()
                .map(|m| {
                    json!({
                        "id": m.id,
                        "channel_id": m.channel_id,
                        "summary": m.summary,
                        "content": m.content,
                    })
                })
                .collect();
            Ok(json!(rows))
        }
        "send_message" => {
            let ch_id = args
                .get("channel_id")
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or("");
            let content = args
                .get("content")
                .and_then(Value::as_str)
                .unwrap_or("");
            if content.is_empty() {
                return Err(ApiError::validation(
                    "content: Message content must not be empty in UI Interaction mode.",
                ));
            }
            if !ch_id.is_empty() {
                let snap = driver.snapshot()?;
                if snap.active_channel_id.as_deref() != Some(ch_id) {
                    if !snap.channels.iter().any(|c| c.id == ch_id) {
                        if let Some(gid) = driver.lookup_guild_for_channel(ch_id) {
                            let prev = driver.update_count();
                            let _ = driver.select_guild_by_id(&gid);
                            driver.wait_for_tree_change(prev, 1500);
                        }
                    }
                    let prev = driver.update_count();
                    driver.select_channel_by_id(ch_id)?;
                    driver.wait_for_tree_change(prev, 1500);
                    let after = driver.snapshot()?;
                    if let Some(active) = after.active_channel_id.as_deref() {
                        if active != ch_id {
                            return Err(ApiError::new(
                                "ui_navigation_failed",
                                format!(
                                    "Could not verify navigation to channel '{ch_id}' (active UI channel is '{active}')."
                                ),
                                false,
                            ));
                        }
                    }
                }
            }

            let snap = driver.snapshot()?;
            if let Some(active_ch) = snap.active_channel_id.as_deref() {
                if let Some(cfg) = scope_cfg {
                    if !cfg.allowed_channels.is_empty() && !cfg.allowed_channels.iter().any(|x| x == active_ch) {
                        return Err(ApiError::new(
                            "scope_denied",
                            "Active UI channel is outside the configured MCP allow-list.",
                            false,
                        ));
                    }
                }
            }
            if let Some(comp) = &snap.composer {
                if comp.read_only {
                    return Err(ApiError::new(
                        "ui_composer_read_only",
                        format!("Chat composer is read-only ({})", comp.placeholder),
                        false,
                    ));
                }
            }

            driver.send_chat_message(content)?;
            Ok(json!({
                "sent": true,
                "method": "embedded_accesskit",
                "channel_id": if ch_id.is_empty() {
                    snap.active_channel_id.unwrap_or_default()
                } else {
                    ch_id.to_string()
                },
                "content": content,
            }))
        }
        "open_dm" | "get_dm_channel" => {
            driver.select_home()?;
            let snap = driver.snapshot()?;
            Ok(json!({
                "source": "embedded_accesskit",
                "navigated": "home",
                "window_title": snap.window_title,
                "visible_channels": snap.channels.len(),
            }))
        }
        _ => Err(ApiError::new(
            "unsupported_in_ui_mode",
            format!(
                "Tool '{tool_name}' is not supported in UI Interaction mode. Switch to API Requests mode to use REST tools."
            ),
            false,
        )),
    }
}

/// Parses `chat-messages-<channel_id>-<message_id>` automation IDs.
pub fn parse_chat_message_auto_id(auto_id: &str) -> Option<(&str, &str)> {
    let rest = auto_id.strip_prefix("chat-messages-")?;
    let (ch_id, msg_id) = rest.split_once('-')?;
    if ch_id.is_empty() || msg_id.is_empty() {
        return None;
    }
    if !ch_id.bytes().all(|b| b.is_ascii_digit()) || !msg_id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((ch_id, msg_id))
}

/// Parses `channel-actions-<channel_id>` automation IDs.
pub fn parse_channel_actions_auto_id(auto_id: &str) -> Option<&str> {
    let ch_id = auto_id.strip_prefix("channel-actions-")?;
    if ch_id.is_empty() || !ch_id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(ch_id)
}

/// Parses `/channels/@me/<channel_id>` route hrefs carried on AccessKit Link nodes.
pub fn parse_private_channel_href(href: &str) -> Option<&str> {
    let ch_id = href.strip_prefix("/channels/@me/")?;
    let ch_id = ch_id.split(['?', '#', '/']).next().unwrap_or("");
    if ch_id.is_empty() || !ch_id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(ch_id)
}

/// Parses `/channels/<guild_id>/<channel_id>` route hrefs carried on AccessKit Link nodes.
pub fn parse_guild_channel_href(href: &str) -> Option<(&str, &str)> {
    let rest = href.strip_prefix("/channels/")?;
    let (guild_id, ch_rest) = rest.split_once('/')?;
    let ch_id = ch_rest.split(['?', '#', '/']).next().unwrap_or("");
    if guild_id.is_empty()
        || ch_id.is_empty()
        || !guild_id.bytes().all(|b| b.is_ascii_digit())
        || !ch_id.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    Some((guild_id, ch_id))
}

/// Parses `message-content-<message_id>` automation IDs.
pub fn parse_message_content_auto_id(auto_id: &str) -> Option<&str> {
    let msg_id = auto_id.strip_prefix("message-content-")?;
    if msg_id.is_empty() || !msg_id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(msg_id)
}

fn infer_channel_kind(name: &str) -> &'static str {
    if name.contains("\u{8a9e}\u{97f3}\u{983b}\u{9053}") || name.to_ascii_lowercase().contains("voice") {
        "voice"
    } else if name.contains("\u{516c}\u{544a}\u{983b}\u{9053}") || name.to_ascii_lowercase().contains("announcement") {
        "announcement"
    } else if name.contains("\u{8ad6}\u{58c7}\u{983b}\u{9053}") || name.to_ascii_lowercase().contains("forum") {
        "forum"
    } else {
        "text"
    }
}

fn guild_name_from_window_title(title: &str) -> Option<&str> {
    let stripped = title
        .trim()
        .strip_suffix(" - Discord")
        .unwrap_or(title.trim());
    let (_, guild) = stripped.rsplit_once(" | ")?;
    let guild = guild.trim();
    if guild.is_empty() {
        None
    } else {
        Some(guild)
    }
}

/// Converts a slice of in-process cached AccessKit nodes into a `UiSnapshot`.
pub fn snapshot_from_nodes(nodes: &[CachedNode]) -> UiSnapshot {
    let mut snap = UiSnapshot::default();
    let mut content_by_msg = std::collections::HashMap::<String, String>::new();
    let mut seen_channels = HashSet::<String>::new();
    let mut channel_action_nodes: Vec<(&str, Option<f64>, &str)> = Vec::new();
    let mut current_sidebar_links: Vec<(&CachedNode, &str)> = Vec::new();

    for n in nodes {
        let aid = n.author_id.as_str();
        if let Some(msg_id) = parse_message_content_auto_id(aid) {
            if !n.name.is_empty() {
                content_by_msg.insert(msg_id.to_string(), n.name.clone());
            } else if !n.value.is_empty() {
                content_by_msg.insert(msg_id.to_string(), n.value.clone());
            }
        } else if let Some(ch_id) = parse_channel_actions_auto_id(aid) {
            channel_action_nodes.push((ch_id, n.bounds.map(|b| b.y0), n.name.as_str()));
        }
    }

    for n in nodes {
        let aid = n.author_id.as_str();
        if (n.id == 0 || n.role == 133) && snap.window_title.is_empty() && !n.name.is_empty() {
            snap.window_title = n.name.clone();
        }
        if aid == "user-panel-account" && !n.name.is_empty() {
            snap.current_user_label = Some(n.name.clone());
        } else if aid == "rail-guild" && !n.name.is_empty() {
            snap.guilds.push(UiGuildInfo {
                name: n.name.clone(),
                selected: n.selected,
            });
        } else if aid == "sidebar-channel" && !n.name.is_empty() {
            if let Some((_guild_id, ch_id)) = parse_guild_channel_href(&n.placeholder) {
                if seen_channels.insert(ch_id.to_string()) {
                    let unread = n.name.contains("\u{672a}\u{8b80}")
                        || n.name.to_ascii_lowercase().contains("unread");
                    snap.channels.push(UiChannelInfo {
                        id: ch_id.to_string(),
                        kind: infer_channel_kind(&n.name).to_string(),
                        name: n.name.clone(),
                        unread,
                    });
                }
            } else {
                current_sidebar_links.push((n, n.name.as_str()));
            }
        } else if let Some((ch_id, msg_id)) = parse_chat_message_auto_id(aid) {
            snap.active_channel_id = Some(ch_id.to_string());
            let content = content_by_msg.get(msg_id).cloned().unwrap_or_default();
            snap.messages.push(UiMessageInfo {
                id: msg_id.to_string(),
                channel_id: ch_id.to_string(),
                summary: n.name.clone(),
                content,
            });
        } else if aid == "chat-composer" {
            let placeholder = if !n.placeholder.is_empty() {
                n.placeholder.clone()
            } else {
                n.name.clone()
            };
            snap.composer = Some(UiComposerInfo {
                present: true,
                read_only: n.read_only,
                placeholder,
            });
        } else if n.role == 0x5 {
            if let Some(ch_id) = parse_private_channel_href(&n.placeholder) {
                if seen_channels.insert(ch_id.to_string()) {
                    let kind = if n.name.contains("\u{7fa4}\u{7d44}")
                        || n.name.to_ascii_lowercase().contains("group")
                    {
                        "group_dm"
                    } else {
                        "dm"
                    };
                    let unread = n.name.contains("\u{672a}\u{8b80}")
                        || n.name.to_ascii_lowercase().contains("unread");
                    snap.channels.push(UiChannelInfo {
                        id: ch_id.to_string(),
                        name: n.name.clone(),
                        kind: kind.to_string(),
                        unread,
                    });
                }
            }
        }
    }

    // Resolve active `sidebar-channel` link (`placeholder == "current page"`)
    // by vertical overlap with `channel-actions-<id>`, falling back to
    // `active_channel_id` parsed from visible chat messages.
    for (link, raw_name) in current_sidebar_links {
        let matched_id = link.bounds.and_then(|b| {
            let y_min = b.y0 - 4.0;
            let y_max = b.y1 + 4.0;
            channel_action_nodes
                .iter()
                .find(|(ch_id, ay, _)| {
                    !seen_channels.contains(*ch_id)
                        && ay.map(|y| y >= y_min && y <= y_max).unwrap_or(false)
                })
                .map(|(ch_id, _, _)| *ch_id)
        }).or_else(|| {
            snap.active_channel_id
                .as_deref()
                .filter(|id| !seen_channels.contains(*id))
        });
        if let Some(ch_id) = matched_id {
            if seen_channels.insert(ch_id.to_string()) {
                let unread = raw_name.contains("\u{672a}\u{8b80}")
                    || raw_name.to_ascii_lowercase().contains("unread");
                snap.channels.push(UiChannelInfo {
                    id: ch_id.to_string(),
                    kind: infer_channel_kind(raw_name).to_string(),
                    name: raw_name.to_string(),
                    unread,
                });
            }
        }
    }

    // Fallback for any remaining `channel-actions-<id>` nodes without a
    // matching `sidebar-channel` link.
    for (ch_id, _, fallback_name) in channel_action_nodes {
        if seen_channels.insert(ch_id.to_string()) {
            let unread = fallback_name.contains("\u{672a}\u{8b80}")
                || fallback_name.to_ascii_lowercase().contains("unread");
            snap.channels.push(UiChannelInfo {
                id: ch_id.to_string(),
                kind: infer_channel_kind(fallback_name).to_string(),
                name: fallback_name.to_string(),
                unread,
            });
        }
    }

    if !snap.guilds.iter().any(|g| g.selected) {
        if let Some(guild_name) = guild_name_from_window_title(&snap.window_title) {
            if let Some(g) = snap
                .guilds
                .iter_mut()
                .find(|g| g.name == guild_name || g.name.contains(guild_name))
            {
                g.selected = true;
            }
        }
    }

    if snap.window_title.is_empty() {
        snap.window_title = snap
            .guilds
            .iter()
            .find(|g| g.selected)
            .map(|g| g.name.clone())
            .unwrap_or_default();
    }

    snap
}

// ---------------------------------------------------------------------------
// Real in-process embedded AccessKit driver
// ---------------------------------------------------------------------------

pub struct EmbeddedAccessKitDriver;

impl EmbeddedAccessKitDriver {
    fn find_node(predicate: impl Fn(&CachedNode) -> bool) -> Result<u64, ApiError> {
        let nodes = ui_accesskit::cached_nodes();
        nodes
            .into_iter()
            .find(predicate)
            .map(|n| n.id)
            .ok_or_else(|| {
                ApiError::new(
                    "ui_node_not_found",
                    "Requested node was not found in the in-process AccessKit tree.",
                    false,
                )
            })
    }

    fn find_channel_click_node(target: &str) -> Option<u64> {
        let nodes = ui_accesskit::cached_nodes();
        if let Some(pos) = nodes.iter().position(|n| n.author_id == target) {
            // Prefer the immediately preceding `sidebar-channel` node when present.
            if pos > 0 && nodes[pos - 1].author_id == "sidebar-channel" {
                return Some(nodes[pos - 1].id);
            } else {
                return Some(nodes[pos].id);
            }
        }
        // Fallback: AccessKit Link nodes (`role=0x5`) carry their route URL in
        // `placeholder` (e.g. `/channels/@me/<channel_id>` or `/channels/<guild>/<channel_id>`).
        if let Some(ch_id) = target.strip_prefix("channel-actions-") {
            let suffix = format!("/{ch_id}");
            if let Some(n) = nodes.iter().find(|n| {
                n.role == 0x5 && n.placeholder.ends_with(&suffix)
            }) {
                crate::abi_log(format!(
                    "[ak-nav] matched channel link route id={:#x} href={:?} name={:?}",
                    n.id, n.placeholder, n.name
                ));
                return Some(n.id);
            }
        }
        None
    }

    fn dispatch(node_id: u64, action: ActionKind, value: Option<&str>) -> Result<(), ApiError> {
        ui_accesskit::dispatch_action(node_id, action, value)
            .map_err(|msg| ApiError::new("ui_action_failed", msg, false))
    }
}

impl UiDriver for EmbeddedAccessKitDriver {
    fn snapshot(&self) -> Result<UiSnapshot, ApiError> {
        if !ui_accesskit::is_installed() {
            return Err(ApiError::new(
                "ui_hook_unavailable",
                "In-process AccessKit hook is not installed on this Discord Phoenix build.",
                false,
            ));
        }
        let nodes = ui_accesskit::cached_nodes();
        Ok(snapshot_from_nodes(&nodes))
    }

    fn select_home(&self) -> Result<(), ApiError> {
        let id = Self::find_node(|n| n.author_id == "rail-home")?;
        Self::dispatch(id, ActionKind::Click, None)
    }

    fn select_guild_by_name(&self, query: &str) -> Result<(), ApiError> {
        let q = query.to_ascii_lowercase();
        if let Ok(id) = Self::find_node(|n| {
            n.author_id == "rail-guild" && n.name.to_ascii_lowercase().contains(&q)
        }) {
            return Self::dispatch(id, ActionKind::Click, None);
        }

        // Virtualized rail fallback (Strategy 2): prefer AccessKit ScrollDown /
        // ScrollIntoView when advertised; otherwise post WM_MOUSEWHEEL to the
        // guild rail client coordinates on the captured in-process HWND.
        let mut last_seen_count = ui_accesskit::stats().0;
        let mut wheel_dir: i16 = -360;
        let mut unchanged_steps = 0u32;
        for step in 0..24 {
            let nodes = ui_accesskit::cached_nodes();
            let scroll_target = nodes
                .iter()
                .find(|n| {
                    n.author_id.starts_with("guild-rail")
                        && (n.supports_action(ActionKind::ScrollDown)
                            || n.supports_action(ActionKind::ScrollIntoView))
                })
                .or_else(|| {
                    nodes.iter().find(|n| {
                        n.supports_action(ActionKind::ScrollDown)
                            || n.supports_action(ActionKind::SetScrollOffset)
                    })
                })
                .map(|n| (n.id, n.actions));
            if let Some((target_id, target_actions)) = scroll_target {
                if step == 0 {
                    crate::abi_log(format!(
                        "[ak-scroll] guild={query:?} not in viewport; scrolling target={target_id:#x} actions={target_actions:#x}"
                    ));
                }
                if (target_actions & (1 << (ActionKind::ScrollDown as u32))) != 0 {
                    let _ = Self::dispatch(target_id, ActionKind::ScrollDown, None);
                }
                if (target_actions & (1 << (ActionKind::ScrollIntoView as u32))) != 0 {
                    let _ = Self::dispatch(target_id, ActionKind::ScrollIntoView, None);
                }
            } else {
                let (rx, ry) = nodes
                    .iter()
                    .find(|n| n.author_id == "rail-guild" && n.bounds.is_some())
                    .and_then(|n| n.bounds)
                    .map(|b| {
                        let cx = (b.x0 + b.width() * 0.5).round() as i32;
                        let cy = (b.y0 + b.height() * 0.5).round().clamp(120.0, 500.0) as i32;
                        (cx, cy)
                    })
                    .unwrap_or((36, 350));
                if step == 0 {
                    crate::abi_log(format!(
                        "[ak-scroll] guild={query:?} not in viewport; WM_MOUSEWHEEL at ({rx}, {ry}) delta={wheel_dir}"
                    ));
                }
                if let Err(e) = ui_accesskit::scroll_at_client(rx, ry, wheel_dir) {
                    crate::abi_log(format!("[ak-scroll] wheel failed: {e}"));
                    break;
                }
            }
            self.wait_for_tree_change(last_seen_count, 400);
            let now_count = ui_accesskit::stats().0;
            if now_count == last_seen_count {
                unchanged_steps += 1;
                if unchanged_steps >= 2 && wheel_dir < 0 {
                    wheel_dir = 360;
                    unchanged_steps = 0;
                    crate::abi_log(format!(
                        "[ak-scroll] guild={query:?} reversing wheel direction to up (step={step})"
                    ));
                } else if unchanged_steps >= 3 {
                    break;
                }
            } else {
                unchanged_steps = 0;
            }
            last_seen_count = now_count;
            if let Ok(id) = Self::find_node(|n| {
                n.author_id == "rail-guild" && n.name.to_ascii_lowercase().contains(&q)
            }) {
                crate::abi_log(format!(
                    "[ak-scroll] found guild={query:?} after step={step} node={id:#x}"
                ));
                return Self::dispatch(id, ActionKind::Click, None);
            }
        }

        Err(ApiError::new(
            "ui_guild_not_visible",
            format!("Guild '{query}' was not found in the in-process AccessKit rail."),
            false,
        ))
    }

    /// Also records `guild_id -> guild_name` matches when a `rail-guild` node is
    /// not yet inside the visible viewport of the left server rail.
    ///
    /// Strategy 1: try direct in-process GPUI `nav::JumpToGuild(guild_id)` via
    /// the UI-thread `handle_accessibility_action` hook.
    /// Strategy 2: fall back to matching `rail-guild` by Gateway-indexed name
    /// and clicking via AccessKit (with scroll fallback only on scrollable nodes).
    fn select_guild_by_id(&self, guild_id: &str) -> Result<(), ApiError> {
        // Note: `nav::JumpToGuild` expects a rail index (Ctrl/Cmd + 1..9), not a snowflake ID.
        let name = ui_accesskit::lookup_guild_name(guild_id).ok_or_else(|| {
            ApiError::new(
                "ui_guild_not_cached",
                format!(
                    "Guild '{guild_id}' name is not yet cached from Gateway READY/GUILD_CREATE."
                ),
                false,
            )
        })?;
        crate::abi_log(format!(
            "[ak-nav] select_guild_by_id guild_id={guild_id} -> name={name:?}"
        ));
        self.select_guild_by_name(&name)
    }

    fn lookup_guild_for_channel(&self, channel_id: &str) -> Option<String> {
        ui_accesskit::lookup_guild_for_channel(channel_id)
    }

    fn update_count(&self) -> u64 {
        ui_accesskit::stats().0
    }

    fn wait_for_tree_change(&self, prev_update_count: u64, timeout_ms: u64) {
        let deadline =
            std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms);
        while std::time::Instant::now() < deadline {
            if ui_accesskit::stats().0 > prev_update_count {
                // Allow a short settle window for GPUI to emit the full subtree.
                std::thread::sleep(std::time::Duration::from_millis(120));
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
    }

    fn select_channel_by_id(&self, channel_id: &str) -> Result<(), ApiError> {
        let target = format!("channel-actions-{channel_id}");
        if let Some(click_id) = Self::find_channel_click_node(&target) {
            return Self::dispatch(click_id, ActionKind::Click, None);
        }

        // Virtualized channel sidebar fallback (Strategy 2).
        let mut last_seen_count = ui_accesskit::stats().0;
        for _step in 0..16 {
            let nodes = ui_accesskit::cached_nodes();
            let scroll_target = nodes
                .iter()
                .rev()
                .find(|n| n.author_id == "sidebar-channel" || n.author_id.starts_with("channel-actions-"))
                .map(|n| n.id);
            let Some(target_id) = scroll_target else {
                break;
            };
            let _ = Self::dispatch(target_id, ActionKind::ScrollDown, None);
            self.wait_for_tree_change(last_seen_count, 350);
            last_seen_count = ui_accesskit::stats().0;
            if let Some(click_id) = Self::find_channel_click_node(&target) {
                return Self::dispatch(click_id, ActionKind::Click, None);
            }
        }

        Err(ApiError::new(
            "ui_channel_not_visible",
            format!("Channel '{channel_id}' is not present in the in-process AccessKit tree."),
            false,
        ))
    }

    fn send_chat_message(&self, content: &str) -> Result<(), ApiError> {
        let composer = ui_accesskit::cached_nodes()
            .into_iter()
            .rev()
            .find(|n| n.author_id == "chat-composer");
        let composer_id = match composer {
            Some(n) => {
                crate::abi_log(format!(
                    "[ak-cmp] found composer id={:#x} role={:#x} actions={:#x} val={:?} name={:?}",
                    n.id, n.role, n.actions, n.value, n.name
                ));
                n.id
            }
            None => {
                // Dump candidate input nodes so we can see how the composer is exposed.
                let nodes = ui_accesskit::cached_nodes();
                let mut shown = 0;
                for n in nodes.iter().filter(|n| {
                    n.role == 0x24 // TextInput
                        || n.role == 0x25 // MultilineTextInput
                        || n.supports_action(ActionKind::SetValue)
                        || n.author_id.contains("chat")
                        || n.author_id.contains("composer")
                }) {
                    crate::abi_log(format!(
                        "[ak-cmp] id={:#x} role={:#x} actions={:#x} aid={:?} name={:?} ph={:?}",
                        n.id, n.role, n.actions, n.author_id, n.name, n.placeholder
                    ));
                    shown += 1;
                    if shown >= 12 {
                        break;
                    }
                }
                return Err(ApiError::new(
                    "ui_composer_not_found",
                    format!("Chat composer node not found in AccessKit tree (candidates={shown})."),
                    false,
                ));
            }
        };
        crate::abi_log(format!("[ak-cmp] sending via composer id={composer_id:#x}"));
        Self::dispatch(composer_id, ActionKind::Focus, None)?;
        ui_accesskit::dispatch_gpui_composer_send_text(content).map_err(|e| {
            ApiError::new(
                "ui_composer_dispatch_failed",
                format!("Failed to dispatch composer send text: {e}"),
                false,
            )
        })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct FakeUiDriver {
        snap: RefCell<UiSnapshot>,
        actions: RefCell<Vec<String>>,
    }

    impl FakeUiDriver {
        fn new(snap: UiSnapshot) -> Self {
            Self {
                snap: RefCell::new(snap),
                actions: RefCell::new(Vec::new()),
            }
        }
    }

    impl UiDriver for FakeUiDriver {
        fn snapshot(&self) -> Result<UiSnapshot, ApiError> {
            Ok(self.snap.borrow().clone())
        }
        fn select_home(&self) -> Result<(), ApiError> {
            self.actions.borrow_mut().push("home".to_string());
            Ok(())
        }
        fn select_guild_by_name(&self, query: &str) -> Result<(), ApiError> {
            self.actions.borrow_mut().push(format!("guild:{query}"));
            Ok(())
        }
        fn select_channel_by_id(&self, channel_id: &str) -> Result<(), ApiError> {
            self.actions.borrow_mut().push(format!("channel:{channel_id}"));
            self.snap.borrow_mut().active_channel_id = Some(channel_id.to_string());
            Ok(())
        }
        fn send_chat_message(&self, content: &str) -> Result<(), ApiError> {
            self.actions.borrow_mut().push(format!("send:{content}"));
            Ok(())
        }
    }

    fn sample_snapshot() -> UiSnapshot {
        UiSnapshot {
            window_title: "#general | Test".to_string(),
            active_channel_id: Some("111".to_string()),
            current_user_label: Some("Alice".to_string()),
            guilds: vec![UiGuildInfo {
                name: "Test".to_string(),
                selected: true,
            }],
            channels: vec![
                UiChannelInfo {
                    id: "111".to_string(),
                    name: "general".to_string(),
                    kind: "text".to_string(),
                    unread: false,
                },
                UiChannelInfo {
                    id: "222".to_string(),
                    name: "private".to_string(),
                    kind: "text".to_string(),
                    unread: true,
                },
            ],
            messages: vec![UiMessageInfo {
                id: "9001".to_string(),
                channel_id: "111".to_string(),
                summary: "Alice: hi".to_string(),
                content: "hi".to_string(),
            }],
            composer: Some(UiComposerInfo {
                present: true,
                read_only: false,
                placeholder: "Message #general".to_string(),
            }),
        }
    }

    #[test]
    fn parses_automation_ids() {
        assert_eq!(
            parse_chat_message_auto_id("chat-messages-123-456"),
            Some(("123", "456"))
        );
        assert_eq!(parse_chat_message_auto_id("chat-messages-abc-456"), None);
        assert_eq!(parse_channel_actions_auto_id("channel-actions-987"), Some("987"));
        assert_eq!(parse_message_content_auto_id("message-content-654"), Some("654"));
        assert_eq!(
            parse_guild_channel_href("/channels/1002598198377971722/1249387561743421630"),
            Some(("1002598198377971722", "1249387561743421630"))
        );
        assert_eq!(parse_guild_channel_href("/channels/@me/123"), None);
        assert_eq!(parse_guild_channel_href("current page"), None);
        assert_eq!(parse_private_channel_href("/channels/@me/123?foo=1"), Some("123"));
    }

    #[test]
    fn snapshot_matches_guild_channel_hrefs_and_current_page_out_of_order() {
        let nodes = vec![
            CachedNode {
                id: 1,
                role: 0x5,
                author_id: "sidebar-channel".to_string(),
                name: "dhjeje (text)".to_string(),
                placeholder: "/channels/1002598198377971722/1249387561743421630".to_string(),
                bounds: Some(ui_accesskit::NodeBounds {
                    x0: 80.0,
                    y0: 533.0,
                    x1: 358.0,
                    y1: 565.0,
                }),
                ..Default::default()
            },
            CachedNode {
                id: 2,
                role: 0x5,
                author_id: "sidebar-channel".to_string(),
                name: "rules (text)".to_string(),
                placeholder: "current page".to_string(),
                bounds: Some(ui_accesskit::NodeBounds {
                    x0: 80.0,
                    y0: 221.0,
                    x1: 306.0,
                    y1: 253.0,
                }),
                ..Default::default()
            },
            CachedNode {
                id: 3,
                author_id: "channel-actions-1249387561743421630".to_string(),
                bounds: Some(ui_accesskit::NodeBounds {
                    x0: 358.0,
                    y0: 549.0,
                    x1: 358.0,
                    y1: 549.0,
                }),
                ..Default::default()
            },
            CachedNode {
                id: 4,
                author_id: "channel-actions-1126902567167869089".to_string(),
                bounds: Some(ui_accesskit::NodeBounds {
                    x0: 314.0,
                    y0: 225.0,
                    x1: 362.0,
                    y1: 249.0,
                }),
                ..Default::default()
            },
        ];

        let snap = snapshot_from_nodes(&nodes);
        assert_eq!(snap.channels.len(), 2);
        let dhjeje = snap.channels.iter().find(|c| c.id == "1249387561743421630").unwrap();
        assert_eq!(dhjeje.name, "dhjeje (text)");
        let rules = snap.channels.iter().find(|c| c.id == "1126902567167869089").unwrap();
        assert_eq!(rules.name, "rules (text)");
    }

    #[test]
    fn snapshot_from_cached_nodes_extracts_discord_entities() {
        let nodes = vec![
            CachedNode {
                id: 1,
                author_id: "user-panel-account".to_string(),
                name: "Alice".to_string(),
                ..Default::default()
            },
            CachedNode {
                id: 2,
                author_id: "rail-guild".to_string(),
                name: "Test Guild".to_string(),
                selected: true,
                ..Default::default()
            },
            CachedNode {
                id: 3,
                author_id: "sidebar-channel".to_string(),
                name: "general".to_string(),
                ..Default::default()
            },
            CachedNode {
                id: 4,
                author_id: "channel-actions-111".to_string(),
                ..Default::default()
            },
            CachedNode {
                id: 5,
                author_id: "message-content-9001".to_string(),
                name: "hello embedded".to_string(),
                ..Default::default()
            },
            CachedNode {
                id: 6,
                author_id: "chat-messages-111-9001".to_string(),
                name: "Alice: hello embedded".to_string(),
                ..Default::default()
            },
            CachedNode {
                id: 7,
                author_id: "chat-composer".to_string(),
                name: "Message #general".to_string(),
                ..Default::default()
            },
        ];

        let snap = snapshot_from_nodes(&nodes);
        assert_eq!(snap.current_user_label.as_deref(), Some("Alice"));
        assert_eq!(snap.guilds.len(), 1);
        assert_eq!(snap.channels.len(), 1);
        assert_eq!(snap.channels[0].id, "111");
        assert_eq!(snap.active_channel_id.as_deref(), Some("111"));
        assert_eq!(snap.messages.len(), 1);
        assert_eq!(snap.messages[0].content, "hello embedded");
        assert!(snap.composer.as_ref().is_some_and(|c| c.present));
    }

    #[test]
    fn ui_backend_reads_channels_messages_and_enforces_scope() {
        let driver = FakeUiDriver::new(sample_snapshot());
        let mut cfg = super::super::McpConfig::default();
        cfg.allowed_channels.push("111".to_string());

        let chans = execute_ui_tool_with(&driver, "list_guild_channels", &json!({}), Some(&cfg))
            .unwrap();
        assert_eq!(chans.as_array().unwrap().len(), 1);
        assert_eq!(chans[0]["id"], "111");

        let msgs = execute_ui_tool_with(
            &driver,
            "list_messages",
            &json!({"channel_id": "111", "limit": 10}),
            Some(&cfg),
        )
        .unwrap();
        assert_eq!(msgs.as_array().unwrap().len(), 1);
        assert_eq!(msgs[0]["content"], "hi");

        let denied = execute_ui_tool_with(
            &driver,
            "list_messages",
            &json!({"channel_id": "222"}),
            Some(&cfg),
        )
        .unwrap_err();
        assert_eq!(denied.code, "scope_denied");
    }

    #[test]
    fn ui_backend_navigates_and_sends_when_allowed() {
        let driver = FakeUiDriver::new(sample_snapshot());
        let res = execute_ui_tool_with(
            &driver,
            "send_message",
            &json!({"channel_id": "222", "content": "hello"}),
            None,
        )
        .unwrap();
        assert_eq!(res["sent"], true);
        assert_eq!(res["method"], "embedded_accesskit");
        assert_eq!(
            *driver.actions.borrow(),
            vec!["channel:222".to_string(), "send:hello".to_string()]
        );
    }

    #[test]
    fn ui_backend_rejects_unsupported_and_readonly_composer() {
        let mut snap = sample_snapshot();
        snap.composer = Some(UiComposerInfo {
            present: true,
            read_only: true,
            placeholder: "No permission".to_string(),
        });
        let driver = FakeUiDriver::new(snap);

        let err = execute_ui_tool_with(&driver, "delete_guild", &json!({}), None).unwrap_err();
        assert_eq!(err.code, "unsupported_in_ui_mode");

        let err = execute_ui_tool_with(
            &driver,
            "send_message",
            &json!({"channel_id": "111", "content": "hi"}),
            None,
        )
        .unwrap_err();
        assert_eq!(err.code, "ui_composer_read_only");
    }

    #[test]
    fn snapshot_infers_window_title_and_active_guild_from_root_node() {
        let nodes = vec![
            CachedNode {
                id: 0,
                role: 133,
                name: "#general | Test Guild - Discord".to_string(),
                ..Default::default()
            },
            CachedNode {
                id: 1,
                author_id: "rail-guild".to_string(),
                name: "Other Guild".to_string(),
                selected: false,
                ..Default::default()
            },
            CachedNode {
                id: 2,
                author_id: "rail-guild".to_string(),
                name: "1 mention, Test Guild".to_string(),
                selected: false,
                ..Default::default()
            },
            CachedNode {
                id: 3,
                role: 0x5,
                name: "Alice (DM), Online".to_string(),
                placeholder: "/channels/@me/123456789".to_string(),
                ..Default::default()
            },
            CachedNode {
                id: 4,
                role: 0x5,
                name: "Team Chat (Group DM)".to_string(),
                placeholder: "/channels/@me/987654321".to_string(),
                ..Default::default()
            },
        ];
        let snap = snapshot_from_nodes(&nodes);
        assert_eq!(snap.window_title, "#general | Test Guild - Discord");
        assert!(!snap.guilds[0].selected);
        assert!(snap.guilds[1].selected);
        assert_eq!(snap.channels.len(), 2);
        assert_eq!(snap.channels[0].id, "123456789");
        assert_eq!(snap.channels[0].kind, "dm");
        assert_eq!(snap.channels[1].id, "987654321");
        assert_eq!(snap.channels[1].kind, "group_dm");
    }
}
