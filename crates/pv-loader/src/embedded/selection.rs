//! Selection state machine and row wrapper vtables for embedded GPUI settings.
//!
//! Upstream Vencord (`../Vencord/src/plugins/_core/settings.tsx`, GPL-3.0-or-later)
//! defines the 7 settings entries (`Vencord`, `Plugins`, `Themes`, `Updater`,
//! `Cloud`, `Backup & Restore`, `Patch Helper`).
//!
//! On Phoenix 2.0.101652, client page `17` (`0x11`, Developer) is an empty case
//! in `settings_section` (`sub_140128BB8`), so we use `CARRIER = 17` and replace
//! its rendered element when one of our 7 pages is selected.

use super::memory::read_word;
use pv_core::{pv_log, LogCategory, LogLevel};
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::sync::OnceLock;

/// Carrier page on Phoenix 2.0.101652 (`0x11` = Developer, observed empty case).
pub const CARRIER: u8 = 17;
/// Client page count upper bound for donor validation.
pub const CLIENT_PAGES: u8 = 30;
/// Expected size of boxed row captures.
pub const CAPTURES_SIZE: usize = 0x60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum VencordPage {
    Vencord = 1,
    Plugins = 2,
    Themes = 3,
    Updater = 4,
    Cloud = 5,
    Backup = 6,
    PatchHelper = 7,
    Mcp = 8,
    Logging = 9,
    ThemeStudio = 11,
    ThemeQuickCss = 12,
}

impl VencordPage {
    /// Preferred display ordering for Vencord Settings pages.
    pub const ALL: [VencordPage; 11] = [
        VencordPage::Vencord,
        VencordPage::Plugins,
        VencordPage::Mcp,
        VencordPage::Logging,
        VencordPage::Themes,
        VencordPage::ThemeStudio,
        VencordPage::ThemeQuickCss,
        VencordPage::Updater,
        VencordPage::Cloud,
        VencordPage::Backup,
        VencordPage::PatchHelper,
    ];

    pub const fn number(self) -> u8 {
        self as u8
    }

    pub const fn of_number(n: u8) -> Option<VencordPage> {
        match n {
            1 => Some(VencordPage::Vencord),
            2 => Some(VencordPage::Plugins),
            3 => Some(VencordPage::Themes),
            4 => Some(VencordPage::Updater),
            5 => Some(VencordPage::Cloud),
            6 => Some(VencordPage::Backup),
            7 => Some(VencordPage::PatchHelper),
            8 => Some(VencordPage::Mcp),
            9 => Some(VencordPage::Logging),
            11 => Some(VencordPage::ThemeStudio),
            12 => Some(VencordPage::ThemeQuickCss),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        crate::embedded::i18n::tr_page_label(self.number())
    }

    pub const fn id(self) -> &'static str {
        match self {
            VencordPage::Vencord => "vencord_settings",
            VencordPage::Plugins => "vencord_plugins",
            VencordPage::Mcp => "vencord_mcp",
            VencordPage::Logging => "vencord_logging",
            VencordPage::Themes => "vencord_themes",
            VencordPage::ThemeStudio => "vencord_theme_studio",
            VencordPage::ThemeQuickCss => "vencord_theme_quickcss",
            VencordPage::Updater => "vencord_updater",
            VencordPage::Cloud => "vencord_cloud",
            VencordPage::Backup => "vencord_backup",
            VencordPage::PatchHelper => "vencord_patch_helper",
        }
    }

    /// Fixed Discord `menu_icon` enum index when no standard client sidebar row
    /// carries the right icon (`icons/PuzzlePiece.svg` = `513` on `2.0.101652`,
    /// `2.0.101989`, and `2.0.102170`).
    pub const fn fixed_icon(self) -> Option<u16> {
        match self {
            VencordPage::Plugins => Some(513),
            _ => None,
        }
    }

    /// Preferred client page numbers whose sidebar icon best matches each entry.
    pub const fn icon_priorities(self) -> &'static [u8] {
        match self {
            VencordPage::Vencord => &[CARRIER, 16],
            VencordPage::Plugins => &[23, 21],
            VencordPage::Mcp => &[19, 16, CARRIER],
            VencordPage::Logging => &[14, 8, 22, 16, CARRIER],
            VencordPage::Themes => &[11],
            VencordPage::ThemeStudio => &[11, 21, 16],
            VencordPage::ThemeQuickCss => &[16, 11],
            VencordPage::Updater => &[1],
            VencordPage::Cloud => &[3],
            VencordPage::Backup => &[2],
            VencordPage::PatchHelper => &[CARRIER, 16],
        }
    }
}

pub struct Selection {
    page: AtomicU8,
    owner: AtomicUsize,
}

impl Selection {
    pub const fn new() -> Self {
        Self {
            page: AtomicU8::new(0),
            owner: AtomicUsize::new(0),
        }
    }

    pub fn select(&self, page: Option<VencordPage>) {
        let next = page.map_or(0, VencordPage::number);
        let prev = self.page.swap(next, Ordering::AcqRel);
        self.owner.store(0, Ordering::Release);
        // Any explicit sidebar selection (even re-clicking the active page)
        // returns to the page's home view and resets transient sub-view state.
        super::pages::reset_view_state();
        pv_log!(
            LogCategory::Ui,
            LogLevel::Debug,
            "pv-loader/selection",
            "select page prev={prev} next={next} ({:?} -> {:?})",
            VencordPage::of_number(prev),
            page
        );
        if prev != next && next != VencordPage::Mcp.number() {
            // Dismiss transient risk-warning modal whenever navigating away from MCP.
            let _ = pv_core::close_modal("mcp_enable_risk_warning");
            super::modal::reset_checkbox_state();
        }
    }

    pub fn current(&self) -> Option<VencordPage> {
        VencordPage::of_number(self.page.load(Ordering::Acquire))
    }

    /// Returns which Vencord page `view` should draw for `client_page`.
    /// Drops selection if `client_page != CARRIER` or a different settings view
    /// instance asks than the one that first drew it.
    pub fn shown(&self, view: usize, client_page: u8) -> Option<VencordPage> {
        let page = self.current()?;
        if client_page != CARRIER || view == 0 {
            pv_log!(
                LogCategory::Ui,
                LogLevel::Debug,
                "pv-loader/selection",
                "shown drop view={view:#x} client_page={client_page} current={page:?} reason=non-carrier-or-null-view"
            );
            self.select(None);
            return None;
        }
        let cur_owner = self.owner.load(Ordering::Acquire);
        if cur_owner == view {
            return Some(page);
        }
        if cur_owner == 0
            && self
                .owner
                .compare_exchange(0, view, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
        {
            pv_log!(
                LogCategory::Ui,
                LogLevel::Debug,
                "pv-loader/selection",
                "shown bind owner view={view:#x} page={page:?}"
            );
            return Some(page);
        }
        pv_log!(
            LogCategory::Ui,
            LogLevel::Warn,
            "pv-loader/selection",
            "shown owner mismatch view={view:#x} owner={cur_owner:#x} page={page:?}; clearing selection"
        );
        self.select(None);
        None
    }
}

pub static SELECTION: Selection = Selection::new();

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowVtable {
    pub drop: usize,
    pub size: usize,
    pub align: usize,
    pub calls: [usize; 3],
}

static CLIENT_CALLS: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];
static CLIENT_VTABLE_LOCK: OnceLock<RowVtable> = OnceLock::new();
static WRAPPER_VTABLES: [OnceLock<RowVtable>; 10] = [const { OnceLock::new() }; 10];

/// Reads and validates the 6-qword client page-row vtable.
pub fn read_and_validate_row_vtable(vtable_addr: usize) -> Option<RowVtable> {
    let drop = read_word(vtable_addr)?;
    let size = read_word(vtable_addr + 8)?;
    let align = read_word(vtable_addr + 16)?;
    let c0 = read_word(vtable_addr + 24)?;
    let c1 = read_word(vtable_addr + 32)?;
    let c2 = read_word(vtable_addr + 40)?;
    let vt = RowVtable {
        drop,
        size,
        align,
        calls: [c0, c1, c2],
    };
    if validate_row_vtable(&vt) {
        Some(vt)
    } else {
        None
    }
}

pub fn validate_row_vtable(vt: &RowVtable) -> bool {
    vt.drop != 0
        && vt.size == CAPTURES_SIZE
        && vt.align == std::mem::size_of::<usize>()
        && vt.calls.iter().all(|&c| c != 0)
}

type CallFn = unsafe extern "C-unwind" fn(usize, usize, usize, usize) -> usize;

/// Invokes Discord's original sidebar row `FnMut` callback (`CLIENT_CALLS[1]`) with
/// the given cloned `CARRIER` captures buffer and `(window, app)` context so that
/// clicking a `kind = 4` tree child row switches Settings to `CARRIER` without
/// dropping the captures buffer (`CLIENT_CALLS[0]` is `FnOnce::call_once` and drops!).
pub unsafe fn invoke_client_row_click(
    captures_ptr: usize,
    window: usize,
    app: usize,
) -> bool {
    let target = CLIENT_CALLS[1].load(Ordering::Acquire);
    if target == 0 || captures_ptr == 0 || window == 0 || app == 0 {
        return false;
    }
    let f: CallFn = std::mem::transmute(target);
    let _ = f(captures_ptr, window, app, 0);
    true
}

/// Wrapper vtable for a collapsible Settings sidebar category header row.
/// Clicking it toggles that category's expanded state and triggers a redraw.
pub fn category_toggle_wrapper_vtable(
    client_vt: RowVtable,
    cat: u8,
) -> Option<&'static RowVtable> {
    if !validate_row_vtable(&client_vt) || cat >= 2 {
        return None;
    }
    let _ = CLIENT_VTABLE_LOCK.set(client_vt);
    for (slot, &addr) in client_vt.calls.iter().enumerate() {
        let _ = CLIENT_CALLS[slot].compare_exchange(0, addr, Ordering::AcqRel, Ordering::Acquire);
    }
    static CAT_TOGGLE_VTS: [OnceLock<RowVtable>; 2] = [const { OnceLock::new() }; 2];
    let vt = CAT_TOGGLE_VTS[cat as usize].get_or_init(|| RowVtable {
        drop: client_vt.drop,
        size: client_vt.size,
        align: client_vt.align,
        calls: match cat {
            0 => [
                forward_cat_toggle::<0, 0> as *const () as usize,
                forward_cat_toggle::<0, 1> as *const () as usize,
                forward_cat_toggle::<0, 2> as *const () as usize,
            ],
            _ => [
                forward_cat_toggle::<1, 0> as *const () as usize,
                forward_cat_toggle::<1, 1> as *const () as usize,
                forward_cat_toggle::<1, 2> as *const () as usize,
            ],
        },
    });
    Some(vt)
}

unsafe extern "C-unwind" fn forward_cat_toggle<const CAT: u8, const SLOT: usize>(
    _data: usize,
    window: usize,
    app: usize,
    _fourth: usize,
) -> usize {
    let _ = std::panic::catch_unwind(|| {
        if let Some(cat) = super::sidebar::SidebarCategory::of_number(CAT) {
            let next = cat.toggle();
            if next {
                let pages = cat.pages();
                let current = SELECTION.current();
                if !current.is_some_and(|p| pages.contains(&p)) {
                    if let Some(&first) = pages.first() {
                        SELECTION.select(Some(first));
                        super::sidebar::try_switch_to_carrier_with_window_app(window, app);
                    }
                }
            }
            crate::abi_log(format!(
                "[emb] sidebar category toggle clicked: cat={cat:?} slot={SLOT} expanded={next}"
            ));
            super::gpui::notify_redraw();
        }
    });
    0
}

/// Wrapper vtable for the collapsible `Vencord Settings` header row.
/// Clicking it toggles `sidebar::is_vencord_expanded()` and triggers a redraw.
#[allow(dead_code)]
pub fn toggle_wrapper_vtable(client_vt: RowVtable) -> Option<&'static RowVtable> {
    category_toggle_wrapper_vtable(client_vt, 1)
}

unsafe extern "C-unwind" fn forward<const PAGE: u8, const SLOT: usize>(
    data: usize,
    window: usize,
    app: usize,
    fourth: usize,
) -> usize {
    let _ = std::panic::catch_unwind(|| {
        let page = VencordPage::of_number(PAGE);
        if page.is_some() {
            crate::abi_log(format!("[emb] sidebar row clicked: page={page:?} slot={SLOT}"));
        }
        pv_log!(
            LogCategory::Ui,
            LogLevel::Info,
            "pv-loader/selection",
            "sidebar row clicked page={PAGE} slot={SLOT} resolved={page:?} data={data:#x}"
        );
        SELECTION.select(page);
        match page {
            Some(VencordPage::Vencord) => {
                super::sidebar::collapse_all_categories();
                let _ = super::sidebar::toggle_vencord_extra();
            }
            Some(VencordPage::Plugins) => {
                super::sidebar::collapse_all_categories();
                let _ = super::sidebar::toggle_plugins_extra();
            }
            Some(p)
                if super::sidebar::SidebarCategory::Appearance.pages().contains(&p)
                    || super::sidebar::SidebarCategory::Other.pages().contains(&p) =>
            {
                super::sidebar::collapse_plugins_extra();
                super::sidebar::collapse_vencord_extra();
            }
            _ => {
                super::sidebar::collapse_all_categories();
            }
        }
    });
    let target = CLIENT_CALLS[SLOT].load(Ordering::Acquire);
    if target == 0 {
        return 0;
    }
    let f: CallFn = std::mem::transmute(target);
    f(data, window, app, fourth)
}

fn forward_slots(page: u8) -> [usize; 3] {
    match page {
        0 => [
            forward::<0, 0> as *const () as usize,
            forward::<0, 1> as *const () as usize,
            forward::<0, 2> as *const () as usize,
        ],
        1 => [
            forward::<1, 0> as *const () as usize,
            forward::<1, 1> as *const () as usize,
            forward::<1, 2> as *const () as usize,
        ],
        2 => [
            forward::<2, 0> as *const () as usize,
            forward::<2, 1> as *const () as usize,
            forward::<2, 2> as *const () as usize,
        ],
        3 => [
            forward::<3, 0> as *const () as usize,
            forward::<3, 1> as *const () as usize,
            forward::<3, 2> as *const () as usize,
        ],
        4 => [
            forward::<4, 0> as *const () as usize,
            forward::<4, 1> as *const () as usize,
            forward::<4, 2> as *const () as usize,
        ],
        5 => [
            forward::<5, 0> as *const () as usize,
            forward::<5, 1> as *const () as usize,
            forward::<5, 2> as *const () as usize,
        ],
        6 => [
            forward::<6, 0> as *const () as usize,
            forward::<6, 1> as *const () as usize,
            forward::<6, 2> as *const () as usize,
        ],
        7 => [
            forward::<7, 0> as *const () as usize,
            forward::<7, 1> as *const () as usize,
            forward::<7, 2> as *const () as usize,
        ],
        8 => [
            forward::<8, 0> as *const () as usize,
            forward::<8, 1> as *const () as usize,
            forward::<8, 2> as *const () as usize,
        ],
        9 => [
            forward::<9, 0> as *const () as usize,
            forward::<9, 1> as *const () as usize,
            forward::<9, 2> as *const () as usize,
        ],
        _ => forward_slots(0),
    }
}

/// Initializes the 10 wrapper vtables (0 = client clear, 1..=9 = Vencord pages)
/// from the validated client row vtable, and returns a `'static` pointer to `wrapper[page]`.
pub fn wrapper_vtable(client_vt: RowVtable, page: u8) -> Option<&'static RowVtable> {
    if !validate_row_vtable(&client_vt) || page > 9 {
        pv_log!(
            LogCategory::Ui,
            LogLevel::Warn,
            "pv-loader/selection",
            "wrapper_vtable rejected page={page} vt_valid={}",
            validate_row_vtable(&client_vt)
        );
        return None;
    }
    let stored = CLIENT_VTABLE_LOCK.get_or_init(|| {
        for (i, &c) in client_vt.calls.iter().enumerate() {
            CLIENT_CALLS[i].store(c, Ordering::Release);
        }
        client_vt
    });
    if *stored != client_vt {
        return None;
    }
    let vt = WRAPPER_VTABLES[page as usize].get_or_init(|| RowVtable {
        drop: stored.drop,
        size: stored.size,
        align: stored.align,
        calls: forward_slots(page),
    });
    Some(vt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_binds_owner_and_clears_on_mismatch() {
        let sel = Selection::new();
        assert_eq!(sel.shown(0x1000, 10), None);
        sel.select(Some(VencordPage::Plugins));
        assert_eq!(sel.shown(0x1000, CARRIER), Some(VencordPage::Plugins));
        assert_eq!(sel.shown(0x1000, CARRIER), Some(VencordPage::Plugins));
        // Different view instance drops selection.
        assert_eq!(sel.shown(0x2000, CARRIER), None);
        assert_eq!(sel.current(), None);

        sel.select(Some(VencordPage::Themes));
        // Leaving carrier page drops selection.
        assert_eq!(sel.shown(0x1000, 10), None);
        assert_eq!(sel.current(), None);
    }

    #[test]
    fn row_vtable_validation_and_wrappers() {
        let valid = RowVtable {
            drop: 0x1400_714d0,
            size: 0x60,
            align: 8,
            calls: [0x1403_317e0, 0x1403_11530, 0x1403_11530],
        };
        assert!(validate_row_vtable(&valid));
        let invalid_size = RowVtable { size: 0x20, ..valid };
        assert!(!validate_row_vtable(&invalid_size));

        let w0 = wrapper_vtable(valid, 0).unwrap();
        let w2 = wrapper_vtable(valid, 2).unwrap();
        let w8 = wrapper_vtable(valid, 8).unwrap();
        let w9 = wrapper_vtable(valid, 9).unwrap();
        assert_eq!(w0.drop, valid.drop);
        assert_eq!(w0.size, 0x60);
        assert_eq!(w0.align, 8);
        assert_ne!(w0.calls[0], w2.calls[0]);
        assert_ne!(w0.calls[0], w8.calls[0]);
        assert_ne!(w8.calls[0], w9.calls[0]);
        assert!(wrapper_vtable(valid, 10).is_none());
    }
}
