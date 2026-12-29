//! Zero-dependency `.pvtheme` / `.zip` theme package reader and writer.
//!
//! Supports standard ZIP archives using the **STORE** (uncompressed, method 0)
//! format so PhoenixVencord builds cleanly `--offline` with zero extra crates.
//!
//! A `.pvtheme` package contains:
//! - `manifest.json` (`ThemePackManifest` metadata)
//! - `theme.css` (CSS custom properties & rules)
//! - `assets/<filename>` (bundled images such as background / banner / icon)
//!
//! Relative references inside `theme.css` such as `url("assets/bg.png")` or
//! `url("./assets/bg.png")` are resolved directly against the extracted package
//! directory as `file:///...` URIs for native GPUI backdrop rendering.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Package metadata stored in `manifest.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemePackManifest {
    pub name: String,
    pub author: String,
    pub version: String,
    pub description: String,
    pub css_entry: String,
    pub background: Option<String>,
    pub background_display_name: Option<String>,
    pub base_theme: Option<String>,
}

impl Default for ThemePackManifest {
    fn default() -> Self {
        Self {
            name: "Custom Theme".to_string(),
            author: String::new(),
            version: "1.0.0".to_string(),
            description: String::new(),
            css_entry: "theme.css".to_string(),
            background: None,
            background_display_name: None,
            base_theme: None,
        }
    }
}

/// Extracted contents metadata for a loaded `.pvtheme` / `.zip` package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedThemePack {
    pub manifest: ThemePackManifest,
    pub css_text: String,
    pub extract_dir: PathBuf,
}

/// Returns `true` when `path` uses a supported theme package extension.
pub fn is_theme_pack_path(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".pvtheme") || lower.ends_with(".pvtheme.zip")
}

/// Compute standard CRC-32 (IEEE 802.3) used by ZIP headers.
fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xffff_ffff;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xedb8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

/// Normalize an archive entry path and reject traversal attempts (`..`, absolute paths).
fn sanitize_entry_name(raw: &str) -> Option<String> {
    let norm = raw.replace('\\', "/");
    let trimmed = norm.trim_start_matches("./");
    if trimmed.is_empty() || trimmed.ends_with('/') {
        return None;
    }
    if trimmed.starts_with('/') || trimmed.contains(':') {
        return None;
    }
    for part in trimmed.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return None;
        }
    }
    Some(trimmed.to_string())
}

/// Build an uncompressed (STORE) ZIP archive from `(entry_name, bytes)` pairs.
pub fn write_store_zip(entries: &[(&str, &[u8])]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    let mut count: u16 = 0;

    for &(raw_name, data) in entries {
        let name = sanitize_entry_name(raw_name)
            .ok_or_else(|| format!("invalid archive entry name: {raw_name}"))?;
        let name_bytes = name.as_bytes();
        let name_len = u16::try_from(name_bytes.len()).map_err(|_| "entry name too long")?;
        let data_len = u32::try_from(data.len()).map_err(|_| "entry data too large")?;
        let local_offset = u32::try_from(out.len()).map_err(|_| "archive too large")?;
        let checksum = crc32(data);

        // Local file header (30 bytes + name)
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes()); // signature
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 flag
        out.extend_from_slice(&0u16.to_le_bytes()); // method = STORE
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0u16.to_le_bytes()); // mod date
        out.extend_from_slice(&checksum.to_le_bytes());
        out.extend_from_slice(&data_len.to_le_bytes()); // compressed size
        out.extend_from_slice(&data_len.to_le_bytes()); // uncompressed size
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        // Central directory header (46 bytes + name)
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes()); // signature
        central.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 flag
        central.extend_from_slice(&0u16.to_le_bytes()); // method = STORE
        central.extend_from_slice(&0u16.to_le_bytes()); // mod time
        central.extend_from_slice(&0u16.to_le_bytes()); // mod date
        central.extend_from_slice(&checksum.to_le_bytes());
        central.extend_from_slice(&data_len.to_le_bytes());
        central.extend_from_slice(&data_len.to_le_bytes());
        central.extend_from_slice(&name_len.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // extra len
        central.extend_from_slice(&0u16.to_le_bytes()); // comment len
        central.extend_from_slice(&0u16.to_le_bytes()); // disk number
        central.extend_from_slice(&0u16.to_le_bytes()); // internal attr
        central.extend_from_slice(&0u32.to_le_bytes()); // external attr
        central.extend_from_slice(&local_offset.to_le_bytes());
        central.extend_from_slice(name_bytes);

        count = count.checked_add(1).ok_or("too many archive entries")?;
    }

    let cd_offset = u32::try_from(out.len()).map_err(|_| "archive too large")?;
    let cd_size = u32::try_from(central.len()).map_err(|_| "central directory too large")?;
    out.extend_from_slice(&central);

    // End of central directory record (22 bytes)
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // disk number
    out.extend_from_slice(&0u16.to_le_bytes()); // start disk
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // comment len

    Ok(out)
}

const MAX_ZIP_ENTRIES: usize = 512;
const MAX_ZIP_TOTAL_BYTES: usize = 128 * 1024 * 1024;

/// Read all entries from an uncompressed (STORE) ZIP archive.
pub fn read_store_zip(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mut entries = BTreeMap::new();
    let mut total_bytes = 0usize;
    let mut off = 0usize;

    while off + 4 <= bytes.len() {
        let sig = u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap());
        if sig == 0x0201_4b50 || sig == 0x0605_4b50 {
            break;
        }
        if sig != 0x0403_4b50 {
            return Err(format!("unexpected ZIP signature {sig:#x} at offset {off}"));
        }
        if off + 30 > bytes.len() {
            return Err("truncated ZIP local file header".to_string());
        }
        let method = u16::from_le_bytes(bytes[off + 8..off + 10].try_into().unwrap());
        let expected_crc = u32::from_le_bytes(bytes[off + 14..off + 18].try_into().unwrap());
        let comp_size = u32::from_le_bytes(bytes[off + 18..off + 22].try_into().unwrap()) as usize;
        let name_len = u16::from_le_bytes(bytes[off + 26..off + 28].try_into().unwrap()) as usize;
        let extra_len = u16::from_le_bytes(bytes[off + 28..off + 30].try_into().unwrap()) as usize;

        let name_start = off.checked_add(30).ok_or("ZIP offset overflow")?;
        let name_end = name_start.checked_add(name_len).ok_or("ZIP name offset overflow")?;
        let data_start = name_end.checked_add(extra_len).ok_or("ZIP extra offset overflow")?;
        let data_end = data_start.checked_add(comp_size).ok_or("ZIP data offset overflow")?;
        if data_end > bytes.len() {
            return Err("truncated ZIP entry data".to_string());
        }
        let raw_name = std::str::from_utf8(&bytes[name_start..name_end])
            .map_err(|_| "non-UTF8 ZIP entry name")?;
        if method != 0 {
            return Err(format!(
                "unsupported ZIP compression method {method} for '{raw_name}' (use STORE / uncompressed)"
            ));
        }
        let data = &bytes[data_start..data_end];
        if !raw_name.ends_with('/') {
            if entries.len() >= MAX_ZIP_ENTRIES {
                return Err(format!("ZIP archive exceeds max entry count ({MAX_ZIP_ENTRIES})"));
            }
            total_bytes = total_bytes
                .checked_add(data.len())
                .ok_or("ZIP total size overflow")?;
            if total_bytes > MAX_ZIP_TOTAL_BYTES {
                return Err(format!(
                    "ZIP archive exceeds max extracted size ({} MiB)",
                    MAX_ZIP_TOTAL_BYTES / (1024 * 1024)
                ));
            }
            let safe = sanitize_entry_name(raw_name)
                .ok_or_else(|| format!("unsafe ZIP entry path: '{raw_name}'"))?;
            if expected_crc != 0 && crc32(data) != expected_crc {
                return Err(format!("CRC-32 mismatch for '{safe}'"));
            }
            entries.insert(safe, data.to_vec());
        }
        off = data_end;
    }

    if entries.is_empty() {
        return Err("ZIP archive contains no entries".to_string());
    }
    Ok(entries)
}

/// Convert a local filesystem path to a `file:///` URI with forward slashes.
pub fn path_to_file_uri(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    let s = s
        .strip_prefix("//?/UNC/")
        .map(|rest| format!("//{rest}"))
        .or_else(|| s.strip_prefix("//?/").map(|rest| rest.to_string()))
        .unwrap_or(s);
    let encoded = s.replace(' ', "%20");
    if encoded.starts_with('/') {
        format!("file://{encoded}")
    } else {
        format!("file:///{encoded}")
    }
}

/// Rewrite relative `url(...)` paths inside CSS (e.g. `url("assets/bg.png")`)
/// to `file:///` URIs pointing inside `extract_dir`.
pub fn rewrite_css_asset_urls(css: &str, extract_dir: &Path) -> String {
    let mut out = String::with_capacity(css.len() + 128);
    let mut rest = css;
    while let Some(pos) = rest.to_ascii_lowercase().find("url(") {
        out.push_str(&rest[..pos + 4]);
        let after = &rest[pos + 4..];
        let Some(close) = after.find(')') else {
            out.push_str(after);
            return out;
        };
        let inner = &after[..close];
        let trimmed = inner.trim();
        let quote = if trimmed.starts_with('\'') && trimmed.ends_with('\'') && trimmed.len() >= 2 {
            Some('\'')
        } else if trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2 {
            Some('"')
        } else {
            None
        };
        let unquoted = match quote {
            Some(_) => &trimmed[1..trimmed.len() - 1],
            None => trimmed,
        }
        .trim();
        let lower = unquoted.to_ascii_lowercase();
        let is_remote_or_abs = lower.is_empty()
            || lower == "none"
            || lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("file://")
            || lower.starts_with("data:")
            || unquoted.starts_with('/')
            || unquoted.contains(':');
        if is_remote_or_abs {
            out.push_str(inner);
        } else if let Some(safe_rel) = sanitize_entry_name(unquoted) {
            let full = extract_dir.join(safe_rel);
            let uri = path_to_file_uri(&full);
            if let Some(q) = quote {
                out.push(q);
                out.push_str(&uri);
                out.push(q);
            } else {
                out.push_str(&uri);
            }
        } else {
            out.push_str(inner);
        }
        out.push(')');
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Extract a `.pvtheme` / `.pvtheme.zip` archive into `cache_root` and return
/// its manifest plus CSS with relative asset URLs rewritten to `file:///` URIs.
pub fn load_theme_pack(pack_path: &Path, cache_root: &Path) -> Result<LoadedThemePack, String> {
    // Enforce file size cap before reading untrusted theme packs into memory.
    let meta = std::fs::metadata(pack_path)
        .map_err(|e| format!("failed to stat theme pack {}: {e}", pack_path.display()))?;
    if meta.len() > MAX_ZIP_TOTAL_BYTES as u64 {
        return Err(format!(
            "theme pack exceeds max allowed size ({} MiB)",
            MAX_ZIP_TOTAL_BYTES / (1024 * 1024)
        ));
    }
    let raw = std::fs::read(pack_path)
        .map_err(|e| format!("failed to read theme pack {}: {e}", pack_path.display()))?;
    let entries = read_store_zip(&raw)?;

    let hash = fnv1a_64(&raw);
    let extract_dir = cache_root.join(format!("pack_{hash:016x}"));
    std::fs::create_dir_all(&extract_dir)
        .map_err(|e| format!("failed to create pack cache dir {}: {e}", extract_dir.display()))?;

    for (name, data) in &entries {
        let dest = extract_dir.join(name);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
        }
        if !dest.exists() {
            std::fs::write(&dest, data)
                .map_err(|e| format!("failed to extract '{name}': {e}"))?;
        }
    }

    let manifest = if let Some(m_bytes) = entries.get("manifest.json") {
        let text = std::str::from_utf8(m_bytes)
            .map_err(|_| "manifest.json is not valid UTF-8")?;
        serde_json::from_str::<ThemePackManifest>(text)
            .map_err(|e| format!("invalid manifest.json: {e}"))?
    } else {
        ThemePackManifest {
            name: pack_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Custom Theme")
                .to_string(),
            ..ThemePackManifest::default()
        }
    };

    let css_bytes = entries
        .get(&manifest.css_entry)
        .or_else(|| entries.get("theme.css"))
        .or_else(|| {
            entries
                .iter()
                .find(|(k, _)| k.to_ascii_lowercase().ends_with(".css"))
                .map(|(_, v)| v)
        })
        .ok_or_else(|| "theme pack does not contain a CSS file".to_string())?;
    let raw_css = std::str::from_utf8(css_bytes).map_err(|_| "theme CSS is not valid UTF-8")?;
    let mut css_text = rewrite_css_asset_urls(raw_css, &extract_dir);

    // If manifest specifies a bundled background image and the CSS didn't declare
    // `--background-image`, synthesize it so the package works out of the box.
    if let Some(ref bg_rel) = manifest.background {
        if !css_text.to_ascii_lowercase().contains("--background-image") {
            if let Some(safe_bg) = sanitize_entry_name(bg_rel) {
                let uri = path_to_file_uri(&extract_dir.join(safe_bg));
                css_text.push_str(&format!("\n:root {{ --background-image: url('{uri}'); }}\n"));
            }
        }
    }

    Ok(LoadedThemePack {
        manifest,
        css_text,
        extract_dir,
    })
}

/// Convenience helper: create a `.pvtheme` archive from a manifest, CSS text,
/// and optional bundled asset files `(archive_rel_path, bytes)`.
pub fn create_theme_pack(
    out_path: &Path,
    manifest: &ThemePackManifest,
    css_text: &str,
    assets: &[(&str, &[u8])],
) -> Result<(), String> {
    let manifest_json = serde_json::to_vec_pretty(manifest)
        .map_err(|e| format!("failed to serialize manifest: {e}"))?;
    let mut entries: Vec<(&str, &[u8])> = Vec::with_capacity(assets.len() + 2);
    entries.push(("manifest.json", &manifest_json));
    entries.push((manifest.css_entry.as_str(), css_text.as_bytes()));
    for &(rel, bytes) in assets {
        entries.push((rel, bytes));
    }
    let archive = write_store_zip(&entries)?;
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create output dir: {e}"))?;
    }
    std::fs::write(out_path, archive)
        .map_err(|e| format!("failed to write {}: {e}", out_path.display()))
}

const DEFAULT_WORKSPACE_CSS: &str = r#"/**
 * PhoenixVencord Custom Theme Workspace
 * Place any background/image files inside the `assets/` folder next to this file,
 * then reference them with relative URLs such as `url("./assets/bg.png")`.
 * Click "Pack & Apply .pvtheme" in Appearance settings to bundle everything into a
 * portable `.pvtheme` (standard ZIP) archive and apply it immediately.
 */

:root {
  /* Bundled background image inside assets/ (optional) */
  /* --background-image: url("./assets/bg.png"); */
  --background-image-blur: 5px;
  --background-image-size: cover;
  --background-image-position: center;

  /* Window framing */
  --window-padding: 12px;
  --window-roundness: 10px;

  /* Layer brightness / glass darkness (0.0 = fully transparent, 1.0 = opaque) */
  --serverlist-brightness: 0.8;
  --left-brightness: 0.7;
  --middle-brightness: 0.5;
  --right-brightness: 0.0;
  --overlay-brightness: 0.75;

  /* Accent & custom colors (supports #RGB, #RRGGBB, #RRGGBBAA, rgb(), hsl()) */
  --accent-color: #5865f2;
  /* --gradient-primary: 103, 58, 183; */
  /* --gradient-secondary: 63, 81, 181; */
}
"#;

/// Create an editable custom theme workspace folder (`manifest.json`, `theme.css`, `assets/`)
/// if the files do not already exist. Existing user edits are preserved.
pub fn scaffold_theme_workspace(workspace_dir: &Path, name: &str) -> Result<PathBuf, String> {
    let assets_dir = workspace_dir.join("assets");
    std::fs::create_dir_all(&assets_dir)
        .map_err(|e| format!("failed to create {}: {e}", assets_dir.display()))?;

    let manifest_path = workspace_dir.join("manifest.json");
    if !manifest_path.exists() {
        let manifest = ThemePackManifest {
            name: name.to_string(),
            author: "User".to_string(),
            version: "1.0.0".to_string(),
            description: "Custom editable theme with bundled assets".to_string(),
            css_entry: "theme.css".to_string(),
            background: None,
            background_display_name: None,
            base_theme: Some("dark".to_string()),
        };
        let json = serde_json::to_vec_pretty(&manifest)
            .map_err(|e| format!("failed to serialize manifest: {e}"))?;
        std::fs::write(&manifest_path, json)
            .map_err(|e| format!("failed to write {}: {e}", manifest_path.display()))?;
    }

    let css_path = workspace_dir.join("theme.css");
    if !css_path.exists() {
        std::fs::write(&css_path, DEFAULT_WORKSPACE_CSS)
            .map_err(|e| format!("failed to write {}: {e}", css_path.display()))?;
    }

    Ok(css_path)
}

fn collect_files_recursive(root: &Path, cur: &Path, out: &mut Vec<(String, Vec<u8>)>) -> Result<(), String> {
    let entries = std::fs::read_dir(cur)
        .map_err(|e| format!("failed to read {}: {e}", cur.display()))?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_files_recursive(root, &p, out)?;
        } else if p.is_file() {
            let rel = p
                .strip_prefix(root)
                .map_err(|_| "path strip error".to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            if let Some(safe) = sanitize_entry_name(&rel) {
                let bytes = std::fs::read(&p)
                    .map_err(|e| format!("failed to read {}: {e}", p.display()))?;
                out.push((safe, bytes));
            }
        }
    }
    Ok(())
}

/// Pack an editable theme workspace folder (`manifest.json`, `theme.css`, and all files under
/// `assets/`) into a portable `.pvtheme` archive. Returns the number of bundled asset files.
pub fn pack_theme_workspace(workspace_dir: &Path, out_path: &Path) -> Result<usize, String> {
    let manifest_path = workspace_dir.join("manifest.json");
    let mut manifest = if manifest_path.exists() {
        let raw = std::fs::read_to_string(&manifest_path)
            .map_err(|e| format!("failed to read manifest.json: {e}"))?;
        serde_json::from_str::<ThemePackManifest>(&raw)
            .map_err(|e| format!("invalid manifest.json: {e}"))?
    } else {
        ThemePackManifest::default()
    };

    let css_path = workspace_dir.join(&manifest.css_entry);
    let css_text = std::fs::read_to_string(&css_path)
        .map_err(|e| format!("failed to read {}: {e}", css_path.display()))?;

    let mut asset_files = Vec::new();
    let assets_dir = workspace_dir.join("assets");
    if assets_dir.is_dir() {
        collect_files_recursive(workspace_dir, &assets_dir, &mut asset_files)?;
    }

    // If user put an image in `assets/` without setting manifest.background or --background-image,
    // automatically wire the first image file as the backdrop for convenience.
    if manifest.background.is_none()
        && !css_text.to_ascii_lowercase().contains("--background-image")
    {
        if let Some((first_img, _)) = asset_files.iter().find(|(rel, _)| {
            let l = rel.to_ascii_lowercase();
            l.ends_with(".png")
                || l.ends_with(".jpg")
                || l.ends_with(".jpeg")
                || l.ends_with(".webp")
                || l.ends_with(".bmp")
                || l.ends_with(".gif")
        }) {
            manifest.background = Some(first_img.clone());
        }
    }

    let asset_count = asset_files.len();
    let asset_refs: Vec<(&str, &[u8])> = asset_files
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_slice()))
        .collect();
    create_theme_pack(out_path, &manifest, &css_text, &asset_refs)?;
    Ok(asset_count)
}

/// Unpack a `.pvtheme` / `.pvtheme.zip` archive directly into an editable workspace folder
/// (`manifest.json`, `theme.css`, `assets/...`), replacing existing workspace files cleanly.
pub fn unpack_theme_pack(pack_path: &Path, workspace_dir: &Path) -> Result<ThemePackManifest, String> {
    let meta = std::fs::metadata(pack_path)
        .map_err(|e| format!("failed to stat theme pack {}: {e}", pack_path.display()))?;
    if meta.len() > MAX_ZIP_TOTAL_BYTES as u64 {
        return Err(format!(
            "theme pack exceeds max allowed size ({} MiB)",
            MAX_ZIP_TOTAL_BYTES / (1024 * 1024)
        ));
    }
    let raw = std::fs::read(pack_path)
        .map_err(|e| format!("failed to read theme pack {}: {e}", pack_path.display()))?;
    let entries = read_store_zip(&raw)?;

    let assets_dir = workspace_dir.join("assets");
    if assets_dir.exists() {
        let _ = std::fs::remove_dir_all(&assets_dir);
    }
    std::fs::create_dir_all(&assets_dir)
        .map_err(|e| format!("failed to create {}: {e}", assets_dir.display()))?;

    for (name, data) in &entries {
        let dest = workspace_dir.join(name);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
        }
        std::fs::write(&dest, data)
            .map_err(|e| format!("failed to extract '{name}': {e}"))?;
    }

    let manifest = if let Some(m_bytes) = entries.get("manifest.json") {
        let text = std::str::from_utf8(m_bytes)
            .map_err(|_| "manifest.json is not valid UTF-8")?;
        serde_json::from_str::<ThemePackManifest>(text)
            .map_err(|e| format!("invalid manifest.json: {e}"))?
    } else {
        ThemePackManifest {
            name: pack_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Unpacked Theme")
                .to_string(),
            ..ThemePackManifest::default()
        }
    };

    // Ensure `theme.css` exists at the workspace root if `css_entry` had a different name.
    if manifest.css_entry != "theme.css" {
        let src_css = workspace_dir.join(&manifest.css_entry);
        if src_css.exists() {
            let _ = std::fs::copy(&src_css, workspace_dir.join("theme.css"));
        }
    }

    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_store_zip_and_rewrites_asset_urls() {
        let dir = std::env::temp_dir().join(format!(
            "pv_themepack_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let pack_path = dir.join("demo.pvtheme");
        let manifest = ThemePackManifest {
            name: "Demo Pack".to_string(),
            author: "Tester".to_string(),
            version: "1.0.0".to_string(),
            description: "Self-contained theme".to_string(),
            css_entry: "theme.css".to_string(),
            background: Some("assets/bg.png".to_string()),
            background_display_name: None,
            base_theme: Some("dark".to_string()),
        };
        let css = r#":root { --background-image: url("./assets/bg.png"); --accent-color: #ff66aa; }"#;
        let fake_png = b"\x89PNG\r\n\x1a\nFAKE";
        create_theme_pack(&pack_path, &manifest, css, &[("assets/bg.png", fake_png)]).unwrap();

        let loaded = load_theme_pack(&pack_path, &dir.join("cache")).unwrap();
        assert_eq!(loaded.manifest.name, "Demo Pack");
        assert!(loaded.css_text.contains("file:///"));
        assert!(loaded.css_text.contains("assets/bg.png"));
        assert_eq!(
            std::fs::read(loaded.extract_dir.join("assets/bg.png")).unwrap(),
            fake_png
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_path_traversal_entries() {
        assert!(sanitize_entry_name("../secret.txt").is_none());
        assert!(sanitize_entry_name("/abs/path.png").is_none());
        assert!(sanitize_entry_name("C:/Windows/win.ini").is_none());
        assert_eq!(
            sanitize_entry_name("./assets/bg.png").as_deref(),
            Some("assets/bg.png")
        );
    }

    #[test]
    fn scaffolds_and_packs_workspace_with_auto_backdrop() {
        let dir = std::env::temp_dir().join(format!(
            "pv_themepack_ws_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let ws = dir.join("workspace");
        let css_path = scaffold_theme_workspace(&ws, "My WS Theme").unwrap();
        assert!(css_path.exists());
        assert!(ws.join("manifest.json").exists());
        let fake_png = b"\x89PNG\r\n\x1a\nBG";
        std::fs::write(ws.join("assets").join("bg.png"), fake_png).unwrap();

        let out_pack = dir.join("my-ws.pvtheme");
        let count = pack_theme_workspace(&ws, &out_pack).unwrap();
        assert_eq!(count, 1);

        let loaded = load_theme_pack(&out_pack, &dir.join("cache")).unwrap();
        assert_eq!(loaded.manifest.name, "My WS Theme");
        assert!(loaded.css_text.contains("assets/bg.png"));
        assert_eq!(
            std::fs::read(loaded.extract_dir.join("assets/bg.png")).unwrap(),
            fake_png
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
