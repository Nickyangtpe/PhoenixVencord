//! Mana theme overlay management and UI observer hooks.
//!
//! Pre-parses configured base themes, accent overrides, inline CSS variables,
//! and `.theme.css` files into an immutable snapshot, then safely applies or
//! restores color slots inside `ManaThemeColors` from `observe_mana_set_global`
//! and `observe_mana_theme_sync`.

use crate::{
    abi_log, build, host_state, looks_like_user_ptr, memory_range_accessible, GetModuleHandleW,
    MANA_SET_HITS, MANA_SYNC_HITS, NET_ACTIVE_MODE, OVERLAY_RENDER_HITS,
};
use pv_core::{parse_css_color_vars, parse_hex_rgba, pv_log, Config, LogCategory, LogLevel};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

const MANA_THEME_SIZE: usize = 0xc0;
const MANA_COLORS_SIZE: usize = 0xbc0;
const MANA_COLORS_REF_OFFSET: usize = 0x10;
const MANA_BASE_THEME_OFFSET: usize = 0xb8;
const ARC_THEME_COLORS_DATA_OFFSET: usize = 0x70;
const ARC_COLORS_DATA_OFFSET: usize = 0x10;

const ACCENT_TOKENS: &[&str] = &[
    "text-brand",
    "icon-brand",
    "control-brand-foreground-new",
    "brand-background-hover",
    "brand-border-active",
];

static THEME_DIRTY: AtomicBool = AtomicBool::new(false);
static THEME_OVERLAY: Mutex<Option<ThemeOverlay>> = Mutex::new(None);
static THEME_TABLES: Mutex<Vec<ThemeTableState>> = Mutex::new(Vec::new());

#[derive(Clone, Default)]
struct ThemeOverlay {
    base_theme: Option<u8>,
    palette: BTreeMap<String, u32>,
}

struct ThemeTableState {
    addr: usize,
    /// Slot offsets we have written, mapped to the original 4 bytes so a theme
    /// edit or config clear restores only the slots we touched.
    saved: BTreeMap<u32, [u8; 4]>,
}

pub(crate) fn mark_theme_dirty() {
    THEME_DIRTY.store(true, Ordering::Release);
}

pub(crate) fn refresh_theme_overlay_from_host() {
    let cfg = host_state()
        .lock()
        .map(|g| g.config.clone())
        .unwrap_or_default();
    let overlay = build_theme_overlay(&cfg);
    if let Ok(mut guard) = THEME_OVERLAY.lock() {
        *guard = Some(overlay);
    }
}

fn build_theme_overlay(cfg: &Config) -> ThemeOverlay {
    let mut overlay = ThemeOverlay::default();
    if let Some(ref bt) = cfg.theme.base_theme {
        overlay.base_theme = match bt.to_ascii_lowercase().as_str() {
            "light" => Some(0),
            "dark" => Some(1),
            "darker" => Some(2),
            "midnight" | "amoled" => Some(3),
            _ => None,
        };
    }
    if let Some(ref hex) = cfg.theme.accent_hex {
        if let Some(rgba) = parse_hex_rgba(hex) {
            for tok in ACCENT_TOKENS {
                overlay.palette.insert((*tok).to_string(), rgba);
            }
        }
    }
    for (tok, hex) in &cfg.theme.colors {
        if let Some(rgba) = parse_hex_rgba(hex) {
            overlay.palette.insert(tok.clone(), rgba);
        }
    }
    if let Some(ref css) = cfg.theme.css {
        for (tok, rgba) in parse_css_color_vars(css) {
            overlay.palette.insert(tok, rgba);
        }
    }
    // Read and parse `.theme.css` here (on config load / UI save), never inside a
    // hot hook. Hooks apply an immutable, pre-parsed snapshot.
    if let Some(ref css_path) = cfg.theme.css_file {
        if let Ok(css_text) = std::fs::read_to_string(css_path) {
            for (tok, rgba) in parse_css_color_vars(&css_text) {
                overlay.palette.insert(tok, rgba);
            }
        }
    }
    overlay
}

fn current_theme_overlay() -> ThemeOverlay {
    if let Ok(guard) = THEME_OVERLAY.lock() {
        if let Some(overlay) = guard.as_ref() {
            return overlay.clone();
        }
    }
    if let Ok(host) = host_state().try_lock() {
        let overlay = build_theme_overlay(&host.config);
        if let Ok(mut guard) = THEME_OVERLAY.lock() {
            *guard = Some(overlay.clone());
        }
        return overlay;
    }
    ThemeOverlay::default()
}

/// Decodes `ManaTheme.colors_ref`: a `(tag, pointer)` pair where tag 0 points
/// directly at `ManaThemeColors`, tag 1 is an `Arc` whose data sits at +0x70,
/// and tag 2 is an `Arc` whose data sits at +0x10.
fn decode_colors_table_ptr(tag: u64, ptr: usize) -> Option<usize> {
    if ptr == 0 || ptr % 8 != 0 {
        return None;
    }
    let offset = match tag {
        0 => 0usize,
        1 => ARC_THEME_COLORS_DATA_OFFSET,
        2 => ARC_COLORS_DATA_OFFSET,
        _ => return None,
    };
    let at = ptr.checked_add(offset)?;
    if at % 4 != 0 {
        return None;
    }
    Some(at)
}

unsafe fn colors_table_for_theme(theme_ptr: usize) -> Option<(usize, usize, u64)> {
    if theme_ptr % 8 != 0 || !memory_range_accessible(theme_ptr, MANA_THEME_SIZE, false) {
        return None;
    }
    let colors_ref = theme_ptr + MANA_COLORS_REF_OFFSET;
    let tag = std::ptr::read(colors_ref as *const u64);
    let ptr = std::ptr::read((colors_ref + 8) as *const usize);
    let table_at = decode_colors_table_ptr(tag, ptr)?;
    if !memory_range_accessible(table_at, MANA_COLORS_SIZE, false) {
        return None;
    }
    Some((table_at, ptr, tag))
}

unsafe fn ensure_table_state(addr: usize, arc_ptr: usize, tag: u64) {
    let Ok(mut tables) = THEME_TABLES.lock() else {
        return;
    };
    if tables.iter().any(|t| t.addr == addr) || tables.len() >= 8 {
        return;
    }
    if !memory_range_accessible(addr, MANA_COLORS_SIZE, true) {
        return;
    }
    // Keep one strong reference for Arc-backed tables so the address cannot be
    // recycled while we hold slot snapshots. Bounded to 8 tables per process.
    // Validate the Arc strong/weak counters before touching them; if they look
    // wrong, skip this table entirely instead of writing through a bad pointer.
    if matches!(tag, 1 | 2) {
        if arc_ptr % 8 != 0
            || !memory_range_accessible(arc_ptr, 16, true)
            || !memory_range_accessible(arc_ptr, 16, false)
        {
            return;
        }
        let strong = std::ptr::read(arc_ptr as *const usize);
        let weak = std::ptr::read((arc_ptr + 8) as *const usize);
        if strong == 0 || strong > (1usize << 48) || weak == 0 || weak > (1usize << 48) {
            return;
        }
        let counter = &*(arc_ptr as *const AtomicU64);
        counter.fetch_add(1, Ordering::Relaxed);
    } else if tag != 0 {
        return;
    }
    tables.push(ThemeTableState {
        addr,
        saved: BTreeMap::new(),
    });
}

unsafe fn apply_palette(
    palette: &BTreeMap<String, u32>,
    table_at: usize,
    arc_ptr: usize,
    tag: u64,
) -> (usize, usize) {
    let base = GetModuleHandleW(std::ptr::null()) as usize;
    if base == 0 {
        return (0, 0);
    }
    let get_mut: extern "C" fn(usize, *const u8, usize) -> *mut u32 =
        std::mem::transmute(base + build::current().rva_mana_theme_get_mut);
    ensure_table_state(table_at, arc_ptr, tag);
    let Ok(mut tables) = THEME_TABLES.lock() else {
        return (0, 0);
    };
    let mut hits = 0usize;
    let mut painted = 0usize;
    // Resolve token offsets on the current table only. `get_mut` is called for
    // lookup; we never write through the returned pointer without re-checking
    // that the slot lies inside the validated 0xbc0-byte table.
    let mut desired: BTreeMap<u32, [u8; 4]> = BTreeMap::new();
    for (tok, rgba) in palette {
        if tok.is_empty() || tok.len() > 256 {
            continue;
        }
        let slot = get_mut(table_at, tok.as_ptr(), tok.len());
        if slot.is_null() {
            continue;
        }
        let Some(offset) = (slot as usize).checked_sub(table_at) else {
            continue;
        };
        if offset % 4 != 0 || offset + 4 > MANA_COLORS_SIZE {
            continue;
        }
        desired.insert(offset as u32, rgba.to_le_bytes());
        hits += 1;
    }
    for table in tables.iter_mut() {
        let is_current = table.addr == table_at;
        if !memory_range_accessible(table.addr, MANA_COLORS_SIZE, false) {
            continue;
        }
        if is_current {
            // Restore slots that are no longer overridden.
            let stale: Vec<u32> = table
                .saved
                .keys()
                .copied()
                .filter(|off| !desired.contains_key(off))
                .collect();
            for off in stale {
                let Some(orig) = table.saved.get(&off).copied() else {
                    continue;
                };
                let at = table.addr + off as usize;
                if memory_range_accessible(at, 4, true) {
                    let cur = std::slice::from_raw_parts(at as *const u8, 4);
                    if cur != orig {
                        std::ptr::copy_nonoverlapping(orig.as_ptr(), at as *mut u8, 4);
                        painted += 1;
                    }
                    table.saved.remove(&off);
                }
            }
            for (off, bytes) in &desired {
                let at = table.addr + *off as usize;
                if !memory_range_accessible(at, 4, true) {
                    continue;
                }
                if !table.saved.contains_key(off) {
                    let cur = std::slice::from_raw_parts(at as *const u8, 4);
                    let mut orig = [0u8; 4];
                    orig.copy_from_slice(cur);
                    table.saved.insert(*off, orig);
                }
                let cur = std::slice::from_raw_parts(at as *const u8, 4);
                if cur != bytes.as_slice() {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), at as *mut u8, 4);
                    painted += 1;
                }
            }
        } else {
            // A previous table (e.g. after a base-theme swap): restore any
            // slots we had overridden so stale colors don't linger.
            let stale: Vec<u32> = table.saved.keys().copied().collect();
            for off in stale {
                let Some(orig) = table.saved.get(&off).copied() else {
                    continue;
                };
                let at = table.addr + off as usize;
                if memory_range_accessible(at, 4, true) {
                    std::ptr::copy_nonoverlapping(orig.as_ptr(), at as *mut u8, 4);
                    painted += 1;
                }
                table.saved.remove(&off);
            }
        }
    }
    (hits, painted)
}

fn apply_theme_to_ptr(theme_ptr: usize) -> String {
    let mut applied = String::new();
    if theme_ptr % 8 != 0 || !memory_range_accessible(theme_ptr, MANA_THEME_SIZE, false) {
        return applied;
    }
    let overlay = current_theme_overlay();
    if let Some(code) = overlay.base_theme {
        let slot = theme_ptr + MANA_BASE_THEME_OFFSET;
        if memory_range_accessible(slot, 1, true) {
            unsafe { *(slot as *mut u8) = code };
            applied.push_str(" [base_theme-applied]");
        }
    }
    if let Some((table_at, arc_ptr, tag)) = unsafe { colors_table_for_theme(theme_ptr) } {
        let (hits, painted) =
            unsafe { apply_palette(&overlay.palette, table_at, arc_ptr, tag) };
        if hits > 0 {
            applied.push_str(&format!(" [colors={hits} tables_painted={painted}]"));
        } else if overlay.palette.is_empty() && painted > 0 {
            applied.push_str(&format!(" [theme-restored tables={painted}]"));
        }
    }
    applied
}

pub(crate) extern "C" fn observe_mana_set_global(
    cx: usize,
    theme_ptr: usize,
    _r8: usize,
    _r9: usize,
) {
    let n = MANA_SET_HITS.fetch_add(1, Ordering::Relaxed);
    if !looks_like_user_ptr(theme_ptr) {
        return;
    }
    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    let applied = if active {
        THEME_DIRTY.store(false, Ordering::Release);
        apply_theme_to_ptr(theme_ptr)
    } else {
        String::new()
    };
    if n < 10 {
        let mut base_theme = 0u8;
        let mut grad_tag = 0u8;
        let mut colors_arc = 0usize;
        if theme_ptr % 8 == 0 && memory_range_accessible(theme_ptr, MANA_THEME_SIZE, false) {
            unsafe {
                base_theme = *(theme_ptr.wrapping_add(0xb8) as *const u8);
                grad_tag = *(theme_ptr.wrapping_add(0xa0) as *const u8);
                colors_arc = *(theme_ptr.wrapping_add(0x10 + 8) as *const usize);
            }
        }
        abi_log(format!(
            "[ui] mana_set_global #{n}: cx={cx:#x} theme={theme_ptr:#x} base_theme={base_theme} grad_tag={grad_tag} colors_arc={colors_arc:#x}{applied}"
        ));
        pv_log!(
            LogCategory::Theme,
            LogLevel::Debug,
            "pv-loader/theme",
            "mana_set_global #{n} cx={cx:#x} theme={theme_ptr:#x} base_theme={base_theme} grad_tag={grad_tag}{applied}"
        );
    }
}

pub(crate) extern "C" fn observe_mana_theme_sync(
    cx: usize,
    _r2: usize,
    _r3: usize,
    _r4: usize,
) {
    let n = MANA_SYNC_HITS.fetch_add(1, Ordering::Relaxed);
    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    let mut applied = String::new();
    if active && THEME_DIRTY.swap(false, Ordering::AcqRel) && looks_like_user_ptr(cx) {
        let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
        if base != 0 {
            let get_global: extern "C" fn(usize) -> usize =
                unsafe { std::mem::transmute(base + build::current().rva_mana_get_global) };
            let theme_ptr = get_global(cx);
            if looks_like_user_ptr(theme_ptr) {
                applied = apply_theme_to_ptr(theme_ptr);
            }
        }
    }
    if n < 10 || !applied.is_empty() {
        abi_log(format!("[ui] mana_theme_sync #{n}: cx={cx:#x}{applied}"));
        pv_log!(
            LogCategory::Theme,
            LogLevel::Debug,
            "pv-loader/theme",
            "mana_theme_sync #{n} cx={cx:#x}{applied}"
        );
    }
}

pub(crate) extern "C" fn observe_overlay_render(
    sret: usize,
    cx: usize,
    r8: usize,
    r9: usize,
) {
    let n = OVERLAY_RENDER_HITS.fetch_add(1, Ordering::Relaxed);
    if n < 5 {
        abi_log(format!(
            "[ui] overlay_render #{n}: sret={sret:#x} cx={cx:#x} r8={r8:#x} r9={r9:#x}"
        ));
    }
    pv_log!(
        LogCategory::Ui,
        LogLevel::Trace,
        "pv-loader/ui",
        "overlay_render #{n} sret={sret:#x} cx={cx:#x} r8={r8:#x} r9={r9:#x}"
    );
}
