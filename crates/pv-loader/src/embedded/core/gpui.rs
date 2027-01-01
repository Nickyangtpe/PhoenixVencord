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
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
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

#[repr(C, align(16))]
struct ImgSlot([u8; 0x580]);

/// Matches GPUI `ImageSource` (32 bytes at `Img + 0x4f8` on 2.0.102170):
/// - tag `0`: `Resource::Uri(SharedUri)` (`SharedString` at `+8`)
/// - tag `1`: `Resource::Path(Arc<Path>)` (fat ptr `(arc_inner_ptr, len)` at `+8`)
/// - tag `2`: `Resource::Embedded(SharedString)` (`SharedString` at `+8`)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageSource {
    pub tag: u64,
    pub s: SharedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImagePathSource {
    pub tag: u64,
    pub ptr: *const u8,
    pub len: usize,
    pub pad: u64,
}

/// Interns a path string inside a leaked `ArcInner<str>` (`strong = 1 << 60`,
/// `weak = 1`) matching Rust/MSVC `Arc<Path>` layout (`sub_14971F060` / `sub_14BA538C0`).
///
/// Strictly bounded to `MAX_INTERNED_PATHS` entries so transient paths (e.g.
/// video frames) can never cause an unbounded allocation leak.
fn intern_arc_path(path: &str) -> (*const u8, usize) {
    const MAX_INTERNED_PATHS: usize = 4096;
    static CACHE: OnceLock<Mutex<HashMap<String, usize>>> = OnceLock::new();
    static WARNED_CAP: AtomicBool = AtomicBool::new(false);
    let map = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut guard) = map.lock() {
        if let Some(&ptr) = guard.get(path) {
            return (ptr as *const u8, path.len());
        }
        if guard.len() >= MAX_INTERNED_PATHS {
            if !WARNED_CAP.swap(true, Ordering::AcqRel) {
                crate::abi_log(format!(
                    "[img] intern_arc_path cap ({MAX_INTERNED_PATHS}) reached; refusing unbounded leak for {path}"
                ));
            }
            return (std::ptr::null(), 0);
        }
        let bytes = path.as_bytes();
        let total = (16 + bytes.len() + 7) & !7;
        let layout = std::alloc::Layout::from_size_align(total, 8)
            .expect("valid Arc<Path> layout");
        let ptr = unsafe { std::alloc::alloc_zeroed(layout) };
        if !ptr.is_null() {
            unsafe {
                (ptr as *mut usize).write(1usize << 60);
                (ptr.add(8) as *mut usize).write(1);
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.add(16), bytes.len());
            }
            guard.insert(path.to_owned(), ptr as usize);
            return (ptr as *const u8, bytes.len());
        }
    }
    (std::ptr::null(), 0)
}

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
    pub render_effects_mut: Option<OneRet>,
    pub backdrop_blur_into_any: Option<Two>,
    pub element_group: OneRet,
    pub element_text: Two,
    pub svg_new: Two,
    pub svg_path: SvgPathFn,
    pub svg_into_any: Two,
    pub svg_size: usize,
    pub svg_style_box: usize,
    pub img_new: Option<Two>,
    pub img_into_any: Option<Two>,
    pub img_style_offset: usize,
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
            render_effects_mut: (prof.rva_render_effects_mut != 0)
                .then(|| std::mem::transmute(base + prof.rva_render_effects_mut)),
            backdrop_blur_into_any: (prof.rva_backdrop_blur_into_any != 0)
                .then(|| std::mem::transmute(base + prof.rva_backdrop_blur_into_any)),
            element_group: std::mem::transmute(base + prof.rva_element_group),
            element_text: std::mem::transmute(base + prof.rva_element_text),
            svg_new: std::mem::transmute(base + prof.rva_svg_new),
            svg_path: std::mem::transmute(base + prof.rva_svg_path),
            svg_into_any: std::mem::transmute(base + prof.rva_svg_into_any),
            svg_size: prof.svg_size,
            svg_style_box: prof.svg_style_box,
            img_new: (prof.rva_img_new != 0)
                .then(|| std::mem::transmute(base + prof.rva_img_new)),
            img_into_any: (prof.rva_img_into_any != 0)
                .then(|| std::mem::transmute(base + prof.rva_img_into_any)),
            img_style_offset: prof.img_style_offset,
            switch_new: std::mem::transmute(base + prof.rva_switch_new),
            switch_label: std::mem::transmute(base + prof.rva_switch_label),
            switch_desc: std::mem::transmute(base + prof.rva_switch_desc),
            switch_into_any: std::mem::transmute(base + prof.rva_switch_into_div),
            app_notify: std::mem::transmute(base + prof.rva_app_notify),
        }
    }

    unsafe fn apply_backdrop_blur(&self, _style_ptr: usize, _st: &Style) {
        // NOTE: `rva_render_effects_mut` (`0x0ae9_2b60`, `sub_14AE92B60`) belongs to
        // `leyline::ElStyle`, NOT to `gpui::StyleRefinement*`. Keep disabled;
        // native GPU backdrop blur is now applied via `wrap_backdrop_blur` using
        // `mana_gpui::components::render_effects::BackdropBlurred::into_any`
        // (`sub_14B112430` on `2.0.102170`).
        let _ = self.render_effects_mut;
    }

    /// Wraps an `AnyElement` in Discord Phoenix's native GPU `BackdropBlurred`
    /// element (`mana_gpui::components::render_effects::BackdropBlurred::into_any`).
    /// Returns `child` unchanged if the build lacks a verified RVA or `blur_px <= 0`.
    pub unsafe fn wrap_backdrop_blur(
        &self,
        child: AnySlot,
        blur_px: f32,
        radius: f32,
    ) -> AnySlot {
        let Some(blur_fn) = self.backdrop_blur_into_any else {
            return child;
        };
        if !(blur_px.is_finite() && blur_px > 0.0) {
            return child;
        }
        let r = if radius.is_finite() && radius > 0.0 {
            radius
        } else {
            0.0
        };
        #[repr(C, align(16))]
        struct BackdropBlurredInput {
            child: AnySlot,
            radii: [f32; 4],
            blur_radius: f32,
            scale_x: f32,
            scale_y: f32,
            pad: u32,
        }
        let input = BackdropBlurredInput {
            child,
            radii: [r, r, r, r],
            blur_radius: blur_px,
            scale_x: 1.0,
            scale_y: 1.0,
            pad: 0,
        };
        let mut out = AnySlot::zeroed();
        blur_fn((&raw mut out) as usize, (&raw const input) as usize);
        static LOGGED_BLUR: AtomicBool = AtomicBool::new(false);
        if !LOGGED_BLUR.swap(true, Ordering::AcqRel) {
            crate::abi_log(format!(
                "[glass] native BackdropBlurred wrapped blur_px={blur_px:.1} r={r:.1} out_w0={:#x} out_w2={:#x}",
                out.0[0], out.0[2]
            ));
        }
        out
    }

    #[inline]
    unsafe fn maybe_wrap_backdrop_blur(&self, out: AnySlot, _st: Option<&Style>) -> AnySlot {
        // Auto-wrapping nested containers in `BackdropBlurred` during video
        // playback stalls the UI/GPU thread and makes controls unresponsive.
        // Keep `wrap_backdrop_blur` available for explicit opt-in use only.
        out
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
                self.apply_backdrop_blur(style_ptr, st);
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
        self.maybe_wrap_backdrop_blur(out, st)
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
                self.apply_backdrop_blur(style_ptr, st);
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
        self.maybe_wrap_backdrop_blur(out, st)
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
            self.apply_backdrop_blur(style_ptr, st);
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
        self.maybe_wrap_backdrop_blur(out, Some(st))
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

    /// Build a native GPUI `Img` element from a URI/embedded `SharedString`
    /// (`tag = 0` for `Resource::Uri`, `tag = 2` for `Resource::Embedded`).
    pub unsafe fn img_from_uri(
        &self,
        uri: SharedString,
        st: Option<&Style>,
        tag: u64,
    ) -> Option<AnySlot> {
        let (img_new, img_into_any) = (self.img_new?, self.img_into_any?);
        let mut slot = Box::new(ImgSlot([0u8; 0x580]));
        let slot_ptr = (&raw mut slot.0) as usize;
        let src = ImageSource { tag, s: uri };
        img_new(slot_ptr, (&raw const src) as usize);
        if let Some(st) = st {
            if self.img_style_offset != 0 && self.img_style_offset + 8 <= 0x568 {
                let style_ptr = *((slot_ptr + self.img_style_offset) as *const usize);
                let wrote = if style_ptr >= 0x10000 {
                    style::write(style_ptr as *mut u8, st)
                } else {
                    false
                };
                static LOGGED_IMG: AtomicBool = AtomicBool::new(false);
                if !LOGGED_IMG.swap(true, Ordering::AcqRel) {
                    crate::abi_log(format!(
                        "[img] img_from_uri tag={tag} off={:#x} style_ptr={style_ptr:#x} wrote={wrote} w538={} d540={}",
                        self.img_style_offset,
                        *((slot_ptr + 0x538) as *const u16),
                        *((slot_ptr + 0x540) as *const u32),
                    ));
                }
            }
        }
        let mut out = AnySlot::zeroed();
        img_into_any((&raw mut out) as usize, slot_ptr);
        Some(out)
    }

    /// Build a native GPUI `Img` element from a local filesystem path using
    /// `ImageSource::Resource(Resource::Path(Arc<Path>))` (tag `1`) and
    /// `object_fit` (`0 = Fill`, `1 = Contain`, `2 = Cover`).
    pub unsafe fn img_from_path(
        &self,
        path: &str,
        st: Option<&Style>,
        object_fit: u8,
    ) -> Option<AnySlot> {
        let (img_new, img_into_any) = (self.img_new?, self.img_into_any?);
        let (ptr, len) = intern_arc_path(path);
        if ptr.is_null() || len == 0 {
            return None;
        }
        let mut slot = Box::new(ImgSlot([0u8; 0x580]));
        let slot_ptr = (&raw mut slot.0) as usize;
        let src = ImagePathSource {
            tag: 1,
            ptr,
            len,
            pad: 0,
        };
        img_new(slot_ptr, (&raw const src) as usize);
        // `Img + 0x538` holds `object_fit: ObjectFit` (default `1 = Contain`).
        *((slot_ptr + 0x538) as *mut u8) = object_fit;
        if let Some(st) = st {
            if self.img_style_offset != 0 && self.img_style_offset + 8 <= 0x568 {
                let style_ptr = *((slot_ptr + self.img_style_offset) as *const usize);
                let wrote = if style_ptr >= 0x10000 {
                    style::write(style_ptr as *mut u8, st)
                } else {
                    false
                };
                static LOGGED_PATH_IMG: AtomicBool = AtomicBool::new(false);
                if !LOGGED_PATH_IMG.swap(true, Ordering::AcqRel) {
                    crate::abi_log(format!(
                        "[img] img_from_path tag=1 len={len} off={:#x} style_ptr={style_ptr:#x} wrote={wrote} w538={} d540={}",
                        self.img_style_offset,
                        *((slot_ptr + 0x538) as *const u16),
                        *((slot_ptr + 0x540) as *const u32),
                    ));
                }
            }
        }
        let mut out = AnySlot::zeroed();
        img_into_any((&raw mut out) as usize, slot_ptr);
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
static WROOT_APP: AtomicUsize = AtomicUsize::new(0);
static WROOT_ENTITY: AtomicUsize = AtomicUsize::new(0);
static CHROME_APP: AtomicUsize = AtomicUsize::new(0);
static CHROME_ENTITY: AtomicUsize = AtomicUsize::new(0);
static SIDEBAR_ENTITY: AtomicUsize = AtomicUsize::new(0);
static NOTIFY_BASE: AtomicUsize = AtomicUsize::new(0);
static ANIM_FRAME_REQUESTED: AtomicBool = AtomicBool::new(false);
static ANIM_FULL_REDRAW_REQUESTED: AtomicBool = AtomicBool::new(false);
static ANIM_PUMP_START: AtomicUsize = AtomicUsize::new(0);
static UI_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static UI_NOTIFY_POSTED: AtomicBool = AtomicBool::new(false);

pub(super) fn clear_ui_notify_posted() {
    UI_NOTIFY_POSTED.store(false, Ordering::Release);
}

fn record_ui_thread_id() {
    if UI_THREAD_ID.load(Ordering::Relaxed) == 0 {
        let tid = unsafe { crate::GetCurrentThreadId() };
        if tid != 0 {
            let _ = UI_THREAD_ID.compare_exchange(0, tid, Ordering::AcqRel, Ordering::Acquire);
        }
    }
}

/// Ensures `App::notify` is only ever called on the GPUI main UI thread.
/// When called from a background thread (e.g. gateway dispatch, video/backdrop worker),
/// coalesces and posts `WM_PV_UI_NOTIFY_REDRAW` to the subclassed HWND instead of
/// racing GPUI's `RefCell` borrows (`discord_invalidation.rs:124`).
fn ensure_ui_thread_for_notify() -> bool {
    let ui_tid = UI_THREAD_ID.load(Ordering::Acquire);
    if ui_tid == 0 {
        return false;
    }
    let cur_tid = unsafe { crate::GetCurrentThreadId() };
    if cur_tid == ui_tid {
        return true;
    }
    let hwnd = super::pages::win32_input::current_hwnd();
    if hwnd != 0
        && UI_NOTIFY_POSTED
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    {
        #[link(name = "user32")]
        extern "system" {
            fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
        }
        let ok = unsafe {
            PostMessageW(
                hwnd,
                super::pages::win32_input::WM_PV_UI_NOTIFY_REDRAW,
                0,
                0,
            )
        };
        if ok == 0 {
            UI_NOTIFY_POSTED.store(false, Ordering::Release);
        }
    }
    false
}
static UI_REDRAW_POSTER: AtomicUsize = AtomicUsize::new(0);
static VIDEO_REDRAW_POSTER: AtomicUsize = AtomicUsize::new(0);

pub fn register_anim_pump_start(f: fn()) {
    ANIM_PUMP_START.store(f as usize, Ordering::Release);
}

/// Registers a thread-safe callback that posts a wakeup message to the main
/// UI thread's HWND so background workers never call `app_notify` cross-thread
/// (which panics GPUI's `RefCell` with `exit_code=0x65`).
pub fn register_ui_redraw_poster(f: fn()) {
    UI_REDRAW_POSTER.store(f as usize, Ordering::Release);
}

/// Registers the poster used for pure video-frame updates. It prefers a direct
/// cached-scene renderer draw and falls back to the normal GPUI force render.
pub fn register_video_frame_redraw_poster(f: fn()) {
    VIDEO_REDRAW_POSTER.store(f as usize, Ordering::Release);
}

/// Safely requests a redraw from a background thread by posting a message to
/// the main UI thread's subclassed HWND. Never calls `app_notify` directly.
pub fn request_redraw_from_worker() {
    let ptr = UI_REDRAW_POSTER.load(Ordering::Acquire);
    if ptr != 0 {
        let f: fn() = unsafe { std::mem::transmute(ptr) };
        f();
    }
}

/// Requests a redraw caused solely by a newly decoded video frame. The UI
/// thread replays the cached GPUI scene when possible instead of rebuilding
/// the whole scene, and falls back to `0x82B7` otherwise.
pub fn request_video_frame_redraw() {
    let ptr = VIDEO_REDRAW_POSTER.load(Ordering::Acquire);
    if ptr != 0 {
        let f: fn() = unsafe { std::mem::transmute(ptr) };
        f();
    } else {
        request_redraw_from_worker();
    }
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

/// True while a custom animation frame (slider, sidebar, modal) is pending.
pub fn anim_frame_pending() -> bool {
    ANIM_FRAME_REQUESTED.load(Ordering::Acquire) || ANIM_FULL_REDRAW_REQUESTED.load(Ordering::Acquire)
}

/// Returns `(needs_frame, needs_full_redraw)` and clears both flags.
pub fn take_anim_frame_request() -> (bool, bool) {
    let full = ANIM_FULL_REDRAW_REQUESTED.swap(false, Ordering::AcqRel);
    let any = ANIM_FRAME_REQUESTED.swap(false, Ordering::AcqRel);
    (any || full, full)
}

pub fn record_redraw_context(base: usize, cx: usize) {
    record_ui_thread_id();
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
pub fn record_wroot_app_entity(_base: usize, _app: usize, _entity_ptr: usize) {
    // Disabled: `window_root_render` (0x0661_bf7f) does not pass a valid `&mut App`
    // in `rdx`; storing it caused 0xC0000005 inside `rva_app_notify` (+0xb9293d4).
}

pub fn record_root_app_entity(base: usize, app: usize, entity: usize) {
    record_ui_thread_id();
    if app != 0 && (entity >> 32) != 0 {
        NOTIFY_BASE.store(base, Ordering::Release);
        ROOT_APP.store(app, Ordering::Release);
        ROOT_ENTITY.store(entity, Ordering::Release);
    }
}

pub fn record_root_redraw_context(base: usize, cx: usize) {
    record_ui_thread_id();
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

pub fn record_chrome_redraw_context(base: usize, cx: usize) {
    record_ui_thread_id();
    let Some(app) = read_word(cx + CX_APP_OFFSET) else {
        return;
    };
    let Some(entity) = read_word(cx + CX_ENTITY_OFFSET) else {
        return;
    };
    if app != 0 && (entity >> 32) != 0 {
        NOTIFY_BASE.store(base, Ordering::Release);
        CHROME_APP.store(app, Ordering::Release);
        CHROME_ENTITY.store(entity, Ordering::Release);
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

/// Returns `true` if `app_ptr` has a readable `App` entity-observer map header
/// at `+0x580` (base pointer) and `+0x588` (bucket mask) before invoking
/// `rva_app_notify`. Prevents 0xC0000005 if a recorded `app` pointer is stale
/// or came from a mismatched struct layout.
fn is_valid_app_notify_target(app: usize) -> bool {
    if app == 0 {
        return false;
    }
    let Some(ctrl_ptr) = read_word(app + 0x580) else {
        return false;
    };
    let Some(mask) = read_word(app + 0x588) else {
        return false;
    };
    // Empty or corrupt control table pointers fail closed.
    if ctrl_ptr < 0x10000 || (ctrl_ptr & 0x7) != 0 {
        return false;
    }
    // Hashbrown bucket masks are `(2^k - 1)` and must be non-zero and reasonable.
    if mask == 0 || (mask & (mask + 1)) != 0 || mask > (1 << 24) {
        return false;
    }
    // Probe the first 16-byte control group readably.
    read_word(ctrl_ptr).is_some()
}

pub fn notify_sidebar_only_redraw() {
    if !ensure_ui_thread_for_notify() {
        return;
    }
    let base = NOTIFY_BASE.load(Ordering::Acquire);
    if base == 0 {
        return;
    }
    let last_app = LAST_APP.load(Ordering::Acquire);
    let root_app = ROOT_APP.load(Ordering::Acquire);
    let sidebar_entity = SIDEBAR_ENTITY.load(Ordering::Acquire);
    let sidebar_app = if is_valid_app_notify_target(root_app) {
        root_app
    } else {
        last_app
    };
    if is_valid_app_notify_target(sidebar_app) && (sidebar_entity >> 32) != 0 {
        let f: AppNotifyFn = unsafe { std::mem::transmute(base + build::current().rva_app_notify) };
        let idx = sidebar_entity as u32;
        let ver = (sidebar_entity >> 32) as u32;
        unsafe { f(sidebar_app, idx, ver) };
    } else {
        notify_redraw();
    }
}

/// Notifies only the `Root` entity (or `last_app` fallback) without dirtying
/// `Sidebar` / `Chrome` entities. Used by the video frame pump so D3D11
/// re-composites the updated atlas texture with minimal main-thread layout work.
/// Returns `true` if a valid target was notified.
pub fn notify_root_only() -> bool {
    if !ensure_ui_thread_for_notify() {
        return false;
    }
    let base = NOTIFY_BASE.load(Ordering::Acquire);
    if base == 0 {
        return false;
    }
    let f: AppNotifyFn = unsafe { std::mem::transmute(base + build::current().rva_app_notify) };
    let root_app = ROOT_APP.load(Ordering::Acquire);
    let root_entity = ROOT_ENTITY.load(Ordering::Acquire);
    if is_valid_app_notify_target(root_app) && (root_entity >> 32) != 0 {
        let idx = root_entity as u32;
        let ver = (root_entity >> 32) as u32;
        unsafe { f(root_app, idx, ver) };
        return true;
    }
    let last_app = LAST_APP.load(Ordering::Acquire);
    let last_entity = LAST_ENTITY.load(Ordering::Acquire);
    if is_valid_app_notify_target(last_app) && (last_entity >> 32) != 0 {
        let idx = last_entity as u32;
        let ver = (last_entity >> 32) as u32;
        unsafe { f(last_app, idx, ver) };
        return true;
    }
    false
}

pub fn notify_redraw() {
    if !ensure_ui_thread_for_notify() {
        return;
    }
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
    let mut skipped_invalid = 0u32;
    if last_app != 0 && !is_valid_app_notify_target(last_app) {
        skipped_invalid += 1;
    }
    if root_app != 0 && !is_valid_app_notify_target(root_app) {
        skipped_invalid += 1;
    }
    let sidebar_app = if is_valid_app_notify_target(root_app) {
        root_app
    } else {
        last_app
    };
    if is_valid_app_notify_target(sidebar_app) && (sidebar_entity >> 32) != 0 {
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
    if is_valid_app_notify_target(last_app)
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
    if is_valid_app_notify_target(root_app)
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
    let chrome_app = CHROME_APP.load(Ordering::Acquire);
    let chrome_entity = CHROME_ENTITY.load(Ordering::Acquire);
    if is_valid_app_notify_target(chrome_app)
        && (chrome_entity >> 32) != 0
        && (chrome_app != last_app || chrome_entity != last_entity)
        && (chrome_app != root_app || chrome_entity != root_entity)
        && (chrome_app != sidebar_app || chrome_entity != sidebar_entity)
    {
        let idx = chrome_entity as u32;
        let ver = (chrome_entity >> 32) as u32;
        unsafe { f(chrome_app, idx, ver) };
        notified = true;
    }
    let wroot_app = WROOT_APP.load(Ordering::Acquire);
    let wroot_entity = WROOT_ENTITY.load(Ordering::Acquire);
    if is_valid_app_notify_target(wroot_app)
        && (wroot_entity >> 32) != 0
        && (wroot_app != last_app || wroot_entity != last_entity)
        && (wroot_app != root_app || wroot_entity != root_entity)
        && (wroot_app != sidebar_app || wroot_entity != sidebar_entity)
        && (wroot_app != chrome_app || wroot_entity != chrome_entity)
    {
        let idx = wroot_entity as u32;
        let ver = (wroot_entity >> 32) as u32;
        unsafe { f(wroot_app, idx, ver) };
        notified = true;
    }
    if !notified {
        static SKIP_LOG_COUNT: std::sync::atomic::AtomicU64 =
            std::sync::atomic::AtomicU64::new(0);
        let n = SKIP_LOG_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 3 || n % 300 == 0 {
            crate::abi_log(format!(
                "[gpui] notify_redraw skipped #{n} last_app={last_app:#x} root_app={root_app:#x} chrome_app={chrome_app:#x} invalid={skipped_invalid}"
            ));
        }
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
