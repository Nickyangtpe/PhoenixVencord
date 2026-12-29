//! Reusable text, badge, tag, and divider primitives.

use super::super::gpui::{AnySlot, Builders, SharedString};
use super::super::style::{Hsla, Length, Style, ALIGN_CENTER};
use super::tokens::{current_palette, text_on_bg, WEIGHT_BOLD, WEIGHT_SEMIBOLD};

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

pub unsafe fn label_text(b: &Builders, text: &'static str, size: f32, color: Hsla) -> AnySlot {
    text_styled(b, SharedString::of(text), size, color, None)
}

pub unsafe fn label_text_semibold(
    b: &Builders,
    text: &'static str,
    size: f32,
    color: Hsla,
) -> AnySlot {
    text_styled(b, SharedString::of(text), size, color, Some(WEIGHT_SEMIBOLD))
}

pub unsafe fn label_text_bold(b: &Builders, text: &'static str, size: f32, color: Hsla) -> AnySlot {
    text_styled(b, SharedString::of(text), size, color, Some(WEIGHT_BOLD))
}

/// Compact pill badge with centered primary text.
pub unsafe fn badge(b: &Builders, text: String, bg: Hsla) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.padding = Some([4.0, 10.0, 4.0, 10.0]);
    st.radius = Some(10.0);
    st.background = Some(bg);
    let txt = text_styled(b, SharedString::from_owned(text), 12.0, text_on_bg(bg), None);
    b.div_box(Some(false), Some(&st), None, vec![txt])
}

/// Compact rectangular status tag with custom background and foreground colors.
pub unsafe fn status_tag(b: &Builders, text: &'static str, bg: Hsla, fg: Hsla) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.padding = Some([2.0, 8.0, 2.0, 8.0]);
    st.radius = Some(4.0);
    st.background = Some(bg);
    b.div_box(
        Some(false),
        Some(&st),
        None,
        vec![text_styled(
            b,
            SharedString::of(text),
            11.0,
            fg,
            Some(WEIGHT_SEMIBOLD),
        )],
    )
}

/// Full-width 1px subtle horizontal divider.
pub unsafe fn divider(b: &Builders) -> AnySlot {
    let p = current_palette();
    let mut st = Style::default();
    st.width = Some(Length::Fraction(1.0));
    st.height = Some(Length::Px(1.0));
    st.background = Some(p.border_subtle);
    b.div_box(None, Some(&st), None, Vec::new())
}
