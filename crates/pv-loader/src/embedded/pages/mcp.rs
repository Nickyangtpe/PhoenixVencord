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
    build_badge, build_checkbox, build_icon_only_button, build_owned_button, build_styled_button,
    clip_chars, compact_json, current_mcp_feedback, current_mcp_phrase, current_mcp_scope_input,
    label_text, label_text_bold, label_text_semibold, mcp_pending_ids, styled_text,
    styled_text_weighted, BG_ACCENT, BG_CARD, BG_CARD_ALT, BG_DANGER, BG_INPUT, BG_PILL,
    BG_SUCCESS, BG_WARN_BTN, BORDER_SUBTLE, BORDER_WARN, MCP_API_GROUP_EXPANDED, MCP_EXPANDED_CATS,
    MCP_PHRASE_FOCUSED, MCP_SCOPE_INPUT_FOCUSED, MCP_SCOPE_TAB, MCP_SUBTAB,
    MCP_UI_EXPANDED_SUBCATS, MCP_UI_GROUP_EXPANDED, TEXT_MUTED, TEXT_PRIMARY,
};

unsafe fn build_mcp_section(
    b: &Builders,
    title: &'static str,
    body: Option<SharedString>,
    children: Vec<AnySlot>,
) -> AnySlot {
    let mut all = Vec::with_capacity(children.len() + 2);
    all.push(label_text_semibold(b, title, 14.5, TEXT_PRIMARY));
    if let Some(ss) = body {
        all.push(styled_text(b, ss, 12.5, TEXT_MUTED));
    }
    all.extend(children);
    let mut st = Style::column();
    st.gap = Some(10.0);
    st.padding = Some([16.0, 18.0, 16.0, 18.0]);
    st.radius = Some(8.0);
    st.background = Some(BG_CARD);
    st.border = Some((1.0, BORDER_SUBTLE));
    b.div_box(Some(true), Some(&st), None, all)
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
    tile_st.background = Some(BG_CARD_ALT);
    tile_st.border = Some((1.0, BORDER_SUBTLE));

    b.div_box(
        Some(true),
        Some(&tile_st),
        None,
        vec![
            label_text_semibold(b, label, 11.0, TEXT_MUTED),
            styled_text_weighted(
                b,
                SharedString::from_owned(value),
                17.0,
                TEXT_PRIMARY,
                Some(WEIGHT_BOLD),
            ),
            styled_text(b, SharedString::from_owned(sub), 11.0, TEXT_MUTED),
        ],
    )
}

unsafe fn build_mcp_notice_banner(
    b: &Builders,
    text: String,
    accent: Hsla,
    bg: Hsla,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.padding = Some([8.0, 12.0, 8.0, 12.0]);
    st.radius = Some(6.0);
    st.background = Some(bg);
    st.border = Some((1.0, accent));
    b.div_box(
        Some(false),
        Some(&st),
        None,
        vec![styled_text(b, SharedString::from_owned(text), 12.0, TEXT_PRIMARY)],
    )
}

unsafe fn build_mcp_mode_card(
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
            label_text_semibold(b, title, 13.0, TEXT_PRIMARY),
            build_badge(
                b,
                if active { format!("● {tag}") } else { "Select".to_string() },
                if active { accent } else { BG_PILL },
            ),
        ],
    );

    let mut card_st = Style::column();
    card_st.grow = Some(1.0);
    card_st.width = Some(Length::Fraction(0.5));
    card_st.gap = Some(6.0);
    card_st.padding = Some([12.0, 12.0, 12.0, 12.0]);
    card_st.radius = Some(8.0);
    card_st.background = Some(if active { BG_CARD_ALT } else { BG_INPUT });
    card_st.border = Some((if active { 2.0 } else { 1.0 }, if active { accent } else { BORDER_SUBTLE }));
    card_st.pointer = true;
    b.div_box(
        Some(true),
        Some(&card_st),
        Some((key, elem_id)),
        vec![header_row, label_text(b, desc, 12.0, TEXT_MUTED)],
    )
}

pub(super) unsafe fn build_mcp_tab(b: &Builders) -> AnySlot {
    use mcp::{bound_port, is_server_running, mcp_state, ApprovalStatus, McpMode};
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
    let token_fingerprint = tok["fingerprint"].as_str().unwrap_or("none");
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
            format!("● Online · {endpoint}")
        } else {
            format!("○ Offline · {endpoint}")
        },
        if token_configured {
            format!("Token {}", clip_chars(token_fingerprint, 10))
        } else {
            "Token waiting".to_string()
        },
    ];
    if !pending.is_empty() {
        meta_parts.push(format!("{} pending", pending.len()));
    }
    let mut title_col_st = Style::column();
    title_col_st.gap = Some(2.0);
    let title_row = b.div_box(
        Some(false),
        Some(&left_hdr),
        None,
        vec![
            label_text_bold(b, "MCP Server", 15.5, TEXT_PRIMARY),
            build_badge(
                b,
                if running { "ONLINE".to_string() } else { "OFFLINE".to_string() },
                if running { BG_SUCCESS } else { BG_DANGER },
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
                TEXT_MUTED,
            ),
        ],
    );
    let status_btn = build_owned_button(
        b,
        if running { "Stop Server".to_string() } else { "Start Server".to_string() },
        KEY_MCP_TOGGLE_SERVER,
        "pv_mcp_toggle_srv",
        if running { BG_DANGER } else { BG_SUCCESS },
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
            format!("Error: {err}"),
            BG_DANGER,
            BG_CARD_ALT,
        ));
    }
    if let Some(fb) = current_mcp_feedback() {
        hdr_children.push(build_mcp_notice_banner(b, fb, BG_ACCENT, BG_CARD_ALT));
    }
    let mut hdr_box = Style::column();
    hdr_box.gap = Some(8.0);
    hdr_box.padding = Some([12.0, 14.0, 12.0, 14.0]);
    hdr_box.radius = Some(10.0);
    hdr_box.background = Some(BG_CARD);
    hdr_box.border = Some((1.0, BORDER_SUBTLE));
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
        st.background = Some(if active { BG_ACCENT } else { BG_INPUT });
        st.pointer = true;
        b.div_box(
            Some(false),
            Some(&st),
            Some((key, eid)),
            vec![styled_text_weighted(
                b,
                SharedString::from_owned(label),
                12.0,
                if active { TEXT_PRIMARY } else { TEXT_MUTED },
                Some(if active { WEIGHT_SEMIBOLD } else { 500.0 }),
            )],
        )
    };
    let total_tools = cat["total"].as_u64().unwrap_or(0) as usize;
    let enabled_tools = total_tools.saturating_sub(cfg.disabled_tools.len());
    let tools_tab_label = format!("Tools ({enabled_tools}/{total_tools})");
    let approvals_tab_label = if pending.is_empty() {
        "Approvals".to_string()
    } else {
        format!("Approvals ({})", pending.len())
    };
    let mut seg_st = Style::row();
    seg_st.width = Some(Length::Fraction(1.0));
    seg_st.gap = Some(4.0);
    seg_st.padding = Some([4.0, 4.0, 4.0, 4.0]);
    seg_st.radius = Some(8.0);
    seg_st.background = Some(BG_INPUT);
    seg_st.border = Some((1.0, BORDER_SUBTLE));
    let subtab_bar = b.div_box(
        Some(false),
        Some(&seg_st),
        None,
        vec![
            seg_btn("Overview & Safety".to_string(), 0, KEY_MCP_SUBTAB_OVERVIEW, "pv_mcp_tab_ov"),
            seg_btn(approvals_tab_label, 1, KEY_MCP_SUBTAB_APPROVALS, "pv_mcp_tab_ap"),
            seg_btn(tools_tab_label, 2, KEY_MCP_SUBTAB_TOOLS, "pv_mcp_tab_tl"),
            seg_btn("Audit & Catalog".to_string(), 3, KEY_MCP_SUBTAB_AUDIT, "pv_mcp_tab_au"),
        ],
    );

    // --- 4. Sub-Tab Content -------------------------------------------------
    let body_slot = match subtab {
        0 => {
            let mut mode_row_st = Style::row();
            mode_row_st.width = Some(Length::Fraction(1.0));
            mode_row_st.gap = Some(10.0);
            let mode_cards = b.div_box(
                Some(false),
                Some(&mode_row_st),
                None,
                vec![
                    build_mcp_mode_card(
                        b,
                        "UI Interaction (Beta)",
                        "Experimental",
                        "Controls native Discord UI in-process.",
                        cfg.mode == McpMode::UiInteraction,
                        BG_WARN_BTN,
                        KEY_MCP_MODE_UI,
                        "pv_mcp_mode_ui",
                    ),
                    build_mcp_mode_card(
                        b,
                        "API Requests (Default)",
                        "Recommended",
                        "REST API with approval gate & audit log.",
                        cfg.mode == McpMode::ApiRequest,
                        BG_ACCENT,
                        KEY_MCP_MODE_API,
                        "pv_mcp_mode_api",
                    ),
                ],
            );
            let mode_card = build_mcp_section(b, "Mode", None, vec![mode_cards]);

            let sw_ro = b.switch_row(
                "pv_mcp_ro_sw",
                "Read-Only Mode",
                Some("Block all mutating tools (POST/PUT/PATCH/DELETE)."),
                cfg.read_only,
                KEY_MCP_TOGGLE_READONLY,
            );
            let sw_ra = b.switch_row(
                "pv_mcp_ra_sw",
                "Require Approval",
                Some("Hold mutating calls until approved here."),
                cfg.require_approval,
                KEY_MCP_TOGGLE_APPROVAL,
            );
            let sw_au = b.switch_row(
                "pv_mcp_au_sw",
                "Audit Log",
                Some("Record redacted JSONL events."),
                cfg.audit_enabled,
                KEY_MCP_TOGGLE_AUDIT,
            );

            let mut knob_st = Style::row();
            knob_st.gap = Some(8.0);
            knob_st.align = Some(ALIGN_CENTER);
            knob_st.wrap = true;
            knob_st.padding = Some([8.0, 10.0, 8.0, 10.0]);
            knob_st.radius = Some(6.0);
            knob_st.background = Some(BG_CARD_ALT);
            let knobs_row = b.div_box(
                Some(false),
                Some(&knob_st),
                None,
                vec![
                    label_text(b, "Approval TTL:", 12.0, TEXT_MUTED),
                    build_styled_button(b, "-30s", KEY_MCP_TTL_DEC, "pv_mcp_ttl_dec", BG_PILL),
                    styled_text_weighted(
                        b,
                        SharedString::from_owned(format!("{}s", cfg.clamped_ttl())),
                        13.0,
                        TEXT_PRIMARY,
                        Some(WEIGHT_SEMIBOLD),
                    ),
                    build_styled_button(b, "+30s", KEY_MCP_TTL_INC, "pv_mcp_ttl_inc", BG_PILL),
                    label_text(b, "   Loopback Port:", 12.0, TEXT_MUTED),
                    build_icon_only_button(
                        b,
                        "icons/Minus.svg",
                        14.0,
                        TEXT_PRIMARY,
                        KEY_MCP_PORT_DEC,
                        "pv_mcp_port_dec",
                        BG_PILL,
                    ),
                    styled_text_weighted(
                        b,
                        SharedString::from_owned(format!("{}", cfg.bind_port)),
                        13.0,
                        TEXT_PRIMARY,
                        Some(WEIGHT_SEMIBOLD),
                    ),
                    build_icon_only_button(
                        b,
                        "icons/PlusSmall.svg",
                        14.0,
                        TEXT_PRIMARY,
                        KEY_MCP_PORT_INC,
                        "pv_mcp_port_inc",
                        BG_PILL,
                    ),
                ],
            );
            let safety_card = build_mcp_section(
                b,
                "Safety & Runtime Controls",
                None,
                vec![sw_ro, sw_ra, sw_au, knobs_row],
            );

            let scope_tab = MCP_SCOPE_TAB.load(Ordering::Acquire);
            let scope_focused = MCP_SCOPE_INPUT_FOCUSED.load(Ordering::Acquire);
            let scope_input = current_mcp_scope_input();
            let scope_tab_btn = |label: String, active: bool, key: u64, eid: &'static str| -> AnySlot {
                let mut st = Style::row();
                st.align = Some(ALIGN_CENTER);
                st.justify = Some(JUSTIFY_CENTER);
                st.padding = Some([5.0, 10.0, 5.0, 10.0]);
                st.radius = Some(6.0);
                st.background = Some(if active { BG_ACCENT } else { BG_CARD_ALT });
                st.border = Some((1.0, if active { BG_ACCENT } else { BORDER_SUBTLE }));
                st.pointer = true;
                b.div_box(
                    Some(false),
                    Some(&st),
                    Some((key, eid)),
                    vec![styled_text_weighted(
                        b,
                        SharedString::from_owned(label),
                        11.5,
                        if active { TEXT_PRIMARY } else { TEXT_MUTED },
                        Some(if active { WEIGHT_SEMIBOLD } else { 500.0 }),
                    )],
                )
            };
            let mut scope_tabs_st = Style::row();
            scope_tabs_st.wrap = true;
            scope_tabs_st.gap = Some(6.0);
            let scope_tabs = b.div_box(
                Some(false),
                Some(&scope_tabs_st),
                None,
                vec![
                    scope_tab_btn(
                        format!("Users ({})", cfg.allowed_users.len()),
                        scope_tab == 0,
                        KEY_MCP_SCOPE_USERS_TAB,
                        "pv_mcp_sc_tab_u",
                    ),
                    scope_tab_btn(
                        format!("Channels ({})", cfg.allowed_channels.len()),
                        scope_tab == 1,
                        KEY_MCP_SCOPE_CHANNELS_TAB,
                        "pv_mcp_sc_tab_c",
                    ),
                    scope_tab_btn(
                        format!("Guilds ({})", cfg.allowed_guilds.len()),
                        scope_tab == 2,
                        KEY_MCP_SCOPE_GUILDS_TAB,
                        "pv_mcp_sc_tab_g",
                    ),
                ],
            );

            let (active_list, rem_base, rem_prefix, active_label) = match scope_tab {
                0 => (
                    &cfg.allowed_users,
                    KEY_MCP_SCOPE_REM_USER_BASE,
                    "pv_mcp_sc_ru",
                    "User",
                ),
                1 => (
                    &cfg.allowed_channels,
                    KEY_MCP_SCOPE_REM_CHAN_BASE,
                    "pv_mcp_sc_rc",
                    "Channel",
                ),
                _ => (
                    &cfg.allowed_guilds,
                    KEY_MCP_SCOPE_REM_GUILD_BASE,
                    "pv_mcp_sc_rg",
                    "Guild",
                ),
            };

            let mut scope_inp_st = Style::row();
            scope_inp_st.grow = Some(1.0);
            scope_inp_st.align = Some(ALIGN_CENTER);
            scope_inp_st.height = Some(Length::Px(32.0));
            scope_inp_st.padding = Some([0.0, 10.0, 0.0, 10.0]);
            scope_inp_st.radius = Some(6.0);
            scope_inp_st.background = Some(BG_INPUT);
            scope_inp_st.border = Some((1.0, if scope_focused { BG_ACCENT } else { BORDER_SUBTLE }));
            scope_inp_st.pointer = true;
            let scope_inp_text = if scope_input.is_empty() {
                if scope_focused {
                    styled_text(b, SharedString::of("|"), 12.0, TEXT_PRIMARY)
                } else {
                    styled_text(
                        b,
                        SharedString::from_owned(format!(
                            "Click and enter numeric {active_label} ID (Ctrl+V supported)"
                        )),
                        11.5,
                        TEXT_MUTED,
                    )
                }
            } else {
                styled_text(
                    b,
                    SharedString::from_owned(if scope_focused {
                        format!("{scope_input}|")
                    } else {
                        scope_input.clone()
                    }),
                    12.0,
                    TEXT_PRIMARY,
                )
            };
            let scope_inp_box = b.div_box(
                Some(false),
                Some(&scope_inp_st),
                Some((KEY_MCP_SCOPE_INPUT_FOCUS, "pv_mcp_sc_inp")),
                vec![scope_inp_text],
            );
            let mut scope_add_row_st = Style::row();
            scope_add_row_st.width = Some(Length::Fraction(1.0));
            scope_add_row_st.gap = Some(6.0);
            scope_add_row_st.align = Some(ALIGN_CENTER);
            let scope_add_row = b.div_box(
                Some(false),
                Some(&scope_add_row_st),
                None,
                vec![
                    scope_inp_box,
                    build_styled_button(b, "Add", KEY_MCP_SCOPE_ADD, "pv_mcp_sc_add", BG_SUCCESS),
                    build_styled_button(
                        b,
                        "Clear",
                        KEY_MCP_SCOPE_CLEAR_LIST,
                        "pv_mcp_sc_clr",
                        BG_CARD_ALT,
                    ),
                ],
            );

            let mut pills_st = Style::row();
            pills_st.wrap = true;
            pills_st.gap = Some(6.0);
            let scope_list_view = if active_list.is_empty() {
                styled_text(
                    b,
                    SharedString::from_owned(format!(
                        "Unrestricted — all {active_label}s allowed. Add IDs above to restrict."
                    )),
                    11.5,
                    TEXT_MUTED,
                )
            } else {
                let mut pills: Vec<AnySlot> = Vec::with_capacity(active_list.len());
                for (i, id) in active_list.iter().take(64).enumerate() {
                    let mut pill_st = Style::row();
                    pill_st.align = Some(ALIGN_CENTER);
                    pill_st.gap = Some(6.0);
                    pill_st.padding = Some([4.0, 8.0, 4.0, 8.0]);
                    pill_st.radius = Some(6.0);
                    pill_st.background = Some(BG_CARD_ALT);
                    pill_st.border = Some((1.0, BORDER_SUBTLE));
                    let mut x_st = Style::row();
                    x_st.pointer = true;
                    x_st.padding = Some([0.0, 3.0, 0.0, 3.0]);
                    let x_children = b.icon("icons/XSmall.svg", 12.0, TEXT_MUTED).into_iter().collect();
                    let x_btn = b.div_box(
                        Some(false),
                        Some(&x_st),
                        Some((rem_base + i as u64, rem_prefix)),
                        x_children,
                    );
                    pills.push(b.div_box(
                        Some(false),
                        Some(&pill_st),
                        None,
                        vec![styled_text(b, SharedString::from_owned(id.clone()), 11.5, TEXT_PRIMARY), x_btn],
                    ));
                }
                b.div_box(Some(false), Some(&pills_st), None, pills)
            };

            let scope_card = build_mcp_section(
                b,
                "Scope Allow-List",
                Some(SharedString::of(
                    "Empty list allows all targets.",
                )),
                vec![
                    scope_tabs,
                    scope_add_row,
                    scope_list_view,
                ],
            );

            let mut col_st = Style::column();
            col_st.gap = Some(10.0);
            b.div_box(Some(true), Some(&col_st), None, vec![mode_card, safety_card, scope_card])
        }
        1 => {
            let phrase_focused = MCP_PHRASE_FOCUSED.load(Ordering::Acquire);
            let phrase = current_mcp_phrase();
            let mut input_st = Style::row();
            input_st.align = Some(ALIGN_CENTER);
            input_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
            input_st.height = Some(Length::Px(34.0));
            input_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
            input_st.radius = Some(8.0);
            input_st.background = Some(BG_INPUT);
            input_st.border = Some((1.0, if phrase_focused { BG_ACCENT } else { BORDER_SUBTLE }));
            input_st.width = Some(Length::Fraction(1.0));
            input_st.pointer = true;
            let phrase_text = if phrase.is_empty() {
                if phrase_focused {
                    styled_text(b, SharedString::of("|"), 13.0, TEXT_PRIMARY)
                } else {
                    label_text(b, "Click and type APPROVE for high-risk actions", 12.0, TEXT_MUTED)
                }
            } else {
                let display = if phrase_focused { format!("{phrase}|") } else { phrase.clone() };
                styled_text(b, SharedString::from_owned(display), 13.0, TEXT_PRIMARY)
            };
            let mut phrase_children = vec![phrase_text];
            if !phrase.is_empty() {
                phrase_children.push(build_styled_button(
                    b,
                    "Clear",
                    KEY_MCP_PHRASE_CLEAR,
                    "pv_mcp_phrase_clr",
                    BG_CARD_ALT,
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
                            "No pending requests. Mutating tool calls pause here until reviewed.",
                            12.0,
                            TEXT_MUTED,
                        ),
                        build_styled_button(
                            b,
                            "Queue Synthetic Test",
                            KEY_MCP_TEST_QUEUED_APPROVAL,
                            "pv_mcp_test_app",
                            BG_PILL,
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
                                if high { BG_WARN_BTN } else { BG_ACCENT },
                            ),
                            build_badge(b, format!("{} {}", req.method, req.tool), BG_PILL),
                            build_badge(
                                b,
                                format!("{remaining}s left"),
                                if remaining <= 30 { BG_DANGER } else { BG_PILL },
                            ),
                            if req.requires_typed_confirmation {
                                build_badge(b, "Needs APPROVE".to_string(), BG_DANGER)
                            } else {
                                build_badge(b, "1-Click".to_string(), BG_PILL)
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
                                "Approve".to_string(),
                                KEY_MCP_APPROVE_BASE + idx as u64,
                                "pv_mcp_app",
                                if high { BG_WARN_BTN } else { BG_SUCCESS },
                            ),
                            build_owned_button(
                                b,
                                "Deny".to_string(),
                                KEY_MCP_DENY_BASE + idx as u64,
                                "pv_mcp_deny",
                                BG_DANGER,
                            ),
                        ],
                    );
                    let footer = b.div_box(
                        Some(false),
                        Some(&act_st),
                        None,
                        vec![
                            btns,
                            styled_text(b, SharedString::from_owned(req.id.clone()), 11.0, TEXT_MUTED),
                        ],
                    );

                    let mut card_st = Style::column();
                    card_st.gap = Some(6.0);
                    card_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
                    card_st.radius = Some(8.0);
                    card_st.background = Some(BG_CARD_ALT);
                    card_st.border = Some((1.0, if high { BORDER_WARN } else { BORDER_SUBTLE }));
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
                                TEXT_PRIMARY,
                            ),
                            styled_text(
                                b,
                                SharedString::from_owned(format!(
                                    "Target: {} · Args: {}",
                                    clip_chars(&req.target, 70),
                                    compact_json(&req.arguments, 120)
                                )),
                                11.0,
                                TEXT_MUTED,
                            ),
                            footer,
                        ],
                    ));
                }
            }
            let pending_card = build_mcp_section(
                b,
                "Pending Queue",
                Some(SharedString::of(
                    "No MCP tool can approve its own request. High-risk requests require typing APPROVE.",
                )),
                pending_items,
            );

            let mut hist_items: Vec<AnySlot> = Vec::new();
            if history.is_empty() {
                hist_items.push(label_text(b, "No decided approvals yet.", 12.0, TEXT_MUTED));
            } else {
                for req in &history {
                    let (badge_bg, status_text) = match req.status {
                        ApprovalStatus::Completed => (BG_SUCCESS, "completed"),
                        ApprovalStatus::Failed => (BG_DANGER, "failed"),
                        ApprovalStatus::Denied => (BG_DANGER, "denied"),
                        ApprovalStatus::Cancelled => (BG_PILL, "cancelled"),
                        ApprovalStatus::Expired => (BG_WARN_BTN, "expired"),
                        ApprovalStatus::Approved => (BG_ACCENT, "approved"),
                        ApprovalStatus::Executing => (BG_ACCENT, "executing"),
                        ApprovalStatus::Pending => (BG_PILL, "pending"),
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
                                TEXT_PRIMARY,
                                Some(WEIGHT_SEMIBOLD),
                            ),
                            styled_text(
                                b,
                                SharedString::from_owned(clip_chars(&req.summary, 80)),
                                12.0,
                                TEXT_MUTED,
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
                            SharedString::from_owned(format!("Result: {}", compact_json(res, 160))),
                            11.0,
                            TEXT_MUTED,
                        )
                    } else {
                        styled_text(
                            b,
                            SharedString::from_owned(format!(
                                "Decided by {}",
                                req.decided_by.as_deref().unwrap_or("unknown")
                            )),
                            11.0,
                            TEXT_MUTED,
                        )
                    };
                    let mut item_st = Style::column();
                    item_st.gap = Some(4.0);
                    item_st.padding = Some([8.0, 10.0, 8.0, 10.0]);
                    item_st.radius = Some(6.0);
                    item_st.background = Some(BG_CARD_ALT);
                    item_st.border = Some((1.0, BORDER_SUBTLE));
                    hist_items.push(b.div_box(Some(true), Some(&item_st), None, vec![header, detail]));
                }
            }
            let history_card = build_mcp_section(
                b,
                "Recent Decisions",
                Some(SharedString::of("Last 6 decided requests (newest first).")),
                hist_items,
            );

            let mut col_st = Style::column();
            col_st.gap = Some(10.0);
            b.div_box(Some(true), Some(&col_st), None, vec![pending_card, history_card])
        }
        2 => {
            let cats = mcp::catalog_categories();
            let expanded_set = MCP_EXPANDED_CATS
                .lock()
                .ok()
                .and_then(|g| g.clone())
                .unwrap_or_default();

            let mut toolbar_btns = Style::row();
            toolbar_btns.wrap = true;
            toolbar_btns.gap = Some(6.0);
            toolbar_btns.align = Some(ALIGN_CENTER);
            let toolbar_row = b.div_box(
                Some(false),
                Some(&toolbar_btns),
                None,
                vec![
                    build_styled_button(
                        b,
                        "Enable All",
                        KEY_MCP_TOOLS_ENABLE_ALL,
                        "pv_mcp_tl_en_all",
                        BG_SUCCESS,
                    ),
                    build_styled_button(
                        b,
                        "Disable All",
                        KEY_MCP_TOOLS_DISABLE_ALL,
                        "pv_mcp_tl_dis_all",
                        BG_DANGER,
                    ),
                    build_styled_button(
                        b,
                        "Reset Defaults",
                        KEY_MCP_TOOLS_RESET_DEFAULTS,
                        "pv_mcp_tl_reset",
                        BG_WARN_BTN,
                    ),
                    build_styled_button(
                        b,
                        "Expand All",
                        KEY_MCP_TOOLS_EXPAND_ALL,
                        "pv_mcp_tl_exp_all",
                        BG_CARD_ALT,
                    ),
                    build_styled_button(
                        b,
                        "Collapse All",
                        KEY_MCP_TOOLS_COLLAPSE_ALL,
                        "pv_mcp_tl_col_all",
                        BG_CARD_ALT,
                    ),
                ],
            );

            let ui_tools: Vec<_> = cats
                .iter()
                .flat_map(|(_, list)| list.iter().copied())
                .filter(|t| mcp::ui_backend::is_supported_ui_tool(&t.name))
                .collect();
            let ui_total = ui_tools.len();
            let ui_enabled = ui_tools
                .iter()
                .filter(|t| cfg.is_tool_enabled(&t.name))
                .count();
            let ui_all_on = ui_total > 0 && ui_enabled == ui_total;
            let ui_expanded = MCP_UI_GROUP_EXPANDED.load(Ordering::Acquire);

            let ui_tools_vec: Vec<_> = ui_tools.iter().copied().collect();
            let ui_name_idx: std::collections::HashMap<&str, usize> = ui_tools_vec
                .iter()
                .enumerate()
                .map(|(i, t)| (t.name.as_str(), i))
                .collect();
            let mut ui_subcat_names: Vec<String> = ui_tools
                .iter()
                .map(|t| mcp::ui_backend::ui_tool_subcategory(&t.name).to_string())
                .collect();
            ui_subcat_names.sort();
            ui_subcat_names.dedup();
            let ui_expanded_subcats = MCP_UI_EXPANDED_SUBCATS
                .lock()
                .ok()
                .and_then(|g| g.clone())
                .unwrap_or_else(|| ui_subcat_names.iter().cloned().collect());

            let mut ui_left_st = Style::row();
            ui_left_st.grow = Some(1.0);
            ui_left_st.gap = Some(8.0);
            ui_left_st.align = Some(ALIGN_CENTER);
            ui_left_st.pointer = true;
            let ui_cat_left = b.div_box(
                Some(false),
                Some(&ui_left_st),
                Some((KEY_MCP_UI_GROUP_EXPAND, "pv_mcp_ui_grp_exp")),
                vec![
                    styled_text_weighted(
                        b,
                        SharedString::from_owned(format!(
                            "{} UI Interaction (Beta)",
                            if ui_expanded { "▾" } else { "▸" }
                        )),
                        13.5,
                        TEXT_PRIMARY,
                        Some(WEIGHT_SEMIBOLD),
                    ),
                    build_badge(
                        b,
                        format!("{ui_enabled}/{ui_total}"),
                        if ui_enabled == 0 {
                            BG_PILL
                        } else if ui_all_on {
                            BG_ACCENT
                        } else {
                            BG_WARN_BTN
                        },
                    ),
                ],
            );
            let ui_cat_check = build_checkbox(
                b,
                ui_all_on,
                ui_enabled > 0 && !ui_all_on,
                Some((KEY_MCP_UI_GROUP_TOGGLE, "pv_mcp_ui_grp_cb")),
            );
            let mut ui_hdr_st = Style::row();
            ui_hdr_st.width = Some(Length::Fraction(1.0));
            ui_hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
            ui_hdr_st.align = Some(ALIGN_CENTER);
            ui_hdr_st.padding = Some([8.0, 10.0, 8.0, 10.0]);
            let ui_hdr = b.div_box(
                Some(false),
                Some(&ui_hdr_st),
                None,
                vec![ui_cat_left, ui_cat_check],
            );
            let mut ui_card_children: Vec<AnySlot> = vec![ui_hdr];
            if ui_expanded {
                let mut sub_wrap_st = Style::column();
                sub_wrap_st.gap = Some(6.0);
                sub_wrap_st.padding = Some([2.0, 8.0, 8.0, 14.0]);
                let mut sub_cards: Vec<AnySlot> = Vec::with_capacity(ui_subcat_names.len());
                for (sub_idx, sub_name) in ui_subcat_names.iter().enumerate() {
                    let sub_tools: Vec<(usize, _)> = ui_tools
                        .iter()
                        .filter(|t| mcp::ui_backend::ui_tool_subcategory(&t.name) == sub_name)
                        .map(|t| (ui_name_idx.get(t.name.as_str()).copied().unwrap_or(0), *t))
                        .collect();
                    let sub_total = sub_tools.len();
                    let sub_enabled = sub_tools
                        .iter()
                        .filter(|(_, t)| cfg.is_tool_enabled(&t.name))
                        .count();
                    let sub_all_on = sub_total > 0 && sub_enabled == sub_total;
                    let sub_exp = ui_expanded_subcats.contains(sub_name);

                    let mut sub_left_st = Style::row();
                    sub_left_st.grow = Some(1.0);
                    sub_left_st.gap = Some(8.0);
                    sub_left_st.align = Some(ALIGN_CENTER);
                    sub_left_st.pointer = true;
                    let sub_left = b.div_box(
                        Some(false),
                        Some(&sub_left_st),
                        Some((KEY_MCP_UI_SUBCAT_EXPAND_BASE + sub_idx as u64, "pv_mcp_ui_sub_exp")),
                        vec![
                            styled_text_weighted(
                                b,
                                SharedString::from_owned(format!(
                                    "{} {sub_name}",
                                    if sub_exp { "▾" } else { "▸" }
                                )),
                                12.5,
                                TEXT_PRIMARY,
                                Some(WEIGHT_SEMIBOLD),
                            ),
                            build_badge(
                                b,
                                format!("{sub_enabled}/{sub_total}"),
                                if sub_enabled == 0 {
                                    BG_PILL
                                } else if sub_all_on {
                                    BG_ACCENT
                                } else {
                                    BG_WARN_BTN
                                },
                            ),
                        ],
                    );
                    let sub_cb = build_checkbox(
                        b,
                        sub_all_on,
                        sub_enabled > 0 && !sub_all_on,
                        Some((KEY_MCP_UI_SUBCAT_TOGGLE_BASE + sub_idx as u64, "pv_mcp_ui_sub_cb")),
                    );
                    let mut sub_hdr_st = Style::row();
                    sub_hdr_st.width = Some(Length::Fraction(1.0));
                    sub_hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
                    sub_hdr_st.align = Some(ALIGN_CENTER);
                    sub_hdr_st.padding = Some([6.0, 10.0, 6.0, 10.0]);
                    let sub_hdr = b.div_box(
                        Some(false),
                        Some(&sub_hdr_st),
                        None,
                        vec![sub_left, sub_cb],
                    );
                    let mut sub_children: Vec<AnySlot> = vec![sub_hdr];
                    if sub_exp {
                        let mut grid_st = Style::column();
                        grid_st.gap = Some(4.0);
                        grid_st.padding = Some([2.0, 8.0, 8.0, 12.0]);
                        let mut tool_cells: Vec<AnySlot> = Vec::with_capacity(sub_tools.len());
                        for (ui_idx, tool) in sub_tools {
                            let is_on = cfg.is_tool_enabled(&tool.name);
                            let cb = build_checkbox(b, is_on, false, None);
                            let mut text_col_st = Style::column();
                            text_col_st.grow = Some(1.0);
                            text_col_st.min_width = Some(Length::Px(0.0));
                            text_col_st.gap = Some(1.0);
                            let mut title_row_st = Style::row();
                            title_row_st.align = Some(ALIGN_CENTER);
                            title_row_st.gap = Some(4.0);
                            title_row_st.wrap = true;
                            let mut title_items = vec![styled_text_weighted(
                                b,
                                SharedString::from_owned(tool.display_title()),
                                12.0,
                                if is_on { TEXT_PRIMARY } else { TEXT_MUTED },
                                Some(500.0),
                            )];
                            if tool.risk != "read" {
                                title_items.push(build_badge(b, tool.risk.clone(), BG_PILL));
                            }
                            let title_row = b.div_box(
                                Some(false),
                                Some(&title_row_st),
                                None,
                                title_items,
                            );
                            let id_label = styled_text(
                                b,
                                SharedString::from_owned(tool.name.clone()),
                                10.0,
                                TEXT_MUTED,
                            );
                            let text_col = b.div_box(
                                Some(true),
                                Some(&text_col_st),
                                None,
                                vec![title_row, id_label],
                            );
                            let mut cell_st = Style::row();
                            cell_st.grow = Some(1.0);
                            cell_st.shrink = Some(1.0);
                            cell_st.width = Some(Length::Fraction(0.5));
                            cell_st.min_width = Some(Length::Px(0.0));
                            cell_st.height = Some(Length::Px(54.0));
                            cell_st.align = Some(ALIGN_CENTER);
                            cell_st.gap = Some(8.0);
                            cell_st.padding = Some([6.0, 8.0, 6.0, 8.0]);
                            cell_st.radius = Some(6.0);
                            cell_st.background = Some(BG_INPUT);
                            cell_st.border = Some((1.0, BORDER_SUBTLE));
                            cell_st.pointer = true;
                            tool_cells.push(b.div_box(
                                Some(false),
                                Some(&cell_st),
                                Some((
                                    KEY_MCP_UI_TOOL_TOGGLE_BASE + ui_idx as u64,
                                    "pv_mcp_ui_tl_row",
                                )),
                                vec![cb, text_col],
                            ));
                        }
                        let grid_rows = widgets::equal_grid_2col(b, tool_cells, 6.0);
                        sub_children.push(b.div_box(Some(true), Some(&grid_st), None, grid_rows));
                    }
                    let mut sub_card_st = Style::column();
                    sub_card_st.radius = Some(6.0);
                    sub_card_st.background = Some(BG_CARD);
                    sub_card_st.border = Some((1.0, BORDER_SUBTLE));
                    sub_cards.push(b.div_box(Some(true), Some(&sub_card_st), None, sub_children));
                }
                ui_card_children.push(b.div_box(Some(true), Some(&sub_wrap_st), None, sub_cards));
            }
            let mut ui_card_st = Style::column();
            ui_card_st.radius = Some(8.0);
            ui_card_st.background = Some(BG_CARD_ALT);
            ui_card_st.border = Some((1.0, BORDER_WARN));
            let ui_card = b.div_box(Some(true), Some(&ui_card_st), None, ui_card_children);

            let mut cat_cards: Vec<AnySlot> = Vec::new();
            let mut flat_tool_idx: usize = 0;

            for (cat_idx, (cat_name, tools)) in cats.iter().enumerate() {
                let cat_total = tools.len();
                let cat_enabled = tools
                    .iter()
                    .filter(|t| cfg.is_tool_enabled(&t.name))
                    .count();
                let all_on = cat_enabled == cat_total;
                let expanded = expanded_set.contains(cat_name);
                let cat_label = format!(
                    "{} {}",
                    if expanded { "▾" } else { "▸" },
                    cat_name
                        .split(['_', '-'])
                        .filter(|w| !w.is_empty())
                        .map(|w| {
                            let mut ch = w.chars();
                            match ch.next() {
                                Some(first) => format!("{}{}", first.to_uppercase(), ch.as_str()),
                                None => String::new(),
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(" ")
                );

                let mut left_st = Style::row();
                left_st.grow = Some(1.0);
                left_st.gap = Some(8.0);
                left_st.align = Some(ALIGN_CENTER);
                left_st.pointer = true;
                let cat_left = b.div_box(
                    Some(false),
                    Some(&left_st),
                    Some((KEY_MCP_CAT_EXPAND_BASE + cat_idx as u64, "pv_mcp_cat_exp")),
                    vec![
                        styled_text_weighted(
                            b,
                            SharedString::from_owned(cat_label),
                            13.0,
                            TEXT_PRIMARY,
                            Some(WEIGHT_SEMIBOLD),
                        ),
                        build_badge(
                            b,
                            format!("{cat_enabled}/{cat_total}"),
                            if cat_enabled == 0 {
                                BG_PILL
                            } else if all_on {
                                BG_ACCENT
                            } else {
                                BG_WARN_BTN
                            },
                        ),
                    ],
                );

                let cat_cb = build_checkbox(
                    b,
                    all_on,
                    cat_enabled > 0 && !all_on,
                    Some((KEY_MCP_CAT_TOGGLE_BASE + cat_idx as u64, "pv_mcp_cat_cb")),
                );

                let mut hdr_row_st = Style::row();
                hdr_row_st.width = Some(Length::Fraction(1.0));
                hdr_row_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
                hdr_row_st.align = Some(ALIGN_CENTER);
                hdr_row_st.padding = Some([8.0, 10.0, 8.0, 10.0]);
                let cat_hdr = b.div_box(
                    Some(false),
                    Some(&hdr_row_st),
                    None,
                    vec![cat_left, cat_cb],
                );

                let mut card_children: Vec<AnySlot> = vec![cat_hdr];

                if expanded {
                    let mut grid_st = Style::column();
                    grid_st.gap = Some(4.0);
                    grid_st.padding = Some([4.0, 10.0, 10.0, 12.0]);
                    let mut tool_cells: Vec<AnySlot> = Vec::with_capacity(tools.len());
                    for (local_i, tool) in tools.iter().enumerate() {
                        let global_idx = flat_tool_idx + local_i;
                        let is_on = cfg.is_tool_enabled(&tool.name);
                        let title_text = tool.display_title();
                        let id_text = tool.name.clone();

                        let cb = build_checkbox(b, is_on, false, None);

                        let mut text_col_st = Style::column();
                        text_col_st.grow = Some(1.0);
                        text_col_st.min_width = Some(Length::Px(0.0));
                        text_col_st.gap = Some(1.0);

                        let mut title_row_st = Style::row();
                        title_row_st.align = Some(ALIGN_CENTER);
                        title_row_st.gap = Some(4.0);
                        title_row_st.wrap = true;
                        let mut title_items = vec![styled_text_weighted(
                            b,
                            SharedString::from_owned(title_text),
                            12.0,
                            if is_on { TEXT_PRIMARY } else { TEXT_MUTED },
                            Some(500.0),
                        )];
                        if mcp::ui_backend::is_supported_ui_tool(&tool.name) || tool.local {
                            title_items.push(build_badge(b, "UI".to_string(), BG_ACCENT));
                        }
                        if tool.risk != "read" {
                            title_items.push(build_badge(
                                b,
                                tool.risk.clone(),
                                BG_PILL,
                            ));
                        }
                        let title_row = b.div_box(
                            Some(false),
                            Some(&title_row_st),
                            None,
                            title_items,
                        );
                        let id_label = styled_text(
                            b,
                            SharedString::from_owned(id_text),
                            10.0,
                            TEXT_MUTED,
                        );
                        let text_col = b.div_box(
                            Some(true),
                            Some(&text_col_st),
                            None,
                            vec![title_row, id_label],
                        );

                        let mut cell_st = Style::row();
                        cell_st.grow = Some(1.0);
                        cell_st.shrink = Some(1.0);
                        cell_st.width = Some(Length::Fraction(0.5));
                        cell_st.min_width = Some(Length::Px(0.0));
                        cell_st.height = Some(Length::Px(54.0));
                        cell_st.align = Some(ALIGN_CENTER);
                        cell_st.gap = Some(8.0);
                        cell_st.padding = Some([6.0, 8.0, 6.0, 8.0]);
                        cell_st.radius = Some(6.0);
                        cell_st.background = Some(BG_INPUT);
                        cell_st.border = Some((1.0, BORDER_SUBTLE));
                        cell_st.pointer = true;
                        tool_cells.push(b.div_box(
                            Some(false),
                            Some(&cell_st),
                            Some((
                                KEY_MCP_TOOL_TOGGLE_BASE + global_idx as u64,
                                "pv_mcp_tl_row",
                            )),
                            vec![cb, text_col],
                        ));
                    }
                    let grid_rows = widgets::equal_grid_2col(b, tool_cells, 6.0);
                    card_children.push(b.div_box(Some(true), Some(&grid_st), None, grid_rows));
                }

                flat_tool_idx += tools.len();

                let mut cat_card_st = Style::column();
                cat_card_st.radius = Some(8.0);
                cat_card_st.background = Some(BG_CARD_ALT);
                cat_card_st.border = Some((1.0, BORDER_SUBTLE));
                cat_cards.push(b.div_box(Some(true), Some(&cat_card_st), None, card_children));
            }

            let api_all_on = total_tools > 0 && enabled_tools == total_tools;
            let api_expanded = MCP_API_GROUP_EXPANDED.load(Ordering::Acquire);
            let mut api_left_st = Style::row();
            api_left_st.grow = Some(1.0);
            api_left_st.gap = Some(8.0);
            api_left_st.align = Some(ALIGN_CENTER);
            api_left_st.pointer = true;
            let api_cat_left = b.div_box(
                Some(false),
                Some(&api_left_st),
                Some((KEY_MCP_API_GROUP_EXPAND, "pv_mcp_api_grp_exp")),
                vec![
                    styled_text_weighted(
                        b,
                        SharedString::from_owned(format!(
                            "{} API Requests (Default)",
                            if api_expanded { "▾" } else { "▸" }
                        )),
                        13.5,
                        TEXT_PRIMARY,
                        Some(WEIGHT_SEMIBOLD),
                    ),
                    build_badge(
                        b,
                        format!("{enabled_tools}/{total_tools}"),
                        if enabled_tools == 0 {
                            BG_PILL
                        } else if api_all_on {
                            BG_ACCENT
                        } else {
                            BG_WARN_BTN
                        },
                    ),
                ],
            );
            let api_cat_cb = build_checkbox(
                b,
                api_all_on,
                enabled_tools > 0 && !api_all_on,
                Some((KEY_MCP_API_GROUP_TOGGLE, "pv_mcp_api_grp_cb")),
            );
            let mut api_hdr_st = Style::row();
            api_hdr_st.width = Some(Length::Fraction(1.0));
            api_hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
            api_hdr_st.align = Some(ALIGN_CENTER);
            api_hdr_st.padding = Some([8.0, 10.0, 8.0, 10.0]);
            let api_hdr = b.div_box(
                Some(false),
                Some(&api_hdr_st),
                None,
                vec![api_cat_left, api_cat_cb],
            );
            let mut api_card_children: Vec<AnySlot> = vec![api_hdr];
            if api_expanded {
                let mut api_wrap_st = Style::column();
                api_wrap_st.gap = Some(6.0);
                api_wrap_st.padding = Some([2.0, 8.0, 8.0, 14.0]);
                api_card_children.push(b.div_box(Some(true), Some(&api_wrap_st), None, cat_cards));
            }
            let mut api_card_st = Style::column();
            api_card_st.radius = Some(8.0);
            api_card_st.background = Some(BG_CARD_ALT);
            api_card_st.border = Some((1.0, BORDER_SUBTLE));
            let api_card = b.div_box(Some(true), Some(&api_card_st), None, api_card_children);

            let mut col_st = Style::column();
            col_st.gap = Some(10.0);
            b.div_box(
                Some(true),
                Some(&col_st),
                None,
                vec![
                    build_mcp_section(
                        b,
                        "Tool Permissions",
                        Some(SharedString::from_owned(format!(
                            "{enabled_tools}/{total_tools} enabled · Sensitive & destructive tools default off",
                        ))),
                        vec![toolbar_row, ui_card, api_card],
                    ),
                ],
            )
        }
        _ => {
            let mut log_rows: Vec<AnySlot> = Vec::new();
            if audit_rows.is_empty() {
                log_rows.push(label_text(b, "No audit entries recorded yet.", 12.0, TEXT_MUTED));
            } else {
                for row in audit_rows.iter().rev() {
                    let ts = row.get("ts").and_then(Value::as_str).unwrap_or("");
                    let short_ts = ts.get(11..19).unwrap_or(ts);
                    let event = row.get("event").and_then(Value::as_str).unwrap_or("event");
                    let mut rest = row.clone();
                    if let Some(obj) = rest.as_object_mut() {
                        obj.remove("ts");
                        obj.remove("event");
                    }
                    log_rows.push(styled_text(
                        b,
                        SharedString::from_owned(format!(
                            "{short_ts}  {event}  {}",
                            compact_json(&rest, 110)
                        )),
                        11.0,
                        TEXT_PRIMARY,
                    ));
                }
            }
            let mut log_box_st = Style::column();
            log_box_st.gap = Some(4.0);
            log_box_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
            log_box_st.radius = Some(6.0);
            log_box_st.background = Some(BG_INPUT);
            log_box_st.border = Some((1.0, BORDER_SUBTLE));
            let log_box = b.div_box(Some(true), Some(&log_box_st), None, log_rows);
            let audit_card = build_mcp_section(
                b,
                "Audit Log (Redacted, Newest First)",
                None,
                vec![
                    log_box,
                    build_styled_button(
                        b,
                        "Clear Audit Log",
                        KEY_MCP_CLEAR_AUDIT,
                        "pv_mcp_clr_aud",
                        BG_CARD_ALT,
                    ),
                ],
            );

            let mut risk_row_st = Style::row();
            risk_row_st.wrap = true;
            risk_row_st.gap = Some(6.0);
            let muted_pill = |label: String| -> AnySlot {
                let mut st = Style::row();
                st.align = Some(ALIGN_CENTER);
                st.padding = Some([4.0, 10.0, 4.0, 10.0]);
                st.radius = Some(6.0);
                st.background = Some(BG_INPUT);
                st.border = Some((1.0, BORDER_SUBTLE));
                let txt = styled_text(b, SharedString::from_owned(label), 12.0, TEXT_PRIMARY);
                b.div_box(Some(false), Some(&st), None, vec![txt])
            };
            let risk_pills = b.div_box(
                Some(false),
                Some(&risk_row_st),
                None,
                vec![
                    muted_pill(format!("Read {}", by_risk["read"].as_u64().unwrap_or(0))),
                    muted_pill(format!("Write {}", by_risk["write"].as_u64().unwrap_or(0))),
                    muted_pill(format!("Admin {}", by_risk["admin"].as_u64().unwrap_or(0))),
                    muted_pill(format!(
                        "Destructive {}",
                        by_risk["destructive"].as_u64().unwrap_or(0)
                    )),
                    muted_pill(format!(
                        "Sensitive {}",
                        by_risk["sensitive"].as_u64().unwrap_or(0)
                    )),
                ],
            );
            let categories: Vec<String> = reg["by_category"]
                .as_object()
                .map(|m| {
                    m.iter()
                        .take(10)
                        .map(|(k, v)| format!("{k}: {}", v.as_u64().unwrap_or(0)))
                        .collect()
                })
                .unwrap_or_default();
            let catalog_card = build_mcp_section(
                b,
                "Catalog & Registry Breakdown",
                None,
                vec![
                    risk_pills,
                    styled_text(
                        b,
                        SharedString::from_owned(format!(
                            "Registry ({} total): {} implemented · {} documented · {} unsupported",
                            reg["total"].as_u64().unwrap_or(0),
                            reg_status["implemented"].as_u64().unwrap_or(0),
                            reg_status["documented"].as_u64().unwrap_or(0),
                            reg_status["unsupported"].as_u64().unwrap_or(0),
                        )),
                        12.0,
                        TEXT_PRIMARY,
                    ),
                    styled_text(
                        b,
                        SharedString::from_owned(format!(
                            "Top categories: {}",
                            if categories.is_empty() { "none".to_string() } else { categories.join(" · ") }
                        )),
                        11.0,
                        TEXT_MUTED,
                    ),
                ],
            );

            let mut col_st = Style::column();
            col_st.gap = Some(10.0);
            b.div_box(Some(true), Some(&col_st), None, vec![audit_card, catalog_card])
        }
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
