//! Themes / QuickCSS embedded GPUI settings tab.

use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::style::Style;
use crate::{host_state, list_local_themes, themes_dir};
use std::sync::atomic::Ordering;

use super::{
    build_card, build_colored_card, build_owned_button, build_styled_button,
    label_text_semibold, BG_ACCENT, BG_CARD_ALT, BG_INFO_GREEN, BG_PILL, BORDER_INFO_GREEN,
    BORDER_SUBTLE, TEXT_PRIMARY, THEME_PRESETS, THEME_SUBTAB,
};

pub(super) unsafe fn build_themes_tab(b: &Builders) -> AnySlot {
    let subtab = THEME_SUBTAB.load(Ordering::Acquire);
    let tab_row = {
        let mut st = Style::row();
        st.gap = Some(4.0);
        st.padding = Some([4.0, 4.0, 4.0, 4.0]);
        st.radius = Some(8.0);
        st.background = Some(super::BG_INPUT);
        st.border = Some((1.0, BORDER_SUBTLE));
        let b_local = build_styled_button(
            b,
            crate::embedded::i18n::tr_local_themes(),
            KEY_THEME_TAB_LOCAL,
            "pv_theme_local",
            if subtab == 0 { BG_ACCENT } else { super::BG_INPUT },
        );
        let b_online = build_styled_button(
            b,
            crate::embedded::i18n::tr_online_themes(),
            KEY_THEME_TAB_ONLINE,
            "pv_theme_online",
            if subtab == 1 { BG_ACCENT } else { super::BG_INPUT },
        );
        b.div_box(Some(false), Some(&st), None, vec![b_local, b_online])
    };

    let warn_card = build_colored_card(
        b,
        crate::embedded::i18n::tr_theme_perf_title(),
        Some(SharedString::of(crate::embedded::i18n::tr_theme_perf_desc())),
        BG_INFO_GREEN,
        BORDER_INFO_GREEN,
        Vec::new(),
    );

    if subtab == 0 {
        let find_card = build_card(
            b,
            crate::embedded::i18n::tr_find_themes(),
            Some(SharedString::of(crate::embedded::i18n::tr_find_themes_desc())),
            Vec::new(),
        );

        let ext_card = build_card(
            b,
            crate::embedded::i18n::tr_external_resources(),
            Some(SharedString::of(crate::embedded::i18n::tr_external_resources_desc())),
            Vec::new(),
        );

        let (css_file, base_theme, accent) = host_state()
            .lock()
            .map(|h| {
                (
                    h.config
                        .theme
                        .css_file
                        .clone()
                        .unwrap_or_else(|| crate::embedded::i18n::tr_none().to_string()),
                    h.config
                        .theme
                        .base_theme
                        .clone()
                        .unwrap_or_else(|| crate::embedded::i18n::tr_none().to_string()),
                    h.config
                        .theme
                        .accent_hex
                        .clone()
                        .unwrap_or_else(|| crate::embedded::i18n::tr_none().to_string()),
                )
            })
            .unwrap_or_default();

        let local_actions_bar = {
            let mut row_st = Style::row();
            row_st.wrap = true;
            row_st.gap = Some(8.0);
            let row = b.div_box(
                Some(false),
                Some(&row_st),
                None,
                vec![
                    build_styled_button(
                        b,
                        crate::embedded::i18n::tr_open_themes_folder(),
                        KEY_OPEN_THEMES_DIR,
                        "pv_open_themes_dir",
                        BG_PILL,
                    ),
                    build_styled_button(
                        b,
                        crate::embedded::i18n::tr_load_missing_themes(),
                        KEY_RELOAD_THEMES,
                        "pv_reload_themes",
                        BG_PILL,
                    ),
                    build_styled_button(
                        b,
                        crate::embedded::i18n::tr_edit_quickcss(),
                        KEY_EDIT_QUICKCSS,
                        "pv_themes_quickcss",
                        BG_PILL,
                    ),
                ],
            );
            let mut bar_st = Style::column();
            bar_st.padding = Some([12.0, 14.0, 12.0, 14.0]);
            bar_st.radius = Some(8.0);
            bar_st.background = Some(BG_CARD_ALT);
            bar_st.border = Some((1.0, BORDER_SUBTLE));
            let bar = b.div_box(Some(true), Some(&bar_st), None, vec![row]);

            let mut sec_st = Style::column();
            sec_st.gap = Some(8.0);
            b.div_box(
                Some(true),
                Some(&sec_st),
                None,
                vec![label_text_semibold(b, crate::embedded::i18n::tr_local_themes(), 14.5, TEXT_PRIMARY), bar],
            )
        };

        let active_idx = match base_theme.as_str() {
            "dark" => 1,
            "light" => 2,
            "midnight" => 3,
            _ => 0,
        };
        let mut preset_btns = Vec::new();
        for idx in 0..THEME_PRESETS.len() {
            let name = crate::embedded::i18n::tr_theme_preset(idx);
            preset_btns.push(build_styled_button(
                b,
                name,
                KEY_THEME_PRESET_BASE + idx as u64,
                name,
                if idx == active_idx { BG_ACCENT } else { BG_PILL },
            ));
        }
        preset_btns.push(build_styled_button(
            b,
            crate::embedded::i18n::tr_clear_theme_overrides(),
            KEY_CLEAR_THEME,
            "pv_clear_theme",
            BG_PILL,
        ));
        let local_files = list_local_themes();
        let mut theme_file_btns = Vec::new();
        for (idx, path) in local_files.iter().take(64).enumerate() {
            let file_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("theme.css");
            let is_active = css_file == path.to_string_lossy();
            theme_file_btns.push(build_owned_button(
                b,
                if is_active {
                    format!("✓ {file_name}")
                } else {
                    file_name.to_string()
                },
                KEY_THEME_FILE_BASE + idx as u64,
                "pv_theme_file",
                if is_active { BG_ACCENT } else { BG_PILL },
            ));
        }
        let local_files_card = build_card(
            b,
            crate::embedded::i18n::tr_installed_themes_title(),
            Some(SharedString::from_owned(if local_files.is_empty() {
                crate::embedded::i18n::tr_themes_empty(&themes_dir().display().to_string())
            } else {
                crate::embedded::i18n::tr_themes_found(local_files.len())
            })),
            theme_file_btns,
        );

        let overrides_card = build_card(
            b,
            crate::embedded::i18n::tr_manatheme_overrides(),
            Some(SharedString::from_owned(
                crate::embedded::i18n::tr_theme_overrides_summary(&css_file, &base_theme, &accent),
            )),
            preset_btns,
        );

        let mut col_st = Style::column();
        col_st.gap = Some(12.0);
        b.div_box(
            Some(true),
            Some(&col_st),
            None,
            vec![
                tab_row,
                warn_card,
                find_card,
                ext_card,
                local_actions_bar,
                local_files_card,
                overrides_card,
            ],
        )
    } else {
        let online_card = build_card(
            b,
            crate::embedded::i18n::tr_online_themes(),
            Some(SharedString::of(crate::embedded::i18n::tr_online_themes_desc())),
            Vec::new(),
        );
        let mut col_st = Style::column();
        col_st.gap = Some(12.0);
        b.div_box(
            Some(true),
            Some(&col_st),
            None,
            vec![tab_row, warn_card, online_card],
        )
    }
}
