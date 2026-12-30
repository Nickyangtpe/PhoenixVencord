//! Vencord home / main embedded GPUI settings tab.

use std::sync::atomic::Ordering;

use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::style::{Length, Style, ALIGN_CENTER, JUSTIFY_SPACE_BETWEEN};
use crate::host_state;
use pv_core::SettingValue;

use super::{
    build_divider, build_icon_button, build_styled_button, label_text, label_text_semibold,
    styled_text, bg_accent, bg_card_alt, bg_input, bg_modal, bg_pill, bg_special, border_special,
    border_subtle, LANG_DROPDOWN_OPEN, text_muted, text_on_special, text_primary,
};

pub(super) unsafe fn build_vencord_tab(b: &Builders) -> AnySlot {
    let (disable_analytics, allow_badge_tracking, css_on) = host_state()
        .lock()
        .map(|h| {
            let da = h
                .config
                .plugins
                .get("noTrack")
                .and_then(|p| p.settings.get("disableAnalytics"))
                .and_then(|v| match v {
                    SettingValue::Bool(b) => Some(*b),
                    _ => None,
                })
                .unwrap_or(true);
            let bt = h
                .config
                .plugins
                .get("noTrack")
                .and_then(|p| p.settings.get("allowBadgeTracking"))
                .and_then(|v| match v {
                    SettingValue::Bool(b) => Some(*b),
                    _ => None,
                })
                .unwrap_or(true);
            let css = h.config.theme.css.is_some();
            (da, bt, css)
        })
        .unwrap_or((true, true, false));

    // SpecialCard matching upstream Vencord's lavender-pink "Support the Project" banner.
    let support_card = {
        let donate_btn = {
            let mut st = Style::row();
            st.align = Some(ALIGN_CENTER);
            st.padding = Some([6.0, 14.0, 6.0, 14.0]);
            st.radius = Some(6.0);
            let btn_bg = text_primary();
            st.background = Some(btn_bg);
            st.pointer = true;
            let txt = label_text(
                b,
                crate::embedded::i18n::tr_donate_info(),
                12.0,
                crate::embedded::widgets::tokens::text_on_bg(btn_bg),
            );
            b.div_box(Some(false), Some(&st), Some((KEY_DONATE_INFO, "pv_btn_donate")), vec![txt])
        };
        let mut btn_row = Style::row();
        btn_row.gap = Some(8.0);
        let btn_wrap = b.div_box(Some(false), Some(&btn_row), None, vec![donate_btn]);

        let mut card_st = Style::column();
        card_st.gap = Some(8.0);
        card_st.padding = Some([18.0, 20.0, 18.0, 20.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(bg_special());
        card_st.border = Some((1.0, border_special()));
        b.div_box(
            Some(true),
            Some(&card_st),
            None,
            vec![
                label_text_semibold(b, crate::embedded::i18n::tr_support_project(), 15.5, text_on_special()),
                label_text(
                    b,
                    crate::embedded::i18n::tr_support_project_desc(),
                    13.0,
                    text_on_special(),
                ),
                btn_wrap,
            ],
        )
    };

    // Quick Actions section: heading outside card, dark container with 5 action buttons.
    let quick_actions_section = {
        let mut grid_st = Style::row();
        grid_st.wrap = true;
        grid_st.gap = Some(8.0);
        let grid = b.div_box(
            Some(false),
            Some(&grid_st),
            None,
            vec![
                build_styled_button(b, crate::embedded::i18n::tr_notif_log(), KEY_QUICK_LOG, "pv_qa_log", bg_pill()),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_edit_quickcss(),
                    KEY_EDIT_QUICKCSS,
                    "pv_qa_quickcss",
                    bg_pill(),
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_open_settings_folder(),
                    KEY_OPEN_SETTINGS_DIR,
                    "pv_qa_folder",
                    bg_pill(),
                ),
                build_icon_button(
                    b,
                    "platforms/img_account_sync_github_white.svg",
                    crate::embedded::i18n::tr_view_source_code(),
                    KEY_OPEN_SOURCE,
                    "pv_qa_source",
                    bg_pill(),
                ),
                build_icon_button(
                    b,
                    "icons/Trash.svg",
                    crate::embedded::i18n::tr_clear_unused_cache(),
                    KEY_CLEAR_UNUSED_CACHE,
                    "pv_qa_clear_cache",
                    bg_pill(),
                ),
            ],
        );

        let mut bar_st = Style::column();
        bar_st.padding = Some([12.0, 14.0, 12.0, 14.0]);
        bar_st.radius = Some(8.0);
        bar_st.background = Some(bg_card_alt());
        bar_st.border = Some((1.0, border_subtle()));
        let bar = b.div_box(Some(true), Some(&bar_st), None, vec![grid]);

        let mut sec_st = Style::column();
        sec_st.gap = Some(8.0);
        b.div_box(
            Some(true),
            Some(&sec_st),
            None,
            vec![label_text_semibold(b, crate::embedded::i18n::tr_quick_actions(), 14.5, text_primary()), bar],
        )
    };

    let build_footer = styled_text(
        b,
        SharedString::of(concat!("PhoenixVencord · ", env!("PV_BUILD_LABEL"))),
        11.0,
        text_muted(),
    );

    // Settings switches section (flat directly on surface, matching upstream Vencord).
    let settings_section = {
        let sw_css = b.switch_row(
            "pv_enable_css",
            crate::embedded::i18n::tr_enable_custom_css(),
            Some(crate::embedded::i18n::tr_enable_custom_css_desc()),
            css_on,
            KEY_ENABLE_CSS,
        );
        let sw_analytics = b.switch_row(
            "pv_notrack_analytics",
            crate::embedded::i18n::tr_block_analytics(),
            Some(crate::embedded::i18n::tr_block_analytics_desc()),
            disable_analytics,
            KEY_QUICK_ANALYTICS,
        );
        let sw_badge = b.switch_row(
            "pv_notrack_badge",
            crate::embedded::i18n::tr_allow_badge_tracking(),
            Some(crate::embedded::i18n::tr_allow_badge_tracking_desc()),
            allow_badge_tracking,
            KEY_QUICK_BADGE_TRACK,
        );

        let mut row_st = Style::row();
        row_st.align = Some(ALIGN_CENTER);
        row_st.gap = Some(12.0);
        row_st.padding = Some([12.0, 14.0, 12.0, 14.0]);
        row_st.radius = Some(8.0);
        row_st.background = Some(bg_card_alt());
        row_st.border = Some((1.0, border_subtle()));
        let mut left_col = Style::column();
        left_col.gap = Some(2.0);
        left_col.grow = Some(1.0);
        let left_info = b.div_box(
            Some(true),
            Some(&left_col),
            None,
            vec![
                label_text_semibold(b, crate::embedded::i18n::tr_language_title(), 13.5, text_primary()),
                label_text(b, crate::embedded::i18n::tr_language_desc(), 12.0, text_muted()),
            ],
        );
        let lang_dropdown_open = LANG_DROPDOWN_OPEN.load(Ordering::Acquire);
        let manual_lang_code = host_state()
            .lock()
            .ok()
            .and_then(|h| h.config.language.clone())
            .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("auto"));
        let lang_btn_label = if let Some(ref code) = manual_lang_code {
            pv_core::Lang::from_locale_str(code)
                .map(|l| l.native_name().to_string())
                .unwrap_or_else(|| code.clone())
        } else {
            format!(
                "{} ({})",
                crate::embedded::i18n::tr_auto_label(),
                pv_core::current_lang().native_name()
            )
        };
        let mut select_st = Style::row();
        select_st.align = Some(ALIGN_CENTER);
        select_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        select_st.gap = Some(8.0);
        select_st.height = Some(Length::Px(36.0));
        select_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
        select_st.radius = Some(8.0);
        select_st.background = Some(bg_input());
        select_st.border = Some((1.0, if lang_dropdown_open { bg_accent() } else { border_subtle() }));
        select_st.min_width = Some(Length::Px(190.0));
        select_st.pointer = true;
        let mut select_children = vec![styled_text(
            b,
            SharedString::from_owned(lang_btn_label),
            13.0,
            text_primary(),
        )];
        if let Some(ic) = b.icon(
            if lang_dropdown_open {
                "icons/ChevronSmallUp.svg"
            } else {
                "icons/ChevronSmallDown.svg"
            },
            16.0,
            text_muted(),
        ) {
            select_children.push(ic);
        }
        let lang_select = b.div_box(
            Some(false),
            Some(&select_st),
            Some((KEY_LANG_DROPDOWN_TOGGLE, "pv_lang_select")),
            select_children,
        );
        let lang_row = b.div_box(Some(false), Some(&row_st), None, vec![left_info, lang_select]);

        let mut sec_children = vec![
            label_text_semibold(b, crate::embedded::i18n::tr_settings_heading(), 14.5, text_primary()),
            lang_row,
        ];
        if lang_dropdown_open {
            let mut menu_items = Vec::new();
            let auto_active = manual_lang_code.is_none();
            let auto_label = format!(
                "{} ({})",
                crate::embedded::i18n::tr_auto_label(),
                pv_core::current_lang().native_name()
            );
            let build_lang_opt = |b: &Builders, label: SharedString, active: bool, key: u64, elem_id: &'static str| {
                let mut item_st = Style::row();
                item_st.align = Some(ALIGN_CENTER);
                item_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
                item_st.height = Some(Length::Px(32.0));
                item_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
                item_st.radius = Some(6.0);
                item_st.width = Some(Length::Fraction(1.0));
                item_st.pointer = true;
                if active {
                    item_st.background = Some(bg_pill());
                }
                let mut row_items = vec![styled_text(b, label, 12.5, text_primary())];
                if active {
                    if let Some(ic) = b.icon("icons/CheckmarkSmallBold.svg", 15.0, bg_accent()) {
                        row_items.push(ic);
                    }
                }
                b.div_box(Some(false), Some(&item_st), Some((key, elem_id)), row_items)
            };
            menu_items.push(build_lang_opt(
                b,
                SharedString::from_owned(auto_label),
                auto_active,
                KEY_LANG_OPTION_AUTO,
                "pv_lang_opt_auto",
            ));
            for (idx, &opt) in pv_core::Lang::ALL.iter().enumerate() {
                let active = manual_lang_code
                    .as_deref()
                    .and_then(pv_core::Lang::from_locale_str)
                    == Some(opt);
                let elem_id = match opt {
                    pv_core::Lang::En => "pv_lang_opt_en",
                    pv_core::Lang::ZhTw => "pv_lang_opt_zhtw",
                    pv_core::Lang::ZhCn => "pv_lang_opt_zhcn",
                    pv_core::Lang::Ja => "pv_lang_opt_ja",
                    pv_core::Lang::Ko => "pv_lang_opt_ko",
                    pv_core::Lang::De => "pv_lang_opt_de",
                    pv_core::Lang::Fr => "pv_lang_opt_fr",
                    pv_core::Lang::Es => "pv_lang_opt_es",
                    pv_core::Lang::PtBr => "pv_lang_opt_ptbr",
                    pv_core::Lang::Ru => "pv_lang_opt_ru",
                };
                menu_items.push(build_lang_opt(
                    b,
                    SharedString::of(opt.native_name()),
                    active,
                    KEY_LANG_OPTION_BASE + idx as u64,
                    elem_id,
                ));
            }
            let mut menu_st = Style::column();
            menu_st.padding = Some([4.0, 4.0, 4.0, 4.0]);
            menu_st.gap = Some(2.0);
            menu_st.radius = Some(8.0);
            menu_st.background = Some(bg_modal());
            menu_st.border = Some((1.0, border_subtle()));
            menu_st.width = Some(Length::Fraction(1.0));
            sec_children.push(b.div_box(Some(true), Some(&menu_st), None, menu_items));
        }
        sec_children.extend([sw_css, sw_analytics, sw_badge]);

        let mut sec_st = Style::column();
        sec_st.gap = Some(10.0);
        b.div_box(Some(true), Some(&sec_st), None, sec_children)
    };

    // Notifications section at bottom (matching upstream Vencord).
    let notifications_section = {
        let mut btn_row = Style::row();
        btn_row.gap = Some(10.0);
        let btns = b.div_box(
            Some(false),
            Some(&btn_row),
            None,
            vec![
                build_icon_button(
                    b,
                    "icons/Bell.svg",
                    crate::embedded::i18n::tr_notif_settings(),
                    KEY_NOTIF_SETTINGS,
                    "pv_notif_settings",
                    bg_accent(),
                ),
                build_icon_button(
                    b,
                    "icons/ClipboardList.svg",
                    crate::embedded::i18n::tr_notif_log(),
                    KEY_QUICK_LOG,
                    "pv_notif_log",
                    bg_pill(),
                ),
            ],
        );

        let mut sec_st = Style::column();
        sec_st.gap = Some(6.0);
        b.div_box(
            Some(true),
            Some(&sec_st),
            None,
            vec![
                label_text(b, crate::embedded::i18n::tr_notifications(), 14.0, text_primary()),
                label_text(
                    b,
                    crate::embedded::i18n::tr_notif_section_desc(),
                    12.0,
                    text_muted(),
                ),
                btns,
            ],
        )
    };

    let mut col_st = Style::column();
    col_st.gap = Some(18.0);
    b.div_box(
        Some(true),
        Some(&col_st),
        None,
        vec![
            support_card,
            quick_actions_section,
            build_divider(b),
            settings_section,
            build_divider(b),
            notifications_section,
            build_footer,
        ],
    )
}

