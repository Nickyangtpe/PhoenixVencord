//! Hit testing and click event dispatch for the PhoenixVencord installer GUI.

use super::log_store::{self, LogLevel};
use super::system::stop_running_discord_exes;
use super::theme;
use super::win32::*;
use super::{AppState, BundleOpMode, DialogKind, DialogState, HitId, PendingOp};
use crate::{clear_hidden_paths, default_installed_dir, remove_hidden_path};

impl AppState {
    pub(super) fn hit_test(&self, x: f32, y: f32) -> Option<HitId> {
        self.hits
            .iter()
            .rev()
            .find(|h| h.rect.contains(x, y))
            .map(|h| h.id.clone())
    }

    pub(super) fn handle_click(&mut self, hwnd: Hwnd, id: HitId) {
        match id {
            HitId::ThemeSwitcher => {
                self.lang_menu_open = false;
                self.theme_source = self.theme_source.next();
                theme::apply_window_theme(hwnd, self.theme_source.is_dark());
                self.show_toast(
            self.lang
                .toast_theme_changed(self.lang.theme_label(self.theme_source.label())),
        );
            }
            HitId::LangSwitcher => {
                self.lang_menu_open = !self.lang_menu_open;
            }
            HitId::LangOption(chosen) => {
                self.lang_menu_open = false;
                self.lang = chosen;
                if let Some(ref mut gdi) = self.gdi {
                    gdi.set_lang(self.lang);
                }
                let wt = wide(self.lang.window_title());
                unsafe { SetWindowTextW(hwnd, wt.as_ptr()) };
                self.show_toast(self.lang.native_name());
            }
            HitId::NoticeToggle => {
                self.notice_open = !self.notice_open;
            }
            HitId::AddCustom => self.open_pick_install_dialog(),
            HitId::Refresh => {
                self.refresh_installs();
                self.show_toast(self.lang.toast_refreshed());
            }
            HitId::InstallRow(idx) => {
                self.selected = idx;
            }
            HitId::InstallRemove(idx) => {
                self.remove_install_at(idx);
            }
            HitId::ActionPrimary => self.request_install(hwnd, BundleOpMode::Install),
            HitId::ActionUpdate => self.request_install(hwnd, BundleOpMode::Update),
            HitId::ActionDowngrade => self.request_install(hwnd, BundleOpMode::Downgrade),
            HitId::ActionRepair => self.request_install(hwnd, BundleOpMode::Repair),
            HitId::ActionUninstall => self.request_uninstall(hwnd),
            HitId::ActionCreateIsolated => self.request_create_isolated(hwnd),
            HitId::ActionDeleteIsolated => self.request_delete_isolated(hwnd),
            HitId::ActionLaunch => self.launch_selected(),
            HitId::FooterRepo => open_url_or_path("https://github.com/Nickyangtpe/PhoenixVencord"),
            HitId::FooterSupport => open_url_or_path("https://vencord.dev"),
            HitId::FooterDataDir => {
                if let Some(d) = default_installed_dir() {
                    if d.is_dir() {
                        open_url_or_path(&d.to_string_lossy());
                    } else {
                        self.show_toast(self.lang.toast_no_install_folder());
                    }
                }
            }
            HitId::TabInstalls => self.active_tab = 0,
            HitId::TabLogs => {
                self.active_tab = 1;
                self.log_scroll_y = f32::MAX;
            }
            HitId::LogCopy => {
                let text = log_store::snapshot()
                    .into_iter()
                    .map(|e| e.format_line())
                    .collect::<Vec<_>>()
                    .join("\r\n");
                copy_to_clipboard(hwnd, &text);
                self.show_toast(self.lang.toast_logs_copied());
            }
            HitId::OpDetailsToggle => self.op_details_open = !self.op_details_open,
            HitId::DialogOk | HitId::DialogCancel => self.dialog = None,
            HitId::DialogUninstallRestore => {
                self.dialog = None;
                self.proceed_uninstall(hwnd, true);
            }
            HitId::DialogUninstallKeepPhoenix => {
                self.dialog = None;
                self.proceed_uninstall(hwnd, false);
            }
            HitId::DialogCreateIsoDefault => {
                self.dialog = None;
                self.start_create_isolated(hwnd, false);
            }
            HitId::DialogCreateIsoCustom => {
                self.dialog = None;
                self.start_create_isolated(hwnd, true);
            }
            HitId::DialogDeleteIsolatedConfirm => {
                self.dialog = None;
                self.proceed_delete_isolated(hwnd);
            }
            HitId::DialogPickScanned(idx) => {
                let picked = self.available_scanned_candidates().get(idx).cloned();
                self.dialog = None;
                if let Some(cand) = picked {
                    let key = cand.exe.to_string_lossy().to_ascii_lowercase();
                    self.hidden_paths
                        .retain(|p| p.to_string_lossy().to_ascii_lowercase() != key);
                    remove_hidden_path(&cand.exe);
                    self.refresh_installs();
                    if let Some(sel) = self
                        .installs
                        .iter()
                        .position(|e| e.exe.to_string_lossy().to_ascii_lowercase() == key)
                    {
                        self.selected = sel;
                    }
                    self.show_toast(self.lang.toast_added_custom());
                }
            }
            HitId::DialogBrowseManual => {
                self.dialog = None;
                self.browse_custom(hwnd);
            }
            HitId::DialogShowHidden => {
                clear_hidden_paths();
                self.hidden_paths.clear();
                self.dialog = None;
                self.refresh_installs();
                self.show_toast(self.lang.toast_refreshed());
            }
            HitId::DialogConfirmClose => {
                let pending = self.dialog.as_ref().and_then(|d| d.pending_op);
                self.dialog = None;
                match stop_running_discord_exes() {
                    Ok(n) => {
                        log_store::push(
                            LogLevel::Info,
                            "process",
                            self.lang.log_closed_processes(n),
                        );
                        self.refresh_installs();
                        match pending {
                            Some(PendingOp::Install(mode)) => self.start_install(hwnd, mode),
                            Some(PendingOp::Uninstall { restore_non_phoenix }) => {
                                self.start_uninstall(hwnd, restore_non_phoenix);
                            }
                            Some(PendingOp::DeleteIsolated) => {
                                self.start_delete_isolated(hwnd);
                            }
                            None => {}
                        }
                    }
                    Err(err) => {
                        log_store::push(LogLevel::Error, "process", err.clone());
                        self.dialog = Some(DialogState {
                            title: self.lang.err_close_discord_title().into(),
                            message: self.lang.err_close_discord_msg().into(),
                            details: err,
                            is_error: true,
                            is_success: false,
                            kind: DialogKind::Info,
                            pending_op: None,
                        });
                    }
                }
            }
            HitId::DialogCopyError => {
                if let Some(ref dlg) = self.dialog {
                    copy_to_clipboard(hwnd, &dlg.details);
                    self.show_toast(self.lang.toast_copied_clipboard());
                }
            }
        }
        unsafe { InvalidateRect(hwnd, std::ptr::null(), 0) };
    }
}
