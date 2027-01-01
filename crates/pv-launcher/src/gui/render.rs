//! GDI+ rendering for the PhoenixVencord installer GUI.

use super::gfx::{Canvas, RectF, ALIGN_CENTER, ALIGN_FAR, ALIGN_NEAR};
use super::i18n::Lang;
use super::log_store::{self, LogLevel};
use super::theme::{self, Palette};
use super::win32::*;
use super::{AppState, DialogKind, HitId};
use crate::{default_installed_dir, resolve_isolated_root, BundleStatus};

impl AppState {
    pub(super) fn render(&mut self, hdc: Hdc) {
        let p = self.palette();
        let Some(gdi) = self.gdi.as_ref() else {
            return;
        };
        let font_family = gdi.font_family();
        let cjk_font_family = gdi.cjk_font_family();
        let icon_bmp = gdi.icon_bmp;
        let discord_bmp = gdi.discord_bmp;
        let Some(canvas) = Canvas::from_hdc(hdc, font_family, cjk_font_family) else {
            return;
        };
        let w = self.width;
        let h = self.height;
        self.hits.clear();

        canvas.clear(p.bg1);

        let pad_x = 28.0;
        let pad_top = 22.0;
        let content_w = (w - pad_x * 2.0).max(200.0);
        let mut y = pad_top;

        let lang = self.lang;
        // 1. Header (translated from gui/gui.go header())
        let icon_sz = 60.0;
        canvas.draw_image(icon_bmp, RectF::new(pad_x, y, icon_sz, icon_sz));

        let title_x = pad_x + icon_sz + 16.0;
        let title_text = lang.window_title();
        let badge_text = lang.unofficial_badge();
        let badge_w = (canvas.measure_text_width(badge_text, 11.0, true) + 22.0).max(96.0);
        let lang_lbl = lang.native_name();
        let lang_w = (canvas.measure_text_width(lang_lbl, 12.0, true) + 38.0).max(88.0);
        let right_controls_w = 34.0 + 8.0 + lang_w + 12.0;

        canvas.draw_text(
            title_text,
            RectF::new(title_x, y - 2.0, content_w - icon_sz - badge_w - right_controls_w - 20.0, 40.0),
            32.0,
            true,
            p.purple,
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );

        let title_w = canvas.measure_text_width(title_text, 32.0, true);
        let badge_x = (title_x + title_w + 12.0).min(w - pad_x - badge_w - right_controls_w);
        let badge_rc = RectF::new(badge_x, y + 6.0, badge_w, 24.0);
        canvas.fill_round_rect(badge_rc, 6.0, p.bg_red);
        canvas.stroke_round_rect(badge_rc, 6.0, p.red.with_alpha(0.55), 1.0);
        canvas.draw_text(
            badge_text,
            badge_rc,
            11.0,
            true,
            p.red,
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );

        let meta_y = y + 40.0;
        let dest_str = default_installed_dir()
            .map(|d| d.display().to_string())
            .unwrap_or_else(|| "%LOCALAPPDATA%\\PhoenixVencord".into());
        let ver_str = crate::installer_version_label();
        let meta = lang.header_meta(&ver_str, &dest_str);
        canvas.draw_text(
            &meta,
            RectF::new(title_x, meta_y, content_w - icon_sz - 56.0, 20.0),
            13.0,
            false,
            p.grey2,
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );

        // Theme switcher button (top-right) & Language switcher button
        let sw_rc = RectF::new(w - pad_x - 34.0, y + 6.0, 34.0, 34.0);
        let sw_hover = self.is_hovered(&HitId::ThemeSwitcher);
        if sw_hover {
            canvas.fill_round_rect(sw_rc, 8.0, p.bg3);
        }
        canvas.draw_icon(
            "contrast",
            sw_rc.x + 6.0,
            sw_rc.y + 6.0,
            22.0,
            if sw_hover { p.fg1 } else { p.grey2 },
        );
        self.add_hit(HitId::ThemeSwitcher, sw_rc);

        let lang_rc = RectF::new(sw_rc.x - 8.0 - lang_w, y + 7.0, lang_w, 32.0);
        let lang_hover = self.is_hovered(&HitId::LangSwitcher);
        if lang_hover || self.lang_menu_open {
            canvas.fill_round_rect(lang_rc, 8.0, p.bg3);
        }
        canvas.stroke_round_rect(
            lang_rc,
            8.0,
            if self.lang_menu_open { p.purple } else { p.border },
            1.0,
        );
        canvas.draw_text(
            lang_lbl,
            RectF::new(lang_rc.x + 10.0, lang_rc.y, lang_rc.w - 30.0, lang_rc.h),
            12.0,
            true,
            if lang_hover || self.lang_menu_open { p.fg1 } else { p.grey2 },
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );
        canvas.draw_icon(
            if self.lang_menu_open {
                "expand_less"
            } else {
                "expand_more"
            },
            lang_rc.x + lang_rc.w - 22.0,
            lang_rc.y + 8.0,
            16.0,
            if lang_hover || self.lang_menu_open { p.fg1 } else { p.grey2 },
        );
        self.add_hit(HitId::LangSwitcher, lang_rc);

        y += icon_sz + 16.0;

        // Footer reserve
        let footer_h = 34.0;
        let footer_y = h - 22.0 - footer_h;

        // Action / Progress area height
        let bottom_panel_h = if self.busy() {
            if self.op_details_open {
                172.0
            } else {
                72.0
            }
        } else if self.active_tab == 0 && !self.installs.is_empty() {
            66.0
        } else {
            0.0
        };
        let list_bottom = footer_y - 14.0 - bottom_panel_h;

        if self.active_tab == 0 {
            // 2. Collapsible download notice (translated from gui/gui.go downloadNotice())
            let notice_h = if self.notice_open { 82.0 } else { 44.0 };
            let notice_rc = RectF::new(pad_x, y, content_w, notice_h);
            canvas.fill_round_rect(notice_rc, 10.0, p.bg_yellow);
            let trig_rc = RectF::new(pad_x, y, content_w, 44.0);
            if self.is_hovered(&HitId::NoticeToggle) {
                canvas.fill_round_rect(trig_rc, 10.0, p.yellow.with_alpha(0.08));
            }
            canvas.draw_icon("warning", pad_x + 16.0, y + 11.0, 22.0, p.yellow);
            canvas.draw_text(
                lang.notice_title(),
                RectF::new(pad_x + 48.0, y, content_w - 92.0, 44.0),
                14.0,
                true,
                p.yellow,
                ALIGN_NEAR,
                ALIGN_CENTER,
                true,
            );
            canvas.draw_icon(
                if self.notice_open { "expand_less" } else { "expand_more" },
                pad_x + content_w - 38.0,
                y + 11.0,
                22.0,
                p.yellow,
            );
            if self.notice_open {
                canvas.draw_text(
                    lang.notice_body(),
                    RectF::new(pad_x + 16.0, y + 44.0, content_w - 32.0, 28.0),
                    13.0,
                    false,
                    p.fg0,
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    true,
                );
            }
            self.add_hit(HitId::NoticeToggle, trig_rc);
            y += notice_h + 16.0;

            // 3. List header (translated from gui/installs.go listHeader())
            let hdr_h = 38.0;
            canvas.draw_text(
                lang.select_install_heading(),
                RectF::new(pad_x, y, 360.0, hdr_h),
                21.0,
                true,
                p.fg1,
                ALIGN_NEAR,
                ALIGN_CENTER,
                true,
            );

            let ref_lbl = lang.refresh();
            let ref_w = Self::measure_icon_button_w(&canvas, ref_lbl, 112.0);
            let ref_rc = RectF::new(pad_x + content_w - ref_w, y, ref_w, 38.0);
            self.draw_icon_button(&canvas, &p, ref_rc, "refresh", ref_lbl, &HitId::Refresh, false);
            let add_lbl = lang.add_custom_install();
            let add_w = Self::measure_icon_button_w(&canvas, add_lbl, 186.0);
            let add_rc = RectF::new(ref_rc.x - 10.0 - add_w, y, add_w, 38.0);
            self.draw_icon_button(
                &canvas,
                &p,
                add_rc,
                "add",
                add_lbl,
                &HitId::AddCustom,
                false,
            );
            y += hdr_h + 12.0;

            // 4. Install list (translated from gui/installs.go installList/installRow)
            let list_rc = RectF::new(pad_x, y, content_w, (list_bottom - y).max(70.0));
            canvas.set_clip(list_rc);
            if self.installs.is_empty() {
                canvas.draw_text(
                    lang.no_installs_found(),
                    RectF::new(list_rc.x, list_rc.y + 12.0, list_rc.w, 40.0),
                    15.5,
                    false,
                    p.grey2,
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    false,
                );
            } else {
                let row_h = 72.0;
                let row_gap = 6.0;
                let mut row_hits: Vec<(HitId, RectF)> = Vec::new();
                for (idx, entry) in self.installs.iter().enumerate() {
                    let ry = list_rc.y + (idx as f32) * (row_h + row_gap) - self.scroll_y;
                    let r_rc = RectF::new(list_rc.x, ry, list_rc.w, row_h);
                    if ry + row_h < list_rc.y || ry > list_rc.y + list_rc.h {
                        continue;
                    }
                    let selected = idx == self.selected;
                    let hovered = self.is_hovered(&HitId::InstallRow(idx))
                        || self.is_hovered(&HitId::InstallRemove(idx));
                    if selected {
                        canvas.fill_round_rect(r_rc, 7.0, p.purple.with_alpha(0.11));
                    } else if hovered {
                        canvas.fill_round_rect(r_rc, 7.0, p.bg_current);
                    }
                    if selected {
                        let bar = RectF::new(r_rc.x + 4.0, r_rc.y + 14.0, 4.0, row_h - 28.0);
                        canvas.fill_round_rect(bar, 2.0, p.purple);
                    }
                    // Discord icon
                    canvas.draw_image(
                        discord_bmp,
                        RectF::new(r_rc.x + 22.0, r_rc.y + (row_h - 38.0) * 0.5, 38.0, 38.0),
                    );
                    let right_pad = 46.0;
                    let tx = r_rc.x + 74.0;
                    let status_w = 210.0;
                    let tw = (r_rc.w - 74.0 - status_w - right_pad - 6.0).max(80.0);
                    let name_w = canvas.measure_text_width(&entry.name, 16.5, true);
                    let running_reserve = if entry.is_running { 76.0 } else { 0.0 };
                    let title_max_w = (tw - running_reserve).max(80.0);

                    canvas.draw_text(
                        &entry.name,
                        RectF::new(tx, r_rc.y + 12.0, title_max_w, 24.0),
                        16.5,
                        true,
                        p.fg1,
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );
                    if entry.is_running {
                        let rx = tx + name_w.min(title_max_w) + 12.0;
                        canvas.fill_circle(rx, r_rc.y + 24.0, 3.5, p.green);
                        canvas.draw_text(
                            lang.running(),
                            RectF::new(rx + 8.0, r_rc.y + 14.0, 68.0, 20.0),
                            12.5,
                            false,
                            p.grey2,
                            ALIGN_NEAR,
                            ALIGN_CENTER,
                            true,
                        );
                    }
                    canvas.draw_text(
                        &entry.exe.to_string_lossy(),
                        RectF::new(tx, r_rc.y + 39.0, tw, 20.0),
                        13.0,
                        false,
                        p.grey2,
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );

                    // Status badge on right
                    let status_right = r_rc.x + r_rc.w - right_pad;
                    let sx = status_right - status_w;
                    match &entry.bundle_status {
                        BundleStatus::UpToDate { .. } => {
                            let lbl = if entry.is_local {
                                lang.status_isolated()
                            } else {
                                lang.status_up_to_date()
                            };
                            let lbl_w = canvas.measure_text_width(lbl, 13.5, false);
                            let icon_x = (status_right - lbl_w - 24.0).max(sx);
                            canvas.draw_icon("check_circle", icon_x, r_rc.y + 27.0, 18.0, p.green);
                            canvas.draw_text(
                                lbl,
                                RectF::new(icon_x + 24.0, r_rc.y, status_right - (icon_x + 24.0), row_h),
                                13.5,
                                false,
                                p.green,
                                ALIGN_NEAR,
                                ALIGN_CENTER,
                                true,
                            );
                        }
                        BundleStatus::UpdateAvailable { .. } => {
                            let lbl = lang.status_update_available();
                            let lbl_w = canvas.measure_text_width(lbl, 13.5, false);
                            let icon_x = (status_right - lbl_w - 24.0).max(sx);
                            canvas.draw_icon("file_download", icon_x, r_rc.y + 27.0, 18.0, p.blue);
                            canvas.draw_text(
                                lbl,
                                RectF::new(icon_x + 24.0, r_rc.y, status_right - (icon_x + 24.0), row_h),
                                13.5,
                                false,
                                p.blue,
                                ALIGN_NEAR,
                                ALIGN_CENTER,
                                true,
                            );
                        }
                        BundleStatus::DowngradeAvailable { .. } => {
                            let lbl = lang.status_downgrade_available();
                            let lbl_w = canvas.measure_text_width(lbl, 13.5, false);
                            let icon_x = (status_right - lbl_w - 24.0).max(sx);
                            canvas.draw_icon("warning", icon_x, r_rc.y + 27.0, 18.0, p.yellow);
                            canvas.draw_text(
                                lbl,
                                RectF::new(icon_x + 24.0, r_rc.y, status_right - (icon_x + 24.0), row_h),
                                13.5,
                                false,
                                p.yellow,
                                ALIGN_NEAR,
                                ALIGN_CENTER,
                                true,
                            );
                        }
                        BundleStatus::NeedsRepair { .. } => {
                            let lbl = lang.status_needs_repair();
                            let lbl_w = canvas.measure_text_width(lbl, 13.5, false);
                            let icon_x = (status_right - lbl_w - 24.0).max(sx);
                            canvas.draw_icon("warning", icon_x, r_rc.y + 27.0, 18.0, p.yellow);
                            canvas.draw_text(
                                lbl,
                                RectF::new(icon_x + 24.0, r_rc.y, status_right - (icon_x + 24.0), row_h),
                                13.5,
                                false,
                                p.yellow,
                                ALIGN_NEAR,
                                ALIGN_CENTER,
                                true,
                            );
                        }
                        BundleStatus::NotInstalled => {
                            if entry.is_local {
                                canvas.draw_text(
                                    lang.status_isolated(),
                                    RectF::new(sx, r_rc.y, status_w, row_h),
                                    13.5,
                                    false,
                                    p.blue,
                                    ALIGN_FAR,
                                    ALIGN_CENTER,
                                    true,
                                );
                            } else {
                                canvas.draw_text(
                                    lang.status_not_installed(),
                                    RectF::new(sx, r_rc.y, status_w, row_h),
                                    13.5,
                                    false,
                                    p.grey2,
                                    ALIGN_FAR,
                                    ALIGN_CENTER,
                                    true,
                                );
                            }
                        }
                    }

                    let rm_sz = 28.0;
                    let rm_rc = RectF::new(
                        r_rc.x + r_rc.w - 10.0 - rm_sz,
                        r_rc.y + (row_h - rm_sz) * 0.5,
                        rm_sz,
                        rm_sz,
                    );
                    let rm_hovered = self.is_hovered(&HitId::InstallRemove(idx));
                    if rm_hovered {
                        canvas.fill_round_rect(rm_rc, 6.0, p.red.with_alpha(0.18));
                    }
                    canvas.draw_icon(
                        "close",
                        rm_rc.x + (rm_sz - 15.0) * 0.5,
                        rm_rc.y + (rm_sz - 15.0) * 0.5,
                        15.0,
                        if rm_hovered { p.red } else { p.grey2 },
                    );

                    if !self.busy() && self.dialog.is_none() {
                        row_hits.push((HitId::InstallRow(idx), r_rc));
                        row_hits.push((HitId::InstallRemove(idx), rm_rc));
                    }
                }
                for (id, rc) in row_hits {
                    self.add_hit(id, rc);
                }
            }
            canvas.reset_clip();
        } else {
            // Logs Tab (translated from gui/logs.go logView())
            let hdr_h = 38.0;
            canvas.draw_text(
                lang.session_logs(),
                RectF::new(pad_x, y, 300.0, hdr_h),
                21.0,
                true,
                p.fg1,
                ALIGN_NEAR,
                ALIGN_CENTER,
                true,
            );
            let copy_lbl = lang.copy_logs();
            let copy_w = Self::measure_icon_button_w(&canvas, copy_lbl, 132.0);
            let copy_rc = RectF::new(pad_x + content_w - copy_w, y, copy_w, 38.0);
            self.draw_icon_button(
                &canvas,
                &p,
                copy_rc,
                "content_copy",
                copy_lbl,
                &HitId::LogCopy,
                false,
            );
            y += hdr_h + 12.0;

            let log_box = RectF::new(pad_x, y, content_w, (footer_y - 14.0 - y).max(120.0));
            canvas.fill_round_rect(log_box, 10.0, p.bg0);
            let entries = log_store::snapshot();
            canvas.set_clip(RectF::new(
                log_box.x + 8.0,
                log_box.y + 8.0,
                log_box.w - 16.0,
                log_box.h - 16.0,
            ));
            let line_h = 22.0;
            let total_h = (entries.len() as f32) * line_h;
            let max_scroll = (total_h - (log_box.h - 20.0)).max(0.0);
            let scroll = self.log_scroll_y.clamp(0.0, max_scroll);
            self.log_scroll_y = scroll;
            for (i, e) in entries.iter().enumerate() {
                let ly = log_box.y + 10.0 + (i as f32) * line_h - scroll;
                if ly + line_h < log_box.y || ly > log_box.y + log_box.h {
                    continue;
                }
                let lvl_color = match e.level {
                    LogLevel::Info => p.green,
                    LogLevel::Warn => p.yellow,
                    LogLevel::Error => p.red,
                };
                canvas.draw_text(
                    &e.time,
                    RectF::new(log_box.x + 14.0, ly, 78.0, line_h),
                    13.0,
                    false,
                    p.grey2,
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    true,
                );
                canvas.draw_text(
                    e.level.label(),
                    RectF::new(log_box.x + 96.0, ly, 50.0, line_h),
                    13.0,
                    true,
                    lvl_color,
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    true,
                );
                canvas.draw_text(
                    e.category,
                    RectF::new(log_box.x + 150.0, ly, 68.0, line_h),
                    13.0,
                    true,
                    p.blue,
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    true,
                );
                canvas.draw_text(
                    &e.message,
                    RectF::new(log_box.x + 224.0, ly, log_box.w - 240.0, line_h),
                    13.0,
                    false,
                    p.fg0,
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    true,
                );
            }
            canvas.reset_clip();
        }

        // 5. Action Bar or Progress Panel (translated from gui/actions.go & gui/progress.go)
        if let Some(stage) = self.op_stage.clone() {
            let py = footer_y - 12.0 - bottom_panel_h;
            canvas.draw_spinner(
                pad_x + 12.0,
                py + 18.0,
                9.5,
                self.spinner_angle,
                p.bg3,
                p.purple,
            );
            canvas.draw_text(
                &stage,
                RectF::new(pad_x + 32.0, py + 4.0, content_w - 180.0, 28.0),
                16.0,
                true,
                p.fg1,
                ALIGN_NEAR,
                ALIGN_CENTER,
                true,
            );
            let det_lbl = if self.op_details_open {
                lang.hide_details()
            } else {
                lang.show_details()
            };
            let det_w = (canvas.measure_text_width(det_lbl, 13.5, false) + 16.0).max(120.0);
            let det_rc = RectF::new(pad_x, py + 36.0, det_w, 26.0);
            canvas.draw_text(
                det_lbl,
                det_rc,
                13.5,
                false,
                if self.is_hovered(&HitId::OpDetailsToggle) {
                    p.purple
                } else {
                    p.blue
                },
                ALIGN_NEAR,
                ALIGN_CENTER,
                true,
            );
            self.add_hit(HitId::OpDetailsToggle, det_rc);
            if self.op_details_open {
                let box_rc = RectF::new(pad_x, py + 66.0, content_w, 96.0);
                canvas.fill_round_rect(box_rc, 8.0, p.bg0);
                let lines: Vec<String> = log_store::since(self.op_log_start)
                    .into_iter()
                    .rev()
                    .take(4)
                    .rev()
                    .map(|e| e.format_line())
                    .collect();
                for (i, line) in lines.iter().enumerate() {
                    canvas.draw_text(
                        line,
                        RectF::new(
                            box_rc.x + 10.0,
                            box_rc.y + 8.0 + (i as f32) * 20.0,
                            box_rc.w - 20.0,
                            20.0,
                        ),
                        12.5,
                        false,
                        p.fg0,
                        ALIGN_NEAR,
                        ALIGN_CENTER,
                        true,
                    );
                }
            }
        } else if self.active_tab == 0 && !self.installs.is_empty() {
            let ay = footer_y - 14.0 - 48.0;
            canvas.fill_rect(RectF::new(pad_x, ay - 10.0, content_w, 1.0), p.separator);
            let sel_entry = self.installs.get(self.selected);
            let sel_installed = sel_entry.is_some_and(|e| e.is_installed);
            let sel_local = sel_entry.is_some_and(|e| e.is_local);
            let sel_status = sel_entry.map(|e| e.bundle_status.clone()).unwrap_or(BundleStatus::NotInstalled);
            let sel_deletable_isolated = sel_entry
                .filter(|e| e.is_local)
                .and_then(|e| resolve_isolated_root(&e.exe))
                .is_some();
            let mut ax = pad_x;
            match sel_status {
                BundleStatus::NotInstalled => {
                    let lbl = lang.install_btn();
                    let w = Self::measure_filled_button_w(&canvas, lbl, true, 180.0);
                    let rc = RectF::new(ax, ay, w, 48.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        rc,
                        "file_download",
                        lbl,
                        p.green,
                        &HitId::ActionPrimary,
                    );
                    ax += rc.w + 10.0;
                }
                BundleStatus::UpdateAvailable { .. } => {
                    let upd_lbl = lang.update_btn();
                    let upd_w = Self::measure_filled_button_w(&canvas, upd_lbl, true, 118.0);
                    let upd_rc = RectF::new(ax, ay, upd_w, 48.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        upd_rc,
                        "file_download",
                        upd_lbl,
                        p.blue,
                        &HitId::ActionUpdate,
                    );
                    ax += upd_rc.w + 10.0;

                    let rep_lbl = lang.repair_short_btn();
                    let rep_w = Self::measure_icon_button_w(&canvas, rep_lbl, 108.0);
                    let rep_rc = RectF::new(ax, ay, rep_w, 48.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        rep_rc,
                        "build",
                        rep_lbl,
                        &HitId::ActionRepair,
                        false,
                    );
                    ax += rep_rc.w + 10.0;
                }
                BundleStatus::DowngradeAvailable { .. } => {
                    let dn_lbl = lang.downgrade_btn();
                    let dn_w = Self::measure_filled_button_w(&canvas, dn_lbl, true, 118.0);
                    let dn_rc = RectF::new(ax, ay, dn_w, 48.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        dn_rc,
                        "warning",
                        dn_lbl,
                        p.yellow,
                        &HitId::ActionDowngrade,
                    );
                    ax += dn_rc.w + 10.0;

                    let rep_lbl = lang.repair_short_btn();
                    let rep_w = Self::measure_icon_button_w(&canvas, rep_lbl, 108.0);
                    let rep_rc = RectF::new(ax, ay, rep_w, 48.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        rep_rc,
                        "build",
                        rep_lbl,
                        &HitId::ActionRepair,
                        false,
                    );
                    ax += rep_rc.w + 10.0;
                }
                BundleStatus::NeedsRepair { .. } => {
                    let rep_lbl = lang.repair_short_btn();
                    let rep_w = Self::measure_filled_button_w(&canvas, rep_lbl, true, 118.0);
                    let rep_rc = RectF::new(ax, ay, rep_w, 48.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        rep_rc,
                        "build",
                        rep_lbl,
                        p.yellow,
                        &HitId::ActionRepair,
                    );
                    ax += rep_rc.w + 10.0;

                    let upd_lbl = lang.update_btn();
                    let upd_w = Self::measure_icon_button_w(&canvas, upd_lbl, 108.0);
                    let upd_rc = RectF::new(ax, ay, upd_w, 48.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        upd_rc,
                        "file_download",
                        upd_lbl,
                        &HitId::ActionUpdate,
                        false,
                    );
                    ax += upd_rc.w + 10.0;
                }
                BundleStatus::UpToDate { .. } => {
                    let rep_lbl = lang.repair_short_btn();
                    let rep_w = Self::measure_filled_button_w(&canvas, rep_lbl, true, 112.0);
                    let rep_rc = RectF::new(ax, ay, rep_w, 48.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        rep_rc,
                        "build",
                        rep_lbl,
                        p.green,
                        &HitId::ActionRepair,
                    );
                    ax += rep_rc.w + 10.0;

                    let upd_lbl = lang.update_btn();
                    let upd_w = Self::measure_icon_button_w(&canvas, upd_lbl, 108.0);
                    let upd_rc = RectF::new(ax, ay, upd_w, 48.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        upd_rc,
                        "file_download",
                        upd_lbl,
                        &HitId::ActionUpdate,
                        false,
                    );
                    ax += upd_rc.w + 10.0;
                }
            }
            if sel_installed && !sel_local {
                let un_lbl = lang.uninstall_btn();
                let un_w = (canvas.measure_text_width(un_lbl, 15.0, true) + 56.0).max(114.0);
                let un_rc = RectF::new(ax, ay, un_w, 48.0);
                self.draw_danger_button(
                    &canvas,
                    &p,
                    un_rc,
                    "delete",
                    un_lbl,
                    &HitId::ActionUninstall,
                );
                ax += un_rc.w + 10.0;
            }
            if sel_local && sel_deletable_isolated {
                let del_lbl = lang.delete_isolated_btn();
                let del_w = (canvas.measure_text_width(del_lbl, 15.0, true) + 56.0).max(126.0);
                let del_rc = RectF::new(ax, ay, del_w, 48.0);
                self.draw_danger_button(
                    &canvas,
                    &p,
                    del_rc,
                    "delete",
                    del_lbl,
                    &HitId::ActionDeleteIsolated,
                );
                ax += del_rc.w + 10.0;
            }
            let _ = ax;
            let launch_lbl = lang.launch_btn();
            let launch_w = Self::measure_icon_button_w(&canvas, launch_lbl, 110.0);
            let launch_rc = RectF::new(pad_x + content_w - launch_w, ay, launch_w, 48.0);
            let iso_lbl = lang.create_isolated_btn();
            let iso_w = Self::measure_icon_button_w(&canvas, iso_lbl, 126.0);
            let iso_rc = RectF::new(launch_rc.x - 10.0 - iso_w, ay, iso_w, 48.0);
            self.draw_icon_button(
                &canvas,
                &p,
                iso_rc,
                "add",
                iso_lbl,
                &HitId::ActionCreateIsolated,
                false,
            );
            self.draw_icon_button(
                &canvas,
                &p,
                launch_rc,
                "play",
                launch_lbl,
                &HitId::ActionLaunch,
                false,
            );
        }

        // 6. Footer (translated from gui/gui.go footer())
        let f_repo = RectF::new(pad_x, footer_y, 76.0, footer_h);
        self.draw_link(&canvas, &p, f_repo, "GitHub", &HitId::FooterRepo);
        canvas.draw_text(
            "|",
            RectF::new(f_repo.x + f_repo.w + 2.0, footer_y, 12.0, footer_h),
            13.5,
            false,
            p.grey0,
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );
        let f_sup = RectF::new(f_repo.x + f_repo.w + 18.0, footer_y, 118.0, footer_h);
        self.draw_link(&canvas, &p, f_sup, "Vencord.dev", &HitId::FooterSupport);

        // Right-aligned tabs & data folder
        let logs_lbl = lang.tab_logs();
        let logs_w = (canvas.measure_text_width(logs_lbl, 13.5, true) + 22.0).max(58.0);
        let logs_rc = RectF::new(pad_x + content_w - logs_w, footer_y, logs_w, footer_h);
        self.draw_tab(&canvas, &p, logs_rc, logs_lbl, self.active_tab == 1, &HitId::TabLogs);
        let inst_lbl = lang.tab_installs();
        let inst_w = (canvas.measure_text_width(inst_lbl, 13.5, true) + 22.0).max(66.0);
        let inst_rc = RectF::new(logs_rc.x - 4.0 - inst_w, footer_y, inst_w, footer_h);
        self.draw_tab(
            &canvas,
            &p,
            inst_rc,
            inst_lbl,
            self.active_tab == 0,
            &HitId::TabInstalls,
        );
        canvas.draw_text(
            "|",
            RectF::new(inst_rc.x - 16.0, footer_y, 12.0, footer_h),
            13.5,
            false,
            p.grey0,
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );
        let data_lbl = lang.install_folder();
        let data_w = (canvas.measure_text_width(data_lbl, 13.5, false) + 42.0).max(120.0);
        let data_rc = RectF::new(inst_rc.x - 20.0 - data_w, footer_y, data_w, footer_h);
        if self.is_hovered(&HitId::FooterDataDir) {
            canvas.fill_round_rect(data_rc, 6.0, p.blue.with_alpha(0.14));
        }
        canvas.draw_icon("folder_open", data_rc.x + 8.0, data_rc.y + 8.0, 17.0, p.blue);
        canvas.draw_text(
            data_lbl,
            RectF::new(data_rc.x + 30.0, data_rc.y, data_rc.w - 32.0, data_rc.h),
            13.5,
            false,
            p.blue,
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );
        self.add_hit(HitId::FooterDataDir, data_rc);

        // Toast notification
        if let Some((ref msg, _)) = self.toast {
            let tw = (canvas.measure_text_width(msg, 13.5, true) + 36.0).clamp(180.0, 520.0);
            let tx = (w - tw) * 0.5;
            let ty = footer_y - 52.0;
            let trc = RectF::new(tx, ty, tw, 36.0);
            canvas.fill_round_rect(trc, 8.0, p.bg0);
            canvas.stroke_round_rect(trc, 8.0, p.border, 1.0);
            canvas.draw_text(
                msg,
                trc,
                13.5,
                true,
                p.fg1,
                ALIGN_CENTER,
                ALIGN_CENTER,
                true,
            );
        }

        // Language dropdown menu overlay
        if self.lang_menu_open && self.dialog.is_none() {
            let item_h = 30.0;
            let menu_pad = 6.0;
            let max_item_w = Lang::ALL
                .iter()
                .map(|l| canvas.measure_text_width(l.native_name(), 12.5, *l == lang))
                .fold(0.0f32, f32::max);
            let menu_w = (max_item_w + 46.0).max(lang_w).max(148.0);
            let menu_h = menu_pad * 2.0 + (Lang::ALL.len() as f32) * item_h;
            let menu_x = (lang_rc.x + lang_rc.w - menu_w).max(pad_x);
            let menu_y = lang_rc.y + lang_rc.h + 4.0;
            let menu_rc = RectF::new(menu_x, menu_y, menu_w, menu_h);
            canvas.fill_round_rect(menu_rc, 10.0, p.bg_current);
            canvas.stroke_round_rect(menu_rc, 10.0, p.border, 1.0);
            for (idx, &opt) in Lang::ALL.iter().enumerate() {
                let iy = menu_y + menu_pad + (idx as f32) * item_h;
                let item_rc = RectF::new(menu_x + 4.0, iy, menu_w - 8.0, item_h);
                let opt_id = HitId::LangOption(opt);
                let active = opt == lang;
                let hovered = self.is_hovered(&opt_id);
                if active {
                    canvas.fill_round_rect(item_rc, 6.0, p.purple.with_alpha(0.18));
                } else if hovered {
                    canvas.fill_round_rect(item_rc, 6.0, p.bg3);
                }
                canvas.draw_text(
                    opt.native_name(),
                    RectF::new(item_rc.x + 10.0, item_rc.y, item_rc.w - 32.0, item_rc.h),
                    12.5,
                    active,
                    if active { p.purple } else { p.fg1 },
                    ALIGN_NEAR,
                    ALIGN_CENTER,
                    true,
                );
                if active {
                    canvas.draw_icon(
                        "check_circle",
                        item_rc.x + item_rc.w - 22.0,
                        item_rc.y + (item_h - 14.0) * 0.5,
                        14.0,
                        p.purple,
                    );
                }
                self.add_hit(opt_id, item_rc);
            }
        }

        // Modal dialog overlay (translated from gui/dialogs.go showDialog())
        if let Some(ref dlg) = self.dialog.clone() {
            self.hits.clear();
            canvas.fill_rect(RectF::new(0.0, 0.0, w, h), theme::Rgba::rgba(0, 0, 0, 130));
            let title_icon = if dlg.is_error {
                Some("error")
            } else if dlg.is_success {
                Some("check_circle")
            } else if dlg.kind == DialogKind::PickInstallPath {
                Some("folder_open")
            } else if dlg.kind != DialogKind::Info {
                Some("warning")
            } else {
                None
            };
            let title_w = canvas.measure_text_width(&dlg.title, 22.0, true)
                + if title_icon.is_some() { 36.0 } else { 0.0 }
                + 52.0;
            let pick_cands = if dlg.kind == DialogKind::PickInstallPath {
                self.available_scanned_candidates()
            } else {
                Vec::new()
            };
            let btn_row_w = match dlg.kind {
                DialogKind::ConfirmCloseDiscord => {
                    Self::measure_filled_button_w(&canvas, lang.close_discord_continue_btn(), false, 180.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.cancel(), 96.0)
                        + 52.0
                }
                DialogKind::ConfirmRestoreNonPhoenix => {
                    Self::measure_filled_button_w(&canvas, lang.restore_non_phoenix_btn(), false, 160.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.keep_phoenix_btn(), 130.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.cancel(), 96.0)
                        + 52.0
                }
                DialogKind::ConfirmCreateIsolated => {
                    Self::measure_filled_button_w(&canvas, lang.use_default_folder_btn(), false, 150.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.choose_folder_btn(), 140.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.cancel(), 96.0)
                        + 52.0
                }
                DialogKind::ConfirmDeleteIsolated => {
                    Self::measure_filled_button_w(&canvas, lang.delete_btn(), false, 130.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.cancel(), 96.0)
                        + 52.0
                }
                DialogKind::PickInstallPath => {
                    let mut w_sum = Self::measure_filled_button_w(&canvas, lang.browse_manual_btn(), false, 140.0)
                        + 10.0
                        + Self::measure_icon_button_w(&canvas, lang.cancel(), 96.0)
                        + 52.0;
                    if !self.hidden_paths.is_empty() {
                        w_sum += Self::measure_icon_button_w(&canvas, lang.show_all_hidden_btn(), 120.0) + 10.0;
                    }
                    w_sum
                }
                DialogKind::Info => {
                    let ok_w = Self::measure_filled_button_w(&canvas, lang.ok(), false, 100.0);
                    if dlg.details.is_empty() {
                        ok_w + 52.0
                    } else {
                        ok_w + 10.0 + Self::measure_icon_button_w(&canvas, lang.copy_details(), 140.0) + 52.0
                    }
                }
            };
            let dw = if dlg.kind == DialogKind::PickInstallPath {
                (w - 80.0).clamp(520.0, 680.0).max(title_w.min(w - 40.0)).max(btn_row_w.min(w - 40.0))
            } else {
                (w - 80.0).clamp(360.0, 680.0).max(title_w.min(w - 40.0)).max(btn_row_w.min(w - 40.0))
            };
            let dh = if dlg.kind == DialogKind::PickInstallPath {
                let shown = pick_cands.len().min(5);
                let list_h = if shown == 0 { 68.0 } else { (shown as f32) * 56.0 + 12.0 };
                (170.0 + list_h).min(h - 48.0)
            } else if dlg.details.is_empty() {
                226.0
            } else {
                324.0
            };
            let dx = (w - dw) * 0.5;
            let dy = (h - dh) * 0.5;
            let drc = RectF::new(dx, dy, dw, dh);
            canvas.fill_round_rect(drc, 14.0, p.bg_current);
            canvas.stroke_round_rect(drc, 14.0, p.border, 1.0);

            let title_color = if dlg.is_error {
                p.red
            } else if dlg.is_success {
                p.green
            } else if dlg.kind == DialogKind::PickInstallPath || dlg.kind == DialogKind::Info {
                p.purple
            } else {
                p.yellow
            };
            let mut tx = dx + 26.0;
            if let Some(ic) = title_icon {
                canvas.draw_icon(ic, tx, dy + 24.0, 26.0, title_color);
                tx += 36.0;
            }
            canvas.draw_text(
                &dlg.title,
                RectF::new(tx, dy + 20.0, dw - (tx - dx) - 24.0, 34.0),
                22.0,
                true,
                title_color,
                ALIGN_NEAR,
                ALIGN_CENTER,
                true,
            );
            canvas.draw_text(
                &dlg.message,
                RectF::new(dx + 26.0, dy + 66.0, dw - 52.0, 72.0),
                14.5,
                false,
                p.fg0,
                ALIGN_NEAR,
                ALIGN_NEAR,
                false,
            );
            if !dlg.details.is_empty() {
                let det_box = RectF::new(dx + 26.0, dy + 136.0, dw - 52.0, 96.0);
                canvas.fill_round_rect(det_box, 10.0, p.bg0);
                canvas.stroke_round_rect(det_box, 10.0, p.separator, 1.0);
                canvas.draw_text(
                    &dlg.details,
                    RectF::new(det_box.x + 12.0, det_box.y + 10.0, det_box.w - 24.0, det_box.h - 20.0),
                    12.5,
                    false,
                    p.fg1,
                    ALIGN_NEAR,
                    ALIGN_NEAR,
                    false,
                );
            }
            match dlg.kind {
                DialogKind::ConfirmCloseDiscord => {
                    let close_lbl = lang.close_discord_continue_btn();
                    let close_w = Self::measure_filled_button_w(&canvas, close_lbl, false, 180.0);
                    let close_rc = RectF::new(dx + 26.0, dy + dh - 60.0, close_w, 40.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        close_rc,
                        "",
                        close_lbl,
                        p.yellow,
                        &HitId::DialogConfirmClose,
                    );
                    let cancel_lbl = lang.cancel();
                    let cancel_w = Self::measure_icon_button_w(&canvas, cancel_lbl, 96.0);
                    let cancel_rc = RectF::new(close_rc.x + close_rc.w + 10.0, close_rc.y, cancel_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        cancel_rc,
                        "close",
                        cancel_lbl,
                        &HitId::DialogCancel,
                        false,
                    );
                }
                DialogKind::ConfirmRestoreNonPhoenix => {
                    let restore_lbl = lang.restore_non_phoenix_btn();
                    let restore_w = Self::measure_filled_button_w(&canvas, restore_lbl, false, 160.0);
                    let restore_rc = RectF::new(dx + 26.0, dy + dh - 60.0, restore_w, 40.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        restore_rc,
                        "",
                        restore_lbl,
                        p.yellow,
                        &HitId::DialogUninstallRestore,
                    );
                    let keep_lbl = lang.keep_phoenix_btn();
                    let keep_w = Self::measure_icon_button_w(&canvas, keep_lbl, 130.0);
                    let keep_rc = RectF::new(restore_rc.x + restore_rc.w + 10.0, restore_rc.y, keep_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        keep_rc,
                        "delete",
                        keep_lbl,
                        &HitId::DialogUninstallKeepPhoenix,
                        false,
                    );
                    let cancel_lbl = lang.cancel();
                    let cancel_w = Self::measure_icon_button_w(&canvas, cancel_lbl, 96.0);
                    let cancel_rc = RectF::new(keep_rc.x + keep_rc.w + 10.0, restore_rc.y, cancel_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        cancel_rc,
                        "close",
                        cancel_lbl,
                        &HitId::DialogCancel,
                        false,
                    );
                }
                DialogKind::ConfirmCreateIsolated => {
                    let def_lbl = lang.use_default_folder_btn();
                    let def_w = Self::measure_filled_button_w(&canvas, def_lbl, false, 150.0);
                    let def_rc = RectF::new(dx + 26.0, dy + dh - 60.0, def_w, 40.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        def_rc,
                        "",
                        def_lbl,
                        p.green,
                        &HitId::DialogCreateIsoDefault,
                    );
                    let pick_lbl = lang.choose_folder_btn();
                    let pick_w = Self::measure_icon_button_w(&canvas, pick_lbl, 140.0);
                    let pick_rc = RectF::new(def_rc.x + def_rc.w + 10.0, def_rc.y, pick_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        pick_rc,
                        "folder_open",
                        pick_lbl,
                        &HitId::DialogCreateIsoCustom,
                        false,
                    );
                    let cancel_lbl = lang.cancel();
                    let cancel_w = Self::measure_icon_button_w(&canvas, cancel_lbl, 96.0);
                    let cancel_rc = RectF::new(pick_rc.x + pick_rc.w + 10.0, def_rc.y, cancel_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        cancel_rc,
                        "close",
                        cancel_lbl,
                        &HitId::DialogCancel,
                        false,
                    );
                }
                DialogKind::ConfirmDeleteIsolated => {
                    let del_lbl = lang.delete_btn();
                    let del_w = Self::measure_filled_button_w(&canvas, del_lbl, false, 130.0);
                    let del_rc = RectF::new(dx + 26.0, dy + dh - 60.0, del_w, 40.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        del_rc,
                        "",
                        del_lbl,
                        p.red,
                        &HitId::DialogDeleteIsolatedConfirm,
                    );
                    let cancel_lbl = lang.cancel();
                    let cancel_w = Self::measure_icon_button_w(&canvas, cancel_lbl, 96.0);
                    let cancel_rc = RectF::new(del_rc.x + del_rc.w + 10.0, del_rc.y, cancel_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        cancel_rc,
                        "close",
                        cancel_lbl,
                        &HitId::DialogCancel,
                        false,
                    );
                }
                DialogKind::PickInstallPath => {
                    let list_x = dx + 26.0;
                    let list_y = dy + 114.0;
                    let list_w = dw - 52.0;
                    if pick_cands.is_empty() {
                        let empty_box = RectF::new(list_x, list_y, list_w, 56.0);
                        canvas.fill_round_rect(empty_box, 8.0, p.bg0);
                        canvas.draw_text(
                            lang.picker_empty_scanned(),
                            RectF::new(empty_box.x + 12.0, empty_box.y, empty_box.w - 24.0, empty_box.h),
                            13.0,
                            false,
                            p.grey2,
                            ALIGN_NEAR,
                            ALIGN_CENTER,
                            false,
                        );
                    } else {
                        for (i, cand) in pick_cands.iter().take(5).enumerate() {
                            let row_rc = RectF::new(list_x, list_y + (i as f32) * 56.0, list_w, 50.0);
                            let id = HitId::DialogPickScanned(i);
                            let hovered = self.is_hovered(&id);
                            canvas.fill_round_rect(
                                row_rc,
                                8.0,
                                if hovered { p.bg3 } else { p.bg0 },
                            );
                            canvas.stroke_round_rect(row_rc, 8.0, p.border, 1.0);
                            canvas.draw_icon("add", row_rc.x + 12.0, row_rc.y + 16.0, 18.0, p.green);
                            canvas.draw_text(
                                &cand.name,
                                RectF::new(row_rc.x + 38.0, row_rc.y + 6.0, row_rc.w - 50.0, 20.0),
                                13.5,
                                true,
                                p.fg1,
                                ALIGN_NEAR,
                                ALIGN_CENTER,
                                true,
                            );
                            canvas.draw_text(
                                &cand.exe.to_string_lossy(),
                                RectF::new(row_rc.x + 38.0, row_rc.y + 26.0, row_rc.w - 50.0, 18.0),
                                11.5,
                                false,
                                p.grey2,
                                ALIGN_NEAR,
                                ALIGN_CENTER,
                                true,
                            );
                            self.add_hit(id, row_rc);
                        }
                    }
                    let browse_lbl = lang.browse_manual_btn();
                    let browse_w = Self::measure_filled_button_w(&canvas, browse_lbl, false, 140.0);
                    let browse_rc = RectF::new(dx + 26.0, dy + dh - 60.0, browse_w, 40.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        browse_rc,
                        "",
                        browse_lbl,
                        p.purple,
                        &HitId::DialogBrowseManual,
                    );
                    let mut next_x = browse_rc.x + browse_rc.w + 10.0;
                    if !self.hidden_paths.is_empty() {
                        let show_lbl = lang.show_all_hidden_btn();
                        let show_w = Self::measure_icon_button_w(&canvas, show_lbl, 120.0);
                        let show_rc = RectF::new(next_x, browse_rc.y, show_w, 40.0);
                        self.draw_icon_button(
                            &canvas,
                            &p,
                            show_rc,
                            "refresh",
                            show_lbl,
                            &HitId::DialogShowHidden,
                            false,
                        );
                        next_x = show_rc.x + show_rc.w + 10.0;
                    }
                    let cancel_lbl = lang.cancel();
                    let cancel_w = Self::measure_icon_button_w(&canvas, cancel_lbl, 96.0);
                    let cancel_rc = RectF::new(next_x, browse_rc.y, cancel_w, 40.0);
                    self.draw_icon_button(
                        &canvas,
                        &p,
                        cancel_rc,
                        "close",
                        cancel_lbl,
                        &HitId::DialogCancel,
                        false,
                    );
                }
                DialogKind::Info => {
                    let ok_lbl = lang.ok();
                    let ok_w = Self::measure_filled_button_w(&canvas, ok_lbl, false, 100.0);
                    let ok_rc = RectF::new(dx + 26.0, dy + dh - 60.0, ok_w, 40.0);
                    self.draw_filled_button(
                        &canvas,
                        &p,
                        ok_rc,
                        "",
                        ok_lbl,
                        p.purple,
                        &HitId::DialogOk,
                    );
                    if !dlg.details.is_empty() {
                        let cp_lbl = lang.copy_details();
                        let cp_w = Self::measure_icon_button_w(&canvas, cp_lbl, 140.0);
                        let cp_rc = RectF::new(ok_rc.x + ok_rc.w + 10.0, ok_rc.y, cp_w, 40.0);
                        self.draw_icon_button(
                            &canvas,
                            &p,
                            cp_rc,
                            "content_copy",
                            cp_lbl,
                            &HitId::DialogCopyError,
                            false,
                        );
                    }
                }
            }
        }
    }

    fn measure_icon_button_w(canvas: &Canvas, label: &str, min_w: f32) -> f32 {
        (canvas.measure_text_width(label, 14.5, true) + 56.0).max(min_w)
    }

    fn measure_filled_button_w(canvas: &Canvas, label: &str, has_icon: bool, min_w: f32) -> f32 {
        let extra = if has_icon { 64.0 } else { 36.0 };
        (canvas.measure_text_width(label, 15.0, true) + extra).max(min_w)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_icon_button(
        &mut self,
        canvas: &Canvas,
        p: &Palette,
        rc: RectF,
        icon: &str,
        label: &str,
        id: &HitId,
        disabled: bool,
    ) {
        let hovered = !disabled && self.is_hovered(id);
        if hovered {
            canvas.fill_round_rect(rc, 9.0, p.bg3);
        }
        canvas.stroke_round_rect(rc, 9.0, p.border, 1.0);
        let color = if disabled { p.grey0 } else { p.fg1 };
        canvas.draw_icon(icon, rc.x + 12.0, rc.y + (rc.h - 19.0) * 0.5, 19.0, color);
        canvas.draw_text(
            label,
            RectF::new(rc.x + 36.0, rc.y, rc.w - 44.0, rc.h),
            14.5,
            true,
            color,
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );
        if !disabled
            && (self.dialog.is_none()
                || matches!(
                    id,
                    HitId::DialogCancel
                        | HitId::DialogCopyError
                        | HitId::DialogUninstallKeepPhoenix
                        | HitId::DialogCreateIsoCustom
                        | HitId::DialogShowHidden
                ))
        {
            self.add_hit(id.clone(), rc);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_filled_button(
        &mut self,
        canvas: &Canvas,
        p: &Palette,
        rc: RectF,
        icon: &str,
        label: &str,
        accent: theme::Rgba,
        id: &HitId,
    ) {
        let hovered = self.is_hovered(id);
        let bg = if hovered { accent.mix_black(0.12) } else { accent };
        canvas.fill_round_rect(rc, 10.0, bg);
        if icon.is_empty() {
            canvas.draw_text(label, rc, 15.0, true, p.bg0, ALIGN_CENTER, ALIGN_CENTER, true);
        } else {
            canvas.draw_icon(icon, rc.x + 16.0, rc.y + (rc.h - 20.0) * 0.5, 20.0, p.bg0);
            canvas.draw_text(
                label,
                RectF::new(rc.x + 40.0, rc.y, rc.w - 50.0, rc.h),
                15.0,
                true,
                p.bg0,
                ALIGN_CENTER,
                ALIGN_CENTER,
                true,
            );
        }
        if self.dialog.is_none()
            || matches!(
                id,
                HitId::DialogOk
                    | HitId::DialogConfirmClose
                    | HitId::DialogUninstallRestore
                    | HitId::DialogCreateIsoDefault
                    | HitId::DialogDeleteIsolatedConfirm
                    | HitId::DialogBrowseManual
            )
        {
            self.add_hit(id.clone(), rc);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_danger_button(
        &mut self,
        canvas: &Canvas,
        p: &Palette,
        rc: RectF,
        icon: &str,
        label: &str,
        id: &HitId,
    ) {
        let hovered = self.is_hovered(id);
        if hovered {
            canvas.fill_round_rect(rc, 10.0, p.bg_red);
        }
        canvas.stroke_round_rect(rc, 10.0, p.red.with_alpha(0.55), 1.0);
        canvas.draw_icon(icon, rc.x + 14.0, rc.y + (rc.h - 20.0) * 0.5, 20.0, p.red);
        canvas.draw_text(
            label,
            RectF::new(rc.x + 38.0, rc.y, rc.w - 48.0, rc.h),
            15.0,
            true,
            p.red,
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );
        if self.dialog.is_none() {
            self.add_hit(id.clone(), rc);
        }
    }

    fn draw_link(&mut self, canvas: &Canvas, p: &Palette, rc: RectF, label: &str, id: &HitId) {
        if self.is_hovered(id) {
            canvas.fill_round_rect(rc, 6.0, p.blue.with_alpha(0.16));
        }
        canvas.draw_text(
            label,
            RectF::new(rc.x + 6.0, rc.y, rc.w - 24.0, rc.h),
            13.5,
            false,
            p.blue,
            ALIGN_NEAR,
            ALIGN_CENTER,
            true,
        );
        canvas.draw_icon("open_in_new", rc.x + rc.w - 19.0, rc.y + 10.0, 14.0, p.blue);
        if self.dialog.is_none() {
            self.add_hit(id.clone(), rc);
        }
    }

    fn draw_tab(
        &mut self,
        canvas: &Canvas,
        p: &Palette,
        rc: RectF,
        label: &str,
        active: bool,
        id: &HitId,
    ) {
        if self.is_hovered(id) {
            canvas.fill_round_rect(rc, 6.0, p.bg3);
        }
        canvas.draw_text(
            label,
            rc,
            13.5,
            active,
            if active { p.purple } else { p.blue },
            ALIGN_CENTER,
            ALIGN_CENTER,
            true,
        );
        if self.dialog.is_none() {
            self.add_hit(id.clone(), rc);
        }
    }

}
