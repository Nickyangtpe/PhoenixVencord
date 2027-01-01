//! Native Windows Media Foundation (`mfplat.dll` / `mfreadwrite.dll`) video
//! backdrop decoder with real-time effects (loop, ping-pong, play once, speed,
//! pause/resume, horizontal mirror, grayscale, vignette, blur, brightness, tint).
//!
//! Uses dynamic `LoadLibraryW` + `GetProcAddress` so `pv-loader` stays `--offline`
//! with zero extra crate dependencies.

use pv_core::BackdropConfig;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub struct VideoPlaybackState {
    pub loop_mode: u8, // 0 = Repeat, 1 = PingPong, 2 = Once
    pub speed_pct: u8, // 25..=200 (100 = 1.0x)
    pub paused: bool,
    pub mirror: bool,
    pub grayscale: bool,
    pub vignette_pct: u8, // 0..=100
    pub fps_limit: u8,    // 0 = follow video source FPS, else max FPS (e.g. 15/24/30/60/120/144/240)
    pub quality: u8,      // 0 = 270p, 1 = 360p, 2 = 540p, 3 = 720p, 4 = 1080p, 5 = 1440p, 6 = 2160p
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VideoSourceInfo {
    pub width: u32,
    pub height: u32,
    pub fps: f32,
}

impl Default for VideoPlaybackState {
    fn default() -> Self {
        Self {
            loop_mode: 0,
            speed_pct: 100,
            paused: false,
            mirror: false,
            grayscale: false,
            vignette_pct: 0,
            fps_limit: 30,
            quality: 3,
        }
    }
}

/// Returns maximum `(width, height)` decode bounds for the given quality tier.
pub fn quality_bounds(quality: u8) -> (usize, usize) {
    match quality {
        0 => (480, 270),
        2 => (960, 540),
        3 => (1280, 720),
        4 => (1920, 1080),
        5 => (2560, 1440),
        6 => (3840, 2160),
        _ => (640, 360),
    }
}

/// Computes the target frame interval in ms from the video's native FPS, user
/// FPS limit (`0` = follow video), and playback speed (`25..=200`).
fn target_frame_interval_us(source_fps: f32, fps_limit: u8, speed_pct: u8) -> u64 {
    let base_fps = if source_fps.is_finite() && source_fps > 0.0 {
        source_fps.clamp(1.0, 240.0)
    } else {
        30.0
    };
    let effective_fps = if fps_limit == 0 {
        base_fps
    } else {
        base_fps.min(fps_limit as f32).max(1.0)
    };
    let speed = (speed_pct as f32 / 100.0).clamp(0.25, 2.0);
    (1_000_000.0 / (effective_fps * speed)).round().clamp(4_000.0, 250_000.0) as u64
}

#[cfg(test)]
fn target_frame_interval_ms(source_fps: f32, fps_limit: u8, speed_pct: u8) -> u64 {
    (target_frame_interval_us(source_fps, fps_limit, speed_pct) + 500) / 1000
}

/// Hard memory budget for the ping-pong reverse ring buffer (16 MiB).
const PINGPONG_MAX_BYTES: usize = 16 * 1024 * 1024;

static PLAYBACK_STATE: OnceLock<Mutex<VideoPlaybackState>> = OnceLock::new();
static ACTIVE_CONFIG: OnceLock<Mutex<Option<BackdropConfig>>> = OnceLock::new();
static CURRENT_FRAME_PATH: OnceLock<Mutex<Option<String>>> = OnceLock::new();
static SOURCE_INFO: OnceLock<Mutex<Option<VideoSourceInfo>>> = OnceLock::new();
static WORKER_RUNNING: AtomicBool = AtomicBool::new(false);
static GENERATION: AtomicU64 = AtomicU64::new(0);
static FRAME_SEQ: AtomicU64 = AtomicU64::new(0);
static LAST_LOOP_MODE: AtomicU8 = AtomicU8::new(0);
/// Set to `true` only when an in-memory GPUI texture sink (`video_atlas_sink`)
/// is attached. When `false`, the worker extracts and caches a single static
/// poster BMP once per video and exits, preventing per-frame disk BMP spam,
/// GPUI `ImageCache` bloat, flicker, and OOM crashes.
static LIVE_TEXTURE_SINK: AtomicBool = AtomicBool::new(false);
static UNFOCUSED_LOW_FPS: AtomicBool = AtomicBool::new(false);
static VIDEO_DURATION_100NS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
static VIDEO_POSITION_100NS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
static VIDEO_SEEK_REQ_100NS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(-1);

pub fn set_unfocused_low_fps(enabled: bool) {
    UNFOCUSED_LOW_FPS.store(enabled, Ordering::Release);
}

/// Returns `(position_ms, duration_ms)` for the currently playing background video.
pub fn playback_timeline() -> (u64, u64) {
    let dur = VIDEO_DURATION_100NS.load(Ordering::Acquire).max(0) as u64 / 10_000;
    let pos = VIDEO_POSITION_100NS.load(Ordering::Acquire).max(0) as u64 / 10_000;
    (if dur > 0 { pos.min(dur) } else { pos }, dur)
}

/// Requests seeking the active background video to `pos_ms` milliseconds.
pub fn seek_to_ms(pos_ms: u64) {
    let dur = VIDEO_DURATION_100NS.load(Ordering::Acquire).max(0);
    let target_100ns = (pos_ms as i64).saturating_mul(10_000);
    let clamped = if dur > 0 {
        target_100ns.clamp(0, dur.saturating_sub(100_000).max(0))
    } else {
        target_100ns.max(0)
    };
    VIDEO_POSITION_100NS.store(clamped, Ordering::Release);
    VIDEO_SEEK_REQ_100NS.store(clamped, Ordering::Release);
}

/// Seeks relative to the current playback position by `delta_ms` (e.g. `-10_000` / `+10_000`).
pub fn seek_relative_ms(delta_ms: i64) {
    let (pos_ms, dur_ms) = playback_timeline();
    let next = (pos_ms as i64).saturating_add(delta_ms).max(0) as u64;
    let clamped = if dur_ms > 0 { next.min(dur_ms) } else { next };
    seek_to_ms(clamped);
}

pub fn set_live_texture_sink(enabled: bool) {
    LIVE_TEXTURE_SINK.store(enabled, Ordering::Release);
}

fn playback_lock() -> &'static Mutex<VideoPlaybackState> {
    PLAYBACK_STATE.get_or_init(|| Mutex::new(VideoPlaybackState::default()))
}

fn active_cfg_lock() -> &'static Mutex<Option<BackdropConfig>> {
    ACTIVE_CONFIG.get_or_init(|| Mutex::new(None))
}

fn frame_path_lock() -> &'static Mutex<Option<String>> {
    CURRENT_FRAME_PATH.get_or_init(|| Mutex::new(None))
}

fn source_info_lock() -> &'static Mutex<Option<VideoSourceInfo>> {
    SOURCE_INFO.get_or_init(|| Mutex::new(None))
}

pub fn source_info() -> Option<VideoSourceInfo> {
    source_info_lock().lock().ok()?.clone()
}

/// Returns `true` if the given FPS limit button is selectable for the active media.
/// - Images / non-video media: FPS buttons are disabled (`false`).
/// - Videos: `0` (Auto) is always allowed; fixed caps must not exceed the source FPS
///   (with a small tolerance so 29.97 -> 30, 59.94 -> 60, 23.976 -> 24 remain enabled).
pub fn is_fps_allowed(fps: u8, active_media: Option<&str>) -> bool {
    let Some(path) = active_media else {
        return false;
    };
    if !is_video_extension(path) {
        return false;
    }
    if fps == 0 {
        return true;
    }
    match source_info() {
        Some(info) if info.fps.is_finite() && info.fps > 0.0 => (fps as f32) <= info.fps + 0.5,
        _ => true,
    }
}

/// Returns `true` if the given quality tier (`0..=6`) is selectable for the active media.
/// For videos with known source height, tiers above the source height (+16px tolerance)
/// are disabled; tier `0` (270p) always remains enabled as a fallback.
pub fn is_quality_allowed(quality: u8, active_media: Option<&str>) -> bool {
    if quality == 0 {
        return true;
    }
    let Some(path) = active_media else {
        return false;
    };
    if !is_video_extension(path) {
        return true;
    }
    match source_info() {
        Some(info) if info.height > 0 => {
            let (_, qh) = quality_bounds(quality);
            qh <= (info.height as usize).saturating_add(16)
        }
        _ => true,
    }
}

/// Clamps `quality` (`0..=6`) down to the highest tier supported by `active_media`.
pub fn clamp_quality_for_media(quality: u8, active_media: Option<&str>) -> u8 {
    let q = quality.min(6);
    if is_quality_allowed(q, active_media) {
        return q;
    }
    for cand in (0..q).rev() {
        if is_quality_allowed(cand, active_media) {
            return cand;
        }
    }
    0
}

/// Clamps `fps` down to the highest tier supported by `active_media` (or `0` = Auto).
pub fn clamp_fps_for_media(fps: u8, active_media: Option<&str>) -> u8 {
    if is_fps_allowed(fps, active_media) {
        return fps;
    }
    const FPS_TIERS: [u8; 7] = [240, 144, 120, 60, 30, 24, 15];
    for &cand in &FPS_TIERS {
        if cand <= fps && is_fps_allowed(cand, active_media) {
            return cand;
        }
    }
    0
}

pub fn is_video_extension(path_or_url: &str) -> bool {
    let trimmed = path_or_url.trim();
    let lower_trim = trimmed.to_ascii_lowercase();
    let is_http = lower_trim.starts_with("http://") || lower_trim.starts_with("https://");
    // Strip Windows verbatim path prefixes (`//?/` or `\\?\`) before checking
    // the extension. Only strip URL query/fragment (`?`, `#`) for HTTP(S) URLs
    // so local filenames containing `#` hashtags (e.g. `Song #tag [id].mp4`)
    // are not truncated before the `.mp4` extension.
    let without_verbatim = trimmed
        .strip_prefix("file:////?/")
        .or_else(|| trimmed.strip_prefix("file:///"))
        .or_else(|| trimmed.strip_prefix("file://"))
        .unwrap_or(trimmed);
    let without_verbatim = without_verbatim
        .strip_prefix("//?/")
        .or_else(|| without_verbatim.strip_prefix("\\\\?\\"))
        .or_else(|| without_verbatim.strip_prefix("/?/"))
        .unwrap_or(without_verbatim);
    let clean = if is_http {
        without_verbatim
            .split(['?', '#'])
            .next()
            .unwrap_or(without_verbatim)
    } else {
        without_verbatim
    }
    .trim()
    .to_ascii_lowercase();
    clean.ends_with(".mp4")
        || clean.ends_with(".webm")
        || clean.ends_with(".mov")
        || clean.ends_with(".mkv")
        || clean.ends_with(".avi")
        || clean.ends_with(".wmv")
        || clean.ends_with(".m4v")
}

const POSTER_FRAME_COUNT: usize = 30;
const POSTER_STEP_100NS: i64 = 10_000_000; // 1.0 second in 100ns units (1 FPS)

fn preview_now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

fn note_animated_preview_rendered() {
    static LAST_SEEN_MS: AtomicU64 = AtomicU64::new(0);
    static TICKER_STARTED: AtomicBool = AtomicBool::new(false);
    LAST_SEEN_MS.store(preview_now_ms(), Ordering::Release);
    if TICKER_STARTED
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
    {
        std::thread::Builder::new()
            .name("pv-poster-ticker".to_string())
            .spawn(|| loop {
                std::thread::sleep(Duration::from_millis(1000));
                let now = preview_now_ms();
                let last = LAST_SEEN_MS.load(Ordering::Acquire);
                if now.saturating_sub(last) <= 1600 {
                    crate::embedded::gpui::request_redraw_from_worker();
                }
            })
            .ok();
    }
}

pub(crate) fn ensure_video_poster_preview(path_or_url: &str) -> Option<String> {
    static IN_FLIGHT: OnceLock<Mutex<std::collections::HashSet<u64>>> = OnceLock::new();
    let trimmed = path_or_url.trim();
    if trimmed.is_empty() || !is_video_extension(trimmed) {
        return None;
    }
    let src_path = if trimmed.to_ascii_lowercase().starts_with("file://") {
        crate::backdrop::strip_file_uri(trimmed)
    } else {
        PathBuf::from(trimmed)
    };
    if !src_path.is_file() {
        return None;
    }
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in src_path.to_string_lossy().as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    let dir = crate::backdrop::cache_dir().join("posters");
    let done_marker = dir.join(format!("vposter_{h:016x}_v3.done"));
    let mut frames = Vec::with_capacity(POSTER_FRAME_COUNT);
    for i in 0..POSTER_FRAME_COUNT {
        let p = dir.join(format!("vposter_{h:016x}_f{i}.bmp"));
        if p.is_file() {
            frames.push(p);
        } else {
            break;
        }
    }
    if !done_marker.is_file() && frames.len() < POSTER_FRAME_COUNT {
        let lock = IN_FLIGHT.get_or_init(|| Mutex::new(std::collections::HashSet::new()));
        let should_spawn = lock
            .lock()
            .map(|mut g| g.insert(h))
            .unwrap_or(false);
        if should_spawn {
            let dir_bg = dir.clone();
            let done_bg = done_marker.clone();
            std::thread::Builder::new()
                .name("pv-video-poster".to_string())
                .spawn(move || {
                    let _ = std::fs::create_dir_all(&dir_bg);
                    if extract_poster_frames_bmp(&src_path, &dir_bg, h) > 0 {
                        let _ = std::fs::write(&done_bg, b"2");
                        crate::embedded::gpui::request_redraw_from_worker();
                    }
                    if let Ok(mut g) = lock.lock() {
                        g.remove(&h);
                    }
                })
                .ok();
        }
    }
    if !frames.is_empty() {
        if frames.len() > 1 {
            note_animated_preview_rendered();
            let idx = ((preview_now_ms() / 1000) as usize) % frames.len();
            return Some(frames[idx].to_string_lossy().to_string());
        }
        return Some(frames[0].to_string_lossy().to_string());
    }
    None
}

fn extract_poster_frames_bmp(src_path: &Path, out_dir: &Path, hash: u64) -> usize {
    unsafe {
        let ole32 = LoadLibraryW(crate::backdrop::wide_z("ole32.dll").as_ptr());
        let mfplat = LoadLibraryW(crate::backdrop::wide_z("mfplat.dll").as_ptr());
        let mfreadwrite = LoadLibraryW(crate::backdrop::wide_z("mfreadwrite.dll").as_ptr());
        if ole32.is_null() || mfplat.is_null() || mfreadwrite.is_null() {
            return 0;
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
        let mf_create_attrs: unsafe extern "system" fn(*mut *mut c_void, u32) -> i32 =
            std::mem::transmute(GetProcAddress(mfplat, b"MFCreateAttributes\0".as_ptr()));
        let mf_create_reader: unsafe extern "system" fn(
            *const u16,
            *mut c_void,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(GetProcAddress(
            mfreadwrite,
            b"MFCreateSourceReaderFromURL\0".as_ptr(),
        ));
        if mf_startup(MF_VERSION, MFSTARTUP_LITE) < 0 {
            return 0;
        }
        let mut attrs: *mut c_void = std::ptr::null_mut();
        if mf_create_attrs(&mut attrs, 3) >= 0 && !attrs.is_null() {
            let set_u32: unsafe extern "system" fn(*mut c_void, *const Guid, u32) -> i32 =
                std::mem::transmute(*com_vtbl(attrs).add(21));
            let _ = set_u32(attrs, &MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1);
            let _ = set_u32(attrs, &MF_LOW_LATENCY, 1);
            let _ = set_u32(attrs, &MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1);
        }
        let wide_src = crate::backdrop::wide_z(&src_path.to_string_lossy());
        let mut reader: *mut c_void = std::ptr::null_mut();
        let hr = mf_create_reader(wide_src.as_ptr(), attrs, &mut reader);
        if !attrs.is_null() {
            com_release(attrs);
        }
        if hr < 0 || reader.is_null() {
            let _ = mf_shutdown();
            return 0;
        }

        let mut req_type: *mut c_void = std::ptr::null_mut();
        if mf_create_media_type(&mut req_type) >= 0 && !req_type.is_null() {
            let set_guid: unsafe extern "system" fn(*mut c_void, *const Guid, *const Guid) -> i32 =
                std::mem::transmute(*com_vtbl(req_type).add(24));
            let _ = set_guid(req_type, &MF_MT_MAJOR_TYPE, &MF_MEDIA_TYPE_VIDEO);
            let _ = set_guid(req_type, &MF_MT_SUBTYPE, &MF_VIDEO_FORMAT_RGB32);
            let set_cur_type: unsafe extern "system" fn(*mut c_void, u32, *mut u32, *mut c_void) -> i32 =
                std::mem::transmute(*com_vtbl(reader).add(7));
            let mt_hr = set_cur_type(
                reader,
                MF_SOURCE_READER_FIRST_VIDEO_STREAM,
                std::ptr::null_mut(),
                req_type,
            );
            com_release(req_type);
            if mt_hr < 0 {
                com_release(reader);
                let _ = mf_shutdown();
                return 0;
            }
        } else {
            com_release(reader);
            let _ = mf_shutdown();
            return 0;
        }

        let (mut vid_w, mut vid_h, mut vid_stride) = (640usize, 360usize, 640isize * 4);
        let mut cur_type: *mut c_void = std::ptr::null_mut();
        let get_cur_type: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
            std::mem::transmute(*com_vtbl(reader).add(6));
        if get_cur_type(reader, MF_SOURCE_READER_FIRST_VIDEO_STREAM, &mut cur_type) >= 0
            && !cur_type.is_null()
        {
            let get_u64: unsafe extern "system" fn(*mut c_void, *const Guid, *mut u64) -> i32 =
                std::mem::transmute(*com_vtbl(cur_type).add(8));
            let get_u32: unsafe extern "system" fn(*mut c_void, *const Guid, *mut u32) -> i32 =
                std::mem::transmute(*com_vtbl(cur_type).add(7));
            let mut packed: u64 = 0;
            if get_u64(cur_type, &MF_MT_FRAME_SIZE, &mut packed) >= 0 {
                vid_w = ((packed >> 32) as u32).max(1) as usize;
                vid_h = ((packed & 0xFFFF_FFFF) as u32).max(1) as usize;
            }
            let mut st_u32: u32 = 0;
            if get_u32(cur_type, &MF_MT_DEFAULT_STRIDE, &mut st_u32) >= 0 && st_u32 != 0 {
                vid_stride = (st_u32 as i32) as isize;
            } else {
                vid_stride = (vid_w * 4) as isize;
            }
            com_release(cur_type);
        }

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

        let mut extracted: usize = 0;
        let mut frame_buf = Vec::new();
        let mut x_offsets = Vec::new();
        for frame_idx in 0..POSTER_FRAME_COUNT {
            if frame_idx > 0 {
                let pv = PropVariant {
                    vt: VT_I8,
                    w1: 0,
                    w2: 0,
                    w3: 0,
                    val: (frame_idx as i64) * POSTER_STEP_100NS,
                    pad: 0,
                };
                if set_pos(reader, &GUID_NULL, &pv) < 0 {
                    break;
                }
            }
            let out_bmp = out_dir.join(format!("vposter_{hash:016x}_f{frame_idx}.bmp"));
            let mut got_frame = false;
            let mut hit_eos = false;
            for _ in 0..4 {
                let mut stream_idx: u32 = 0;
                let mut flags: u32 = 0;
                let mut ts: i64 = 0;
                let mut sample: *mut c_void = std::ptr::null_mut();
                if read_sample(
                    reader,
                    MF_SOURCE_READER_FIRST_VIDEO_STREAM,
                    0,
                    &mut stream_idx,
                    &mut flags,
                    &mut ts,
                    &mut sample,
                ) < 0
                {
                    if !sample.is_null() {
                        com_release(sample);
                    }
                    hit_eos = true;
                    break;
                }
                if (flags & MF_SOURCE_READERF_ENDOFSTREAM) != 0 {
                    hit_eos = true;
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
                            let raw = std::slice::from_raw_parts(ptr, cur_len as usize);
                            let (dw, dh) = downscale_bgra_into(
                                raw,
                                vid_w,
                                vid_h,
                                vid_stride,
                                640,
                                360,
                                &mut frame_buf,
                                &mut x_offsets,
                            );
                            if dw > 0 && dh > 0 {
                                got_frame =
                                    crate::backdrop::write_bmp_bgra(&out_bmp, dw, dh, &frame_buf)
                                        .is_ok();
                            }
                            let _ = unlock_fn(media_buf);
                        }
                        com_release(media_buf);
                    }
                    com_release(sample);
                }
                if got_frame || hit_eos {
                    break;
                }
            }
            if got_frame {
                extracted += 1;
                if frame_idx == 0 {
                    crate::embedded::gpui::request_redraw_from_worker();
                }
            }
            if hit_eos || !got_frame {
                break;
            }
        }
        com_release(reader);
        let _ = mf_shutdown();
        if vid_w >= 1920 {
            trim_process_working_set();
        }
        extracted
    }
}

pub fn playback_state() -> VideoPlaybackState {
    playback_lock()
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

pub fn set_playback_state(f: impl FnOnce(&mut VideoPlaybackState)) {
    if let Ok(mut g) = playback_lock().lock() {
        f(&mut g);
        LAST_LOOP_MODE.store(g.loop_mode, Ordering::Release);
    }
    crate::embedded::gpui::notify_redraw();
}

/// Updates decode quality tier and restarts the active worker so the bound
/// DirectXAtlas tile matches the new resolution cleanly.
pub fn set_quality(quality: u8) {
    let q = quality.min(6);
    let changed = if let Ok(mut g) = playback_lock().lock() {
        let prev = g.quality;
        g.quality = q;
        prev != q
    } else {
        false
    };
    if changed {
        let active = active_cfg_lock().lock().ok().and_then(|g| g.clone());
        if let Some(cfg) = active {
            crate::video_atlas_sink::clear();
            let gen_id = GENERATION.fetch_add(1, Ordering::AcqRel) + 1;
            std::thread::Builder::new()
                .name("pv-video-backdrop".to_string())
                .spawn(move || video_worker(gen_id, cfg))
                .ok();
        }
    }
    crate::embedded::gpui::notify_redraw();
}

pub fn current_frame_path() -> Option<String> {
    frame_path_lock().lock().ok()?.clone()
}

pub fn stop() {
    GENERATION.fetch_add(1, Ordering::AcqRel);
    crate::video_audio::stop_audio();
    if let Ok(mut g) = active_cfg_lock().lock() {
        *g = None;
    }
    if let Ok(mut f) = frame_path_lock().lock() {
        *f = None;
    }
    if let Ok(mut si) = source_info_lock().lock() {
        *si = None;
    }
    VIDEO_DURATION_100NS.store(0, Ordering::Release);
    VIDEO_POSITION_100NS.store(0, Ordering::Release);
    VIDEO_SEEK_REQ_100NS.store(-1, Ordering::Release);
    crate::video_atlas_sink::clear();
    cleanup_video_frames(&frames_dir(), None);
}

pub fn sync_audio_worker_if_enabled() {
    if !crate::video_audio::behavior_state().audio_enabled {
        crate::video_audio::stop_audio();
        return;
    }
    if let Some(cfg) = active_cfg_lock().lock().ok().and_then(|g| g.clone()) {
        let src_path = crate::backdrop::strip_file_uri(&cfg.image_url);
        if src_path.exists() {
            crate::video_audio::start_audio_for_file(src_path);
        }
    }
}

pub fn start_or_update(cfg: BackdropConfig) {
    let speed_pct = (cfg.video_speed * 100.0).round().clamp(25.0, 200.0) as u8;
    if let Ok(mut g) = playback_lock().lock() {
        g.loop_mode = cfg.video_loop_mode;
        g.speed_pct = speed_pct;
        g.paused = cfg.video_paused;
        g.mirror = cfg.video_mirror;
        g.grayscale = cfg.video_grayscale;
        g.vignette_pct = (cfg.video_vignette * 100.0).round().clamp(0.0, 100.0) as u8;
    }
    crate::video_audio::set_playback_sync(cfg.video_paused, speed_pct);
    let same_src = active_cfg_lock()
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|c| c.image_url == cfg.image_url))
        .unwrap_or(false);
    if let Ok(mut g) = active_cfg_lock().lock() {
        *g = Some(cfg.clone());
    }
    if same_src && WORKER_RUNNING.load(Ordering::Acquire) {
        return;
    }
    if crate::video_audio::behavior_state().audio_enabled {
        let src_path = crate::backdrop::strip_file_uri(&cfg.image_url);
        if src_path.exists() {
            crate::video_audio::start_audio_for_file(src_path);
        }
    } else {
        crate::video_audio::stop_audio();
    }
    let gen_id = GENERATION.fetch_add(1, Ordering::AcqRel) + 1;
    std::thread::Builder::new()
        .name("pv-video-backdrop".to_string())
        .spawn(move || video_worker(gen_id, cfg))
        .ok();
}

const POSTER_RING_SLOTS: u64 = 4;

/// Returns a bounded rotating poster filename for `(gen_id, rearm_epoch)` so
/// repeated atlas tile evictions never create unbounded unique paths in GPUI's
/// `intern_arc_path` cache (which previously returned null and turned the
/// backdrop permanently black once capped).
fn poster_filename(gen_id: u64, rearm_epoch: u64) -> String {
    let slot = rearm_epoch % POSTER_RING_SLOTS;
    format!("poster_{gen_id}_s{slot}.bmp")
}

fn frames_dir() -> PathBuf {
    crate::backdrop::cache_dir().join("video_frames")
}

/// Removes stale temporary video frame / poster BMPs from `dir`. Called only on
/// worker start or `stop()`, never inside the per-frame loop.
fn cleanup_video_frames(dir: &Path, keep_file: Option<&str>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        let is_video_bmp = (name.starts_with("vf_") || name.starts_with("poster_"))
            && name.ends_with(".bmp");
        if is_video_bmp && keep_file != Some(name.as_str()) {
            let _ = std::fs::remove_file(ent.path());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    d1: u32,
    d2: u16,
    d3: u16,
    d4: [u8; 8],
}

// MFVideoFormat_RGB32 = {00000016-0000-0010-8000-00AA00389B71}
const MF_VIDEO_FORMAT_RGB32: Guid = Guid {
    d1: 0x0000_0016,
    d2: 0x0000,
    d3: 0x0010,
    d4: [0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71],
};
// MFVideoFormat_NV12 = {3231564E-0000-0010-8000-00AA00389B71}
const MF_VIDEO_FORMAT_NV12: Guid = Guid {
    d1: 0x3231_564E,
    d2: 0x0000,
    d3: 0x0010,
    d4: [0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71],
};
// MFMediaType_Video = {73646976-0000-0010-8000-00AA00389B71}
const MF_MEDIA_TYPE_VIDEO: Guid = Guid {
    d1: 0x7364_6976,
    d2: 0x0000,
    d3: 0x0010,
    d4: [0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71],
};
// MF_MT_MAJOR_TYPE = {48EBA18E-F8C9-4687-BF11-0A74C9F96A8F}
const MF_MT_MAJOR_TYPE: Guid = Guid {
    d1: 0x48EB_A18E,
    d2: 0xF8C9,
    d3: 0x4687,
    d4: [0xBF, 0x11, 0x0A, 0x74, 0xC9, 0xF9, 0x6A, 0x8F],
};
// MF_MT_SUBTYPE = {F7E34C9A-42E8-4714-B74B-CB29D72C35E5}
const MF_MT_SUBTYPE: Guid = Guid {
    d1: 0xF7E3_4C9A,
    d2: 0x42E8,
    d3: 0x4714,
    d4: [0xB7, 0x4B, 0xCB, 0x29, 0xD7, 0x2C, 0x35, 0xE5],
};
// MF_MT_FRAME_SIZE = {1652C33D-D6B2-4012-B834-72030849A37D}
const MF_MT_FRAME_SIZE: Guid = Guid {
    d1: 0x1652_C33D,
    d2: 0xD6B2,
    d3: 0x4012,
    d4: [0xB8, 0x34, 0x72, 0x03, 0x08, 0x49, 0xA3, 0x7D],
};
// MF_MT_DEFAULT_STRIDE = {644B4E48-1E02-4516-B0EB-C01CA9D49AC6}
const MF_MT_DEFAULT_STRIDE: Guid = Guid {
    d1: 0x644B_4E48,
    d2: 0x1E02,
    d3: 0x4516,
    d4: [0xB0, 0xEB, 0xC0, 0x1C, 0xA9, 0xD4, 0x9A, 0xC6],
};
// MF_MT_FRAME_RATE = {C459A2E8-3D2C-4E44-B132-FEE5156C7BB0}
const MF_MT_FRAME_RATE: Guid = Guid {
    d1: 0xC459_A2E8,
    d2: 0x3D2C,
    d3: 0x4E44,
    d4: [0xB1, 0x32, 0xFE, 0xE5, 0x15, 0x6C, 0x7B, 0xB0],
};
// MF_PD_DURATION = {6C990D33-BB8E-477A-8598-0D5D96FCD88A}
const MF_PD_DURATION: Guid = Guid {
    d1: 0x6C99_0D33,
    d2: 0xBB8E,
    d3: 0x477A,
    d4: [0x85, 0x98, 0x0D, 0x5D, 0x96, 0xFC, 0xD8, 0x8A],
};
const MF_SOURCE_READER_MEDIASOURCE: u32 = 0xFFFF_FFFF;
// MF_LOW_LATENCY = {9C27891A-ED7A-40E1-88E8-B22727A024EE}
const MF_LOW_LATENCY: Guid = Guid {
    d1: 0x9C27_891A,
    d2: 0xED7A,
    d3: 0x40E1,
    d4: [0x88, 0xE8, 0xB2, 0x27, 0x27, 0xA0, 0x24, 0xEE],
};
// MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING = {FB394F3D-CCF1-42EE-BBB3-F9B845D5681D}
const MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING: Guid = Guid {
    d1: 0xFB39_4F3D,
    d2: 0xCCF1,
    d3: 0x42EE,
    d4: [0xBB, 0xB3, 0xF9, 0xB8, 0x45, 0xD5, 0x68, 0x1D],
};
// MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS = {A634A91C-822B-41B9-A494-4DE4643612B0}
const MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS: Guid = Guid {
    d1: 0xA634_A91C,
    d2: 0x822B,
    d3: 0x41B9,
    d4: [0xA4, 0x94, 0x4D, 0xE4, 0x64, 0x36, 0x12, 0xB0],
};
// GUID_NULL
const GUID_NULL: Guid = Guid {
    d1: 0,
    d2: 0,
    d3: 0,
    d4: [0; 8],
};

const MF_VERSION: u32 = 0x0002_0070;
const MFSTARTUP_LITE: u32 = 1;
const MF_SOURCE_READER_FIRST_VIDEO_STREAM: u32 = 0xFFFF_FFFC;
const MF_SOURCE_READERF_ERROR: u32 = 0x0000_0001;
const MF_SOURCE_READERF_ENDOFSTREAM: u32 = 0x0000_0002;
const MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED: u32 = 0x0000_0020;
const VT_I8: u16 = 20;

#[repr(C)]
struct PropVariant {
    vt: u16,
    w1: u16,
    w2: u16,
    w3: u16,
    val: i64,
    pad: u64,
}

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(lpLibFileName: *const u16) -> *mut c_void;
    fn GetProcAddress(hModule: *mut c_void, lpProcName: *const u8) -> *mut c_void;
    fn GetCurrentProcess() -> *mut c_void;
    fn SetProcessWorkingSetSize(hProcess: *mut c_void, min_size: usize, max_size: usize) -> i32;
}

pub(crate) fn trim_process_working_set() {
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

unsafe fn com_vtbl(obj: *mut c_void) -> *const usize {
    *(obj as *const *const usize)
}

unsafe fn com_release(obj: *mut c_void) {
    if !obj.is_null() {
        let f: unsafe extern "system" fn(*mut c_void) -> u32 =
            std::mem::transmute(*com_vtbl(obj).add(2));
        let _ = f(obj);
    }
}

pub(crate) struct DecodedFrame {
    w: usize,
    h: usize,
    bgra: Vec<u8>,
}

fn pingpong_frame_cap(w: usize, h: usize) -> usize {
    let bytes_per_frame = w.saturating_mul(h).saturating_mul(4);
    if bytes_per_frame == 0 || bytes_per_frame > PINGPONG_MAX_BYTES {
        return 0;
    }
    (PINGPONG_MAX_BYTES / bytes_per_frame).clamp(1, 60)
}

fn downscale_bgra_into(
    src: &[u8],
    src_w: usize,
    src_h: usize,
    stride: isize,
    max_w: usize,
    max_h: usize,
    out: &mut Vec<u8>,
    x_offsets: &mut Vec<usize>,
) -> (usize, usize) {
    if src_w == 0 || src_h == 0 || max_w == 0 || max_h == 0 {
        out.clear();
        return (0, 0);
    }
    let scale = (max_w as f32 / src_w as f32)
        .min(max_h as f32 / src_h as f32)
        .min(1.0);
    let dw = ((src_w as f32 * scale).round() as usize).max(1);
    let dh = ((src_h as f32 * scale).round() as usize).max(1);
    let Some(total_bytes) = dw.checked_mul(dh).and_then(|n| n.checked_mul(4)) else {
        out.clear();
        return (0, 0);
    };
    out.resize(total_bytes, 0);
    let row_bytes = dw * 4;
    if dw == src_w && dh == src_h && stride >= 0 {
        let src_stride = stride as usize;
        #[cfg(target_arch = "x86_64")]
        let sse2_alpha = is_x86_feature_detected!("sse2");
        for y in 0..dh {
            let row_off = y.saturating_mul(src_stride);
            if row_off.saturating_add(row_bytes) <= src.len() {
                let src_ptr = unsafe { src.as_ptr().add(row_off) };
                let dst_ptr = unsafe { out.as_mut_ptr().add(y * row_bytes) };
                let mut off = 0usize;
                #[cfg(target_arch = "x86_64")]
                if sse2_alpha && row_bytes >= 16 {
                    unsafe {
                        use std::arch::x86_64::*;
                        let alpha_mask = _mm_set1_epi32(0xFF00_0000u32 as i32);
                        while off + 16 <= row_bytes {
                            let v = _mm_loadu_si128(src_ptr.add(off) as *const __m128i);
                            let o = _mm_or_si128(v, alpha_mask);
                            _mm_storeu_si128(dst_ptr.add(off) as *mut __m128i, o);
                            off += 16;
                        }
                    }
                }
                while off + 8 <= row_bytes {
                    unsafe {
                        let v = std::ptr::read_unaligned(src_ptr.add(off) as *const u64);
                        std::ptr::write_unaligned(
                            dst_ptr.add(off) as *mut u64,
                            v | 0xFF00_0000_FF00_0000,
                        );
                    }
                    off += 8;
                }
                if (row_bytes & 4) != 0 {
                    unsafe {
                        let v = std::ptr::read_unaligned(src_ptr.add(off) as *const u32);
                        std::ptr::write_unaligned(
                            dst_ptr.add(off) as *mut u32,
                            v | 0xFF00_0000,
                        );
                    }
                }
            }
        }
        return (dw, dh);
    }
    if x_offsets.len() != dw {
        x_offsets.clear();
        x_offsets.reserve(dw.saturating_sub(x_offsets.capacity()));
        for x in 0..dw {
            x_offsets.push(((x * src_w) / dw).min(src_w - 1).saturating_mul(4));
        }
    }
    for y in 0..dh {
        let sy = (y * src_h / dh).min(src_h - 1);
        let row_off = if stride >= 0 {
            sy.saturating_mul(stride as usize)
        } else {
            (src_h - 1 - sy).saturating_mul(stride.unsigned_abs())
        };
        if row_off.saturating_add(src_w.saturating_mul(4)) > src.len() {
            continue;
        }
        let src_ptr = unsafe { src.as_ptr().add(row_off) };
        let dst_ptr = unsafe { out.as_mut_ptr().add(y * row_bytes) as *mut u32 };
        for (x, &sx_off) in x_offsets.iter().enumerate() {
            unsafe {
                let px = std::ptr::read_unaligned(src_ptr.add(sx_off) as *const u32) | 0xFF00_0000;
                std::ptr::write_unaligned(dst_ptr.add(x), px);
            }
        }
    }
    (dw, dh)
}

/// Converts + downscales an `NV12` frame directly to `BGRA32` at `(dw, dh)` in a
/// single pass, avoiding Media Foundation's full-resolution YUV->RGB32 MFT copy.
fn downscale_nv12_to_bgra_into(
    src: &[u8],
    src_w: usize,
    src_h: usize,
    stride: isize,
    max_w: usize,
    max_h: usize,
    out: &mut Vec<u8>,
    x_offsets: &mut Vec<usize>,
) -> (usize, usize) {
    if src_w == 0 || src_h == 0 || max_w == 0 || max_h == 0 || stride <= 0 {
        out.clear();
        return (0, 0);
    }
    let y_stride = stride as usize;
    let uv_plane_off = y_stride.saturating_mul(src_h);
    let need_uv_rows = src_h / 2;
    if uv_plane_off.saturating_add(y_stride.saturating_mul(need_uv_rows)) > src.len() {
        out.clear();
        return (0, 0);
    }
    let scale = (max_w as f32 / src_w as f32)
        .min(max_h as f32 / src_h as f32)
        .min(1.0);
    let dw = ((src_w as f32 * scale).round() as usize).max(1);
    let dh = ((src_h as f32 * scale).round() as usize).max(1);
    let Some(total_bytes) = dw.checked_mul(dh).and_then(|n| n.checked_mul(4)) else {
        out.clear();
        return (0, 0);
    };
    out.resize(total_bytes, 0);
    if x_offsets.len() != dw {
        x_offsets.clear();
        x_offsets.reserve(dw.saturating_sub(x_offsets.capacity()));
        for x in 0..dw {
            x_offsets.push(((x * src_w) / dw).min(src_w - 1));
        }
    }
    // BT.709 for HD (>=720p), BT.601 for SD.
    let (cr_r, cb_g, cr_g, cb_b) = if src_w >= 1280 || src_h >= 720 {
        (459i32, 55i32, 136i32, 541i32)
    } else {
        (409i32, 100i32, 208i32, 516i32)
    };
    let row_bytes = dw * 4;
    let sp = src.as_ptr();
    let dp_base = out.as_mut_ptr();
    for y in 0..dh {
        let sy = (y * src_h / dh).min(src_h - 1);
        let y_row = sy * y_stride;
        let uv_row = uv_plane_off + (sy >> 1) * y_stride;
        let dst_row = unsafe { dp_base.add(y * row_bytes) as *mut u32 };
        let y_ptr = unsafe { sp.add(y_row) };
        let uv_ptr = unsafe { sp.add(uv_row) };
        for (x, &sx) in x_offsets.iter().enumerate() {
            let uv_x = sx & !1;
            unsafe {
                let yy = (*y_ptr.add(sx) as i32 - 16) * 298 + 128;
                let uu = *uv_ptr.add(uv_x) as i32 - 128;
                let vv = *uv_ptr.add(uv_x + 1) as i32 - 128;
                let r = ((yy + cr_r * vv) >> 8).clamp(0, 255) as u32;
                let g = ((yy - cb_g * uu - cr_g * vv) >> 8).clamp(0, 255) as u32;
                let b = ((yy + cb_b * uu) >> 8).clamp(0, 255) as u32;
                std::ptr::write_unaligned(dst_row.add(x), 0xFF00_0000 | (r << 16) | (g << 8) | b);
            }
        }
    }
    (dw, dh)
}

/// Copyable subset of `BackdropConfig` used in the video decode hot loop
/// to avoid per-frame `String` clones under lock.
#[derive(Clone, Copy, Debug)]
struct VideoEffectConfig {
    blur_px: f32,
    blur_mode: u8,
    background_brightness: f32,
    background_contrast: f32,
    background_saturation: f32,
    tint_colour: Option<u32>,
    tint_brightness: f32,
}

impl VideoEffectConfig {
    fn from_backdrop(cfg: &BackdropConfig) -> Self {
        Self {
            blur_px: cfg.blur_px,
            blur_mode: cfg.blur_mode,
            background_brightness: cfg.background_brightness,
            background_contrast: cfg.background_contrast,
            background_saturation: cfg.background_saturation,
            tint_colour: cfg.tint_colour,
            tint_brightness: cfg.tint_brightness,
        }
    }
}

fn has_video_effects(cfg: VideoEffectConfig, pb: &VideoPlaybackState) -> bool {
    let blur_r = (cfg.blur_px.round() as usize).min(16);
    let has_tint = cfg
        .tint_colour
        .is_some_and(|_| cfg.tint_brightness.clamp(0.0, 1.0) > 0.001);
    pb.mirror
        || (blur_r > 0 && cfg.blur_mode != 3)
        || pb.grayscale
        || (cfg.background_brightness - 1.0).abs() > 0.01
        || (cfg.background_contrast - 1.0).abs() > 0.01
        || (cfg.background_saturation - 1.0).abs() > 0.01
        || has_tint
        || pb.vignette_pct > 0
}

/// Applies enabled video effects directly in-place to avoid a full-frame
/// `memcpy` per frame, fusing grayscale + brightness + tint + vignette into
/// a single sequential pass over memory with L1-cached 1D vignette terms.
fn apply_video_effects_inplace(
    buf: &mut [u8],
    w: usize,
    h: usize,
    cfg: VideoEffectConfig,
    pb: &VideoPlaybackState,
    blur_tmp: &mut Vec<u8>,
    blur_col_sum: &mut Vec<[u32; 3]>,
    bloom_tmp: &mut Vec<u8>,
    vig_x: &mut Vec<u32>,
    vig_y: &mut Vec<u32>,
) {
    if pb.mirror && w > 1 {
        let row_bytes = w * 4;
        let half_w = w / 2;
        for y in 0..h {
            let row = &mut buf[y * row_bytes..(y + 1) * row_bytes];
            let (left, right) = row.split_at_mut(half_w * 4);
            let r_off = right.len() - 4;
            for x in 0..half_w {
                let li = x * 4;
                let ri = r_off - li;
                let lp = [left[li], left[li + 1], left[li + 2], left[li + 3]];
                let rp = [right[ri], right[ri + 1], right[ri + 2], right[ri + 3]];
                left[li..li + 4].copy_from_slice(&rp);
                right[ri..ri + 4].copy_from_slice(&lp);
            }
        }
    }

    let do_gray = pb.grayscale;
    let do_br = (cfg.background_brightness - 1.0).abs() > 0.01;
    let br_q8 = (cfg.background_brightness.clamp(0.15, 2.0) * 256.0).round() as u32;
    let do_ct = (cfg.background_contrast - 1.0).abs() > 0.01;
    let ct_q8 = (cfg.background_contrast.clamp(0.5, 1.5) * 256.0).round() as i32;
    let do_sat = (cfg.background_saturation - 1.0).abs() > 0.01;
    let sat_q8 = (cfg.background_saturation.clamp(0.0, 2.0) * 256.0).round() as i32;
    let (do_tint, inv_q8, tr, tg, tb) = if let Some(tint) = cfg.tint_colour {
        let alpha = cfg.tint_brightness.clamp(0.0, 1.0);
        if alpha > 0.001 {
            let a_q8 = (alpha * 256.0).round() as u32;
            let inv = 256u32.saturating_sub(a_q8);
            (
                true,
                inv,
                ((tint >> 24) & 0xFF) * a_q8,
                ((tint >> 16) & 0xFF) * a_q8,
                ((tint >> 8) & 0xFF) * a_q8,
            )
        } else {
            (false, 256, 0, 0, 0)
        }
    } else {
        (false, 256, 0, 0, 0)
    };
    let do_vig = pb.vignette_pct > 0 && w > 0 && h > 0;

    let radius = (cfg.blur_px.round() as usize).min(16);
    if radius > 0 && cfg.blur_mode != 3 {
        if cfg.blur_mode == 2 {
            // Soft Bloom on live video: reuse scratch buffer to avoid per-frame 1MB+ allocs
            blur_tmp.resize(buf.len(), 0);
            bloom_tmp.clear();
            bloom_tmp.extend_from_slice(buf);
            crate::backdrop::box_blur_h_rgb(buf, blur_tmp, w, h, radius);
            crate::backdrop::box_blur_v_rgb_with_scratch(blur_tmp, buf, w, h, radius, blur_col_sum);
            crate::backdrop::box_blur_h_rgb(buf, blur_tmp, w, h, radius);
            crate::backdrop::box_blur_v_rgb_with_scratch(blur_tmp, buf, w, h, radius, blur_col_sum);
            for (d, s) in buf.chunks_exact_mut(4).zip(bloom_tmp.chunks_exact(4)) {
                d[0] = ((s[0] as u16 * 140 + d[0] as u16 * 116) >> 8).min(255) as u8;
                d[1] = ((s[1] as u16 * 140 + d[1] as u16 * 116) >> 8).min(255) as u8;
                d[2] = ((s[2] as u16 * 140 + d[2] as u16 * 116) >> 8).min(255) as u8;
            }
        } else if radius >= 3 && w >= 64 && h >= 64 {
            // 2x2 downsampled L2-cache blur + bilinear upsample (4x fewer pixels).
            // Also fuses the 256-entry brightness/contrast/tint LUT into the
            // upsample writeback to eliminate a second full-frame memory pass.
            let hw = w / 2;
            let hh = h / 2;
            let half_bytes = hw * hh * 4;
            blur_tmp.resize(half_bytes, 0);
            bloom_tmp.resize(half_bytes, 0);
            let src_stride = w * 4;
            let dst_stride = hw * 4;
            unsafe {
                let sp = buf.as_ptr();
                let dp = blur_tmp.as_mut_ptr();
                for hy in 0..hh {
                    let r0 = sp.add((hy * 2) * src_stride);
                    let r1 = sp.add((hy * 2 + 1) * src_stride);
                    let out_row = dp.add(hy * dst_stride);
                    for hx in 0..hw {
                        let sx = hx * 8;
                        let p00 = std::ptr::read_unaligned(r0.add(sx) as *const u32);
                        let p10 = std::ptr::read_unaligned(r0.add(sx + 4) as *const u32);
                        let p01 = std::ptr::read_unaligned(r1.add(sx) as *const u32);
                        let p11 = std::ptr::read_unaligned(r1.add(sx + 4) as *const u32);
                        let b = ((p00 & 0xFF) + (p10 & 0xFF) + (p01 & 0xFF) + (p11 & 0xFF) + 2) >> 2;
                        let g = (((p00 >> 8) & 0xFF)
                            + ((p10 >> 8) & 0xFF)
                            + ((p01 >> 8) & 0xFF)
                            + ((p11 >> 8) & 0xFF)
                            + 2)
                            >> 2;
                        let r = (((p00 >> 16) & 0xFF)
                            + ((p10 >> 16) & 0xFF)
                            + ((p01 >> 16) & 0xFF)
                            + ((p11 >> 16) & 0xFF)
                            + 2)
                            >> 2;
                        let packed = b | (g << 8) | (r << 16) | 0xFF00_0000;
                        std::ptr::write_unaligned(out_row.add(hx * 4) as *mut u32, packed);
                    }
                }
            }
            let r_half = (radius / 2).max(1);
            let r1 = (r_half / 2).max(1);
            if r1 != r_half {
                crate::backdrop::box_blur_h_rgb(blur_tmp, bloom_tmp, hw, hh, r1);
                crate::backdrop::box_blur_v_rgb_with_scratch(
                    bloom_tmp,
                    blur_tmp,
                    hw,
                    hh,
                    r1,
                    blur_col_sum,
                );
            }
            crate::backdrop::box_blur_h_rgb(blur_tmp, bloom_tmp, hw, hh, r_half);
            crate::backdrop::box_blur_v_rgb_with_scratch(
                bloom_tmp,
                blur_tmp,
                hw,
                hh,
                r_half,
                blur_col_sum,
            );

            let fuse_lut = !do_gray && !do_sat && !do_vig && (do_br || do_ct || do_tint);
            let mut lut_b = [0u8; 256];
            let mut lut_g = [0u8; 256];
            let mut lut_r = [0u8; 256];
            if fuse_lut {
                for i in 0..256u32 {
                    let (mut b, mut g, mut r) = (i, i, i);
                    if do_br {
                        b = ((b * br_q8) >> 8).min(255);
                        g = ((g * br_q8) >> 8).min(255);
                        r = ((r * br_q8) >> 8).min(255);
                    }
                    if do_ct {
                        b = (((b as i32 - 128) * ct_q8) / 256 + 128).clamp(0, 255) as u32;
                        g = (((g as i32 - 128) * ct_q8) / 256 + 128).clamp(0, 255) as u32;
                        r = (((r as i32 - 128) * ct_q8) / 256 + 128).clamp(0, 255) as u32;
                    }
                    if do_tint {
                        b = ((b * inv_q8 + tb) >> 8).min(255);
                        g = ((g * inv_q8 + tg) >> 8).min(255);
                        r = ((r * inv_q8 + tr) >> 8).min(255);
                    }
                    lut_b[i as usize] = b as u8;
                    lut_g[i as usize] = g as u8;
                    lut_r[i as usize] = r as u8;
                }
            }

            let max_hx = hw - 1;
            let max_hy = hh - 1;
            #[inline(always)]
            unsafe fn upsample_rows<const FUSE: bool>(
                sp: *const u8,
                dp: *mut u8,
                w: usize,
                h: usize,
                hw: usize,
                max_hx: usize,
                max_hy: usize,
                src_stride: usize,
                dst_stride: usize,
                lut_b: &[u8; 256],
                lut_g: &[u8; 256],
                lut_r: &[u8; 256],
            ) {
                let pair_cols = (w / 2).min(max_hx);
                for y in 0..h {
                    let sy = y / 2;
                    let sy0 = sy.min(max_hy);
                    let sy1 = (sy + 1).min(max_hy);
                    let wy0 = if (y & 1) == 0 { 3u32 } else { 1u32 };
                    let wy1 = 4 - wy0;
                    let row0 = sp.add(sy0 * dst_stride);
                    let row1 = sp.add(sy1 * dst_stride);
                    let out_row = dp.add(y * src_stride);

                    let p00 = std::ptr::read_unaligned(row0 as *const u32);
                    let p01 = std::ptr::read_unaligned(row1 as *const u32);
                    let mut v0_b = (p00 & 0xFF) * wy0 + (p01 & 0xFF) * wy1;
                    let mut v0_g = ((p00 >> 8) & 0xFF) * wy0 + ((p01 >> 8) & 0xFF) * wy1;
                    let mut v0_r = ((p00 >> 16) & 0xFF) * wy0 + ((p01 >> 16) & 0xFF) * wy1;

                    for hx in 0..pair_cols {
                        let sx1 = (hx + 1) * 4;
                        let p10 = std::ptr::read_unaligned(row0.add(sx1) as *const u32);
                        let p11 = std::ptr::read_unaligned(row1.add(sx1) as *const u32);
                        let v1_b = (p10 & 0xFF) * wy0 + (p11 & 0xFF) * wy1;
                        let v1_g = ((p10 >> 8) & 0xFF) * wy0 + ((p11 >> 8) & 0xFF) * wy1;
                        let v1_r = ((p10 >> 16) & 0xFF) * wy0 + ((p11 >> 16) & 0xFF) * wy1;

                        let b0 = ((v0_b * 3 + v1_b + 8) >> 4) as usize;
                        let g0 = ((v0_g * 3 + v1_g + 8) >> 4) as usize;
                        let r0 = ((v0_r * 3 + v1_r + 8) >> 4) as usize;
                        let b1 = ((v0_b + v1_b * 3 + 8) >> 4) as usize;
                        let g1 = ((v0_g + v1_g * 3 + 8) >> 4) as usize;
                        let r1 = ((v0_r + v1_r * 3 + 8) >> 4) as usize;

                        let (px0, px1) = if FUSE {
                            (
                                (lut_b[b0] as u32)
                                    | ((lut_g[g0] as u32) << 8)
                                    | ((lut_r[r0] as u32) << 16)
                                    | 0xFF00_0000,
                                (lut_b[b1] as u32)
                                    | ((lut_g[g1] as u32) << 8)
                                    | ((lut_r[r1] as u32) << 16)
                                    | 0xFF00_0000,
                            )
                        } else {
                            (
                                (b0 as u32) | ((g0 as u32) << 8) | ((r0 as u32) << 16) | 0xFF00_0000,
                                (b1 as u32) | ((g1 as u32) << 8) | ((r1 as u32) << 16) | 0xFF00_0000,
                            )
                        };
                        let dx = hx * 8;
                        std::ptr::write_unaligned(out_row.add(dx) as *mut u32, px0);
                        std::ptr::write_unaligned(out_row.add(dx + 4) as *mut u32, px1);
                        v0_b = v1_b;
                        v0_g = v1_g;
                        v0_r = v1_r;
                    }

                    for x in (pair_cols * 2)..w {
                        let sx = (x / 2).min(max_hx);
                        let sx0 = sx * 4;
                        let sx1 = (sx + 1).min(max_hx) * 4;
                        let wx0 = if (x & 1) == 0 { 3u32 } else { 1u32 };
                        let wx1 = 4 - wx0;
                        let w00 = wx0 * wy0;
                        let w10 = wx1 * wy0;
                        let w01 = wx0 * wy1;
                        let w11 = wx1 * wy1;
                        let b = ((*row0.add(sx0) as u32 * w00
                            + *row0.add(sx1) as u32 * w10
                            + *row1.add(sx0) as u32 * w01
                            + *row1.add(sx1) as u32 * w11
                            + 8)
                            >> 4) as usize;
                        let g = ((*row0.add(sx0 + 1) as u32 * w00
                            + *row0.add(sx1 + 1) as u32 * w10
                            + *row1.add(sx0 + 1) as u32 * w01
                            + *row1.add(sx1 + 1) as u32 * w11
                            + 8)
                            >> 4) as usize;
                        let r = ((*row0.add(sx0 + 2) as u32 * w00
                            + *row0.add(sx1 + 2) as u32 * w10
                            + *row1.add(sx0 + 2) as u32 * w01
                            + *row1.add(sx1 + 2) as u32 * w11
                            + 8)
                            >> 4) as usize;
                        let px = if FUSE {
                            (lut_b[b] as u32)
                                | ((lut_g[g] as u32) << 8)
                                | ((lut_r[r] as u32) << 16)
                                | 0xFF00_0000
                        } else {
                            (b as u32) | ((g as u32) << 8) | ((r as u32) << 16) | 0xFF00_0000
                        };
                        std::ptr::write_unaligned(out_row.add(x * 4) as *mut u32, px);
                    }
                }
                let _ = hw;
            }
            unsafe {
                let sp = blur_tmp.as_ptr();
                let dp = buf.as_mut_ptr();
                if fuse_lut {
                    upsample_rows::<true>(
                        sp,
                        dp,
                        w,
                        h,
                        hw,
                        max_hx,
                        max_hy,
                        src_stride,
                        dst_stride,
                        &lut_b,
                        &lut_g,
                        &lut_r,
                    );
                } else {
                    upsample_rows::<false>(
                        sp,
                        dp,
                        w,
                        h,
                        hw,
                        max_hx,
                        max_hy,
                        src_stride,
                        dst_stride,
                        &lut_b,
                        &lut_g,
                        &lut_r,
                    );
                }
            }
            if fuse_lut {
                return;
            }
        } else {
            blur_tmp.resize(buf.len(), 0);
            let r1 = (radius / 2).max(1);
            if r1 != radius {
                crate::backdrop::box_blur_h_rgb(buf, blur_tmp, w, h, r1);
                crate::backdrop::box_blur_v_rgb_with_scratch(blur_tmp, buf, w, h, r1, blur_col_sum);
            }
            crate::backdrop::box_blur_h_rgb(buf, blur_tmp, w, h, radius);
            crate::backdrop::box_blur_v_rgb_with_scratch(blur_tmp, buf, w, h, radius, blur_col_sum);
        }
    }

    if !do_gray && !do_br && !do_ct && !do_sat && !do_tint && !do_vig {
        return;
    }

    // Fast 256-entry LUT path when only per-channel transforms (brightness,
    // contrast, tint) are active: reduces per-pixel work to 3 table lookups
    // with zero multiplies, shifts, clamps, or branches.
    if !do_gray && !do_sat && !do_vig {
        let mut lut_b = [0u8; 256];
        let mut lut_g = [0u8; 256];
        let mut lut_r = [0u8; 256];
        for i in 0..256u32 {
            let (mut b, mut g, mut r) = (i, i, i);
            if do_br {
                b = ((b * br_q8) >> 8).min(255);
                g = ((g * br_q8) >> 8).min(255);
                r = ((r * br_q8) >> 8).min(255);
            }
            if do_ct {
                b = (((b as i32 - 128) * ct_q8) / 256 + 128).clamp(0, 255) as u32;
                g = (((g as i32 - 128) * ct_q8) / 256 + 128).clamp(0, 255) as u32;
                r = (((r as i32 - 128) * ct_q8) / 256 + 128).clamp(0, 255) as u32;
            }
            if do_tint {
                b = ((b * inv_q8 + tb) >> 8).min(255);
                g = ((g * inv_q8 + tg) >> 8).min(255);
                r = ((r * inv_q8 + tr) >> 8).min(255);
            }
            lut_b[i as usize] = b as u8;
            lut_g[i as usize] = g as u8;
            lut_r[i as usize] = r as u8;
        }
        for px in buf.chunks_exact_mut(4) {
            px[0] = lut_b[px[0] as usize];
            px[1] = lut_g[px[1] as usize];
            px[2] = lut_r[px[2] as usize];
        }
        return;
    }

    if do_vig {
        // Precompute 1D Q12 radial terms so the inner pixel loop uses zero float math.
        let strength = (pb.vignette_pct as f32 / 100.0).clamp(0.0, 1.0) * 0.85;
        let cx = w as f32 * 0.5;
        let cy = h as f32 * 0.5;
        let scale = (strength * 4096.0) / (cx * cx + cy * cy).max(1.0);
        if vig_x.len() != w {
            vig_x.resize(w, 0);
        }
        for (x, slot) in vig_x.iter_mut().enumerate() {
            let dx = x as f32 - cx;
            *slot = (dx * dx * scale).round() as u32;
        }
        if vig_y.len() != h {
            vig_y.resize(h, 0);
        }
        for (y, slot) in vig_y.iter_mut().enumerate() {
            let dy = y as f32 - cy;
            *slot = (dy * dy * scale).round() as u32;
        }
    }

    let row_bytes = w * 4;
    // 0.08 * 256 = 20.48 -> floor 20 matches previous clamp(0.08, 1.0).
    const VIG_MIN_Q8: u32 = 20;
    for y in 0..h {
        let row = &mut buf[y * row_bytes..(y + 1) * row_bytes];
        let vy = if do_vig { vig_y[y] } else { 0 };
        for (x, px) in row.chunks_exact_mut(4).enumerate() {
            let (mut b, mut g, mut r) = (px[0] as u32, px[1] as u32, px[2] as u32);
            if do_gray {
                let luma = (r * 77 + g * 150 + b * 29) >> 8;
                b = luma;
                g = luma;
                r = luma;
            }
            if do_br {
                b = ((b * br_q8) >> 8).min(255);
                g = ((g * br_q8) >> 8).min(255);
                r = ((r * br_q8) >> 8).min(255);
            }
            if do_ct {
                b = (((b as i32 - 128) * ct_q8) / 256 + 128).clamp(0, 255) as u32;
                g = (((g as i32 - 128) * ct_q8) / 256 + 128).clamp(0, 255) as u32;
                r = (((r as i32 - 128) * ct_q8) / 256 + 128).clamp(0, 255) as u32;
            }
            if do_sat {
                let luma = ((r * 77 + g * 150 + b * 29) >> 8) as i32;
                b = (luma + (((b as i32 - luma) * sat_q8) >> 8)).clamp(0, 255) as u32;
                g = (luma + (((g as i32 - luma) * sat_q8) >> 8)).clamp(0, 255) as u32;
                r = (luma + (((r as i32 - luma) * sat_q8) >> 8)).clamp(0, 255) as u32;
            }
            if do_tint {
                b = ((b * inv_q8 + tb) >> 8).min(255);
                g = ((g * inv_q8 + tg) >> 8).min(255);
                r = ((r * inv_q8 + tr) >> 8).min(255);
            }
            if do_vig {
                let sub_q8 = (vx_plus_vy(vig_x[x], vy)) >> 4;
                let fq8 = 256u32.saturating_sub(sub_q8).max(VIG_MIN_Q8);
                b = (b * fq8) >> 8;
                g = (g * fq8) >> 8;
                r = (r * fq8) >> 8;
            }
            px[0] = b as u8;
            px[1] = g as u8;
            px[2] = r as u8;
        }
    }
}

#[inline(always)]
fn vx_plus_vy(vx: u32, vy: u32) -> u32 {
    vx.saturating_add(vy)
}

#[cfg(test)]
pub(crate) fn apply_video_effects(
    frame: &DecodedFrame,
    cfg: &BackdropConfig,
    pb: &VideoPlaybackState,
) -> Vec<u8> {
    let mut out = frame.bgra.clone();
    let mut tmp = Vec::new();
    let mut col_sum = Vec::new();
    let mut bloom = Vec::new();
    let mut vx = Vec::new();
    let mut vy = Vec::new();
    apply_video_effects_inplace(
        &mut out,
        frame.w,
        frame.h,
        VideoEffectConfig::from_backdrop(cfg),
        pb,
        &mut tmp,
        &mut col_sum,
        &mut bloom,
        &mut vx,
        &mut vy,
    );
    out
}

fn video_worker(gen_id: u64, initial_cfg: BackdropConfig) {
    WORKER_RUNNING.store(true, Ordering::Release);
    let _guard = scopeguard_reset();
    let dir = frames_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    cleanup_video_frames(&dir, None);
    let src_path = crate::backdrop::strip_file_uri(&initial_cfg.image_url);
    if !src_path.exists() {
        crate::abi_log(format!(
            "[video] source does not exist: {}",
            src_path.display()
        ));
        return;
    }

    unsafe {
        let ole32 = LoadLibraryW(crate::backdrop::wide_z("ole32.dll").as_ptr());
        let mfplat = LoadLibraryW(crate::backdrop::wide_z("mfplat.dll").as_ptr());
        let mfreadwrite = LoadLibraryW(crate::backdrop::wide_z("mfreadwrite.dll").as_ptr());
        if ole32.is_null() || mfplat.is_null() || mfreadwrite.is_null() {
            crate::abi_log("[video] failed to load Media Foundation DLLs".to_string());
            return;
        }
        // IMPORTANT: `GetProcAddress` returns `Option<unsafe extern "system" fn()>` in Win32
        // APIs; transmuting `&Option<fn>` (`p as *const c_void`) produces a dangling stack
        // pointer! Call `CoInitializeEx` directly from the returned function pointer.
        let co_init_sym = GetProcAddress(ole32, b"CoInitializeEx\0".as_ptr());
        if !co_init_sym.is_null() {
            let co_init: unsafe extern "system" fn(*mut c_void, u32) -> i32 =
                std::mem::transmute(co_init_sym);
            let _ = co_init(std::ptr::null_mut(), 0); // COINIT_MULTITHREADED
        }
        let mf_startup: unsafe extern "system" fn(u32, u32) -> i32 =
            std::mem::transmute(GetProcAddress(mfplat, b"MFStartup\0".as_ptr()));
        let mf_shutdown: unsafe extern "system" fn() -> i32 =
            std::mem::transmute(GetProcAddress(mfplat, b"MFShutdown\0".as_ptr()));
        let mf_create_media_type: unsafe extern "system" fn(*mut *mut c_void) -> i32 =
            std::mem::transmute(GetProcAddress(mfplat, b"MFCreateMediaType\0".as_ptr()));
        let mf_create_attrs: unsafe extern "system" fn(*mut *mut c_void, u32) -> i32 =
            std::mem::transmute(GetProcAddress(mfplat, b"MFCreateAttributes\0".as_ptr()));
        let mf_create_reader: unsafe extern "system" fn(
            *const u16,
            *mut c_void,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(GetProcAddress(
            mfreadwrite,
            b"MFCreateSourceReaderFromURL\0".as_ptr(),
        ));

        if mf_startup(MF_VERSION, MFSTARTUP_LITE) < 0 {
            crate::abi_log("[video] MFStartup failed".to_string());
            return;
        }

        let wide_src = crate::backdrop::wide_z(&src_path.to_string_lossy());
        let mut d3d_session = crate::d3d11_video::D3d11VideoSession::new();
        let mut hw_decode = false;
        let open_reader = |enable_hw: bool, dxgi_mgr: *mut c_void| -> (*mut c_void, i32) {
            let mut attrs: *mut c_void = std::ptr::null_mut();
            let cap = if !dxgi_mgr.is_null() {
                4
            } else if enable_hw {
                3
            } else {
                2
            };
            if mf_create_attrs(&mut attrs, cap) >= 0 && !attrs.is_null() {
                // IMFAttributes::SetUINT32 is vtable slot 21.
                let set_u32: unsafe extern "system" fn(*mut c_void, *const Guid, u32) -> i32 =
                    std::mem::transmute(*com_vtbl(attrs).add(21));
                // `MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING` is mutually exclusive
                // with `MF_SOURCE_READER_D3D_MANAGER` (causes E_INVALIDARG 0x80070057);
                // when D3D11VA is active, `ID3D11VideoProcessorBlt` handles conversion & scaling.
                if dxgi_mgr.is_null() {
                    let _ = set_u32(attrs, &MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1);
                }
                // Prevent Media Foundation from pre-buffering dozens of uncompressed
                // 1080p/4K frames in its internal decoder queue (~250MB-1GB RAM).
                let _ = set_u32(attrs, &MF_LOW_LATENCY, 1);
                if enable_hw {
                    let _ = set_u32(attrs, &MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1);
                }
                if !dxgi_mgr.is_null() {
                    // IMFAttributes::SetUnknown is vtable slot 27
                    let set_unk: unsafe extern "system" fn(
                        *mut c_void,
                        *const crate::d3d11_video::Guid,
                        *mut c_void,
                    ) -> i32 = std::mem::transmute(*com_vtbl(attrs).add(27));
                    let _ = set_unk(
                        attrs,
                        &crate::d3d11_video::MF_SOURCE_READER_D3D_MANAGER,
                        dxgi_mgr,
                    );
                }
            }
            let mut r: *mut c_void = std::ptr::null_mut();
            let hr = mf_create_reader(wide_src.as_ptr(), attrs, &mut r);
            if !attrs.is_null() {
                com_release(attrs);
            }
            (r, hr)
        };

        let mgr_ptr = d3d_session
            .as_ref()
            .map(|s| s.dxgi_manager)
            .unwrap_or(std::ptr::null_mut());
        let (mut reader, mut hr) = open_reader(true, mgr_ptr);
        if hr >= 0 && !reader.is_null() {
            hw_decode = true;
        } else {
            crate::abi_log(format!(
                "[video] HW decode reader failed hr={hr:#x}, falling back to software"
            ));
            d3d_session = None;
            let (sw_r, sw_hr) = open_reader(false, std::ptr::null_mut());
            reader = sw_r;
            hr = sw_hr;
        }
        if hr < 0 || reader.is_null() {
            crate::abi_log(format!("[video] MFCreateSourceReaderFromURL failed hr={hr:#x}"));
            let _ = mf_shutdown();
            return;
        }

        // Prefer native NV12 output (avoids Media Foundation's full-res CPU
        // YUV->RGB32 conversion and cuts decoder->CPU bandwidth by 2.67x),
        // falling back to RGB32 if the codec/MFT rejects NV12.
        let set_subtype = |r: *mut c_void, subtype: &Guid| -> i32 {
            let mut req_type: *mut c_void = std::ptr::null_mut();
            if mf_create_media_type(&mut req_type) >= 0 && !req_type.is_null() {
                let set_guid: unsafe extern "system" fn(*mut c_void, *const Guid, *const Guid) -> i32 =
                    std::mem::transmute(*com_vtbl(req_type).add(24));
                let _ = set_guid(req_type, &MF_MT_MAJOR_TYPE, &MF_MEDIA_TYPE_VIDEO);
                let _ = set_guid(req_type, &MF_MT_SUBTYPE, subtype);
                // IMFSourceReader::SetCurrentMediaType is vtable slot 7
                let set_cur_type: unsafe extern "system" fn(
                    *mut c_void,
                    u32,
                    *mut u32,
                    *mut c_void,
                ) -> i32 = std::mem::transmute(*com_vtbl(r).add(7));
                let res = set_cur_type(
                    r,
                    MF_SOURCE_READER_FIRST_VIDEO_STREAM,
                    std::ptr::null_mut(),
                    req_type,
                );
                com_release(req_type);
                res
            } else {
                -1
            }
        };
        let mut is_nv12 = false;
        let mut mt_hr = set_subtype(reader, &MF_VIDEO_FORMAT_NV12);
        if mt_hr >= 0 {
            is_nv12 = true;
        } else {
            mt_hr = set_subtype(reader, &MF_VIDEO_FORMAT_RGB32);
        }
        if mt_hr < 0 && hw_decode {
            crate::abi_log(format!(
                "[video] HW decode rejected NV12/RGB32 hr={mt_hr:#x}, falling back to software"
            ));
            com_release(reader);
            d3d_session = None;
            let (sw_r, sw_hr) = open_reader(false, std::ptr::null_mut());
            if sw_hr < 0 || sw_r.is_null() {
                crate::abi_log(format!(
                    "[video] software fallback reader failed hr={sw_hr:#x}"
                ));
                let _ = mf_shutdown();
                return;
            }
            reader = sw_r;
            hw_decode = false;
            is_nv12 = false;
            let mut sw_mt_hr = set_subtype(reader, &MF_VIDEO_FORMAT_NV12);
            if sw_mt_hr >= 0 {
                is_nv12 = true;
            } else {
                sw_mt_hr = set_subtype(reader, &MF_VIDEO_FORMAT_RGB32);
            }
            if sw_mt_hr < 0 {
                crate::abi_log(format!(
                    "[video] software fallback rejected NV12/RGB32 hr={sw_mt_hr:#x} file={}",
                    src_path.display()
                ));
                com_release(reader);
                let _ = mf_shutdown();
                return;
            }
        } else if mt_hr < 0 {
            crate::abi_log(format!(
                "[video] SetCurrentMediaType failed hr={mt_hr:#x} file={}",
                src_path.display()
            ));
            com_release(reader);
            let _ = mf_shutdown();
            return;
        }

        // Read actual negotiated width, height, stride, and native FPS from GetCurrentMediaType (slot 6).
        let (mut vid_w, mut vid_h, mut vid_stride) = (640usize, 360usize, 640isize * 4);
        let mut source_fps: f32 = 30.0;
        let mut cur_type: *mut c_void = std::ptr::null_mut();
        let get_cur_type: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
            std::mem::transmute(*com_vtbl(reader).add(6));
        if get_cur_type(reader, MF_SOURCE_READER_FIRST_VIDEO_STREAM, &mut cur_type) >= 0
            && !cur_type.is_null()
        {
            let get_u64: unsafe extern "system" fn(*mut c_void, *const Guid, *mut u64) -> i32 =
                std::mem::transmute(*com_vtbl(cur_type).add(8));
            let get_u32: unsafe extern "system" fn(*mut c_void, *const Guid, *mut u32) -> i32 =
                std::mem::transmute(*com_vtbl(cur_type).add(7));
            let mut packed: u64 = 0;
            if get_u64(cur_type, &MF_MT_FRAME_SIZE, &mut packed) >= 0 {
                vid_w = ((packed >> 32) as u32).max(1) as usize;
                vid_h = ((packed & 0xFFFF_FFFF) as u32).max(1) as usize;
            }
            let mut fps_packed: u64 = 0;
            if get_u64(cur_type, &MF_MT_FRAME_RATE, &mut fps_packed) >= 0 {
                let num = (fps_packed >> 32) as u32;
                let den = (fps_packed & 0xFFFF_FFFF) as u32;
                if num > 0 && den > 0 {
                    let fps = num as f32 / den as f32;
                    if fps.is_finite() && fps > 0.0 && fps <= 240.0 {
                        source_fps = fps;
                    }
                }
            }
            let mut st_u32: u32 = 0;
            if get_u32(cur_type, &MF_MT_DEFAULT_STRIDE, &mut st_u32) >= 0 && st_u32 != 0 {
                vid_stride = (st_u32 as i32) as isize;
            } else {
                vid_stride = if is_nv12 {
                    vid_w as isize
                } else {
                    (vid_w * 4) as isize
                };
            }
            com_release(cur_type);
        }

        if let Ok(mut si) = source_info_lock().lock() {
            *si = Some(VideoSourceInfo {
                width: vid_w as u32,
                height: vid_h as u32,
                fps: source_fps,
            });
        }
        let clamped_q = clamp_quality_for_media(playback_state().quality, Some("video.mp4"));
        let clamped_fps = clamp_fps_for_media(playback_state().fps_limit, Some("video.mp4"));
        set_playback_state(|s| {
            if s.quality != clamped_q {
                s.quality = clamped_q;
            }
            if s.fps_limit != clamped_fps {
                s.fps_limit = clamped_fps;
            }
        });
        crate::embedded::gpui::notify_redraw();

        // Query total media duration via IMFSourceReader::GetPresentationAttribute (slot 12).
        let mut dur_pv = PropVariant {
            vt: 0,
            w1: 0,
            w2: 0,
            w3: 0,
            val: 0,
            pad: 0,
        };
        let get_pres_attr: unsafe extern "system" fn(
            *mut c_void,
            u32,
            *const Guid,
            *mut PropVariant,
        ) -> i32 = std::mem::transmute(*com_vtbl(reader).add(12));
        if get_pres_attr(reader, MF_SOURCE_READER_MEDIASOURCE, &MF_PD_DURATION, &mut dur_pv) >= 0
            && (dur_pv.vt == 21 || dur_pv.vt == 20)
        {
            VIDEO_DURATION_100NS.store(dur_pv.val.max(0), Ordering::Release);
        } else {
            VIDEO_DURATION_100NS.store(0, Ordering::Release);
        }
        VIDEO_POSITION_100NS.store(0, Ordering::Release);

        // IMFSourceReader::SetCurrentPosition (slot 8) & ReadSample (slot 9)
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

        // Reusable scratch buffers: zero per-frame 1MB+ heap allocations.
        let mut frame_buf: Vec<u8> = Vec::new();
        let mut blur_tmp: Vec<u8> = Vec::new();
        let mut blur_col_sum: Vec<[u32; 3]> = Vec::new();
        let mut bloom_tmp: Vec<u8> = Vec::new();
        let mut vig_x: Vec<u32> = Vec::new();
        let mut vig_y: Vec<u32> = Vec::new();
        let mut x_offsets: Vec<usize> = Vec::new();
        // Yield CPU scheduling to the UI thread and ABOVE_NORMAL audio thread.
        let k32 = LoadLibraryW(crate::backdrop::wide_z("kernel32.dll").as_ptr());
        if !k32.is_null() {
            let get_cur_thr = GetProcAddress(k32, b"GetCurrentThread\0".as_ptr());
            let set_thr_prio = GetProcAddress(k32, b"SetThreadPriority\0".as_ptr());
            if !get_cur_thr.is_null() && !set_thr_prio.is_null() {
                let gct: unsafe extern "system" fn() -> *mut c_void = std::mem::transmute(get_cur_thr);
                let stp: unsafe extern "system" fn(*mut c_void, i32) -> i32 =
                    std::mem::transmute(set_thr_prio);
                let _ = stp(gct(), 0); // THREAD_PRIORITY_NORMAL for smooth FPS
            }
        }

        let initial_fx = VideoEffectConfig::from_backdrop(&initial_cfg);
        let mut next_deadline = Instant::now();
        let mut sync_origin: Option<(Instant, i64)> = None;
        let mut last_speed_pct: u8 = playback_state().speed_pct;
        let mut pingpong_buf: Vec<DecodedFrame> = Vec::new();
        let mut pingpong_rev = false;
        let mut pingpong_idx: usize = 0;
        let mut finished_once = false;
        let mut logged_first_frame = false;
        let mut logged_buf_err = false;
        let mut wrote_poster = false;
        let mut poster_bgra: Vec<u8> = Vec::new();
        let mut poster_dim: (usize, usize) = (0, 0);
        let mut unbound_streak: u32 = 0;
        let mut rearm_epoch: u64 = 0;
        let mut consecutive_errors: u32 = 0;

        let (max_w, max_h) = quality_bounds(playback_state().quality);
        crate::abi_log(format!(
            "[video] started gen={gen_id} hw_decode={hw_decode} fmt={} size={vid_w}x{vid_h} target<={max_w}x{max_h} fps={source_fps:.2} stride={vid_stride} file={}",
            if is_nv12 { "NV12" } else { "RGB32" },
            src_path.display()
        ));

        while GENERATION.load(Ordering::Acquire) == gen_id {
            let seek_req = VIDEO_SEEK_REQ_100NS.swap(-1, Ordering::AcqRel);
            if seek_req >= 0 {
                let pv = PropVariant {
                    vt: VT_I8,
                    w1: 0,
                    w2: 0,
                    w3: 0,
                    val: seek_req,
                    pad: 0,
                };
                if set_pos(reader, &GUID_NULL, &pv) >= 0 {
                    VIDEO_POSITION_100NS.store(seek_req, Ordering::Release);
                    sync_origin = None;
                    finished_once = false;
                    pingpong_buf.clear();
                    pingpong_rev = false;
                    crate::video_audio::notify_video_seeked(seek_req);
                }
            }
            let pb = playback_state();
            if pb.speed_pct != last_speed_pct {
                last_speed_pct = pb.speed_pct;
                sync_origin = None;
            }
            crate::video_audio::set_playback_sync(pb.paused, pb.speed_pct);
            let fx_cfg = active_cfg_lock()
                .lock()
                .ok()
                .and_then(|g| g.as_ref().map(VideoEffectConfig::from_backdrop))
                .unwrap_or(initial_fx);

            if pb.loop_mode != 1 && !pingpong_buf.is_empty() {
                pingpong_buf.clear();
                pingpong_buf.shrink_to_fit();
                pingpong_rev = false;
                pingpong_idx = 0;
            }
            let (suspend_video, _) =
                crate::video_audio::evaluate_suspension(pb.paused, pb.loop_mode == 2 && finished_once);
            if wrote_poster && suspend_video {
                if !blur_tmp.is_empty() || !bloom_tmp.is_empty() || !blur_col_sum.is_empty() {
                    blur_tmp = Vec::new();
                    blur_col_sum = Vec::new();
                    bloom_tmp = Vec::new();
                    trim_process_working_set();
                }
                std::thread::sleep(Duration::from_millis(120));
                next_deadline = Instant::now();
                sync_origin = None;
                continue;
            }
            let mut gpu_filtered = false;
            let mut frame_size: Option<(usize, usize)> = None;
            let frame_src_is_pingpong;
            if pb.loop_mode == 1 && pingpong_rev && !pingpong_buf.is_empty() {
                let f = &pingpong_buf[pingpong_idx];
                frame_size = Some((f.w, f.h));
                frame_buf.clear();
                frame_buf.extend_from_slice(&f.bgra);
                if pingpong_idx == 0 {
                    pingpong_rev = false;
                } else {
                    pingpong_idx -= 1;
                }
                frame_src_is_pingpong = true;
            } else {
                frame_src_is_pingpong = false;
                let mut stream_idx: u32 = 0;
                let mut flags: u32 = 0;
                let mut ts: i64 = 0;
                let mut sample: *mut c_void = std::ptr::null_mut();
                let r = read_sample(
                    reader,
                    MF_SOURCE_READER_FIRST_VIDEO_STREAM,
                    0,
                    &mut stream_idx,
                    &mut flags,
                    &mut ts,
                    &mut sample,
                );
                if (flags & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED) != 0 {
                    let mut new_type: *mut c_void = std::ptr::null_mut();
                    if get_cur_type(reader, MF_SOURCE_READER_FIRST_VIDEO_STREAM, &mut new_type) >= 0
                        && !new_type.is_null()
                    {
                        let get_u64: unsafe extern "system" fn(*mut c_void, *const Guid, *mut u64) -> i32 =
                            std::mem::transmute(*com_vtbl(new_type).add(8));
                        let get_u32: unsafe extern "system" fn(*mut c_void, *const Guid, *mut u32) -> i32 =
                            std::mem::transmute(*com_vtbl(new_type).add(7));
                        let mut packed: u64 = 0;
                        if get_u64(new_type, &MF_MT_FRAME_SIZE, &mut packed) >= 0 {
                            vid_w = ((packed >> 32) as u32).max(1) as usize;
                            vid_h = ((packed & 0xFFFF_FFFF) as u32).max(1) as usize;
                        }
                        let mut st_u32: u32 = 0;
                        if get_u32(new_type, &MF_MT_DEFAULT_STRIDE, &mut st_u32) >= 0 && st_u32 != 0 {
                            vid_stride = (st_u32 as i32) as isize;
                        } else {
                            vid_stride = if is_nv12 {
                                vid_w as isize
                            } else {
                                (vid_w * 4) as isize
                            };
                        }
                        com_release(new_type);
                    }
                }
                if r < 0 || (flags & MF_SOURCE_READERF_ERROR) != 0 {
                    if !sample.is_null() {
                        com_release(sample);
                    }
                    consecutive_errors = consecutive_errors.saturating_add(1);
                    if consecutive_errors == 1 || consecutive_errors == 10 {
                        crate::abi_log(format!(
                            "[video] ReadSample error gen={gen_id} count={consecutive_errors} hr={r:#x} flags={flags:#x} hw={hw_decode} file={}",
                            src_path.display()
                        ));
                    }
                    if consecutive_errors >= 10 {
                        crate::abi_log(format!(
                            "[video] aborting gen={gen_id} after {consecutive_errors} consecutive ReadSample errors"
                        ));
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(30));
                    next_deadline = Instant::now();
                    continue;
                }
                // Keep video PTS paced to real time * speed_pct when `speed_pct > 100`
                // or `fps_limit < source_fps`. Never enter a decode-skip spiral when
                // `ReadSample` itself is the bottleneck (e.g. 4K RGB32 on CPU):
                // skipping frames via `ReadSample` still runs YUV->RGB32 per frame!
                let mut skip_count = 0u8;
                let max_skips = if pb.speed_pct > 105 || (pb.fps_limit > 0 && (pb.fps_limit as f32) < source_fps * 0.9) {
                    2u8
                } else {
                    0u8
                };
                while (flags & MF_SOURCE_READERF_ENDOFSTREAM) == 0
                    && !sample.is_null()
                    && skip_count < max_skips
                {
                    let now_pts = Instant::now();
                    let (orig_t, orig_pts) = match sync_origin {
                        Some((t, p)) if ts >= p => (t, p),
                        _ => {
                            sync_origin = Some((now_pts, ts));
                            break;
                        }
                    };
                    let speed = (pb.speed_pct as f64 / 100.0).clamp(0.25, 2.0);
                    let target_pts = orig_pts
                        + (now_pts.duration_since(orig_t).as_secs_f64() * 10_000_000.0 * speed)
                            as i64;
                    if target_pts - ts > 15_000_000 {
                        sync_origin = Some((now_pts, ts));
                        break;
                    }
                    let frame_step_100ns = (10_000_000.0 / source_fps.clamp(1.0, 240.0) as f64) as i64;
                    if ts + frame_step_100ns * 2 >= target_pts {
                        break;
                    }
                    com_release(sample);
                    sample = std::ptr::null_mut();
                    skip_count += 1;
                    let r2 = read_sample(
                        reader,
                        MF_SOURCE_READER_FIRST_VIDEO_STREAM,
                        0,
                        &mut stream_idx,
                        &mut flags,
                        &mut ts,
                        &mut sample,
                    );
                    if r2 < 0 || (flags & MF_SOURCE_READERF_ERROR) != 0 {
                        break;
                    }
                }
                if (flags & MF_SOURCE_READERF_ENDOFSTREAM) != 0 {
                    consecutive_errors = 0;
                    if !sample.is_null() {
                        com_release(sample);
                    }
                    sync_origin = None;
                    match pb.loop_mode {
                        1 if !pingpong_buf.is_empty() => {
                            pingpong_rev = true;
                            pingpong_idx = pingpong_buf.len().saturating_sub(2);
                        }
                        2 => {
                            finished_once = true;
                        }
                        _ => {
                            let pv = PropVariant {
                                vt: VT_I8,
                                w1: 0,
                                w2: 0,
                                w3: 0,
                                val: 0,
                                pad: 0,
                            };
                            let _ = set_pos(reader, &GUID_NULL, &pv);
                            pingpong_buf.clear();
                            crate::video_audio::notify_video_looped();
                        }
                    }
                } else if !sample.is_null() {
                    consecutive_errors = 0;
                    VIDEO_POSITION_100NS.store(ts.max(0), Ordering::Release);
                    crate::video_audio::update_video_pts(ts);
                    let mut media_buf: *mut c_void = std::ptr::null_mut();
                    // Fast zero-copy path: if the sample has a single buffer, grab it
                    // directly via `IMFSample::GetBufferByIndex` (vtable slot 38) instead
                    // of `ConvertToContiguousBuffer` (slot 41), avoiding an extra 8MB copy.
                    let get_count: unsafe extern "system" fn(*mut c_void, *mut u32) -> i32 =
                        std::mem::transmute(*com_vtbl(sample).add(37));
                    let mut buf_count: u32 = 0;
                    let mut buf_hr: i32 = -1;
                    if get_count(sample, &mut buf_count) >= 0 && buf_count == 1 {
                        let get_buf: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
                            std::mem::transmute(*com_vtbl(sample).add(38));
                        buf_hr = get_buf(sample, 0, &mut media_buf);
                    }
                    if buf_hr < 0 || media_buf.is_null() {
                        // Fallback: `IMFSample::ConvertToContiguousBuffer` (vtable slot 41).
                        let to_buf: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                            std::mem::transmute(*com_vtbl(sample).add(41));
                        buf_hr = to_buf(sample, &mut media_buf);
                    }
                    if buf_hr >= 0 && !media_buf.is_null() {
                        let gpu_res = if let Some(ref mut sess) = d3d_session {
                            sess.convert_dxgi_buffer_to_bgra_with_filters(
                                media_buf,
                                vid_w as u32,
                                vid_h as u32,
                                max_w,
                                max_h,
                                fx_cfg.background_brightness,
                                fx_cfg.background_contrast,
                                fx_cfg.background_saturation,
                                &mut frame_buf,
                            )
                        } else {
                            None
                        };
                        if let Some((dw, dh)) = gpu_res {
                            gpu_filtered = true;
                            frame_size = Some((dw, dh));
                            if pb.loop_mode == 1
                                && LIVE_TEXTURE_SINK.load(Ordering::Acquire)
                                && pingpong_buf.len() < pingpong_frame_cap(dw, dh)
                            {
                                pingpong_buf.push(DecodedFrame {
                                    w: dw,
                                    h: dh,
                                    bgra: frame_buf.clone(),
                                });
                            }
                        } else {
                            // IMFMediaBuffer::Lock (slot 3) & Unlock (slot 4)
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
                                let raw = std::slice::from_raw_parts(ptr, cur_len as usize);
                                let (dw, dh) = if is_nv12 {
                                    downscale_nv12_to_bgra_into(
                                        raw,
                                        vid_w,
                                        vid_h,
                                        vid_stride,
                                        max_w,
                                        max_h,
                                        &mut frame_buf,
                                        &mut x_offsets,
                                    )
                                } else {
                                    downscale_bgra_into(
                                        raw,
                                        vid_w,
                                        vid_h,
                                        vid_stride,
                                        max_w,
                                        max_h,
                                        &mut frame_buf,
                                        &mut x_offsets,
                                    )
                                };
                                if dw > 0 && dh > 0 {
                                    frame_size = Some((dw, dh));
                                    if pb.loop_mode == 1
                                        && LIVE_TEXTURE_SINK.load(Ordering::Acquire)
                                        && pingpong_buf.len() < pingpong_frame_cap(dw, dh)
                                    {
                                        pingpong_buf.push(DecodedFrame {
                                            w: dw,
                                            h: dh,
                                            bgra: frame_buf.clone(),
                                        });
                                    }
                                }
                                let _ = unlock_fn(media_buf);
                            }
                        }
                        com_release(media_buf);
                    } else if !logged_buf_err {
                        logged_buf_err = true;
                        crate::abi_log(format!(
                            "[video] ConvertToContiguousBuffer failed gen={gen_id} hr={buf_hr:#x}"
                        ));
                    }
                    com_release(sample);
                }
            }

            let _ = frame_src_is_pingpong;
            if let Some((dw, dh)) = frame_size {
                let cpu_fx_cfg = if gpu_filtered {
                    VideoEffectConfig {
                        background_brightness: 1.0,
                        background_contrast: 1.0,
                        background_saturation: 1.0,
                        ..fx_cfg
                    }
                } else {
                    fx_cfg
                };
                if has_video_effects(cpu_fx_cfg, &pb) {
                    apply_video_effects_inplace(
                        &mut frame_buf,
                        dw,
                        dh,
                        cpu_fx_cfg,
                        &pb,
                        &mut blur_tmp,
                        &mut blur_col_sum,
                        &mut bloom_tmp,
                        &mut vig_x,
                        &mut vig_y,
                    );
                } else {
                    if !blur_tmp.is_empty() {
                        blur_tmp = Vec::new();
                    }
                    if !blur_col_sum.is_empty() {
                        blur_col_sum = Vec::new();
                    }
                    if !bloom_tmp.is_empty() {
                        bloom_tmp = Vec::new();
                    }
                }
                let out_buf: &mut Vec<u8> = &mut frame_buf;
                let seq = FRAME_SEQ.fetch_add(1, Ordering::AcqRel) + 1;
                if seq == 30 || (vid_w >= 1920 && seq % 300 == 0) || seq % 900 == 0 {
                    trim_process_working_set();
                }

                // Write a single static poster BMP once per loaded video so the
                // backdrop and Studio preview render immediately with zero
                // per-frame disk spam, zero GPUI ImageCache bloat, zero flicker,
                // and zero OOM crash.
                if !wrote_poster {
                    let live_sink = LIVE_TEXTURE_SINK.load(Ordering::Acquire);
                    if live_sink {
                        crate::video_atlas_sink::arm_poster(gen_id, dw, dh, out_buf);
                    }
                    let poster_name = poster_filename(gen_id, 0);
                    let out_path = dir.join(&poster_name);
                    match crate::backdrop::write_bmp_bgra(&out_path, dw, dh, out_buf) {
                        Ok(()) => {
                            wrote_poster = true;
                            if live_sink {
                                poster_bgra = out_buf.clone();
                                poster_dim = (dw, dh);
                            }
                            if !logged_first_frame {
                                logged_first_frame = true;
                                crate::abi_log(format!(
                                    "[video] poster ready gen={gen_id} seq={seq} size={dw}x{dh} live_sink={live_sink} path={}",
                                    out_path.display()
                                ));
                            }
                            if let Ok(mut fp) = frame_path_lock().lock() {
                                *fp = Some(out_path.to_string_lossy().to_string());
                            }
                            cleanup_video_frames(&dir, Some(&poster_name));
                            crate::embedded::gpui::request_redraw_from_worker();
                            if !live_sink {
                                // Avoid decoding frames into a void when the
                                // in-memory GPUI texture sink is unavailable.
                                break;
                            }
                        }
                        Err(e) => {
                            if !logged_first_frame {
                                crate::abi_log(format!("[video] write_bmp_bgra failed: {e}"));
                            }
                            break;
                        }
                    }
                } else if LIVE_TEXTURE_SINK.load(Ordering::Acquire) {
                    // Zero-disk, zero-leak, O(1) swap live frame update: swap
                    // the active frame buffer into the single staging slot;
                    // `video_atlas_sink` uploads it in-place to the bound
                    // DirectXAtlas tile on the D3D11 render thread, and
                    // `WM_PV_VIDEO_REDRAW` refreshes the UI thread safely.
                    if crate::video_atlas_sink::submit_frame_swap(gen_id, dw, dh, out_buf) {
                        unbound_streak = 0;
                        if crate::video_atlas_sink::has_pending_frame() {
                            crate::embedded::gpui::request_video_frame_redraw();
                        }
                    } else {
                        unbound_streak = unbound_streak.saturating_add(1);
                        if unbound_streak >= 8 {
                            unbound_streak = 0;
                            rearm_epoch = rearm_epoch.saturating_add(1);
                            // Keep poster pixels stable per `gen_id` while cycling a
                            // fixed ring of filenames so GPUI ImageCache hits always
                            // match `arm_poster` and `intern_arc_path` never fills up.
                            if poster_bgra.is_empty() || poster_dim != (dw, dh) {
                                poster_bgra = out_buf.clone();
                                poster_dim = (dw, dh);
                            }
                            crate::video_atlas_sink::arm_poster(gen_id, dw, dh, &poster_bgra);
                            let poster_name = poster_filename(gen_id, rearm_epoch);
                            let out_path = dir.join(&poster_name);
                            if crate::backdrop::write_bmp_bgra(&out_path, dw, dh, &poster_bgra).is_ok() {
                                if let Ok(mut fp) = frame_path_lock().lock() {
                                    *fp = Some(out_path.to_string_lossy().to_string());
                                }
                                cleanup_video_frames(&dir, Some(&poster_name));
                            }
                            crate::embedded::gpui::request_redraw_from_worker();
                        } else if seq % 3 == 0 {
                            // Tile temporarily unbound; poke UI redraw periodically so GPUI re-uploads.
                            crate::embedded::gpui::request_redraw_from_worker();
                        }
                    }
                }
            }

            let effective_fps_limit = if UNFOCUSED_LOW_FPS.load(Ordering::Acquire)
                && crate::embedded::pages::win32_input::is_window_unfocused()
            {
                if pb.fps_limit == 0 {
                    15
                } else {
                    pb.fps_limit.min(15)
                }
            } else {
                pb.fps_limit
            };
            let interval = Duration::from_micros(target_frame_interval_us(
                source_fps,
                effective_fps_limit,
                pb.speed_pct,
            ));
            next_deadline += interval;
            let now = Instant::now();
            if next_deadline > now {
                std::thread::sleep(next_deadline - now);
            } else if now.duration_since(next_deadline) > interval.saturating_mul(2) {
                // Resync pacing after a stall or pause instead of bursting frames.
                next_deadline = now;
            }
        }

        com_release(reader);
        let _ = mf_shutdown();
    }
}

struct WorkerReset;
impl Drop for WorkerReset {
    fn drop(&mut self) {
        WORKER_RUNNING.store(false, Ordering::Release);
    }
}
fn scopeguard_reset() -> WorkerReset {
    WorkerReset
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_playback_is_720p_30fps() {
        let d = VideoPlaybackState::default();
        assert_eq!(d.fps_limit, 30);
        assert_eq!(d.quality, 3);
        assert_eq!(quality_bounds(d.quality), (1280, 720));
    }

    #[test]
    fn fps_and_quality_guards_detect_image_and_video() {
        assert!(!is_fps_allowed(30, None));
        assert!(!is_fps_allowed(30, Some("wall.png")));
        assert!(!is_fps_allowed(0, Some("wall.jpg")));
        assert!(is_quality_allowed(0, None));
        assert!(is_quality_allowed(3, Some("wall.png")));
        if let Ok(mut si) = source_info_lock().lock() {
            *si = Some(VideoSourceInfo {
                width: 1280,
                height: 720,
                fps: 30.0,
            });
        }
        assert!(is_fps_allowed(0, Some("bg.mp4")));
        assert!(is_fps_allowed(30, Some("bg.mp4")));
        assert!(!is_fps_allowed(60, Some("bg.mp4")));
        assert!(is_quality_allowed(3, Some("bg.mp4"))); // 720p
        assert!(!is_quality_allowed(4, Some("bg.mp4"))); // 1080p > 720p
        assert_eq!(clamp_quality_for_media(6, Some("bg.mp4")), 3); // 2160p -> 720p
        assert_eq!(clamp_fps_for_media(60, Some("bg.mp4")), 30); // 60 -> 30
        if let Ok(mut si) = source_info_lock().lock() {
            *si = None;
        }
    }

    #[test]
    fn video_extension_detection_covers_common_formats() {
        assert!(is_video_extension("C:/tmp/loop.mp4"));
        assert!(is_video_extension("https://example.com/bg.webm?t=1"));
        assert!(is_video_extension("clip.MOV"));
        assert!(is_video_extension("file:////?/C:/Users/test/bg%20[id].mp4"));
        assert!(is_video_extension("\\\\?\\C:\\Users\\test\\bg.mp4"));
        assert!(is_video_extension("https://example.com/bg.webm#loop"));
        assert!(is_video_extension("file:///C:/Users/test/Symphony #tag [FWvCZxQ1tRM].mp4"));
        assert!(is_video_extension("C:\\Users\\test\\Song #1 #2 [id].mp4"));
        assert!(!is_video_extension("wallpaper.png"));
        assert!(!is_video_extension("banner.jpg"));
    }

    #[test]
    fn poster_filename_cycles_within_bounded_ring() {
        use std::collections::HashSet;
        let mut seen = HashSet::new();
        for epoch in 0..200u64 {
            let name = poster_filename(7, epoch);
            assert!(name.starts_with("poster_7_s") && name.ends_with(".bmp"));
            if epoch > 0 {
                assert_ne!(name, poster_filename(7, epoch - 1));
            }
            seen.insert(name);
        }
        assert_eq!(seen.len() as u64, POSTER_RING_SLOTS);
    }

    #[test]
    fn apply_video_effects_mirror_and_grayscale_work() {
        let frame = DecodedFrame {
            w: 2,
            h: 1,
            bgra: vec![0, 0, 255, 255, 255, 0, 0, 255], // red, blue
        };
        let cfg = BackdropConfig::default();
        let pb = VideoPlaybackState {
            mirror: true,
            grayscale: true,
            ..Default::default()
        };
        let out = apply_video_effects(&frame, &cfg, &pb);
        assert_eq!(out.len(), 8);
        // Mirrored: pixel 0 was blue -> grayscale, pixel 1 was red -> grayscale
        assert_eq!(out[0], out[1]);
        assert_eq!(out[1], out[2]);
        assert_eq!(out[4], out[5]);
        assert_eq!(out[5], out[6]);
    }

    #[test]
    fn pingpong_frame_cap_respects_budget() {
        let cap_640x360 = pingpong_frame_cap(640, 360);
        assert!(cap_640x360 >= 1);
        assert!(cap_640x360 * 640 * 360 * 4 <= PINGPONG_MAX_BYTES);
        assert_eq!(pingpong_frame_cap(16, 16), 60);
    }

    #[test]
    fn box_blur_row_major_and_reciprocal_preserve_solid_color() {
        let w = 16;
        let h = 12;
        let mut src = Vec::with_capacity(w * h * 4);
        for _ in 0..(w * h) {
            src.extend_from_slice(&[40, 120, 200, 255]);
        }
        let mut tmp = vec![0u8; src.len()];
        let mut dst = vec![0u8; src.len()];
        crate::backdrop::box_blur_h(&src, &mut tmp, w, h, 4);
        crate::backdrop::box_blur_v(&tmp, &mut dst, w, h, 4);
        assert_eq!(dst, src);
    }

    #[test]
    fn downscale_bgra_into_reuses_buffer() {
        let src = vec![0x80u8; 4 * 4 * 4];
        let mut buf = Vec::with_capacity(64);
        let mut x_offsets = Vec::new();
        let ptr_before = buf.as_ptr();
        let (dw, dh) = downscale_bgra_into(&src, 4, 4, 16, 2, 2, &mut buf, &mut x_offsets);
        assert_eq!((dw, dh), (2, 2));
        assert_eq!(buf.len(), 16);
        assert_eq!(buf.as_ptr(), ptr_before);
    }

    #[test]
    fn quality_bounds_and_fps_pacing_behave_as_expected() {
        assert_eq!(quality_bounds(0), (480, 270));
        assert_eq!(quality_bounds(1), (640, 360));
        assert_eq!(quality_bounds(2), (960, 540));
        assert_eq!(quality_bounds(3), (1280, 720));
        assert_eq!(quality_bounds(4), (1920, 1080));
        assert_eq!(quality_bounds(5), (2560, 1440));
        assert_eq!(quality_bounds(6), (3840, 2160));
        assert_eq!(quality_bounds(99), (640, 360));

        // Follow source video FPS when fps_limit == 0
        assert_eq!(target_frame_interval_ms(240.0, 0, 100), 4);
        assert_eq!(target_frame_interval_ms(60.0, 0, 100), 17);
        assert_eq!(target_frame_interval_ms(24.0, 0, 100), 42);
        // Clamp down when user sets a lower FPS cap
        assert_eq!(target_frame_interval_ms(240.0, 120, 100), 8);
        assert_eq!(target_frame_interval_ms(60.0, 24, 100), 42);
        assert_eq!(target_frame_interval_ms(60.0, 15, 100), 67);
        // Never speed up past source FPS when cap is higher
        assert_eq!(target_frame_interval_ms(24.0, 240, 100), 42);
        // Respect playback speed multiplier
        assert_eq!(target_frame_interval_ms(30.0, 0, 200), 17);
    }
}
