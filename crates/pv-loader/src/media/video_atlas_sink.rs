//! Zero-disk, zero-leak in-memory video texture sink for GPUI's `DirectXAtlas`.
//!
//! How it works (Discord Phoenix `2.0.102170`, verified in IDA):
//! 1. `video_backdrop` writes **one** static `poster_{gen_id}.bmp` per loaded
//!    video and calls [`arm_poster`] with the exact BGRA pixels.
//! 2. `DirectXAtlasTexture::upload` (`sub_152E4D4B0`, RVA `0x12e4_d4b0`) is
//!    hooked to match that poster's dimensions and pixel fingerprint (in both
//!    BGRA and RGBA channel orders) and record its `(storage, tex_id, kind,
//!    bounds, swap_rb)` atlas tile.
//! 3. `DirectXAtlas::free_tile` (`sub_152E70520`, RVA `0x12e7_0520`) is hooked
//!    to immediately invalidate the recorded tile if GPUI frees/evicts it.
//! 4. `DirectXRenderer::draw` (`sub_1519F6820`, RVA `0x119f_6820`) is observed
//!    on the exact D3D11 render thread. When a newly decoded video frame is
//!    pending, it try-locks `DirectXAtlas`'s mutex (`storage - 8`), validates
//!    the tile slot is still live with `bpp == 4`, and calls the original
//!    `upload` trampoline to update the GPU texture region **in-place**.
//!
//! Result: zero per-frame disk writes, zero `intern_arc_path` growth, zero
//! `ImageCache` growth, zero flicker, bounded single-frame staging buffer, and
//! both the window backdrop and Studio preview animate from the shared tile.

use crate::build::{self, PhoenixBuild};
use crate::detour::{self, HookTarget};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

// Verified RVAs and prologues for Discord Phoenix 2.0.102170 (base 0x140000000).
const RVA_ATLAS_UPLOAD_102170: usize = 0x12e4_d4b0; // sub_152E4D4B0
const RVA_ATLAS_FREE_TILE_102170: usize = 0x12e7_0520; // sub_152E70520
const RVA_RENDERER_DRAW_102170: usize = 0x119f_6820; // sub_1519F6820
const RVA_GPUI_RENDER_102170: usize = 0x119f_1660; // sub_1519F1660
const RVA_MUTEX_UNLOCK_SLOW_102170: usize = 0x1403_b102; // sub_15403B102

const UPLOAD_PROLOGUE_102170: [u8; 14] = [
    0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xb0, 0x00, 0x00, 0x00,
];
const FREE_TILE_PROLOGUE_102170: [u8; 19] = [
    0x55, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x38, 0x01, 0x00, 0x00, 0x48, 0x8d, 0xac, 0x24, 0x80,
    0x00, 0x00, 0x00,
];
const DRAW_PROLOGUE_102170: [u8; 19] = [
    0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x58,
    0x03, 0x00, 0x00,
];
const GPUI_RENDER_PROLOGUE_102170: [u8; 19] = [
    0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x78,
    0x03, 0x00, 0x00,
];
const GPUI_RENDER_SIG_102170: &str =
    "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 78 03 00 00 48 8d ac 24 80 00 00 00 48 c7 85 f0 02 00 00 fe ff ff ff 80 b9 16 16 00 00 00 74 07 31 c0";
const MUTEX_UNLOCK_PROLOGUE_102170: [u8; 14] = [
    0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x30,
];
const MUTEX_UNLOCK_SIG_102170: &str =
    "41 57 41 56 41 54 56 57 55 53 48 83 ec 30 89 d5 48 89 cb 49 be 15 7c 4a 7f b9 79 37 9e 4c 0f af f1 4c 8b 3d ? ? ? ?";

type AtlasUploadFn = unsafe extern "C" fn(usize, u32, u32, *const [i32; 4], *const u8, usize) -> usize;
type AtlasFreeTileFn = unsafe extern "C" fn(usize, *const [u32; 2]) -> usize;
type MutexUnlockSlowFn = unsafe extern "C" fn(*mut u8, u32);
type RendererDrawFn = unsafe extern "C" fn(usize, usize, usize, usize) -> usize;
type GpuiRenderFn = unsafe extern "C" fn(usize, usize, usize) -> i64;

static INSTALLED: AtomicBool = AtomicBool::new(false);
static UPLOAD_TRAMPOLINE: AtomicU64 = AtomicU64::new(0);
static FREE_TILE_TRAMPOLINE: AtomicU64 = AtomicU64::new(0);
static UNLOCK_SLOW_ADDR: AtomicU64 = AtomicU64::new(0);
static DRAW_TRAMPOLINE: AtomicU64 = AtomicU64::new(0);
static DRAW_OBSERVER_HITS: AtomicU64 = AtomicU64::new(0);
/// Address of `sub_1519F1660` (GPUI render entry: window renderer + Scene + flag),
/// verified by prologue before use. Zero when unavailable.
static RENDER_SCENE_ADDR: AtomicU64 = AtomicU64::new(0);
/// True while the cached `(renderer, scene)` pair can be replayed directly
/// without a GPUI scene rebuild (cleared on resize / renderer or scene change).
static DIRECT_SCENE_VALID: AtomicBool = AtomicBool::new(false);
/// Recorded renderer viewport `(w << 32) | h` for the cached scene.
static DIRECT_SCENE_VP: AtomicU64 = AtomicU64::new(0);
static DIRECT_DRAW_CALLS: AtomicU64 = AtomicU64::new(0);
static DIRECT_DRAW_FAILS: AtomicU64 = AtomicU64::new(0);

/// Per-redraw timing split (DirectXRenderer::draw = `sub_1519F6820`).
static DRAW_TIMED_CALLS: AtomicU64 = AtomicU64::new(0);
static DRAW_TIMED_TOTAL_US: AtomicU64 = AtomicU64::new(0);
static DRAW_TIMED_MAX_US: AtomicU64 = AtomicU64::new(0);
static DRAW_LAST_RET: AtomicU64 = AtomicU64::new(0);
static LAST_RENDERER: AtomicU64 = AtomicU64::new(0);
static LAST_SCENE: AtomicU64 = AtomicU64::new(0);
static LAST_SCENE_FLAG: AtomicU64 = AtomicU64::new(0);

/// Aggregate timing snapshot consumed by the `[video-sink]` log.
#[derive(Default)]
pub(crate) struct RenderTiming {
    pub calls: u64,
    pub total_us: u64,
    pub max_us: u64,
    pub last_ret: u64,
    pub renderer: u64,
    pub scene: u64,
    pub scene_flag: u64,
    pub direct_calls: u64,
    pub direct_fails: u64,
}

pub(crate) fn take_render_timing() -> RenderTiming {
    RenderTiming {
        calls: DRAW_TIMED_CALLS.swap(0, Ordering::AcqRel),
        total_us: DRAW_TIMED_TOTAL_US.swap(0, Ordering::AcqRel),
        max_us: DRAW_TIMED_MAX_US.swap(0, Ordering::AcqRel),
        last_ret: DRAW_LAST_RET.load(Ordering::Relaxed),
        renderer: LAST_RENDERER.load(Ordering::Relaxed),
        scene: LAST_SCENE.load(Ordering::Relaxed),
        scene_flag: LAST_SCENE_FLAG.load(Ordering::Relaxed),
        direct_calls: DIRECT_DRAW_CALLS.swap(0, Ordering::AcqRel),
        direct_fails: DIRECT_DRAW_FAILS.swap(0, Ordering::AcqRel),
    }
}

const RENDERER_MIN_VP: u32 = 100;
const RENDERER_MAX_VP: u32 = 16384;
const RENDERER_DEVICE_OFFSET: usize = 5456;
const RENDERER_VP_W_OFFSET: usize = 5644;
const RENDERER_VP_H_OFFSET: usize = 5648;
const RENDERER_MIN_READ_LEN: usize = RENDERER_VP_H_OFFSET + std::mem::size_of::<u32>();

fn is_valid_vp(vw: u32, vh: u32) -> bool {
    (RENDERER_MIN_VP..=RENDERER_MAX_VP).contains(&vw)
        && (RENDERER_MIN_VP..=RENDERER_MAX_VP).contains(&vh)
}

/// Safely reads `(has_device, vw, vh)` from a `DirectXRenderer` pointer.
/// Returns `None` if null, unmapped, or unreadable (e.g. a freed overlay/popup renderer).
fn read_renderer_header(renderer: usize) -> Option<(bool, u32, u32)> {
    if renderer == 0 || !crate::embedded::memory::is_readable(renderer, RENDERER_MIN_READ_LEN) {
        return None;
    }
    unsafe {
        let has_device = *((renderer + RENDERER_DEVICE_OFFSET) as *const usize) != 0;
        let vw = *((renderer + RENDERER_VP_W_OFFSET) as *const u32);
        let vh = *((renderer + RENDERER_VP_H_OFFSET) as *const u32);
        Some((has_device, vw, vh))
    }
}

/// Drops the cached direct-draw scene until the next real GPUI render refreshes it.
pub(crate) fn invalidate_direct_scene() {
    DIRECT_SCENE_VALID.store(false, Ordering::Release);
}

/// Clears cached renderer/scene pointers completely (used when a pointer becomes unreadable).
fn clear_cached_renderer() {
    DIRECT_SCENE_VALID.store(false, Ordering::Release);
    LAST_RENDERER.store(0, Ordering::Relaxed);
    LAST_SCENE.store(0, Ordering::Relaxed);
    DIRECT_SCENE_VP.store(0, Ordering::Relaxed);
}

/// Returns 0 when direct replay is possible, otherwise a diagnostic block code:
/// 1 no render addr, 2 scene invalid, 3 tile unbound, 4 no pending frame,
/// 5 null/unreadable renderer or scene, 6 no device, 7 viewport mismatch.
pub(crate) fn direct_draw_block_code() -> u8 {
    if RENDER_SCENE_ADDR.load(Ordering::Acquire) == 0 {
        return 1;
    }
    if !DIRECT_SCENE_VALID.load(Ordering::Acquire) {
        return 2;
    }
    if !TILE_BOUND.load(Ordering::Acquire) {
        return 3;
    }
    if !PENDING_READY.load(Ordering::Acquire) {
        return 4;
    }
    let renderer = LAST_RENDERER.load(Ordering::Relaxed) as usize;
    let scene = LAST_SCENE.load(Ordering::Relaxed) as usize;
    if renderer == 0 || scene == 0 {
        return 5;
    }
    let Some((has_device, vw, vh)) = read_renderer_header(renderer) else {
        clear_cached_renderer();
        return 5;
    };
    if !crate::embedded::memory::is_readable(scene, 8) {
        clear_cached_renderer();
        return 5;
    }
    if !has_device {
        return 6;
    }
    if !is_valid_vp(vw, vh)
        || DIRECT_SCENE_VP.load(Ordering::Relaxed) != (((vw as u64) << 32) | vh as u64)
    {
        invalidate_direct_scene();
        return 7;
    }
    0
}

/// True when the last recorded GPUI scene can be replayed directly to present
/// a pending video frame without rebuilding the GPUI scene.
pub(crate) fn can_direct_draw() -> bool {
    direct_draw_block_code() == 0
}

/// Replays the cached GPUI `Scene` through `sub_1519F1660` on the UI thread.
/// The hooked `DirectXRenderer::draw` uploads the pending video frame into the
/// atlas tile and presents the scene; returns `true` when draw actually ran.
pub(crate) fn try_direct_scene_draw() -> bool {
    if !can_direct_draw() {
        return false;
    }
    let f = RENDER_SCENE_ADDR.load(Ordering::Acquire);
    if f == 0 {
        return false;
    }
    let renderer = LAST_RENDERER.load(Ordering::Relaxed) as usize;
    let scene = LAST_SCENE.load(Ordering::Relaxed) as usize;
    let flag = LAST_SCENE_FLAG.load(Ordering::Relaxed) as usize;
    let hits_before = DRAW_OBSERVER_HITS.load(Ordering::Relaxed);
    let ret = unsafe {
        let func: GpuiRenderFn = std::mem::transmute(f);
        func(renderer, scene, flag)
    };
    if DRAW_OBSERVER_HITS.load(Ordering::Relaxed) == hits_before {
        DIRECT_DRAW_FAILS.fetch_add(1, Ordering::Relaxed);
        DIRECT_SCENE_VALID.store(false, Ordering::Release);
        return false;
    }
    let _ = ret;
    DIRECT_DRAW_CALLS.fetch_add(1, Ordering::Relaxed);
    true
}

/// Fast-path atomic gates so idle frames pay almost zero overhead.
static POSTER_ARMED: AtomicBool = AtomicBool::new(false);
static TILE_BOUND: AtomicBool = AtomicBool::new(false);
static TILE_SWAP_RB: AtomicBool = AtomicBool::new(false);
static PENDING_READY: AtomicBool = AtomicBool::new(false);
/// Monotonically increasing sequence for staged video frames; used to detect
/// whether a newer frame arrived while a render/redraw was in flight.
static PENDING_SEQ: AtomicU64 = AtomicU64::new(0);
static NEED_FULL_DAMAGE_RESET: AtomicBool = AtomicBool::new(false);

static SINK_STATE: OnceLock<Mutex<SinkState>> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PosterFingerprint {
    gen_id: u64,
    w: usize,
    h: usize,
    hash_bgra: u64,
    hash_rgba: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ActiveTile {
    gen_id: u64,
    storage: usize,
    tex_id: u32,
    kind: u32,
    bounds: [i32; 4], // [x, y, w, h]
    swap_rb: bool,
}

#[derive(Default)]
struct PendingFrame {
    gen_id: u64,
    w: usize,
    h: usize,
    is_rgba: bool,
    bgra: Vec<u8>,
}

#[derive(Default)]
struct SinkState {
    poster: Option<PosterFingerprint>,
    tile: Option<ActiveTile>,
    pending: PendingFrame,
    logged_bind: bool,
    uploaded_count: u64,
    last_uploaded_hash: u64,
    last_presented_count: u64,
    upload_total_us: u64,
    upload_max_us: u64,
    last_log_at: Option<std::time::Instant>,
}

fn state_lock() -> &'static Mutex<SinkState> {
    SINK_STATE.get_or_init(|| Mutex::new(SinkState::default()))
}

/// Computes a fast, stable FNV-1a fingerprint over evenly spaced RGB samples
/// across the frame. `swap_rb = true` hashes as if B and R were swapped so we
/// can match either BGRA or RGBA GPU uploads deterministically.
fn sample_rgb_fingerprint(bytes: &[u8], w: usize, h: usize, swap_rb: bool) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0100_0000_01b3;
    let pixels = w.saturating_mul(h);
    if pixels == 0 || bytes.len() < pixels.saturating_mul(4) {
        return 0;
    }
    let samples = pixels.min(64);
    let mut hash = FNV_OFFSET;
    let feed = |h: &mut u64, b: u8| {
        *h ^= b as u64;
        *h = h.wrapping_mul(FNV_PRIME);
    };
    for i in 0..samples {
        let px_idx = (i * pixels) / samples;
        let off = px_idx * 4;
        let (c0, c1, c2) = if swap_rb {
            (bytes[off + 2], bytes[off + 1], bytes[off])
        } else {
            (bytes[off], bytes[off + 1], bytes[off + 2])
        };
        feed(&mut hash, c0);
        feed(&mut hash, c1);
        feed(&mut hash, c2);
    }
    hash
}

/// In-place BGRA <-> RGBA channel swap processing 2 pixels (`u64`) at a time
/// on the background decode thread so the D3D11 render thread does zero pixel work
/// and zero extra frame-buffer RAM is allocated.
fn bgra_to_rgba_inplace(buf: &mut [u8]) {
    let len = buf.len() & !3;
    let (chunks8, rem) = buf[..len].split_at_mut(len & !7);
    for ch in chunks8.chunks_exact_mut(8) {
        let v = u64::from_le_bytes([ch[0], ch[1], ch[2], ch[3], ch[4], ch[5], ch[6], ch[7]]);
        let swapped = (v & 0xFF00_FF00_FF00_FF00)
            | ((v & 0x00FF_0000_00FF_0000) >> 16)
            | ((v & 0x0000_00FF_0000_00FF) << 16);
        ch.copy_from_slice(&swapped.to_le_bytes());
    }
    for px in rem.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
}

/// Arms the sink to capture the atlas tile uploaded for `poster_{gen_id}.bmp`.
/// Must be called **before** exposing the poster path to GPUI.
pub fn arm_poster(gen_id: u64, w: usize, h: usize, bgra: &[u8]) {
    if w == 0 || h == 0 || bgra.len() != w.saturating_mul(h).saturating_mul(4) {
        return;
    }
    let hash_bgra = sample_rgb_fingerprint(bgra, w, h, false);
    let hash_rgba = sample_rgb_fingerprint(bgra, w, h, true);
    if let Ok(mut st) = state_lock().lock() {
        st.poster = Some(PosterFingerprint {
            gen_id,
            w,
            h,
            hash_bgra,
            hash_rgba,
        });
        st.tile = None;
        st.pending.bgra.clear();
        st.pending.bgra.shrink_to_fit();
        st.pending.gen_id = gen_id;
        st.pending.w = w;
        st.pending.h = h;
        st.logged_bind = false;
        st.uploaded_count = 0;
        st.last_uploaded_hash = 0;
        st.last_presented_count = 0;
        st.upload_total_us = 0;
        st.upload_max_us = 0;
        st.last_log_at = None;
        POSTER_ARMED.store(true, Ordering::Release);
        TILE_BOUND.store(false, Ordering::Release);
        TILE_SWAP_RB.store(false, Ordering::Release);
        PENDING_READY.store(false, Ordering::Release);
    }
}

/// Stages the latest decoded video frame by swapping buffers in O(1) (zero
/// per-frame memcpy, zero heap churn after warmup). Returns `true` if a tile
/// is currently bound and ready for the render thread to upload.
pub fn submit_frame_swap(gen_id: u64, w: usize, h: usize, bgra: &mut Vec<u8>) -> bool {
    let expected = w.saturating_mul(h).saturating_mul(4);
    if w == 0 || h == 0 || bgra.len() != expected {
        return false;
    }
    // Perform BGRA -> RGBA conversion on the decode thread before taking the sink
    // mutex so the D3D11 render thread never blocks or allocates.
    let want_rgba = TILE_BOUND.load(Ordering::Acquire) && TILE_SWAP_RB.load(Ordering::Acquire);
    if want_rgba {
        bgra_to_rgba_inplace(bgra);
    }
    if let Ok(mut st) = state_lock().lock() {
        // Ignore stale frames from a superseded video generation.
        if let Some(p) = st.poster {
            if p.gen_id != gen_id || p.w != w || p.h != h {
                return false;
            }
        } else {
            return false;
        }
        st.pending.gen_id = gen_id;
        st.pending.w = w;
        st.pending.h = h;
        st.pending.is_rgba = want_rgba;
        std::mem::swap(&mut st.pending.bgra, bgra);
        let has_tile = st.tile.is_some_and(|t| t.gen_id == gen_id);
        PENDING_READY.store(has_tile, Ordering::Release);
        PENDING_SEQ.fetch_add(1, Ordering::Relaxed);
        has_tile
    } else {
        false
    }
}

/// Stages the latest decoded video frame (reusing a single buffer, zero heap
/// churn after warmup). Returns `true` if a tile is currently bound.
#[cfg(test)]
pub fn submit_frame(gen_id: u64, w: usize, h: usize, bgra: &[u8]) -> bool {
    let expected = w.saturating_mul(h).saturating_mul(4);
    if w == 0 || h == 0 || bgra.len() != expected {
        return false;
    }
    if let Ok(mut st) = state_lock().lock() {
        if let Some(p) = st.poster {
            if p.gen_id != gen_id || p.w != w || p.h != h {
                return false;
            }
        } else {
            return false;
        }
        st.pending.gen_id = gen_id;
        st.pending.w = w;
        st.pending.h = h;
        st.pending.bgra.clear();
        st.pending.bgra.shrink_to_fit();
        st.pending.bgra.extend_from_slice(bgra);
        let has_tile = st.tile.is_some_and(|t| t.gen_id == gen_id);
        PENDING_READY.store(has_tile, Ordering::Release);
        PENDING_SEQ.fetch_add(1, Ordering::Relaxed);
        has_tile
    } else {
        false
    }
}

/// Returns `true` if `renderer_draw_observer` has not received a draw call recently
/// (used to avoid stalling when switching views inside Discord).
#[allow(dead_code)]
pub fn has_bound_tile() -> bool {
    TILE_BOUND.load(Ordering::Acquire)
}

pub fn has_pending_frame() -> bool {
    PENDING_READY.load(Ordering::Acquire)
}

/// Sequence number of the most recently staged video frame.
pub fn pending_seq() -> u64 {
    PENDING_SEQ.load(Ordering::Acquire)
}

/// Clears any armed poster, bound tile, and pending frame (called on stop or
/// when switching videos).
pub fn clear() {
    POSTER_ARMED.store(false, Ordering::Release);
    TILE_BOUND.store(false, Ordering::Release);
    PENDING_READY.store(false, Ordering::Release);
    if let Ok(mut st) = state_lock().lock() {
        st.poster = None;
        st.tile = None;
        st.pending.bgra.clear();
        st.pending.bgra.shrink_to_fit();
        st.pending.w = 0;
        st.pending.h = 0;
        st.logged_bind = false;
        st.uploaded_count = 0;
        st.last_uploaded_hash = 0;
        st.last_presented_count = 0;
        st.upload_total_us = 0;
        st.upload_max_us = 0;
        st.last_log_at = None;
    }
}

unsafe fn is_tile_slot_live(storage: usize, tex_id: u32, kind: u32) -> bool {
    if storage == 0 || kind > 2 {
        return false;
    }
    let bucket = storage + (kind as usize) * 48;
    let table_ptr = *((bucket + 8) as *const usize);
    let table_len = *((bucket + 16) as *const usize);
    if table_ptr == 0 || (tex_id as usize) >= table_len {
        return false;
    }
    let entry = table_ptr + (tex_id as usize) * 128;
    let tag = *(entry as *const u64);
    if tag == u64::MAX {
        return false;
    }
    let d3d_tex = *((entry + 88) as *const usize);
    let bpp = *((entry + 112) as *const u8);
    d3d_tex != 0 && bpp == 4
}

unsafe extern "C" fn atlas_upload_detour(
    storage: usize,
    tex_id: u32,
    kind: u32,
    bounds_ptr: *const [i32; 4],
    data_ptr: *const u8,
    data_len: usize,
) -> usize {
    let tramp = UPLOAD_TRAMPOLINE.load(Ordering::Acquire);
    let orig: AtlasUploadFn = std::mem::transmute(tramp);
    let ret = orig(storage, tex_id, kind, bounds_ptr, data_ptr, data_len);

    if ret == 0 && POSTER_ARMED.load(Ordering::Acquire) && !bounds_ptr.is_null() && !data_ptr.is_null() {
        let _ = std::panic::catch_unwind(|| {
            let bounds = *bounds_ptr;
            let (bw, bh) = (bounds[2].max(0) as usize, bounds[3].max(0) as usize);
            let expected = bw.saturating_mul(bh).saturating_mul(4);
            if expected == 0 || data_len < expected {
                return;
            }
            let uploaded = std::slice::from_raw_parts(data_ptr, expected);
            let Ok(mut st) = state_lock().try_lock() else {
                return;
            };
            let Some(poster) = st.poster else {
                return;
            };
            if poster.w != bw || poster.h != bh {
                return;
            }
            // Match pixel fingerprint in either BGRA or RGBA order.
            let h_uploaded = sample_rgb_fingerprint(uploaded, bw, bh, false);
            let swap_rb = if h_uploaded == poster.hash_bgra {
                false
            } else if h_uploaded == poster.hash_rgba {
                true
            } else {
                return;
            };
            if !is_tile_slot_live(storage, tex_id, kind) {
                return;
            }
            st.tile = Some(ActiveTile {
                gen_id: poster.gen_id,
                storage,
                tex_id,
                kind,
                bounds,
                swap_rb,
            });
            TILE_SWAP_RB.store(swap_rb, Ordering::Release);
            TILE_BOUND.store(true, Ordering::Release);
            NEED_FULL_DAMAGE_RESET.store(true, Ordering::Release);
            if !st.pending.bgra.is_empty() && st.pending.gen_id == poster.gen_id {
                PENDING_READY.store(true, Ordering::Release);
            }
            if !st.logged_bind {
                st.logged_bind = true;
                crate::abi_log(format!(
                    "[video-sink] bound atlas tile gen={} storage={storage:#x} tex_id={tex_id} kind={kind} bounds={bounds:?} swap_rb={swap_rb}",
                    poster.gen_id
                ));
            }
        });
    }

    ret
}

unsafe extern "C" fn atlas_free_tile_detour(storage: usize, tile_id_ptr: *const [u32; 2]) -> usize {
    if TILE_BOUND.load(Ordering::Acquire) && !tile_id_ptr.is_null() {
        let _ = std::panic::catch_unwind(|| {
            let tile_id = *tile_id_ptr;
            if let Ok(mut st) = state_lock().try_lock() {
                if let Some(tile) = st.tile {
                    if tile.storage == storage && tile.tex_id == tile_id[0] && tile.kind == tile_id[1] {
                        st.tile = None;
                        st.logged_bind = false;
                        TILE_BOUND.store(false, Ordering::Release);
                        TILE_SWAP_RB.store(false, Ordering::Release);
                        PENDING_READY.store(false, Ordering::Release);
                        crate::abi_log(format!(
                            "[video-sink] tile freed/invalidated gen={} tex_id={} kind={} (re-arming poster)",
                            tile.gen_id, tile.tex_id, tile.kind
                        ));
                        if st.poster.is_some() {
                            POSTER_ARMED.store(true, Ordering::Release);
                            // Cooldown prevents back-to-back 50ms full GPUI rebuilds when
                            // startup layout/cache churn evicts tiles in a rapid burst.
                            static LAST_FREE_REDRAW_MS: AtomicU64 = AtomicU64::new(0);
                            let now = crate::win32::now_ms();
                            let prev = LAST_FREE_REDRAW_MS.load(Ordering::Relaxed);
                            if now.saturating_sub(prev) >= 150 {
                                LAST_FREE_REDRAW_MS.store(now, Ordering::Relaxed);
                                crate::embedded::gpui::request_redraw_from_worker();
                            }
                        }
                    }
                }
            }
        });
    }

    let tramp = FREE_TILE_TRAMPOLINE.load(Ordering::Acquire);
    let orig: AtlasFreeTileFn = std::mem::transmute(tramp);
    orig(storage, tile_id_ptr)
}

/// Full wrapper around `DirectXRenderer::draw` (`sub_1519F6820`): records
/// `(renderer=rcx, scene=rdx, force=r8)` for the direct-draw path and measures
/// the total time spent inside the renderer per redraw.
extern "C" fn renderer_draw_wrapper(rcx: usize, rdx: usize, r8: usize, r9: usize) -> usize {
    let t0 = std::time::Instant::now();
    renderer_draw_observer(rcx, rdx, r8, r9);
    if rcx != 0 && rdx != 0 {
        match read_renderer_header(rcx) {
            Some((has_device, vw, vh)) if has_device && is_valid_vp(vw, vh) => {
                LAST_RENDERER.store(rcx as u64, Ordering::Relaxed);
                LAST_SCENE.store(rdx as u64, Ordering::Relaxed);
                LAST_SCENE_FLAG.store(r8 as u64, Ordering::Relaxed);
                DIRECT_SCENE_VP.store(((vw as u64) << 32) | vh as u64, Ordering::Relaxed);
                DIRECT_SCENE_VALID.store(
                    RENDER_SCENE_ADDR.load(Ordering::Acquire) != 0,
                    Ordering::Release,
                );
            }
            // If the previously cached renderer became unreadable or collapsed
            // (e.g. an overlay/popup window closing or resizing to 1x1), drop the cache.
            _ if LAST_RENDERER.load(Ordering::Relaxed) == rcx as u64 => {
                clear_cached_renderer();
            }
            // Ignore tiny/transient overlay renderers (e.g. vp=1x1) so they never
            // overwrite the main window's cached `(renderer, scene)`.
            _ => {}
        }
    }
    let tramp = DRAW_TRAMPOLINE.load(Ordering::Acquire);
    let ret = if tramp != 0 {
        let orig: RendererDrawFn = unsafe { std::mem::transmute(tramp) };
        unsafe { orig(rcx, rdx, r8, r9) }
    } else {
        0
    };
    let us = t0.elapsed().as_micros() as u64;
    DRAW_TIMED_CALLS.fetch_add(1, Ordering::Relaxed);
    DRAW_TIMED_TOTAL_US.fetch_add(us, Ordering::Relaxed);
    DRAW_TIMED_MAX_US.fetch_max(us, Ordering::Relaxed);
    DRAW_LAST_RET.store(ret as u64, Ordering::Relaxed);
    ret
}

/// Runs on the D3D11 render thread inside `DirectXRenderer::draw`.
extern "C" fn renderer_draw_observer(rcx: usize, _rdx: usize, _r8: usize, _r9: usize) {
    DRAW_OBSERVER_HITS.fetch_add(1, Ordering::Relaxed);
    crate::embedded::pages::win32_input::notify_draw_completed();
    let Some((has_swapchain, _vw, _vh)) = read_renderer_header(rcx) else {
        return;
    };
    if !has_swapchain {
        return;
    }
    if !TILE_BOUND.load(Ordering::Acquire) || !PENDING_READY.swap(false, Ordering::AcqRel) {
        return;
    }
    let tramp = UPLOAD_TRAMPOLINE.load(Ordering::Acquire);
    if tramp == 0 {
        return;
    }
    let _ = std::panic::catch_unwind(|| unsafe {
        let Ok(mut st) = state_lock().try_lock() else {
            PENDING_READY.store(true, Ordering::Release);
            return;
        };
        let Some(tile) = st.tile else {
            return;
        };
        if st.pending.gen_id != tile.gen_id
            || st.pending.w != tile.bounds[2].max(0) as usize
            || st.pending.h != tile.bounds[3].max(0) as usize
            || st.pending.bgra.len() != st.pending.w.saturating_mul(st.pending.h).saturating_mul(4)
        {
            return;
        }
        // Non-blocking try-lock on DirectXAtlas mutex byte at `storage - 8`.
        if tile.storage < 16 {
            return;
        }
        let lock_ptr = (tile.storage - 8) as *mut u8;
        let lock = AtomicU8::from_ptr(lock_ptr);
        if lock
            .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            // Atlas is busy on another thread; retry on next draw call.
            PENDING_READY.store(true, Ordering::Release);
            return;
        }

        if is_tile_slot_live(tile.storage, tile.tex_id, tile.kind) {
            // Track active swap/route changes: when `rcx` or the viewport changes
            // or a tile is re-bound, `DirectXRenderer::draw` needs one full damage
            // tracker reset (`+2024 = 1`) so newly mounted Guild views paint the
            // updated video frame instead of keeping stale cached regions.
            if tile.swap_rb != st.pending.is_rgba {
                bgra_to_rgba_inplace(&mut st.pending.bgra);
                st.pending.is_rgba = tile.swap_rb;
            }
            let (data_ptr, data_len) = (st.pending.bgra.as_ptr(), st.pending.bgra.len());
            let upload_orig: AtlasUploadFn = std::mem::transmute(tramp);
            let t_up = std::time::Instant::now();
            let rc = upload_orig(
                tile.storage,
                tile.tex_id,
                tile.kind,
                &tile.bounds,
                data_ptr,
                data_len,
            );
            let up_us = t_up.elapsed().as_micros() as u64;
            if rc == 0 {
                st.upload_total_us = st.upload_total_us.saturating_add(up_us);
                if up_us > st.upload_max_us {
                    st.upload_max_us = up_us;
                }
                // Verified in `dx_renderer_draw_102170.c:430-447`: setting
                // `*(self + 2024) = 1` is Discord's own native full-redraw flag.
                // When `*(self + 5456) != 0`, `DirectXRenderer::draw` clears it,
                // calls `sub_14B92A510(self + 2440)` to cleanly reset the damage
                // tracker, and sets `*(self + 2742) = 1` to drop stale `Present1`
                // dirty rects and perform a full-screen `Present(0, 0)`.
                let mut forced_full = false;
                let (vp_w, vp_h, sc_ptr, f4560, f5176, f5336, f5456, f3284, f2024, presented, occluded, skip_flag, ok_flag) =
        if crate::embedded::memory::is_readable(rcx, RENDERER_MIN_READ_LEN) {
            let vw = *((rcx + RENDERER_VP_W_OFFSET) as *const u32);
            let vh = *((rcx + RENDERER_VP_H_OFFSET) as *const u32);
            let sc = *((rcx + 4576) as *const usize);
            let m4 = *((rcx + 4560) as *const u32);
            let dc = *((rcx + 5176) as *const i64);
            let ds = *((rcx + 5336) as *const u8);
            let w5 = *((rcx + RENDERER_DEVICE_OFFSET) as *const usize);
            let d3 = *((rcx + 3284) as *const u8);
            let f2 = *((rcx + 2024) as *const u8);
            let p = *((rcx + 2424) as *const u64);
            let o = *((rcx + 2740) as *const u8);
            let s = *((rcx + 2742) as *const u8);
            let k = *((rcx + 2744) as *const u8);
            if is_valid_vp(vw, vh)
                && crate::embedded::memory::is_writable(rcx + 2024, 1)
                && crate::embedded::memory::is_writable(rcx + 2742, 1)
            {
                // Set `*(rcx + 2024) = 1` so `DirectXRenderer::draw` resets its
                // damage tracker (`sub_14B92A510` — just clears the vec) and sets
                // `*(rcx + 2742) = 1` (`skip_dirty_rects`). Without `+2024 = 1`,
                // idle Guild views compute `v87 == -2` (no damage) and return early
                // before `sub_151A00BA0` ever composites or presents the new frame!
                NEED_FULL_DAMAGE_RESET.store(false, Ordering::Release);
                *((rcx + 2024) as *mut u8) = 1;
                *((rcx + 2742) as *mut u8) = 1;
                forced_full = true;
            }
            (vw, vh, sc, m4, dc, ds, w5, d3, f2, p, o, s, k)
        } else {
            (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        };
                st.uploaded_count += 1;
                if st.uploaded_count == 1 || st.uploaded_count % 120 == 0 {
                    let draws = DRAW_OBSERVER_HITS.load(Ordering::Relaxed);
                    let frame_hash = sample_rgb_fingerprint(
                        &st.pending.bgra,
                        st.pending.w,
                        st.pending.h,
                        st.pending.is_rgba,
                    );
                    let hash_changed = frame_hash != st.last_uploaded_hash;
                    st.last_uploaded_hash = frame_hash;
                    let presented_delta = presented.saturating_sub(st.last_presented_count);
                    st.last_presented_count = presented;
                    let now = std::time::Instant::now();
                    let span_ms = st
                        .last_log_at
                        .map(|prev| now.duration_since(prev).as_millis() as u64)
                        .unwrap_or(0);
                    st.last_log_at = Some(now);
                    let upload_fps = if span_ms > 0 {
                        120_000.0 / (span_ms as f64)
                    } else {
                        0.0
                    };
                    let avg_up_us = st.upload_total_us / st.uploaded_count;
                    let max_up_us = st.upload_max_us;
                    st.upload_max_us = 0;
                    let rt = take_render_timing();
                    let fr = crate::embedded::pages::win32_input::take_force_render_stats();
                    let avg_us = |total: u64, calls: u64| if calls > 0 { total / calls } else { 0 };
                    let fr_calls = fr.calls;
                    let fr_avg_us = avg_us(fr.total_us, fr.calls);
                    let fr_max_us = fr.max_us;
                    let fr_own = fr.own_posts;
                    let fr_bkt = fr.bucket_calls.map(|v| v.to_string()).join(":");
                    let fr_bkt_us = fr.bucket_total_us.map(|v| v.to_string()).join(":");
                    let draw_calls = rt.calls;
                    let draw_avg_us = avg_us(rt.total_us, rt.calls);
                    let draw_max_us = rt.max_us;
                    let draw_ret = rt.last_ret;
                    let renderer = rt.renderer;
                    let scene = rt.scene;
                    let scene_flag = rt.scene_flag;
                    let direct_calls = rt.direct_calls;
                    let direct_fails = rt.direct_fails;
                    let dpost = crate::embedded::pages::win32_input::take_video_post_stats()
                        .iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>()
                        .join(":");
                    crate::abi_log(format!(
                        "[video-sink] uploaded frame #{} (fps={upload_fps:.1} draws={draws} span_ms={span_ms} up_us={up_us} avg_up_us={avg_up_us} max_up_us={max_up_us} fr_calls={fr_calls} fr_avg_us={fr_avg_us} fr_max_us={fr_max_us} fr_own={fr_own} fr_bkt={fr_bkt} fr_bkt_us={fr_bkt_us} direct={direct_calls}/{direct_fails} dpost={dpost} draw_calls={draw_calls} draw_avg_us={draw_avg_us} draw_max_us={draw_max_us} draw_ret={draw_ret:#x} renderer={renderer:#x} scene={scene:#x} scene_flag={scene_flag} rcx={rcx:#x} vp={vp_w}x{vp_h} sc={sc_ptr:#x} f4560={f4560} f5176={f5176:#x} f5336={f5336} f5456={f5456:#x} f3284={f3284} f2024={f2024} forced={forced_full} presented={presented} +{presented_delta} occ={occluded} skip={skip_flag} ok={ok_flag} hash={frame_hash:#018x} changed={hash_changed}) gen={} tex_id={} kind={} bounds={:?}",
                        st.uploaded_count, tile.gen_id, tile.tex_id, tile.kind, tile.bounds
                    ));
                }
            }
        } else {
            st.tile = None;
            st.logged_bind = false;
            TILE_BOUND.store(false, Ordering::Release);
            TILE_SWAP_RB.store(false, Ordering::Release);
            PENDING_READY.store(false, Ordering::Release);
            if st.poster.is_some() {
                POSTER_ARMED.store(true, Ordering::Release);
                crate::embedded::gpui::request_redraw_from_worker();
            }
        }

        if lock
            .compare_exchange(1, 0, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            let unlock_slow = UNLOCK_SLOW_ADDR.load(Ordering::Acquire);
            if unlock_slow != 0 {
                let f: MutexUnlockSlowFn = std::mem::transmute(unlock_slow);
                f(lock_ptr, 0);
            }
        }
    });
}

/// Installs the 3 `DirectXAtlas` hooks on Discord Phoenix `2.0.102170`.
/// Only enables `video_backdrop::set_live_texture_sink(true)` if every hook
/// verifies its prologue and installs cleanly.
pub fn install(base: usize) {
    if build::current().build != PhoenixBuild::V2_0_102170 {
        return;
    }
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return;
    }
    let upload_spec = HookTarget {
        name: "atlas_upload",
        rva: RVA_ATLAS_UPLOAD_102170,
        expected_prologue: &UPLOAD_PROLOGUE_102170,
        fallback_sig: Some("41 57 41 56 56 57 53 48 81 ec b0 00 00 00 4c 89 ce 48 89 cf 48 89 c8 45"),
    };
    let free_spec = HookTarget {
        name: "atlas_free_tile",
        rva: RVA_ATLAS_FREE_TILE_102170,
        expected_prologue: &FREE_TILE_PROLOGUE_102170,
        fallback_sig: Some("55 56 57 53 48 81 ec 38 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 b0 00 00 00 fe ff ff ff 8b 02 44 8b 42 04 4d 85 c0 74"),
    };
    let draw_spec = HookTarget {
        name: "directx_renderer_draw",
        rva: RVA_RENDERER_DRAW_102170,
        expected_prologue: &DRAW_PROLOGUE_102170,
        fallback_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 58 03 00 00 48 8d ac 24 80 00 00 00 66 44 0f 7f 8d"),
    };

    let upload_resolved = match detour::install_wrapper_detour(
        base,
        &upload_spec,
        atlas_upload_detour as *const () as usize,
    ) {
        Ok((_, upload_tramp)) => {
            UPLOAD_TRAMPOLINE.store(upload_tramp as u64, Ordering::Release);
            true
        }
        Err(e) => {
            crate::hook_registry::record_err("atlas_upload", RVA_ATLAS_UPLOAD_102170, &e);
            crate::abi_log(format!("[video-sink] failed to install atlas_upload detour: {e}"));
            false
        }
    };
    if !upload_resolved {
        return;
    }
    match crate::sigscan::resolve_hook(
        base,
        RVA_MUTEX_UNLOCK_SLOW_102170,
        &MUTEX_UNLOCK_PROLOGUE_102170,
        Some(MUTEX_UNLOCK_SIG_102170),
    ) {
        Ok(addr) => {
            UNLOCK_SLOW_ADDR.store(addr as u64, Ordering::Release);
            crate::hook_registry::record_ok(
                "mutex_unlock_slow",
                RVA_MUTEX_UNLOCK_SLOW_102170,
                addr.saturating_sub(base),
            );
        }
        Err(e) => {
            crate::hook_registry::record_err("mutex_unlock_slow", RVA_MUTEX_UNLOCK_SLOW_102170, &e);
            crate::abi_log(format!("[video-sink] mutex_unlock_slow resolve failed: {e}"));
        }
    }

    let Ok((_, free_tramp)) = detour::install_wrapper_detour(
        base,
        &free_spec,
        atlas_free_tile_detour as *const () as usize,
    ) else {
        crate::abi_log("[video-sink] failed to install atlas_free_tile detour".into());
        return;
    };
    FREE_TILE_TRAMPOLINE.store(free_tramp as u64, Ordering::Release);

    let Ok((_, draw_tramp)) = detour::install_wrapper_detour(
        base,
        &draw_spec,
        renderer_draw_wrapper as *const () as usize,
    ) else {
        crate::abi_log("[video-sink] failed to install directx_renderer_draw wrapper".into());
        return;
    };
    DRAW_TRAMPOLINE.store(draw_tramp as u64, Ordering::Release);

    let (render_rva, render_ok) = match crate::sigscan::resolve_hook(
        base,
        RVA_GPUI_RENDER_102170,
        &GPUI_RENDER_PROLOGUE_102170,
        Some(GPUI_RENDER_SIG_102170),
    ) {
        Ok(addr) => {
            let rva = addr.saturating_sub(base);
            RENDER_SCENE_ADDR.store(addr as u64, Ordering::Release);
            crate::hook_registry::record_ok("gpui_render_scene", RVA_GPUI_RENDER_102170, rva);
            (rva, true)
        }
        Err(e) => {
            crate::hook_registry::record_err("gpui_render_scene", RVA_GPUI_RENDER_102170, &e);
            (0, false)
        }
    };

    crate::video_backdrop::set_live_texture_sink(true);
    crate::abi_log(format!(
        "[video-sink] installed live in-memory atlas sink (upload={RVA_ATLAS_UPLOAD_102170:#x} free={RVA_ATLAS_FREE_TILE_102170:#x} draw={RVA_RENDERER_DRAW_102170:#x} render={render_rva:#x} render_ok={render_ok})"
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_rgb_fingerprint_distinguishes_bgra_and_rgba() {
        // Pure red in BGRA: (B=0, G=0, R=255, A=255)
        let bgra = vec![0u8, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255, 255];
        let rgba = vec![255u8, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255];
        let h_bgra = sample_rgb_fingerprint(&bgra, 2, 2, false);
        let h_bgra_as_rgba = sample_rgb_fingerprint(&bgra, 2, 2, true);
        let h_rgba = sample_rgb_fingerprint(&rgba, 2, 2, false);
        assert_ne!(h_bgra, h_rgba);
        assert_eq!(h_bgra_as_rgba, h_rgba);
    }

    #[test]
    fn bgra_to_rgba_inplace_swaps_channels() {
        let mut buf = [10u8, 20, 30, 255, 40, 50, 60, 128, 1, 2, 3, 200];
        bgra_to_rgba_inplace(&mut buf);
        assert_eq!(buf, [30, 20, 10, 255, 60, 50, 40, 128, 3, 2, 1, 200]);
    }

    #[test]
    fn arm_submit_clear_lifecycle_is_consistent() {
        let mut frame = vec![0x33u8; 4 * 2 * 4];
        arm_poster(99, 4, 2, &frame);
        assert!(POSTER_ARMED.load(Ordering::Acquire));
        assert!(!TILE_BOUND.load(Ordering::Acquire));
        // Wrong gen_id is rejected without disturbing `frame`.
        assert!(!submit_frame_swap(100, 4, 2, &mut frame));
        assert_eq!(frame.len(), 4 * 2 * 4);
        assert!(!submit_frame(100, 4, 2, &frame));
        clear();
        assert!(!POSTER_ARMED.load(Ordering::Acquire));
        assert!(!PENDING_READY.load(Ordering::Acquire));
    }

    #[test]
    fn is_valid_vp_rejects_tiny_overlay_and_accepts_main_window() {
        assert!(!is_valid_vp(0, 0));
        assert!(!is_valid_vp(1, 1));
        assert!(!is_valid_vp(99, 720));
        assert!(!is_valid_vp(16385, 720));
        assert!(is_valid_vp(100, 100));
        assert!(is_valid_vp(352, 214));
        assert!(is_valid_vp(1280, 720));
        assert!(is_valid_vp(2560, 1440));
    }

    #[test]
    fn read_renderer_header_fails_closed_on_null_and_unmapped_ptr() {
        assert_eq!(read_renderer_header(0), None);
        // Canonical unmapped user-space address (mirrors freed overlay pointer). 
        assert_eq!(read_renderer_header(0x1000), None);
    }

    #[test]
    fn direct_draw_block_code_invalidates_stale_unmapped_renderer() {
        let prev_render = RENDER_SCENE_ADDR.swap(0x1, Ordering::AcqRel);
        let prev_valid = DIRECT_SCENE_VALID.swap(true, Ordering::AcqRel);
        let prev_bound = TILE_BOUND.swap(true, Ordering::AcqRel);
        let prev_ready = PENDING_READY.swap(true, Ordering::AcqRel);
        let prev_r = LAST_RENDERER.swap(0x1000, Ordering::AcqRel);
        let prev_s = LAST_SCENE.swap(0x2000, Ordering::AcqRel);
        let prev_vp = DIRECT_SCENE_VP.swap((1280u64 << 32) | 720, Ordering::AcqRel);

        let code = direct_draw_block_code();
        assert_eq!(code, 5);
        assert!(!DIRECT_SCENE_VALID.load(Ordering::Acquire));
        assert_eq!(LAST_RENDERER.load(Ordering::Relaxed), 0);
        assert_eq!(LAST_SCENE.load(Ordering::Relaxed), 0);

        RENDER_SCENE_ADDR.store(prev_render, Ordering::Release);
        DIRECT_SCENE_VALID.store(prev_valid, Ordering::Release);
        TILE_BOUND.store(prev_bound, Ordering::Release);
        PENDING_READY.store(prev_ready, Ordering::Release);
        LAST_RENDERER.store(prev_r, Ordering::Relaxed);
        LAST_SCENE.store(prev_s, Ordering::Relaxed);
        DIRECT_SCENE_VP.store(prev_vp, Ordering::Relaxed);
    }
}
