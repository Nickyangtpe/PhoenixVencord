//! Local backdrop image download, Gaussian-like blur caching, and state for
//! FrostedGlass / custom `.theme.css` backgrounds.
//!
//! Uses Windows built-in `urlmon.dll` (`URLDownloadToFileW`) and `gdiplus.dll`
//! loaded dynamically so `pv-loader` needs no extra crate dependencies.

use pv_core::BackdropConfig;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Debug)]
struct ActiveBackdrop {
    key: u64,
    config: BackdropConfig,
    cached_uri: Option<String>,
    cached_path: Option<String>,
}

static ACTIVE_BG_FIT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(2);

pub fn bg_fit() -> u8 {
    ACTIVE_BG_FIT.load(std::sync::atomic::Ordering::Acquire).min(3)
}

pub fn set_bg_fit(fit: u8) {
    ACTIVE_BG_FIT.store(fit.min(3), std::sync::atomic::Ordering::Release);
}

static STATE: OnceLock<Mutex<Option<ActiveBackdrop>>> = OnceLock::new();

fn state_lock() -> &'static Mutex<Option<ActiveBackdrop>> {
    STATE.get_or_init(|| Mutex::new(None))
}

pub fn active_config() -> Option<BackdropConfig> {
    state_lock().lock().ok()?.as_ref().map(|s| s.config.clone())
}

static PREVIEW_IN_FLIGHT: OnceLock<Mutex<std::collections::HashSet<u64>>> = OnceLock::new();
static PREVIEW_READY_EPOCH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub(crate) fn preview_ready_epoch() -> u64 {
    PREVIEW_READY_EPOCH.load(std::sync::atomic::Ordering::Acquire)
}

/// Returns a local cached image path for `cfg` if already on disk; otherwise
/// spawns a background download/process task (for `http://`/`https://` or local
/// image files) and calls `notify_redraw()` once ready so theme grid cards
/// display real background thumbnails.
pub(crate) fn ensure_cached_preview_image(cfg: &BackdropConfig) -> Option<String> {
    let url = cfg.image_url.trim();
    if url.is_empty() {
        return None;
    }
    if crate::video_backdrop::is_video_extension(url) {
        return crate::video_backdrop::ensure_video_poster_preview(url);
    }
    if url.starts_with("file://") {
        let local = strip_file_uri(url);
        if local.exists() {
            return Some(local.to_string_lossy().to_string());
        }
        return None;
    }
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        let p = Path::new(url);
        if p.exists() {
            return Some(p.to_string_lossy().to_string());
        }
        return None;
    }
    let key = fnv1a_key(cfg);
    let dir = cache_dir();
    let out_png = dir.join(format!("backdrop_{key:016x}.png"));
    if out_png.exists() {
        return Some(out_png.to_string_lossy().to_string());
    }
    let out_bmp = dir.join(format!("backdrop_{key:016x}.bmp"));
    if out_bmp.exists() {
        return Some(out_bmp.to_string_lossy().to_string());
    }
    let in_flight = PREVIEW_IN_FLIGHT.get_or_init(|| Mutex::new(std::collections::HashSet::new()));
    let should_spawn = in_flight
        .lock()
        .map(|mut set| set.insert(key))
        .unwrap_or(false);
    if should_spawn {
        let cfg_clone = cfg.clone();
        std::thread::Builder::new()
            .name("pv-preview-bg".to_string())
            .spawn(move || {
                let _ = std::fs::create_dir_all(&dir);
                let src_path = dir.join(format!("src_{key:016x}.img"));
                if download_url(&cfg_clone.image_url, &src_path) {
                    let _ = process_and_save(&src_path, &out_png, &out_bmp, &cfg_clone);
                }
                if let Some(m) = PREVIEW_IN_FLIGHT.get() {
                    if let Ok(mut set) = m.lock() {
                        set.remove(&key);
                    }
                }
                PREVIEW_READY_EPOCH.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
                crate::embedded::gpui::request_redraw_from_worker();
            })
            .ok();
    }
    None
}

#[allow(dead_code)]
pub fn cached_uri() -> Option<String> {
    state_lock()
        .lock()
        .ok()?
        .as_ref()
        .and_then(|s| s.cached_uri.clone())
}

#[allow(dead_code)]
pub fn cached_path() -> Option<String> {
    if let Some(vf) = crate::video_backdrop::current_frame_path() {
        return Some(vf);
    }
    state_lock()
        .lock()
        .ok()?
        .as_ref()
        .and_then(|s| s.cached_path.clone())
}

fn fnv1a_key(cfg: &BackdropConfig) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    feed(cfg.image_url.as_bytes());
    feed(&cfg.blur_px.to_bits().to_le_bytes());
    feed(&[cfg.blur_mode]);
    feed(&cfg.background_brightness.to_bits().to_le_bytes());
    feed(&cfg.background_contrast.to_bits().to_le_bytes());
    feed(&cfg.background_saturation.to_bits().to_le_bytes());
    feed(&cfg.tint_colour.unwrap_or(0).to_le_bytes());
    feed(&cfg.tint_brightness.to_bits().to_le_bytes());
    h
}

pub(crate) fn cache_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("PV_CONFIG_DIR") {
        return PathBuf::from(dir).join("cache");
    }
    if let Some(cfg_path) = std::env::var_os("PV_CONFIG") {
        if let Some(parent) = Path::new(&cfg_path).parent() {
            if !parent.as_os_str().is_empty() {
                return parent.join("cache");
            }
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local).join("PhoenixVencord").join("cache");
    }
    std::env::temp_dir().join("pv_backdrop_cache")
}

fn dir_entry_size(path: &Path) -> u64 {
    if path.is_file() {
        return std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    }
    if path.is_dir() {
        let mut total = 0u64;
        if let Ok(rd) = std::fs::read_dir(path) {
            for ent in rd.flatten() {
                total = total.saturating_add(dir_entry_size(&ent.path()));
            }
        }
        return total;
    }
    0
}

fn remove_file_counted(path: &Path, files: &mut usize, bytes: &mut u64) {
    if let Ok(meta) = std::fs::metadata(path) {
        if meta.is_file() && std::fs::remove_file(path).is_ok() {
            *files += 1;
            *bytes = bytes.saturating_add(meta.len());
        }
    }
}

fn remove_dir_counted(path: &Path, files: &mut usize, bytes: &mut u64) {
    if !path.is_dir() {
        return;
    }
    let size = dir_entry_size(path);
    let count = count_files_in_dir(path).max(1);
    if std::fs::remove_dir_all(path).is_ok() {
        *files += count;
        *bytes = bytes.saturating_add(size);
    }
}

fn count_files_in_dir(dir: &Path) -> usize {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return 0;
    };
    let mut n = 0usize;
    for ent in rd.flatten() {
        let p = ent.path();
        if p.is_dir() {
            n += count_files_in_dir(&p);
        } else if p.is_file() {
            n += 1;
        }
    }
    n
}

fn poster_hash_for_path(p: &Path) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in p.to_string_lossy().as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Removes unused disk caches under `cache_dir()` (inactive backdrop images,
/// stale video frame BMPs, orphaned video posters, inactive themepack extracts,
/// and orphaned preset `.unpacked/` folders) without touching currently active
/// assets. Returns `(removed_file_count, freed_bytes)`.
pub(crate) fn clear_unused_cache_in(
    cache_root: &Path,
    media_lib_dir: &Path,
    active_backdrop_file: Option<&Path>,
    active_video_frame: Option<&Path>,
    active_poster_hashes: &[u64],
    active_themepack_dir_name: Option<&str>,
) -> (usize, u64) {
    let mut files = 0usize;
    let mut bytes = 0u64;

    // 1. Top-level backdrop_* / src_* files in `cache_root`.
    if let Ok(rd) = std::fs::read_dir(cache_root) {
        for ent in rd.flatten() {
            let p = ent.path();
            if !p.is_file() {
                continue;
            }
            if active_backdrop_file.is_some_and(|act| act == p) {
                continue;
            }
            let name = ent.file_name().to_string_lossy().to_string();
            if name.starts_with("backdrop_") || name.starts_with("src_") {
                remove_file_counted(&p, &mut files, &mut bytes);
            }
        }
    }

    // 2. Stale video_frames/*.bmp (keep only active_video_frame).
    let vf_dir = cache_root.join("video_frames");
    if let Ok(rd) = std::fs::read_dir(&vf_dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.is_file() && !active_video_frame.is_some_and(|act| act == p) {
                remove_file_counted(&p, &mut files, &mut bytes);
            }
        }
    }

    // 3. Unused video posters (vposter_<16hex>_*).
    let posters_dir = cache_root.join("posters");
    if let Ok(rd) = std::fs::read_dir(&posters_dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if !p.is_file() {
                continue;
            }
            let name = ent.file_name().to_string_lossy().to_string();
            let keep = name
                .strip_prefix("vposter_")
                .and_then(|rest| rest.get(..16))
                .and_then(|hex| u64::from_str_radix(hex, 16).ok())
                .is_some_and(|h| active_poster_hashes.contains(&h));
            if !keep {
                remove_file_counted(&p, &mut files, &mut bytes);
            }
        }
    }

    // 4. Inactive unpacked themepacks in `cache/themepacks/`.
    let tp_dir = cache_root.join("themepacks");
    if let Ok(rd) = std::fs::read_dir(&tp_dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            let name = ent.file_name().to_string_lossy().to_string();
            if active_themepack_dir_name.is_some_and(|act| act == name) {
                continue;
            }
            if p.is_dir() {
                remove_dir_counted(&p, &mut files, &mut bytes);
            } else if p.is_file() {
                remove_file_counted(&p, &mut files, &mut bytes);
            }
        }
    }

    // 5. Orphaned preset `.unpacked/<stem>/` folders whose `.zip` no longer exists.
    let presets_dir = media_lib_dir.join("presets");
    let unpacked_dir = presets_dir.join(".unpacked");
    if let Ok(rd) = std::fs::read_dir(&unpacked_dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if !p.is_dir() {
                continue;
            }
            let zip_exists = ent
                .file_name()
                .to_str()
                .is_some_and(|stem| presets_dir.join(format!("{stem}.zip")).is_file());
            if !zip_exists {
                remove_dir_counted(&p, &mut files, &mut bytes);
            }
        }
    }

    (files, bytes)
}

pub(crate) fn clear_unused_cache() -> (usize, u64) {
    let cache_root = cache_dir();
    let media_lib_dir = crate::media_library_dir();
    let active_bg = state_lock()
        .lock()
        .ok()
        .and_then(|g| g.as_ref().and_then(|s| s.cached_path.clone()))
        .map(PathBuf::from);
    let active_vf = crate::video_backdrop::current_frame_path().map(PathBuf::from);

    let mut poster_hashes: Vec<u64> = pv_core::media_library::list_media_library(&media_lib_dir)
        .into_iter()
        .filter(|it| it.is_video)
        .map(|it| poster_hash_for_path(&media_lib_dir.join(&it.rel_path)))
        .collect();
    if let Some(cfg) = active_config() {
        let local = strip_file_uri(&cfg.image_url);
        poster_hashes.push(poster_hash_for_path(&local));
    }

    let active_tp_dir = crate::host_state()
        .lock()
        .ok()
        .and_then(|h| h.config.theme.css_file.clone())
        .and_then(|css_path| {
            let p = Path::new(&css_path);
            if !pv_core::is_theme_pack_path(p) {
                return None;
            }
            let raw = std::fs::read(p).ok()?;
            let mut h: u64 = 0xcbf2_9ce4_8422_2325;
            for b in raw {
                h ^= b as u64;
                h = h.wrapping_mul(0x0100_0000_01b3);
            }
            Some(format!("pack_{h:016x}"))
        });

    let res = clear_unused_cache_in(
        &cache_root,
        &media_lib_dir,
        active_bg.as_deref(),
        active_vf.as_deref(),
        &poster_hashes,
        active_tp_dir.as_deref(),
    );
    crate::video_backdrop::trim_process_working_set();
    res
}

fn path_to_file_uri(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    let raw = raw
        .strip_prefix("//?/UNC/")
        .map(|rest| format!("//{rest}"))
        .or_else(|| raw.strip_prefix("//?/").map(|rest| rest.to_string()))
        .unwrap_or(raw);
    let encoded = raw.replace(' ', "%20");
    if encoded.starts_with('/') {
        format!("file://{encoded}")
    } else {
        format!("file:///{encoded}")
    }
}

/// Updates the active backdrop configuration. If the image URL / blur / tint
/// changed, downloads and blurs the image on a background thread and triggers
/// a GPUI redraw once the cached file is ready.
pub fn update_config(cfg: Option<BackdropConfig>) {
    let Some(cfg) = cfg else {
        crate::video_backdrop::stop();
        let cleared = if let Ok(mut g) = state_lock().lock() {
            g.take().is_some()
        } else {
            false
        };
        if cleared {
            crate::abi_log("[backdrop] cleared active backdrop".to_string());
            crate::embedded::gpui::notify_redraw();
        }
        return;
    };
    if crate::video_backdrop::is_video_extension(&cfg.image_url) {
        if let Ok(mut g) = state_lock().lock() {
            *g = Some(ActiveBackdrop {
                key: fnv1a_key(&cfg),
                config: cfg.clone(),
                cached_uri: None,
                cached_path: None,
            });
        }
        crate::video_backdrop::start_or_update(cfg);
        return;
    }
    crate::video_backdrop::stop();
    let key = fnv1a_key(&cfg);
    let need_spawn = if let Ok(mut g) = state_lock().lock() {
        if let Some(cur) = g.as_mut() {
            if cur.key == key {
                cur.config = cfg.clone();
                false
            } else {
                *cur = ActiveBackdrop {
                    key,
                    config: cfg.clone(),
                    cached_uri: None,
                    cached_path: None,
                };
                true
            }
        } else {
            *g = Some(ActiveBackdrop {
                key,
                config: cfg.clone(),
                cached_uri: None,
                cached_path: None,
            });
            true
        }
    } else {
        false
    };
    if need_spawn {
        std::thread::Builder::new()
            .name("pv-backdrop".to_string())
            .spawn(move || prepare_backdrop_worker(key, cfg))
            .ok();
    }
}

fn prepare_backdrop_worker(key: u64, cfg: BackdropConfig) {
    let dir = cache_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        crate::abi_log(format!("[backdrop] failed to create cache dir {}", dir.display()));
        return;
    }
    let out_bmp = dir.join(format!("backdrop_{key:016x}.bmp"));
    let out_png = dir.join(format!("backdrop_{key:016x}.png"));
    let cached = if out_png.exists() {
        Some(out_png.clone())
    } else if out_bmp.exists() {
        Some(out_bmp.clone())
    } else {
        let src_path = dir.join(format!("src_{key:016x}.img"));
        let fetched = if cfg.image_url.starts_with("http://") || cfg.image_url.starts_with("https://") {
            download_url(&cfg.image_url, &src_path)
        } else {
            let local = strip_file_uri(&cfg.image_url);
            std::fs::copy(local, &src_path).is_ok()
        };
        if !fetched {
            crate::abi_log(format!("[backdrop] failed to fetch {}", cfg.image_url));
            return;
        }
        match process_and_save(&src_path, &out_png, &out_bmp, &cfg) {
            Ok(p) => Some(p),
            Err(e) => {
                crate::abi_log(format!("[backdrop] process failed: {e}"));
                None
            }
        }
    };
    let Some(final_path) = cached else {
        return;
    };
    let uri = path_to_file_uri(&final_path);
    let raw = final_path.to_string_lossy().to_string();
    let updated = if let Ok(mut g) = state_lock().lock() {
        if let Some(cur) = g.as_mut() {
            if cur.key == key {
                cur.cached_uri = Some(uri.clone());
                cur.cached_path = Some(raw.clone());
                true
            } else {
                false
            }
        } else {
            false
        }
    } else {
        false
    };
    if updated {
        crate::abi_log(format!("[backdrop] ready uri={uri} blur={}px", cfg.blur_px));
        crate::embedded::gpui::request_redraw_from_worker();
    }
}

pub(crate) fn strip_file_uri(s: &str) -> PathBuf {
    let mut stripped = s.trim();
    if let Some(rest) = stripped.strip_prefix("file:////?/") {
        stripped = rest;
    } else if let Some(rest) = stripped.strip_prefix("file:///") {
        stripped = rest;
    } else if let Some(rest) = stripped.strip_prefix("file://") {
        stripped = rest;
    }
    if let Some(rest) = stripped
        .strip_prefix("//?/")
        .or_else(|| stripped.strip_prefix("\\\\?\\"))
        .or_else(|| stripped.strip_prefix("/?/"))
    {
        stripped = rest;
    }
    let decoded = percent_decode_utf8(stripped);
    PathBuf::from(decoded)
}

fn percent_decode_utf8(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| input.replace("%20", " "))
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub(crate) fn wide_z(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

extern "system" {
    fn LoadLibraryW(lpLibFileName: *const u16) -> *mut c_void;
    fn GetProcAddress(hModule: *mut c_void, lpProcName: *const u8) -> *mut c_void;
}

#[allow(non_snake_case)]
fn download_url(url: &str, dest: &Path) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return false;
    }
    type UrlDownloadToFileWFn = unsafe extern "system" fn(
        *mut c_void,
        *const u16,
        *const u16,
        u32,
        *mut c_void,
    ) -> i32;
    unsafe {
        let lib = LoadLibraryW(wide_z("urlmon.dll").as_ptr());
        if lib.is_null() {
            return false;
        }
        let sym = GetProcAddress(lib, b"URLDownloadToFileW\0".as_ptr());
        if sym.is_null() {
            return false;
        }
        let f: UrlDownloadToFileWFn = std::mem::transmute(sym);
        let hr = f(
            std::ptr::null_mut(),
            wide_z(url).as_ptr(),
            wide_z(&dest.to_string_lossy()).as_ptr(),
            0,
            std::ptr::null_mut(),
        );
        hr == 0
    }
}

#[repr(C)]
struct GdiplusStartupInput {
    version: u32,
    debug_event_callback: *mut c_void,
    suppress_background_thread: i32,
    suppress_external_code: i32,
}

#[repr(C)]
struct GpRect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[repr(C)]
struct BitmapData {
    width: u32,
    height: u32,
    stride: i32,
    pixel_format: u32,
    scan0: *mut u8,
    reserved: usize,
}

#[repr(C)]
struct Guid {
    d1: u32,
    d2: u16,
    d3: u16,
    d4: [u8; 8],
}

const PNG_CLSID: Guid = Guid {
    d1: 0x557c_f406,
    d2: 0x1a04,
    d3: 0x11d3,
    d4: [0x9a, 0x73, 0x00, 0x00, 0xf8, 0x1e, 0xf3, 0x2e],
};

const PIXEL_FORMAT_32BPP_ARGB: u32 = 0x0026_200a;
const IMAGE_LOCK_READ: u32 = 1;
const IMAGE_LOCK_WRITE: u32 = 2;
const INTERPOLATION_HIGH_QUALITY_BICUBIC: i32 = 7;

unsafe fn gdi_sym<T>(lib: *mut c_void, name: &[u8]) -> Option<T> {
    let p = GetProcAddress(lib, name.as_ptr());
    if p.is_null() {
        None
    } else {
        Some(std::mem::transmute_copy(&p))
    }
}

fn process_and_save(
    src: &Path,
    out_png: &Path,
    out_bmp: &Path,
    cfg: &BackdropConfig,
) -> Result<PathBuf, String> {
    unsafe {
        let lib = LoadLibraryW(wide_z("gdiplus.dll").as_ptr());
        if lib.is_null() {
            return Err("gdiplus.dll missing".into());
        }
        let startup: unsafe extern "system" fn(*mut usize, *const GdiplusStartupInput, *mut c_void) -> i32 =
            gdi_sym(lib, b"GdiplusStartup\0").ok_or("GdiplusStartup")?;
        let shutdown: unsafe extern "system" fn(usize) =
            gdi_sym(lib, b"GdiplusShutdown\0").ok_or("GdiplusShutdown")?;
        let from_file: unsafe extern "system" fn(*const u16, *mut *mut c_void) -> i32 =
            gdi_sym(lib, b"GdipCreateBitmapFromFile\0").ok_or("GdipCreateBitmapFromFile")?;
        let dispose: unsafe extern "system" fn(*mut c_void) -> i32 =
            gdi_sym(lib, b"GdipDisposeImage\0").ok_or("GdipDisposeImage")?;
        let get_w: unsafe extern "system" fn(*mut c_void, *mut u32) -> i32 =
            gdi_sym(lib, b"GdipGetImageWidth\0").ok_or("GdipGetImageWidth")?;
        let get_h: unsafe extern "system" fn(*mut c_void, *mut u32) -> i32 =
            gdi_sym(lib, b"GdipGetImageHeight\0").ok_or("GdipGetImageHeight")?;
        let create_bmp: unsafe extern "system" fn(i32, i32, i32, u32, *mut u8, *mut *mut c_void) -> i32 =
            gdi_sym(lib, b"GdipCreateBitmapFromScan0\0").ok_or("GdipCreateBitmapFromScan0")?;
        let get_gfx: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
            gdi_sym(lib, b"GdipGetImageGraphicsContext\0").ok_or("GdipGetImageGraphicsContext")?;
        let set_interp: unsafe extern "system" fn(*mut c_void, i32) -> i32 =
            gdi_sym(lib, b"GdipSetInterpolationMode\0").ok_or("GdipSetInterpolationMode")?;
        let draw_rect: unsafe extern "system" fn(*mut c_void, *mut c_void, i32, i32, i32, i32) -> i32 =
            gdi_sym(lib, b"GdipDrawImageRectI\0").ok_or("GdipDrawImageRectI")?;
        let del_gfx: unsafe extern "system" fn(*mut c_void) -> i32 =
            gdi_sym(lib, b"GdipDeleteGraphics\0").ok_or("GdipDeleteGraphics")?;
        let lock_bits: unsafe extern "system" fn(*mut c_void, *const GpRect, u32, u32, *mut BitmapData) -> i32 =
            gdi_sym(lib, b"GdipBitmapLockBits\0").ok_or("GdipBitmapLockBits")?;
        let unlock_bits: unsafe extern "system" fn(*mut c_void, *mut BitmapData) -> i32 =
            gdi_sym(lib, b"GdipBitmapUnlockBits\0").ok_or("GdipBitmapUnlockBits")?;
        let save_file: unsafe extern "system" fn(*mut c_void, *const u16, *const Guid, *const c_void) -> i32 =
            gdi_sym(lib, b"GdipSaveImageToFile\0").ok_or("GdipSaveImageToFile")?;

        let mut token: usize = 0;
        let input = GdiplusStartupInput {
            version: 1,
            debug_event_callback: std::ptr::null_mut(),
            suppress_background_thread: 0,
            suppress_external_code: 0,
        };
        if startup(&mut token, &input, std::ptr::null_mut()) != 0 {
            return Err("GdiplusStartup failed".into());
        }

        let result = (|| -> Result<PathBuf, String> {
            let mut img: *mut c_void = std::ptr::null_mut();
            if from_file(wide_z(&src.to_string_lossy()).as_ptr(), &mut img) != 0 || img.is_null() {
                return Err("GdipCreateBitmapFromFile failed".into());
            }
            let (mut w, mut h) = (0u32, 0u32);
            let _ = get_w(img, &mut w);
            let _ = get_h(img, &mut h);
            if w == 0 || h == 0 {
                let _ = dispose(img);
                return Err("invalid image dimensions".into());
            }
            let max_w = 1920u32;
            let max_h = 1080u32;
            let scale = (max_w as f32 / w as f32).min(max_h as f32 / h as f32).min(1.0);
            let dw = ((w as f32 * scale).round() as i32).max(1);
            let dh = ((h as f32 * scale).round() as i32).max(1);

            let mut dst: *mut c_void = std::ptr::null_mut();
            if create_bmp(dw, dh, 0, PIXEL_FORMAT_32BPP_ARGB, std::ptr::null_mut(), &mut dst) != 0 || dst.is_null() {
                let _ = dispose(img);
                return Err("GdipCreateBitmapFromScan0 failed".into());
            }
            let mut gfx: *mut c_void = std::ptr::null_mut();
            if get_gfx(dst, &mut gfx) == 0 && !gfx.is_null() {
                let _ = set_interp(gfx, INTERPOLATION_HIGH_QUALITY_BICUBIC);
                let _ = draw_rect(gfx, img, 0, 0, dw, dh);
                let _ = del_gfx(gfx);
            }
            let _ = dispose(img);

            let rect = GpRect { x: 0, y: 0, w: dw, h: dh };
            let mut bd = BitmapData {
                width: 0,
                height: 0,
                stride: 0,
                pixel_format: 0,
                scan0: std::ptr::null_mut(),
                reserved: 0,
            };
            if lock_bits(dst, &rect, IMAGE_LOCK_READ | IMAGE_LOCK_WRITE, PIXEL_FORMAT_32BPP_ARGB, &mut bd) != 0 {
                let _ = dispose(dst);
                return Err("GdipBitmapLockBits failed".into());
            }
            let stride = bd.stride.unsigned_abs() as usize;
            let uw = dw as usize;
            let uh = dh as usize;
            let mut buf = vec![0u8; uw * uh * 4];
            for y in 0..uh {
                let row = bd.scan0.add(y * stride);
                let src_slice = std::slice::from_raw_parts(row, uw * 4);
                buf[y * uw * 4..(y + 1) * uw * 4].copy_from_slice(src_slice);
            }

            let radius = (cfg.blur_px.round() as usize).min(48);
            if radius > 0 && cfg.blur_mode != 3 {
                let mut tmp = vec![0u8; buf.len()];
                apply_blur_effect(&mut buf, &mut tmp, uw, uh, radius, cfg.blur_mode);
            }
            if (cfg.background_brightness - 1.0).abs() > 0.01 {
                let br = cfg.background_brightness.clamp(0.15, 2.0);
                for px in buf.chunks_exact_mut(4) {
                    px[0] = (px[0] as f32 * br).round().clamp(0.0, 255.0) as u8;
                    px[1] = (px[1] as f32 * br).round().clamp(0.0, 255.0) as u8;
                    px[2] = (px[2] as f32 * br).round().clamp(0.0, 255.0) as u8;
                }
            }
            if (cfg.background_contrast - 1.0).abs() > 0.01 {
                let ct = cfg.background_contrast.clamp(0.5, 1.5);
                for px in buf.chunks_exact_mut(4) {
                    px[0] = ((px[0] as f32 - 128.0) * ct + 128.0).round().clamp(0.0, 255.0) as u8;
                    px[1] = ((px[1] as f32 - 128.0) * ct + 128.0).round().clamp(0.0, 255.0) as u8;
                    px[2] = ((px[2] as f32 - 128.0) * ct + 128.0).round().clamp(0.0, 255.0) as u8;
                }
            }
            if (cfg.background_saturation - 1.0).abs() > 0.01 {
                let sat = cfg.background_saturation.clamp(0.0, 2.0);
                for px in buf.chunks_exact_mut(4) {
                    let b = px[0] as f32;
                    let g = px[1] as f32;
                    let r = px[2] as f32;
                    let luma = r * 0.299 + g * 0.587 + b * 0.114;
                    px[0] = (luma + (b - luma) * sat).round().clamp(0.0, 255.0) as u8;
                    px[1] = (luma + (g - luma) * sat).round().clamp(0.0, 255.0) as u8;
                    px[2] = (luma + (r - luma) * sat).round().clamp(0.0, 255.0) as u8;
                }
            }
            if (cfg.background_contrast - 1.0).abs() > 0.01 {
                let ct = cfg.background_contrast.clamp(0.5, 1.5);
                for px in buf.chunks_exact_mut(4) {
                    px[0] = ((px[0] as f32 - 128.0) * ct + 128.0).round().clamp(0.0, 255.0) as u8;
                    px[1] = ((px[1] as f32 - 128.0) * ct + 128.0).round().clamp(0.0, 255.0) as u8;
                    px[2] = ((px[2] as f32 - 128.0) * ct + 128.0).round().clamp(0.0, 255.0) as u8;
                }
            }
            if (cfg.background_saturation - 1.0).abs() > 0.01 {
                let sat = cfg.background_saturation.clamp(0.0, 2.0);
                for px in buf.chunks_exact_mut(4) {
                    let b = px[0] as f32;
                    let g = px[1] as f32;
                    let r = px[2] as f32;
                    let luma = r * 0.299 + g * 0.587 + b * 0.114;
                    px[0] = (luma + (b - luma) * sat).round().clamp(0.0, 255.0) as u8;
                    px[1] = (luma + (g - luma) * sat).round().clamp(0.0, 255.0) as u8;
                    px[2] = (luma + (r - luma) * sat).round().clamp(0.0, 255.0) as u8;
                }
            }
            if let Some(tint) = cfg.tint_colour {
                let alpha = cfg.tint_brightness.clamp(0.0, 1.0);
                if alpha > 0.001 {
                    let tr = ((tint >> 24) & 0xFF) as f32;
                    let tg = ((tint >> 16) & 0xFF) as f32;
                    let tb = ((tint >> 8) & 0xFF) as f32;
                    let inv = 1.0 - alpha;
                    for px in buf.chunks_exact_mut(4) {
                        // BGRA
                        px[0] = (px[0] as f32 * inv + tb * alpha).round().clamp(0.0, 255.0) as u8;
                        px[1] = (px[1] as f32 * inv + tg * alpha).round().clamp(0.0, 255.0) as u8;
                        px[2] = (px[2] as f32 * inv + tr * alpha).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
            for y in 0..uh {
                let row = bd.scan0.add(y * stride);
                let dst_slice = std::slice::from_raw_parts_mut(row, uw * 4);
                dst_slice.copy_from_slice(&buf[y * uw * 4..(y + 1) * uw * 4]);
            }
            let _ = unlock_bits(dst, &mut bd);

            let saved_png = save_file(dst, wide_z(&out_png.to_string_lossy()).as_ptr(), &PNG_CLSID, std::ptr::null()) == 0;
            let _ = dispose(dst);
            if saved_png {
                Ok(out_png.to_path_buf())
            } else {
                write_bmp_bgra(out_bmp, uw, uh, &buf).map(|_| out_bmp.to_path_buf())
            }
        })();

        shutdown(token);
        result
    }
}

pub(crate) fn apply_blur_effect(
    buf: &mut [u8],
    tmp: &mut [u8],
    w: usize,
    h: usize,
    radius: usize,
    blur_mode: u8,
) {
    if radius == 0 || blur_mode == 3 || w == 0 || h == 0 || buf.len() != w * h * 4 {
        return;
    }
    if tmp.len() != buf.len() {
        return;
    }
    match blur_mode {
        // 1: Frosted Acrylic (4-pass wide Gaussian + subtle vibrancy lift)
        1 => {
            let r1 = (radius * 2 / 3).max(1);
            let r2 = radius.max(1);
            for r in [r1, r2, r2, r1] {
                box_blur_h(buf, tmp, w, h, r);
                box_blur_v(tmp, buf, w, h, r);
            }
            for px in buf.chunks_exact_mut(4) {
                let b = px[0] as i32;
                let g = px[1] as i32;
                let r = px[2] as i32;
                let avg = (r + g + b) / 3;
                // Gentle +12% saturation & +4 luminance lift so acrylic stays airy
                px[0] = (avg + ((b - avg) * 112) / 100 + 4).clamp(0, 255) as u8;
                px[1] = (avg + ((g - avg) * 112) / 100 + 4).clamp(0, 255) as u8;
                px[2] = (avg + ((r - avg) * 112) / 100 + 4).clamp(0, 255) as u8;
            }
        }
        // 2: Soft Bloom (preserve crisp 55% original detail + 45% wide glow)
        2 => {
            let orig = buf.to_vec();
            let r_glow = (radius * 3 / 2).max(2).min(48);
            for _ in 0..3 {
                box_blur_h(buf, tmp, w, h, r_glow);
                box_blur_v(tmp, buf, w, h, r_glow);
            }
            for (dst, src) in buf.chunks_exact_mut(4).zip(orig.chunks_exact(4)) {
                dst[0] = ((src[0] as u16 * 140 + dst[0] as u16 * 116) >> 8).min(255) as u8;
                dst[1] = ((src[1] as u16 * 140 + dst[1] as u16 * 116) >> 8).min(255) as u8;
                dst[2] = ((src[2] as u16 * 140 + dst[2] as u16 * 116) >> 8).min(255) as u8;
            }
        }
        // 0: Smooth Gaussian (3-pass tent/Gaussian approximation)
        _ => {
            let r1 = (radius / 2).max(1);
            let r2 = radius.max(1);
            for r in [r1, r2, r2] {
                box_blur_h(buf, tmp, w, h, r);
                box_blur_v(tmp, buf, w, h, r);
            }
        }
    }
}

pub(crate) fn box_blur_h_rgb(src: &[u8], dst: &mut [u8], w: usize, h: usize, r: usize) {
    if w == 0 || h == 0 {
        return;
    }
    let need = w * h * 4;
    if src.len() < need || dst.len() < need {
        return;
    }
    if r == 0 {
        dst[..need].copy_from_slice(&src[..need]);
        return;
    }
    let win = (r * 2 + 1) as u32;
    let recip = (1u32 << 16).div_ceil(win);
    let max_x = w - 1;
    let row_bytes = w * 4;
    let r_u32 = r as u32 + 1;
    let interior_end = w.saturating_sub(r + 1);
    for y in 0..h {
        let row = y * row_bytes;
        let src_row = &src[row..row + row_bytes];
        let dst_row = &mut dst[row..row + row_bytes];
        let sp = src_row.as_ptr();
        let dp = dst_row.as_mut_ptr();
        unsafe {
            let mut s0 = *sp as u32 * r_u32;
            let mut s1 = *sp.add(1) as u32 * r_u32;
            let mut s2 = *sp.add(2) as u32 * r_u32;
            for i in 1..=r {
                let px = i.min(max_x) * 4;
                s0 += *sp.add(px) as u32;
                s1 += *sp.add(px + 1) as u32;
                s2 += *sp.add(px + 2) as u32;
            }
            if r < interior_end {
                for x in 0..r {
                    let out_px = x * 4;
                    *dp.add(out_px) = ((s0 * recip) >> 16).min(255) as u8;
                    *dp.add(out_px + 1) = ((s1 * recip) >> 16).min(255) as u8;
                    *dp.add(out_px + 2) = ((s2 * recip) >> 16).min(255) as u8;
                    *dp.add(out_px + 3) = 0xFF;
                    let add_px = (x + r + 1) * 4;
                    s0 = s0 + *sp.add(add_px) as u32 - *sp as u32;
                    s1 = s1 + *sp.add(add_px + 1) as u32 - *sp.add(1) as u32;
                    s2 = s2 + *sp.add(add_px + 2) as u32 - *sp.add(2) as u32;
                }
                for x in r..interior_end {
                    let out_px = x * 4;
                    *dp.add(out_px) = ((s0 * recip) >> 16).min(255) as u8;
                    *dp.add(out_px + 1) = ((s1 * recip) >> 16).min(255) as u8;
                    *dp.add(out_px + 2) = ((s2 * recip) >> 16).min(255) as u8;
                    *dp.add(out_px + 3) = 0xFF;
                    let sub_px = (x - r) * 4;
                    let add_px = (x + r + 1) * 4;
                    s0 = s0 + *sp.add(add_px) as u32 - *sp.add(sub_px) as u32;
                    s1 = s1 + *sp.add(add_px + 1) as u32 - *sp.add(sub_px + 1) as u32;
                    s2 = s2 + *sp.add(add_px + 2) as u32 - *sp.add(sub_px + 2) as u32;
                }
                for x in interior_end..w {
                    let out_px = x * 4;
                    *dp.add(out_px) = ((s0 * recip) >> 16).min(255) as u8;
                    *dp.add(out_px + 1) = ((s1 * recip) >> 16).min(255) as u8;
                    *dp.add(out_px + 2) = ((s2 * recip) >> 16).min(255) as u8;
                    *dp.add(out_px + 3) = 0xFF;
                    let sub_px = (x - r) * 4;
                    let add_px = (x + r + 1).min(max_x) * 4;
                    s0 = s0 + *sp.add(add_px) as u32 - *sp.add(sub_px) as u32;
                    s1 = s1 + *sp.add(add_px + 1) as u32 - *sp.add(sub_px + 1) as u32;
                    s2 = s2 + *sp.add(add_px + 2) as u32 - *sp.add(sub_px + 2) as u32;
                }
            } else {
                for x in 0..w {
                    let out_px = x * 4;
                    *dp.add(out_px) = ((s0 * recip) >> 16).min(255) as u8;
                    *dp.add(out_px + 1) = ((s1 * recip) >> 16).min(255) as u8;
                    *dp.add(out_px + 2) = ((s2 * recip) >> 16).min(255) as u8;
                    *dp.add(out_px + 3) = 0xFF;
                    let sub_px = x.saturating_sub(r) * 4;
                    let add_px = (x + r + 1).min(max_x) * 4;
                    s0 = s0 + *sp.add(add_px) as u32 - *sp.add(sub_px) as u32;
                    s1 = s1 + *sp.add(add_px + 1) as u32 - *sp.add(sub_px + 1) as u32;
                    s2 = s2 + *sp.add(add_px + 2) as u32 - *sp.add(sub_px + 2) as u32;
                }
            }
        }
    }
}

pub(crate) fn box_blur_v_rgb_with_scratch(
    src: &[u8],
    dst: &mut [u8],
    w: usize,
    h: usize,
    r: usize,
    col_sum: &mut Vec<[u32; 3]>,
) {
    if w == 0 || h == 0 {
        return;
    }
    let need = w * h * 4;
    if src.len() < need || dst.len() < need {
        return;
    }
    if r == 0 {
        dst[..need].copy_from_slice(&src[..need]);
        return;
    }
    let win = (r * 2 + 1) as u32;
    let recip = (1u32 << 16).div_ceil(win);
    let row_bytes = w * 4;
    let max_y = h - 1;
    if col_sum.len() != w {
        col_sum.resize(w, [0u32; 3]);
    }

    let first_row = &src[0..row_bytes];
    let r_plus_1 = r as u32 + 1;
    for (x, s) in col_sum.iter_mut().enumerate() {
        let px = x * 4;
        s[0] = first_row[px] as u32 * r_plus_1;
        s[1] = first_row[px + 1] as u32 * r_plus_1;
        s[2] = first_row[px + 2] as u32 * r_plus_1;
    }
    for i in 1..=r {
        let row_off = i.min(max_y) * row_bytes;
        let src_row = &src[row_off..row_off + row_bytes];
        for (x, s) in col_sum.iter_mut().enumerate() {
            let px = x * 4;
            s[0] += src_row[px] as u32;
            s[1] += src_row[px + 1] as u32;
            s[2] += src_row[px + 2] as u32;
        }
    }

    for y in 0..h {
        let out_off = y * row_bytes;
        let dst_row = &mut dst[out_off..out_off + row_bytes];
        let sub_off = y.saturating_sub(r) * row_bytes;
        let add_off = (y + r + 1).min(max_y) * row_bytes;
        let sub_row = &src[sub_off..sub_off + row_bytes];
        let add_row = &src[add_off..add_off + row_bytes];
        let dp = dst_row.as_mut_ptr();
        let subp = sub_row.as_ptr();
        let addp = add_row.as_ptr();
        let cp = col_sum.as_mut_ptr();
        unsafe {
            for x in 0..w {
                let px = x * 4;
                let s = &mut *cp.add(x);
                *dp.add(px) = ((s[0] * recip) >> 16).min(255) as u8;
                *dp.add(px + 1) = ((s[1] * recip) >> 16).min(255) as u8;
                *dp.add(px + 2) = ((s[2] * recip) >> 16).min(255) as u8;
                *dp.add(px + 3) = 0xFF;
                s[0] = s[0] + *addp.add(px) as u32 - *subp.add(px) as u32;
                s[1] = s[1] + *addp.add(px + 1) as u32 - *subp.add(px + 1) as u32;
                s[2] = s[2] + *addp.add(px + 2) as u32 - *subp.add(px + 2) as u32;
            }
        }
    }
}

pub(crate) fn box_blur_h(src: &[u8], dst: &mut [u8], w: usize, h: usize, r: usize) {
    if w == 0 || h == 0 {
        return;
    }
    let need = w * h * 4;
    if src.len() < need || dst.len() < need {
        return;
    }
    if r == 0 {
        dst[..need].copy_from_slice(&src[..need]);
        return;
    }
    let win = (r * 2 + 1) as u32;
    // Fixed-point reciprocal eliminates per-pixel integer division (`r <= 128` cannot overflow u32).
    let recip = (1u32 << 16).div_ceil(win);
    let max_x = w - 1;
    let row_bytes = w * 4;
    for y in 0..h {
        let row = y * row_bytes;
        let src_row = &src[row..row + row_bytes];
        let dst_row = &mut dst[row..row + row_bytes];
        let mut s0 = src_row[0] as u32 * (r as u32 + 1);
        let mut s1 = src_row[1] as u32 * (r as u32 + 1);
        let mut s2 = src_row[2] as u32 * (r as u32 + 1);
        let mut s3 = src_row[3] as u32 * (r as u32 + 1);
        for i in 1..=r {
            let px = i.min(max_x) * 4;
            s0 += src_row[px] as u32;
            s1 += src_row[px + 1] as u32;
            s2 += src_row[px + 2] as u32;
            s3 += src_row[px + 3] as u32;
        }
        for x in 0..w {
            let out_px = x * 4;
            dst_row[out_px] = ((s0 * recip) >> 16).min(255) as u8;
            dst_row[out_px + 1] = ((s1 * recip) >> 16).min(255) as u8;
            dst_row[out_px + 2] = ((s2 * recip) >> 16).min(255) as u8;
            dst_row[out_px + 3] = ((s3 * recip) >> 16).min(255) as u8;
            let sub_px = x.saturating_sub(r) * 4;
            let add_px = (x + r + 1).min(max_x) * 4;
            s0 = s0 + src_row[add_px] as u32 - src_row[sub_px] as u32;
            s1 = s1 + src_row[add_px + 1] as u32 - src_row[sub_px + 1] as u32;
            s2 = s2 + src_row[add_px + 2] as u32 - src_row[sub_px + 2] as u32;
            s3 = s3 + src_row[add_px + 3] as u32 - src_row[sub_px + 3] as u32;
        }
    }
}

/// Row-major separable vertical box blur using an L1-resident running column
/// sum array to avoid column-stride cache thrashing.
pub(crate) fn box_blur_v(src: &[u8], dst: &mut [u8], w: usize, h: usize, r: usize) {
    if w == 0 || h == 0 {
        return;
    }
    let need = w * h * 4;
    if src.len() < need || dst.len() < need {
        return;
    }
    if r == 0 {
        dst[..need].copy_from_slice(&src[..need]);
        return;
    }
    let win = (r * 2 + 1) as u32;
    let recip = (1u32 << 16).div_ceil(win);
    let row_bytes = w * 4;
    let max_y = h - 1;
    let mut col_sum: Vec<[u32; 4]> = vec![[0u32; 4]; w];

    // Prime running sums with `(r + 1)` copies of row 0 plus rows `1..=r`.
    let first_row = &src[0..row_bytes];
    let r_plus_1 = r as u32 + 1;
    for (x, s) in col_sum.iter_mut().enumerate() {
        let px = x * 4;
        s[0] = first_row[px] as u32 * r_plus_1;
        s[1] = first_row[px + 1] as u32 * r_plus_1;
        s[2] = first_row[px + 2] as u32 * r_plus_1;
        s[3] = first_row[px + 3] as u32 * r_plus_1;
    }
    for i in 1..=r {
        let row_off = i.min(max_y) * row_bytes;
        let src_row = &src[row_off..row_off + row_bytes];
        for (x, s) in col_sum.iter_mut().enumerate() {
            let px = x * 4;
            s[0] += src_row[px] as u32;
            s[1] += src_row[px + 1] as u32;
            s[2] += src_row[px + 2] as u32;
            s[3] += src_row[px + 3] as u32;
        }
    }

    for y in 0..h {
        let out_off = y * row_bytes;
        let dst_row = &mut dst[out_off..out_off + row_bytes];
        let sub_off = y.saturating_sub(r) * row_bytes;
        let add_off = (y + r + 1).min(max_y) * row_bytes;
        let sub_row = &src[sub_off..sub_off + row_bytes];
        let add_row = &src[add_off..add_off + row_bytes];
        for (x, s) in col_sum.iter_mut().enumerate() {
            let px = x * 4;
            dst_row[px] = ((s[0] * recip) >> 16).min(255) as u8;
            dst_row[px + 1] = ((s[1] * recip) >> 16).min(255) as u8;
            dst_row[px + 2] = ((s[2] * recip) >> 16).min(255) as u8;
            dst_row[px + 3] = ((s[3] * recip) >> 16).min(255) as u8;
            s[0] = s[0] + add_row[px] as u32 - sub_row[px] as u32;
            s[1] = s[1] + add_row[px + 1] as u32 - sub_row[px + 1] as u32;
            s[2] = s[2] + add_row[px + 2] as u32 - sub_row[px + 2] as u32;
            s[3] = s[3] + add_row[px + 3] as u32 - sub_row[px + 3] as u32;
        }
    }
}

pub(crate) fn write_bmp_bgra(path: &Path, w: usize, h: usize, bgra: &[u8]) -> Result<(), String> {
    let img_bytes = (w * h * 4) as u32;
    let file_size = 54 + img_bytes;
    let mut out = Vec::with_capacity(file_size as usize);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&file_size.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(-(h as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&img_bytes.to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);
    out.extend_from_slice(bgra);
    std::fs::write(path, out).map_err(|e| format!("write bmp: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_unused_cache_in_preserves_active_and_removes_stale() {
        let root = std::env::temp_dir().join(format!(
            "pv_clear_cache_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let cache = root.join("cache");
        let media = root.join("media-library");
        let _ = std::fs::create_dir_all(cache.join("video_frames"));
        let _ = std::fs::create_dir_all(cache.join("posters"));
        let _ = std::fs::create_dir_all(cache.join("themepacks").join("pack_active"));
        let _ = std::fs::create_dir_all(cache.join("themepacks").join("pack_stale"));
        let _ = std::fs::create_dir_all(media.join("presets").join(".unpacked").join("keep_pack"));
        let _ = std::fs::create_dir_all(media.join("presets").join(".unpacked").join("orphan_pack"));

        let active_bg = cache.join("backdrop_1111111111111111.png");
        let stale_bg = cache.join("backdrop_2222222222222222.png");
        let stale_src = cache.join("src_2222222222222222.img");
        let active_vf = cache.join("video_frames").join("vf_1.bmp");
        let stale_vf = cache.join("video_frames").join("vf_0.bmp");
        let active_poster = cache.join("posters").join("vposter_00000000000000aa_f0.bmp");
        let stale_poster = cache.join("posters").join("vposter_00000000000000bb_f0.bmp");

        std::fs::write(&active_bg, b"bg1").unwrap();
        std::fs::write(&stale_bg, b"bg2").unwrap();
        std::fs::write(&stale_src, b"src2").unwrap();
        std::fs::write(&active_vf, b"vf1").unwrap();
        std::fs::write(&stale_vf, b"vf0").unwrap();
        std::fs::write(&active_poster, b"p1").unwrap();
        std::fs::write(&stale_poster, b"p2").unwrap();
        std::fs::write(cache.join("themepacks").join("pack_active").join("theme.css"), b"a").unwrap();
        std::fs::write(cache.join("themepacks").join("pack_stale").join("theme.css"), b"bb").unwrap();
        std::fs::write(media.join("presets").join("keep_pack.zip"), b"zip").unwrap();
        std::fs::write(media.join("presets").join(".unpacked").join("keep_pack").join("a.png"), b"k").unwrap();
        std::fs::write(media.join("presets").join(".unpacked").join("orphan_pack").join("b.png"), b"o").unwrap();

        let (files, bytes) = clear_unused_cache_in(
            &cache,
            &media,
            Some(&active_bg),
            Some(&active_vf),
            &[0xaa],
            Some("pack_active"),
        );

        assert_eq!(files, 6);
        assert_eq!(bytes, 3 + 4 + 3 + 2 + 2 + 1);
        assert!(active_bg.is_file());
        assert!(!stale_bg.exists());
        assert!(!stale_src.exists());
        assert!(active_vf.is_file());
        assert!(!stale_vf.exists());
        assert!(active_poster.is_file());
        assert!(!stale_poster.exists());
        assert!(cache.join("themepacks").join("pack_active").is_dir());
        assert!(!cache.join("themepacks").join("pack_stale").exists());
        assert!(media.join("presets").join(".unpacked").join("keep_pack").is_dir());
        assert!(!media.join("presets").join(".unpacked").join("orphan_pack").exists());

        let _ = std::fs::remove_dir_all(&root);
    }
}
