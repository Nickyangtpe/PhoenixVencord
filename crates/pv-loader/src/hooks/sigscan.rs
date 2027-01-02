//! Fail-closed PE `.text` section signature scanner for cross-version hook resilience.
//!
//! When a hardcoded RVA matches `expected_prologue`, resolution completes in O(1)
//! without scanning. If a future Phoenix minor update shifts RVAs, an optional
//! IDA-style wildcard pattern (`"55 41 57 ? ? 48"`) is scanned across `.text`
//! and accepted **only** when there is a single unique match whose leading bytes
//! also match `expected_prologue`.

use crate::embedded::memory::is_readable;

/// Parses an IDA-style hex pattern (e.g. `"55 48 83 ? ? 48"`) into byte/wildcard tokens.
pub fn parse_pattern(sig: &str) -> Result<Vec<Option<u8>>, String> {
    let mut out = Vec::new();
    for tok in sig.split_whitespace() {
        if tok == "?" || tok == "??" {
            out.push(None);
        } else {
            let b = u8::from_str_radix(tok, 16)
                .map_err(|_| format!("invalid hex token in signature: {tok}"))?;
            out.push(Some(b));
        }
    }
    if out.is_empty() {
        return Err("empty signature pattern".into());
    }
    Ok(out)
}

/// Scans `haystack` for `pattern` and returns the offset **only** if there is a
/// single unique match. Returns `None` if zero or multiple matches exist.
pub fn scan_unique(haystack: &[u8], pattern: &[Option<u8>]) -> Option<usize> {
    if pattern.is_empty() || haystack.len() < pattern.len() {
        return None;
    }
    // Prefer the first fixed byte anchor so scanning ~337 MiB `.text` skips fast.
    let anchor_idx = pattern.iter().position(|b| b.is_some())?;
    let anchor_byte = pattern[anchor_idx]?;
    let mut found: Option<usize> = None;
    let limit = haystack.len() - pattern.len() + 1;
    let mut i = 0usize;
    while i < limit {
        let search_start = i + anchor_idx;
        let search_end = limit + anchor_idx;
        let rel = haystack[search_start..search_end]
            .iter()
            .position(|&b| b == anchor_byte);
        let Some(step) = rel else {
            break;
        };
        let cand = i + step;
        let mut ok = true;
        for (j, pat) in pattern.iter().enumerate() {
            if let Some(b) = pat {
                if haystack[cand + j] != *b {
                    ok = false;
                    break;
                }
            }
        }
        if ok {
            if found.is_some() {
                return None; // ambiguous (>1 match) -> fail closed
            }
            found = Some(cand);
        }
        i = cand + 1;
    }
    found
}

/// Locates the in-memory `.text` section `(va_start, virtual_size)` of a PE64 image.
pub fn find_text_section(base: usize) -> Option<(usize, usize)> {
    if !is_readable(base, 0x1000) {
        return None;
    }
    let dos = unsafe { std::slice::from_raw_parts(base as *const u8, 0x1000) };
    if &dos[0..2] != b"MZ" {
        return None;
    }
    let lfanew = u32::from_le_bytes(dos[0x3c..0x40].try_into().ok()?) as usize;
    let nt_addr = base.checked_add(lfanew)?;
    if !is_readable(nt_addr, 0x1000) {
        return None;
    }
    let nt = unsafe { std::slice::from_raw_parts(nt_addr as *const u8, 0x1000) };
    if &nt[0..4] != b"PE\0\0" {
        return None;
    }
    let nsec = u16::from_le_bytes(nt[6..8].try_into().ok()?) as usize;
    let opt_size = u16::from_le_bytes(nt[20..22].try_into().ok()?) as usize;
    let opt = 24usize;
    let magic = u16::from_le_bytes(nt[opt..opt + 2].try_into().ok()?);
    if magic != 0x20b {
        return None;
    }
    let sec_tab = opt + opt_size;
    if sec_tab + nsec * 40 > 0x1000 {
        return None;
    }
    for i in 0..nsec {
        let o = sec_tab + i * 40;
        let name = &nt[o..o + 8];
        let name_trimmed = name.split(|&b| b == 0).next().unwrap_or(name);
        if name_trimmed == b".text" {
            let vsize = u32::from_le_bytes(nt[o + 8..o + 12].try_into().ok()?) as usize;
            let va = u32::from_le_bytes(nt[o + 12..o + 16].try_into().ok()?) as usize;
            let text_start = base.checked_add(va)?;
            if is_readable(text_start, vsize.min(0x1000)) {
                return Some((text_start, vsize));
            }
            return None;
        }
    }
    None
}

/// Resolves a hook target by checking `base + rva` against `expected_prologue`
/// first (O(1)). If that fails (e.g. after a minor Discord Phoenix update shifts
/// RVAs) and `fallback_sig` is provided, scans `.text` for a single unique match.
pub fn resolve_hook(
    base: usize,
    rva: usize,
    expected_prologue: &[u8],
    fallback_sig: Option<&str>,
) -> Result<usize, String> {
    if rva != 0 {
        let target = base + rva;
        if is_readable(target, expected_prologue.len()) {
            let actual =
                unsafe { std::slice::from_raw_parts(target as *const u8, expected_prologue.len()) };
            if actual == expected_prologue {
                return Ok(target);
            }
        }
    }
    match fallback_sig {
        Some(sig) if !sig.is_empty() => {
            if rva != 0 {
                if let Ok(addr) = scan_text_near(base, rva, sig, expected_prologue, 0x0040_0000) {
                    return Ok(addr);
                }
            }
            scan_text_unique(base, sig, expected_prologue)
        }
        _ => Err(format!(
            "prologue mismatch at RVA {rva:#x} and no fallback signature configured"
        )),
    }
}

/// Scans a bounded window (`±window` bytes around `hint_rva`) inside `.text` for
/// a unique match of `sig` whose leading bytes also match `expected_prologue`.
/// Avoids scanning the entire ~337 MiB `.text` when a minor update only shifts
/// a cluster by a few KiB or MiB.
pub fn scan_text_near(
    base: usize,
    hint_rva: usize,
    sig: &str,
    expected_prologue: &[u8],
    window: usize,
) -> Result<usize, String> {
    let pattern = parse_pattern(sig)?;
    let (text_start, text_size) = find_text_section(base)
        .ok_or_else(|| "unable to locate readable .text section".to_string())?;
    let text_rva = text_start - base;
    let text_end_rva = text_rva + text_size;
    let lo_rva = hint_rva.saturating_sub(window).max(text_rva);
    let hi_rva = hint_rva.saturating_add(window).min(text_end_rva);
    if hi_rva <= lo_rva || hi_rva - lo_rva < pattern.len() {
        return Err("empty near-scan window".into());
    }
    let slice_start = base + lo_rva;
    let slice_len = hi_rva - lo_rva;
    if !is_readable(slice_start, slice_len) {
        return Err("near-scan window is not readable".into());
    }
    let haystack = unsafe { std::slice::from_raw_parts(slice_start as *const u8, slice_len) };
    let off = scan_unique(haystack, &pattern)
        .ok_or_else(|| "signature had 0 or >1 matches in near window".to_string())?;
    let addr = slice_start + off;
    if !is_readable(addr, expected_prologue.len()) {
        return Err("matched address is not readable".into());
    }
    let bytes = unsafe { std::slice::from_raw_parts(addr as *const u8, expected_prologue.len()) };
    if bytes != expected_prologue {
        return Err("matched signature bytes do not match expected_prologue".into());
    }
    Ok(addr)
}

/// Scans the `.text` section of `base` for a unique match of `sig` whose leading
/// bytes also match `expected_prologue`.
pub fn scan_text_unique(
    base: usize,
    sig: &str,
    expected_prologue: &[u8],
) -> Result<usize, String> {
    let pattern = parse_pattern(sig)?;
    let (text_start, text_size) =
        find_text_section(base).ok_or_else(|| "unable to locate readable .text section".to_string())?;
    if !is_readable(text_start, text_size) {
        return Err(".text section is not fully readable".into());
    }
    let text = unsafe { std::slice::from_raw_parts(text_start as *const u8, text_size) };
    let off = scan_unique(text, &pattern)
        .ok_or_else(|| "signature had 0 or >1 matches in .text".to_string())?;
    let addr = text_start + off;
    if !is_readable(addr, expected_prologue.len()) {
        return Err("matched address is not readable".into());
    }
    let bytes = unsafe { std::slice::from_raw_parts(addr as *const u8, expected_prologue.len()) };
    if bytes != expected_prologue {
        return Err("matched signature bytes do not match expected_prologue".into());
    }
    Ok(addr)
}

/// Centralized IDA-style `.text` fallback signatures for cross-version hook
/// relocation. Keeping all patterns here makes post-update auditing and
/// maintenance straightforward.
pub mod sigs {
    // Core observer & theme hooks
    pub const HTTP_SEND: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 b8 e8 1e 00 00 e8 ? ? ? ? 48 29 c4";
    pub const HTTP_POLL: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 b8 58 1f 00 00 e8 ? ? ? ? 48 29 c4";
    pub const GATEWAY_SEND_TEXT: &str =
        "55 56 57 48 83 ec 60 48 8d 6c 24 60 48 c7 45 f8 fe ff ff ff 48 89 d7 48 89 ce 49 8b";
    pub const GATEWAY_INFLATE: &str =
        "55 56 57 53 48 81 ec c8 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 40 fe ff ff ff 48 89 ce 0f 10 02 0f 29 45 f0 48 c7 02";
    pub const GATEWAY_FRAME: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 98 03 00 00 48 8d ac 24 80 00 00 00 66 0f 7f b5 00";
    pub const MANA_SET_GLOBAL: &str =
        "55 56 57 48 81 ec a0 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 18 fe ff ff ff 48 89 55 f8 48 89 ce 0f 10 05 ? ? ? ?";
    pub const MANA_THEME_SYNC: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 68 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 e0 00 00 00 fe ff ff ff 48 89 ce e8 ? ? ? ? 0f b6";
    pub const OVERLAY_RENDER: &str =
        "56 48 83 ec 30 48 89 ce 48 8b 44 24 60 48 89 44 24 28 4c 89";
    pub const RUST_ALLOC_HOOK: &str =
        "56 57 48 83 ec 28 48 89 d7 48 89 ce 48 8b 15 ed";

    // Message delete & MessageLogger UI hooks
    pub const PENDING_DELETE_RECORD: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 28 0a 00 00 48 8d ac 24 80 00 00 00 48 c7 85 a0 09 00 00 fe ff ff ff 4c 89 8d 60 09 00 00 4c 89 c7";
    pub const LOCAL_DELETE_APPLY: &str =
        "56 57 53 48 81 ec f0 00 00 00 4c 89 c7 48 89 d3 48 89 ce 48 89 54 24 30 4c 89 44 24 38 c6 44 24";
    pub const MESSAGE_ROW_RENDER: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 b8 a8 48 00";
    pub const BODY_COLORS_BUILD: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 78 0b 00 00 48 8d ac 24 80 00 00 00 44 0f 29 8d e0 0a 00 00 44 0f 29 85 d0 0a 00 00 0f 29 bd c0 0a 00 00 0f 29 b5 b0 0a 00 00 48 c7 85 a8 0a 00 00 fe ff ff ff 45 89 cc 48";
    pub const COZY_APPEND_BODY: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec e8 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 60 fe";
    pub const MESSAGE_CONTENT: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 28 06 00 00 48 8d ac 24 80 00 00 00 44 0f 29 95 90 05 00 00 44 0f 29 8d 80 05 00 00 44 0f 29 85 70 05 00 00 0f 29 bd 60 05 00 00 0f 29 b5 50 05 00 00 48 c7 85 48 05 00 00 fe ff ff ff 0f 28 f2";
    pub const MESSAGE_INNER_LAYOUT: &str =
        "55 41 56 56 57 53 48 81 ec 90 00 00 00 48 8d ac 24 80 00 00 00 0f 29 7d 00 0f 29 75 f0 48 c7 45 e8 fe ff ff ff 48 89 ce";
    pub const HOVER_BAR_2: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec b8 01 00 00 48 8d ac 24 80 00 00 00 0f 29 b5 20 01 00 00 48 c7 85 18 01 00 00 fe ff ff ff 48 89 ce 48 8b 02";
    pub const HOVER_BAR_CONTAINER: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 08 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 80 00 00 00 fe ff ff ff 44 89 c3 49 89 d6";
    pub const ARC_DIV_NEW: &str =
        "55 56 48 81 ec 38 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 b0 00 00 00 fe ff ff ff e8 ? ? ? ? 48 85 c0 74 0a";
    pub const ARC_DIV_PUSH_TEXT: &str =
        "55 48 81 ec a0 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 18 fe ff ff ff 48 8b 42 10 48 89 45 00 0f 10 02 0f 11 45 f0 48 8d 45 08 48 89 08 48 8d 55 c8 48 89 42 f8 c7 02 01 00 00 00 0f 10 45 ec 0f 11 42 04 48 8b 4d f8 48 89 4a 10 48 8b 4d 00 48 89 4a 18 c6 45 17 01 48 89 c1 e8 b0 97 01 01";
    pub const ARC_DIV_PUSH_DIV: &str =
        "55 56 48 81 ec 88 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 00 fe ff ff ff 48 89 d6 48 8d 45 f0 48 89 08 48 8d 4d d0 48 89 41 f8 c7 01 00 00 00 00 48 89 51 08 c6 45 ff 01 48 89 c1 e8 f2 96 01";
    pub const ARC_DIV_STYLE_MUT: &str =
        "56 48 83 ec 20 e8 c4 af eb 00 48 89 c6 48 8b 40 68 48 85 c0 74 0d 48 83 78 08 01 75 06 48 83 38";

    // Chrome, settings & context menu hooks
    pub const LAYER_HOST_RENDER: &str =
        "55 56 57 53 48 81 ec 28 03 00 00 48 8d ac 24 80 00 00 00 48 c7 85 a0 02 00 00 fe ff ff ff 48 8b 01 48 83 38 00 48 c7 00 00 00 00 00 0f 84 ? ? ? ? 4c 89 cf 48 89 ce 49 8b 40 18 48 8d 5d a0 48 89 d9";
    pub const WINDOW_CHROME_RENDER: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec a8 04 00 00 48 8d ac 24 80 00 00 00 48 c7 85 20 04 00 00 fe ff ff ff 4c 89 ce 4c 89 c3 49 89 d5 48 89 cf 48 81 c2 d8 02 00 00 4c 8d bd f0 01 00 00";
    pub const WINDOW_ROOT_RENDER: &str =
        "55 41 57 41 56 56 57 53 48 81 ec 38 02 00 00 48 8d ac 24 80 00 00 00 48 c7 85 b0 01 00 00 fe ff ff ff 4d 89 ce 4c 89 c3 48 89 d7 48 89 ce";
    pub const OPEN_CONTEXT_MENU: &str =
        "55 56 48 83 ec 68 48 8d 6c 24 60 48 c7 45 00 fe ff ff ff 48 89 ce 48 8d 45 f0 4c 89 00 4c 89 48 08 48 8b 0a 4c 69 42 10 20 02 00 00 4c 8b 4a 08 4d 01 c8 48 8d 55 c8 4c 89 0a 4c 89 4a 08 48 89 4a 10 4c 89 42 18 48 89 42 20 48 89 f1 e8 ? ?";
    pub const SETTINGS_SECTION: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 98 02 00 00 48 8d ac 24 80 00 00 00 48 c7 85 10 02 00 00 fe ff ff ff 4d 89 cd 4c 89 85 00 02 00 00";
    pub const SETTINGS_TITLE: &str =
        "56 48 83 ec 50 48 89 ce 0f b6 c2 48 8d 0d ? ? ? ?";
    pub const DEVELOPER_RENDER: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 28 02 00 00 48 8d ac 24 80 00 00 00 66 44 0f 7f 85 90 01 00 00 66 0f 7f bd 80 01 00 00 66 0f 7f b5 70 01 00 00 48 c7 85 68 01 00 00 fe ff ff ff 4c 89 cf 4c 89 c3 49 89 d6 48 89 8d b8 00 00 00 4c 8b 25 ? ? ? ? 49 8b 04 24 48 83 f8 01 0f 87";
    pub const LIST_CALL: &str =
        "e8 ? ? ? ? 90 48 8b 85 20 1b 00 00 4c 8b bd 28 1b 00 00 48 89 85 38 1d 00 00";

    // AccessKit UI hooks
    pub const ACCESSKIT_UPDATE: &str =
        "55 56 57 53 48 81 ec 28 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 a0 00 00 00 fe ff ff ff 48 8b 09 48 8b 81 80 19 00 00";
    pub const ACCESSKIT_ADAPTER_NEW: &str =
        "55 41 56 56 57 53 48 81 ec a0 05 00 00 48 8d ac 24 80 00 00 00 48 c7 85 18 05 00 00 fe ff ff ff 4c 89 cf 4c 89 c3 48 89";
    pub const GPUI_HANDLE_A11Y_ACTION: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 18 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 90 00 00 00 fe ff ff ff 4c 89 c3 48 89 95 80 00 00 00";

    // Video atlas sink hooks
    pub const ATLAS_UPLOAD: &str =
        "41 57 41 56 56 57 53 48 81 ec b0 00 00 00 4c 89 ce 48 89 cf 48 89 c8 45";
    pub const ATLAS_FREE_TILE: &str =
        "55 56 57 53 48 81 ec 38 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 b0 00 00 00 fe ff ff ff 8b 02 44 8b 42 04 4d 85 c0 74";
    pub const DIRECTX_RENDERER_DRAW: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 58 03 00 00 48 8d ac 24 80 00 00 00 66 44 0f 7f 8d";
    pub const GPUI_RENDER_SCENE: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 78 03 00 00 48 8d ac 24 80 00 00 00 48 c7 85 f0 02 00 00 fe ff ff ff 80 b9 16 16 00 00 00 74 07 31 c0";
    pub const MUTEX_UNLOCK_SLOW: &str =
        "41 57 41 56 41 54 56 57 55 53 48 83 ec 30 89 d5 48 89 cb 49 be 15 7c 4a 7f b9 79 37 9e 4c 0f af f1 4c 8b 3d ? ? ? ?";

    // Plugin UI hooks (2.0.102170)
    pub const MEMBER_ROW_CROWN_A: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 18 09 00 00 48 8d ac 24 80 00 00 00 0f 29 b5 80 08 00 00 48 c7 85 78 08 00 00 fe ff ff ff 4c 89 8d";
    pub const MEMBER_ROW_CROWN_B: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 08 09 00 00 48 8d ac 24 80 00 00 00 0f 29 b5 70 08 00 00 48 c7 85 68 08 00 00 fe ff ff ff 4c 89 8d";
    pub const EMOJI_FILTER: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec e8 00 00 00 48 8d ac 24 80 00 00 00 66 44 0f 7f 45 50 66 0f 7f 7d 40 66 0f 7f 75 30 48 c7 45 28 fe ff ff ff 4c 89 4d 00 4c";
    pub const ATTACHMENT_TILE: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec b8 02 00 00 48 8d ac 24 80 00 00 00 44 0f 29 85 20 02 00 00 0f 29 bd 10 02 00 00 0f 29 b5 00 02 00 00 48 c7 85 f8 01 00 00 fe ff ff ff 4c 89 8d e0";
    pub const ROW_EMBEDS_RENDER: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 b8 38 20 00 00 e8 ? ? ? ? 48 29";
    pub const ROW_ATTACHMENTS_A: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 18 01 00 00 48 8d ac 24 80 00 00 00 0f 29 b5 80 00 00 00 48 c7 45 78 fe ff ff ff 4c 89 cb 4c 89 c0";
    pub const ROW_ATTACHMENTS_B: &str =
        "56 57 48 81 ec d8 00 00 00 4c 89 c0 49 89 d0 48 89 ca 48 8b b1 e8 01 00";
    pub const COMPOSER_SEND_SLOT: &str =
        "55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 58 0c 00 00 48 8d ac 24 80 00 00 00 48 c7 85 d0 0b 00 00 fe ff ff ff 48 89 ce 45 8a 60 30 45 8b 68";
    pub const USER_PANEL_COG: &str =
        "55 41 57 41 56 56 57 53 48 81 ec e8 02 00 00 48 8d ac 24 80 00 00 00 0f 29 b5 50 02 00 00 48 c7 85 48 02 00 00 fe ff ff ff 45 89 ce 4c 89 c3";
    // Verified unique in 2.0.102170 `.text` at RVA 0x0be9_f2f0 (`sub_14BE9F2F0`).
    pub const CHANNEL_PERMS_OVERWRITES: &str =
        "41 57 41 56 41 55 41 54 56 57 55 53 48 83 ec 48 66 0f 7f 74 24 30 48 b8 ff ff ff ff ff 7f 3f 00";
    // Verified unique 80-byte sequence in 2.0.102170 `.text` at RVA 0x0cb9_ba90 (`sub_14CB9BA90`).
    pub const VALID_USER_STORE_LOOKUP: &str =
        "41 57 41 56 41 55 41 54 56 57 55 53 48 81 ec f8 00 00 00 66 44 0f 7f 84 24 e0 00 00 00 66 0f 7f bc 24 d0 00 00 00 66 0f 7f b4 24 c0 00 00 00 48 89 d3 48 89 ce 4c 89 44 24 28 48 8d 8a 90 3a 00 00 48 8d 54 24 28 e8 b5 ce ef ff 48 83 f8 01 75";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_wildcards_and_finds_only_unique_matches() {
        let pat = parse_pattern("55 48 ?? 89 ? E0").unwrap();
        assert_eq!(
            pat,
            vec![
                Some(0x55),
                Some(0x48),
                None,
                Some(0x89),
                None,
                Some(0xE0)
            ]
        );

        let buf = [0x90, 0x55, 0x48, 0xAA, 0x89, 0xBB, 0xE0, 0xC3];
        assert_eq!(scan_unique(&buf, &pat), Some(1));

        let dup = [0x55, 0x48, 0x01, 0x89, 0x02, 0xE0, 0x55, 0x48, 0x03, 0x89, 0x04, 0xE0];
        assert_eq!(scan_unique(&dup, &pat), None);
    }

    #[test]
    fn rejects_invalid_pattern_tokens() {
        assert!(parse_pattern("").is_err());
        assert!(parse_pattern("ZZ 48").is_err());
    }
}
