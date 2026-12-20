//! Official Discord Phoenix download and installation.
//!
//! Fetches the official stable manifest, downloads the full `.distro`
//! package, verifies its SHA-256, verifies/unpacks the DMTBR001-prefixed
//! Brotli stream (a standard Brotli stream containing an uncompressed ustar
//! TAR), validates every file against `delta_manifest.json`, and installs it
//! atomically under `%LOCALAPPDATA%\Discord\phoenix-<version>\` using the
//! official layout.
//!
//! Notes on the package format (observed on 2.0.101989):
//! - The `.distro` file is a standard Brotli stream. Its leading metadata
//!   meta-block carries `DMTBR001`; standard Brotli decoders skip it.
//! - The decompressed stream is an uncompressed ustar TAR whose first member
//!   is `delta_manifest.json`, followed by `files/<relative path>` members.
//! - `delta_manifest.json` maps every payload path to `{ "New": { "Sha256" } }`
//!   for a full package.
//!
//! This module never reads or writes account/session/token data.

use crate::{discover_phoenix_under, PhoenixInstall};
use brotli_decompressor::Decompressor;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::ptr;
use std::time::{Duration, Instant};

pub const MANIFEST_URL: &str = "https://discord.com/api/updates/distributions/phoenix/manifests/latest?channel=stable&platform=win&arch=x64";
pub const USER_AGENT: &str = "PhoenixVencord/0.1";

const MAX_MANIFEST_BYTES: usize = 256 * 1024;
const MAX_DELTA_MANIFEST_BYTES: usize = 4 * 1024 * 1024;
const MAX_ARCHIVE_FILES: usize = 10_000;
const MAX_FILE_SIZE: u64 = 4 * 1024 * 1024 * 1024;
const MAX_TOTAL_SIZE: u64 = 8 * 1024 * 1024 * 1024;
const MAX_PACKAGE_BYTES: u64 = 4 * 1024 * 1024 * 1024;
const MAX_TRAILING_ZERO_BYTES: u64 = 16 * 1024 * 1024;
const MAX_TOML_BYTES: u64 = 64 * 1024;
const PROGRESS_STEP_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoenixPackage {
    pub version: String,
    pub version_parts: [u32; 3],
    pub sha256: String,
    pub url: String,
}

/// Parses the official manifest response and extracts the full package info.
/// The version is rebuilt from three integer members, so it is always a safe
/// path component.
pub fn parse_manifest(json: &[u8]) -> Result<PhoenixPackage, String> {
    let value: Value =
        serde_json::from_slice(json).map_err(|e| format!("invalid Phoenix manifest JSON: {e}"))?;
    let full = value
        .get("full")
        .and_then(Value::as_object)
        .ok_or("Phoenix manifest is missing the full package")?;
    let parts = full
        .get("host_version")
        .and_then(Value::as_array)
        .ok_or("Phoenix manifest full.host_version is missing")?;
    if parts.len() != 3 {
        return Err("Phoenix manifest full.host_version must have 3 components".into());
    }
    let mut version_parts = [0u32; 3];
    for (i, part) in parts.iter().enumerate() {
        let n = part
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or("Phoenix manifest host_version contains an invalid component")?;
        version_parts[i] = n;
    }
    let version = format!(
        "{}.{}.{}",
        version_parts[0], version_parts[1], version_parts[2]
    );
    let sha256 = full
        .get("package_sha256")
        .and_then(Value::as_str)
        .ok_or("Phoenix manifest full.package_sha256 is missing")?;
    let sha256 = normalize_sha256(sha256)?;
    let url = full
        .get("url")
        .and_then(Value::as_str)
        .ok_or("Phoenix manifest full.url is missing")?;
    let parsed = parse_url(url)?;
    if !parsed.https {
        return Err("Phoenix package URL must use HTTPS".into());
    }
    Ok(PhoenixPackage {
        version,
        version_parts,
        sha256,
        url: url.to_string(),
    })
}

fn normalize_sha256(value: &str) -> Result<String, String> {
    if value.len() != 64 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("SHA-256 value must be 64 hexadecimal characters".into());
    }
    Ok(value.to_ascii_lowercase())
}

// ---------------------------------------------------------------------------
// Minimal read-only WinHTTP client (no cookies, no global proxy changes)
// ---------------------------------------------------------------------------

type Handle = *mut c_void;

const WINHTTP_ACCESS_TYPE_DEFAULT_PROXY: u32 = 0;
#[cfg(test)]
const WINHTTP_ACCESS_TYPE_NO_PROXY: u32 = 1;
const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
const WINHTTP_OPTION_DISABLE_FEATURE: u32 = 63;
const WINHTTP_DISABLE_COOKIES: u32 = 1;
const WINHTTP_OPTION_REDIRECT_POLICY: u32 = 88;
const WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP: u32 = 1;
const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
const WINHTTP_QUERY_CUSTOM: u32 = 65535;
const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
const WINHTTP_ADDREQ_FLAG_ADD: u32 = 0x2000_0000;
const WINHTTP_ADDREQ_FLAG_REPLACE: u32 = 0x8000_0000;

#[link(name = "winhttp")]
extern "system" {
    fn WinHttpOpen(
        psz_agent_w: *const u16,
        dw_access_type: u32,
        psz_proxy_w: *const u16,
        psz_proxy_bypass_w: *const u16,
        dw_flags: u32,
    ) -> Handle;
    fn WinHttpConnect(
        h_session: Handle,
        psz_server_name: *const u16,
        n_server_port: u16,
        dw_reserved: u32,
    ) -> Handle;
    fn WinHttpOpenRequest(
        h_connect: Handle,
        psz_verb: *const u16,
        psz_object_name: *const u16,
        psz_version: *const u16,
        psz_referrer: *const u16,
        accept_types: *const *const u16,
        dw_flags: u32,
    ) -> Handle;
    fn WinHttpSetOption(
        h_internet: Handle,
        dw_option: u32,
        lp_buffer: *mut c_void,
        dw_buffer_length: u32,
    ) -> i32;
    fn WinHttpSetTimeouts(
        h_internet: Handle,
        resolve_timeout: i32,
        connect_timeout: i32,
        send_timeout: i32,
        receive_timeout: i32,
    ) -> i32;
    fn WinHttpAddRequestHeaders(
        h_request: Handle,
        lpsz_headers: *const u16,
        dw_headers_length: u32,
        dw_modifiers: u32,
    ) -> i32;
    fn WinHttpSendRequest(
        h_request: Handle,
        lpsz_headers: *const u16,
        dw_headers_length: u32,
        lp_optional: *const c_void,
        dw_optional_length: u32,
        dw_total_length: u32,
        dw_context: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(h_request: Handle, lp_reserved: *mut c_void) -> i32;
    fn WinHttpQueryHeaders(
        h_request: Handle,
        dw_info_level: u32,
        pwsz_name: *const u16,
        lp_buffer: *mut c_void,
        lpdw_buffer_length: *mut u32,
        lpdw_index: *mut u32,
    ) -> i32;
    fn WinHttpQueryDataAvailable(h_request: Handle, lpdw_number_of_bytes_available: *mut u32) -> i32;
    fn WinHttpReadData(
        h_request: Handle,
        lp_buffer: *mut c_void,
        dw_number_of_bytes_to_read: u32,
        lpdw_number_of_bytes_read: *mut u32,
    ) -> i32;
    fn WinHttpCloseHandle(h_internet: Handle) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLastError() -> u32;
}

fn last_error() -> u32 {
    unsafe { GetLastError() }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

struct WinHandle(Handle);

impl WinHandle {
    fn new(handle: Handle, what: &str) -> Result<Self, String> {
        if handle.is_null() {
            Err(format!("{what} failed (WinHTTP error {})", last_error()))
        } else {
            Ok(WinHandle(handle))
        }
    }

    fn raw(&self) -> Handle {
        self.0
    }
}

impl Drop for WinHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedUrl {
    https: bool,
    host: String,
    port: u16,
    path: String,
}

fn parse_url(url: &str) -> Result<ParsedUrl, String> {
    let (scheme, rest) = url
        .split_once("://")
        .ok_or_else(|| format!("URL is missing a scheme: {url}"))?;
    let https = match scheme.to_ascii_lowercase().as_str() {
        "https" => true,
        "http" => false,
        other => return Err(format!("unsupported URL scheme: {other}")),
    };
    if rest.is_empty() || rest.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("URL contains invalid characters".into());
    }
    let split = rest
        .find(|c| c == '/' || c == '?' || c == '#')
        .unwrap_or(rest.len());
    let authority = &rest[..split];
    let mut path = &rest[split..];
    if authority.is_empty() {
        return Err("URL is missing a host".into());
    }
    if authority.contains('@') {
        return Err("URL userinfo is not supported".into());
    }
    let default_port = if https { 443 } else { 80 };
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port_str)) if !authority.starts_with('[') => {
            if port_str.is_empty() || !port_str.bytes().all(|b| b.is_ascii_digit()) {
                return Err("URL contains an invalid port".into());
            }
            let port: u16 = port_str
                .parse()
                .map_err(|_| "URL port is out of range".to_string())?;
            if port == 0 {
                return Err("URL port must not be zero".into());
            }
            (host, port)
        }
        _ => (authority, default_port),
    };
    if host.is_empty()
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    {
        return Err("URL host contains unsupported characters".into());
    }
    let host = host.to_ascii_lowercase();
    if let Some(hash) = path.find('#') {
        path = &path[..hash];
    }
    let path = if path.is_empty() {
        "/".to_string()
    } else if path.starts_with('?') {
        format!("/{path}")
    } else {
        path.to_string()
    };
    if path.is_empty() || path.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("URL path contains invalid characters".into());
    }
    Ok(ParsedUrl {
        https,
        host,
        port,
        path,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ContentRange {
    start: u64,
    total: Option<u64>,
}

fn parse_content_range(value: &str) -> Option<ContentRange> {
    let rest = value.trim().strip_prefix("bytes ")?;
    let (range, total) = rest.split_once('/')?;
    let (start, _end) = range.trim().split_once('-')?;
    let start: u64 = start.trim().parse().ok()?;
    let total = match total.trim() {
        "*" => None,
        n => Some(n.parse().ok()?),
    };
    Some(ContentRange { start, total })
}

struct HttpResponse {
    // Declaration order matters: handles are closed request -> connect -> session.
    request: WinHandle,
    _connect: WinHandle,
    _session: WinHandle,
    status: u32,
    content_length: Option<u64>,
    content_range: Option<ContentRange>,
}

impl HttpResponse {
    fn read_chunks(&mut self, mut on_chunk: impl FnMut(&[u8]) -> Result<(), String>) -> Result<(), String> {
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let mut available = 0u32;
            if unsafe { WinHttpQueryDataAvailable(self.request.raw(), &mut available) } == 0 {
                return Err(format!(
                    "WinHttpQueryDataAvailable failed (WinHTTP error {})",
                    last_error()
                ));
            }
            if available == 0 {
                break;
            }
            let want = available.min(buf.len() as u32);
            let mut read = 0u32;
            if unsafe {
                WinHttpReadData(
                    self.request.raw(),
                    buf.as_mut_ptr() as *mut c_void,
                    want,
                    &mut read,
                )
            } == 0
            {
                return Err(format!(
                    "WinHttpReadData failed (WinHTTP error {})",
                    last_error()
                ));
            }
            if read == 0 {
                break;
            }
            on_chunk(&buf[..read as usize])?;
        }
        Ok(())
    }
}

fn query_status(request: &WinHandle) -> Result<u32, String> {
    let mut status = 0u32;
    let mut len = std::mem::size_of::<u32>() as u32;
    if unsafe {
        WinHttpQueryHeaders(
            request.raw(),
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            &mut status as *mut u32 as *mut c_void,
            &mut len,
            ptr::null_mut(),
        )
    } == 0
    {
        return Err(format!(
            "WinHttpQueryHeaders(status) failed (WinHTTP error {})",
            last_error()
        ));
    }
    Ok(status)
}

fn query_header(request: &WinHandle, name: &str) -> Option<String> {
    let wname = wide(name);
    let mut size = 0u32;
    let ok = unsafe {
        WinHttpQueryHeaders(
            request.raw(),
            WINHTTP_QUERY_CUSTOM,
            wname.as_ptr(),
            ptr::null_mut(),
            &mut size,
            ptr::null_mut(),
        )
    };
    if ok != 0 || size == 0 {
        return None;
    }
    let mut buf = vec![0u16; (size as usize / 2) + 2];
    let mut size2 = (buf.len() * 2) as u32;
    let ok = unsafe {
        WinHttpQueryHeaders(
            request.raw(),
            WINHTTP_QUERY_CUSTOM,
            wname.as_ptr(),
            buf.as_mut_ptr() as *mut c_void,
            &mut size2,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        return None;
    }
    let chars = (size2 as usize / 2).min(buf.len());
    while buf.last() == Some(&0) {
        buf.pop();
    }
    let _ = chars;
    Some(String::from_utf16_lossy(&buf).trim().to_string())
}

fn http_get_open(
    url: &str,
    extra_headers: Option<&str>,
    access_type: u32,
) -> Result<HttpResponse, String> {
    let parsed = parse_url(url)?;
    let agent = wide(USER_AGENT);
    let mut session_raw = unsafe {
        WinHttpOpen(
            agent.as_ptr(),
            access_type,
            ptr::null(),
            ptr::null(),
            0,
        )
    };
    if session_raw.is_null() && access_type == WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY {
        session_raw = unsafe {
            WinHttpOpen(
                agent.as_ptr(),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                ptr::null(),
                ptr::null(),
                0,
            )
        };
    }
    let session = WinHandle::new(session_raw, "WinHttpOpen")?;
    unsafe {
        let _ = WinHttpSetTimeouts(session.raw(), 30_000, 30_000, 60_000, 120_000);
        let mut feature = WINHTTP_DISABLE_COOKIES;
        let _ = WinHttpSetOption(
            session.raw(),
            WINHTTP_OPTION_DISABLE_FEATURE,
            &mut feature as *mut u32 as *mut c_void,
            std::mem::size_of::<u32>() as u32,
        );
    }
    let host = wide(&parsed.host);
    let connect = WinHandle::new(
        unsafe { WinHttpConnect(session.raw(), host.as_ptr(), parsed.port, 0) },
        "WinHttpConnect",
    )?;
    let verb = wide("GET");
    let object = wide(&parsed.path);
    let flags = if parsed.https { WINHTTP_FLAG_SECURE } else { 0 };
    let request = WinHandle::new(
        unsafe {
            WinHttpOpenRequest(
                connect.raw(),
                verb.as_ptr(),
                object.as_ptr(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                flags,
            )
        },
        "WinHttpOpenRequest",
    )?;
    unsafe {
        let mut policy = WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP;
        let _ = WinHttpSetOption(
            request.raw(),
            WINHTTP_OPTION_REDIRECT_POLICY,
            &mut policy as *mut u32 as *mut c_void,
            std::mem::size_of::<u32>() as u32,
        );
    }
    if let Some(headers) = extra_headers {
        let wheaders = wide(headers);
        let ok = unsafe {
            WinHttpAddRequestHeaders(
                request.raw(),
                wheaders.as_ptr(),
                u32::MAX,
                WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
            )
        };
        if ok == 0 {
            return Err(format!(
                "WinHttpAddRequestHeaders failed (WinHTTP error {})",
                last_error()
            ));
        }
    }
    if unsafe {
        WinHttpSendRequest(
            request.raw(),
            ptr::null(),
            0,
            ptr::null(),
            0,
            0,
            0,
        )
    } == 0
    {
        return Err(format!(
            "WinHttpSendRequest failed (WinHTTP error {})",
            last_error()
        ));
    }
    if unsafe { WinHttpReceiveResponse(request.raw(), ptr::null_mut()) } == 0 {
        return Err(format!(
            "WinHttpReceiveResponse failed (WinHTTP error {})",
            last_error()
        ));
    }
    let status = query_status(&request)?;
    let content_length = query_header(&request, "Content-Length")
        .and_then(|value| value.trim().parse::<u64>().ok());
    let content_range = query_header(&request, "Content-Range")
        .and_then(|value| parse_content_range(&value));
    Ok(HttpResponse {
        request,
        _connect: connect,
        _session: session,
        status,
        content_length,
        content_range,
    })
}

fn fetch_manifest_bytes() -> Result<Vec<u8>, String> {
    fetch_manifest_bytes_from(MANIFEST_URL, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY)
}

fn fetch_manifest_bytes_from(url: &str, access_type: u32) -> Result<Vec<u8>, String> {
    let mut response = http_get_open(url, None, access_type)?;
    if response.status != 200 {
        return Err(format!(
            "official Phoenix manifest request failed with HTTP status {}",
            response.status
        ));
    }
    let mut body = Vec::new();
    response.read_chunks(|chunk| {
        if body.len() + chunk.len() > MAX_MANIFEST_BYTES {
            return Err("official Phoenix manifest response is too large".into());
        }
        body.extend_from_slice(chunk);
        Ok(())
    })?;
    if body.is_empty() {
        return Err("official Phoenix manifest response was empty".into());
    }
    Ok(body)
}

// ---------------------------------------------------------------------------
// Download + verification
// ---------------------------------------------------------------------------

fn hex_digest(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0xf) as usize] as char);
    }
    out
}

fn verify_file_sha256(path: &Path, expected: &str) -> Result<(), String> {
    let mut file = File::open(path).map_err(|e| format!("open package for hashing: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1024 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("read package for hashing: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let actual = hex_digest(&hasher.finalize());
    if actual != expected {
        return Err(format!(
            "package SHA-256 mismatch: expected {expected}, got {actual}"
        ));
    }
    Ok(())
}

fn format_mib(bytes: u64) -> String {
    format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
}

fn download_to_part(
    pkg: &PhoenixPackage,
    part_path: &Path,
    access_type: u32,
    progress: &mut dyn FnMut(&str),
) -> Result<(), String> {
    let existing = fs::metadata(part_path).map(|m| m.len()).unwrap_or(0);
    let header = if existing > 0 {
        Some(format!("Range: bytes={existing}-"))
    } else {
        None
    };
    let mut response = http_get_open(&pkg.url, header.as_deref(), access_type)?;
    let offset = match response.status {
        200 => 0u64,
        206 => {
            let range = response
                .content_range
                .ok_or("package server returned HTTP 206 without a valid Content-Range")?;
            if range.start != existing {
                return Err(format!(
                    "package server resumed at unexpected offset {} (wanted {existing})",
                    range.start
                ));
            }
            existing
        }
        status => {
            return Err(format!(
                "package download failed with HTTP status {status} ({})",
                pkg.url
            ))
        }
    };
    let total = match response.status {
        206 => response
            .content_range
            .and_then(|r| r.total)
            .or_else(|| response.content_length.map(|len| offset + len)),
        _ => response.content_length,
    };
    if total.is_some_and(|t| t > MAX_PACKAGE_BYTES) {
        return Err(format!(
            "package download is too large ({})",
            format_mib(total.unwrap_or(0))
        ));
    }
    let mut file = if offset == 0 {
        File::create(part_path).map_err(|e| format!("create package download: {e}"))?
    } else {
        let len = fs::metadata(part_path)
            .map_err(|e| format!("stat partial package: {e}"))?
            .len();
        if len != offset {
            return Err("partial package changed during resume".into());
        }
        OpenOptions::new()
            .append(true)
            .open(part_path)
            .map_err(|e| format!("open partial package for resume: {e}"))?
    };
    if offset > 0 {
        progress(&format!(
            "Resuming Phoenix {} package at {} / {}",
            pkg.version,
            format_mib(offset),
            total
                .map(format_mib)
                .unwrap_or_else(|| "unknown size".to_string())
        ));
    } else {
        progress(&format!(
            "Downloading Phoenix {} package ({})...",
            pkg.version,
            total
                .map(format_mib)
                .unwrap_or_else(|| "unknown size".to_string())
        ));
    }
    let mut written = offset;
    let mut next_report = offset.saturating_add(PROGRESS_STEP_BYTES);
    let started = Instant::now();
    let read_result = response.read_chunks(|chunk| {
        file.write_all(chunk)
            .map_err(|e| format!("write package download: {e}"))?;
        written += chunk.len() as u64;
        if written > MAX_PACKAGE_BYTES {
            return Err("package download exceeded maximum allowed size".into());
        }
        if written >= next_report {
            let pct = total
                .filter(|t| *t > 0)
                .map(|t| format!(" ({:.0}%)", written as f64 * 100.0 / t as f64))
                .unwrap_or_default();
            let label = total
                .map(|t| format!("{} / {}", format_mib(written), format_mib(t)))
                .unwrap_or_else(|| format_mib(written));
            progress(&format!("Downloading Phoenix {} package: {label}{pct}", pkg.version));
            next_report = next_report.saturating_add(PROGRESS_STEP_BYTES);
        }
        Ok(())
    });
    read_result?;
    file.flush().map_err(|e| format!("flush package download: {e}"))?;
    drop(file);
    if let Some(total) = total {
        if written != total {
            return Err(format!(
                "package download incomplete: received {written} of {total} bytes"
            ));
        }
    }
    progress(&format!(
        "Downloaded {} in {:.1}s",
        format_mib(written),
        started.elapsed().as_secs_f64()
    ));
    Ok(())
}

fn download_verified_package(
    pkg: &PhoenixPackage,
    discord_root: &Path,
    access_type: u32,
    progress: &mut dyn FnMut(&str),
) -> Result<PathBuf, String> {
    let cache_dir = discord_root.join("download-app");
    fs::create_dir_all(&cache_dir).map_err(|e| format!("create download-app dir: {e}"))?;
    let final_path = cache_dir.join(&pkg.sha256);
    let part_path = cache_dir.join(format!("{}.part", pkg.sha256));
    if final_path.is_file() {
        progress("Found cached official Phoenix package; verifying SHA-256...");
        match verify_file_sha256(&final_path, &pkg.sha256) {
            Ok(()) => return Ok(final_path),
            Err(_) => {
                let _ = fs::remove_file(&final_path);
            }
        }
    }
    let mut last_error = String::new();
    let mut keep_partial = false;
    for attempt in 0..2 {
        if let Err(e) = download_to_part(pkg, &part_path, access_type, progress) {
            last_error = e;
            // Keep a usable partial download so the retry (and a later run)
            // can resume with Range. A stale/corrupt partial or a local write
            // failure is removed so the next attempt starts from zero.
            let resume_impossible = last_error.contains("HTTP status 416")
                || last_error.contains("unexpected offset")
                || last_error.contains("without a valid Content-Range")
                || last_error.contains("too large")
                || last_error.contains("maximum allowed size")
                || last_error.contains("write package")
                || last_error.contains("create package")
                || last_error.contains("open partial")
                || last_error.contains("partial package changed");
            keep_partial = !resume_impossible;
            if resume_impossible {
                let _ = fs::remove_file(&part_path);
            }
            if attempt == 0 {
                progress(&format!(
                    "Package download failed ({last_error}); retrying..."
                ));
                std::thread::sleep(Duration::from_millis(750));
                continue;
            }
            break;
        }
        progress("Verifying official package SHA-256...");
        if let Err(e) = verify_file_sha256(&part_path, &pkg.sha256) {
            let _ = fs::remove_file(&part_path);
            keep_partial = false;
            last_error = e;
            if attempt == 0 {
                progress(&format!(
                    "Package verification failed ({last_error}); retrying from scratch..."
                ));
                std::thread::sleep(Duration::from_millis(750));
                continue;
            }
            break;
        }
        if let Err(e) = fs::rename(&part_path, &final_path) {
            let _ = fs::remove_file(&part_path);
            keep_partial = false;
            last_error = format!("finalize package download: {e}");
            break;
        }
        return Ok(final_path);
    }
    if !keep_partial {
        let _ = fs::remove_file(&part_path);
    }
    Err(format!(
        "could not download official Phoenix package: {last_error}"
    ))
}

// ---------------------------------------------------------------------------
// TAR + delta_manifest validation and extraction
// ---------------------------------------------------------------------------

struct StagingDir {
    path: PathBuf,
    active: bool,
}

impl StagingDir {
    fn create(root: &Path, version: &str) -> Result<Self, String> {
        let pid = std::process::id();
        for n in 0..100u32 {
            let name = if n == 0 {
                format!(".pv-staging-{version}-{pid}")
            } else {
                format!(".pv-staging-{version}-{pid}-{n}")
            };
            let path = root.join(name);
            match fs::create_dir(&path) {
                Ok(()) => {
                    return Ok(StagingDir {
                        path,
                        active: true,
                    })
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("create staging directory: {e}")),
            }
        }
        Err("could not create a unique staging directory".into())
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn dispose(&mut self) {
        self.active = false;
    }
}

impl Drop for StagingDir {
    fn drop(&mut self) {
        if self.active {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

fn is_reserved_windows_name(part: &str) -> bool {
    let base = part.split('.').next().unwrap_or(part).to_ascii_uppercase();
    matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((base.starts_with("COM") || base.starts_with("LPT"))
            && base.len() == 4
            && base.as_bytes()[3].is_ascii_digit()
            && base.as_bytes()[3] != b'0')
}

/// Validates an archive-relative path (using `/` separators), rejecting
/// traversal, drive/ADS prefixes, backslashes, NUL/control characters and
/// Windows device names.
fn safe_relative_path(name: &str) -> Result<PathBuf, String> {
    if name.is_empty() {
        return Err("empty path".into());
    }
    if name.contains('\\') || name.contains('\0') || name.contains(':') {
        return Err("path contains a forbidden character".into());
    }
    let mut out = PathBuf::new();
    for part in name.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return Err("path contains an empty or dot component".into());
        }
        if part.ends_with('.') || part.ends_with(' ') {
            return Err("path component ends with a dot or space".into());
        }
        if part
            .chars()
            .any(|c| c.is_control() || matches!(c, '<' | '>' | '"' | '|' | '?' | '*'))
        {
            return Err("path contains characters invalid on Windows".into());
        }
        if is_reserved_windows_name(part) {
            return Err("path contains a reserved Windows device name".into());
        }
        out.push(part);
    }
    if out.as_os_str().is_empty()
        || !out.components().all(|c| matches!(c, Component::Normal(_)))
    {
        return Err("path is not a normalized relative path".into());
    }
    Ok(out)
}

struct DeltaEntry {
    /// Original manifest path (exact case must match the archive member).
    path: String,
    sha256: String,
}

struct DeltaManifest {
    /// Lowercase relative path -> expected entry.
    files: HashMap<String, DeltaEntry>,
}

fn parse_delta_manifest(bytes: &[u8]) -> Result<DeltaManifest, String> {
    let value: Value =
        serde_json::from_slice(bytes).map_err(|e| format!("invalid delta_manifest.json: {e}"))?;
    let obj = value
        .as_object()
        .ok_or("delta_manifest.json must be a JSON object")?;
    let version = obj
        .get("manifest_version")
        .and_then(Value::as_u64)
        .ok_or("delta_manifest.json is missing manifest_version")?;
    if version != 1 {
        return Err(format!(
            "unsupported delta_manifest.json version {version} (expected 1)"
        ));
    }
    let files = obj
        .get("files")
        .and_then(Value::as_object)
        .ok_or("delta_manifest.json is missing files")?;
    if files.is_empty() {
        return Err("delta_manifest.json contains no files".into());
    }
    if files.len() > MAX_ARCHIVE_FILES {
        return Err("delta_manifest.json lists too many files".into());
    }
    let mut out = HashMap::with_capacity(files.len());
    for (path, entry) in files {
        safe_relative_path(path)
            .map_err(|e| format!("unsafe path in delta_manifest.json {path:?}: {e}"))?;
        let entry_obj = entry
            .as_object()
            .ok_or_else(|| format!("delta_manifest.json entry for {path} is not an object"))?;
        if entry_obj.len() != 1 {
            return Err(format!(
                "delta_manifest.json entry for {path} has unsupported operations"
            ));
        }
        let new_entry = entry_obj
            .get("New")
            .and_then(Value::as_object)
            .ok_or_else(|| {
                format!("full-package entry for {path} is not a New file operation")
            })?;
        let sha = new_entry
            .get("Sha256")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("delta_manifest.json entry for {path} is missing Sha256"))?;
        let sha = normalize_sha256(sha)
            .map_err(|e| format!("delta_manifest.json entry for {path}: {e}"))?;
        let key = path.to_ascii_lowercase();
        if out
            .insert(
                key,
                DeltaEntry {
                    path: path.clone(),
                    sha256: sha,
                },
            )
            .is_some()
        {
            return Err(format!(
                "delta_manifest.json contains duplicate path (case-insensitive): {path}"
            ));
        }
    }
    for required in ["Discord.exe", "discord-packaging.json"] {
        if !files.contains_key(required) {
            return Err(format!(
                "delta_manifest.json does not list required file {required}"
            ));
        }
    }
    Ok(DeltaManifest { files: out })
}

fn parse_tar_octal(field: &[u8], what: &str) -> Result<u64, String> {
    if field.first().is_some_and(|b| b & 0x80 != 0) {
        return Err(format!("unsupported base-256 TAR {what} field"));
    }
    let text = std::str::from_utf8(field)
        .map_err(|_| format!("TAR {what} field is not ASCII"))?;
    let trimmed = text.trim_matches(|c| c == '\0' || c == ' ');
    if trimmed.is_empty() {
        return Ok(0);
    }
    if !trimmed.bytes().all(|b| (b'0'..=b'7').contains(&b)) {
        return Err(format!("TAR {what} field contains non-octal digits"));
    }
    u64::from_str_radix(trimmed, 8).map_err(|_| format!("TAR {what} field overflows"))
}

fn tar_field_str(field: &[u8], what: &str) -> Result<String, String> {
    let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    let text = std::str::from_utf8(&field[..end])
        .map_err(|_| format!("TAR {what} is not valid UTF-8"))?;
    Ok(text.to_string())
}

fn verify_tar_checksum(header: &[u8; 512]) -> Result<(), String> {
    let expected = parse_tar_octal(&header[148..156], "checksum")?;
    let mut sum = 0u64;
    for (i, &b) in header.iter().enumerate() {
        if (148..156).contains(&i) {
            sum += b' ' as u64;
        } else {
            sum += b as u64;
        }
    }
    if sum != expected {
        return Err(format!(
            "TAR header checksum mismatch (expected {expected}, computed {sum})"
        ));
    }
    Ok(())
}

fn read_exact_tar<R: Read>(reader: &mut R, buf: &mut [u8], what: &str) -> Result<(), String> {
    reader
        .read_exact(buf)
        .map_err(|e| match e.kind() {
            io::ErrorKind::UnexpectedEof => format!("truncated Phoenix package while reading {what}"),
            _ => format!("read decompressed Phoenix package ({what}): {e}"),
        })
}

fn skip_tar_padding<R: Read>(reader: &mut R, size: u64, what: &str) -> Result<(), String> {
    let pad = (512 - (size % 512)) % 512;
    if pad == 0 {
        return Ok(());
    }
    let mut buf = [0u8; 512];
    read_exact_tar(reader, &mut buf[..pad as usize], what)
}

fn extract_package(
    package_path: &Path,
    staging: &Path,
    progress: &mut dyn FnMut(&str),
) -> Result<(), String> {
    let file = File::open(package_path).map_err(|e| format!("open Phoenix package: {e}"))?;
    let decoder = Decompressor::new(BufReader::new(file), 64 * 1024);
    let mut reader = BufReader::new(decoder);
    let mut manifest: Option<DeltaManifest> = None;
    let mut extracted: HashSet<String> = HashSet::new();
    let mut total_bytes = 0u64;
    let mut file_count = 0usize;
    let mut saw_entry = false;
    loop {
        let mut header = [0u8; 512];
        read_exact_tar(&mut reader, &mut header, "TAR header")?;
        if header.iter().all(|&b| b == 0) {
            let mut trailing = 0u64;
            let mut buf = [0u8; 8192];
            loop {
                let n = reader
                    .read(&mut buf)
                    .map_err(|e| format!("read decompressed Phoenix package (trailer): {e}"))?;
                if n == 0 {
                    break;
                }
                if buf[..n].iter().any(|&b| b != 0) {
                    return Err("TAR archive contains non-zero data after end-of-archive".into());
                }
                trailing += n as u64;
                if trailing > MAX_TRAILING_ZERO_BYTES {
                    return Err("TAR archive has excessive trailing zero padding".into());
                }
            }
            if trailing < 512 {
                return Err("TAR archive is missing its second end-of-archive block".into());
            }
            break;
        }
        verify_tar_checksum(&header)?;
        if &header[257..262] != b"ustar" {
            return Err("unsupported TAR header: not a ustar archive".into());
        }
        let typeflag = header[156];
        let is_dir = typeflag == b'5';
        let is_file = typeflag == b'0' || typeflag == 0;
        if !is_dir && !is_file {
            return Err(format!(
                "unsupported TAR entry type byte 0x{typeflag:02x} (only regular files and directories are accepted)"
            ));
        }
        let name = tar_field_str(&header[0..100], "name")?;
        let prefix = tar_field_str(&header[345..500], "prefix")?;
        let full_name = if prefix.is_empty() {
            name
        } else if name.is_empty() {
            return Err("TAR entry has a prefix but no name".into());
        } else {
            format!("{prefix}/{name}")
        };
        let size = parse_tar_octal(&header[124..136], "size")?;
        if size > MAX_FILE_SIZE {
            return Err(format!("TAR entry {full_name} exceeds maximum file size"));
        }
        total_bytes = total_bytes
            .checked_add(size)
            .ok_or("TAR archive total size overflows")?;
        if total_bytes > MAX_TOTAL_SIZE {
            return Err("TAR archive exceeds maximum extracted size".into());
        }
        if full_name == "delta_manifest.json" {
            if !is_file {
                return Err("delta_manifest.json must be a regular file".into());
            }
            if manifest.is_some() {
                return Err("duplicate delta_manifest.json in package".into());
            }
            if saw_entry {
                return Err("delta_manifest.json must appear before package files".into());
            }
            if size > MAX_DELTA_MANIFEST_BYTES as u64 {
                return Err("delta_manifest.json exceeds size limit".into());
            }
            let mut data = vec![0u8; size as usize];
            read_exact_tar(&mut reader, &mut data, "delta_manifest.json")?;
            skip_tar_padding(&mut reader, size, "delta_manifest.json padding")?;
            manifest = Some(parse_delta_manifest(&data)?);
            saw_entry = true;
            continue;
        }
        saw_entry = true;
        let Some(raw_rel) = full_name.strip_prefix("files/") else {
            return Err(format!("unexpected TAR member: {full_name}"));
        };
        let manifest_ref = manifest
            .as_ref()
            .ok_or("TAR package file appeared before delta_manifest.json")?;
        if is_dir {
            if size != 0 {
                return Err(format!("directory TAR entry {full_name} has non-zero size"));
            }
            let dir_rel = raw_rel.strip_suffix('/').unwrap_or(raw_rel);
            if dir_rel.is_empty() {
                return Err(format!("invalid directory TAR entry: {full_name}"));
            }
            safe_relative_path(dir_rel)
                .map_err(|e| format!("unsafe archive path {full_name:?}: {e}"))?;
            // Explicit directory entries are harmless as long as the path is
            // safe and validated above; payload files are still allowlisted.
            continue;
        }
        let rel = safe_relative_path(raw_rel)
            .map_err(|e| format!("unsafe archive path {full_name:?}: {e}"))?;
        let key = raw_rel.to_ascii_lowercase();
        let entry = manifest_ref.files.get(&key).ok_or_else(|| {
            format!("archive file is not listed in delta_manifest.json: {raw_rel}")
        })?;
        if raw_rel != entry.path {
            return Err(format!(
                "archive path {raw_rel:?} does not match delta_manifest.json path {:?}",
                entry.path
            ));
        }
        let expected = &entry.sha256;
        file_count += 1;
        if file_count > MAX_ARCHIVE_FILES {
            return Err("TAR archive contains too many files".into());
        }
        if !extracted.insert(key) {
            return Err(format!("duplicate archive file: {raw_rel}"));
        }
        let dest = staging.join(&rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create directory for {raw_rel}: {e}"))?;
        }
        let mut out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&dest)
            .map_err(|e| format!("create extracted file {raw_rel}: {e}"))?;
        let mut hasher = Sha256::new();
        let mut remaining = size;
        let mut buf = vec![0u8; 64 * 1024];
        while remaining > 0 {
            let want = remaining.min(buf.len() as u64) as usize;
            read_exact_tar(&mut reader, &mut buf[..want], raw_rel)?;
            hasher.update(&buf[..want]);
            out.write_all(&buf[..want])
                .map_err(|e| format!("write extracted file {raw_rel}: {e}"))?;
            remaining -= want as u64;
        }
        out.flush()
            .map_err(|e| format!("flush extracted file {raw_rel}: {e}"))?;
        drop(out);
        skip_tar_padding(&mut reader, size, raw_rel)?;
        let actual = hex_digest(&hasher.finalize());
        if actual != *expected {
            return Err(format!(
                "SHA-256 mismatch for {raw_rel}: expected {expected}, got {actual}"
            ));
        }
        if file_count % 4 == 0 || file_count == manifest_ref.files.len() {
            progress(&format!(
                "Verified and unpacked {}/{} Phoenix files...",
                file_count,
                manifest_ref.files.len()
            ));
        }
    }
    let manifest = manifest.ok_or("package is missing delta_manifest.json")?;
    if extracted.len() != manifest.files.len() {
        let missing: Vec<&String> = manifest
            .files
            .keys()
            .filter(|k| !extracted.contains(*k))
            .take(5)
            .collect();
        return Err(format!(
            "package is missing {} file(s) listed in delta_manifest.json (for example: {})",
            manifest.files.len() - extracted.len(),
            missing
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    Ok(())
}

fn validate_install_tree(root: &Path) -> Result<(), String> {
    let exe = root.join("Discord.exe");
    let metadata = fs::metadata(&exe)
        .map_err(|e| format!("installed package is missing Discord.exe: {e}"))?;
    if !metadata.is_file() || metadata.len() < 2 {
        return Err("installed package has an invalid Discord.exe".into());
    }
    let mut exe_file = File::open(&exe).map_err(|e| format!("open installed Discord.exe: {e}"))?;
    let mut magic = [0u8; 2];
    exe_file
        .read_exact(&mut magic)
        .map_err(|e| format!("read installed Discord.exe: {e}"))?;
    if &magic != b"MZ" {
        return Err("installed Discord.exe is not a PE executable (missing MZ header)".into());
    }
    let packaging_path = root.join("discord-packaging.json");
    let bytes = fs::read(&packaging_path)
        .map_err(|e| format!("installed package is missing discord-packaging.json: {e}"))?;
    let value: Value = serde_json::from_slice(&bytes)
        .map_err(|e| format!("invalid discord-packaging.json: {e}"))?;
    let obj = value
        .as_object()
        .ok_or("discord-packaging.json must be a JSON object")?;
    if obj.get("runtime_executable").and_then(Value::as_str) != Some("Discord.exe") {
        return Err("discord-packaging.json runtime_executable is not Discord.exe".into());
    }
    if obj.get("platform").and_then(Value::as_str) != Some("win") {
        return Err("discord-packaging.json platform is not win".into());
    }
    if obj.get("channel").and_then(Value::as_str) != Some("stable") {
        return Err("discord-packaging.json channel is not stable".into());
    }
    if obj.get("version").and_then(Value::as_u64) != Some(2) {
        return Err("discord-packaging.json version is not 2".into());
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Official layout helpers
// ---------------------------------------------------------------------------

fn is_toml_key_line(line: &str, key: &str) -> bool {
    let trimmed = line.trim_start();
    if trimmed.starts_with('#') || !trimmed.starts_with(key) {
        return false;
    }
    let rest = &trimmed[key.len()..];
    match rest.chars().next() {
        Some('=') => true,
        Some(c) if c.is_whitespace() => rest.trim_start().starts_with('='),
        _ => false,
    }
}

/// Ensures `install-state/phoenix.toml` records `next = "<version>"`, mirroring
/// the official install-state layout. Preserves other lines, keeps a
/// `.pv-backup` copy before changing an existing file, and is idempotent.
pub fn ensure_install_state_next(discord_root: &Path, version: &str) -> Result<bool, String> {
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() != 3
        || parts
            .iter()
            .any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) || p.parse::<u32>().is_err())
    {
        return Err("invalid Phoenix version for install-state".into());
    }
    let state_dir = discord_root.join("install-state");
    fs::create_dir_all(&state_dir).map_err(|e| format!("create install-state dir: {e}"))?;
    let settings = state_dir.join("phoenix.toml");
    let existed = settings.is_file();
    let original = if existed {
        if fs::metadata(&settings).map(|m| m.len()).unwrap_or(0) > MAX_TOML_BYTES {
            return Err("install-state/phoenix.toml exceeds size limit".into());
        }
        fs::read_to_string(&settings)
            .map_err(|e| format!("read install-state/phoenix.toml: {e}"))?
    } else {
        String::new()
    };
    let newline = if original.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = original.lines().map(|s| s.to_string()).collect();
    let matches: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| is_toml_key_line(line, "next").then_some(i))
        .collect();
    if matches.len() > 1 {
        return Err("multiple next entries in install-state/phoenix.toml".into());
    }
    let wanted = format!("next = \"{version}\"");
    if let Some(&index) = matches.first() {
        if lines[index].trim() == wanted {
            return Ok(false);
        }
        lines[index] = wanted;
    } else {
        lines.push(wanted);
    }
    let mut updated = lines.join(newline);
    if original.is_empty() || original.ends_with('\n') {
        updated.push_str(newline);
    }
    if existed {
        fs::write(state_dir.join("phoenix.toml.pv-backup"), &original)
            .map_err(|e| format!("write install-state backup: {e}"))?;
    }
    fs::write(&settings, updated).map_err(|e| format!("write install-state/phoenix.toml: {e}"))?;
    Ok(true)
}

/// Returns the existing official Phoenix install under `discord_root` if one
/// exists (never re-downloads); otherwise downloads and installs the latest
/// official stable Phoenix package. The bool is `true` when a download was
/// Checks the official stable Phoenix manifest and installs the latest version
/// if no install exists or if the remote version is newer than the newest local
/// install under `discord_root`.
///
/// Returns `(install, true)` when a new version was downloaded and installed, or
/// `(existing, false)` when already up to date.
pub fn ensure_latest_phoenix(
    discord_root: &Path,
    progress: &mut dyn FnMut(&str),
) -> Result<(PhoenixInstall, bool), String> {
    let existing = discover_phoenix_under(discord_root).into_iter().rev().next();
    progress("Checking for latest official Discord Phoenix...");
    let manifest_bytes = match fetch_manifest_bytes() {
        Ok(b) => b,
        Err(e) => {
            if let Some(inst) = existing {
                progress(&format!(
                    "Could not check for Phoenix updates ({e}); keeping installed {}",
                    inst.version
                ));
                return Ok((inst, false));
            }
            return Err(e);
        }
    };
    let pkg = match parse_manifest(&manifest_bytes) {
        Ok(p) => p,
        Err(e) => {
            if let Some(inst) = existing {
                progress(&format!(
                    "Could not parse Phoenix update manifest ({e}); keeping installed {}",
                    inst.version
                ));
                return Ok((inst, false));
            }
            return Err(e);
        }
    };
    if let Some(inst) = existing {
        if crate::compare_versions(&pkg.version, &inst.version) != std::cmp::Ordering::Greater {
            progress(&format!(
                "Official Phoenix is already up to date ({}).",
                inst.version
            ));
            return Ok((inst, false));
        }
        progress(&format!(
            "Newer official Phoenix available: {} -> {}; downloading...",
            inst.version, pkg.version
        ));
    } else {
        progress(&format!(
            "No Phoenix install found; downloading official Phoenix {}...",
            pkg.version
        ));
    }
    let install = install_package(
        &pkg,
        discord_root,
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        progress,
    )?;
    Ok((install, true))
}

/// Checks if a remote `pkg` is newer than the newest installed Phoenix under
/// `discord_root`.
#[cfg(test)]
fn is_remote_newer(discord_root: &Path, pkg: &PhoenixPackage) -> bool {
    match discover_phoenix_under(discord_root).into_iter().rev().next() {
        Some(inst) => crate::compare_versions(&pkg.version, &inst.version) == std::cmp::Ordering::Greater,
        None => true,
    }
}

/// Returns an existing Phoenix install under `discord_root` without contacting
/// the network, or downloads the latest official stable Phoenix if none exists.
pub fn ensure_or_download_phoenix(
    discord_root: &Path,
    progress: &mut dyn FnMut(&str),
) -> Result<(PhoenixInstall, bool), String> {
    if let Some(existing) = discover_phoenix_under(discord_root).into_iter().rev().next() {
        return Ok((existing, false));
    }
    let install = download_and_install_latest(discord_root, progress)?;
    Ok((install, true))
}

/// Downloads and installs the latest official stable Phoenix build into
/// `<discord_root>/phoenix-<version>/` without modifying account data.
pub fn download_and_install_latest(
    discord_root: &Path,
    progress: &mut dyn FnMut(&str),
) -> Result<PhoenixInstall, String> {
    progress("Fetching official Discord Phoenix manifest...");
    let manifest_bytes = fetch_manifest_bytes()?;
    let pkg = parse_manifest(&manifest_bytes)?;
    progress(&format!(
        "Official Phoenix latest stable version: {}",
        pkg.version
    ));
    install_package(
        &pkg,
        discord_root,
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        progress,
    )
}

fn install_package(
    pkg: &PhoenixPackage,
    discord_root: &Path,
    access_type: u32,
    progress: &mut dyn FnMut(&str),
) -> Result<PhoenixInstall, String> {
    let target = discord_root.join(format!("phoenix-{}", pkg.version));
    let exe = target.join("Discord.exe");
    if exe.is_file() {
        return Ok(PhoenixInstall {
            channel: "phoenix".into(),
            version: pkg.version.clone(),
            root: target,
            exe,
        });
    }
    if target.exists() {
        return Err(format!(
            "Phoenix target directory exists but is incomplete (missing Discord.exe): {}",
            target.display()
        ));
    }
    fs::create_dir_all(discord_root).map_err(|e| format!("create Discord directory: {e}"))?;
    let package_path = download_verified_package(pkg, discord_root, access_type, progress)?;
    progress(&format!("Verified package SHA-256: {}", pkg.sha256));
    let mut staging = StagingDir::create(discord_root, &pkg.version)?;
    progress("Unpacking and verifying official Phoenix package...");
    let extract_result = extract_package(&package_path, staging.path(), progress)
        .and_then(|()| validate_install_tree(staging.path()));
    extract_result?;
    if target.exists() {
        return Err(format!(
            "Phoenix target appeared during installation: {}",
            target.display()
        ));
    }
    fs::rename(staging.path(), &target).map_err(|e| {
        format!(
            "move staged Phoenix install into {}: {e}",
            target.display()
        )
    })?;
    staging.dispose();
    match ensure_install_state_next(discord_root, &pkg.version) {
        Ok(_) => {}
        Err(e) => progress(&format!(
            "Warning: installed Phoenix but could not update install-state/phoenix.toml: {e}"
        )),
    }
    progress(&format!(
        "Installed official Phoenix {} to {}",
        pkg.version,
        target.display()
    ));
    Ok(PhoenixInstall {
        channel: "phoenix".into(),
        version: pkg.version.clone(),
        root: target.clone(),
        exe: target.join("Discord.exe"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufRead;
    use std::net::TcpListener;
    use std::thread;

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name)
    }

    fn temp_test_dir(name: &str) -> PathBuf {
        let path = std::env::temp_dir()
            .join("pv_launcher_downloader_tests")
            .join(format!("{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn sha256_hex(bytes: &[u8]) -> String {
        hex_digest(&Sha256::digest(bytes))
    }

    fn test_package(version: &str, url: String, sha256: String) -> PhoenixPackage {
        let mut parts = [0u32; 3];
        for (i, part) in version.split('.').enumerate() {
            parts[i] = part.parse().unwrap();
        }
        PhoenixPackage {
            version: version.to_string(),
            version_parts: parts,
            sha256,
            url,
        }
    }

    #[derive(Debug)]
    struct TestResponse {
        status: u16,
        body: Vec<u8>,
        headers: Vec<(String, String)>,
    }

    impl TestResponse {
        fn new(status: u16, body: Vec<u8>) -> Self {
            Self {
                status,
                body,
                headers: Vec::new(),
            }
        }

        fn header(mut self, key: &str, value: impl Into<String>) -> Self {
            self.headers.push((key.to_string(), value.into()));
            self
        }
    }

    struct TestServer {
        addr: std::net::SocketAddr,
        handle: Option<thread::JoinHandle<Vec<(String, HashMap<String, String>)>>>,
    }

    impl TestServer {
        fn start<F>(expected_requests: usize, handler: F) -> Self
        where
            F: Fn(usize, &str, &HashMap<String, String>) -> TestResponse + Send + Sync + 'static,
        {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            listener.set_nonblocking(true).unwrap();
            let handle = thread::spawn(move || {
                let mut seen = Vec::new();
                let deadline = Instant::now() + Duration::from_secs(20);
                for index in 0..expected_requests {
                    let (mut stream, _) = loop {
                        match listener.accept() {
                            Ok(conn) => break conn,
                            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                                if Instant::now() > deadline {
                                    return seen;
                                }
                                thread::sleep(Duration::from_millis(5));
                            }
                            Err(e) => panic!("test server accept failed: {e}"),
                        }
                    };
                    stream.set_nonblocking(false).unwrap();
                    stream
                        .set_read_timeout(Some(Duration::from_secs(15)))
                        .unwrap();
                    let mut reader = BufReader::new(stream.try_clone().unwrap());
                    let mut request_line = String::new();
                    reader.read_line(&mut request_line).unwrap();
                    let path = request_line
                        .split_whitespace()
                        .nth(1)
                        .unwrap_or("/")
                        .to_string();
                    let mut headers = HashMap::new();
                    loop {
                        let mut line = String::new();
                        if reader.read_line(&mut line).unwrap() == 0 {
                            break;
                        }
                        let trimmed = line.trim_end_matches(['\r', '\n']);
                        if trimmed.is_empty() {
                            break;
                        }
                        if let Some((key, value)) = trimmed.split_once(':') {
                            headers
                                .insert(key.trim().to_ascii_lowercase(), value.trim().to_string());
                        }
                    }
                    let response = handler(index, &path, &headers);
                    let mut raw = format!("HTTP/1.1 {} Test\r\n", response.status).into_bytes();
                    for (key, value) in &response.headers {
                        raw.extend_from_slice(format!("{key}: {value}\r\n").as_bytes());
                    }
                    raw.extend_from_slice(
                        format!("Content-Length: {}\r\nConnection: close\r\n\r\n", response.body.len())
                            .as_bytes(),
                    );
                    raw.extend_from_slice(&response.body);
                    std::io::Write::write_all(&mut stream, &raw).unwrap();
                    std::io::Write::flush(&mut stream).unwrap();
                    seen.push((path, headers));
                }
                seen
            });
            Self {
                addr,
                handle: Some(handle),
            }
        }

        fn url(&self, path: &str) -> String {
            format!("http://{}{}", self.addr, path)
        }

        fn finish(mut self) -> Vec<(String, HashMap<String, String>)> {
            self.handle.take().unwrap().join().unwrap()
        }
    }

    impl Drop for TestServer {
        fn drop(&mut self) {
            // The worker is joined explicitly in tests; if a test panics before
            // joining, avoid blocking on a detached thread.
        }
    }

    #[test]
    fn extracts_valid_brotli_and_dmtbr_fixtures() {
        for (name, label) in [
            ("valid_brotli.distro", "brotli"),
            ("valid_dmtbr.distro", "dmtbr"),
        ] {
            let tmp = temp_test_dir(&format!("valid_{label}"));
            let staging = tmp.join("staging");
            fs::create_dir_all(&staging).unwrap();
            let mut progress = Vec::new();
            extract_package(&fixture(name), &staging, &mut |msg| {
                progress.push(msg.to_string());
            })
            .unwrap();
            validate_install_tree(&staging).unwrap();
            assert_eq!(
                fs::read(staging.join("Discord.exe")).unwrap(),
                b"MZ\x90\x00 synthetic phoenix payload\n"
            );
            assert_eq!(
                fs::read(staging.join("modules/demo/readme.txt")).unwrap(),
                b"hello from synthetic Phoenix package\n"
            );
            assert!(staging.join("discord-packaging.json").is_file());
            assert!(!progress.is_empty());
            let _ = fs::remove_dir_all(&tmp);
        }
    }

    #[test]
    fn rejects_malicious_corrupt_or_incomplete_packages() {
        let cases = [
            ("tampered_hash.distro", "SHA-256 mismatch"),
            ("traversal.distro", "unsafe archive path"),
            ("symlink.distro", "unsupported TAR entry type"),
            ("unlisted.distro", "not listed in delta_manifest.json"),
            ("missing.distro", "missing 1 file"),
            ("bad_checksum.distro", "checksum mismatch"),
            ("missing_tar_end.distro", "truncated"),
        ];
        for (name, expected) in cases {
            let tmp = temp_test_dir(&format!("invalid_{}", name.trim_end_matches(".distro")));
            let staging = tmp.join("staging");
            fs::create_dir_all(&staging).unwrap();
            let err = extract_package(&fixture(name), &staging, &mut |_| {})
                .expect_err(&format!("{name} should fail"));
            assert!(
                err.contains(expected),
                "{name}: expected error containing {expected:?}, got {err:?}"
            );
            assert!(
                !staging.join("evil.txt").exists(),
                "{name} must not write outside the archive root"
            );
            let _ = fs::remove_dir_all(&tmp);
        }
    }

    #[test]
    fn validates_installed_tree_metadata() {
        let tmp = temp_test_dir("validate_tree");
        fs::write(tmp.join("Discord.exe"), b"MZ payload").unwrap();
        let write_packaging = |version: u64, platform: &str, channel: &str, runtime: &str| {
            let value = serde_json::json!({
                "runtime_executable": runtime,
                "platform": platform,
                "channel": channel,
                "version": version
            });
            fs::write(tmp.join("discord-packaging.json"), value.to_string()).unwrap();
        };
        write_packaging(2, "win", "stable", "Discord.exe");
        assert!(validate_install_tree(&tmp).is_ok());

        write_packaging(1, "win", "stable", "Discord.exe");
        assert!(validate_install_tree(&tmp).unwrap_err().contains("version is not 2"));

        write_packaging(2, "linux", "stable", "Discord.exe");
        assert!(validate_install_tree(&tmp).unwrap_err().contains("platform is not win"));

        write_packaging(2, "win", "beta", "Discord.exe");
        assert!(validate_install_tree(&tmp).unwrap_err().contains("channel is not stable"));

        write_packaging(2, "win", "stable", "other.exe");
        assert!(validate_install_tree(&tmp)
            .unwrap_err()
            .contains("runtime_executable is not Discord.exe"));

        write_packaging(2, "win", "stable", "Discord.exe");
        fs::write(tmp.join("Discord.exe"), b"NZ payload").unwrap();
        assert!(validate_install_tree(&tmp).unwrap_err().contains("missing MZ"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn fetches_manifest_from_local_server_through_redirect() {
        let manifest = br#"{"full":{"host_version":[2,0,101989],"package_sha256":"4872f0c8317f39320c6374387dd04417b77ea5ba38b9755d575bc2268393d9cb","url":"https://stable.dl2.discordapp.net/distro/phoenix/stable/win/x64/2.0.101989/full.distro"}}"#.to_vec();
        let expected_body = manifest.clone();
        let server = TestServer::start(2, move |index, path, _headers| match (index, path) {
            (0, "/api/manifest") => TestResponse::new(302, Vec::new())
                .header("Location", "/manifest.json"),
            (1, "/manifest.json") => TestResponse::new(200, expected_body.clone()),
            other => panic!("unexpected request {other:?}"),
        });
        let url = server.url("/api/manifest");
        let body = fetch_manifest_bytes_from(&url, WINHTTP_ACCESS_TYPE_NO_PROXY).unwrap();
        assert_eq!(body, manifest);
        let pkg = parse_manifest(&body).unwrap();
        assert_eq!(pkg.version, "2.0.101989");
        let seen = server.finish();
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[0].0, "/api/manifest");
        assert_eq!(seen[1].0, "/manifest.json");
    }

    #[test]
    fn resumes_partial_package_download_with_range() {
        let data = fs::read(fixture("valid_brotli.distro")).unwrap();
        let split = 100usize;
        let expected_range = format!("bytes={split}-");
        let body = data[split..].to_vec();
        let total = data.len();
        let total_range = format!("bytes {split}-{}/{}", total - 1, total);
        let server = TestServer::start(1, move |_index, path, headers| {
            assert_eq!(path, "/pkg.distro");
            assert_eq!(headers.get("range").map(String::as_str), Some(expected_range.as_str()));
            TestResponse::new(206, body.clone()).header("Content-Range", total_range.clone())
        });
        let tmp = temp_test_dir("resume");
        let pkg = test_package(
            "2.0.999998",
            server.url("/pkg.distro"),
            sha256_hex(&data),
        );
        let cache = tmp.join("download-app");
        fs::create_dir_all(&cache).unwrap();
        let part = cache.join(format!("{}.part", pkg.sha256));
        fs::write(&part, &data[..split]).unwrap();
        let mut progress = Vec::new();
        let finalized = download_verified_package(
            &pkg,
            &tmp,
            WINHTTP_ACCESS_TYPE_NO_PROXY,
            &mut |msg| progress.push(msg.to_string()),
        )
        .unwrap();
        assert_eq!(fs::read(&finalized).unwrap(), data);
        assert!(!part.exists());
        assert!(progress.iter().any(|m| m.contains("Resuming")));
        let seen = server.finish();
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0].0, "/pkg.distro");
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn retries_package_download_from_scratch_on_sha_mismatch() {
        let data = fs::read(fixture("valid_dmtbr.distro")).unwrap();
        let good = data.clone();
        let server = TestServer::start(2, move |index, path, headers| {
            assert_eq!(path, "/pkg.distro");
            if index == 0 {
                TestResponse::new(200, b"wrong package bytes".to_vec())
            } else {
                assert!(headers.get("range").is_none(), "retry after bad hash must start from zero");
                TestResponse::new(200, good.clone())
            }
        });
        let tmp = temp_test_dir("retry_hash");
        let pkg = test_package(
            "2.0.999997",
            server.url("/pkg.distro"),
            sha256_hex(&data),
        );
        let mut progress = Vec::new();
        let finalized = download_verified_package(
            &pkg,
            &tmp,
            WINHTTP_ACCESS_TYPE_NO_PROXY,
            &mut |msg| progress.push(msg.to_string()),
        )
        .unwrap();
        assert_eq!(fs::read(&finalized).unwrap(), data);
        assert!(progress
            .iter()
            .any(|m| m.contains("retrying from scratch")));
        let seen = server.finish();
        assert_eq!(seen.len(), 2);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn installs_synthetic_package_atomically_and_writes_install_state() {
        let data = fs::read(fixture("valid_dmtbr.distro")).unwrap();
        let body = data.clone();
        let server = TestServer::start(1, move |_index, path, _headers| {
            assert_eq!(path, "/full.distro");
            TestResponse::new(200, body.clone())
        });
        let tmp = temp_test_dir("install");
        let pkg = test_package(
            "2.0.999996",
            server.url("/full.distro"),
            sha256_hex(&data),
        );
        let mut progress = Vec::new();
        let installed = install_package(
            &pkg,
            &tmp,
            WINHTTP_ACCESS_TYPE_NO_PROXY,
            &mut |msg| progress.push(msg.to_string()),
        )
        .unwrap();
        assert_eq!(installed.version, "2.0.999996");
        assert_eq!(installed.root, tmp.join("phoenix-2.0.999996"));
        assert!(installed.exe.is_file());
        assert!(installed.root.join("discord-packaging.json").is_file());
        assert!(installed.root.join("modules/demo/readme.txt").is_file());
        assert!(tmp.join("download-app").join(&pkg.sha256).is_file());
        assert_eq!(
            fs::read_to_string(tmp.join("install-state/phoenix.toml")).unwrap(),
            "next = \"2.0.999996\"\n"
        );
        let staging_leftovers: Vec<_> = fs::read_dir(&tmp)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with(".pv-staging-"))
            .collect();
        assert!(staging_leftovers.is_empty());

        // Reusing the installed target must not trigger another download.
        let second = install_package(
            &pkg,
            &tmp,
            WINHTTP_ACCESS_TYPE_NO_PROXY,
            &mut |_| {},
        )
        .unwrap();
        assert_eq!(second.root, installed.root);
        let seen = server.finish();
        assert_eq!(seen.len(), 1);
        assert!(progress.iter().any(|m| m.contains("Installed official Phoenix")));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn ensure_or_download_reuses_existing_install_without_network() {
        let tmp = temp_test_dir("ensure_existing");
        let existing_root = tmp.join("phoenix-2.0.999995");
        fs::create_dir_all(&existing_root).unwrap();
        fs::write(existing_root.join("Discord.exe"), b"MZ").unwrap();
        let (install, downloaded) =
            ensure_or_download_phoenix(&tmp, &mut |msg| panic!("unexpected progress: {msg}"))
                .unwrap();
        assert!(!downloaded);
        assert_eq!(install.version, "2.0.999995");
        assert_eq!(install.exe, existing_root.join("Discord.exe"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn is_remote_newer_compares_numeric_versions() {
        let tmp = temp_test_dir("is_remote_newer");
        let old = tmp.join("phoenix-2.0.101652");
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("Discord.exe"), b"MZ").unwrap();

        let same = test_package("2.0.101652", "https://example.invalid/s".into(), "0".repeat(64));
        let newer = test_package("2.0.101989", "https://example.invalid/n".into(), "0".repeat(64));
        let older = test_package("2.0.99999", "https://example.invalid/o".into(), "0".repeat(64));
        assert!(!is_remote_newer(&tmp, &same));
        assert!(is_remote_newer(&tmp, &newer));
        assert!(!is_remote_newer(&tmp, &older));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    #[ignore = "requires network access to discord.com"]
    fn fetches_live_manifest_and_parses() {
        let bytes = fetch_manifest_bytes().unwrap();
        let pkg = parse_manifest(&bytes).unwrap();
        assert_eq!(pkg.version.split('.').count(), 3);
        assert_eq!(pkg.sha256.len(), 64);
        assert!(pkg.url.starts_with("https://"));
        assert!(pkg.version_parts[0] >= 2);
        eprintln!(
            "live manifest: version={} sha256={} url={}",
            pkg.version, pkg.sha256, pkg.url
        );
    }

    #[test]
    fn parses_official_manifest_and_validates_fields() {
        let manifest = br#"{
            "modules": {},
            "full": {
                "host_version": [2, 0, 101989],
                "package_sha256": "4872F0C8317F39320C6374387DD04417B77EA5BA38B9755D575BC2268393D9CB",
                "url": "https://stable.dl2.discordapp.net/distro/phoenix/stable/win/x64/2.0.101989/full.distro"
            },
            "deltas": [],
            "required_modules": []
        }"#;
        let pkg = parse_manifest(manifest).unwrap();
        assert_eq!(pkg.version, "2.0.101989");
        assert_eq!(pkg.version_parts, [2, 0, 101989]);
        assert_eq!(
            pkg.sha256,
            "4872f0c8317f39320c6374387dd04417b77ea5ba38b9755d575bc2268393d9cb"
        );
        assert!(pkg.url.ends_with("/2.0.101989/full.distro"));

        let mut value: Value = serde_json::from_slice(manifest).unwrap();
        value["full"]["url"] = Value::String("http://example.com/insecure".into());
        assert!(parse_manifest(value.to_string().as_bytes()).is_err());

        let mut value: Value = serde_json::from_slice(manifest).unwrap();
        value["full"]["package_sha256"] = Value::String("not-a-hash".into());
        assert!(parse_manifest(value.to_string().as_bytes()).is_err());

        let mut value: Value = serde_json::from_slice(manifest).unwrap();
        value["full"]["host_version"] = serde_json::json!([2, 0]);
        assert!(parse_manifest(value.to_string().as_bytes()).is_err());

        let mut value: Value = serde_json::from_slice(manifest).unwrap();
        value.as_object_mut().unwrap().remove("full");
        assert!(parse_manifest(value.to_string().as_bytes()).is_err());
    }

    #[test]
    fn parses_urls_and_content_ranges() {
        let url = parse_url(MANIFEST_URL).unwrap();
        assert!(url.https);
        assert_eq!(url.host, "discord.com");
        assert_eq!(url.port, 443);
        assert!(url.path.starts_with("/api/updates/distributions/phoenix/manifests/latest?"));
        let local = parse_url("http://127.0.0.1:8080/test.bin").unwrap();
        assert!(!local.https);
        assert_eq!(local.host, "127.0.0.1");
        assert_eq!(local.port, 8080);
        assert_eq!(local.path, "/test.bin");
        assert!(parse_url("ftp://example.com/x").is_err());
        assert!(parse_url("https://user@example.com/x").is_err());
        assert!(parse_url("https://example.com:99999/x").is_err());
        assert_eq!(
            parse_content_range("bytes 1048576-2097151/231400509"),
            Some(ContentRange {
                start: 1048576,
                total: Some(231400509)
            })
        );
        assert_eq!(
            parse_content_range("bytes 10-20/*"),
            Some(ContentRange {
                start: 10,
                total: None
            })
        );
        assert!(parse_content_range("garbage").is_none());
    }

    #[test]
    fn rejects_unsafe_relative_paths() {
        assert!(safe_relative_path("Discord.exe").is_ok());
        assert!(safe_relative_path("modules/discord_clips-0/discord_clips/msvcp140.dll").is_ok());
        assert!(safe_relative_path("Discord Helper (Crash Handler).exe").is_ok());
        for bad in [
            "",
            "../evil.txt",
            "a/../../evil.txt",
            "/absolute",
            "C:/windows/system32",
            "a\\b",
            "files/foo:bar",
            "a//b",
            "a/./b",
            "trailing/name.",
            "trailing/name ",
            "nul",
            "CON.txt",
            "a/bad|name",
        ] {
            assert!(
                safe_relative_path(bad).is_err(),
                "expected {bad:?} to be rejected"
            );
        }
    }

    #[test]
    fn parses_delta_manifest_and_rejects_unsupported_ops() {
        let good = br#"{
            "manifest_version": 1,
            "files": {
                "Discord.exe": {"New": {"Sha256": "12419bc30b7ed74ed5d02dbbf6da0a9ae6df7266c8d2153a9c93f461b2737085"}},
                "discord-packaging.json": {"New": {"Sha256": "ed761f2d5935996b903077878259252eee9a975a793e82ffdf21f90e185a7099"}}
            }
        }"#;
        let parsed = parse_delta_manifest(good).unwrap();
        assert_eq!(parsed.files.len(), 2);

        let old_format = br#"{
            "manifest_version": 1,
            "files": {
                "Discord.exe": {"Bsdiff": {"Sha256": "12419bc30b7ed74ed5d02dbbf6da0a9ae6df7266c8d2153a9c93f461b2737085"}},
                "discord-packaging.json": {"New": {"Sha256": "ed761f2d5935996b903077878259252eee9a975a793e82ffdf21f90e185a7099"}}
            }
        }"#;
        assert!(parse_delta_manifest(old_format).is_err());

        let missing = br#"{
            "manifest_version": 1,
            "files": {
                "Discord.exe": {"New": {"Sha256": "12419bc30b7ed74ed5d02dbbf6da0a9ae6df7266c8d2153a9c93f461b2737085"}}
            }
        }"#;
        assert!(parse_delta_manifest(missing).is_err());

        let traversal = br#"{
            "manifest_version": 1,
            "files": {
                "Discord.exe": {"New": {"Sha256": "12419bc30b7ed74ed5d02dbbf6da0a9ae6df7266c8d2153a9c93f461b2737085"}},
                "discord-packaging.json": {"New": {"Sha256": "ed761f2d5935996b903077878259252eee9a975a793e82ffdf21f90e185a7099"}},
                "../evil": {"New": {"Sha256": "ed761f2d5935996b903077878259252eee9a975a793e82ffdf21f90e185a7099"}}
            }
        }"#;
        assert!(parse_delta_manifest(traversal).is_err());
    }

    #[test]
    fn updates_install_state_next_idempotently_with_backup() {
        let tmp = std::env::temp_dir().join("pv_launcher_test_install_state");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        assert!(ensure_install_state_next(&tmp, "2.0.101989").unwrap());
        assert_eq!(
            fs::read_to_string(tmp.join("install-state/phoenix.toml")).unwrap(),
            "next = \"2.0.101989\"\n"
        );
        assert!(!ensure_install_state_next(&tmp, "2.0.101989").unwrap());
        assert!(ensure_install_state_next(&tmp, "2.0.101990").unwrap());
        assert_eq!(
            fs::read_to_string(tmp.join("install-state/phoenix.toml")).unwrap(),
            "next = \"2.0.101990\"\n"
        );
        assert!(tmp.join("install-state/phoenix.toml.pv-backup").is_file());
        for bad_version in ["", "../evil", "2.0", "2.0.1.2", "2..3", "2.0.x"] {
            assert!(
                ensure_install_state_next(&tmp, bad_version).is_err(),
                "expected {bad_version:?} to be rejected"
            );
        }
        let _ = fs::remove_dir_all(&tmp);
    }
}
