//! Custom modal and messagebox rendering in GPUI and Win32 fallback.
//!
//! Provides:
//! - Full-featured GPUI modal dialog card with scrim, title, content, checkbox, and action buttons.
//! - Click routing for modal buttons, backdrop dismiss, and checkbox toggling.
//! - Win32 native fallback `MessageBoxW` for out-of-render-loop prompts.

use super::gpui::{notify_redraw, AnySlot, Builders, SharedString};
use super::keys::{
    KEY_MEDIA_LIB_CLOSE, KEY_MEDIA_LIB_IMPORT_NEW, KEY_MEDIA_LIB_ITEM_BASE,
    KEY_MEDIA_LIB_OPEN_PRESETS, KEY_MODAL_ABSORB, KEY_PERF_WARN_CANCEL,
    KEY_PERF_WARN_CONTINUE, KEY_PERF_WARN_DONT_SHOW, KEY_STUDIO_CLOSE_CANCEL,
    KEY_STUDIO_CLOSE_DISCARD, KEY_STUDIO_CLOSE_SAVE,
};
use super::style::{
    Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_END, JUSTIFY_SPACE_BETWEEN,
};
use super::widgets::tokens::{current_palette, text_on_bg, WEIGHT_BOLD, WEIGHT_SEMIBOLD};
use pv_core::{
    dismiss_top_modal, get_top_modal, ModalActionVariant, ModalDef,
};
use pv_core::{pv_log, LogCategory, LogLevel};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

pub const KEY_MODAL_BACKDROP: u64 = 500;
pub const KEY_MODAL_CHECKBOX: u64 = 501;
pub const KEY_MODAL_ACTION_BASE: u64 = 510;
pub const KEY_MODAL_TAB_BASE: u64 = 550;

static MODAL_CHECKBOX_STATE: AtomicBool = AtomicBool::new(false);
static MODAL_ACTIVE_TAB: AtomicUsize = AtomicUsize::new(0);
static LAST_MODAL_ID: Mutex<Option<String>> = Mutex::new(None);

static MEDIA_LIBRARY_MODAL_OPEN: AtomicBool = AtomicBool::new(false);
static MEDIA_LIBRARY_ITEMS: Mutex<Vec<pv_core::media_library::MediaItem>> = Mutex::new(Vec::new());

#[derive(Clone)]
pub enum PerfWarnKind {
    OpenMediaLibrary,
    ActivateThemeFile(usize),
    QuickCssEnable,
    QuickCssReload,
}

static PERF_WARN_MODAL: Mutex<Option<(PerfWarnKind, bool)>> = Mutex::new(None);

pub fn refresh_media_library_items() {
    let items = pv_core::media_library::list_media_library(&crate::media_library_dir());
    if let Ok(mut g) = MEDIA_LIBRARY_ITEMS.lock() {
        *g = items;
    }
}

pub fn is_media_library_modal_open() -> bool {
    MEDIA_LIBRARY_MODAL_OPEN.load(Ordering::Acquire)
}

pub fn is_perf_warn_modal_open() -> bool {
    PERF_WARN_MODAL.lock().ok().is_some_and(|g| g.is_some())
}

pub fn is_studio_close_modal_open() -> bool {
    super::pages::STUDIO_CLOSE_CONFIRM_OPEN.load(Ordering::Acquire)
}

pub fn open_media_library_modal() {
    refresh_media_library_items();
    MEDIA_LIBRARY_MODAL_OPEN.store(true, Ordering::Release);
    notify_redraw();
}

pub fn close_media_library_modal() {
    MEDIA_LIBRARY_MODAL_OPEN.store(false, Ordering::Release);
    notify_redraw();
}

pub fn get_media_library_item(idx: usize) -> Option<pv_core::media_library::MediaItem> {
    MEDIA_LIBRARY_ITEMS.lock().ok().and_then(|g| g.get(idx).cloned())
}

pub fn open_perf_warn_modal(kind: PerfWarnKind) {
    if let Ok(mut g) = PERF_WARN_MODAL.lock() {
        *g = Some((kind, false));
    }
    notify_redraw();
}

pub fn take_perf_warn_state() -> Option<(PerfWarnKind, bool)> {
    PERF_WARN_MODAL.lock().ok().and_then(|mut g| g.take())
}

fn sync_modal_tab_state(modal: &ModalDef) -> usize {
    if modal.tabs.is_empty() {
        return 0;
    }
    let is_new = LAST_MODAL_ID
        .lock()
        .map(|mut g| {
            if g.as_deref() != Some(modal.id.as_str()) {
                *g = Some(modal.id.clone());
                true
            } else {
                false
            }
        })
        .unwrap_or(false);
    if is_new {
        // Default to the latest enabled tab (matches Vencord `HistoryModal` `useState(editHistory.length)`).
        let default_tab = modal
            .tabs
            .iter()
            .rposition(|t| !t.disabled)
            .unwrap_or(0);
        MODAL_ACTIVE_TAB.store(default_tab, Ordering::Release);
        return default_tab;
    }
    let cur = MODAL_ACTIVE_TAB.load(Ordering::Acquire);
    if cur < modal.tabs.len() {
        cur
    } else {
        0
    }
}

unsafe fn owned_text(b: &Builders, text: String, size: f32, color: Hsla) -> AnySlot {
    let ss = SharedString::from_owned(text);
    let txt = b.text(ss);
    let mut st = Style::default();
    st.text_size = Some(size);
    st.text_color = Some(color);
    b.div_box(None, Some(&st), None, vec![txt])
}

/// Builds the GPUI modal overlay element if a modal is currently queued.
pub unsafe fn build_modal_layer(b: &Builders) -> Option<AnySlot> {
    if is_studio_close_modal_open() {
        return Some(render_studio_close_modal(b));
    }
    if let Some((kind, dont_show)) = PERF_WARN_MODAL.lock().ok().and_then(|g| g.clone()) {
        return Some(render_perf_warn_modal(b, &kind, dont_show));
    }
    if MEDIA_LIBRARY_MODAL_OPEN.load(Ordering::Acquire) {
        return Some(render_media_library_modal(b));
    }
    let modal = get_top_modal()?;
    pv_log!(
        LogCategory::Modal,
        LogLevel::Debug,
        "pv-loader/modal",
        "build_modal_layer title={:?} tabs={} actions={}",
        modal.title,
        modal.tabs.len(),
        modal.actions.len()
    );
    Some(render_modal_dialog(b, &modal))
}

unsafe fn render_studio_close_modal(b: &Builders) -> AnySlot {
    let p = current_palette();
    let title = owned_text(
        b,
        crate::embedded::i18n::tr_studio_close_modal_title().to_string(),
        18.0,
        p.text_primary,
    );
    let body = owned_text(
        b,
        crate::embedded::i18n::tr_studio_close_modal_body().to_string(),
        14.0,
        p.text_primary,
    );
    let mk_btn = |label: &str, key: u64, bg: Hsla, fg: Hsla| -> AnySlot {
        let mut st = Style::row();
        st.align = Some(ALIGN_CENTER);
        st.padding = Some([8.0, 16.0, 8.0, 16.0]);
        st.radius = Some(6.0);
        st.background = Some(bg);
        st.pointer = true;
        b.div_box(
            Some(false),
            Some(&st),
            Some((key, "studio_close_btn")),
            vec![owned_text(b, label.to_string(), 13.0, fg)],
        )
    };
    let mut actions_st = Style::row();
    actions_st.align = Some(ALIGN_CENTER);
    actions_st.justify = Some(JUSTIFY_END);
    actions_st.gap = Some(10.0);
    actions_st.width = Some(Length::Fraction(1.0));
    let actions = b.div_box(
        Some(false),
        Some(&actions_st),
        None,
        vec![
            mk_btn(
                crate::embedded::i18n::tr_studio_close_cancel(),
                KEY_STUDIO_CLOSE_CANCEL,
                p.bg_pill,
                p.text_primary,
            ),
            mk_btn(
                crate::embedded::i18n::tr_studio_close_discard(),
                KEY_STUDIO_CLOSE_DISCARD,
                p.bg_danger,
                text_on_bg(p.bg_danger),
            ),
            mk_btn(
                crate::embedded::i18n::tr_studio_close_save(),
                KEY_STUDIO_CLOSE_SAVE,
                p.bg_accent,
                text_on_bg(p.bg_accent),
            ),
        ],
    );
    let mut card_st = Style::column();
    card_st.background = Some(p.bg_modal);
    card_st.border = Some((1.0, p.border_subtle));
    card_st.radius = Some(8.0);
    card_st.padding = Some([22.0, 24.0, 22.0, 24.0]);
    card_st.gap = Some(14.0);
    card_st.width = Some(Length::Px(480.0));
    let card = b.div_box_occlude(
        Some(true),
        Some(&card_st),
        Some((KEY_MODAL_ABSORB, "studio_close_card")),
        vec![title, body, actions],
    );
    let mut backdrop_st = Style::default();
    backdrop_st.inset = Some([Some(0.0); 4]);
    backdrop_st.width = Some(Length::Fraction(1.0));
    backdrop_st.height = Some(Length::Fraction(1.0));
    backdrop_st.background = Some(p.bg_scrim);
    backdrop_st.pointer = true;
    let backdrop = b.div_box_occlude(
        None,
        Some(&backdrop_st),
        Some((KEY_STUDIO_CLOSE_CANCEL, "studio_close_backdrop")),
        Vec::new(),
    );
    let mut overlay_st = Style::column();
    overlay_st.inset = Some([Some(0.0); 4]);
    overlay_st.width = Some(Length::Fraction(1.0));
    overlay_st.height = Some(Length::Fraction(1.0));
    overlay_st.align = Some(ALIGN_CENTER);
    overlay_st.justify = Some(JUSTIFY_CENTER);
    b.div_box_occlude(
        Some(true),
        Some(&overlay_st),
        Some((KEY_MODAL_ABSORB, "studio_close_overlay")),
        vec![backdrop, card],
    )
}

unsafe fn render_perf_warn_modal(
    b: &Builders,
    kind: &PerfWarnKind,
    dont_show: bool,
) -> AnySlot {
    let p = current_palette();
    let title = owned_text(
        b,
        crate::embedded::i18n::tr_perf_warn_title().to_string(),
        18.0,
        p.text_primary,
    );
    let body_str = match kind {
        PerfWarnKind::QuickCssEnable | PerfWarnKind::QuickCssReload => {
            crate::embedded::i18n::tr_perf_warn_quickcss_body()
        }
        PerfWarnKind::OpenMediaLibrary | PerfWarnKind::ActivateThemeFile(_) => {
            crate::embedded::i18n::tr_perf_warn_video_body()
        }
    };
    let body = owned_text(b, body_str.to_string(), 14.0, p.text_primary);

    let cb_box = super::widgets::checkbox(b, dont_show, false, None);
    let cb_text = owned_text(
        b,
        crate::embedded::i18n::tr_perf_warn_dont_show().to_string(),
        13.0,
        if dont_show { p.text_primary } else { p.text_muted },
    );
    let mut cb_st = Style::row();
    cb_st.align = Some(ALIGN_CENTER);
    cb_st.gap = Some(8.0);
    cb_st.padding = Some([4.0, 4.0, 4.0, 0.0]);
    cb_st.pointer = true;
    let cb_row = b.div_box(
        Some(false),
        Some(&cb_st),
        Some((KEY_PERF_WARN_DONT_SHOW, "perf_warn_dont_show")),
        vec![cb_box, cb_text],
    );

    let mk_btn = |label: &str, key: u64, bg: Hsla, fg: Hsla| -> AnySlot {
        let mut st = Style::row();
        st.align = Some(ALIGN_CENTER);
        st.padding = Some([8.0, 16.0, 8.0, 16.0]);
        st.radius = Some(6.0);
        st.background = Some(bg);
        st.pointer = true;
        b.div_box(
            Some(false),
            Some(&st),
            Some((key, "perf_warn_btn")),
            vec![owned_text(b, label.to_string(), 13.0, fg)],
        )
    };
    let mut actions_st = Style::row();
    actions_st.align = Some(ALIGN_CENTER);
    actions_st.justify = Some(JUSTIFY_END);
    actions_st.gap = Some(10.0);
    actions_st.width = Some(Length::Fraction(1.0));
    let actions = b.div_box(
        Some(false),
        Some(&actions_st),
        None,
        vec![
            mk_btn(
                crate::embedded::i18n::tr_perf_warn_cancel(),
                KEY_PERF_WARN_CANCEL,
                p.bg_pill,
                p.text_primary,
            ),
            mk_btn(
                crate::embedded::i18n::tr_perf_warn_continue(),
                KEY_PERF_WARN_CONTINUE,
                p.bg_accent,
                text_on_bg(p.bg_accent),
            ),
        ],
    );

    let mut card_st = Style::column();
    card_st.background = Some(p.bg_modal);
    card_st.border = Some((1.0, p.border_subtle));
    card_st.radius = Some(10.0);
    card_st.padding = Some([22.0, 24.0, 22.0, 24.0]);
    card_st.gap = Some(16.0);
    card_st.width = Some(Length::Px(460.0));
    let card = b.div_box_occlude(
        Some(true),
        Some(&card_st),
        Some((KEY_MODAL_ABSORB, "perf_warn_card")),
        vec![title, body, cb_row, actions],
    );

    let mut backdrop_st = Style::default();
    backdrop_st.inset = Some([Some(0.0); 4]);
    backdrop_st.width = Some(Length::Fraction(1.0));
    backdrop_st.height = Some(Length::Fraction(1.0));
    backdrop_st.background = Some(p.bg_scrim);
    backdrop_st.pointer = true;
    let backdrop = b.div_box_occlude(
        None,
        Some(&backdrop_st),
        Some((KEY_PERF_WARN_CANCEL, "perf_warn_backdrop")),
        Vec::new(),
    );

    let mut overlay_st = Style::column();
    overlay_st.inset = Some([Some(0.0); 4]);
    overlay_st.width = Some(Length::Fraction(1.0));
    overlay_st.height = Some(Length::Fraction(1.0));
    overlay_st.align = Some(ALIGN_CENTER);
    overlay_st.justify = Some(JUSTIFY_CENTER);
    b.div_box_occlude(
        Some(true),
        Some(&overlay_st),
        Some((KEY_MODAL_ABSORB, "perf_warn_overlay")),
        vec![backdrop, card],
    )
}

unsafe fn render_media_library_modal(b: &Builders) -> AnySlot {
    let p = current_palette();
    let items = MEDIA_LIBRARY_ITEMS
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();

    let mut title_row_st = Style::row();
    title_row_st.width = Some(Length::Fraction(1.0));
    title_row_st.align = Some(ALIGN_CENTER);
    title_row_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    let mut close_st = Style::row();
    close_st.padding = Some([6.0, 6.0, 6.0, 6.0]);
    close_st.radius = Some(6.0);
    close_st.background = Some(p.bg_pill);
    close_st.pointer = true;
    let close_children = b.icon("icons/XSmall.svg", 16.0, p.text_primary).into_iter().collect();
    let close_btn = b.div_box(
        Some(false),
        Some(&close_st),
        Some((KEY_MEDIA_LIB_CLOSE, "media_lib_close")),
        close_children,
    );
    let mut title_lbl_st = Style::default();
    title_lbl_st.text_size = Some(18.0);
    title_lbl_st.text_color = Some(p.text_primary);
    title_lbl_st.font_weight = Some(WEIGHT_BOLD);
    let title_elem = b.div_box(
        None,
        Some(&title_lbl_st),
        None,
        vec![b.text(SharedString::of(crate::embedded::i18n::tr_media_lib_title()))],
    );
    let title_row = b.div_box(Some(false), Some(&title_row_st), None, vec![title_elem, close_btn]);

    let desc_elem = owned_text(
        b,
        crate::embedded::i18n::tr_media_lib_desc().to_string(),
        12.5,
        p.text_muted,
    );

    let mk_bar_btn = |label: &str, key: u64, bg: Hsla, fg: Hsla| -> AnySlot {
        let mut st = Style::row();
        st.align = Some(ALIGN_CENTER);
        st.padding = Some([7.0, 14.0, 7.0, 14.0]);
        st.radius = Some(7.0);
        st.background = Some(bg);
        st.pointer = true;
        b.div_box(
            Some(false),
            Some(&st),
            Some((key, "media_lib_action")),
            vec![owned_text(b, label.to_string(), 12.5, fg)],
        )
    };
    let mut bar_st = Style::row();
    bar_st.wrap = true;
    bar_st.align = Some(ALIGN_CENTER);
    bar_st.gap = Some(8.0);
    let bar = b.div_box(
        Some(false),
        Some(&bar_st),
        None,
        vec![
            mk_bar_btn(
                crate::embedded::i18n::tr_media_lib_import(),
                KEY_MEDIA_LIB_IMPORT_NEW,
                p.bg_accent,
                text_on_bg(p.bg_accent),
            ),
            mk_bar_btn(
                crate::embedded::i18n::tr_media_lib_open_presets(),
                KEY_MEDIA_LIB_OPEN_PRESETS,
                p.bg_pill,
                p.text_primary,
            ),
        ],
    );

    let mut grid_st = Style::row();
    grid_st.wrap = true;
    grid_st.gap = Some(10.0);
    grid_st.width = Some(Length::Fraction(1.0));
    let mut cards: Vec<AnySlot> = Vec::with_capacity(items.len().max(1));
    if items.is_empty() {
        let mut empty_st = Style::row();
        empty_st.padding = Some([18.0, 16.0, 18.0, 16.0]);
        empty_st.radius = Some(8.0);
        empty_st.background = Some(p.bg_input);
        empty_st.border = Some((1.0, p.border_subtle));
        empty_st.width = Some(Length::Fraction(1.0));
        cards.push(b.div_box(
            Some(false),
            Some(&empty_st),
            None,
            vec![owned_text(
                b,
                crate::embedded::i18n::tr_media_lib_empty().to_string(),
                12.5,
                p.text_muted,
            )],
        ));
    } else {
        for (idx, item) in items.iter().take(100).enumerate() {
            let mut card_st = Style::column();
            card_st.width = Some(Length::Px(216.0));
            card_st.padding = Some([8.0, 8.0, 8.0, 8.0]);
            card_st.gap = Some(6.0);
            card_st.radius = Some(10.0);
            card_st.background = Some(p.bg_card);
            card_st.border = Some((1.0, p.border_subtle));
            card_st.pointer = true;

            let item_abs = crate::media_library_dir().join(&item.rel_path);
            let thumb_path: Option<String> = if item.is_video {
                crate::video_backdrop::ensure_video_poster_preview(
                    &item_abs.to_string_lossy(),
                )
            } else {
                Some(item_abs.to_string_lossy().to_string())
            };
            let mut thumb_wrap_st = Style::row();
            thumb_wrap_st.width = Some(Length::Px(200.0));
            thumb_wrap_st.height = Some(Length::Px(112.0));
            thumb_wrap_st.radius = Some(7.0);
            thumb_wrap_st.background = Some(Hsla::rgba(0x1112_14ff));
            thumb_wrap_st.clip = true;
            thumb_wrap_st.align = Some(ALIGN_CENTER);
            thumb_wrap_st.justify = Some(JUSTIFY_CENTER);
            let mut thumb_children = Vec::new();
            if let Some(ref tp) = thumb_path {
                let mut img_st = Style::default();
                img_st.width = Some(Length::Fraction(1.0));
                img_st.height = Some(Length::Fraction(1.0));
                if let Some(im) = b.img_from_path(tp, Some(&img_st), 2) {
                    thumb_children.push(im);
                }
            } else if let Some(ic) = b.icon("icons/Image.svg", 24.0, p.text_muted) {
                thumb_children.push(ic);
            }
            let thumb_box = b.div_box(Some(false), Some(&thumb_wrap_st), None, thumb_children);

            let mut badge_row_st = Style::row();
            badge_row_st.gap = Some(4.0);
            badge_row_st.align = Some(ALIGN_CENTER);
            let mut badges = Vec::new();
            if item.is_preset {
                let mut bst = Style::row();
                bst.padding = Some([1.0, 5.0, 1.0, 5.0]);
                bst.radius = Some(4.0);
                bst.background = Some(p.bg_pill);
                badges.push(b.div_box(
                    Some(false),
                    Some(&bst),
                    None,
                    vec![owned_text(
                        b,
                        crate::embedded::i18n::tr_media_lib_preset_badge().to_string(),
                        9.5,
                        p.text_muted,
                    )],
                ));
            }
            if item.is_video {
                let mut vst = Style::row();
                vst.padding = Some([1.0, 5.0, 1.0, 5.0]);
                vst.radius = Some(4.0);
                vst.background = Some(p.bg_accent.with_alpha(0.22));
                badges.push(b.div_box(
                    Some(false),
                    Some(&vst),
                    None,
                    vec![owned_text(b, "VIDEO".to_string(), 9.5, p.bg_accent)],
                ));
            }
            let badge_row = b.div_box(Some(false), Some(&badge_row_st), None, badges);

            let mut name_st = Style::default();
            name_st.text_size = Some(12.5);
            name_st.text_color = Some(p.text_primary);
            name_st.font_weight = Some(WEIGHT_SEMIBOLD);
            let name_elem = b.div_box(
                None,
                Some(&name_st),
                None,
                vec![b.text(SharedString::from_owned(item.display_name.clone()))],
            );
            let meta_elem = owned_text(b, item.id.clone(), 10.5, p.text_muted);

            cards.push(b.div_box(
                Some(true),
                Some(&card_st),
                Some((KEY_MEDIA_LIB_ITEM_BASE + idx as u64, "media_lib_item")),
                vec![thumb_box, badge_row, name_elem, meta_elem],
            ));
        }
    }
    let grid = b.div_box(Some(false), Some(&grid_st), None, cards);

    let mut body_st = Style::column();
    body_st.width = Some(Length::Fraction(1.0));
    body_st.min_height = Some(Length::Px(0.0));
    body_st.max_height = Some(Length::Px(420.0));
    body_st.shrink = Some(1.0);
    body_st.scroll_y = true;
    body_st.clip = true;
    let body_scroll = b.div_scroll_box("pv_media_lib_scroll", &body_st, vec![grid]);

    let mut card_st = Style::column();
    card_st.background = Some(p.bg_modal);
    card_st.border = Some((1.0, p.border_subtle));
    card_st.radius = Some(12.0);
    card_st.padding = Some([20.0, 22.0, 20.0, 22.0]);
    card_st.gap = Some(12.0);
    card_st.width = Some(Length::Px(720.0));
    card_st.max_height = Some(Length::Px(640.0));
    let card = b.div_box_occlude(
        Some(true),
        Some(&card_st),
        Some((KEY_MODAL_ABSORB, "media_lib_card")),
        vec![title_row, desc_elem, bar, body_scroll],
    );

    let mut backdrop_st = Style::default();
    backdrop_st.inset = Some([Some(0.0); 4]);
    backdrop_st.width = Some(Length::Fraction(1.0));
    backdrop_st.height = Some(Length::Fraction(1.0));
    backdrop_st.background = Some(p.bg_scrim);
    backdrop_st.pointer = true;
    let backdrop = b.div_box_occlude(
        None,
        Some(&backdrop_st),
        Some((KEY_MEDIA_LIB_CLOSE, "media_lib_backdrop")),
        Vec::new(),
    );

    let mut overlay_st = Style::column();
    overlay_st.inset = Some([Some(0.0); 4]);
    overlay_st.width = Some(Length::Fraction(1.0));
    overlay_st.height = Some(Length::Fraction(1.0));
    overlay_st.align = Some(ALIGN_CENTER);
    overlay_st.justify = Some(JUSTIFY_CENTER);
    b.div_box_occlude(
        Some(true),
        Some(&overlay_st),
        Some((KEY_MODAL_ABSORB, "media_lib_overlay")),
        vec![backdrop, card],
    )
}

unsafe fn render_modal_dialog(b: &Builders, modal: &ModalDef) -> AnySlot {
    let p = current_palette();
    // 1. Title
    let title_elem = owned_text(b, modal.title.clone(), 18.0, p.text_primary);

    let mut middle_items = vec![title_elem];

    // 2. Optional Tabs (e.g. Message Edit History)
    let body_text = if !modal.tabs.is_empty() {
        let active_tab = sync_modal_tab_state(modal);
        let mut tab_bar_st = Style::row();
        tab_bar_st.wrap = true;
        tab_bar_st.gap = Some(6.0);
        tab_bar_st.width = Some(Length::Fraction(1.0));
        let mut tab_elems = Vec::new();
        for (idx, tab) in modal.tabs.iter().take(32).enumerate() {
            let mut pill_st = Style::row();
            pill_st.align = Some(ALIGN_CENTER);
            pill_st.padding = Some([5.0, 10.0, 5.0, 10.0]);
            pill_st.radius = Some(6.0);
            let active = idx == active_tab;
            pill_st.background = Some(if active { p.bg_accent } else { p.bg_pill });
            pill_st.pointer = !tab.disabled;
            let text_col = if tab.disabled {
                p.text_muted
            } else if active {
                p.text_on_accent
            } else {
                p.text_primary
            };
            let lbl = owned_text(b, tab.label.clone(), 12.0, text_col);
            let click_key = if tab.disabled {
                None
            } else {
                Some((KEY_MODAL_TAB_BASE + idx as u64, "modal_tab"))
            };
            tab_elems.push(b.div_box(Some(false), Some(&pill_st), click_key, vec![lbl]));
        }
        middle_items.push(b.div_box(Some(false), Some(&tab_bar_st), None, tab_elems));
        modal
            .tabs
            .get(active_tab)
            .map(|t| t.content.clone())
            .unwrap_or_else(|| modal.content.clone())
    } else {
        modal.content.clone()
    };

    // 3. Content text inside a scrollable body container
    let content_elem = owned_text(b, body_text, 14.0, p.text_primary);
    let mut body_st = Style::column();
    body_st.width = Some(Length::Fraction(1.0));
    body_st.min_height = Some(Length::Px(0.0));
    body_st.max_height = Some(Length::Px(360.0));
    body_st.shrink = Some(1.0);
    body_st.scroll_y = true;
    body_st.clip = true;
    body_st.padding = Some([4.0, 4.0, 4.0, 0.0]);
    middle_items.push(b.div_scroll_box("pv_modal_body_scroll", &body_st, vec![content_elem]));
    if let Some(cb_label) = &modal.checkbox_label {
        let is_checked = MODAL_CHECKBOX_STATE.load(Ordering::Acquire);
        let cb_box = super::widgets::checkbox(b, is_checked, false, None);

        let cb_text = owned_text(
            b,
            cb_label.clone(),
            13.0,
            if is_checked { p.text_primary } else { p.text_muted },
        );

        let mut cb_st = Style::row();
        cb_st.align = Some(ALIGN_CENTER);
        cb_st.gap = Some(8.0);
        cb_st.padding = Some([2.0, 4.0, 2.0, 0.0]);
        cb_st.pointer = true;
        let cb_row = b.div_box(
            Some(false),
            Some(&cb_st),
            Some((KEY_MODAL_CHECKBOX, "modal_checkbox")),
            vec![cb_box, cb_text],
        );
        middle_items.push(cb_row);
    }

    // 4. Action buttons
    let mut btn_elems = Vec::new();
    for (idx, action) in modal.actions.iter().enumerate() {
        let bg_color = match action.variant {
            ModalActionVariant::Primary => p.bg_accent,
            ModalActionVariant::Secondary => p.bg_pill,
            ModalActionVariant::Critical => p.bg_danger,
        };

        let mut btn_st = Style::row();
        btn_st.align = Some(ALIGN_CENTER);
        btn_st.padding = Some([8.0, 16.0, 8.0, 16.0]);
        btn_st.radius = Some(6.0);
        btn_st.background = Some(bg_color);
        btn_st.pointer = true;

        let btn_fg = if bg_color == p.bg_pill { p.text_primary } else { text_on_bg(bg_color) };
        let btn_text = owned_text(b, action.label.clone(), 13.0, btn_fg);
        let btn_key = KEY_MODAL_ACTION_BASE + idx as u64;
        let btn_box = b.div_box(
            Some(false),
            Some(&btn_st),
            Some((btn_key, "modal_action")),
            vec![btn_text],
        );
        btn_elems.push(btn_box);
    }

    let mut actions_st = Style::row();
    actions_st.align = Some(ALIGN_CENTER);
    actions_st.justify = Some(JUSTIFY_END);
    actions_st.gap = Some(10.0);
    actions_st.width = Some(Length::Fraction(1.0));
    let actions_row = b.div_box(Some(false), Some(&actions_st), None, btn_elems);
    middle_items.push(actions_row);

    // 5. Card container
    let mut card_st = Style::column();
    card_st.background = Some(p.bg_modal);
    card_st.border = Some((1.0, p.border_subtle));
    card_st.radius = Some(8.0);
    card_st.padding = Some([22.0, 24.0, 22.0, 24.0]);
    card_st.gap = Some(16.0);
    card_st.width = Some(Length::Px(if modal.tabs.is_empty() { 480.0 } else { 620.0 }));
    card_st.max_height = Some(Length::Px(640.0));

    let card = b.div_box_occlude(
        Some(true),
        Some(&card_st),
        Some((KEY_MODAL_ABSORB, "modal_card")),
        middle_items,
    );

    // 6. Full-screen floating overlay: backdrop is a sibling behind `card` so
    //    clicks inside `card` never bubble to the backdrop dismiss handler.
    let mut backdrop_st = Style::default();
    backdrop_st.inset = Some([Some(0.0); 4]);
    backdrop_st.width = Some(Length::Fraction(1.0));
    backdrop_st.height = Some(Length::Fraction(1.0));
    backdrop_st.background = Some(p.bg_scrim);
    backdrop_st.pointer = true;
    let backdrop = b.div_box_occlude(
        None,
        Some(&backdrop_st),
        Some((KEY_MODAL_BACKDROP, "modal_backdrop")),
        Vec::new(),
    );

    let mut overlay_st = Style::column();
    overlay_st.inset = Some([Some(0.0); 4]);
    overlay_st.width = Some(Length::Fraction(1.0));
    overlay_st.height = Some(Length::Fraction(1.0));
    overlay_st.align = Some(ALIGN_CENTER);
    overlay_st.justify = Some(JUSTIFY_CENTER);

    b.div_box_occlude(
        Some(true),
        Some(&overlay_st),
        Some((KEY_MODAL_ABSORB, "modal_overlay")),
        vec![backdrop, card],
    )
}

/// Resets the transient modal checkbox state (e.g. when reopening or closing a modal).
pub fn reset_checkbox_state() {
    MODAL_CHECKBOX_STATE.store(false, Ordering::Release);
}

/// Handles click keys routed from the modal overlay.
pub fn handle_modal_click(key: u64) -> bool {
    if key == KEY_MODAL_ABSORB {
        return true;
    }
    if key == KEY_STUDIO_CLOSE_CANCEL {
        super::pages::STUDIO_CLOSE_CONFIRM_OPEN.store(false, Ordering::Release);
        notify_redraw();
        return true;
    }
    if key == KEY_STUDIO_CLOSE_DISCARD {
        super::pages::STUDIO_CLOSE_CONFIRM_OPEN.store(false, Ordering::Release);
        super::pages::studio_close_discard();
        return true;
    }
    if key == KEY_STUDIO_CLOSE_SAVE {
        super::pages::STUDIO_CLOSE_CONFIRM_OPEN.store(false, Ordering::Release);
        super::pages::studio_close_save();
        return true;
    }
    if key == KEY_PERF_WARN_DONT_SHOW {
        if let Ok(mut g) = PERF_WARN_MODAL.lock() {
            if let Some((_, ref mut checked)) = *g {
                *checked = !*checked;
            }
        }
        notify_redraw();
        return true;
    }
    if key == KEY_PERF_WARN_CANCEL {
        if let Ok(mut g) = PERF_WARN_MODAL.lock() {
            *g = None;
        }
        notify_redraw();
        return true;
    }
    if key == KEY_MEDIA_LIB_CLOSE {
        close_media_library_modal();
        return true;
    }
    if key == KEY_MODAL_BACKDROP
        || key == KEY_MODAL_CHECKBOX
        || (KEY_MODAL_TAB_BASE..KEY_MODAL_TAB_BASE + 32).contains(&key)
        || (KEY_MODAL_ACTION_BASE..KEY_MODAL_ACTION_BASE + 32).contains(&key)
    {
        crate::abi_log(format!("[modal] handle_modal_click key={key}"));
    }
    pv_log!(
        LogCategory::Modal,
        LogLevel::Debug,
        "pv-loader/modal",
        "handle_modal_click key={key}"
    );
    if key == KEY_MODAL_BACKDROP {
        let checked = MODAL_CHECKBOX_STATE.load(Ordering::Acquire);
        let title = get_top_modal().map(|m| m.title);
        dismiss_top_modal(None, checked);
        pv_log!(
            LogCategory::Modal,
            LogLevel::Debug,
            "pv-loader/modal",
            "backdrop dismissed modal={:?} checkbox={checked}",
            title
        );
        MODAL_CHECKBOX_STATE.store(false, Ordering::Release);
        notify_redraw();
        return true;
    }

    if key == KEY_MODAL_CHECKBOX {
        let prev = MODAL_CHECKBOX_STATE.load(Ordering::Acquire);
        MODAL_CHECKBOX_STATE.store(!prev, Ordering::Release);
        pv_log!(
            LogCategory::Modal,
            LogLevel::Trace,
            "pv-loader/modal",
            "modal checkbox toggled {prev} -> {}",
            !prev
        );
        notify_redraw();
        return true;
    }

    if (KEY_MODAL_TAB_BASE..KEY_MODAL_TAB_BASE + 32).contains(&key) {
        let tab_idx = (key - KEY_MODAL_TAB_BASE) as usize;
        if let Some(top) = get_top_modal() {
            let enabled = top.tabs.get(tab_idx).is_some_and(|t| !t.disabled);
            if enabled {
                MODAL_ACTIVE_TAB.store(tab_idx, Ordering::Release);
                pv_log!(
                    LogCategory::Modal,
                    LogLevel::Debug,
                    "pv-loader/modal",
                    "modal tab selected index={tab_idx} title={:?}",
                    top.title
                );
                notify_redraw();
            } else {
                pv_log!(
                    LogCategory::Modal,
                    LogLevel::Debug,
                    "pv-loader/modal",
                    "modal tab click ignored index={tab_idx} disabled_or_missing title={:?}",
                    top.title
                );
            }
        }
        return true;
    }

    if key >= KEY_MODAL_ACTION_BASE && key < KEY_MODAL_ACTION_BASE + 32 {
        let action_idx = (key - KEY_MODAL_ACTION_BASE) as usize;
        let checked = MODAL_CHECKBOX_STATE.load(Ordering::Acquire);
        if let Some(top) = get_top_modal() {
            let action_id = top.actions.get(action_idx).map(|a| a.id.clone());
            pv_log!(
                LogCategory::Modal,
                LogLevel::Info,
                "pv-loader/modal",
                "modal action clicked index={action_idx} id={:?} checkbox={checked} title={:?}",
                action_id,
                top.title
            );
            dismiss_top_modal(action_id, checked);
        }
        MODAL_CHECKBOX_STATE.store(false, Ordering::Release);
        notify_redraw();
        return true;
    }

    false
}

#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(
        hwnd: *mut c_void,
        lp_text: *const u16,
        lp_caption: *const u16,
        u_type: u32,
    ) -> i32;
}

pub const MB_OK: u32 = 0x0000_0000;
pub const MB_OKCANCEL: u32 = 0x0000_0001;
pub const MB_YESNO: u32 = 0x0000_0004;
pub const MB_ICONINFORMATION: u32 = 0x0000_0040;
pub const MB_ICONWARNING: u32 = 0x0000_0030;
pub const MB_ICONERROR: u32 = 0x0000_0010;

pub const IDOK: i32 = 1;
pub const IDCANCEL: i32 = 2;
pub const IDYES: i32 = 6;
pub const IDNO: i32 = 7;

/// Native Win32 `MessageBoxW` fallback. Safe to call anywhere on Windows.
pub fn show_native_win32_messagebox(title: &str, message: &str, flags: u32) -> i32 {
    pv_log!(
        LogCategory::Modal,
        LogLevel::Debug,
        "pv-loader/modal",
        "show_native_win32_messagebox title={title:?} len={} flags={flags:#x}",
        message.len()
    );
    let wide_title: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let wide_msg: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let rc = MessageBoxW(
            std::ptr::null_mut(),
            wide_msg.as_ptr(),
            wide_title.as_ptr(),
            flags,
        );
        pv_log!(
            LogCategory::Modal,
            LogLevel::Debug,
            "pv-loader/modal",
            "show_native_win32_messagebox returned {rc}"
        );
        rc
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modal_action_keys_are_within_range() {
        assert_eq!(KEY_MODAL_BACKDROP, 500);
        assert_eq!(KEY_MODAL_CHECKBOX, 501);
        assert_eq!(KEY_MODAL_ACTION_BASE, 510);
    }
}
