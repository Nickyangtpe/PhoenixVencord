//! Embedded GPUI MCP settings tab (Overview, Scope, Tools, Approvals, Audit).

use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::mcp;
use crate::embedded::style::{
    Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_SPACE_BETWEEN, WEIGHT_BOLD,
    WEIGHT_SEMIBOLD,
};
use crate::embedded::widgets;
use std::sync::atomic::Ordering;

use super::{
    build_badge, build_owned_button, clip_chars, current_mcp_feedback, label_text,
    label_text_bold, label_text_semibold, mcp_pending_ids, styled_text, styled_text_weighted,
    bg_accent, bg_card, bg_card_alt, bg_danger, bg_input, bg_pill, bg_success, border_subtle,
    MCP_SUBTAB, text_muted, text_primary,
};

pub(super) unsafe fn build_mcp_section(
    b: &Builders,
    title: &'static str,
    body: Option<SharedString>,
    children: Vec<AnySlot>,
) -> AnySlot {
    widgets::section_card(b, title, body, children)
}

#[allow(dead_code)]
unsafe fn build_mcp_metric_tile(
    b: &Builders,
    label: &'static str,
    value: String,
    sub: String,
    _accent: Hsla,
) -> AnySlot {
    let mut tile_st = Style::column();
    tile_st.grow = Some(1.0);
    tile_st.width = Some(Length::Fraction(0.25));
    tile_st.gap = Some(4.0);
    tile_st.padding = Some([12.0, 14.0, 12.0, 14.0]);
    tile_st.radius = Some(8.0);
    tile_st.background = Some(bg_card_alt());
    tile_st.border = Some((1.0, border_subtle()));

    b.div_box(
        Some(true),
        Some(&tile_st),
        None,
        vec![
            label_text_semibold(b, label, 11.0, text_muted()),
            styled_text_weighted(
                b,
                SharedString::from_owned(value),
                17.0,
                text_primary(),
                Some(WEIGHT_BOLD),
            ),
            styled_text(b, SharedString::from_owned(sub), 11.0, text_muted()),
        ],
    )
}

pub(super) unsafe fn build_mcp_notice_banner(
    b: &Builders,
    text: String,
    accent: Hsla,
    bg: Hsla,
) -> AnySlot {
    widgets::notice_banner(b, text, accent, bg)
}

pub(super) unsafe fn build_mcp_github_button(
    b: &Builders,
    label: &'static str,
    key: u64,
    eid: &'static str,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.justify = Some(JUSTIFY_CENTER);
    st.gap = Some(6.0);
    st.padding = Some([4.0, 10.0, 4.0, 9.0]);
    st.radius = Some(6.0);
    st.background = Some(bg_pill());
    st.border = Some((1.0, border_subtle()));
    st.pointer = true;
    let mut children: Vec<AnySlot> = Vec::with_capacity(2);
    if let Some(ic) = b.icon("platforms/img_account_sync_github_white.svg", 13.5, text_primary()) {
        children.push(ic);
    }
    children.push(label_text_semibold(b, label, 11.5, text_primary()));
    b.div_box(Some(false), Some(&st), Some((key, eid)), children)
}

pub(super) unsafe fn build_mcp_mode_card(
    b: &Builders,
    title: &'static str,
    tag: &'static str,
    desc: &'static str,
    active: bool,
    accent: Hsla,
    key: u64,
    elem_id: &'static str,
) -> AnySlot {
    let mut hdr = Style::row();
    hdr.justify = Some(JUSTIFY_SPACE_BETWEEN);
    hdr.align = Some(ALIGN_CENTER);
    hdr.width = Some(Length::Fraction(1.0));
    let header_row = b.div_box(
        Some(false),
        Some(&hdr),
        None,
        vec![
            label_text_semibold(b, title, 13.0, text_primary()),
            build_badge(
                b,
                if active {
                    format!("● {tag}")
                } else {
                    crate::embedded::i18n::tr_mcp_select().to_string()
                },
                if active { accent } else { bg_pill() },
            ),
        ],
    );

    let mut card_st = Style::column();
    card_st.grow = Some(1.0);
    card_st.width = Some(Length::Fraction(0.5));
    card_st.gap = Some(6.0);
    card_st.padding = Some([12.0, 12.0, 12.0, 12.0]);
    card_st.radius = Some(8.0);
    card_st.background = Some(if active { bg_card_alt() } else { bg_input() });
    card_st.border = Some((if active { 2.0 } else { 1.0 }, if active { accent } else { border_subtle() }));
    card_st.pointer = true;
    b.div_box(
        Some(true),
        Some(&card_st),
        Some((key, elem_id)),
        vec![header_row, label_text(b, desc, 12.0, text_muted())],
    )
}

pub(super) unsafe fn build_mcp_tab(b: &Builders) -> AnySlot {
    use mcp::{bound_port, is_server_running, mcp_state, ApprovalStatus};
    use serde_json::Value;

    let running = is_server_running();
    let active_port = bound_port();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let (cfg, pending, history, audit_rows, last_err) = mcp_state()
        .lock()
        .map(|mut s| {
            s.expire_stale(now);
            let pending: Vec<mcp::PendingApproval> = mcp_pending_ids(&s)
                .iter()
                .filter_map(|id| s.approvals.get(id).cloned())
                .collect();
            let history: Vec<mcp::PendingApproval> = s
                .approval_order
                .iter()
                .rev()
                .filter_map(|id| s.approvals.get(id))
                .filter(|r| r.status != ApprovalStatus::Pending)
                .take(6)
                .cloned()
                .collect();
            let audit_rows: Vec<Value> = s.audit_tail(24);
            (s.config.clone(), pending, history, audit_rows, s.last_error.clone())
        })
        .unwrap_or_default();

    let tok = mcp::token_status();
    let token_configured = tok["configured"].as_bool().unwrap_or(false);
    let token_fingerprint = tok["fingerprint"]
        .as_str()
        .unwrap_or(crate::embedded::i18n::tr_mcp_none());
    let cat = mcp::catalog_overview();
    let by_risk = &cat["by_risk"];
    let reg = &cat["registry"];
    let reg_status = &reg["by_status"];

    // --- 1. Compact Header Bar ----------------------------------------------
    let mut left_hdr = Style::row();
    left_hdr.gap = Some(8.0);
    left_hdr.align = Some(ALIGN_CENTER);
    left_hdr.wrap = true;
    let endpoint = if running {
        format!("127.0.0.1:{active_port}")
    } else {
        format!("127.0.0.1:{}", cfg.bind_port)
    };
    let mut meta_parts = vec![
        if running {
            crate::embedded::i18n::tr_mcp_online(&endpoint)
        } else {
            crate::embedded::i18n::tr_mcp_offline(&endpoint)
        },
        if token_configured {
            crate::embedded::i18n::tr_mcp_token(&clip_chars(token_fingerprint, 10))
        } else {
            crate::embedded::i18n::tr_mcp_token_waiting().to_string()
        },
    ];
    if !pending.is_empty() {
        meta_parts.push(crate::embedded::i18n::tr_mcp_pending(pending.len()));
    }
    let mut title_col_st = Style::column();
    title_col_st.gap = Some(2.0);
    let title_row = b.div_box(
        Some(false),
        Some(&left_hdr),
        None,
        vec![
            label_text_bold(b, crate::embedded::i18n::tr_mcp_server(), 15.5, text_primary()),
            build_badge(
                b,
                if running {
                    crate::embedded::i18n::tr_mcp_badge_online().to_string()
                } else {
                    crate::embedded::i18n::tr_mcp_badge_offline().to_string()
                },
                if running { bg_success() } else { bg_danger() },
            ),
        ],
    );
    let hdr_left = b.div_box(
        Some(true),
        Some(&title_col_st),
        None,
        vec![
            title_row,
            styled_text(
                b,
                SharedString::from_owned(meta_parts.join("  ·  ")),
                11.5,
                text_muted(),
            ),
        ],
    );
    let status_btn = build_owned_button(
        b,
        if running {
            crate::embedded::i18n::tr_stop_server().to_string()
        } else {
            crate::embedded::i18n::tr_start_server().to_string()
        },
        KEY_MCP_TOGGLE_SERVER,
        "pv_mcp_toggle_srv",
        if running { bg_danger() } else { bg_success() },
    );
    let mut top_row = Style::row();
    top_row.width = Some(Length::Fraction(1.0));
    top_row.justify = Some(JUSTIFY_SPACE_BETWEEN);
    top_row.align = Some(ALIGN_CENTER);
    let cmd_row = b.div_box(Some(false), Some(&top_row), None, vec![hdr_left, status_btn]);

    let mut hdr_children = vec![cmd_row];
    if let Some(err) = last_err {
        hdr_children.push(build_mcp_notice_banner(
            b,
            crate::embedded::i18n::tr_mcp_error(&err),
            bg_danger(),
            bg_card_alt(),
        ));
    }
    if let Some(fb) = current_mcp_feedback() {
        hdr_children.push(build_mcp_notice_banner(b, fb, bg_accent(), bg_card_alt()));
    }
    let mut hdr_box = Style::column();
    hdr_box.gap = Some(8.0);
    hdr_box.padding = Some([12.0, 14.0, 12.0, 14.0]);
    hdr_box.radius = Some(10.0);
    hdr_box.background = Some(bg_card());
    hdr_box.border = Some((1.0, border_subtle()));
    let header_card = b.div_box(Some(true), Some(&hdr_box), None, hdr_children);

    // --- 2. Segmented Sub-Tab Bar -------------------------------------------
    let subtab = MCP_SUBTAB.load(Ordering::Acquire).min(3);
    let seg_btn = |label: String, idx: u8, key: u64, eid: &'static str| -> AnySlot {
        let active = subtab == idx;
        let mut st = Style::row();
        st.grow = Some(1.0);
        st.width = Some(Length::Fraction(0.25));
        st.justify = Some(JUSTIFY_CENTER);
        st.align = Some(ALIGN_CENTER);
        st.padding = Some([7.0, 8.0, 7.0, 8.0]);
        st.radius = Some(6.0);
        st.background = Some(if active { bg_accent() } else { bg_input() });
        st.pointer = true;
        b.div_box(
            Some(false),
            Some(&st),
            Some((key, eid)),
            vec![styled_text_weighted(
                b,
                SharedString::from_owned(label),
                12.0,
                if active { text_primary() } else { text_muted() },
                Some(if active { WEIGHT_SEMIBOLD } else { 500.0 }),
            )],
        )
    };
    let total_tools = cat["total"].as_u64().unwrap_or(0) as usize;
    let enabled_tools = total_tools.saturating_sub(cfg.disabled_tools.len());
    let tools_tab_label = format!("{} ({enabled_tools}/{total_tools})", crate::embedded::i18n::tr_mcp_tools());
    let approvals_tab_label = if pending.is_empty() {
        crate::embedded::i18n::tr_mcp_approvals().to_string()
    } else {
        format!("{} ({})", crate::embedded::i18n::tr_mcp_approvals(), pending.len())
    };
    let mut seg_st = Style::row();
    seg_st.width = Some(Length::Fraction(1.0));
    seg_st.gap = Some(4.0);
    seg_st.padding = Some([4.0, 4.0, 4.0, 4.0]);
    seg_st.radius = Some(8.0);
    seg_st.background = Some(bg_input());
    seg_st.border = Some((1.0, border_subtle()));
    let subtab_bar = b.div_box(
        Some(false),
        Some(&seg_st),
        None,
        vec![
            seg_btn(crate::embedded::i18n::tr_mcp_overview().to_string(), 0, KEY_MCP_SUBTAB_OVERVIEW, "pv_mcp_tab_ov"),
            seg_btn(approvals_tab_label, 1, KEY_MCP_SUBTAB_APPROVALS, "pv_mcp_tab_ap"),
            seg_btn(tools_tab_label, 2, KEY_MCP_SUBTAB_TOOLS, "pv_mcp_tab_tl"),
            seg_btn(crate::embedded::i18n::tr_mcp_audit().to_string(), 3, KEY_MCP_SUBTAB_AUDIT, "pv_mcp_tab_au"),
        ],
    );

    // --- 4. Sub-Tab Content -------------------------------------------------
    let body_slot = match subtab {
        0 => super::mcp_overview::build_overview_tab(b, &cfg),
        1 => super::mcp_approvals::build_approvals_tab(b, &cfg, &pending, &history, now),
        2 => super::mcp_tools::build_tools_tab(b, &cfg, enabled_tools, total_tools),
        _ => super::mcp_audit::build_audit_tab(b, &audit_rows, by_risk, reg, reg_status),
    };

    let mut col_st = Style::column();
    col_st.gap = Some(10.0);
    b.div_box(
        Some(true),
        Some(&col_st),
        None,
        vec![header_card, subtab_bar, body_slot],
    )
}
