//! DMTBR001/Brotli ustar TAR package extraction, delta manifest validation, and staging directory helpers.

use super::{
    hex_digest, normalize_sha256, MAX_ARCHIVE_FILES, MAX_DELTA_MANIFEST_BYTES, MAX_FILE_SIZE,
    MAX_TOTAL_SIZE, MAX_TRAILING_ZERO_BYTES,
};
use brotli_decompressor::Decompressor;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Read, Write};
use std::path::{Component, Path, PathBuf};

pub(super) struct StagingDir {
    path: PathBuf,
    active: bool,
}

impl StagingDir {
    pub(super) fn create(root: &Path, version: &str) -> Result<Self, String> {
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

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn dispose(&mut self) {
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

pub(super) fn is_reserved_windows_name(part: &str) -> bool {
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
pub(super) fn safe_relative_path(name: &str) -> Result<PathBuf, String> {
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

pub(super) struct DeltaEntry {
    /// Original manifest path (exact case must match the archive member).
    pub(super) path: String,
    pub(super) sha256: String,
}

pub(super) struct DeltaManifest {
    /// Lowercase relative path -> expected entry.
    pub(super) files: HashMap<String, DeltaEntry>,
}

pub(super) fn parse_delta_manifest(bytes: &[u8]) -> Result<DeltaManifest, String> {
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

pub(super) fn extract_package(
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

pub(super) fn validate_install_tree(root: &Path) -> Result<(), String> {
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

