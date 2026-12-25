//! Shared Discord-like palette and typography tokens for embedded GPUI UI.

use super::super::style::Hsla;

pub const BG_CARD: Hsla = Hsla { h: 0.63, s: 0.06, l: 0.145, a: 1.0 }; // #232428
pub const BG_CARD_ALT: Hsla = Hsla { h: 0.63, s: 0.06, l: 0.17, a: 1.0 }; // #292b2f
pub const BG_INPUT: Hsla = Hsla { h: 0.63, s: 0.06, l: 0.10, a: 1.0 }; // #18191c
pub const BG_ACCENT: Hsla = Hsla { h: 0.65, s: 0.86, l: 0.65, a: 1.0 }; // #5865f2
pub const BG_DANGER: Hsla = Hsla { h: 0.0, s: 0.72, l: 0.50, a: 1.0 }; // #da373c
pub const BG_SUCCESS: Hsla = Hsla { h: 0.39, s: 0.64, l: 0.32, a: 1.0 }; // #248046
pub const BG_PILL: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.23, a: 1.0 }; // #383a40
pub const BG_WARN_BTN: Hsla = Hsla { h: 0.11, s: 0.82, l: 0.46, a: 1.0 };
pub const BORDER_SUBTLE: Hsla = Hsla { h: 0.62, s: 0.05, l: 0.22, a: 1.0 }; // #35373d
pub const BORDER_WARN: Hsla = Hsla { h: 0.11, s: 0.86, l: 0.57, a: 1.0 };

pub const TEXT_PRIMARY: Hsla = Hsla { h: 0.60, s: 0.10, l: 0.95, a: 1.0 }; // #f2f3f5
pub const TEXT_MUTED: Hsla = Hsla { h: 0.60, s: 0.06, l: 0.60, a: 1.0 }; // #949ba4

pub const WEIGHT_MEDIUM: f32 = 500.0;
pub const WEIGHT_SEMIBOLD: f32 = 600.0;
pub const WEIGHT_BOLD: f32 = 700.0;
