//! Vencord home / main embedded GPUI settings tab.

use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::style::{Style, ALIGN_CENTER};
use crate::host_state;
use pv_core::SettingValue;

use super::{
    build_divider, build_styled_button, label_text, styled_text, BG_ACCENT, BG_CARD_ALT, BG_PILL,
    BG_SPECIAL, BORDER_SPECIAL, TEXT_MUTED, TEXT_ON_SPECIAL, TEXT_PRIMARY,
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
            let css = h.config.theme.css_file.is_some() || h.config.theme.css.is_some();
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
            st.background = Some(TEXT_PRIMARY);
            st.pointer = true;
            let txt = label_text(b, "Donate / Info", 12.0, TEXT_ON_SPECIAL);
            b.div_box(Some(false), Some(&st), Some((KEY_DONATE_INFO, "pv_btn_donate")), vec![txt])
        };
        let mut btn_row = Style::row();
        btn_row.gap = Some(8.0);
        let btn_wrap = b.div_box(Some(false), Some(&btn_row), None, vec![donate_btn]);

        let mut card_st = Style::column();
        card_st.gap = Some(8.0);
        card_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(BG_SPECIAL);
        card_st.border = Some((1.0, BORDER_SPECIAL));
        b.div_box(
            Some(true),
            Some(&card_st),
            None,
            vec![
                label_text(b, "Support the Project", 15.0, TEXT_ON_SPECIAL),
                label_text(
                    b,
                    "Please consider supporting the development of Vencord by donating! (PhoenixVencord native port)",
                    13.0,
                    TEXT_ON_SPECIAL,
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
                build_styled_button(b, "Notification Log", KEY_QUICK_LOG, "pv_qa_log", BG_PILL),
                build_styled_button(
                    b,
                    "Edit QuickCSS",
                    KEY_EDIT_QUICKCSS,
                    "pv_qa_quickcss",
                    BG_PILL,
                ),
                build_styled_button(
                    b,
                    "Open Settings Folder",
                    KEY_OPEN_SETTINGS_DIR,
                    "pv_qa_folder",
                    BG_PILL,
                ),
                build_styled_button(
                    b,
                    "View Source Code",
                    KEY_OPEN_SOURCE,
                    "pv_qa_source",
                    BG_PILL,
                ),
                build_styled_button(
                    b,
                    "Win32 Settings (Ctrl+Shift+V)",
                    KEY_QUICK_WIN32_UI,
                    "pv_qa_win32",
                    BG_PILL,
                ),
            ],
        );

        let mut bar_st = Style::column();
        bar_st.padding = Some([10.0, 12.0, 10.0, 12.0]);
        bar_st.radius = Some(8.0);
        bar_st.background = Some(BG_CARD_ALT);
        let bar = b.div_box(Some(true), Some(&bar_st), None, vec![grid]);

        let mut sec_st = Style::column();
        sec_st.gap = Some(8.0);
        b.div_box(
            Some(true),
            Some(&sec_st),
            None,
            vec![label_text(b, "Quick Actions", 14.0, TEXT_PRIMARY), bar],
        )
    };

    let build_footer = styled_text(
        b,
        SharedString::of(concat!("PhoenixVencord · ", env!("PV_BUILD_LABEL"))),
        11.0,
        TEXT_MUTED,
    );

    // Settings switches section (flat directly on surface, matching upstream Vencord).
    let settings_section = {
        let sw_css = b.switch_row(
            "pv_enable_css",
            "Enable Custom CSS",
            Some("Apply your configured QuickCSS / ManaTheme overrides."),
            css_on,
            KEY_ENABLE_CSS,
        );
        let sw_analytics = b.switch_row(
            "pv_notrack_analytics",
            "Block Discord Analytics",
            Some("Block Discord's tracking analytics (/science). Disable this if you want badges to track your progress."),
            disable_analytics,
            KEY_QUICK_ANALYTICS,
        );
        let sw_badge = b.switch_row(
            "pv_notrack_badge",
            "Allow Badge Tracking",
            Some("Still send events needed for badges (hours played / streamed)."),
            allow_badge_tracking,
            KEY_QUICK_BADGE_TRACK,
        );

        let mut sec_st = Style::column();
        sec_st.gap = Some(10.0);
        b.div_box(
            Some(true),
            Some(&sec_st),
            None,
            vec![
                label_text(b, "Settings", 14.0, TEXT_PRIMARY),
                sw_css,
                sw_analytics,
                sw_badge,
            ],
        )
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
                build_styled_button(
                    b,
                    "Notification Settings",
                    KEY_NOTIF_SETTINGS,
                    "pv_notif_settings",
                    BG_ACCENT,
                ),
                build_styled_button(
                    b,
                    "View Notification Log",
                    KEY_QUICK_LOG,
                    "pv_notif_log",
                    BG_ACCENT,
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
                label_text(b, "Notifications", 14.0, TEXT_PRIMARY),
                label_text(
                    b,
                    "Settings for Notifications sent by Vencord. This does NOT include Discord notifications (messages, etc)",
                    12.0,
                    TEXT_MUTED,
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

