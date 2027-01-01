//! HTTP response stream (`http_poll`) wrapper and `run_rest_response` wiring.
//!
//! Hooks `http_poll` (`sub_1502EE640(sret, fut_ptr, cx_ptr)` on Phoenix
//! 2.0.102170), captures request metadata from the Future before polling, and
//! wraps the returned `http_body` trait object with `PvBody` so Discord API JSON
//! response bodies are buffered, passed through `Chain::run_rest_response`, and
//! optionally rewritten in `net-active` mode.

use crate::detour::install_wrapper_detour;
use crate::{
    abi_log, build, dispatch_pending_rest, hook_target, host_state, looks_like_user_ptr,
    memory_range_accessible, plugin_chain, redact_route_ids, GetModuleHandleW, HTTP_POLL_HITS,
    NET_ACTIVE_MODE,
};
use pv_core::pv_log;
use pv_core::{normalize_route, ChainOutcome, HttpMethod, LogCategory, LogLevel};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

static HTTP_POLL_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static HTTP_POLL_FUTS: OnceLock<Mutex<HashMap<usize, HttpMethod>>> = OnceLock::new();
static HTTP_SEND_METHODS: OnceLock<Mutex<VecDeque<(String, HttpMethod)>>> = OnceLock::new();

fn http_poll_futs() -> &'static Mutex<HashMap<usize, HttpMethod>> {
    HTTP_POLL_FUTS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn http_send_methods() -> &'static Mutex<VecDeque<(String, HttpMethod)>> {
    HTTP_SEND_METHODS.get_or_init(|| Mutex::new(VecDeque::new()))
}

pub(crate) fn record_http_send_method(url: &str, method: HttpMethod) {
    if method == HttpMethod::Other {
        return;
    }
    if let Ok(mut q) = http_send_methods().lock() {
        if q.len() >= 512 {
            q.pop_front();
        }
        q.push_back((url.to_string(), method));
    }
}

fn take_http_send_method(url: &str) -> Option<HttpMethod> {
    let mut q = http_send_methods().lock().ok()?;
    let pos = q.iter().position(|(u, _)| u == url)?;
    q.remove(pos).map(|(_, m)| m)
}

unsafe fn extract_http_poll_meta(fut_ptr: usize) -> Option<(HttpMethod, String)> {
    // At state == 0, `fut_ptr + 56..328` (0x110 bytes) holds the request data
    // constructed in `http_send`. Scan qword pairs for URL and HTTP method.
    const START: usize = 56;
    const END: usize = 328;
    if !memory_range_accessible(fut_ptr + START, END - START, false) {
        return None;
    }
    let mut url: Option<String> = None;
    let mut method: Option<HttpMethod> = None;
    let mut off = START;
    while off + 16 <= END {
        let ptr = std::ptr::read_unaligned((fut_ptr + off) as *const usize);
        let len = std::ptr::read_unaligned((fut_ptr + off + 8) as *const usize);
        if looks_like_user_ptr(ptr) && len >= 3 && len <= 8192 {
            if url.is_none() && len >= 8 && memory_range_accessible(ptr, len, false) {
                let bytes = std::slice::from_raw_parts(ptr as *const u8, len);
                if bytes.starts_with(b"https://") || bytes.starts_with(b"http://") {
                    if let Ok(s) = std::str::from_utf8(bytes) {
                        url = Some(s.to_string());
                    }
                }
            } else if method.is_none() && len <= 7 && memory_range_accessible(ptr, len, false) {
                let bytes = std::slice::from_raw_parts(ptr as *const u8, len);
                method = parse_method_bytes(bytes);
            }
        }
        if url.is_some() && method.is_some() {
            break;
        }
        off += 8;
    }
    url.map(|u| (method.unwrap_or(HttpMethod::Other), u))
}

fn parse_method_bytes(bytes: &[u8]) -> Option<HttpMethod> {
    match bytes {
        b"GET" => Some(HttpMethod::Get),
        b"POST" => Some(HttpMethod::Post),
        b"PUT" => Some(HttpMethod::Put),
        b"DELETE" => Some(HttpMethod::Delete),
        b"PATCH" => Some(HttpMethod::Patch),
        _ => None,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RawBytes {
    pub(crate) vtable: usize,
    pub(crate) ptr: *const u8,
    pub(crate) len: usize,
    pub(crate) data: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RawPollFrame {
    pub(crate) disc: u64,
    pub(crate) bytes: RawBytes,
}

#[repr(C)]
struct PvBytesVtable {
    clone: unsafe extern "C" fn(*mut RawBytes, usize, *const u8, usize) -> *mut RawBytes,
    to_vec: unsafe extern "C" fn(usize, usize, *const u8, usize) -> usize,
    to_mut: unsafe extern "C" fn(usize, usize, *const u8, usize) -> usize,
    is_unique: unsafe extern "C" fn(usize) -> u8,
    drop_fn: unsafe extern "C" fn(usize, *const u8, usize),
}

unsafe extern "C" fn pv_bytes_clone(
    sret: *mut RawBytes,
    data: usize,
    ptr: *const u8,
    len: usize,
) -> *mut RawBytes {
    if data != 0 {
        std::sync::Arc::increment_strong_count(data as *const Vec<u8>);
    }
    *sret = RawBytes {
        vtable: pv_bytes_vtable_ptr(),
        ptr,
        len,
        data,
    };
    sret
}

unsafe extern "C" fn pv_bytes_to_vec(
    sret: usize,
    data: usize,
    ptr: *const u8,
    len: usize,
) -> usize {
    let base = GetModuleHandleW(std::ptr::null()) as usize;
    let static_vt = base + build::current().rva_bytes_static_vtable;
    let slot1: unsafe extern "C" fn(usize, usize, *const u8, usize) -> usize =
        std::mem::transmute(std::ptr::read_unaligned((static_vt + 8) as *const usize));
    slot1(sret, data, ptr, len)
}

unsafe extern "C" fn pv_bytes_to_mut(
    sret: usize,
    data: usize,
    ptr: *const u8,
    len: usize,
) -> usize {
    let base = GetModuleHandleW(std::ptr::null()) as usize;
    let static_vt = base + build::current().rva_bytes_static_vtable;
    let slot2: unsafe extern "C" fn(usize, usize, *const u8, usize) -> usize =
        std::mem::transmute(std::ptr::read_unaligned((static_vt + 16) as *const usize));
    slot2(sret, data, ptr, len)
}

unsafe extern "C" fn pv_bytes_is_unique(_data: usize) -> u8 {
    0
}

unsafe extern "C" fn pv_bytes_drop(data: usize, _ptr: *const u8, _len: usize) {
    if data != 0 {
        drop(std::sync::Arc::from_raw(data as *const Vec<u8>));
    }
}

static PV_BYTES_VTABLE: PvBytesVtable = PvBytesVtable {
    clone: pv_bytes_clone,
    to_vec: pv_bytes_to_vec,
    to_mut: pv_bytes_to_mut,
    is_unique: pv_bytes_is_unique,
    drop_fn: pv_bytes_drop,
};

fn pv_bytes_vtable_ptr() -> usize {
    (&PV_BYTES_VTABLE as *const PvBytesVtable) as usize
}

#[repr(C)]
struct PvBodyVtable {
    drop_in_place: unsafe extern "C" fn(*mut PvBody),
    size: usize,
    align: usize,
    poll_frame: unsafe extern "C" fn(*mut RawPollFrame, *mut PvBody, usize) -> *mut RawPollFrame,
    size_hint: unsafe extern "C" fn(*mut [u64; 2], *const PvBody) -> *mut [u64; 2],
}

pub(crate) struct PvBody {
    orig_data: usize,
    orig_vt: usize,
    method: HttpMethod,
    route: String,
    status: u16,
    buf: Vec<u8>,
    done_orig: bool,
    yielded_body: bool,
}

unsafe extern "C" fn pv_body_drop(this: *mut PvBody) {
    let orig_data = (*this).orig_data;
    let orig_vt = (*this).orig_vt;
    std::ptr::drop_in_place(this);
    if orig_data != 0 && orig_vt != 0 {
        let orig_drop: unsafe extern "C" fn(usize) =
            std::mem::transmute(std::ptr::read_unaligned(orig_vt as *const usize));
        orig_drop(orig_data);
    }
}

unsafe extern "C" fn pv_body_size_hint(
    sret: *mut [u64; 2],
    this: *const PvBody,
) -> *mut [u64; 2] {
    let orig_data = (*this).orig_data;
    let orig_vt = (*this).orig_vt;
    if orig_data != 0 && orig_vt != 0 {
        let orig_hint: unsafe extern "C" fn(*mut [u64; 2], usize) -> *mut [u64; 2] =
            std::mem::transmute(std::ptr::read_unaligned((orig_vt + 0x20) as *const usize));
        return orig_hint(sret, orig_data);
    }
    *sret = [0, 0];
    sret
}

fn process_rest_response_body(method: HttpMethod, route: &str, status: u16, buf: &mut Vec<u8>) {
    if buf.is_empty() || buf.len() > 16 * 1024 * 1024 {
        return;
    }
    let mut body_json = serde_json::from_slice::<serde_json::Value>(buf).ok();
    if body_json.is_none() {
        return;
    }
    let n = HTTP_POLL_HITS.fetch_add(1, Ordering::Relaxed);
    if method == HttpMethod::Get && route.contains("/channels/") && route.contains("/messages") {
        if let Some(ref val) = body_json {
            pv_plugins::entity_cache::ingest_rest_messages(val);
        }
    }
    crate::embedded::hide_attachments_ui::ingest_rest_response(method, route, body_json.as_ref());
    let safe_route = redact_route_ids(route);
    let mut plugin_logs = Vec::new();
    let outcome = match host_state().lock() {
        Ok(mut hs) => {
            let out =
                plugin_chain().run_rest_response(&mut hs, method, route, status, &mut body_json);
            if !hs.logs.is_empty() {
                plugin_logs.append(&mut hs.logs);
            }
            let pending = hs.drain_pending_rest();
            drop(hs);
            dispatch_pending_rest(pending);
            out
        }
        Err(poisoned) => {
            let mut hs = poisoned.into_inner();
            let out =
                plugin_chain().run_rest_response(&mut hs, method, route, status, &mut body_json);
            if !hs.logs.is_empty() {
                plugin_logs.append(&mut hs.logs);
            }
            let pending = hs.drain_pending_rest();
            drop(hs);
            dispatch_pending_rest(pending);
            out
        }
    };
    for line in plugin_logs {
        abi_log(format!("[plugin] {line}"));
    }

    let active = NET_ACTIVE_MODE.lock().map(|g| *g).unwrap_or(false);
    let mut acted = "";
    if active && matches!(outcome, ChainOutcome::Changed) {
        if let Some(ref val) = body_json {
            if let Ok(new_bytes) = serde_json::to_vec(val) {
                *buf = new_bytes;
                acted = " [resp-rewritten]";
            }
        }
    }
    let tag = match outcome {
        ChainOutcome::Reply { status, .. } => format!("Reply({status})"),
        ChainOutcome::Drop => "Drop".to_string(),
        ChainOutcome::Changed => "Changed".to_string(),
        ChainOutcome::Pass => "Pass".to_string(),
    };
    if n < 12 || !matches!(outcome, ChainOutcome::Pass) {
        abi_log(format!(
            "[abi] http_poll #{n}: m={} status={status} len={} route={safe_route} chain={tag}{acted}",
            method.as_str(),
            buf.len()
        ));
    }
    pv_log!(
        LogCategory::Rest,
        LogLevel::Debug,
        "pv-loader/http_poll",
        "response #{n} method={} route={safe_route} status={status} len={} outcome={tag}{acted}",
        method.as_str(),
        buf.len()
    );
}

unsafe extern "C" fn pv_body_poll_frame(
    sret: *mut RawPollFrame,
    this: *mut PvBody,
    cx_ptr: usize,
) -> *mut RawPollFrame {
    let body = &mut *this;
    if body.yielded_body {
        (*sret).disc = 2;
        return sret;
    }
    let orig_poll: unsafe extern "C" fn(*mut RawPollFrame, usize, usize) -> *mut RawPollFrame =
        std::mem::transmute(std::ptr::read_unaligned((body.orig_vt + 0x18) as *const usize));

    loop {
        if body.done_orig {
            if body.buf.is_empty() {
                body.yielded_body = true;
                (*sret).disc = 2;
                return sret;
            }
            let vec = std::mem::take(&mut body.buf);
            let ptr = vec.as_ptr();
            let len = vec.len();
            let data = std::sync::Arc::into_raw(std::sync::Arc::new(vec)) as usize;
            body.yielded_body = true;
            *sret = RawPollFrame {
                disc: 0,
                bytes: RawBytes {
                    vtable: pv_bytes_vtable_ptr(),
                    ptr,
                    len,
                    data,
                },
            };
            return sret;
        }

        let mut frame = RawPollFrame {
            disc: u64::MAX,
            bytes: RawBytes {
                vtable: 0,
                ptr: std::ptr::null(),
                len: 0,
                data: 0,
            },
        };
        orig_poll(&mut frame, body.orig_data, cx_ptr);

        match frame.disc {
            u64::MAX => {
                (*sret).disc = u64::MAX;
                return sret;
            }
            0 => {
                let b = frame.bytes;
                if b.len > 0 && !b.ptr.is_null() {
                    let slice = std::slice::from_raw_parts(b.ptr, b.len);
                    body.buf.extend_from_slice(slice);
                }
                if b.vtable != 0 {
                    let drop_fn: unsafe extern "C" fn(usize, *const u8, usize) =
                        std::mem::transmute(std::ptr::read_unaligned((b.vtable + 32) as *const usize));
                    drop_fn(b.data, b.ptr, b.len);
                }
            }
            2 => {
                body.done_orig = true;
                process_rest_response_body(body.method, &body.route, body.status, &mut body.buf);
            }
            _ => {
                body.done_orig = true;
                body.yielded_body = true;
                *sret = frame;
                return sret;
            }
        }
    }
}

static PV_BODY_VTABLE: PvBodyVtable = PvBodyVtable {
    drop_in_place: pv_body_drop,
    size: std::mem::size_of::<PvBody>(),
    align: std::mem::align_of::<PvBody>(),
    poll_frame: pv_body_poll_frame,
    size_hint: pv_body_size_hint,
};

fn is_discord_api_url(url: &str) -> bool {
    url.contains("discord.com/api/") || url.contains("discordapp.com/api/")
}

unsafe fn alloc_pv_body(body: PvBody) -> Option<usize> {
    let base = GetModuleHandleW(std::ptr::null()) as usize;
    if base == 0 {
        return None;
    }
    let rust_alloc: unsafe extern "C" fn(usize, usize) -> *mut u8 =
        std::mem::transmute(base + build::current().rva_rust_alloc);
    let ptr = rust_alloc(std::mem::size_of::<PvBody>(), std::mem::align_of::<PvBody>());
    if ptr.is_null() {
        return None;
    }
    std::ptr::write(ptr as *mut PvBody, body);
    Some(ptr as usize)
}

unsafe fn infer_method_from_sret(sret: usize) -> HttpMethod {
    let mut off = 40;
    while off + 16 <= 376 {
        let p = std::ptr::read_unaligned((sret + off) as *const usize);
        let l = std::ptr::read_unaligned((sret + off + 8) as *const usize);
        if looks_like_user_ptr(p) && (3..=7).contains(&l) && memory_range_accessible(p, l, false) {
            let b = std::slice::from_raw_parts(p as *const u8, l);
            if let Some(m) = parse_method_bytes(b) {
                return m;
            }
        }
        off += 8;
    }
    HttpMethod::Other
}

extern "C" fn detour_http_poll(sret: usize, fut_ptr: usize, cx_ptr: usize) -> usize {
    let tramp = HTTP_POLL_TRAMPOLINE.load(Ordering::Acquire);
    if tramp == 0 {
        return sret;
    }
    if looks_like_user_ptr(fut_ptr) && memory_range_accessible(fut_ptr, 456, false) {
        let state = unsafe { std::ptr::read_unaligned((fut_ptr + 442) as *const u8) };
        if state == 0 {
            if let Some((method, _)) = unsafe { extract_http_poll_meta(fut_ptr) } {
                if let Ok(mut map) = http_poll_futs().lock() {
                    if map.len() >= 4096 {
                        map.clear();
                    }
                    map.insert(fut_ptr, method);
                }
            }
        }
    }

    let orig: extern "C" fn(usize, usize, usize) -> usize = unsafe { std::mem::transmute(tramp) };
    let ret = orig(sret, fut_ptr, cx_ptr);

    if !looks_like_user_ptr(sret) || !memory_range_accessible(sret, 456, true) {
        return ret;
    }
    let disc = unsafe { std::ptr::read_unaligned(sret as *const u64) };
    if disc == u64::MAX {
        return ret;
    }
    let tracked = http_poll_futs()
        .lock()
        .ok()
        .and_then(|mut map| map.remove(&fut_ptr));
    if disc != 0 {
        return ret;
    }

    let url_cap = unsafe { std::ptr::read_unaligned((sret + 416) as *const usize) };
    let url_ptr = unsafe { std::ptr::read_unaligned((sret + 424) as *const usize) };
    let url_len = unsafe { std::ptr::read_unaligned((sret + 432) as *const usize) };
    if url_len == 0
        || url_len > url_cap
        || url_len > 8192
        || !looks_like_user_ptr(url_ptr)
        || !memory_range_accessible(url_ptr, url_len, false)
    {
        return ret;
    }
    let Ok(raw_url) =
        std::str::from_utf8(unsafe { std::slice::from_raw_parts(url_ptr as *const u8, url_len) })
    else {
        return ret;
    };
    if !is_discord_api_url(raw_url) {
        return ret;
    }
    let method = tracked
        .filter(|&m| m != HttpMethod::Other)
        .or_else(|| take_http_send_method(raw_url))
        .unwrap_or_else(|| unsafe { infer_method_from_sret(sret) });

    let body_tag = unsafe { std::ptr::read_unaligned((sret + 376) as *const u64) };
    let orig_data = unsafe { std::ptr::read_unaligned((sret + 384) as *const usize) };
    let orig_vt = unsafe { std::ptr::read_unaligned((sret + 392) as *const usize) };
    if body_tag != 1
        || !looks_like_user_ptr(orig_data)
        || !looks_like_user_ptr(orig_vt)
        || !memory_range_accessible(orig_vt, 40, false)
    {
        return ret;
    }

    let status = unsafe { std::ptr::read_unaligned((sret + 448) as *const u16) };
    let route = normalize_route(raw_url);
    let pv_body = PvBody {
        orig_data,
        orig_vt,
        method,
        route,
        status,
        buf: Vec::new(),
        done_orig: false,
        yielded_body: false,
    };
    if let Some(pv_ptr) = unsafe { alloc_pv_body(pv_body) } {
        unsafe {
            std::ptr::write_unaligned((sret + 384) as *mut usize, pv_ptr);
            std::ptr::write_unaligned(
                (sret + 392) as *mut usize,
                (&PV_BODY_VTABLE as *const PvBodyVtable) as usize,
            );
        }
    }
    ret
}

pub(crate) fn install_http_poll_hook(
    base: usize,
    prof: &'static build::BuildProfile,
) -> Result<(usize, usize), String> {
    let target = hook_target(&prof.http_poll);
    let (page, tramp) =
        install_wrapper_detour(base, &target, detour_http_poll as *const () as usize)?;
    HTTP_POLL_TRAMPOLINE.store(tramp, Ordering::Release);
    Ok((page, tramp))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_http_poll_meta_and_pv_body_collects_chunks() {
        let url = b"https://discord.com/api/v9/channels/123/messages?limit=50";
        let method = b"GET";
        let mut fut = [0usize; 60];
        fut[20] = method.as_ptr() as usize;
        fut[21] = method.len();
        fut[34] = url.as_ptr() as usize;
        fut[35] = url.len();

        let (m, u) = unsafe { extract_http_poll_meta(fut.as_ptr() as usize) }
            .expect("should extract method and url");
        assert_eq!(m, HttpMethod::Get);
        assert_eq!(u, std::str::from_utf8(url).unwrap());
        assert!(is_discord_api_url(&u));
        assert!(!is_discord_api_url("https://cdn.discordapp.com/avatars/1/2.png"));

        struct FakeOrig {
            step: usize,
        }
        unsafe extern "C" fn fake_drop(_p: usize) {}
        unsafe extern "C" fn fake_poll(
            sret: *mut RawPollFrame,
            data: usize,
            _cx: usize,
        ) -> *mut RawPollFrame {
            let orig = &mut *(data as *mut FakeOrig);
            let chunks: [&[u8]; 2] = [b"{\"ok\":", b"true}"];
            if orig.step < chunks.len() {
                let c = chunks[orig.step];
                orig.step += 1;
                *sret = RawPollFrame {
                    disc: 0,
                    bytes: RawBytes {
                        vtable: 0,
                        ptr: c.as_ptr(),
                        len: c.len(),
                        data: 0,
                    },
                };
            } else {
                (*sret).disc = 2;
            }
            sret
        }
        unsafe extern "C" fn fake_hint(sret: *mut [u64; 2], _p: usize) -> *mut [u64; 2] {
            *sret = [0, 0];
            sret
        }
        let orig_vt: [usize; 5] = [
            fake_drop as *const () as usize,
            8,
            8,
            fake_poll as *const () as usize,
            fake_hint as *const () as usize,
        ];
        let mut orig = FakeOrig { step: 0 };
        let mut body = PvBody {
            orig_data: (&mut orig as *mut FakeOrig) as usize,
            orig_vt: orig_vt.as_ptr() as usize,
            method: HttpMethod::Get,
            route: "/users/@me".to_string(),
            status: 200,
            buf: Vec::new(),
            done_orig: false,
            yielded_body: false,
        };
        let mut out = RawPollFrame {
            disc: u64::MAX,
            bytes: RawBytes {
                vtable: 0,
                ptr: std::ptr::null(),
                len: 0,
                data: 0,
            },
        };
        unsafe {
            pv_body_poll_frame(&mut out, &mut body, 0);
            assert_eq!(out.disc, 0);
            assert_eq!(
                std::slice::from_raw_parts(out.bytes.ptr, out.bytes.len),
                b"{\"ok\":true}"
            );
            let mut cloned = RawBytes {
                vtable: 0,
                ptr: std::ptr::null(),
                len: 0,
                data: 0,
            };
            pv_bytes_clone(&mut cloned, out.bytes.data, out.bytes.ptr, out.bytes.len);
            pv_bytes_drop(cloned.data, cloned.ptr, cloned.len);
            pv_bytes_drop(out.bytes.data, out.bytes.ptr, out.bytes.len);

            pv_body_poll_frame(&mut out, &mut body, 0);
            assert_eq!(out.disc, 2);
        }
    }
}
