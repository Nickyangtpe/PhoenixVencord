//! Cross-version Discord Phoenix "No Access" gate bypass.
//!
//! Phoenix 2.0.101652 had a straightforward `desktop_access_gate_blocked`
//! string anchor and a `ClientAccessGate` reader that could be patched to
//! return 2 ("no gate"). Newer builds (tested statically against 2.0.101989)
//! evaluate access through experiment definitions instead. This module
//! implements the same structural approach as Vendicated/DiscordPhoenixPatcher
//! (reference-only; see `licenses/`): locate every present Phoenix app-access
//! experiment definition, find x64 RIP-relative references to those slots,
//! resolve the enclosing function via PE `.pdata` unwind records (following
//! chained unwind entries), and patch each evaluator to return `Some(true)`.
//!
//! On 2.0.101989 the experiment evaluators alone did not unlock the account
//! gate: the `ClientAccessGate` component byte is mapped by a leaf function
//! (`cmp cl, 0xff; mov eax, 2; cmovne eax, ecx; ret`) that turns `0xff`
//! (component absent) into `2` ("no gate") and otherwise passes 0/1 through to
//! the gate page and watchers. This module additionally locates that unique
//! 15-byte mapper in `.text` and rewrites it to `mov eax, 2; ret`, so every
//! consumer sees "no gate" even if the component still reports 0/1.
//!
//! Fail-closed rules:
//! - No present experiment, no evaluator reference, or a missing/ambiguous
//!   mapper signature is an error.
//! - Every patch target must resolve to a real function inside `.text`.
//! - Suspicious prologues (`0x00`/`0xCC`) and unexpected mapper bytes are
//!   rejected instead of overwritten.

use crate::detour::apply_patch;
use crate::embedded::memory::is_readable;
use crate::Image;
use pv_core::{pv_log, LogCategory, LogLevel};
use std::collections::HashSet;

/// Accessed from the host in the same order as the official patcher.
pub(crate) const EXPERIMENTS: [&str; 9] = [
    "2026-11-phoenix-app-access",
    "2026-12-phoenix-app-access",
    "2026-12-phoenix-app-access-desktop",
    "2027-01-phoenix-app-access",
    "2027-01-phoenix-app-access-desktop",
    "2027-02-phoenix-app-access",
    "2027-02-phoenix-app-access-desktop",
    "2027-03-phoenix-app-access",
    "2027-03-phoenix-app-access-desktop",
];

/// `mov al, 1; ret` — Rust `Option<bool>::Some(true)` in the low return byte.
pub(crate) const RETURN_TRUE: [u8; 3] = [0xB0, 0x01, 0xC3];

/// Phoenix 2.0.101989 `ClientAccessGate` byte -> route state mapper:
/// `cmp cl, 0xff; movzx ecx, cl; mov eax, 2; cmovne eax, ecx; ret`.
/// The value `2` means "no gate"; any other value selects the gate page.
pub(crate) const GATE_MAPPER_PATTERN: [u8; 15] = [
    0x80, 0xF9, 0xFF, 0x0F, 0xB6, 0xC9, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x0F, 0x45, 0xC1, 0xC3,
];

/// `mov eax, 2; ret` — always report "no gate" (normal route page).
pub(crate) const RETURN_NO_GATE: [u8; 6] = [0xB8, 0x02, 0x00, 0x00, 0x00, 0xC3];

#[derive(Debug)]
pub(crate) struct ExperimentGate {
    pub(crate) experiments: Vec<&'static str>,
    pub(crate) evaluators: Vec<u32>,
}

#[derive(Clone, Copy)]
struct Segment {
    rva: usize,
    size: usize,
    address: u64,
}

impl Segment {
    fn end(&self) -> u64 {
        self.address + self.size as u64
    }
}

fn read_u32(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

fn read_u64(data: &[u8], offset: usize) -> Option<u64> {
    let bytes = data.get(offset..offset.checked_add(8)?)?;
    Some(u64::from_le_bytes(bytes.try_into().ok()?))
}

fn has_length(data: &[u8], offset: usize, length: usize) -> bool {
    matches!(read_u32(data, offset + 8), Some(v) if v as usize == length)
        && matches!(read_u32(data, offset + 12), Some(0))
}

fn has_small_length(data: &[u8], offset: usize) -> bool {
    match (read_u32(data, offset + 8), read_u32(data, offset + 12)) {
        (Some(length), Some(0)) => length > 0 && length <= 256,
        _ => false,
    }
}

fn find_all_offsets(haystack: &[u8], needle: &[u8]) -> Vec<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return Vec::new();
    }
    let first = needle[0];
    let last_start = haystack.len() - needle.len();
    let mut out = Vec::new();
    let mut offset = 0usize;
    while offset <= last_start {
        match haystack[offset..=last_start].iter().position(|&b| b == first) {
            Some(found) => {
                let candidate = offset + found;
                if &haystack[candidate..candidate + needle.len()] == needle {
                    out.push(candidate);
                }
                offset = candidate + 1;
            }
            None => break,
        }
    }
    out
}

fn section_bytes(image: &Image, rva: usize, size: usize) -> &[u8] {
    image.bytes_raw_base(image.base + rva, size)
}

fn experiment_slots(image: &Image, experiment: &str) -> Result<HashSet<u64>, String> {
    let needle = experiment.as_bytes();
    let rodata = image.bytes(image.rdata.va as u32, image.rdata.size);
    let rodata_address = image.base as u64 + image.rdata.va as u64;
    let strings: HashSet<u64> = find_all_offsets(rodata, needle)
        .into_iter()
        .map(|offset| rodata_address + offset as u64)
        .collect();
    if strings.is_empty() {
        return Err(format!("experiment {experiment} not present"));
    }

    let segments: Vec<Segment> = image
        .sections
        .iter()
        .filter(|section| !section.executable && section.size > 0)
        .map(|section| Segment {
            rva: section.va,
            size: section.size,
            address: image.base as u64 + section.va as u64,
        })
        .collect();

    let mut slots: HashSet<u64> = HashSet::new();
    for segment in &segments {
        if segment.size < 16 {
            continue;
        }
        let data = section_bytes(image, segment.rva, segment.size);
        let alignment = ((8 - (segment.address % 8)) % 8) as usize;
        let mut offset = alignment;
        while offset + 16 <= segment.size {
            if has_length(data, offset, needle.len()) {
                if let Some(pointer) = read_u64(data, offset) {
                    if strings.contains(&pointer) {
                        slots.insert(segment.address + offset as u64);
                    }
                }
            }
            offset += 8;
        }
    }
    if slots.is_empty() {
        return Err(format!("experiment {experiment} table not found"));
    }

    // Slice fields (e.g. treatment values) may precede the name slice.
    let rodata_end = rodata_address + rodata.len() as u64;
    let image_end = segments
        .iter()
        .map(Segment::end)
        .chain(std::iter::once(rodata_end))
        .max()
        .unwrap_or(rodata_end);
    let is_data_pointer = |pointer: u64| pointer >= rodata_address && pointer < image_end;

    let raw_slots: Vec<u64> = slots.iter().copied().collect();
    for slot in raw_slots {
        let Some(segment) = segments
            .iter()
            .find(|segment| slot >= segment.address && slot < segment.end())
        else {
            continue;
        };
        let data = section_bytes(image, segment.rva, segment.size);
        let slot_offset = (slot - segment.address) as usize;
        for step in 1..=2usize {
            let Some(back) = step.checked_mul(16) else {
                break;
            };
            let Some(previous) = slot_offset.checked_sub(back) else {
                break;
            };
            if !has_small_length(data, previous) {
                break;
            }
            let pointer = read_u64(data, previous).unwrap_or(0);
            if !is_data_pointer(pointer) {
                break;
            }
            slots.insert(segment.address + previous as u64);
        }
    }

    // Some builds reach the experiment definition through a pointer table;
    // follow one level of indirection so the reference scan sees those loads.
    let definitions = slots.clone();
    for segment in &segments {
        if segment.size < 8 {
            continue;
        }
        let data = section_bytes(image, segment.rva, segment.size);
        let alignment = ((8 - (segment.address % 8)) % 8) as usize;
        let mut offset = alignment;
        while offset + 8 <= segment.size {
            if let Some(pointer) = read_u64(data, offset) {
                if definitions.contains(&pointer) {
                    slots.insert(segment.address + offset as u64);
                }
            }
            offset += 8;
        }
    }

    Ok(slots)
}

enum FindError {
    NoBoundary,
    Outside(String),
    Other(String),
}

fn primary_x64(
    image: &Image,
    mut begin: u32,
    mut end: u32,
    mut unwind: u32,
) -> Result<(u32, u32), FindError> {
    let mut visited = HashSet::new();
    loop {
        if !visited.insert(unwind) {
            return Err(FindError::Other("cyclic x64 unwind chain".into()));
        }
        let info = image
            .read_rva(unwind, 4)
            .ok_or_else(|| FindError::Other("x64 unwind info outside section".into()))?;
        if (info[0] >> 3) != 4 {
            return Ok((begin, end));
        }
        let chain_offset = 4u32
            .checked_add((((info[2] as u32) + 1) & !1) * 2)
            .ok_or_else(|| FindError::Other("x64 chain offset overflow".into()))?;
        let chain_rva = unwind
            .checked_add(chain_offset)
            .ok_or_else(|| FindError::Other("x64 chain rva overflow".into()))?;
        let chained = image
            .read_rva(chain_rva, 12)
            .ok_or_else(|| FindError::Other("x64 chained unwind outside section".into()))?;
        begin = u32::from_le_bytes(chained[0..4].try_into().unwrap());
        end = u32::from_le_bytes(chained[4..8].try_into().unwrap());
        unwind = u32::from_le_bytes(chained[8..12].try_into().unwrap());
    }
}

fn tiny_leaf_stub_start(
    image: &Image,
    reference_start: u32,
    reference_end: u32,
    patch_size: u32,
) -> Option<u32> {
    let code = image.bytes(image.text.va as u32, image.text.size);
    let text_va = image.text.va as u32;
    if reference_start < text_va || reference_end < reference_start {
        return None;
    }
    let ref_offset = (reference_start - text_va) as usize;
    let ref_end_offset = (reference_end - text_va) as usize;
    if ref_offset >= code.len() || ref_end_offset > code.len() {
        return None;
    }
    let mut begin = ref_offset;
    while begin > 0 && ref_offset - begin < 64 && code[begin - 1] != 0xCC {
        begin -= 1;
    }
    let mut end = ref_end_offset;
    while end < code.len() && end - ref_end_offset < 64 && code[end] != 0xCC {
        end += 1;
    }
    if (begin > 0 && code[begin - 1] != 0xCC)
        || end >= code.len()
        || code[end] != 0xCC
        || end.saturating_sub(begin) < patch_size as usize
    {
        return None;
    }
    Some(text_va + begin as u32)
}

fn find_function_for_reference(
    image: &Image,
    reference_start: u32,
    reference_end: u32,
    patch_size: u32,
) -> Result<u32, String> {
    let text_va = image.text.va as u32;
    let text_end = text_va
        .checked_add(image.text.size as u32)
        .ok_or_else(|| "text range overflow".to_string())?;
    let lookup = (|| -> Result<u32, FindError> {
        let index = image
            .pdata_functions
            .partition_point(|entry| entry.0 <= reference_start);
        if index == 0 {
            return Err(FindError::NoBoundary);
        }
        let (mut begin, mut end, unwind) = image.pdata_functions[index - 1];
        if reference_end > end {
            return Err(FindError::NoBoundary);
        }
        if unwind != 0 {
            (begin, end) = primary_x64(image, begin, end, unwind)?;
        }
        if begin < text_va
            || end > text_end
            || begin.checked_add(patch_size).is_none_or(|v| v > end)
        {
            return Err(FindError::Outside(format!(
                "reference at {reference_start:#x} is outside a patchable function"
            )));
        }
        Ok(begin)
    })();

    match lookup {
        Ok(begin) => Ok(begin),
        Err(FindError::NoBoundary) => tiny_leaf_stub_start(image, reference_start, reference_end, patch_size)
            .ok_or_else(|| format!("reference at {reference_start:#x} has no function boundary")),
        Err(FindError::Outside(message)) | Err(FindError::Other(message)) => Err(message),
    }
}

/// Locates all evaluator function entry RVAs for every present Phoenix
/// app-access experiment. Fails closed when no experiment or evaluator exists.
pub(crate) fn locate_experiment_evaluators(image: &Image) -> Result<ExperimentGate, String> {
    let mut experiments = Vec::new();
    let mut union_slots: HashSet<u64> = HashSet::new();

    for experiment in EXPERIMENTS {
        match experiment_slots(image, experiment) {
            Ok(slots) => {
                experiments.push(experiment);
                union_slots.extend(slots);
            }
            Err(_) => {
                // Builds older than an experiment simply do not carry it.
                continue;
            }
        }
    }

    if experiments.is_empty() {
        pv_log!(
            LogCategory::AccessGate,
            LogLevel::Warn,
            "pv-loader/access_gate",
            "no Phoenix host experiment present ({})",
            EXPERIMENTS.join(" or ")
        );
        return Err(format!(
            "no Phoenix host experiment present ({})",
            EXPERIMENTS.join(" or ")
        ));
    }
    pv_log!(
        LogCategory::AccessGate,
        LogLevel::Debug,
        "pv-loader/access_gate",
        "found {} experiment(s) and {} slot(s)",
        experiments.len(),
        union_slots.len()
    );

    let text = image.bytes(image.text.va as u32, image.text.size);
    let text_address = image.base as u64 + image.text.va as u64;
    let mut evaluators: Vec<u32> = Vec::new();
    let max_index = text.len().saturating_sub(6);
    for index in 1..=max_index {
        let opcode = text[index];
        if opcode != 0x8B && opcode != 0x8D {
            continue;
        }
        let prefix = text[index - 1];
        if prefix != 0x48 && prefix != 0x4C {
            continue;
        }
        if (text[index + 1] & 0xC7) != 0x05 {
            continue;
        }
        let displacement = i32::from_le_bytes(text[index + 2..index + 6].try_into().unwrap()) as i64;
        let instruction_address = text_address + (index - 1) as u64;
        let Some(target) = (instruction_address as i64).checked_add(7 + displacement) else {
            continue;
        };
        if target < 0 || !union_slots.contains(&(target as u64)) {
            continue;
        }
        let reference_start = image.text.va as u32 + (index - 1) as u32;
        let reference_end = reference_start + 7;
        let evaluator = find_function_for_reference(
            image,
            reference_start,
            reference_end,
            RETURN_TRUE.len() as u32,
        )?;
        if !evaluators.contains(&evaluator) {
            evaluators.push(evaluator);
        }
    }
    evaluators.sort_unstable();

    if evaluators.is_empty() {
        pv_log!(
            LogCategory::AccessGate,
            LogLevel::Warn,
            "pv-loader/access_gate",
            "no evaluator references found for experiments={}",
            experiments.join(",")
        );
        return Err(format!(
            "no Phoenix host function references {}",
            experiments.join(" or ")
        ));
    }
    pv_log!(
        LogCategory::AccessGate,
        LogLevel::Info,
        "pv-loader/access_gate",
        "located {} evaluator(s) for experiments={}: {}",
        evaluators.len(),
        experiments.join(","),
        evaluators
            .iter()
            .map(|r| format!("{r:#x}"))
            .collect::<Vec<_>>()
            .join(",")
    );
    Ok(ExperimentGate {
        experiments,
        evaluators,
    })
}

/// Locates and patches every evaluator to return `Some(true)`.
pub(crate) fn apply_experiment_bypass(
    image: &Image,
) -> Result<ExperimentGate, String> {
    let gate = locate_experiment_evaluators(image)?;
    let mut patched = 0usize;
    let mut already = 0usize;
    for rva in &gate.evaluators {
        let target = image.base + *rva as usize;
        if !is_readable(target, RETURN_TRUE.len()) {
            pv_log!(
                LogCategory::AccessGate,
                LogLevel::Error,
                "pv-loader/access_gate",
                "evaluator {rva:#x} is not readable"
            );
            return Err(format!("evaluator {rva:#x} is not readable"));
        }
        let current = unsafe { std::slice::from_raw_parts(target as *const u8, RETURN_TRUE.len()) };
        if current == RETURN_TRUE {
            already += 1;
            continue;
        }
        if matches!(current[0], 0x00 | 0xCC) {
            pv_log!(
                LogCategory::AccessGate,
                LogLevel::Error,
                "pv-loader/access_gate",
                "refusing suspicious evaluator prologue at {rva:#x}"
            );
            return Err(format!(
                "refusing to patch suspicious evaluator prologue at {rva:#x}: {}",
                current
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            ));
        }
        apply_patch(target, &RETURN_TRUE)?;
        patched += 1;
        pv_log!(
            LogCategory::AccessGate,
            LogLevel::Debug,
            "pv-loader/access_gate",
            "patched evaluator {rva:#x} -> return Some(true)"
        );
    }
    pv_log!(
        LogCategory::AccessGate,
        LogLevel::Info,
        "pv-loader/access_gate",
        "experiment bypass complete patched={patched} already={already} total={}",
        gate.evaluators.len()
    );
    Ok(gate)
}

/// Locates the leaf `ClientAccessGate` byte mapper in `.text`. Fails closed
/// when the signature is missing or ambiguous.
pub(crate) fn locate_gate_mapper(image: &Image) -> Result<u32, String> {
    let text = image.bytes(image.text.va as u32, image.text.size);
    let hits = find_all_offsets(text, &GATE_MAPPER_PATTERN);
    pv_log!(
        LogCategory::AccessGate,
        LogLevel::Debug,
        "pv-loader/access_gate",
        "gate mapper signature hits={}",
        hits.len()
    );
    match hits.as_slice() {
        [] => Err("access-gate mapper signature not found in .text".into()),
        [only] => Ok(image.text.va as u32 + *only as u32),
        many => Err(format!(
            "access-gate mapper signature is ambiguous ({} hits: {})",
            many.len(),
            many.iter()
                .take(4)
                .map(|offset| format!("{:#x}", image.text.va as u32 + *offset as u32))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Rewrites the mapper to always return `2` (normal route page, no gate).
pub(crate) fn apply_gate_mapper_bypass(image: &Image) -> Result<u32, String> {
    let rva = locate_gate_mapper(image)?;
    let target = image.base + rva as usize;
    if !is_readable(target, GATE_MAPPER_PATTERN.len()) {
        return Err(format!("access-gate mapper {rva:#x} is not readable"));
    }
    let current = unsafe {
        std::slice::from_raw_parts(target as *const u8, GATE_MAPPER_PATTERN.len())
    };
    if current != GATE_MAPPER_PATTERN {
        pv_log!(
            LogCategory::AccessGate,
            LogLevel::Error,
            "pv-loader/access_gate",
            "refusing to patch mapper at {rva:#x}: unexpected bytes"
        );
        return Err(format!(
            "refusing to patch access-gate mapper at {rva:#x}: unexpected bytes {}",
            current
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }
    apply_patch(target, &RETURN_NO_GATE)?;
    pv_log!(
        LogCategory::AccessGate,
        LogLevel::Info,
        "pv-loader/access_gate",
        "patched gate mapper {rva:#x} -> mov eax,2; ret"
    );
    Ok(rva)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_u32(buf: &mut [u8], offset: usize, value: u32) {
        buf[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn write_u64(buf: &mut [u8], offset: usize, value: u64) {
        buf[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }

    fn put_section(buf: &mut [u8], table: usize, index: usize, name: &[u8], va: u32, size: u32, chars: u32) {
        let offset = table + index * 40;
        buf[offset..offset + name.len()].copy_from_slice(name);
        write_u32(buf, offset + 8, size); // VirtualSize
        write_u32(buf, offset + 12, va);
        write_u32(buf, offset + 16, size); // SizeOfRawData
        write_u32(buf, offset + 20, va); // PointerToRawData (synthetic flat image)
        write_u32(buf, offset + 36, chars);
    }

    /// Builds a tiny synthetic mapped PE image with one app-access experiment
    /// definition in `.data` and one RIP-relative reference in `.text`.
    fn build_test_image(chained: bool) -> Vec<u8> {
        let mut buf = vec![0u8; 0x8000];
        buf[0..2].copy_from_slice(b"MZ");
        write_u32(&mut buf, 0x3C, 0x80);
        buf[0x80..0x84].copy_from_slice(b"PE\0\0");
        buf[0x84..0x86].copy_from_slice(&0x8664u16.to_le_bytes());
        buf[0x86..0x88].copy_from_slice(&4u16.to_le_bytes());
        buf[0x94..0x96].copy_from_slice(&0xF0u16.to_le_bytes());
        let opt = 0x98usize;
        buf[opt..opt + 2].copy_from_slice(&0x20Bu16.to_le_bytes());
        let table = opt + 0xF0;
        put_section(&mut buf, table, 0, b".text", 0x1000, 0x200, 0x6000_0020);
        put_section(&mut buf, table, 1, b".rdata", 0x2000, 0x400, 0x4000_0040);
        put_section(&mut buf, table, 2, b".data", 0x3000, 0x400, 0xC000_0040);
        put_section(&mut buf, table, 3, b".pdata", 0x4000, 12, 0x4000_0040);

        let base = buf.as_ptr() as u64;
        let experiment = b"2026-11-phoenix-app-access";
        let string_rva = 0x2010usize;
        buf[string_rva..string_rva + experiment.len()].copy_from_slice(experiment);

        // Slice { ptr: string, len: experiment.len() } at .data+0.
        write_u64(&mut buf, 0x3000, base + string_rva as u64);
        write_u32(&mut buf, 0x3008, experiment.len() as u32);
        write_u32(&mut buf, 0x300C, 0);
        // One level of pointer indirection at .data+0x20.
        write_u64(&mut buf, 0x3020, base + 0x3000);

        // Function at .text+0x100 with a `mov rax, [rip+disp]` reference.
        let func_off = 0x100usize;
        buf[0x1000 + func_off..0x1000 + func_off + 6]
            .copy_from_slice(&[0x55, 0x48, 0x89, 0xE5, 0x48, 0x83]);
        let ref_off = 0x120usize;
        let pc = base + 0x1000 + ref_off as u64;
        let target = base + 0x3000;
        let disp = (target as i64 - (pc as i64 + 7)) as i32;
        buf[0x1000 + ref_off..0x1000 + ref_off + 2].copy_from_slice(&[0x48, 0x8B]);
        buf[0x1000 + ref_off + 2] = 0x05;
        buf[0x1000 + ref_off + 3..0x1000 + ref_off + 7].copy_from_slice(&disp.to_le_bytes());

        // .pdata entry at 0x4000.
        write_u32(&mut buf, 0x4000, 0x1100);
        write_u32(&mut buf, 0x4004, if chained { 0x1300 } else { 0x1140 });
        write_u32(&mut buf, 0x4008, 0x2080);

        if chained {
            // Chain info at 0x2080: version 1, UNW_FLAG_CHAININFO (4).
            buf[0x2080] = 0x21;
            buf[0x2081] = 0;
            buf[0x2082] = 0;
            buf[0x2083] = 0;
            // Chained runtime function at unwind+4 (0x2084).
            write_u32(&mut buf, 0x2084, 0x1080);
            write_u32(&mut buf, 0x2088, 0x1140);
            write_u32(&mut buf, 0x208C, 0x20A0);
            buf[0x20A0] = 0x01; // primary non-chained unwind info
        } else {
            buf[0x2080] = 0x01;
        }
        buf
    }

    #[test]
    fn locates_experiment_evaluator_and_follows_pointer_table() {
        let buf = build_test_image(false);
        let image = Image::parse(buf.as_ptr() as usize).unwrap();
        let slots = experiment_slots(&image, "2026-11-phoenix-app-access").unwrap();
        let base = buf.as_ptr() as u64;
        assert!(slots.contains(&(base + 0x3000)));
        assert!(slots.contains(&(base + 0x3020)));

        let gate = locate_experiment_evaluators(&image).unwrap();
        assert_eq!(gate.experiments, vec!["2026-11-phoenix-app-access"]);
        assert_eq!(gate.evaluators, vec![0x1100]);
    }

    #[test]
    fn follows_x64_chained_unwind_to_primary_function() {
        let buf = build_test_image(true);
        let image = Image::parse(buf.as_ptr() as usize).unwrap();
        let gate = locate_experiment_evaluators(&image).unwrap();
        assert_eq!(gate.evaluators, vec![0x1080]);
    }

    #[test]
    fn fails_closed_when_no_experiment_is_present() {
        let mut buf = build_test_image(false);
        // Overwrite the experiment string so it no longer matches.
        let experiment = b"2026-11-phoenix-app-access";
        buf[0x2010..0x2010 + experiment.len()].fill(b'x');
        let image = Image::parse(buf.as_ptr() as usize).unwrap();
        let err = locate_experiment_evaluators(&image).unwrap_err();
        assert!(err.contains("no Phoenix host experiment present"), "{err}");
    }

    #[test]
    fn patches_evaluator_to_return_true() {
        let mut buf = build_test_image(false);
        let image = Image::parse(buf.as_mut_ptr() as usize).unwrap();
        apply_experiment_bypass(&image).unwrap();
        assert_eq!(&buf[0x1100..0x1103], &RETURN_TRUE);
    }

    #[test]
    fn patches_unique_gate_mapper_to_return_no_gate() {
        let mut buf = build_test_image(false);
        let mapper_off = 0x1180usize;
        buf[mapper_off..mapper_off + GATE_MAPPER_PATTERN.len()]
            .copy_from_slice(&GATE_MAPPER_PATTERN);
        let image = Image::parse(buf.as_mut_ptr() as usize).unwrap();
        assert_eq!(locate_gate_mapper(&image).unwrap(), 0x1180);
        assert_eq!(apply_gate_mapper_bypass(&image).unwrap(), 0x1180);
        assert_eq!(&buf[mapper_off..mapper_off + RETURN_NO_GATE.len()], &RETURN_NO_GATE);
        // Trailing bytes of the original leaf function stay untouched.
        assert_eq!(
            &buf[mapper_off + RETURN_NO_GATE.len()..mapper_off + GATE_MAPPER_PATTERN.len()],
            &GATE_MAPPER_PATTERN[RETURN_NO_GATE.len()..]
        );
    }

    #[test]
    fn fails_closed_on_missing_or_ambiguous_gate_mapper() {
        let buf = build_test_image(false);
        let image = Image::parse(buf.as_ptr() as usize).unwrap();
        let err = locate_gate_mapper(&image).unwrap_err();
        assert!(err.contains("not found"), "{err}");

        let mut dup = build_test_image(false);
        for off in [0x1180usize, 0x11A0usize] {
            dup[off..off + GATE_MAPPER_PATTERN.len()].copy_from_slice(&GATE_MAPPER_PATTERN);
        }
        let image = Image::parse(dup.as_ptr() as usize).unwrap();
        let err = locate_gate_mapper(&image).unwrap_err();
        assert!(err.contains("ambiguous"), "{err}");
        assert!(apply_gate_mapper_bypass(&image).is_err());
    }
}
