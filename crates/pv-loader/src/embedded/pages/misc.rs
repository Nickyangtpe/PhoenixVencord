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
        "Repo",
        Some(SharedString::from_owned(format!(
            "Nickyangtpe/PhoenixVencord — Native Rust/GPUI build (pv-loader / pv-proxy). Target client: Discord Phoenix {}.",
            prof.build.as_str()
        ))),
        Vec::new(),
    );
    let updates_card = build_card(
        b,
        "Updates",
        Some(SharedString::of(
            "Automatic JS-bundle hot-updating from upstream Vencord is not applicable on native Phoenix builds. Update by rebuilding or replacing the Beta package.",
        )),
        vec![build_styled_button(
            b,
            "Show Build Info",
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
            "Enable Cloud Integrations",
            Some("This will request authorization if you have not yet set up cloud integrations (not active in PhoenixVencord yet)."),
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
                label_text_semibold(b, "Cloud Integrations", 15.0, TEXT_PRIMARY),
                label_text(
                    b,
                    "Vencord comes with a cloud integration that adds goodies like settings sync across devices. It respects your privacy, and the source code is AGPL 3.0 licensed so you can host it yourself.",
                    13.0,
                    TEXT_MUTED,
                ),
                sw_cloud,
                label_text_semibold(b, "Backend URL", 13.0, TEXT_PRIMARY),
                backend_box,
                build_styled_button(
                    b,
                    "Reauthorise (Not yet active on Phoenix)",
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
            "Enable Settings Sync",
            Some("Save your Vencord settings to the cloud so you can easily keep them the same on all your devices."),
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
                    "Upload Settings",
                    KEY_TAB_BASE + VencordPage::Backup.number() as u64,
                    "pv_cloud_upload",
                    BG_SUCCESS,
                ),
                build_styled_button(
                    b,
                    "Download Settings",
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
                label_text_semibold(b, "Settings Sync", 15.0, TEXT_PRIMARY),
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
                    "Delete Settings from Cloud",
                    KEY_CLOUD_INFO,
                    "pv_cloud_del_settings",
                    BG_DANGER,
                ),
                build_styled_button(
                    b,
                    "Delete your Cloud Account",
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
                label_text_semibold(b, "Reset Cloud Data", 15.0, TEXT_PRIMARY),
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
        "Patch Helper",
        Some(SharedString::of(
            "Upstream Vencord webpack Patch Helper applies to JS bundles. On Discord Phoenix (native Rust + GPUI), PhoenixVencord uses RVA/prologue-verified native detours and REST/Gateway observers.",
        )),
        Vec::new(),
    );
    let dev_rva_str = prof
        .rva_developer_render
        .map(|r| format!("{r:#x}"))
        .unwrap_or_else(|| "none".to_string());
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
        "Active Native Hooks",
        Some(SharedString::from_owned(format!(
            "Target build: Discord Phoenix {}\n{hooks_body}",
            prof.build.as_str()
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
        "Warning",
        Some(SharedString::of(
            "Importing a settings file will overwrite your current settings.",
        )),
        BG_INFO_GREEN,
        BORDER_INFO_GREEN,
        Vec::new(),
    );
    let desc = format!(
        "You can import and export your Vencord settings as a JSON file. This allows you to easily transfer your settings to another device, or recover your settings after reinstalling Vencord or Discord.\nCurrent serialized PV_CONFIG size: {json_len} bytes."
    );
    let list_text = "— Custom QuickCSS\n— Theme Links\n— Plugin Settings";

    let mut btn_row = Style::row();
    btn_row.gap = Some(10.0);
    let btns = b.div_box(
        Some(false),
        Some(&btn_row),
        None,
        vec![
            build_styled_button(
                b,
                "Import Settings",
                KEY_BACKUP_IMPORT,
                "pv_backup_import",
                BG_ACCENT,
            ),
            build_styled_button(
                b,
                "Export Settings",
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
            label_text(b, "Settings Export contains:", 13.0, TEXT_PRIMARY),
            label_text(b, list_text, 13.0, TEXT_MUTED),
            btns,
        ],
    )
}
