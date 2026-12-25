//! Miscellaneous lightweight Vencord settings tabs:
//! Updater, Cloud, Patch Helper, and Backup & Restore.

use crate::embedded::gpui::{AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::selection::VencordPage;
use crate::embedded::style::Style;
use crate::{build, host_state};

use super::{
    build_card, build_colored_card, build_styled_button, label_text, label_text_semibold,
    styled_text, BG_ACCENT, BG_CARD, BG_DANGER, BG_INFO_GREEN, BG_INPUT, BG_SUCCESS,
    BORDER_INFO_GREEN, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY,
};

pub(super) unsafe fn build_updater_tab(b: &Builders) -> AnySlot {
    let prof = build::current();
    let repo_card = build_card(
        b,
        crate::embedded::i18n::tr_repo(),
        Some(SharedString::from_owned(crate::embedded::i18n::tr_updater_repo_desc(
            prof.build.as_str(),
        ))),
        Vec::new(),
    );
    let updates_card = build_card(
        b,
        crate::embedded::i18n::tr_updates(),
        Some(SharedString::of(crate::embedded::i18n::tr_updates_desc())),
        vec![build_styled_button(
            b,
            crate::embedded::i18n::tr_show_build_info(),
            KEY_UPDATER_BUILD_INFO,
            "pv_updater_log",
            BG_ACCENT,
        )],
    );
    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(Some(true), Some(&col_st), None, vec![repo_card, updates_card])
}

pub(super) unsafe fn build_cloud_tab(b: &Builders) -> AnySlot {
    let setup_section = {
        let sw_cloud = b.switch_row(
            "pv_cloud_enable",
            crate::embedded::i18n::tr_cloud_enable_title(),
            Some(crate::embedded::i18n::tr_cloud_enable_desc()),
            false,
            KEY_CLOUD_INFO,
        );

        let backend_box = {
            let mut st = Style::column();
            st.padding = Some([10.0, 14.0, 10.0, 14.0]);
            st.radius = Some(6.0);
            st.background = Some(BG_INPUT);
            st.border = Some((1.0, BORDER_SUBTLE));
            b.div_box(
                Some(true),
                Some(&st),
                None,
                vec![label_text(b, "https://api.vencord.dev/", 13.0, TEXT_PRIMARY)],
            )
        };

        let mut sec_st = Style::column();
        sec_st.gap = Some(10.0);
        sec_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
        sec_st.radius = Some(8.0);
        sec_st.background = Some(BG_CARD);
        sec_st.border = Some((1.0, BORDER_SUBTLE));
        b.div_box(
            Some(true),
            Some(&sec_st),
            None,
            vec![
                label_text_semibold(b, crate::embedded::i18n::tr_cloud_integrations(), 15.0, TEXT_PRIMARY),
                label_text(
                    b,
                    crate::embedded::i18n::tr_cloud_desc(),
                    13.0,
                    TEXT_MUTED,
                ),
                sw_cloud,
                label_text_semibold(b, crate::embedded::i18n::tr_backend_url(), 13.0, TEXT_PRIMARY),
                backend_box,
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_cloud_reauth(),
                    KEY_CLOUD_INFO,
                    "pv_cloud_reauth",
                    BG_ACCENT,
                ),
            ],
        )
    };

    let sync_section = {
        let sw_sync = b.switch_row(
            "pv_cloud_sync",
            crate::embedded::i18n::tr_enable_settings_sync(),
            Some(crate::embedded::i18n::tr_enable_settings_sync_desc()),
            false,
            KEY_CLOUD_INFO,
        );
        let mut row_st = Style::row();
        row_st.gap = Some(10.0);
        let sync_btns = b.div_box(
            Some(false),
            Some(&row_st),
            None,
            vec![
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_upload_settings(),
                    KEY_TAB_BASE + VencordPage::Backup.number() as u64,
                    "pv_cloud_upload",
                    BG_SUCCESS,
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_download_settings(),
                    KEY_TAB_BASE + VencordPage::Backup.number() as u64,
                    "pv_cloud_download",
                    BG_DANGER,
                ),
            ],
        );

        let mut sec_st = Style::column();
        sec_st.gap = Some(10.0);
        sec_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
        sec_st.radius = Some(8.0);
        sec_st.background = Some(BG_CARD);
        sec_st.border = Some((1.0, BORDER_SUBTLE));
        b.div_box(
            Some(true),
            Some(&sec_st),
            None,
            vec![
                label_text_semibold(b, crate::embedded::i18n::tr_settings_sync(), 15.0, TEXT_PRIMARY),
                sw_sync,
                sync_btns,
            ],
        )
    };

    let reset_section = {
        let mut row_st = Style::row();
        row_st.gap = Some(10.0);
        let reset_btns = b.div_box(
            Some(false),
            Some(&row_st),
            None,
            vec![
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_delete_cloud_settings(),
                    KEY_CLOUD_INFO,
                    "pv_cloud_del_settings",
                    BG_DANGER,
                ),
                build_styled_button(
                    b,
                    crate::embedded::i18n::tr_delete_cloud_account(),
                    KEY_CLOUD_INFO,
                    "pv_cloud_del_acct",
                    BG_DANGER,
                ),
            ],
        );
        let mut sec_st = Style::column();
        sec_st.gap = Some(10.0);
        sec_st.padding = Some([16.0, 18.0, 16.0, 18.0]);
        sec_st.radius = Some(8.0);
        sec_st.background = Some(BG_CARD);
        sec_st.border = Some((1.0, BORDER_SUBTLE));
        b.div_box(
            Some(true),
            Some(&sec_st),
            None,
            vec![
                label_text_semibold(b, crate::embedded::i18n::tr_reset_cloud_data(), 15.0, TEXT_PRIMARY),
                reset_btns,
            ],
        )
    };

    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(
        Some(true),
        Some(&col_st),
        None,
        vec![setup_section, sync_section, reset_section],
    )
}

pub(super) unsafe fn build_patch_helper_tab(b: &Builders) -> AnySlot {
    let prof = build::current();
    let info_card = build_card(
        b,
        crate::embedded::i18n::tr_patch_helper(),
        Some(SharedString::of(
            crate::embedded::i18n::tr_patch_helper_desc(),
        )),
        Vec::new(),
    );
    let dev_rva_str = prof
        .rva_developer_render
        .map(|r| format!("{r:#x}"))
        .unwrap_or_else(|| crate::embedded::i18n::tr_none().to_string());
    let hooks_body = format!(
        "— http_send ({:#x}) / gateway_send_text ({:#x}) / gateway_inflate ({:#x}) / gateway_frame ({:#x})\n— mana_set_global ({:#x}) / mana_theme_sync ({:#x})\n— settings_sidebar ({:#x})\n— settings_section ({:#x})\n— developer_render ({dev_rva_str})\n— settings_title ({:#x})",
        prof.http_send.rva,
        prof.gateway_send_text.rva,
        prof.gateway_inflate.rva,
        prof.gateway_frame.rva,
        prof.mana_set_global.rva,
        prof.mana_theme_sync.rva,
        prof.rva_list_call,
        prof.rva_settings_section,
        prof.rva_settings_title,
    );
    let hooks_card = build_card(
        b,
        crate::embedded::i18n::tr_active_hooks(),
        Some(SharedString::from_owned(crate::embedded::i18n::tr_patch_helper_target(
            prof.build.as_str(),
            &hooks_body,
        ))),
        Vec::new(),
    );
    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(Some(true), Some(&col_st), None, vec![info_card, hooks_card])
}

pub(super) unsafe fn build_backup_tab(b: &Builders) -> AnySlot {
    let json_len = host_state()
        .lock()
        .ok()
        .and_then(|h| serde_json::to_string(&h.config).ok())
        .map(|s| s.len())
        .unwrap_or(0);
    let warn_card = build_colored_card(
        b,
        crate::embedded::i18n::tr_warning(),
        Some(SharedString::of(crate::embedded::i18n::tr_backup_warning_desc())),
        BG_INFO_GREEN,
        BORDER_INFO_GREEN,
        Vec::new(),
    );
    let desc = crate::embedded::i18n::tr_backup_desc(json_len);
    let list_text = crate::embedded::i18n::tr_backup_list_text();

    let mut btn_row = Style::row();
    btn_row.gap = Some(10.0);
    let btns = b.div_box(
        Some(false),
        Some(&btn_row),
        None,
        vec![
            build_styled_button(
                b,
                crate::embedded::i18n::tr_import_settings(),
                KEY_BACKUP_IMPORT,
                "pv_backup_import",
                BG_ACCENT,
            ),
            build_styled_button(
                b,
                crate::embedded::i18n::tr_export_settings(),
                KEY_BACKUP_EXPORT,
                "pv_backup_export",
                BG_ACCENT,
            ),
        ],
    );

    let mut col_st = Style::column();
    col_st.gap = Some(12.0);
    b.div_box(
        Some(true),
        Some(&col_st),
        None,
        vec![
            warn_card,
            styled_text(b, SharedString::from_owned(desc), 13.0, TEXT_MUTED),
            label_text(b, crate::embedded::i18n::tr_settings_export_contains(), 13.0, TEXT_PRIMARY),
            label_text(b, list_text, 13.0, TEXT_MUTED),
            btns,
        ],
    )
}
