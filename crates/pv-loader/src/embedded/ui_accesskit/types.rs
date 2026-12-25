//! Public AccessKit node/action types and name parsers.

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

