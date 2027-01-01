//! Dedicated embedded GPUI views for Vencord Notification Settings and Notification Log.

use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::style::{
    Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_SPACE_BETWEEN, WEIGHT_MEDIUM,
    WEIGHT_SEMIBOLD,
};
use crate::host_state;
use pv_core::{NotificationEntry, NotificationKind, NotificationsConfig};

use super::{
    build_badge, build_divider, build_icon_button, build_icon_only_button,
    current_notif_log_filter, label_text, label_text_semibold, styled_text,
    styled_text_weighted, NotifLogFilter, bg_accent, bg_card, bg_card_alt, bg_danger,
    bg_pill, bg_success, bg_warn_btn, border_subtle, text_muted, text_primary,
};

pub(super) const TIMEOUT_PRESETS_MS: [u64; 5] = [0, 2500, 5000, 10_000, 20_000];
pub(super) const LIMIT_PRESETS: [usize; 5] = [0, 25, 50, 100, 200];

unsafe fn build_nav_bar(b: &Builders, active_tab: u8) -> AnySlot {
    let tabs = [
        crate::embedded::widgets::SegmentedTab {
            icon_path: "icons/Bell.svg",
            label: crate::embedded::i18n::tr_settings_heading(),
            active: active_tab == 0,
            key: KEY_NOTIF_VIEW_TAB_SETTINGS,
            elem_id: "pv_notif_tab_settings",
        },
        crate::embedded::widgets::SegmentedTab {
            icon_path: "icons/ClipboardList.svg",
            label: crate::embedded::i18n::tr_log_tab(),
            active: active_tab == 1,
            key: KEY_NOTIF_VIEW_TAB_LOG,
            elem_id: "pv_notif_tab_log",
        },
    ];
    crate::embedded::widgets::subview_nav_bar(
        b,
        crate::embedded::i18n::tr_back_to_vencord(),
        KEY_NOTIF_VIEW_BACK,
        "pv_notif_back_vencord",
        if active_tab == 0 {
            crate::embedded::i18n::tr_notif_settings()
        } else {
            crate::embedded::i18n::tr_notif_log()
        },
        &tabs,
        10.0,
    )
}

unsafe fn build_option_row(
    b: &Builders,
    label: &'static str,
    selected: bool,
    disabled: bool,
    key: u64,
    eid: &'static str,
) -> AnySlot {
    crate::embedded::widgets::option_row(b, label, selected, disabled, key, eid)
}

unsafe fn build_preset_pill(
    b: &Builders,
    label: String,
    active: bool,
    disabled: bool,
    key: u64,
    eid: &'static str,
) -> AnySlot {
    crate::embedded::widgets::preset_pill(b, label, active, disabled, key, eid)
}

pub(super) unsafe fn build_notif_settings_view(b: &Builders) -> AnySlot {
    let cfg: NotificationsConfig = host_state()
        .lock()
        .map(|h| h.config.notifications.clone())
        .unwrap_or_default();
    let desktop_only = cfg.style == "always";

    let nav = build_nav_bar(b, 0);

    // 1. Notification Style
    let style_card = {
        let mut opts_st = Style::column();
        opts_st.gap = Some(8.0);
        opts_st.width = Some(Length::Fraction(1.0));
        let opts = b.div_box(
            Some(false),
            Some(&opts_st),
            None,
            vec![
                build_option_row(
                    b,
                    crate::embedded::i18n::tr_notif_opt_not_focused(),
                    cfg.style == "not-focused",
                    false,
                    KEY_NOTIF_STYLE_NOT_FOCUSED,
                    "pv_notif_style_nf",
                ),
                build_option_row(
                    b,
                    crate::embedded::i18n::tr_notif_opt_always(),
                    cfg.style == "always",
                    false,
                    KEY_NOTIF_STYLE_ALWAYS,
                    "pv_notif_style_always",
                ),
                build_option_row(
                    b,
                    crate::embedded::i18n::tr_notif_opt_never(),
                    cfg.style == "never",
                    false,
                    KEY_NOTIF_STYLE_NEVER,
                    "pv_notif_style_never",
                ),
            ],
        );

        let mut card_st = Style::column();
        card_st.gap = Some(10.0);
        card_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(bg_card());
        card_st.border = Some((1.0, border_subtle()));
        b.div_box(
            Some(true),
            Some(&card_st),
            None,
            vec![
                label_text_semibold(b, crate::embedded::i18n::tr_notif_style(), 15.0, text_primary()),
                label_text(
                    b,
                    crate::embedded::i18n::tr_notif_style_desc(),
                    12.5,
                    text_muted(),
                ),
                opts,
            ],
        )
    };

    // 2. Notification Position
    let pos_card = {
        let mut row_st = Style::row();
        row_st.gap = Some(10.0);
        row_st.width = Some(Length::Fraction(1.0));
        let mut br_wrap_st = Style::column();
        br_wrap_st.grow = Some(1.0);
        br_wrap_st.shrink = Some(1.0);
        let br_wrap = b.div_box(
            Some(false),
            Some(&br_wrap_st),
            None,
            vec![build_option_row(
                b,
                crate::embedded::i18n::tr_bottom_right(),
                cfg.position != "top-right",
                desktop_only,
                KEY_NOTIF_POS_BOTTOM_RIGHT,
                "pv_notif_pos_br",
            )],
        );
        let tr_wrap = b.div_box(
            Some(false),
            Some(&br_wrap_st),
            None,
            vec![build_option_row(
                b,
                crate::embedded::i18n::tr_top_right(),
                cfg.position == "top-right",
                desktop_only,
                KEY_NOTIF_POS_TOP_RIGHT,
                "pv_notif_pos_tr",
            )],
        );
        let pos_row = b.div_box(Some(false), Some(&row_st), None, vec![br_wrap, tr_wrap]);

        let desc = crate::embedded::i18n::tr_notif_pos_desc(desktop_only);
        let mut card_st = Style::column();
        card_st.gap = Some(10.0);
        card_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(bg_card());
        card_st.border = Some((1.0, border_subtle()));
        b.div_box(
            Some(true),
            Some(&card_st),
            None,
            vec![
                label_text_semibold(b, crate::embedded::i18n::tr_notif_position(), 15.0, text_primary()),
                label_text(b, desc, 12.5, text_muted()),
                pos_row,
            ],
        )
    };

    // 3. Notification Timeout
    let timeout_card = {
        let timeout_text = if cfg.timeout_ms == 0 {
            crate::embedded::i18n::tr_notif_timeout_never().to_string()
        } else {
            format!("{:.1}s", cfg.timeout_ms as f32 / 1000.0)
        };
        let mut stepper_st = Style::row();
        stepper_st.align = Some(ALIGN_CENTER);
        stepper_st.gap = Some(8.0);
        let stepper = b.div_box(
            Some(false),
            Some(&stepper_st),
            None,
            vec![
                build_icon_only_button(
                    b,
                    "icons/Minus.svg",
                    14.0,
                    text_primary(),
                    KEY_NOTIF_TIMEOUT_DEC,
                    "pv_notif_timeout_dec",
                    bg_pill(),
                ),
                styled_text_weighted(
                    b,
                    SharedString::from_owned(timeout_text),
                    13.5,
                    text_primary(),
                    Some(WEIGHT_SEMIBOLD),
                ),
                build_icon_only_button(
                    b,
                    "icons/PlusSmall.svg",
                    14.0,
                    text_primary(),
                    KEY_NOTIF_TIMEOUT_INC,
                    "pv_notif_timeout_inc",
                    bg_pill(),
                ),
            ],
        );

        let mut presets = Vec::with_capacity(TIMEOUT_PRESETS_MS.len());
        for (i, &ms) in TIMEOUT_PRESETS_MS.iter().enumerate() {
            let lbl = if ms == 0 {
                crate::embedded::i18n::tr_notif_timeout_never().to_string()
            } else if ms % 1000 == 0 {
                format!("{}s", ms / 1000)
            } else {
                format!("{:.1}s", ms as f32 / 1000.0)
            };
            presets.push(build_preset_pill(
                b,
                lbl,
                cfg.timeout_ms == ms,
                desktop_only,
                KEY_NOTIF_TIMEOUT_PRESET_BASE + i as u64,
                "pv_notif_timeout_preset",
            ));
        }
        let mut preset_row_st = Style::row();
        preset_row_st.wrap = true;
        preset_row_st.gap = Some(8.0);
        let preset_row = b.div_box(Some(false), Some(&preset_row_st), None, presets);

        let mut hdr_st = Style::row();
        hdr_st.align = Some(ALIGN_CENTER);
        hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        let hdr = b.div_box(
            Some(false),
            Some(&hdr_st),
            None,
            vec![
                label_text_semibold(b, crate::embedded::i18n::tr_notif_timeout(), 15.0, text_primary()),
                stepper,
            ],
        );

        let mut card_st = Style::column();
        card_st.gap = Some(10.0);
        card_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(bg_card());
        card_st.border = Some((1.0, border_subtle()));
        b.div_box(
            Some(true),
            Some(&card_st),
            None,
            vec![
                hdr,
                label_text(
                    b,
                    crate::embedded::i18n::tr_notif_dismiss_desc(),
                    12.5,
                    text_muted(),
                ),
                preset_row,
            ],
        )
    };

    // 4. Notification Log Limit
    let limit_card = {
        let limit_text = if cfg.log_limit == 0 {
            crate::embedded::i18n::tr_notif_limit_disabled().to_string()
        } else if cfg.log_limit >= 200 {
            crate::embedded::i18n::tr_notif_limit_unlimited().to_string()
        } else {
            crate::embedded::i18n::tr_notif_entries(cfg.log_limit)
        };
        let mut stepper_st = Style::row();
        stepper_st.align = Some(ALIGN_CENTER);
        stepper_st.gap = Some(8.0);
        let stepper = b.div_box(
            Some(false),
            Some(&stepper_st),
            None,
            vec![
                build_icon_only_button(
                    b,
                    "icons/Minus.svg",
                    14.0,
                    text_primary(),
                    KEY_NOTIF_LIMIT_DEC,
                    "pv_notif_limit_dec",
                    bg_pill(),
                ),
                styled_text_weighted(
                    b,
                    SharedString::from_owned(limit_text),
                    13.5,
                    text_primary(),
                    Some(WEIGHT_SEMIBOLD),
                ),
                build_icon_only_button(
                    b,
                    "icons/PlusSmall.svg",
                    14.0,
                    text_primary(),
                    KEY_NOTIF_LIMIT_INC,
                    "pv_notif_limit_inc",
                    bg_pill(),
                ),
            ],
        );

        let mut presets = Vec::with_capacity(LIMIT_PRESETS.len());
        for (i, &lim) in LIMIT_PRESETS.iter().enumerate() {
            let lbl = match lim {
                0 => crate::embedded::i18n::tr_off().to_string(),
                200 => crate::embedded::i18n::tr_notif_unlimited_badge().to_string(),
                n => n.to_string(),
            };
            presets.push(build_preset_pill(
                b,
                lbl,
                cfg.log_limit == lim,
                false,
                KEY_NOTIF_LIMIT_PRESET_BASE + i as u64,
                "pv_notif_limit_preset",
            ));
        }
        let mut preset_row_st = Style::row();
        preset_row_st.wrap = true;
        preset_row_st.gap = Some(8.0);
        let preset_row = b.div_box(Some(false), Some(&preset_row_st), None, presets);

        let mut hdr_st = Style::row();
        hdr_st.align = Some(ALIGN_CENTER);
        hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        let hdr = b.div_box(
            Some(false),
            Some(&hdr_st),
            None,
            vec![
                label_text_semibold(b, crate::embedded::i18n::tr_notif_log_limit(), 15.0, text_primary()),
                stepper,
            ],
        );

        let mut card_st = Style::column();
        card_st.gap = Some(10.0);
        card_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(bg_card());
        card_st.border = Some((1.0, border_subtle()));
        b.div_box(
            Some(true),
            Some(&card_st),
            None,
            vec![
                hdr,
                label_text(
                    b,
                    crate::embedded::i18n::tr_notif_limit_desc(),
                    12.5,
                    text_muted(),
                ),
                preset_row,
            ],
        )
    };

    // 4b. Notification Types toggles
    let kinds_card = {
        let kind_row = |label: &'static str, enabled: bool, key: u64, eid: &'static str| -> AnySlot {
            let mut r_st = Style::row();
            r_st.align = Some(ALIGN_CENTER);
            r_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
            r_st.width = Some(Length::Fraction(1.0));
            r_st.padding = Some([4.0, 0.0, 4.0, 0.0]);
            let pill = crate::embedded::widgets::preset_pill(
                b,
                if enabled {
                    crate::embedded::i18n::tr_state_on().to_string()
                } else {
                    crate::embedded::i18n::tr_state_off().to_string()
                },
                enabled,
                false,
                key,
                eid,
            );
            b.div_box(
                Some(false),
                Some(&r_st),
                None,
                vec![label_text(b, label, 13.5, text_primary()), pill],
            )
        };
        let mut card_st = Style::column();
        card_st.gap = Some(8.0);
        card_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(bg_card());
        card_st.border = Some((1.0, border_subtle()));
        b.div_box(
            Some(true),
            Some(&card_st),
            None,
            vec![
                label_text_semibold(b, crate::embedded::i18n::tr_notif_types(), 15.0, text_primary()),
                label_text(b, crate::embedded::i18n::tr_notif_types_desc(), 12.5, text_muted()),
                kind_row(
                    crate::embedded::i18n::tr_notif_kind_info(),
                    cfg.kind_info,
                    KEY_NOTIF_KIND_INFO_TOGGLE,
                    "pv_notif_kind_info",
                ),
                kind_row(
                    crate::embedded::i18n::tr_notif_kind_success(),
                    cfg.kind_success,
                    KEY_NOTIF_KIND_SUCCESS_TOGGLE,
                    "pv_notif_kind_success",
                ),
                kind_row(
                    crate::embedded::i18n::tr_notif_kind_warning(),
                    cfg.kind_warning,
                    KEY_NOTIF_KIND_WARNING_TOGGLE,
                    "pv_notif_kind_warning",
                ),
                kind_row(
                    crate::embedded::i18n::tr_notif_kind_error(),
                    cfg.kind_error,
                    KEY_NOTIF_KIND_ERROR_TOGGLE,
                    "pv_notif_kind_error",
                ),
            ],
        )
    };

    // 5. Footer actions
    let mut act_st = Style::row();
    act_st.gap = Some(10.0);
    act_st.align = Some(ALIGN_CENTER);
    let actions = b.div_box(
        Some(false),
        Some(&act_st),
        None,
        vec![
            build_icon_button(
                b,
                "icons/Bell.svg",
                crate::embedded::i18n::tr_send_test_notif(),
                KEY_NOTIF_TEST_SEND,
                "pv_notif_test_send",
                bg_accent(),
            ),
            build_icon_button(
                b,
                "icons/ClipboardList.svg",
                crate::embedded::i18n::tr_open_notif_log(),
                KEY_NOTIF_VIEW_TAB_LOG,
                "pv_notif_open_log",
                bg_pill(),
            ),
        ],
    );

    let mut page_st = Style::column();
    page_st.gap = Some(14.0);
    page_st.width = Some(Length::Fraction(1.0));
    b.div_box(
        Some(true),
        Some(&page_st),
        None,
        vec![
            nav,
            build_divider(b),
            style_card,
            pos_card,
            timeout_card,
            limit_card,
            kinds_card,
            actions,
        ],
    )
}

unsafe fn build_notification_card(
    b: &Builders,
    entry: &NotificationEntry,
    slot_idx: usize,
) -> AnySlot {
    let (icon_path, tint): (&'static str, Hsla) = match entry.kind {
        NotificationKind::Success => ("icons/CheckmarkSmallBold.svg", bg_success()),
        NotificationKind::Warning => ("icons/Warning.svg", bg_warn_btn()),
        NotificationKind::Error => ("icons/Warning.svg", bg_danger()),
        NotificationKind::Info => ("icons/CircleInformation.svg", bg_accent()),
    };

    let mut left_hdr_st = Style::row();
    left_hdr_st.align = Some(ALIGN_CENTER);
    left_hdr_st.gap = Some(8.0);
    left_hdr_st.grow = Some(1.0);
    left_hdr_st.shrink = Some(1.0);
    let mut left_items = Vec::with_capacity(4);
    if let Some(ic) = b.icon(icon_path, 16.0, tint) {
        left_items.push(ic);
    }
    left_items.push(styled_text_weighted(
        b,
        SharedString::from_owned(entry.title.clone()),
        14.0,
        text_primary(),
        Some(WEIGHT_SEMIBOLD),
    ));
    left_items.push(build_badge(b, entry.source.clone(), bg_pill()));
    let left_hdr = b.div_box(Some(false), Some(&left_hdr_st), None, left_items);

    let mut right_hdr_st = Style::row();
    right_hdr_st.align = Some(ALIGN_CENTER);
    right_hdr_st.gap = Some(8.0);
    right_hdr_st.shrink = Some(0.0);
    let mut right_items = vec![styled_text(
        b,
        SharedString::from_owned(entry.timestamp.clone()),
        11.5,
        text_muted(),
    )];
    if slot_idx < 100 {
        right_items.push(build_icon_only_button(
            b,
            "icons/Trash.svg",
            14.0,
            text_muted(),
            KEY_NOTIF_LOG_DELETE_BASE + slot_idx as u64,
            "pv_notif_del_one",
            bg_pill(),
        ));
    }
    let right_hdr = b.div_box(Some(false), Some(&right_hdr_st), None, right_items);

    let mut hdr_st = Style::row();
    hdr_st.align = Some(ALIGN_CENTER);
    hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    hdr_st.gap = Some(10.0);
    hdr_st.width = Some(Length::Fraction(1.0));
    let hdr = b.div_box(Some(false), Some(&hdr_st), None, vec![left_hdr, right_hdr]);

    let mut card_st = Style::column();
    card_st.gap = Some(8.0);
    card_st.padding = Some([14.0, 16.0, 14.0, 16.0]);
    card_st.radius = Some(8.0);
    card_st.background = Some(bg_card());
    card_st.border = Some((1.0, border_subtle()));
    b.div_box(
        Some(true),
        Some(&card_st),
        None,
        vec![
            hdr,
            styled_text(
                b,
                SharedString::from_owned(entry.body.clone()),
                13.0,
                text_primary(),
            ),
        ],
    )
}

pub(super) unsafe fn build_notif_log_view(b: &Builders) -> AnySlot {
    let nav = build_nav_bar(b, 1);
    let filter = current_notif_log_filter();

    let (all_entries, log_limit) = host_state()
        .lock()
        .map(|h| (h.notifications.clone(), h.config.notifications.log_limit))
        .unwrap_or_default();

    let total_count = all_entries.len();
    let plugin_count = all_entries
        .iter()
        .filter(|e| !e.source.eq_ignore_ascii_case("system") && !e.source.eq_ignore_ascii_case("vencord"))
        .count();
    let system_count = total_count.saturating_sub(plugin_count);

    let filtered: Vec<&NotificationEntry> = all_entries
        .iter()
        .filter(|e| match filter {
            NotifLogFilter::All => true,
            NotifLogFilter::Plugin => {
                !e.source.eq_ignore_ascii_case("system") && !e.source.eq_ignore_ascii_case("vencord")
            }
            NotifLogFilter::System => {
                e.source.eq_ignore_ascii_case("system") || e.source.eq_ignore_ascii_case("vencord")
            }
        })
        .take(100)
        .collect();

    let filter_pill = |label: String, active: bool, key: u64, eid: &'static str| -> AnySlot {
        let mut st = Style::row();
        st.align = Some(ALIGN_CENTER);
        st.justify = Some(JUSTIFY_CENTER);
        st.padding = Some([6.0, 12.0, 6.0, 12.0]);
        st.radius = Some(6.0);
        st.background = Some(if active { bg_accent() } else { bg_pill() });
        st.border = Some((1.0, if active { bg_accent() } else { border_subtle() }));
        st.pointer = true;
        b.div_box(
            Some(false),
            Some(&st),
            Some((key, eid)),
            vec![styled_text_weighted(
                b,
                SharedString::from_owned(label),
                12.0,
                text_primary(),
                Some(if active { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM }),
            )],
        )
    };

    let mut left_pills_st = Style::row();
    left_pills_st.gap = Some(8.0);
    left_pills_st.align = Some(ALIGN_CENTER);
    let left_pills = b.div_box(
        Some(false),
        Some(&left_pills_st),
        None,
        vec![
            filter_pill(
                format!("{} ({total_count})", crate::embedded::i18n::tr_all()),
                filter == NotifLogFilter::All,
                KEY_NOTIF_LOG_FILTER_ALL,
                "pv_notif_filter_all",
            ),
            filter_pill(
                format!("{} ({plugin_count})", crate::embedded::i18n::tr_page_label(crate::embedded::selection::VencordPage::Plugins.number())),
                filter == NotifLogFilter::Plugin,
                KEY_NOTIF_LOG_FILTER_PLUGIN,
                "pv_notif_filter_plugin",
            ),
            filter_pill(
                format!("{} ({system_count})", crate::embedded::i18n::tr_system()),
                filter == NotifLogFilter::System,
                KEY_NOTIF_LOG_FILTER_SYSTEM,
                "pv_notif_filter_sys",
            ),
        ],
    );

    let right_acts_st = {
        let mut s = Style::row();
        s.gap = Some(8.0);
        s.align = Some(ALIGN_CENTER);
        s
    };
    let right_acts = b.div_box(
        Some(false),
        Some(&right_acts_st),
        None,
        vec![
            build_icon_button(
                b,
                "icons/Bell.svg",
                crate::embedded::i18n::tr_notif_test(),
                KEY_NOTIF_TEST_SEND,
                "pv_notif_log_test",
                bg_pill(),
            ),
            build_icon_button(
                b,
                "icons/Trash.svg",
                crate::embedded::i18n::tr_clear_all(),
                KEY_NOTIF_LOG_CLEAR_ALL,
                "pv_notif_log_clear",
                bg_danger(),
            ),
        ],
    );

    let mut toolbar_st = Style::row();
    toolbar_st.align = Some(ALIGN_CENTER);
    toolbar_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    toolbar_st.padding = Some([12.0, 14.0, 12.0, 14.0]);
    toolbar_st.radius = Some(8.0);
    toolbar_st.background = Some(bg_card_alt());
    toolbar_st.border = Some((1.0, border_subtle()));
    let toolbar = b.div_box(
        Some(false),
        Some(&toolbar_st),
        None,
        vec![left_pills, right_acts],
    );

    let body_list = if filtered.is_empty() {
        let mut empty_st = Style::column();
        empty_st.align = Some(ALIGN_CENTER);
        empty_st.justify = Some(JUSTIFY_CENTER);
        empty_st.gap = Some(10.0);
        empty_st.padding = Some([40.0, 24.0, 40.0, 24.0]);
        empty_st.radius = Some(8.0);
        empty_st.background = Some(bg_card());
        empty_st.border = Some((1.0, border_subtle()));
        let mut empty_children = Vec::new();
        if let Some(ic) = b.icon("icons/BellSlash.svg", 32.0, text_muted()) {
            empty_children.push(ic);
        }
        empty_children.push(label_text_semibold(
            b,
            if log_limit == 0 {
                crate::embedded::i18n::tr_notif_log_disabled()
            } else {
                crate::embedded::i18n::tr_no_notifications_yet()
            },
            15.0,
            text_primary(),
        ));
        empty_children.push(label_text(
            b,
            crate::embedded::i18n::tr_notif_empty_desc(log_limit == 0),
            13.0,
            text_muted(),
        ));
        empty_children.push(build_icon_button(
            b,
            if log_limit == 0 {
                "icons/Settings.svg"
            } else {
                "icons/Bell.svg"
            },
            if log_limit == 0 {
                crate::embedded::i18n::tr_notif_settings()
            } else {
                crate::embedded::i18n::tr_send_test_notif()
            },
            if log_limit == 0 {
                KEY_NOTIF_VIEW_TAB_SETTINGS
            } else {
                KEY_NOTIF_TEST_SEND
            },
            "pv_notif_empty_act",
            bg_accent(),
        ));
        b.div_box(Some(true), Some(&empty_st), None, empty_children)
    } else {
        let mut list_st = Style::column();
        list_st.gap = Some(10.0);
        list_st.width = Some(Length::Fraction(1.0));
        let cards: Vec<AnySlot> = filtered
            .iter()
            .enumerate()
            .map(|(i, e)| build_notification_card(b, e, i))
            .collect();
        b.div_box(Some(true), Some(&list_st), None, cards)
    };

    let mut page_st = Style::column();
    page_st.gap = Some(14.0);
    page_st.width = Some(Length::Fraction(1.0));
    b.div_box(
        Some(true),
        Some(&page_st),
        None,
        vec![nav, build_divider(b), toolbar, body_list],
    )
}
