//! Shared GPUI primitive types, element builders, click/switch callbacks,
//! and redraw helpers for Discord Phoenix 2.0.101652.
//!
//! All client RVAs and offsets here are from our observed static analysis
//! in `docs/technical/embedded-gpui-settings-2.0.101652.md` (§3–§6).

use super::memory::read_word;
use super::style::{self, Style};
use crate::build;
use pv_core::{pv_log, LogCategory, LogLevel};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

pub const ANY_ELEMENT_WORDS: usize = 4;

// Div / Interactivity shared constants.
const DIV_CHILDREN_OFFSET: usize = 0x40;
const MAX_SWITCH_ROW_LEN: usize = 0x260;
const ID_LEN: usize = 0x28;
const NO_ID: u8 = 0xff;
const ID_NAME_TAG: u8 = 2;
const EMPTY_VEC_PTR: usize = 8;
const LISTENER_ENTRY_SIZE: usize = 16;
const STRONG_FOREVER: usize = 1 << 60;
const MAX_CALLBACKS: usize = 4096;

// Context layout.
const CX_APP_OFFSET: usize = 0;
const CX_ENTITY_OFFSET: usize = 8;

pub type Two = unsafe extern "C-unwind" fn(usize, usize);
pub type OneRet = unsafe extern "C-unwind" fn(usize) -> usize;
pub type SwitchNewFn = unsafe extern "C-unwind" fn(usize, usize, usize, u8);
pub type SwitchSetFn = unsafe extern "C-unwind" fn(usize, usize, usize);
pub type SvgPathFn = unsafe extern "C-unwind" fn(usize, usize, *const u8, usize);
pub type AppNotifyFn = unsafe extern "C-unwind" fn(usize, u32, u32);
pub type RustAllocFn = unsafe extern "C-unwind" fn(usize, usize) -> usize;

#[repr(C)]
pub struct Location {
    pub file: *const u8,
    pub file_len: usize,
    pub line: u32,
    pub column: u32,
}

unsafe impl Sync for Location {}

static STATIC_FILE: &str = "phoenix_vencord_embedded";

pub static STATIC_LOCATION: Location = Location {
    file: STATIC_FILE.as_ptr(),
    file_len: STATIC_FILE.len(),
    line: 1,
    column: 1,
};

/// Static `SharedString` form (`tag = 0x18`, pointer at `+8`, len at `+16`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedString {
    pub form: [u8; 8],
    pub text: *const u8,
    pub len: usize,
}

impl SharedString {
    pub const fn of(text: &'static str) -> Self {
        Self {
            form: [0x18, 0, 0, 0, 0, 0, 0, 0],
            text: text.as_ptr(),
            len: text.len(),
        }
    }

    /// Interns the text so repeated renders (hover bar / inline edits / settings pages
    /// rebuild text on every frame) do not leak one boxed string per rebuild.
    /// Bounded to `MAX_INTERN_STRINGS` unique strings; when full, reuses a fixed
    /// ring-buffer slot instead of leaking unboundedly.
    pub fn from_owned(text: String) -> Self {
        const MAX_INTERN_STRINGS: usize = 8192;
        const FALLBACK_RING_SLOTS: usize = 64;
        struct InternTable {
            set: HashSet<&'static str>,
            // Pre-allocated slot pointers rotated on overflow so long sessions
            // never leak beyond `MAX_INTERN_STRINGS + FALLBACK_RING_SLOTS`.
            ring: Vec<&'static str>,
            ring_pos: usize,
        }
        static INTERN: OnceLock<Mutex<InternTable>> = OnceLock::new();
        let table = INTERN.get_or_init(|| {
            Mutex::new(InternTable {
                set: HashSet::new(),
                ring: Vec::new(),
                ring_pos: 0,
            })
        });
        if let Ok(mut guard) = table.lock() {
            if let Some(&existing) = guard.set.get(text.as_str()) {
                return Self::of(existing);
            }
            if guard.set.len() < MAX_INTERN_STRINGS {
                let leaked: &'static str = Box::leak(text.into_boxed_str());
                guard.set.insert(leaked);
                return Self::of(leaked);
            }
            // Table full: replace a ring slot's string by returning a truncated/reused
            // &'static str? We cannot safely free a &'static str that GPUI may still
            // hold for the current frame, so cap total unique leaked bytes with a
            // bounded placeholder pool for rare overflow bursts.
            if guard.ring.len() < FALLBACK_RING_SLOTS {
                let leaked: &'static str = Box::leak(text.into_boxed_str());
                guard.ring.push(leaked);
                return Self::of(leaked);
            }
            let idx = guard.ring_pos % guard.ring.len();
            guard.ring_pos = idx + 1;
            return Self::of(guard.ring[idx]);
        }
        Self::of("")
    }
}

#[repr(C, align(16))]
pub struct DivSlot(pub [u8; 0x90]);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct AnySlot(pub [usize; ANY_ELEMENT_WORDS]);

impl AnySlot {
    pub const fn zeroed() -> Self {
        Self([0; ANY_ELEMENT_WORDS])
    }
}

#[repr(C, align(16))]
pub struct SwitchRowBuf(pub [u8; MAX_SWITCH_ROW_LEN]);

#[repr(C, align(16))]
struct SvgSlot([u8; 0x1000]);

/// Verifies that `addr` holds a valid 32-byte `AnyElement` (`[arena, data, vtable, 0]`).
pub fn holds_element(addr: usize) -> bool {
    let Some(w0) = read_word(addr) else {
        return false;
    };
    let Some(w1) = read_word(addr + 8) else {
        return false;
    };
    let Some(w2) = read_word(addr + 16) else {
        return false;
    };
    let Some(w3) = read_word(addr + 24) else {
        return false;
    };
    w0 != 0 && w1 != 0 && w2 != 0 && w3 == 0
}

#[derive(Clone, Copy)]
pub struct Builders {
    pub base: usize,
    pub rust_alloc: RustAllocFn,
    pub div: Two,
    pub div_flex: Two,
    pub div_flex_col: Two,
    pub into_any: Two,
    pub push_child: Two,
    pub element_style: OneRet,
    pub element_group: OneRet,
    pub element_text: Two,
    pub svg_new: Two,
    pub svg_path: SvgPathFn,
    pub svg_into_any: Two,
    pub svg_size: usize,
    pub svg_style_box: usize,
    pub switch_new: SwitchNewFn,
    pub switch_label: SwitchSetFn,
    pub switch_desc: SwitchSetFn,
    pub switch_into_any: Two,
    pub app_notify: AppNotifyFn,
}

impl Builders {
    pub unsafe fn from_base(base: usize) -> Self {
        let prof = build::current();
        Self {
            base,
            rust_alloc: std::mem::transmute(base + prof.rva_rust_alloc),
            div: std::mem::transmute(base + prof.rva_div),
            div_flex: std::mem::transmute(base + prof.rva_div_flex),
            div_flex_col: std::mem::transmute(base + prof.rva_div_flex_col),
            into_any: std::mem::transmute(base + prof.rva_into_any),
            push_child: std::mem::transmute(base + prof.rva_push_child),
            element_style: std::mem::transmute(base + prof.rva_element_style),
            element_group: std::mem::transmute(base + prof.rva_element_group),
            element_text: std::mem::transmute(base + prof.rva_element_text),
            svg_new: std::mem::transmute(base + prof.rva_svg_new),
            svg_path: std::mem::transmute(base + prof.rva_svg_path),
            svg_into_any: std::mem::transmute(base + prof.rva_svg_into_any),
            svg_size: prof.svg_size,
            svg_style_box: prof.svg_style_box,
            switch_new: std::mem::transmute(base + prof.rva_switch_new),
            switch_label: std::mem::transmute(base + prof.rva_switch_label),
            switch_desc: std::mem::transmute(base + prof.rva_switch_desc),
            switch_into_any: std::mem::transmute(base + prof.rva_switch_into_div),
            app_notify: std::mem::transmute(base + prof.rva_app_notify),
        }
    }

    pub unsafe fn text(&self, s: SharedString) -> AnySlot {
        let mut out = AnySlot::zeroed();
        let mut ss = s;
        (self.element_text)((&raw mut out) as usize, (&raw mut ss) as usize);
        out
    }

    pub unsafe fn div_box(
        &self,
        flex_col: Option<bool>,
        st: Option<&Style>,
        click: Option<(u64, &'static str)>,
        mut children: Vec<AnySlot>,
    ) -> AnySlot {
        let mut div = DivSlot([0u8; 0x90]);
        let div_ptr = (&raw mut div) as usize;
        let loc_ptr = (&raw const STATIC_LOCATION) as usize;
        // `div_flex` (0x0a74_0e90) and `div_flex_col` (0x0a74_1230) take
        // `(sret: *mut Div, src: *const Div)` (size 0x88), NOT `(&Location)`.
        // Also, `style::write` is all-or-nothing and requires DISPLAY (0x277) and
        // DIRECTION (0x278) to be unset (0xff) before writing. Apply `style::write`
        // first, and only call `div_flex`/`div_flex_col` if `st` did not already
        // set `flex`.
        (self.div)(div_ptr, loc_ptr);
        let style_sets_flex = st.is_some_and(|s| s.flex.is_some());
        if let Some(st) = st {
            let style_ptr = (self.element_style)(div_ptr);
            if style_ptr != 0 {
                let ok = style::write(style_ptr as *mut u8, st);
                if !ok {
                    static LOGGED_FAIL: std::sync::atomic::AtomicBool =
                        std::sync::atomic::AtomicBool::new(false);
                    if !LOGGED_FAIL.swap(true, Ordering::AcqRel) {
                        crate::abi_log("[emb] style::write returned false (tag mismatch)".into());
                    }
                }
            }
        }
        if !style_sets_flex {
            if let Some(is_col) = flex_col {
                let mut next = DivSlot([0u8; 0x90]);
                let next_ptr = (&raw mut next) as usize;
                if is_col {
                    (self.div_flex_col)(next_ptr, div_ptr);
                } else {
                    (self.div_flex)(next_ptr, div_ptr);
                }
                std::ptr::copy_nonoverlapping(next.0.as_ptr(), div.0.as_mut_ptr(), 0x88);
            }
        }
        if let Some((key, elem_id)) = click {
            let group_ptr = (self.element_group)(div_ptr);
            if group_ptr != 0 {
                let _ = attach_click(self.rust_alloc, group_ptr, key, elem_id);
            }
        }
        for child in &mut children {
            (self.push_child)(div_ptr + DIV_CHILDREN_OFFSET, (&raw mut *child) as usize);
        }
        let mut out = AnySlot::zeroed();
        (self.into_any)((&raw mut out) as usize, div_ptr);
        out
    }

    /// Same as `div_box`, plus marks `Interactivity::blocks_hits = true` (`occlude`)
    /// so pointer hits inside this container do not pass through to siblings behind it.
    pub unsafe fn div_box_occlude(
        &self,
        flex_col: Option<bool>,
        st: Option<&Style>,
        click: Option<(u64, &'static str)>,
        children: Vec<AnySlot>,
    ) -> AnySlot {
        let mut div = DivSlot([0u8; 0x90]);
        let div_ptr = (&raw mut div) as usize;
        let loc_ptr = (&raw const STATIC_LOCATION) as usize;
        (self.div)(div_ptr, loc_ptr);
        let style_sets_flex = st.is_some_and(|s| s.flex.is_some());
        if let Some(st) = st {
            let style_ptr = (self.element_style)(div_ptr);
            if style_ptr != 0 {
                let _ = style::write(style_ptr as *mut u8, st);
            }
        }
        if !style_sets_flex {
            if let Some(is_col) = flex_col {
                let mut next = DivSlot([0u8; 0x90]);
                let next_ptr = (&raw mut next) as usize;
                if is_col {
                    (self.div_flex_col)(next_ptr, div_ptr);
                } else {
                    (self.div_flex)(next_ptr, div_ptr);
                }
                std::ptr::copy_nonoverlapping(next.0.as_ptr(), div.0.as_mut_ptr(), 0x88);
            }
        }
        let group_ptr = (self.element_group)(div_ptr);
        if group_ptr != 0 {
            let prof = build::current();
            std::ptr::write((group_ptr + prof.interactivity_blocks_hits) as *mut u8, 1);
            if let Some((key, elem_id)) = click {
                let _ = attach_click(self.rust_alloc, group_ptr, key, elem_id);
            }
        }
        let mut children = children;
        for child in &mut children {
            (self.push_child)(div_ptr + DIV_CHILDREN_OFFSET, (&raw mut *child) as usize);
        }
        let mut out = AnySlot::zeroed();
        (self.into_any)((&raw mut out) as usize, div_ptr);
        out
    }

    /// Build a scrollable column `Div` with an attached GPUI `ElementId` so
    /// scroll state is preserved across redraws without registering a click handler.
    pub unsafe fn div_scroll_box(
        &self,
        elem_id: &'static str,
        st: &Style,
        mut children: Vec<AnySlot>,
    ) -> AnySlot {
        let mut div = DivSlot([0u8; 0x90]);
        let div_ptr = (&raw mut div) as usize;
        let loc_ptr = (&raw const STATIC_LOCATION) as usize;
        (self.div)(div_ptr, loc_ptr);
        let style_ptr = (self.element_style)(div_ptr);
        if style_ptr != 0 {
            let ok = style::write(style_ptr as *mut u8, st);
            if !ok {
                static LOGGED_FAIL: std::sync::atomic::AtomicBool =
                    std::sync::atomic::AtomicBool::new(false);
                if !LOGGED_FAIL.swap(true, Ordering::AcqRel) {
                    crate::abi_log("[emb] div_scroll_box style::write returned false".into());
                }
            }
        }
        let group_ptr = (self.element_group)(div_ptr);
        if group_ptr != 0 {
            let _ = attach_element_id(group_ptr, elem_id);
        }
        for child in &mut children {
            (self.push_child)(div_ptr + DIV_CHILDREN_OFFSET, (&raw mut *child) as usize);
        }
        let mut out = AnySlot::zeroed();
        (self.into_any)((&raw mut out) as usize, div_ptr);
        out
    }

    pub unsafe fn switch_row(
        &self,
        id: &'static str,
        label: &'static str,
        desc: Option<&'static str>,
        on: bool,
        key: u64,
    ) -> AnySlot {
        let prof = build::current();
        let mut row = SwitchRowBuf([0u8; MAX_SWITCH_ROW_LEN]);
        let mut labelled = SwitchRowBuf([0u8; MAX_SWITCH_ROW_LEN]);
        let row_ptr = (&raw mut row) as usize;
        let lab_ptr = (&raw mut labelled) as usize;

        (self.switch_new)(row_ptr, id.as_ptr() as usize, id.len(), on as u8);

        let mut lbl = SharedString::of(label);
        (self.switch_label)(lab_ptr, row_ptr, (&raw mut lbl) as usize);
        std::ptr::copy_nonoverlapping(
            labelled.0.as_ptr(),
            row.0.as_mut_ptr(),
            prof.switch_labelled_len,
        );

        if let Some(desc_str) = desc {
            let mut d = SharedString::of(desc_str);
            (self.switch_desc)(lab_ptr, row_ptr, (&raw mut d) as usize);
            std::ptr::copy_nonoverlapping(
                labelled.0.as_ptr(),
                row.0.as_mut_ptr(),
                prof.switch_labelled_len,
            );
        }

        // Write static RcBox + vtable at row + switch_on_change_offset.
        let rc_ptr = callback_rc_ptr(key);
        let vt_ptr = switch_vtable() as *const ListenerVtable as usize;
        std::ptr::write_unaligned(
            (row_ptr + prof.switch_on_change_offset) as *mut usize,
            rc_ptr,
        );
        std::ptr::write_unaligned(
            (row_ptr + prof.switch_on_change_offset + 8) as *mut usize,
            vt_ptr,
        );

        // `switch_into_div` returns a `0x88`-byte `Div`, NOT a `0x20`-byte `AnyElement`.
        let mut div = DivSlot([0u8; 0x90]);
        let div_ptr = (&raw mut div) as usize;
        (self.switch_into_any)(div_ptr, row_ptr);
        let mut out = AnySlot::zeroed();
        (self.into_any)((&raw mut out) as usize, div_ptr);
        out
    }

    /// Build a compact standalone toggle switch (no label/description), matching
    /// upstream Vencord's `AddonCard` header where the title sits on the left and
    /// `[Settings/Info] [Toggle]` sit on the right.
    pub unsafe fn switch_only(&self, id: &str, on: bool, key: u64) -> AnySlot {
        let prof = build::current();
        let mut row = SwitchRowBuf([0u8; MAX_SWITCH_ROW_LEN]);
        let row_ptr = (&raw mut row) as usize;
        (self.switch_new)(row_ptr, id.as_ptr() as usize, id.len(), on as u8);

        let rc_ptr = callback_rc_ptr(key);
        let vt_ptr = switch_vtable() as *const ListenerVtable as usize;
        std::ptr::write_unaligned(
            (row_ptr + prof.switch_on_change_offset) as *mut usize,
            rc_ptr,
        );
        std::ptr::write_unaligned(
            (row_ptr + prof.switch_on_change_offset + 8) as *mut usize,
            vt_ptr,
        );

        let mut div = DivSlot([0u8; 0x90]);
        let div_ptr = (&raw mut div) as usize;
        (self.switch_into_any)(div_ptr, row_ptr);
        let mut out = AnySlot::zeroed();
        (self.into_any)((&raw mut out) as usize, div_ptr);
        out
    }

    /// Build a Discord bundled vector `Svg` icon (e.g. `"icons/CircleInformation.svg"`
    /// or `"icons/Settings.svg"`), sized `size x size` pixels and tinted `color`.
    pub unsafe fn icon(&self, path: &'static str, size: f32, color: style::Hsla) -> Option<AnySlot> {
        if self.svg_size > 0x1000 || self.svg_style_box + 8 > self.svg_size {
            return None;
        }
        let loc_ptr = (&raw const STATIC_LOCATION) as usize;
        let mut first = Box::new(SvgSlot([0u8; 0x1000]));
        let mut second = Box::new(SvgSlot([0u8; 0x1000]));
        let first_ptr = (&raw mut first.0) as usize;
        let second_ptr = (&raw mut second.0) as usize;
        (self.svg_new)(first_ptr, loc_ptr);
        (self.svg_path)(second_ptr, first_ptr, path.as_ptr(), path.len());
        let boxed = *((second_ptr + self.svg_style_box) as *const usize);
        if boxed < 0x10000 {
            return None;
        }
        let st = Style {
            width: Some(style::Length::Px(size)),
            height: Some(style::Length::Px(size)),
            shrink: Some(0.0),
            text_color: Some(color),
            ..Style::default()
        };
        style::write(boxed as *mut u8, &st);
        let mut out = AnySlot::zeroed();
        (self.svg_into_any)((&raw mut out) as usize, second_ptr);
        Some(out)
    }
}

#[repr(C)]
struct RcBox {
    strong: usize,
    weak: usize,
    key: u64,
}

#[repr(C)]
struct ListenerVtable {
    drop: usize,
    size: usize,
    align: usize,
    call_once: usize,
    call_mut: usize,
    call: usize,
}

static CLICK_HANDLER: OnceLock<fn(u64)> = OnceLock::new();
static SWITCH_HANDLER: OnceLock<fn(u64, bool)> = OnceLock::new();
static CALLBACK_BOXES: Mutex<Option<HashMap<u64, usize>>> = Mutex::new(None);
static ELEMENT_ID_CACHE: Mutex<Option<HashMap<(u64, &'static str), &'static str>>> = Mutex::new(None);

/// Returns a stable, unique `&'static str` ElementId for `(key, prefix)` so two
/// controls with different callback keys (or a `switch_only` sharing a plugin name)
/// never collide inside GPUI's element ID map.
fn unique_click_element_id(key: u64, prefix: &'static str) -> &'static str {
    let mut guard = ELEMENT_ID_CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    if let Some(&cached) = map.get(&(key, prefix)) {
        return cached;
    }
    if map.len() >= MAX_CALLBACKS {
        return prefix;
    }
    let leaked: &'static str = Box::leak(format!("pv_{key}_{prefix}").into_boxed_str());
    map.insert((key, prefix), leaked);
    leaked
}

pub fn register_handlers(on_click: fn(u64), on_switch: fn(u64, bool)) {
    let _ = CLICK_HANDLER.set(on_click);
    let _ = SWITCH_HANDLER.set(on_switch);
}

fn callback_rc_ptr(key: u64) -> usize {
    let mut guard = CALLBACK_BOXES.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    if let Some(&ptr) = map.get(&key) {
        return ptr;
    }
    if map.len() >= MAX_CALLBACKS {
        // Fallback to key 0 box if table is full; never allocate unboundedly.
        if let Some(&ptr) = map.get(&0) {
            return ptr;
        }
    }
    let boxed = Box::leak(Box::new(RcBox {
        strong: STRONG_FOREVER,
        weak: 1,
        key,
    }));
    let ptr = (boxed as *mut RcBox) as usize;
    map.insert(key, ptr);
    ptr
}

/// Returns the raw `(event, window, app)` arguments of the currently executing
/// `on_click_trampoline` (if any), cleared when the trampoline returns.
/// Used by sidebar tree-group child rows so clicking them can switch Discord's
/// Settings view to `CARRIER` even when currently on a native Discord page.
pub fn current_click_ctx() -> Option<(usize, usize, usize)> {
    CLICK_CTX.with(|c| c.get())
}

thread_local! {
    static CLICK_CTX: std::cell::Cell<Option<(usize, usize, usize)>> = const { std::cell::Cell::new(None) };
}

unsafe extern "C-unwind" fn on_click_trampoline(
    data: *const u64,
    event: usize,
    window: usize,
    app: usize,
) {
    let _ = std::panic::catch_unwind(|| {
        if data.is_null() {
            return;
        }
        let key = *data;
        pv_log!(
            LogCategory::Ui,
            LogLevel::Trace,
            "pv-loader/gpui",
            "click trampoline key={key}"
        );
        if let Some(handler) = CLICK_HANDLER.get() {
            CLICK_CTX.with(|c| {
                let prev = c.replace(Some((event, window, app)));
                handler(key);
                c.set(prev);
            });
        } else {
            pv_log!(
                LogCategory::Ui,
                LogLevel::Warn,
                "pv-loader/gpui",
                "click trampoline key={key} has no registered handler"
            );
        }
    });
}

unsafe extern "C-unwind" fn on_switch_trampoline(
    data: *const u64,
    value: usize,
    _window: usize,
    _app: usize,
) {
    let _ = std::panic::catch_unwind(|| {
        if data.is_null() {
            return;
        }
        let key = *data;
        let on = (value & 0xff) != 0;
        pv_log!(
            LogCategory::Ui,
            LogLevel::Trace,
            "pv-loader/gpui",
            "switch trampoline key={key} on={on} raw_value={value:#x}"
        );
        if let Some(handler) = SWITCH_HANDLER.get() {
            handler(key, on);
        } else {
            pv_log!(
                LogCategory::Ui,
                LogLevel::Warn,
                "pv-loader/gpui",
                "switch trampoline key={key} has no registered handler"
            );
        }
    });
}

static CLICK_VTABLE: OnceLock<ListenerVtable> = OnceLock::new();
static SWITCH_VTABLE: OnceLock<ListenerVtable> = OnceLock::new();

fn click_vtable() -> &'static ListenerVtable {
    CLICK_VTABLE.get_or_init(|| {
        let f = on_click_trampoline as *const () as usize;
        ListenerVtable {
            drop: 0,
            size: 8,
            align: 8,
            call_once: f,
            call_mut: f,
            call: f,
        }
    })
}

fn switch_vtable() -> &'static ListenerVtable {
    SWITCH_VTABLE.get_or_init(|| {
        let f = on_switch_trampoline as *const () as usize;
        ListenerVtable {
            drop: 0,
            size: 8,
            align: 8,
            call_once: f,
            call_mut: f,
            call: f,
        }
    })
}

unsafe fn attach_element_id(interactivity: usize, elem_id: &'static str) -> bool {
    let prof = build::current();
    let id_addr = interactivity + prof.interactivity_element_id;
    let Some(first_id_word) = read_word(id_addr) else {
        return false;
    };
    if (first_id_word & 0xff) as u8 != NO_ID {
        return false;
    }
    std::ptr::write_bytes(id_addr as *mut u8, 0, ID_LEN);
    std::ptr::write(id_addr as *mut u8, ID_NAME_TAG);
    std::ptr::write_unaligned((id_addr + 8) as *mut SharedString, SharedString::of(elem_id));
    true
}

unsafe fn attach_click(
    rust_alloc: RustAllocFn,
    interactivity: usize,
    key: u64,
    elem_id: &'static str,
) -> bool {
    let prof = build::current();
    let id_addr = interactivity + prof.interactivity_element_id;
    let vec_addr = interactivity + prof.interactivity_click_listeners;

    // Only attach when element_id is None (first byte 0xff) and listeners Vec is empty [0, 8, 0].
    let Some(first_id_word) = read_word(id_addr) else {
        return false;
    };
    if (first_id_word & 0xff) as u8 != NO_ID {
        return false;
    }
    let Some(cap) = read_word(vec_addr) else {
        return false;
    };
    let Some(ptr) = read_word(vec_addr + 8) else {
        return false;
    };
    let Some(len) = read_word(vec_addr + 16) else {
        return false;
    };
    if cap != 0 || ptr != EMPTY_VEC_PTR || len != 0 {
        return false;
    }

    let entry_buf = rust_alloc(LISTENER_ENTRY_SIZE, 8);
    if entry_buf == 0 {
        return false;
    }
    let rc_ptr = callback_rc_ptr(key);
    let vt_ptr = click_vtable() as *const ListenerVtable as usize;
    std::ptr::write_unaligned(entry_buf as *mut usize, rc_ptr);
    std::ptr::write_unaligned((entry_buf + 8) as *mut usize, vt_ptr);

    std::ptr::write_bytes(id_addr as *mut u8, 0, ID_LEN);
    std::ptr::write(id_addr as *mut u8, ID_NAME_TAG);
    let unique_id = unique_click_element_id(key, elem_id);
    std::ptr::write_unaligned((id_addr + 8) as *mut SharedString, SharedString::of(unique_id));

    std::ptr::write_unaligned(vec_addr as *mut usize, 1);
    std::ptr::write_unaligned((vec_addr + 8) as *mut usize, entry_buf);
    std::ptr::write_unaligned((vec_addr + 16) as *mut usize, 1);
    true
}

// Redraw tracking from `Context` (`cx`).
static LAST_APP: AtomicUsize = AtomicUsize::new(0);
static LAST_ENTITY: AtomicUsize = AtomicUsize::new(0);
static ROOT_APP: AtomicUsize = AtomicUsize::new(0);
static ROOT_ENTITY: AtomicUsize = AtomicUsize::new(0);
static SIDEBAR_ENTITY: AtomicUsize = AtomicUsize::new(0);
static NOTIFY_BASE: AtomicUsize = AtomicUsize::new(0);
static ANIM_FRAME_REQUESTED: AtomicBool = AtomicBool::new(false);
static ANIM_FULL_REDRAW_REQUESTED: AtomicBool = AtomicBool::new(false);
static ANIM_PUMP_START: AtomicUsize = AtomicUsize::new(0);

pub fn register_anim_pump_start(f: fn()) {
    ANIM_PUMP_START.store(f as usize, Ordering::Release);
}

/// Schedules a full redraw on the next frame via the main UI thread's `WM_TIMER`
/// pump (outside GPUI's `render` pass), enabling smooth 60 FPS animations.
pub fn request_anim_frame() {
    ANIM_FULL_REDRAW_REQUESTED.store(true, Ordering::Release);
    ANIM_FRAME_REQUESTED.store(true, Ordering::Release);
    let ptr = ANIM_PUMP_START.load(Ordering::Acquire);
    if ptr != 0 {
        let f: fn() = unsafe { std::mem::transmute(ptr) };
        f();
    }
}

/// Schedules a sidebar-only redraw on the next frame so sidebar collapse/expand
/// animations do not rebuild the entire Settings page every tick.
pub fn request_sidebar_anim_frame() {
    ANIM_FRAME_REQUESTED.store(true, Ordering::Release);
    let ptr = ANIM_PUMP_START.load(Ordering::Acquire);
    if ptr != 0 {
        let f: fn() = unsafe { std::mem::transmute(ptr) };
        f();
    }
}

/// Returns `(needs_frame, needs_full_redraw)` and clears both flags.
pub fn take_anim_frame_request() -> (bool, bool) {
    let full = ANIM_FULL_REDRAW_REQUESTED.swap(false, Ordering::AcqRel);
    let any = ANIM_FRAME_REQUESTED.swap(false, Ordering::AcqRel);
    (any || full, full)
}

pub fn record_redraw_context(base: usize, cx: usize) {
    let Some(app) = read_word(cx + CX_APP_OFFSET) else {
        return;
    };
    let Some(entity) = read_word(cx + CX_ENTITY_OFFSET) else {
        return;
    };
    if app != 0 && (entity >> 32) != 0 {
        NOTIFY_BASE.store(base, Ordering::Release);
        LAST_APP.store(app, Ordering::Release);
        LAST_ENTITY.store(entity, Ordering::Release);
    }
}

/// Records the top-level `Root` render context separately so that Settings
/// (`DeveloperPage`) redraws never overwrite the `Root` entity used to refresh
/// global modal overlays immediately on click.
pub fn record_root_app_entity(base: usize, app: usize, entity: usize) {
    if app != 0 && (entity >> 32) != 0 {
        NOTIFY_BASE.store(base, Ordering::Release);
        ROOT_APP.store(app, Ordering::Release);
        ROOT_ENTITY.store(entity, Ordering::Release);
    }
}

pub fn record_root_redraw_context(base: usize, cx: usize) {
    let Some(app) = read_word(cx + CX_APP_OFFSET) else {
        return;
    };
    let Some(entity) = read_word(cx + CX_ENTITY_OFFSET) else {
        return;
    };
    if app != 0 && (entity >> 32) != 0 {
        NOTIFY_BASE.store(base, Ordering::Release);
        ROOT_APP.store(app, Ordering::Release);
        ROOT_ENTITY.store(entity, Ordering::Release);
    }
}

/// Records the Settings sidebar view entity (`WeakEntity` `EntityId` from
/// `donor.captures + CAP_WEAK_OFFSET`) so `notify_redraw()` marks the sidebar
/// view itself dirty during highlight/rail/accordion animations.
/// Returns `true` when the sidebar entity changed (e.g. Settings was reopened).
pub fn record_sidebar_entity(base: usize, entity: usize) -> bool {
    if (entity >> 32) != 0 {
        NOTIFY_BASE.store(base, Ordering::Release);
        let prev = SIDEBAR_ENTITY.swap(entity, Ordering::AcqRel);
        if prev != entity {
            crate::abi_log(format!(
                "[emb] sidebar entity recorded: entity={entity:#x} (idx={} ver={})",
                entity as u32,
                (entity >> 32) as u32
            ));
            return prev != 0;
        }
    }
    false
}

pub fn has_redraw_context() -> bool {
    let base = NOTIFY_BASE.load(Ordering::Acquire);
    let has_last = LAST_APP.load(Ordering::Acquire) != 0 && (LAST_ENTITY.load(Ordering::Acquire) >> 32) != 0;
    let has_root = ROOT_APP.load(Ordering::Acquire) != 0 && (ROOT_ENTITY.load(Ordering::Acquire) >> 32) != 0;
    let has_sidebar = (LAST_APP.load(Ordering::Acquire) != 0 || ROOT_APP.load(Ordering::Acquire) != 0)
        && (SIDEBAR_ENTITY.load(Ordering::Acquire) >> 32) != 0;
    base != 0 && (has_last || has_root || has_sidebar)
}

pub fn notify_sidebar_only_redraw() {
    let base = NOTIFY_BASE.load(Ordering::Acquire);
    if base == 0 {
        return;
    }
    let last_app = LAST_APP.load(Ordering::Acquire);
    let root_app = ROOT_APP.load(Ordering::Acquire);
    let sidebar_entity = SIDEBAR_ENTITY.load(Ordering::Acquire);
    let sidebar_app = if root_app != 0 { root_app } else { last_app };
    if sidebar_app != 0 && (sidebar_entity >> 32) != 0 {
        let f: AppNotifyFn = unsafe { std::mem::transmute(base + build::current().rva_app_notify) };
        let idx = sidebar_entity as u32;
        let ver = (sidebar_entity >> 32) as u32;
        unsafe { f(sidebar_app, idx, ver) };
    } else {
        notify_redraw();
    }
}

pub fn notify_redraw() {
    let base = NOTIFY_BASE.load(Ordering::Acquire);
    if base == 0 {
        pv_log!(
            LogCategory::Ui,
            LogLevel::Trace,
            "pv-loader/gpui",
            "notify_redraw skipped (no base)"
        );
        return;
    }
    let last_app = LAST_APP.load(Ordering::Acquire);
    let last_entity = LAST_ENTITY.load(Ordering::Acquire);
    let root_app = ROOT_APP.load(Ordering::Acquire);
    let root_entity = ROOT_ENTITY.load(Ordering::Acquire);
    let sidebar_entity = SIDEBAR_ENTITY.load(Ordering::Acquire);
    let f: AppNotifyFn = unsafe { std::mem::transmute(base + build::current().rva_app_notify) };
    let mut notified = false;
    let sidebar_app = if root_app != 0 { root_app } else { last_app };
    if sidebar_app != 0 && (sidebar_entity >> 32) != 0 {
        let idx = sidebar_entity as u32;
        let ver = (sidebar_entity >> 32) as u32;
        pv_log!(
            LogCategory::Ui,
            LogLevel::Trace,
            "pv-loader/gpui",
            "notify_redraw sidebar app={sidebar_app:#x} entity_idx={idx} entity_ver={ver}"
        );
        unsafe { f(sidebar_app, idx, ver) };
        notified = true;
    }
    if last_app != 0
        && (last_entity >> 32) != 0
        && (last_app != sidebar_app || last_entity != sidebar_entity)
    {
        let idx = last_entity as u32;
        let ver = (last_entity >> 32) as u32;
        pv_log!(
            LogCategory::Ui,
            LogLevel::Trace,
            "pv-loader/gpui",
            "notify_redraw last app={last_app:#x} entity_idx={idx} entity_ver={ver}"
        );
        unsafe { f(last_app, idx, ver) };
        notified = true;
    }
    if root_app != 0
        && (root_entity >> 32) != 0
        && (root_app != last_app || root_entity != last_entity)
        && (root_app != sidebar_app || root_entity != sidebar_entity)
    {
        let idx = root_entity as u32;
        let ver = (root_entity >> 32) as u32;
        pv_log!(
            LogCategory::Ui,
            LogLevel::Trace,
            "pv-loader/gpui",
            "notify_redraw root app={root_app:#x} entity_idx={idx} entity_ver={ver}"
        );
        unsafe { f(root_app, idx, ver) };
        notified = true;
    }
    if !notified {
        pv_log!(
            LogCategory::Ui,
            LogLevel::Trace,
            "pv-loader/gpui",
            "notify_redraw skipped (no redraw context)"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_string_static_layout_matches_gpui() {
        let s = SharedString::of("Vencord");
        assert_eq!(s.form[0], 0x18);
        assert_eq!(s.len, 7);
    }

    #[test]
    fn holds_element_validates_any_element_words() {
        let valid: [usize; 4] = [0x1000, 0x2000, 0x3000, 0];
        assert!(holds_element(valid.as_ptr() as usize));
        let invalid_tail: [usize; 4] = [0x1000, 0x2000, 0x3000, 1];
        assert!(!holds_element(invalid_tail.as_ptr() as usize));
        let invalid_zero: [usize; 4] = [0, 0x2000, 0x3000, 0];
        assert!(!holds_element(invalid_zero.as_ptr() as usize));
    }

    #[test]
    fn unique_click_element_id_avoids_collisions_and_reuses() {
        let a1 = unique_click_element_id(300, "NoTrack");
        let a2 = unique_click_element_id(300, "NoTrack");
        let b = unique_click_element_id(301, "NoTrack");
        assert_eq!(a1, a2);
        assert_ne!(a1, b);
        assert_ne!(a1, "NoTrack");
    }

    #[test]
    fn callback_rc_ptr_reuses_per_key_with_forever_strong_count() {
        let p1 = callback_rc_ptr(100);
        let p2 = callback_rc_ptr(100);
        assert_eq!(p1, p2);
        let rc = unsafe { &*(p1 as *const RcBox) };
        assert_eq!(rc.strong, STRONG_FOREVER);
        assert_eq!(rc.weak, 1);
        assert_eq!(rc.key, 100);
    }
}
