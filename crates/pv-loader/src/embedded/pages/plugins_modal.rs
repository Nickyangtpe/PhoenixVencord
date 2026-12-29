//! Plugin settings modal overlay (translation of upstream PluginModal.tsx + PluginModal.css).

use super::*;
use super::plugins::{
    build_round_icon_button, build_verified_badge, is_verified_plugin, plugin_modal_anim_step,
    plugin_upstream_meta,
};
use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::style::{Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_SPACE_BETWEEN};
use crate::host_state;
use pv_core::SettingValue;

/// Direct translation of upstream PluginModal.tsx + PluginModal.css.
/// Floats above the Plugins tab when a user clicks the cogwheel / info icon.
pub(super) unsafe fn build_plugin_modal_layer(b: &Builders) -> Option<AnySlot> {
    let sel_opt = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
    let (active_idx, modal_prog) = plugin_modal_anim_step(sel_opt);
    let sel_idx = active_idx?;
    if modal_prog <= 0.001 {
        return None;
    }
    let plugins = plugin_chain().plugins();
    let plugin = plugins.get(sel_idx)?;
    let meta = plugin.meta();
    let config_snap = host_state()
        .lock()
        .map(|h| h.config.clone())
        .unwrap_or_default();
    let is_fav = is_plugin_favorite(&config_snap, meta.id);
    let is_enabled = config_snap.is_enabled(meta.id, meta.required);
    let focused_str_idx = current_focused_plugin_str_idx();
    let (authors, tags, _folder) = plugin_upstream_meta(meta.id);

    // 1. Header: title + enabled switch (left) + [Favorite ★] [Website 🌐] [GitHub 🐙] [Close ×] (right).
    let mut title_wrap_st = Style::row();
    title_wrap_st.align = Some(ALIGN_CENTER);
    title_wrap_st.gap = Some(12.0);
    title_wrap_st.grow = Some(1.0);
    title_wrap_st.shrink = Some(1.0);
    title_wrap_st.min_width = Some(Length::Px(0.0));
    let p_name = pv_plugins::i18n::plugin_name(meta.id, meta.name);
    let p_desc = pv_plugins::i18n::plugin_desc(meta.id, meta.description);
    let title_text = label_text_bold(b, p_name, 20.0, text_primary());
    let title_switch = b.switch_only(p_name, is_enabled, KEY_PLUGIN_MODAL_TOGGLE);
    let title = b.div_box(
        Some(false),
        Some(&title_wrap_st),
        None,
        vec![title_text, title_switch],
    );

    let fav_btn = build_round_icon_button(
        b,
        if is_fav {
            "icons/Star.svg"
        } else {
            "icons/StarOutline.svg"
        },
        18.0,
        if is_fav { text_favorite() } else { text_muted() },
        KEY_PLUGIN_MODAL_FAVORITE,
        "pv_plugin_modal_fav",
        if is_fav { bg_warn_btn() } else { bg_pill() },
        Some(if is_fav { text_favorite() } else { border_subtle() }),
    );
    let site_btn = build_round_icon_button(
        b,
        "icons/GlobeEarth.svg",
        18.0,
        text_primary(),
        KEY_PLUGIN_MODAL_WEBSITE,
        "pv_plugin_modal_site",
        bg_pill(),
        Some(border_subtle()),
    );
    let gh_btn = build_round_icon_button(
        b,
        "platforms/img_account_sync_github_white.svg",
        18.0,
        text_primary(),
        KEY_PLUGIN_MODAL_SOURCE,
        "pv_plugin_modal_src",
        bg_pill(),
        Some(border_subtle()),
    );
    let close_btn = build_round_icon_button(
        b,
        "icons/XSmallBold.svg",
        16.0,
        text_primary(),
        KEY_PLUGIN_MODAL_CLOSE,
        "pv_plugin_modal_close",
        bg_pill(),
        Some(border_subtle()),
    );

    let mut actions_st = Style::row();
    actions_st.align = Some(ALIGN_CENTER);
    actions_st.gap = Some(8.0);
    actions_st.shrink = Some(0.0);
    let actions = b.div_box(
        Some(false),
        Some(&actions_st),
        None,
        vec![fav_btn, site_btn, gh_btn, close_btn],
    );

    let mut hdr_st = Style::row();
    hdr_st.align = Some(ALIGN_CENTER);
    hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    hdr_st.gap = Some(12.0);
    hdr_st.width = Some(Length::Fraction(1.0));
    let header = b.div_box(Some(false), Some(&hdr_st), None, vec![title, actions]);

    // 2. Subtitle: description + .vc-plugin-modal-tags pills.
    let mut tag_items = Vec::new();
    if is_verified_plugin(meta.id) {
        tag_items.push(build_verified_badge(b));
    }
    if meta.required {
        let mut req_tag_st = Style::row();
        req_tag_st.align = Some(ALIGN_CENTER);
        req_tag_st.padding = Some([3.0, 10.0, 3.0, 10.0]);
        req_tag_st.radius = Some(9999.0);
        req_tag_st.background = Some(bg_accent());
        tag_items.push(b.div_box(
            Some(false),
            Some(&req_tag_st),
            None,
            vec![label_text_bold(b, crate::embedded::i18n::tr_required_badge(), 11.5, text_primary())],
        ));
    }
    for &tag in tags {
        let mut tag_st = Style::row();
        tag_st.align = Some(ALIGN_CENTER);
        tag_st.padding = Some([3.0, 10.0, 3.0, 10.0]);
        tag_st.radius = Some(9999.0);
        tag_st.background = Some(bg_pill());
        tag_st.border = Some((1.0, border_subtle()));
        tag_items.push(b.div_box(
            Some(false),
            Some(&tag_st),
            None,
            vec![label_text(b, crate::embedded::i18n::tr_plugin_tag(tag), 11.5, text_primary())],
        ));
    }

    let mut sub_st = Style::column();
    sub_st.gap = Some(8.0);
    sub_st.width = Some(Length::Fraction(1.0));
    let mut sub_children = vec![label_text(b, p_desc, 14.0, text_muted())];
    if !tag_items.is_empty() {
        let mut tags_row_st = Style::row();
        tags_row_st.wrap = true;
        tags_row_st.gap = Some(6.0);
        sub_children.push(b.div_box(Some(false), Some(&tags_row_st), None, tag_items));
    }
    let subtitle = b.div_box(Some(true), Some(&sub_st), None, sub_children);

    // 3. Authors section & Scrollable Settings section (.vc-plugins-settings { gap: 1.25em (20px) }).
    let mut author_pills = Vec::new();
    for &author_name in authors {
        let mut pill_st = Style::row();
        pill_st.align = Some(ALIGN_CENTER);
        pill_st.gap = Some(5.0);
        pill_st.padding = Some([3.0, 10.0, 3.0, 7.0]);
        pill_st.radius = Some(9999.0);
        pill_st.background = Some(bg_pill());
        pill_st.border = Some((1.0, border_subtle()));
        let mut pill_children = Vec::new();
        if let Some(user_ic) = b.icon("icons/UserCircle.svg", 14.0, text_muted()) {
            pill_children.push(user_ic);
        }
        pill_children.push(styled_text(b, SharedString::of(author_name), 12.0, text_primary()));
        author_pills.push(b.div_box(Some(false), Some(&pill_st), None, pill_children));
    }
    if author_pills.is_empty() {
        let mut pill_st = Style::row();
        pill_st.align = Some(ALIGN_CENTER);
        pill_st.gap = Some(5.0);
        pill_st.padding = Some([3.0, 10.0, 3.0, 7.0]);
        pill_st.radius = Some(9999.0);
        pill_st.background = Some(bg_pill());
        pill_st.border = Some((1.0, border_subtle()));
        let mut pill_children = Vec::new();
        if let Some(user_ic) = b.icon("icons/UserCircle.svg", 14.0, text_muted()) {
            pill_children.push(user_ic);
        }
        pill_children.push(styled_text(
            b,
            SharedString::of(crate::embedded::i18n::tr_vencord_team()),
            12.0,
            text_primary(),
        ));
        author_pills.push(b.div_box(Some(false), Some(&pill_st), None, pill_children));
    }
    let mut authors_row_st = Style::row();
    authors_row_st.wrap = true;
    authors_row_st.gap = Some(6.0);
    let authors_row = b.div_box(Some(false), Some(&authors_row_st), None, author_pills);

    let mut authors_sec_st = Style::column();
    authors_sec_st.gap = Some(6.0);
    authors_sec_st.width = Some(Length::Fraction(1.0));
    let authors_sec = b.div_box(
        Some(true),
        Some(&authors_sec_st),
        None,
        vec![label_text_bold(b, crate::embedded::i18n::tr_authors(), 15.0, text_primary()), authors_row],
    );

    let mut settings_items = vec![
        authors_sec,
        build_divider(b),
        label_text_bold(b, crate::embedded::i18n::tr_settings_heading(), 15.0, text_primary()),
    ];
    if meta.settings.is_empty() {
        settings_items.push(label_text(
            b,
            crate::embedded::i18n::tr_no_plugin_settings(),
            13.5,
            text_muted(),
        ));
    } else {
        for (s_idx, def) in meta.settings.iter().enumerate() {
            let stored = config_snap
                .plugins
                .get(meta.id)
                .and_then(|p| p.settings.get(def.key));
            let s_label = pv_plugins::i18n::setting_label(meta.id, def.key, def.key);
            let s_desc = pv_plugins::i18n::setting_desc(meta.id, def.key, def.description);
            let restart_note = if plugin.setting_restart_needed(def.key) {
                crate::embedded::i18n::tr_plugin_restart_needed_suffix(s_desc)
            } else {
                s_desc.to_string()
            };
            match &def.default {
                SettingValue::Bool(default_b) => {
                    let cur = stored.and_then(|v| v.as_bool()).unwrap_or(*default_b);
                    settings_items.push(b.switch_row(
                        def.key,
                        s_label,
                        Some(s_desc),
                        cur,
                        KEY_SETTING_TOGGLE_BASE + s_idx as u64,
                    ));
                    if plugin.setting_restart_needed(def.key) {
                        settings_items.push(label_text(
                            b,
                            crate::embedded::i18n::tr_restart_needed_for_setting(),
                            11.5,
                            text_favorite(),
                        ));
                    }
                }
                SettingValue::Integer(default_i) => {
                    let cur = stored.and_then(|v| v.as_i64()).unwrap_or(*default_i);
                    let mut left_col = Style::column();
                    left_col.gap = Some(2.0);
                    left_col.grow = Some(1.0);
                    left_col.min_width = Some(Length::Px(0.0));
                    let left = b.div_box(
                        Some(true),
                        Some(&left_col),
                        None,
                        vec![
                            label_text(b, s_label, 13.5, text_primary()),
                            styled_text(
                                b,
                                SharedString::from_owned(restart_note.clone()),
                                12.0,
                                text_muted(),
                            ),
                        ],
                    );
                    let mut ctrl_st = Style::row();
                    ctrl_st.align = Some(ALIGN_CENTER);
                    ctrl_st.gap = Some(8.0);
                    ctrl_st.shrink = Some(0.0);
                    let ctrls = b.div_box(
                        Some(false),
                        Some(&ctrl_st),
                        None,
                        vec![
                            build_icon_only_button(
                                b,
                                "icons/Minus.svg",
                                14.0,
                                text_primary(),
                                KEY_SETTING_INT_DEC_BASE + s_idx as u64,
                                "pv_int_dec",
                                bg_pill(),
                            ),
                            styled_text(
                                b,
                                SharedString::from_owned(cur.to_string()),
                                13.5,
                                text_primary(),
                            ),
                            build_icon_only_button(
                                b,
                                "icons/PlusSmall.svg",
                                14.0,
                                text_primary(),
                                KEY_SETTING_INT_INC_BASE + s_idx as u64,
                                "pv_int_inc",
                                bg_pill(),
                            ),
                        ],
                    );
                    let mut row_st = Style::row();
                    row_st.align = Some(ALIGN_CENTER);
                    row_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
                    row_st.gap = Some(10.0);
                    settings_items.push(b.div_box(
                        Some(false),
                        Some(&row_st),
                        None,
                        vec![left, ctrls],
                    ));
                }
                SettingValue::String(default_s) => {
                    let cur = stored
                        .and_then(|v| v.as_str())
                        .unwrap_or(default_s.as_str());
                    let choices = plugin.setting_choices(def.key);
                    let choice_labels = plugin.setting_choice_labels(def.key);
                    let mut box_st = Style::column();
                    box_st.gap = Some(6.0);
                    let mut inner = vec![
                        label_text(b, s_label, 13.5, text_primary()),
                        styled_text(
                            b,
                            SharedString::from_owned(restart_note.clone()),
                            12.0,
                            text_muted(),
                        ),
                    ];
                    if !choices.is_empty() && s_idx < 32 {
                        let effective = if cur.is_empty() { choices[0] } else { cur };
                        let mut pill_row = Style::row();
                        pill_row.wrap = true;
                        pill_row.gap = Some(6.0);
                        let mut pills = Vec::new();
                        for (c_idx, &choice) in choices.iter().take(16).enumerate() {
                            let active = effective.eq_ignore_ascii_case(choice);
                            let bg = if active { bg_accent() } else { bg_pill() };
                            let raw_label = choice_labels.get(c_idx).copied().unwrap_or(choice);
                            let label = pv_plugins::i18n::setting_choice_label(
                                meta.id, def.key, c_idx, raw_label,
                            );
                            pills.push(build_styled_button(
                                b,
                                label,
                                KEY_SETTING_CHOICE_BASE + (s_idx * 16 + c_idx) as u64,
                                "pv_choice_pill",
                                bg,
                            ));
                        }
                        inner.push(b.div_box(Some(false), Some(&pill_row), None, pills));
                    } else {
                        let is_focused = focused_str_idx == Some(s_idx);
                        let display_val = if cur.is_empty() {
                            if is_focused {
                                "|".to_string()
                            } else {
                                crate::embedded::i18n::tr_click_to_type().to_string()
                            }
                        } else if is_focused {
                            format!("{cur}|")
                        } else {
                            cur.to_string()
                        };
                        let mut val_row = Style::row();
                        val_row.align = Some(ALIGN_CENTER);
                        val_row.justify = Some(JUSTIFY_SPACE_BETWEEN);
                        val_row.gap = Some(8.0);
                        val_row.padding = Some([8.0, 12.0, 8.0, 12.0]);
                        val_row.radius = Some(6.0);
                        val_row.background = Some(bg_input());
                        val_row.border = Some((1.0, if is_focused { bg_accent() } else { border_subtle() }));
                        val_row.pointer = true;
                        let mut row_children = vec![styled_text(
                            b,
                            SharedString::from_owned(display_val),
                            12.5,
                            if cur.is_empty() && !is_focused {
                                text_muted()
                            } else {
                                text_primary()
                            },
                        )];
                        if !cur.is_empty() && s_idx < 64 {
                            let mut clr_st = Style::row();
                            clr_st.align = Some(ALIGN_CENTER);
                            clr_st.justify = Some(JUSTIFY_CENTER);
                            clr_st.padding = Some([2.0, 6.0, 2.0, 6.0]);
                            clr_st.radius = Some(4.0);
                            clr_st.background = Some(bg_pill());
                            clr_st.pointer = true;
                            let clr_children =
                                b.icon("icons/XSmall.svg", 14.0, text_muted()).into_iter().collect();
                            row_children.push(b.div_box(
                                Some(false),
                                Some(&clr_st),
                                Some((KEY_SETTING_STR_CLEAR_BASE + s_idx as u64, "pv_str_clr")),
                                clr_children,
                            ));
                        }
                        let focus_key = if s_idx < 64 {
                            Some((KEY_SETTING_STR_FOCUS_BASE + s_idx as u64, "pv_str_focus"))
                        } else {
                            None
                        };
                        inner.push(b.div_box(
                            Some(false),
                            Some(&val_row),
                            focus_key,
                            row_children,
                        ));
                    }
                    settings_items.push(b.div_box(Some(true), Some(&box_st), None, inner));
                }
            }
        }
    }

    let plugin_actions = plugin.plugin_actions();
    if !plugin_actions.is_empty() {
        settings_items.push(build_divider(b));
        let mut act_row = Style::row();
        act_row.wrap = true;
        act_row.gap = Some(8.0);
        let mut act_btns = Vec::new();
        for (a_idx, act) in plugin_actions.iter().take(32).enumerate() {
            let bg = if act.danger { bg_danger() } else { bg_accent() };
            let act_label = pv_plugins::i18n::action_label(meta.id, act.id, act.label);
            act_btns.push(build_styled_button(
                b,
                act_label,
                KEY_PLUGIN_ACTION_BASE + a_idx as u64,
                "pv_plugin_action",
                bg,
            ));
        }
        settings_items.push(b.div_box(Some(false), Some(&act_row), None, act_btns));
    }

    let mut body_st = Style::column();
    body_st.gap = Some(16.0);
    body_st.width = Some(Length::Fraction(1.0));
    body_st.min_height = Some(Length::Px(0.0));
    body_st.max_height = Some(Length::Px(420.0));
    body_st.shrink = Some(1.0);
    body_st.scroll_y = true;
    body_st.clip = true;
    body_st.padding = Some([4.0, 4.0, 4.0, 0.0]);
    let body = b.div_scroll_box("pv_plugin_modal_scroll", &body_st, settings_items);

    // 4. Modal card (size="lg": 620px wide, rounded 8px) + Reset button + smooth open animation.
    let mut footer_st = Style::row();
    footer_st.align = Some(ALIGN_CENTER);
    footer_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    footer_st.width = Some(Length::Fraction(1.0));
    let footer_left = if meta.settings.is_empty() {
        label_text(b, "", 12.0, text_muted())
    } else {
        build_styled_button(
            b,
            crate::embedded::i18n::tr_reset_to_defaults(),
            KEY_PLUGIN_MODAL_RESET,
            "pv_plugin_modal_reset",
            bg_pill(),
        )
    };
    let footer_close = build_styled_button(
        b,
        crate::embedded::i18n::tr_close(),
        KEY_PLUGIN_MODAL_CLOSE,
        "pv_plugin_modal_done",
        bg_accent(),
    );
    let footer = b.div_box(Some(false), Some(&footer_st), None, vec![footer_left, footer_close]);

    let mut card_st = Style::column();
    let card_children = vec![header, subtitle, build_divider(b), body, build_divider(b), footer];
    card_st.background = Some(bg_modal());
    card_st.border = Some((1.0, border_subtle()));
    card_st.radius = Some(8.0);
    card_st.padding = Some([24.0, 24.0, 24.0, 24.0]);
    card_st.gap = Some(16.0);
    card_st.width = Some(Length::Px(620.0));
    card_st.max_height = Some(Length::Px(660.0));
    if modal_prog < 0.999 {
        card_st.opacity = Some(modal_prog);
        card_st.margin = Some([(1.0 - modal_prog) * 14.0, 0.0, 0.0, 0.0]);
    }
    let card = b.div_box_occlude(
        Some(true),
        Some(&card_st),
        Some((KEY_MODAL_ABSORB, "pv_plugin_modal_card")),
        card_children,
    );

    // 5. Full-screen floating overlay: backdrop is a sibling behind `card` so
    //    clicks inside `card` never bubble to the backdrop close handler.
    let mut backdrop_st = Style::default();
    backdrop_st.inset = Some([Some(0.0); 4]);
    backdrop_st.background = Some(Hsla {
        a: bg_scrim().a * modal_prog,
        ..bg_scrim()
    });
    backdrop_st.width = Some(Length::Fraction(1.0));
    backdrop_st.height = Some(Length::Fraction(1.0));
    backdrop_st.pointer = true;
    let backdrop = b.div_box_occlude(
        None,
        Some(&backdrop_st),
        Some((KEY_PLUGIN_MODAL_CLOSE, "pv_plugin_modal_scrim")),
        Vec::new(),
    );

    let mut overlay_st = Style::column();
    overlay_st.inset = Some([Some(0.0); 4]);
    overlay_st.align = Some(ALIGN_CENTER);
    overlay_st.justify = Some(JUSTIFY_CENTER);
    overlay_st.width = Some(Length::Fraction(1.0));
    overlay_st.height = Some(Length::Fraction(1.0));
    Some(b.div_box_occlude(
        Some(true),
        Some(&overlay_st),
        Some((KEY_MODAL_ABSORB, "pv_plugin_modal_overlay")),
        vec![backdrop, card],
    ))
}
