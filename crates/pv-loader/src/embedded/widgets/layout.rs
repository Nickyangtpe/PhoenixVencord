//! Reusable layout containers: cards, sections, notice banners, subview nav bars, and 2-column grids.

use super::super::gpui::{AnySlot, Builders, SharedString};
use super::super::style::{Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_SPACE_BETWEEN};
use super::controls::{icon_button, segmented_tabs, SegmentedTab};
use super::text::{label_text_bold, label_text_semibold, text_styled};
use super::tokens::current_palette;

/// Standard bordered card with title, optional body text, and optional wrapping action row.
pub unsafe fn card(
    b: &Builders,
    title: &'static str,
    body: Option<SharedString>,
    bg: Hsla,
    border: Hsla,
    extra: Vec<AnySlot>,
) -> AnySlot {
    let p = current_palette();
    let mut children = Vec::with_capacity(3);
    children.push(label_text_semibold(b, title, 15.0, p.text_primary));
    if let Some(body_ss) = body {
        children.push(text_styled(b, body_ss, 13.0, p.text_muted, None));
    }
    if !extra.is_empty() {
        let mut row_st = Style::row();
        row_st.wrap = true;
        row_st.gap = Some(8.0);
        children.push(b.div_box(Some(false), Some(&row_st), None, extra));
    }

    let mut card_st = Style::column();
    card_st.gap = Some(10.0);
    card_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
    card_st.radius = Some(10.0);
    card_st.clip = true;
    card_st.background = Some(bg);
    card_st.border = Some((1.0, border));
    b.div_box(Some(true), Some(&card_st), None, children)
}

/// Columnar section container with title, optional description, and stacked children.
pub unsafe fn section_card(
    b: &Builders,
    title: &'static str,
    body: Option<SharedString>,
    children: Vec<AnySlot>,
) -> AnySlot {
    let p = current_palette();
    let mut all = Vec::with_capacity(children.len() + 2);
    all.push(label_text_semibold(b, title, 14.5, p.text_primary));
    if let Some(ss) = body {
        all.push(text_styled(b, ss, 12.5, p.text_muted, None));
    }
    all.extend(children);
    let mut st = Style::column();
    st.gap = Some(10.0);
    st.padding = Some([16.0, 18.0, 16.0, 18.0]);
    st.radius = Some(12.0);
    st.clip = true;
    st.background = Some(p.bg_card);
    st.border = Some((1.0, p.border_subtle));
    b.div_box(Some(true), Some(&st), None, all)
}

/// Inline status/warning banner with accent border and background tint.
pub unsafe fn notice_banner(b: &Builders, text: String, accent: Hsla, bg: Hsla) -> AnySlot {
    let p = current_palette();
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.padding = Some([8.0, 12.0, 8.0, 12.0]);
    st.radius = Some(6.0);
    st.background = Some(bg);
    st.border = Some((1.0, accent));
    b.div_box(
        Some(false),
        Some(&st),
        None,
        vec![text_styled(
            b,
            SharedString::from_owned(text),
            12.0,
            p.text_primary,
            None,
        )],
    )
}

/// Subview header bar with back button, title, and right-aligned segmented tabs.
pub unsafe fn subview_nav_bar(
    b: &Builders,
    back_label: &'static str,
    back_key: u64,
    back_elem_id: &'static str,
    title_text: &'static str,
    tabs: &[SegmentedTab],
    bottom_pad: f32,
) -> AnySlot {
    let p = current_palette();
    let back_btn = icon_button(
        b,
        "icons/ArrowSmallLeft.svg",
        back_label,
        back_key,
        back_elem_id,
        p.bg_pill,
    );
    let title = label_text_bold(b, title_text, 16.0, p.text_primary);

    let mut left_st = Style::row();
    left_st.align = Some(ALIGN_CENTER);
    left_st.gap = Some(12.0);
    let left = b.div_box(Some(false), Some(&left_st), None, vec![back_btn, title]);

    let tab_bar = segmented_tabs(b, tabs);

    let mut bar_st = Style::row();
    bar_st.width = Some(Length::Fraction(1.0));
    bar_st.align = Some(ALIGN_CENTER);
    bar_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    if bottom_pad > 0.0 {
        bar_st.padding = Some([0.0, 0.0, bottom_pad, 0.0]);
    }
    b.div_box(Some(false), Some(&bar_st), None, vec![left, tab_bar])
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
