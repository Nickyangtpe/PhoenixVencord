//! Zero-copy D3D11VA + `ID3D11VideoProcessor` helper for Media Foundation.
//!
//! Creates a dedicated `ID3D11Device` with `D3D11_CREATE_DEVICE_VIDEO_SUPPORT`
//! and `ID3D10Multithread::SetMultithreadProtected(TRUE)`, wraps it in an
//! `IMFDXGIDeviceManager` for `IMFSourceReader` (`MF_SOURCE_READER_D3D_MANAGER`),
//! and uses `ID3D11VideoContext::VideoProcessorBlt` to perform GPU-accelerated
//! `NV12`/`P010` -> `BGRA` color conversion and scaling.
//!
//! Reference design: `docs/technical/zero-copy-d3d11-video-research.md`.

use std::ffi::c_void;
use std::ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Guid {
    pub d1: u32,
    pub d2: u16,
    pub d3: u16,
    pub d4: [u8; 8],
}

/// `MF_SOURCE_READER_D3D_MANAGER` = `{EC822DA2-E1E9-4B29-A0D8-563C719F5269}`
pub const MF_SOURCE_READER_D3D_MANAGER: Guid = Guid {
    d1: 0xEC82_2DA2,
    d2: 0xE1E9,
    d3: 0x4B29,
    d4: [0xA0, 0xD8, 0x56, 0x3C, 0x71, 0x9F, 0x52, 0x69],
};

/// `IID_ID3D10Multithread` = `{9B7E4E00-342C-4106-A19F-4F2704F689F0}`
const IID_ID3D10_MULTITHREAD: Guid = Guid {
    d1: 0x9B7E_4E00,
    d2: 0x342C,
    d3: 0x4106,
    d4: [0xA1, 0x9F, 0x4F, 0x27, 0x04, 0xF6, 0x89, 0xF0],
};

/// `IID_ID3D11VideoDevice` = `{10EC4D5B-975A-4689-B9E4-D0AAC30FE333}`
const IID_ID3D11_VIDEO_DEVICE: Guid = Guid {
    d1: 0x10EC_4D5B,
    d2: 0x975A,
    d3: 0x4689,
    d4: [0xB9, 0xE4, 0xD0, 0xAA, 0xC3, 0x0F, 0xE3, 0x33],
};

/// `IID_ID3D11VideoContext` = `{61F21C45-3C0E-4A74-9CEA-67100D9AD5E4}`
const IID_ID3D11_VIDEO_CONTEXT: Guid = Guid {
    d1: 0x61F2_1C45,
    d2: 0x3C0E,
    d3: 0x4A74,
    d4: [0x9C, 0xEA, 0x67, 0x10, 0x0D, 0x9A, 0xD5, 0xE4],
};

/// `IID_IMFDXGIBuffer` = `{E7174CFA-1C9E-48B1-8866-626226BFC258}`
const IID_IMF_DXGI_BUFFER: Guid = Guid {
    d1: 0xE717_4CFA,
    d2: 0x1C9E,
    d3: 0x48B1,
    d4: [0x88, 0x66, 0x62, 0x62, 0x26, 0xBF, 0xC2, 0x58],
};

/// `IID_ID3D11Texture2D` = `{6F15AAF2-D208-4E89-9AB4-489535D34F9C}`
const IID_ID3D11_TEXTURE2D: Guid = Guid {
    d1: 0x6F15_AAF2,
    d2: 0xD208,
    d3: 0x4E89,
    d4: [0x9A, 0xB4, 0x48, 0x95, 0x35, 0xD3, 0x4F, 0x9C],
};

const D3D_DRIVER_TYPE_HARDWARE: u32 = 1;
const D3D11_CREATE_DEVICE_BGRA_SUPPORT: u32 = 0x20;
const D3D11_CREATE_DEVICE_VIDEO_SUPPORT: u32 = 0x800;
const D3D11_SDK_VERSION: u32 = 7;

const D3D11_USAGE_DEFAULT: u32 = 0;
const D3D11_USAGE_STAGING: u32 = 3;
const D3D11_BIND_RENDER_TARGET: u32 = 0x20;
const D3D11_CPU_ACCESS_READ: u32 = 0x20000;
const DXGI_FORMAT_B8G8R8A8_UNORM: u32 = 87;
const D3D11_MAP_READ: u32 = 1;
const D3D11_VIDEO_PROCESSOR_FILTER_BRIGHTNESS: u32 = 0;
const D3D11_VIDEO_PROCESSOR_FILTER_CONTRAST: u32 = 1;
const D3D11_VIDEO_PROCESSOR_FILTER_SATURATION: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy)]
struct DxgiRational {
    numerator: u32,
    denominator: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct DxgiSampleDesc {
    count: u32,
    quality: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct D3d11Texture2DDesc {
    width: u32,
    height: u32,
    mip_levels: u32,
    array_size: u32,
    format: u32,
    sample_desc: DxgiSampleDesc,
    usage: u32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct D3d11VideoProcessorContentDesc {
    input_frame_format: u32,
    input_frame_rate: DxgiRational,
    input_width: u32,
    input_height: u32,
    output_frame_rate: DxgiRational,
    output_width: u32,
    output_height: u32,
    usage: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct D3d11VideoProcessorInputViewDesc {
    four_cc: u32,
    view_dimension: u32,
    mip_slice: u32,
    array_slice: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct D3d11VideoProcessorOutputViewDesc {
    view_dimension: u32,
    mip_slice: u32,
    _pad0: u32,
    _pad1: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct D3d11VideoProcessorStream {
    enable: i32,
    output_index: u32,
    input_frame_or_field: u32,
    past_frames: u32,
    future_frames: u32,
    past_surfaces: *mut *mut c_void,
    input_surface: *mut c_void,
    future_surfaces: *mut *mut c_void,
    past_surfaces_right: *mut *mut c_void,
    input_surface_right: *mut c_void,
    future_surfaces_right: *mut *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct D3d11MappedSubresource {
    p_data: *mut c_void,
    row_pitch: u32,
    depth_pitch: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct WinRect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(lpLibFileName: *const u16) -> *mut c_void;
    fn GetProcAddress(hModule: *mut c_void, lpProcName: *const u8) -> *mut c_void;
    fn GetCurrentProcessId() -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn EnumWindows(lp_enum_func: unsafe extern "system" fn(isize, isize) -> i32, l_param: isize) -> i32;
    fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
    fn IsWindowVisible(hwnd: isize) -> i32;
    fn GetWindowTextLengthW(hwnd: isize) -> i32;
}

unsafe extern "system" fn enum_self_hwnd_cb(hwnd: isize, lparam: isize) -> i32 {
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd as *mut c_void, &mut pid);
    if pid == GetCurrentProcessId() && IsWindowVisible(hwnd) != 0 && GetWindowTextLengthW(hwnd) > 0 {
        let out = lparam as *mut usize;
        *out = hwnd as usize;
        return 0;
    }
    1
}

pub(crate) fn find_self_main_hwnd() -> usize {
    let mut found: usize = 0;
    unsafe {
        let _ = EnumWindows(enum_self_hwnd_cb, (&raw mut found) as isize);
    }
    found
}

unsafe fn com_vtbl(obj: *mut c_void) -> *const usize {
    *(obj as *const *const usize)
}

unsafe fn com_release(obj: *mut c_void) {
    if !obj.is_null() {
        let rel: unsafe extern "system" fn(*mut c_void) -> u32 =
            std::mem::transmute(*com_vtbl(obj).add(2));
        let _ = rel(obj);
    }
}

unsafe fn com_qi(obj: *mut c_void, iid: &Guid, out: &mut *mut c_void) -> i32 {
    let qi: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32 =
        std::mem::transmute(*com_vtbl(obj).add(0));
    qi(obj, iid, out)
}

/// GPU video processor session backed by D3D11VA + `IMFDXGIDeviceManager`.
pub struct D3d11VideoSession {
    device: *mut c_void,
    ctx: *mut c_void,
    video_device: *mut c_void,
    video_ctx: *mut c_void,
    pub dxgi_manager: *mut c_void,
    vp_enum: *mut c_void,
    vp: *mut c_void,
    out_tex: *mut c_void,
    staging_tex: [*mut c_void; 2],
    staging_idx: usize,
    staging_primed: bool,
    out_view: *mut c_void,
    cur_in_w: u32,
    cur_in_h: u32,
    cur_out_w: u32,
    cur_out_h: u32,
}

unsafe impl Send for D3d11VideoSession {}

impl D3d11VideoSession {
    /// Creates a new D3D11 video-capable device and `IMFDXGIDeviceManager`.
    /// Returns `None` if D3D11 video support or `MFCreateDXGIDeviceManager` is unavailable.
    pub unsafe fn new() -> Option<Self> {
        let d3d11 = LoadLibraryW(crate::backdrop::wide_z("d3d11.dll").as_ptr());
        let mfplat = LoadLibraryW(crate::backdrop::wide_z("mfplat.dll").as_ptr());
        if d3d11.is_null() || mfplat.is_null() {
            return None;
        }
        let create_dev_sym = GetProcAddress(d3d11, b"D3D11CreateDevice\0".as_ptr());
        let create_mgr_sym = GetProcAddress(mfplat, b"MFCreateDXGIDeviceManager\0".as_ptr());
        if create_dev_sym.is_null() || create_mgr_sym.is_null() {
            return None;
        }
        let create_dev: unsafe extern "system" fn(
            *mut c_void,
            u32,
            *mut c_void,
            u32,
            *const u32,
            u32,
            u32,
            *mut *mut c_void,
            *mut u32,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(create_dev_sym);
        let create_mgr: unsafe extern "system" fn(*mut u32, *mut *mut c_void) -> i32 =
            std::mem::transmute(create_mgr_sym);

        let levels: [u32; 4] = [0xB100, 0xB000, 0xA100, 0xA000];
        let mut device: *mut c_void = ptr::null_mut();
        let mut ctx: *mut c_void = ptr::null_mut();
        let mut fl: u32 = 0;
        let hr = create_dev(
            ptr::null_mut(),
            D3D_DRIVER_TYPE_HARDWARE,
            ptr::null_mut(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
            levels.as_ptr(),
            levels.len() as u32,
            D3D11_SDK_VERSION,
            &mut device,
            &mut fl,
            &mut ctx,
        );
        if hr < 0 || device.is_null() || ctx.is_null() {
            crate::abi_log(format!("[d3d11-video] D3D11CreateDevice failed hr={hr:#x}"));
            return None;
        }

        // Enable multithread protection for Media Foundation decoder threads.
        let mut mt: *mut c_void = ptr::null_mut();
        if com_qi(ctx, &IID_ID3D10_MULTITHREAD, &mut mt) >= 0 && !mt.is_null() {
            let set_mt: unsafe extern "system" fn(*mut c_void, i32) -> i32 =
                std::mem::transmute(*com_vtbl(mt).add(5));
            let _ = set_mt(mt, 1);
            com_release(mt);
        }

        let mut video_device: *mut c_void = ptr::null_mut();
        let mut video_ctx: *mut c_void = ptr::null_mut();
        let vd_hr = com_qi(device, &IID_ID3D11_VIDEO_DEVICE, &mut video_device);
        let vc_hr = com_qi(ctx, &IID_ID3D11_VIDEO_CONTEXT, &mut video_ctx);
        if vd_hr < 0 || video_device.is_null() || vc_hr < 0 || video_ctx.is_null() {
            crate::abi_log(format!(
                "[d3d11-video] QI VideoDevice/VideoContext failed vd={vd_hr:#x} vc={vc_hr:#x}"
            ));
            com_release(video_ctx);
            com_release(video_device);
            com_release(ctx);
            com_release(device);
            return None;
        }

        let mut reset_token: u32 = 0;
        let mut dxgi_manager: *mut c_void = ptr::null_mut();
        let mgr_hr = create_mgr(&mut reset_token, &mut dxgi_manager);
        if mgr_hr < 0 || dxgi_manager.is_null() {
            crate::abi_log(format!(
                "[d3d11-video] MFCreateDXGIDeviceManager failed hr={mgr_hr:#x}"
            ));
            com_release(video_ctx);
            com_release(video_device);
            com_release(ctx);
            com_release(device);
            return None;
        }
        // IMFDXGIDeviceManager vtable:
        // 0=QI, 1=AddRef, 2=Release, 3=CloseDeviceHandle, 4=GetVideoService,
        // 5=LockDevice, 6=OpenDeviceHandle, 7=ResetDevice, 8=TestDevice, 9=UnlockDevice
        let reset_dev: unsafe extern "system" fn(*mut c_void, *mut c_void, u32) -> i32 =
            std::mem::transmute(*com_vtbl(dxgi_manager).add(7));
        let rd_hr = reset_dev(dxgi_manager, device, reset_token);
        if rd_hr < 0 {
            crate::abi_log(format!(
                "[d3d11-video] ResetDevice failed hr={rd_hr:#x}"
            ));
            com_release(dxgi_manager);
            com_release(video_ctx);
            com_release(video_device);
            com_release(ctx);
            com_release(device);
            return None;
        }

        crate::abi_log(format!(
            "[d3d11-video] initialized DXVA device fl={fl:#x}"
        ));
        Some(Self {
            device,
            ctx,
            video_device,
            video_ctx,
            dxgi_manager,
            vp_enum: ptr::null_mut(),
            vp: ptr::null_mut(),
            out_tex: ptr::null_mut(),
            staging_tex: [ptr::null_mut(); 2],
            staging_idx: 0,
            staging_primed: false,
            out_view: ptr::null_mut(),
            cur_in_w: 0,
            cur_in_h: 0,
            cur_out_w: 0,
            cur_out_h: 0,
        })
    }

    unsafe fn release_pipeline(&mut self) {
        com_release(self.out_view);
        self.out_view = ptr::null_mut();
        com_release(self.staging_tex[0]);
        com_release(self.staging_tex[1]);
        self.staging_tex = [ptr::null_mut(); 2];
        self.staging_idx = 0;
        self.staging_primed = false;
        com_release(self.out_tex);
        self.out_tex = ptr::null_mut();
        com_release(self.vp);
        self.vp = ptr::null_mut();
        com_release(self.vp_enum);
        self.vp_enum = ptr::null_mut();
    }

    unsafe fn ensure_pipeline(&mut self, in_w: u32, in_h: u32, out_w: u32, out_h: u32) -> bool {
        if self.cur_in_w == in_w
            && self.cur_in_h == in_h
            && self.cur_out_w == out_w
            && self.cur_out_h == out_h
            && !self.vp.is_null()
            && !self.out_view.is_null()
            && !self.staging_tex[0].is_null()
            && !self.staging_tex[1].is_null()
        {
            return true;
        }
        self.release_pipeline();

        let desc = D3d11VideoProcessorContentDesc {
            input_frame_format: 0, // PROGRESSIVE
            input_frame_rate: DxgiRational { numerator: 30, denominator: 1 },
            input_width: in_w,
            input_height: in_h,
            output_frame_rate: DxgiRational { numerator: 30, denominator: 1 },
            output_width: out_w,
            output_height: out_h,
            usage: 0, // PLAYBACK_NORMAL
        };
        // ID3D11VideoDevice::CreateVideoProcessorEnumerator (slot 10)
        let create_enum: unsafe extern "system" fn(
            *mut c_void,
            *const D3d11VideoProcessorContentDesc,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(*com_vtbl(self.video_device).add(10));
        let ce_hr = create_enum(self.video_device, &desc, &mut self.vp_enum);
        if ce_hr < 0 || self.vp_enum.is_null() {
            crate::abi_log(format!("[d3d11-video] CreateVideoProcessorEnumerator failed hr={ce_hr:#x}"));
            return false;
        }
        // ID3D11VideoDevice::CreateVideoProcessor (slot 4)
        let create_vp: unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            u32,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(*com_vtbl(self.video_device).add(4));
        let cv_hr = create_vp(self.video_device, self.vp_enum, 0, &mut self.vp);
        if cv_hr < 0 || self.vp.is_null() {
            crate::abi_log(format!("[d3d11-video] CreateVideoProcessor failed hr={cv_hr:#x}"));
            self.release_pipeline();
            return false;
        }

        // Create GPU render target texture for VideoProcessorBlt output (BGRA8)
        let rt_desc = D3d11Texture2DDesc {
            width: out_w,
            height: out_h,
            mip_levels: 1,
            array_size: 1,
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            sample_desc: DxgiSampleDesc { count: 1, quality: 0 },
            usage: D3D11_USAGE_DEFAULT,
            bind_flags: D3D11_BIND_RENDER_TARGET,
            cpu_access_flags: 0,
            misc_flags: 0,
        };
        // ID3D11Device::CreateTexture2D (slot 5)
        let create_tex: unsafe extern "system" fn(
            *mut c_void,
            *const D3d11Texture2DDesc,
            *const c_void,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(*com_vtbl(self.device).add(5));
        let ct_hr = create_tex(self.device, &rt_desc, ptr::null(), &mut self.out_tex);
        if ct_hr < 0 || self.out_tex.is_null() {
            crate::abi_log(format!("[d3d11-video] CreateTexture2D(out_tex) failed hr={ct_hr:#x}"));
            self.release_pipeline();
            return false;
        }

        let mut st_desc = rt_desc;
        st_desc.usage = D3D11_USAGE_STAGING;
        st_desc.bind_flags = 0;
        st_desc.cpu_access_flags = D3D11_CPU_ACCESS_READ;
        let st0_hr = create_tex(self.device, &st_desc, ptr::null(), &mut self.staging_tex[0]);
        let st1_hr = create_tex(self.device, &st_desc, ptr::null(), &mut self.staging_tex[1]);
        if st0_hr < 0
            || self.staging_tex[0].is_null()
            || st1_hr < 0
            || self.staging_tex[1].is_null()
        {
            crate::abi_log(format!("[d3d11-video] CreateTexture2D(staging) failed hr0={st0_hr:#x} hr1={st1_hr:#x}"));
            self.release_pipeline();
            return false;
        }

        // ID3D11VideoDevice::CreateVideoProcessorOutputView (slot 9)
        let ov_desc = D3d11VideoProcessorOutputViewDesc {
            view_dimension: 1, // TEXTURE2D
            mip_slice: 0,
            _pad0: 0,
            _pad1: 0,
        };
        let create_ov: unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *const D3d11VideoProcessorOutputViewDesc,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(*com_vtbl(self.video_device).add(9));
        let ov_hr = create_ov(
            self.video_device,
            self.out_tex,
            self.vp_enum,
            &ov_desc,
            &mut self.out_view,
        );
        if ov_hr < 0 || self.out_view.is_null() {
            crate::abi_log(format!("[d3d11-video] CreateVideoProcessorOutputView failed hr={ov_hr:#x}"));
            self.release_pipeline();
            return false;
        }

        self.cur_in_w = in_w;
        self.cur_in_h = in_h;
        self.cur_out_w = out_w;
        self.cur_out_h = out_h;
        true
    }

    /// Converts + scales a GPU-resident `ID3D11Texture2D` using `ID3D11VideoProcessorBlt`,
    /// optionally applying hardware brightness/contrast/saturation filters directly on the GPU.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn convert_dxgi_buffer_to_bgra_with_filters(
        &mut self,
        media_buf: *mut c_void,
        in_w: u32,
        in_h: u32,
        max_w: usize,
        max_h: usize,
        brightness: f32,
        contrast: f32,
        saturation: f32,
        out: &mut Vec<u8>,
    ) -> Option<(usize, usize)> {
        if media_buf.is_null() || in_w == 0 || in_h == 0 || max_w == 0 || max_h == 0 {
            return None;
        }
        let mut dxgi_buf: *mut c_void = ptr::null_mut();
        if com_qi(media_buf, &IID_IMF_DXGI_BUFFER, &mut dxgi_buf) < 0 || dxgi_buf.is_null() {
            return None;
        }
        // IMFDXGIBuffer::GetResource (slot 3) & GetSubresourceIndex (slot 4)
        let get_res: unsafe extern "system" fn(
            *mut c_void,
            *const Guid,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(*com_vtbl(dxgi_buf).add(3));
        let get_sub: unsafe extern "system" fn(*mut c_void, *mut u32) -> i32 =
            std::mem::transmute(*com_vtbl(dxgi_buf).add(4));
        let mut in_tex: *mut c_void = ptr::null_mut();
        let mut sub_idx: u32 = 0;
        let ok_res = get_res(dxgi_buf, &IID_ID3D11_TEXTURE2D, &mut in_tex) >= 0 && !in_tex.is_null();
        let _ = get_sub(dxgi_buf, &mut sub_idx);
        com_release(dxgi_buf);
        if !ok_res {
            return None;
        }

        let scale = (max_w as f32 / in_w as f32)
            .min(max_h as f32 / in_h as f32)
            .min(1.0);
        let out_w = ((in_w as f32 * scale).round() as u32).max(2) & !1;
        let out_h = ((in_h as f32 * scale).round() as u32).max(2) & !1;

        if !self.ensure_pipeline(in_w, in_h, out_w, out_h) {
            com_release(in_tex);
            return None;
        }

        let iv_desc = D3d11VideoProcessorInputViewDesc {
            four_cc: 0,
            view_dimension: 1, // TEXTURE2D
            mip_slice: 0,
            array_slice: sub_idx,
        };
        // ID3D11VideoDevice::CreateVideoProcessorInputView (slot 8)
        let create_iv: unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *const D3d11VideoProcessorInputViewDesc,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(*com_vtbl(self.video_device).add(8));
        let mut in_view: *mut c_void = ptr::null_mut();
        if create_iv(
            self.video_device,
            in_tex,
            self.vp_enum,
            &iv_desc,
            &mut in_view,
        ) < 0
            || in_view.is_null()
        {
            com_release(in_tex);
            return None;
        }

        let src_rect = WinRect { left: 0, top: 0, right: in_w as i32, bottom: in_h as i32 };
        let dst_rect = WinRect { left: 0, top: 0, right: out_w as i32, bottom: out_h as i32 };
        // SetStreamSourceRect (slot 30), SetStreamDestRect (slot 31),
        // VideoProcessorSetStreamFilter (slot 38), VideoProcessorBlt (slot 53)
        let set_src: unsafe extern "system" fn(*mut c_void, *mut c_void, u32, i32, *const WinRect) =
            std::mem::transmute(*com_vtbl(self.video_ctx).add(30));
        let set_dst: unsafe extern "system" fn(*mut c_void, *mut c_void, u32, i32, *const WinRect) =
            std::mem::transmute(*com_vtbl(self.video_ctx).add(31));
        let set_flt: unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32, i32, i32) =
            std::mem::transmute(*com_vtbl(self.video_ctx).add(38));
        set_src(self.video_ctx, self.vp, 0, 1, &src_rect);
        set_dst(self.video_ctx, self.vp, 0, 1, &dst_rect);
        let br_lvl = ((brightness.clamp(0.0, 2.0) - 1.0) * 100.0).round() as i32;
        let ct_lvl = ((contrast.clamp(0.0, 2.0) - 1.0) * 100.0).round() as i32;
        let sat_lvl = ((saturation.clamp(0.0, 2.0) - 1.0) * 100.0).round() as i32;
        set_flt(self.video_ctx, self.vp, 0, D3D11_VIDEO_PROCESSOR_FILTER_BRIGHTNESS, (br_lvl != 0) as i32, br_lvl);
        set_flt(self.video_ctx, self.vp, 0, D3D11_VIDEO_PROCESSOR_FILTER_CONTRAST, (ct_lvl != 0) as i32, ct_lvl);
        set_flt(self.video_ctx, self.vp, 0, D3D11_VIDEO_PROCESSOR_FILTER_SATURATION, (sat_lvl != 0) as i32, sat_lvl);

        let stream = D3d11VideoProcessorStream {
            enable: 1,
            output_index: 0,
            input_frame_or_field: 0,
            past_frames: 0,
            future_frames: 0,
            past_surfaces: ptr::null_mut(),
            input_surface: in_view,
            future_surfaces: ptr::null_mut(),
            past_surfaces_right: ptr::null_mut(),
            input_surface_right: ptr::null_mut(),
            future_surfaces_right: ptr::null_mut(),
        };
        let blt: unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            u32,
            u32,
            *const D3d11VideoProcessorStream,
        ) -> i32 = std::mem::transmute(*com_vtbl(self.video_ctx).add(53));
        let blt_hr = blt(self.video_ctx, self.vp, self.out_view, 0, 1, &stream);
        com_release(in_view);
        com_release(in_tex);
        if blt_hr < 0 {
            return None;
        }

        // CopyResource (slot 47) -> Map (slot 14) -> Unmap (slot 15)
        let copy_res: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) =
            std::mem::transmute(*com_vtbl(self.ctx).add(47));
        let map_fn: unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            u32,
            u32,
            u32,
            *mut D3d11MappedSubresource,
        ) -> i32 = std::mem::transmute(*com_vtbl(self.ctx).add(14));
        let unmap_fn: unsafe extern "system" fn(*mut c_void, *mut c_void, u32) =
            std::mem::transmute(*com_vtbl(self.ctx).add(15));
        // Double-buffered staging readback: queue CopyResource for the current
        // frame into `write_idx`, then map the PREVIOUS frame from `read_idx`
        // so the CPU never stalls waiting for the GPU VideoProcessorBlt.
        let write_idx = self.staging_idx;
        let read_idx = 1 - write_idx;
        self.staging_idx = read_idx;
        copy_res(self.ctx, self.staging_tex[write_idx], self.out_tex);
        let map_target = if self.staging_primed {
            self.staging_tex[read_idx]
        } else {
            self.staging_primed = true;
            self.staging_tex[write_idx]
        };

        let mut mapped = D3d11MappedSubresource {
            p_data: ptr::null_mut(),
            row_pitch: 0,
            depth_pitch: 0,
        };
        if map_fn(self.ctx, map_target, 0, D3D11_MAP_READ, 0, &mut mapped) < 0
            || mapped.p_data.is_null()
        {
            return None;
        }

        let row_bytes = (out_w as usize) * 4;
        let total = row_bytes * (out_h as usize);
        out.resize(total, 0);
        let sp = mapped.p_data as *const u8;
        let dp = out.as_mut_ptr();
        let pitch = mapped.row_pitch as usize;
        for y in 0..(out_h as usize) {
            ptr::copy_nonoverlapping(sp.add(y * pitch), dp.add(y * row_bytes), row_bytes);
        }
        unmap_fn(self.ctx, map_target, 0);
        Some((out_w as usize, out_h as usize))
    }
}

impl Drop for D3d11VideoSession {
    fn drop(&mut self) {
        unsafe {
            self.release_pipeline();
            com_release(self.dxgi_manager);
            com_release(self.video_ctx);
            com_release(self.video_device);
            com_release(self.ctx);
            com_release(self.device);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d3d11_video_session_initializes_or_fails_gracefully() {
        let sess = unsafe { D3d11VideoSession::new() };
        eprintln!("D3d11VideoSession::new() is_some={}", sess.is_some());
        if let Some(s) = sess {
            assert!(!s.dxgi_manager.is_null());
        }
    }
}
