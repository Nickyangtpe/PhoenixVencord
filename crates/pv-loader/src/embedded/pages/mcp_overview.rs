//! MCP Overview & Safety sub-tab builder.

use super::{
    build_icon_only_button, build_styled_button, current_mcp_scope_input, label_text,
    styled_text, styled_text_weighted, BG_ACCENT, BG_CARD_ALT, BG_INPUT, BG_PILL, BG_SUCCESS,
    BG_WARN_BTN, BORDER_SUBTLE, MCP_SCOPE_INPUT_FOCUSED, MCP_SCOPE_TAB, TEXT_MUTED, TEXT_PRIMARY,
};
use super::mcp::{build_mcp_mode_card, build_mcp_section};
use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::mcp::{McpConfig, McpMode};
use crate::embedded::style::{Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, WEIGHT_SEMIBOLD};
use std::sync::atomic::Ordering;

pub(super) unsafe fn build_overview_tab(b: &Builders, cfg: &McpConfig) -> AnySlot {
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
