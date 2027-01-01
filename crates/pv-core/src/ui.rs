//! Context menus and custom modal/dialog definitions for PhoenixVencord.
//!
//! Provides data models and registries for plugins to contribute:
//! - Context menu entries (message, user, channel, server, etc.)
//! - Custom modals and message boxes (title, content, action buttons, checkboxes)

use crate::{pv_log, LogCategory, LogLevel};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Target kind for context menu injection.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ContextMenuKind {
    Message,
    User,
    Channel,
    Guild,
    Attachment,
    Unknown(String),
}

/// Context of the context menu currently being rendered.
#[derive(Debug, Clone)]
pub struct ContextMenuTarget {
    pub kind: ContextMenuKind,
    pub id: Option<u64>,
    pub secondary_id: Option<u64>,
}

/// A custom item contributed to a context menu.
#[derive(Clone)]
pub struct ContextMenuItem {
    pub id: &'static str,
    pub label: String,
    pub danger: bool,
    pub on_click: Arc<dyn Fn(ContextMenuTarget) + Send + Sync>,
}

pub trait ContextMenuProvider: Send + Sync {
    fn menu_items(&self, target: &ContextMenuTarget) -> Vec<ContextMenuItem>;
}

/// Variant for modal actions / buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalActionVariant {
    Primary,
    Secondary,
    Critical,
}

/// An action button on a modal.
#[derive(Debug, Clone)]
pub struct ModalAction {
    pub id: String,
    pub label: String,
    pub variant: ModalActionVariant,
}

/// A selectable tab inside a `ModalDef` (e.g. Message Edit History versions).
#[derive(Debug, Clone)]
pub struct ModalTab {
    pub label: String,
    pub content: String,
    pub disabled: bool,
}

/// Definition of a custom modal / message box.
#[derive(Debug, Clone)]
pub struct ModalDef {
    pub id: String,
    pub title: String,
    pub content: String,
    pub actions: Vec<ModalAction>,
    pub checkbox_label: Option<String>,
    pub tabs: Vec<ModalTab>,
}

/// Outcome when a modal action is triggered.
#[derive(Debug, Clone)]
pub struct ModalResult {
    pub modal_id: String,
    pub action_id: Option<String>,
    pub checkbox_checked: bool,
}

struct ActiveModal {
    def: ModalDef,
    on_result: Option<Arc<dyn Fn(ModalResult) + Send + Sync>>,
}

static PROVIDERS: OnceLock<Mutex<Vec<Box<dyn ContextMenuProvider>>>> = OnceLock::new();
static MODAL_STACK: OnceLock<Mutex<Vec<ActiveModal>>> = OnceLock::new();
static MODAL_COUNTER: AtomicU64 = AtomicU64::new(1);

fn providers() -> &'static Mutex<Vec<Box<dyn ContextMenuProvider>>> {
    PROVIDERS.get_or_init(|| Mutex::new(Vec::new()))
}

fn modal_stack() -> &'static Mutex<Vec<ActiveModal>> {
    MODAL_STACK.get_or_init(|| Mutex::new(Vec::new()))
}

/// Registers a context menu provider.
pub fn register_context_menu_provider(provider: Box<dyn ContextMenuProvider>) {
    let mut guard = providers().lock().unwrap_or_else(|e| e.into_inner());
    guard.push(provider);
    pv_log!(
        LogCategory::ContextMenu,
        LogLevel::Debug,
        "pv-core/ui",
        "registered context menu provider total={}",
        guard.len()
    );
}

/// Collects all items for the given menu target from registered providers.
pub fn collect_context_menu_items(target: &ContextMenuTarget) -> Vec<ContextMenuItem> {
    let guard = providers().lock().unwrap_or_else(|e| e.into_inner());
    let mut out = Vec::new();
    for p in guard.iter() {
        out.extend(p.menu_items(target));
    }
    let ids: Vec<&str> = out.iter().map(|i| i.id).collect();
    pv_log!(
        LogCategory::ContextMenu,
        LogLevel::Trace,
        "pv-core/ui",
        "collected context menu items kind={:?} id={:?} secondary={:?} providers={} count={} ids={ids:?}",
        target.kind,
        target.id,
        target.secondary_id,
        guard.len(),
        out.len()
    );
    out
}

/// Opens a custom modal dialog on top of the UI stack.
pub fn open_modal(
    def: ModalDef,
    on_result: Option<Arc<dyn Fn(ModalResult) + Send + Sync>>,
) {
    let mut guard = modal_stack().lock().unwrap_or_else(|e| e.into_inner());
    // If an existing modal with the same ID exists, replace it
    let replaced = if let Some(pos) = guard.iter().position(|m| m.def.id == def.id) {
        guard.remove(pos);
        true
    } else {
        false
    };
    let modal_id = def.id.clone();
    let modal_title = def.title.clone();
    let actions_len = def.actions.len();
    let tabs_len = def.tabs.len();
    let depth_after = guard.len() + 1;
    pv_log!(
        LogCategory::Modal,
        LogLevel::Debug,
        "pv-core/ui",
        "open_modal id={} title_len={} content_len={} actions={} tabs={} checkbox={} has_callback={} replaced={replaced} stack_depth={depth_after}",
        def.id,
        def.title.len(),
        def.content.len(),
        def.actions.len(),
        def.tabs.len(),
        def.checkbox_label.is_some(),
        on_result.is_some()
    );
    guard.push(ActiveModal { def, on_result });
    drop(guard);
    notify_modal_changed(&format!(
        "open id={modal_id} title={modal_title:?} actions={actions_len} tabs={tabs_len} replaced={replaced} depth={depth_after}"
    ));
}

type ModalChangeHook = fn(&str);

fn modal_change_hook() -> &'static Mutex<Option<ModalChangeHook>> {
    static HOOK: OnceLock<Mutex<Option<ModalChangeHook>>> = OnceLock::new();
    HOOK.get_or_init(|| Mutex::new(None))
}

/// Registers a host callback invoked whenever a modal is opened or dismissed
/// so callers (`show_message_box`, `show_confirm_dialog`, plugin `open_modal`)
/// trigger an immediate UI redraw even without calling `notify_redraw()` themselves.
pub fn set_modal_change_hook(cb: ModalChangeHook) {
    let mut guard = modal_change_hook().lock().unwrap_or_else(|e| e.into_inner());
    *guard = Some(cb);
}

pub type UrlOpenerHook = fn(&str) -> bool;

fn url_opener_hook() -> &'static Mutex<Option<UrlOpenerHook>> {
    static HOOK: OnceLock<Mutex<Option<UrlOpenerHook>>> = OnceLock::new();
    HOOK.get_or_init(|| Mutex::new(None))
}

pub fn set_url_opener(cb: UrlOpenerHook) {
    let mut guard = url_opener_hook().lock().unwrap_or_else(|e| e.into_inner());
    *guard = Some(cb);
}

pub fn open_external_url(url: &str) -> bool {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return false;
    }
    let cb = *url_opener_hook().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(f) = cb {
        return f(trimmed);
    }
    false
}

fn notify_modal_changed(reason: &str) {
    let cb = *modal_change_hook().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(f) = cb {
        f(reason);
    }
}

/// Shows a standard alert / message box.
pub fn show_message_box(title: &str, message: &str) {
    let id = format!("alert_{}", MODAL_COUNTER.fetch_add(1, Ordering::Relaxed));
    open_modal(
        ModalDef {
            id,
            title: title.to_string(),
            content: message.to_string(),
            actions: vec![ModalAction {
                id: "ok".to_string(),
                label: "OK".to_string(),
                variant: ModalActionVariant::Primary,
            }],
            checkbox_label: None,
            tabs: Vec::new(),
        },
        None,
    );
}

/// Shows a confirmation dialog with Confirm and Cancel buttons.
pub fn show_confirm_dialog(
    title: &str,
    message: &str,
    confirm_label: &str,
    cancel_label: &str,
    variant: ModalActionVariant,
    on_confirm: Arc<dyn Fn() + Send + Sync>,
) {
    let id = format!("confirm_{}", MODAL_COUNTER.fetch_add(1, Ordering::Relaxed));
    open_modal(
        ModalDef {
            id,
            title: title.to_string(),
            content: message.to_string(),
            actions: vec![
                ModalAction {
                    id: "cancel".to_string(),
                    label: cancel_label.to_string(),
                    variant: ModalActionVariant::Secondary,
                },
                ModalAction {
                    id: "confirm".to_string(),
                    label: confirm_label.to_string(),
                    variant,
                },
            ],
            checkbox_label: None,
            tabs: Vec::new(),
        },
        Some(Arc::new(move |res| {
            if res.action_id.as_deref() == Some("confirm") {
                on_confirm();
            }
        })),
    );
}

/// Closes the modal with the specified ID.
pub fn close_modal(id: &str) -> bool {
    let mut guard = modal_stack().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(pos) = guard.iter().position(|m| m.def.id == id) {
        let removed = guard.remove(pos);
        let removed_id = removed.def.id.clone();
        let depth_after = guard.len();
        pv_log!(
            LogCategory::Modal,
            LogLevel::Debug,
            "pv-core/ui",
            "close_modal id={} depth_after={} has_callback={}",
            removed.def.id,
            depth_after,
            removed.on_result.is_some()
        );
        drop(guard);
        notify_modal_changed(&format!("close id={removed_id} depth={depth_after}"));
        if let Some(cb) = removed.on_result {
            cb(ModalResult {
                modal_id: removed.def.id,
                action_id: None,
                checkbox_checked: false,
            });
        }
        true
    } else {
        pv_log!(
            LogCategory::Modal,
            LogLevel::Trace,
            "pv-core/ui",
            "close_modal id={id} not_found stack_depth={}",
            guard.len()
        );
        false
    }
}

/// Closes the top-most modal, reporting `action_id` (or None if cancelled).
pub fn dismiss_top_modal(action_id: Option<String>, checkbox_checked: bool) -> bool {
    let mut guard = modal_stack().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(top) = guard.pop() {
        let top_id = top.def.id.clone();
        let depth_after = guard.len();
        pv_log!(
            LogCategory::Modal,
            LogLevel::Debug,
            "pv-core/ui",
            "dismiss_top_modal id={} action={:?} checkbox_checked={} depth_after={depth_after}",
            top.def.id,
            action_id,
            checkbox_checked
        );
        drop(guard);
        notify_modal_changed(&format!(
            "dismiss id={top_id} action={action_id:?} checkbox={checkbox_checked} depth={depth_after}"
        ));
        if let Some(cb) = top.on_result {
            cb(ModalResult {
                modal_id: top.def.id,
                action_id,
                checkbox_checked,
            });
        }
        true
    } else {
        pv_log!(
            LogCategory::Modal,
            LogLevel::Trace,
            "pv-core/ui",
            "dismiss_top_modal action={action_id:?} ignored: stack empty"
        );
        false
    }
}

/// Copies the provided text to the system clipboard.
#[cfg(target_os = "windows")]
pub fn copy_to_clipboard(text: &str) -> bool {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(hwnd: *mut c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(u_format: u32, h_mem: *mut c_void) -> *mut c_void;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> *mut c_void;
        fn GlobalLock(h_mem: *mut c_void) -> *mut c_void;
        fn GlobalUnlock(h_mem: *mut c_void) -> i32;
    }
    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 0x0002;

    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = wide.len() * 2;
    let ok = unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            false
        } else {
            EmptyClipboard();
            let h_mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
            let mut wrote = false;
            if !h_mem.is_null() {
                let dest = GlobalLock(h_mem);
                if !dest.is_null() {
                    std::ptr::copy_nonoverlapping(
                        wide.as_ptr() as *const u8,
                        dest as *mut u8,
                        bytes,
                    );
                    GlobalUnlock(h_mem);
                    SetClipboardData(CF_UNICODETEXT, h_mem);
                    wrote = true;
                }
            }
            CloseClipboard();
            wrote
        }
    };
    pv_log!(
        LogCategory::Core,
        LogLevel::Debug,
        "pv-core/ui",
        "copy_to_clipboard chars={} bytes={} ok={ok}",
        text.chars().count(),
        bytes
    );
    ok
}

#[cfg(not(target_os = "windows"))]
pub fn copy_to_clipboard(_text: &str) -> bool {
    pv_log!(
        LogCategory::Core,
        LogLevel::Trace,
        "pv-core/ui",
        "copy_to_clipboard unsupported on this platform chars={}",
        _text.chars().count()
    );
    false
}

/// Returns a clone of the currently active top modal, if any.
pub fn get_top_modal() -> Option<ModalDef> {
    let guard = modal_stack().lock().unwrap_or_else(|e| e.into_inner());
    guard.last().map(|m| m.def.clone())
}

/// Checks whether any modal is currently open.
pub fn has_active_modal() -> bool {
    let guard = modal_stack().lock().unwrap_or_else(|e| e.into_inner());
    !guard.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    struct TestProvider;
    impl ContextMenuProvider for TestProvider {
        fn menu_items(&self, target: &ContextMenuTarget) -> Vec<ContextMenuItem> {
            if target.kind == ContextMenuKind::Message {
                vec![ContextMenuItem {
                    id: "test_msg_item",
                    label: "Test Msg Item".to_string(),
                    danger: false,
                    on_click: Arc::new(|_| {}),
                }]
            } else {
                vec![]
            }
        }
    }

    #[test]
    fn context_menu_provider_collects_matching_items() {
        register_context_menu_provider(Box::new(TestProvider));
        let items = collect_context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::Message,
            id: Some(12345),
            secondary_id: None,
        });
        assert!(items.iter().any(|i| i.id == "test_msg_item"));

        let user_items = collect_context_menu_items(&ContextMenuTarget {
            kind: ContextMenuKind::User,
            id: Some(99999),
            secondary_id: None,
        });
        assert!(!user_items.iter().any(|i| i.id == "test_msg_item"));
    }

    #[test]
    fn modal_dialog_open_and_dismiss() {
        let confirmed = Arc::new(AtomicBool::new(false));
        let conf_clone = confirmed.clone();
        show_confirm_dialog(
            "Confirm Action",
            "Are you sure you want to test this?",
            "Yes",
            "Cancel",
            ModalActionVariant::Critical,
            Arc::new(move || {
                conf_clone.store(true, Ordering::SeqCst);
            }),
        );

        assert!(has_active_modal());
        let top = get_top_modal().expect("top modal exists");
        assert_eq!(top.title, "Confirm Action");

        // Dismiss with confirm
        let dismissed = dismiss_top_modal(Some("confirm".to_string()), false);
        assert!(dismissed);
        assert!(confirmed.load(Ordering::SeqCst));
    }
}
