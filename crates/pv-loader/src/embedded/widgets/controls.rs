//! Reusable interactive controls: checkboxes, buttons, pills, option rows, and segmented tabs.

use super::super::gpui::{AnySlot, Builders, SharedString};
use super::super::style::{Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_SPACE_BETWEEN};
use super::text::text_styled;
use super::tokens::*;

/// Custom-drawn `16×16` GPUI checkbox supporting checked, indeterminate,
/// and unchecked states without relying on Discord's native Switch animation cache.
pub unsafe fn checkbox(
    b: &Builders,
    checked: bool,
    indeterminate: bool,
    click: Option<(u64, &'static str)>,
) -> AnySlot {
    let mut box_st = Style::row();
    box_st.width = Some(Length::Px(16.0));
    box_st.height = Some(Length::Px(16.0));
    box_st.min_width = Some(Length::Px(16.0));
    box_st.min_height = Some(Length::Px(16.0));
    box_st.align = Some(ALIGN_CENTER);
    box_st.justify = Some(JUSTIFY_CENTER);
    box_st.radius = Some(4.0);
    if click.is_some() {
        box_st.pointer = true;
    }
    if checked {
        box_st.background = Some(BG_ACCENT);
        box_st.border = Some((1.5, BG_ACCENT));
    } else if indeterminate {
        box_st.background = Some(BG_WARN_BTN);
        box_st.border = Some((1.5, BORDER_WARN));
    } else {
        box_st.background = Some(BG_INPUT);
        box_st.border = Some((1.5, BORDER_SUBTLE));
    }
    let mark = if checked {
        b.icon("icons/CheckmarkSmallBold.svg", 12.0, TEXT_PRIMARY)
            .into_iter()
            .collect()
    } else if indeterminate {
        b.icon("icons/Minus.svg", 12.0, TEXT_PRIMARY)
            .into_iter()
            .collect()
    } else {
        Vec::new()
    };
    b.div_box(Some(false), Some(&box_st), click, mark)
}

/// Standard button with text label.
pub unsafe fn button(
    b: &Builders,
    label: SharedString,
    key: u64,
    elem_id: &'static str,
    bg: Hsla,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.justify = Some(JUSTIFY_CENTER);
    st.padding = Some([7.0, 14.0, 7.0, 14.0]);
    st.radius = Some(6.0);
    st.background = Some(bg);
    if bg == BG_PILL || bg == BG_CARD_ALT {
        st.border = Some((1.0, BORDER_SUBTLE));
    }
    st.pointer = true;
    let txt = text_styled(b, label, 12.5, TEXT_PRIMARY, Some(WEIGHT_MEDIUM));
    b.div_box(Some(false), Some(&st), Some((key, elem_id)), vec![txt])
}

/// Standard button with leading vector icon and text label.
pub unsafe fn icon_button(
    b: &Builders,
    icon_path: &'static str,
    label: &'static str,
    key: u64,
    elem_id: &'static str,
    bg: Hsla,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.justify = Some(JUSTIFY_CENTER);
    st.gap = Some(6.0);
    st.padding = Some([7.0, 12.0, 7.0, 12.0]);
    st.radius = Some(6.0);
    st.background = Some(bg);
    if bg == BG_PILL || bg == BG_CARD_ALT {
        st.border = Some((1.0, BORDER_SUBTLE));
    }
    st.pointer = true;
    let mut children = Vec::with_capacity(2);
    if let Some(ic) = b.icon(icon_path, 14.0, TEXT_PRIMARY) {
        children.push(ic);
    }
    children.push(text_styled(
        b,
        SharedString::of(label),
        12.5,
        TEXT_PRIMARY,
        Some(WEIGHT_MEDIUM),
    ));
    b.div_box(Some(false), Some(&st), Some((key, elem_id)), children)
}

/// Compact icon-only button.
pub unsafe fn icon_only_button(
    b: &Builders,
    icon_path: &'static str,
    size: f32,
    icon_color: Hsla,
    key: u64,
    elem_id: &'static str,
    bg: Hsla,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.justify = Some(JUSTIFY_CENTER);
    st.padding = Some([6.0, 8.0, 6.0, 8.0]);
    st.radius = Some(6.0);
    st.background = Some(bg);
    if bg == BG_PILL || bg == BG_CARD_ALT {
        st.border = Some((1.0, BORDER_SUBTLE));
    }
    st.pointer = true;
    let children = match b.icon(icon_path, size, icon_color) {
        Some(ic) => vec![ic],
        None => Vec::new(),
    };
    b.div_box(Some(false), Some(&st), Some((key, elem_id)), children)
}

/// Selectable pill button with active and disabled states.
pub unsafe fn preset_pill(
    b: &Builders,
    label: String,
    active: bool,
    disabled: bool,
    key: u64,
    elem_id: &'static str,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.justify = Some(JUSTIFY_CENTER);
    st.padding = Some([6.0, 12.0, 6.0, 12.0]);
    st.radius = Some(6.0);
    st.background = Some(if active && !disabled { BG_ACCENT } else { BG_PILL });
    st.border = Some((1.0, if active && !disabled { BG_ACCENT } else { BORDER_SUBTLE }));
    st.pointer = !disabled;
    b.div_box(
        Some(false),
        Some(&st),
        if disabled { None } else { Some((key, elem_id)) },
        vec![text_styled(
            b,
            SharedString::from_owned(label),
            12.0,
            if disabled { TEXT_MUTED } else { TEXT_PRIMARY },
            Some(if active { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM }),
        )],
    )
}

/// Radio-style option row with optional checkmark icon when selected.
pub unsafe fn option_row(
    b: &Builders,
    label: &'static str,
    selected: bool,
    disabled: bool,
    key: u64,
    elem_id: &'static str,
) -> AnySlot {
    let mut row_st = Style::row();
    row_st.align = Some(ALIGN_CENTER);
    row_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    row_st.padding = Some([10.0, 14.0, 10.0, 14.0]);
    row_st.radius = Some(6.0);
    row_st.background = Some(if selected { BG_CARD_ALT } else { BG_INPUT });
    row_st.border = Some((
        1.0,
        if selected && !disabled {
            BG_ACCENT
        } else {
            BORDER_SUBTLE
        },
    ));
    row_st.pointer = !disabled;

    let fg = if disabled {
        TEXT_MUTED
    } else if selected {
        TEXT_PRIMARY
    } else {
        TEXT_MUTED
    };

    let mut children = vec![text_styled(
        b,
        SharedString::of(label),
        13.0,
        fg,
        Some(if selected { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM }),
    )];
    if selected {
        if let Some(ic) = b.icon(
            "icons/CheckmarkSmallBold.svg",
            15.0,
            if disabled { TEXT_MUTED } else { BG_ACCENT },
        ) {
            children.push(ic);
        }
    }
    b.div_box(
        Some(false),
        Some(&row_st),
        if disabled { None } else { Some((key, elem_id)) },
        children,
    )
}

/// Definition for one tab inside `segmented_tabs`.
pub struct SegmentedTab {
    pub icon_path: &'static str,
    pub label: &'static str,
    pub active: bool,
    pub key: u64,
    pub elem_id: &'static str,
}

/// Segmented control bar (used in subview headers such as MessageLogger & Notifications).
pub unsafe fn segmented_tabs(b: &Builders, tabs: &[SegmentedTab]) -> AnySlot {
    let mut seg_st = Style::row();
    seg_st.gap = Some(4.0);
    seg_st.padding = Some([3.0, 3.0, 3.0, 3.0]);
    seg_st.radius = Some(8.0);
    seg_st.background = Some(BG_INPUT);
    seg_st.border = Some((1.0, BORDER_SUBTLE));

    let items = tabs
        .iter()
        .map(|tab| {
            let mut st = Style::row();
            st.align = Some(ALIGN_CENTER);
            st.justify = Some(JUSTIFY_CENTER);
            st.gap = Some(6.0);
            st.padding = Some([6.0, 12.0, 6.0, 12.0]);
            st.radius = Some(6.0);
            st.background = Some(if tab.active { BG_ACCENT } else { BG_INPUT });
            st.pointer = true;
            let fg = if tab.active { TEXT_PRIMARY } else { TEXT_MUTED };
            let mut children = Vec::with_capacity(2);
            if let Some(ic) = b.icon(tab.icon_path, 14.0, fg) {
                children.push(ic);
            }
            children.push(text_styled(
                b,
                SharedString::of(tab.label),
                12.0,
                fg,
                Some(if tab.active { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM }),
            ));
            b.div_box(Some(false), Some(&st), Some((tab.key, tab.elem_id)), children)
        })
        .collect();

    b.div_box(Some(false), Some(&seg_st), None, items)
}
