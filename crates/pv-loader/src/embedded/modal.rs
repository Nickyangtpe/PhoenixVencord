//! Custom modal and messagebox rendering in GPUI and Win32 fallback.
//!
//! Provides:
//! - Full-featured GPUI modal dialog card with scrim, title, content, checkbox, and action buttons.
//! - Click routing for modal buttons, backdrop dismiss, and checkbox toggling.
//! - Win32 native fallback `MessageBoxW` for out-of-render-loop prompts.

use super::gpui::{notify_redraw, AnySlot, Builders, SharedString};
use super::style::{Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_END};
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

// Discord UI color palette (matching embedded::pages Discord Dark / Ash)
const COLOR_SCRIM: Hsla = Hsla { h: 0.0, s: 0.0, l: 0.0, a: 0.72 };
const COLOR_MODAL_BG: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.17, a: 1.0 }; // #292b2f
const COLOR_MODAL_BORDER: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.24, a: 1.0 }; // #383a40
const COLOR_TEXT_TITLE: Hsla = Hsla { h: 0.60, s: 0.10, l: 0.95, a: 1.0 };
const COLOR_TEXT_BODY: Hsla = Hsla { h: 0.60, s: 0.08, l: 0.84, a: 1.0 };
const COLOR_TEXT_MUTED: Hsla = Hsla { h: 0.60, s: 0.06, l: 0.60, a: 1.0 };

const COLOR_BTN_PRIMARY: Hsla = Hsla { h: 0.65, s: 0.86, l: 0.65, a: 1.0 }; // #5865f2
const COLOR_BTN_SECONDARY: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.22, a: 1.0 }; // #35373d
const COLOR_BTN_CRITICAL: Hsla = Hsla { h: 0.99, s: 0.66, l: 0.52, a: 1.0 }; // #da373c

static MODAL_CHECKBOX_STATE: AtomicBool = AtomicBool::new(false);
static MODAL_ACTIVE_TAB: AtomicUsize = AtomicUsize::new(0);
static LAST_MODAL_ID: Mutex<Option<String>> = Mutex::new(None);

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

unsafe fn render_modal_dialog(b: &Builders, modal: &ModalDef) -> AnySlot {
    // 1. Title
    let title_elem = owned_text(b, modal.title.clone(), 18.0, COLOR_TEXT_TITLE);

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
            pill_st.background = Some(if idx == active_tab {
                COLOR_BTN_PRIMARY
            } else {
                COLOR_BTN_SECONDARY
            });
            pill_st.pointer = !tab.disabled;
            let text_col = if tab.disabled {
                COLOR_TEXT_MUTED
            } else {
                COLOR_TEXT_TITLE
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
    let content_elem = owned_text(b, body_text, 14.0, COLOR_TEXT_BODY);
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
            if is_checked { COLOR_TEXT_BODY } else { COLOR_TEXT_MUTED },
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
            ModalActionVariant::Primary => COLOR_BTN_PRIMARY,
            ModalActionVariant::Secondary => COLOR_BTN_SECONDARY,
            ModalActionVariant::Critical => COLOR_BTN_CRITICAL,
        };

        let mut btn_st = Style::row();
        btn_st.align = Some(ALIGN_CENTER);
        btn_st.padding = Some([8.0, 16.0, 8.0, 16.0]);
        btn_st.radius = Some(6.0);
        btn_st.background = Some(bg_color);
        btn_st.pointer = true;

        let btn_text = owned_text(b, action.label.clone(), 13.0, COLOR_TEXT_TITLE);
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
    card_st.background = Some(COLOR_MODAL_BG);
    card_st.border = Some((1.0, COLOR_MODAL_BORDER));
    card_st.radius = Some(8.0);
    card_st.padding = Some([22.0, 24.0, 22.0, 24.0]);
    card_st.gap = Some(16.0);
    card_st.width = Some(Length::Px(if modal.tabs.is_empty() { 480.0 } else { 620.0 }));
    card_st.max_height = Some(Length::Px(640.0));

    let card = b.div_box_occlude(Some(true), Some(&card_st), None, middle_items);

    // 6. Full-screen floating overlay: backdrop is a sibling behind `card` so
    //    clicks inside `card` never bubble to the backdrop dismiss handler.
    let mut backdrop_st = Style::default();
    backdrop_st.inset = Some([Some(0.0); 4]);
    backdrop_st.width = Some(Length::Fraction(1.0));
    backdrop_st.height = Some(Length::Fraction(1.0));
    backdrop_st.background = Some(COLOR_SCRIM);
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

    b.div_box(Some(true), Some(&overlay_st), None, vec![backdrop, card])
}

/// Resets the transient modal checkbox state (e.g. when reopening or closing a modal).
pub fn reset_checkbox_state() {
    MODAL_CHECKBOX_STATE.store(false, Ordering::Release);
}

/// Handles click keys routed from the modal overlay.
pub fn handle_modal_click(key: u64) -> bool {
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
