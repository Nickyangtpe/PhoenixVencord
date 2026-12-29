//! MCP Approvals sub-tab builder.

use super::{
    build_badge, build_owned_button, build_styled_button, clip_chars, compact_json,
    current_mcp_phrase, label_text, styled_text, styled_text_weighted, bg_accent, bg_card_alt,
    bg_danger, bg_input, bg_pill, bg_success, bg_warn_btn, border_subtle, border_warn,
    MCP_PHRASE_FOCUSED, text_muted, text_primary,
};
use super::mcp::build_mcp_section;
use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::mcp::{ApprovalStatus, McpConfig, PendingApproval};
use crate::embedded::style::{
    Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_SPACE_BETWEEN, WEIGHT_SEMIBOLD,
};
use std::sync::atomic::Ordering;
use serde_json::Value;

pub(super) unsafe fn build_approvals_tab(
    b: &Builders,
    _cfg: &McpConfig,
    pending: &[PendingApproval],
    history: &[PendingApproval],
    now: u64,
) -> AnySlot {
            let phrase_focused = MCP_PHRASE_FOCUSED.load(Ordering::Acquire);
            let phrase = current_mcp_phrase();
            let mut input_st = Style::row();
            input_st.align = Some(ALIGN_CENTER);
            input_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
            input_st.height = Some(Length::Px(34.0));
            input_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
            input_st.radius = Some(8.0);
            input_st.background = Some(bg_input());
            input_st.border = Some((1.0, if phrase_focused { bg_accent() } else { border_subtle() }));
            input_st.width = Some(Length::Fraction(1.0));
            input_st.pointer = true;
            let phrase_text = if phrase.is_empty() {
                if phrase_focused {
                    styled_text(b, SharedString::of("|"), 13.0, text_primary())
                } else {
                    label_text(b, crate::embedded::i18n::tr_mcp_phrase_hint(), 12.0, text_muted())
                }
            } else {
                let display = if phrase_focused { format!("{phrase}|") } else { phrase.clone() };
                styled_text(b, SharedString::from_owned(display), 13.0, text_primary())
            };
            let mut phrase_children = vec![phrase_text];
            if !phrase.is_empty() {
                phrase_children.push(build_styled_button(
                    b,
                    crate::embedded::i18n::tr_clear(),
                    KEY_MCP_PHRASE_CLEAR,
                    "pv_mcp_phrase_clr",
                    bg_card_alt(),
                ));
            }
            let phrase_box = b.div_box(
                Some(false),
                Some(&input_st),
                Some((KEY_MCP_PHRASE_FOCUS, "pv_mcp_phrase_box")),
                phrase_children,
            );

            let mut pending_items: Vec<AnySlot> = vec![phrase_box];
            if pending.is_empty() {
                let mut empty_row = Style::row();
                empty_row.width = Some(Length::Fraction(1.0));
                empty_row.justify = Some(JUSTIFY_SPACE_BETWEEN);
                empty_row.align = Some(ALIGN_CENTER);
                empty_row.wrap = true;
                empty_row.gap = Some(8.0);
                pending_items.push(b.div_box(
                    Some(false),
                    Some(&empty_row),
                    None,
                    vec![
                        label_text(
                            b,
                            crate::embedded::i18n::tr_mcp_pending_empty(),
                            12.0,
                            text_muted(),
                        ),
                        build_styled_button(
                            b,
                            crate::embedded::i18n::tr_mcp_queue_synthetic_test(),
                            KEY_MCP_TEST_QUEUED_APPROVAL,
                            "pv_mcp_test_app",
                            bg_pill(),
                        ),
                    ],
                ));
            } else {
                for (idx, req) in pending.iter().enumerate() {
                    let remaining = req.expires_at.saturating_sub(now);
                    let high = req.risk.is_high_risk();

                    let mut tags_st = Style::row();
                    tags_st.wrap = true;
                    tags_st.gap = Some(6.0);
                    tags_st.align = Some(ALIGN_CENTER);
                    let tags = b.div_box(
                        Some(false),
                        Some(&tags_st),
                        None,
                        vec![
                            build_badge(
                                b,
                                req.risk.label().to_string(),
                                if high { bg_warn_btn() } else { bg_accent() },
                            ),
                            build_badge(b, format!("{} {}", req.method, req.tool), bg_pill()),
                            build_badge(
                                b,
                                crate::embedded::i18n::tr_mcp_left_seconds(remaining),
                                if remaining <= 30 { bg_danger() } else { bg_pill() },
                            ),
                            if req.requires_typed_confirmation {
                                build_badge(b, crate::embedded::i18n::tr_mcp_needs_approve().to_string(), bg_danger())
                            } else {
                                build_badge(b, crate::embedded::i18n::tr_mcp_1click().to_string(), bg_pill())
                            },
                        ],
                    );

                    let mut act_st = Style::row();
                    act_st.width = Some(Length::Fraction(1.0));
                    act_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
                    act_st.align = Some(ALIGN_CENTER);
                    let mut btns_st = Style::row();
                    btns_st.gap = Some(8.0);
                    let btns = b.div_box(
                        Some(false),
                        Some(&btns_st),
                        None,
                        vec![
                            build_owned_button(
                                b,
                                crate::embedded::i18n::tr_approve().to_string(),
                                KEY_MCP_APPROVE_BASE + idx as u64,
                                "pv_mcp_app",
                                if high { bg_warn_btn() } else { bg_success() },
                            ),
                            build_owned_button(
                                b,
                                crate::embedded::i18n::tr_deny().to_string(),
                                KEY_MCP_DENY_BASE + idx as u64,
                                "pv_mcp_deny",
                                bg_danger(),
                            ),
                        ],
                    );
                    let footer = b.div_box(
                        Some(false),
                        Some(&act_st),
                        None,
                        vec![
                            btns,
                            styled_text(b, SharedString::from_owned(req.id.clone()), 11.0, text_muted()),
                        ],
                    );

                    let mut card_st = Style::column();
                    card_st.gap = Some(6.0);
                    card_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
                    card_st.radius = Some(8.0);
                    card_st.background = Some(bg_card_alt());
                    card_st.border = Some((1.0, if high { border_warn() } else { border_subtle() }));
                    pending_items.push(b.div_box(
                        Some(true),
                        Some(&card_st),
                        None,
                        vec![
                            tags,
                            styled_text(
                                b,
                                SharedString::from_owned(format!("{} — {}", req.path, req.summary)),
                                12.0,
                                text_primary(),
                            ),
                            styled_text(
                                b,
                                SharedString::from_owned(crate::embedded::i18n::tr_mcp_target_args(
                                    &clip_chars(&req.target, 70),
                                    &compact_json(&req.arguments, 120),
                                )),
                                11.0,
                                text_muted(),
                            ),
                            footer,
                        ],
                    ));
                }
            }
            let pending_card = build_mcp_section(
                b,
                crate::embedded::i18n::tr_mcp_pending_queue(),
                Some(SharedString::of(
                    crate::embedded::i18n::tr_mcp_approval_note(),
                )),
                pending_items,
            );

            let mut hist_items: Vec<AnySlot> = Vec::new();
            if history.is_empty() {
                hist_items.push(label_text(b, crate::embedded::i18n::tr_mcp_no_decided_approvals(), 12.0, text_muted()));
            } else {
                for req in history {
                    let (badge_bg, status_text) = match req.status {
                        ApprovalStatus::Completed => (bg_success(), crate::embedded::i18n::tr_mcp_status_text("completed")),
                        ApprovalStatus::Failed => (bg_danger(), crate::embedded::i18n::tr_mcp_status_text("failed")),
                        ApprovalStatus::Denied => (bg_danger(), crate::embedded::i18n::tr_mcp_status_text("denied")),
                        ApprovalStatus::Cancelled => (bg_pill(), crate::embedded::i18n::tr_mcp_status_text("cancelled")),
                        ApprovalStatus::Expired => (bg_warn_btn(), crate::embedded::i18n::tr_mcp_status_text("expired")),
                        ApprovalStatus::Approved => (bg_accent(), crate::embedded::i18n::tr_mcp_status_text("approved")),
                        ApprovalStatus::Executing => (bg_accent(), crate::embedded::i18n::tr_mcp_status_text("executing")),
                        ApprovalStatus::Pending => (bg_pill(), crate::embedded::i18n::tr_mcp_status_text("pending")),
                    };
                    let mut top = Style::row();
                    top.gap = Some(6.0);
                    top.align = Some(ALIGN_CENTER);
                    top.wrap = true;
                    let header = b.div_box(
                        Some(false),
                        Some(&top),
                        None,
                        vec![
                            build_badge(b, status_text.to_string(), badge_bg),
                            styled_text_weighted(
                                b,
                                SharedString::from_owned(format!("{} {}", req.method, req.tool)),
                                12.0,
                                text_primary(),
                                Some(WEIGHT_SEMIBOLD),
                            ),
                            styled_text(
                                b,
                                SharedString::from_owned(clip_chars(&req.summary, 80)),
                                12.0,
                                text_muted(),
                            ),
                        ],
                    );
                    let detail = if let Some(err) = &req.error {
                        let code = err.get("code").and_then(Value::as_str).unwrap_or("error");
                        let msg = err
                            .get("message")
                            .and_then(Value::as_str)
                            .map(str::to_string)
                            .unwrap_or_else(|| compact_json(err, 140));
                        styled_text(
                            b,
                            SharedString::from_owned(format!("[{code}] {msg}")),
                            11.0,
                            Hsla { h: 0.0, s: 0.85, l: 0.68, a: 1.0 },
                        )
                    } else if let Some(res) = &req.result {
                        styled_text(
                            b,
                            SharedString::from_owned(crate::embedded::i18n::tr_mcp_result(&compact_json(res, 160))),
                            11.0,
                            text_muted(),
                        )
                    } else {
                        styled_text(
                            b,
                            SharedString::from_owned(crate::embedded::i18n::tr_mcp_decided_by(
                                req.decided_by.as_deref().unwrap_or(crate::embedded::i18n::tr_mcp_unknown())
                            )),
                            11.0,
                            text_muted(),
                        )
                    };
                    let mut item_st = Style::column();
                    item_st.gap = Some(4.0);
                    item_st.padding = Some([8.0, 10.0, 8.0, 10.0]);
                    item_st.radius = Some(6.0);
                    item_st.background = Some(bg_card_alt());
                    item_st.border = Some((1.0, border_subtle()));
                    hist_items.push(b.div_box(Some(true), Some(&item_st), None, vec![header, detail]));
                }
            }
            let history_card = build_mcp_section(
                b,
                crate::embedded::i18n::tr_mcp_recent_decisions(),
                Some(SharedString::of(crate::embedded::i18n::tr_mcp_recent_decisions_desc())),
                hist_items,
            );

            let mut col_st = Style::column();
            col_st.gap = Some(10.0);
            b.div_box(Some(true), Some(&col_st), None, vec![pending_card, history_card])
}
