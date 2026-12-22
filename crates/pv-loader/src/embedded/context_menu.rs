//! Context menu injection and customization for Discord Phoenix 2.0.101652.
//!
//! Intercepts `RVA_OPEN_CONTEXT_MENU` (`0x0549_781d`), inspects existing menu items,
//! classifies the menu kind (`Message`, `User`, `Channel`, `Guild`, etc.), and appends
//! custom menu items registered via `pv_core::register_context_menu_provider`.

use crate::build::{self, MenuVecArg};
use crate::detour::{apply_patch, encode_abs_jmp_rax, encode_trampoline};
use crate::embedded::gpui::SharedString;
use crate::embedded::memory::is_readable;
use pv_core::{collect_context_menu_items, ContextMenuItem, ContextMenuKind, ContextMenuTarget};
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// Shared offsets inside `MenuItem`.
pub const OFFSET_TAG: usize = 0x00;
pub const OFFSET_CLOSURE_DATA: usize = 0x10;
pub const OFFSET_VTABLE: usize = 0x18;
pub const OFFSET_LABEL: usize = 0xb0;

/// In-memory representation of Rust's standard `Vec<MenuItem>` in Phoenix.
#[repr(C)]
pub struct MenuVec {
    pub cap: usize,
    pub ptr: *mut u8,
    pub len: usize,
}

/// Trampoline box holding the custom menu item click key.
#[repr(C)]
pub struct MenuItemRcBox {
    pub strong: AtomicUsize,
    pub weak: AtomicUsize,
    pub key: u64,
}

type GrowOneFn = unsafe extern "C" fn(*mut MenuVec);
static GROW_ONE: OnceLock<GrowOneFn> = OnceLock::new();
static TRAMPOLINE: OnceLock<usize> = OnceLock::new();
static INSTALLED: AtomicBool = AtomicBool::new(false);

static ACTION_REGISTRY: OnceLock<
    Mutex<HashMap<u64, (Option<&'static str>, ContextMenuItem, ContextMenuTarget)>>,
> = OnceLock::new();
static KEY_COUNTER: AtomicU64 = AtomicU64::new(1);

fn action_registry(
) -> &'static Mutex<HashMap<u64, (Option<&'static str>, ContextMenuItem, ContextMenuTarget)>> {
    ACTION_REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

unsafe extern "C-unwind" fn no_op_drop(_closure_data: *const MenuItemRcBox) {}

unsafe extern "C-unwind" fn on_menu_item_click(
    closure_data: *const MenuItemRcBox,
    _event: usize,
    _window: usize,
    _app: usize,
) {
    let _ = std::panic::catch_unwind(|| {
        if closure_data.is_null() {
            return;
        }
        let key = unsafe { (*closure_data).key };
        let entry = {
            let mut guard = action_registry().lock().unwrap_or_else(|e| e.into_inner());
            guard.remove(&key)
        };
        if let Some((plugin_id, item, target)) = entry {
            let handled = if let Some(pid) = plugin_id {
                crate::host_state()
                    .lock()
                    .map(|mut hs| {
                        crate::plugin_chain().dispatch_context_menu_action(
                            &mut hs,
                            pid,
                            item.id,
                            &target,
                        )
                    })
                    .unwrap_or(false)
            } else {
                false
            };
            if !handled {
                (item.on_click)(target);
            }
        }
    });
}

static MENU_ITEM_VTABLE: OnceLock<[usize; 6]> = OnceLock::new();

fn menu_item_vtable() -> &'static [usize; 6] {
    MENU_ITEM_VTABLE.get_or_init(|| [
        no_op_drop as *const () as usize,
        0x40,
        8,
        on_menu_item_click as *const () as usize,
        on_menu_item_click as *const () as usize,
        on_menu_item_click as *const () as usize,
    ])
}

/// Inspects the label of a `MenuItem` at `offset 0xb0`.
pub unsafe fn read_item_label(item_ptr: *const u8) -> Option<String> {
    let item_size = build::current().menu_item_size;
    if !is_readable(item_ptr as usize, item_size) {
        return None;
    }
    let label_ptr = item_ptr.add(OFFSET_LABEL);
    let form = *(label_ptr as *const u8);
    if form == 0x18 {
        // Static or heap-allocated pointer at +8, len at +16
        let text_ptr = *(label_ptr.add(8) as *const *const u8);
        let len = *(label_ptr.add(16) as *const usize);
        if !text_ptr.is_null() && len > 0 && len < 256 && is_readable(text_ptr as usize, len) {
            let slice = std::slice::from_raw_parts(text_ptr, len);
            return std::str::from_utf8(slice).ok().map(str::to_string);
        }
    } else if (form & 1) == 0 && form <= 23 {
        // Small inline string: length is form / 2, bytes follow form at +1
        let len = (form >> 1) as usize;
        if len > 0 && is_readable(label_ptr.add(1) as usize, len) {
            let slice = std::slice::from_raw_parts(label_ptr.add(1), len);
            return std::str::from_utf8(slice).ok().map(str::to_string);
        }
    }
    None
}

/// Classifies context menu based on item labels present.
pub fn classify_menu(labels: &[String]) -> ContextMenuTarget {
    let mut kind = ContextMenuKind::Unknown("generic".into());
    for l in labels {
        let low = l.to_lowercase();
        if low.contains("message") || low.contains("reply") || low.contains("pin") {
            kind = ContextMenuKind::Message;
            break;
        } else if low.contains("user") || low.contains("profile") || low.contains("mention") {
            kind = ContextMenuKind::User;
            break;
        } else if low.contains("channel") {
            kind = ContextMenuKind::Channel;
            break;
        } else if low.contains("server") || low.contains("guild") {
            kind = ContextMenuKind::Guild;
            break;
        } else if low.contains("link") {
            kind = ContextMenuKind::Attachment;
            break;
        }
    }
    ContextMenuTarget {
        kind,
        id: None,
        secondary_id: None,
    }
}

/// Injects custom items into `vec` using `vec[0]` as template.
pub unsafe fn inject_custom_items(vec: &mut MenuVec) {
    let prof = build::current();
    let item_size = prof.menu_item_size;
    let offset_variant = prof.menu_offset_variant;
    if vec.ptr.is_null() || vec.len == 0 {
        return;
    }

    // Collect labels of existing items to identify menu kind
    let mut labels = Vec::with_capacity(vec.len);
    for i in 0..vec.len {
        let item_ptr = vec.ptr.add(i * item_size);
        if let Some(lbl) = read_item_label(item_ptr) {
            labels.push(lbl);
        }
    }

    let target = classify_menu(&labels);
    let mut custom_items: Vec<(Option<&'static str>, ContextMenuItem)> =
        collect_context_menu_items(&target)
            .into_iter()
            .map(|item| (None, item))
            .collect();

    // Also collect context menu items from enabled plugins
    for plugin in crate::plugin_chain().plugins() {
        let meta = plugin.meta();
        let enabled = crate::host_state()
            .lock()
            .map(|h| h.config.is_enabled(meta.id, meta.required))
            .unwrap_or(false);
        if enabled {
            for item in plugin.context_menu_items(&target) {
                custom_items.push((Some(meta.id), item));
            }
        }
    }

    if custom_items.is_empty() {
        return;
    }

    for (plugin_id, item) in custom_items {
        // Ensure capacity
        if vec.len >= vec.cap {
            if let Some(grow_fn) = GROW_ONE.get() {
                grow_fn(vec as *mut MenuVec);
            }
        }
        if vec.len >= vec.cap {
            break;
        }

        // Clone template from item 0
        let dest = vec.ptr.add(vec.len * item_size);
        std::ptr::copy_nonoverlapping(vec.ptr, dest, item_size);

        // Allocate callback box
        let key = KEY_COUNTER.fetch_add(1, Ordering::Relaxed);
        let rc_box = Box::leak(Box::new(MenuItemRcBox {
            strong: AtomicUsize::new(1 << 60),
            weak: AtomicUsize::new(1),
            key,
        }));

        // Set closure data & vtable
        *(dest.add(OFFSET_CLOSURE_DATA) as *mut *const MenuItemRcBox) = rc_box;
        *(dest.add(OFFSET_VTABLE) as *mut *const usize) = menu_item_vtable().as_ptr();

        // Set label
        let label_shared = SharedString::from_owned(item.label.clone());
        *(dest.add(OFFSET_LABEL) as *mut SharedString) = label_shared;

        // Set variant byte (2 = destructive/danger, 0 = default)
        *(dest.add(offset_variant) as *mut u8) = if item.danger { 2 } else { 0 };

        // Save into registry
        action_registry()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(key, (plugin_id, item, target.clone()));

        vec.len += 1;
    }
}

/// The detour hook for `open_context_menu`.
///
/// Windows x64 ABI: `arg5` (`*mut MenuVec`) is located at `[rsp + 0x28]` on entry.
unsafe extern "C" fn open_context_menu_detour(
    rcx: usize,
    rdx: usize,
    r8: usize,
    r9: usize,
) {
    let menu_vec_addr = match build::current().menu_vec_arg {
        MenuVecArg::Arg5Stack => {
            let sp: usize;
            std::arch::asm!("mov {}, rsp", out(reg) sp);
            let arg5_ptr = (sp + 0x28) as *const usize;
            if is_readable(arg5_ptr as usize, 8) {
                *arg5_ptr
            } else {
                0
            }
        }
        MenuVecArg::Arg2Rdx => rdx,
    };
    if menu_vec_addr != 0 && is_readable(menu_vec_addr, std::mem::size_of::<MenuVec>()) {
        let vec = &mut *(menu_vec_addr as *mut MenuVec);
        inject_custom_items(vec);
    }

    if let Some(&tramp_addr) = TRAMPOLINE.get() {
        let orig_fn: unsafe extern "C" fn(usize, usize, usize, usize) =
            std::mem::transmute(tramp_addr);
        orig_fn(rcx, rdx, r8, r9);
    }
}

#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(
        lp_address: *mut c_void,
        dw_size: usize,
        fl_allocation_type: u32,
        fl_protect: u32,
    ) -> *mut c_void;
}

const MEM_COMMIT: u32 = 0x0000_1000;
const MEM_RESERVE: u32 = 0x0000_2000;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;

/// Installs the context menu hook on Phoenix 2.0.101652.
pub fn install(base: usize) -> Result<(), String> {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }

    let prof = build::current();
    let expected = &prof.open_context_menu_prologue;
    let target = match crate::sigscan::resolve_hook(
        base,
        prof.rva_open_context_menu,
        expected,
        prof.open_context_menu_sig,
    ) {
        Ok(addr) => {
            crate::hook_registry::record_ok(
                "open_context_menu",
                prof.rva_open_context_menu,
                addr.saturating_sub(base),
            );
            if addr != base + prof.rva_open_context_menu {
                crate::early_log(format!(
                    "context_menu: auto-relocated open_context_menu RVA {:#x} -> {:#x}",
                    prof.rva_open_context_menu,
                    addr.saturating_sub(base)
                ));
            }
            addr
        }
        Err(e) => {
            crate::hook_registry::record_err(
                "open_context_menu",
                prof.rva_open_context_menu,
                &e,
            );
            INSTALLED.store(false, Ordering::Release);
            return Err(format!("open_context_menu: {e}"));
        }
    };
    let grow_target = base + prof.rva_vec_menu_grow_one;

    // Set grow_one helper
    let grow_fn: GrowOneFn = unsafe { std::mem::transmute(grow_target) };
    let _ = GROW_ONE.set(grow_fn);

    // Allocate page for detour & trampoline
    let page = unsafe {
        VirtualAlloc(
            std::ptr::null_mut(),
            4096,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_EXECUTE_READWRITE,
        )
    };
    if page.is_null() {
        INSTALLED.store(false, Ordering::Release);
        return Err("VirtualAlloc failed for context menu detour".into());
    }

    let page_addr = page as usize;
    let trampoline_addr = page_addr + 0x80;

    let trampoline = encode_trampoline(expected, (target + expected.len()) as u64);
    unsafe {
        std::ptr::copy_nonoverlapping(
            trampoline.as_ptr(),
            trampoline_addr as *mut u8,
            trampoline.len(),
        );
    }
    let _ = TRAMPOLINE.set(trampoline_addr);

    // Patch function entry with 12-byte absolute jump to open_context_menu_detour
    let patch = encode_abs_jmp_rax(open_context_menu_detour as *const () as usize as u64);
    apply_patch(target, &patch)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_message_menu_correctly() {
        let labels = vec![
            "Reply".to_string(),
            "Pin Message".to_string(),
            "Copy Message Link".to_string(),
        ];
        let target = classify_menu(&labels);
        assert_eq!(target.kind, ContextMenuKind::Message);
    }

    #[test]
    fn classifies_user_menu_correctly() {
        let labels = vec![
            "Profile".to_string(),
            "Mention".to_string(),
            "Call".to_string(),
        ];
        let target = classify_menu(&labels);
        assert_eq!(target.kind, ContextMenuKind::User);
    }

    #[test]
    fn menu_item_size_and_offsets_match_abi() {
        assert_eq!(build::PROFILE_101652.menu_item_size, 0x218);
        assert_eq!(build::PROFILE_101989.menu_item_size, 0x220);
        assert_eq!(OFFSET_LABEL, 0xb0);
        assert_eq!(build::PROFILE_101652.menu_offset_variant, 0x206);
        assert_eq!(build::PROFILE_101989.menu_offset_variant, 0x20e);
    }
}
