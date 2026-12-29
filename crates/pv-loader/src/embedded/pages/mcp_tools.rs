//! MCP Tools sub-tab builder.

use super::{
    build_badge, build_checkbox, build_styled_button, styled_text, styled_text_weighted,
    bg_accent, bg_card, bg_card_alt, bg_danger, bg_input, bg_pill, bg_success, bg_warn_btn,
    border_subtle, border_warn, MCP_API_GROUP_EXPANDED, MCP_EXPANDED_CATS,
    MCP_UI_EXPANDED_SUBCATS, MCP_UI_GROUP_EXPANDED, text_muted, text_primary,
};
use super::mcp::{build_mcp_github_button, build_mcp_section};
use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::mcp::{self, McpConfig};
use crate::embedded::style::{Length, Style, ALIGN_CENTER, JUSTIFY_SPACE_BETWEEN, WEIGHT_SEMIBOLD};
use crate::embedded::widgets;
use std::sync::atomic::Ordering;

pub(super) unsafe fn build_tools_tab(
    b: &Builders,
    cfg: &McpConfig,
    enabled_tools: usize,
    total_tools: usize,
) -> AnySlot {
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
                        crate::embedded::i18n::tr_enable_all(),
                        KEY_MCP_TOOLS_ENABLE_ALL,
                        "pv_mcp_tl_en_all",
                        bg_success(),
                    ),
                    build_styled_button(
                        b,
                        crate::embedded::i18n::tr_disable_all(),
                        KEY_MCP_TOOLS_DISABLE_ALL,
                        "pv_mcp_tl_dis_all",
                        bg_danger(),
                    ),
                    build_styled_button(
                        b,
                        crate::embedded::i18n::tr_reset_to_defaults(),
                        KEY_MCP_TOOLS_RESET_DEFAULTS,
                        "pv_mcp_tl_reset",
                        bg_warn_btn(),
                    ),
                    build_styled_button(
                        b,
                        crate::embedded::i18n::tr_expand_all(),
                        KEY_MCP_TOOLS_EXPAND_ALL,
                        "pv_mcp_tl_exp_all",
                        bg_card_alt(),
                    ),
                    build_styled_button(
                        b,
                        crate::embedded::i18n::tr_collapse_all(),
                        KEY_MCP_TOOLS_COLLAPSE_ALL,
                        "pv_mcp_tl_col_all",
                        bg_card_alt(),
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
                        SharedString::from_owned(crate::embedded::i18n::tr_mcp_ui_group_header(
                            if ui_expanded { "▾" } else { "▸" },
                        )),
                        13.5,
                        text_primary(),
                        Some(WEIGHT_SEMIBOLD),
                    ),
                    build_badge(
                        b,
                        format!("{ui_enabled}/{ui_total}"),
                        if ui_enabled == 0 {
                            bg_pill()
                        } else if ui_all_on {
                            bg_accent()
                        } else {
                            bg_warn_btn()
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
                                    "{} {}",
                                    if sub_exp { "▾" } else { "▸" },
                                    crate::embedded::i18n::tr_mcp_ui_subcat(sub_name)
                                )),
                                12.5,
                                text_primary(),
                                Some(WEIGHT_SEMIBOLD),
                            ),
                            build_badge(
                                b,
                                format!("{sub_enabled}/{sub_total}"),
                                if sub_enabled == 0 {
                                    bg_pill()
                                } else if sub_all_on {
                                    bg_accent()
                                } else {
                                    bg_warn_btn()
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
                                SharedString::from_owned(crate::embedded::i18n::tr_mcp_tool_title(
                                    &tool.name,
                                    &tool.display_title(),
                                )),
                                12.0,
                                if is_on { text_primary() } else { text_muted() },
                                Some(500.0),
                            )];
                            if tool.risk != "read" {
                                title_items.push(build_badge(
                                    b,
                                    crate::embedded::i18n::tr_mcp_risk_badge(&tool.risk).to_string(),
                                    bg_pill(),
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
                                SharedString::from_owned(tool.name.clone()),
                                10.0,
                                text_muted(),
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
                            cell_st.background = Some(bg_input());
                            cell_st.border = Some((1.0, border_subtle()));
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
                    sub_card_st.background = Some(bg_card());
                    sub_card_st.border = Some((1.0, border_subtle()));
                    sub_cards.push(b.div_box(Some(true), Some(&sub_card_st), None, sub_children));
                }
                ui_card_children.push(b.div_box(Some(true), Some(&sub_wrap_st), None, sub_cards));
            }
            let mut ui_card_st = Style::column();
            ui_card_st.radius = Some(8.0);
            ui_card_st.background = Some(bg_card_alt());
            ui_card_st.border = Some((1.0, border_warn()));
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
                    crate::embedded::i18n::tr_mcp_category(cat_name),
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
                            text_primary(),
                            Some(WEIGHT_SEMIBOLD),
                        ),
                        build_badge(
                            b,
                            format!("{cat_enabled}/{cat_total}"),
                            if cat_enabled == 0 {
                                bg_pill()
                            } else if all_on {
                                bg_accent()
                            } else {
                                bg_warn_btn()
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
                        let title_text = crate::embedded::i18n::tr_mcp_tool_title(
                            &tool.name,
                            &tool.display_title(),
                        );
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
                            if is_on { text_primary() } else { text_muted() },
                            Some(500.0),
                        )];
                        if mcp::ui_backend::is_supported_ui_tool(&tool.name) || tool.local {
                            title_items.push(build_badge(b, "UI".to_string(), bg_accent()));
                        }
                        if tool.risk != "read" {
                            title_items.push(build_badge(
                                b,
                                crate::embedded::i18n::tr_mcp_risk_badge(&tool.risk).to_string(),
                                bg_pill(),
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
                            text_muted(),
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
                        cell_st.background = Some(bg_input());
                        cell_st.border = Some((1.0, border_subtle()));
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
                cat_card_st.background = Some(bg_card_alt());
                cat_card_st.border = Some((1.0, border_subtle()));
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
                        SharedString::from_owned(crate::embedded::i18n::tr_mcp_api_group_header(
                            if api_expanded { "▾" } else { "▸" },
                        )),
                        13.5,
                        text_primary(),
                        Some(WEIGHT_SEMIBOLD),
                    ),
                    build_badge(
                        b,
                        format!("{enabled_tools}/{total_tools}"),
                        if enabled_tools == 0 {
                            bg_pill()
                        } else if api_all_on {
                            bg_accent()
                        } else {
                            bg_warn_btn()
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
            let mut api_right_st = Style::row();
            api_right_st.gap = Some(8.0);
            api_right_st.align = Some(ALIGN_CENTER);
            let api_src_btn = build_mcp_github_button(
                b,
                "GitHub",
                KEY_MCP_API_SRC,
                "pv_mcp_api_tl_src",
            );
            let api_right = b.div_box(
                Some(false),
                Some(&api_right_st),
                None,
                vec![api_src_btn, api_cat_cb],
            );
            let api_hdr = b.div_box(
                Some(false),
                Some(&api_hdr_st),
                None,
                vec![api_cat_left, api_right],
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
            api_card_st.background = Some(bg_card_alt());
            api_card_st.border = Some((1.0, border_subtle()));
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
                        crate::embedded::i18n::tr_mcp_tool_perms_title(),
                        Some(SharedString::from_owned(
                            crate::embedded::i18n::tr_mcp_tool_perms_desc(enabled_tools, total_tools),
                        )),
                        vec![toolbar_row, ui_card, api_card],
                    ),
                ],
            )
}
