//! Background video audio playback (Media Foundation PCM + WinMM `waveOut`)
//! and Windows Core Audio (`IAudioSessionManager2` + `IAudioMeterInformation`)
//! detection of other applications currently producing sound.

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoBehaviorState {
    pub audio_enabled: bool,
    pub audio_volume: u8,
    /// `0` = keep playing & audio, `1` = mute audio only, `2` = pause video & audio.
    pub vc_behavior: u8,
    /// `0` = keep playing & audio, `1` = mute audio only, `2` = pause video & audio.
    pub other_audio_behavior: u8,
    /// `0` = never, `1` = minimized, `2` = unfocused or minimized.
    pub auto_pause_mode: u8,
    pub pause_on_vc_stream: bool,
}

impl Default for VideoBehaviorState {
    fn default() -> Self {
        Self {
            audio_enabled: false,
            audio_volume: 50,
            vc_behavior: 1,
            other_audio_behavior: 1,
            auto_pause_mode: 1,
            pause_on_vc_stream: false,
        }
    }
}

static BEHAVIOR_LOCK: OnceLock<Mutex<VideoBehaviorState>> = OnceLock::new();
static AUDIO_GEN: AtomicU64 = AtomicU64::new(0);
static OTHER_AUDIO_CACHED: AtomicBool = AtomicBool::new(false);
static OTHER_AUDIO_LAST_CHECK_MS: AtomicU64 = AtomicU64::new(0);
static OTHER_AUDIO_PROBE_IN_FLIGHT: AtomicBool = AtomicBool::new(false);
static AUDIO_SPEED_PCT: AtomicU8 = AtomicU8::new(100);
static AUDIO_PAUSED: AtomicBool = AtomicBool::new(false);
static AUDIO_SCRUBBING: AtomicBool = AtomicBool::new(false);
static AUDIO_VOLUME_PCT: AtomicU32 = AtomicU32::new(50);
static VIDEO_PTS_100NS: AtomicI64 = AtomicI64::new(0);
static VIDEO_SYNC_SEQ: AtomicU64 = AtomicU64::new(0);

fn behavior_lock() -> &'static Mutex<VideoBehaviorState> {
    BEHAVIOR_LOCK.get_or_init(|| Mutex::new(VideoBehaviorState::default()))
}

pub fn behavior_state() -> VideoBehaviorState {
    behavior_lock()
        .lock()
        .map(|g| *g)
        .unwrap_or_default()
}

pub fn set_behavior_state(f: impl FnOnce(&mut VideoBehaviorState)) {
    if let Ok(mut g) = behavior_lock().lock() {
        f(&mut g);
        AUDIO_VOLUME_PCT.store(g.audio_volume.min(100) as u32, Ordering::Release);
    }
}

pub fn set_playback_sync(paused: bool, speed_pct: u8) {
    AUDIO_PAUSED.store(paused, Ordering::Release);
    AUDIO_SPEED_PCT.store(speed_pct, Ordering::Release);
}

pub fn set_scrubbing(scrubbing: bool) {
    AUDIO_SCRUBBING.store(scrubbing, Ordering::Release);
}

pub fn update_video_pts(pts_100ns: i64) {
    VIDEO_PTS_100NS.store(pts_100ns.max(0), Ordering::Release);
}

pub fn notify_video_looped() {
    VIDEO_PTS_100NS.store(0, Ordering::Release);
    VIDEO_SYNC_SEQ.fetch_add(1, Ordering::AcqRel);
}

pub fn notify_video_seeked(pts_100ns: i64) {
    VIDEO_PTS_100NS.store(pts_100ns.max(0), Ordering::Release);
    VIDEO_SYNC_SEQ.fetch_add(1, Ordering::AcqRel);
}

pub fn sync_from_config(cfg: &pv_core::VideoBehaviorConfig) {
    set_behavior_state(|s| {
        s.audio_enabled = cfg.audio_enabled;
        s.audio_volume = cfg.audio_volume.min(100);
        s.vc_behavior = cfg.vc_behavior.min(2);
        s.other_audio_behavior = cfg.other_audio_behavior.min(2);
        s.auto_pause_mode = cfg.auto_pause_mode.min(2);
        s.pause_on_vc_stream = cfg.pause_on_vc_stream;
    });
    crate::video_backdrop::set_unfocused_low_fps(cfg.unfocused_low_fps);
    crate::backdrop::set_bg_fit(cfg.bg_fit);
}

fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// Returns `true` when at least one *other* process has an active Windows audio
/// session with audible peak level (`> 0.002`). Refreshed asynchronously on a
/// background thread every ~750ms so COM enumeration never stalls audio/video threads.
pub fn is_other_app_playing_audio() -> bool {
    let now = now_ms();
    let last = OTHER_AUDIO_LAST_CHECK_MS.load(Ordering::Acquire);
    if now.saturating_sub(last) >= 750
        && OTHER_AUDIO_PROBE_IN_FLIGHT
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    {
        OTHER_AUDIO_LAST_CHECK_MS.store(now, Ordering::Release);
        if std::thread::Builder::new()
            .name("pv-audio-probe".to_string())
            .spawn(|| {
                let playing = unsafe { probe_other_audio_sessions() };
                OTHER_AUDIO_CACHED.store(playing, Ordering::Release);
                OTHER_AUDIO_PROBE_IN_FLIGHT.store(false, Ordering::Release);
            })
            .is_err()
        {
            OTHER_AUDIO_PROBE_IN_FLIGHT.store(false, Ordering::Release);
        }
    }
    OTHER_AUDIO_CACHED.load(Ordering::Acquire)
}

/// Returns `(should_pause_video, should_mute_audio)` based on current behavior rules.
pub fn evaluate_suspension(
    user_paused: bool,
    finished_once: bool,
) -> (bool, bool) {
    let b = behavior_state();
    let sys_suspend = crate::embedded::pages::win32_input::should_suspend_video(b.auto_pause_mode);
    let in_vc = crate::gateway_hooks::is_in_voice_channel();
    let other_audio = if b.other_audio_behavior != 0 && b.audio_enabled {
        is_other_app_playing_audio()
    } else if b.other_audio_behavior == 2 {
        is_other_app_playing_audio()
    } else {
        false
    };

    let pause_video = user_paused
        || finished_once
        || sys_suspend
        || (in_vc && b.vc_behavior == 2)
        || (b.pause_on_vc_stream && crate::gateway_hooks::is_watching_vc_stream())
        || (other_audio && b.other_audio_behavior == 2);

    let mute_audio = pause_video
        || !b.audio_enabled
        || b.audio_volume == 0
        || AUDIO_SCRUBBING.load(Ordering::Acquire)
        || (in_vc && b.vc_behavior == 1)
        || (other_audio && b.other_audio_behavior == 1);

    (pause_video, mute_audio)
}

pub fn stop_audio() {
    AUDIO_GEN.fetch_add(1, Ordering::AcqRel);
}

pub fn start_audio_for_file(src_path: PathBuf) {
    let gen = AUDIO_GEN.fetch_add(1, Ordering::AcqRel) + 1;
    std::thread::Builder::new()
        .name("pv-video-audio".to_string())
        .spawn(move || audio_worker(gen, src_path))
        .ok();
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    d1: u32,
    d2: u16,
    d3: u16,
    d4: [u8; 8],
}

#[repr(C)]
struct PropVariant {
    vt: u16,
    w1: u16,
    w2: u16,
    w3: u16,
    val: i64,
    pad: i64,
}

#[repr(C)]
struct WaveFormatEx {
    w_format_tag: u16,
    n_channels: u16,
    n_samples_per_sec: u32,
    n_avg_bytes_per_sec: u32,
    n_block_align: u16,
    w_bits_per_sample: u16,
    cb_size: u16,
}

#[repr(C)]
struct WaveHdr {
    lp_data: *mut u8,
    dw_buffer_length: u32,
    dw_bytes_recorded: u32,
    dw_user: usize,
    dw_flags: u32,
    dw_loops: u32,
    lp_next: *mut c_void,
    reserved: usize,
}

const WAVE_FORMAT_PCM: u16 = 1;
const WHDR_DONE: u32 = 0x0000_0001;
const MF_VERSION: u32 = (0x0002 << 16) | 0x0070;
const MFSTARTUP_LITE: u32 = 1;
const MF_SOURCE_READER_FIRST_AUDIO_STREAM: u32 = 0xFFFF_FFFD;
const MF_SOURCE_READERF_ENDOFSTREAM: u32 = 0x0000_0002;
const VT_I8: u16 = 20;

const GUID_NULL: Guid = Guid {
    d1: 0,
    d2: 0,
    d3: 0,
    d4: [0; 8],
};
const MF_MT_MAJOR_TYPE: Guid = Guid {
    d1: 0x48eb_a18e,
    d2: 0xf8c9,
    d3: 0x4687,
    d4: [0xbf, 0x11, 0x0a, 0x74, 0xc9, 0xf9, 0x6a, 0x8f],
};
const MF_MT_SUBTYPE: Guid = Guid {
    d1: 0xf7e3_4c9a,
    d2: 0x42e8,
    d3: 0x4714,
    d4: [0xb7, 0x4b, 0xcb, 0x29, 0xd7, 0x2c, 0x35, 0xe5],
};
const MF_MEDIA_TYPE_AUDIO: Guid = Guid {
    d1: 0x7364_7561,
    d2: 0x0000,
    d3: 0x0010,
    d4: [0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71],
};
const MF_AUDIO_FORMAT_PCM: Guid = Guid {
    d1: 0x0000_0001,
    d2: 0x0000,
    d3: 0x0010,
    d4: [0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71],
};
const MF_MT_AUDIO_NUM_CHANNELS: Guid = Guid {
    d1: 0x37e4_8bf5,
    d2: 0x645e,
    d3: 0x4c5b,
    d4: [0x89, 0xde, 0xad, 0xa9, 0xe2, 0x9b, 0x69, 0x6a],
};
const MF_MT_AUDIO_SAMPLES_PER_SECOND: Guid = Guid {
    d1: 0x5faeeae7,
    d2: 0x0290,
    d3: 0x4c31,
    d4: [0x9e, 0x8a, 0xc5, 0x34, 0xf6, 0x8d, 0x9d, 0xba],
};
const MF_MT_AUDIO_BITS_PER_SAMPLE: Guid = Guid {
    d1: 0xf2de_b57f,
    d2: 0x40fa,
    d3: 0x4764,
    d4: [0xaa, 0x33, 0xed, 0x4f, 0x2d, 0x1f, 0xf6, 0x69],
};

// Core Audio GUIDs
const CLSID_MMDEVICE_ENUMERATOR: Guid = Guid {
    d1: 0xbcde_0395,
    d2: 0xe52f,
    d3: 0x467c,
    d4: [0x8e, 0x3d, 0xc4, 0x57, 0x92, 0x91, 0x69, 0x2e],
};
const IID_IMMDEVICE_ENUMERATOR: Guid = Guid {
    d1: 0xa956_64d2,
    d2: 0x9614,
    d3: 0x4f35,
    d4: [0xa7, 0x46, 0xde, 0x8d, 0xb6, 0x36, 0x17, 0xe6],
};
const IID_IAUDIO_SESSION_MANAGER2: Guid = Guid {
    d1: 0x77aa_99a0,
    d2: 0x1bd6,
    d3: 0x484f,
    d4: [0x8b, 0xc7, 0x2c, 0x65, 0x4c, 0x9a, 0x9b, 0x6f],
};
const IID_IAUDIO_SESSION_CONTROL2: Guid = Guid {
    d1: 0xbfb7_ff88,
    d2: 0x7239,
    d3: 0x4fc9,
    d4: [0x8f, 0xa2, 0x07, 0xc9, 0x50, 0xbe, 0x9c, 0x6d],
};
const IID_IAUDIO_METER_INFORMATION: Guid = Guid {
    d1: 0xc022_16f6,
    d2: 0x8c67,
    d3: 0x4b5b,
    d4: [0x9d, 0x00, 0xd0, 0x08, 0xe7, 0x3e, 0x00, 0x64],
};

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn GetCurrentProcessId() -> u32;
}

#[inline]
unsafe fn com_vtbl(obj: *mut c_void) -> *const *const c_void {
    *(obj as *const *const *const c_void)
}

#[inline]
unsafe fn com_release(obj: *mut c_void) {
    if !obj.is_null() {
        let rel: unsafe extern "system" fn(*mut c_void) -> u32 =
            std::mem::transmute(*com_vtbl(obj).add(2));
        rel(obj);
    }
}

#[inline]
unsafe fn com_qi(obj: *mut c_void, iid: &Guid) -> *mut c_void {
    if obj.is_null() {
        return std::ptr::null_mut();
    }
    let qi: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32 =
        std::mem::transmute(*com_vtbl(obj).add(0));
    let mut out: *mut c_void = std::ptr::null_mut();
    if qi(obj, iid, &mut out) >= 0 {
        out
    } else {
        std::ptr::null_mut()
    }
}

unsafe fn probe_other_audio_sessions() -> bool {
    let ole32 = LoadLibraryW(crate::backdrop::wide_z("ole32.dll").as_ptr());
    if ole32.is_null() {
        return false;
    }
    let co_init_sym = GetProcAddress(ole32, b"CoInitializeEx\0".as_ptr());
    if !co_init_sym.is_null() {
        let co_init: unsafe extern "system" fn(*mut c_void, u32) -> i32 =
            std::mem::transmute(co_init_sym);
        let _ = co_init(std::ptr::null_mut(), 0);
    }
    let co_create_sym = GetProcAddress(ole32, b"CoCreateInstance\0".as_ptr());
    if co_create_sym.is_null() {
        return false;
    }
    let co_create: unsafe extern "system" fn(
        *const Guid,
        *mut c_void,
        u32,
        *const Guid,
        *mut *mut c_void,
    ) -> i32 = std::mem::transmute(co_create_sym);

    let mut enumerator: *mut c_void = std::ptr::null_mut();
    if co_create(
        &CLSID_MMDEVICE_ENUMERATOR,
        std::ptr::null_mut(),
        1, // CLSCTX_INPROC_SERVER
        &IID_IMMDEVICE_ENUMERATOR,
        &mut enumerator,
    ) < 0
        || enumerator.is_null()
    {
        return false;
    }

    // IMMDeviceEnumerator::GetDefaultAudioEndpoint (slot 4)
    let get_default: unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void) -> i32 =
        std::mem::transmute(*com_vtbl(enumerator).add(4));
    let mut device: *mut c_void = std::ptr::null_mut();
    let hr_dev = get_default(enumerator, 0 /* eRender */, 0 /* eConsole */, &mut device);
    com_release(enumerator);
    if hr_dev < 0 || device.is_null() {
        return false;
    }

    // IMMDevice::Activate (slot 3)
    let activate: unsafe extern "system" fn(
        *mut c_void,
        *const Guid,
        u32,
        *mut c_void,
        *mut *mut c_void,
    ) -> i32 = std::mem::transmute(*com_vtbl(device).add(3));
    let mut mgr2: *mut c_void = std::ptr::null_mut();
    let hr_mgr = activate(
        device,
        &IID_IAUDIO_SESSION_MANAGER2,
        1,
        std::ptr::null_mut(),
        &mut mgr2,
    );
    com_release(device);
    if hr_mgr < 0 || mgr2.is_null() {
        return false;
    }

    // IAudioSessionManager2::GetSessionEnumerator (slot 5)
    let get_enum: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
        std::mem::transmute(*com_vtbl(mgr2).add(5));
    let mut sess_enum: *mut c_void = std::ptr::null_mut();
    let hr_enum = get_enum(mgr2, &mut sess_enum);
    com_release(mgr2);
    if hr_enum < 0 || sess_enum.is_null() {
        return false;
    }

    // IAudioSessionEnumerator::GetCount (slot 3) & GetSession (slot 4)
    let get_count: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 =
        std::mem::transmute(*com_vtbl(sess_enum).add(3));
    let get_session: unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> i32 =
        std::mem::transmute(*com_vtbl(sess_enum).add(4));
    let mut count: i32 = 0;
    let self_pid = GetCurrentProcessId();
    let mut found_other = false;

    if get_count(sess_enum, &mut count) >= 0 && count > 0 {
        for idx in 0..count.min(64) {
            let mut ctrl: *mut c_void = std::ptr::null_mut();
            if get_session(sess_enum, idx, &mut ctrl) < 0 || ctrl.is_null() {
                continue;
            }
            // IAudioSessionControl::GetState (slot 3): 1 = AudioSessionStateActive
            let get_state: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 =
                std::mem::transmute(*com_vtbl(ctrl).add(3));
            let mut state: i32 = 0;
            if get_state(ctrl, &mut state) >= 0 && state == 1 {
                let ctrl2 = com_qi(ctrl, &IID_IAUDIO_SESSION_CONTROL2);
                let mut pid: u32 = 0;
                if !ctrl2.is_null() {
                    // IAudioSessionControl2::GetProcessId (slot 14)
                    let get_pid: unsafe extern "system" fn(*mut c_void, *mut u32) -> i32 =
                        std::mem::transmute(*com_vtbl(ctrl2).add(14));
                    let _ = get_pid(ctrl2, &mut pid);
                    com_release(ctrl2);
                }
                if pid != 0 && pid != self_pid {
                    let meter = com_qi(ctrl, &IID_IAUDIO_METER_INFORMATION);
                    if !meter.is_null() {
                        // IAudioMeterInformation::GetPeakValue (slot 3)
                        let get_peak: unsafe extern "system" fn(*mut c_void, *mut f32) -> i32 =
                            std::mem::transmute(*com_vtbl(meter).add(3));
                        let mut peak: f32 = 0.0;
                        let hr_p = get_peak(meter, &mut peak);
                        com_release(meter);
                        if hr_p >= 0 && peak > 0.002 {
                            found_other = true;
                        }
                    }
                }
            }
            com_release(ctrl);
            if found_other {
                break;
            }
        }
    }

    com_release(sess_enum);
    found_other
}

fn audio_worker(gen_id: u64, src_path: PathBuf) {
    if !src_path.exists() {
        return;
    }
    unsafe {
        let ole32 = LoadLibraryW(crate::backdrop::wide_z("ole32.dll").as_ptr());
        let mfplat = LoadLibraryW(crate::backdrop::wide_z("mfplat.dll").as_ptr());
        let mfreadwrite = LoadLibraryW(crate::backdrop::wide_z("mfreadwrite.dll").as_ptr());
        let winmm = LoadLibraryW(crate::backdrop::wide_z("winmm.dll").as_ptr());
        if ole32.is_null() || mfplat.is_null() || mfreadwrite.is_null() || winmm.is_null() {
            return;
        }
        let co_init_sym = GetProcAddress(ole32, b"CoInitializeEx\0".as_ptr());
        if !co_init_sym.is_null() {
            let co_init: unsafe extern "system" fn(*mut c_void, u32) -> i32 =
                std::mem::transmute(co_init_sym);
            let _ = co_init(std::ptr::null_mut(), 0);
        }

        let mf_startup: unsafe extern "system" fn(u32, u32) -> i32 =
            std::mem::transmute(GetProcAddress(mfplat, b"MFStartup\0".as_ptr()));
        let mf_shutdown: unsafe extern "system" fn() -> i32 =
            std::mem::transmute(GetProcAddress(mfplat, b"MFShutdown\0".as_ptr()));
        let mf_create_media_type: unsafe extern "system" fn(*mut *mut c_void) -> i32 =
            std::mem::transmute(GetProcAddress(mfplat, b"MFCreateMediaType\0".as_ptr()));
        let mf_create_reader: unsafe extern "system" fn(
            *const u16,
            *mut c_void,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(GetProcAddress(
            mfreadwrite,
            b"MFCreateSourceReaderFromURL\0".as_ptr(),
        ));

        let wave_out_open: unsafe extern "system" fn(
            *mut usize,
            u32,
            *const WaveFormatEx,
            usize,
            usize,
            u32,
        ) -> u32 = std::mem::transmute(GetProcAddress(winmm, b"waveOutOpen\0".as_ptr()));
        let wave_out_prep: unsafe extern "system" fn(usize, *mut WaveHdr, u32) -> u32 =
            std::mem::transmute(GetProcAddress(winmm, b"waveOutPrepareHeader\0".as_ptr()));
        let wave_out_unprep: unsafe extern "system" fn(usize, *mut WaveHdr, u32) -> u32 =
            std::mem::transmute(GetProcAddress(winmm, b"waveOutUnprepareHeader\0".as_ptr()));
        let wave_out_write: unsafe extern "system" fn(usize, *mut WaveHdr, u32) -> u32 =
            std::mem::transmute(GetProcAddress(winmm, b"waveOutWrite\0".as_ptr()));
        let wave_out_reset: unsafe extern "system" fn(usize) -> u32 =
            std::mem::transmute(GetProcAddress(winmm, b"waveOutReset\0".as_ptr()));
        let _wave_out_pause: unsafe extern "system" fn(usize) -> u32 =
            std::mem::transmute(GetProcAddress(winmm, b"waveOutPause\0".as_ptr()));
        let wave_out_restart: unsafe extern "system" fn(usize) -> u32 =
            std::mem::transmute(GetProcAddress(winmm, b"waveOutRestart\0".as_ptr()));
        let wave_out_close: unsafe extern "system" fn(usize) -> u32 =
            std::mem::transmute(GetProcAddress(winmm, b"waveOutClose\0".as_ptr()));
        let wave_out_set_vol: unsafe extern "system" fn(usize, u32) -> u32 =
            std::mem::transmute(GetProcAddress(winmm, b"waveOutSetVolume\0".as_ptr()));

        // Raise audio worker priority slightly so UI redraw spikes do not
        // starve PCM decoding and cause audible WinMM underrun crackling.
        let k32 = LoadLibraryW(crate::backdrop::wide_z("kernel32.dll").as_ptr());
        if !k32.is_null() {
            let get_cur = GetProcAddress(k32, b"GetCurrentThread\0".as_ptr());
            let set_prio = GetProcAddress(k32, b"SetThreadPriority\0".as_ptr());
            if !get_cur.is_null() && !set_prio.is_null() {
                let get_cur_fn: unsafe extern "system" fn() -> usize = std::mem::transmute(get_cur);
                let set_prio_fn: unsafe extern "system" fn(usize, i32) -> i32 =
                    std::mem::transmute(set_prio);
                let _ = set_prio_fn(get_cur_fn(), 1); // THREAD_PRIORITY_ABOVE_NORMAL
            }
        }

        if mf_startup(MF_VERSION, MFSTARTUP_LITE) < 0 {
            return;
        }

        let wide_src = crate::backdrop::wide_z(&src_path.to_string_lossy());
        let mut reader: *mut c_void = std::ptr::null_mut();
        if mf_create_reader(wide_src.as_ptr(), std::ptr::null_mut(), &mut reader) < 0
            || reader.is_null()
        {
            let _ = mf_shutdown();
            return;
        }

        // Request uncompressed PCM 16-bit audio
        let mut req_type: *mut c_void = std::ptr::null_mut();
        if mf_create_media_type(&mut req_type) >= 0 && !req_type.is_null() {
            let set_guid: unsafe extern "system" fn(*mut c_void, *const Guid, *const Guid) -> i32 =
                std::mem::transmute(*com_vtbl(req_type).add(24));
            let set_u32: unsafe extern "system" fn(*mut c_void, *const Guid, u32) -> i32 =
                std::mem::transmute(*com_vtbl(req_type).add(21));
            let _ = set_guid(req_type, &MF_MT_MAJOR_TYPE, &MF_MEDIA_TYPE_AUDIO);
            let _ = set_guid(req_type, &MF_MT_SUBTYPE, &MF_AUDIO_FORMAT_PCM);
            let _ = set_u32(req_type, &MF_MT_AUDIO_BITS_PER_SAMPLE, 16);
            let set_cur_type: unsafe extern "system" fn(*mut c_void, u32, *mut u32, *mut c_void) -> i32 =
                std::mem::transmute(*com_vtbl(reader).add(7));
            let hr = set_cur_type(
                reader,
                MF_SOURCE_READER_FIRST_AUDIO_STREAM,
                std::ptr::null_mut(),
                req_type,
            );
            com_release(req_type);
            if hr < 0 {
                // Video has no audio stream — exit silently.
                com_release(reader);
                let _ = mf_shutdown();
                return;
            }
        } else {
            com_release(reader);
            let _ = mf_shutdown();
            return;
        }

        let mut channels: u16 = 2;
        let mut sample_rate: u32 = 48000;
        let mut bits_per_sample: u16 = 16;
        let mut cur_type: *mut c_void = std::ptr::null_mut();
        let get_cur_type: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
            std::mem::transmute(*com_vtbl(reader).add(6));
        if get_cur_type(reader, MF_SOURCE_READER_FIRST_AUDIO_STREAM, &mut cur_type) >= 0
            && !cur_type.is_null()
        {
            let get_u32: unsafe extern "system" fn(*mut c_void, *const Guid, *mut u32) -> i32 =
                std::mem::transmute(*com_vtbl(cur_type).add(7));
            let mut v: u32 = 0;
            if get_u32(cur_type, &MF_MT_AUDIO_NUM_CHANNELS, &mut v) >= 0 && v > 0 {
                channels = v.min(8) as u16;
            }
            if get_u32(cur_type, &MF_MT_AUDIO_SAMPLES_PER_SECOND, &mut v) >= 0 && v >= 8000 {
                sample_rate = v;
            }
            if get_u32(cur_type, &MF_MT_AUDIO_BITS_PER_SAMPLE, &mut v) >= 0 && v >= 8 {
                bits_per_sample = v.min(32) as u16;
            }
            com_release(cur_type);
        }

        let block_align = channels * (bits_per_sample / 8);
        let wfx = WaveFormatEx {
            w_format_tag: WAVE_FORMAT_PCM,
            n_channels: channels,
            n_samples_per_sec: sample_rate,
            n_avg_bytes_per_sec: sample_rate * (block_align as u32),
            n_block_align: block_align,
            w_bits_per_sample: bits_per_sample,
            cb_size: 0,
        };

        let mut h_wave_out: usize = 0;
        let mut wave_opened = false;
        // Larger ring buffer (16 slots x ~40ms = ~640ms cushion) prevents harsh
        // WinMM underrun crackling/buzzing during heavy UI redraws or blur switches.
        const RING_SLOTS: usize = 16;
        let mut ring_bufs: [Vec<u8>; RING_SLOTS] = std::array::from_fn(|_| Vec::new());
        let mut ring_hdrs: [WaveHdr; RING_SLOTS] = std::array::from_fn(|_| WaveHdr {
            lp_data: std::ptr::null_mut(),
            dw_buffer_length: 0,
            dw_bytes_recorded: 0,
            dw_user: 0,
            dw_flags: WHDR_DONE,
            dw_loops: 0,
            lp_next: std::ptr::null_mut(),
            reserved: 0,
        });
        let mut ring_idx: usize = 0;
        let mut need_fade_in = true;
        let fade_frames = ((sample_rate as usize) / 125).max(1); // ~8ms linear fade-in

        let set_pos: unsafe extern "system" fn(*mut c_void, *const Guid, *const PropVariant) -> i32 =
            std::mem::transmute(*com_vtbl(reader).add(8));
        let read_sample: unsafe extern "system" fn(
            *mut c_void,
            u32,
            u32,
            *mut u32,
            *mut u32,
            *mut i64,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(*com_vtbl(reader).add(9));

        let mut was_muted = true;
        let mut wave_paused = false;
        let mut seen_sync_seq = VIDEO_SYNC_SEQ.load(Ordering::Acquire);
        let mut last_audio_ts: i64 = 0;
        let mut pending_pcm: Vec<u8> = Vec::new();
        let chunk_bytes = ((sample_rate as usize) / 25 * (block_align as usize))
            .max((block_align as usize) * 256);
        let chunk_duration_100ns: i64 = 400_000; // ~40ms per ring slot

        while AUDIO_GEN.load(Ordering::Acquire) == gen_id {
            let (_pause_vid, mute_audio) =
                evaluate_suspension(AUDIO_PAUSED.load(Ordering::Acquire), false);

            if mute_audio {
                if !was_muted {
                    was_muted = true;
                    need_fade_in = true;
                    pending_pcm.clear();
                    if wave_opened {
                        let _ = wave_out_reset(h_wave_out);
                        wave_paused = false;
                    }
                }
                std::thread::sleep(Duration::from_millis(60));
                continue;
            }

            if !wave_opened {
                if wave_out_open(
                    &mut h_wave_out,
                    0xFFFF_FFFF, // WAVE_MAPPER
                    &wfx,
                    0,
                    0,
                    0,
                ) == 0
                {
                    wave_opened = true;
                    let _ = wave_out_set_vol(h_wave_out, 0xFFFF_FFFF);
                } else {
                    std::thread::sleep(Duration::from_millis(200));
                    continue;
                }
            }

            let base_speed = (AUDIO_SPEED_PCT.load(Ordering::Acquire).clamp(25, 200) as f32) / 100.0;
            let queued_count = ring_hdrs
                .iter()
                .filter(|h| (h.dw_flags & WHDR_DONE) == 0)
                .count() as i64;
            let slot_media_100ns = ((chunk_duration_100ns as f32) * base_speed) as i64;
            let played_audio_pts = last_audio_ts.saturating_sub(queued_count * slot_media_100ns);
            let cur_sync_seq = VIDEO_SYNC_SEQ.load(Ordering::Acquire);
            let video_pts = VIDEO_PTS_100NS.load(Ordering::Acquire);
            let av_drift = played_audio_pts - video_pts;

            if was_muted {
                was_muted = false;
                if wave_paused {
                    let _ = wave_out_restart(h_wave_out);
                    wave_paused = false;
                }
                if av_drift.abs() > 5_000_000 || cur_sync_seq != seen_sync_seq {
                    need_fade_in = true;
                    pending_pcm.clear();
                    seen_sync_seq = cur_sync_seq;
                    let _ = wave_out_reset(h_wave_out);
                    let pv = PropVariant {
                        vt: VT_I8,
                        w1: 0,
                        w2: 0,
                        w3: 0,
                        val: video_pts.max(0),
                        pad: 0,
                    };
                    let _ = set_pos(reader, &GUID_NULL, &pv);
                    last_audio_ts = video_pts;
                }
            } else if cur_sync_seq != seen_sync_seq || av_drift.abs() > 30_000_000 {
                // Hard-reset only on explicit loop/seek or catastrophic (>3.0s) desync.
                need_fade_in = true;
                pending_pcm.clear();
                seen_sync_seq = cur_sync_seq;
                let _ = wave_out_reset(h_wave_out);
                let pv = PropVariant {
                    vt: VT_I8,
                    w1: 0,
                    w2: 0,
                    w3: 0,
                    val: video_pts.max(0),
                    pad: 0,
                };
                let _ = set_pos(reader, &GUID_NULL, &pv);
                last_audio_ts = video_pts;
            }

            // Gentle pause-free throttle if audio is >500ms ahead with healthy ring cushion.
            if av_drift > 5_000_000 && queued_count >= 6 {
                std::thread::sleep(Duration::from_millis(14));
                continue;
            }

            let vol_pct = AUDIO_VOLUME_PCT.load(Ordering::Acquire).min(100);

            // Wait until the next ring slot finishes playing.
            let hdr = &mut ring_hdrs[ring_idx];
            while (hdr.dw_flags & WHDR_DONE) == 0 && AUDIO_GEN.load(Ordering::Acquire) == gen_id {
                let (_, m_now) = evaluate_suspension(AUDIO_PAUSED.load(Ordering::Acquire), false);
                if m_now {
                    break;
                }
                std::thread::sleep(Duration::from_millis(6));
            }
            if AUDIO_GEN.load(Ordering::Acquire) != gen_id {
                break;
            }
            if (hdr.dw_flags & WHDR_DONE) == 0 {
                continue;
            }
            if !hdr.lp_data.is_null() && hdr.dw_buffer_length > 0 {
                let _ = wave_out_unprep(h_wave_out, hdr, std::mem::size_of::<WaveHdr>() as u32);
            }

            let drift_nudge = if av_drift < -1_500_000 {
                1.05 // audio behind video: gently catch up
            } else if av_drift > 1_500_000 {
                0.96 // audio ahead of video: gently yield
            } else {
                1.0
            };
            let eff_rate = (base_speed * drift_nudge).clamp(0.25, 2.20);
            let ba = (block_align as usize).max(1);
            let needed_src_bytes = (((chunk_bytes as f32) * eff_rate).ceil() as usize / ba).max(1) * ba;

            while pending_pcm.len() < needed_src_bytes && AUDIO_GEN.load(Ordering::Acquire) == gen_id {
                let mut stream_idx: u32 = 0;
                let mut flags: u32 = 0;
                let mut ts: i64 = 0;
                let mut sample: *mut c_void = std::ptr::null_mut();
                let hr = read_sample(
                    reader,
                    MF_SOURCE_READER_FIRST_AUDIO_STREAM,
                    0,
                    &mut stream_idx,
                    &mut flags,
                    &mut ts,
                    &mut sample,
                );
                if hr < 0 {
                    if !sample.is_null() {
                        com_release(sample);
                    }
                    std::thread::sleep(Duration::from_millis(20));
                    break;
                }
                if (flags & MF_SOURCE_READERF_ENDOFSTREAM) != 0 {
                    if !sample.is_null() {
                        com_release(sample);
                    }
                    let pv = PropVariant {
                        vt: VT_I8,
                        w1: 0,
                        w2: 0,
                        w3: 0,
                        val: 0,
                        pad: 0,
                    };
                    let _ = set_pos(reader, &GUID_NULL, &pv);
                    need_fade_in = true;
                    break;
                }
                if !sample.is_null() {
                    let mut media_buf: *mut c_void = std::ptr::null_mut();
                    let to_buf: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                        std::mem::transmute(*com_vtbl(sample).add(41));
                    if to_buf(sample, &mut media_buf) >= 0 && !media_buf.is_null() {
                        let lock_fn: unsafe extern "system" fn(
                            *mut c_void,
                            *mut *mut u8,
                            *mut u32,
                            *mut u32,
                        ) -> i32 = std::mem::transmute(*com_vtbl(media_buf).add(3));
                        let unlock_fn: unsafe extern "system" fn(*mut c_void) -> i32 =
                            std::mem::transmute(*com_vtbl(media_buf).add(4));
                        let mut ptr: *mut u8 = std::ptr::null_mut();
                        let mut max_len: u32 = 0;
                        let mut cur_len: u32 = 0;
                        if lock_fn(media_buf, &mut ptr, &mut max_len, &mut cur_len) >= 0
                            && !ptr.is_null()
                            && cur_len > 0
                        {
                            pending_pcm.extend_from_slice(std::slice::from_raw_parts(
                                ptr,
                                cur_len as usize,
                            ));
                            let _ = unlock_fn(media_buf);
                            last_audio_ts = ts;
                        } else {
                            let _ = unlock_fn(media_buf);
                        }
                        com_release(media_buf);
                    }
                    com_release(sample);
                }
            }

            if pending_pcm.is_empty() {
                continue;
            }
            let take_len = pending_pcm.len().min(needed_src_bytes);
            let take_aligned = (take_len / ba) * ba;
            if take_aligned == 0 {
                continue;
            }
            let buf = &mut ring_bufs[ring_idx];
            if bits_per_sample == 16 && (eff_rate - 1.0).abs() > 0.005 {
                resample_pcm_i16_into(
                    &pending_pcm[..take_aligned],
                    channels as usize,
                    eff_rate,
                    buf,
                );
            } else {
                buf.clear();
                buf.extend_from_slice(&pending_pcm[..take_aligned]);
            }
            pending_pcm.drain(..take_aligned);
            if buf.is_empty() {
                continue;
            }

            if bits_per_sample == 16 {
                let gain = if vol_pct < 100 {
                    (vol_pct as i32) * 256 / 100
                } else {
                    256
                };
                let ch = (channels as usize).max(1);
                let frames = buf.len() / (ch * 2);
                for frame in 0..frames {
                    let env = if need_fade_in && frame < fade_frames {
                        ((frame as i32 + 1) * 256) / (fade_frames as i32)
                    } else {
                        256
                    };
                    let eff_gain = (gain * env) >> 8;
                    if eff_gain == 256 {
                        continue;
                    }
                    let base = frame * ch * 2;
                    for c in 0..ch {
                        let off = base + c * 2;
                        let s = i16::from_le_bytes([buf[off], buf[off + 1]]) as i32;
                        let scaled = ((s * eff_gain) >> 8)
                            .clamp(i16::MIN as i32, i16::MAX as i32)
                            as i16;
                        let bytes = scaled.to_le_bytes();
                        buf[off] = bytes[0];
                        buf[off + 1] = bytes[1];
                    }
                }
                need_fade_in = false;
            }

            hdr.lp_data = buf.as_mut_ptr();
            hdr.dw_buffer_length = buf.len() as u32;
            hdr.dw_flags = 0;
            if wave_out_prep(h_wave_out, hdr, std::mem::size_of::<WaveHdr>() as u32) == 0 {
                let _ = wave_out_write(
                    h_wave_out,
                    hdr,
                    std::mem::size_of::<WaveHdr>() as u32,
                );
                ring_idx = (ring_idx + 1) % RING_SLOTS;
            }
        }

        if wave_opened {
            let _ = wave_out_reset(h_wave_out);
            for hdr in &mut ring_hdrs {
                if !hdr.lp_data.is_null() && hdr.dw_buffer_length > 0 {
                    let _ = wave_out_unprep(h_wave_out, hdr, std::mem::size_of::<WaveHdr>() as u32);
                }
            }
            let _ = wave_out_close(h_wave_out);
        }
        com_release(reader);
        let _ = mf_shutdown();
    }
}

/// Linearly resamples interleaved 16-bit signed PCM at `rate` (e.g. `2.0` = 2x speed,
/// `0.5` = 0.5x speed) into `out`, reusing `out`'s allocation.
fn resample_pcm_i16_into(src: &[u8], channels: usize, rate: f32, out: &mut Vec<u8>) {
    out.clear();
    let ch = channels.max(1);
    let frame_bytes = ch * 2;
    let in_frames = src.len() / frame_bytes;
    if in_frames == 0 {
        return;
    }
    let r = (rate as f64).clamp(0.25, 2.5);
    let out_frames = ((in_frames as f64) / r).round().max(1.0) as usize;
    out.reserve(out_frames * frame_bytes);
    for of in 0..out_frames {
        let src_pos = (of as f64) * r;
        let i0 = (src_pos.floor() as usize).min(in_frames - 1);
        let i1 = (i0 + 1).min(in_frames - 1);
        let frac = (src_pos - (i0 as f64)) as f32;
        for c in 0..ch {
            let o0 = (i0 * ch + c) * 2;
            let o1 = (i1 * ch + c) * 2;
            let s0 = i16::from_le_bytes([src[o0], src[o0 + 1]]) as f32;
            let s1 = i16::from_le_bytes([src[o1], src[o1 + 1]]) as f32;
            let interp = (s0 + (s1 - s0) * frac).round().clamp(-32768.0, 32767.0) as i16;
            out.extend_from_slice(&interp.to_le_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::resample_pcm_i16_into;

    #[test]
    fn resample_pcm_scales_length_and_preserves_channels() {
        let mut src = Vec::new();
        for i in 0..100i16 {
            src.extend_from_slice(&(i * 100).to_le_bytes());
            src.extend_from_slice(&(-i * 100).to_le_bytes());
        }
        let mut out = Vec::new();
        resample_pcm_i16_into(&src, 2, 2.0, &mut out);
        assert_eq!(out.len(), 200); // 50 stereo frames * 4 bytes
        let ch0 = i16::from_le_bytes([out[4], out[5]]);
        let ch1 = i16::from_le_bytes([out[6], out[7]]);
        assert_eq!(ch0, 200);
        assert_eq!(ch1, -200);

        resample_pcm_i16_into(&src, 2, 0.5, &mut out);
        assert_eq!(out.len(), 800); // 200 stereo frames * 4 bytes
    }
}
