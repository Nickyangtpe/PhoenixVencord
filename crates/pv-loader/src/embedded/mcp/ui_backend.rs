//! Windows UI Automation (`IUIAutomation` / AccessKit) backend for MCP
//! `UiInteraction` mode.
//!
//! Operates strictly on the current process's own Discord Phoenix `Zed::Window`
//! (`GetCurrentProcessId()`) via `uiautomationcore.dll` COM interfaces:
//! - Zero self-bot REST calls
//! - Zero raw token reads
//! - Respects `read_only`, `require_approval`, and `allowed_*` scope limits

use super::http::ApiError;
use serde_json::{json, Value};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiGuildInfo {
    pub name: String,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiChannelInfo {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub unread: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiMessageInfo {
    pub id: String,
    pub channel_id: String,
    pub summary: String,
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiComposerInfo {
    pub present: bool,
    pub read_only: bool,
    pub placeholder: String,
}

#[derive(Clone, Debug, Default)]
pub struct UiSnapshot {
    pub window_title: String,
    pub active_channel_id: Option<String>,
    pub current_user_label: Option<String>,
    pub guilds: Vec<UiGuildInfo>,
    pub channels: Vec<UiChannelInfo>,
    pub messages: Vec<UiMessageInfo>,
    pub composer: Option<UiComposerInfo>,
}

pub trait UiDriver {
    fn snapshot(&self) -> Result<UiSnapshot, ApiError>;
    fn select_home(&self) -> Result<(), ApiError>;
    fn select_guild_by_name(&self, query: &str) -> Result<(), ApiError>;
    fn select_channel_by_id(&self, channel_id: &str) -> Result<(), ApiError>;
    fn send_chat_message(&self, content: &str) -> Result<(), ApiError>;
}

pub fn is_supported_ui_tool(name: &str) -> bool {
    matches!(
        name,
        "get_current_user"
            | "get_basic_guild"
            | "get_guild"
            | "list_guild_channels"
            | "list_private_channels"
            | "get_channel"
            | "list_messages"
            | "send_message"
            | "open_dm"
            | "get_dm_channel"
    )
}

pub fn execute_ui_tool(tool_name: &str, args: &Value) -> Result<Value, ApiError> {
    let driver = Win32UiaDriver;
    execute_ui_tool_with(&driver, tool_name, args, None)
}

pub fn execute_ui_tool_with(
    driver: &dyn UiDriver,
    tool_name: &str,
    args: &Value,
    scope_cfg: Option<&super::McpConfig>,
) -> Result<Value, ApiError> {
    match tool_name {
        "get_current_user" => {
            let snap = driver.snapshot()?;
            let mut out = json!({
                "source": "ui_automation",
                "window_title": snap.window_title,
                "display_label": snap.current_user_label,
            });
            if let Some(id) = super::token::identity_snapshot() {
                if let Some(obj) = out.as_object_mut() {
                    obj.insert("cached_identity".to_string(), id);
                }
            }
            Ok(out)
        }
        "get_basic_guild" | "get_guild" => {
            let snap = driver.snapshot()?;
            let active = snap.guilds.iter().find(|g| g.selected).cloned();
            Ok(json!({
                "source": "ui_automation",
                "window_title": snap.window_title,
                "active_guild": active.map(|g| json!({"name": g.name, "selected": g.selected})),
                "visible_guilds": snap.guilds.iter().map(|g| json!({
                    "name": g.name,
                    "selected": g.selected,
                })).collect::<Vec<_>>(),
            }))
        }
        "list_guild_channels" => {
            let snap = driver.snapshot()?;
            let filtered: Vec<Value> = snap
                .channels
                .into_iter()
                .filter(|ch| {
                    scope_cfg
                        .map(|cfg| cfg.scope_allows(None, Some(&ch.id), None))
                        .unwrap_or(true)
                })
                .map(|ch| {
                    json!({
                        "id": ch.id,
                        "name": ch.name,
                        "type": ch.kind,
                        "unread": ch.unread,
                    })
                })
                .collect();
            Ok(json!(filtered))
        }
        "list_private_channels" => {
            let _ = driver.select_home();
            let snap = driver.snapshot()?;
            let items: Vec<Value> = snap
                .channels
                .into_iter()
                .filter(|ch| {
                    scope_cfg
                        .map(|cfg| cfg.scope_allows(None, Some(&ch.id), None))
                        .unwrap_or(true)
                })
                .map(|ch| {
                    json!({
                        "id": ch.id,
                        "name": ch.name,
                        "type": ch.kind,
                        "unread": ch.unread,
                    })
                })
                .collect();
            Ok(json!(items))
        }
        "get_channel" => {
            let ch_id = args.get("channel_id").and_then(Value::as_str).unwrap_or("");
            let snap = driver.snapshot()?;
            let found = snap.channels.iter().find(|c| c.id == ch_id);
            if let Some(ch) = found {
                Ok(json!({
                    "source": "ui_automation",
                    "id": ch.id,
                    "name": ch.name,
                    "type": ch.kind,
                    "unread": ch.unread,
                    "active": snap.active_channel_id.as_deref() == Some(ch_id),
                    "composer": snap.composer.map(|c| json!({
                        "present": c.present,
                        "read_only": c.read_only,
                        "placeholder": c.placeholder,
                    })),
                }))
            } else if snap.active_channel_id.as_deref() == Some(ch_id) {
                Ok(json!({
                    "source": "ui_automation",
                    "id": ch_id,
                    "window_title": snap.window_title,
                    "active": true,
                    "composer": snap.composer.map(|c| json!({
                        "present": c.present,
                        "read_only": c.read_only,
                        "placeholder": c.placeholder,
                    })),
                }))
            } else {
                Err(ApiError::new(
                    "ui_channel_not_visible",
                    format!("Channel '{ch_id}' is not visible in the current UI sidebar."),
                    false,
                ))
            }
        }
        "list_messages" => {
            let req_ch = args
                .get("channel_id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .unwrap_or(50)
                .clamp(1, 100) as usize;

            let mut snap = driver.snapshot()?;
            if let Some(ch_id) = req_ch {
                if snap.active_channel_id.as_deref() != Some(ch_id) {
                    driver.select_channel_by_id(ch_id)?;
                    snap = driver.snapshot()?;
                }
            }

            if let Some(active_ch) = snap.active_channel_id.as_deref() {
                if let Some(cfg) = scope_cfg {
                    if !cfg.scope_allows(None, Some(active_ch), None) {
                        return Err(ApiError::new(
                            "scope_denied",
                            "Active UI channel is outside the configured MCP allow-list.",
                            false,
                        ));
                    }
                }
            }

            let total = snap.messages.len();
            let start = total.saturating_sub(limit);
            let rows: Vec<Value> = snap.messages[start..]
                .iter()
                .map(|m| {
                    json!({
                        "id": m.id,
                        "channel_id": m.channel_id,
                        "summary": m.summary,
                        "content": m.content,
                    })
                })
                .collect();
            Ok(json!(rows))
        }
        "send_message" => {
            let ch_id = args
                .get("channel_id")
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or("");
            let content = args
                .get("content")
                .and_then(Value::as_str)
                .unwrap_or("");
            if content.is_empty() {
                return Err(ApiError::validation(
                    "content: Message content must not be empty in UI Interaction mode.",
                ));
            }
            if !ch_id.is_empty() {
                let snap = driver.snapshot()?;
                if snap.active_channel_id.as_deref() != Some(ch_id) {
                    driver.select_channel_by_id(ch_id)?;
                    let after = driver.snapshot()?;
                    if let Some(active) = after.active_channel_id.as_deref() {
                        if active != ch_id {
                            return Err(ApiError::new(
                                "ui_navigation_failed",
                                format!(
                                    "Could not verify navigation to channel '{ch_id}' (active UI channel is '{active}')."
                                ),
                                false,
                            ));
                        }
                    }
                }
            }

            let snap = driver.snapshot()?;
            if let Some(active_ch) = snap.active_channel_id.as_deref() {
                if let Some(cfg) = scope_cfg {
                    if !cfg.scope_allows(None, Some(active_ch), None) {
                        return Err(ApiError::new(
                            "scope_denied",
                            "Active UI channel is outside the configured MCP allow-list.",
                            false,
                        ));
                    }
                }
            }
            if let Some(comp) = &snap.composer {
                if comp.read_only {
                    return Err(ApiError::new(
                        "ui_composer_read_only",
                        format!("Chat composer is read-only ({})", comp.placeholder),
                        false,
                    ));
                }
            }

            driver.send_chat_message(content)?;
            Ok(json!({
                "sent": true,
                "method": "ui_automation",
                "channel_id": if ch_id.is_empty() {
                    snap.active_channel_id.unwrap_or_default()
                } else {
                    ch_id.to_string()
                },
                "content": content,
            }))
        }
        "open_dm" | "get_dm_channel" => {
            driver.select_home()?;
            let snap = driver.snapshot()?;
            Ok(json!({
                "source": "ui_automation",
                "navigated": "home",
                "window_title": snap.window_title,
                "visible_channels": snap.channels.len(),
            }))
        }
        _ => Err(ApiError::new(
            "unsupported_in_ui_mode",
            format!(
                "Tool '{tool_name}' is not supported in UI Interaction mode. Switch to API Requests mode to use REST tools."
            ),
            false,
        )),
    }
}

/// Parses `chat-messages-<channel_id>-<message_id>` automation IDs.
pub fn parse_chat_message_auto_id(auto_id: &str) -> Option<(&str, &str)> {
    let rest = auto_id.strip_prefix("chat-messages-")?;
    let (ch_id, msg_id) = rest.split_once('-')?;
    if ch_id.is_empty() || msg_id.is_empty() {
        return None;
    }
    if !ch_id.bytes().all(|b| b.is_ascii_digit()) || !msg_id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((ch_id, msg_id))
}

/// Parses `channel-actions-<channel_id>` automation IDs.
pub fn parse_channel_actions_auto_id(auto_id: &str) -> Option<&str> {
    let ch_id = auto_id.strip_prefix("channel-actions-")?;
    if ch_id.is_empty() || !ch_id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(ch_id)
}

/// Parses `message-content-<message_id>` automation IDs.
pub fn parse_message_content_auto_id(auto_id: &str) -> Option<&str> {
    let msg_id = auto_id.strip_prefix("message-content-")?;
    if msg_id.is_empty() || !msg_id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(msg_id)
}

fn infer_channel_kind(name: &str) -> &'static str {
    if name.contains("語音頻道") || name.to_ascii_lowercase().contains("voice") {
        "voice"
    } else if name.contains("公告頻道") || name.to_ascii_lowercase().contains("announcement") {
        "announcement"
    } else if name.contains("論壇頻道") || name.to_ascii_lowercase().contains("forum") {
        "forum"
    } else {
        "text"
    }
}

// ---------------------------------------------------------------------------
// Real Windows UI Automation (`IUIAutomation`) Driver
// ---------------------------------------------------------------------------

pub struct Win32UiaDriver;

#[cfg(target_os = "windows")]
mod win32_uia {
    use super::*;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    type Hwnd = *mut c_void;
    type Hresult = i32;
    type Bstr = *mut u16;
    type Bool = i32;

    const COINIT_APARTMENTTHREADED: u32 = 0x2;
    const CLSCTX_INPROC_SERVER: u32 = 0x1;
    const RPC_E_CHANGED_MODE: Hresult = -2147417850; // 0x80010106

    const TREE_SCOPE_DESCENDANTS: i32 = 0x4;
    const UIA_CONTROL_TYPE_PROPERTY_ID: i32 = 30003;
    const UIA_AUTOMATION_ID_PROPERTY_ID: i32 = 30011;

    const UIA_EDIT_CONTROL_TYPE_ID: i32 = 50004;

    const UIA_INVOKE_PATTERN_ID: i32 = 10000;
    const UIA_VALUE_PATTERN_ID: i32 = 10002;
    const UIA_SELECTION_ITEM_PATTERN_ID: i32 = 10010;

    const WM_KEYDOWN: u32 = 0x0100;
    const WM_KEYUP: u32 = 0x0101;
    const VK_RETURN: usize = 0x0D;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    const CLSID_CUI_AUTOMATION: Guid = Guid {
        data1: 0xff48dba4,
        data2: 0x60ef,
        data3: 0x4201,
        data4: [0xaa, 0x87, 0x54, 0x10, 0x3e, 0xef, 0x59, 0x4e],
    };

    const IID_IUI_AUTOMATION: Guid = Guid {
        data1: 0x30cbe57d,
        data2: 0xd9d0,
        data3: 0x452a,
        data4: [0xab, 0x13, 0x7a, 0xc5, 0xac, 0x48, 0x25, 0xee],
    };

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Variant {
        vt: u16,
        r1: u16,
        r2: u16,
        r3: u16,
        val1: usize,
        val2: usize,
    }

    impl Variant {
        fn empty() -> Self {
            Self {
                vt: 0,
                r1: 0,
                r2: 0,
                r3: 0,
                val1: 0,
                val2: 0,
            }
        }
        fn from_i32(v: i32) -> Self {
            Self {
                vt: 3, // VT_I4
                r1: 0,
                r2: 0,
                r3: 0,
                val1: v as u32 as usize,
                val2: 0,
            }
        }
        fn from_bstr(bstr: Bstr) -> Self {
            Self {
                vt: 8, // VT_BSTR
                r1: 0,
                r2: 0,
                r3: 0,
                val1: bstr as usize,
                val2: 0,
            }
        }
    }

    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(pv_reserved: *mut c_void, dw_co_init: u32) -> Hresult;
        fn CoUninitialize();
        fn CoCreateInstance(
            rclsid: *const Guid,
            p_unk_outer: *mut c_void,
            dw_cls_context: u32,
            riid: *const Guid,
            ppv: *mut *mut c_void,
        ) -> Hresult;
    }

    #[link(name = "oleaut32")]
    extern "system" {
        fn SysAllocString(psz: *const u16) -> Bstr;
        fn SysFreeString(bstr: Bstr);
        fn SysStringLen(bstr: Bstr) -> u32;
    }

    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(
            lp_enum_func: unsafe extern "system" fn(Hwnd, isize) -> Bool,
            l_param: isize,
        ) -> Bool;
        fn GetWindowThreadProcessId(hwnd: Hwnd, lpdw_process_id: *mut u32) -> u32;
        fn IsWindowVisible(hwnd: Hwnd) -> Bool;
        fn GetWindowRect(hwnd: Hwnd, lp_rect: *mut Rect) -> Bool;
        fn GetWindowTextW(hwnd: Hwnd, lp_string: *mut u16, n_max_count: i32) -> i32;
        fn PostMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> Bool;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcessId() -> u32;
    }

    struct ComGuard {
        should_uninit: bool,
    }

    impl ComGuard {
        fn init() -> Result<Self, ApiError> {
            let hr = unsafe { CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED) };
            if hr >= 0 {
                Ok(Self { should_uninit: true })
            } else if hr == RPC_E_CHANGED_MODE {
                Ok(Self {
                    should_uninit: false,
                })
            } else {
                Err(ApiError::new(
                    "ui_com_init_failed",
                    format!("CoInitializeEx failed: 0x{hr:08x}"),
                    false,
                ))
            }
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.should_uninit {
                unsafe { CoUninitialize() };
            }
        }
    }

    struct ComPtr(*mut c_void);

    impl ComPtr {
        fn raw(&self) -> *mut c_void {
            self.0
        }

        unsafe fn vtbl(&self) -> *const *const c_void {
            *(self.0 as *const *const *const c_void)
        }
    }

    impl Drop for ComPtr {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                        std::mem::transmute(*self.vtbl().add(2));
                    release(self.0);
                }
                self.0 = null_mut();
            }
        }
    }

    fn to_wide_z(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe fn bstr_to_string(bstr: Bstr) -> String {
        if bstr.is_null() {
            return String::new();
        }
        let len = SysStringLen(bstr) as usize;
        let slice = std::slice::from_raw_parts(bstr, len);
        let s = String::from_utf16_lossy(slice);
        SysFreeString(bstr);
        s
    }

    unsafe extern "system" fn enum_win_cb(hwnd: Hwnd, lparam: isize) -> Bool {
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let state = &mut *(lparam as *mut (u32, Hwnd, i32));
        if pid != state.0 {
            return 1;
        }
        let mut rc = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut rc) != 0 {
            let w = rc.right - rc.left;
            let h = rc.bottom - rc.top;
            let area = w.saturating_mul(h);
            if w > 200 && h > 200 && area > state.2 {
                state.1 = hwnd;
                state.2 = area;
            }
        }
        1
    }

    fn find_own_main_hwnd() -> Result<(Hwnd, String), ApiError> {
        unsafe {
            let pid = GetCurrentProcessId();
            let mut ctx: (u32, Hwnd, i32) = (pid, null_mut(), 0i32);
            EnumWindows(enum_win_cb, &mut ctx as *mut _ as isize);
            if ctx.1.is_null() {
                return Err(ApiError::new(
                    "ui_window_not_found",
                    "Discord Phoenix main window is not visible.",
                    false,
                ));
            }
            let mut buf = vec![0u16; 512];
            let n = GetWindowTextW(ctx.1, buf.as_mut_ptr(), buf.len() as i32);
            let title = if n > 0 {
                String::from_utf16_lossy(&buf[..n as usize])
            } else {
                String::new()
            };
            Ok((ctx.1, title))
        }
    }

    struct UiaSession {
        _com: ComGuard,
        uia: ComPtr,
        root: ComPtr,
        hwnd: Hwnd,
        window_title: String,
    }

    impl UiaSession {
        fn open() -> Result<Self, ApiError> {
            let com = ComGuard::init()?;
            let (hwnd, window_title) = find_own_main_hwnd()?;
            unsafe {
                let mut p_uia: *mut c_void = null_mut();
                let hr = CoCreateInstance(
                    &CLSID_CUI_AUTOMATION,
                    null_mut(),
                    CLSCTX_INPROC_SERVER,
                    &IID_IUI_AUTOMATION,
                    &mut p_uia,
                );
                if hr < 0 || p_uia.is_null() {
                    return Err(ApiError::new(
                        "ui_automation_init_failed",
                        format!("CoCreateInstance(CUIAutomation) failed: 0x{hr:08x}"),
                        false,
                    ));
                }
                let uia = ComPtr(p_uia);

                // IUIAutomation::ElementFromHandle [6]
                let elem_from_hwnd: unsafe extern "system" fn(
                    *mut c_void,
                    Hwnd,
                    *mut *mut c_void,
                ) -> Hresult = std::mem::transmute(*uia.vtbl().add(6));
                let mut p_root: *mut c_void = null_mut();
                let hr2 = elem_from_hwnd(uia.raw(), hwnd, &mut p_root);
                if hr2 < 0 || p_root.is_null() {
                    return Err(ApiError::new(
                        "ui_element_from_handle_failed",
                        format!("ElementFromHandle failed: 0x{hr2:08x}"),
                        false,
                    ));
                }
                Ok(Self {
                    _com: com,
                    uia,
                    root: ComPtr(p_root),
                    hwnd,
                    window_title,
                })
            }
        }

        unsafe fn true_condition(&self) -> Result<ComPtr, ApiError> {
            // IUIAutomation::CreateTrueCondition [21]
            let f: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> Hresult =
                std::mem::transmute(*self.uia.vtbl().add(21));
            let mut p: *mut c_void = null_mut();
            let hr = f(self.uia.raw(), &mut p);
            if hr < 0 || p.is_null() {
                return Err(ApiError::new(
                    "ui_condition_failed",
                    format!("CreateTrueCondition failed: 0x{hr:08x}"),
                    false,
                ));
            }
            Ok(ComPtr(p))
        }

        unsafe fn prop_condition_str(&self, prop_id: i32, val: &str) -> Result<ComPtr, ApiError> {
            let wide = to_wide_z(val);
            let bstr = SysAllocString(wide.as_ptr());
            let var = Variant::from_bstr(bstr);
            // IUIAutomation::CreatePropertyCondition [23]
            let f: unsafe extern "system" fn(
                *mut c_void,
                i32,
                *const Variant,
                *mut *mut c_void,
            ) -> Hresult = std::mem::transmute(*self.uia.vtbl().add(23));
            let mut p: *mut c_void = null_mut();
            let hr = f(self.uia.raw(), prop_id, &var, &mut p);
            SysFreeString(bstr);
            if hr < 0 || p.is_null() {
                return Err(ApiError::new(
                    "ui_condition_failed",
                    format!("CreatePropertyCondition(str) failed: 0x{hr:08x}"),
                    false,
                ));
            }
            Ok(ComPtr(p))
        }

        unsafe fn prop_condition_i32(&self, prop_id: i32, val: i32) -> Result<ComPtr, ApiError> {
            let var = Variant::from_i32(val);
            let f: unsafe extern "system" fn(
                *mut c_void,
                i32,
                *const Variant,
                *mut *mut c_void,
            ) -> Hresult = std::mem::transmute(*self.uia.vtbl().add(23));
            let mut p: *mut c_void = null_mut();
            let hr = f(self.uia.raw(), prop_id, &var, &mut p);
            if hr < 0 || p.is_null() {
                return Err(ApiError::new(
                    "ui_condition_failed",
                    format!("CreatePropertyCondition(i32) failed: 0x{hr:08x}"),
                    false,
                ));
            }
            Ok(ComPtr(p))
        }

        unsafe fn find_all(&self, cond: &ComPtr) -> Result<Vec<ComPtr>, ApiError> {
            // IUIAutomationElement::FindAll [6]
            let f: unsafe extern "system" fn(
                *mut c_void,
                i32,
                *mut c_void,
                *mut *mut c_void,
            ) -> Hresult = std::mem::transmute(*self.root.vtbl().add(6));
            let mut p_arr: *mut c_void = null_mut();
            let hr = f(self.root.raw(), TREE_SCOPE_DESCENDANTS, cond.raw(), &mut p_arr);
            if hr < 0 || p_arr.is_null() {
                return Err(ApiError::new(
                    "ui_find_all_failed",
                    format!("FindAll failed: 0x{hr:08x}"),
                    false,
                ));
            }
            let arr = ComPtr(p_arr);
            // IUIAutomationElementArray::get_Length [3], GetElement [4]
            let get_len: unsafe extern "system" fn(*mut c_void, *mut i32) -> Hresult =
                std::mem::transmute(*arr.vtbl().add(3));
            let get_elem: unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> Hresult =
                std::mem::transmute(*arr.vtbl().add(4));
            let mut len = 0i32;
            let _ = get_len(arr.raw(), &mut len);
            let mut out = Vec::with_capacity(len.max(0) as usize);
            for i in 0..len {
                let mut p_el: *mut c_void = null_mut();
                if get_elem(arr.raw(), i, &mut p_el) >= 0 && !p_el.is_null() {
                    out.push(ComPtr(p_el));
                }
            }
            Ok(out)
        }

        unsafe fn elem_auto_id(el: &ComPtr) -> String {
            // IUIAutomationElement::get_CurrentAutomationId [29]
            let f: unsafe extern "system" fn(*mut c_void, *mut Bstr) -> Hresult =
                std::mem::transmute(*el.vtbl().add(29));
            let mut b: Bstr = null_mut();
            if f(el.raw(), &mut b) >= 0 {
                bstr_to_string(b)
            } else {
                String::new()
            }
        }

        unsafe fn elem_name(el: &ComPtr) -> String {
            // IUIAutomationElement::get_CurrentName [23]
            let f: unsafe extern "system" fn(*mut c_void, *mut Bstr) -> Hresult =
                std::mem::transmute(*el.vtbl().add(23));
            let mut b: Bstr = null_mut();
            if f(el.raw(), &mut b) >= 0 {
                bstr_to_string(b)
            } else {
                String::new()
            }
        }

        unsafe fn elem_pattern(el: &ComPtr, pat_id: i32) -> Option<ComPtr> {
            // IUIAutomationElement::GetCurrentPattern [16]
            let f: unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> Hresult =
                std::mem::transmute(*el.vtbl().add(16));
            let mut p: *mut c_void = null_mut();
            if f(el.raw(), pat_id, &mut p) >= 0 && !p.is_null() {
                Some(ComPtr(p))
            } else {
                None
            }
        }

        unsafe fn invoke(el: &ComPtr) -> Result<(), ApiError> {
            let pat = Self::elem_pattern(el, UIA_INVOKE_PATTERN_ID).ok_or_else(|| {
                ApiError::new("ui_pattern_missing", "Element does not support InvokePattern.", false)
            })?;
            let f: unsafe extern "system" fn(*mut c_void) -> Hresult =
                std::mem::transmute(*pat.vtbl().add(3));
            let hr = f(pat.raw());
            if hr < 0 {
                Err(ApiError::new(
                    "ui_invoke_failed",
                    format!("Invoke failed: 0x{hr:08x}"),
                    false,
                ))
            } else {
                Ok(())
            }
        }

        unsafe fn select_item(el: &ComPtr) -> Result<(), ApiError> {
            let pat = Self::elem_pattern(el, UIA_SELECTION_ITEM_PATTERN_ID).ok_or_else(|| {
                ApiError::new(
                    "ui_pattern_missing",
                    "Element does not support SelectionItemPattern.",
                    false,
                )
            })?;
            let f: unsafe extern "system" fn(*mut c_void) -> Hresult =
                std::mem::transmute(*pat.vtbl().add(3));
            let hr = f(pat.raw());
            if hr < 0 {
                Err(ApiError::new(
                    "ui_select_failed",
                    format!("Select failed: 0x{hr:08x}"),
                    false,
                ))
            } else {
                Ok(())
            }
        }

        unsafe fn is_selected(el: &ComPtr) -> bool {
            let Some(pat) = Self::elem_pattern(el, UIA_SELECTION_ITEM_PATTERN_ID) else {
                return false;
            };
            let f: unsafe extern "system" fn(*mut c_void, *mut Bool) -> Hresult =
                std::mem::transmute(*pat.vtbl().add(6));
            let mut sel: Bool = 0;
            if f(pat.raw(), &mut sel) >= 0 {
                sel != 0
            } else {
                false
            }
        }

        unsafe fn value_is_read_only(el: &ComPtr) -> bool {
            let Some(pat) = Self::elem_pattern(el, UIA_VALUE_PATTERN_ID) else {
                return false;
            };
            let f: unsafe extern "system" fn(*mut c_void, *mut Bool) -> Hresult =
                std::mem::transmute(*pat.vtbl().add(5));
            let mut ro: Bool = 0;
            if f(pat.raw(), &mut ro) >= 0 {
                ro != 0
            } else {
                false
            }
        }

        unsafe fn set_value(el: &ComPtr, text: &str) -> Result<(), ApiError> {
            let pat = Self::elem_pattern(el, UIA_VALUE_PATTERN_ID).ok_or_else(|| {
                ApiError::new("ui_pattern_missing", "Element does not support ValuePattern.", false)
            })?;
            let wide = to_wide_z(text);
            let bstr = SysAllocString(wide.as_ptr());
            let f: unsafe extern "system" fn(*mut c_void, Bstr) -> Hresult =
                std::mem::transmute(*pat.vtbl().add(3));
            let hr = f(pat.raw(), bstr);
            SysFreeString(bstr);
            if hr < 0 {
                Err(ApiError::new(
                    "ui_set_value_failed",
                    format!("SetValue failed: 0x{hr:08x}"),
                    false,
                ))
            } else {
                Ok(())
            }
        }

        unsafe fn set_focus(el: &ComPtr) {
            let f: unsafe extern "system" fn(*mut c_void) -> Hresult =
                std::mem::transmute(*el.vtbl().add(3));
            let _ = f(el.raw());
        }
    }

    pub fn snapshot_impl() -> Result<UiSnapshot, ApiError> {
        let sess = UiaSession::open()?;
        unsafe {
            let cond = sess.true_condition()?;
            let elems = sess.find_all(&cond)?;
            let mut snap = UiSnapshot {
                window_title: sess.window_title.clone(),
                ..Default::default()
            };

            let mut pending_channel_name: Option<(String, bool)> = None;
            let mut seen_channels = HashSet::new();
            let mut msg_contents: std::collections::HashMap<String, String> =
                std::collections::HashMap::new();
            let mut msg_order: Vec<(String, String, String)> = Vec::new();

            for el in &elems {
                let auto_id = UiaSession::elem_auto_id(el);
                if auto_id.is_empty() {
                    continue;
                }
                let name = UiaSession::elem_name(el);

                if auto_id == "rail-guild" {
                    snap.guilds.push(UiGuildInfo {
                        name,
                        selected: UiaSession::is_selected(el),
                    });
                } else if auto_id == "user-panel-account" && !name.is_empty() {
                    snap.current_user_label = Some(name);
                } else if auto_id == "sidebar-channel" {
                    let unread = name.contains("未讀") || name.to_ascii_lowercase().contains("unread");
                    pending_channel_name = Some((name, unread));
                } else if let Some(ch_id) = parse_channel_actions_auto_id(&auto_id) {
                    if seen_channels.insert(ch_id.to_string()) {
                        let (ch_name, unread) = pending_channel_name
                            .take()
                            .unwrap_or_else(|| (format!("channel-{ch_id}"), false));
                        let kind = infer_channel_kind(&ch_name).to_string();
                        snap.channels.push(UiChannelInfo {
                            id: ch_id.to_string(),
                            name: ch_name,
                            kind,
                            unread,
                        });
                    }
                } else if let Some((ch_id, msg_id)) = parse_chat_message_auto_id(&auto_id) {
                    snap.active_channel_id = Some(ch_id.to_string());
                    msg_order.push((msg_id.to_string(), ch_id.to_string(), name));
                } else if let Some(msg_id) = parse_message_content_auto_id(&auto_id) {
                    msg_contents.insert(msg_id.to_string(), name);
                } else if auto_id == "chat-composer" {
                    let ro = UiaSession::value_is_read_only(el)
                        || name.contains("沒有權限")
                        || name.to_ascii_lowercase().contains("do not have permission");
                    snap.composer = Some(UiComposerInfo {
                        present: true,
                        read_only: ro,
                        placeholder: name,
                    });
                }
            }

            for (msg_id, ch_id, summary) in msg_order {
                let content = msg_contents.remove(&msg_id).unwrap_or_default();
                snap.messages.push(UiMessageInfo {
                    id: msg_id,
                    channel_id: ch_id,
                    summary,
                    content,
                });
            }
            Ok(snap)
        }
    }

    pub fn select_home_impl() -> Result<(), ApiError> {
        let sess = UiaSession::open()?;
        unsafe {
            let cond = sess.prop_condition_str(UIA_AUTOMATION_ID_PROPERTY_ID, "rail-home")?;
            let elems = sess.find_all(&cond)?;
            let home = elems.into_iter().next().ok_or_else(|| {
                ApiError::new("ui_home_not_found", "Home button (rail-home) not found.", false)
            })?;
            UiaSession::select_item(&home)?;
            std::thread::sleep(std::time::Duration::from_millis(350));
            Ok(())
        }
    }

    pub fn select_guild_impl(query: &str) -> Result<(), ApiError> {
        let sess = UiaSession::open()?;
        let needle = query.to_ascii_lowercase();
        unsafe {
            let cond = sess.prop_condition_str(UIA_AUTOMATION_ID_PROPERTY_ID, "rail-guild")?;
            let elems = sess.find_all(&cond)?;
            for el in elems {
                let name = UiaSession::elem_name(&el);
                if name.to_ascii_lowercase().contains(&needle) {
                    UiaSession::select_item(&el)?;
                    std::thread::sleep(std::time::Duration::from_millis(450));
                    return Ok(());
                }
            }
        }
        Err(ApiError::new(
            "ui_guild_not_found",
            format!("No visible guild matches '{query}'."),
            false,
        ))
    }

    pub fn select_channel_by_id_impl(channel_id: &str) -> Result<(), ApiError> {
        let sess = UiaSession::open()?;
        let target_action_id = format!("channel-actions-{channel_id}");
        unsafe {
            let cond = sess.true_condition()?;
            let elems = sess.find_all(&cond)?;
            let mut last_sidebar_channel: Option<ComPtr> = None;
            for el in elems {
                let auto_id = UiaSession::elem_auto_id(&el);
                if auto_id == "sidebar-channel" {
                    last_sidebar_channel = Some(el);
                } else if auto_id == target_action_id {
                    let ch_el = last_sidebar_channel.ok_or_else(|| {
                        ApiError::new(
                            "ui_channel_not_clickable",
                            format!("Found actions for '{channel_id}' but no preceding sidebar-channel."),
                            false,
                        )
                    })?;
                    if UiaSession::invoke(&ch_el).is_err() {
                        UiaSession::select_item(&ch_el)?;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(450));
                    return Ok(());
                }
            }
        }
        Err(ApiError::new(
            "ui_channel_not_visible",
            format!("Channel '{channel_id}' is not visible in the current sidebar."),
            false,
        ))
    }

    pub fn send_chat_message_impl(content: &str) -> Result<(), ApiError> {
        let sess = UiaSession::open()?;
        unsafe {
            let cond = sess.prop_condition_i32(UIA_CONTROL_TYPE_PROPERTY_ID, UIA_EDIT_CONTROL_TYPE_ID)?;
            let elems = sess.find_all(&cond)?;
            let composer = elems
                .into_iter()
                .find(|el| UiaSession::elem_auto_id(el) == "chat-composer")
                .ok_or_else(|| {
                    ApiError::new(
                        "ui_composer_not_found",
                        "Chat composer (chat-composer) is not visible in the current view.",
                        false,
                    )
                })?;

            if UiaSession::value_is_read_only(&composer) {
                return Err(ApiError::new(
                    "ui_composer_read_only",
                    "Chat composer is read-only.",
                    false,
                ));
            }
            UiaSession::set_focus(&composer);
            UiaSession::set_value(&composer, content)?;
            std::thread::sleep(std::time::Duration::from_millis(80));
            PostMessageW(sess.hwnd, WM_KEYDOWN, VK_RETURN, 0);
            PostMessageW(sess.hwnd, WM_KEYUP, VK_RETURN, 0);
            std::thread::sleep(std::time::Duration::from_millis(120));
            Ok(())
        }
    }
}

impl UiDriver for Win32UiaDriver {
    fn snapshot(&self) -> Result<UiSnapshot, ApiError> {
        #[cfg(target_os = "windows")]
        {
            win32_uia::snapshot_impl()
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(ApiError::new("unsupported_os", "Windows only", false))
        }
    }

    fn select_home(&self) -> Result<(), ApiError> {
        #[cfg(target_os = "windows")]
        {
            win32_uia::select_home_impl()
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(ApiError::new("unsupported_os", "Windows only", false))
        }
    }

    fn select_guild_by_name(&self, query: &str) -> Result<(), ApiError> {
        #[cfg(target_os = "windows")]
        {
            win32_uia::select_guild_impl(query)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = query;
            Err(ApiError::new("unsupported_os", "Windows only", false))
        }
    }

    fn select_channel_by_id(&self, channel_id: &str) -> Result<(), ApiError> {
        #[cfg(target_os = "windows")]
        {
            win32_uia::select_channel_by_id_impl(channel_id)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = channel_id;
            Err(ApiError::new("unsupported_os", "Windows only", false))
        }
    }

    fn send_chat_message(&self, content: &str) -> Result<(), ApiError> {
        #[cfg(target_os = "windows")]
        {
            win32_uia::send_chat_message_impl(content)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = content;
            Err(ApiError::new("unsupported_os", "Windows only", false))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct FakeUiDriver {
        snap: RefCell<UiSnapshot>,
        sent: RefCell<Vec<String>>,
        selected_channel: RefCell<Option<String>>,
    }

    impl FakeUiDriver {
        fn sample() -> Self {
            Self {
                snap: RefCell::new(UiSnapshot {
                    window_title: "#general | TestGuild - Discord".to_string(),
                    active_channel_id: Some("111".to_string()),
                    current_user_label: Some("Tester".to_string()),
                    guilds: vec![UiGuildInfo {
                        name: "TestGuild".to_string(),
                        selected: true,
                    }],
                    channels: vec![
                        UiChannelInfo {
                            id: "111".to_string(),
                            name: "general".to_string(),
                            kind: "text".to_string(),
                            unread: false,
                        },
                        UiChannelInfo {
                            id: "222".to_string(),
                            name: "bot-spam".to_string(),
                            kind: "text".to_string(),
                            unread: true,
                        },
                    ],
                    messages: vec![UiMessageInfo {
                        id: "9001".to_string(),
                        channel_id: "111".to_string(),
                        summary: "Alice: hello".to_string(),
                        content: "hello".to_string(),
                    }],
                    composer: Some(UiComposerInfo {
                        present: true,
                        read_only: false,
                        placeholder: "Message #general".to_string(),
                    }),
                }),
                sent: RefCell::new(Vec::new()),
                selected_channel: RefCell::new(None),
            }
        }
    }

    impl UiDriver for FakeUiDriver {
        fn snapshot(&self) -> Result<UiSnapshot, ApiError> {
            Ok(self.snap.borrow().clone())
        }
        fn select_home(&self) -> Result<(), ApiError> {
            Ok(())
        }
        fn select_guild_by_name(&self, _query: &str) -> Result<(), ApiError> {
            Ok(())
        }
        fn select_channel_by_id(&self, channel_id: &str) -> Result<(), ApiError> {
            *self.selected_channel.borrow_mut() = Some(channel_id.to_string());
            self.snap.borrow_mut().active_channel_id = Some(channel_id.to_string());
            Ok(())
        }
        fn send_chat_message(&self, content: &str) -> Result<(), ApiError> {
            self.sent.borrow_mut().push(content.to_string());
            Ok(())
        }
    }

    #[test]
    fn parses_uia_snowflake_ids() {
        assert_eq!(
            parse_chat_message_auto_id("chat-messages-1565655994464215163-1571415014424715305"),
            Some(("1565655994464215163", "1571415014424715305"))
        );
        assert_eq!(parse_chat_message_auto_id("chat-messages-abc-123"), None);
        assert_eq!(
            parse_channel_actions_auto_id("channel-actions-1565655994464215163"),
            Some("1565655994464215163")
        );
        assert_eq!(
            parse_message_content_auto_id("message-content-1571415014424715305"),
            Some("1571415014424715305")
        );
    }

    #[test]
    fn ui_backend_reads_channels_messages_and_enforces_scope() {
        let drv = FakeUiDriver::sample();
        let mut cfg = super::super::McpConfig::default();
        cfg.allowed_channels = vec!["111".to_string()];

        let chans = execute_ui_tool_with(&drv, "list_guild_channels", &json!({}), Some(&cfg))
            .expect("channels");
        assert_eq!(chans.as_array().unwrap().len(), 1);
        assert_eq!(chans[0]["id"], "111");

        let msgs = execute_ui_tool_with(
            &drv,
            "list_messages",
            &json!({"channel_id": "111", "limit": 5}),
            Some(&cfg),
        )
        .expect("messages");
        assert_eq!(msgs[0]["content"], "hello");

        let sent = execute_ui_tool_with(
            &drv,
            "send_message",
            &json!({"channel_id": "222", "content": "hi"}),
            Some(&cfg),
        );
        assert_eq!(sent.unwrap_err().code, "scope_denied");
        assert!(drv.sent.borrow().is_empty());
    }

    #[test]
    fn ui_backend_navigates_and_sends_when_allowed() {
        let drv = FakeUiDriver::sample();
        let res = execute_ui_tool_with(
            &drv,
            "send_message",
            &json!({"channel_id": "222", "content": "hello from ui"}),
            None,
        )
        .expect("send");
        assert_eq!(res["sent"], true);
        assert_eq!(res["method"], "ui_automation");
        assert_eq!(drv.selected_channel.borrow().as_deref(), Some("222"));
        assert_eq!(drv.sent.borrow().as_slice(), &["hello from ui"]);
    }

    #[test]
    fn ui_backend_rejects_unsupported_and_readonly_composer() {
        let drv = FakeUiDriver::sample();
        drv.snap.borrow_mut().composer.as_mut().unwrap().read_only = true;
        let err = execute_ui_tool_with(
            &drv,
            "send_message",
            &json!({"channel_id": "111", "content": "blocked"}),
            None,
        )
        .unwrap_err();
        assert_eq!(err.code, "ui_composer_read_only");

        let unsup = execute_ui_tool_with(&drv, "ban_guild_member", &json!({}), None).unwrap_err();
        assert_eq!(unsup.code, "unsupported_in_ui_mode");
    }
}
