//! MCP Overview & Safety sub-tab builder.

use super::{
    build_icon_only_button, build_owned_button, build_styled_button, current_mcp_scope_input,
    label_text, styled_text, styled_text_weighted, bg_accent, bg_card_alt, bg_input, bg_pill,
    bg_success, bg_warn_btn, border_subtle, MCP_SCOPE_INPUT_FOCUSED, MCP_SCOPE_TAB, text_muted,
    text_primary,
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
                        crate::embedded::i18n::tr_mcp_mode_ui_label(),
                        crate::embedded::i18n::tr_mcp_experimental(),
                        crate::embedded::i18n::tr_mcp_ui_tools_desc(),
                        cfg.mode == McpMode::UiInteraction,
                        bg_warn_btn(),
                        KEY_MCP_MODE_UI,
                        "pv_mcp_mode_ui",
                    ),
                    build_mcp_mode_card(
                        b,
                        crate::embedded::i18n::tr_mcp_mode_api_label(),
                        crate::embedded::i18n::tr_mcp_recommended(),
                        crate::embedded::i18n::tr_mcp_mode_api_desc(),
                        cfg.mode == McpMode::ApiRequest,
                        bg_accent(),
                        KEY_MCP_MODE_API,
                        "pv_mcp_mode_api",
                    ),
                ],
            );
            let mode_card = build_mcp_section(
                b,
                crate::embedded::i18n::tr_mcp_mode(),
                None,
                vec![mode_cards],
            );

            let sw_ro = b.switch_row(
                "pv_mcp_ro_sw",
                crate::embedded::i18n::tr_mcp_read_only(),
                Some(crate::embedded::i18n::tr_mcp_read_only_desc()),
                cfg.read_only,
                KEY_MCP_TOGGLE_READONLY,
            );
            let sw_ra = b.switch_row(
                "pv_mcp_ra_sw",
                crate::embedded::i18n::tr_mcp_require_approval(),
                Some(crate::embedded::i18n::tr_mcp_approval_desc()),
                cfg.require_approval,
                KEY_MCP_TOGGLE_APPROVAL,
            );
            let sw_au = b.switch_row(
                "pv_mcp_au_sw",
                crate::embedded::i18n::tr_mcp_audit_log(),
                Some(crate::embedded::i18n::tr_mcp_audit_desc()),
                cfg.audit_enabled,
                KEY_MCP_TOGGLE_AUDIT,
            );

            let mut knob_st = Style::row();
            knob_st.gap = Some(8.0);
            knob_st.align = Some(ALIGN_CENTER);
            knob_st.wrap = true;
            knob_st.padding = Some([8.0, 10.0, 8.0, 10.0]);
            knob_st.radius = Some(6.0);
            knob_st.background = Some(bg_card_alt());
            let knobs_row = b.div_box(
                Some(false),
                Some(&knob_st),
                None,
                vec![
                    label_text(b, crate::embedded::i18n::tr_mcp_ttl_label(), 12.0, text_muted()),
                    build_owned_button(
                        b,
                        crate::embedded::i18n::tr_mcp_seconds_delta(-30),
                        KEY_MCP_TTL_DEC,
                        "pv_mcp_ttl_dec",
                        bg_pill(),
                    ),
                    styled_text_weighted(
                        b,
                        SharedString::from_owned(crate::embedded::i18n::tr_mcp_seconds_value(cfg.clamped_ttl())),
                        13.0,
                        text_primary(),
                        Some(WEIGHT_SEMIBOLD),
                    ),
                    build_owned_button(
                        b,
                        crate::embedded::i18n::tr_mcp_seconds_delta(30),
                        KEY_MCP_TTL_INC,
                        "pv_mcp_ttl_inc",
                        bg_pill(),
                    ),
                    label_text(b, crate::embedded::i18n::tr_mcp_loopback_port(), 12.0, text_muted()),
                    build_icon_only_button(
                        b,
                        "icons/Minus.svg",
                        14.0,
                        text_primary(),
                        KEY_MCP_PORT_DEC,
                        "pv_mcp_port_dec",
                        bg_pill(),
                    ),
                    styled_text_weighted(
                        b,
                        SharedString::from_owned(format!("{}", cfg.bind_port)),
                        13.0,
                        text_primary(),
                        Some(WEIGHT_SEMIBOLD),
                    ),
                    build_icon_only_button(
                        b,
                        "icons/PlusSmall.svg",
                        14.0,
                        text_primary(),
                        KEY_MCP_PORT_INC,
                        "pv_mcp_port_inc",
                        bg_pill(),
                    ),
                ],
            );
            let safety_card = build_mcp_section(
                b,
                crate::embedded::i18n::tr_mcp_safety_controls(),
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
                st.background = Some(if active { bg_accent() } else { bg_card_alt() });
                st.border = Some((1.0, if active { bg_accent() } else { border_subtle() }));
                st.pointer = true;
                b.div_box(
                    Some(false),
                    Some(&st),
                    Some((key, eid)),
                    vec![styled_text_weighted(
                        b,
                        SharedString::from_owned(label),
                        11.5,
                        if active { text_primary() } else { text_muted() },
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
                        crate::embedded::i18n::tr_mcp_scope_users_tab(cfg.allowed_users.len()),
                        scope_tab == 0,
                        KEY_MCP_SCOPE_USERS_TAB,
                        "pv_mcp_sc_tab_u",
                    ),
                    scope_tab_btn(
                        crate::embedded::i18n::tr_mcp_scope_channels_tab(cfg.allowed_channels.len()),
                        scope_tab == 1,
                        KEY_MCP_SCOPE_CHANNELS_TAB,
                        "pv_mcp_sc_tab_c",
                    ),
                    scope_tab_btn(
                        crate::embedded::i18n::tr_mcp_scope_guilds_tab(cfg.allowed_guilds.len()),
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
                    crate::embedded::i18n::tr_mcp_scope_user_singular(),
                ),
                1 => (
                    &cfg.allowed_channels,
                    KEY_MCP_SCOPE_REM_CHAN_BASE,
                    "pv_mcp_sc_rc",
                    crate::embedded::i18n::tr_mcp_scope_channel_singular(),
                ),
                _ => (
                    &cfg.allowed_guilds,
                    KEY_MCP_SCOPE_REM_GUILD_BASE,
                    "pv_mcp_sc_rg",
                    crate::embedded::i18n::tr_mcp_scope_guild_singular(),
                ),
            };

            let mut scope_inp_st = Style::row();
            scope_inp_st.grow = Some(1.0);
            scope_inp_st.align = Some(ALIGN_CENTER);
            scope_inp_st.height = Some(Length::Px(32.0));
            scope_inp_st.padding = Some([0.0, 10.0, 0.0, 10.0]);
            scope_inp_st.radius = Some(6.0);
            scope_inp_st.background = Some(bg_input());
            scope_inp_st.border = Some((1.0, if scope_focused { bg_accent() } else { border_subtle() }));
            scope_inp_st.pointer = true;
            let scope_inp_text = if scope_input.is_empty() {
                if scope_focused {
                    styled_text(b, SharedString::of("|"), 12.0, text_primary())
                } else {
                    styled_text(
                        b,
                        SharedString::from_owned(crate::embedded::i18n::tr_mcp_scope_input_hint(active_label)),
                        11.5,
                        text_muted(),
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
                    text_primary(),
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
                    build_styled_button(b, crate::embedded::i18n::tr_add(), KEY_MCP_SCOPE_ADD, "pv_mcp_sc_add", bg_success()),
                    build_styled_button(
                        b,
                        crate::embedded::i18n::tr_clear(),
                        KEY_MCP_SCOPE_CLEAR_LIST,
                        "pv_mcp_sc_clr",
                        bg_card_alt(),
                    ),
                ],
            );

            let mut pills_st = Style::row();
            pills_st.wrap = true;
            pills_st.gap = Some(6.0);
            let scope_list_view = if active_list.is_empty() {
                styled_text(
                    b,
                    SharedString::from_owned(crate::embedded::i18n::tr_mcp_scope_empty_hint(active_label)),
                    11.5,
                    text_muted(),
                )
            } else {
                let mut pills: Vec<AnySlot> = Vec::with_capacity(active_list.len());
                for (i, id) in active_list.iter().take(64).enumerate() {
                    let mut pill_st = Style::row();
                    pill_st.align = Some(ALIGN_CENTER);
                    pill_st.gap = Some(6.0);
                    pill_st.padding = Some([4.0, 8.0, 4.0, 8.0]);
                    pill_st.radius = Some(6.0);
                    pill_st.background = Some(bg_card_alt());
                    pill_st.border = Some((1.0, border_subtle()));
                    let mut x_st = Style::row();
                    x_st.pointer = true;
                    x_st.padding = Some([0.0, 3.0, 0.0, 3.0]);
                    let x_children = b.icon("icons/XSmall.svg", 12.0, text_muted()).into_iter().collect();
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
                        vec![styled_text(b, SharedString::from_owned(id.clone()), 11.5, text_primary()), x_btn],
                    ));
                }
                b.div_box(Some(false), Some(&pills_st), None, pills)
            };

            let scope_card = build_mcp_section(
                b,
                crate::embedded::i18n::tr_mcp_scope_title(),
                Some(SharedString::of(
                    crate::embedded::i18n::tr_mcp_scope_desc(),
                )),
                vec![
                    scope_tabs,
                    scope_add_row,
                    scope_list_view,
                ],
            );

            let mut src_link_st = Style::row();
            src_link_st.align = Some(ALIGN_CENTER);
            src_link_st.gap = Some(4.0);
            src_link_st.pointer = true;
            let mut src_link_children: Vec<AnySlot> = Vec::with_capacity(2);
            if let Some(ic) = b.icon("platforms/img_account_sync_github_white.svg", 12.0, text_muted()) {
                src_link_children.push(ic);
            }
            src_link_children.push(styled_text(
                b,
                SharedString::of("Nickyangtpe/discord-user-mcp"),
                11.0,
                text_muted(),
            ));
            let src_link = b.div_box(
                Some(false),
                Some(&src_link_st),
                Some((KEY_MCP_API_SRC, "pv_mcp_api_src")),
                src_link_children,
            );
            let mut src_footer_st = Style::row();
            src_footer_st.align = Some(ALIGN_CENTER);
            src_footer_st.gap = Some(6.0);
            src_footer_st.padding = Some([2.0, 2.0, 0.0, 2.0]);
            let src_footer = b.div_box(
                Some(false),
                Some(&src_footer_st),
                None,
                vec![
                    label_text(b, crate::embedded::i18n::tr_mcp_api_source_label(), 11.0, text_muted()),
                    src_link,
                ],
            );

            let mut col_st = Style::column();
            col_st.gap = Some(10.0);
            b.div_box(
                Some(true),
                Some(&col_st),
                None,
                vec![mode_card, safety_card, scope_card, src_footer],
            )
}
