//! SHA-256 hashing, shim marker detection, and atomic file helpers.

use crate::{MAX_MARKER_SCAN, SHIM_MARKER};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

pub(crate) fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex(&hasher.finalize())
}

pub fn sha256_file(path: &Path) -> Result<(String, u64), String> {
    let mut file = fs::File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((hex(&hasher.finalize()), total))
}

pub fn is_shim_file(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() || meta.len() > MAX_MARKER_SCAN {
        return false;
    }
    match fs::read(path) {
        Ok(bytes) => contains_marker(&bytes),
        Err(_) => false,
    }
}

pub(crate) fn starts_with_mz(path: &Path) -> bool {
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let mut header = [0u8; 2];
    file.read_exact(&mut header).is_ok() && &header == b"MZ"
}

pub(crate) fn contains_marker(bytes: &[u8]) -> bool {
    bytes
        .windows(SHIM_MARKER.len())
        .any(|window| window == SHIM_MARKER)
}

pub(crate) fn tmp_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(format!(".pv-tmp-{}", std::process::id()));
    PathBuf::from(name)
}

pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = tmp_path(path);
    if let Err(e) = fs::write(&tmp, bytes) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("write {}: {e}", tmp.display()));
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("replace {}: {e}", path.display()));
    }
    Ok(())
}

pub(crate) fn copy_atomic_verified(
    src: &Path,
    dst: &Path,
    expected_sha: Option<&str>,
) -> Result<(String, u64), String> {
    let tmp = tmp_path(dst);
    let mut input = fs::File::open(src).map_err(|e| format!("open {}: {e}", src.display()))?;
    let mut output = fs::File::create(&tmp).map_err(|e| format!("create {}: {e}", tmp.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = match input.read(&mut buf) {
            Ok(n) => n,
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                return Err(format!("read {}: {e}", src.display()));
            }
        };
        if n == 0 {
            break;
        }
        if let Err(e) = std::io::Write::write_all(&mut output, &buf[..n]) {
            let _ = fs::remove_file(&tmp);
            return Err(format!("write {}: {e}", tmp.display()));
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    drop(output);
    let sha = hex(&hasher.finalize());
    if let Some(expected) = expected_sha {
        if !sha.eq_ignore_ascii_case(expected) {
            let _ = fs::remove_file(&tmp);
            return Err(format!(
                "checksum mismatch copying {} (expected {expected}, got {sha})",
                src.display()
            ));
        }
    }
    if let Err(e) = fs::rename(&tmp, dst) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("replace {}: {e}", dst.display()));
    }
    Ok((sha, total))
}

