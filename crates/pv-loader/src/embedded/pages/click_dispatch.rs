//! Click event dispatch for embedded GPUI settings pages and subviews.

use super::*;

pub(super) fn handle_click(key: u64) {
    if key != KEY_PLUGIN_SEARCH_FOCUS && key != KEY_PLUGIN_SEARCH_CLEAR {
        pv_log!(
            LogCategory::Settings,
            LogLevel::Debug,
            "pv-loader/settings",
            "handle_click key={key}"
        );
    }
    if crate::embedded::modal::handle_modal_click(key) {
        return;
    }
    if crate::embedded::message_logger_ui::handle_click_key(key) {
        return;
    }
    if key != KEY_PLUGIN_SEARCH_FOCUS && key != KEY_PLUGIN_SEARCH_CLEAR {
        PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
    }
    if key != KEY_MCP_PHRASE_FOCUS && key != KEY_MCP_PHRASE_CLEAR {
        MCP_PHRASE_FOCUSED.store(false, Ordering::Release);
    }
    if click_mcp::handle_mcp_click(key) {
        return;
    }
    if click_subviews::handle_subview_click(key) {
        return;
    }
    match key {
        KEY_PLUGIN_SEARCH_FOCUS => {
            ensure_search_wndproc_installed();
            PLUGIN_SEARCH_FOCUSED.store(true, Ordering::Release);
            notify_redraw();
        }
        KEY_PLUGIN_SEARCH_CLEAR => {
            if let Ok(mut q) = PLUGIN_SEARCH_QUERY.lock() {
                q.clear();
            }
            ensure_search_wndproc_installed();
            PLUGIN_SEARCH_FOCUSED.store(true, Ordering::Release);
            notify_redraw();
        }
        k if (KEY_SIDEBAR_CAT_BASE..KEY_SIDEBAR_CAT_BASE + 2).contains(&k) => {
            if let Some(cat) = crate::embedded::sidebar::SidebarCategory::of_number((k - KEY_SIDEBAR_CAT_BASE) as u8) {
                let next = cat.toggle();
                crate::abi_log(format!(
                    "[emb] sidebar category toggled: cat={cat:?} expanded={next}"
                ));
                notify_redraw();
            }
        }
        k if (KEY_TAB_BASE + 1..=KEY_TAB_BASE + 9).contains(&k) => {
            if let Some(page) = VencordPage::of_number((k - KEY_TAB_BASE) as u8) {
                FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
                SELECTION.select(Some(page));
                // If triggered from a sidebar `kind = 4` tree child row while on a
                // native Discord page, switch Discord's Settings view to `CARRIER`.
                crate::embedded::sidebar::try_switch_to_carrier_from_click();
                pv_log!(
                    LogCategory::Settings,
                    LogLevel::Debug,
                    "pv-loader/settings",
                    "tab selected page={page:?} number={}",
                    page.number()
                );
                notify_redraw();
            }
        }
        KEY_LOG_OPEN_FOLDER => {
            let dir = settings_dir();
            let _ = std::fs::create_dir_all(&dir);
            open_path_in_shell(&dir);
            set_status(format!("Opened settings/log folder: {}", dir.display()));
            notify_redraw();
        }
        KEY_LOG_SHOW_PATH => {
            let log_path = pv_core::logging::default_log_file();
            let cfg_path = crate::config_file_path();
            let body = format!(
                "Loader log file:\n{}\n\nConfig file:\n{}\n\nInjector/crash watcher use PV_LOG when set; otherwise the loader log path above.\n\nEdit [logging] in config.toml or use this Logging tab to change the master switch, global level, categories, and per-plugin levels.",
                log_path.display(),
                cfg_path.display()
            );
            show_message_box("Logging Paths", &body);
            notify_redraw();
        }
        KEY_LOG_RESET => {
            update_logging_config(
                "Logging configuration reset to defaults.".to_string(),
                |cfg| *cfg = LoggingConfig::default(),
            );
        }
        KEY_LOG_LEVEL_PREV => {
            let cur = host_state()
                .lock()
                .map(|h| h.config.logging.level_enum())
                .unwrap_or(LogLevel::Info);
            let levels = LogLevel::SELECTABLE;
            let idx = levels.iter().position(|&l| l == cur).unwrap_or(2);
            let next = levels[(idx + levels.len() - 1) % levels.len()];
            update_logging_config(
                format!("Global log level: {}", next.as_str()),
                |cfg| cfg.level = next.as_str().to_string(),
            );
        }
        KEY_LOG_LEVEL_NEXT => {
            let cur = host_state()
                .lock()
                .map(|h| h.config.logging.level_enum())
                .unwrap_or(LogLevel::Info);
            let levels = LogLevel::SELECTABLE;
            let idx = levels.iter().position(|&l| l == cur).unwrap_or(2);
            let next = levels[(idx + 1) % levels.len()];
            update_logging_config(
                format!("Global log level: {}", next.as_str()),
                |cfg| cfg.level = next.as_str().to_string(),
            );
        }
        k if (KEY_LOG_CATEGORY_BASE..KEY_LOG_CATEGORY_BASE + 32).contains(&k) => {
            let idx = (k - KEY_LOG_CATEGORY_BASE) as usize;
            if let Some(&cat) = LogCategory::ALL.get(idx) {
                let current = host_state()
                    .lock()
                    .ok()
                    .and_then(|h| h.config.logging.categories.get(cat.as_str()).cloned());
                let next = logging::cycle_level_override(current.as_deref());
                let msg = match next {
                    Some(level) => format!("Category {} log level: {level}", cat.as_str()),
                    None => format!("Category {} log level: inherit global", cat.as_str()),
                };
                update_logging_config(msg, move |cfg| match next {
                    Some(level) => {
                        cfg.categories
                            .insert(cat.as_str().to_string(), level.to_string());
                    }
                    None => {
                        cfg.categories.remove(cat.as_str());
                    }
                });
            }
        }
        k if (KEY_LOG_PLUGIN_BASE..KEY_LOG_PLUGIN_BASE + 64).contains(&k) => {
            let idx = (k - KEY_LOG_PLUGIN_BASE) as usize;
            let plugin_id = plugin_chain()
                .plugins()
                .get(idx)
                .map(|p| p.meta().id.to_string());
            if let Some(plugin_id) = plugin_id {
                let current = host_state()
                    .lock()
                    .ok()
                    .and_then(|h| h.config.logging.plugins.get(&plugin_id).cloned());
                let next = logging::cycle_level_override(current.as_deref());
                let msg = match next {
                    Some(level) => format!("Plugin {plugin_id} log level: {level}"),
                    None => format!("Plugin {plugin_id} log level: inherit global"),
                };
                update_logging_config(msg, move |cfg| match next {
                    Some(level) => {
                        cfg.plugins.insert(plugin_id, level.to_string());
                    }
                    None => {
                        cfg.plugins.remove(&plugin_id);
                    }
                });
            }
        }
        KEY_QUICK_WIN32_UI => {
            crate::ui::spawn_settings_ui_thread();
            set_status("Opened standalone Vencord Settings window (Ctrl+Shift+V).");
            notify_redraw();
        }
        KEY_QUICK_LOG => {
            VENCORD_SUBVIEW.store(2, Ordering::Release);
            crate::embedded::sidebar::expand_vencord_extra();
            notify_redraw();
        }
        KEY_DONATE_INFO => {
            show_message_box(
                "Support Vencord / PhoenixVencord",
                "PhoenixVencord is an independent native Rust + GPUI port inspired by upstream Vencord (GPL-3.0-or-later).\n\nUpstream Vencord: https://github.com/Vendicated/Vencord\nPhoenixVencord: https://github.com/Nickyangtpe/PhoenixVencord",
            );
            notify_redraw();
        }
        KEY_OPEN_SOURCE => {
            let url = std::path::Path::new("https://github.com/Nickyangtpe/PhoenixVencord");
            open_path_in_shell(url);
            set_status("Opened PhoenixVencord GitHub repository.");
            notify_redraw();
        }
        KEY_NOTIF_SETTINGS => {
            VENCORD_SUBVIEW.store(1, Ordering::Release);
            crate::embedded::sidebar::expand_vencord_extra();
            notify_redraw();
        }
        KEY_UPDATER_BUILD_INFO => {
            let prof = build::current();
            let (en, total) = host_state()
                .lock()
                .map(|h| {
                    let plugins = plugin_chain().plugins();
                    let en = plugins
                        .iter()
                        .filter(|p| h.config.is_enabled(p.meta().id, p.meta().required))
                        .count();
                    (en, plugins.len())
                })
                .unwrap_or((0, 0));
            show_message_box(
                "Build Information",
                &format!(
                    "PhoenixVencord Native (pv-loader)\nTarget Client: Discord Phoenix {}\nPE TimeDateStamp: {:#010x}\nPE SizeOfImage: {:#010x}\nEnabled Plugins: {}/{}\nSidebar Hook RVA: {:#x}\nSettings Section RVA: {:#x}",
                    prof.build.as_str(),
                    prof.timestamp,
                    prof.size_of_image,
                    en,
                    total,
                    prof.rva_list_call,
                    prof.rva_settings_section
                ),
            );
            notify_redraw();
        }
        KEY_CLOUD_INFO => {
            show_message_box(
                "Cloud Integrations",
                "Vencord Cloud sync is not yet active on native Discord Phoenix builds.\n\nUse 'Backup & Restore' to export or import your settings as JSON locally.",
            );
            notify_redraw();
        }
        KEY_FILTER_ALL => {
            PLUGIN_FILTER.store(0, Ordering::Release);
            FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_FILTER_ENABLED => {
            PLUGIN_FILTER.store(1, Ordering::Release);
            FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_FILTER_DISABLED => {
            PLUGIN_FILTER.store(2, Ordering::Release);
            FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_FILTER_FAVORITES => {
            PLUGIN_FILTER.store(3, Ordering::Release);
            FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_FILTER_DROPDOWN_TOGGLE => {
            let cur = FILTER_DROPDOWN_OPEN.load(Ordering::Acquire);
            FILTER_DROPDOWN_OPEN.store(!cur, Ordering::Release);
            TAG_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_FILTER_TAGS_TOGGLE => {
            let cur = TAG_DROPDOWN_OPEN.load(Ordering::Acquire);
            TAG_DROPDOWN_OPEN.store(!cur, Ordering::Release);
            FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        k if (KEY_FILTER_TAG_BASE..=KEY_FILTER_TAG_BASE + 4).contains(&k) => {
            PLUGIN_TAG_FILTER.store((k - KEY_FILTER_TAG_BASE) as u8, Ordering::Release);
            TAG_DROPDOWN_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_PLUGIN_MODAL_CLOSE => {
            if let Ok(mut sel) = SELECTED_PLUGIN.lock() {
                *sel = None;
            }
            if let Ok(mut f) = FOCUSED_PLUGIN_STR_IDX.lock() {
                *f = None;
            }
            notify_redraw();
        }
        KEY_PLUGIN_MODAL_TOGGLE => {
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let meta = plugin.meta();
                    if !meta.required {
                        if let Ok(mut host) = host_state().lock() {
                            let cur = host.config.is_enabled(meta.id, meta.required);
                            host.config.set_enabled(meta.id, !cur);
                            if meta.id == "messageLogger" {
                                crate::embedded::message_logger_ui::sync_config_from_host(&host.config);
                            }
                        }
                        save_config_to_env();
                        ensure_plugins_subview_available();
                        notify_redraw();
                    }
                }
            }
        }
        KEY_PLUGIN_MODAL_RESET => {
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let meta = plugin.meta();
                    if let Ok(mut host) = host_state().lock() {
                        let fav = host
                            .config
                            .plugins
                            .get(meta.id)
                            .and_then(|p| p.settings.get("isFavorite"))
                            .cloned();
                        if let Some(p_cfg) = host.config.plugins.get_mut(meta.id) {
                            p_cfg.settings.clear();
                            if let Some(f) = fav {
                                p_cfg.settings.insert("isFavorite".to_string(), f);
                            }
                        }
                        if meta.id == "messageLogger" {
                            crate::embedded::message_logger_ui::sync_config_from_host(&host.config);
                        }
                    }
                    if let Ok(mut f) = FOCUSED_PLUGIN_STR_IDX.lock() {
                        *f = None;
                    }
                    save_config_to_env();
                    set_status(format!("Reset {} settings to defaults.", meta.name));
                    notify_redraw();
                }
            }
        }
        KEY_PLUGIN_MODAL_FAVORITE => {
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let meta = plugin.meta();
                    if let Ok(mut host) = host_state().lock() {
                        let cur = is_plugin_favorite(&host.config, meta.id);
                        host.config.set_setting(
                            meta.id,
                            "isFavorite",
                            SettingValue::Bool(!cur),
                        );
                    }
                    save_config_to_env();
                    notify_redraw();
                }
            }
        }
        KEY_PLUGIN_MODAL_WEBSITE => {
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let name = plugin.meta().name;
                    let url = format!("https://vencord.dev/plugins/{name}");
                    open_path_in_shell(std::path::Path::new(&url));
                    notify_redraw();
                }
            }
        }
        KEY_PLUGIN_MODAL_SOURCE => {
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let meta = plugin.meta();
                    let (_authors, _tags, folder) = plugins::plugin_upstream_meta(meta.id);
                    let folder_name = if folder.is_empty() { meta.id } else { folder };
                    let url = format!("https://github.com/Vendicated/Vencord/tree/main/src/plugins/{folder_name}");
                    open_path_in_shell(std::path::Path::new(&url));
                    notify_redraw();
                }
            }
        }
        KEY_PLUGIN_UI_ELEMENTS => {
            show_message_box(
                "Manage plugin UI elements",
                "Chatbar Buttons & Message Popover Buttons\n\nOn Discord Phoenix (native Rust + GPUI), plugin UI actions are integrated directly into native context menus and the Plugins tab.\n\nNo extra chatbar or hover popover buttons are currently registered.",
            );
            notify_redraw();
        }
        KEY_PLUGIN_RESTART_NOTICE => {
            RESTART_REQUIRED.store(false, Ordering::Release);
            show_message_box(
                "Restart Required",
                "One or more changed plugin settings require restarting Discord Phoenix to take full effect.\n\nPlease close and reopen Discord Phoenix when ready.",
            );
            notify_redraw();
        }
        KEY_THEME_TAB_LOCAL => {
            THEME_SUBTAB.store(0, Ordering::Release);
            notify_redraw();
        }
        KEY_THEME_TAB_ONLINE => {
            THEME_SUBTAB.store(1, Ordering::Release);
            notify_redraw();
        }
        KEY_OPEN_SETTINGS_DIR => {
            let dir = settings_dir();
            let _ = std::fs::create_dir_all(&dir);
            open_path_in_shell(&dir);
            set_status(format!("Opened settings folder: {}", dir.display()));
            notify_redraw();
        }
        KEY_OPEN_THEMES_DIR => {
            let dir = themes_dir();
            let _ = std::fs::create_dir_all(&dir);
            open_path_in_shell(&dir);
            set_status(format!("Opened themes folder: {}", dir.display()));
            notify_redraw();
        }
        KEY_EDIT_QUICKCSS => {
            let p = ensure_quickcss_file();
            open_path_in_shell(&p);
            set_status(format!("Opened QuickCSS: {}", p.display()));
            notify_redraw();
        }
        KEY_RELOAD_THEMES => {
            let css_len = reload_quickcss();
            let count = list_local_themes().len();
            set_status(format!(
                "Reloaded {count} local theme(s) & QuickCSS ({css_len} bytes)."
            ));
            notify_redraw();
        }
        KEY_BACKUP_EXPORT => {
            match export_settings_json() {
                Ok(p) => {
                    set_status(format!("Exported settings JSON to {}", p.display()));
                    show_message_box(
                        "Backup Exported",
                        &format!("Settings successfully exported to:\n{}", p.display()),
                    );
                }
                Err(e) => {
                    set_status(format!("Export failed: {e}"));
                    show_message_box("Export Failed", &format!("Failed to export settings:\n{e}"));
                }
            }
            notify_redraw();
        }
        KEY_BACKUP_IMPORT => {
            show_confirm_dialog(
                "Restore Settings Backup",
                "Are you sure you want to restore settings from vencord-backup.json? Current settings will be overwritten.",
                "Restore",
                "Cancel",
                ModalActionVariant::Critical,
                Arc::new(|| {
                    match import_settings_json() {
                        Ok(p) => {
                            set_status(format!("Imported settings JSON from {}", p.display()));
                            show_message_box(
                                "Settings Restored",
                                &format!("Settings successfully restored from:\n{}", p.display()),
                            );
                        }
                        Err(e) => {
                            set_status(format!("Import failed: {e}"));
                            show_message_box(
                                "Restore Failed",
                                &format!("Failed to restore settings:\n{e}"),
                            );
                        }
                    }
                    notify_redraw();
                }),
            );
            notify_redraw();
        }
        KEY_CLEAR_THEME => {
            if let Ok(mut host) = host_state().lock() {
                host.config.theme.base_theme = None;
                host.config.theme.accent_hex = None;
                host.config.theme.colors.clear();
                host.config.theme.css = None;
                host.config.theme.css_file = None;
            }
            save_config_to_env();
            refresh_theme_overlay_from_host();
            mark_theme_dirty();
            set_status("Cleared active theme overrides.");
            notify_redraw();
        }
        k if (KEY_THEME_PRESET_BASE..KEY_THEME_PRESET_BASE + 4).contains(&k) => {
            let idx = (k - KEY_THEME_PRESET_BASE) as usize;
            let preset = match idx {
                1 => Some("dark".to_string()),
                2 => Some("light".to_string()),
                3 => Some("midnight".to_string()),
                _ => None,
            };
            if let Ok(mut host) = host_state().lock() {
                host.config.theme.base_theme = preset;
            }
            save_config_to_env();
            refresh_theme_overlay_from_host();
            mark_theme_dirty();
            set_status(format!("ManaTheme preset set to {}", THEME_PRESETS[idx]));
            notify_redraw();
        }
        k if (KEY_THEME_FILE_BASE..KEY_THEME_FILE_BASE + 128).contains(&k) => {
            let idx = (k - KEY_THEME_FILE_BASE) as usize;
            let themes = list_local_themes();
            if let Some(path) = themes.get(idx) {
                let path_str = path.to_string_lossy().to_string();
                let mut active_now = false;
                if let Ok(mut host) = host_state().lock() {
                    if host.config.theme.css_file.as_deref() == Some(path_str.as_str()) {
                        host.config.theme.css_file = None;
                        active_now = false;
                    } else {
                        host.config.theme.css_file = Some(path_str);
                        active_now = true;
                    }
                }
                save_config_to_env();
                refresh_theme_overlay_from_host();
                mark_theme_dirty();
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("theme");
                set_status(format!(
                    "{} local theme: {name}",
                    if active_now { "Enabled" } else { "Disabled" }
                ));
                notify_redraw();
            }
        }
        k if (KEY_PLUGIN_SELECT_BASE..KEY_PLUGIN_SELECT_BASE + 512).contains(&k) => {
            let idx = (k - KEY_PLUGIN_SELECT_BASE) as usize;
            FILTER_DROPDOWN_OPEN.store(false, Ordering::Release);
            TAG_DROPDOWN_OPEN.store(false, Ordering::Release);
            if let Ok(mut f) = FOCUSED_PLUGIN_STR_IDX.lock() {
                *f = None;
            }
            if let Ok(mut sel) = SELECTED_PLUGIN.lock() {
                *sel = if *sel == Some(idx) { None } else { Some(idx) };
            }
            notify_redraw();
        }
        k if (KEY_SETTING_STR_FOCUS_BASE..KEY_SETTING_STR_FOCUS_BASE + 64).contains(&k) => {
            let s_idx = (k - KEY_SETTING_STR_FOCUS_BASE) as usize;
            ensure_search_wndproc_installed();
            PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
            MCP_PHRASE_FOCUSED.store(false, Ordering::Release);
            MCP_SCOPE_INPUT_FOCUSED.store(false, Ordering::Release);
            if let Ok(mut f) = FOCUSED_PLUGIN_STR_IDX.lock() {
                *f = Some(s_idx);
            }
            notify_redraw();
        }
        k if (KEY_SETTING_STR_CLEAR_BASE..KEY_SETTING_STR_CLEAR_BASE + 64).contains(&k) => {
            let s_idx = (k - KEY_SETTING_STR_CLEAR_BASE) as usize;
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let meta = plugin.meta();
                    if let Some(def) = meta.settings.get(s_idx) {
                        if let Ok(mut host) = host_state().lock() {
                            host.config.set_setting(
                                meta.id,
                                def.key,
                                SettingValue::String(String::new()),
                            );
                            if meta.id == "messageLogger" {
                                crate::embedded::message_logger_ui::sync_config_from_host(&host.config);
                            }
                        }
                        if plugin.setting_restart_needed(def.key) {
                            RESTART_REQUIRED.store(true, Ordering::Release);
                        }
                        save_config_to_env();
                        notify_redraw();
                    }
                }
            }
        }
        k if (KEY_SETTING_INT_DEC_BASE..KEY_SETTING_INT_DEC_BASE + 100).contains(&k)
            || (KEY_SETTING_INT_INC_BASE..KEY_SETTING_INT_INC_BASE + 100).contains(&k) =>
        {
            let is_inc = k >= KEY_SETTING_INT_INC_BASE;
            let s_idx = if is_inc {
                (k - KEY_SETTING_INT_INC_BASE) as usize
            } else {
                (k - KEY_SETTING_INT_DEC_BASE) as usize
            };
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let meta = plugin.meta();
                    if let Some(def) = meta.settings.get(s_idx) {
                        if let SettingValue::Integer(default_i) = def.default {
                            let (min_v, max_v, step) =
                                plugin.setting_range(def.key).unwrap_or((i64::MIN, i64::MAX, 1));
                            if let Ok(mut host) = host_state().lock() {
                                let cur = host
                                    .config
                                    .plugins
                                    .get(meta.id)
                                    .and_then(|p| p.settings.get(def.key))
                                    .and_then(|v| v.as_i64())
                                    .unwrap_or(default_i);
                                let next = if is_inc {
                                    cur.saturating_add(step).clamp(min_v, max_v)
                                } else {
                                    cur.saturating_sub(step).clamp(min_v, max_v)
                                };
                                host.config
                                    .set_setting(meta.id, def.key, SettingValue::Integer(next));
                            }
                            if plugin.setting_restart_needed(def.key) {
                                RESTART_REQUIRED.store(true, Ordering::Release);
                            }
                            save_config_to_env();
                            notify_redraw();
                        }
                    }
                }
            }
        }
        k if (KEY_SETTING_CHOICE_BASE..KEY_SETTING_CHOICE_BASE + 512).contains(&k) => {
            let rel = (k - KEY_SETTING_CHOICE_BASE) as usize;
            let s_idx = rel / 16;
            let c_idx = rel % 16;
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    let meta = plugin.meta();
                    if let Some(def) = meta.settings.get(s_idx) {
                        let choices = plugin.setting_choices(def.key);
                        if let Some(&choice) = choices.get(c_idx) {
                            if let Ok(mut host) = host_state().lock() {
                                host.config.set_setting(
                                    meta.id,
                                    def.key,
                                    SettingValue::String(choice.to_string()),
                                );
                                if meta.id == "messageLogger" {
                                    crate::embedded::message_logger_ui::sync_config_from_host(&host.config);
                                }
                            }
                            if plugin.setting_restart_needed(def.key) {
                                RESTART_REQUIRED.store(true, Ordering::Release);
                            }
                            save_config_to_env();
                            set_status(format!("{}.{}: {choice}", meta.name, def.key));
                            notify_redraw();
                        }
                    }
                }
            }
        }
        _ => {}
    }
}
