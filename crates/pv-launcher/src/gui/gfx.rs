//! Lightweight Win32 + GDI+ rendering helpers for the PhoenixVencord Installer GUI.
//!
//! Uses only OS-provided `gdiplus.dll` and `gdi32.dll` (zero external crate
//! dependencies). Loads embedded Inter TTF fonts via `AddFontMemResourceEx` and
//! renders crisp anti-aliased rounded rects, premultiplied BGRA icons, and
//! vector Material-style icons via GDI+ paths.

use super::theme::Rgba;
use std::ffi::c_void;
use std::ptr;

pub type GpGraphics = *mut c_void;
pub type GpBrush = *mut c_void;
pub type GpPen = *mut c_void;
pub type GpPath = *mut c_void;
pub type GpFontFamily = *mut c_void;
pub type GpFont = *mut c_void;
pub type GpStringFormat = *mut c_void;
pub type GpBitmap = *mut c_void;
pub type GpImage = *mut c_void;

const FONT_STYLE_REGULAR: i32 = 0;
const FONT_STYLE_BOLD: i32 = 1;
const UNIT_PIXEL: i32 = 2;
const SMOOTHING_MODE_ANTI_ALIAS: i32 = 4;
const TEXT_RENDERING_HINT_CLEAR_TYPE: i32 = 5;
const INTERPOLATION_MODE_HIGH_QUALITY_BICUBIC: i32 = 7;
const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E_200B;
const STRING_FORMAT_FLAGS_NO_WRAP: i32 = 0x0000_1000;
const STRING_TRIMMING_ELLIPSIS_CHARACTER: i32 = 3;
const FILL_MODE_ALTERNATE: i32 = 0;

pub const ALIGN_NEAR: i32 = 0;
pub const ALIGN_CENTER: i32 = 1;
pub const ALIGN_FAR: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectF {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: *mut c_void,
    suppress_background_thread: i32,
    suppress_external_codecs: i32,
}

#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(
        token: *mut usize,
        input: *const GdiplusStartupInput,
        output: *mut c_void,
    ) -> i32;
    fn GdiplusShutdown(token: usize);

    fn GdipCreateFromHDC(hdc: *mut c_void, graphics: *mut GpGraphics) -> i32;
    fn GdipDeleteGraphics(graphics: GpGraphics) -> i32;
    fn GdipSetSmoothingMode(graphics: GpGraphics, mode: i32) -> i32;
    fn GdipSetTextRenderingHint(graphics: GpGraphics, hint: i32) -> i32;
    fn GdipSetInterpolationMode(graphics: GpGraphics, mode: i32) -> i32;
    fn GdipGraphicsClear(graphics: GpGraphics, color: u32) -> i32;

    fn GdipCreateSolidFill(color: u32, brush: *mut GpBrush) -> i32;
    fn GdipDeleteBrush(brush: GpBrush) -> i32;
    fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut GpPen) -> i32;
    fn GdipDeletePen(pen: GpPen) -> i32;
    fn GdipSetPenStartCap(pen: GpPen, cap: i32) -> i32;
    fn GdipSetPenEndCap(pen: GpPen, cap: i32) -> i32;
    fn GdipSetPenLineJoin(pen: GpPen, join: i32) -> i32;

    fn GdipCreatePath(fill_mode: i32, path: *mut GpPath) -> i32;
    fn GdipDeletePath(path: GpPath) -> i32;
    fn GdipAddPathArc(
        path: GpPath,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        start_angle: f32,
        sweep_angle: f32,
    ) -> i32;
    fn GdipClosePathFigure(path: GpPath) -> i32;
    fn GdipFillPath(graphics: GpGraphics, brush: GpBrush, path: GpPath) -> i32;
    fn GdipDrawPath(graphics: GpGraphics, pen: GpPen, path: GpPath) -> i32;
    fn GdipFillRectangle(
        graphics: GpGraphics,
        brush: GpBrush,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> i32;
    fn GdipFillEllipse(
        graphics: GpGraphics,
        brush: GpBrush,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> i32;
    fn GdipDrawEllipse(
        graphics: GpGraphics,
        pen: GpPen,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> i32;
    fn GdipDrawArc(
        graphics: GpGraphics,
        pen: GpPen,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        start_angle: f32,
        sweep_angle: f32,
    ) -> i32;
    fn GdipDrawLine(
        graphics: GpGraphics,
        pen: GpPen,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    ) -> i32;
    fn GdipAddPathLine(path: GpPath, x1: f32, y1: f32, x2: f32, y2: f32) -> i32;
    fn GdipSetClipRect(
        graphics: GpGraphics,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        combine_mode: i32,
    ) -> i32;
    fn GdipResetClip(graphics: GpGraphics) -> i32;

    fn GdipNewPrivateFontCollection(collection: *mut *mut c_void) -> i32;
    fn GdipDeletePrivateFontCollection(collection: *mut *mut c_void) -> i32;
    fn GdipPrivateAddMemoryFont(
        collection: *mut c_void,
        memory: *const c_void,
        length: i32,
    ) -> i32;
    fn GdipCreateFontFamilyFromName(
        name: *const u16,
        collection: *mut c_void,
        family: *mut GpFontFamily,
    ) -> i32;
    fn GdipDeleteFontFamily(family: GpFontFamily) -> i32;
    fn GdipCreateFont(
        family: GpFontFamily,
        em_size: f32,
        style: i32,
        unit: i32,
        font: *mut GpFont,
    ) -> i32;
    fn GdipDeleteFont(font: GpFont) -> i32;

    fn GdipCreateStringFormat(
        flags: i32,
        language: u16,
        format: *mut GpStringFormat,
    ) -> i32;
    fn GdipDeleteStringFormat(format: GpStringFormat) -> i32;
    fn GdipSetStringFormatAlign(format: GpStringFormat, align: i32) -> i32;
    fn GdipSetStringFormatLineAlign(format: GpStringFormat, align: i32) -> i32;
    fn GdipSetStringFormatTrimming(format: GpStringFormat, trimming: i32) -> i32;
    fn GdipDrawString(
        graphics: GpGraphics,
        string: *const u16,
        length: i32,
        font: GpFont,
        layout_rect: *const RectF,
        string_format: GpStringFormat,
        brush: GpBrush,
    ) -> i32;
    fn GdipMeasureString(
        graphics: GpGraphics,
        string: *const u16,
        length: i32,
        font: GpFont,
        layout_rect: *const RectF,
        string_format: GpStringFormat,
        bounding_box: *mut RectF,
        codepoints_fitted: *mut i32,
        lines_filled: *mut i32,
    ) -> i32;

    fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        scan0: *mut u8,
        bitmap: *mut GpBitmap,
    ) -> i32;
    fn GdipDisposeImage(image: GpImage) -> i32;
    fn GdipDrawImageRect(
        graphics: GpGraphics,
        image: GpImage,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> i32;
}

pub struct GdiPlus {
    token: usize,
    font_collection: *mut c_void,
    pub inter_family: GpFontFamily,
    pub fallback_family: GpFontFamily,
    pub cjk_family: GpFontFamily,
    pub icon_bmp: GpBitmap,
    pub discord_bmp: GpBitmap,
}

fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn create_bgra_bitmap(raw: &'static [u8]) -> GpBitmap {
    if raw.len() < 8 {
        return ptr::null_mut();
    }
    let w = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]) as i32;
    let h = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]) as i32;
    if w <= 0 || h <= 0 || raw.len() < 8 + (w as usize) * (h as usize) * 4 {
        return ptr::null_mut();
    }
    let mut bmp: GpBitmap = ptr::null_mut();
    let ptr = raw[8..].as_ptr() as *mut u8;
    let rc = unsafe {
        GdipCreateBitmapFromScan0(w, h, w * 4, PIXEL_FORMAT_32BPP_PARGB, ptr, &mut bmp)
    };
    if rc == 0 {
        bmp
    } else {
        ptr::null_mut()
    }
}

fn create_system_font_family(names: &[&str]) -> GpFontFamily {
    for &name in names {
        let mut fam: GpFontFamily = ptr::null_mut();
        let w = wide_null(name);
        if unsafe { GdipCreateFontFamilyFromName(w.as_ptr(), ptr::null_mut(), &mut fam) } == 0
            && !fam.is_null()
        {
            return fam;
        }
    }
    ptr::null_mut()
}

fn contains_non_latin_glyphs(text: &str) -> bool {
    text.chars().any(|c| {
        let cp = c as u32;
        // CJK Unified Ideographs, Hiragana/Katakana, Hangul, CJK symbols/fullwidth, Cyrillic
        (0x0400..=0x04FF).contains(&cp)
            || (0x2E80..=0x9FFF).contains(&cp)
            || (0xAC00..=0xD7AF).contains(&cp)
            || (0xF900..=0xFAFF).contains(&cp)
            || (0xFE30..=0xFE4F).contains(&cp)
            || (0xFF00..=0xFFEF).contains(&cp)
    })
}

impl GdiPlus {
    pub fn init(
        lang: super::i18n::Lang,
        inter_regular: &'static [u8],
        inter_semibold: &'static [u8],
        icon_bgra: &'static [u8],
        discord_bgra: &'static [u8],
    ) -> Option<Self> {
        let mut token = 0usize;
        let input = GdiplusStartupInput {
            gdiplus_version: 1,
            debug_event_callback: ptr::null_mut(),
            suppress_background_thread: 0,
            suppress_external_codecs: 0,
        };
        if unsafe { GdiplusStartup(&mut token, &input, ptr::null_mut()) } != 0 {
            return None;
        }
        let mut font_collection: *mut c_void = ptr::null_mut();
        unsafe {
            GdipNewPrivateFontCollection(&mut font_collection);
            if !font_collection.is_null() {
                GdipPrivateAddMemoryFont(
                    font_collection,
                    inter_regular.as_ptr() as *const c_void,
                    inter_regular.len() as i32,
                );
                GdipPrivateAddMemoryFont(
                    font_collection,
                    inter_semibold.as_ptr() as *const c_void,
                    inter_semibold.len() as i32,
                );
            }
        }
        let mut inter_family: GpFontFamily = ptr::null_mut();
        let name = wide_null("Inter");
        if !font_collection.is_null() {
            unsafe {
                GdipCreateFontFamilyFromName(name.as_ptr(), font_collection, &mut inter_family);
            }
        }
        let fallback_family = create_system_font_family(&["Segoe UI", "Arial"]);
        if inter_family.is_null() {
            inter_family = fallback_family;
        }
        let cjk_family = match lang {
            super::i18n::Lang::ZhCn => create_system_font_family(&[
                "Microsoft YaHei UI",
                "Microsoft JhengHei UI",
                "Segoe UI",
            ]),
            super::i18n::Lang::Ja => create_system_font_family(&[
                "Yu Gothic UI",
                "Meiryo UI",
                "Microsoft JhengHei UI",
                "Segoe UI",
            ]),
            super::i18n::Lang::Ko => create_system_font_family(&[
                "Malgun Gothic",
                "Microsoft JhengHei UI",
                "Segoe UI",
            ]),
            super::i18n::Lang::Ru => create_system_font_family(&["Segoe UI", "Arial"]),
            _ => create_system_font_family(&[
                "Microsoft JhengHei UI",
                "Microsoft YaHei UI",
                "Meiryo UI",
                "Yu Gothic UI",
                "Malgun Gothic",
                "Segoe UI",
            ]),
        };
        let icon_bmp = create_bgra_bitmap(icon_bgra);
        let discord_bmp = create_bgra_bitmap(discord_bgra);
        Some(Self {
            token,
            font_collection,
            inter_family,
            fallback_family,
            cjk_family,
            icon_bmp,
            discord_bmp,
        })
    }

    pub fn set_lang(&mut self, lang: super::i18n::Lang) {
        let new_cjk = match lang {
            super::i18n::Lang::ZhCn => create_system_font_family(&[
                "Microsoft YaHei UI",
                "Microsoft JhengHei UI",
                "Segoe UI",
            ]),
            super::i18n::Lang::Ja => create_system_font_family(&[
                "Yu Gothic UI",
                "Meiryo UI",
                "Microsoft JhengHei UI",
                "Segoe UI",
            ]),
            super::i18n::Lang::Ko => create_system_font_family(&[
                "Malgun Gothic",
                "Microsoft JhengHei UI",
                "Segoe UI",
            ]),
            super::i18n::Lang::Ru => create_system_font_family(&["Segoe UI", "Arial"]),
            _ => create_system_font_family(&[
                "Microsoft JhengHei UI",
                "Microsoft YaHei UI",
                "Meiryo UI",
                "Yu Gothic UI",
                "Malgun Gothic",
                "Segoe UI",
            ]),
        };
        if !new_cjk.is_null() {
            unsafe {
                if !self.cjk_family.is_null()
                    && self.cjk_family != self.fallback_family
                    && self.cjk_family != self.inter_family
                {
                    GdipDeleteFontFamily(self.cjk_family);
                }
            }
            self.cjk_family = new_cjk;
        }
    }

    pub fn font_family(&self) -> GpFontFamily {
        if !self.inter_family.is_null() {
            self.inter_family
        } else {
            self.fallback_family
        }
    }

    pub fn cjk_font_family(&self) -> GpFontFamily {
        if !self.cjk_family.is_null() {
            self.cjk_family
        } else if !self.fallback_family.is_null() {
            self.fallback_family
        } else {
            self.inter_family
        }
    }
}

impl Drop for GdiPlus {
    fn drop(&mut self) {
        unsafe {
            if !self.icon_bmp.is_null() {
                GdipDisposeImage(self.icon_bmp);
            }
            if !self.discord_bmp.is_null() {
                GdipDisposeImage(self.discord_bmp);
            }
            if !self.inter_family.is_null() && self.inter_family != self.fallback_family {
                GdipDeleteFontFamily(self.inter_family);
            }
            if !self.cjk_family.is_null()
                && self.cjk_family != self.fallback_family
                && self.cjk_family != self.inter_family
            {
                GdipDeleteFontFamily(self.cjk_family);
            }
            if !self.fallback_family.is_null() {
                GdipDeleteFontFamily(self.fallback_family);
            }
            if !self.font_collection.is_null() {
                let mut fc = self.font_collection;
                GdipDeletePrivateFontCollection(&mut fc);
            }
            GdiplusShutdown(self.token);
        }
    }
}

pub struct Canvas {
    g: GpGraphics,
    font_family: GpFontFamily,
    cjk_font_family: GpFontFamily,
}

impl Canvas {
    pub fn from_hdc(
        hdc: *mut c_void,
        font_family: GpFontFamily,
        cjk_font_family: GpFontFamily,
    ) -> Option<Self> {
        let mut g: GpGraphics = ptr::null_mut();
        if unsafe { GdipCreateFromHDC(hdc, &mut g) } != 0 || g.is_null() {
            return None;
        }
        unsafe {
            GdipSetSmoothingMode(g, SMOOTHING_MODE_ANTI_ALIAS);
            GdipSetTextRenderingHint(g, TEXT_RENDERING_HINT_CLEAR_TYPE);
            GdipSetInterpolationMode(g, INTERPOLATION_MODE_HIGH_QUALITY_BICUBIC);
        }
        Some(Self {
            g,
            font_family,
            cjk_font_family,
        })
    }

    fn pick_family(&self, text: &str) -> GpFontFamily {
        let family = if contains_non_latin_glyphs(text) && !self.cjk_font_family.is_null() {
            self.cjk_font_family
        } else {
            self.font_family
        };
        if !text.is_empty() {
            // Keep CJK / Cyrillic lines crisp with system UI fonts (e.g. Microsoft JhengHei UI).
            let _ = family;
        }
        family
    }

    pub fn clear(&self, color: Rgba) {
        unsafe {
            GdipGraphicsClear(self.g, color.to_argb());
        }
    }

    pub fn set_clip(&self, rc: RectF) {
        unsafe {
            GdipSetClipRect(self.g, rc.x, rc.y, rc.w, rc.h, 0 /* CombineModeReplace */);
        }
    }

    pub fn reset_clip(&self) {
        unsafe {
            GdipResetClip(self.g);
        }
    }

    fn make_round_path(rc: RectF, radius: f32) -> GpPath {
        let mut path: GpPath = ptr::null_mut();
        unsafe {
            GdipCreatePath(FILL_MODE_ALTERNATE, &mut path);
            let r = radius.min(rc.w * 0.5).min(rc.h * 0.5).max(0.0);
            if r <= 0.1 {
                GdipAddPathLine(path, rc.x, rc.y, rc.x + rc.w, rc.y);
                GdipAddPathLine(path, rc.x + rc.w, rc.y, rc.x + rc.w, rc.y + rc.h);
                GdipAddPathLine(path, rc.x + rc.w, rc.y + rc.h, rc.x, rc.y + rc.h);
                GdipClosePathFigure(path);
            } else {
                let d = r * 2.0;
                GdipAddPathArc(path, rc.x, rc.y, d, d, 180.0, 90.0);
                GdipAddPathArc(path, rc.x + rc.w - d, rc.y, d, d, 270.0, 90.0);
                GdipAddPathArc(path, rc.x + rc.w - d, rc.y + rc.h - d, d, d, 0.0, 90.0);
                GdipAddPathArc(path, rc.x, rc.y + rc.h - d, d, d, 90.0, 90.0);
                GdipClosePathFigure(path);
            }
        }
        path
    }

    pub fn fill_rect(&self, rc: RectF, color: Rgba) {
        let mut brush: GpBrush = ptr::null_mut();
        unsafe {
            if GdipCreateSolidFill(color.to_argb(), &mut brush) == 0 {
                GdipFillRectangle(self.g, brush, rc.x, rc.y, rc.w, rc.h);
                GdipDeleteBrush(brush);
            }
        }
    }

    pub fn fill_round_rect(&self, rc: RectF, radius: f32, color: Rgba) {
        let path = Self::make_round_path(rc, radius);
        let mut brush: GpBrush = ptr::null_mut();
        unsafe {
            if GdipCreateSolidFill(color.to_argb(), &mut brush) == 0 {
                GdipFillPath(self.g, brush, path);
                GdipDeleteBrush(brush);
            }
            GdipDeletePath(path);
        }
    }

    pub fn stroke_round_rect(&self, rc: RectF, radius: f32, color: Rgba, width: f32) {
        let inset = width * 0.5;
        let inner = RectF::new(
            rc.x + inset,
            rc.y + inset,
            (rc.w - width).max(0.0),
            (rc.h - width).max(0.0),
        );
        let path = Self::make_round_path(inner, (radius - inset).max(0.0));
        let mut pen: GpPen = ptr::null_mut();
        unsafe {
            if GdipCreatePen1(color.to_argb(), width, UNIT_PIXEL, &mut pen) == 0 {
                GdipDrawPath(self.g, pen, path);
                GdipDeletePen(pen);
            }
            GdipDeletePath(path);
        }
    }

    pub fn fill_circle(&self, cx: f32, cy: f32, radius: f32, color: Rgba) {
        let mut brush: GpBrush = ptr::null_mut();
        unsafe {
            if GdipCreateSolidFill(color.to_argb(), &mut brush) == 0 {
                GdipFillEllipse(self.g, brush, cx - radius, cy - radius, radius * 2.0, radius * 2.0);
                GdipDeleteBrush(brush);
            }
        }
    }

    pub fn draw_spinner(&self, cx: f32, cy: f32, radius: f32, angle_deg: f32, track: Rgba, accent: Rgba) {
        let mut pen: GpPen = ptr::null_mut();
        unsafe {
            if GdipCreatePen1(track.to_argb(), 2.5, UNIT_PIXEL, &mut pen) == 0 {
                GdipDrawEllipse(self.g, pen, cx - radius, cy - radius, radius * 2.0, radius * 2.0);
                GdipDeletePen(pen);
            }
            if GdipCreatePen1(accent.to_argb(), 2.5, UNIT_PIXEL, &mut pen) == 0 {
                GdipSetPenStartCap(pen, 2 /* LineCapRound */);
                GdipSetPenEndCap(pen, 2 /* LineCapRound */);
                GdipDrawArc(
                    self.g,
                    pen,
                    cx - radius,
                    cy - radius,
                    radius * 2.0,
                    radius * 2.0,
                    angle_deg,
                    110.0,
                );
                GdipDeletePen(pen);
            }
        }
    }

    pub fn draw_image(&self, bmp: GpBitmap, rc: RectF) {
        if bmp.is_null() {
            return;
        }
        unsafe {
            GdipDrawImageRect(self.g, bmp, rc.x, rc.y, rc.w, rc.h);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_text(
        &self,
        text: &str,
        rc: RectF,
        size_px: f32,
        bold: bool,
        color: Rgba,
        h_align: i32,
        v_align: i32,
        single_line: bool,
    ) {
        let family = self.pick_family(text);
        if family.is_null() || text.is_empty() {
            return;
        }
        let style = if bold { FONT_STYLE_BOLD } else { FONT_STYLE_REGULAR };
        let flags = if single_line { STRING_FORMAT_FLAGS_NO_WRAP } else { 0 };
        let utf16: Vec<u16> = text.encode_utf16().collect();
        let mut font: GpFont = ptr::null_mut();
        let mut fmt: GpStringFormat = ptr::null_mut();
        let mut brush: GpBrush = ptr::null_mut();
        unsafe {
            if GdipCreateFont(family, size_px, style, UNIT_PIXEL, &mut font) != 0 {
                return;
            }
            if GdipCreateStringFormat(flags, 0, &mut fmt) == 0 {
                GdipSetStringFormatAlign(fmt, h_align);
                GdipSetStringFormatLineAlign(fmt, v_align);
                if single_line {
                    GdipSetStringFormatTrimming(fmt, STRING_TRIMMING_ELLIPSIS_CHARACTER);
                }
            }
            if GdipCreateSolidFill(color.to_argb(), &mut brush) == 0 {
                GdipDrawString(
                    self.g,
                    utf16.as_ptr(),
                    utf16.len() as i32,
                    font,
                    &rc,
                    fmt,
                    brush,
                );
                GdipDeleteBrush(brush);
            }
            if !fmt.is_null() {
                GdipDeleteStringFormat(fmt);
            }
            GdipDeleteFont(font);
        }
    }

    pub fn measure_text_width(&self, text: &str, size_px: f32, bold: bool) -> f32 {
        let family = self.pick_family(text);
        if family.is_null() || text.is_empty() {
            return 0.0;
        }
        let style = if bold { FONT_STYLE_BOLD } else { FONT_STYLE_REGULAR };
        let utf16: Vec<u16> = text.encode_utf16().collect();
        let mut font: GpFont = ptr::null_mut();
        let mut fmt: GpStringFormat = ptr::null_mut();
        let layout = RectF::new(0.0, 0.0, 4096.0, 128.0);
        let mut bounds = RectF::new(0.0, 0.0, 0.0, 0.0);
        unsafe {
            if GdipCreateFont(family, size_px, style, UNIT_PIXEL, &mut font) != 0 {
                return 0.0;
            }
            GdipCreateStringFormat(STRING_FORMAT_FLAGS_NO_WRAP, 0, &mut fmt);
            GdipMeasureString(
                self.g,
                utf16.as_ptr(),
                utf16.len() as i32,
                font,
                &layout,
                fmt,
                &mut bounds,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            if !fmt.is_null() {
                GdipDeleteStringFormat(fmt);
            }
            GdipDeleteFont(font);
        }
        bounds.w
    }

    fn make_pen(color: Rgba, width: f32) -> GpPen {
        let mut pen: GpPen = ptr::null_mut();
        unsafe {
            if GdipCreatePen1(color.to_argb(), width, UNIT_PIXEL, &mut pen) == 0 {
                GdipSetPenStartCap(pen, 2 /* Round */);
                GdipSetPenEndCap(pen, 2 /* Round */);
                GdipSetPenLineJoin(pen, 2 /* Round */);
                pen
            } else {
                ptr::null_mut()
            }
        }
    }

    fn draw_line(&self, pen: GpPen, x1: f32, y1: f32, x2: f32, y2: f32) {
        unsafe {
            GdipDrawLine(self.g, pen, x1, y1, x2, y2);
        }
    }

    /// Vector icons matching the Material icons used in `Vencord/Installer`.
    pub fn draw_icon(&self, name: &str, x: f32, y: f32, size: f32, color: Rgba) {
        let s = size / 24.0;
        let px = |v: f32| x + v * s;
        let py = |v: f32| y + v * s;
        let pen = Self::make_pen(color, (1.8 * s).max(1.2));
        if pen.is_null() {
            return;
        }
        unsafe {
            match name {
                "warning" => {
                    let mut path: GpPath = ptr::null_mut();
                    GdipCreatePath(FILL_MODE_ALTERNATE, &mut path);
                    GdipAddPathLine(path, px(12.0), py(3.5), px(21.0), py(19.5));
                    GdipAddPathLine(path, px(21.0), py(19.5), px(3.0), py(19.5));
                    GdipClosePathFigure(path);
                    GdipDrawPath(self.g, pen, path);
                    GdipDeletePath(path);
                    self.draw_line(pen, px(12.0), py(9.5), px(12.0), py(14.0));
                    self.fill_circle(px(12.0), py(17.0), 1.0 * s, color);
                }
                "expand_more" => {
                    self.draw_line(pen, px(6.5), py(9.5), px(12.0), py(15.0));
                    self.draw_line(pen, px(12.0), py(15.0), px(17.5), py(9.5));
                }
                "expand_less" => {
                    self.draw_line(pen, px(6.5), py(14.5), px(12.0), py(9.0));
                    self.draw_line(pen, px(12.0), py(9.0), px(17.5), py(14.5));
                }
                "contrast" => {
                    GdipDrawEllipse(self.g, pen, px(3.5), py(3.5), 17.0 * s, 17.0 * s);
                    let mut path: GpPath = ptr::null_mut();
                    GdipCreatePath(FILL_MODE_ALTERNATE, &mut path);
                    GdipAddPathArc(path, px(3.5), py(3.5), 17.0 * s, 17.0 * s, -90.0, 180.0);
                    GdipClosePathFigure(path);
                    let mut brush: GpBrush = ptr::null_mut();
                    if GdipCreateSolidFill(color.to_argb(), &mut brush) == 0 {
                        GdipFillPath(self.g, brush, path);
                        GdipDeleteBrush(brush);
                    }
                    GdipDeletePath(path);
                }
                "add" => {
                    self.draw_line(pen, px(12.0), py(5.5), px(12.0), py(18.5));
                    self.draw_line(pen, px(5.5), py(12.0), px(18.5), py(12.0));
                }
                "refresh" => {
                    GdipDrawArc(self.g, pen, px(4.5), py(4.5), 15.0 * s, 15.0 * s, -30.0, 300.0);
                    self.draw_line(pen, px(16.5), py(4.5), px(19.5), py(8.5));
                    self.draw_line(pen, px(19.5), py(8.5), px(15.0), py(9.0));
                }
                "check_circle" => {
                    GdipDrawEllipse(self.g, pen, px(3.0), py(3.0), 18.0 * s, 18.0 * s);
                    self.draw_line(pen, px(8.0), py(12.3), px(11.0), py(15.2));
                    self.draw_line(pen, px(11.0), py(15.2), px(16.5), py(9.2));
                }
                "error" => {
                    GdipDrawEllipse(self.g, pen, px(3.0), py(3.0), 18.0 * s, 18.0 * s);
                    self.draw_line(pen, px(12.0), py(7.5), px(12.0), py(13.0));
                    self.fill_circle(px(12.0), py(16.4), 1.0 * s, color);
                }
                "file_download" => {
                    self.draw_line(pen, px(12.0), py(4.0), px(12.0), py(15.0));
                    self.draw_line(pen, px(7.5), py(10.8), px(12.0), py(15.3));
                    self.draw_line(pen, px(16.5), py(10.8), px(12.0), py(15.3));
                    self.draw_line(pen, px(5.0), py(19.0), px(19.0), py(19.0));
                }
                "build" => {
                    self.draw_line(pen, px(7.0), py(17.5), px(14.5), py(10.0));
                    GdipDrawArc(self.g, pen, px(12.5), py(4.0), 7.5 * s, 7.5 * s, 130.0, 260.0);
                    self.fill_circle(px(6.5), py(18.0), 1.4 * s, color);
                }
                "delete" => {
                    self.draw_line(pen, px(5.0), py(7.0), px(19.0), py(7.0));
                    self.draw_line(pen, px(9.5), py(4.5), px(14.5), py(4.5));
                    let mut path: GpPath = ptr::null_mut();
                    GdipCreatePath(FILL_MODE_ALTERNATE, &mut path);
                    GdipAddPathLine(path, px(7.0), py(7.0), px(8.0), py(19.5));
                    GdipAddPathLine(path, px(8.0), py(19.5), px(16.0), py(19.5));
                    GdipAddPathLine(path, px(16.0), py(19.5), px(17.0), py(7.0));
                    GdipDrawPath(self.g, pen, path);
                    GdipDeletePath(path);
                }
                "folder_open" => {
                    let mut path: GpPath = ptr::null_mut();
                    GdipCreatePath(FILL_MODE_ALTERNATE, &mut path);
                    GdipAddPathLine(path, px(3.5), py(7.0), px(9.5), py(7.0));
                    GdipAddPathLine(path, px(9.5), py(7.0), px(11.5), py(9.2));
                    GdipAddPathLine(path, px(11.5), py(9.2), px(20.5), py(9.2));
                    GdipAddPathLine(path, px(20.5), py(9.2), px(20.5), py(18.5));
                    GdipAddPathLine(path, px(20.5), py(18.5), px(3.5), py(18.5));
                    GdipClosePathFigure(path);
                    GdipDrawPath(self.g, pen, path);
                    GdipDeletePath(path);
                }
                "content_copy" => {
                    let back = RectF::new(px(5.0), py(4.0), 10.0 * s, 12.0 * s);
                    let front = RectF::new(px(9.0), py(8.0), 10.0 * s, 12.0 * s);
                    self.stroke_round_rect(back, 2.0 * s, color, (1.6 * s).max(1.1));
                    self.stroke_round_rect(front, 2.0 * s, color, (1.6 * s).max(1.1));
                }
                "open_in_new" => {
                    self.draw_line(pen, px(14.0), py(5.0), px(19.0), py(5.0));
                    self.draw_line(pen, px(19.0), py(5.0), px(19.0), py(10.0));
                    self.draw_line(pen, px(10.5), py(13.5), px(19.0), py(5.0));
                    let mut path: GpPath = ptr::null_mut();
                    GdipCreatePath(FILL_MODE_ALTERNATE, &mut path);
                    GdipAddPathLine(path, px(11.0), py(7.0), px(5.0), py(7.0));
                    GdipAddPathLine(path, px(5.0), py(7.0), px(5.0), py(19.0));
                    GdipAddPathLine(path, px(5.0), py(19.0), px(17.0), py(19.0));
                    GdipAddPathLine(path, px(17.0), py(19.0), px(17.0), py(13.0));
                    GdipDrawPath(self.g, pen, path);
                    GdipDeletePath(path);
                }
                "play" => {
                    let mut path: GpPath = ptr::null_mut();
                    GdipCreatePath(FILL_MODE_ALTERNATE, &mut path);
                    GdipAddPathLine(path, px(8.0), py(6.0), px(18.0), py(12.0));
                    GdipAddPathLine(path, px(18.0), py(12.0), px(8.0), py(18.0));
                    GdipClosePathFigure(path);
                    let mut brush: GpBrush = ptr::null_mut();
                    if GdipCreateSolidFill(color.to_argb(), &mut brush) == 0 {
                        GdipFillPath(self.g, brush, path);
                        GdipDeleteBrush(brush);
                    }
                    GdipDeletePath(path);
                }
                "close" => {
                    self.draw_line(pen, px(6.5), py(6.5), px(17.5), py(17.5));
                    self.draw_line(pen, px(17.5), py(6.5), px(6.5), py(17.5));
                }
                _ => {}
            }
            GdipDeletePen(pen);
        }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            GdipDeleteGraphics(self.g);
        }
    }
}
