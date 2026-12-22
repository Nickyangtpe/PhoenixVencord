//! Reusable custom GPUI UI primitives shared by settings pages and modals.
//!
//! PhoenixVencord is not limited to Discord's native widgets: when native
//! controls lack the layout or state semantics we need (e.g. crisp checkboxes,
//! strict 50/50 equal-width grids, custom badges), draw them directly here.

use super::gpui::{AnySlot, Builders, SharedString};
use super::style::{Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER};

pub const TEXT_PRIMARY: Hsla = Hsla { h: 0.60, s: 0.11, l: 0.95, a: 1.0 }; // #f2f3f5
pub const TEXT_MUTED: Hsla = Hsla { h: 0.60, s: 0.06, l: 0.61, a: 1.0 }; // #949ba4
pub const BG_INPUT: Hsla = Hsla { h: 0.61, s: 0.07, l: 0.13, a: 1.0 }; // #1e1f22
pub const BG_ACCENT: Hsla = Hsla { h: 0.65, s: 0.85, l: 0.65, a: 1.0 }; // #5865f2
pub const BG_WARN_BTN: Hsla = Hsla { h: 0.10, s: 0.82, l: 0.44, a: 1.0 };
pub const BORDER_SUBTLE: Hsla = Hsla { h: 0.61, s: 0.06, l: 0.25, a: 1.0 }; // #3a3d45
pub const BORDER_WARN: Hsla = Hsla { h: 0.10, s: 0.85, l: 0.55, a: 1.0 };
pub const WEIGHT_SEMIBOLD: f32 = 600.0;

/// Renders a single line of text with explicit font size, color, and optional weight.
pub unsafe fn text_styled(
    b: &Builders,
    text: SharedString,
    size: f32,
    color: Hsla,
    weight: Option<f32>,
) -> AnySlot {
    let mut st = Style::default();
    st.text_size = Some(size);
    st.text_color = Some(color);
    st.font_weight = weight;
    b.div_box(None, Some(&st), None, vec![b.text(text)])
}

/// Custom-drawn `16×16` GPUI checkbox supporting checked (`✓`), indeterminate (`–`),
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
        vec![text_styled(
            b,
            SharedString::of("✓"),
            11.0,
            TEXT_PRIMARY,
            Some(WEIGHT_SEMIBOLD),
        )]
    } else if indeterminate {
        vec![text_styled(
            b,
            SharedString::of("–"),
            11.0,
            TEXT_PRIMARY,
            Some(WEIGHT_SEMIBOLD),
        )]
    } else {
        Vec::new()
    };
    b.div_box(Some(false), Some(&box_st), click, mark)
}

/// Compact pill badge with centered primary text.
pub unsafe fn badge(b: &Builders, text: String, bg: Hsla) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.padding = Some([4.0, 10.0, 4.0, 10.0]);
    st.radius = Some(10.0);
    st.background = Some(bg);
    let txt = text_styled(b, SharedString::from_owned(text), 12.0, TEXT_PRIMARY, None);
    b.div_box(Some(false), Some(&st), None, vec![txt])
}

/// Full-width 1px subtle horizontal divider.
pub unsafe fn divider(b: &Builders) -> AnySlot {
    let mut st = Style::default();
    st.width = Some(Length::Fraction(1.0));
    st.height = Some(Length::Px(1.0));
    st.background = Some(BORDER_SUBTLE);
    b.div_box(None, Some(&st), None, Vec::new())
}

/// Packs cards into strict 50/50 2-column rows, adding a matching half-width
/// spacer on an odd trailing item so left/right cards stay aligned.
pub unsafe fn equal_grid_2col(b: &Builders, cards: Vec<AnySlot>, gap: f32) -> Vec<AnySlot> {
    let mut grid_rows = Vec::new();
    let mut iter = cards.into_iter();
    while let Some(c1) = iter.next() {
        let mut pair = vec![c1];
        if let Some(c2) = iter.next() {
            pair.push(c2);
        } else {
            let mut sp = Style::default();
            sp.grow = Some(1.0);
            sp.shrink = Some(1.0);
            sp.width = Some(Length::Fraction(0.5));
            sp.min_width = Some(Length::Px(0.0));
            pair.push(b.div_box(None, Some(&sp), None, Vec::new()));
        }
        let mut r_st = Style::row();
        r_st.width = Some(Length::Fraction(1.0));
        r_st.min_width = Some(Length::Px(0.0));
        r_st.gap = Some(gap);
        grid_rows.push(b.div_box(Some(false), Some(&r_st), None, pair));
    }
    grid_rows
}

/// Applies the shared style properties for an equal-width 2-column cell card.
pub fn apply_grid_cell_style(st: &mut Style, height: Option<f32>) {
    st.grow = Some(1.0);
    st.shrink = Some(1.0);
    st.width = Some(Length::Fraction(0.5));
    st.min_width = Some(Length::Px(0.0));
    if let Some(h) = height {
        st.height = Some(Length::Px(h));
    }
}
