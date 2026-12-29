//! Writes layout and colour into a GPUI `Div`'s `StyleRefinement`.
//!
//! PhoenixVencord implementation for Discord Phoenix 2.0.101652 (Windows x64),
//! designed from the observed field map in `local/notes/embedded-ui-2.0.101652.md`
//! (§3.2). No client style setter is called: each field is an unset tag followed
//! by its value at a fixed offset inside the 0x280-byte refinement. A write is
//! all-or-nothing: if any tag we intend to fill is not in its unset state the
//! refinement is left untouched (so a different client layout fails safe: the
//! element simply stays unstyled).

/// Unset value of a one-byte enum field.
pub const NO_ENUM: u8 = 0xff;
/// Unset value of a `u32` definite-length tag (`padding`, `gap`, border widths,
/// radii, font size).
const NO_DEFINITE: u32 = 0xffff_ffff;
/// Unset value of a `u32` length (`width`, `height`, `margin`, `inset`).
const NO_LENGTH: u32 = 0xffff_fffe;
/// Unset value of a `u32` optional scalar or colour tag (`Option<f32>`).
const NONE: u32 = 0;
const SOME: u32 = 1;
const PIXELS: u32 = 0;
const FRACTION: u32 = 2;
const AUTO: u32 = 0xffff_ffff;

/// Size of the refinement; alignment 8.
pub const SIZE: usize = 0x280;

// Field offsets in StyleRefinement (Phoenix 2.0.101652).
const FONT_WEIGHT: usize = 0x30;
const FONT_SIZE: usize = 0x38;
const STRIKE: usize = 0x40;
const STRIKE_THICKNESS: usize = 0x54;
const TEXT_COLOR: usize = 0x88;
const GROW: usize = 0xf0;
const SHRINK: usize = 0xf8;
const OPACITY: usize = 0x100;
const BORDER_WIDTHS: [usize; 4] = [0x110, 0x118, 0x120, 0x128];
const RADII: [usize; 4] = [0x130, 0x138, 0x140, 0x148];
const BACKGROUND: usize = 0x150;
const BACKGROUND_SPACE: usize = 0x154;
const BACKGROUND_COLOR: usize = 0x158;
const BACKGROUND_LEN: usize = 0x48;
const PADDING: [usize; 4] = [0x198, 0x1a0, 0x1a8, 0x1b0];
const GAPS: [usize; 2] = [0x1b8, 0x1c0];
const INSETS: [usize; 4] = [0x1c8, 0x1d0, 0x1d8, 0x1e0];
const WIDTH: usize = 0x1e8;
const HEIGHT: usize = 0x1f0;
const MIN_WIDTH: usize = 0x1f8;
const MIN_HEIGHT: usize = 0x200;
const MAX_HEIGHT: usize = 0x210;
const MARGIN: [usize; 4] = [0x218, 0x220, 0x228, 0x230];
const BORDER_COLOR: usize = 0x250;
const OVERFLOW_X: usize = 0x270;
const OVERFLOW_Y: usize = 0x271;
const POSITION: usize = 0x275;
const WRAP: usize = 0x276;
const DISPLAY: usize = 0x277;
const DIRECTION: usize = 0x278;
const ALIGN: usize = 0x279;
const JUSTIFY: usize = 0x27c;
const CURSOR: usize = 0x27d;

// Default (unset) tags observed on this build.
const NO_ABSOLUTE: u32 = 2;
const NO_BACKGROUND: u32 = 2;
const NO_STRIKE: u32 = 2;
const NO_POSITION: u8 = 2;

// Enum encodings (GPUI 2.3.x on this build).
const FLEX: u8 = 1;
const WRAPPING: u8 = 1;
const POINTING: u8 = 5;
const SCROLL: u8 = 3;
const CLIP: u8 = 1;
const ABSOLUTE: u8 = 1;

/// `flex-direction`.
pub const ROW: u8 = 0;
pub const COLUMN: u8 = 1;
/// `align-items` values used by our pages.
pub const ALIGN_CENTER: u8 = 4;
/// `justify-content` values used by our pages.
pub const JUSTIFY_CENTER: u8 = 4;
pub const JUSTIFY_SPACE_BETWEEN: u8 = 6;
pub const JUSTIFY_END: u8 = 2;
/// Thin/light font weight (`FontWeight::THIN` = 100.0 / `FontWeight::LIGHT` = 300.0 in GPUI).
/// Requested for deleted message text styling (2026-12-23).
pub const WEIGHT_LIGHT: f32 = 300.0;
pub const WEIGHT_MEDIUM: f32 = 500.0;
pub const WEIGHT_SEMIBOLD: f32 = 600.0;
pub const WEIGHT_BOLD: f32 = 700.0;

/// An HSLA colour, each component 0.0..=1.0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsla {
    pub h: f32,
    pub s: f32,
    pub l: f32,
    pub a: f32,
}

impl Hsla {
    /// `0xRRGGBB` at opacity `a`.
    pub fn rgb(rgb: u32, a: f32) -> Hsla {
        let r = ((rgb >> 16) & 0xff) as f32 / 255.0;
        let g = ((rgb >> 8) & 0xff) as f32 / 255.0;
        let b = (rgb & 0xff) as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        let d = max - min;
        if d == 0.0 {
            return Hsla { h: 0.0, s: 0.0, l, a };
        }
        let s = d / (1.0 - (2.0 * l - 1.0).abs());
        let sixth = if max == r {
            ((g - b) / d).rem_euclid(6.0)
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        Hsla { h: sixth / 6.0, s: s.min(1.0), l, a }
    }

    /// `0xRRGGBBAA` packed RGBA.
    pub fn rgba(rgba: u32) -> Hsla {
        let rgb = rgba >> 8;
        let a = (rgba & 0xff) as f32 / 255.0;
        Hsla::rgb(rgb, a)
    }

    pub fn with_alpha(self, a: f32) -> Hsla {
        Hsla { a: a.clamp(0.0, 1.0), ..self }
    }

    fn parts(self) -> [f32; 4] {
        [self.h, self.s, self.l, self.a]
    }
}

/// A width/height/inset length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    Px(f32),
    Fraction(f32),
    Auto,
}

impl Length {
    fn encode(self) -> (u32, f32) {
        match self {
            Length::Px(px) => (PIXELS, px),
            Length::Fraction(f) => (FRACTION, f),
            Length::Auto => (AUTO, 0.0),
        }
    }
}

/// How to unset a tag.
#[derive(Clone, Copy)]
enum Unset {
    Byte(u8),
    Word(u32),
}

/// One field to write: its unset tag location, the unset value expected there,
/// where its bytes go and which bytes they are.
struct Field {
    tag_at: usize,
    unset: Unset,
    at: usize,
    bytes: Vec<u8>,
}

fn byte_field_unset(at: usize, unset: u8, value: u8) -> Field {
    Field { tag_at: at, unset: Unset::Byte(unset), at, bytes: vec![value] }
}

fn byte_field(at: usize, value: u8) -> Field {
    byte_field_unset(at, NO_ENUM, value)
}

fn word_field(tag_at: usize, unset: u32, at: usize, bytes: Vec<u8>) -> Field {
    Field { tag_at, unset: Unset::Word(unset), at, bytes }
}

/// `Option<T>` encoded as tag 1 followed by the value word(s).
fn some_words(at: usize, values: &[f32]) -> Field {
    let mut bytes = SOME.to_le_bytes().to_vec();
    for v in values {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    word_field(at, NONE, at, bytes)
}

/// A length: tag (`PIXELS`/`FRACTION`/`AUTO`) + `f32`.
fn length_field(at: usize, length: Length) -> Field {
    let (tag, value) = length.encode();
    let mut bytes = tag.to_le_bytes().to_vec();
    bytes.extend_from_slice(&value.to_le_bytes());
    word_field(at, NO_LENGTH, at, bytes)
}

/// A definite `PIXELS` length whose unset tag is `unset` (`NO_DEFINITE` for
/// padding/gap, `NO_ABSOLUTE` for border widths, radii and font size).
fn pixels_field(at: usize, unset: u32, px: f32) -> Field {
    let mut bytes = PIXELS.to_le_bytes().to_vec();
    bytes.extend_from_slice(&px.to_le_bytes());
    word_field(at, unset, at, bytes)
}

/// `style` to write on a `Div`. `None` leaves the client's default.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Style {
    pub flex: Option<u8>,
    pub wrap: bool,
    pub align: Option<u8>,
    pub justify: Option<u8>,
    pub grow: Option<f32>,
    pub shrink: Option<f32>,
    pub gap: Option<f32>,
    pub padding: Option<[f32; 4]>,
    pub margin: Option<[f32; 4]>,
    pub width: Option<Length>,
    pub height: Option<Length>,
    pub min_width: Option<Length>,
    pub min_height: Option<Length>,
    pub max_height: Option<Length>,
    pub scroll_y: bool,
    pub clip: bool,
    pub background: Option<Hsla>,
    pub border: Option<(f32, Hsla)>,
    pub radius: Option<f32>,
    pub corners: Option<[f32; 4]>,
    pub inset: Option<[Option<f32>; 4]>,
    pub text_color: Option<Hsla>,
    pub text_size: Option<f32>,
    pub font_weight: Option<f32>,
    pub opacity: Option<f32>,
    /// Native GPUI backdrop blur radius in px. Applied via Discord's
    /// `StyleRefinement::render_effects_mut` in `gpui.rs` (not inline in
    /// `StyleRefinement`'s 0x280-byte buffer).
    pub backdrop_blur: Option<f32>,
    pub strike: bool,
    pub pointer: bool,
}

impl Style {
    pub fn column() -> Style {
        Style { flex: Some(COLUMN), ..Style::default() }
    }

    pub fn row() -> Style {
        Style { flex: Some(ROW), ..Style::default() }
    }

    /// All the fields this style writes, in the order they are applied.
    fn fields(&self) -> Vec<Field> {
        let mut out = Vec::new();
        if let Some(dir) = self.flex {
            out.push(byte_field(DISPLAY, FLEX));
            out.push(byte_field(DIRECTION, dir));
        }
        if self.wrap {
            out.push(byte_field(WRAP, WRAPPING));
        }
        if let Some(a) = self.align {
            out.push(byte_field(ALIGN, a));
        }
        if let Some(j) = self.justify {
            out.push(byte_field(JUSTIFY, j));
        }
        if self.pointer {
            out.push(byte_field(CURSOR, POINTING));
        }
        if let Some(v) = self.grow {
            out.push(some_words(GROW, &[v]));
        }
        if let Some(v) = self.shrink {
            out.push(some_words(SHRINK, &[v]));
        }
        if self.strike {
            // `text-decoration-line` on (tag 0) with a 1.0 thickness; both
            // checks share the unset tag at STRIKE.
            out.push(words_tag(STRIKE, NO_STRIKE, 0));
            out.push(word_field(
                STRIKE,
                NO_STRIKE,
                STRIKE_THICKNESS,
                1.0f32.to_le_bytes().to_vec(),
            ));
        }
        if let Some(o) = self.opacity {
            out.push(some_words(OPACITY, &[o.clamp(0.0, 1.0)]));
        }
        if let Some(gap) = self.gap {
            for at in GAPS {
                out.push(pixels_field(at, NO_DEFINITE, gap));
            }
        }
        if let Some(p) = self.padding {
            // top, right, bottom, left
            for (at, v) in PADDING.into_iter().zip(p) {
                out.push(pixels_field(at, NO_DEFINITE, v));
            }
        }
        if let Some(m) = self.margin {
            for (at, v) in MARGIN.into_iter().zip(m) {
                out.push(length_field(at, Length::Px(v)));
            }
        }
        if let Some(inset) = self.inset {
            out.push(byte_field_unset(POSITION, NO_POSITION, ABSOLUTE));
            for (at, edge) in INSETS.into_iter().zip(inset) {
                if let Some(px) = edge {
                    out.push(length_field(at, Length::Px(px)));
                }
            }
        }
        if let Some(w) = self.width {
            out.push(length_field(WIDTH, w));
        }
        if let Some(w) = self.min_width {
            out.push(length_field(MIN_WIDTH, w));
        }
        if let Some(h) = self.min_height {
            out.push(length_field(MIN_HEIGHT, h));
        }
        if let Some(h) = self.max_height {
            out.push(length_field(MAX_HEIGHT, h));
        }
        if self.scroll_y {
            out.push(byte_field(OVERFLOW_Y, SCROLL));
        }
        if self.clip {
            out.push(byte_field(OVERFLOW_X, CLIP));
            if !self.scroll_y {
                out.push(byte_field(OVERFLOW_Y, CLIP));
            }
        }
        if let Some(h) = self.height {
            out.push(length_field(HEIGHT, h));
        }
        if let Some(bg) = self.background {
            // A solid fill (`Fill::Solid`): kind 0, space 0, colour at +8.
            let mut bytes = vec![0u8; BACKGROUND_LEN];
            let start = BACKGROUND_COLOR - BACKGROUND;
            for (i, part) in bg.parts().into_iter().enumerate() {
                let off = start + 4 * i;
                bytes[off..off + 4].copy_from_slice(&part.to_le_bytes());
            }
            out.push(word_field(BACKGROUND_SPACE, NO_BACKGROUND, BACKGROUND, bytes));
        }
        if let Some((width, color)) = self.border {
            for at in BORDER_WIDTHS {
                out.push(pixels_field(at, NO_ABSOLUTE, width));
            }
            out.push(some_words(BORDER_COLOR, &color.parts()));
        }
        if let Some(r) = self.radius {
            for at in RADII {
                out.push(pixels_field(at, NO_ABSOLUTE, r));
            }
        }
        if let Some(c) = self.corners {
            // top left, top right, bottom right, bottom left
            for (at, px) in RADII.into_iter().zip(c) {
                out.push(pixels_field(at, NO_ABSOLUTE, px));
            }
        }
        if let Some(c) = self.text_color {
            out.push(some_words(TEXT_COLOR, &c.parts()));
        }
        if let Some(px) = self.text_size {
            out.push(pixels_field(FONT_SIZE, NO_ABSOLUTE, px));
        }
        if let Some(w) = self.font_weight {
            out.push(some_words(FONT_WEIGHT, &[w]));
        }
        out
    }
}

fn words_tag(at: usize, unset: u32, tag: u32) -> Field {
    let bytes = tag.to_le_bytes().to_vec();
    word_field(at, unset, at, bytes)
}

/// Writes `style` into the refinement at `into`. Returns `false` (writing
/// nothing) when any tag to fill is not unset.
///
/// # Safety
/// `into` must point at a readable/writable 0x280-byte `StyleRefinement`.
pub unsafe fn write(into: *mut u8, style: &Style) -> bool {
    let fields = style.fields();
    let unset = fields.iter().all(|field| {
        let at = unsafe { into.add(field.tag_at) };
        match field.unset {
            Unset::Byte(want) => unsafe { at.read() == want },
            Unset::Word(want) => unsafe { at.cast::<u32>().read_unaligned() == want },
        }
    });
    if !unset {
        return false;
    }
    for field in &fields {
        if field.at + field.bytes.len() > SIZE {
            return false;
        }
        unsafe {
            std::ptr::copy_nonoverlapping(field.bytes.as_ptr(), into.add(field.at), field.bytes.len());
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fresh refinement with the client's default (unset) tags at every field
    /// this writer touches. For the test we only need the tags it checks.
    fn fresh() -> [u8; SIZE] {
        let mut buf = [0u8; SIZE];
        let put = |b: &mut [u8; SIZE], at: usize, v: u32| {
            b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        };
        put(&mut buf, FONT_WEIGHT, NONE);
        put(&mut buf, FONT_SIZE, NO_ABSOLUTE);
        put(&mut buf, STRIKE, NO_STRIKE);
        put(&mut buf, STRIKE_THICKNESS, 0);
        put(&mut buf, TEXT_COLOR, NONE);
        put(&mut buf, GROW, NONE);
        put(&mut buf, SHRINK, NONE);
        put(&mut buf, OPACITY, NONE);
        for at in BORDER_WIDTHS {
            put(&mut buf, at, NO_ABSOLUTE);
        }
        for at in RADII {
            put(&mut buf, at, NO_ABSOLUTE);
        }
        put(&mut buf, BACKGROUND_SPACE, NO_BACKGROUND);
        for at in PADDING {
            put(&mut buf, at, NO_DEFINITE);
        }
        for at in GAPS {
            put(&mut buf, at, NO_DEFINITE);
        }
        for at in INSETS {
            put(&mut buf, at, NO_LENGTH);
        }
        for at in [WIDTH, HEIGHT, MIN_WIDTH, MIN_HEIGHT, MAX_HEIGHT] {
            put(&mut buf, at, NO_LENGTH);
        }
        for at in MARGIN {
            put(&mut buf, at, NO_LENGTH);
        }
        put(&mut buf, BORDER_COLOR, NONE);
        for at in [DISPLAY, DIRECTION, ALIGN] {
            buf[at] = NO_ENUM;
        }
        buf[JUSTIFY] = NO_ENUM;
        buf[CURSOR] = NO_ENUM;
        buf[POSITION] = NO_POSITION;
        buf[WRAP] = NO_ENUM;
        buf[OVERFLOW_X] = NO_ENUM;
        buf[OVERFLOW_Y] = NO_ENUM;
        buf
    }

    #[test]
    fn writes_a_styled_column_card() {
        let mut buf = fresh();
        let style = Style {
            padding: Some([16.0; 4]),
            background: Some(Hsla::rgb(0x2b2d31, 1.0)),
            border: Some((1.0, Hsla::rgb(0x1e1f22, 1.0))),
            radius: Some(8.0),
            text_color: Some(Hsla::rgb(0xdbdee1, 1.0)),
            text_size: Some(14.0),
            font_weight: Some(WEIGHT_BOLD),
            ..Style::column()
        };
        assert!(unsafe { write(buf.as_mut_ptr(), &style) });
        assert_eq!(buf[DISPLAY], FLEX);
        assert_eq!(buf[DIRECTION], COLUMN);
        assert_eq!(&buf[PADDING[0]..PADDING[0] + 4], &PIXELS.to_le_bytes());
        assert_eq!(f32::from_le_bytes(buf[PADDING[0] + 4..PADDING[0] + 8].try_into().unwrap()), 16.0);
        // Solid background: kind 0, space 0, then HSLA.
        assert_eq!(&buf[BACKGROUND..BACKGROUND + 4], &0u32.to_le_bytes());
        assert_eq!(&buf[BACKGROUND_SPACE..BACKGROUND_SPACE + 4], &0u32.to_le_bytes());
        for (i, part) in Hsla::rgb(0x2b2d31, 1.0).parts().into_iter().enumerate() {
            let at = BACKGROUND_COLOR + 4 * i;
            assert_eq!(f32::from_le_bytes(buf[at..at + 4].try_into().unwrap()), part);
        }
        // Radius set on all corners.
        for at in RADII {
            assert_eq!(f32::from_le_bytes(buf[at + 4..at + 8].try_into().unwrap()), 8.0);
        }
        assert_eq!(buf[CURSOR], NO_ENUM);
    }

    #[test]
    fn writes_scroll_and_absolute_inset() {
        let mut buf = fresh();
        let style = Style {
            scroll_y: true,
            clip: true,
            inset: Some([Some(0.0); 4]),
            height: Some(Length::Fraction(1.0)),
            ..Style::column()
        };
        assert!(unsafe { write(buf.as_mut_ptr(), &style) });
        assert_eq!(buf[POSITION], ABSOLUTE);
        assert_eq!(buf[OVERFLOW_X], CLIP);
        assert_eq!(buf[OVERFLOW_Y], SCROLL);
        for at in INSETS {
            assert_eq!(&buf[at..at + 4], &PIXELS.to_le_bytes());
        }
    }

    #[test]
    fn refuses_to_touch_a_field_that_is_already_set() {
        let mut buf = fresh();
        buf[DIRECTION] = 0;
        let mut before = buf;
        let style = Style {
            padding: Some([8.0; 4]),
            ..Style::column()
        };
        assert!(!unsafe { write(buf.as_mut_ptr(), &style) });
        // Nothing written, not even the still-unset fields.
        for at in PADDING {
            assert_eq!(&buf[at..at + 4], &NO_DEFINITE.to_le_bytes());
        }
        before[PADDING[0]..PADDING[0] + 4].copy_from_slice(&buf[PADDING[0]..PADDING[0] + 4]);
        assert_eq!(buf, before);
    }

    #[test]
    fn pointer_cursor_and_flex_row() {
        let mut buf = fresh();
        let style = Style { pointer: true, gap: Some(8.0), ..Style::row() };
        assert!(unsafe { write(buf.as_mut_ptr(), &style) });
        assert_eq!(buf[DISPLAY], FLEX);
        assert_eq!(buf[DIRECTION], ROW);
        assert_eq!(buf[CURSOR], POINTING);
        for at in GAPS {
            assert_eq!(f32::from_le_bytes(buf[at + 4..at + 8].try_into().unwrap()), 8.0);
        }
    }

    #[test]
    fn hsla_round_trips_known_colours() {
        let red = Hsla::rgb(0xff0000, 0.5);
        assert!((red.h - 0.0).abs() < 1e-6);
        assert!((red.s - 1.0).abs() < 1e-6);
        assert!((red.l - 0.5).abs() < 1e-6);
        assert_eq!(red.a, 0.5);
        let blue = Hsla::rgb(0x0000ff, 1.0);
        assert!((blue.h - (2.0 / 3.0)).abs() < 1e-6);
    }
}
