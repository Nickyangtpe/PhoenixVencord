//! Outbound HTTP request observer hook.
//!
//! Intercepts `http_send` calls to record `(url, HttpMethod)` for `http_poll`
//! correlation, capture the in-process Discord auth token into memory-only MCP
//! cache, dispatch requests through the plugin chain, and optionally block or
//! rewrite JSON request bodies when `net-active` mode is enabled.

use crate::{
    abi_log, dispatch_pending_rest, host_state, http_poll, looks_like_user_ptr,
    memory_range_accessible, plugin_chain, redact_route_ids, try_read_bytes_slice,
    try_read_rust_string, try_rewrite_bytes_in_place, try_rewrite_rust_string,
    MemoryBasicInformation, VirtualQuery, HTTP_SEND_HITS, NET_ACTIVE_MODE,
};
use pv_core::{
    logging as pvlog, normalize_route, pv_log, split_query, ChainOutcome, HttpMethod, LogCategory,
    LogLevel,
};
use std::ffi::c_void;
use std::sync::atomic::Ordering;

unsafe fn read_process_bytes(addr: usize, max: usize) -> Option<&'static [u8]> {
    if addr < 0x10000 {
        return None;
    }
    let mut mbi: MemoryBasicInformation = std::mem::zeroed();
    if VirtualQuery(
        addr as *const c_void,
        &mut mbi,
        std::mem::size_of::<MemoryBasicInformation>(),
    ) == 0
    {
        return None;
    }
    if mbi.state != 0x1000 {
        return None;
    }
    let prot = mbi.protect & 0xff;
    if !matches!(prot, 0x02 | 0x04 | 0x08 | 0x20 | 0x40 | 0x80) {
        return None;
    }
    let end = (mbi.base_address as usize).saturating_add(mbi.region_size);
    let avail = end.saturating_sub(addr).min(max);
    if avail == 0 {
        return None;
    }
    Some(std::slice::from_raw_parts(addr as *const u8, avail))
}

/// Copies the in-process Discord user token from the client's request context
/// into memory-only cache (`embedded::mcp`). Never logs, serializes, or returns
/// the raw value outside the outbound HTTP executor.
unsafe fn capture_auth_token_from_request(req_ptr: usize) {
    if !looks_like_user_ptr(req_ptr) {
        return;
    }
    // Skip unauthenticated endpoints (e.g. `/clips/module-assets`, `/scheduled-maintenances/...`,
    // `/avatars/...`) where `ctx + 0x98` may hold stale/adjacent heap bytes instead of the live
    // session token. Wait for a known authenticated API route.
    let Some((_, _, url)) = try_read_rust_string(req_ptr + 0xb0) else {
        return;
    };
    let route = normalize_route(&url);
    if !route.starts_with("/users/@me")
        && !route.starts_with("/guilds/")
        && !route.starts_with("/channels/")
        && !route.starts_with("/science")
    {
        return;
    }
    // Observed on 2.0.101989 / 2.0.102170: `req + 0x8` points at the session/auth context,
    // and `ctx + 0x90` / `0x98` holds the Rust `String` `(cap, ptr, len)` of the exact token.
    // Never scan raw heap bytes past `len`, as adjacent ASCII bytes can corrupt a 70-byte token
    // into 71 bytes and trigger HTTP 401.
    let Some(head) = read_process_bytes(req_ptr.wrapping_add(0x8), 8) else {
        return;
    };
    let ctx = u64::from_le_bytes(head[0..8].try_into().unwrap()) as usize;
    if !looks_like_user_ptr(ctx) {
        return;
    }
    for off in [0x88usize, 0x90, 0x98, 0xa0] {
        if read_process_bytes(ctx.wrapping_add(off), 0x18).is_some() {
            if let Some((_, len, token)) = try_read_rust_string(ctx.wrapping_add(off)) {
                if (40..=200).contains(&len) && crate::embedded::mcp::looks_like_discord_token(&token)
                {
                    crate::embedded::mcp::remember_auth_token(token);
                    return;
                }
            }
        }
    }
    let Some(ctx_words) = read_process_bytes(ctx.wrapping_add(0x90), 0x18) else {
        return;
    };
    let w0 = u64::from_le_bytes(ctx_words[0..8].try_into().unwrap()) as usize;
    let ptr = u64::from_le_bytes(ctx_words[8..16].try_into().unwrap()) as usize;
    let w2 = u64::from_le_bytes(ctx_words[16..24].try_into().unwrap()) as usize;
    if !looks_like_user_ptr(ptr) {
        return;
    }
    let Some(raw) = read_process_bytes(ptr, 200) else {
        return;
    };
    for len in [w2, w0] {
        if (40..=200).contains(&len) && len <= raw.len() {
            if let Ok(s) = std::str::from_utf8(&raw[..len]) {
                if crate::embedded::mcp::looks_like_discord_token(s) {
                    crate::embedded::mcp::remember_auth_token(s.to_string());
                    return;
                }
            }
        }
    }
    // Fallback when `(cap, ptr, len)` words are shifted on this build: scan ASCII token
    // characters only up to the first non-token byte (whitespace/NUL/control/etc.).
    let tok_len = raw
        .iter()
        .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        .count();
    if (40..=200).contains(&tok_len) {
        if let Ok(s) = std::str::from_utf8(&raw[..tok_len]) {
            if crate::embedded::mcp::looks_like_discord_token(s) {
                crate::embedded::mcp::remember_auth_token(s.to_string());
            }
        }
    }
}

pub(crate) extern "C" fn observe_http_send(
    _self_ptr: usize,
    req_ptr: usize,
    _r8: usize,
    _r9: usize,
) {
    let n = HTTP_SEND_HITS.fetch_add(1, Ordering::Relaxed);
    unsafe {
        capture_auth_token_from_request(req_ptr);
    }
    if looks_like_user_ptr(req_ptr)
        && memory_range_accessible(req_ptr + 0x78, 8, false)
        && memory_range_accessible(req_ptr + 0xf8, 24, false)
    {
        let url_info = unsafe { try_read_rust_string(req_ptr + 0xb0) };
        if let Some((_, _, raw)) = url_info {
            let m_bytes = unsafe { std::slice::from_raw_parts((req_ptr + 0xf8) as *const u8, 24) };
            let body_disc = unsafe { *(req_ptr.wrapping_add(0x78) as *const u64) };
            let route = normalize_route(&raw);
            let safe_route = redact_route_ids(&route);
            let method = match m_bytes[0] {
                1 => HttpMethod::Get,
                2 => HttpMethod::Post,
                3 => HttpMethod::Put,
                4 => HttpMethod::Delete,
                8 => HttpMethod::Patch,
                _ => HttpMethod::Other,
            };
            http_poll::record_http_send_method(&raw, method);
            let mut body_json = if body_disc == 3 {
                unsafe { try_read_bytes_slice(req_ptr + 0x80) }
                    .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(bytes).ok())
            } else {
                None
            };
            let has_json = body_json.is_some();
            let payload_preview = if pvlog::payloads_enabled() {
                body_json.as_ref().map(|b| {
                    let raw = b.to_string();
                    let clipped: String = raw.chars().take(512).collect();
                    crate::embedded::mcp::redact_secrets(&clipped)
                })
            } else {
                None
            };
            let outcome = match host_state().try_lock() {
                Ok(mut hs) => {
                    if method == HttpMethod::Patch
                        && pv_core::route_matches("/users/@me/settings", &route)
                    {
                        if let Some(loc) = body_json
                            .as_ref()
                            .and_then(|b| b.get("locale"))
                            .and_then(|v| v.as_str())
                        {
                            pv_core::set_discord_locale(loc);
                        }
                    }
                    let out = plugin_chain().run_rest_request(
                        &mut hs,
                        method,
                        &route,
                        split_query(&raw),
                        &mut body_json,
                    );
                    let pending = hs.drain_pending_rest();
                    drop(hs);
                    dispatch_pending_rest(pending);
                    out
                }
                Err(_) => {
                    pv_log!(
                        LogCategory::Rest,
                        LogLevel::Warn,
                        "pv-loader/http_send",
                        "host_state busy; request passed through method={} route={safe_route}",
                        method.as_str()
                    );
                    ChainOutcome::Pass
                }
            };
            let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
            let mut acted = "";
            if active {
                match outcome {
                    ChainOutcome::Reply { .. } | ChainOutcome::Drop => {
                        if unsafe {
                            try_rewrite_rust_string(req_ptr + 0xb0, "http://127.0.0.1:0/pv-blocked")
                        } {
                            acted = " [blocked-in-place]";
                        }
                    }
                    ChainOutcome::Changed => {
                        if body_disc == 3 {
                            if let Some(ref val) = body_json {
                                if let Ok(new_bytes) = serde_json::to_vec(val) {
                                    if unsafe { try_rewrite_bytes_in_place(req_ptr + 0x80, &new_bytes) } {
                                        acted = " [body-rewritten]";
                                    }
                                }
                            }
                        }
                    }
                    ChainOutcome::Pass => {}
                }
            }
            let tag = match outcome {
                ChainOutcome::Reply { status, .. } => format!("Reply({status})"),
                ChainOutcome::Drop => "Drop".to_string(),
                ChainOutcome::Changed => "Changed".to_string(),
                ChainOutcome::Pass => "Pass".to_string(),
            };
            if n < 12
                || route == "/science"
                || route == "/quests/decision"
                || !matches!(outcome, ChainOutcome::Pass)
            {
                abi_log(format!(
                    "[abi] http_send #{n}: m={:#04x}({}) body_disc={body_disc} json={has_json} route={safe_route} chain={tag}{acted}",
                    m_bytes[0],
                    method.as_str()
                ));
            }
            pv_log!(
                LogCategory::Rest,
                LogLevel::Debug,
                "pv-loader/http_send",
                "request #{n} method={} route={safe_route} body_disc={body_disc} json={has_json} query={:?} outcome={tag}{acted}",
                method.as_str(),
                split_query(&raw)
            );
            if let Some(preview) = payload_preview {
                pv_log!(
                    LogCategory::Rest,
                    LogLevel::Trace,
                    "pv-loader/http_send",
                    "request #{n} route={safe_route} payload_preview={preview}"
                );
            }
        }
    }
}
