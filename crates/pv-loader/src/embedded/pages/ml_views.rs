//! Dedicated embedded GPUI views for MessageLogger:
//! - Session Message Log (`MessageLog`)
//! - Message Edit History Inspector (`EditHistory`)

use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::style::{
    Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_SPACE_BETWEEN, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD,
};
use crate::host_state;
use serde_json::Value;

use super::{
    build_divider, build_icon_button, build_owned_button, clip_chars, current_ml_history_msg_id,
    current_ml_history_ver_idx, current_ml_log_filter, label_text, label_text_semibold,
    styled_text, styled_text_weighted, MlLogFilter, bg_accent, bg_card, bg_card_alt, bg_danger,
    bg_input, bg_pill, border_subtle, text_muted, text_primary,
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

struct LoggedMsgSnapshot {
    items: Vec<LoggedMsgItem>,
    total_count: usize,
    del_count: usize,
    edit_count: usize,
}

/// Scans `messageLogger` under `host_state()` lock using lightweight `(u64, key)`
/// references first, then deep-clones only the newest `max_items` matching entries
/// (avoiding full-cache string/Vec clones and unnecessary sorting work).
fn collect_logged_items(filter: Option<MlLogFilter>, max_items: usize, include_history: bool) -> LoggedMsgSnapshot {
    let mut total_count = 0usize;
    let mut del_count = 0usize;
    let mut edit_count = 0usize;
    let mut items = Vec::new();
    let Ok(hs) = host_state().lock() else {
        return LoggedMsgSnapshot {
            items,
            total_count,
            del_count,
            edit_count,
        };
    };
    let Some(map) = hs.kv.get("messageLogger") else {
        return LoggedMsgSnapshot {
            items,
            total_count,
            del_count,
            edit_count,
        };
    };
    let mut candidates: Vec<(u64, &str, &Value, bool, bool)> = Vec::new();
    for (k, v) in map.iter() {
        if !k.starts_with("msg:") {
            continue;
        }
        let deleted = v.get("deleted").and_then(Value::as_bool).unwrap_or(false);
        let has_edits = v
            .get("editHistory")
            .and_then(Value::as_array)
            .is_some_and(|arr| !arr.is_empty());
        if !deleted && !has_edits {
            continue;
        }
        total_count += 1;
        if deleted {
            del_count += 1;
        }
        if has_edits {
            edit_count += 1;
        }
        let matches = match filter {
            None => true,
            Some(MlLogFilter::All) => true,
            Some(MlLogFilter::Deleted) => deleted,
            Some(MlLogFilter::Edited) => has_edits,
        };
        if !matches {
            continue;
        }
        let snowflake = v
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_else(|| k.strip_prefix("msg:").unwrap_or(""))
            .parse::<u64>()
            .unwrap_or(0);
        candidates.push((snowflake, k.as_str(), v, deleted, has_edits));
    }
    // Sort newest snowflake IDs first, then clone only the bounded window.
    candidates.sort_unstable_by(|a, b| b.0.cmp(&a.0));
    candidates.truncate(max_items);
    items.reserve(candidates.len());
    for (_, k, v, deleted, _) in candidates {
        let edit_history: Vec<(String, String)> = if include_history {
            v.get("editHistory")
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
                .unwrap_or_default()
        } else {
            let count = v
                .get("editHistory")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            if count > 0 {
                vec![(String::new(), String::new()); count]
            } else {
                Vec::new()
            }
        };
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
    LoggedMsgSnapshot {
        items,
        total_count,
        del_count,
        edit_count,
    }
}

fn short_ts(ts: &str) -> String {
    if ts.is_empty() {
        return crate::embedded::i18n::tr_ml_unknown_time().to_string();
    }
    // Trim ISO8601 fractional seconds / timezone for clean display: "2026-12-25T02:14:09" -> "2026-12-25 02:14:09"
    let core = ts.split('.').next().unwrap_or(ts);
    core.replace('T', " ")
}

unsafe fn build_status_tag(b: &Builders, text: &'static str, bg: Hsla, fg: Hsla) -> AnySlot {
    crate::embedded::widgets::status_tag(b, text, bg, fg)
}

unsafe fn build_nav_bar(b: &Builders, active_tab: u8) -> AnySlot {
    let tabs = [
        crate::embedded::widgets::SegmentedTab {
            icon_path: "icons/ClipboardList.svg",
            label: crate::embedded::i18n::tr_message_log(),
            active: active_tab == 0,
            key: KEY_ML_VIEW_TAB_LOG,
            elem_id: "pv_ml_tab_log",
        },
        crate::embedded::widgets::SegmentedTab {
            icon_path: "icons/Clock.svg",
            label: crate::embedded::i18n::tr_edit_history(),
            active: active_tab == 1,
            key: KEY_ML_VIEW_TAB_HISTORY,
            elem_id: "pv_ml_tab_hist",
        },
    ];
    crate::embedded::widgets::subview_nav_bar(
        b,
        crate::embedded::i18n::tr_back_to_plugins(),
        KEY_ML_VIEW_BACK,
        "pv_ml_back_plugins",
        if active_tab == 0 {
            crate::embedded::i18n::tr_message_log()
        } else {
            crate::embedded::i18n::tr_edit_history()
        },
        &tabs,
        0.0,
    )
}

pub(super) unsafe fn build_ml_log_view(b: &Builders) -> AnySlot {
    let filter = current_ml_log_filter();
    let snap = collect_logged_items(Some(filter), 60, false);
    let items = snap.items;
    let total_count = snap.total_count;
    let del_count = snap.del_count;
    let edit_count = snap.edit_count;

    let nav = build_nav_bar(b, 0);

    // Filter + action bar
    let filter_btn = |label: String, active: bool, key: u64, eid: &'static str| -> AnySlot {
        build_owned_button(
            b,
            label,
            key,
            eid,
            if active { bg_accent() } else { bg_pill() },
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
                format!("{} ({total_count})", crate::embedded::i18n::tr_all()),
                filter == MlLogFilter::All,
                KEY_ML_LOG_FILTER_ALL,
                "pv_ml_f_all",
            ),
            filter_btn(
                format!("{} ({del_count})", crate::embedded::i18n::tr_deleted()),
                filter == MlLogFilter::Deleted,
                KEY_ML_LOG_FILTER_DELETED,
                "pv_ml_f_del",
            ),
            filter_btn(
                format!("{} ({edit_count})", crate::embedded::i18n::tr_edited()),
                filter == MlLogFilter::Edited,
                KEY_ML_LOG_FILTER_EDITED,
                "pv_ml_f_edit",
            ),
        ],
    );

    let clear_btn = build_icon_button(
        b,
        "icons/Trash.svg",
        crate::embedded::i18n::tr_clear_all_logs(),
        KEY_ML_LOG_CLEAR_ALL,
        "pv_ml_clear_all",
        bg_danger(),
    );

    let mut toolbar_st = Style::row();
    toolbar_st.width = Some(Length::Fraction(1.0));
    toolbar_st.align = Some(ALIGN_CENTER);
    toolbar_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    toolbar_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
    toolbar_st.radius = Some(8.0);
    toolbar_st.background = Some(bg_card_alt());
    toolbar_st.border = Some((1.0, border_subtle()));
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
        empty_st.background = Some(bg_card());
        empty_st.border = Some((1.0, border_subtle()));
        empty_st.align = Some(ALIGN_CENTER);
        list_children.push(b.div_box(
            Some(true),
            Some(&empty_st),
            None,
            vec![
                label_text_semibold(b, crate::embedded::i18n::tr_no_logged_msgs(), 14.0, text_primary()),
                label_text(
                    b,
                    crate::embedded::i18n::tr_ml_empty_log(),
                    12.5,
                    text_muted(),
                ),
            ],
        ));
    } else {
        for (slot_idx, (_, m)) in filtered.iter().enumerate() {
            let mut tags = Vec::new();
            if m.deleted {
                tags.push(build_status_tag(
                    b,
                    crate::embedded::i18n::tr_deleted(),
                    Hsla { h: 0.99, s: 0.65, l: 0.45, a: 0.25 },
                    Hsla { h: 0.99, s: 0.85, l: 0.72, a: 1.0 },
                ));
            }
            if !m.edit_history.is_empty() {
                tags.push(build_status_tag(
                    b,
                    crate::embedded::i18n::tr_edited(),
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
                    text_primary(),
                    Some(WEIGHT_SEMIBOLD),
                ),
                styled_text(
                    b,
                    SharedString::from_owned(format!("#{}", m.channel_id)),
                    12.0,
                    text_muted(),
                ),
                styled_text(
                    b,
                    SharedString::from_owned(short_ts(&m.timestamp)),
                    11.5,
                    text_muted(),
                ),
            ];
            meta_items.extend(tags);
            let meta_left = b.div_box(Some(false), Some(&meta_left_st), None, meta_items);

            let mut row_btns = Vec::new();
            if slot_idx < 100 && m.channel_id.parse::<u64>().is_ok() {
                row_btns.push(build_icon_button(
                    b,
                    "icons/ChevronSmallRight.svg",
                    crate::embedded::i18n::tr_ml_open_channel(),
                    KEY_ML_LOG_OPEN_CHAN_BASE + slot_idx as u64,
                    "pv_ml_open_chan",
                    bg_pill(),
                ));
            }
            if !m.edit_history.is_empty() && slot_idx < 100 {
                row_btns.push(build_icon_button(
                    b,
                    "icons/Clock.svg",
                    crate::embedded::i18n::tr_edit_history(),
                    KEY_ML_LOG_OPEN_HIST_BASE + slot_idx as u64,
                    "pv_ml_open_hist",
                    bg_accent(),
                ));
            }
            if slot_idx < 100 {
                row_btns.push(build_icon_button(
                    b,
                    "icons/Trash.svg",
                    crate::embedded::i18n::tr_remove(),
                    KEY_ML_LOG_CLEAR_MSG_BASE + slot_idx as u64,
                    "pv_ml_rem_msg",
                    bg_pill(),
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
                crate::embedded::i18n::tr_ml_attachment_only().to_string()
            } else {
                clip_chars(&m.content, 280)
            };
            let mut content_box_st = Style::column();
            content_box_st.padding = Some([8.0, 10.0, 8.0, 10.0]);
            content_box_st.radius = Some(6.0);
            content_box_st.background = Some(bg_input());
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
                        text_primary()
                    },
                )],
            );

            let mut card_children = vec![hdr, content_box];
            if !m.edit_history.is_empty() {
                card_children.push(styled_text(
                    b,
                    SharedString::from_owned(crate::embedded::i18n::tr_ml_previous_edits(
                        m.edit_history.len(),
                        &m.id,
                    )),
                    11.5,
                    text_muted(),
                ));
            }
            let mut card_st = Style::column();
            card_st.gap = Some(8.0);
            card_st.padding = Some([12.0, 14.0, 12.0, 14.0]);
            card_st.radius = Some(8.0);
            card_st.background = Some(bg_card());
            card_st.border = Some((1.0, border_subtle()));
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
    let items: Vec<LoggedMsgItem> = collect_logged_items(Some(MlLogFilter::Edited), 120, true).items;
    let nav = build_nav_bar(b, 1);

    if items.is_empty() {
        let mut empty_st = Style::column();
        empty_st.gap = Some(8.0);
        empty_st.padding = Some([32.0, 20.0, 32.0, 20.0]);
        empty_st.radius = Some(8.0);
        empty_st.background = Some(bg_card());
        empty_st.border = Some((1.0, border_subtle()));
        empty_st.align = Some(ALIGN_CENTER);
        let empty = b.div_box(
            Some(true),
            Some(&empty_st),
            None,
            vec![
                label_text_semibold(b, crate::embedded::i18n::tr_no_edited_msgs(), 14.0, text_primary()),
                label_text(
                    b,
                    crate::embedded::i18n::tr_ml_empty_edits(),
                    12.5,
                    text_muted(),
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
            crate::embedded::i18n::tr_ml_author_edits(&m.author, m.edit_history.len()),
            KEY_ML_HIST_SELECT_MSG_BASE + idx as u64,
            "pv_ml_hist_msg",
            if is_sel { bg_accent() } else { bg_pill() },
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
        st.background = Some(bg_card_alt());
        st.border = Some((1.0, border_subtle()));
        st.width = Some(Length::Fraction(1.0));
        b.div_box(
            Some(true),
            Some(&st),
            None,
            vec![
                label_text_semibold(b, crate::embedded::i18n::tr_ml_edited_messages(), 12.5, text_muted()),
                b.div_box(Some(false), Some(&selector_row_st), None, msg_pills),
            ],
        )
    };

    // 2. Build version timeline: [Original / Edit 0, Edit 1, ..., Current]
    let mut versions: Vec<(String, String, String)> = Vec::new();
    for (i, (ts, content)) in active_msg.edit_history.iter().enumerate() {
        let label = if i == 0 {
            crate::embedded::i18n::tr_ml_version_original().to_string()
        } else {
            crate::embedded::i18n::tr_ml_version_edit(i)
        };
        versions.push((label, short_ts(ts), content.clone()));
    }
    let cur_label = if active_msg.deleted {
        crate::embedded::i18n::tr_ml_version_deleted().to_string()
    } else {
        crate::embedded::i18n::tr_ml_version_current().to_string()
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
            if v_idx == ver_idx { bg_accent() } else { bg_pill() },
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
            SharedString::from_owned(crate::embedded::i18n::tr_ml_msg_location(
                &active_msg.author,
                &active_msg.channel_id,
                &active_msg.id,
            )),
            13.0,
            text_muted(),
            Some(WEIGHT_MEDIUM),
        ),
        ver_bar,
        build_divider(b),
        styled_text_weighted(
            b,
            SharedString::from_owned(format!("{sel_ver_label}  ({sel_ver_ts})")),
            13.5,
            text_primary(),
            Some(WEIGHT_SEMIBOLD),
        ),
    ];

    let mut content_box_st = Style::column();
    content_box_st.padding = Some([12.0, 14.0, 12.0, 14.0]);
    content_box_st.radius = Some(6.0);
    content_box_st.background = Some(bg_input());
    content_box_st.border = Some((1.0, border_subtle()));
    content_box_st.width = Some(Length::Fraction(1.0));
    detail_children.push(b.div_box(
        Some(true),
        Some(&content_box_st),
        None,
        vec![styled_text(
            b,
            SharedString::from_owned(if sel_ver_content.is_empty() {
                crate::embedded::i18n::tr_ml_empty().to_string()
            } else {
                sel_ver_content.clone()
            }),
            13.5,
            text_primary(),
        )],
    ));

    // Side-by-side / comparison reference to Current version when inspecting an older edit
    if ver_idx + 1 < versions.len() {
        let (cur_l, cur_t, cur_c) = versions.last().unwrap();
        detail_children.push(styled_text_weighted(
            b,
            SharedString::from_owned(format!("{cur_l}  ({cur_t})")),
            12.5,
            text_muted(),
            Some(WEIGHT_SEMIBOLD),
        ));
        let mut cmp_st = Style::column();
        cmp_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
        cmp_st.radius = Some(6.0);
        cmp_st.background = Some(bg_card_alt());
        cmp_st.border = Some((1.0, border_subtle()));
        cmp_st.width = Some(Length::Fraction(1.0));
        detail_children.push(b.div_box(
            Some(true),
            Some(&cmp_st),
            None,
            vec![styled_text(
                b,
                SharedString::from_owned(if cur_c.is_empty() {
                    crate::embedded::i18n::tr_ml_empty().to_string()
                } else {
                    cur_c.clone()
                }),
                13.0,
                text_muted(),
            )],
        ));
    }

    let mut detail_card_st = Style::column();
    detail_card_st.gap = Some(12.0);
    detail_card_st.padding = Some([16.0, 16.0, 16.0, 16.0]);
    detail_card_st.radius = Some(8.0);
    detail_card_st.background = Some(bg_card());
    detail_card_st.border = Some((1.0, border_subtle()));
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
