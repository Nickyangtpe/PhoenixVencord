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

/// GPUI `Window::handle_accessibility_action(window, req, cx)` on `2.0.101989`.
/// Exact 12-byte prologue (all push instructions, zero RIP-relative ops).
#[allow(dead_code)]
pub const RVA_GPUI_HANDLE_A11Y_ACTION: usize = 0x0b96_3fa0;
pub const PROLOGUE_GPUI_HANDLE_A11Y_ACTION: [u8; 12] = [
    0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53,
];
/// Unique 48-byte `.text` signature for `Window::handle_accessibility_action`
/// (verified unique on `Discord.exe` `2.0.101989`) so minor updates can
/// auto-relocate when the hardcoded RVA shifts.
pub const SIG_GPUI_HANDLE_A11Y_ACTION: &str =
    "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 18 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 90 00 00 00 fe ff ff ff 4c 89 c3 48 89 95 80 00 00 00";

/// Unique 40-byte `.text` signatures for auto-relocating `accesskit_update`
/// and `accesskit_adapter_new` (verified unique on `Discord.exe` `2.0.101989`).
pub const SIG_ACCESSKIT_UPDATE: &str =
    "55 56 57 53 48 81 ec 28 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 a0 00 00 00 fe ff ff ff 48 8b 09 48 8b 81 80 19 00 00";
pub const SIG_ACCESSKIT_ADAPTER_NEW: &str =
    "55 41 56 56 57 53 48 81 ec a0 05 00 00 48 8d ac 24 80 00 00 00 48 c7 85 18 05 00 00 fe ff ff ff 4c 89 cf 4c 89 c3 48 89";

/// GPUI `Window::dispatch_action_on_node(window, node_id, action_data, action_vtable, cx)`.
#[allow(dead_code)]
pub const RVA_GPUI_DISPATCH_ACTION: usize = 0x0b96_a100;

/// `RichTextState::replace_range(self, start, end, text_ptr, text_len, flag0, flag1)`.
/// Verified on `Discord.exe` `2.0.101989` at `0xb2df73a..0xb2df751`, `0xb2e1125`, `0xb2e121d`.
#[allow(dead_code)]
pub const RVA_RICH_TEXT_REPLACE_RANGE: usize = 0x0b2e_1000;
/// `EntityMap::lease(entities, slot, gen)` returning `(*mut T, *const dyn Any vtable)`.
/// Pairs with `cx.entities` lease flag (`[entities + 0x48]`) — caller MUST restore
/// the saved lease flag word after use so GPUI does not panic with "entity already leased".
#[allow(dead_code)]
pub const RVA_ENTITY_MAP_LEASE: usize = 0x0b8e_d1a0;
/// `TypeId` of `RichTextState` (verified at `0x1414_ce00` via `0x617d575`).
pub const RICH_TEXT_STATE_TYPE_ID: (u64, u64) = (0x3506_f3ce_1040_e63f, 0x960c_a65a_8c99_8c7a);
/// Offset of `EntityId` (`slot: u32, gen: u32`) for the composer `RichTextState` inside `ChatPaneView`.
pub const CHAT_PANE_RICH_TEXT_ENTITY_OFFSET: usize = 0x1aa8;

/// Verified `dyn gpui::Action` metadata/dispatch vtable RVAs on `Discord.exe` `2.0.101989`.
/// `dispatch_action_on_node` (`0xb96a100`) calls `[vtable + 0x18]` expecting
/// `fn(&self, &mut TypeId)` (returns 16-byte `TypeId` via hidden sret `rcx`).
/// Verified: `0x1720_f128 + 0x18` = `0x8ac8e80` (loads 16-byte `TypeId` into `[rcx]`).
/// By contrast, `0x1724_b398 + 0x18` = `0x8db5a00` is `name()` (`&'static str`).
#[allow(dead_code)]
pub const RVA_ACTION_VT_QUICK_SWITCHER: usize = 0x1720_f128;
#[allow(dead_code)]
pub const RVA_ACTION_VT_JUMP_TO_GUILD: usize = 0x1720_e4e8;
/// `chat::ComposerSubmit` ZST `dyn gpui::Action` vtable (TypeId `13 7f be 50 54 a6 9f b4 08 01 fd 3b ac f8 67 a8`).
#[allow(dead_code)]
pub const RVA_ACTION_VT_COMPOSER_SUBMIT: usize = 0x1490_1450;
/// `conjure_chat::SendMessage` ZST `dyn gpui::Action` vtable.
#[allow(dead_code)]
pub const RVA_ACTION_VT_CONJURE_SEND_MESSAGE: usize = 0x144b_c9c0;
/// `conjure_enter_submits::SubmitOnEnter` ZST `dyn gpui::Action` vtable.
#[allow(dead_code)]
pub const RVA_ACTION_VT_SUBMIT_ON_ENTER: usize = 0x144c_dc90;

/// Sentinel node id used to wake `handle_accessibility_action` on the UI thread
/// without clicking or modifying any real Discord UI element.
const SENTINEL_WAKE_NODE_ID: u64 = 0xDEAD_BEEF_CAFE_0001;

/// `Action` discriminants written to `ActionRequest + 0x40` in `accesskit_windows`.
/// Exact `accesskit-0.25.2::Action` discriminants verified from `Discord.exe`
/// `2.0.101989` `.rdata` (`0x17e8c34e`) written to `ActionRequest + 0x40`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    Click = 0x00,
    Focus = 0x01,
    Blur = 0x02,
    Collapse = 0x03,
    Expand = 0x04,
    CustomAction = 0x05,
    Decrement = 0x06,
    Increment = 0x07,
    HideTooltip = 0x08,
    ShowTooltip = 0x09,
    ReplaceSelectedText = 0x0a,
    ScrollDown = 0x0b,
    ScrollLeft = 0x0c,
    ScrollRight = 0x0d,
    ScrollUp = 0x0e,
    ScrollIntoView = 0x0f,
    ScrollToPoint = 0x10,
    SetScrollOffset = 0x11,
    SetTextSelection = 0x12,
    SetSequentialFocusNavigationStartingPoint = 0x13,
    SetValue = 0x14,
    ShowContextMenu = 0x15,
}

/// Captures the active `accesskit::ActionRequest` callback (`ActionHandler::do_action`
/// at `vtable + 0x18`, observed RVA `0xee9c810`) and forwards actions cleanly.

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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NodeBounds {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl NodeBounds {
    #[inline]
    pub fn width(&self) -> f64 {
        (self.x1 - self.x0).max(0.0)
    }

    #[inline]
    pub fn height(&self) -> f64 {
        (self.y1 - self.y0).max(0.0)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CachedNode {
    pub id: u64,
    pub role: u8,
    pub actions: u32,
    pub name: String,
    pub author_id: String,
    pub value: String,
    pub placeholder: String,
    pub read_only: bool,
    pub selected: bool,
    pub bounds: Option<NodeBounds>,
    pub children: Vec<u64>,
}

impl CachedNode {
    #[inline]
    pub fn supports_action(&self, action: ActionKind) -> bool {
        (self.actions & (1u32 << (action as u32))) != 0
    }

    #[inline]
    pub fn is_interactive(&self) -> bool {
        self.actions != 0
    }
}

/// Maps an `accesskit-0.25.2::Role` discriminant (observed on Discord Phoenix)
/// to a human-readable snake_case name. Unconfirmed values fall back to `"role_0xXX"`.
pub fn role_name(role: u8) -> &'static str {
    match role {
        0x00 => "unknown",
        0x01 => "text_run",
        0x02 => "cell",
        0x03 => "label",
        0x04 => "image",
        0x05 => "link",
        0x06 => "row",
        0x07 => "list_item",
        0x08 => "list_marker",
        0x09 => "button",
        0x0c => "combo_box",
        0x10 => "dialog",
        0x12 => "button",
        0x1f => "multiline_text_input",
        0x24 => "text_input",
        0x25 => "multiline_text_input",
        0x3d => "search_box",
        0x4e => "group",
        0x85 => "window",
        _ => "unknown",
    }
}

/// Converts an AccessKit action bitmask into human-readable snake_case action names.
pub fn action_names(mask: u32) -> Vec<&'static str> {
    const ALL: &[(ActionKind, &str)] = &[
        (ActionKind::Click, "click"),
        (ActionKind::Focus, "focus"),
        (ActionKind::Blur, "blur"),
        (ActionKind::Collapse, "collapse"),
        (ActionKind::Expand, "expand"),
        (ActionKind::CustomAction, "custom_action"),
        (ActionKind::Decrement, "decrement"),
        (ActionKind::Increment, "increment"),
        (ActionKind::HideTooltip, "hide_tooltip"),
        (ActionKind::ShowTooltip, "show_tooltip"),
        (ActionKind::ReplaceSelectedText, "replace_selected_text"),
        (ActionKind::ScrollDown, "scroll_down"),
        (ActionKind::ScrollLeft, "scroll_left"),
        (ActionKind::ScrollRight, "scroll_right"),
        (ActionKind::ScrollUp, "scroll_up"),
        (ActionKind::ScrollIntoView, "scroll_into_view"),
        (ActionKind::ScrollToPoint, "scroll_to_point"),
        (ActionKind::SetScrollOffset, "set_scroll_offset"),
        (ActionKind::SetTextSelection, "set_text_selection"),
        (
            ActionKind::SetSequentialFocusNavigationStartingPoint,
            "set_sequential_focus_navigation_starting_point",
        ),
        (ActionKind::SetValue, "set_value"),
        (ActionKind::ShowContextMenu, "show_context_menu"),
    ];
    let mut out = Vec::new();
    for &(kind, name) in ALL {
        if (mask & (1u32 << (kind as u32))) != 0 {
            out.push(name);
        }
    }
    out
}

/// Parses a snake_case (or camelCase-insensitive) action name into `ActionKind`.
pub fn parse_action_name(name: &str) -> Option<ActionKind> {
    match name.trim().to_ascii_lowercase().as_str() {
        "click" => Some(ActionKind::Click),
        "focus" => Some(ActionKind::Focus),
        "blur" => Some(ActionKind::Blur),
        "collapse" => Some(ActionKind::Collapse),
        "expand" => Some(ActionKind::Expand),
        "custom_action" | "customaction" => Some(ActionKind::CustomAction),
        "decrement" => Some(ActionKind::Decrement),
        "increment" => Some(ActionKind::Increment),
        "hide_tooltip" | "hidetooltip" => Some(ActionKind::HideTooltip),
        "show_tooltip" | "showtooltip" => Some(ActionKind::ShowTooltip),
        "replace_selected_text" | "replaceselectedtext" => Some(ActionKind::ReplaceSelectedText),
        "scroll_down" | "scrolldown" => Some(ActionKind::ScrollDown),
        "scroll_left" | "scrollleft" => Some(ActionKind::ScrollLeft),
        "scroll_right" | "scrollright" => Some(ActionKind::ScrollRight),
        "scroll_up" | "scrollup" => Some(ActionKind::ScrollUp),
        "scroll_into_view" | "scrollintoview" => Some(ActionKind::ScrollIntoView),
        "scroll_to_point" | "scrolltopoint" => Some(ActionKind::ScrollToPoint),
        "set_scroll_offset" | "setscrolloffset" => Some(ActionKind::SetScrollOffset),
        "set_text_selection" | "settextselection" => Some(ActionKind::SetTextSelection),
        "set_sequential_focus_navigation_starting_point" => {
            Some(ActionKind::SetSequentialFocusNavigationStartingPoint)
        }
        "set_value" | "setvalue" => Some(ActionKind::SetValue),
        "show_context_menu" | "showcontextmenu" => Some(ActionKind::ShowContextMenu),
        _ => None,
    }
}

/// Parses a node ID string in hex (`"0x..."`) or decimal format.
pub fn parse_node_id(raw: &str) -> Option<u64> {
    let s = raw.trim();
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).ok()
    } else {
        s.parse::<u64>().ok()
    }
}

#[derive(Default)]
struct AccessKitState {
    nodes: BTreeMap<u64, CachedNode>,
    /// Passive `guild_id -> guild_name` map populated from in-process Gateway
    /// `READY` / `GUILD_CREATE` / `GUILD_UPDATE` events (zero REST, zero tokens).
    guild_names: BTreeMap<String, String>,
    /// Passive `channel_id -> guild_id` map populated from the same Gateway events.
    channel_to_guild: BTreeMap<String, String>,
    /// Queued in-process GPUI actions to run on the UI thread inside the
    /// `handle_accessibility_action` detour (Strategy 1: direct GPUI dispatch).
    pending_gpui_actions: Vec<PendingGpuiAction>,
    root_node: Option<u64>,
    focus_node: u64,
    action_data: usize,
    action_vtable: usize,
}

#[derive(Clone, Debug)]
enum PendingGpuiAction {
    QuickSwitcher,
    JumpToGuild(u64),
    ComposerSubmit,
    ComposerSendText(String),
    ComposerSetDraft(String),
    NotifyChatPane,
}

static STATE: OnceLock<RwLock<AccessKitState>> = OnceLock::new();

fn state() -> &'static RwLock<AccessKitState> {
    STATE.get_or_init(|| RwLock::new(AccessKitState::default()))
}

static INSTALLED: AtomicBool = AtomicBool::new(false);
static BASE_ADDR: AtomicUsize = AtomicUsize::new(0);
static LAST_HWND: AtomicUsize = AtomicUsize::new(0);
static UPDATE_TRAMP: AtomicU64 = AtomicU64::new(0);
static ADAPTER_NEW_TRAMP: AtomicU64 = AtomicU64::new(0);
static HANDLE_A11Y_TRAMP: AtomicU64 = AtomicU64::new(0);

static UPDATE_HITS: AtomicU64 = AtomicU64::new(0);
static ADAPTER_HITS: AtomicU64 = AtomicU64::new(0);
static GPUI_DISPATCH_HITS: AtomicU64 = AtomicU64::new(0);
static LAST_NODE_COUNT: AtomicUsize = AtomicUsize::new(0);
static PROBE_LOGS: AtomicU64 = AtomicU64::new(0);

pub fn is_installed() -> bool {
    INSTALLED.load(Ordering::Acquire)
        && (UPDATE_TRAMP.load(Ordering::Acquire) != 0
            || ADAPTER_NEW_TRAMP.load(Ordering::Acquire) != 0)
}

pub fn last_hwnd() -> usize {
    LAST_HWND.load(Ordering::Acquire)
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
    let Ok(s) = state().read() else {
        return Vec::new();
    };
    collect_live_nodes(&s)
}

fn collect_live_nodes(s: &AccessKitState) -> Vec<CachedNode> {
    if let Some(root_id) = s.root_node {
        if s.nodes.contains_key(&root_id) {
            let mut out = Vec::with_capacity(s.nodes.len().min(2048));
            let mut visited = std::collections::HashSet::with_capacity(s.nodes.len().min(2048));
            let mut queue = std::collections::VecDeque::new();
            visited.insert(root_id);
            queue.push_back(root_id);
            while let Some(id) = queue.pop_front() {
                if let Some(node) = s.nodes.get(&id) {
                    for &child_id in &node.children {
                        if visited.insert(child_id) {
                            queue.push_back(child_id);
                        }
                    }
                    out.push(node.clone());
                }
            }
            return out;
        }
    }
    s.nodes.values().cloned().collect()
}

pub fn focus_node_id() -> u64 {
    state().read().map(|s| s.focus_node).unwrap_or(0)
}

pub fn update_count() -> u64 {
    UPDATE_HITS.load(Ordering::Relaxed)
}

/// Sends a UTF-16 character (`WM_CHAR`) directly to the captured in-process window `HWND`.
pub fn post_char(ch: char) -> Result<(), String> {
    let hwnd = LAST_HWND.load(Ordering::Acquire);
    if hwnd == 0 {
        return Err("In-process window HWND not yet captured.".to_string());
    }
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" {
            fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
        }
        const WM_CHAR: u32 = 0x0102;
        let mut buf = [0u16; 2];
        for &unit in ch.encode_utf16(&mut buf).iter() {
            unsafe {
                if PostMessageW(hwnd as isize, WM_CHAR, unit as usize, 1) == 0 {
                    return Err("PostMessageW(WM_CHAR) failed.".to_string());
                }
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = ch;
        Err("post_char is only supported on Windows.".to_string())
    }
}

/// Posts a `WM_KEYDOWN`/`WM_KEYUP` pair for a virtual key code (`vk`) directly
/// to the captured in-process window `HWND`.
pub fn post_key_tap(vk: u16) -> Result<(), String> {
    let hwnd = LAST_HWND.load(Ordering::Acquire);
    if hwnd == 0 {
        return Err("In-process window HWND not yet captured.".to_string());
    }
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" {
            fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
        }
        const WM_KEYDOWN: u32 = 0x0100;
        const WM_KEYUP: u32 = 0x0101;
        unsafe {
            if PostMessageW(hwnd as isize, WM_KEYDOWN, vk as usize, 1) == 0 {
                return Err("PostMessageW(WM_KEYDOWN) failed.".to_string());
            }
            if PostMessageW(hwnd as isize, WM_KEYUP, vk as usize, 0xC000_0001u32 as isize) == 0 {
                return Err("PostMessageW(WM_KEYUP) failed.".to_string());
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = vk;
        Err("post_key_tap is only supported on Windows.".to_string())
    }
}

/// Posts a `WM_MOUSEWHEEL` message directly to the captured in-process window
/// `HWND` at client coordinates `(x, y)`. Used when virtualized lists (guild
/// rail / channel sidebar) do not advertise AccessKit scroll actions.
pub fn scroll_at_client(x: i32, y: i32, delta_y: i16) -> Result<(), String> {
    let hwnd = LAST_HWND.load(Ordering::Acquire);
    if hwnd == 0 {
        return Err("In-process window HWND not yet captured.".to_string());
    }
    #[cfg(windows)]
    {
        #[repr(C)]
        struct Point {
            x: i32,
            y: i32,
        }
        #[link(name = "user32")]
        extern "system" {
            fn ClientToScreen(hwnd: isize, lp_point: *mut Point) -> i32;
            fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
        }
        const WM_MOUSEWHEEL: u32 = 0x020A;
        let mut pt = Point { x, y };
        unsafe {
            if ClientToScreen(hwnd as isize, &mut pt) == 0 {
                return Err("ClientToScreen failed on captured HWND.".to_string());
            }
            let wparam = ((delta_y as u16) as usize) << 16;
            let lparam = (((pt.y as u16) as isize) << 16) | ((pt.x as u16) as isize);
            if PostMessageW(hwnd as isize, WM_MOUSEWHEEL, wparam, lparam) == 0 {
                return Err("PostMessageW(WM_MOUSEWHEEL) failed.".to_string());
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (x, y, delta_y);
        Err("scroll_at_client is only supported on Windows.".to_string())
    }
}

/// Blocks up to `timeout_ms` waiting for `update_count()` to exceed `prev_count`.
/// Returns the latest observed `update_count()`.
pub fn wait_for_update_since(prev_count: u64, timeout_ms: u64) -> u64 {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms);
    loop {
        let cur = update_count();
        if cur > prev_count || std::time::Instant::now() >= deadline {
            return cur;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}

pub fn lookup_guild_name(guild_id: &str) -> Option<String> {
    state().read().ok()?.guild_names.get(guild_id).cloned()
}

pub fn lookup_guild_for_channel(channel_id: &str) -> Option<String> {
    state()
        .read()
        .ok()?
        .channel_to_guild
        .get(channel_id)
        .cloned()
}

pub fn known_guild_count() -> usize {
    state().read().map(|s| s.guild_names.len()).unwrap_or(0)
}

/// Inserts a `guild_id -> guild_name` mapping (used by tests or lazy updates).
pub fn insert_guild_name(guild_id: &str, name: &str) {
    if guild_id.is_empty() || name.is_empty() {
        return;
    }
    if let Ok(mut s) = state().write() {
        s.guild_names.insert(guild_id.to_string(), name.to_string());
    }
}

/// Fetches guild names from a cached `GUILD_LIST_UPDATE` or `READY_SUPPLEMENTAL`
/// passive dispatch if present (stays strictly zero-REST / passive-only).
/// Note: Discord Phoenix `READY` sends `data_mode: "partial"` guilds without `name`,
/// so `guild_names` populates incrementally as `GUILD_CREATE` / `GUILD_UPDATE` arrive.
pub fn ingest_guild_list_entries(entries: &[serde_json::Value]) {
    if let Ok(mut s) = state().write() {
        for g in entries {
            let Some(gid) = g.get("id").and_then(|v| v.as_str()).filter(|v| !v.is_empty()) else {
                continue;
            };
            if let Some(name) = g
                .get("name")
                .or_else(|| g.get("properties").and_then(|p| p.get("name")))
                .and_then(|v| v.as_str())
                .filter(|v| !v.is_empty())
            {
                s.guild_names.insert(gid.to_string(), name.to_string());
            }
        }
    }
}

/// Passively records `guild_id -> guild_name` and `channel_id -> guild_id` from
/// in-process Gateway dispatch frames (`READY`, `GUILD_CREATE`, `GUILD_UPDATE`).
/// Stores no tokens, cookies, or message bodies.
pub fn ingest_gateway_dispatch(event: &str, data: &serde_json::Value) {
    let record_guild = |s: &mut AccessKitState, g: &serde_json::Value| {
        let Some(gid) = g.get("id").and_then(|v| v.as_str()).filter(|v| !v.is_empty()) else {
            return;
        };
        if let Some(name) = g
            .get("name")
            .or_else(|| g.get("properties").and_then(|p| p.get("name")))
            .and_then(|v| v.as_str())
            .filter(|v| !v.is_empty())
        {
            s.guild_names.insert(gid.to_string(), name.to_string());
        }
        if let Some(channels) = g.get("channels").and_then(|v| v.as_array()) {
            for ch in channels {
                if let Some(cid) = ch.get("id").and_then(|v| v.as_str()).filter(|v| !v.is_empty())
                {
                    s.channel_to_guild.insert(cid.to_string(), gid.to_string());
                }
            }
        }
    };

    match event {
        "READY" => {
            if let Some(guilds) = data.get("guilds").and_then(|v| v.as_array()) {
                if let Ok(mut s) = state().write() {
                    for g in guilds {
                        record_guild(&mut s, g);
                    }
                    if s.guild_names.is_empty() && !guilds.is_empty() {
                        let first_keys: Vec<&str> = guilds[0]
                            .as_object()
                            .map(|o| o.keys().map(String::as_str).collect())
                            .unwrap_or_default();
                        crate::abi_log(format!(
                            "[ak] gw READY guilds_len={} indexed=0 first_keys={first_keys:?}",
                            guilds.len()
                        ));
                    } else {
                        crate::abi_log(format!(
                            "[ak] gw READY indexed {} guilds, {} channels",
                            s.guild_names.len(),
                            s.channel_to_guild.len()
                        ));
                    }
                }
            }
        }
        "READY_SUPPLEMENTAL" => {
            if let Some(guilds) = data.get("guilds").and_then(|v| v.as_array()) {
                if let Ok(mut s) = state().write() {
                    let before = s.guild_names.len();
                    for g in guilds {
                        record_guild(&mut s, g);
                    }
                    let after = s.guild_names.len();
                    if after == before && !guilds.is_empty() {
                        let first_keys: Vec<&str> = guilds[0]
                            .as_object()
                            .map(|o| o.keys().map(String::as_str).collect())
                            .unwrap_or_default();
                        crate::abi_log(format!(
                            "[ak] gw READY_SUPPLEMENTAL guilds_len={} indexed={} first_keys={first_keys:?}",
                            guilds.len(),
                            after
                        ));
                    } else if after > before {
                        crate::abi_log(format!(
                            "[ak] gw READY_SUPPLEMENTAL indexed {} guilds, {} channels",
                            after,
                            s.channel_to_guild.len()
                        ));
                    }
                }
            }
        }
        "GUILD_CREATE" | "GUILD_UPDATE" => {
            if let Ok(mut s) = state().write() {
                record_guild(&mut s, data);
            }
        }
        "CHANNEL_CREATE" | "CHANNEL_UPDATE" => {
            if let (Some(cid), Some(gid)) = (
                data.get("id").and_then(|v| v.as_str()).filter(|v| !v.is_empty()),
                data.get("guild_id")
                    .and_then(|v| v.as_str())
                    .filter(|v| !v.is_empty()),
            ) {
                if let Ok(mut s) = state().write() {
                    s.channel_to_guild.insert(cid.to_string(), gid.to_string());
                }
            }
        }
        _ => {}
    }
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

/// Reads a `PropertyValue` slot at `props_ptr + slot * 0x28` for a given `PropertyId`.
/// Verified layout from live `[ak-probe]` on `Discord.exe` `2.0.101989`:
/// - `node + 0x00`: `cap: u64`
/// - `node + 0x08`: `props_ptr: *const PropertyValue`
/// - `node + 0x10`: `props_len: u64`
/// - `node + 0x18`: `indices: [u8; 0x57]` (`0x57` sentinel = unset)
const NODE_CAP_OFFSET: usize = 0x00;
const NODE_PROPS_PTR_OFFSET: usize = 0x08;
const NODE_PROPS_LEN_OFFSET: usize = 0x10;
const NODE_INDICES_OFFSET: usize = 0x18;
const NODE_INDICES_LEN: usize = 0x57;
const PROP_VALUE_STRIDE: usize = 0x28;
const PROP_UNSET: u8 = 0x57;

/// Verified `PropertyId` indices in `Discord.exe` `2.0.101989` (`accesskit-0.25.2`).
/// Confirmed live via `[ak-prop]` probe on `local/phoenix-iso-test/Discord.exe`:
/// - `0x0f`: `Label` / accessible name on GPUI buttons (`rail-home`, `rail-guild`)
/// - `0x11`: `Description` / secondary label (verified via `accesskit_windows` `0xda447be`)
/// - `0x13`: `AuthorId` (`AutomationId`, e.g. `"rail-home"`, `"rail-guild"`)
/// - `0x1c`: `Value` (verified via `accesskit_windows` `0xda45228`)
const PROP_CHILDREN: usize = 0x00;
const PROP_NAME: usize = 0x0f;
const PROP_LABEL: usize = 0x11;
const PROP_AUTHOR_ID: usize = 0x13;
const PROP_VALUE: usize = 0x1c;
const PROP_TOGGLED: usize = 0x44;
const PROP_SELECTED_CANDIDATE: usize = 0x46;
const PROP_BOUNDS: usize = 0x53;

/// Offsets inside the `0x80`-byte `accesskit::Node` tail (`+0x70..+0x80`).
/// Live `[ak-prop]` confirmed `node + 0x7c` holds `Role` (e.g. `0x09` = Button),
/// and `node + 0x7d` holds flags (`0x01` observed on two rail guilds).
const NODE_ROLE_OFFSET: usize = 0x7c;
const NODE_FLAGS_OFFSET: usize = 0x7d;

/// Reads a `PropertyValue::NodeIdVec` (`tag == 1`, `[entry+0x10]=ptr`, `[entry+0x18]=len`).
/// Verified via `0x11d76c98` (`r9b = 0x00` callers in GPUI `0xb872c40..0xb943a07`).
unsafe fn read_prop_children(
    props_ptr: usize,
    props_len: usize,
    indices: &[u8; NODE_INDICES_LEN],
) -> Vec<u64> {
    let idx = indices[PROP_CHILDREN] as usize;
    if idx == PROP_UNSET as usize || idx >= props_len {
        return Vec::new();
    }
    let entry = props_ptr + idx * PROP_VALUE_STRIDE;
    if !is_readable(entry, PROP_VALUE_STRIDE) {
        return Vec::new();
    }
    if std::ptr::read_unaligned(entry as *const u8) != 1 {
        return Vec::new();
    }
    let ptr = std::ptr::read_unaligned((entry + 0x10) as *const u64) as usize;
    let len = std::ptr::read_unaligned((entry + 0x18) as *const u64) as usize;
    if ptr == 0 || len == 0 || len > 512 || !is_readable(ptr, len * 8) {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        out.push(std::ptr::read_unaligned((ptr + i * 8) as *const u64));
    }
    out
}

/// Reads a `PropertyValue::Rect` (`tag == 0x19`, `[entry+0x08..+0x28]` = 4× `f64`).
/// Verified via `0x11d76a5a` (`r9b = 0x53` caller at `0xb91bf84`).
unsafe fn read_prop_bounds(
    props_ptr: usize,
    props_len: usize,
    indices: &[u8; NODE_INDICES_LEN],
) -> Option<NodeBounds> {
    let idx = indices[PROP_BOUNDS] as usize;
    if idx == PROP_UNSET as usize || idx >= props_len {
        return None;
    }
    let entry = props_ptr + idx * PROP_VALUE_STRIDE;
    if !is_readable(entry, PROP_VALUE_STRIDE) {
        return None;
    }
    if std::ptr::read_unaligned(entry as *const u8) != 0x19 {
        return None;
    }
    let x0 = std::ptr::read_unaligned((entry + 0x08) as *const f64);
    let y0 = std::ptr::read_unaligned((entry + 0x10) as *const f64);
    let x1 = std::ptr::read_unaligned((entry + 0x18) as *const f64);
    let y1 = std::ptr::read_unaligned((entry + 0x20) as *const f64);
    if !(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
        return None;
    }
    Some(NodeBounds { x0, y0, x1, y1 })
}

/// Reads a single `PropertyValue` string (`tag == 3` or `tag == 10`) by `PropertyId`.
unsafe fn read_prop_string(
    props_ptr: usize,
    props_len: usize,
    indices: &[u8; NODE_INDICES_LEN],
    prop_id: usize,
) -> Option<String> {
    if prop_id >= NODE_INDICES_LEN {
        return None;
    }
    let idx = indices[prop_id] as usize;
    if idx == PROP_UNSET as usize || idx >= props_len {
        return None;
    }
    let entry = props_ptr + idx * PROP_VALUE_STRIDE;
    if !is_readable(entry, PROP_VALUE_STRIDE) {
        return None;
    }
    let tag = std::ptr::read_unaligned(entry as *const u8);
    if tag != 3 && tag != 10 {
        return None;
    }
    let sptr = std::ptr::read_unaligned((entry + 0x10) as *const u64) as usize;
    let slen = std::ptr::read_unaligned((entry + 0x18) as *const u64) as usize;
    read_utf8_lossy(sptr, slen, 4096)
}

/// Parses an `accesskit::Node` (`0x80` bytes) directly via its `PropertyMap`
/// (`+0x08 props_ptr`, `+0x10 props_len`, `+0x18 indices: [u8; 0x57]`).
unsafe fn parse_node_direct(node_id: u64, node_ptr: usize) -> Option<CachedNode> {
    if !is_readable(node_ptr, 0x80) {
        return None;
    }
    let _cap = std::ptr::read_unaligned((node_ptr + NODE_CAP_OFFSET) as *const u64);
    let props_ptr = std::ptr::read_unaligned((node_ptr + NODE_PROPS_PTR_OFFSET) as *const u64) as usize;
    let props_len = std::ptr::read_unaligned((node_ptr + NODE_PROPS_LEN_OFFSET) as *const u64) as usize;
    if props_ptr == 0 || props_len == 0 || props_len > 64 {
        return None;
    }
    if !is_readable(props_ptr, props_len * PROP_VALUE_STRIDE) {
        return None;
    }

    let mut indices = [PROP_UNSET; NODE_INDICES_LEN];
    std::ptr::copy_nonoverlapping(
        (node_ptr + NODE_INDICES_OFFSET) as *const u8,
        indices.as_mut_ptr(),
        NODE_INDICES_LEN,
    );

    let actions = std::ptr::read_unaligned((node_ptr + 0x70) as *const u32);
    let role = std::ptr::read_unaligned((node_ptr + NODE_ROLE_OFFSET) as *const u8);
    let flags = std::ptr::read_unaligned((node_ptr + NODE_FLAGS_OFFSET) as *const u8);
    let mut node = CachedNode {
        id: node_id,
        role,
        actions,
        // `flags` byte at +0x7d is NOT a single-select `selected` indicator
        // (live test showed multiple rail-guild nodes sharing 0x02). Rely only
        // on explicit PropertyMap toggled/selected properties below.
        selected: false,
        ..CachedNode::default()
    };

    // Direct verified properties: Name (0x0f), Label (0x11), AuthorId (0x13), and Value (0x1c).
    if let Some(name) = read_prop_string(props_ptr, props_len, &indices, PROP_NAME) {
        node.name = name;
    }
    if node.name.is_empty() {
        if let Some(label) = read_prop_string(props_ptr, props_len, &indices, PROP_LABEL) {
            node.name = label;
        }
    }
    if let Some(aid) = read_prop_string(props_ptr, props_len, &indices, PROP_AUTHOR_ID) {
        node.author_id = aid;
    }
    if let Some(val) = read_prop_string(props_ptr, props_len, &indices, PROP_VALUE) {
        node.value = val;
    }
    node.children = read_prop_children(props_ptr, props_len, &indices);
    node.bounds = read_prop_bounds(props_ptr, props_len, &indices);

    // Note: `PROP_TOGGLED` (0x44) and `PROP_SELECTED_CANDIDATE` (0x46) returned
    // positive for every `rail-guild` in live testing, so we leave `selected`
    // false until the exact selected/active indicator is confirmed.
    let tog_idx = indices[PROP_TOGGLED] as usize;
    let tog_dbg = if tog_idx != PROP_UNSET as usize && tog_idx < props_len {
        let entry = props_ptr + tog_idx * PROP_VALUE_STRIDE;
        let tag = std::ptr::read_unaligned(entry as *const u8);
        let v = std::ptr::read_unaligned((entry + 1) as *const u8);
        Some((tag, v))
    } else {
        None
    };
    let sel_idx = indices[PROP_SELECTED_CANDIDATE] as usize;
    let sel_dbg = if sel_idx != PROP_UNSET as usize && sel_idx < props_len {
        let entry = props_ptr + sel_idx * PROP_VALUE_STRIDE;
        let tag = std::ptr::read_unaligned(entry as *const u8);
        let v = std::ptr::read_unaligned((entry + 1) as *const u8);
        Some((tag, v))
    } else {
        None
    };

    // Read remaining indexed string properties (e.g. Placeholder, description).
    let mut name_prop = if node.name.is_empty() { 0xff } else { PROP_NAME };
    for (prop_id, &slot_u8) in indices.iter().enumerate() {
        if prop_id == PROP_NAME
            || prop_id == PROP_LABEL
            || prop_id == PROP_AUTHOR_ID
            || prop_id == PROP_VALUE
        {
            continue;
        }
        let slot = slot_u8 as usize;
        if slot == PROP_UNSET as usize || slot >= props_len {
            continue;
        }
        let entry = props_ptr + slot * PROP_VALUE_STRIDE;
        let tag = std::ptr::read_unaligned(entry as *const u8);
        if tag == 3 || tag == 10 {
            let sptr = std::ptr::read_unaligned((entry + 0x10) as *const u64) as usize;
            let slen = std::ptr::read_unaligned((entry + 0x18) as *const u64) as usize;
            if let Some(s) = read_utf8_lossy(sptr, slen, 4096) {
                if !s.is_empty() {
                    if node.author_id.is_empty() && is_known_automation_id(&s) {
                        node.author_id = s;
                    } else if node.name.is_empty() {
                        node.name = s;
                        name_prop = prop_id;
                    } else if node.placeholder.is_empty() {
                        node.placeholder = s;
                    }
                }
            }
        }
    }

    // Log any node that advertises scroll-related actions (`ScrollDown=0x0b`,
    // `ScrollUp=0x0e`, `ScrollIntoView=0x0f`, `SetScrollOffset=0x11`) so we can
    // see which AccessKit nodes GPUI registers as scrollable containers.
    const SCROLL_MASK: u32 =
        (1 << 0x0b) | (1 << 0x0e) | (1 << 0x0f) | (1 << 0x11);
    if (!node.author_id.is_empty() && is_known_automation_id(&node.author_id))
        || (node.actions & SCROLL_MASK) != 0
    {
        if PROBE_LOGS.fetch_add(1, Ordering::Relaxed) < 20 {
            let tail = std::slice::from_raw_parts((node_ptr + 0x70) as *const u8, 0x10);
            crate::abi_log(format!(
                "[ak-prop] id={node_id:#x} aid={:?} name_prop={name_prop:#x} role={role:#x} actions={:#x} flags={flags:#x} tog={tog_dbg:?} sel={sel_dbg:?} label={:?} tail={tail:02x?}",
                node.author_id, node.actions, node.name
            ));
        }
    }

    if node.author_id.is_empty()
        && node.name.is_empty()
        && node.value.is_empty()
        && node.children.is_empty()
        && node.bounds.is_none()
    {
        return None;
    }
    Some(node)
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
        || s.starts_with("guild-rail")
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

    // Note: Background video now replays the cached GPUI scene via `0x805A`
    // without triggering GPUI renders or AccessKit tree updates, so we must
    // ingest every TreeUpdate here without dropping high-frequency scroll/drag
    // updates (dropping updates within 100 ms leaves stale bounds after scroll).

    let mut parsed = Vec::with_capacity(vec_len.min(2048));
    let cap = vec_len.min(2048);
    for i in 0..cap {
        let entry = vec_ptr + i * TREE_UPDATE_NODE_STRIDE;
        let node_id = std::ptr::read_unaligned(entry as *const u64);
        let node_ptr = entry + 0x08;

        if let Some(node) = parse_node_direct(node_id, node_ptr) {
            parsed.push(node);
        }
    }

    if let Ok(mut s) = state().write() {
        s.focus_node = focus;
        for n in parsed {
            if n.role == 0x85 {
                s.root_node = Some(n.id);
            }
            s.nodes.insert(n.id, n);
        }
        // Prune unreachable/stale nodes when cache grows so dead off-page
        // nodes never accumulate or get evicted by key order (which would drop root 0x0).
        if s.nodes.len() > 4096 {
            if let Some(root_id) = s.root_node {
                if s.nodes.contains_key(&root_id) {
                    let mut reachable = std::collections::HashSet::with_capacity(s.nodes.len().min(2048));
                    let mut queue = std::collections::VecDeque::new();
                    reachable.insert(root_id);
                    queue.push_back(root_id);
                    while let Some(id) = queue.pop_front() {
                        if let Some(node) = s.nodes.get(&id) {
                            for &child_id in &node.children {
                                if reachable.insert(child_id) {
                                    queue.push_back(child_id);
                                }
                            }
                        }
                    }
                    s.nodes.retain(|k, _| reachable.contains(k));
                }
            }
            if s.nodes.len() > 8192 {
                let root_id = s.root_node;
                let excess = s.nodes.len() - 4096;
                let keys: Vec<u64> = s
                    .nodes
                    .keys()
                    .copied()
                    .filter(|k| Some(*k) != root_id)
                    .take(excess)
                    .collect();
                for k in keys {
                    s.nodes.remove(&k);
                }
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
    if hwnd != 0 {
        LAST_HWND.store(hwnd, Ordering::Release);
    }
    if action_data != 0 && action_vtable != 0 {
        if let Ok(mut s) = state().write() {
            s.action_data = action_data;
            s.action_vtable = action_vtable;
        }
        if hit <= 5 {
            let mut inner_info = String::new();
            let base = crate::GetModuleHandleW(std::ptr::null()) as usize;
            if crate::embedded::memory::is_readable(action_data, 0x28) {
                let inner_vt_raw = std::ptr::read_unaligned((action_data + 0x10) as *const usize);
                if crate::embedded::memory::is_readable(inner_vt_raw, 0x30) {
                    let inner_fn =
                        std::ptr::read_unaligned((inner_vt_raw + 0x28) as *const usize);
                    inner_info = format!(
                        " [0x10]vt_rva={:#x} fn_rva={:#x}",
                        inner_vt_raw.saturating_sub(base),
                        inner_fn.saturating_sub(base)
                    );
                } else {
                    // `action_data` may be a `MutexGuard`/wrapper whose inner fat ptr is at +0x18/+0x20.
                    let w18 = std::ptr::read_unaligned((action_data + 0x18) as *const usize);
                    let w20 = std::ptr::read_unaligned((action_data + 0x20) as *const usize);
                    if crate::embedded::memory::is_readable(w20, 0x30) {
                        let inner_fn = std::ptr::read_unaligned((w20 + 0x28) as *const usize);
                        inner_info = format!(
                            " [0x20]vt_rva={:#x} fn_rva={:#x}",
                            w20.saturating_sub(base),
                            inner_fn.saturating_sub(base)
                        );
                    } else {
                        inner_info = format!(
                            " w10={inner_vt_raw:#x} w18={w18:#x} w20={w20:#x}"
                        );
                    }
                }
            }
            crate::abi_log(format!(
                "[ak] adapter_new #{hit}: captured ActionHandler data={action_data:#x} vtable={action_vtable:#x} focused={is_focused}{inner_info}"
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
    wake_ui_thread();

    Ok(())
}

/// Queues a GPUI action (`nav::QuickSwitcher` or `nav::JumpToGuild`) to execute
/// on the GPUI UI thread inside `handle_accessibility_action`, then wakes the UI
/// thread via `ActionHandler::do_action` with a sentinel `NodeId` that touches
/// no real UI element.
pub fn dispatch_gpui_quick_switcher() -> Result<(), String> {
    if HANDLE_A11Y_TRAMP.load(Ordering::Acquire) == 0 {
        return Err("handle_accessibility_action hook not installed.".to_string());
    }
    if let Ok(mut s) = state().write() {
        s.pending_gpui_actions.push(PendingGpuiAction::QuickSwitcher);
    }
    dispatch_action(SENTINEL_WAKE_NODE_ID, ActionKind::HideTooltip, None)
}

pub fn dispatch_gpui_jump_to_guild(guild_id: u64) -> Result<(), String> {
    if HANDLE_A11Y_TRAMP.load(Ordering::Acquire) == 0 {
        return Err("handle_accessibility_action hook not installed.".to_string());
    }
    if let Ok(mut s) = state().write() {
        s.pending_gpui_actions
            .push(PendingGpuiAction::JumpToGuild(guild_id));
    }
    dispatch_action(SENTINEL_WAKE_NODE_ID, ActionKind::HideTooltip, None)
}

pub fn dispatch_gpui_composer_submit() -> Result<(), String> {
    if HANDLE_A11Y_TRAMP.load(Ordering::Acquire) == 0 {
        return Err("handle_accessibility_action hook not installed.".to_string());
    }
    if let Ok(mut s) = state().write() {
        s.pending_gpui_actions.push(PendingGpuiAction::ComposerSubmit);
    }
    dispatch_action(SENTINEL_WAKE_NODE_ID, ActionKind::HideTooltip, None)
}

/// Posts a benign `WM_NULL` wake message to the captured in-process window
/// `HWND` so GPUI immediately processes queued AccessKit actions and flushes
/// a fresh `TreeUpdate` without waiting for external keyboard/mouse input.
pub fn wake_ui_thread() {
    let hwnd = LAST_HWND.load(Ordering::Acquire);
    if hwnd == 0 {
        return;
    }
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" {
            fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
        }
        const WM_NULL: u32 = 0x0000;
        unsafe {
            let _ = PostMessageW(hwnd as isize, WM_NULL, 0, 0);
        }
    }
}

/// Inserts `content` into the active `ChatPaneView`'s `RichTextState` via
/// `RichTextState::replace_range` (`0xb2e1000`) and dispatches `chat::ComposerSubmit`
/// on the GPUI UI thread.
pub fn dispatch_gpui_composer_send_text(content: &str) -> Result<(), String> {
    if HANDLE_A11Y_TRAMP.load(Ordering::Acquire) == 0 {
        return Err("handle_accessibility_action hook not installed.".to_string());
    }
    if let Ok(mut s) = state().write() {
        s.pending_gpui_actions
            .push(PendingGpuiAction::ComposerSendText(content.to_string()));
    }
    dispatch_action(SENTINEL_WAKE_NODE_ID, ActionKind::HideTooltip, None)
}

/// Sets the active `ChatPaneView`'s composer draft text WITHOUT submitting it,
/// useful for testing autocomplete (`:emoji`, `@mention`, `/command`) safely.
pub fn dispatch_gpui_composer_set_draft(content: &str) -> Result<(), String> {
    if HANDLE_A11Y_TRAMP.load(Ordering::Acquire) == 0 {
        return Err("handle_accessibility_action hook not installed.".to_string());
    }
    if let Ok(mut s) = state().write() {
        s.pending_gpui_actions
            .push(PendingGpuiAction::ComposerSetDraft(content.to_string()));
    }
    dispatch_action(SENTINEL_WAKE_NODE_ID, ActionKind::HideTooltip, None)
}

/// Marks active `ChatPaneView` entities dirty via `App::notify` on the GPUI UI thread.
pub fn dispatch_gpui_notify_chat_pane() -> Result<(), String> {
    if HANDLE_A11Y_TRAMP.load(Ordering::Acquire) == 0 {
        return Err("handle_accessibility_action hook not installed.".to_string());
    }
    if let Ok(mut s) = state().write() {
        s.pending_gpui_actions.push(PendingGpuiAction::NotifyChatPane);
    }
    dispatch_action(SENTINEL_WAKE_NODE_ID, ActionKind::HideTooltip, None)
}

type HandleA11yFn = unsafe extern "C" fn(*mut c_void, *const RawActionRequest, *mut c_void);
type DispatchGpuiActionFn =
    unsafe extern "C" fn(*mut c_void, usize, *const c_void, usize, *mut c_void);
#[repr(C)]
struct LeaseResult {
    data: *mut c_void,
    vtable: usize,
}
// On Windows x64 ABI, a 16-byte struct returned by value uses a hidden sret
// pointer in `rcx`. Rust/LLVM in `Discord.exe` (`0x0b8ed1a0`) instead returns
// `(rax, rdx)` directly (scalar pair) because `Option<(&mut dyn Any)>` is
// lowered as `u128` register pair! Use `u128` / scalar `rax, rdx` via asm
// wrapper so we never pass a bogus `sret` pointer in `rcx`.
type EntityMapLeaseRawFn = unsafe extern "C" fn(*mut c_void, u32, u32) -> u128;
#[inline]
unsafe fn call_entity_map_lease(
    lease_fn: EntityMapLeaseRawFn,
    entities: *mut c_void,
    slot: u32,
    gen: u32,
) -> LeaseResult {
    let data: *mut c_void;
    let vtable: usize;
    std::arch::asm!(
        "call {f}",
        f = in(reg) lease_fn,
        in("rcx") entities,
        in("edx") slot,
        in("r8d") gen,
        lateout("rax") data,
        lateout("rdx") vtable,
        clobber_abi("win64"),
    );
    LeaseResult { data, vtable }
}
type TypeIdSretFn = unsafe extern "C" fn(*mut [u64; 2], *mut c_void);
// Verified 8-arg signature from `0x0b2df735..0x0b2df751`, `0x0b2e1304..0x0b2e133f`,
// and `0x0b2d613a` (`mov rbx, qword ptr [rsi]` -> `0x11f29fc4: cmp [rcx + 0x4e0], 0`):
// `(self, start, end, text_ptr, text_len, flag0, flag1, cx_slot: *mut *mut c_void)`.
// The 8th arg is a pointer to `*mut App` (`&mut Context`), NOT raw `cx`.
type RichTextReplaceRangeFn =
    unsafe extern "C" fn(*mut c_void, usize, usize, *const u8, usize, u8, u8, *mut *mut c_void);

unsafe extern "C" fn handle_a11y_action_detour(
    window: *mut c_void,
    req: *const RawActionRequest,
    cx: *mut c_void,
) {
    let (is_sentinel, dbg_action, dbg_node, dbg_tag) =
        if !req.is_null() && is_readable(req as usize, 0x48) {
            let node = std::ptr::read_unaligned((req as usize + 0x38) as *const u64);
            let act = std::ptr::read_unaligned((req as usize + 0x40) as *const u8);
            let tag = std::ptr::read_unaligned((req as usize + 0x00) as *const u32);
            (node == SENTINEL_WAKE_NODE_ID, act, node, tag)
        } else {
            (false, 0, 0, 0)
        };
    if !is_sentinel && !req.is_null() {
        crate::abi_log(format!(
            "[ak-req] action={dbg_action:#x} node={dbg_node:#x} data_tag={dbg_tag:#x}"
        ));
    }

    let pending: Vec<PendingGpuiAction> = state()
        .write()
        .map(|mut s| std::mem::take(&mut s.pending_gpui_actions))
        .unwrap_or_default();

    if !pending.is_empty() && !window.is_null() && !cx.is_null() {
        let base = BASE_ADDR.load(Ordering::Acquire);
        let prof = build::current();
        if base != 0 && prof.rva_gpui_dispatch_action != 0 {
            let dispatch: DispatchGpuiActionFn =
                std::mem::transmute(base + prof.rva_gpui_dispatch_action);
            // Read the `DispatchTree` node count at `[window + 0xa80 + 0x58]`
            // and pick the deepest active node (or `focus_node_id` from
            // `window + 0xb00..0xb20`) so actions bound to Workspace / App
            // views receive the dispatch instead of only root node 0.
            let win_addr = window as usize;
            let nodes_ptr = if is_readable(win_addr + 0xad0, 8) {
                std::ptr::read_unaligned((win_addr + 0xad0) as *const usize)
            } else {
                0
            };
            let tree_len = if is_readable(win_addr + 0xad8, 8) {
                std::ptr::read_unaligned((win_addr + 0xad8) as *const usize)
            } else {
                0
            };

            // Scan DispatchTree for nodes with matching listeners:
            // QuickSwitcher TypeId: 0xbf26_ddeb_900b_c320, 0x0c72_4280_1b5c_f6ee
            // ComposerSubmit TypeId: 0xb49f_a654_50be_7f13, 0xa867_f8ac_3bfd_0108
            let mut qs_nodes: Vec<usize> = Vec::new();
            let mut cs_nodes: Vec<usize> = Vec::new();
            let mut cs_view_entities: Vec<(u32, u32)> = Vec::new();
            let mut all_view_entities: Vec<(u32, u32)> = Vec::new();
            let mut all_listeners_count = 0usize;

            if nodes_ptr != 0 && tree_len > 0 && tree_len < 200_000 {
                for node_id in 0..tree_len {
                    let node_addr = nodes_ptr + node_id * 0x80;
                    if !is_readable(node_addr, 0x80) {
                        break;
                    }
                    let l_ptr = std::ptr::read_unaligned((node_addr + 0x30) as *const usize);
                    let l_len = std::ptr::read_unaligned((node_addr + 0x38) as *const usize);
                    if l_ptr != 0 && l_len > 0 && l_len < 1000 && is_readable(l_ptr, l_len * 0x20) {
                        all_listeners_count += l_len;
                        for li in 0..l_len {
                            let entry = l_ptr + li * 0x20;
                            let tid_lo = std::ptr::read_unaligned((entry + 0x10) as *const u64);
                            let tid_hi = std::ptr::read_unaligned((entry + 0x18) as *const u64);
                            let obj_any = std::ptr::read_unaligned((entry + 0x00) as *const usize);
                            if obj_any != 0 && is_readable(obj_any + 0x10, 16) {
                                let w0 = std::ptr::read_unaligned((obj_any + 0x10) as *const usize);
                                let w1 = std::ptr::read_unaligned((obj_any + 0x18) as *const usize);
                                if w1 > base && w1 < base + 0x2200_0000 && w0 != 0 && is_readable(w0, 8) {
                                    let s = std::ptr::read_unaligned(w0 as *const u32);
                                    let g = std::ptr::read_unaligned((w0 + 4) as *const u32);
                                    if s > 0 && s < 100_000 && g > 0 && g < 100_000 && !all_view_entities.contains(&(s, g)) {
                                        all_view_entities.push((s, g));
                                    }
                                }
                            }
                            if tid_lo == 0xbf26_ddeb_900b_c320 && tid_hi == 0x0c72_4280_1b5c_f6ee {
                                qs_nodes.push(node_id);
                                let vt = std::ptr::read_unaligned((entry + 0x08) as *const usize);
                                let fn_ptr = if vt != 0 && is_readable(vt, 0x30) {
                                    std::ptr::read_unaligned((vt + 0x28) as *const usize)
                                } else {
                                    0
                                };
                                crate::abi_log(format!(
                                    "[ak-gpui] QS listener on node {node_id}: vt={vt:#x} fn_rva={:#x}",
                                    fn_ptr.saturating_sub(base)
                                ));
                            }
                            if tid_lo == 0xb49f_a654_50be_7f13 && tid_hi == 0xa867_f8ac_3bfd_0108 {
                                cs_nodes.push(node_id);
                                let vt = std::ptr::read_unaligned((entry + 0x08) as *const usize);
                                let _fn_ptr = if vt != 0 && is_readable(vt, 0x30) {
                                    std::ptr::read_unaligned((vt + 0x28) as *const usize)
                                } else {
                                    0
                                };
                                let obj = std::ptr::read_unaligned((entry + 0x00) as *const usize);
                                // obj + 0x10 is the listener data
                                let data_ptr = obj + 0x10;
                                let mut words = [0usize; 6];
                                if is_readable(data_ptr, 48) {
                                    for i in 0..6 {
                                        words[i] = std::ptr::read_unaligned((data_ptr + i * 8) as *const usize);
                                    }
                                }
                                let view_vt = words[1];
                                let method_ptr = if view_vt != 0 && is_readable(view_vt + 0x28, 8) {
                                    std::ptr::read_unaligned((view_vt + 0x28) as *const usize)
                                } else { 0 };
                                // Verified via `cs_listener` (`0x5f66d10`) -> `0x5f15360` -> `0xb92fe40`:
                                // `words[0]` is `rcx` (`self`) of `cs_listener`, which starts with
                                // `WeakEntity<ChatPaneView>`: `+0x00` = `EntityId { slot: u32, gen: u32 }`,
                                // `+0x08` = `Arc` weak control block pointer.
                                let closure_ptr = words[0];
                                let (eid_slot, eid_gen) = if closure_ptr != 0 && is_readable(closure_ptr, 8) {
                                    let s = std::ptr::read_unaligned(closure_ptr as *const u32);
                                    let g = std::ptr::read_unaligned((closure_ptr + 4) as *const u32);
                                    (s, g)
                                } else {
                                    (0, 0)
                                };
                                if (eid_slot != 0 || eid_gen != 0)
                                    && !cs_view_entities.contains(&(eid_slot, eid_gen))
                                {
                                    cs_view_entities.push((eid_slot, eid_gen));
                                }
                                crate::abi_log(format!(
                                    "[ak-gpui] CS listener on node {node_id}: method_rva={:#x} view_eid=({eid_slot:#x}, {eid_gen:#x}) closure={closure_ptr:#x} data=[{:#x}, {:#x}, {:#x}, {:#x}, {:#x}, {:#x}]",
                                    method_ptr.saturating_sub(base),
                                    words[0],
                                    words[1],
                                    words[2],
                                    words[3],
                                    words[4],
                                    words[5]
                                ));
                            }
                        }
                    }
                }
            }
            crate::abi_log(format!(
                "[ak-gpui] scan DispatchTree: total_nodes={tree_len} listeners={all_listeners_count} qs_nodes={qs_nodes:?} cs_nodes={cs_nodes:?}"
            ));

            // Read focus handle info at [window + 0xb00..0xb30]
            let focus_count = if is_readable(win_addr + 0xb18, 8) {
                std::ptr::read_unaligned((win_addr + 0xb18) as *const usize)
            } else {
                0
            };
            let focus_node = if focus_count > 0 && is_readable(win_addr + 0xb00, 8) {
                let table = std::ptr::read_unaligned((win_addr + 0xb00) as *const usize);
                if table != 0 && is_readable(table, 0x40) {
                    std::ptr::read_unaligned((table + 0x18) as *const usize)
                } else {
                    0
                }
            } else {
                0
            };
            for act in pending {
                let n = GPUI_DISPATCH_HITS.fetch_add(1, Ordering::Relaxed) + 1;
                match act {
                    PendingGpuiAction::QuickSwitcher => {
                        crate::abi_log(format!(
                            "[ak-gpui] #{n}: dispatch nav::QuickSwitcher window={window:p} cx={cx:p} tree_len={tree_len} qs_nodes={qs_nodes:?}"
                        ));
                        if qs_nodes.is_empty() {
                            dispatch(
                                window,
                                0,
                                1usize as *const c_void,
                                base + prof.rva_action_vt_quick_switcher,
                                cx,
                            );
                        } else {
                            for &qn in &qs_nodes {
                                dispatch(
                                    window,
                                    qn,
                                    1usize as *const c_void,
                                    base + prof.rva_action_vt_quick_switcher,
                                    cx,
                                );
                            }
                        }
                    }
                    PendingGpuiAction::JumpToGuild(gid) => {
                        crate::abi_log(format!(
                            "[ak-gpui] #{n}: dispatch nav::JumpToGuild({gid}) window={window:p} cx={cx:p} tree_len={tree_len}"
                        ));
                        let alloc: RustAllocFn =
                            std::mem::transmute(base + prof.rva_rust_alloc);
                        let p = alloc(8, 8) as *mut u64;
                        if !p.is_null() {
                            std::ptr::write(p, gid);
                            dispatch(
                                window,
                                0,
                                p as *const c_void,
                                base + prof.rva_action_vt_jump_to_guild,
                                cx,
                            );
                        }
                    }
                    PendingGpuiAction::ComposerSetDraft(ref text)
                    | PendingGpuiAction::ComposerSendText(ref text) => {
                        let should_submit = matches!(act, PendingGpuiAction::ComposerSendText(_));
                        crate::abi_log(format!(
                            "[ak-gpui] #{n}: {} len={} cs_nodes={cs_nodes:?} view_eids={cs_view_entities:?}",
                            if should_submit { "ComposerSendText" } else { "ComposerSetDraft" },
                            text.len()
                        ));
                        let mut injected = false;
                        // Two-step lease verified via `cs_listener` (`0x5f66d10`) -> `0x5f15360` -> `0x617d51a`:
                        // 1. Lease `ChatPaneView` using `EntityId` `(view_slot, view_gen)` from `closure + 0x00`.
                        // 2. Read composer `RichTextState` `EntityId` at `ChatPaneView + 0x1aa8`.
                        // 3. Restore lease flag, lease `RichTextState`, verify `TypeId`, call `replace_range`.
                        let entities_addr = (cx as usize) + 0x28;
                        let lease_flag_addr = entities_addr + 0x48;
                        if is_readable(lease_flag_addr, 8)
                            && prof.rva_entity_map_lease != 0
                            && prof.rva_rich_text_replace_range != 0
                        {
                            let saved_lease =
                                std::ptr::read_unaligned(lease_flag_addr as *const u64);
                            if saved_lease == 0 {
                                let lease_fn: EntityMapLeaseRawFn =
                                    std::mem::transmute(base + prof.rva_entity_map_lease);
                                let replace_fn: RichTextReplaceRangeFn =
                                    std::mem::transmute(base + prof.rva_rich_text_replace_range);
                                for &(view_slot, view_gen) in &cs_view_entities {
                                    let view_lr = call_entity_map_lease(
                                        lease_fn,
                                        entities_addr as *mut c_void,
                                        view_slot,
                                        view_gen,
                                    );
                                    let rt_eid = if !view_lr.data.is_null()
                                        && is_readable(
                                            view_lr.data as usize + CHAT_PANE_RICH_TEXT_ENTITY_OFFSET,
                                            8,
                                        ) {
                                        let s = std::ptr::read_unaligned(
                                            (view_lr.data as usize
                                                + CHAT_PANE_RICH_TEXT_ENTITY_OFFSET)
                                                as *const u32,
                                        );
                                        let g = std::ptr::read_unaligned(
                                            (view_lr.data as usize
                                                + CHAT_PANE_RICH_TEXT_ENTITY_OFFSET
                                                + 4)
                                                as *const u32,
                                        );
                                        Some((s, g))
                                    } else {
                                        None
                                    };
                                    // Always restore lease flag before leasing the nested `RichTextState`.
                                    std::ptr::write_unaligned(
                                        lease_flag_addr as *mut u64,
                                        saved_lease,
                                    );
                                    let Some((slot, gen)) = rt_eid else {
                                        crate::abi_log(format!(
                                            "[ak-gpui] ChatPaneView lease failed for view=({view_slot:#x},{view_gen:#x})"
                                        ));
                                        continue;
                                    };
                                    if slot == 0 && gen == 0 {
                                        continue;
                                    }
                                    let lr = call_entity_map_lease(
                                        lease_fn,
                                        entities_addr as *mut c_void,
                                        slot,
                                        gen,
                                    );
                                    if !lr.data.is_null()
                                        && lr.vtable != 0
                                        && is_readable(lr.vtable + 0x18, 8)
                                    {
                                        let tid_fn: TypeIdSretFn = std::mem::transmute(
                                            std::ptr::read_unaligned(
                                                (lr.vtable + 0x18) as *const usize,
                                            ),
                                        );
                                        let mut tid = [0u64; 2];
                                        tid_fn(&mut tid, lr.data);
                                        if tid[0] == RICH_TEXT_STATE_TYPE_ID.0
                                            && tid[1] == RICH_TEXT_STATE_TYPE_ID.1
                                        {
                                            let cur_len =
                                                if is_readable(lr.data as usize + 0x40, 8) {
                                                    std::ptr::read_unaligned(
                                                        (lr.data as usize + 0x40) as *const usize,
                                                    )
                                                } else {
                                                    0
                                                };
                                            let mut cx_slot: *mut c_void = cx;
                                            replace_fn(
                                                lr.data,
                                                0,
                                                cur_len,
                                                text.as_ptr(),
                                                text.len(),
                                                0,
                                                0,
                                                &mut cx_slot,
                                            );
                                            let post_len =
                                                if is_readable(lr.data as usize + 0x40, 8) {
                                                    std::ptr::read_unaligned(
                                                        (lr.data as usize + 0x40) as *const usize,
                                                    )
                                                } else {
                                                    0
                                                };
                                            injected = true;
                                            crate::abi_log(format!(
                                                "[ak-gpui] injected {} bytes into RichTextState={:p} (prev_len={cur_len}, post_len={post_len}, view=({view_slot:#x},{view_gen:#x}), rt=({slot:#x},{gen:#x}))",
                                                text.len(),
                                                lr.data
                                            ));
                                        } else {
                                            crate::abi_log(format!(
                                                "[ak-gpui] lease TypeId mismatch: ({:#x}, {:#x}) for rt=({slot:#x},{gen:#x})",
                                                tid[0], tid[1]
                                            ));
                                        }
                                    }
                                    // Restore lease flag so GPUI does not see an active lease.
                                    std::ptr::write_unaligned(
                                        lease_flag_addr as *mut u64,
                                        saved_lease,
                                    );
                                    if injected {
                                        break;
                                    }
                                }
                            } else {
                                crate::abi_log(format!(
                                    "[ak-gpui] skipped RichTextState inject: entities already leased ({saved_lease:#x})"
                                ));
                            }
                        }
                        if injected && should_submit {
                            let target_nodes: Vec<usize> = if cs_nodes.is_empty() {
                                vec![0]
                            } else {
                                cs_nodes.clone()
                            };
                            for &cn in &target_nodes {
                                crate::abi_log(format!(
                                    "[ak-gpui] dispatching ComposerSubmit on node {cn} (vt_rva={:#x})",
                                    prof.rva_action_vt_composer_submit
                                ));
                                dispatch(
                                    window,
                                    cn,
                                    1usize as *const c_void,
                                    base + prof.rva_action_vt_composer_submit,
                                    cx,
                                );
                            }
                            if cs_nodes.is_empty() && prof.rva_action_vt_submit_on_enter != 0 {
                                dispatch(
                                    window,
                                    0,
                                    1usize as *const c_void,
                                    base + prof.rva_action_vt_submit_on_enter,
                                    cx,
                                );
                            }
                        }
                    }
                    PendingGpuiAction::ComposerSubmit => {
                        crate::abi_log(format!(
                            "[ak-gpui] #{n}: dispatch chat::ComposerSubmit window={window:p} cx={cx:p} tree_len={tree_len} cs_nodes={cs_nodes:?}"
                        ));
                        if cs_nodes.is_empty() {
                            if focus_node != 0 {
                                dispatch(
                                    window,
                                    focus_node,
                                    1usize as *const c_void,
                                    base + prof.rva_action_vt_composer_submit,
                                    cx,
                                );
                            }
                            if tree_len > 1 {
                                dispatch(
                                    window,
                                    tree_len - 1,
                                    1usize as *const c_void,
                                    base + prof.rva_action_vt_composer_submit,
                                    cx,
                                );
                            }
                            dispatch(
                                window,
                                0,
                                1usize as *const c_void,
                                base + prof.rva_action_vt_composer_submit,
                                cx,
                            );
                        } else {
                            for &cn in &cs_nodes {
                                dispatch(
                                    window,
                                    cn,
                                    1usize as *const c_void,
                                    base + prof.rva_action_vt_composer_submit,
                                    cx,
                                );
                            }
                        }
                    }
                    PendingGpuiAction::NotifyChatPane => {
                        if prof.rva_app_notify != 0 {
                            type AppNotifyFn = unsafe extern "C" fn(usize, u32, u32);
                            let notify_fn: AppNotifyFn =
                                std::mem::transmute(base + prof.rva_app_notify);
                            let entities_addr = (cx as usize) + 0x28;
                            let mut notified_map = 0usize;
                            let mut slots_len = 0usize;
                            if is_readable(entities_addr + 0x08, 16) {
                                let slots_ptr = std::ptr::read_unaligned((entities_addr + 0x08) as *const usize);
                                slots_len = std::ptr::read_unaligned((entities_addr + 0x10) as *const usize);
                                if slots_ptr != 0 && slots_len > 0 && slots_len <= 16_384 && is_readable(slots_ptr, slots_len * 24) {
                                    for idx in 0..slots_len {
                                        let slot_addr = slots_ptr + idx * 24;
                                        let tag = std::ptr::read_unaligned(slot_addr as *const u8);
                                        if tag == 0 {
                                            let gen_val = std::ptr::read_unaligned((slot_addr + 4) as *const u32);
                                            notify_fn(cx as usize, gen_val, idx as u32);
                                            notified_map += 1;
                                        }
                                    }
                                }
                            }
                            if notified_map == 0 {
                                let targets = if !all_view_entities.is_empty() {
                                    &all_view_entities
                                } else {
                                    &cs_view_entities
                                };
                                for &(view_slot, view_gen) in targets {
                                    notify_fn(cx as usize, view_slot, view_gen);
                                }
                            }
                            crate::abi_log(format!(
                                "[ak-gpui] #{n}: NotifyChatPane slots_len={slots_len} notified_map={notified_map} cs={cs_view_entities:?}"
                            ));
                        }
                    }
                }
            }
        }
    }

    if is_sentinel {
        // Swallow the synthetic wake request so GPUI doesn't log an unhandled action.
        return;
    }

    let tramp = HANDLE_A11Y_TRAMP.load(Ordering::Acquire);
    let orig: HandleA11yFn = std::mem::transmute(tramp);
    orig(window, req, cx);
}

// ---------------------------------------------------------------------------
// Installation (fail-closed on prologue mismatch)
// ---------------------------------------------------------------------------

fn install_single_detour(
    base: usize,
    rva: usize,
    expected: &[u8],
    fallback_sig: Option<&str>,
    detour_fn: usize,
    name: &str,
) -> Result<(usize, u64), String> {
    if expected.len() < 12 {
        return Err(format!("{name}: invalid prologue spec"));
    }
    let target = match crate::sigscan::resolve_hook(base, rva, expected, fallback_sig) {
        Ok(addr) => {
            crate::hook_registry::record_ok(name, rva, addr.saturating_sub(base));
            addr
        }
        Err(e) => {
            crate::hook_registry::record_err(name, rva, &e);
            return Err(format!("{name}: {e}"));
        }
    };
    let resolved_rva = target.saturating_sub(base);
    if resolved_rva != rva {
        crate::early_log(format!(
            "ui_accesskit: auto-relocated {name} from RVA {rva:#x} -> {resolved_rva:#x}"
        ));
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
    Ok((resolved_rva, page as usize as u64))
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
            Some(SIG_ACCESSKIT_UPDATE),
            accesskit_update_detour as *const () as usize,
            "accesskit_update",
        ) {
            Ok((resolved_rva, tramp)) => {
                UPDATE_TRAMP.store(tramp, Ordering::Release);
                installed_any = true;
                crate::early_log(format!(
                    "ui_accesskit: hooked accesskit_update at RVA {resolved_rva:#x}"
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
            Some(SIG_ACCESSKIT_ADAPTER_NEW),
            adapter_new_detour as *const () as usize,
            "accesskit_adapter_new",
        ) {
            Ok((resolved_rva, tramp)) => {
                ADAPTER_NEW_TRAMP.store(tramp, Ordering::Release);
                installed_any = true;
                crate::early_log(format!(
                    "ui_accesskit: hooked accesskit_adapter_new at RVA {resolved_rva:#x}"
                ));
            }
            Err(e) => notes.push(e),
        }
    }

    if prof.rva_accesskit_update != 0 && prof.rva_gpui_handle_a11y_action != 0 {
        match install_single_detour(
            base,
            prof.rva_gpui_handle_a11y_action,
            &PROLOGUE_GPUI_HANDLE_A11Y_ACTION,
            Some(SIG_GPUI_HANDLE_A11Y_ACTION),
            handle_a11y_action_detour as *const () as usize,
            "gpui_handle_a11y_action",
        ) {
            Ok((resolved_rva, tramp)) => {
                HANDLE_A11Y_TRAMP.store(tramp, Ordering::Release);
                installed_any = true;
                crate::early_log(format!(
                    "ui_accesskit: hooked gpui_handle_a11y_action at RVA {resolved_rva:#x}"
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
    fn ingests_gateway_guild_and_channel_maps() {
        let ready = serde_json::json!({
            "guilds": [
                {
                    "id": "1001",
                    "name": "Demo Guild",
                    "channels": [
                        { "id": "2001", "name": "general" }
                    ]
                }
            ]
        });
        ingest_gateway_dispatch("READY", &ready);
        assert_eq!(lookup_guild_name("1001").as_deref(), Some("Demo Guild"));
        assert_eq!(lookup_guild_for_channel("2001").as_deref(), Some("1001"));

        let gc = serde_json::json!({
            "id": "1002",
            "properties": { "name": "Second Guild" },
            "channels": [
                { "id": "2002", "name": "random" }
            ]
        });
        ingest_gateway_dispatch("GUILD_CREATE", &gc);
        assert_eq!(lookup_guild_name("1002").as_deref(), Some("Second Guild"));
        assert_eq!(lookup_guild_for_channel("2002").as_deref(), Some("1002"));
    }

    #[test]
    fn action_request_size_matches_observed_abi() {
        assert_eq!(std::mem::size_of::<RawActionRequest>(), 0x48);
    }

    #[test]
    fn cached_nodes_supports_zero_root_node_id_and_excludes_stale_nodes() {
        let mut s = AccessKitState::default();
        s.root_node = Some(0);
        s.nodes.insert(
            0,
            CachedNode {
                id: 0,
                role: 0x85,
                children: vec![10],
                ..Default::default()
            },
        );
        s.nodes.insert(
            10,
            CachedNode {
                id: 10,
                role: 0x03,
                name: "live".to_string(),
                ..Default::default()
            },
        );
        s.nodes.insert(
            999,
            CachedNode {
                id: 999,
                role: 0x03,
                name: "stale".to_string(),
                ..Default::default()
            },
        );
        let live = collect_live_nodes(&s);
        let names: Vec<&str> = live.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(live.len(), 2);
        assert!(names.contains(&"live"));
        assert!(!names.contains(&"stale"));
    }
}
