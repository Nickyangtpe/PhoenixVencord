//! Dedicated embedded GPUI views for MessageLogger:
//! - Session Message Log (`MessageLog`)
//! - Message Edit History Inspector (`EditHistory`)

use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::style::{
    Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_SPACE_BETWEEN, WEIGHT_MEDIUM,
    WEIGHT_SEMIBOLD,
};
use crate::host_state;
use serde_json::Value;

use super::{
    build_divider, build_icon_button, build_owned_button, clip_chars, current_ml_history_msg_id,
    current_ml_history_ver_idx, current_ml_log_filter, label_text, label_text_bold,
    label_text_semibold, styled_text, styled_text_weighted, MlLogFilter, BG_ACCENT, BG_CARD,
    BG_CARD_ALT, BG_DANGER, BG_INPUT, BG_PILL, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY,
};

#[derive(Clone)]
struct LoggedMsgItem {
    id: String,
    channel_id: String,
    author: String,
    content: String,
    timestamp: String,
    edited_timestamp: String,
    deleted: bool,
    edit_history: Vec<(String, String)>, // (timestamp, content)
}

fn collect_logged_items() -> Vec<LoggedMsgItem> {
    let mut items = Vec::new();
    let Ok(hs) = host_state().lock() else {
        return items;
    };
    let Some(map) = hs.kv.get("messageLogger") else {
        return items;
    };
    for (k, v) in map.iter() {
        if !k.starts_with("msg:") {
            continue;
        }
        let deleted = v.get("deleted").and_then(Value::as_bool).unwrap_or(false);
        let edit_history: Vec<(String, String)> = v
            .get("editHistory")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(|e| {
                        let ts = e
                            .get("timestamp")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let c = e
                            .get("content")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        (ts, c)
                    })
                    .collect()
            })
            .unwrap_or_default();
        if !deleted && edit_history.is_empty() {
            continue;
        }
        let id = v
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_else(|| k.strip_prefix("msg:").unwrap_or(""))
            .to_string();
        let channel_id = v
            .get("channel_id")
            .and_then(Value::as_str)
            .unwrap_or("?")
            .to_string();
        let author = v
            .pointer("/author/username")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_string();
        let content = v
            .get("content")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let timestamp = v
            .get("timestamp")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let edited_timestamp = v
            .get("edited_timestamp")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        items.push(LoggedMsgItem {
            id,
            channel_id,
            author,
            content,
            timestamp,
            edited_timestamp,
            deleted,
            edit_history,
        });
    }
    // Sort newest snowflake IDs first.
    items.sort_by(|a, b| {
        let ai = a.id.parse::<u64>().unwrap_or(0);
        let bi = b.id.parse::<u64>().unwrap_or(0);
        bi.cmp(&ai)
    });
    items
}

fn short_ts(ts: &str) -> String {
    if ts.is_empty() {
        return "unknown time".to_string();
    }
    // Trim ISO8601 fractional seconds / timezone for clean display: "2026-12-25T02:14:09" -> "2026-12-25 02:14:09"
    let core = ts.split('.').next().unwrap_or(ts);
    core.replace('T', " ")
}

unsafe fn build_status_tag(b: &Builders, text: &'static str, bg: Hsla, fg: Hsla) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.padding = Some([2.0, 8.0, 2.0, 8.0]);
    st.radius = Some(4.0);
    st.background = Some(bg);
    b.div_box(
        Some(false),
        Some(&st),
        None,
        vec![styled_text_weighted(
            b,
            SharedString::of(text),
            11.0,
            fg,
            Some(WEIGHT_SEMIBOLD),
        )],
    )
}

unsafe fn build_nav_bar(b: &Builders, active_tab: u8) -> AnySlot {
    let back_btn = build_icon_button(
        b,
        "icons/ArrowSmallLeft.svg",
        "Back to Plugins",
        KEY_ML_VIEW_BACK,
        "pv_ml_back_plugins",
        BG_PILL,
    );
    let title = label_text_bold(
        b,
        if active_tab == 0 {
            "MessageLogger / Session Log"
        } else {
            "MessageLogger / Edit History"
        },
        16.0,
        TEXT_PRIMARY,
    );

    let mut left_st = Style::row();
    left_st.align = Some(ALIGN_CENTER);
    left_st.gap = Some(12.0);
    let left = b.div_box(Some(false), Some(&left_st), None, vec![back_btn, title]);

    let seg_btn = |icon_path: &'static str,
                   label: &'static str,
                   active: bool,
                   key: u64,
                   eid: &'static str|
     -> AnySlot {
        let mut st = Style::row();
        st.align = Some(ALIGN_CENTER);
        st.justify = Some(JUSTIFY_CENTER);
        st.gap = Some(6.0);
        st.padding = Some([6.0, 12.0, 6.0, 12.0]);
        st.radius = Some(6.0);
        st.background = Some(if active { BG_ACCENT } else { BG_INPUT });
        st.pointer = true;
        let fg = if active { TEXT_PRIMARY } else { TEXT_MUTED };
        let mut children = Vec::with_capacity(2);
        if let Some(ic) = b.icon(icon_path, 14.0, fg) {
            children.push(ic);
        }
        children.push(styled_text_weighted(
            b,
            SharedString::of(label),
            12.0,
            fg,
            Some(if active { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM }),
        ));
        b.div_box(Some(false), Some(&st), Some((key, eid)), children)
    };

    let mut seg_st = Style::row();
    seg_st.gap = Some(4.0);
    seg_st.padding = Some([3.0, 3.0, 3.0, 3.0]);
    seg_st.radius = Some(8.0);
    seg_st.background = Some(BG_INPUT);
    seg_st.border = Some((1.0, BORDER_SUBTLE));
    let tabs = b.div_box(
        Some(false),
        Some(&seg_st),
        None,
        vec![
            seg_btn(
                "icons/ClipboardList.svg",
                "Message Log",
                active_tab == 0,
                KEY_ML_VIEW_TAB_LOG,
                "pv_ml_tab_log",
            ),
            seg_btn(
                "icons/Clock.svg",
                "Edit History",
                active_tab == 1,
                KEY_ML_VIEW_TAB_HISTORY,
                "pv_ml_tab_hist",
            ),
        ],
    );

    let mut bar_st = Style::row();
    bar_st.width = Some(Length::Fraction(1.0));
    bar_st.align = Some(ALIGN_CENTER);
    bar_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    b.div_box(Some(false), Some(&bar_st), None, vec![left, tabs])
}

pub(super) unsafe fn build_ml_log_view(b: &Builders) -> AnySlot {
    let items = collect_logged_items();
    let total_count = items.len();
    let del_count = items.iter().filter(|m| m.deleted).count();
    let edit_count = items.iter().filter(|m| !m.edit_history.is_empty()).count();
    let filter = current_ml_log_filter();

    let nav = build_nav_bar(b, 0);

    // Filter + action bar
    let filter_btn = |label: String, active: bool, key: u64, eid: &'static str| -> AnySlot {
        build_owned_button(
            b,
            label,
            key,
            eid,
            if active { BG_ACCENT } else { BG_PILL },
        )
    };
    let mut filter_row_st = Style::row();
    filter_row_st.align = Some(ALIGN_CENTER);
    filter_row_st.gap = Some(8.0);
    let filter_group = b.div_box(
        Some(false),
        Some(&filter_row_st),
        None,
        vec![
            filter_btn(
                format!("All ({total_count})"),
                filter == MlLogFilter::All,
                KEY_ML_LOG_FILTER_ALL,
                "pv_ml_f_all",
            ),
            filter_btn(
                format!("Deleted ({del_count})"),
                filter == MlLogFilter::Deleted,
                KEY_ML_LOG_FILTER_DELETED,
                "pv_ml_f_del",
            ),
            filter_btn(
                format!("Edited ({edit_count})"),
                filter == MlLogFilter::Edited,
                KEY_ML_LOG_FILTER_EDITED,
                "pv_ml_f_edit",
            ),
        ],
    );

    let clear_btn = build_icon_button(
        b,
        "icons/Trash.svg",
        "Clear All Logs",
        KEY_ML_LOG_CLEAR_ALL,
        "pv_ml_clear_all",
        BG_DANGER,
    );

    let mut toolbar_st = Style::row();
    toolbar_st.width = Some(Length::Fraction(1.0));
    toolbar_st.align = Some(ALIGN_CENTER);
    toolbar_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    toolbar_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
    toolbar_st.radius = Some(8.0);
    toolbar_st.background = Some(BG_CARD_ALT);
    toolbar_st.border = Some((1.0, BORDER_SUBTLE));
    let toolbar = b.div_box(
        Some(false),
        Some(&toolbar_st),
        None,
        vec![filter_group, clear_btn],
    );

    let filtered: Vec<(usize, &LoggedMsgItem)> = items
        .iter()
        .enumerate()
        .filter(|(_, m)| match filter {
            MlLogFilter::All => true,
            MlLogFilter::Deleted => m.deleted,
            MlLogFilter::Edited => !m.edit_history.is_empty(),
        })
        .take(60)
        .collect();

    let mut list_children = Vec::new();
    if filtered.is_empty() {
        let mut empty_st = Style::column();
        empty_st.gap = Some(6.0);
        empty_st.padding = Some([28.0, 20.0, 28.0, 20.0]);
        empty_st.radius = Some(8.0);
        empty_st.background = Some(BG_CARD);
        empty_st.border = Some((1.0, BORDER_SUBTLE));
        empty_st.align = Some(ALIGN_CENTER);
        list_children.push(b.div_box(
            Some(true),
            Some(&empty_st),
            None,
            vec![
                label_text_semibold(b, "No logged messages yet", 14.0, TEXT_PRIMARY),
                label_text(
                    b,
                    "Deleted and edited messages observed during this session will appear here.",
                    12.5,
                    TEXT_MUTED,
                ),
            ],
        ));
    } else {
        for (slot_idx, (_, m)) in filtered.iter().enumerate() {
            let mut tags = Vec::new();
            if m.deleted {
                tags.push(build_status_tag(
                    b,
                    "DELETED",
                    Hsla { h: 0.99, s: 0.65, l: 0.45, a: 0.25 },
                    Hsla { h: 0.99, s: 0.85, l: 0.72, a: 1.0 },
                ));
            }
            if !m.edit_history.is_empty() {
                tags.push(build_status_tag(
                    b,
                    "EDITED",
                    Hsla { h: 0.65, s: 0.75, l: 0.55, a: 0.25 },
                    Hsla { h: 0.65, s: 0.90, l: 0.78, a: 1.0 },
                ));
            }
            let mut meta_left_st = Style::row();
            meta_left_st.align = Some(ALIGN_CENTER);
            meta_left_st.gap = Some(8.0);
            let mut meta_items = vec![
                styled_text_weighted(
                    b,
                    SharedString::from_owned(format!("@{}", m.author)),
                    13.5,
                    TEXT_PRIMARY,
                    Some(WEIGHT_SEMIBOLD),
                ),
                styled_text(
                    b,
                    SharedString::from_owned(format!("#{}", m.channel_id)),
                    12.0,
                    TEXT_MUTED,
                ),
                styled_text(
                    b,
                    SharedString::from_owned(short_ts(&m.timestamp)),
                    11.5,
                    TEXT_MUTED,
                ),
            ];
            meta_items.extend(tags);
            let meta_left = b.div_box(Some(false), Some(&meta_left_st), None, meta_items);

            let mut row_btns = Vec::new();
            if !m.edit_history.is_empty() && slot_idx < 100 {
                row_btns.push(build_icon_button(
                    b,
                    "icons/Clock.svg",
                    "Edit History",
                    KEY_ML_LOG_OPEN_HIST_BASE + slot_idx as u64,
                    "pv_ml_open_hist",
                    BG_ACCENT,
                ));
            }
            if slot_idx < 100 {
                row_btns.push(build_icon_button(
                    b,
                    "icons/Trash.svg",
                    "Remove",
                    KEY_ML_LOG_CLEAR_MSG_BASE + slot_idx as u64,
                    "pv_ml_rem_msg",
                    BG_PILL,
                ));
            }
            let mut btn_row_st = Style::row();
            btn_row_st.gap = Some(6.0);
            let btn_row = b.div_box(Some(false), Some(&btn_row_st), None, row_btns);

            let mut hdr_st = Style::row();
            hdr_st.width = Some(Length::Fraction(1.0));
            hdr_st.align = Some(ALIGN_CENTER);
            hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
            let hdr = b.div_box(Some(false), Some(&hdr_st), None, vec![meta_left, btn_row]);

            let body_text = if m.content.is_empty() {
                "(no text content / attachment only)".to_string()
            } else {
                clip_chars(&m.content, 280)
            };
            let mut content_box_st = Style::column();
            content_box_st.padding = Some([8.0, 10.0, 8.0, 10.0]);
            content_box_st.radius = Some(6.0);
            content_box_st.background = Some(BG_INPUT);
            content_box_st.width = Some(Length::Fraction(1.0));
            let content_box = b.div_box(
                Some(true),
                Some(&content_box_st),
                None,
                vec![styled_text(
                    b,
                    SharedString::from_owned(body_text),
                    13.0,
                    if m.deleted {
                        Hsla { h: 0.99, s: 0.72, l: 0.74, a: 1.0 }
                    } else {
                        TEXT_PRIMARY
                    },
                )],
            );

            let mut card_children = vec![hdr, content_box];
            if !m.edit_history.is_empty() {
                card_children.push(styled_text(
                    b,
                    SharedString::from_owned(format!(
                        "{} previous edit(s) recorded  ·  ID {}",
                        m.edit_history.len(),
                        m.id
                    )),
                    11.5,
                    TEXT_MUTED,
                ));
            }
            let mut card_st = Style::column();
            card_st.gap = Some(8.0);
            card_st.padding = Some([12.0, 14.0, 12.0, 14.0]);
            card_st.radius = Some(8.0);
            card_st.background = Some(BG_CARD);
            card_st.border = Some((1.0, BORDER_SUBTLE));
            card_st.width = Some(Length::Fraction(1.0));
            list_children.push(b.div_box(Some(true), Some(&card_st), None, card_children));
        }
    }

    let mut page_st = Style::column();
    page_st.gap = Some(12.0);
    page_st.width = Some(Length::Fraction(1.0));
    let mut all = vec![nav, build_divider(b), toolbar];
    all.extend(list_children);
    b.div_box(Some(true), Some(&page_st), None, all)
}

pub(super) unsafe fn build_ml_history_view(b: &Builders) -> AnySlot {
    let items: Vec<LoggedMsgItem> = collect_logged_items()
        .into_iter()
        .filter(|m| !m.edit_history.is_empty())
        .collect();
    let nav = build_nav_bar(b, 1);

    if items.is_empty() {
        let mut empty_st = Style::column();
        empty_st.gap = Some(8.0);
        empty_st.padding = Some([32.0, 20.0, 32.0, 20.0]);
        empty_st.radius = Some(8.0);
        empty_st.background = Some(BG_CARD);
        empty_st.border = Some((1.0, BORDER_SUBTLE));
        empty_st.align = Some(ALIGN_CENTER);
        let empty = b.div_box(
            Some(true),
            Some(&empty_st),
            None,
            vec![
                label_text_semibold(b, "No edited messages recorded yet", 14.0, TEXT_PRIMARY),
                label_text(
                    b,
                    "When a message is edited, its version timeline will appear here for inspection.",
                    12.5,
                    TEXT_MUTED,
                ),
            ],
        );
        let mut page_st = Style::column();
        page_st.gap = Some(12.0);
        page_st.width = Some(Length::Fraction(1.0));
        return b.div_box(
            Some(true),
            Some(&page_st),
            None,
            vec![nav, build_divider(b), empty],
        );
    }

    let sel_id = current_ml_history_msg_id();
    let selected_idx = sel_id
        .as_deref()
        .and_then(|id| items.iter().position(|m| m.id == id))
        .unwrap_or(0);
    let active_msg = &items[selected_idx];

    // 1. Message selector strip
    let mut msg_pills = Vec::new();
    for (idx, m) in items.iter().take(100).enumerate() {
        let is_sel = idx == selected_idx;
        msg_pills.push(build_owned_button(
            b,
            format!("@{} ({} edits)", m.author, m.edit_history.len()),
            KEY_ML_HIST_SELECT_MSG_BASE + idx as u64,
            "pv_ml_hist_msg",
            if is_sel { BG_ACCENT } else { BG_PILL },
        ));
    }
    let mut selector_row_st = Style::row();
    selector_row_st.wrap = true;
    selector_row_st.gap = Some(6.0);
    let selector_card = {
        let mut st = Style::column();
        st.gap = Some(8.0);
        st.padding = Some([12.0, 14.0, 12.0, 14.0]);
        st.radius = Some(8.0);
        st.background = Some(BG_CARD_ALT);
        st.border = Some((1.0, BORDER_SUBTLE));
        st.width = Some(Length::Fraction(1.0));
        b.div_box(
            Some(true),
            Some(&st),
            None,
            vec![
                label_text_semibold(b, "Edited Messages", 12.5, TEXT_MUTED),
                b.div_box(Some(false), Some(&selector_row_st), None, msg_pills),
            ],
        )
    };

    // 2. Build version timeline: [Original / Edit 0, Edit 1, ..., Current]
    let mut versions: Vec<(String, String, String)> = Vec::new();
    for (i, (ts, content)) in active_msg.edit_history.iter().enumerate() {
        let label = if i == 0 {
            "Original".to_string()
        } else {
            format!("Edit {i}")
        };
        versions.push((label, short_ts(ts), content.clone()));
    }
    let cur_label = if active_msg.deleted {
        "Final (Deleted)".to_string()
    } else {
        "Current".to_string()
    };
    let cur_ts = if active_msg.edited_timestamp.is_empty() {
        short_ts(&active_msg.timestamp)
    } else {
        short_ts(&active_msg.edited_timestamp)
    };
    versions.push((cur_label, cur_ts, active_msg.content.clone()));

    let ver_idx = current_ml_history_ver_idx().min(versions.len().saturating_sub(1));

    let mut ver_tabs = Vec::new();
    for (v_idx, (v_label, _, _)) in versions.iter().take(32).enumerate() {
        ver_tabs.push(build_owned_button(
            b,
            v_label.clone(),
            KEY_ML_HIST_VER_BASE + v_idx as u64,
            "pv_ml_hist_ver",
            if v_idx == ver_idx { BG_ACCENT } else { BG_PILL },
        ));
    }
    let mut ver_row_st = Style::row();
    ver_row_st.wrap = true;
    ver_row_st.gap = Some(6.0);
    let ver_bar = b.div_box(Some(false), Some(&ver_row_st), None, ver_tabs);

    let (sel_ver_label, sel_ver_ts, sel_ver_content) = &versions[ver_idx];
    let mut detail_children = vec![
        styled_text_weighted(
            b,
            SharedString::from_owned(format!(
                "@{} in #{}  ·  Message ID {}",
                active_msg.author, active_msg.channel_id, active_msg.id
            )),
            13.0,
            TEXT_MUTED,
            Some(WEIGHT_MEDIUM),
        ),
        ver_bar,
        build_divider(b),
        styled_text_weighted(
            b,
            SharedString::from_owned(format!("{sel_ver_label}  ({sel_ver_ts})")),
            13.5,
            TEXT_PRIMARY,
            Some(WEIGHT_SEMIBOLD),
        ),
    ];

    let mut content_box_st = Style::column();
    content_box_st.padding = Some([12.0, 14.0, 12.0, 14.0]);
    content_box_st.radius = Some(6.0);
    content_box_st.background = Some(BG_INPUT);
    content_box_st.border = Some((1.0, BORDER_SUBTLE));
    content_box_st.width = Some(Length::Fraction(1.0));
    detail_children.push(b.div_box(
        Some(true),
        Some(&content_box_st),
        None,
        vec![styled_text(
            b,
            SharedString::from_owned(if sel_ver_content.is_empty() {
                "(empty)".to_string()
            } else {
                sel_ver_content.clone()
            }),
            13.5,
            TEXT_PRIMARY,
        )],
    ));

    // Side-by-side / comparison reference to Current version when inspecting an older edit
    if ver_idx + 1 < versions.len() {
        let (cur_l, cur_t, cur_c) = versions.last().unwrap();
        detail_children.push(styled_text_weighted(
            b,
            SharedString::from_owned(format!("{cur_l}  ({cur_t})")),
            12.5,
            TEXT_MUTED,
            Some(WEIGHT_SEMIBOLD),
        ));
        let mut cmp_st = Style::column();
        cmp_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
        cmp_st.radius = Some(6.0);
        cmp_st.background = Some(BG_CARD_ALT);
        cmp_st.border = Some((1.0, BORDER_SUBTLE));
        cmp_st.width = Some(Length::Fraction(1.0));
        detail_children.push(b.div_box(
            Some(true),
            Some(&cmp_st),
            None,
            vec![styled_text(
                b,
                SharedString::from_owned(if cur_c.is_empty() {
                    "(empty)".to_string()
                } else {
                    cur_c.clone()
                }),
                13.0,
                TEXT_MUTED,
            )],
        ));
    }

    let mut detail_card_st = Style::column();
    detail_card_st.gap = Some(12.0);
    detail_card_st.padding = Some([16.0, 16.0, 16.0, 16.0]);
    detail_card_st.radius = Some(8.0);
    detail_card_st.background = Some(BG_CARD);
    detail_card_st.border = Some((1.0, BORDER_SUBTLE));
    detail_card_st.width = Some(Length::Fraction(1.0));
    let detail_card = b.div_box(Some(true), Some(&detail_card_st), None, detail_children);

    let mut page_st = Style::column();
    page_st.gap = Some(12.0);
    page_st.width = Some(Length::Fraction(1.0));
    b.div_box(
        Some(true),
        Some(&page_st),
        None,
        vec![nav, build_divider(b), selector_card, detail_card],
    )
}
