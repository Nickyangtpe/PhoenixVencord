//! Gruvbox Material theme palette translated from `Vencord/Installer/gui/theme.go`
//! (GPL-3.0, Copyright (c) 2023 Vendicated and Vencord contributors).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn hex(v: u32) -> Self {
        Self {
            r: ((v >> 16) & 0xFF) as u8,
            g: ((v >> 8) & 0xFF) as u8,
            b: (v & 0xFF) as u8,
            a: 255,
        }
    }

    pub fn with_alpha(self, alpha: f32) -> Self {
        let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
        Self { a, ..self }
    }

    pub fn mix_black(self, amount: f32) -> Self {
        let k = (1.0 - amount).clamp(0.0, 1.0);
        Self {
            r: ((self.r as f32) * k).round() as u8,
            g: ((self.g as f32) * k).round() as u8,
            b: ((self.b as f32) * k).round() as u8,
            a: self.a,
        }
    }

    /// GDI+ ARGB u32 (`0xAARRGGBB`).
    pub fn to_argb(self) -> u32 {
        ((self.a as u32) << 24)
            | ((self.r as u32) << 16)
            | ((self.g as u32) << 8)
            | (self.b as u32)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeSource {
    System,
    Light,
    Dark,
}

impl ThemeSource {
    pub fn next(self) -> Self {
        match self {
            ThemeSource::System => ThemeSource::Light,
            ThemeSource::Light => ThemeSource::Dark,
            ThemeSource::Dark => ThemeSource::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemeSource::System => "System",
            ThemeSource::Light => "Light",
            ThemeSource::Dark => "Dark",
        }
    }

    pub fn is_dark(self) -> bool {
        match self {
            ThemeSource::Light => false,
            ThemeSource::Dark => true,
            ThemeSource::System => system_prefers_dark(),
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub bg0: Rgba,
    pub bg1: Rgba,
    pub bg_current: Rgba,
    pub bg3: Rgba,
    pub bg5: Rgba,
    pub bg_yellow: Rgba,
    pub bg_red: Rgba,
    pub fg0: Rgba,
    pub fg1: Rgba,
    pub border: Rgba,
    pub separator: Rgba,
    pub grey0: Rgba,
    pub grey1: Rgba,
    pub grey2: Rgba,
    pub purple: Rgba,
    pub red: Rgba,
    pub yellow: Rgba,
    pub green: Rgba,
    pub aqua: Rgba,
    pub blue: Rgba,
}

impl Palette {
    pub fn light() -> Self {
        let fg0 = Rgba::hex(0x654735);
        Self {
            is_dark: false,
            bg0: Rgba::hex(0xf9f5d7),
            bg1: Rgba::hex(0xf5edca),
            bg_current: Rgba::hex(0xf2e5bc),
            bg3: Rgba::hex(0xeee0b7),
            bg5: Rgba::hex(0xe2d2a8),
            bg_yellow: Rgba::hex(0xf6e5ad),
            bg_red: Rgba::hex(0xf0ddc3),
            fg0,
            fg1: Rgba::hex(0x4f3829),
            border: fg0.with_alpha(0.4),
            separator: fg0.with_alpha(0.145),
            grey0: Rgba::hex(0x928374),
            grey1: Rgba::hex(0x75685c),
            grey2: Rgba::hex(0x695e55),
            purple: Rgba::hex(0x875273),
            red: Rgba::hex(0xa83e3e),
            yellow: Rgba::hex(0x885408),
            green: Rgba::hex(0x566825),
            aqua: Rgba::hex(0x3c694c),
            blue: Rgba::hex(0x3e6872),
        }
    }

    pub fn dark() -> Self {
        let fg0 = Rgba::hex(0xd4be98);
        Self {
            is_dark: true,
            bg0: Rgba::hex(0x1d2021),
            bg1: Rgba::hex(0x282828),
            bg_current: Rgba::hex(0x32302f),
            bg3: Rgba::hex(0x3c3836),
            bg5: Rgba::hex(0x504944),
            bg_yellow: Rgba::hex(0x473c29),
            bg_red: Rgba::hex(0x442e2d),
            fg0,
            fg1: Rgba::hex(0xddc7a0),
            border: fg0.with_alpha(0.4),
            separator: fg0.with_alpha(0.145),
            grey0: Rgba::hex(0x7c6f64),
            grey1: Rgba::hex(0x918274),
            grey2: Rgba::hex(0xa79a83),
            purple: Rgba::hex(0xd3869b),
            red: Rgba::hex(0xea6962),
            yellow: Rgba::hex(0xd8a656),
            green: Rgba::hex(0xa8b665),
            aqua: Rgba::hex(0x89b481),
            blue: Rgba::hex(0x7caea3),
        }
    }

    pub fn for_source(source: ThemeSource) -> Self {
        if source.is_dark() {
            Self::dark()
        } else {
            Self::light()
        }
    }
}

/// Reads `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme`.
pub fn system_prefers_dark() -> bool {
    #[link(name = "advapi32")]
    extern "system" {
        fn RegGetValueW(
            hkey: isize,
            lp_sub_key: *const u16,
            lp_value: *const u16,
            dw_flags: u32,
            pdw_type: *mut u32,
            pv_data: *mut std::ffi::c_void,
            pcb_data: *mut u32,
        ) -> i32;
    }

    const HKEY_CURRENT_USER: isize = -2147483647; // 0x80000001
    const RRF_RT_REG_DWORD: u32 = 0x0000_0010;

    let sub_key: Vec<u16> =
        "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
            .encode_utf16()
            .collect();
    let val_name: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();
    let mut data: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            sub_key.as_ptr(),
            val_name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut data as *mut u32 as *mut std::ffi::c_void,
            &mut size,
        )
    };
    if rc == 0 {
        data == 0
    } else {
        true
    }
}

/// Requests Windows 10/11 immersive dark title bar when using the dark theme.
pub fn apply_window_theme(hwnd: *mut std::ffi::c_void, is_dark: bool) {
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: *mut std::ffi::c_void,
            dw_attribute: u32,
            pv_attribute: *const std::ffi::c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    let val: i32 = if is_dark { 1 } else { 0 };
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &val as *const i32 as *const std::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );
    }
}
