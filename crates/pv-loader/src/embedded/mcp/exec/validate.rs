//! Argument validation and preparation for MCP tool execution.

use super::*;

pub(super) fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0) != 0.0,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

pub(super) fn is_null(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null))
}

pub(super) fn arg_str<'a>(args: &'a Value, name: &str) -> Option<&'a str> {
    args.get(name).and_then(Value::as_str)
}

pub(super) fn arg_i64(args: &Value, name: &str) -> Option<i64> {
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

pub(super) fn body_is_empty(tool: &ToolDef, args: &Value) -> bool {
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

pub(super) fn path_param_names(template: &str) -> Vec<String> {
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

pub(super) fn is_snowflake_str(s: &str) -> bool {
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

