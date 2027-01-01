//! Reusable interactive controls: checkboxes, buttons, pills, option rows, and segmented tabs.

use super::super::gpui::{AnySlot, Builders, SharedString};
use super::super::style::{Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_SPACE_BETWEEN};
use super::text::text_styled;
use super::tokens::{current_palette, text_on_bg, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};

/// Custom-drawn `16×16` GPUI checkbox supporting checked, indeterminate,
/// and unchecked states without relying on Discord's native Switch animation cache.
pub unsafe fn checkbox(
    b: &Builders,
    checked: bool,
    indeterminate: bool,
    click: Option<(u64, &'static str)>,
) -> AnySlot {
    let p = current_palette();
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
        box_st.background = Some(p.bg_accent);
        box_st.border = Some((1.5, p.bg_accent));
    } else if indeterminate {
        box_st.background = Some(p.bg_warn_btn);
        box_st.border = Some((1.5, p.border_warn));
    } else {
        box_st.background = Some(p.bg_input);
        box_st.border = Some((1.5, p.border_subtle));
    }
    let mark = if checked {
        b.icon("icons/CheckmarkSmallBold.svg", 12.0, p.text_on_accent)
            .into_iter()
            .collect()
    } else if indeterminate {
        b.icon("icons/Minus.svg", 12.0, p.text_on_accent)
            .into_iter()
            .collect()
    } else {
        Vec::new()
    };
    b.div_box(Some(false), Some(&box_st), click, mark)
}

fn resolve_button_style_and_fg(bg: Hsla, padding: [f32; 4], gap: Option<f32>) -> (Style, Hsla) {
    let p = current_palette();
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.justify = Some(JUSTIFY_CENTER);
    st.gap = gap;
    st.padding = Some(padding);
    st.radius = Some(6.0);
    st.background = Some(bg);
    if bg == p.bg_pill || bg == p.bg_card_alt {
        st.border = Some((1.0, p.border_subtle));
    }
    st.pointer = true;
    let fg = if bg == p.bg_pill || bg == p.bg_card_alt || bg == p.bg_input || bg == p.bg_card {
        if (p.is_light && bg.l > 0.55) || (!p.is_light && bg.l <= 0.55) {
            p.text_primary
        } else {
            text_on_bg(bg)
        }
    } else {
        text_on_bg(bg)
    };
    (st, fg)
}

/// Standard button with text label.
pub unsafe fn button(
    b: &Builders,
    label: SharedString,
    key: u64,
    elem_id: &'static str,
    bg: Hsla,
) -> AnySlot {
    let (st, fg) = resolve_button_style_and_fg(bg, [7.0, 14.0, 7.0, 14.0], None);
    let txt = text_styled(b, label, 12.5, fg, Some(WEIGHT_MEDIUM));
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
    let (st, fg) = resolve_button_style_and_fg(bg, [7.0, 12.0, 7.0, 12.0], Some(6.0));
    let mut children = Vec::with_capacity(2);
    if let Some(ic) = b.icon(icon_path, 14.0, fg) {
        children.push(ic);
    }
    children.push(text_styled(
        b,
        SharedString::of(label),
        12.5,
        fg,
        Some(WEIGHT_MEDIUM),
    ));
    b.div_box(Some(false), Some(&st), Some((key, elem_id)), children)
}

/// Compact 24x24 icon step button used in RGB and Theme Studio slider rows.
pub unsafe fn step_icon_button(
    b: &Builders,
    key: u64,
    icon_path: &'static str,
    elem_id: &'static str,
) -> AnySlot {
    let p = current_palette();
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.justify = Some(JUSTIFY_CENTER);
    st.width = Some(Length::Px(24.0));
    st.height = Some(Length::Px(24.0));
    st.min_width = Some(Length::Px(24.0));
    st.min_height = Some(Length::Px(24.0));
    st.radius = Some(6.0);
    st.background = Some(p.bg_input);
    st.border = Some((1.0, p.border_subtle));
    st.pointer = true;
    let children = b.icon(icon_path, 12.0, p.text_primary).into_iter().collect();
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
    let p = current_palette();
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.justify = Some(JUSTIFY_CENTER);
    st.padding = Some([6.0, 8.0, 6.0, 8.0]);
    st.radius = Some(6.0);
    st.background = Some(bg);
    if bg == p.bg_pill || bg == p.bg_card_alt {
        st.border = Some((1.0, p.border_subtle));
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
    let p = current_palette();
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.justify = Some(JUSTIFY_CENTER);
    st.padding = Some([6.0, 12.0, 6.0, 12.0]);
    st.radius = Some(6.0);
    let is_on = active && !disabled;
    st.background = Some(if is_on { p.bg_accent } else { p.bg_pill });
    st.border = Some((1.0, if is_on { p.bg_accent } else { p.border_subtle }));
    st.pointer = !disabled;
    let fg = if disabled {
        p.text_muted
    } else if is_on {
        p.text_on_accent
    } else {
        p.text_primary
    };
    b.div_box(
        Some(false),
        Some(&st),
        if disabled { None } else { Some((key, elem_id)) },
        vec![text_styled(
            b,
            SharedString::from_owned(label),
            12.0,
            fg,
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
    let p = current_palette();
    let mut row_st = Style::row();
    row_st.align = Some(ALIGN_CENTER);
    row_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    row_st.padding = Some([10.0, 14.0, 10.0, 14.0]);
    row_st.radius = Some(6.0);
    row_st.background = Some(if selected { p.bg_card_alt } else { p.bg_input });
    row_st.border = Some((
        1.0,
        if selected && !disabled {
            p.bg_accent
        } else {
            p.border_subtle
        },
    ));
    row_st.pointer = !disabled;

    let fg = if disabled {
        p.text_muted
    } else if selected {
        p.text_primary
    } else {
        p.text_muted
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
            if disabled { p.text_muted } else { p.bg_accent },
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
    let p = current_palette();
    let mut seg_st = Style::row();
    seg_st.gap = Some(4.0);
    seg_st.padding = Some([3.0, 3.0, 3.0, 3.0]);
    seg_st.radius = Some(8.0);
    seg_st.background = Some(p.bg_input);
    seg_st.border = Some((1.0, p.border_subtle));

    let items = tabs
        .iter()
        .map(|tab| {
            let mut st = Style::row();
            st.align = Some(ALIGN_CENTER);
            st.justify = Some(JUSTIFY_CENTER);
            st.gap = Some(6.0);
            st.padding = Some([6.0, 12.0, 6.0, 12.0]);
            st.radius = Some(6.0);
            st.background = Some(if tab.active { p.bg_accent } else { p.bg_input });
            st.pointer = true;
            let fg = if tab.active { p.text_on_accent } else { p.text_muted };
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
