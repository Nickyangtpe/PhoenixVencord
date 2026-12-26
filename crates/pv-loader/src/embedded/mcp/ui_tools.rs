//! General-purpose in-process UI MCP tools for AI-driven interaction.
//!
//! Lets an AI agent directly inspect the live Discord Phoenix AccessKit UI
//! snapshot and decide which element to click, focus, scroll, or edit — instead
//! of being restricted to fixed REST-shaped wrapper tools.
//!
//! Exposed tools:
//! - `ui_snapshot`: Read-only snapshot of live cached UI elements (with role
//!   names, action names, focus/selection state, value, placeholder, author_id,
//!   and optional filtering/pagination).
//! - `ui_action`: Dispatches an AccessKit action (`click`, `focus`, `blur`,
//!   `expand`, `collapse`, `scroll_down`, `scroll_up`, `scroll_into_view`,
//!   `set_value`, `show_context_menu`, etc.) on any `node_id` returned by
//!   `ui_snapshot`. Respects `read_only` mode and logs to the MCP audit trail.
//! - `ui_wait_change`: Waits up to `timeout_ms` for the AccessKit `update_count`
//!   to advance past `since_update`, then returns a fresh snapshot summary.

use super::McpState;
use crate::embedded::ui_accesskit::{self, ActionKind, CachedNode};
use serde_json::{json, Value};

/// Returns the JSON-RPC `tools/list` definitions for the generic UI tools.
pub fn tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "ui_snapshot",
            "description": "Read-only snapshot of live in-process UI elements from the Discord Phoenix AccessKit tree. Use this to see what is currently on screen (buttons, links, inputs, messages, labels) before calling ui_action.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "contains": {
                        "type": "string",
                        "description": "Optional case-insensitive substring filter matching name, value, placeholder, or author_id."
                    },
                    "role": {
                        "type": "string",
                        "description": "Optional role filter (e.g. button, link, text_input, multiline_text_input, label, dialog, window)."
                    },
                    "interactive_only": {
                        "type": "boolean",
                        "default": false,
                        "description": "When true, return only elements that advertise at least one AccessKit action."
                    },
                    "limit": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 500,
                        "default": 150
                    },
                    "offset": {
                        "type": "integer",
                        "minimum": 0,
                        "default": 0
                    }
                },
                "additionalProperties": false
            },
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "ui_action",
            "description": "Dispatch an AccessKit action directly on a node_id returned by ui_snapshot (click, focus, blur, expand, collapse, scroll_down, scroll_up, scroll_left, scroll_right, scroll_into_view, set_value, show_context_menu, etc.). Respects MCP read_only mode.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "node_id": {
                        "type": "string",
                        "description": "Target element ID from ui_snapshot (hex '0x...' or decimal)."
                    },
                    "action": {
                        "type": "string",
                        "description": "Action name to dispatch (e.g. click, focus, blur, expand, collapse, scroll_down, scroll_up, scroll_into_view, set_value, show_context_menu)."
                    },
                    "value": {
                        "type": "string",
                        "description": "Text value to supply for set_value."
                    },
                    "wait_ms": {
                        "type": "integer",
                        "minimum": 0,
                        "maximum": 5000,
                        "default": 0,
                        "description": "Optional time (ms) to wait for the UI tree to update after dispatching."
                    }
                },
                "required": ["node_id", "action"],
                "additionalProperties": false
            },
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": false,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "ui_wait_change",
            "description": "Wait until the in-process AccessKit UI update_count advances past since_update (or timeout_ms elapses), useful after clicking or typing.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "since_update": {
                        "type": "integer",
                        "minimum": 0,
                        "description": "Previous update_count from ui_snapshot or ui_action."
                    },
                    "timeout_ms": {
                        "type": "integer",
                        "minimum": 0,
                        "maximum": 10000,
                        "default": 1500
                    }
                },
                "required": ["since_update"],
                "additionalProperties": false
            },
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "ui_scroll",
            "description": "Send an in-process mouse wheel scroll (WM_MOUSEWHEEL) at client coordinates (x, y) on the Discord Phoenix window. Positive delta_y scrolls up; negative scrolls down (e.g. -360). Respects MCP read_only mode.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "x": { "type": "integer", "description": "Client X coordinate (e.g. 36 for the guild rail)." },
                    "y": { "type": "integer", "description": "Client Y coordinate (e.g. 350)." },
                    "delta_y": { "type": "integer", "minimum": -2400, "maximum": 2400, "default": -360 },
                    "steps": { "type": "integer", "minimum": 1, "maximum": 20, "default": 1 },
                    "wait_ms": { "type": "integer", "minimum": 0, "maximum": 5000, "default": 250 }
                },
                "required": ["x", "y"],
                "additionalProperties": false
            },
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": false,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "ui_type",
            "description": "Post UTF-16 characters (WM_CHAR) directly to the focused input in the Discord Phoenix window (for testing autocomplete, search inputs, etc.). Respects MCP read_only mode.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "text": { "type": "string", "minLength": 1, "maxLength": 200 },
                    "wait_ms": { "type": "integer", "minimum": 0, "maximum": 5000, "default": 200 }
                },
                "required": ["text"],
                "additionalProperties": false
            },
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": false,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "ui_key",
            "description": "Post a virtual key tap (WM_KEYDOWN + WM_KEYUP) to the Discord Phoenix window. Supports: escape, enter, tab, backspace, up, down, left, right, space, home, end. Respects MCP read_only mode.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "key": { "type": "string" },
                    "wait_ms": { "type": "integer", "minimum": 0, "maximum": 5000, "default": 150 }
                },
                "required": ["key"],
                "additionalProperties": false
            },
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": false,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "ui_set_draft",
            "description": "Set the active chat composer draft text directly via GPUI RichTextState::replace_range WITHOUT submitting it (safe for testing :emoji / @mention autocomplete). Respects MCP read_only mode.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "text": { "type": "string", "maxLength": 200 },
                    "wait_ms": { "type": "integer", "minimum": 0, "maximum": 5000, "default": 300 }
                },
                "required": ["text"],
                "additionalProperties": false
            },
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": false,
                "openWorldHint": false
            }
        }),
    ]
}

/// Dispatches a `ui_*` tool call if `name` matches; returns `None` otherwise.
pub fn try_dispatch(state: &mut McpState, name: &str, args: &Value) -> Option<Value> {
    match name {
        "ui_snapshot" => Some(handle_snapshot(args)),
        "ui_action" => Some(handle_action(state, args)),
        "ui_wait_change" => Some(handle_wait_change(args)),
        "ui_scroll" => Some(handle_scroll(state, args)),
        "ui_type" => Some(handle_type(state, args)),
        "ui_key" => Some(handle_key(state, args)),
        "ui_set_draft" => Some(handle_set_draft(state, args)),
        _ => None,
    }
}

fn node_to_json(n: &CachedNode, focus_id: u64) -> Value {
    let mut obj = json!({
        "id": format!("{:#x}", n.id),
        "role": ui_accesskit::role_name(n.role),
        "role_code": n.role,
        "name": n.name,
        "actions": ui_accesskit::action_names(n.actions),
    });
    if let Some(m) = obj.as_object_mut() {
        if !n.author_id.is_empty() {
            m.insert("author_id".to_string(), json!(n.author_id));
        }
        if !n.value.is_empty() {
            m.insert("value".to_string(), json!(n.value));
        }
        if !n.placeholder.is_empty() {
            m.insert("placeholder".to_string(), json!(n.placeholder));
        }
        if n.id == focus_id && focus_id != 0 {
            m.insert("focused".to_string(), json!(true));
        }
        if n.selected {
            m.insert("selected".to_string(), json!(true));
        }
        if n.read_only {
            m.insert("read_only".to_string(), json!(true));
        }
        if let Some(b) = n.bounds {
            m.insert(
                "bounds".to_string(),
                json!({
                    "x": (b.x0 * 10.0).round() / 10.0,
                    "y": (b.y0 * 10.0).round() / 10.0,
                    "w": (b.width() * 10.0).round() / 10.0,
                    "h": (b.height() * 10.0).round() / 10.0,
                }),
            );
        }
        if !n.children.is_empty() {
            let kids: Vec<String> = n.children.iter().map(|c| format!("{c:#x}")).collect();
            m.insert("children".to_string(), json!(kids));
        }
    }
    obj
}

fn format_snapshot(nodes: &[CachedNode], focus_id: u64, update_count: u64, args: &Value) -> Value {
    let limit = args
        .get("limit")
        .and_then(Value::as_i64)
        .unwrap_or(150)
        .clamp(1, 500) as usize;
    let offset = args
        .get("offset")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .max(0) as usize;
    let interactive_only = args
        .get("interactive_only")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let contains = args
        .get("contains")
        .and_then(Value::as_str)
        .map(|s| s.to_lowercase())
        .filter(|s| !s.is_empty());
    let role_filter = args
        .get("role")
        .and_then(Value::as_str)
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());

    let mut matched = Vec::new();
    for n in nodes {
        if interactive_only && !n.is_interactive() {
            continue;
        }
        if let Some(ref rf) = role_filter {
            let rn = ui_accesskit::role_name(n.role);
            let code_hex = format!("{:#x}", n.role);
            if rn != rf.as_str() && code_hex != rf.as_str() {
                continue;
            }
        }
        if let Some(ref q) = contains {
            let hit = n.name.to_lowercase().contains(q)
                || n.value.to_lowercase().contains(q)
                || n.placeholder.to_lowercase().contains(q)
                || n.author_id.to_lowercase().contains(q);
            if !hit {
                continue;
            }
        }
        matched.push(n);
    }

    let total_matched = matched.len();
    let page: Vec<Value> = matched
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|n| node_to_json(n, focus_id))
        .collect();
    let returned = page.len();

    json!({
        "status": "ok",
        "tool": "ui_snapshot",
        "data": {
            "hook_installed": ui_accesskit::is_installed(),
            "has_action_handler": ui_accesskit::has_action_handler(),
            "update_count": update_count,
            "focus_node_id": if focus_id != 0 { json!(format!("{focus_id:#x}")) } else { Value::Null },
            "total_cached_nodes": nodes.len(),
            "total_matched": total_matched,
            "offset": offset,
            "returned": returned,
            "elements": page,
        }
    })
}

fn handle_snapshot(args: &Value) -> Value {
    let nodes = ui_accesskit::cached_nodes();
    let focus_id = ui_accesskit::focus_node_id();
    let update_count = ui_accesskit::update_count();
    format_snapshot(&nodes, focus_id, update_count, args)
}

fn handle_action(state: &mut McpState, args: &Value) -> Value {
    if state.config.read_only {
        return json!({
            "status": "error",
            "tool": "ui_action",
            "error": {
                "code": "read_only",
                "message": "MCP server is in read_only mode; ui_action is blocked."
            }
        });
    }

    let raw_id = args.get("node_id").and_then(Value::as_str).unwrap_or("");
    let Some(node_id) = ui_accesskit::parse_node_id(raw_id) else {
        return json!({
            "status": "error",
            "tool": "ui_action",
            "error": {
                "code": "invalid_node_id",
                "message": format!("Invalid node_id '{raw_id}'. Expected hex '0x...' or decimal.")
            }
        });
    };

    let raw_action = args.get("action").and_then(Value::as_str).unwrap_or("");
    let Some(action) = ui_accesskit::parse_action_name(raw_action) else {
        return json!({
            "status": "error",
            "tool": "ui_action",
            "error": {
                "code": "invalid_action",
                "message": format!("Unsupported action '{raw_action}'.")
            }
        });
    };

    let value = args.get("value").and_then(Value::as_str);
    if action == ActionKind::SetValue && value.is_none() {
        return json!({
            "status": "error",
            "tool": "ui_action",
            "error": {
                "code": "missing_value",
                "message": "Action 'set_value' requires a 'value' string argument."
            }
        });
    }

    let wait_ms = args
        .get("wait_ms")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .clamp(0, 5000) as u64;

    let before_update = ui_accesskit::update_count();
    let res = ui_accesskit::dispatch_action(node_id, action, value);
    match res {
        Ok(()) => {
            let after_update = if wait_ms > 0 {
                ui_accesskit::wait_for_update_since(before_update, wait_ms)
            } else {
                ui_accesskit::update_count()
            };
            state.push_audit(
                "ui_action",
                json!({
                    "node_id": format!("{node_id:#x}"),
                    "action": raw_action,
                    "has_value": value.is_some(),
                    "outcome": "ok",
                }),
            );
            json!({
                "status": "ok",
                "tool": "ui_action",
                "data": {
                    "node_id": format!("{node_id:#x}"),
                    "action": raw_action,
                    "before_update": before_update,
                    "after_update": after_update,
                    "changed": after_update > before_update,
                }
            })
        }
        Err(msg) => {
            state.push_audit(
                "ui_action",
                json!({
                    "node_id": format!("{node_id:#x}"),
                    "action": raw_action,
                    "outcome": "error",
                }),
            );
            json!({
                "status": "error",
                "tool": "ui_action",
                "error": {
                    "code": "ui_action_failed",
                    "message": msg
                }
            })
        }
    }
}

fn handle_wait_change(args: &Value) -> Value {
    let since_update = args
        .get("since_update")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let timeout_ms = args
        .get("timeout_ms")
        .and_then(Value::as_i64)
        .unwrap_or(1500)
        .clamp(0, 10_000) as u64;

    let after = ui_accesskit::wait_for_update_since(since_update, timeout_ms);
    json!({
        "status": "ok",
        "tool": "ui_wait_change",
        "data": {
            "since_update": since_update,
            "update_count": after,
            "changed": after > since_update,
            "focus_node_id": match ui_accesskit::focus_node_id() {
                0 => Value::Null,
                id => json!(format!("{id:#x}")),
            },
            "total_cached_nodes": ui_accesskit::stats().2,
        }
    })
}

fn parse_virtual_key(name: &str) -> Option<u16> {
    match name.trim().to_ascii_lowercase().as_str() {
        "backspace" | "bs" => Some(0x08),
        "tab" => Some(0x09),
        "enter" | "return" => Some(0x0D),
        "escape" | "esc" => Some(0x1B),
        "space" => Some(0x20),
        "end" => Some(0x23),
        "home" => Some(0x24),
        "left" => Some(0x25),
        "up" => Some(0x26),
        "right" => Some(0x27),
        "down" => Some(0x28),
        "delete" | "del" => Some(0x2E),
        _ => None,
    }
}

fn read_only_error(tool: &str) -> Value {
    json!({
        "status": "error",
        "tool": tool,
        "error": {
            "code": "read_only",
            "message": format!("MCP server is in read_only mode; {tool} is blocked.")
        }
    })
}

fn handle_scroll(state: &mut McpState, args: &Value) -> Value {
    if state.config.read_only {
        return read_only_error("ui_scroll");
    }
    let x = args.get("x").and_then(Value::as_i64).unwrap_or(36) as i32;
    let y = args.get("y").and_then(Value::as_i64).unwrap_or(350) as i32;
    let delta_y = args
        .get("delta_y")
        .and_then(Value::as_i64)
        .unwrap_or(-360)
        .clamp(-2400, 2400) as i16;
    let steps = args
        .get("steps")
        .and_then(Value::as_i64)
        .unwrap_or(1)
        .clamp(1, 20) as u32;
    let wait_ms = args
        .get("wait_ms")
        .and_then(Value::as_i64)
        .unwrap_or(250)
        .clamp(0, 5000) as u64;

    let before = ui_accesskit::update_count();
    for _ in 0..steps {
        if let Err(msg) = ui_accesskit::scroll_at_client(x, y, delta_y) {
            return json!({
                "status": "error",
                "tool": "ui_scroll",
                "error": { "code": "ui_scroll_failed", "message": msg }
            });
        }
    }
    let after = if wait_ms > 0 {
        ui_accesskit::wake_ui_thread();
        ui_accesskit::wait_for_update_since(before, wait_ms)
    } else {
        ui_accesskit::update_count()
    };
    state.push_audit(
        "ui_scroll",
        json!({ "x": x, "y": y, "delta_y": delta_y, "steps": steps, "outcome": "ok" }),
    );
    json!({
        "status": "ok",
        "tool": "ui_scroll",
        "data": {
            "x": x,
            "y": y,
            "delta_y": delta_y,
            "steps": steps,
            "before_update": before,
            "after_update": after,
            "changed": after > before,
        }
    })
}

fn handle_type(state: &mut McpState, args: &Value) -> Value {
    if state.config.read_only {
        return read_only_error("ui_type");
    }
    let text = args.get("text").and_then(Value::as_str).unwrap_or("");
    if text.is_empty() {
        return json!({
            "status": "error",
            "tool": "ui_type",
            "error": { "code": "missing_text", "message": "Argument 'text' must be a non-empty string." }
        });
    }
    let wait_ms = args
        .get("wait_ms")
        .and_then(Value::as_i64)
        .unwrap_or(200)
        .clamp(0, 5000) as u64;
    let before = ui_accesskit::update_count();
    for ch in text.chars() {
        if let Err(msg) = ui_accesskit::post_char(ch) {
            return json!({
                "status": "error",
                "tool": "ui_type",
                "error": { "code": "ui_type_failed", "message": msg }
            });
        }
    }
    let after = if wait_ms > 0 {
        ui_accesskit::wait_for_update_since(before, wait_ms)
    } else {
        ui_accesskit::update_count()
    };
    state.push_audit(
        "ui_type",
        json!({ "char_count": text.chars().count(), "outcome": "ok" }),
    );
    json!({
        "status": "ok",
        "tool": "ui_type",
        "data": {
            "char_count": text.chars().count(),
            "before_update": before,
            "after_update": after,
            "changed": after > before,
        }
    })
}

fn handle_set_draft(state: &mut McpState, args: &Value) -> Value {
    if state.config.read_only {
        return read_only_error("ui_set_draft");
    }
    let text = args.get("text").and_then(Value::as_str).unwrap_or("");
    let wait_ms = args
        .get("wait_ms")
        .and_then(Value::as_i64)
        .unwrap_or(300)
        .clamp(0, 5000) as u64;
    let before = ui_accesskit::update_count();
    if let Err(msg) = ui_accesskit::dispatch_gpui_composer_set_draft(text) {
        return json!({
            "status": "error",
            "tool": "ui_set_draft",
            "error": { "code": "ui_set_draft_failed", "message": msg }
        });
    }
    let after = if wait_ms > 0 {
        ui_accesskit::wait_for_update_since(before, wait_ms)
    } else {
        ui_accesskit::update_count()
    };
    state.push_audit(
        "ui_set_draft",
        json!({ "char_count": text.chars().count(), "outcome": "ok" }),
    );
    json!({
        "status": "ok",
        "tool": "ui_set_draft",
        "data": {
            "char_count": text.chars().count(),
            "before_update": before,
            "after_update": after,
            "changed": after > before,
        }
    })
}

fn handle_key(state: &mut McpState, args: &Value) -> Value {
    if state.config.read_only {
        return read_only_error("ui_key");
    }
    let raw = args.get("key").and_then(Value::as_str).unwrap_or("");
    let Some(vk) = parse_virtual_key(raw) else {
        return json!({
            "status": "error",
            "tool": "ui_key",
            "error": { "code": "invalid_key", "message": format!("Unsupported key '{raw}'.") }
        });
    };
    let wait_ms = args
        .get("wait_ms")
        .and_then(Value::as_i64)
        .unwrap_or(150)
        .clamp(0, 5000) as u64;
    let before = ui_accesskit::update_count();
    if let Err(msg) = ui_accesskit::post_key_tap(vk) {
        return json!({
            "status": "error",
            "tool": "ui_key",
            "error": { "code": "ui_key_failed", "message": msg }
        });
    }
    let after = if wait_ms > 0 {
        ui_accesskit::wait_for_update_since(before, wait_ms)
    } else {
        ui_accesskit::update_count()
    };
    state.push_audit(
        "ui_key",
        json!({ "key": raw, "vk": vk, "outcome": "ok" }),
    );
    json!({
        "status": "ok",
        "tool": "ui_key",
        "data": {
            "key": raw,
            "vk": vk,
            "before_update": before,
            "after_update": after,
            "changed": after > before,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::embedded::mcp::McpConfig;

    #[test]
    fn parses_supported_virtual_keys() {
        assert_eq!(parse_virtual_key("escape"), Some(0x1B));
        assert_eq!(parse_virtual_key("Enter"), Some(0x0D));
        assert_eq!(parse_virtual_key("backspace"), Some(0x08));
        assert_eq!(parse_virtual_key("unknown_key"), None);
    }

    #[test]
    fn read_only_blocks_scroll_type_and_key() {
        let mut cfg = McpConfig::default();
        cfg.read_only = true;
        let mut state = McpState::new(cfg);
        assert_eq!(
            try_dispatch(&mut state, "ui_scroll", &json!({ "x": 36, "y": 350 })).unwrap()["error"]
                ["code"],
            "read_only"
        );
        assert_eq!(
            try_dispatch(&mut state, "ui_type", &json!({ "text": ":" })).unwrap()["error"]["code"],
            "read_only"
        );
        assert_eq!(
            try_dispatch(&mut state, "ui_key", &json!({ "key": "escape" })).unwrap()["error"]
                ["code"],
            "read_only"
        );
        assert_eq!(
            try_dispatch(&mut state, "ui_set_draft", &json!({ "text": ":a" })).unwrap()["error"]
                ["code"],
            "read_only"
        );
    }

    fn sample_nodes() -> Vec<CachedNode> {
        vec![
            CachedNode {
                id: 0x10,
                role: 0x09,
                actions: 0x03, // click | focus
                name: "General".to_string(),
                author_id: "rail-guild".to_string(),
                ..CachedNode::default()
            },
            CachedNode {
                id: 0x20,
                role: 0x03,
                actions: 0x00, // non-interactive label
                name: "Hello world".to_string(),
                ..CachedNode::default()
            },
            CachedNode {
                id: 0x30,
                role: 0x1f,
                actions: 0x02 | (1 << (ActionKind::SetValue as u32)),
                name: "Message #general".to_string(),
                author_id: "chat-composer".to_string(),
                placeholder: "Write a message".to_string(),
                ..CachedNode::default()
            },
        ]
    }

    #[test]
    fn ui_snapshot_filters_and_formats_elements() {
        let nodes = sample_nodes();

        let all = format_snapshot(&nodes, 0x30, 7, &json!({}));
        assert_eq!(all["status"], "ok");
        assert_eq!(all["data"]["total_matched"], 3);
        assert_eq!(all["data"]["update_count"], 7);
        assert_eq!(all["data"]["focus_node_id"], "0x30");
        assert_eq!(all["data"]["elements"][0]["role"], "button");
        assert_eq!(all["data"]["elements"][0]["actions"], json!(["click", "focus"]));
        assert_eq!(all["data"]["elements"][2]["focused"], true);

        let interactive = format_snapshot(&nodes, 0, 7, &json!({"interactive_only": true}));
        assert_eq!(interactive["data"]["total_matched"], 2);

        let by_role = format_snapshot(&nodes, 0, 7, &json!({"role": "multiline_text_input"}));
        assert_eq!(by_role["data"]["total_matched"], 1);
        assert_eq!(by_role["data"]["elements"][0]["id"], "0x30");

        let by_text = format_snapshot(&nodes, 0, 7, &json!({"contains": "general"}));
        assert_eq!(by_text["data"]["total_matched"], 2);

        let paged = format_snapshot(&nodes, 0, 7, &json!({"offset": 1, "limit": 1}));
        assert_eq!(paged["data"]["total_matched"], 3);
        assert_eq!(paged["data"]["returned"], 1);
        assert_eq!(paged["data"]["elements"][0]["id"], "0x20");
    }

    #[test]
    fn ui_action_enforces_read_only_and_validates_args() {
        let mut ro_cfg = McpConfig::default();
        ro_cfg.read_only = true;
        let mut ro_state = McpState::new(ro_cfg);
        let blocked = try_dispatch(
            &mut ro_state,
            "ui_action",
            &json!({"node_id": "0x10", "action": "click"}),
        )
        .unwrap();
        assert_eq!(blocked["status"], "error");
        assert_eq!(blocked["error"]["code"], "read_only");

        let mut rw_cfg = McpConfig::default();
        rw_cfg.read_only = false;
        let mut state = McpState::new(rw_cfg);
        let bad_id = try_dispatch(
            &mut state,
            "ui_action",
            &json!({"node_id": "not-an-id", "action": "click"}),
        )
        .unwrap();
        assert_eq!(bad_id["error"]["code"], "invalid_node_id");

        let bad_action = try_dispatch(
            &mut state,
            "ui_action",
            &json!({"node_id": "0x10", "action": "teleport"}),
        )
        .unwrap();
        assert_eq!(bad_action["error"]["code"], "invalid_action");

        let missing_val = try_dispatch(
            &mut state,
            "ui_action",
            &json!({"node_id": "0x30", "action": "set_value"}),
        )
        .unwrap();
        assert_eq!(missing_val["error"]["code"], "missing_value");
    }

    #[test]
    fn ui_tools_expose_definitions_and_wait_change() {
        let defs = tool_definitions();
        assert_eq!(defs.len(), 7);
        assert!(defs.iter().any(|d| d["name"] == "ui_snapshot"));
        assert!(defs.iter().any(|d| d["name"] == "ui_action"));
        assert!(defs.iter().any(|d| d["name"] == "ui_wait_change"));
        assert!(defs.iter().any(|d| d["name"] == "ui_scroll"));
        assert!(defs.iter().any(|d| d["name"] == "ui_type"));
        assert!(defs.iter().any(|d| d["name"] == "ui_key"));
        assert!(defs.iter().any(|d| d["name"] == "ui_set_draft"));

        let mut state = McpState::new(McpConfig::default());
        let wait = try_dispatch(
            &mut state,
            "ui_wait_change",
            &json!({"since_update": 0, "timeout_ms": 0}),
        )
        .unwrap();
        assert_eq!(wait["status"], "ok");
        assert_eq!(wait["tool"], "ui_wait_change");
        assert!(try_dispatch(&mut state, "unknown_tool", &json!({})).is_none());
    }
}
