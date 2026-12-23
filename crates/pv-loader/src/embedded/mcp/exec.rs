//! Tool validation, request building, local system tools and dispatch.
//!
//! Reimplements the reference `runtime.dispatch` / `tools_*.py` behavior in
//! Rust: schema validation, dry-run, read-only gate, approval creation and
//! execution of approved tools (including the ten hand-written special tools
//! and the eight local system tools).

use super::catalog::{self, matches_pattern, render_path_template, BodyOp, FieldMap, PathOp, ToolDef};
use super::http::{self, limit_response, resolve_budget, ApiError, DiscordRequest};
use super::redact;
use super::sha256;
use super::token;
use super::{
    mcp_state, ApprovalStatus, McpMode, McpState, PendingApproval, RiskLevel, APPROVAL_PHRASE,
    DEFAULT_RESPONSE_BYTES, HARD_RESPONSE_BYTES, SERVER_VERSION,
};
use pv_core::{pv_log, LogCategory, LogLevel};
use serde_json::{json, Map, Value};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0) != 0.0,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

fn is_null(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null))
}

fn arg_str<'a>(args: &'a Value, name: &str) -> Option<&'a str> {
    args.get(name).and_then(Value::as_str)
}

fn arg_i64(args: &Value, name: &str) -> Option<i64> {
    args.get(name).and_then(Value::as_i64)
}

// ---------------------------------------------------------------------------
// Validation
// ---------------------------------------------------------------------------

fn validate_value(name: &str, desc: &catalog::Desc, value: &Value) -> Result<(), ApiError> {
    if value.is_null() {
        if desc.nullable {
            return Ok(());
        }
        return Err(ApiError::validation(format!(
            "{name}: Input should be a valid {}",
            desc.t
        )));
    }
    match desc.t.as_str() {
        "string" => {
            let Some(s) = value.as_str() else {
                return Err(ApiError::validation(format!(
                    "{name}: Input should be a valid string"
                )));
            };
            let len = s.chars().count();
            if let Some(min) = desc.min_len {
                if len < min {
                    return Err(ApiError::validation(format!(
                        "{name}: String should have at least {min} character{}",
                        if min == 1 { "" } else { "s" }
                    )));
                }
            }
            if let Some(max) = desc.max_len {
                if len > max {
                    return Err(ApiError::validation(format!(
                        "{name}: String should have at most {max} character{}",
                        if max == 1 { "" } else { "s" }
                    )));
                }
            }
            if let Some(pat) = &desc.pattern {
                if !matches_pattern(pat, s) {
                    return Err(ApiError::validation(format!(
                        "{name}: String should match pattern '{pat}'"
                    )));
                }
            }
            if let Some(values) = &desc.enum_values {
                if !values.iter().any(|v| v.as_str() == Some(s)) {
                    return Err(ApiError::validation(format!(
                        "{name}: Input should be one of the allowed values"
                    )));
                }
            }
            if desc.format.as_deref() == Some("iso8601tz") {
                validate_iso8601_tz(name, s)?;
            }
        }
        "integer" => {
            let Some(n) = value.as_i64() else {
                return Err(ApiError::validation(format!(
                    "{name}: Input should be a valid integer"
                )));
            };
            if let Some(min) = desc.min {
                if (n as f64) < min {
                    return Err(ApiError::validation(format!(
                        "{name}: Input should be greater than or equal to {}",
                        min as i64
                    )));
                }
            }
            if let Some(max) = desc.max {
                if (n as f64) > max {
                    return Err(ApiError::validation(format!(
                        "{name}: Input should be less than or equal to {}",
                        max as i64
                    )));
                }
            }
            if let Some(values) = &desc.enum_values {
                if !values.iter().any(|v| v.as_i64() == Some(n)) {
                    return Err(ApiError::validation(format!(
                        "{name}: Input should be one of the allowed values"
                    )));
                }
            }
        }
        "number" => {
            let Some(n) = value.as_f64() else {
                return Err(ApiError::validation(format!(
                    "{name}: Input should be a valid number"
                )));
            };
            if let Some(min) = desc.min {
                if n < min {
                    return Err(ApiError::validation(format!(
                        "{name}: Input should be greater than or equal to {min}"
                    )));
                }
            }
            if let Some(max) = desc.max {
                if n > max {
                    return Err(ApiError::validation(format!(
                        "{name}: Input should be less than or equal to {max}"
                    )));
                }
            }
        }
        "boolean" => {
            if !value.is_boolean() {
                return Err(ApiError::validation(format!(
                    "{name}: Input should be a valid boolean"
                )));
            }
        }
        "array" => {
            let Some(items) = value.as_array() else {
                return Err(ApiError::validation(format!(
                    "{name}: Input should be a valid list"
                )));
            };
            if let Some(min) = desc.min_items {
                if items.len() < min {
                    return Err(ApiError::validation(format!(
                        "{name}: List should have at least {min} item{}",
                        if min == 1 { "" } else { "s" }
                    )));
                }
            }
            if let Some(max) = desc.max_items {
                if items.len() > max {
                    return Err(ApiError::validation(format!(
                        "{name}: List should have at most {max} item{}",
                        if max == 1 { "" } else { "s" }
                    )));
                }
            }
            if let Some(item_desc) = &desc.items {
                for (i, item) in items.iter().enumerate() {
                    validate_value(&format!("{name}.{i}"), item_desc, item)?;
                }
            }
        }
        "object" => {
            let Some(obj) = value.as_object() else {
                return Err(ApiError::validation(format!(
                    "{name}: Input should be a valid dictionary"
                )));
            };
            for req in &desc.required_props {
                if !obj.contains_key(req) {
                    return Err(ApiError::validation(format!(
                        "{name}.{req}: Field required"
                    )));
                }
            }
            for (k, v) in obj {
                if let Some(prop) = desc.props.get(k) {
                    validate_value(&format!("{name}.{k}"), prop, v)?;
                } else if !desc.additional {
                    return Err(ApiError::validation(format!(
                        "{name}.{k}: Extra inputs are not permitted"
                    )));
                }
            }
        }
        "union" => {
            let mut ok = false;
            for variant in &desc.variants {
                if validate_value(name, variant, value).is_ok() {
                    ok = true;
                    break;
                }
            }
            if !ok {
                return Err(ApiError::validation(format!(
                    "{name}: Input should match one of the allowed types"
                )));
            }
        }
        _ => {}
    }
    Ok(())
}

fn validate_iso8601_tz(name: &str, s: &str) -> Result<(), ApiError> {
    if s.chars().count() > 64 {
        return Err(ApiError::validation(format!(
            "{name}: String should have at most 64 characters"
        )));
    }
    let bytes = s.as_bytes();
    let basic = bytes.len() >= 19
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && (bytes[10] == b'T' || bytes[10] == b't' || bytes[10] == b' ')
        && bytes[13] == b':'
        && bytes[16] == b':'
        && bytes[..4].iter().all(|b| b.is_ascii_digit())
        && bytes[5..7].iter().all(|b| b.is_ascii_digit())
        && bytes[8..10].iter().all(|b| b.is_ascii_digit())
        && bytes[11..13].iter().all(|b| b.is_ascii_digit())
        && bytes[14..16].iter().all(|b| b.is_ascii_digit())
        && bytes[17..19].iter().all(|b| b.is_ascii_digit());
    if !basic {
        return Err(ApiError::validation(format!(
            "{name}: timestamp must be ISO 8601 with a timezone"
        )));
    }
    let mut rest = &s[19..];
    if rest.starts_with('.') {
        let digits = rest[1..].bytes().take_while(|b| b.is_ascii_digit()).count();
        if digits == 0 {
            return Err(ApiError::validation(format!(
                "{name}: timestamp must be ISO 8601 with a timezone"
            )));
        }
        rest = &rest[1 + digits..];
    }
    let has_tz = rest.eq_ignore_ascii_case("z")
        || (rest.len() >= 6
            && (rest.starts_with('+') || rest.starts_with('-'))
            && rest.as_bytes()[3] == b':'
            && rest.as_bytes()[1..3].iter().all(|b| b.is_ascii_digit())
            && rest.as_bytes()[4..6].iter().all(|b| b.is_ascii_digit()))
        || (rest.len() == 5
            && (rest.starts_with('+') || rest.starts_with('-'))
            && rest.as_bytes()[1..].iter().all(|b| b.is_ascii_digit()));
    if rest.is_empty() {
        return Err(ApiError::validation(format!(
            "{name}: timestamp must include a timezone"
        )));
    }
    if !has_tz {
        return Err(ApiError::validation(format!(
            "{name}: timestamp must be ISO 8601 with a timezone"
        )));
    }
    Ok(())
}

fn validate_embeds(embeds: &Value) -> Result<(), ApiError> {
    let Some(list) = embeds.as_array() else {
        return Ok(());
    };
    if list.is_empty() {
        return Ok(());
    }
    if list.len() > 10 {
        return Err(ApiError::validation("Discord accepts at most 10 embeds per message"));
    }
    let mut total = 0usize;
    for embed in list {
        let Some(obj) = embed.as_object() else {
            return Err(ApiError::validation("Each embed must be a JSON object"));
        };
        let text_len = |v: Option<&Value>| -> usize {
            match v {
                None | Some(Value::Null) => 0,
                Some(Value::String(s)) => s.chars().count(),
                Some(other) => other.to_string().chars().count(),
            }
        };
        total += text_len(obj.get("title"));
        total += text_len(obj.get("description"));
        total += text_len(obj.get("footer").and_then(|f| f.get("text")));
        total += text_len(obj.get("author").and_then(|a| a.get("name")));
        if let Some(fields) = obj.get("fields").and_then(Value::as_array) {
            for f in fields {
                total += text_len(f.get("name")) + text_len(f.get("value"));
            }
        }
    }
    if total > 6000 {
        return Err(ApiError::validation(format!(
            "Embed text totals {total} characters; Discord allows 6000"
        )));
    }
    Ok(())
}

/// Validates and normalizes tool arguments (fills defaults, strips
/// `dry_run` / `response_max_bytes`). Returns `(args, dry_run)`.
pub fn validate_and_prepare(tool: &ToolDef, raw: &Value) -> Result<(Value, bool), ApiError> {
    let obj = match raw {
        Value::Null => Map::new(),
        Value::Object(map) => map.clone(),
        _ => {
            return Err(ApiError::validation(
                "arguments: Input should be a valid dictionary",
            ))
        }
    };
    for key in obj.keys() {
        if key == "response_max_bytes" {
            continue;
        }
        if !tool.args.iter().any(|a| &a.name == key) {
            return Err(ApiError::validation(format!(
                "{key}: Extra inputs are not permitted"
            )));
        }
    }
    let mut args = Map::new();
    for def in &tool.args {
        if def.name == "response_max_bytes" {
            continue;
        }
        if def.name == "dry_run" {
            continue;
        }
        match obj.get(&def.name) {
            Some(v) => {
                validate_value(&def.name, &def.desc, v)?;
                args.insert(def.name.clone(), v.clone());
            }
            None => {
                if def.required {
                    return Err(ApiError::validation(format!(
                        "{}: Field required",
                        def.name
                    )));
                }
                let default = if def.has_default {
                    def.default.clone()
                } else {
                    Value::Null
                };
                args.insert(def.name.clone(), default);
            }
        }
    }
    let dry_run = obj.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
    if let Some(v) = obj.get("dry_run") {
        if !tool.args.iter().any(|a| a.name == "dry_run") {
            return Err(ApiError::validation(
                "dry_run: Extra inputs are not permitted",
            ));
        }
        if !v.is_boolean() {
            return Err(ApiError::validation(
                "dry_run: Input should be a valid boolean",
            ));
        }
    }

    // Path snowflake parameters (id / *_id) must be digits 5..20.
    let path_template = tool
        .endpoint_id
        .as_deref()
        .and_then(|id| catalog::catalog().registry_get(id))
        .map(|e| e.path.as_str())
        .unwrap_or(tool.path.as_str());
    for name in path_param_names(path_template) {
        if !(name == "id" || name.ends_with("_id")) {
            continue;
        }
        if let Some(v) = args.get(&name) {
            if !v.is_null() {
                let text = match v {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                if !text.bytes().all(|b| b.is_ascii_digit()) || text.len() < 5 || text.len() > 20 {
                    return Err(ApiError::validation(format!(
                        "path parameter {name} must be a snowflake id"
                    )));
                }
            }
        }
    }

    let args_value = Value::Object(args);
    // Extended-tool structural rules.
    if tool.op.extended {
        for group in &tool.op.exclusive {
            let present = group
                .iter()
                .filter(|name| !is_null(args_value.get(name.as_str())))
                .count();
            if present > 1 {
                return Err(ApiError::validation(format!(
                    "Use only one of {}",
                    group.join(", ")
                )));
            }
        }
        if tool.op.before_after_exclusive
            && !is_null(args_value.get("before"))
            && !is_null(args_value.get("after"))
        {
            return Err(ApiError::validation(
                "Use only one pagination cursor: before or after",
            ));
        }
        if tool.op.patch_requires_body && tool.method == "PATCH" && body_is_empty(tool, &args_value) {
            return Err(ApiError::validation("Supply at least one field to update"));
        }
    }
    if let BodyOp::Clean { fields, require } = &tool.op.body {
        if let Some(message) = require {
            let any_present = fields.iter().any(|f| {
                f.arg
                    .as_deref()
                    .is_some_and(|a| !is_null(args_value.get(a)))
            });
            if !any_present {
                return Err(ApiError::validation(message.clone()));
            }
        }
    }

    validate_special(tool, &args_value)?;
    Ok((args_value, dry_run))
}

fn body_is_empty(tool: &ToolDef, args: &Value) -> bool {
    match &tool.op.body {
        BodyOp::Clean { fields, .. } | BodyOp::ExtendedClean { fields } | BodyOp::Fixed { fields } => {
            !fields.iter().any(|f| {
                f.arg
                    .as_deref()
                    .is_some_and(|a| !is_null(args.get(a)))
            })
        }
        BodyOp::Raw { arg } => is_null(args.get(arg.as_str())),
        BodyOp::None => true,
    }
}

fn path_param_names(template: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else {
            break;
        };
        out.push(after[..end].to_string());
        rest = &after[end + 1..];
    }
    out
}

fn is_snowflake_str(s: &str) -> bool {
    s.len() >= 5 && s.len() <= 20 && s.bytes().all(|b| b.is_ascii_digit())
}

fn validate_special(tool: &ToolDef, args: &Value) -> Result<(), ApiError> {
    match tool.name.as_str() {
        "reorder_guild_roles" => {
            let positions = args.get("positions").and_then(Value::as_array);
            if let Some(list) = positions {
                for (index, move_value) in list.iter().enumerate() {
                    let Some(obj) = move_value.as_object() else {
                        return Err(ApiError::validation(format!(
                            "positions[{index}] is invalid: Input should be a valid dictionary"
                        )));
                    };
                    let id = obj.get("id").and_then(Value::as_str).unwrap_or("").trim();
                    if !is_snowflake_str(id) {
                        return Err(ApiError::validation(format!(
                            "positions[{index}] is invalid: id must be a Discord snowflake"
                        )));
                    }
                    let pos = obj.get("position").and_then(Value::as_i64);
                    if !pos.is_some_and(|p| p >= 0) {
                        return Err(ApiError::validation(format!(
                            "positions[{index}] is invalid: position must be an integer >= 0"
                        )));
                    }
                }
            }
        }
        "create_group_dm" => {
            if let Some(list) = args.get("user_ids").and_then(Value::as_array) {
                if list.is_empty() || list.len() > 9 {
                    return Err(ApiError::validation(
                        "user_ids must be a non-empty list of at most 9 snowflakes",
                    ));
                }
                for item in list {
                    let ok = item
                        .as_str()
                        .map(str::trim)
                        .is_some_and(is_snowflake_str);
                    if !ok {
                        return Err(ApiError::validation(
                            "user_ids[] must be a Discord snowflake (digits only)",
                        ));
                    }
                }
            }
        }
        "create_scheduled_event" => {
            let entity_type = arg_i64(args, "entity_type").unwrap_or(0);
            if entity_type == 3 {
                let has_location = args
                    .get("entity_metadata")
                    .and_then(|m| m.get("location"))
                    .is_some_and(|v| !v.is_null());
                if !has_location {
                    return Err(ApiError::validation(
                        "External events (entity_type 3) require entity_metadata={\"location\": \"...\"}",
                    ));
                }
            } else if is_null(args.get("channel_id")) {
                return Err(ApiError::validation(
                    "Stage and voice events require a channel_id",
                ));
            }
        }
        "list_messages" => {
            let count = ["before", "after", "around"]
                .iter()
                .filter(|k| !is_null(args.get(**k)))
                .count();
            if count > 1 {
                return Err(ApiError::validation(
                    "Use only one of before, after or around",
                ));
            }
        }
        "send_message" => {
            if let Some(embeds) = args.get("embeds") {
                validate_embeds(embeds)?;
            }
            let has_content = truthy(args.get("content"));
            let has_embeds = truthy(args.get("embeds"));
            let has_stickers = truthy(args.get("sticker_ids"));
            let has_files = truthy(args.get("attachment_paths"));
            if !(has_content || has_embeds || has_stickers || has_files) {
                return Err(ApiError::validation(
                    "Provide at least one of content, embeds, sticker_ids or attachment_paths",
                ));
            }
            if has_files {
                return Err(ApiError::new(
                    "upload_rejected",
                    "Uploads are disabled; the embedded MCP server has no allowed upload roots.",
                    false,
                ));
            }
        }
        "edit_message" => {
            if let Some(embeds) = args.get("embeds") {
                validate_embeds(embeds)?;
            }
            let has_content = !is_null(args.get("content"));
            let has_embeds = args
                .get("embeds")
                .and_then(Value::as_array)
                .is_some_and(|a| !a.is_empty());
            let has_suppress = !is_null(args.get("suppress_embeds"));
            if !(has_content || has_embeds || has_suppress) {
                return Err(ApiError::validation(
                    "Provide content, embeds or suppress_embeds",
                ));
            }
        }
        "set_custom_status" => {
            if truthy(args.get("emoji_name")) && truthy(args.get("emoji_id")) {
                return Err(ApiError::validation(
                    "Set at most one of emoji_name and emoji_id",
                ));
            }
        }
        _ => {}
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Request building
// ---------------------------------------------------------------------------

pub struct BuiltRequest {
    pub tool: String,
    pub endpoint_id: Option<String>,
    pub method: String,
    pub path: String,
    pub query: Vec<(String, String)>,
    pub body: Option<Value>,
    pub audit_reason: Option<String>,
    pub redact_response: bool,
    pub list_members_limit: Option<usize>,
}

fn value_to_path_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn query_value_string(v: &Value) -> Option<String> {
    match v {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        Value::Bool(b) => Some(if *b { "true".to_string() } else { "false".to_string() }),
        Value::Number(n) => Some(n.to_string()),
        Value::Array(items) => Some(
            items
                .iter()
                .filter_map(query_value_string)
                .collect::<Vec<_>>()
                .join(","),
        ),
        Value::Object(_) => None,
    }
}

/// Emoji path handling from `utils_ids.emoji_path`.
pub fn emoji_path(value: &str) -> Result<String, ApiError> {
    if value.trim().is_empty() {
        return Err(ApiError::validation(
            "emoji must be a unicode emoji or a custom emoji as 'name:id'",
        ));
    }
    let value = value.trim().trim_matches(':');
    let bytes = value.as_bytes();
    if let Some((name, id)) = value.split_once(':') {
        let name_ok = !name.is_empty()
            && name.len() <= 64
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        if name_ok && is_snowflake_str(id) {
            return Ok(value.to_string());
        }
    }
    if is_snowflake_str(value) && bytes.iter().all(|b| b.is_ascii_digit()) {
        return Ok(format!("_:{value}"));
    }
    Ok(value.to_string())
}

fn render_tool_path(tool: &ToolDef, args: &Value) -> Result<String, ApiError> {
    let mut values: Map<String, Value> = Map::new();
    match &tool.op.path {
        PathOp::Map(map) => {
            for m in map {
                let v = args.get(&m.arg).cloned().unwrap_or(Value::Null);
                if m.is_str {
                    values.insert(m.k.clone(), Value::String(value_to_path_string(&v)));
                } else {
                    values.insert(m.k.clone(), v);
                }
            }
            let rendered = render_path_template(&tool.path, &values)
                .map_err(|e| ApiError::validation(format!("{e} for {}", tool.name)))?;
            Ok(rendered)
        }
        PathOp::Reaction {
            reaction_type_arg,
            user_arg,
        } => {
            if let Some(ch) = args.get("channel_id") {
                values.insert("channel_id".to_string(), ch.clone());
            }
            if let Some(msg) = args.get("message_id") {
                values.insert("message_id".to_string(), msg.clone());
            }
            if let Some(emoji) = arg_str(args, "emoji") {
                values.insert("emoji".to_string(), Value::String(emoji_path(emoji)?));
            }
            if let Some(rt_arg) = reaction_type_arg {
                let v = args.get(rt_arg).and_then(Value::as_i64).unwrap_or(0);
                values.insert("reaction_type".to_string(), Value::String(v.to_string()));
            }
            if let Some(user_arg) = user_arg {
                if let Some(v) = args.get(user_arg) {
                    values.insert("user_id".to_string(), v.clone());
                }
            }
            // Render using the reaction emoji semantics: the emoji is already
            // normalized and must be percent-encoded exactly once (`:` kept).
            let rendered = render_path_template(&tool.path, &values)
                .map_err(|e| ApiError::validation(format!("{e} for {}", tool.name)))?;
            Ok(rendered)
        }
    }
}

fn build_clean_body(fields: &[FieldMap], args: &Value) -> Value {
    let mut body = Map::new();
    for f in fields {
        if let Some(const_value) = &f.const_value {
            body.insert(f.k.clone(), const_value.clone());
            continue;
        }
        let Some(arg_name) = &f.arg else { continue };
        if let Some(v) = args.get(arg_name) {
            if !v.is_null() {
                body.insert(f.k.clone(), v.clone());
            }
        }
    }
    Value::Object(body)
}

fn build_fixed_body(fields: &[FieldMap], args: &Value) -> Value {
    let mut body = Map::new();
    for f in fields {
        if let Some(const_value) = &f.const_value {
            body.insert(f.k.clone(), const_value.clone());
            continue;
        }
        let Some(arg_name) = &f.arg else { continue };
        let v = args.get(arg_name).cloned().unwrap_or(Value::Null);
        body.insert(f.k.clone(), v);
    }
    Value::Object(body)
}

pub fn build_request(tool: &ToolDef, args: &Value) -> Result<BuiltRequest, ApiError> {
    let path = render_tool_path(tool, args)?;
    let method = tool.method.to_uppercase();
    let audit_arg = tool.op.audit.as_deref().or_else(|| {
        tool.args
            .iter()
            .any(|a| a.name == "audit_reason")
            .then_some("audit_reason")
    });
    let audit_reason = audit_arg
        .and_then(|arg_name| arg_str(args, arg_name))
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let mut req = BuiltRequest {
        tool: tool.name.clone(),
        endpoint_id: tool.endpoint_id.clone(),
        method,
        path,
        query: Vec::new(),
        body: None,
        audit_reason,
        redact_response: tool.op.redact_response,
        list_members_limit: None,
    };

    if let Some(special) = &tool.op.special {
        match special.as_str() {
            "create_thread" => {
                let mut body = Map::new();
                body.insert("name".to_string(), args["name"].clone());
                body.insert(
                    "type".to_string(),
                    json!(arg_i64(args, "type").unwrap_or(11)),
                );
                body.insert(
                    "auto_archive_duration".to_string(),
                    json!(arg_i64(args, "auto_archive_duration").unwrap_or(1440)),
                );
                body.insert(
                    "rate_limit_per_user".to_string(),
                    json!(arg_i64(args, "rate_limit_per_user").unwrap_or(0)),
                );
                body.insert(
                    "invitable".to_string(),
                    args.get("invitable").cloned().unwrap_or(json!(true)),
                );
                if let Some(content) = arg_str(args, "message_content") {
                    body.insert("message".to_string(), json!({"content": content}));
                }
                if truthy(args.get("applied_tags")) {
                    body.insert("applied_tags".to_string(), args["applied_tags"].clone());
                }
                req.body = Some(Value::Object(body));
            }
            "create_group_dm" => {
                let recipients: Vec<Value> = args
                    .get("user_ids")
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .filter_map(Value::as_str)
                            .map(|s| json!(s.trim()))
                            .collect()
                    })
                    .unwrap_or_default();
                let mut body = Map::new();
                body.insert("recipients".to_string(), Value::Array(recipients));
                if let Some(name) = arg_str(args, "name") {
                    if !name.is_empty() {
                        body.insert("name".to_string(), json!(name));
                    }
                }
                req.body = Some(Value::Object(body));
            }
            "create_scheduled_event" => {
                let mut body = Map::new();
                for key in [
                    "name",
                    "scheduled_start_time",
                    "entity_type",
                    "channel_id",
                    "entity_metadata",
                    "scheduled_end_time",
                    "description",
                    "image",
                    "privacy_level",
                ] {
                    if let Some(v) = args.get(key) {
                        if !v.is_null() {
                            body.insert(key.to_string(), v.clone());
                        }
                    }
                }
                req.body = Some(Value::Object(body));
            }
            "list_guild_members" => {
                let limit = arg_i64(args, "limit").unwrap_or(100) as usize;
                req.query.push(("limit".to_string(), limit.to_string()));
                if let Some(after) = arg_str(args, "after") {
                    if !after.is_empty() {
                        req.query.push(("after".to_string(), after.to_string()));
                    }
                }
                req.list_members_limit = Some(limit);
            }
            "reorder_guild_roles" => {
                let moves: Vec<Value> = args
                    .get("positions")
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .map(|m| {
                                json!({
                                    "id": m.get("id").and_then(Value::as_str).unwrap_or("").trim(),
                                    "position": m.get("position").and_then(Value::as_i64).unwrap_or(0),
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                req.body = Some(Value::Array(moves));
            }
            "list_messages" => {
                let limit = arg_i64(args, "limit").unwrap_or(50);
                req.query.push(("limit".to_string(), limit.to_string()));
                for key in ["before", "after", "around"] {
                    if let Some(v) = arg_str(args, key) {
                        if !v.is_empty() {
                            req.query.push((key.to_string(), v.to_string()));
                        }
                    }
                }
            }
            "send_message" => {
                let mut body = Map::new();
                body.insert(
                    "content".to_string(),
                    json!(arg_str(args, "content").unwrap_or("")),
                );
                body.insert("tts".to_string(), json!(args.get("tts").and_then(Value::as_bool).unwrap_or(false)));
                let nonce = arg_str(args, "nonce")
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(sha256::random_nonce);
                body.insert("nonce".to_string(), json!(nonce));
                if truthy(args.get("embeds")) {
                    body.insert("embeds".to_string(), args["embeds"].clone());
                }
                if truthy(args.get("sticker_ids")) {
                    body.insert("sticker_ids".to_string(), args["sticker_ids"].clone());
                }
                if !is_null(args.get("allowed_mentions")) {
                    body.insert("allowed_mentions".to_string(), args["allowed_mentions"].clone());
                }
                if args.get("suppress_embeds").and_then(Value::as_bool).unwrap_or(false) {
                    body.insert("flags".to_string(), json!(4));
                }
                if let Some(reply) = arg_str(args, "reply_to_message_id") {
                    if !reply.is_empty() {
                        body.insert(
                            "message_reference".to_string(),
                            json!({
                                "type": 0,
                                "message_id": reply,
                                "channel_id": arg_str(args, "channel_id").unwrap_or(""),
                                "fail_if_not_exists": false,
                            }),
                        );
                    }
                }
                req.body = Some(Value::Object(body));
            }
            "forward_message" => {
                let body = json!({
                    "content": arg_str(args, "content").unwrap_or(""),
                    "nonce": sha256::random_nonce(),
                    "message_reference": {
                        "type": 1,
                        "message_id": arg_str(args, "message_id").unwrap_or(""),
                        "channel_id": arg_str(args, "source_channel_id").unwrap_or(""),
                    }
                });
                req.body = Some(body);
            }
            "edit_message" => {
                let mut body = Map::new();
                if let Some(content) = arg_str(args, "content") {
                    body.insert("content".to_string(), json!(content));
                }
                if truthy(args.get("embeds")) {
                    body.insert("embeds".to_string(), args["embeds"].clone());
                }
                if let Some(suppress) = args.get("suppress_embeds").and_then(Value::as_bool) {
                    body.insert("flags".to_string(), json!(if suppress { 4 } else { 0 }));
                }
                req.body = Some(Value::Object(body));
            }
            "set_custom_status" => {
                let text = args.get("text");
                let emoji_name = arg_str(args, "emoji_name").filter(|s| !s.is_empty());
                let emoji_id = arg_str(args, "emoji_id").filter(|s| !s.is_empty());
                let payload = if is_null(text) && emoji_name.is_none() && emoji_id.is_none() {
                    json!({"custom_status": null})
                } else {
                    let mut custom = Map::new();
                    if let Some(t) = text {
                        if !t.is_null() {
                            custom.insert("text".to_string(), t.clone());
                        }
                    }
                    if let Some(v) = emoji_name {
                        custom.insert("emoji_name".to_string(), json!(v));
                    }
                    if let Some(v) = emoji_id {
                        custom.insert("emoji_id".to_string(), json!(v));
                    }
                    if !is_null(args.get("expires_at")) {
                        custom.insert("expires_at".to_string(), args["expires_at"].clone());
                    }
                    json!({"custom_status": custom})
                };
                req.body = Some(payload);
            }
            _ => {}
        }
        return Ok(req);
    }

    // Generic catalog op.
    for f in &tool.op.query_fields {
        let Some(arg_name) = &f.arg else { continue };
        if let Some(v) = args.get(arg_name) {
            if let Some(text) = query_value_string(v) {
                req.query.push((f.k.clone(), text));
            }
        }
    }
    if let Some((arg, k, v)) = &tool.op.query_const_if {
        if truthy(args.get(arg)) {
            if let Some(text) = query_value_string(v) {
                req.query.push((k.clone(), text));
            }
        }
    }
    req.body = match &tool.op.body {
        BodyOp::None => None,
        BodyOp::Clean { fields, .. } => {
            let body = build_clean_body(fields, args);
            if body.as_object().is_some_and(|o| o.is_empty()) {
                None
            } else {
                Some(body)
            }
        }
        BodyOp::ExtendedClean { fields } => {
            let body = build_clean_body(fields, args);
            if body.as_object().is_some_and(|o| o.is_empty()) {
                None
            } else {
                Some(body)
            }
        }
        BodyOp::Fixed { fields } => Some(build_fixed_body(fields, args)),
        BodyOp::Raw { arg } => args.get(arg).cloned(),
    };
    Ok(req)
}

/// Dry-run / approval display path (rendered registry path).
pub fn display_path(tool: &ToolDef, args: &Value) -> String {
    if let Some(endpoint_id) = &tool.endpoint_id {
        if let Some(path) = catalog::catalog().render_registry_path(endpoint_id, args.as_object().unwrap_or(&Map::new())) {
            return path;
        }
    }
    render_tool_path(tool, args).unwrap_or_else(|_| tool.path.clone())
}

// ---------------------------------------------------------------------------
// Execution
// ---------------------------------------------------------------------------

fn post_process(tool: &ToolDef, built: &BuiltRequest, data: Value) -> Value {
    if let Some(limit) = built.list_members_limit {
        if let Some(items) = data.as_array() {
            let next_after = if items.len() == limit {
                items
                    .last()
                    .and_then(|m| m.get("user"))
                    .and_then(|u| u.get("id"))
                    .cloned()
                    .unwrap_or(Value::Null)
            } else {
                Value::Null
            };
            return json!({"members": data, "next_after": next_after});
        }
        return json!({"members": data, "next_after": null});
    }
    let _ = tool;
    data
}

/// Runs an already validated REST tool (used for READ tools and for approved
/// mutating tools). Returns the raw Discord data after post-processing and
/// redaction.
pub fn execute_rest_tool(tool: &ToolDef, args: &Value) -> Result<Value, ApiError> {
    let built = build_request(tool, args)?;
    pv_log!(
        LogCategory::Rest,
        LogLevel::Debug,
        "pv-loader/mcp/exec",
        "rest tool={} method={} path={} query_params={} has_body={} audit_reason={} redact_response={}",
        tool.name,
        built.method,
        built.path,
        built.query.len(),
        built.body.is_some(),
        built.audit_reason.is_some(),
        built.redact_response
    );
    let mut data = http::send_discord(DiscordRequest {
        method: &built.method,
        path: &built.path,
        query: built.query.clone(),
        body: built.body.clone(),
        audit_reason: built.audit_reason.clone(),
        idempotent: None,
    })
    .map_err(|e| {
        pv_log!(
            LogCategory::Rest,
            LogLevel::Warn,
            "pv-loader/mcp/exec",
            "rest tool={} method={} path={} failed code={} retryable={} message={}",
            tool.name,
            built.method,
            built.path,
            e.code,
            e.retryable,
            e.message
        );
        e
    })?;
    data = post_process(tool, &built, data);
    if built.method == "GET" && built.path == "/users/@me" {
        token::remember_identity(&data);
    }
    if built.redact_response {
        data = redact::redact_value(&data);
    }
    pv_log!(
        LogCategory::Rest,
        LogLevel::Debug,
        "pv-loader/mcp/exec",
        "rest tool={} method={} path={} ok",
        tool.name,
        built.method,
        built.path
    );
    Ok(data)
}

/// Executes a tool by name with already validated arguments (approval worker).
pub fn execute_approved_tool(tool_name: &str, args: &Value) -> Result<Value, ApiError> {
    pv_log!(
        LogCategory::Mcp,
        LogLevel::Info,
        "pv-loader/mcp/exec",
        "execute_approved_tool entry tool={tool_name}"
    );
    let Some(tool) = catalog::catalog().tool(tool_name) else {
        return Err(ApiError::validation(format!(
            "Unknown tool '{tool_name}' in approval record"
        )));
    };
    if tool.local {
        return Err(ApiError::validation(format!(
            "Tool '{tool_name}' has no Discord implementation"
        )));
    }
    let cfg = mcp_state()
        .lock()
        .map(|s| s.config.clone())
        .unwrap_or_default();
    if !cfg.is_tool_enabled(tool_name) {
        return Err(ApiError::new(
            "tool_disabled",
            format!("Tool '{tool_name}' is disabled in MCP settings."),
            false,
        ));
    }
    if cfg.mode == McpMode::UiInteraction {
        super::ui_backend::execute_ui_tool_with(
            &super::ui_backend::EmbeddedAccessKitDriver,
            tool_name,
            args,
            Some(&cfg),
        )
    } else {
        execute_rest_tool(tool, args)
    }
}

// ---------------------------------------------------------------------------
// Envelopes and local tools
// ---------------------------------------------------------------------------

pub fn ok_envelope(tool: &ToolDef, data: Value) -> Value {
    let mut out = Map::new();
    out.insert("status".to_string(), json!("ok"));
    out.insert("tool".to_string(), json!(tool.name));
    out.insert(
        "endpoint".to_string(),
        match &tool.endpoint_id {
            Some(e) => json!(e),
            None => Value::Null,
        },
    );
    out.insert("data".to_string(), data);
    Value::Object(out)
}

pub fn error_envelope(tool_name: &str, err: &ApiError) -> Value {
    json!({
        "status": "error",
        "tool": tool_name,
        "error": err.to_json(),
    })
}

pub fn render_summary(tool: &ToolDef, args: &Value) -> String {
    let mut out = String::new();
    let mut rest = tool.summary.as_str();
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let name = &after[..end];
        let valid_name = !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        if valid_name {
            let value = args.get(name);
            match value {
                Some(Value::Array(items)) => {
                    let joined = items
                        .iter()
                        .map(|i| match i {
                            Value::String(s) => s.clone(),
                            other => other.to_string(),
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    let clipped: String = joined.chars().take(120).collect();
                    out.push_str(&clipped);
                }
                Some(Value::Object(_)) => out.push_str("(object)"),
                Some(Value::Null) | None => out.push('?'),
                Some(Value::String(s)) => out.push_str(s),
                Some(other) => out.push_str(&other.to_string()),
            }
        } else {
            out.push('{');
            out.push_str(name);
            out.push('}');
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out.chars().take(300).collect()
}

pub fn render_target(tool: &ToolDef, args: &Value) -> String {
    let parts: Vec<String> = tool
        .target_fields
        .iter()
        .filter_map(|name| {
            let v = args.get(name)?;
            if v.is_null() {
                return None;
            }
            let text = match v {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            Some(format!("{name}={text}"))
        })
        .collect();
    parts.join(", ").chars().take(300).collect()
}

/// Embedded GPUI approval panel info (there is no HTML dashboard or URL token).
pub fn console_info(request_id: Option<&str>) -> Value {
    let mut out = Map::new();
    out.insert("enabled".to_string(), Value::Bool(true));
    out.insert(
        "location".to_string(),
        json!("Discord Settings -> Vencord Settings -> MCP"),
    );
    out.insert("panel".to_string(), json!("embedded_gpui_approval_panel"));
    out.insert(
        "request_id".to_string(),
        match request_id {
            Some(id) => json!(id),
            None => Value::Null,
        },
    );
    out.insert("unlock_required".to_string(), Value::Bool(false));
    out.insert(
        "message".to_string(),
        json!(
            "Ask the human operator to open Discord Settings -> Vencord Settings -> MCP and approve or deny the request in the embedded approval panel. No HTML dashboard, URL or access token is used."
        ),
    );
    Value::Object(out)
}

fn approval_policy() -> Value {
    json!({
        "read": "executed immediately, no approval",
        "write": "requires approval in the local console",
        "admin": "requires approval plus typing APPROVE (guild administration)",
        "destructive": "requires approval plus typing APPROVE (deletes / kicks / bans)",
        "sensitive": "requires approval plus typing APPROVE (account, profile, relationships)",
        "default": "unclassified operations are treated as sensitive",
    })
}

fn execute_local(state: &mut McpState, tool: &ToolDef, args: &Value, now: u64) -> Result<Value, ApiError> {
    match tool.name.as_str() {
        "get_server_status" => {
            let c = catalog::catalog();
            let pending = state
                .approvals
                .values()
                .filter(|a| a.status == ApprovalStatus::Pending)
                .count();
            let limiter = http::limiter();
            Ok(json!({
                "ok": true,
                "server": {
                    "version": SERVER_VERSION,
                    "uptime_seconds": now.saturating_sub(state.started_at),
                    "started_at": sha256::iso_utc(state.started_at),
                },
                "identity": token::identity_snapshot(),
                "token": {
                    "configured": token::token_configured(),
                    "source": token::token_source(),
                    "fingerprint": token::token_fingerprint(),
                    "bot_tokens_supported": false,
                },
                "mode": {
                    "read_only": state.config.read_only,
                    "approval_ttl_seconds": state.config.clamped_ttl(),
                    "approval_console": console_info(None),
                    "uploads_enabled": false,
                },
                "tools": {"registered": c.tools.len()},
                "response_limits": {
                    "default_bytes": DEFAULT_RESPONSE_BYTES,
                    "max_bytes": HARD_RESPONSE_BYTES,
                    "parameter": "response_max_bytes",
                    "measurement": "UTF-8 JSON tool content, including envelope and metadata; excludes JSON-RPC framing",
                },
                "registry": c.registry_stats(),
                "approvals": {"pending": pending},
                "rate_limits": {
                    "global_blocked_for_seconds": limiter.global_blocked_for(),
                    "tracked_routes": limiter.tracked_routes(),
                },
                "approval_policy": approval_policy(),
                "mode_selected": state.config.mode.as_str(),
                "ui": "embedded_gpui_no_html",
                "embedded_ui": "embedded_gpui_no_html",
            }))
        }
        "search_api_endpoints" => {
            let query = arg_str(args, "query");
            let category = arg_str(args, "category");
            let status = arg_str(args, "status");
            let risk = arg_str(args, "risk");
            let limit = arg_i64(args, "limit").unwrap_or(50).clamp(1, 200) as usize;
            let offset = arg_i64(args, "offset").unwrap_or(0).max(0) as usize;
            let c = catalog::catalog();
            let (rows, total) = c.registry_search(category, status, risk, query, limit, offset);
            let endpoints: Vec<Value> = rows.iter().map(|e| e.public_json(false)).collect();
            Ok(json!({
                "total": total,
                "offset": offset,
                "limit": limit,
                "has_more": offset + endpoints.len() < total,
                "endpoints": endpoints,
            }))
        }
        "get_api_endpoint" => {
            let endpoint_id = arg_str(args, "endpoint_id").unwrap_or("");
            match catalog::catalog().registry_get(endpoint_id) {
                Some(entry) => Ok(entry.public_json(true)),
                None => Err(ApiError::validation(format!(
                    "Unknown endpoint id '{endpoint_id}'"
                ))),
            }
        }
        "list_approvals" => {
            let status_filter = arg_str(args, "status");
            let limit = arg_i64(args, "limit").unwrap_or(50).clamp(1, 200) as usize;
            let mut records: Vec<Value> = state
                .approval_order
                .iter()
                .rev()
                .filter_map(|id| state.approvals.get(id))
                .filter(|a| match status_filter {
                    Some(s) if !s.is_empty() => a.status.as_str() == s,
                    _ => true,
                })
                .take(limit)
                .map(|a| a.public_json())
                .collect();
            let count = records.len();
            records.shrink_to_fit();
            Ok(json!({"count": count, "approvals": records}))
        }
        "check_approval" => {
            let aid = arg_str(args, "approval_id").unwrap_or("");
            let Some(req) = state.approvals.get(aid) else {
                return Err(ApiError::new(
                    "approval_not_found",
                    "Approval ID not found",
                    false,
                ));
            };
            let mut record = req.public_json();
            if req.status == ApprovalStatus::Pending {
                if let Some(obj) = record.as_object_mut() {
                    obj.insert("console".to_string(), console_info(Some(aid)));
                    obj.insert(
                        "message".to_string(),
                        json!(format!(
                            "Still waiting for a human decision. Ask the operator to open Discord Settings -> Vencord Settings -> MCP and approve or deny request {aid} in the embedded approval panel; do not retry the original tool call, which would create a second request."
                        )),
                    );
                }
            }
            Ok(record)
        }
        "cancel_approval" => {
            let aid = arg_str(args, "approval_id").unwrap_or("");
            match state.cancel_approval(aid, now, "mcp-client:cancel") {
                Ok(()) => Ok(json!({"approval_id": aid, "status": "cancelled"})),
                Err(code) => Err(approval_error(&code)),
            }
        }
        "get_audit_log" => {
            let limit = arg_i64(args, "limit").unwrap_or(50).clamp(1, 200) as usize;
            let entries = state.audit_tail(limit);
            let count = entries.len();
            Ok(json!({"count": count, "entries": entries}))
        }
        "get_rate_limit_status" => {
            let limiter = http::limiter();
            Ok(json!({
                "global_blocked_for_seconds": limiter.global_blocked_for(),
                "routes": limiter.snapshot(),
            }))
        }
        other => Err(ApiError::validation(format!("Unknown local tool '{other}'"))),
    }
}

pub fn approval_error(code: &str) -> ApiError {
    match code {
        "approval_not_found" => ApiError::new("approval_not_found", "Approval ID not found", false),
        "approval_expired" => ApiError::new(
            "approval_expired",
            "The approval request expired before it was decided.",
            false,
        ),
        "approval_already_decided" => ApiError::new(
            "approval_already_decided",
            "The approval request was already decided.",
            false,
        ),
        "approval_confirmation_required" => ApiError::new(
            "approval_confirmation_required",
            format!("This high-risk operation requires typing {APPROVAL_PHRASE} to confirm."),
            false,
        ),
        "approval_arguments_tampered" => ApiError::new(
            "approval_arguments_tampered",
            "Stored arguments no longer match the approved digest; execution refused.",
            false,
        ),
        "approval_console_unavailable" => ApiError::new(
            "approval_console_unavailable",
            "The approval console is unavailable.",
            false,
        ),
        _ => ApiError::new(code, code, false),
    }
}

/// Checks every user/channel/guild target in the arguments against the
/// configured allow-lists (empty list = unrestricted; non-empty list = fail-closed
/// whenever the tool declares that target dimension and the ID is missing or not
/// allow-listed). `user_ids` arrays are checked element by element.
fn scope_allows_args(cfg: &super::McpConfig, tool: &catalog::ToolDef, args: &Value) -> bool {
    let declares = |field: &str| {
        tool.target_fields.iter().any(|f| f == field)
            || tool.args.iter().any(|a| a.name == field)
    };
    let channel_id = arg_str(args, "channel_id");
    let guild_id = arg_str(args, "guild_id");
    let user_id = arg_str(args, "user_id");

    // Only enforce a dimension if the tool accepts/targets it OR the caller supplied it.
    if (!cfg.allowed_channels.is_empty()) && (declares("channel_id") || channel_id.is_some()) {
        match channel_id {
            Some(ch) if !ch.is_empty() && cfg.allowed_channels.iter().any(|x| x == ch) => {}
            _ => return false,
        }
    }
    if (!cfg.allowed_guilds.is_empty()) && (declares("guild_id") || guild_id.is_some()) {
        match guild_id {
            Some(gid) if !gid.is_empty() && cfg.allowed_guilds.iter().any(|x| x == gid) => {}
            _ => return false,
        }
    }
    if !cfg.allowed_users.is_empty() {
        if let Some(items) = args.get("user_ids").and_then(Value::as_array) {
            if items.is_empty() {
                return false;
            }
            for item in items {
                match item.as_str() {
                    Some(uid)
                        if !uid.is_empty() && cfg.allowed_users.iter().any(|x| x == uid) => {}
                    _ => return false,
                }
            }
        } else if declares("user_id") || declares("user_ids") || user_id.is_some() {
            match user_id {
                Some(uid) if !uid.is_empty() && cfg.allowed_users.iter().any(|x| x == uid) => {}
                _ => return false,
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// Dispatch (entry point used by JSON-RPC tools/call)
// ---------------------------------------------------------------------------

pub fn dispatch_tool(state: &mut McpState, name: &str, raw_args: Value, now: u64) -> Value {
    state.expire_stale(now);
    let Some(tool) = catalog::catalog().tool(name) else {
        let err = ApiError::validation(format!("Unknown tool '{name}'"));
        return limit_response(
            error_envelope(name, &err),
            DEFAULT_RESPONSE_BYTES,
            None,
            HARD_RESPONSE_BYTES,
        );
    };

    let mut obj = match raw_args {
        Value::Null => Map::new(),
        Value::Object(map) => map,
        _ => {
            let err = ApiError::validation("arguments: Input should be a valid dictionary");
            return limit_response(
                error_envelope(name, &err),
                DEFAULT_RESPONSE_BYTES,
                None,
                HARD_RESPONSE_BYTES,
            );
        }
    };
    let requested_budget = obj.remove("response_max_bytes");
    let maximum = match resolve_budget(
        requested_budget.as_ref(),
        DEFAULT_RESPONSE_BYTES,
        HARD_RESPONSE_BYTES,
    ) {
        Ok(m) => m,
        Err(message) => {
            let err = ApiError::validation(message);
            return limit_response(
                error_envelope(name, &err),
                DEFAULT_RESPONSE_BYTES.min(HARD_RESPONSE_BYTES),
                None,
                HARD_RESPONSE_BYTES,
            );
        }
    };
    let requested_echo = requested_budget.as_ref();

    let started = std::time::Instant::now();
    let result = dispatch_inner(state, tool, Value::Object(obj.clone()), now);
    let duration_ms = started.elapsed().as_millis() as u64;
    let outcome = if result.get("error").is_some() {
        "error"
    } else if let Some(st) = result.get("status").and_then(Value::as_str) {
        st
    } else {
        "ok"
    };
    let error_code = result
        .get("error")
        .and_then(|e| e.get("code"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let args_preview = super::audit::preview_args(&Value::Object(obj));
    if name != "get_audit_log" {
        let mut fields = json!({
            "tool": name,
            "mode": state.config.mode.as_str(),
            "risk": tool.risk,
            "outcome": outcome,
            "duration_ms": duration_ms,
            "args": args_preview,
        });
        if let Some(code) = &error_code {
            if let Some(m) = fields.as_object_mut() {
                m.insert("code".to_string(), json!(code));
            }
        }
        state.push_audit("tool_called", fields);
    }
    if !cfg!(test) {
        let code_part = error_code
            .as_deref()
            .map(|c| format!(" code={c}"))
            .unwrap_or_default();
        crate::early_log(format!(
            "[mcp] tool={name} mode={} outcome={outcome}{code_part} duration_ms={duration_ms}",
            state.config.mode.as_str()
        ));
    }
    pv_log!(
        LogCategory::Mcp,
        LogLevel::Info,
        "pv-loader/mcp/exec",
        "tool dispatch tool={name} mode={} outcome={outcome} code={} duration_ms={duration_ms}",
        state.config.mode.as_str(),
        error_code.as_deref().unwrap_or("-")
    );
    limit_response(result, maximum, requested_echo, HARD_RESPONSE_BYTES)
}

fn dispatch_inner(state: &mut McpState, tool: &ToolDef, raw_args: Value, now: u64) -> Value {
    let name = tool.name.as_str();
    if !state.config.is_tool_enabled(name) {
        state.push_audit("tool_disabled_blocked", json!({"tool": name}));
        return error_envelope(
            name,
            &ApiError::new(
                "tool_disabled",
                format!("Tool '{name}' is disabled in MCP settings."),
                false,
            ),
        );
    }
    let (args, dry_run) = match validate_and_prepare(tool, &raw_args) {
        Ok(v) => v,
        Err(err) => return error_envelope(name, &err),
    };

    if tool.local {
        return match execute_local(state, tool, &args, now) {
            Ok(data) => ok_envelope(tool, data),
            Err(err) => error_envelope(name, &err),
        };
    }

    // Allow-list guard (channel/guild/user ids present in arguments).
    if !scope_allows_args(&state.config, tool, &args) {
        let channel_id = arg_str(&args, "channel_id");
        let guild_id = arg_str(&args, "guild_id");
        let user_id = arg_str(&args, "user_id");
        pv_log!(
            LogCategory::Mcp,
            LogLevel::Warn,
            "pv-loader/mcp/exec",
            "scope_denied tool={name} channel_id={} guild_id={} user_id={}",
            channel_id.unwrap_or("-"),
            guild_id.unwrap_or("-"),
            user_id.unwrap_or("-")
        );
        state.push_audit(
            "scope_denied",
            json!({"tool": name, "channel_id": channel_id, "guild_id": guild_id, "user_id": user_id}),
        );
        return error_envelope(
            name,
            &ApiError::new(
                "scope_denied",
                "Target is outside the configured MCP allow-list.",
                false,
            ),
        );
    }

    let risk = tool.risk_enum();
    if risk == RiskLevel::Read {
        let result = if state.config.mode == McpMode::UiInteraction {
            super::ui_backend::execute_ui_tool_with(
                &super::ui_backend::EmbeddedAccessKitDriver,
                name,
                &args,
                Some(&state.config),
            )
        } else {
            execute_rest_tool(tool, &args)
        };
        return match result {
            Ok(data) => ok_envelope(tool, data),
            Err(err) => error_envelope(name, &err),
        };
    }

    if dry_run {
        pv_log!(
            LogCategory::Mcp,
            LogLevel::Info,
            "pv-loader/mcp/exec",
            "dry_run tool={name} method={} path={}",
            tool.method,
            display_path(tool, &args)
        );
        return json!({
            "status": "dry_run",
            "tool": name,
            "mode": state.config.mode.as_str(),
            "request": {
                "method": tool.method,
                "path": display_path(tool, &args),
                "arguments": args,
            },
            "approval_would_be_required": risk != RiskLevel::Read,
            "note": "Dry run only. No request was sent to Discord and no approval was created. Run the tool again with dry_run=false (and human approval) to execute it.",
        });
    }

    if state.config.read_only {
        pv_log!(
            LogCategory::Mcp,
            LogLevel::Info,
            "pv-loader/mcp/exec",
            "blocked by read_only mode tool={name}"
        );
        state.push_audit("read_only_blocked", json!({"tool": name}));
        return error_envelope(name, &ApiError::read_only());
    }

    if state.config.mode == McpMode::UiInteraction && !super::ui_backend::is_supported_ui_tool(name) {
        pv_log!(
            LogCategory::Mcp,
            LogLevel::Warn,
            "pv-loader/mcp/exec",
            "tool={name} unsupported in ui_interaction mode"
        );
        return error_envelope(
            name,
            &ApiError::new(
                "unsupported_in_ui_mode",
                format!(
                    "Tool '{name}' is not supported in UI Interaction mode. Switch to API Requests mode to use REST tools."
                ),
                false,
            ),
        );
    }

    if state.config.require_approval {
        let summary = render_summary(tool, &args);
        let target = render_target(tool, &args);
        let path = display_path(tool, &args);
        let req = state.create_approval_full(
            name,
            tool.endpoint_id.clone(),
            &tool.method,
            &path,
            risk,
            summary,
            target,
            args,
            now,
        );
        let public = req.public_json();
        let approval_id = public["approval_id"].clone();
        pv_log!(
            LogCategory::Mcp,
            LogLevel::Info,
            "pv-loader/mcp/exec",
            "approval created tool={name} approval_id={} risk={} requires_typed_confirmation={}",
            approval_id.as_str().unwrap_or("-"),
            public["risk"].as_str().unwrap_or("-"),
            public["requires_typed_confirmation"]
        );
        return json!({
            "status": "approval_required",
            "tool": name,
            "approval_id": approval_id,
            "risk": public["risk"],
            "risk_label": public["risk_label"],
            "summary": public["summary"],
            "target": public["target"],
            "arguments": public["args"],
            "args_hash": public["args_hash"],
            "expires_at": public["expires_at"],
            "expires_in_seconds": public["expires_in_seconds"],
            "requires_typed_confirmation": public["requires_typed_confirmation"],
            "console": console_info(public["approval_id"].as_str()),
            "next_step": format!(
                "Nothing has been sent to Discord. A human must approve this exact request in the embedded GPUI approval panel (Discord Settings -> Vencord Settings -> MCP). After they decide, call check_approval with approval_id={} to collect the result.",
                public["approval_id"].as_str().unwrap_or("")
            ),
            "do_not": "Do not retry this tool call; that creates a second pending request.",
        });
    }

    // Approval requirement disabled by the operator: execute directly.
    pv_log!(
        LogCategory::Mcp,
        LogLevel::Debug,
        "pv-loader/mcp/exec",
        "executing directly (require_approval=false) tool={name} mode={}",
        state.config.mode.as_str()
    );
    let outcome = if state.config.mode == McpMode::UiInteraction {
        super::ui_backend::execute_ui_tool_with(
            &super::ui_backend::EmbeddedAccessKitDriver,
            name,
            &args,
            Some(&state.config),
        )
    } else {
        execute_rest_tool(tool, &args)
    };
    match outcome {
        Ok(data) => ok_envelope(tool, data),
        Err(err) => error_envelope(name, &err),
    }
}

/// Helper used by tests and the UI to submit an approval through the global
/// state (spawns the background execution worker).
pub fn approve_global(id: &str, phrase: Option<&str>) -> Result<PendingApproval, String> {
    let mut state = mcp_state()
        .lock()
        .map_err(|_| "approval_state_lock".to_string())?;
    let now = now_secs();
    let result = state.decide_approval_with_phrase(id, true, phrase, now);
    match &result {
        Ok(_) => pv_log!(
            LogCategory::Mcp,
            LogLevel::Info,
            "pv-loader/mcp/exec",
            "approval approved id={id} phrase_supplied={}",
            phrase.is_some()
        ),
        Err(e) => pv_log!(
            LogCategory::Mcp,
            LogLevel::Warn,
            "pv-loader/mcp/exec",
            "approval approve failed id={id} error={e}"
        ),
    }
    if result.is_ok() {
        drop(state);
        super::approval::spawn_execution(id.to_string());
    }
    result
}

#[cfg(test)]
mod tests;

