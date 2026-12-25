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
    current_notif_log_filter, label_text, label_text_bold, label_text_semibold, styled_text,
    styled_text_weighted, NotifLogFilter, BG_ACCENT, BG_CARD, BG_CARD_ALT, BG_DANGER, BG_INPUT,
    BG_PILL, BG_SUCCESS, BG_WARN_BTN, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY,
};

pub(super) const TIMEOUT_PRESETS_MS: [u64; 5] = [0, 2500, 5000, 10_000, 20_000];
pub(super) const LIMIT_PRESETS: [usize; 5] = [0, 25, 50, 100, 200];

unsafe fn build_nav_bar(b: &Builders, active_tab: u8) -> AnySlot {
    let back_btn = build_icon_button(
        b,
        "icons/ArrowSmallLeft.svg",
        "Back to Vencord",
        KEY_NOTIF_VIEW_BACK,
        "pv_notif_back_vencord",
        BG_PILL,
    );
    let title = label_text_bold(
        b,
        if active_tab == 0 {
            "Vencord / Notification Settings"
        } else {
            "Vencord / Notification Log"
        },
        16.0,
        TEXT_PRIMARY,
    );

    let mut left_st = Style::row();
    left_st.align = Some(ALIGN_CENTER);
    left_st.gap = Some(12.0);
    let left = b.div_box(Some(false), Some(&left_st), None, vec![back_btn, title]);

    let seg_btn = |icon_path: &'static str,
                   label: &'static str,
                   active: bool,
                   key: u64,
                   eid: &'static str|
     -> AnySlot {
        let mut st = Style::row();
        st.align = Some(ALIGN_CENTER);
        st.justify = Some(JUSTIFY_CENTER);
        st.gap = Some(6.0);
        st.padding = Some([6.0, 12.0, 6.0, 12.0]);
        st.radius = Some(6.0);
        st.background = Some(if active { BG_ACCENT } else { BG_INPUT });
        st.pointer = true;
        let fg = if active { TEXT_PRIMARY } else { TEXT_MUTED };
        let mut children = Vec::with_capacity(2);
        if let Some(ic) = b.icon(icon_path, 14.0, fg) {
            children.push(ic);
        }
        children.push(styled_text_weighted(
            b,
            SharedString::of(label),
            12.0,
            fg,
            Some(if active { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM }),
        ));
        b.div_box(Some(false), Some(&st), Some((key, eid)), children)
    };

    let mut seg_st = Style::row();
    seg_st.gap = Some(4.0);
    seg_st.padding = Some([3.0, 3.0, 3.0, 3.0]);
    seg_st.radius = Some(8.0);
    seg_st.background = Some(BG_INPUT);
    seg_st.border = Some((1.0, BORDER_SUBTLE));
    let tabs = b.div_box(
        Some(false),
        Some(&seg_st),
        None,
        vec![
            seg_btn(
                "icons/Bell.svg",
                "Settings",
                active_tab == 0,
                KEY_NOTIF_VIEW_TAB_SETTINGS,
                "pv_notif_tab_settings",
            ),
            seg_btn(
                "icons/ClipboardList.svg",
                "Log",
                active_tab == 1,
                KEY_NOTIF_VIEW_TAB_LOG,
                "pv_notif_tab_log",
            ),
        ],
    );

    let mut bar_st = Style::row();
    bar_st.align = Some(ALIGN_CENTER);
    bar_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    bar_st.width = Some(Length::Fraction(1.0));
    bar_st.padding = Some([0.0, 0.0, 10.0, 0.0]);
    b.div_box(Some(false), Some(&bar_st), None, vec![left, tabs])
}

unsafe fn build_option_row(
    b: &Builders,
    label: &'static str,
    selected: bool,
    disabled: bool,
    key: u64,
    eid: &'static str,
) -> AnySlot {
    let mut row_st = Style::row();
    row_st.align = Some(ALIGN_CENTER);
    row_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    row_st.padding = Some([10.0, 14.0, 10.0, 14.0]);
    row_st.radius = Some(6.0);
    row_st.background = Some(if selected { BG_CARD_ALT } else { BG_INPUT });
    row_st.border = Some((
        1.0,
        if selected && !disabled {
            BG_ACCENT
        } else {
            BORDER_SUBTLE
        },
    ));
    row_st.pointer = !disabled;

    let fg = if disabled {
        TEXT_MUTED
    } else if selected {
        TEXT_PRIMARY
    } else {
        TEXT_MUTED
    };

    let mut children = vec![styled_text_weighted(
        b,
        SharedString::of(label),
        13.0,
        fg,
        Some(if selected { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM }),
    )];
    if selected {
        if let Some(ic) = b.icon(
            "icons/CheckmarkSmallBold.svg",
            15.0,
            if disabled { TEXT_MUTED } else { BG_ACCENT },
        ) {
            children.push(ic);
        }
    }
    b.div_box(
        Some(false),
        Some(&row_st),
        if disabled { None } else { Some((key, eid)) },
        children,
    )
}

unsafe fn build_preset_pill(
    b: &Builders,
    label: String,
    active: bool,
    disabled: bool,
    key: u64,
    eid: &'static str,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.justify = Some(JUSTIFY_CENTER);
    st.padding = Some([6.0, 12.0, 6.0, 12.0]);
    st.radius = Some(6.0);
    st.background = Some(if active && !disabled { BG_ACCENT } else { BG_PILL });
    st.border = Some((1.0, if active && !disabled { BG_ACCENT } else { BORDER_SUBTLE }));
    st.pointer = !disabled;
    b.div_box(
        Some(false),
        Some(&st),
        if disabled { None } else { Some((key, eid)) },
        vec![styled_text_weighted(
            b,
            SharedString::from_owned(label),
            12.0,
            if disabled { TEXT_MUTED } else { TEXT_PRIMARY },
            Some(if active { WEIGHT_SEMIBOLD } else { WEIGHT_MEDIUM }),
        )],
    )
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
                    "Only use Desktop notifications when Discord is not focused",
                    cfg.style == "not-focused",
                    false,
                    KEY_NOTIF_STYLE_NOT_FOCUSED,
                    "pv_notif_style_nf",
                ),
                build_option_row(
                    b,
                    "Always use Desktop notifications",
                    cfg.style == "always",
                    false,
                    KEY_NOTIF_STYLE_ALWAYS,
                    "pv_notif_style_always",
                ),
                build_option_row(
                    b,
                    "Always use Vencord in-app notifications",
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
        card_st.background = Some(BG_CARD);
        card_st.border = Some((1.0, BORDER_SUBTLE));
        b.div_box(
            Some(true),
            Some(&card_st),
            None,
            vec![
                label_text_semibold(b, "Notification Style", 15.0, TEXT_PRIMARY),
                label_text(
                    b,
                    "Choose between Vencord in-app notifications and native OS Desktop notifications.",
                    12.5,
                    TEXT_MUTED,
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
                "Bottom Right",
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
                "Top Right",
                cfg.position == "top-right",
                desktop_only,
                KEY_NOTIF_POS_TOP_RIGHT,
                "pv_notif_pos_tr",
            )],
        );
        let pos_row = b.div_box(Some(false), Some(&row_st), None, vec![br_wrap, tr_wrap]);

        let desc = if desktop_only {
            "Position is managed by Windows when Always use Desktop notifications is selected."
        } else {
            "Corner of the Discord window where Vencord in-app notifications appear."
        };
        let mut card_st = Style::column();
        card_st.gap = Some(10.0);
        card_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(BG_CARD);
        card_st.border = Some((1.0, BORDER_SUBTLE));
        b.div_box(
            Some(true),
            Some(&card_st),
            None,
            vec![
                label_text_semibold(b, "Notification Position", 15.0, TEXT_PRIMARY),
                label_text(b, desc, 12.5, TEXT_MUTED),
                pos_row,
            ],
        )
    };

    // 3. Notification Timeout
    let timeout_card = {
        let timeout_text = if cfg.timeout_ms == 0 {
            "Never (0s)".to_string()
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
                    TEXT_PRIMARY,
                    KEY_NOTIF_TIMEOUT_DEC,
                    "pv_notif_timeout_dec",
                    BG_PILL,
                ),
                styled_text_weighted(
                    b,
                    SharedString::from_owned(timeout_text),
                    13.5,
                    TEXT_PRIMARY,
                    Some(WEIGHT_SEMIBOLD),
                ),
                build_icon_only_button(
                    b,
                    "icons/PlusSmall.svg",
                    14.0,
                    TEXT_PRIMARY,
                    KEY_NOTIF_TIMEOUT_INC,
                    "pv_notif_timeout_inc",
                    BG_PILL,
                ),
            ],
        );

        let mut presets = Vec::with_capacity(TIMEOUT_PRESETS_MS.len());
        for (i, &ms) in TIMEOUT_PRESETS_MS.iter().enumerate() {
            let lbl = if ms == 0 {
                "0s (Never)".to_string()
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
                label_text_semibold(b, "Notification Timeout", 15.0, TEXT_PRIMARY),
                stepper,
            ],
        );

        let mut card_st = Style::column();
        card_st.gap = Some(10.0);
        card_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(BG_CARD);
        card_st.border = Some((1.0, BORDER_SUBTLE));
        b.div_box(
            Some(true),
            Some(&card_st),
            None,
            vec![
                hdr,
                label_text(
                    b,
                    "Set to 0s to never automatically dismiss in-app notifications.",
                    12.5,
                    TEXT_MUTED,
                ),
                preset_row,
            ],
        )
    };

    // 4. Notification Log Limit
    let limit_card = {
        let limit_text = if cfg.log_limit == 0 {
            "Disabled (0)".to_string()
        } else if cfg.log_limit >= 200 {
            "Unlimited (200+)".to_string()
        } else {
            format!("{} entries", cfg.log_limit)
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
                    TEXT_PRIMARY,
                    KEY_NOTIF_LIMIT_DEC,
                    "pv_notif_limit_dec",
                    BG_PILL,
                ),
                styled_text_weighted(
                    b,
                    SharedString::from_owned(limit_text),
                    13.5,
                    TEXT_PRIMARY,
                    Some(WEIGHT_SEMIBOLD),
                ),
                build_icon_only_button(
                    b,
                    "icons/PlusSmall.svg",
                    14.0,
                    TEXT_PRIMARY,
                    KEY_NOTIF_LIMIT_INC,
                    "pv_notif_limit_inc",
                    BG_PILL,
                ),
            ],
        );

        let mut presets = Vec::with_capacity(LIMIT_PRESETS.len());
        for (i, &lim) in LIMIT_PRESETS.iter().enumerate() {
            let lbl = match lim {
                0 => "Off (0)".to_string(),
                200 => "Unlimited".to_string(),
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
                label_text_semibold(b, "Notification Log Limit", 15.0, TEXT_PRIMARY),
                stepper,
            ],
        );

        let mut card_st = Style::column();
        card_st.gap = Some(10.0);
        card_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(BG_CARD);
        card_st.border = Some((1.0, BORDER_SUBTLE));
        b.div_box(
            Some(true),
            Some(&card_st),
            None,
            vec![
                hdr,
                label_text(
                    b,
                    "Maximum notifications retained in the Notification Log. Set to 0 to disable or Unlimited to keep all.",
                    12.5,
                    TEXT_MUTED,
                ),
                preset_row,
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
                "Send Test Notification",
                KEY_NOTIF_TEST_SEND,
                "pv_notif_test_send",
                BG_ACCENT,
            ),
            build_icon_button(
                b,
                "icons/ClipboardList.svg",
                "Open Notification Log",
                KEY_NOTIF_VIEW_TAB_LOG,
                "pv_notif_open_log",
                BG_PILL,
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
        NotificationKind::Success => ("icons/CheckmarkSmallBold.svg", BG_SUCCESS),
        NotificationKind::Warning => ("icons/Warning.svg", BG_WARN_BTN),
        NotificationKind::Error => ("icons/Warning.svg", BG_DANGER),
        NotificationKind::Info => ("icons/CircleInformation.svg", BG_ACCENT),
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
        TEXT_PRIMARY,
        Some(WEIGHT_SEMIBOLD),
    ));
    left_items.push(build_badge(b, entry.source.clone(), BG_PILL));
    let left_hdr = b.div_box(Some(false), Some(&left_hdr_st), None, left_items);

    let mut right_hdr_st = Style::row();
    right_hdr_st.align = Some(ALIGN_CENTER);
    right_hdr_st.gap = Some(8.0);
    right_hdr_st.shrink = Some(0.0);
    let mut right_items = vec![styled_text(
        b,
        SharedString::from_owned(entry.timestamp.clone()),
        11.5,
        TEXT_MUTED,
    )];
    if slot_idx < 100 {
        right_items.push(build_icon_only_button(
            b,
            "icons/Trash.svg",
            14.0,
            TEXT_MUTED,
            KEY_NOTIF_LOG_DELETE_BASE + slot_idx as u64,
            "pv_notif_del_one",
            BG_PILL,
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
    card_st.background = Some(BG_CARD);
    card_st.border = Some((1.0, BORDER_SUBTLE));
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
                TEXT_PRIMARY,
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
        st.background = Some(if active { BG_ACCENT } else { BG_PILL });
        st.border = Some((1.0, if active { BG_ACCENT } else { BORDER_SUBTLE }));
        st.pointer = true;
        b.div_box(
            Some(false),
            Some(&st),
            Some((key, eid)),
            vec![styled_text_weighted(
                b,
                SharedString::from_owned(label),
                12.0,
                TEXT_PRIMARY,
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
                format!("All ({total_count})"),
                filter == NotifLogFilter::All,
                KEY_NOTIF_LOG_FILTER_ALL,
                "pv_notif_filter_all",
            ),
            filter_pill(
                format!("Plugins ({plugin_count})"),
                filter == NotifLogFilter::Plugin,
                KEY_NOTIF_LOG_FILTER_PLUGIN,
                "pv_notif_filter_plugin",
            ),
            filter_pill(
                format!("System ({system_count})"),
                filter == NotifLogFilter::System,
                KEY_NOTIF_LOG_FILTER_SYSTEM,
                "pv_notif_filter_sys",
            ),
        ],
    );

    let mut right_acts_st = Style::row();
    right_acts_st.gap = Some(8.0);
    right_acts_st.align = Some(ALIGN_CENTER);
    let right_acts = b.div_box(
        Some(false),
        Some(&right_acts_st),
        None,
        vec![
            build_icon_button(
                b,
                "icons/Bell.svg",
                "Test",
                KEY_NOTIF_TEST_SEND,
                "pv_notif_log_test",
                BG_PILL,
            ),
            build_icon_button(
                b,
                "icons/Trash.svg",
                "Clear All",
                KEY_NOTIF_LOG_CLEAR_ALL,
                "pv_notif_log_clear",
                BG_DANGER,
            ),
        ],
    );

    let mut toolbar_st = Style::row();
    toolbar_st.align = Some(ALIGN_CENTER);
    toolbar_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    toolbar_st.padding = Some([12.0, 14.0, 12.0, 14.0]);
    toolbar_st.radius = Some(8.0);
    toolbar_st.background = Some(BG_CARD_ALT);
    toolbar_st.border = Some((1.0, BORDER_SUBTLE));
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
        empty_st.background = Some(BG_CARD);
        empty_st.border = Some((1.0, BORDER_SUBTLE));
        let mut empty_children = Vec::new();
        if let Some(ic) = b.icon("icons/BellSlash.svg", 32.0, TEXT_MUTED) {
            empty_children.push(ic);
        }
        empty_children.push(label_text_semibold(
            b,
            if log_limit == 0 {
                "Notification Log is Disabled"
            } else {
                "No Notifications Yet"
            },
            15.0,
            TEXT_PRIMARY,
        ));
        empty_children.push(label_text(
            b,
            if log_limit == 0 {
                "Notification Log Limit is set to 0 in Notification Settings. Increase it to record notifications."
            } else {
                "Notifications sent by PhoenixVencord plugins and system events will appear here."
            },
            13.0,
            TEXT_MUTED,
        ));
        empty_children.push(build_icon_button(
            b,
            if log_limit == 0 {
                "icons/Settings.svg"
            } else {
                "icons/Bell.svg"
            },
            if log_limit == 0 {
                "Open Notification Settings"
            } else {
                "Send Test Notification"
            },
            if log_limit == 0 {
                KEY_NOTIF_VIEW_TAB_SETTINGS
            } else {
                KEY_NOTIF_TEST_SEND
            },
            "pv_notif_empty_act",
            BG_ACCENT,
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
