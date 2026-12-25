use super::*;
use crate::embedded::mcp::test_support::{self, StubResponse, StubServer};
use crate::embedded::mcp::{
    approval, catalog, http, mcp_state, token, ApprovalStatus, McpConfig, McpMode, McpState,
    PendingApproval, RiskLevel,
};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const CH: &str = "111111111111111111";
const MSG: &str = "222222222222222222";
const GUILD: &str = "333333333333333333";
const USER: &str = "444444444444444444";

fn tool(name: &str) -> &'static catalog::ToolDef {
    catalog::catalog().tool(name).unwrap()
}

fn prepared(name: &str, args: Value) -> Value {
    let (a, _) = validate_and_prepare(tool(name), &args).unwrap();
    a
}

fn built(name: &str, args: Value) -> BuiltRequest {
    let a = prepared(name, args);
    build_request(tool(name), &a).unwrap()
}

fn validation_error(name: &str, args: Value) -> (String, String) {
    let e = validate_and_prepare(tool(name), &args).unwrap_err();
    (e.code, e.message)
}

#[test]
fn validation_rejects_bad_input_and_fills_defaults() {
    // Missing required field.
    let (code, msg) = validation_error("send_message", json!({"content": "hi"}));
    assert_eq!(code, "validation_error");
    assert_eq!(msg, "channel_id: Field required");

    // Extra input.
    let (_, msg) = validation_error(
        "send_message",
        json!({"channel_id": CH, "content": "hi", "bogus": 1}),
    );
    assert_eq!(msg, "bogus: Extra inputs are not permitted");

    // Snowflake shape.
    let (code, _) = validation_error(
        "send_message",
        json!({"channel_id": "123", "content": "hi"}),
    );
    assert_eq!(code, "validation_error");

    // send_message needs a payload.
    let (_, msg) = validation_error("send_message", json!({"channel_id": CH}));
    assert!(msg.contains("Provide at least one of content"));

    // Uploads are rejected.
    let (code, _) = validation_error(
        "send_message",
        json!({"channel_id": CH, "attachment_paths": ["C:/tmp/a.txt"]}),
    );
    assert_eq!(code, "upload_rejected");

    // Embed limits.
    let many: Vec<Value> = (0..11).map(|_| json!({"title": "x"})).collect();
    let (_, msg) = validation_error("send_message", json!({"channel_id": CH, "embeds": many}));
    assert!(msg.contains("at most 10 embeds"));
    let huge = "x".repeat(6001);
    let (_, msg) = validation_error(
        "send_message",
        json!({"channel_id": CH, "embeds": [{"description": huge}]}),
    );
    assert!(msg.contains("Discord allows 6000"));

    // edit_message needs something to change.
    let (_, msg) = validation_error("edit_message", json!({"channel_id": CH, "message_id": MSG}));
    assert!(msg.contains("Provide content, embeds or suppress_embeds"));

    // update_channel require message from catalog body op.
    let (_, msg) = validation_error("update_channel", json!({"channel_id": CH}));
    assert_eq!(msg, "Provide at least one channel field to change");

    // list_messages cursors are exclusive.
    let (_, msg) = validation_error(
        "list_messages",
        json!({"channel_id": CH, "before": MSG, "after": MSG}),
    );
    assert!(msg.contains("Use only one of before, after or around"));

    // create_group_dm recipient limits.
    let (_, msg) = validation_error("create_group_dm", json!({"user_ids": ["abc"]}));
    assert!(msg.contains("snowflake"));
    let too_many: Vec<String> = (0..10).map(|i| format!("44444444444444444{i}")).collect();
    let (_, msg) = validation_error("create_group_dm", json!({"user_ids": too_many}));
    assert!(msg.contains("at most 9"));

    // Scheduled events: external needs a location; stage/voice need channel_id.
    let (_, msg) = validation_error(
        "create_scheduled_event",
        json!({
            "guild_id": GUILD,
            "name": "Event",
            "scheduled_start_time": "2027-01-01T12:00:00Z",
            "entity_type": 3
        }),
    );
    assert!(msg.contains("entity_metadata"));
    let (_, msg) = validation_error(
        "create_scheduled_event",
        json!({
            "guild_id": GUILD,
            "name": "Event",
            "scheduled_start_time": "2027-01-01T12:00:00",
            "entity_type": 2
        }),
    );
    assert!(msg.contains("channel_id"));

    // reorder_guild_roles position validation.
    let (_, msg) = validation_error(
        "reorder_guild_roles",
        json!({"guild_id": GUILD, "positions": [{"id": "bad", "position": 1}]}),
    );
    assert!(msg.contains("positions.0.id"));
    let (_, msg) = validation_error(
        "reorder_guild_roles",
        json!({"guild_id": GUILD, "positions": [{"id": "555555555555555555", "position": -1}]}),
    );
    assert!(msg.contains("position"));

    // set_custom_status emoji exclusivity; expires_at passes through as-is.
    let (_, msg) = validation_error(
        "set_custom_status",
        json!({"emoji_name": "wave", "emoji_id": "555555555555555555"}),
    );
    assert!(msg.contains("at most one of emoji_name and emoji_id"));
    let args = prepared(
        "set_custom_status",
        json!({"text": "hi", "expires_at": "2027-01-01T12:00:00+08:00"}),
    );
    assert_eq!(args["expires_at"], "2027-01-01T12:00:00+08:00");

    // Defaults filled in and dry_run stripped.
    let args = prepared("list_messages", json!({"channel_id": CH}));
    assert_eq!(args["limit"], 50);
    assert!(args.get("dry_run").is_none());
    assert!(args.get("response_max_bytes").is_none());
}

#[test]
fn builds_special_and_generic_requests() {
    let send = built(
        "send_message",
        json!({
            "channel_id": CH,
            "content": "hello",
            "suppress_embeds": true,
            "reply_to_message_id": MSG,
            "embeds": [{"title": "t"}],
            "allowed_mentions": {"parse": []}
        }),
    );
    assert_eq!(send.method, "POST");
    assert_eq!(send.path, format!("/channels/{CH}/messages"));
    let body = send.body.as_ref().unwrap();
    assert_eq!(body["content"], "hello");
    assert_eq!(body["tts"], false);
    assert!(body["nonce"].as_str().is_some_and(|n| !n.is_empty()));
    assert_eq!(body["flags"], 4);
    assert_eq!(body["message_reference"]["type"], 0);
    assert_eq!(body["message_reference"]["message_id"], MSG);
    assert_eq!(body["message_reference"]["channel_id"], CH);
    assert_eq!(body["message_reference"]["fail_if_not_exists"], false);
    assert_eq!(body["embeds"][0]["title"], "t");
    assert_eq!(body["allowed_mentions"]["parse"], json!([]));

    let edit = built(
        "edit_message",
        json!({"channel_id": CH, "message_id": MSG, "content": "new", "suppress_embeds": false}),
    );
    assert_eq!(edit.method, "PATCH");
    assert_eq!(edit.path, format!("/channels/{CH}/messages/{MSG}"));
    assert_eq!(edit.body.as_ref().unwrap()["flags"], 0);

    let fwd = built(
        "forward_message",
        json!({
            "channel_id": CH,
            "message_id": MSG,
            "source_channel_id": "555555555555555555",
            "content": "fw"
        }),
    );
    let fbody = fwd.body.as_ref().unwrap();
    assert_eq!(fbody["message_reference"]["type"], 1);
    assert_eq!(fbody["message_reference"]["message_id"], MSG);
    assert_eq!(
        fbody["message_reference"]["channel_id"],
        "555555555555555555"
    );
    assert!(fbody["nonce"].as_str().is_some());

    let thread = built(
        "create_thread",
        json!({
            "channel_id": CH,
            "name": "Topic",
            "message_content": "first post",
            "applied_tags": ["555555555555555555"]
        }),
    );
    assert_eq!(thread.method, "POST");
    assert_eq!(thread.path, format!("/channels/{CH}/threads"));
    let tbody = thread.body.as_ref().unwrap();
    assert_eq!(tbody["name"], "Topic");
    assert_eq!(tbody["type"], 11);
    assert_eq!(tbody["auto_archive_duration"], 1440);
    assert_eq!(tbody["rate_limit_per_user"], 0);
    assert_eq!(tbody["invitable"], true);
    assert_eq!(tbody["message"]["content"], "first post");
    assert_eq!(tbody["applied_tags"][0], "555555555555555555");

    let dm = built(
        "create_group_dm",
        json!({"user_ids": [USER, " 555555555555555555 "], "name": "group"}),
    );
    assert_eq!(dm.path, "/users/@me/channels");
    assert_eq!(
        dm.body.as_ref().unwrap()["recipients"],
        json!([USER, "555555555555555555"])
    );
    assert_eq!(dm.body.as_ref().unwrap()["name"], "group");

    let event = built(
        "create_scheduled_event",
        json!({
            "guild_id": GUILD,
            "name": "Party",
            "scheduled_start_time": "2027-01-01T12:00:00Z",
            "entity_type": 3,
            "entity_metadata": {"location": "Somewhere"},
            "description": "desc"
        }),
    );
    assert_eq!(event.path, format!("/guilds/{GUILD}/scheduled-events"));
    let ebody = event.body.as_ref().unwrap();
    assert_eq!(ebody["name"], "Party");
    assert_eq!(ebody["entity_type"], 3);
    assert_eq!(ebody["entity_metadata"]["location"], "Somewhere");
    assert_eq!(ebody["privacy_level"], 2);
    assert_eq!(ebody["scheduled_start_time"], "2027-01-01T12:00:00Z");

    let members = built(
        "list_guild_members",
        json!({"guild_id": GUILD, "limit": 25, "after": USER}),
    );
    assert_eq!(members.method, "GET");
    assert_eq!(members.path, format!("/guilds/{GUILD}/members"));
    assert_eq!(
        members.query,
        vec![
            ("limit".to_string(), "25".to_string()),
            ("after".to_string(), USER.to_string())
        ]
    );
    assert_eq!(members.list_members_limit, Some(25));

    let roles = built(
        "reorder_guild_roles",
        json!({
            "guild_id": GUILD,
            "positions": [{"id": "555555555555555555", "position": 2}],
            "audit_reason": "reorder"
        }),
    );
    assert_eq!(roles.method, "PATCH");
    assert_eq!(roles.path, format!("/guilds/{GUILD}/roles"));
    assert_eq!(roles.body.as_ref().unwrap()[0]["id"], "555555555555555555");
    assert_eq!(roles.body.as_ref().unwrap()[0]["position"], 2);
    assert_eq!(roles.audit_reason.as_deref(), Some("reorder"));

    let msgs = built(
        "list_messages",
        json!({"channel_id": CH, "limit": 10, "before": MSG}),
    );
    assert_eq!(msgs.method, "GET");
    assert_eq!(
        msgs.query,
        vec![
            ("limit".to_string(), "10".to_string()),
            ("before".to_string(), MSG.to_string())
        ]
    );

    let status = built(
        "set_custom_status",
        json!({
            "text": "busy",
            "emoji_name": "wave",
            "expires_at": "2027-01-01T12:00:00Z"
        }),
    );
    assert_eq!(status.method, "PATCH");
    assert_eq!(status.path, "/users/@me/settings");
    let sbody = status.body.as_ref().unwrap();
    assert_eq!(sbody["custom_status"]["text"], "busy");
    assert_eq!(sbody["custom_status"]["emoji_name"], "wave");
    assert_eq!(
        sbody["custom_status"]["expires_at"],
        "2027-01-01T12:00:00Z"
    );

    let cleared = built("set_custom_status", json!({}));
    assert_eq!(
        cleared.body.as_ref().unwrap(),
        &json!({"custom_status": null})
    );

    let react = built(
        "add_reaction",
        json!({"channel_id": CH, "message_id": MSG, "emoji": "👍", "burst": true}),
    );
    assert_eq!(react.method, "PUT");
    assert_eq!(
        react.path,
        format!("/channels/{CH}/messages/{MSG}/reactions/%F0%9F%91%8D/@me")
    );
    assert_eq!(react.query, vec![("type".to_string(), "1".to_string())]);

    let custom = built(
        "add_reaction",
        json!({"channel_id": CH, "message_id": MSG, "emoji": "party:555555555555555555"}),
    );
    assert_eq!(
        custom.path,
        format!("/channels/{CH}/messages/{MSG}/reactions/party:555555555555555555/@me")
    );
    assert!(custom.query.is_empty());

    let remove = built(
        "remove_own_reaction",
        json!({"channel_id": CH, "message_id": MSG, "emoji": "555555555555555555"}),
    );
    assert_eq!(
        remove.path,
        format!("/channels/{CH}/messages/{MSG}/reactions/_:555555555555555555/0/@me")
    );

    let list_react = built(
        "list_reactions",
        json!({"channel_id": CH, "message_id": MSG, "emoji": "👍", "limit": 10}),
    );
    assert_eq!(list_react.method, "GET");
    assert_eq!(list_react.query, vec![("limit".to_string(), "10".to_string())]);

    let update = built(
        "update_channel",
        json!({"channel_id": CH, "name": "renamed", "audit_reason": "tidy up / rename"}),
    );
    assert_eq!(update.method, "PATCH");
    assert_eq!(update.body.as_ref().unwrap(), &json!({"name": "renamed"}));
    assert_eq!(update.audit_reason.as_deref(), Some("tidy up / rename"));

    // Emoji path helpers.
    assert_eq!(emoji_path("👍").unwrap(), "👍");
    assert_eq!(
        emoji_path(":party:555555555555555555:").unwrap(),
        "party:555555555555555555"
    );
    assert_eq!(emoji_path("555555555555555555").unwrap(), "_:555555555555555555");
    assert!(emoji_path("  ").is_err());
}

#[test]
fn local_tools_and_dispatch_guards_work() {
    let _lock = test_support::global_lock();
    test_support::reset_http_globals();
    let mut cfg = McpConfig::default();
    cfg.mode = McpMode::ApiRequest;
    cfg.read_only = false;
    cfg.require_approval = true;
    cfg.allowed_channels = vec![CH.to_string()];
    cfg.allowed_guilds = vec![GUILD.to_string()];
    cfg.allowed_users = vec![USER.to_string()];
    let mut state = McpState::new(cfg);

    // Local: server status.
    let status = dispatch_tool(&mut state, "get_server_status", json!({}), 1_000);
    assert_eq!(status["status"], "ok");
    let data = &status["data"];
    assert_eq!(data["ok"], true);
    assert_eq!(data["tools"]["registered"], 257);
    assert_eq!(data["ui"], "embedded_gpui_no_html");
    assert_eq!(data["embedded_ui"], "embedded_gpui_no_html");
    assert_eq!(data["token"]["configured"], false);
    assert_eq!(data["token"]["bot_tokens_supported"], false);
    assert_eq!(data["mode"]["read_only"], false);
    assert_eq!(data["mode"]["uploads_enabled"], false);
    assert_eq!(data["mode"]["approval_console"]["panel"], "embedded_gpui_approval_panel");
    assert_eq!(data["mode_selected"], "api_request");
    assert_eq!(data["registry"]["total"], 979);

    // Local: registry search/get.
    let search = dispatch_tool(
        &mut state,
        "search_api_endpoints",
        json!({"query": "message", "limit": 5}),
        1_000,
    );
    assert_eq!(search["status"], "ok");
    let total = search["data"]["total"].as_u64().unwrap();
    assert!(total > 5);
    let endpoints = search["data"]["endpoints"].as_array().unwrap();
    assert_eq!(endpoints.len(), 5);
    assert_eq!(search["data"]["has_more"], true);
    let endpoint_id = endpoints[0]["id"].as_str().unwrap().to_string();
    assert!(endpoints[0].get("method").is_some());
    assert!(endpoints[0].get("path").is_some());
    let detail = dispatch_tool(
        &mut state,
        "get_api_endpoint",
        json!({"endpoint_id": endpoint_id}),
        1_000,
    );
    assert_eq!(detail["status"], "ok");
    assert_eq!(detail["data"]["id"], endpoint_id.as_str());
    let missing = dispatch_tool(
        &mut state,
        "get_api_endpoint",
        json!({"endpoint_id": "does.not.exist"}),
        1_000,
    );
    assert_eq!(missing["status"], "error");
    assert_eq!(missing["error"]["code"], "validation_error");

    // Dry run before read-only: no approval, no network.
    state.config.read_only = true;
    let dry = dispatch_tool(
        &mut state,
        "send_message",
        json!({"channel_id": CH, "content": "hi", "dry_run": true}),
        1_010,
    );
    assert_eq!(dry["status"], "dry_run");
    assert_eq!(dry["approval_would_be_required"], true);
    assert_eq!(dry["request"]["path"], format!("/channels/{CH}/messages"));
    assert_eq!(state.pending_count(), 0);

    // Read-only blocks mutations without creating an approval.
    let blocked = dispatch_tool(
        &mut state,
        "send_message",
        json!({"channel_id": CH, "content": "hi"}),
        1_020,
    );
    assert_eq!(blocked["status"], "error");
    assert_eq!(blocked["error"]["code"], "read_only_mode");
    assert_eq!(state.pending_count(), 0);

    // Scope allow-list: channel, guild, user_ids.
    state.config.read_only = false;
    let denied = dispatch_tool(
        &mut state,
        "send_message",
        json!({"channel_id": "999999999999999999", "content": "no"}),
        1_030,
    );
    assert_eq!(denied["error"]["code"], "scope_denied");
    let denied_guild = dispatch_tool(
        &mut state,
        "list_guild_members",
        json!({"guild_id": "999999999999999999"}),
        1_030,
    );
    assert_eq!(denied_guild["error"]["code"], "scope_denied");
    let denied_user = dispatch_tool(
        &mut state,
        "create_group_dm",
        json!({"user_ids": [USER, "999999999999999999"]}),
        1_030,
    );
    assert_eq!(denied_user["error"]["code"], "scope_denied");
    let allowed_group = dispatch_tool(
        &mut state,
        "create_group_dm",
        json!({"user_ids": [USER], "dry_run": true}),
        1_030,
    );
    assert_eq!(allowed_group["status"], "dry_run");

    // Queue an approval and inspect it with local tools.
    let queued = dispatch_tool(
        &mut state,
        "send_message",
        json!({"channel_id": CH, "content": "hello"}),
        1_100,
    );
    assert_eq!(queued["status"], "approval_required");
    let aid = queued["approval_id"].as_str().unwrap().to_string();
    assert!(aid.starts_with("ap_"));
    assert_eq!(queued["requires_typed_confirmation"], false);
    assert_eq!(queued["risk"], "write");
    assert_eq!(queued["console"]["panel"], "embedded_gpui_approval_panel");
    assert!(queued["next_step"].as_str().unwrap().contains(&aid));

    let list = dispatch_tool(&mut state, "list_approvals", json!({}), 1_101);
    assert_eq!(list["status"], "ok");
    assert_eq!(list["data"]["count"], 1);
    let rec = &list["data"]["approvals"][0];
    assert_eq!(rec["approval_id"], aid.as_str());
    assert_eq!(rec["status"], "pending");
    assert_eq!(rec["risk_label"], RiskLevel::Write.label());
    assert_eq!(rec["approval_phrase"], Value::Null);
    assert_eq!(rec["created_at"].as_str().unwrap().len(), 25);
    assert!(rec["args_hash"].as_str().unwrap().starts_with("sha256:"));
    assert_eq!(rec["result"], Value::Null);
    assert_eq!(rec["error"], Value::Null);

    let checked = dispatch_tool(
        &mut state,
        "check_approval",
        json!({"approval_id": aid}),
        1_102,
    );
    assert_eq!(checked["status"], "ok");
    assert_eq!(checked["data"]["status"], "pending");
    assert!(checked["data"]["message"].as_str().unwrap().contains(&aid));
    assert_eq!(checked["data"]["console"]["request_id"], aid.as_str());

    let unknown = dispatch_tool(
        &mut state,
        "check_approval",
        json!({"approval_id": "ap_missing"}),
        1_103,
    );
    assert_eq!(unknown["error"]["code"], "approval_not_found");

    // High-risk approval exposes the typed phrase requirement (opt-in first since
    // sensitive/destructive tools are disabled by default).
    state.config.disabled_tools.remove("delete_message");
    let high = dispatch_tool(
        &mut state,
        "delete_message",
        json!({"channel_id": CH, "message_id": MSG}),
        1_110,
    );
    assert_eq!(high["status"], "approval_required");
    assert_eq!(high["requires_typed_confirmation"], true);
    assert_eq!(high["risk"], "destructive");
    let high_id = high["approval_id"].as_str().unwrap().to_string();
    let high_check = dispatch_tool(
        &mut state,
        "check_approval",
        json!({"approval_id": high_id}),
        1_111,
    );
    assert_eq!(high_check["data"]["approval_phrase"], "APPROVE");

    // Cancel pending request; second cancel fails.
    let cancelled = dispatch_tool(
        &mut state,
        "cancel_approval",
        json!({"approval_id": aid}),
        1_120,
    );
    assert_eq!(cancelled["status"], "ok");
    assert_eq!(cancelled["data"]["status"], "cancelled");
    let again = dispatch_tool(
        &mut state,
        "cancel_approval",
        json!({"approval_id": aid}),
        1_121,
    );
    assert_eq!(again["error"]["code"], "approval_already_decided");

    // Audit log: flat event rows, chronological, redacted.
    let audit = dispatch_tool(&mut state, "get_audit_log", json!({"limit": 50}), 1_130);
    assert_eq!(audit["status"], "ok");
    let entries = audit["data"]["entries"].as_array().unwrap();
    assert!(entries.len() >= 5);
    assert!(entries
        .iter()
        .all(|e| e.get("event").is_some() && e.get("ts").is_some()));
    assert!(entries.iter().all(|e| e.get("action").is_none()));
    let events: Vec<&str> = entries.iter().map(|e| e["event"].as_str().unwrap()).collect();
    assert!(events.contains(&"approval_requested"));
    assert!(events.contains(&"approval_cancelled"));
    assert!(events.contains(&"read_only_blocked"));
    assert!(events.contains(&"scope_denied"));
    let pos_req = events.iter().position(|e| *e == "approval_requested").unwrap();
    let pos_cancel = events.iter().position(|e| *e == "approval_cancelled").unwrap();
    assert!(pos_req < pos_cancel);
    let requested = entries
        .iter()
        .find(|e| e["event"] == "approval_requested")
        .unwrap();
    assert_eq!(requested["tool"], "send_message");
    assert_eq!(requested["args_preview"]["content"], "hello");

    // Rate limit status.
    let rl = dispatch_tool(&mut state, "get_rate_limit_status", json!({}), 1_140);
    assert_eq!(rl["status"], "ok");
    assert!(rl["data"]["routes"].is_array());
    assert_eq!(rl["data"]["global_blocked_for_seconds"], 0.0);

    // Unknown tool.
    let unknown_tool = dispatch_tool(&mut state, "nope", json!({}), 1_150);
    assert_eq!(unknown_tool["error"]["code"], "validation_error");
    assert!(unknown_tool["error"]["message"]
        .as_str()
        .unwrap()
        .contains("Unknown tool"));

    // Invalid response_max_bytes.
    let bad_budget = dispatch_tool(
        &mut state,
        "get_server_status",
        json!({"response_max_bytes": "lots"}),
        1_160,
    );
    assert_eq!(bad_budget["error"]["code"], "validation_error");
    assert_eq!(
        bad_budget["error"]["message"],
        "response_max_bytes must be an integer between 1024 and 16777216"
    );

    // UI Interaction mode runs supported UI tools (no in-process hook in unit tests)
    // and rejects REST-only tools cleanly.
    state.config.mode = McpMode::UiInteraction;
    let ui = dispatch_tool(&mut state, "get_current_user", json!({}), 1_170);
    assert_eq!(ui["error"]["code"], "ui_hook_unavailable");
    let ui_unsup = dispatch_tool(
        &mut state,
        "get_guild_audit_log",
        json!({"guild_id": GUILD}),
        1_171,
    );
    let saved_users = state.config.allowed_users.clone();
    let saved_guilds = state.config.allowed_guilds.clone();
    let saved_channels = state.config.allowed_channels.clone();
    state.config.allowed_users.clear();
    state.config.allowed_guilds.clear();
    state.config.allowed_channels.clear();
    let ui_unsup_no_scope = dispatch_tool(
        &mut state,
        "get_guild_audit_log",
        json!({"guild_id": GUILD}),
        1_171,
    );
    state.config.allowed_users = saved_users;
    state.config.allowed_guilds = saved_guilds;
    state.config.allowed_channels = saved_channels;
    assert_eq!(ui_unsup["error"]["code"], "scope_denied");
    assert_eq!(ui_unsup_no_scope["error"]["code"], "unsupported_in_ui_mode");

    state.config.read_only = false;
    state.config.require_approval = true;
    let ui_app = dispatch_tool(
        &mut state,
        "send_message",
        json!({"channel_id": CH, "content": "ui gate check"}),
        1_172,
    );
    assert_eq!(ui_app["status"], "approval_required");
    test_support::restore_http_globals();
}

#[test]
fn read_tool_executes_through_loopback_stub() {
    let _lock = test_support::global_lock();
    test_support::reset_http_globals();
    let server = StubServer::start(|req| match req.path() {
        "/users/@me" => StubResponse::json(
            200,
            json!({"id": USER, "username": "stub-user", "token": "must-be-redacted"}),
        ),
        "/channels/111111111111111111" => StubResponse::json(
            200,
            json!({"id": CH, "name": "general", "guild_id": GUILD}),
        ),
        "/guilds/333333333333333333/basic" => StubResponse::json(
            200,
            json!({"token": "must-be-redacted", "password": "must-be-redacted", "locale": "en-US"}),
        ),
        _ => StubResponse::json(404, json!({"message": "Unknown Channel"})),
    });
    http::set_base_url_override(Some(server.base_url.clone()));
    token::remember_auth_token(test_support::fake_token());

    let mut cfg = McpConfig::default();
    cfg.mode = McpMode::ApiRequest;
    cfg.read_only = true;
    cfg.allowed_channels = vec![CH.to_string()];
    let mut state = McpState::new(cfg);

    let me = dispatch_tool(&mut state, "get_current_user", json!({}), 1_000);
    assert_eq!(me["status"], "ok");
    assert_eq!(me["tool"], "get_current_user");
    assert_eq!(me["endpoint"], "users.me");
    assert_eq!(me["data"]["username"], "stub-user");
    // Identity snapshot is populated from GET /users/@me.
    let ident = token::identity_snapshot().unwrap();
    assert_eq!(ident["user_id"], USER);
    assert_eq!(ident["username"], "stub-user");

    let chan = dispatch_tool(&mut state, "get_channel", json!({"channel_id": CH}), 1_001);
    assert_eq!(chan["status"], "ok");
    assert_eq!(chan["data"]["name"], "general");

    // Tools marked `redact_response` scrub sensitive keys before reaching the client.
    let settings = dispatch_tool(&mut state, "get_basic_guild", json!({"guild_id": GUILD}), 1_002);
    assert_eq!(settings["status"], "ok");
    assert_eq!(settings["data"]["token"], "[REDACTED]");
    assert_eq!(settings["data"]["password"], "[REDACTED]");
    assert_eq!(settings["data"]["locale"], "en-US");

    // Allow-list blocks reads too.
    let blocked = dispatch_tool(
        &mut state,
        "get_channel",
        json!({"channel_id": "999999999999999999"}),
        1_003,
    );
    assert_eq!(blocked["error"]["code"], "scope_denied");

    let recorded = server.recorded();
    assert_eq!(recorded.len(), 3);
    assert_eq!(recorded[0].method, "GET");
    assert_eq!(
        recorded[0].header("authorization"),
        Some(test_support::fake_token().as_str())
    );
    test_support::restore_http_globals();
}

#[test]
fn discord_error_maps_to_envelope() {
    let _lock = test_support::global_lock();
    test_support::reset_http_globals();
    let server = StubServer::start(|req| match req.path() {
        "/channels/111111111111111111" => {
            StubResponse::json(404, json!({"message": "Unknown Channel", "code": 10003}))
        }
        _ => StubResponse::json(403, json!({"message": "Missing Access", "code": 50001})),
    });
    http::set_base_url_override(Some(server.base_url.clone()));
    token::remember_auth_token(test_support::fake_token());
    let mut cfg = McpConfig::default();
    cfg.mode = McpMode::ApiRequest;
    let mut state = McpState::new(cfg);

    let missing = dispatch_tool(&mut state, "get_channel", json!({"channel_id": CH}), 1_000);
    assert_eq!(missing["status"], "error");
    assert_eq!(missing["error"]["code"], "discord_not_found");
    assert_eq!(missing["error"]["http_status"], 404);
    assert_eq!(missing["response"]["truncated"], false);

    let forbidden = dispatch_tool(
        &mut state,
        "get_channel",
        json!({"channel_id": "555555555555555555"}),
        1_001,
    );
    assert_eq!(forbidden["error"]["code"], "discord_forbidden");
    assert_eq!(forbidden["error"]["http_status"], 403);
    test_support::restore_http_globals();
}

#[test]
fn approval_required_then_direct_execute_when_approval_disabled() {
    let _lock = test_support::global_lock();
    test_support::reset_http_globals();
    let posts = Arc::new(AtomicUsize::new(0));
    let posts_clone = Arc::clone(&posts);
    let server = StubServer::start(move |req| {
        if req.method == "POST" && req.path() == format!("/channels/{CH}/messages") {
            posts_clone.fetch_add(1, AtomicOrdering::SeqCst);
            StubResponse::json(
                201,
                json!({"id": MSG, "channel_id": CH, "content": req.json_body()["content"]}),
            )
        } else {
            StubResponse::json(404, json!({"message": "missing"}))
        }
    });
    http::set_base_url_override(Some(server.base_url.clone()));
    token::remember_auth_token(test_support::fake_token());

    let mut cfg = McpConfig::default();
    cfg.mode = McpMode::ApiRequest;
    cfg.read_only = false;
    cfg.require_approval = true;
    let mut state = McpState::new(cfg);

    // Pending approval path: no HTTP call.
    let queued = dispatch_tool(
        &mut state,
        "send_message",
        json!({"channel_id": CH, "content": "needs approval"}),
        now_secs(),
    );
    assert_eq!(queued["status"], "approval_required");
    assert_eq!(queued["arguments"]["content"], "needs approval");
    assert_eq!(queued["risk_label"], RiskLevel::Write.label());
    assert!(queued["do_not"].as_str().unwrap().contains("Do not retry"));
    assert_eq!(posts.load(AtomicOrdering::SeqCst), 0);
    assert_eq!(server.recorded().len(), 0);

    // Operator disabled approvals: execute directly through the stub.
    state.config.require_approval = false;
    let direct = dispatch_tool(
        &mut state,
        "send_message",
        json!({"channel_id": CH, "content": "direct hello"}),
        now_secs(),
    );
    assert_eq!(direct["status"], "ok");
    assert_eq!(direct["data"]["content"], "direct hello");
    assert_eq!(posts.load(AtomicOrdering::SeqCst), 1);
    let recorded = server.recorded();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].json_body()["content"], "direct hello");
    assert!(recorded[0].json_body()["nonce"].as_str().is_some());
    assert_eq!(
        recorded[0].header("authorization"),
        Some(test_support::fake_token().as_str())
    );
    test_support::restore_http_globals();
}

fn reset_global_state() {
    let mut s = mcp_state().lock().unwrap();
    s.config = McpConfig {
        enabled: false,
        mode: McpMode::ApiRequest,
        bind_port: 38421,
        read_only: false,
        require_approval: true,
        approval_ttl_secs: 300,
        audit_enabled: true,
        allowed_users: vec![],
        allowed_channels: vec![],
        allowed_guilds: vec![],
        disabled_tools: std::collections::HashSet::new(),
        skip_enable_warning: false,
    };
    s.approvals.clear();
    s.approval_order.clear();
    s.audit.clear();
    s.last_error = None;
}

fn wait_for_status(id: &str, done: impl Fn(ApprovalStatus) -> bool) -> PendingApproval {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        {
            let s = mcp_state().lock().unwrap();
            if let Some(req) = s.approvals.get(id) {
                if done(req.status.clone()) {
                    return req.clone();
                }
            }
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for approval {id}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn approval_worker_executes_completes_and_never_replays() {
    let _lock = test_support::global_lock();
    test_support::reset_http_globals();
    reset_global_state();
    let posts = Arc::new(AtomicUsize::new(0));
    let posts_clone = Arc::clone(&posts);
    let deletes = Arc::new(AtomicUsize::new(0));
    let deletes_clone = Arc::clone(&deletes);
    let server = StubServer::start(move |req| {
        if req.method == "POST" && req.path() == format!("/channels/{CH}/messages") {
            posts_clone.fetch_add(1, AtomicOrdering::SeqCst);
            StubResponse::json(
                201,
                json!({"id": MSG, "channel_id": CH, "content": req.json_body()["content"]}),
            )
        } else if req.method == "DELETE"
            && req.path() == format!("/channels/{CH}/messages/{MSG}")
        {
            deletes_clone.fetch_add(1, AtomicOrdering::SeqCst);
            StubResponse {
                status: 204,
                headers: vec![],
                body: String::new(),
            }
        } else {
            StubResponse::json(404, json!({"message": "missing"}))
        }
    });
    http::set_base_url_override(Some(server.base_url.clone()));
    token::remember_auth_token(test_support::fake_token());

    // Queue a write approval, approve it, and run the worker synchronously.
    let queued = {
        let mut s = mcp_state().lock().unwrap();
        dispatch_tool(
            &mut s,
            "send_message",
            json!({"channel_id": CH, "content": "approved hello"}),
            now_secs(),
        )
    };
    assert_eq!(queued["status"], "approval_required");
    let id = queued["approval_id"].as_str().unwrap().to_string();
    {
        let mut s = mcp_state().lock().unwrap();
        let decided = s
            .decide_approval_with_phrase(&id, true, None, now_secs())
            .unwrap();
        assert_eq!(decided.status, ApprovalStatus::Approved);
    }
    approval::run_execution(&id);
    let done = wait_for_status(&id, |st| {
        matches!(st, ApprovalStatus::Completed | ApprovalStatus::Failed)
    });
    assert_eq!(done.status, ApprovalStatus::Completed);
    assert_eq!(done.result.as_ref().unwrap()["content"], "approved hello");
    assert!(done.executed_at.is_some());
    assert_eq!(done.decided_by.as_deref(), Some("embedded-gpui-console"));
    assert_eq!(posts.load(AtomicOrdering::SeqCst), 1);
    let recorded = server.recorded();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].json_body()["content"], "approved hello");
    assert_eq!(
        recorded[0].header("authorization"),
        Some(test_support::fake_token().as_str())
    );

    // Replaying the same approval id does nothing.
    approval::run_execution(&id);
    assert_eq!(posts.load(AtomicOrdering::SeqCst), 1);

    // Audit trail has requested/granted/completed, redacted.
    {
        let s = mcp_state().lock().unwrap();
        let events: Vec<String> = s.audit.iter().map(|e| e.event.clone()).collect();
        assert!(events.contains(&"approval_requested".to_string()));
        assert!(events.contains(&"approval_granted".to_string()));
        assert!(events.contains(&"execution_completed".to_string()));
        let granted = s
            .audit
            .iter()
            .find(|e| e.event == "approval_granted")
            .unwrap();
        assert_eq!(granted.fields["actor"], "embedded-gpui-console");
    }

    // High-risk approval approved through the global helper runs on the
    // background worker thread and requires the typed phrase.
    let queued_high = {
        let mut s = mcp_state().lock().unwrap();
        dispatch_tool(
            &mut s,
            "delete_message",
            json!({"channel_id": CH, "message_id": MSG}),
            now_secs(),
        )
    };
    let high_id = queued_high["approval_id"].as_str().unwrap().to_string();
    assert_eq!(
        approve_global(&high_id, None).unwrap_err(),
        "approval_confirmation_required"
    );
    assert_eq!(
        approve_global(&high_id, Some("APPROVE")).unwrap().status,
        ApprovalStatus::Approved
    );
    let high_done = wait_for_status(&high_id, |st| {
        matches!(st, ApprovalStatus::Completed | ApprovalStatus::Failed)
    });
    assert_eq!(high_done.status, ApprovalStatus::Completed);
    assert_eq!(deletes.load(AtomicOrdering::SeqCst), 1);

    test_support::restore_http_globals();
}

#[test]
fn approval_worker_refuses_tampered_expired_denied_and_orphaned() {
    let _lock = test_support::global_lock();
    test_support::reset_http_globals();
    reset_global_state();
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_clone = Arc::clone(&calls);
    let server = StubServer::start(move |_req| {
        calls_clone.fetch_add(1, AtomicOrdering::SeqCst);
        StubResponse::json(201, json!({"id": MSG}))
    });
    http::set_base_url_override(Some(server.base_url.clone()));
    token::remember_auth_token(test_support::fake_token());

    // Tampered arguments are refused before any HTTP call.
    let tampered_id = {
        let mut s = mcp_state().lock().unwrap();
        let q = dispatch_tool(
            &mut s,
            "send_message",
            json!({"channel_id": CH, "content": "original"}),
            now_secs(),
        );
        let id = q["approval_id"].as_str().unwrap().to_string();
        s.decide_approval_with_phrase(&id, true, None, now_secs())
            .unwrap();
        s.approvals.get_mut(&id).unwrap().arguments["content"] = json!("tampered");
        id
    };
    approval::run_execution(&tampered_id);
    {
        let s = mcp_state().lock().unwrap();
        let rec = &s.approvals[&tampered_id];
        assert_eq!(rec.status, ApprovalStatus::Failed);
        assert_eq!(
            rec.error.as_ref().unwrap()["code"],
            "approval_arguments_tampered"
        );
        assert!(s.audit.iter().any(|e| e.event == "approval_tampered"));
        assert!(!s
            .audit
            .iter()
            .any(|e| e.event == "execution_failed"
                && e.fields["approval_id"] == tampered_id.as_str()));
    }
    assert_eq!(calls.load(AtomicOrdering::SeqCst), 0);

    // Expired approval forced into `approved` never executes.
    let expired_id = {
        let mut s = mcp_state().lock().unwrap();
        let old = now_secs().saturating_sub(400);
        let req = s.create_approval_full(
            "send_message",
            Some("messages.create".to_string()),
            "POST",
            &format!("/channels/{CH}/messages"),
            RiskLevel::Write,
            "Send message".to_string(),
            format!("channel_id={CH}"),
            json!({"channel_id": CH, "content": "late"}),
            old,
        );
        let id = req.id.clone();
        let r = s.approvals.get_mut(&id).unwrap();
        r.status = ApprovalStatus::Approved;
        id
    };
    approval::run_execution(&expired_id);
    {
        let s = mcp_state().lock().unwrap();
        let rec = &s.approvals[&expired_id];
        assert_eq!(rec.status, ApprovalStatus::Expired);
        assert_eq!(rec.error.as_ref().unwrap()["code"], "approval_expired");
        assert!(s
            .audit
            .iter()
            .any(|e| e.event == "approval_expired"
                && e.fields["approval_id"] == expired_id.as_str()));
    }
    assert_eq!(calls.load(AtomicOrdering::SeqCst), 0);

    // Denied approvals are terminal and never execute.
    let denied_id = {
        let mut s = mcp_state().lock().unwrap();
        let q = dispatch_tool(
            &mut s,
            "send_message",
            json!({"channel_id": CH, "content": "deny me"}),
            now_secs(),
        );
        let id = q["approval_id"].as_str().unwrap().to_string();
        let decided = s
            .decide_approval_with_phrase(&id, false, None, now_secs())
            .unwrap();
        assert_eq!(decided.status, ApprovalStatus::Denied);
        id
    };
    approval::run_execution(&denied_id);
    assert_eq!(
        mcp_state().lock().unwrap().approvals[&denied_id].status,
        ApprovalStatus::Denied
    );
    assert_eq!(calls.load(AtomicOrdering::SeqCst), 0);

    // Orphans (approved/executing across restart) fail closed.
    {
        let mut s = mcp_state().lock().unwrap();
        let q = dispatch_tool(
            &mut s,
            "send_message",
            json!({"channel_id": CH, "content": "orphan"}),
            now_secs(),
        );
        let id = q["approval_id"].as_str().unwrap().to_string();
        s.decide_approval_with_phrase(&id, true, None, now_secs())
            .unwrap();
        s.fail_orphaned_executions();
        let rec = &s.approvals[&id];
        assert_eq!(rec.status, ApprovalStatus::Failed);
        assert_eq!(rec.error.as_ref().unwrap()["code"], "server_restarted");
        assert_eq!(rec.error.as_ref().unwrap().as_object().unwrap().len(), 2);
    }
    assert_eq!(calls.load(AtomicOrdering::SeqCst), 0);
    test_support::restore_http_globals();
}

#[test]
fn durable_audit_integration_writes_and_clears() {
    let _lock = test_support::global_lock();
    test_support::reset_http_globals();
    let dir = std::env::temp_dir().join(format!(
        "pv-mcp-durable-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    crate::embedded::mcp::audit::set_audit_dir_override(Some(dir.clone()));
    crate::embedded::mcp::set_audit_file_active(true);

    let mut cfg = McpConfig::default();
    cfg.mode = McpMode::ApiRequest;
    cfg.read_only = false;
    let mut state = McpState::new(cfg);
    let q = dispatch_tool(
        &mut state,
        "send_message",
        json!({"channel_id": CH, "content": "secret content", "token": "leak"}),
        now_secs(),
    );
    assert_eq!(q["status"], "error");
    let q = dispatch_tool(
        &mut state,
        "send_message",
        json!({"channel_id": CH, "content": "durable hello"}),
        now_secs(),
    );
    let aid = q["approval_id"].as_str().unwrap().to_string();
    let rows = state.audit_tail(10);
    assert!(rows.iter().any(|r| r["event"] == "approval_requested" && r["approval_id"] == aid.as_str()));
    assert!(rows.iter().any(|r| r["event"] == "tool_called" && r["tool"] == "send_message"));
    let path = crate::embedded::mcp::audit::audit_path();
    let raw = std::fs::read_to_string(&path).unwrap();
    assert!(raw.contains("approval_requested"));
    assert!(raw.contains("durable hello"));
    crate::embedded::mcp::audit::clear().unwrap();
    assert!(!path.exists());
    crate::embedded::mcp::set_audit_file_active(false);
    crate::embedded::mcp::audit::set_audit_dir_override(None);
    let _ = std::fs::remove_dir_all(&dir);
    test_support::restore_http_globals();
}
