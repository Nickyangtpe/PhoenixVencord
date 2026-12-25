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
            "Local Themes",
            KEY_THEME_TAB_LOCAL,
            "pv_theme_local",
            if subtab == 0 { BG_ACCENT } else { super::BG_INPUT },
        );
        let b_online = build_styled_button(
            b,
            "Online Themes",
            KEY_THEME_TAB_ONLINE,
            "pv_theme_online",
            if subtab == 1 { BG_ACCENT } else { super::BG_INPUT },
        );
        b.div_box(Some(false), Some(&st), None, vec![b_local, b_online])
    };

    let warn_card = build_colored_card(
        b,
        "Theme Performance",
        Some(SharedString::of(
            "Themes and custom CSS have the potential to cause major lag! If you experience performance issues, try disabling your themes and CSS to see if they're the cause.",
        )),
        BG_INFO_GREEN,
        BORDER_INFO_GREEN,
        Vec::new(),
    );

    if subtab == 0 {
        let find_card = build_card(
            b,
            "Find Themes:",
            Some(SharedString::of(
                "— BetterDiscord theme list\n— GitHub\n\nIf using the BD site, click on \"Download\" and place the downloaded .theme.css file into your themes folder.",
            )),
            Vec::new(),
        );

        let ext_card = build_card(
            b,
            "External Resources",
            Some(SharedString::of(
                "For security reasons, loading resources (styles, fonts, images, ...) from most sites is blocked.\nMake sure all your assets are hosted on GitHub, GitLab, Codeberg, Imgur, Discord or Google Fonts.",
            )),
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
                        .unwrap_or_else(|| "none".to_string()),
                    h.config
                        .theme
                        .base_theme
                        .clone()
                        .unwrap_or_else(|| "none".to_string()),
                    h.config
                        .theme
                        .accent_hex
                        .clone()
                        .unwrap_or_else(|| "none".to_string()),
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
                        "Open Themes Folder",
                        KEY_OPEN_THEMES_DIR,
                        "pv_open_themes_dir",
                        BG_PILL,
                    ),
                    build_styled_button(
                        b,
                        "Load missing Themes",
                        KEY_RELOAD_THEMES,
                        "pv_reload_themes",
                        BG_PILL,
                    ),
                    build_styled_button(
                        b,
                        "Edit QuickCSS",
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
                vec![label_text_semibold(b, "Local Themes", 14.5, TEXT_PRIMARY), bar],
            )
        };

        let active_idx = match base_theme.as_str() {
            "dark" => 1,
            "light" => 2,
            "midnight" => 3,
            _ => 0,
        };
        let mut preset_btns = Vec::new();
        for (idx, name) in THEME_PRESETS.iter().enumerate() {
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
            "Clear Theme Overrides",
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
            "Installed .theme.css Files",
            Some(SharedString::from_owned(if local_files.is_empty() {
                format!(
                    "No .theme.css files found yet. Place files in {} and click \"Load missing Themes\".",
                    themes_dir().display()
                )
            } else {
                format!("Found {} theme file(s). Click one to toggle it active.", local_files.len())
            })),
            theme_file_btns,
        );

        let overrides_card = build_card(
            b,
            "ManaTheme Overrides (Phoenix)",
            Some(SharedString::from_owned(format!(
                "Theme CSS file: {css_file} | Base theme: {base_theme} | Accent: {accent}"
            ))),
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
            "Online Themes",
            Some(SharedString::of(
                "Remote @import / CSS theme links are not fetched inside the native GPUI sandbox. Download a .theme.css file locally and load it from the Local Themes tab or Win32 Settings window.",
            )),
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
