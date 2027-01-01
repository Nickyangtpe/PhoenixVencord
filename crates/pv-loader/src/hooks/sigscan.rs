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
