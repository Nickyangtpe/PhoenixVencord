//! Native GPUI UI hook prototype for `hideAttachments` on Discord Phoenix.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/hideAttachments/index.ts` (GPL-3.0-or-later).
//!
//! On Discord Phoenix `2.0.102170`, `sub_147EC3830` (RVA `0x07ec_3830`,
//! `row_attachments\tiles.rs`) builds the GPUI element for a single attachment tile:
//! `(sret, props, a3, a4) -> sret`
//! - `props + 0x00`: `u8` presence tag
//! - `props + 0x08`: `u64` `attachment_id` snowflake (NOT `message_id`)
//! - When skipped/empty, `sub_147EC3830` calls `sub_14A636360(sret)` (empty `AnyElement` /
//!   `gpui::Empty` constructor thunk -> `0x0ce9_fbd0`) and returns `sret`.
//!
//! Because `props` carries `attachment_id` rather than `message_id`, this module
//! maintains a bounded `attachment_id -> message_id` map populated from incoming
//! Gateway `READY` / `MESSAGE_CREATE` / `MESSAGE_UPDATE` dispatches.

use super::memory::is_readable;
use crate::{build, detour};
use pv_core::{pv_log, LogCategory, LogLevel};
use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

const ATTACHMENT_PROPS_ID_OFFSET: usize = 0x08;
const ATTACHMENT_PROPS_MIN_READ_LEN: usize = 0x10;
const MAX_ATTACHMENT_MAP_ENTRIES: usize = 8192;

static INSTALLED: AtomicBool = AtomicBool::new(false);
static TRAMP: AtomicU64 = AtomicU64::new(0);
static EMBEDS_TRAMP: AtomicU64 = AtomicU64::new(0);
static ROW_ATT_A_TRAMP: AtomicU64 = AtomicU64::new(0);
static ROW_ATT_B_TRAMP: AtomicU64 = AtomicU64::new(0);
static EMPTY_ELEMENT_FN: AtomicU64 = AtomicU64::new(0);
static ATTACHMENTS_EMPTY_VTABLE: AtomicU64 = AtomicU64::new(0);
static HITS: AtomicU64 = AtomicU64::new(0);
static EMBED_HITS: AtomicU64 = AtomicU64::new(0);
static ROW_ATT_HITS: AtomicU64 = AtomicU64::new(0);
static HIDDEN_HITS: AtomicU64 = AtomicU64::new(0);

const MESSAGE_ID_OFFSET: usize = 0x1e8;
const MESSAGE_MIN_READ_LEN: usize = 0x1f0;

/// Two-register return value (data pointer in RAX, vtable pointer in RDX) used by
/// `sub_147FDFEC9` and its callers `sub_14656FA20` / `sub_14656F9D0`.
///
/// These native functions use Rust's internal ABI, which returns a 16-byte
/// `(data, vtable)` pair in RAX:RDX. A plain `extern "C" fn(...) -> usize`
/// wrapper drops RDX, leaving callers with a garbage vtable pointer.
#[repr(C)]
#[derive(Clone, Copy)]
struct FatPtr {
    data: usize,
    vtable: usize,
}

impl FatPtr {
    fn empty() -> Self {
        Self {
            data: 0,
            vtable: ATTACHMENTS_EMPTY_VTABLE.load(Ordering::Acquire) as usize,
        }
    }
}

type AttachmentTileFn = unsafe extern "C" fn(usize, usize, usize, usize) -> usize;
type RowEmbedsRenderFn = unsafe extern "C" fn(
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
) -> usize;
type RowAttachmentsAFn = unsafe extern "Rust" fn(
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
) -> FatPtr;
type RowAttachmentsBFn =
    unsafe extern "Rust" fn(usize, usize, usize, usize) -> FatPtr;
type EmptyElementFn = unsafe extern "C" fn(usize) -> usize;

struct AttachmentMap {
    map: HashMap<u64, u64>,
    order: VecDeque<u64>,
}

impl AttachmentMap {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    fn insert(&mut self, attachment_id: u64, message_id: u64) {
        if attachment_id == 0 || message_id == 0 {
            return;
        }
        if self.map.insert(attachment_id, message_id).is_none() {
            self.order.push_back(attachment_id);
            while self.order.len() > MAX_ATTACHMENT_MAP_ENTRIES {
                if let Some(evicted) = self.order.pop_front() {
                    self.map.remove(&evicted);
                }
            }
        }
    }

    fn get(&self, attachment_id: u64) -> Option<u64> {
        self.map.get(&attachment_id).copied()
    }
}

fn attachment_map() -> &'static Mutex<AttachmentMap> {
    static MAP: OnceLock<Mutex<AttachmentMap>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(AttachmentMap::new()))
}

fn hidden_messages() -> &'static Mutex<HashSet<u64>> {
    static HIDDEN: OnceLock<Mutex<HashSet<u64>>> = OnceLock::new();
    HIDDEN.get_or_init(|| Mutex::new(HashSet::new()))
}

fn observed_media_messages() -> &'static Mutex<HashSet<u64>> {
    static OBSERVED: OnceLock<Mutex<HashSet<u64>>> = OnceLock::new();
    OBSERVED.get_or_init(|| Mutex::new(HashSet::new()))
}

pub fn record_observed_media(message_id: u64) {
    if message_id == 0 {
        return;
    }
    if let Ok(mut set) = observed_media_messages().lock() {
        set.insert(message_id);
    }
}

pub fn has_observed_media(message_id: u64) -> bool {
    if message_id == 0 {
        return false;
    }
    observed_media_messages()
        .lock()
        .map(|set| set.contains(&message_id))
        .unwrap_or(false)
}

pub fn set_message_hidden(message_id: u64, hidden: bool) {
    if message_id == 0 {
        return;
    }
    if let Ok(mut set) = hidden_messages().lock() {
        if hidden {
            set.insert(message_id);
        } else {
            set.remove(&message_id);
        }
    }
}

pub fn is_message_hidden(message_id: u64) -> bool {
    hidden_messages()
        .try_lock()
        .map(|set| set.contains(&message_id))
        .unwrap_or(false)
}

pub fn index_message_attachments(msg: &Value) {
    let Some(msg_id) = msg
        .get("id")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<u64>().ok())
    else {
        return;
    };
    let Some(atts) = msg.get("attachments").and_then(Value::as_array) else {
        return;
    };
    if atts.is_empty() {
        return;
    }
    if let Ok(mut map) = attachment_map().lock() {
        for att in atts {
            if let Some(att_id) = att
                .get("id")
                .and_then(Value::as_str)
                .and_then(|s| s.parse::<u64>().ok())
            {
                map.insert(att_id, msg_id);
            }
        }
    }
}

pub fn ingest_gateway_dispatch(event_name: &str, d: &Value) {
    match event_name {
        "MESSAGE_CREATE" | "MESSAGE_UPDATE" => {
            index_message_attachments(d);
        }
        _ => {}
    }
}

pub fn ingest_rest_response(method: pv_core::HttpMethod, route: &str, body: Option<&Value>) {
    if method != pv_core::HttpMethod::Get {
        return;
    }
    if !route.contains("/channels/") || !route.contains("/messages") {
        return;
    }
    let Some(val) = body else {
        return;
    };
    match val {
        Value::Array(items) => {
            for msg in items {
                index_message_attachments(msg);
            }
        }
        Value::Object(_) => {
            index_message_attachments(val);
        }
        _ => {}
    }
}

fn is_plugin_enabled() -> bool {
    crate::host_state()
        .try_lock()
        .map(|hs| hs.config.is_enabled("hideAttachments", false))
        .unwrap_or(false)
}

fn should_hide_attachment(enabled: bool, attachment_id: u64) -> Option<u64> {
    if !enabled || attachment_id == 0 {
        return None;
    }
    let msg_id = attachment_map().try_lock().ok()?.get(attachment_id)?;
    if hidden_messages().try_lock().ok()?.contains(&msg_id) {
        Some(msg_id)
    } else {
        None
    }
}

unsafe extern "C" fn attachment_tile_detour(
    sret: usize,
    props: usize,
    a3: usize,
    a4: usize,
) -> usize {
    let orig: AttachmentTileFn = std::mem::transmute(TRAMP.load(Ordering::Acquire));
    if props < 0x10000 || !is_readable(props, ATTACHMENT_PROPS_MIN_READ_LEN) {
        return orig(sret, props, a3, a4);
    }

    let attachment_id =
        std::ptr::read_unaligned((props + ATTACHMENT_PROPS_ID_OFFSET) as *const u64);
    let hit = HITS.fetch_add(1, Ordering::Relaxed) + 1;
    let enabled = is_plugin_enabled();

    if let Some(msg_id) = should_hide_attachment(enabled, attachment_id) {
        let empty_fn_addr = EMPTY_ELEMENT_FN.load(Ordering::Acquire);
        if empty_fn_addr != 0 {
            let n = HIDDEN_HITS.fetch_add(1, Ordering::Relaxed) + 1;
            if n <= 16 {
                let msg = format!(
                    "[ha-ui] HIDDEN #{n} att_id={attachment_id} msg_id={msg_id}"
                );
                crate::abi_log(msg.clone());
                pv_log!(
                    LogCategory::Hook,
                    LogLevel::Info,
                    "pv-loader/hide_attachments_ui",
                    "{msg}"
                );
            }
            let empty_fn: EmptyElementFn = std::mem::transmute(empty_fn_addr);
            let _ = empty_fn(sret);
            return sret;
        }
    }

    let _ = hit;

    orig(sret, props, a3, a4)
}

unsafe fn read_message_id(msg_ptr: usize) -> Option<u64> {
    if msg_ptr < 0x10000 || !is_readable(msg_ptr, MESSAGE_MIN_READ_LEN) {
        return None;
    }
    let id = std::ptr::read_unaligned((msg_ptr + MESSAGE_ID_OFFSET) as *const u64);
    (id != 0).then_some(id)
}

unsafe extern "C" fn row_embeds_render_detour(
    sret: usize,
    msg_ptr: usize,
    a3: usize,
    a4: usize,
    a5: usize,
    a6: usize,
    a7: usize,
    a8: usize,
    a9: usize,
    a10: usize,
) -> usize {
    let tramp = EMBEDS_TRAMP.load(Ordering::Acquire);
    let orig: RowEmbedsRenderFn = std::mem::transmute(tramp);
    let hit = EMBED_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    let enabled = is_plugin_enabled();
    let msg_id = read_message_id(msg_ptr);

    let _ = hit;

    if enabled {
        if let Some(id) = msg_id {
            if is_message_hidden(id) && sret >= 0x10000 && is_readable(sret, 24) {
                let n = HIDDEN_HITS.fetch_add(1, Ordering::Relaxed) + 1;
                if n <= 16 {
                    let msg = format!("[ha-ui] HIDDEN_EMBED #{n} msg_id={id}");
                    crate::abi_log(msg.clone());
                    pv_log!(
                        LogCategory::Hook,
                        LogLevel::Info,
                        "pv-loader/hide_attachments_ui",
                        "{msg}"
                    );
                }
                let out = sret as *mut usize;
                *out = 0;
                *out.add(1) = 8;
                *out.add(2) = 0;
                return sret;
            }
        }
    }

    let ret = orig(sret, msg_ptr, a3, a4, a5, a6, a7, a8, a9, a10);
    if let Some(id) = msg_id {
        if sret >= 0x10000 && is_readable(sret, 24) {
            let p = sret as *const usize;
            let w2 = *p.add(2);
            if w2 > 0 && w2 < 1024 {
                record_observed_media(id);
            }
        }
    }
    ret
}

unsafe extern "Rust" fn row_attachments_a_detour(
    msg_ptr: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
    a6: usize,
    a7: usize,
    a8: usize,
) -> FatPtr {
    let tramp = ROW_ATT_A_TRAMP.load(Ordering::Acquire);
    let orig: RowAttachmentsAFn = std::mem::transmute(tramp);
    let hit = ROW_ATT_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    let enabled = is_plugin_enabled();
    let msg_id = read_message_id(msg_ptr);

    let _ = hit;

    if enabled {
        if let Some(id) = msg_id {
            if is_message_hidden(id) {
                let n = HIDDEN_HITS.fetch_add(1, Ordering::Relaxed) + 1;
                if n <= 16 {
                    let msg = format!("[ha-ui] HIDDEN_ROW_ATT_A #{n} msg_id={id}");
                    crate::abi_log(msg.clone());
                    pv_log!(
                        LogCategory::Hook,
                        LogLevel::Info,
                        "pv-loader/hide_attachments_ui",
                        "{msg}"
                    );
                }
                return FatPtr::empty();
            }
        }
    }

    let ret = orig(msg_ptr, a2, a3, a4, a5, a6, a7, a8);
    if ret.data != 0 {
        if let Some(id) = msg_id {
            record_observed_media(id);
        }
    }
    ret
}

unsafe extern "Rust" fn row_attachments_b_detour(
    msg_ptr: usize,
    a2: usize,
    a3: usize,
    a4: usize,
) -> FatPtr {
    let tramp = ROW_ATT_B_TRAMP.load(Ordering::Acquire);
    let orig: RowAttachmentsBFn = std::mem::transmute(tramp);
    let hit = ROW_ATT_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    let enabled = is_plugin_enabled();
    let msg_id = read_message_id(msg_ptr);

    let _ = hit;

    if enabled {
        if let Some(id) = msg_id {
            if is_message_hidden(id) {
                let n = HIDDEN_HITS.fetch_add(1, Ordering::Relaxed) + 1;
                if n <= 16 {
                    let msg = format!("[ha-ui] HIDDEN_ROW_ATT_B #{n} msg_id={id}");
                    crate::abi_log(msg.clone());
                    pv_log!(
                        LogCategory::Hook,
                        LogLevel::Info,
                        "pv-loader/hide_attachments_ui",
                        "{msg}"
                    );
                }
                return FatPtr::empty();
            }
        }
    }

    let ret = orig(msg_ptr, a2, a3, a4);
    if ret.data != 0 {
        if let Some(id) = msg_id {
            record_observed_media(id);
        }
    }
    ret
}

pub fn install(base: usize) -> Result<(), String> {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    let prof = build::current();
    if prof.attachment_tile.rva == 0 || prof.rva_empty_element == 0 {
        INSTALLED.store(false, Ordering::Release);
        return Err("hide_attachments_ui hook not mapped for this build".into());
    }
    let target = detour::HookTarget {
        name: prof.attachment_tile.name,
        rva: prof.attachment_tile.rva,
        expected_prologue: prof.attachment_tile.expected_prologue,
        fallback_sig: prof.attachment_tile.fallback_sig,
    };
    match detour::install_wrapper_detour(
        base,
        &target,
        attachment_tile_detour as *const () as usize,
    ) {
        Ok((_page, tramp)) => {
            EMPTY_ELEMENT_FN.store((base + prof.rva_empty_element) as u64, Ordering::Release);
            if prof.rva_attachments_empty_vtable != 0 {
                ATTACHMENTS_EMPTY_VTABLE
                    .store((base + prof.rva_attachments_empty_vtable) as u64, Ordering::Release);
            }
            TRAMP.store(tramp as u64, Ordering::Release);
        }
        Err(e) => {
            INSTALLED.store(false, Ordering::Release);
            return Err(e);
        }
    }

    for (spec, slot, detour_fn) in [
        (
            &prof.row_embeds_render,
            &EMBEDS_TRAMP,
            row_embeds_render_detour as *const () as usize,
        ),
        (
            &prof.row_attachments_a,
            &ROW_ATT_A_TRAMP,
            row_attachments_a_detour as *const () as usize,
        ),
        (
            &prof.row_attachments_b,
            &ROW_ATT_B_TRAMP,
            row_attachments_b_detour as *const () as usize,
        ),
    ] {
        if spec.rva != 0 {
            let t = detour::HookTarget {
                name: spec.name,
                rva: spec.rva,
                expected_prologue: spec.expected_prologue,
                fallback_sig: spec.fallback_sig,
            };
            match detour::install_wrapper_detour(base, &t, detour_fn) {
                Ok((_page, tramp)) => {
                    slot.store(tramp as u64, Ordering::Release);
                }
                Err(e) => {
                    pv_log!(
                        LogCategory::Hook,
                        LogLevel::Warn,
                        "pv-loader/hide_attachments_ui",
                        "optional hook {} failed: {e}",
                        spec.name
                    );
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn maps_attachments_and_checks_hidden_messages() {
        index_message_attachments(&json!({
            "id": "990001",
            "attachments": [
                { "id": "880001", "filename": "a.png" },
                { "id": "880002", "filename": "b.png" }
            ]
        }));
        assert_eq!(should_hide_attachment(true, 880001), None);
        set_message_hidden(990001, true);
        assert_eq!(should_hide_attachment(false, 880001), None);
        assert_eq!(should_hide_attachment(true, 880001), Some(990001));
        assert_eq!(should_hide_attachment(true, 880002), Some(990001));
        assert_eq!(should_hide_attachment(true, 880099), None);
        set_message_hidden(990001, false);
        assert_eq!(should_hide_attachment(true, 880001), None);
    }

    #[test]
    fn evicts_oldest_entries_when_map_is_full() {
        let mut map = AttachmentMap::new();
        for i in 1..=(MAX_ATTACHMENT_MAP_ENTRIES as u64 + 2) {
            map.insert(i, i + 10_000);
        }
        assert_eq!(map.get(1), None);
        assert_eq!(map.get(2), None);
        assert_eq!(map.get(3), Some(10_003));
        assert_eq!(
            map.get(MAX_ATTACHMENT_MAP_ENTRIES as u64 + 2),
            Some(MAX_ATTACHMENT_MAP_ENTRIES as u64 + 10_002)
        );
    }

    #[test]
    fn ingests_rest_message_history_arrays() {
        let msgs = json!([
            {
                "id": "990101",
                "attachments": [{ "id": "880101", "filename": "photo.png" }]
            },
            {
                "id": "990102",
                "attachments": [{ "id": "880102", "filename": "doc.pdf" }]
            }
        ]);
        ingest_rest_response(
            pv_core::HttpMethod::Get,
            "/api/v9/channels/12345/messages?limit=50",
            Some(&msgs),
        );
        set_message_hidden(990101, true);
        assert_eq!(should_hide_attachment(true, 880101), Some(990101));
        assert_eq!(should_hide_attachment(true, 880102), None);
        set_message_hidden(990101, false);
    }
}
