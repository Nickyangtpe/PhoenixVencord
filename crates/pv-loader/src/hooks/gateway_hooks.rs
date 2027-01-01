//! Gateway WebSocket observer hooks.
//!
//! Intercepts outbound gateway JSON frames (`observe_gateway_send_text`),
//! zlib inflate output (`observe_gateway_inflate`), and inbound gateway frames
//! (`observe_gateway_frame`). Dispatches events through the plugin chain,
//! feeds `ui_accesskit` / `entity_cache` / `message_logger_ui`, and rewrites
//! or drops frames when `net-active` mode is enabled.

use crate::{
    abi_log, build, dispatch_pending_rest, embedded, hex, host_state, looks_like_user_ptr,
    memory_range_accessible, plugin_chain, try_read_rust_string, try_rewrite_rust_string,
    GetModuleHandleW, GW_FRAME_HITS, GW_INFLATE_HITS, GW_SEND_TEXT_HITS, NET_ACTIVE_MODE,
};
use pv_core::{logging as pvlog, pv_log, ChainOutcome, LogCategory, LogLevel};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

static GW_REWRITE_IDX: AtomicUsize = AtomicUsize::new(0);
static GW_REWRITE_RING: OnceLock<[Mutex<Vec<u8>>; 16]> = OnceLock::new();
static CURRENT_USER_ID: OnceLock<Mutex<Option<String>>> = OnceLock::new();
static IN_VOICE_CHANNEL: AtomicBool = AtomicBool::new(false);
static WATCHING_VC_STREAM: AtomicBool = AtomicBool::new(false);
static ACTIVE_VC_STREAMS: OnceLock<Mutex<std::collections::HashSet<String>>> = OnceLock::new();

pub(crate) fn is_in_voice_channel() -> bool {
    IN_VOICE_CHANNEL.load(Ordering::Acquire)
}

pub(crate) fn is_watching_vc_stream() -> bool {
    WATCHING_VC_STREAM.load(Ordering::Acquire)
}

pub(crate) extern "C" fn observe_gateway_send_text(
    sret: usize,
    self_ptr: usize,
    str_ptr: usize,
    r9: usize,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        observe_gateway_send_text_inner(sret, self_ptr, str_ptr, r9);
    }));
}

fn observe_gateway_send_text_inner(
    _sret: usize,
    _self_ptr: usize,
    str_ptr: usize,
    _r9: usize,
) {
    let n = GW_SEND_TEXT_HITS.fetch_add(1, Ordering::Relaxed);
    if let Some((ptr_idx, len, raw)) = unsafe { try_read_rust_string(str_ptr) } {
        if let Ok(mut json_val) = serde_json::from_str::<serde_json::Value>(&raw) {
            let op = json_val.get("op").and_then(|o| o.as_u64()).unwrap_or(255) as u8;
            let outcome = match host_state().try_lock() {
                Ok(mut hs) => {
                    let out = plugin_chain().run_send(&mut hs, op, &mut json_val);
                    let pending = hs.drain_pending_rest();
                    drop(hs);
                    dispatch_pending_rest(pending);
                    out
                }
                Err(_) => {
                    pv_log!(
                        LogCategory::Gateway,
                        LogLevel::Warn,
                        "pv-loader/gateway_send",
                        "host_state busy; gateway send passed through op={op}"
                    );
                    ChainOutcome::Pass
                }
            };
            let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
            let mut acted = "";
            if active && matches!(outcome, ChainOutcome::Changed) && ptr_idx == 1 {
                if let Ok(new_str) = serde_json::to_string(&json_val) {
                    if unsafe { try_rewrite_rust_string(str_ptr, &new_str) } {
                        acted = " [gw-rewritten]";
                    }
                }
            }
            let tag = match outcome {
                ChainOutcome::Reply { status, .. } => format!("Reply({status})"),
                ChainOutcome::Drop => "Drop".to_string(),
                ChainOutcome::Changed => "Changed".to_string(),
                ChainOutcome::Pass => "Pass".to_string(),
            };
            if n < 25 || !matches!(outcome, ChainOutcome::Pass) {
                abi_log(format!(
                    "[abi] gateway_send_text #{n}: ptr_idx={ptr_idx} len={len} op={op} chain={tag}{acted}"
                ));
            }
            pv_log!(
                LogCategory::Gateway,
                LogLevel::Debug,
                "pv-loader/gateway_send",
                "send #{n} ptr_idx={ptr_idx} len={len} op={op} outcome={tag}{acted}"
            );
            if pvlog::payloads_enabled() {
                let preview = crate::embedded::mcp::redact_secrets(
                    &serde_json::to_string(&json_val)
                        .unwrap_or_default()
                        .chars()
                        .take(512)
                        .collect::<String>(),
                );
                pv_log!(
                    LogCategory::Gateway,
                    LogLevel::Trace,
                    "pv-loader/gateway_send",
                    "send #{n} op={op} payload_preview={preview}"
                );
            }
        } else if n < 25 {
            abi_log(format!(
                "[abi] gateway_send_text #{n}: ptr_idx={ptr_idx} len={len} (non-json)"
            ));
        }
    }
}

pub(crate) extern "C" fn observe_gateway_inflate(
    sret: usize,
    buf: usize,
    ptr: usize,
    len: usize,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        observe_gateway_inflate_inner(sret, buf, ptr, len);
    }));
}

fn observe_gateway_inflate_inner(
    _sret: usize,
    _buf: usize,
    ptr: usize,
    len: usize,
) {
    let n = GW_INFLATE_HITS.fetch_add(1, Ordering::Relaxed);
    if n < 20
        && looks_like_user_ptr(ptr)
        && len > 0
        && len < 16 * 1024 * 1024
        && memory_range_accessible(ptr, len.min(4), false)
    {
        let head = unsafe { std::slice::from_raw_parts(ptr as *const u8, len.min(4)) };
        abi_log(format!(
            "[abi] gateway_inflate #{n}: len={len} head={}",
            hex(head)
        ));
    }
}

unsafe fn rust_alloc_copy_cap(bytes: &[u8]) -> Option<(usize, usize)> {
    let base = GetModuleHandleW(std::ptr::null()) as usize;
    if base == 0 {
        return None;
    }
    let alloc_fn: extern "C" fn(usize, usize) -> *mut u8 =
        std::mem::transmute(base + build::current().rva_rust_alloc);
    let new_cap = bytes.len().next_power_of_two().max(64);
    let new_ptr = alloc_fn(new_cap, 1);
    if new_ptr.is_null() {
        return None;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), new_ptr, bytes.len());
    Some((new_cap, new_ptr as usize))
}

fn stash_gw_frame_bytes(bytes: &[u8]) -> (usize, usize) {
    let ring = GW_REWRITE_RING.get_or_init(|| std::array::from_fn(|_| Mutex::new(Vec::new())));
    let idx = GW_REWRITE_IDX.fetch_add(1, Ordering::Relaxed) % ring.len();
    let mut slot = ring[idx].lock().unwrap_or_else(|e| e.into_inner());
    slot.clear();
    slot.extend_from_slice(bytes);
    (slot.as_ptr() as usize, slot.len())
}

fn bridge_message_logger_dispatch(
    hs: &mut pv_core::HostState,
    ev_name: &str,
    outcome: &ChainOutcome,
    pre_msg_id: u64,
    pre_bulk_ids: &[u64],
    pre_ch_id: &str,
) {
    match ev_name {
        "MESSAGE_DELETE" if matches!(outcome, ChainOutcome::Drop) && pre_msg_id != 0 => {
            pv_log!(
                LogCategory::MessageLogger,
                LogLevel::Debug,
                "pv-loader/gateway_bridge",
                "MESSAGE_DELETE dropped id={pre_msg_id} -> mark_deleted"
            );
            embedded::message_logger_ui::mark_deleted(pre_msg_id);
        }
        "MESSAGE_DELETE_BULK" if matches!(outcome, ChainOutcome::Drop) => {
            pv_log!(
                LogCategory::MessageLogger,
                LogLevel::Debug,
                "pv-loader/gateway_bridge",
                "MESSAGE_DELETE_BULK dropped ids={} -> mark_deleted_batch",
                pre_bulk_ids.len()
            );
            embedded::message_logger_ui::mark_deleted_batch(pre_bulk_ids);
        }
        "MESSAGE_UPDATE" if pre_msg_id != 0 && !pre_ch_id.is_empty() => {
            let key = format!("msg:{pre_ch_id}:{pre_msg_id}");
            if let Some(msg_entry) = hs.kv.get("messageLogger").and_then(|m| m.get(&key)) {
                if msg_entry
                    .get("attachments")
                    .and_then(|a| a.as_array())
                    .is_some_and(|arr| {
                        arr.iter().any(|x| {
                            x.get("deleted")
                                .and_then(|d| d.as_bool())
                                .unwrap_or(false)
                        })
                    })
                {
                    pv_log!(
                        LogCategory::MessageLogger,
                        LogLevel::Debug,
                        "pv-loader/gateway_bridge",
                        "MESSAGE_UPDATE id={pre_msg_id} deleted attachment(s) -> mark_deleted_attachments"
                    );
                    embedded::message_logger_ui::mark_deleted_attachments(pre_msg_id);
                }
                if let Some(edits) = msg_entry.get("editHistory").and_then(|a| a.as_array()) {
                    if !edits.is_empty() {
                        let entries = edits
                            .iter()
                            .map(|e| embedded::message_logger_ui::EditEntry {
                                content: e
                                    .get("content")
                                    .and_then(|x| x.as_str())
                                    .unwrap_or("")
                                    .to_string(),
                                timestamp: e
                                    .get("timestamp")
                                    .and_then(|x| x.as_str())
                                    .unwrap_or("")
                                    .to_string(),
                            })
                            .collect::<Vec<_>>();
                        pv_log!(
                            LogCategory::MessageLogger,
                            LogLevel::Debug,
                            "pv-loader/gateway_bridge",
                            "MESSAGE_UPDATE id={pre_msg_id} editHistory entries={} -> set_edit_history",
                            entries.len()
                        );
                        embedded::message_logger_ui::set_edit_history(pre_msg_id, entries);
                    }
                }
            } else {
                pv_log!(
                    LogCategory::MessageLogger,
                    LogLevel::Debug,
                    "pv-loader/gateway_bridge",
                    "MESSAGE_UPDATE id={pre_msg_id} no messageLogger cache entry for key={key}"
                );
            }
        }
        _ => {}
    }
}

pub(crate) extern "C" fn observe_gateway_frame(
    sret: usize,
    state: usize,
    payload_ptr: usize,
    meta: usize,
) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        observe_gateway_frame_inner(sret, state, payload_ptr, meta);
    }));
}

fn observe_gateway_frame_inner(
    _sret: usize,
    _state: usize,
    payload_ptr: usize,
    _meta: usize,
) {
    let n = GW_FRAME_HITS.fetch_add(1, Ordering::Relaxed);
    if !memory_range_accessible(payload_ptr, 2 * std::mem::size_of::<usize>(), true) {
        return;
    }
    let w = unsafe { std::slice::from_raw_parts_mut(payload_ptr as *mut usize, 2) };
    let (ptr, len, len_slot): (usize, usize, *mut usize) = if w[0] == 0 {
        if memory_range_accessible(w[1], 3 * std::mem::size_of::<usize>(), true) {
            let inner = unsafe { std::slice::from_raw_parts_mut(w[1] as *mut usize, 3) };
            (inner[1], inner[2], &mut inner[2] as *mut usize)
        } else {
            (0, 0, std::ptr::null_mut())
        }
    } else {
        (w[0], w[1], &mut w[1] as *mut usize)
    };
    if len == 0 || len >= 16 * 1024 * 1024 || !memory_range_accessible(ptr, len, true) {
        return;
    }
    let slice = unsafe { std::slice::from_raw_parts_mut(ptr as *mut u8, len) };
    if slice[0] == 0x83 {
        if n < 20 {
            abi_log(format!("[abi] gateway_frame #{n}: ETF len={len}"));
        }
        return;
    }
    let Ok(mut v) = serde_json::from_slice::<serde_json::Value>(slice) else {
        if n < 20 {
            abi_log(format!(
                "[abi] gateway_frame #{n}: raw len={len} head={}",
                hex(&slice[..len.min(4)])
            ));
        }
        return;
    };

    let op = v.get("op").and_then(|x| x.as_u64());
    let mut t_owned = v.get("t").and_then(|x| x.as_str()).map(str::to_string);
    let mut outcome = ChainOutcome::Pass;
    let mut plugin_logs = Vec::new();
    if op == Some(0) {
        // Short-circuit synthetic MessageLogger purge frames so MessageLogger does
        // not re-intercept the MESSAGE_DELETE that it just requested to remove a
        // cleared row from Discord's MessageStore.
        if v.pointer("/d/mlDeleted")
            .and_then(|x| x.as_bool())
            .unwrap_or(false)
        {
            return;
        }
        let mut rewrite_t: Option<String> = None;
        if let (Some(ref ev_name), Some(d_val)) = (t_owned.as_deref(), v.get_mut("d")) {
            match *ev_name {
                "READY" => {
                    if let Some(uid) = d_val.pointer("/user/id").and_then(|x| x.as_str()) {
                        if let Ok(mut g) = CURRENT_USER_ID.get_or_init(|| Mutex::new(None)).lock() {
                            *g = Some(uid.to_string());
                        }
                    }
                    IN_VOICE_CHANNEL.store(false, Ordering::Release);
                    WATCHING_VC_STREAM.store(false, Ordering::Release);
                    if let Ok(mut st) = ACTIVE_VC_STREAMS
                        .get_or_init(|| Mutex::new(std::collections::HashSet::new()))
                        .lock()
                    {
                        st.clear();
                    }
                    if let Some(loc) = d_val
                        .pointer("/user_settings/locale")
                        .or_else(|| d_val.get("locale"))
                        .and_then(|x| x.as_str())
                    {
                        pv_core::set_discord_locale(loc);
                    }
                }
                "VOICE_STATE_UPDATE" => {
                    if let Some(uid) = d_val.get("user_id").and_then(|x| x.as_str()) {
                        let is_me = CURRENT_USER_ID
                            .get_or_init(|| Mutex::new(None))
                            .lock()
                            .ok()
                            .and_then(|g| g.as_deref().map(|me| me == uid))
                            .unwrap_or(false);
                        if is_me {
                            let in_vc = d_val
                                .get("channel_id")
                                .and_then(|x| x.as_str())
                                .is_some();
                            IN_VOICE_CHANNEL.store(in_vc, Ordering::Release);
                            if !in_vc {
                                WATCHING_VC_STREAM.store(false, Ordering::Release);
                                if let Ok(mut st) = ACTIVE_VC_STREAMS
                                    .get_or_init(|| Mutex::new(std::collections::HashSet::new()))
                                    .lock()
                                {
                                    st.clear();
                                }
                            }
                        }
                    }
                }
                "STREAM_CREATE" => {
                    if let Some(sk) = d_val.get("stream_key").and_then(|x| x.as_str()) {
                        if let Ok(mut st) = ACTIVE_VC_STREAMS
                            .get_or_init(|| Mutex::new(std::collections::HashSet::new()))
                            .lock()
                        {
                            st.insert(sk.to_string());
                            WATCHING_VC_STREAM.store(!st.is_empty(), Ordering::Release);
                        }
                    }
                }
                "STREAM_DELETE" => {
                    if let Some(sk) = d_val.get("stream_key").and_then(|x| x.as_str()) {
                        if let Ok(mut st) = ACTIVE_VC_STREAMS
                            .get_or_init(|| Mutex::new(std::collections::HashSet::new()))
                            .lock()
                        {
                            st.remove(sk);
                            WATCHING_VC_STREAM.store(!st.is_empty(), Ordering::Release);
                        }
                    }
                }
                "USER_SETTINGS_UPDATE" => {
                    if let Some(loc) = d_val.get("locale").and_then(|x| x.as_str()) {
                        pv_core::set_discord_locale(loc);
                    }
                }
                _ => {}
            }
            embedded::ui_accesskit::ingest_gateway_dispatch(ev_name, d_val);
            embedded::hide_attachments_ui::ingest_gateway_dispatch(ev_name, d_val);
            pv_plugins::entity_cache::ingest_dispatch(ev_name, d_val);
            let native_ui = embedded::message_logger_ui::is_native_ui_installed();
            let pre_ev = ev_name.to_string();
            let pre_msg_id = d_val
                .get("id")
                .and_then(|x| x.as_str())
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            let pre_bulk_ids: Vec<u64> = if pre_ev == "MESSAGE_DELETE_BULK" {
                d_val
                    .get("ids")
                    .and_then(|x| x.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().and_then(|s| s.parse::<u64>().ok()))
                            .collect()
                    })
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            let pre_ch_id = d_val
                .get("channel_id")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();

            if let Ok(mut hs) = host_state().lock() {
                embedded::message_logger_ui::sync_config_from_host(&hs.config);
                hs.kv
                    .entry("messageLogger".to_string())
                    .or_default()
                    .insert(
                        "_pv_native_ui".to_string(),
                        serde_json::Value::Bool(native_ui),
                    );
                outcome = plugin_chain().run_dispatch(&mut hs, ev_name, d_val);
                if *ev_name == "READY" {
                    let owners = hs
                        .kv
                        .get("forceOwnerCrown")
                        .map(|m| m.keys().filter(|k| k.starts_with("owner:")).count())
                        .unwrap_or(0);
                    crate::abi_log(format!("[foc] READY indexed {owners} guild owners"));
                }
                if pvlog::payloads_enabled() && *ev_name == "GUILD_MEMBER_LIST_UPDATE" {
                    let gid = d_val.get("guild_id").and_then(|x| x.as_str()).unwrap_or("?");
                    let lid = d_val.get("id").and_then(|x| x.as_str()).unwrap_or("everyone");
                    let ops_summary: Vec<String> = d_val
                        .get("ops")
                        .and_then(|x| x.as_array())
                        .map(|ops| {
                            ops.iter()
                                .map(|op| {
                                    let kind = op.get("op").and_then(|x| x.as_str()).unwrap_or("?");
                                    let r0 = op.pointer("/range/0").and_then(|x| x.as_u64());
                                    let r1 = op.pointer("/range/1").and_then(|x| x.as_u64());
                                    let nitems = op.get("items").and_then(|x| x.as_array()).map(|a| a.len());
                                    format!("{kind}({r0:?},{r1:?},n={nitems:?})")
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let groups_len = d_val.get("groups").and_then(|x| x.as_array()).map(|a| a.len()).unwrap_or(0);
                    crate::abi_log(format!(
                        "[foc-mlu] guild={gid} list={lid} groups={groups_len} ops=[{}] outcome={outcome:?}",
                        ops_summary.join(",")
                    ));
                }
                if *ev_name == "GUILD_MEMBER_LIST_UPDATE"
                    && hs.config.is_enabled("forceOwnerCrown", false)
                    && hs
                        .config
                        .plugins
                        .get("forceOwnerCrown")
                        .and_then(|p| p.settings.get("showOfflineOwner"))
                        .and_then(|v| v.as_bool())
                        .unwrap_or(true)
                {
                    if let Some(gid) = d_val.get("guild_id").and_then(|x| x.as_str()) {
                        if let Some(owner_id) = pv_plugins::force_owner_crown::offline_owner::claim_owner_fetch(gid) {
                            let gid_owned = gid.to_string();
                            let oid_owned = owner_id.clone();
                            std::thread::Builder::new()
                                .name("pv-foc-owner-fetch".into())
                                .spawn(move || {
                                    let path = format!("/guilds/{gid_owned}/members/{oid_owned}");
                                    let dreq = embedded::mcp::http::DiscordRequest {
                                        method: "GET",
                                        path: &path,
                                        query: Vec::new(),
                                        body: None,
                                        audit_reason: None,
                                        idempotent: None,
                                    };
                                    match embedded::mcp::http::send_discord(dreq) {
                                        Ok(member) => {
                                            let roles = member
                                                .get("roles")
                                                .cloned()
                                                .unwrap_or(serde_json::Value::Null);
                                            pv_plugins::force_owner_crown::offline_owner::set_fetched_owner_member(
                                                &gid_owned,
                                                member,
                                            );
                                            crate::abi_log(format!(
                                                "[foc-offline] fetched owner member guild={gid_owned} owner={oid_owned} roles={roles}"
                                            ));
                                        }
                                        Err(e) => {
                                            pv_plugins::force_owner_crown::offline_owner::release_owner_fetch(
                                                &gid_owned,
                                            );
                                            crate::abi_log(format!(
                                                "[foc-offline] fetch owner failed guild={gid_owned} owner={oid_owned} err={e:?}"
                                            ));
                                        }
                                    }
                                })
                                .ok();
                        }
                    }
                }
                if native_ui {
                    bridge_message_logger_dispatch(
                        &mut hs,
                        &pre_ev,
                        &outcome,
                        pre_msg_id,
                        &pre_bulk_ids,
                        &pre_ch_id,
                    );
                }
                if !hs.logs.is_empty() {
                    plugin_logs.append(&mut hs.logs);
                }
                let pending = hs.drain_pending_rest();
                drop(hs);
                dispatch_pending_rest(pending);
            } else {
                pv_log!(
                    LogCategory::Gateway,
                    LogLevel::Error,
                    "pv-loader/gateway_bridge",
                    "host_state lock poisoned during dispatch event={ev_name}"
                );
            }
            if matches!(outcome, ChainOutcome::Changed) {
                rewrite_t = d_val
                    .as_object_mut()
                    .and_then(|obj| obj.remove("_pv_rewrite_t"))
                    .and_then(|val| val.as_str().map(str::to_string));
            }
        }
        if let Some(new_t) = rewrite_t {
            if let Some(v_obj) = v.as_object_mut() {
                v_obj.insert("t".to_string(), serde_json::Value::String(new_t.clone()));
            }
            t_owned = Some(new_t);
        }
    }
    for line in plugin_logs {
        abi_log(format!("[plugin] {line}"));
    }

    // Inject a queued synthetic `MESSAGE_DELETE` (`mlDeleted: true`) into the
    // very next `op == 11` heartbeat ACK, `TYPING_START`, or `PRESENCE_UPDATE`
    // frame (safe to replace without losing unread/message state).
    let can_inject_purge = op == Some(11)
        || (op == Some(0) && matches!(t_owned.as_deref(), Some("TYPING_START" | "PRESENCE_UPDATE")));
    if can_inject_purge {
        if let Some(purge_json) = embedded::message_logger_ui::pop_pending_purge_delete_json() {
            let purge_bytes = purge_json.into_bytes();
            let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
            if active && !len_slot.is_null() {
                if w[0] == 0 {
                    let inner = unsafe { std::slice::from_raw_parts_mut(w[1] as *mut usize, 3) };
                    let cap = inner[0];
                    if purge_bytes.len() <= cap {
                        unsafe {
                            std::ptr::copy_nonoverlapping(
                                purge_bytes.as_ptr(),
                                inner[1] as *mut u8,
                                purge_bytes.len(),
                            );
                            inner[2] = purge_bytes.len();
                        }
                        abi_log(format!(
                            "[ml-purge] injected synthetic MESSAGE_DELETE on op={op:?} t={t_owned:?} (in-place)"
                        ));
                        return;
                    } else if let Some((new_cap, new_ptr)) =
                        unsafe { rust_alloc_copy_cap(&purge_bytes) }
                    {
                        inner[0] = new_cap;
                        inner[1] = new_ptr;
                        inner[2] = purge_bytes.len();
                        abi_log(format!(
                            "[ml-purge] injected synthetic MESSAGE_DELETE on op={op:?} t={t_owned:?} (alloc)"
                        ));
                        return;
                    }
                } else if purge_bytes.len() <= len {
                    slice[..purge_bytes.len()].copy_from_slice(&purge_bytes);
                    unsafe { *len_slot = purge_bytes.len() };
                    abi_log(format!(
                        "[ml-purge] injected synthetic MESSAGE_DELETE on op={op:?} t={t_owned:?} (slice)"
                    ));
                    return;
                } else {
                    let (new_ptr, new_len) = stash_gw_frame_bytes(&purge_bytes);
                    w[0] = new_ptr;
                    w[1] = new_len;
                    abi_log(format!(
                        "[ml-purge] injected synthetic MESSAGE_DELETE on op={op:?} t={t_owned:?} (stashed)"
                    ));
                    return;
                }
            }
        }
    }

    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    let mut acted = "";
    if active && !len_slot.is_null() {
        match outcome {
            ChainOutcome::Drop => {
                let noop = b"{\"op\":11}";
                if len >= noop.len() {
                    slice[..noop.len()].copy_from_slice(noop);
                    unsafe { *len_slot = noop.len() };
                    acted = " [gw-dropped->op11]";
                }
            }
            ChainOutcome::Changed => {
                if let Ok(new_bytes) = serde_json::to_vec(&v) {
                    if w[0] == 0 {
                        let inner = unsafe { std::slice::from_raw_parts_mut(w[1] as *mut usize, 3) };
                        let cap = inner[0];
                        if new_bytes.len() <= cap {
                            unsafe {
                                std::ptr::copy_nonoverlapping(
                                    new_bytes.as_ptr(),
                                    inner[1] as *mut u8,
                                    new_bytes.len(),
                                );
                                inner[2] = new_bytes.len();
                            }
                            acted = " [gw-dispatch-rewritten]";
                        } else if let Some((new_cap, new_ptr)) =
                            unsafe { rust_alloc_copy_cap(&new_bytes) }
                        {
                            inner[0] = new_cap;
                            inner[1] = new_ptr;
                            inner[2] = new_bytes.len();
                            acted = " [gw-dispatch-rewritten-alloc]";
                        } else {
                            acted = " [gw-dispatch-too-large]";
                        }
                    } else if new_bytes.len() <= len {
                        slice[..new_bytes.len()].copy_from_slice(&new_bytes);
                        unsafe { *len_slot = new_bytes.len() };
                        acted = " [gw-dispatch-rewritten]";
                    } else {
                        let (new_ptr, new_len) = stash_gw_frame_bytes(&new_bytes);
                        w[0] = new_ptr;
                        w[1] = new_len;
                        acted = " [gw-dispatch-rewritten-alloc]";
                    }
                }
            }
            _ => {}
        }
    }

    if n < 20 || !matches!(outcome, ChainOutcome::Pass) {
        let t_disp = t_owned.as_deref().unwrap_or("-");
        abi_log(format!(
            "[abi] gateway_frame #{n}: JSON len={len} op={op:?} t={t_disp} chain={outcome:?}{acted}"
        ));
    }
    pv_log!(
        LogCategory::Gateway,
        LogLevel::Debug,
        "pv-loader/gateway_frame",
        "frame #{n} len={len} op={op:?} event={} outcome={outcome:?}{acted}",
        t_owned.as_deref().unwrap_or("-")
    );
    if pvlog::payloads_enabled() && op == Some(0) {
        let preview = crate::embedded::mcp::redact_secrets(
            &v.to_string().chars().take(512).collect::<String>(),
        );
        pv_log!(
            LogCategory::Gateway,
            LogLevel::Trace,
            "pv-loader/gateway_frame",
            "dispatch event={} payload_preview={preview}",
            t_owned.as_deref().unwrap_or("-")
        );
    }
}
