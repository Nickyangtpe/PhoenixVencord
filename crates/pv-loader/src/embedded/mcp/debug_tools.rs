//! In-process read-only debug MCP tools for PhoenixVencord self-inspection.
//!
//! These tools are designed to help local development and debugging without
//! scraping logs or injecting external automation:
//! - `pv_debug_status`: Build number, hook registry summary/entries, active settings page, MCP status.
//! - `pv_debug_logs`: Tail of the in-process MCP audit log (already secret-redacted).
//! - `pv_debug_ui_tree`: Bounded snapshot of cached AccessKit nodes from the running GPUI window.

use super::{audit, McpState};
use crate::embedded::selection::SELECTION;
use crate::embedded::ui_accesskit;
use crate::{build, hook_registry};
use serde_json::{json, Value};

/// Returns the JSON-RPC `tools/list` definitions for the read-only debug tools.
pub fn tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "pv_debug_status",
            "description": "Read-only PhoenixVencord runtime status: build profile, hook registry health/relocations, active settings page, and MCP state.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            },
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "openWorldHint": false
            }
        }),
        json!({
            "name": "pv_debug_logs",
            "description": "Tail recent redacted PhoenixVencord MCP audit events (in-process, read-only).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "limit": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 200,
                        "default": 50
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
            "name": "pv_debug_ui_tree",
            "description": "Bounded read-only snapshot of cached in-process AccessKit nodes (id, role, name, author_id, actions, bounds).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "limit": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 500,
                        "default": 100
                    },
                    "contains": {
                        "type": "string",
                        "description": "Optional case-insensitive filter matching name, author_id, or placeholder."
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
    ]
}

/// Dispatches a `pv_debug_*` tool call if `name` matches; returns `None` otherwise.
pub fn try_dispatch(state: &McpState, name: &str, args: &Value) -> Option<Value> {
    match name {
        "pv_debug_status" => Some(handle_status(state)),
        "pv_debug_logs" => Some(handle_logs(state, args)),
        "pv_debug_ui_tree" => Some(handle_ui_tree(args)),
        _ => None,
    }
}

fn handle_status(state: &McpState) -> Value {
    let prof = build::current();
    let hooks = hook_registry::snapshot();
    let (total, ok, relocated, failed) = hook_registry::summary_counts();
    let hook_entries: Vec<Value> = hooks.iter().map(|h| h.to_json()).collect();
    let active_page = SELECTION
        .current()
        .map(|p| format!("{p:?}"));
    let pending_approvals = state
        .approvals
        .values()
        .filter(|a| a.status == super::ApprovalStatus::Pending)
        .count();

    json!({
        "status": "ok",
        "tool": "pv_debug_status",
        "data": {
            "build_profile": prof.build.as_str(),
            "hooks": {
                "total": total,
                "ok": ok,
                "relocated": relocated,
                "failed": failed,
                "entries": hook_entries,
            },
            "settings": {
                "active_vencord_page": active_page,
            },
            "mcp": {
                "running": super::is_server_running(),
                "port": super::bound_port(),
                "mode": state.config.mode.as_str(),
                "read_only": state.config.read_only,
                "require_approval": state.config.require_approval,
                "pending_approvals": pending_approvals,
                "disabled_tool_count": state.config.disabled_tools.len(),
            },
        }
    })
}

fn handle_logs(state: &McpState, args: &Value) -> Value {
    let limit = args
        .get("limit")
        .and_then(Value::as_i64)
        .unwrap_or(50)
        .clamp(1, 200) as usize;
    let entries = state.audit_tail(limit);
    let file_tail = audit::tail(limit);
    json!({
        "status": "ok",
        "tool": "pv_debug_logs",
        "data": {
            "memory_count": entries.len(),
            "memory_entries": entries,
            "file_tail_count": file_tail.len(),
            "file_tail": file_tail,
        }
    })
}

fn handle_ui_tree(args: &Value) -> Value {
    let limit = args
        .get("limit")
        .and_then(Value::as_i64)
        .unwrap_or(100)
        .clamp(1, 500) as usize;
    let filter = args
        .get("contains")
        .and_then(Value::as_str)
        .map(|s| s.to_lowercase())
        .filter(|s| !s.is_empty());

    let nodes = ui_accesskit::cached_nodes();
    let total_cached = nodes.len();
    let mut out = Vec::new();
    for n in nodes {
        if let Some(ref q) = filter {
            let hit = n.name.to_lowercase().contains(q)
                || n.author_id.to_lowercase().contains(q)
                || n.placeholder.to_lowercase().contains(q);
            if !hit {
                continue;
            }
        }
        out.push(json!({
            "id": format!("{:#x}", n.id),
            "role": n.role,
            "name": n.name,
            "author_id": n.author_id,
            "placeholder": n.placeholder,
            "actions": format!("{:#x}", n.actions),
        }));
        if out.len() >= limit {
            break;
        }
    }
    json!({
        "status": "ok",
        "tool": "pv_debug_ui_tree",
        "data": {
            "hook_installed": ui_accesskit::is_installed(),
            "total_cached_nodes": total_cached,
            "returned": out.len(),
            "nodes": out,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::embedded::mcp::McpConfig;

    #[test]
    fn debug_tools_return_structured_snapshots() {
        let state = McpState::new(McpConfig::default());
        let defs = tool_definitions();
        assert_eq!(defs.len(), 3);

        let st = try_dispatch(&state, "pv_debug_status", &json!({})).unwrap();
        assert_eq!(st["status"], "ok");
        assert!(st["data"]["hooks"]["entries"].is_array());

        let logs = try_dispatch(&state, "pv_debug_logs", &json!({"limit": 10})).unwrap();
        assert_eq!(logs["status"], "ok");
        assert!(logs["data"]["memory_entries"].is_array());

        let tree = try_dispatch(&state, "pv_debug_ui_tree", &json!({"limit": 20})).unwrap();
        assert_eq!(tree["status"], "ok");
        assert!(tree["data"]["nodes"].is_array());

        assert!(try_dispatch(&state, "not_a_debug_tool", &json!({})).is_none());
    }
}
