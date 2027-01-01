//! Media Library management for Theme Studio wallpapers & video backdrops.
//!
//! Stores imported media under `themes/media-library/items/` using deterministic
//! ID + content-hash filenames (`m0001_<hash8>.<ext>`) to prevent collisions and
//! accidental replacement, while preserving the original filename for UI display.
//! Also scans `themes/media-library/presets/` for user-supplied default media.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaItem {
    pub id: String,
    pub hash: String,
    pub file_name: String,
    pub display_name: String,
    pub is_video: bool,
    #[serde(default)]
    pub is_preset: bool,
    /// Relative path inside `media-library/` (`items/...` or `presets/...`).
    pub rel_path: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct MediaLibraryManifest {
    next_seq: u64,
    items: Vec<MediaItem>,
}

pub fn is_video_ext(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "mp4" | "webm" | "mov" | "mkv" | "m4v" | "avi" | "wmv"
    )
}

pub fn is_supported_media_path(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    let lower = ext.to_ascii_lowercase();
    is_video_ext(&lower)
        || matches!(
            lower.as_str(),
            "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "avif"
        )
}

fn hash_file_128(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let file = std::fs::File::open(path)
        .map_err(|e| format!("failed to open {}: {e}", path.display()))?;
    let total_len = file.metadata().map(|m| m.len()).unwrap_or(0);
    let mut reader = std::io::BufReader::with_capacity(64 * 1024, file);
    let mut buf = [0u8; 64 * 1024];
    let mut h1: u64 = 0xcbf2_9ce4_8422_2325;
    let mut h2: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut actual_len: u64 = 0;
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        actual_len = actual_len.wrapping_add(n as u64);
        for &b in &buf[..n] {
            h1 ^= b as u64;
            h1 = h1.wrapping_mul(0x0100_0000_01b3);
            h2 = h2.rotate_left(7) ^ (b as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        }
    }
    let len_mix = if total_len > 0 { total_len } else { actual_len };
    h1 ^= len_mix;
    Ok(format!("{h1:016x}{h2:016x}"))
}

fn copy_file_with_progress(
    src: &Path,
    dst: &Path,
    on_progress: &mut dyn FnMut(u64, u64),
) -> Result<(), String> {
    use std::io::{Read, Write};
    let src_file = std::fs::File::open(src)
        .map_err(|e| format!("failed to open {}: {e}", src.display()))?;
    let total = src_file.metadata().map(|m| m.len()).unwrap_or(0);
    let mut reader = std::io::BufReader::with_capacity(256 * 1024, src_file);
    let dst_file = std::fs::File::create(dst)
        .map_err(|e| format!("failed to create {}: {e}", dst.display()))?;
    let mut writer = std::io::BufWriter::with_capacity(256 * 1024, dst_file);
    let mut buf = vec![0u8; 256 * 1024];
    let mut copied: u64 = 0;
    on_progress(0, total);
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("failed to read {}: {e}", src.display()))?;
        if n == 0 {
            break;
        }
        writer
            .write_all(&buf[..n])
            .map_err(|e| format!("failed to write {}: {e}", dst.display()))?;
        copied = copied.saturating_add(n as u64);
        on_progress(copied, total);
    }
    writer
        .flush()
        .map_err(|e| format!("failed to flush {}: {e}", dst.display()))?;
    Ok(())
}

fn ensure_dirs(library_dir: &Path) -> Result<(PathBuf, PathBuf), String> {
    let items_dir = library_dir.join("items");
    let presets_dir = library_dir.join("presets");
    std::fs::create_dir_all(&items_dir)
        .map_err(|e| format!("failed to create {}: {e}", items_dir.display()))?;
    std::fs::create_dir_all(&presets_dir)
        .map_err(|e| format!("failed to create {}: {e}", presets_dir.display()))?;
    Ok((items_dir, presets_dir))
}

fn load_manifest(library_dir: &Path) -> MediaLibraryManifest {
    let path = library_dir.join("manifest.json");
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return MediaLibraryManifest {
            next_seq: 1,
            items: Vec::new(),
        };
    };
    let mut m = serde_json::from_str::<MediaLibraryManifest>(&raw).unwrap_or_else(|_| {
        MediaLibraryManifest {
            next_seq: 1,
            items: Vec::new(),
        }
    });
    if m.next_seq == 0 {
        m.next_seq = (m.items.len() as u64) + 1;
    }
    m
}

fn save_manifest(library_dir: &Path, manifest: &MediaLibraryManifest) -> Result<(), String> {
    let path = library_dir.join("manifest.json");
    let json = serde_json::to_string_pretty(manifest)
        .map_err(|e| format!("failed to serialize media manifest: {e}"))?;
    std::fs::write(&path, json)
        .map_err(|e| format!("failed to write {}: {e}", path.display()))
}

/// Imports a user-selected media file into `library_dir/items/` with ID+hash renaming
/// and deduplication. If an identical file (by content hash) already exists, returns
/// the existing entry without duplicating or overwriting.
pub fn import_media_to_library(library_dir: &Path, src_path: &Path) -> Result<MediaItem, String> {
    import_media_to_library_with_progress(library_dir, src_path, &mut |_, _| {})
}

/// Streaming version of `import_media_to_library` that avoids loading the entire
/// file into RAM and reports `(bytes_copied, total_bytes)` progress.
pub fn import_media_to_library_with_progress(
    library_dir: &Path,
    src_path: &Path,
    on_progress: &mut dyn FnMut(u64, u64),
) -> Result<MediaItem, String> {
    if !src_path.is_file() {
        return Err(format!("file not found: {}", src_path.display()));
    }
    if !is_supported_media_path(src_path) {
        return Err(format!("unsupported media format: {}", src_path.display()));
    }
    let (_items_dir, _presets_dir) = ensure_dirs(library_dir)?;
    let hash = hash_file_128(src_path)?;
    let mut manifest = load_manifest(library_dir);

    // Return existing item if hash matches and file still exists on disk.
    if let Some(existing) = manifest.items.iter().find(|it| it.hash == hash) {
        let abs = library_dir.join(&existing.rel_path);
        if abs.exists() {
            on_progress(1, 1);
            return Ok(existing.clone());
        }
    }

    let ext = src_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("bin")
        .to_ascii_lowercase();
    let display_name = src_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("media")
        .to_string();

    let seq = manifest.next_seq.max(1);
    manifest.next_seq = seq + 1;
    let id = format!("m{seq:04}");
    let short_hash = &hash[..8];
    let file_name = format!("{id}_{short_hash}.{ext}");
    let rel_path = format!("items/{file_name}");
    let dest = library_dir.join(&rel_path);
    copy_file_with_progress(src_path, &dest, on_progress)?;

    let item = MediaItem {
        id,
        hash,
        file_name,
        display_name,
        is_video: is_video_ext(&ext),
        is_preset: false,
        rel_path,
    };
    manifest.items.push(item.clone());
    save_manifest(library_dir, &manifest)?;
    Ok(item)
}

/// Extracts any `.zip` preset archives placed in `presets_dir` into
/// `presets_dir/.unpacked/<zip_stem>/` (skipped if already unpacked) so users can
/// store compressed preset packs without keeping large raw media files around.
fn unpack_preset_zips(presets_dir: &Path) {
    let Ok(rd) = std::fs::read_dir(presets_dir) else {
        return;
    };
    for ent in rd.flatten() {
        let p = ent.path();
        if !p.is_file() {
            continue;
        }
        let is_zip = p
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
        if !is_zip {
            continue;
        }
        let Some(stem) = p.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let out_dir = presets_dir.join(".unpacked").join(stem);
        if out_dir.is_dir() {
            continue;
        }
        if std::fs::create_dir_all(&out_dir).is_err() {
            continue;
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let tar_ok = std::process::Command::new("tar.exe")
                .args(["-xf"])
                .arg(&p)
                .arg("-C")
                .arg(&out_dir)
                .creation_flags(CREATE_NO_WINDOW)
                .status()
                .is_ok_and(|s| s.success());
            let has_files = std::fs::read_dir(&out_dir)
                .map(|rd| rd.flatten().any(|e| e.path().exists()))
                .unwrap_or(false);
            let ok = if tar_ok && has_files {
                true
            } else {
                let src_esc = p.to_string_lossy().replace('\'', "''");
                let dst_esc = out_dir.to_string_lossy().replace('\'', "''");
                let ps_cmd = format!(
                    "Expand-Archive -LiteralPath '{src_esc}' -DestinationPath '{dst_esc}' -Force"
                );
                std::process::Command::new("powershell.exe")
                    .args(["-NoProfile", "-NonInteractive", "-Command", &ps_cmd])
                    .creation_flags(CREATE_NO_WINDOW)
                    .status()
                    .is_ok_and(|s| s.success())
            };
            if !ok {
                let _ = std::fs::remove_dir_all(&out_dir);
            }
        }
    }
}

fn collect_preset_files_into(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for ent in rd.flatten() {
        let p = ent.path();
        if p.is_dir() {
            collect_preset_files_into(&p, out);
        } else if p.is_file() && is_supported_media_path(&p) {
            out.push(p);
        }
    }
}

/// Lists all available media items in the library: user-imported items from `manifest.json`
/// plus any default preset files (or `.zip` preset packs) placed in `library_dir/presets/`.
pub fn list_media_library(library_dir: &Path) -> Vec<MediaItem> {
    let Ok((_items_dir, presets_dir)) = ensure_dirs(library_dir) else {
        return Vec::new();
    };
    unpack_preset_zips(&presets_dir);
    let manifest = load_manifest(library_dir);
    let mut out = Vec::new();

    for item in manifest.items {
        if library_dir.join(&item.rel_path).is_file() {
            out.push(item);
        }
    }

    // Scan `presets/` (including unpacked `.zip` packs) for default media files.
    let mut preset_files: Vec<PathBuf> = Vec::new();
    collect_preset_files_into(&presets_dir, &mut preset_files);
    preset_files.sort();
    for (idx, p) in preset_files.into_iter().enumerate() {
        let file_name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("preset")
            .to_string();
        let ext = p
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let display_name = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&file_name)
            .to_string();
        let rel_path = p
            .strip_prefix(library_dir)
            .map(|r| r.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| format!("presets/{file_name}"));
        let hash = hash_file_128(&p).unwrap_or_else(|_| format!("preset_{idx:04}"));
        out.push(MediaItem {
            id: format!("preset_{idx:03}"),
            hash,
            file_name,
            display_name,
            is_video: is_video_ext(&ext),
            is_preset: true,
            rel_path,
        });
    }

    out
}

/// Deletes a user-imported media item by `id` from `library_dir` and `manifest.json`.
/// Built-in/preset items (`is_preset == true`) cannot be deleted.
pub fn delete_media_from_library(library_dir: &Path, id: &str) -> Result<bool, String> {
    let mut manifest = load_manifest(library_dir);
    let Some(pos) = manifest.items.iter().position(|it| it.id == id) else {
        return Ok(false);
    };
    let removed = manifest.items.remove(pos);
    let abs = library_dir.join(&removed.rel_path);
    if abs.is_file() {
        let _ = std::fs::remove_file(&abs);
    }
    save_manifest(library_dir, &manifest)?;
    Ok(true)
}

/// Copies a media library item into `workspace_dir/assets/` using an ID+hash filename
/// (`<id>_<hash8>.<ext>`) so it never collides or overwrites existing assets, and returns
/// `(workspace_asset_filename, display_name)`.
pub fn install_media_to_workspace(
    library_dir: &Path,
    item: &MediaItem,
    workspace_dir: &Path,
) -> Result<(String, String), String> {
    install_media_to_workspace_with_progress(library_dir, item, workspace_dir, &mut |_, _| {})
}

pub fn install_media_to_workspace_with_progress(
    library_dir: &Path,
    item: &MediaItem,
    workspace_dir: &Path,
    on_progress: &mut dyn FnMut(u64, u64),
) -> Result<(String, String), String> {
    let src = library_dir.join(&item.rel_path);
    if !src.is_file() {
        return Err(format!("library media missing: {}", src.display()));
    }
    let assets_dir = workspace_dir.join("assets");
    std::fs::create_dir_all(&assets_dir)
        .map_err(|e| format!("failed to create {}: {e}", assets_dir.display()))?;

    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("bin")
        .to_ascii_lowercase();
    let short_hash = &item.hash[..item.hash.len().min(8)];
    let dest_name = format!("{}_{}.{}", item.id, short_hash, ext);
    let dest = assets_dir.join(&dest_name);
    if !dest.exists() {
        copy_file_with_progress(&src, &dest, on_progress)?;
    } else {
        on_progress(1, 1);
    }
    Ok((dest_name, item.display_name.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_with_id_hash_and_deduplicates() {
        let dir = std::env::temp_dir().join(format!("pv_medialib_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let src_a = dir.join("My Wallpaper (1).png");
        let src_b = dir.join("Different Name Same Content.png");
        std::fs::write(&src_a, b"\x89PNG\r\n\x1a\nSAME_BYTES").unwrap();
        std::fs::write(&src_b, b"\x89PNG\r\n\x1a\nSAME_BYTES").unwrap();

        let lib_dir = dir.join("media-library");
        let it1 = import_media_to_library(&lib_dir, &src_a).unwrap();
        let it2 = import_media_to_library(&lib_dir, &src_b).unwrap();
        assert_eq!(it1.id, it2.id);
        assert_eq!(it1.hash, it2.hash);
        assert_eq!(it1.display_name, "My Wallpaper (1).png");
        assert!(it1.file_name.starts_with("m0001_"));
        assert!(it1.file_name.ends_with(".png"));

        let ws_dir = dir.join("workspace");
        let (ws_file, disp) = install_media_to_workspace(&lib_dir, &it1, &ws_dir).unwrap();
        assert_eq!(disp, "My Wallpaper (1).png");
        assert!(ws_dir.join("assets").join(&ws_file).is_file());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
