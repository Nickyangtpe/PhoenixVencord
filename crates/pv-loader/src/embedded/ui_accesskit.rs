//! In-process embedded AccessKit UI reader & action dispatcher for Discord Phoenix.
//!
//! Replaces external window manipulation (`IUIAutomation` COM / `HWND` /
//! `PostMessageW`) with direct in-process hooks inside `Discord.exe`:
//! - `rva_accesskit_update` (`0x0f0a_01a0` on `2.0.101989`): intercepts every live
//!   `TreeUpdate` (`0x68` bytes) delivered from GPUI's `WindowsWindow` — even when
//!   no external UIA client has activated the `Adapter` (`win + 0x1988 == 0xff`).
//! - `rva_accesskit_adapter_new` (`0x0da4_94c9` on `2.0.101989`): captures the live
//!   `ActionHandler` fat pointer `(data, vtable)` from `AdapterInner::new` so
//!   actions (`Click`, `Focus`, `ScrollIntoView`, `SetValue`) can be dispatched
//!   in-process directly through `vtable + 0x18` (`fn do_action`).
//!
//! Zero `IUIAutomation`, zero `HWND`, zero `PostMessageW`, zero self-bot REST,
//! zero raw token reads.

use crate::build;
use crate::detour;
use crate::embedded::memory::is_readable;
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{OnceLock, RwLock};

// ---------------------------------------------------------------------------
// Observed ABI constants (`Discord.exe` `2.0.101989`, `accesskit-0.25.2`)
// ---------------------------------------------------------------------------

/// Stride of each `(NodeId, Node)` entry in `TreeUpdate.nodes`.
/// Observed at `0x12130eda`: `add rcx, 0x88`.
const TREE_UPDATE_NODE_STRIDE: usize = 0x88;

/// Offset of `Vec<(NodeId, Node)>` inside `TreeUpdate` (`0x68` bytes).
/// Observed at `0x12130eed`: `+0x00` cap, `+0x08` ptr, `+0x10` len.
const TREE_UPDATE_VEC_OFFSET: usize = 0x00;

/// Offset of `focus: NodeId` inside `TreeUpdate` (`0x68` bytes).
const TREE_UPDATE_FOCUS_OFFSET: usize = 0x60;

/// Offset of `TreeId` inside `TreeUpdate` (`0x68` bytes).
const TREE_UPDATE_TREE_ID_OFFSET: usize = 0x50;

/// `Option<Tree>` sentinel for `None` inside `TreeUpdate + 0x18`.
const TREE_UPDATE_TREE_NONE: u64 = 0xffff_ffff_ffff_fffe;

/// `Action` discriminants written to `ActionRequest + 0x40` in `accesskit_windows`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    Click = 0x00,
    Focus = 0x01,
    ScrollIntoView = 0x0f,
    SetValue = 0x14,
}

/// `ActionRequest` (`0x48` bytes) matching `accesskit_windows` stack layout.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawActionRequest {
    pub data_tag: u32,
    pub _pad0: u32,
    pub data_ptr: u64,
    pub data_len: u64,
    /// `TreeId` (16 bytes, `0` = `TreeId::ROOT`) + padding/metadata observed at `+0x18..+0x38`.
    pub target_tree: [u8; 32],
    pub target_node: u64,
    pub action: u8,
    pub _pad1: [u8; 7],
}

// ---------------------------------------------------------------------------
// Captured in-process node cache
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CachedNode {
    pub id: u64,
    pub role: u8,
    pub name: String,
    pub author_id: String,
    pub value: String,
    pub placeholder: String,
    pub read_only: bool,
    pub selected: bool,
    pub children: Vec<u64>,
}

#[derive(Default)]
struct AccessKitState {
    nodes: BTreeMap<u64, CachedNode>,
    focus_node: u64,
    action_data: usize,
    action_vtable: usize,
}

static STATE: OnceLock<RwLock<AccessKitState>> = OnceLock::new();

fn state() -> &'static RwLock<AccessKitState> {
    STATE.get_or_init(|| RwLock::new(AccessKitState::default()))
}

static INSTALLED: AtomicBool = AtomicBool::new(false);
static BASE_ADDR: AtomicUsize = AtomicUsize::new(0);
static UPDATE_TRAMP: AtomicU64 = AtomicU64::new(0);
static ADAPTER_NEW_TRAMP: AtomicU64 = AtomicU64::new(0);

static UPDATE_HITS: AtomicU64 = AtomicU64::new(0);
static ADAPTER_HITS: AtomicU64 = AtomicU64::new(0);
static LAST_NODE_COUNT: AtomicUsize = AtomicUsize::new(0);
static PROBE_LOGS: AtomicU64 = AtomicU64::new(0);

pub fn is_installed() -> bool {
    INSTALLED.load(Ordering::Acquire)
        && (UPDATE_TRAMP.load(Ordering::Acquire) != 0
            || ADAPTER_NEW_TRAMP.load(Ordering::Acquire) != 0)
}

pub fn has_action_handler() -> bool {
    if let Ok(s) = state().read() {
        s.action_data != 0 && s.action_vtable != 0
    } else {
        false
    }
}

pub fn stats() -> (u64, u64, usize) {
    let cached = state().read().map(|s| s.nodes.len()).unwrap_or(0);
    (
        UPDATE_HITS.load(Ordering::Relaxed),
        ADAPTER_HITS.load(Ordering::Relaxed),
        cached,
    )
}

pub fn cached_nodes() -> Vec<CachedNode> {
    state()
        .read()
        .map(|s| s.nodes.values().cloned().collect())
        .unwrap_or_default()
}

pub fn focus_node_id() -> u64 {
    state().read().map(|s| s.focus_node).unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Safe in-process `TreeUpdate` / `Node` readers
// ---------------------------------------------------------------------------

/// Reads a UTF-8 string slice from `(ptr, len)` if readable and bounded.
unsafe fn read_utf8_lossy(ptr: usize, len: usize, max_len: usize) -> Option<String> {
    if ptr == 0 || len == 0 || len > max_len {
        return None;
    }
    if !is_readable(ptr, len) {
        return None;
    }
    let slice = std::slice::from_raw_parts(ptr as *const u8, len);
    std::str::from_utf8(slice).ok().map(|s| s.to_string())
}

/// Scans an `0x80`-byte `accesskit::Node` slot for ASCII/UTF-8 property hints and
/// logs raw hex once per startup to help confirm exact field offsets on live builds.
unsafe fn probe_raw_node(node_id: u64, node_ptr: usize, index: usize) {
    if !is_readable(node_ptr, 0x80) {
        return;
    }
    let raw = std::slice::from_raw_parts(node_ptr as *const u8, 0x80);
    let mut hex_line = String::with_capacity(128);
    for b in &raw[..0x40] {
        use std::fmt::Write;
        let _ = write!(&mut hex_line, "{b:02x}");
    }
    crate::abi_log(format!(
        "[ak-probe] idx={index} id={node_id:#x} node[0..0x40]={hex_line}"
    ));
}

/// Extracts strings and known `AutomationId` values from an `accesskit::Node`
/// (`0x80` bytes) safely without assuming unverified property-index slots.
unsafe fn extract_node_strings(node_ptr: usize) -> Vec<String> {
    let mut out = Vec::new();
    if !is_readable(node_ptr, 0x80) {
        return out;
    }
    // Check aligned (ptr, len) pairs in the node header and any referenced
    // `PropertyValue` slice (`0x28`-byte entries with tag 3 = String, tag 10 = slice).
    let qwords = std::slice::from_raw_parts(node_ptr as *const u64, 0x80 / 8);
    for i in 0..qwords.len().saturating_sub(1) {
        let p = qwords[i] as usize;
        let n = qwords[i + 1] as usize;
        // Direct `(ptr, len)` string candidate
        if p > 0x10000 && n > 0 && n <= 2048 {
            if let Some(s) = read_utf8_lossy(p, n, 2048) {
                if !s.is_empty() && s.chars().all(|c| !c.is_control() || c == '\n' || c == '\t') {
                    out.push(s);
                }
            }
        }
        // `PropertyValue` slice candidate: `(values_ptr, values_len)` where each entry is 0x28 bytes
        if p > 0x10000 && n > 0 && n <= 64 && is_readable(p, n * 0x28) {
            for j in 0..n {
                let entry = p + j * 0x28;
                let tag = std::ptr::read_unaligned(entry as *const u8);
                if tag == 3 || tag == 10 {
                    let sptr = std::ptr::read_unaligned((entry + 0x10) as *const u64) as usize;
                    let slen = std::ptr::read_unaligned((entry + 0x18) as *const u64) as usize;
                    if let Some(s) = read_utf8_lossy(sptr, slen, 4096) {
                        if !s.is_empty() {
                            out.push(s);
                        }
                    }
                }
            }
        }
    }
    out
}

/// Checks if a string looks like one of Discord Phoenix's known AccessKit `AutomationId`s.
pub fn is_known_automation_id(s: &str) -> bool {
    matches!(
        s,
        "rail-home"
            | "rail-guild"
            | "sidebar-channel"
            | "chat-composer"
            | "user-panel-account"
    ) || s.starts_with("channel-actions-")
        || s.starts_with("chat-messages-")
        || s.starts_with("message-content-")
}

/// Ingests a live `TreeUpdate` pointer (`0x68` bytes) from `0xf0a01a0`.
unsafe fn ingest_tree_update(update_ptr: usize) {
    if update_ptr == 0 || !is_readable(update_ptr, 0x68) {
        return;
    }
    let vec_ptr = std::ptr::read_unaligned((update_ptr + TREE_UPDATE_VEC_OFFSET + 0x08) as *const u64) as usize;
    let vec_len = std::ptr::read_unaligned((update_ptr + TREE_UPDATE_VEC_OFFSET + 0x10) as *const u64) as usize;
    let tree_tag = std::ptr::read_unaligned((update_ptr + 0x18) as *const u64);
    let tree_id_lo = std::ptr::read_unaligned((update_ptr + TREE_UPDATE_TREE_ID_OFFSET) as *const u64);
    let tree_id_hi = std::ptr::read_unaligned((update_ptr + TREE_UPDATE_TREE_ID_OFFSET + 8) as *const u64);
    let focus = std::ptr::read_unaligned((update_ptr + TREE_UPDATE_FOCUS_OFFSET) as *const u64);

    if vec_len > 20_000 {
        return;
    }
    LAST_NODE_COUNT.store(vec_len, Ordering::Relaxed);

    let hit = UPDATE_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    let do_probe = hit <= 3 || (vec_len >= 5 && PROBE_LOGS.load(Ordering::Relaxed) < 5);
    if do_probe {
        crate::abi_log(format!(
            "[ak] update #{hit}: nodes={vec_len} has_tree={} tree_id=({tree_id_lo:#x},{tree_id_hi:#x}) focus={focus:#x}",
            tree_tag != TREE_UPDATE_TREE_NONE
        ));
    }

    if vec_ptr == 0 || vec_len == 0 || !is_readable(vec_ptr, vec_len * TREE_UPDATE_NODE_STRIDE) {
        return;
    }

    let mut parsed = Vec::with_capacity(vec_len.min(2048));
    let cap = vec_len.min(2048);
    for i in 0..cap {
        let entry = vec_ptr + i * TREE_UPDATE_NODE_STRIDE;
        let node_id = std::ptr::read_unaligned(entry as *const u64);
        let node_ptr = entry + 0x08;

        if do_probe && i < 3 && PROBE_LOGS.fetch_add(1, Ordering::Relaxed) < 5 {
            probe_raw_node(node_id, node_ptr, i);
        }

        let strings = extract_node_strings(node_ptr);
        if strings.is_empty() {
            continue;
        }
        let mut node = CachedNode {
            id: node_id,
            ..CachedNode::default()
        };
        for s in strings {
            if is_known_automation_id(&s) && node.author_id.is_empty() {
                node.author_id = s;
            } else if node.name.is_empty() {
                node.name = s;
            } else if node.value.is_empty() {
                node.value = s;
            }
        }
        parsed.push(node);
    }

    if let Ok(mut s) = state().write() {
        s.focus_node = focus;
        for n in parsed {
            s.nodes.insert(n.id, n);
        }
        // Bound cache growth on long-running sessions.
        if s.nodes.len() > 8192 {
            let excess = s.nodes.len() - 4096;
            let keys: Vec<u64> = s.nodes.keys().take(excess).copied().collect();
            for k in keys {
                s.nodes.remove(&k);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Detours
// ---------------------------------------------------------------------------

type UpdateFn = unsafe extern "C" fn(usize, usize);
type AdapterNewFn = unsafe extern "C" fn(usize, usize, usize, usize, u8) -> usize;

unsafe extern "C" fn accesskit_update_detour(win_ref: usize, tree_update_ptr: usize) {
    // Capture the live TreeUpdate BEFORE calling original (original drops it when
    // win + 0x1988 == 0xff).
    ingest_tree_update(tree_update_ptr);

    let tramp = UPDATE_TRAMP.load(Ordering::Acquire);
    let orig: UpdateFn = std::mem::transmute(tramp);
    orig(win_ref, tree_update_ptr);
}

unsafe extern "C" fn adapter_new_detour(
    hwnd: usize,
    tree_ptr: usize,
    action_data: usize,
    action_vtable: usize,
    is_focused: u8,
) -> usize {
    let hit = ADAPTER_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    if action_data != 0 && action_vtable != 0 {
        if let Ok(mut s) = state().write() {
            s.action_data = action_data;
            s.action_vtable = action_vtable;
        }
        if hit <= 5 {
            crate::abi_log(format!(
                "[ak] adapter_new #{hit}: captured ActionHandler data={action_data:#x} vtable={action_vtable:#x} focused={is_focused}"
            ));
        }
    }
    let tramp = ADAPTER_NEW_TRAMP.load(Ordering::Acquire);
    let orig: AdapterNewFn = std::mem::transmute(tramp);
    orig(hwnd, tree_ptr, action_data, action_vtable, is_focused)
}

// ---------------------------------------------------------------------------
// In-process `ActionHandler::do_action` dispatch
// ---------------------------------------------------------------------------

type RustAllocFn = unsafe extern "C" fn(usize, usize) -> *mut u8;
type DoActionFn = unsafe extern "C" fn(*mut c_void, *const RawActionRequest);

/// Dispatches an `accesskit::ActionRequest` directly to the captured
/// `ActionHandler` fat pointer inside `Discord.exe`.
pub fn dispatch_action(
    node_id: u64,
    action: ActionKind,
    value: Option<&str>,
) -> Result<(), String> {
    let (data, vtable) = {
        let s = state()
            .read()
            .map_err(|_| "AccessKit state lock poisoned".to_string())?;
        (s.action_data, s.action_vtable)
    };
    if data == 0 || vtable == 0 {
        return Err(
            "In-process AccessKit ActionHandler not yet captured (no adapter activation observed)."
                .to_string(),
        );
    }
    if !is_readable(data, 16) || !is_readable(vtable, 0x20) {
        return Err("Captured ActionHandler pointers are no longer readable.".to_string());
    }

    let (data_tag, data_ptr, data_len) = if action == ActionKind::SetValue {
        let text = value.unwrap_or("");
        let bytes = text.as_bytes();
        let base = BASE_ADDR.load(Ordering::Acquire);
        let prof = build::current();
        if base == 0 || prof.rva_rust_alloc == 0 {
            return Err("Host allocator unavailable for SetValue ActionData.".to_string());
        }
        let alloc: RustAllocFn =
            unsafe { std::mem::transmute(base + prof.rva_rust_alloc) };
        let buf = if bytes.is_empty() {
            std::ptr::NonNull::<u8>::dangling().as_ptr()
        } else {
            let p = unsafe { alloc(bytes.len(), 1) };
            if p.is_null() {
                return Err("Host allocation failed for SetValue payload.".to_string());
            }
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
            }
            p
        };
        (1u32, buf as u64, bytes.len() as u64)
    } else {
        (u32::MAX, 0u64, 0u64)
    };

    let req = RawActionRequest {
        data_tag,
        _pad0: 0,
        data_ptr,
        data_len,
        target_tree: [0u8; 32],
        target_node: node_id,
        action: action as u8,
        _pad1: [0u8; 7],
    };

    unsafe {
        // Matches `accesskit_windows` `ArcInner<T>` adjustment:
        // align = [vtable + 0x10]; data_ptr = data + ((align - 1) & !15) + 0x10;
        // do_action = [vtable + 0x18];
        let align = std::ptr::read_unaligned((vtable + 0x10) as *const u64) as usize;
        let do_action_ptr = std::ptr::read_unaligned((vtable + 0x18) as *const u64) as usize;
        if do_action_ptr == 0 {
            return Err("ActionHandler vtable slot +0x18 is null.".to_string());
        }
        let offset = (align.saturating_sub(1) & !0x0f) + 0x10;
        let receiver = (data + offset) as *mut c_void;
        let do_action: DoActionFn = std::mem::transmute(do_action_ptr);
        do_action(receiver, &req);
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Installation (fail-closed on prologue mismatch)
// ---------------------------------------------------------------------------

fn install_single_detour(
    base: usize,
    rva: usize,
    expected: &[u8],
    detour_fn: usize,
    name: &str,
) -> Result<u64, String> {
    if rva == 0 || expected.len() < 12 {
        return Err(format!("{name}: unavailable on this build"));
    }
    let target = base + rva;
    if !is_readable(target, expected.len()) {
        return Err(format!("{name}: target {target:#x} unreadable"));
    }
    let actual = unsafe { std::slice::from_raw_parts(target as *const u8, expected.len()) };
    if actual != expected {
        return Err(format!("{name}: prologue mismatch at {target:#x}"));
    }
    let page = unsafe {
        detour::alloc_exec_page().ok_or_else(|| format!("{name}: VirtualAlloc failed"))?
    };
    let trampoline = detour::encode_trampoline(expected, (target + expected.len()) as u64);
    unsafe {
        std::ptr::copy_nonoverlapping(trampoline.as_ptr(), page as *mut u8, trampoline.len());
    }
    let patch = detour::encode_abs_jmp_rax(detour_fn as u64);
    crate::apply_patch(target, &patch)?;
    Ok(page as usize as u64)
}

pub fn install(base: usize) -> Result<(), String> {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    BASE_ADDR.store(base, Ordering::Release);
    let prof = build::current();

    let mut installed_any = false;
    let mut notes = Vec::new();

    if prof.rva_accesskit_update != 0 {
        match install_single_detour(
            base,
            prof.rva_accesskit_update,
            prof.accesskit_update_prologue,
            accesskit_update_detour as *const () as usize,
            "accesskit_update",
        ) {
            Ok(tramp) => {
                UPDATE_TRAMP.store(tramp, Ordering::Release);
                installed_any = true;
                crate::early_log(format!(
                    "ui_accesskit: hooked accesskit_update at RVA {:#x}",
                    prof.rva_accesskit_update
                ));
            }
            Err(e) => notes.push(e),
        }
    }

    if prof.rva_accesskit_adapter_new != 0 {
        match install_single_detour(
            base,
            prof.rva_accesskit_adapter_new,
            prof.accesskit_adapter_new_prologue,
            adapter_new_detour as *const () as usize,
            "accesskit_adapter_new",
        ) {
            Ok(tramp) => {
                ADAPTER_NEW_TRAMP.store(tramp, Ordering::Release);
                installed_any = true;
                crate::early_log(format!(
                    "ui_accesskit: hooked accesskit_adapter_new at RVA {:#x}",
                    prof.rva_accesskit_adapter_new
                ));
            }
            Err(e) => notes.push(e),
        }
    }

    if !installed_any {
        INSTALLED.store(false, Ordering::Release);
        return Err(if notes.is_empty() {
            "ui_accesskit: no RVAs configured for this build".to_string()
        } else {
            notes.join("; ")
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_discord_automation_ids() {
        assert!(is_known_automation_id("rail-home"));
        assert!(is_known_automation_id("rail-guild"));
        assert!(is_known_automation_id("sidebar-channel"));
        assert!(is_known_automation_id("chat-composer"));
        assert!(is_known_automation_id("user-panel-account"));
        assert!(is_known_automation_id("channel-actions-1266389313575452723"));
        assert!(is_known_automation_id("chat-messages-1266389313575452723-999"));
        assert!(is_known_automation_id("message-content-999"));
        assert!(!is_known_automation_id("random-label"));
    }

    #[test]
    fn action_request_size_matches_observed_abi() {
        assert_eq!(std::mem::size_of::<RawActionRequest>(), 0x48);
    }
}
