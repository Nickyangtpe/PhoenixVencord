//! Hover bar, message inner layout, and inline edit rendering detours for MessageLogger.

use super::*;

pub fn last_hovered_message_id() -> u64 {
    LAST_HOVERED_MSG_ID.load(Ordering::Acquire)
}

pub(super) unsafe fn read_msg_id_at(ptr: usize, offset: usize) -> u64 {
    if ptr < 0x10000 || offset == 0 || !is_readable(ptr + offset, 8) {
        return 0;
    }
    std::ptr::read_unaligned((ptr + offset) as *const u64)
}

pub(super) unsafe fn build_inline_edits_column(
    b: &Builders,
    msg_id: u64,
    mark: &MessageMark,
    use_overlay: bool,
) -> AnySlot {
    let edit_color = if mark.deleted && !mark.highlight_hidden && !use_overlay {
        Hsla::rgb(DELETED_TEXT_RGB, 0.78)
    } else {
        Hsla::rgb(EDITED_HISTORY_RGB, EDITED_HISTORY_ALPHA)
    };
    let tag_color = if mark.deleted && !mark.highlight_hidden && !use_overlay {
        Hsla::rgb(DELETED_TEXT_RGB, 0.62)
    } else {
        Hsla::rgb(EDITED_HISTORY_RGB, 0.50)
    };

    let mut lines: Vec<AnySlot> = Vec::with_capacity(mark.edit_history.len());
    for edit in &mark.edit_history {
        let mut line_st = Style::row();
        line_st.align = Some(style::ALIGN_CENTER);
        line_st.gap = Some(4.0);
        line_st.width = Some(style::Length::Fraction(1.0));
        line_st.padding = Some([1.0, 0.0, 1.0, 0.0]);
        if mark.deleted && !use_overlay {
            line_st.font_weight = Some(style::WEIGHT_LIGHT);
        }

        let edit_click_key = alloc_edit_click_key(msg_id);
        let content_txt = build_text(b, &edit.content, edit_color, 14.0);
        // Localized "(edited)" tag from the shared i18n module.
        let edited_tag = build_text(
            b,
            crate::embedded::i18n::tr_ml_edited_tag(),
            tag_color,
            10.5,
        );
        // Keep `content_txt` in its own container and make the `(edited)` tag clickable
        // via `KEY_ML_EDIT_HISTORY_BASE` (dispatched in `message_logger_ui::handle_click_key`).
        let clickable_tag = b.div_box(
            Some(false),
            None,
            Some((edit_click_key, "ml_inline_edit")),
            vec![edited_tag],
        );
        lines.push(b.div_box(
            Some(false),
            Some(&line_st),
            None,
            vec![content_txt, clickable_tag],
        ));
    }

    let mut col_st = Style::column();
    col_st.width = Some(style::Length::Fraction(1.0));
    col_st.padding = Some([0.0, 0.0, 2.0, 0.0]);
    b.div_box(Some(true), Some(&col_st), None, lines)
}

unsafe fn build_hover_clear_button(b: &Builders, msg_id: u64) -> AnySlot {
    let mut btn_st = Style::row();
    btn_st.align = Some(style::ALIGN_CENTER);
    btn_st.padding = Some([3.0, 8.0, 3.0, 8.0]);
    btn_st.radius = Some(4.0);
    btn_st.background = Some(Hsla::rgb(0x2B2D31, 0.96));
    btn_st.border = Some((1.0, Hsla::rgb(DELETED_TEXT_RGB, 0.45)));
    let label = build_text(
        b,
        crate::embedded::i18n::tr_ml_clear_history(),
        Hsla::rgb(DELETED_TEXT_RGB, 0.98),
        12.0,
    );
    let click_key = alloc_hover_clear_key(msg_id);
    b.div_box(
        Some(false),
        Some(&btn_st),
        Some((click_key, "ml_hover_clear")),
        vec![label],
    )
}

type MessageContentFn = unsafe extern "C" fn(
    usize,
    usize,
    f32,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
) -> usize;

#[allow(clippy::too_many_arguments)]
pub(super) unsafe extern "C" fn message_content_detour(
    msg_ptr: usize,
    ctx_ptr: usize,
    a3: f32,
    a4: usize,
    a5: usize,
    a6: usize,
    a7: usize,
    a8: usize,
    a9: usize,
    a10: usize,
    a11: usize,
    a12: usize,
    a13: usize,
    a14: usize,
) -> usize {
    let tramp = MESSAGE_CONTENT_TRAMP.load(Ordering::Acquire);
    let orig: MessageContentFn = std::mem::transmute(tramp);

    let prof = build::current();
    let msg_id = read_msg_id_at(msg_ptr, prof.message_content_msg_id_offset);
    let mc_hit = MESSAGE_CONTENT_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    if mc_hit <= 8 {
        crate::abi_log(format!(
            "[ml-ui] message_content #{mc_hit} msg_ptr={msg_ptr:#x} msg_id={msg_id}"
        ));
    }
    pv_log!(
        LogCategory::MessageLogger,
        LogLevel::Trace,
        "pv-loader/message_logger_ui",
        "message_content #{mc_hit} msg_ptr={msg_ptr:#x} msg_id={msg_id} ctx={ctx_ptr:#x}"
    );
    let tint_mode = lookup_mark(msg_id).and_then(|(cfg, mark)| {
        if mark.deleted && cfg.delete_style != "overlay" && !cfg.collapse_deleted {
            Some(if mark.highlight_hidden {
                DELETED_MUTED_GRAY_RGB
            } else {
                DELETED_TEXT_RGB
            })
        } else {
            None
        }
    });

    if let Some(base_rgb) = tint_mode {
        if ctx_ptr > 0x10000 && !prof.ctx_text_color_offsets.is_empty() {
            let is_gray = base_rgb == DELETED_MUTED_GRAY_RGB;
            let mut saved: Vec<(usize, u32)> = Vec::with_capacity(prof.ctx_text_color_offsets.len());
            for &off in prof.ctx_text_color_offsets {
                let addr = ctx_ptr.wrapping_add(off);
                if is_writable(addr, 4) {
                    let orig_col = std::ptr::read_unaligned(addr as *const u32);
                    saved.push((addr, orig_col));
                    let rgb = if off == 0xd54 && !is_gray {
                        DELETED_ACCENT_RGB
                    } else {
                        base_rgb
                    };
                    let tinted = replace_rgb_keep_alpha(orig_col, rgb);
                    std::ptr::write_unaligned(addr as *mut u32, tinted);
                }
            }
            let ret = orig(msg_ptr, ctx_ptr, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14);
            for (addr, orig_col) in &saved {
                std::ptr::write_unaligned(*addr as *mut u32, *orig_col);
            }
            let n = DELETED_COLOR_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
            if n <= 10 {
                let summary: Vec<String> = saved
                    .iter()
                    .zip(prof.ctx_text_color_offsets.iter())
                    .map(|((_, c), off)| format!("{off:#x}={c:#010x}"))
                    .collect();
                crate::abi_log(format!(
                    "[ml-ui] tinted message_content msg_id={msg_id} mode={} orig=[{}] (#{n})",
                    if is_gray { "gray" } else { "red" },
                    summary.join(",")
                ));
                pv_log!(
                    LogCategory::MessageLogger,
                    LogLevel::Debug,
                    "pv-loader/message_logger_ui",
                    "tinted message_content msg_id={msg_id} mode={} offsets={} (#{n})",
                    if is_gray { "gray" } else { "red" },
                    summary.join(",")
                );
            }
            return ret;
        }
    }

    orig(msg_ptr, ctx_ptr, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14)
}

pub(super) type DivMutFn = unsafe extern "C" fn(usize) -> usize;
type VecPushAnyFn = unsafe extern "C" fn(usize, *const AnySlot);
type MessageInnerLayoutFn = unsafe extern "C" fn(usize, usize) -> usize;

pub(super) unsafe extern "C" fn message_inner_layout_detour(sret_div: usize, args_ptr: usize) -> usize {
    let tramp = INNER_LAYOUT_TRAMP.load(Ordering::Acquire);
    let orig: MessageInnerLayoutFn = std::mem::transmute(tramp);
    let ret = orig(sret_div, args_ptr);

    let prof = build::current();
    let base = BASE_ADDR.load(Ordering::Relaxed) as usize;
    if base == 0 || prof.rva_div_mut == 0 || prof.rva_vec_push_any == 0 || !is_readable(args_ptr, 0x40) {
        return ret;
    }
    let msg_ptr = std::ptr::read_unaligned((args_ptr + 0x08) as *const usize);
    let msg_id = read_msg_id_at(msg_ptr, prof.message_content_msg_id_offset);
    let il_hit = INNER_LAYOUT_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    if il_hit <= 8 {
        let f0 = std::ptr::read_unaligned(args_ptr as *const usize);
        let f0_byte = if f0 > 0x10000 && is_readable(f0, 1) {
            *(f0 as *const u8) as i32
        } else {
            -1
        };
        let msg_id_28 = read_msg_id_at(
            std::ptr::read_unaligned((args_ptr + 0x28) as *const usize),
            prof.message_content_msg_id_offset,
        );
        crate::abi_log(format!(
            "[ml-ui] inner_layout #{il_hit} f0_byte={f0_byte} msg_ptr+08={msg_ptr:#x} id@08={msg_id} id@28={msg_id_28}"
        ));
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Trace,
            "pv-loader/message_logger_ui",
            "inner_layout #{il_hit} f0_byte={f0_byte} msg_id={msg_id} id@28={msg_id_28}"
        );
    }
    let Some((cfg, mark)) = lookup_mark(msg_id) else {
        return ret;
    };
    if !cfg.inline_edits || mark.edit_history.is_empty() {
        return ret;
    }
    if !is_readable(sret_div, 8) || std::ptr::read_unaligned(sret_div as *const usize) < 0x10000 {
        return ret;
    }

    let b = Builders::from_base(base);
    let use_overlay = mark.deleted && !mark.highlight_hidden && cfg.delete_style == "overlay";
    let edits_slot = build_inline_edits_column(&b, msg_id, &mark, use_overlay);

    let div_mut: DivMutFn = std::mem::transmute(base + prof.rva_div_mut);
    let vec_push_any: VecPushAnyFn = std::mem::transmute(base + prof.rva_vec_push_any);
    let div_inner = div_mut(sret_div);
    if div_inner < 0x10000 || !is_writable(div_inner + 0xb0, 0x28) {
        return ret;
    }

    // Inline children vec: `cap` at `+0xd0` decides whether `+0xb8` is a length.
    let orig_cap = std::ptr::read_unaligned((div_inner + CHILDREN_CAP_OFFSET) as *const usize);
    let orig_len = if orig_cap >= 2 {
        std::ptr::read_unaligned((div_inner + CHILDREN_LEN_OFFSET) as *const usize)
    } else {
        // cap < 2: the element is stored inline and `+0xb8` is element data; push appends it
        // as the last child, which is already the right order (before nothing).
        0
    };
    // `vec_push_any` takes the `DivInner*` base (not `&children`), so pass `div_inner`, not `div_inner + 0xb0`.
    vec_push_any(div_inner, &edits_slot as *const AnySlot);
    let new_cap = std::ptr::read_unaligned((div_inner + CHILDREN_CAP_OFFSET) as *const usize);
    let new_ptr = std::ptr::read_unaligned((div_inner + CHILDREN_VEC_OFFSET) as *const usize);
    let new_len = if new_cap >= 2 {
        std::ptr::read_unaligned((div_inner + CHILDREN_LEN_OFFSET) as *const usize)
    } else {
        0
    };
    if orig_cap >= 2
        && new_cap >= 2
        && new_len == orig_len + 1
        && orig_len >= 1
        && new_ptr > 0x10000
        && is_writable(new_ptr, new_len * 32)
    {
        // Place inline edits immediately before the final child (`content`), i.e. below `header`.
        let insert_idx = orig_len - 1;
        let last_ptr = (new_ptr + orig_len * 32) as *const AnySlot;
        let target_ptr = (new_ptr + insert_idx * 32) as *mut AnySlot;
        let pushed_slot = std::ptr::read_unaligned(last_ptr);
        let content_slot = std::ptr::read_unaligned(target_ptr);
        std::ptr::write_unaligned(target_ptr, pushed_slot);
        std::ptr::write_unaligned((new_ptr + orig_len * 32) as *mut AnySlot, content_slot);
        let n = EDITED_ROW_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 10 {
            crate::abi_log(format!(
                "[ml-ui] inserted inline edits msg_id={msg_id} versions={} insert_idx={insert_idx}/{new_len} (#{n})",
                mark.edit_history.len()
            ));
        }
    } else if orig_cap < 2
        && new_cap >= 2
        && new_len == 2
        && new_ptr > 0x10000
        && is_writable(new_ptr, new_len * 32)
    {
        // Grew from a single inline child (`[child]` -> `[child, edits]`): put edits first.
        let first_ptr = new_ptr as *mut AnySlot;
        let last_ptr = (new_ptr + 32) as *mut AnySlot;
        let child_slot = std::ptr::read_unaligned(first_ptr);
        let edits_slot_copy = std::ptr::read_unaligned(last_ptr);
        std::ptr::write_unaligned(first_ptr, edits_slot_copy);
        std::ptr::write_unaligned(last_ptr, child_slot);
        let n = EDITED_ROW_PAINTS.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 10 {
            crate::abi_log(format!(
                "[ml-ui] inserted inline edits msg_id={msg_id} versions={} insert_idx=0/{new_len} (#{n})",
                mark.edit_history.len()
            ));
        }
    }

    ret
}

type HoverBarContainerFn = unsafe extern "C" fn(usize, usize, u8) -> usize;

/// Safe hover-bar button filtering on deleted messages via `hover_bar_container_2`'s
/// internal byte flags (`a1 + 100/101/102/105/50/51/129/137/52/53` verified in
/// `local/notes/decompiled_hover_bar_real.c`).
///
/// Instead of mutating the opaque return value (which corrupted `rax` and crashed in
/// `Discord-original.exe+0xac9d104` in Build #90), we temporarily zero the non-local
/// action flags before calling `orig(a1, a2, a3)` and restore them immediately after.
/// Verified action-control byte offsets inside `hover_bar_container_2`'s `a1` struct
/// (from `local/notes/decompiled_hover_btns.c` on Discord Phoenix 2.0.101989):
/// - `49`: quick-reaction emoji bar (`!= 0` shows)
/// - `100` (`sub_147E659AA`): Add Reaction (`== 1` shows)
/// - `101` (`sub_147E65ADD`): Edit (`== 1` shows)
/// - `102` (`sub_147E65C02`): Reply (`== 1` shows)
/// - `105` (`sub_147E65D42`): Forward (`== 1` shows)
/// - `50`  (`sub_147E65E82`): Create Thread (`== 1` shows)
/// - `51`  (`sub_147E65FA8`): View Thread (`== 1` shows)
/// - `129` (`sub_147E660CE`): Mark/Unmark as Official (`== 1` shows)
/// - `137` (`sub_147E7532C`): Publish/Published (`!= 2` shows! Setting `0` leaves it visible)
/// - `52`  (`sub_147E662A0`): Delete (icon 648 Trash, `== 1` shows)
/// - `53`  (`sub_147E663C5`): More (icon 423, `== 1` shows)
const HOVER_BAR_HIDE_FLAGS: &[(usize, u8)] = &[
    (49, 0),
    (50, 0),
    (51, 0),
    (52, 0),
    (53, 0),
    (100, 0),
    (101, 0),
    (102, 0),
    (105, 0),
    (129, 0),
    (137, 2),
];

/// Real Cozy-mode hover bar builder (`0x07dd_6d1f` on 2.0.101989).
/// `a1 + 0x58` (`88`) holds the hovered message's snowflake ID.
pub(super) unsafe extern "C" fn hover_bar_container_detour(a1: usize, a2: usize, a3: u8) -> usize {
    let tramp = HOVER_BAR_CONTAINER_TRAMP.load(Ordering::Acquire);
    let orig: HoverBarContainerFn = std::mem::transmute(tramp);

    let msg_id = read_msg_id_at(a1, 0x58);
    let hit = HOVER_BAR_CONTAINER_HITS.fetch_add(1, Ordering::Relaxed) + 1;
    if hit <= 10 {
        crate::abi_log(format!(
            "[ml-ui] hover_bar_container #{hit} a1={a1:#x} msg_id={msg_id} a3={a3}"
        ));
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Trace,
            "pv-loader/message_logger_ui",
            "hover_bar_container #{hit} a1={a1:#x} msg_id={msg_id} a3={a3}"
        );
    }
    if msg_id != 0 {
        LAST_HOVERED_MSG_ID.store(msg_id, Ordering::Release);
        pv_log!(
            LogCategory::MessageLogger,
            LogLevel::Trace,
            "pv-loader/message_logger_ui",
            "last_hovered_msg_id updated to {msg_id}"
        );
    }

    if msg_id != 0 && is_deleted(msg_id) && a1 > 0x10000 {
        let mut saved: [(usize, u8); 11] = [(0, 0); 11];
        let mut saved_len = 0usize;
        for &(off, hide_val) in HOVER_BAR_HIDE_FLAGS {
            let addr = a1.wrapping_add(off);
            if is_writable(addr, 1) {
                let prev = std::ptr::read_unaligned(addr as *const u8);
                if prev != hide_val {
                    saved[saved_len] = (addr, prev);
                    saved_len += 1;
                    std::ptr::write_unaligned(addr as *mut u8, hide_val);
                }
            }
        }
        let ret = orig(a1, a2, a3);
        for &(addr, prev) in &saved[..saved_len] {
            std::ptr::write_unaligned(addr as *mut u8, prev);
        }
        if saved_len > 0 {
            let fhit = HOVER_BAR_FILTERED.fetch_add(1, Ordering::Relaxed) + 1;
            if fhit <= 10 {
                crate::abi_log(format!(
                    "[ml-ui] filtered {saved_len} hover bar flag(s) for deleted msg_id={msg_id} (#{fhit})"
                ));
                pv_log!(
                    LogCategory::MessageLogger,
                    LogLevel::Debug,
                    "pv-loader/message_logger_ui",
                    "filtered {saved_len} hover bar flag(s) for deleted msg_id={msg_id} (#{fhit})"
                );
            }
        }
        return ret;
    }

    orig(a1, a2, a3)
}

type HoverBar2Fn = unsafe extern "C" fn(usize, usize) -> usize;

pub(super) unsafe extern "C" fn hover_bar_detour(sret_div: usize, args_ptr: usize) -> usize {
    let tramp = HOVER_BAR_TRAMP.load(Ordering::Acquire);
    let orig: HoverBar2Fn = std::mem::transmute(tramp);

    let prof = build::current();
    let msg_id = if is_readable(args_ptr, 0x30) {
        let flag_ptr = std::ptr::read_unaligned(args_ptr as *const usize);
        let msg_ptr = std::ptr::read_unaligned((args_ptr + 0x28) as *const usize);
        let mid = read_msg_id_at(msg_ptr, prof.message_content_msg_id_offset);
        let flag_byte = if flag_ptr > 0x10000 && is_readable(flag_ptr, 1) {
            *(flag_ptr as *const u8) as i32
        } else {
            -1
        };
        let hb_hit = HOVER_BAR_HITS.fetch_add(1, Ordering::Relaxed) + 1;
        if hb_hit <= 12 || (flag_byte == 1 && mid != 0) {
            if hb_hit <= 25 {
                crate::abi_log(format!(
                    "[ml-ui] hover_bar #{hb_hit} flag={flag_byte} msg_ptr={msg_ptr:#x} mid={mid}"
                ));
            }
        }
        if mid != 0 && flag_byte == 1 {
            LAST_HOVERED_MSG_ID.store(mid, Ordering::Release);
            pv_log!(
                LogCategory::MessageLogger,
                LogLevel::Trace,
                "pv-loader/message_logger_ui",
                "hover_bar msg_id={mid} flag={flag_byte} updated last_hovered"
            );
        }
        mid
    } else {
        0
    };

    let ret = orig(sret_div, args_ptr);

    let base = BASE_ADDR.load(Ordering::Relaxed) as usize;
    if msg_id == 0
        || !is_deleted(msg_id)
        || base == 0
        || prof.rva_div_mut == 0
        || prof.rva_vec_push_any == 0
        || !is_readable(sret_div, 8)
    {
        return ret;
    }

    let rc_ptr = std::ptr::read_unaligned(sret_div as *const usize);
    if rc_ptr < 0x10000 {
        return ret;
    }

    let div_mut: DivMutFn = std::mem::transmute(base + prof.rva_div_mut);
    let vec_push_any: VecPushAnyFn = std::mem::transmute(base + prof.rva_vec_push_any);
    let div_inner = div_mut(sret_div);
    if div_inner < 0x10000 || !is_writable(div_inner + CHILDREN_VEC_OFFSET, 0x28) {
        return ret;
    }
    // Never write `+0xb8` when `cap < 2`: there the field is part of the inline element
    // (zeroing it corrupted the `AnyElement` and crashed later in CFG dispatch).
    let cap = std::ptr::read_unaligned((div_inner + CHILDREN_CAP_OFFSET) as *const usize);
    let b = Builders::from_base(base);
    if cap >= 2 {
        let orig_len = std::ptr::read_unaligned((div_inner + CHILDREN_LEN_OFFSET) as *const usize);
        if orig_len > 0 {
            // Hide native reaction/reply/forward/edit/more buttons on deleted messages, keeping only Clear history.
            std::ptr::write_unaligned((div_inner + CHILDREN_LEN_OFFSET) as *mut usize, 0);
        }
        let clear_btn = build_hover_clear_button(&b, msg_id);
        // `vec_push_any` expects `DivInner*` base, not `div_inner + 0xb0`.
        vec_push_any(div_inner, &clear_btn as *const AnySlot);
    } else if cap == 1 {
        // Single inline child (`cap == 1`): overwrite the inline slot in place; `len` is `cap`.
        let clear_btn = build_hover_clear_button(&b, msg_id);
        std::ptr::write_unaligned((div_inner + CHILDREN_VEC_OFFSET) as *mut AnySlot, clear_btn);
    } else {
        // No native children (`cap == 0`): push stores the button inline and sets `cap = 1`.
        let clear_btn = build_hover_clear_button(&b, msg_id);
        // `vec_push_any` expects `DivInner*` base, not `div_inner + 0xb0`.
        vec_push_any(div_inner, &clear_btn as *const AnySlot);
    }

    ret
}
