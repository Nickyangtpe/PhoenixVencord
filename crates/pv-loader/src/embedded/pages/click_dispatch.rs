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
    if crate::embedded::view_raw_ui::handle_click(key) {
        return;
    }
    if crate::embedded::notifications::handle_click(key) {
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
    if key != KEY_THEME_HEX_FOCUS && key != KEY_THEME_HEX_APPLY && key != KEY_THEME_HEX_CLEAR {
        THEME_HEX_INPUT_FOCUSED.store(false, Ordering::Release);
    }
    if key != KEY_STUDIO_PROJECT_RENAME_FOCUS && key != KEY_STUDIO_PROJECT_RENAME_SAVE {
        STUDIO_RENAME_FOCUSED.store(false, Ordering::Release);
    }
    if click_mcp::handle_mcp_click(key) {
        return;
    }
    if click_subviews::handle_subview_click(key) {
        return;
    }
    match key {
        KEY_COMPOSER_SILENT_TYPING_TOGGLE => {
            crate::embedded::composer_buttons_ui::handle_toggle_click("silentTyping", "isEnabled");
            save_config_to_env();
        }
        KEY_COMPOSER_SILENT_MESSAGE_TOGGLE => {
            crate::embedded::composer_buttons_ui::handle_toggle_click("silentMessageToggle", "enabled");
            save_config_to_env();
        }
        KEY_COMPOSER_SEND_TIMESTAMPS => {
            crate::embedded::modal::open_timestamp_modal();
        }
        KEY_USER_PANEL_GAME_ACTIVITY_TOGGLE => {
            crate::embedded::user_panel_buttons_ui::handle_game_activity_toggle_click();
            save_config_to_env();
        }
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
        k if (KEY_TAB_BASE + 1..=KEY_TAB_BASE + 12).contains(&k) => {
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
            set_status(crate::embedded::i18n::tr_opened_settings_log_folder(
                &dir.display().to_string(),
            ));
            notify_redraw();
        }
        KEY_LOG_SHOW_PATH => {
            let log_path = pv_core::logging::default_log_file();
            let cfg_path = crate::config_file_path();
            let body = crate::embedded::i18n::tr_logging_paths_body(
                &log_path.display().to_string(),
                &cfg_path.display().to_string(),
            );
            show_message_box(crate::embedded::i18n::tr_logging_paths_title(), &body);
            notify_redraw();
        }
        KEY_LOG_RESET => {
            update_logging_config(
                crate::embedded::i18n::tr_logging_reset_done().to_string(),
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
                crate::embedded::i18n::tr_log_global_level(next.as_str()),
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
                crate::embedded::i18n::tr_log_global_level(next.as_str()),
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
                    Some(level) => crate::embedded::i18n::tr_log_category_level(cat.as_str(), level),
                    None => crate::embedded::i18n::tr_log_category_inherit(cat.as_str()),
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
                    Some(level) => crate::embedded::i18n::tr_log_plugin_level(&plugin_id, level),
                    None => crate::embedded::i18n::tr_log_plugin_inherit(&plugin_id),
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
            set_status(crate::embedded::i18n::tr_opened_standalone_settings());
            notify_redraw();
        }
        KEY_QUICK_LOG => {
            VENCORD_SUBVIEW.store(2, Ordering::Release);
            crate::embedded::sidebar::expand_vencord_extra();
            notify_redraw();
        }
        KEY_DONATE_INFO => {
            show_message_box(
                crate::embedded::i18n::tr_donate_title(),
                crate::embedded::i18n::tr_donate_body(),
            );
            notify_redraw();
        }
        KEY_OPEN_SOURCE => {
            let url = std::path::Path::new("https://github.com/Nickyangtpe/PhoenixVencord");
            open_path_in_shell(url);
            set_status(crate::embedded::i18n::tr_opened_github());
            notify_redraw();
        }
        KEY_CLEAR_UNUSED_CACHE => {
            let (files, bytes) = crate::backdrop::clear_unused_cache();
            let mb = format!("{:.2}", bytes as f64 / (1024.0 * 1024.0));
            let msg = crate::embedded::i18n::tr_cleared_unused_cache(files, &mb);
            if let Ok(mut h) = host_state().lock() {
                h.push_notification(
                    crate::embedded::i18n::tr_settings_heading(),
                    msg.clone(),
                    "Vencord",
                    pv_core::NotificationKind::Success,
                );
            }
            set_status(msg);
            notify_redraw();
        }
        KEY_NOTIF_SETTINGS => {
            VENCORD_SUBVIEW.store(1, Ordering::Release);
            crate::embedded::sidebar::expand_vencord_extra();
            notify_redraw();
        }
        KEY_LANG_DROPDOWN_TOGGLE => {
            let cur = LANG_DROPDOWN_OPEN.load(Ordering::Acquire);
            LANG_DROPDOWN_OPEN.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_LANG_OPTION_AUTO => {
            LANG_DROPDOWN_OPEN.store(false, Ordering::Release);
            if let Ok(mut hs) = host_state().lock() {
                hs.config.language = None;
                pv_core::set_manual_language(None);
            }
            save_config_to_env();
            let label = format!(
                "{} ({})",
                crate::embedded::i18n::tr_auto_label(),
                pv_core::current_lang().native_name()
            );
            set_status(crate::embedded::i18n::tr_language_status(&label));
            notify_redraw();
        }
        k if (KEY_LANG_OPTION_BASE..KEY_LANG_OPTION_BASE + pv_core::Lang::ALL.len() as u64).contains(&k) => {
            LANG_DROPDOWN_OPEN.store(false, Ordering::Release);
            let idx = (k - KEY_LANG_OPTION_BASE) as usize;
            let chosen = pv_core::Lang::ALL[idx];
            if let Ok(mut hs) = host_state().lock() {
                hs.config.language = Some(chosen.code().to_string());
                pv_core::set_manual_language(Some(chosen.code()));
            }
            save_config_to_env();
            set_status(crate::embedded::i18n::tr_language_status(
                chosen.native_name(),
            ));
            notify_redraw();
        }
        KEY_LANG_CYCLE => {
            let next_lang_code: Option<String> = if let Ok(mut hs) = host_state().lock() {
                let current_manual = hs
                    .config
                    .language
                    .as_deref()
                    .and_then(pv_core::Lang::from_locale_str);
                let next_opt = match current_manual {
                    None => Some(pv_core::Lang::ALL[0]),
                    Some(cur) => {
                        let pos = pv_core::Lang::ALL
                            .iter()
                            .position(|&l| l == cur)
                            .unwrap_or(0);
                        if pos + 1 >= pv_core::Lang::ALL.len() {
                            None
                        } else {
                            Some(pv_core::Lang::ALL[pos + 1])
                        }
                    }
                };
                hs.config.language = next_opt.map(|l| l.code().to_string());
                pv_core::set_manual_language(hs.config.language.as_deref());
                hs.config.language.clone()
            } else {
                None
            };
            save_config_to_env();
            let label = next_lang_code
                .as_deref()
                .and_then(pv_core::Lang::from_locale_str)
                .map(|l| l.native_name().to_string())
                .unwrap_or_else(|| {
                    format!(
                        "{} ({})",
                        crate::embedded::i18n::tr_auto_label(),
                        pv_core::current_lang().native_name()
                    )
                });
            set_status(crate::embedded::i18n::tr_language_status(&label));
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
                crate::embedded::i18n::tr_build_info_title(),
                &crate::embedded::i18n::tr_build_info_body(
                    prof.build.as_str(),
                    &format!("{:#010x}", prof.timestamp),
                    &format!("{:#010x}", prof.size_of_image),
                    &en.to_string(),
                    &total.to_string(),
                    &format!("{:#x}", prof.rva_list_call),
                    &format!("{:#x}", prof.rva_settings_section),
                ),
            );
            notify_redraw();
        }
        KEY_CLOUD_INFO => {
            show_message_box(
                crate::embedded::i18n::tr_cloud_inactive_title(),
                crate::embedded::i18n::tr_cloud_inactive_body(),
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
        KEY_PLUGINS_EXPAND_TOGGLE => {
            let cur = PLUGINS_LIST_EXPANDED.load(Ordering::Acquire);
            PLUGINS_LIST_EXPANDED.store(!cur, Ordering::Release);
            if cur {
                PLUGINS_SCROLL_SEGMENT.store(0, Ordering::Release);
                PLUGINS_SCROLL_RATIO_MILLI.store(0, Ordering::Release);
                PLUGINS_SCROLL_TOP_NONCE.fetch_add(1, Ordering::AcqRel);
            }
            notify_redraw();
        }
        KEY_PLUGINS_SCROLL_TOP => {
            PLUGINS_SCROLL_TOP_NONCE.fetch_add(1, Ordering::AcqRel);
            PLUGINS_SCROLL_SEGMENT.store(0, Ordering::Release);
            PLUGINS_SCROLL_RATIO_MILLI.store(0, Ordering::Release);
            notify_redraw();
        }
        k if (KEY_PLUGINS_SCROLLBAR_STEP_BASE..=KEY_PLUGINS_SCROLLBAR_STEP_BASE + 7).contains(&k) => {
            let seg = (k - KEY_PLUGINS_SCROLLBAR_STEP_BASE) as u8;
            let target_ratio = (seg as f32 / 7.0).clamp(0.0, 1.0);
            PLUGINS_SCROLL_SEGMENT.store(seg, Ordering::Release);
            PLUGINS_SCROLL_RATIO_MILLI.store((target_ratio * 1000.0).round() as u32, Ordering::Release);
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
                                crate::embedded::show_hidden_channels_ui::sync_config_from_host(&host.config);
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
                                crate::embedded::show_hidden_channels_ui::sync_config_from_host(&host.config);
                        }
                    }
                    if let Ok(mut f) = FOCUSED_PLUGIN_STR_IDX.lock() {
                        *f = None;
                    }
                    save_config_to_env();
                    set_status(crate::embedded::i18n::tr_reset_plugin_settings(
                        pv_plugins::i18n::plugin_name(meta.id, meta.name),
                    ));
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
                crate::embedded::i18n::tr_plugin_ui_elements_title(),
                crate::embedded::i18n::tr_plugin_ui_elements_body(),
            );
            notify_redraw();
        }
        KEY_PLUGIN_RESTART_NOTICE => {
            RESTART_REQUIRED.store(false, Ordering::Release);
            show_message_box(
                crate::embedded::i18n::tr_restart_required_title(),
                crate::embedded::i18n::tr_restart_required_body(),
            );
            notify_redraw();
        }
        KEY_THEME_TAB_LOCAL => {
            THEME_SUBTAB.store(0, Ordering::Release);
            notify_redraw();
        }
        KEY_THEME_TAB_STUDIO => {
            THEME_SUBTAB.store(2, Ordering::Release);
            notify_redraw();
        }
        KEY_THEME_TAB_ONLINE => {
            THEME_SUBTAB.store(3, Ordering::Release);
            notify_redraw();
        }
        KEY_THEME_STUDIO_PROJECT_ORIGINAL => {
            create_studio_project(StudioProjectSource::Original, None);
            notify_redraw();
        }
        KEY_THEME_STUDIO_PROJECT_CSS => {
            create_studio_project(StudioProjectSource::Css, None);
            notify_redraw();
        }
        KEY_THEME_STUDIO_PROJECT_CLOSE => {
            if STUDIO_DIRTY.load(Ordering::Acquire) {
                STUDIO_CLOSE_CONFIRM_OPEN.store(true, Ordering::Release);
                notify_redraw();
            } else {
                studio_close_discard();
            }
        }
        k if (KEY_THEME_STUDIO_PROJECT_INSTALLED_BASE
            ..KEY_THEME_STUDIO_PROJECT_INSTALLED_BASE + 20)
            .contains(&k) =>
        {
            let idx = (k - KEY_THEME_STUDIO_PROJECT_INSTALLED_BASE) as usize;
            let themes = list_local_themes();
            if let Some(path) = themes.get(idx) {
                if pv_core::is_theme_pack_path(path) {
                    let pack = path.clone();
                    if apply_packaged_theme_readonly(&pack) {
                        let name = pack
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("theme.pvtheme");
                        set_status(crate::embedded::i18n::tr_studio_project_non_editable_status(
                            name,
                        ));
                    }
                } else {
                    create_studio_project(StudioProjectSource::Installed, Some(idx));
                }
            }
            notify_redraw();
        }
        k if studio_dec_idx(k, STUDIO_PARAM_COUNT).is_some() => {
            if !require_studio_project() {
                return;
            }
            let idx = studio_dec_idx(k, STUDIO_PARAM_COUNT).unwrap_or(0);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                let step = StudioDraft::step_for(idx);
                let min = StudioDraft::min_for(idx);
                if let Some(f) = d.field_mut(idx) {
                    *f = f.saturating_sub(step).max(min);
                }
                d.mark_edited(idx);
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        k if studio_inc_idx(k, STUDIO_PARAM_COUNT).is_some() => {
            if !require_studio_project() {
                return;
            }
            let idx = studio_inc_idx(k, STUDIO_PARAM_COUNT).unwrap_or(0);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                let step = StudioDraft::step_for(idx);
                let max = StudioDraft::max_for(idx);
                if let Some(f) = d.field_mut(idx) {
                    *f = (*f).saturating_add(step).min(max);
                }
                d.mark_edited(idx);
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        KEY_THEME_STUDIO_OPEN_ASSETS => {
            if !require_studio_project() {
                return;
            }
            let ws = studio_workspace_dir();
            ensure_neutral_workspace(&ws);
            let assets = ws.join("assets");
            let _ = std::fs::create_dir_all(&assets);
            open_path_in_shell(&assets);
            set_status(crate::embedded::i18n::tr_theme_pack_workspace_ready(
                &assets.display().to_string(),
            ));
            notify_redraw();
        }
        KEY_THEME_STUDIO_RESET => {
            if !require_studio_project() {
                return;
            }
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                *d = StudioDraft::default();
            }
            studio_project_save_draft();
            apply_studio_draft_live();
            notify_redraw();
        }
        k if (KEY_THEME_STUDIO_BLUR_MODE_BASE..KEY_THEME_STUDIO_BLUR_MODE_BASE + 4).contains(&k) => {
            if !require_studio_project() {
                return;
            }
            let mode = (k - KEY_THEME_STUDIO_BLUR_MODE_BASE) as u8;
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.blur_mode = mode;
                d.mark_bit(STUDIO_BIT_BLUR_MODE);
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        k if (KEY_THEME_STUDIO_PRESET_BASE
            ..KEY_THEME_STUDIO_PRESET_BASE + STUDIO_PRESET_COUNT as u64)
            .contains(&k) =>
        {
            if !require_studio_project() {
                return;
            }
            let idx = (k - KEY_THEME_STUDIO_PRESET_BASE) as usize;
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.apply_preset(idx);
            }
            flush_studio_live_apply_now();
            notify_redraw();
        }
        KEY_SECTION_NITRO_TOGGLE => {
            let cur = SECTION_NITRO_OPEN.load(Ordering::Acquire);
            SECTION_NITRO_OPEN.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_SECTION_NITRO_CUSTOM_TOGGLE => {
            let cur = SECTION_NITRO_CUSTOM_OPEN.load(Ordering::Acquire);
            SECTION_NITRO_CUSTOM_OPEN.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_SECTION_COLOR_PICKER_TOGGLE => {
            let cur = SECTION_COLOR_PICKER_OPEN.load(Ordering::Acquire);
            SECTION_COLOR_PICKER_OPEN.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_SECTION_STUDIO_MEDIA_TOGGLE => {
            let cur = SECTION_STUDIO_MEDIA_OPEN.load(Ordering::Acquire);
            SECTION_STUDIO_MEDIA_OPEN.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_SECTION_STUDIO_COLORS_TOGGLE => {
            let cur = SECTION_STUDIO_COLORS_OPEN.load(Ordering::Acquire);
            SECTION_STUDIO_COLORS_OPEN.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_SECTION_STUDIO_SLIDERS_TOGGLE => {
            let cur = SECTION_STUDIO_SLIDERS_OPEN.load(Ordering::Acquire);
            SECTION_STUDIO_SLIDERS_OPEN.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_SECTION_STUDIO_PACK_TOGGLE => {
            let cur = SECTION_STUDIO_PACK_OPEN.load(Ordering::Acquire);
            SECTION_STUDIO_PACK_OPEN.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_SECTION_VIDEO_VFX_TOGGLE => {
            let cur = SECTION_VIDEO_VFX_OPEN.load(Ordering::Acquire);
            SECTION_VIDEO_VFX_OPEN.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_SECTION_STUDIO_OBJECTS_TOGGLE => {
            let cur = SECTION_STUDIO_OBJECTS_OPEN.load(Ordering::Acquire);
            SECTION_STUDIO_OBJECTS_OPEN.store(!cur, Ordering::Release);
            notify_redraw();
        }
        k if (KEY_THEME_STUDIO_RESET_PARAM_BASE
            ..KEY_THEME_STUDIO_RESET_PARAM_BASE + STUDIO_PARAM_COUNT as u64)
            .contains(&k) =>
        {
            if !require_studio_project() {
                return;
            }
            let idx = (k - KEY_THEME_STUDIO_RESET_PARAM_BASE) as usize;
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                if let Some(f) = d.field_mut(idx) {
                    *f = StudioDraft::default_for(idx);
                }
                d.clear_edited(idx);
            }
            flush_studio_live_apply_now();
            notify_redraw();
        }
        KEY_STUDIO_OBJ_SELECT_GLOBAL => {
            STUDIO_OBJECT_TARGET.store(255, Ordering::Release);
            notify_redraw();
        }
        k if (KEY_STUDIO_OBJ_SELECT_BASE
            ..KEY_STUDIO_OBJ_SELECT_BASE + pv_core::config::STUDIO_OBJECT_COUNT as u64)
            .contains(&k) =>
        {
            let idx = (k - KEY_STUDIO_OBJ_SELECT_BASE) as u8;
            STUDIO_OBJECT_TARGET.store(
                idx.min((pv_core::config::STUDIO_OBJECT_COUNT - 1) as u8),
                Ordering::Release,
            );
            notify_redraw();
        }
        k if (KEY_STUDIO_OBJ_BG_SWATCH_BASE..KEY_STUDIO_OBJ_BG_SWATCH_BASE + 8).contains(&k) => {
            if !require_studio_project() {
                return;
            }
            let s_idx = (k - KEY_STUDIO_OBJ_BG_SWATCH_BASE) as usize;
            if let Some(hex) = THEME_PICKER_SWATCHES.get(s_idx) {
                if let Ok(rgb) = u32::from_str_radix(hex.trim_start_matches('#'), 16) {
                    let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                        .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
                    if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                        d.panel_overrides[obj_idx].bg_rgba = Some((rgb << 8) | 0xFF);
                    }
                    schedule_studio_live_apply();
                    notify_redraw();
                }
            }
        }
        KEY_STUDIO_OBJ_BG_AUTO => {
            if !require_studio_project() {
                return;
            }
            let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.panel_overrides[obj_idx].bg_rgba = None;
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        k if (KEY_STUDIO_OBJ_BORDER_SWATCH_BASE..KEY_STUDIO_OBJ_BORDER_SWATCH_BASE + 8)
            .contains(&k) =>
        {
            if !require_studio_project() {
                return;
            }
            let s_idx = (k - KEY_STUDIO_OBJ_BORDER_SWATCH_BASE) as usize;
            if let Some(hex) = THEME_PICKER_SWATCHES.get(s_idx) {
                if let Ok(rgb) = u32::from_str_radix(hex.trim_start_matches('#'), 16) {
                    let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                        .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
                    if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                        d.panel_overrides[obj_idx].border_rgba = Some((rgb << 8) | 0xFF);
                    }
                    schedule_studio_live_apply();
                    notify_redraw();
                }
            }
        }
        KEY_STUDIO_OBJ_BORDER_AUTO => {
            if !require_studio_project() {
                return;
            }
            let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.panel_overrides[obj_idx].border_rgba = None;
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        k if (KEY_STUDIO_OBJ_ACCENT_SWATCH_BASE..KEY_STUDIO_OBJ_ACCENT_SWATCH_BASE + 8)
            .contains(&k) =>
        {
            if !require_studio_project() {
                return;
            }
            let s_idx = (k - KEY_STUDIO_OBJ_ACCENT_SWATCH_BASE) as usize;
            if let Some(hex) = THEME_PICKER_SWATCHES.get(s_idx) {
                if let Ok(rgb) = u32::from_str_radix(hex.trim_start_matches('#'), 16) {
                    let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                        .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
                    if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                        d.panel_overrides[obj_idx].accent_rgba = Some((rgb << 8) | 0xFF);
                    }
                    schedule_studio_live_apply();
                    notify_redraw();
                }
            }
        }
        KEY_STUDIO_OBJ_ACCENT_AUTO => {
            if !require_studio_project() {
                return;
            }
            let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.panel_overrides[obj_idx].accent_rgba = None;
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        k if (KEY_STUDIO_OBJ_TEXT_SWATCH_BASE..KEY_STUDIO_OBJ_TEXT_SWATCH_BASE + 8)
            .contains(&k) =>
        {
            if !require_studio_project() {
                return;
            }
            let s_idx = (k - KEY_STUDIO_OBJ_TEXT_SWATCH_BASE) as usize;
            if let Some(hex) = THEME_PICKER_SWATCHES.get(s_idx) {
                if let Ok(rgb) = u32::from_str_radix(hex.trim_start_matches('#'), 16) {
                    let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                        .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
                    if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                        d.panel_overrides[obj_idx].text_rgba = Some((rgb << 8) | 0xFF);
                    }
                    schedule_studio_live_apply();
                    notify_redraw();
                }
            }
        }
        KEY_STUDIO_OBJ_TEXT_AUTO => {
            if !require_studio_project() {
                return;
            }
            let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.panel_overrides[obj_idx].text_rgba = None;
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        KEY_STUDIO_OBJ_ALPHA_DEC | KEY_STUDIO_OBJ_ALPHA_INC => {
            if !require_studio_project() {
                return;
            }
            let inc = key == KEY_STUDIO_OBJ_ALPHA_INC;
            let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                let cur = d.panel_overrides[obj_idx].opacity_pct.unwrap_or(50);
                let next = if inc {
                    cur.saturating_add(5).min(100)
                } else {
                    cur.saturating_sub(5)
                };
                d.panel_overrides[obj_idx].opacity_pct = Some(next);
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        KEY_STUDIO_OBJ_BORDER_ALPHA_DEC | KEY_STUDIO_OBJ_BORDER_ALPHA_INC => {
            if !require_studio_project() {
                return;
            }
            let inc = key == KEY_STUDIO_OBJ_BORDER_ALPHA_INC;
            let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                let cur = d.panel_overrides[obj_idx].border_alpha_pct.unwrap_or(50);
                let next = if inc {
                    cur.saturating_add(5).min(100)
                } else {
                    cur.saturating_sub(5)
                };
                d.panel_overrides[obj_idx].border_alpha_pct = Some(next);
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        KEY_STUDIO_OBJ_ACCENT_ALPHA_DEC | KEY_STUDIO_OBJ_ACCENT_ALPHA_INC => {
            if !require_studio_project() {
                return;
            }
            let inc = key == KEY_STUDIO_OBJ_ACCENT_ALPHA_INC;
            let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                let cur = d.panel_overrides[obj_idx].accent_alpha_pct.unwrap_or(50);
                let next = if inc {
                    cur.saturating_add(5).min(100)
                } else {
                    cur.saturating_sub(5)
                };
                d.panel_overrides[obj_idx].accent_alpha_pct = Some(next);
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        KEY_STUDIO_OBJ_TEXT_ALPHA_DEC | KEY_STUDIO_OBJ_TEXT_ALPHA_INC => {
            if !require_studio_project() {
                return;
            }
            let inc = key == KEY_STUDIO_OBJ_TEXT_ALPHA_INC;
            let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                let cur = d.panel_overrides[obj_idx].text_alpha_pct.unwrap_or(50);
                let next = if inc {
                    cur.saturating_add(5).min(100)
                } else {
                    cur.saturating_sub(5)
                };
                d.panel_overrides[obj_idx].text_alpha_pct = Some(next);
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        KEY_STUDIO_OBJ_ALPHA_RESET => {
            if !require_studio_project() {
                return;
            }
            let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.panel_overrides[obj_idx].opacity_pct = None;
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        KEY_STUDIO_OBJ_BORDER_ALPHA_RESET => {
            if !require_studio_project() {
                return;
            }
            let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.panel_overrides[obj_idx].border_alpha_pct = None;
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        KEY_STUDIO_OBJ_ACCENT_ALPHA_RESET => {
            if !require_studio_project() {
                return;
            }
            let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.panel_overrides[obj_idx].accent_alpha_pct = None;
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        KEY_STUDIO_OBJ_TEXT_ALPHA_RESET => {
            if !require_studio_project() {
                return;
            }
            let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.panel_overrides[obj_idx].text_alpha_pct = None;
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        KEY_STUDIO_OBJ_RESET => {
            if !require_studio_project() {
                return;
            }
            let obj_idx = (STUDIO_OBJECT_TARGET.load(Ordering::Acquire) as usize)
                .min(pv_core::config::STUDIO_OBJECT_COUNT - 1);
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.panel_overrides[obj_idx] = pv_core::config::PanelObjectOverride::default();
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        KEY_STUDIO_PROJECT_NEW => {
            let cur = STUDIO_PROJECT_PICKER_OPEN.load(Ordering::Acquire);
            STUDIO_PROJECT_PICKER_OPEN.store(!cur, Ordering::Release);
            STUDIO_PROJECT_SWITCHER_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_STUDIO_PROJECT_NEW_CANCEL => {
            STUDIO_PROJECT_PICKER_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_STUDIO_PROJECT_SWITCH_TOGGLE => {
            let cur = STUDIO_PROJECT_SWITCHER_OPEN.load(Ordering::Acquire);
            STUDIO_PROJECT_SWITCHER_OPEN.store(!cur, Ordering::Release);
            STUDIO_PROJECT_PICKER_OPEN.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_STUDIO_PROJECT_NON_EDITABLE_BACK => {
            studio_clear_non_editable_project();
            notify_redraw();
        }
        KEY_STUDIO_PROJECT_NON_EDITABLE_DELETE => {
            if let Some(view) = studio_non_editable_project() {
                if view.deletable {
                    studio_project_delete(&view.meta.id);
                    set_status(crate::embedded::i18n::tr_studio_project_deleted());
                    notify_redraw();
                }
            }
        }
        KEY_STUDIO_PROJECT_NON_EDITABLE_UNPACK => {
            if let Some(view) = studio_non_editable_project() {
                if let Some(pack) = view.unpack_pack {
                    unpack_pack_into_new_project(&pack);
                }
            }
            notify_redraw();
        }
        KEY_STUDIO_PROJECT_RENAME_FOCUS => {
            if !STUDIO_RENAME_FOCUSED.load(Ordering::Acquire) {
                if let Ok(mut inp) = STUDIO_RENAME_INPUT.lock() {
                    *inp = studio_active_project_name();
                }
                STUDIO_RENAME_FOCUSED.store(true, Ordering::Release);
                notify_redraw();
            }
        }
        KEY_STUDIO_PROJECT_RENAME_SAVE => {
            save_studio_project_rename();
            STUDIO_RENAME_FOCUSED.store(false, Ordering::Release);
            notify_redraw();
        }
        KEY_STUDIO_PROJECT_EXPORT => {
            if !require_studio_project() {
                return;
            }
            let ws = studio_workspace_dir();
            ensure_neutral_workspace(&ws);
            let raw_name = studio_active_project_name();
            let safe_name: String = raw_name
                .chars()
                .map(|c| {
                    if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                        '_'
                    } else {
                        c
                    }
                })
                .collect();
            let base_name = if safe_name.trim().is_empty() {
                "my-custom-theme".to_string()
            } else {
                safe_name.trim().to_string()
            };
            let out_name = format!("{base_name}.pvtheme");
            let out_path = themes_dir().join(&out_name);
            match pv_core::pack_theme_workspace(&ws, &out_path) {
                Ok(count) => {
                    set_status(crate::embedded::i18n::tr_theme_pack_built(&out_name, count));
                }
                Err(e) => set_status(format!("Pack failed: {e}")),
            }
            notify_redraw();
        }
        k if (KEY_STUDIO_PROJECT_SWITCH_BASE..KEY_STUDIO_PROJECT_SWITCH_BASE + 30).contains(&k) => {
            let idx = (k - KEY_STUDIO_PROJECT_SWITCH_BASE) as usize;
            let projects = studio_list_projects();
            if let Some(meta) = projects.get(idx) {
                if let Err(reason) = studio_project_editability(meta) {
                    studio_show_non_editable_project(meta, reason);
                    set_status(crate::embedded::i18n::tr_studio_project_non_editable_status(
                        &meta.name,
                    ));
                    notify_redraw();
                } else {
                    match studio_project_switch(&meta.id) {
                        Ok(_) => {
                            apply_studio_draft_live();
                            set_status(crate::embedded::i18n::tr_studio_project_switched(&meta.name));
                        }
                        Err(_) => {
                            studio_show_non_editable_project(
                                meta,
                                StudioProjectEditBlock::Unavailable,
                            );
                            set_status(crate::embedded::i18n::tr_studio_project_non_editable_status(
                                &meta.name,
                            ));
                        }
                    }
                    notify_redraw();
                }
            }
        }
        k if (KEY_STUDIO_PROJECT_DELETE_BASE..KEY_STUDIO_PROJECT_DELETE_BASE + 30).contains(&k) => {
            let idx = (k - KEY_STUDIO_PROJECT_DELETE_BASE) as usize;
            let projects = studio_list_projects();
            if let Some(meta) = projects.get(idx) {
                studio_project_delete(&meta.id);
                set_status(crate::embedded::i18n::tr_studio_project_deleted());
                notify_redraw();
            }
        }
        k if (KEY_THEME_STUDIO_TRACK_BASE..KEY_THEME_STUDIO_TRACK_BASE + 32).contains(&k)
            || (KEY_THEME_RGB_TRACK_BASE..KEY_THEME_RGB_TRACK_BASE + 6).contains(&k)
            || (KEY_THEME_STUDIO_OBJ_TRACK_BASE..KEY_THEME_STUDIO_OBJ_TRACK_BASE + 4).contains(&k)
            || k == KEY_THEME_VIDEO_TIMELINE_TRACK =>
        {
            crate::embedded::pages::win32_input::handle_track_click_from_cursor(k);
        }
        KEY_THEME_NITRO_CLEAR => {
            studio_close_on_external_css();
            if let Ok(mut host) = host_state().lock() {
                host.config.theme.nitro_preset = None;
                host.config.theme.nitro_custom = None;
            }
            save_config_to_env();
            refresh_theme_overlay_from_host();
            mark_theme_dirty();
            let _ = apply_theme_now();
            set_status(crate::embedded::i18n::tr_cleared_theme_overrides());
            notify_redraw();
        }
        k if (KEY_COLOR_SWATCH_EXTRA_BASE..KEY_COLOR_SWATCH_EXTRA_BASE + 12).contains(&k) => {
            let s_idx = (k - KEY_COLOR_SWATCH_EXTRA_BASE) as usize;
            if let Some(hex) = THEME_PICKER_SWATCHES.get(s_idx) {
                if let Some(rgb) = u32::from_str_radix(hex.trim_start_matches('#'), 16).ok() {
                    apply_extra_picker_rgba((rgb << 8) | 0xFF);
                    notify_redraw();
                }
            }
        }
        k if (KEY_COLOR_RGB_DEC_EXTRA_BASE..KEY_COLOR_RGB_DEC_EXTRA_BASE + 3).contains(&k) => {
            let ch = (k - KEY_COLOR_RGB_DEC_EXTRA_BASE) as usize;
            adjust_extra_picker_channel(ch, -16);
            notify_redraw();
        }
        k if (KEY_COLOR_RGB_INC_EXTRA_BASE..KEY_COLOR_RGB_INC_EXTRA_BASE + 3).contains(&k) => {
            let ch = (k - KEY_COLOR_RGB_INC_EXTRA_BASE) as usize;
            adjust_extra_picker_channel(ch, 16);
            notify_redraw();
        }
        k if (KEY_COLOR_RGB_STEP_EXTRA_BASE..KEY_COLOR_RGB_STEP_EXTRA_BASE + 48).contains(&k) => {
            let off = (k - KEY_COLOR_RGB_STEP_EXTRA_BASE) as usize;
            let ch = off / 16;
            let seg = off % 16;
            let val = (seg * 17) as u8;
            set_extra_picker_channel(ch, val);
            notify_redraw();
        }
        k if (KEY_PALETTE_TARGET_BASE..KEY_PALETTE_TARGET_BASE + 3).contains(&k) => {
            let idx = (k - KEY_PALETTE_TARGET_BASE) as u8;
            STUDIO_PALETTE_TARGET.store(idx, Ordering::Release);
            notify_redraw();
        }
        KEY_THEME_NITRO_CUSTOM_TARGET_C1 | KEY_THEME_NITRO_CUSTOM_TARGET_C2 => {
            let idx = if key == KEY_THEME_NITRO_CUSTOM_TARGET_C1 { 0 } else { 1 };
            NITRO_PALETTE_TARGET.store(idx, Ordering::Release);
            notify_redraw();
        }
        KEY_PALETTE_PANEL_AUTO => {
            if !require_studio_project() {
                return;
            }
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.panel_rgba = None;
                d.mark_bit(STUDIO_BIT_PANEL);
            }
            schedule_studio_live_apply();
            notify_redraw();
        }
        k if (KEY_THEME_NITRO_PRESET_BASE..KEY_THEME_NITRO_PRESET_BASE + 24).contains(&k) => {
            studio_close_on_external_css();
            let pid = (k - KEY_THEME_NITRO_PRESET_BASE) as u32;
            let (disabled, clear_bg) = if let Ok(mut host) = host_state().lock() {
                let res = clear_conflicting_theme_modes(
                    &mut host.config.theme,
                    ThemeOverrideMode::NitroPreset,
                );
                host.config.theme.nitro_preset = Some(pid);
                res
            } else {
                (Vec::new(), false)
            };
            if clear_bg {
                crate::backdrop::update_config(None);
            }
            save_config_to_env();
            refresh_theme_overlay_from_host();
            mark_theme_dirty();
            let _ = apply_theme_now();
            notify_disabled_conflicts(disabled, ThemeOverrideMode::NitroPreset);
            let name = crate::theme_overlay::NITRO_PRESETS
                .iter()
                .find(|p| p.id == pid)
                .map(|p| p.name)
                .unwrap_or("Nitro");
            set_status(crate::embedded::i18n::tr_nitro_preset_applied(name));
            notify_redraw();
        }
        KEY_THEME_NITRO_CUSTOM_DARK_TOGGLE => {
            let updated = if let Ok(mut nc) = NITRO_CUSTOM_DRAFT.lock() {
                if nc.color1.is_empty() {
                    *nc = pv_core::NitroCustomThemeConfig::default();
                }
                nc.dark = !nc.dark;
                Some(nc.clone())
            } else {
                None
            };
            if let Some(nc) = updated {
                let is_active = host_state()
                    .lock()
                    .map(|mut host| {
                        if host.config.theme.nitro_custom.is_some() {
                            host.config.theme.nitro_custom = Some(nc);
                            true
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false);
                if is_active {
                    save_config_to_env();
                    refresh_theme_overlay_from_host();
                    mark_theme_dirty();
                    let _ = apply_theme_now();
                }
            }
            notify_redraw();
        }
        k if (KEY_THEME_NITRO_CUSTOM_ANGLE_BASE..KEY_THEME_NITRO_CUSTOM_ANGLE_BASE + 8)
            .contains(&k) =>
        {
            let ai = (k - KEY_THEME_NITRO_CUSTOM_ANGLE_BASE) as usize;
            const ANGLES: [f32; 8] = [0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0];
            if let Some(&deg) = ANGLES.get(ai) {
                let updated = if let Ok(mut nc) = NITRO_CUSTOM_DRAFT.lock() {
                    if nc.color1.is_empty() {
                        *nc = pv_core::NitroCustomThemeConfig::default();
                    }
                    nc.angle_deg = deg;
                    Some(nc.clone())
                } else {
                    None
                };
                if let Some(nc) = updated {
                    let is_active = host_state()
                        .lock()
                        .map(|mut host| {
                            if host.config.theme.nitro_custom.is_some() {
                                host.config.theme.nitro_custom = Some(nc);
                                true
                            } else {
                                false
                            }
                        })
                        .unwrap_or(false);
                    if is_active {
                        save_config_to_env();
                        refresh_theme_overlay_from_host();
                        mark_theme_dirty();
                        let _ = apply_theme_now();
                    }
                }
                notify_redraw();
            }
        }
        KEY_THEME_NITRO_CUSTOM_INTENSITY_DEC | KEY_THEME_NITRO_CUSTOM_INTENSITY_INC => {
            let delta = if key == KEY_THEME_NITRO_CUSTOM_INTENSITY_INC {
                10.0
            } else {
                -10.0
            };
            let updated = if let Ok(mut nc) = NITRO_CUSTOM_DRAFT.lock() {
                if nc.color1.is_empty() {
                    *nc = pv_core::NitroCustomThemeConfig::default();
                }
                nc.intensity = (nc.intensity + delta).clamp(0.0, 100.0);
                Some(nc.clone())
            } else {
                None
            };
            if let Some(nc) = updated {
                let is_active = host_state()
                    .lock()
                    .map(|mut host| {
                        if host.config.theme.nitro_custom.is_some() {
                            host.config.theme.nitro_custom = Some(nc);
                            true
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false);
                if is_active {
                    save_config_to_env();
                    refresh_theme_overlay_from_host();
                    mark_theme_dirty();
                    let _ = apply_theme_now();
                }
            }
            notify_redraw();
        }
        KEY_THEME_NITRO_CUSTOM_APPLY => {
            studio_close_on_external_css();
            let nc = NITRO_CUSTOM_DRAFT
                .lock()
                .map(|g| {
                    if g.color1.is_empty() {
                        pv_core::NitroCustomThemeConfig::default()
                    } else {
                        g.clone()
                    }
                })
                .unwrap_or_default();
            let (disabled, clear_bg) = if let Ok(mut host) = host_state().lock() {
                let res = clear_conflicting_theme_modes(
                    &mut host.config.theme,
                    ThemeOverrideMode::NitroCustom,
                );
                host.config.theme.nitro_custom = Some(nc);
                res
            } else {
                (Vec::new(), false)
            };
            if clear_bg {
                crate::backdrop::update_config(None);
            }
            save_config_to_env();
            refresh_theme_overlay_from_host();
            mark_theme_dirty();
            let _ = apply_theme_now();
            notify_disabled_conflicts(disabled, ThemeOverrideMode::NitroCustom);
            set_status(crate::embedded::i18n::tr_nitro_custom_applied());
            notify_redraw();
        }
        KEY_THEME_STUDIO_UPLOAD_MEDIA => {
            if !require_studio_project() {
                return;
            }
            let dismissed = host_state()
                .lock()
                .map(|h| h.config.video.perf_warn_video_dismissed)
                .unwrap_or(false);
            if !dismissed {
                crate::embedded::modal::open_perf_warn_modal(
                    crate::embedded::modal::PerfWarnKind::OpenMediaLibrary,
                );
            } else {
                crate::embedded::modal::open_media_library_modal();
            }
        }
        KEY_MEDIA_LIB_OPEN_PRESETS => {
            let presets = crate::media_library_dir().join("presets");
            let _ = std::fs::create_dir_all(&presets);
            open_path_in_shell(&presets);
            notify_redraw();
        }
        KEY_MEDIA_LIB_IMPORT_NEW => {
            if crate::embedded::modal::is_media_lib_busy() {
                return;
            }
            std::thread::Builder::new()
                .name("pv-import-media-lib".to_string())
                .spawn(|| {
                    let Some(src) = (unsafe { crate::ui::pick_media_file_dialog() }) else {
                        return;
                    };
                    let disp = src
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("media")
                        .to_string();
                    crate::embedded::modal::set_media_lib_busy(Some((
                        crate::embedded::i18n::tr_media_lib_importing(&disp, 0),
                        0,
                    )));
                    crate::embedded::gpui::request_redraw_from_worker();
                    let mut last_pct: u8 = 0;
                    let mut last_tick = std::time::Instant::now();
                    let res = pv_core::media_library::import_media_to_library_with_progress(
                        &crate::media_library_dir(),
                        &src,
                        &mut |copied, total| {
                            let pct = if total > 0 {
                                ((copied.saturating_mul(100)) / total).min(100) as u8
                            } else {
                                0
                            };
                            if pct >= last_pct.saturating_add(2)
                                || pct == 100
                                || last_tick.elapsed() >= std::time::Duration::from_millis(120)
                            {
                                last_pct = pct;
                                last_tick = std::time::Instant::now();
                                crate::embedded::modal::set_media_lib_busy(Some((
                                    crate::embedded::i18n::tr_media_lib_importing(&disp, pct),
                                    pct,
                                )));
                                crate::embedded::gpui::request_redraw_from_worker();
                            }
                        },
                    );
                    crate::embedded::modal::set_media_lib_busy(None);
                    match res {
                        Ok(item) => {
                            crate::embedded::modal::refresh_media_library_items();
                            set_status(crate::embedded::i18n::tr_studio_media_uploaded(
                                &item.display_name,
                            ));
                        }
                        Err(e) => set_status(format!("Media import error: {e}")),
                    }
                    crate::embedded::gpui::request_redraw_from_worker();
                })
                .ok();
        }
        k if (KEY_MEDIA_LIB_ITEM_BASE..KEY_MEDIA_LIB_ITEM_BASE + 100).contains(&k) => {
            if crate::embedded::modal::is_media_lib_busy() {
                return;
            }
            let idx = (k - KEY_MEDIA_LIB_ITEM_BASE) as usize;
            if let Some(item) = crate::embedded::modal::get_media_library_item(idx) {
                start_async_media_item_install(item);
            }
        }
        k if (KEY_MEDIA_LIB_DELETE_BASE..KEY_MEDIA_LIB_DELETE_BASE + 100).contains(&k) => {
            let idx = (k - KEY_MEDIA_LIB_DELETE_BASE) as usize;
            if let Some(item) = crate::embedded::modal::get_media_library_item(idx) {
                if !item.is_preset {
                    let _ = pv_core::media_library::delete_media_from_library(
                        &crate::media_library_dir(),
                        &item.id,
                    );
                    crate::embedded::modal::refresh_media_library_items();
                    notify_redraw();
                }
            }
        }
        KEY_PERF_WARN_CONTINUE => {
            if let Some((kind, dont_show)) = crate::embedded::modal::take_perf_warn_state() {
                if dont_show {
                    if let Ok(mut host) = host_state().lock() {
                        match kind {
                            crate::embedded::modal::PerfWarnKind::QuickCssEnable => {
                                host.config.video.perf_warn_quickcss_dismissed = true;
                            }
                            crate::embedded::modal::PerfWarnKind::OpenMediaLibrary
                            | crate::embedded::modal::PerfWarnKind::ActivateThemeFile(_) => {
                                host.config.video.perf_warn_video_dismissed = true;
                            }
                        }
                    }
                    save_config_to_env();
                }
                match kind {
                    crate::embedded::modal::PerfWarnKind::QuickCssEnable => {
                        studio_close_on_external_css();
                        let _ = set_quickcss_enabled(true);
                        set_status(crate::embedded::i18n::tr_quickcss_toggled_status(true));
                        notify_redraw();
                    }
                    crate::embedded::modal::PerfWarnKind::OpenMediaLibrary => {
                        crate::embedded::modal::open_media_library_modal();
                    }
                    crate::embedded::modal::PerfWarnKind::ActivateThemeFile(idx) => {
                        activate_local_theme_by_idx(idx);
                    }
                }
            }
        }
        KEY_VIDEO_AUDIO_TOGGLE => {
            if let Ok(mut host) = host_state().lock() {
                host.config.video.audio_enabled = !host.config.video.audio_enabled;
                crate::video_audio::sync_from_config(&host.config.video);
            }
            crate::video_backdrop::sync_audio_worker_if_enabled();
            save_config_to_env();
            notify_redraw();
        }
        KEY_VIDEO_AUDIO_VOL_DEC | KEY_VIDEO_AUDIO_VOL_INC => {
            let inc = key == KEY_VIDEO_AUDIO_VOL_INC;
            if let Ok(mut host) = host_state().lock() {
                host.config.video.audio_volume = if inc {
                    host.config.video.audio_volume.saturating_add(10).min(100)
                } else {
                    host.config.video.audio_volume.saturating_sub(10)
                };
                crate::video_audio::sync_from_config(&host.config.video);
            }
            save_config_to_env();
            notify_redraw();
        }
        k if (KEY_VIDEO_VC_MODE_BASE..KEY_VIDEO_VC_MODE_BASE + 3).contains(&k) => {
            let mode = (k - KEY_VIDEO_VC_MODE_BASE) as u8;
            if let Ok(mut host) = host_state().lock() {
                host.config.video.vc_behavior = mode;
                crate::video_audio::sync_from_config(&host.config.video);
            }
            save_config_to_env();
            notify_redraw();
        }
        k if (KEY_VIDEO_OTHER_APP_BASE..KEY_VIDEO_OTHER_APP_BASE + 3).contains(&k) => {
            let mode = (k - KEY_VIDEO_OTHER_APP_BASE) as u8;
            if let Ok(mut host) = host_state().lock() {
                host.config.video.other_audio_behavior = mode;
                crate::video_audio::sync_from_config(&host.config.video);
            }
            save_config_to_env();
            notify_redraw();
        }
        k if (KEY_VIDEO_AUTOPAUSE_BASE..KEY_VIDEO_AUTOPAUSE_BASE + 3).contains(&k) => {
            let mode = (k - KEY_VIDEO_AUTOPAUSE_BASE) as u8;
            if let Ok(mut host) = host_state().lock() {
                host.config.video.auto_pause_mode = mode;
                crate::video_audio::sync_from_config(&host.config.video);
            }
            save_config_to_env();
            notify_redraw();
        }
        KEY_VIDEO_UNFOCUSED_LOW_FPS => {
            if let Ok(mut host) = host_state().lock() {
                host.config.video.unfocused_low_fps = !host.config.video.unfocused_low_fps;
                crate::video_audio::sync_from_config(&host.config.video);
            }
            save_config_to_env();
            notify_redraw();
        }
        KEY_VIDEO_VC_STREAM_PAUSE => {
            if let Ok(mut host) = host_state().lock() {
                host.config.video.pause_on_vc_stream = !host.config.video.pause_on_vc_stream;
                crate::video_audio::sync_from_config(&host.config.video);
            }
            save_config_to_env();
            notify_redraw();
        }
        k if (KEY_VIDEO_BG_FIT_BASE..KEY_VIDEO_BG_FIT_BASE + 4).contains(&k) => {
            let fit = (k - KEY_VIDEO_BG_FIT_BASE) as u8;
            if let Ok(mut host) = host_state().lock() {
                host.config.video.bg_fit = fit;
                crate::video_audio::sync_from_config(&host.config.video);
            }
            save_config_to_env();
            notify_redraw();
        }
        KEY_THEME_STUDIO_CLEAR_MEDIA => {
            if !require_studio_project() {
                return;
            }
            let ws = studio_workspace_dir();
            let assets = ws.join("assets");
            if let Ok(rd) = std::fs::read_dir(&assets) {
                for ent in rd.flatten() {
                    let _ = std::fs::remove_file(ent.path());
                }
            }
            if let Ok(mut m) = THEME_STUDIO_MEDIA.lock() {
                *m = None;
            }
            let manifest_path = ws.join("manifest.json");
            if let Ok(raw) = std::fs::read_to_string(&manifest_path) {
                if let Ok(mut mf) = serde_json::from_str::<pv_core::ThemePackManifest>(&raw) {
                    mf.background = None;
                    mf.background_display_name = None;
                    if let Ok(updated) = serde_json::to_string_pretty(&mf) {
                        let _ = std::fs::write(&manifest_path, updated);
                    }
                }
            }
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                if studio_project_source() == Some(StudioProjectSource::Installed) {
                    d.mark_bit(STUDIO_BIT_BG_CLEAR);
                }
            }
            studio_project_save_draft();
            crate::backdrop::update_config(None);
            apply_studio_draft_live();
            notify_redraw();
        }
        KEY_THEME_VIDEO_SEEK_BACK_10S | KEY_THEME_VIDEO_SEEK_FWD_10S => {
            if !require_studio_project() {
                return;
            }
            let delta_ms = if key == KEY_THEME_VIDEO_SEEK_FWD_10S {
                10_000
            } else {
                -10_000
            };
            crate::video_backdrop::seek_relative_ms(delta_ms);
            notify_redraw();
        }
        KEY_THEME_VIDEO_PLAY_PAUSE => {
            if !require_studio_project() {
                return;
            }
            let next_paused = if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.video_paused = !d.video_paused;
                d.mark_bit(STUDIO_BIT_VIDEO);
                d.video_paused
            } else {
                false
            };
            studio_project_save_draft();
            crate::video_backdrop::set_playback_state(|s| s.paused = next_paused);
            notify_redraw();
        }
        k if (KEY_THEME_VIDEO_LOOP_BASE..KEY_THEME_VIDEO_LOOP_BASE + 3).contains(&k) => {
            if !require_studio_project() {
                return;
            }
            let mode = (k - KEY_THEME_VIDEO_LOOP_BASE) as u8;
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.video_loop_mode = mode;
                d.mark_bit(STUDIO_BIT_VIDEO);
            }
            studio_project_save_draft();
            crate::video_backdrop::set_playback_state(|s| s.loop_mode = mode);
            notify_redraw();
        }
        KEY_THEME_VIDEO_SPEED_DEC | KEY_THEME_VIDEO_SPEED_INC => {
            if !require_studio_project() {
                return;
            }
            let inc = key == KEY_THEME_VIDEO_SPEED_INC;
            let next_speed = if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.video_speed_pct = if inc {
                    d.video_speed_pct.saturating_add(25).min(200)
                } else {
                    d.video_speed_pct.saturating_sub(25).max(25)
                };
                d.mark_bit(STUDIO_BIT_VIDEO);
                d.video_speed_pct
            } else {
                100
            };
            studio_project_save_draft();
            crate::video_backdrop::set_playback_state(|s| s.speed_pct = next_speed);
            notify_redraw();
        }
        KEY_THEME_VIDEO_MIRROR => {
            if !require_studio_project() {
                return;
            }
            let next_m = if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.video_mirror = !d.video_mirror;
                d.mark_bit(STUDIO_BIT_VIDEO);
                d.video_mirror
            } else {
                false
            };
            studio_project_save_draft();
            crate::video_backdrop::set_playback_state(|s| s.mirror = next_m);
            notify_redraw();
        }
        KEY_THEME_VIDEO_GRAYSCALE => {
            if !require_studio_project() {
                return;
            }
            let next_g = if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.video_grayscale = !d.video_grayscale;
                d.mark_bit(STUDIO_BIT_VIDEO);
                d.video_grayscale
            } else {
                false
            };
            studio_project_save_draft();
            crate::video_backdrop::set_playback_state(|s| s.grayscale = next_g);
            notify_redraw();
        }
        KEY_THEME_VIDEO_VIGNETTE_DEC | KEY_THEME_VIDEO_VIGNETTE_INC => {
            if !require_studio_project() {
                return;
            }
            let inc = key == KEY_THEME_VIDEO_VIGNETTE_INC;
            let next_v = if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                d.video_vignette_pct = if inc {
                    d.video_vignette_pct.saturating_add(15).min(100)
                } else {
                    d.video_vignette_pct.saturating_sub(15)
                };
                d.mark_bit(STUDIO_BIT_VIDEO);
                d.video_vignette_pct
            } else {
                0
            };
            studio_project_save_draft();
            crate::video_backdrop::set_playback_state(|s| s.vignette_pct = next_v);
            notify_redraw();
        }
        k if (KEY_THEME_VIDEO_FPS_BASE..KEY_THEME_VIDEO_FPS_BASE + 8).contains(&k) => {
            const FPS_OPTIONS: [u8; 8] = [0, 15, 24, 30, 60, 120, 144, 240];
            let fps = FPS_OPTIONS[(k - KEY_THEME_VIDEO_FPS_BASE) as usize];
            let active_media = super::themes::resolve_active_media_name();
            if !crate::video_backdrop::is_fps_allowed(fps, active_media.as_deref()) {
                return;
            }
            if fps > 60 {
                let label = fps.to_string();
                let modal = pv_core::ModalDef {
                    id: "pv_video_high_fps_warning".to_string(),
                    title: crate::embedded::i18n::tr_studio_video_high_perf_title().to_string(),
                    content: crate::embedded::i18n::tr_studio_video_high_perf_body(true, &label),
                    actions: vec![
                        pv_core::ModalAction {
                            id: "cancel".to_string(),
                            label: crate::embedded::i18n::tr_studio_video_high_perf_cancel().to_string(),
                            variant: pv_core::ModalActionVariant::Secondary,
                        },
                        pv_core::ModalAction {
                            id: "confirm".to_string(),
                            label: crate::embedded::i18n::tr_studio_video_high_perf_confirm().to_string(),
                            variant: pv_core::ModalActionVariant::Critical,
                        },
                    ],
                    checkbox_label: None,
                    tabs: Vec::new(),
                };
                pv_core::open_modal(
                    modal,
                    Some(std::sync::Arc::new(move |res| {
                        if res.action_id.as_deref() == Some("confirm") {
                            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                                d.video_fps_limit = fps;
                            }
                            crate::video_backdrop::set_playback_state(|s| s.fps_limit = fps);
                            notify_redraw();
                        }
                    })),
                );
            } else {
                if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                    d.video_fps_limit = fps;
                }
                crate::video_backdrop::set_playback_state(|s| s.fps_limit = fps);
            }
            notify_redraw();
        }
        k if (KEY_THEME_VIDEO_QUALITY_BASE..KEY_THEME_VIDEO_QUALITY_BASE + 7).contains(&k) => {
            let q = (k - KEY_THEME_VIDEO_QUALITY_BASE) as u8;
            let active_media = super::themes::resolve_active_media_name();
            if !crate::video_backdrop::is_quality_allowed(q, active_media.as_deref()) {
                return;
            }
            if q > 4 {
                let label = crate::embedded::i18n::tr_studio_video_quality(q);
                let modal = pv_core::ModalDef {
                    id: "pv_video_high_quality_warning".to_string(),
                    title: crate::embedded::i18n::tr_studio_video_high_perf_title().to_string(),
                    content: crate::embedded::i18n::tr_studio_video_high_perf_body(false, label),
                    actions: vec![
                        pv_core::ModalAction {
                            id: "cancel".to_string(),
                            label: crate::embedded::i18n::tr_studio_video_high_perf_cancel().to_string(),
                            variant: pv_core::ModalActionVariant::Secondary,
                        },
                        pv_core::ModalAction {
                            id: "confirm".to_string(),
                            label: crate::embedded::i18n::tr_studio_video_high_perf_confirm().to_string(),
                            variant: pv_core::ModalActionVariant::Critical,
                        },
                    ],
                    checkbox_label: None,
                    tabs: Vec::new(),
                };
                pv_core::open_modal(
                    modal,
                    Some(std::sync::Arc::new(move |res| {
                        if res.action_id.as_deref() == Some("confirm") {
                            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                                d.video_quality = q;
                            }
                            crate::video_backdrop::set_quality(q);
                            notify_redraw();
                        }
                    })),
                );
            } else {
                if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                    d.video_quality = q;
                }
                crate::video_backdrop::set_quality(q);
            }
            notify_redraw();
        }
        KEY_THEME_STUDIO_APPLY_PREVIEW => {
            if !require_studio_project() {
                return;
            }
            apply_studio_draft_live();
            notify_redraw();
        }
        KEY_OPEN_SETTINGS_DIR => {
            let dir = settings_dir();
            let _ = std::fs::create_dir_all(&dir);
            open_path_in_shell(&dir);
            set_status(crate::embedded::i18n::tr_opened_settings_folder(
                &dir.display().to_string(),
            ));
            notify_redraw();
        }
        KEY_OPEN_THEMES_DIR => {
            let dir = themes_dir();
            let _ = std::fs::create_dir_all(&dir);
            open_path_in_shell(&dir);
            set_status(crate::embedded::i18n::tr_opened_themes_folder(
                &dir.display().to_string(),
            ));
            notify_redraw();
        }
        KEY_RELOAD_THEMES => {
            let css_len = host_state()
                .lock()
                .ok()
                .and_then(|h| h.config.theme.css.as_ref().map(|s| s.len()))
                .unwrap_or(0);
            let count = list_local_themes().len();
            let msg = crate::embedded::i18n::tr_reloaded_themes(count, css_len);
            if let Ok(mut h) = host_state().lock() {
                h.push_notification(
                    "Themes",
                    msg.clone(),
                    "Themes",
                    pv_core::NotificationKind::Success,
                );
            }
            set_status(msg);
            notify_redraw();
        }
        KEY_ENABLE_CSS => {
            let next_on = host_state()
                .lock()
                .map(|h| h.config.theme.css.is_none())
                .unwrap_or(true);
            if next_on {
                let dismissed = host_state()
                    .lock()
                    .map(|h| h.config.video.perf_warn_quickcss_dismissed)
                    .unwrap_or(false);
                if !dismissed {
                    crate::embedded::modal::open_perf_warn_modal(
                        crate::embedded::modal::PerfWarnKind::QuickCssEnable,
                    );
                    return;
                }
            }
            if next_on {
                studio_close_on_external_css();
            }
            let _ = set_quickcss_enabled(next_on);
            set_status(crate::embedded::i18n::tr_quickcss_toggled_status(next_on));
            notify_redraw();
        }
        KEY_BACKUP_EXPORT => {
            match export_settings_json() {
                Ok(p) => {
                    let p_str = p.display().to_string();
                    let msg = crate::embedded::i18n::tr_exported_status(&p_str);
                    if let Ok(mut h) = host_state().lock() {
                        h.push_notification(
                            crate::embedded::i18n::tr_backup_exported_title(),
                            msg.clone(),
                            "Backup",
                            pv_core::NotificationKind::Success,
                        );
                    }
                    set_status(msg);
                    show_message_box(
                        crate::embedded::i18n::tr_backup_exported_title(),
                        &crate::embedded::i18n::tr_backup_exported_body(&p_str),
                    );
                }
                Err(e) => {
                    set_status(crate::embedded::i18n::tr_export_failed_status(&e.to_string()));
                    show_message_box(
                        crate::embedded::i18n::tr_export_failed_title(),
                        &crate::embedded::i18n::tr_export_failed_body(&e.to_string()),
                    );
                }
            }
            notify_redraw();
        }
        KEY_BACKUP_IMPORT => {
            show_confirm_dialog(
                crate::embedded::i18n::tr_restore_backup_title(),
                crate::embedded::i18n::tr_restore_backup_body(),
                crate::embedded::i18n::tr_restore(),
                crate::embedded::i18n::tr_cancel(),
                ModalActionVariant::Critical,
                Arc::new(|| {
                    match import_settings_json() {
                        Ok(p) => {
                            let p_str = p.display().to_string();
                            set_status(crate::embedded::i18n::tr_imported_status(&p_str));
                            show_message_box(
                                crate::embedded::i18n::tr_settings_restored_title(),
                                &crate::embedded::i18n::tr_settings_restored_body(&p_str),
                            );
                        }
                        Err(e) => {
                            let e_str = e.to_string();
                            set_status(crate::embedded::i18n::tr_import_failed_status(&e_str));
                            show_message_box(
                                crate::embedded::i18n::tr_restore_failed_title(),
                                &crate::embedded::i18n::tr_restore_failed_body(&e_str),
                            );
                        }
                    }
                    notify_redraw();
                }),
            );
            notify_redraw();
        }
        KEY_CLEAR_THEME => {
            // Full reset back to stock Discord appearance: clear base theme,
            // Nitro preset/custom, accent, token overrides, active `.theme.css` / `.pvtheme`, and QuickCSS.
            if let Ok(mut host) = host_state().lock() {
                host.config.theme.base_theme = None;
                host.config.theme.nitro_preset = None;
                host.config.theme.nitro_custom = None;
                host.config.theme.accent_hex = None;
                host.config.theme.colors.clear();
                host.config.theme.css_file = None;
                host.config.theme.css = None;
            }
            if let Ok(mut s) = THEME_HEX_INPUT.lock() {
                s.clear();
            }
            if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
                *d = StudioDraft::default();
            }
            studio_project_clear_source();
            if let Ok(mut m) = THEME_STUDIO_MEDIA.lock() {
                *m = None;
            }
            if let Ok(mut nc) = NITRO_CUSTOM_DRAFT.lock() {
                *nc = pv_core::NitroCustomThemeConfig {
                    color1: String::new(),
                    color2: String::new(),
                    angle_deg: 135.0,
                    intensity: 50.0,
                    dark: true,
                };
            }
            crate::backdrop::update_config(None);
            save_config_to_env();
            refresh_theme_overlay_from_host();
            mark_theme_dirty();
            let _ = apply_theme_now();
            set_status(crate::embedded::i18n::tr_cleared_theme_overrides());
            notify_redraw();
        }
        KEY_THEME_CLEAR_ACCENT => {
            if let Ok(mut host) = host_state().lock() {
                host.config.theme.accent_hex = None;
            }
            if THEME_PICKER_TARGET.load(Ordering::Acquire) == 0 {
                if let Ok(mut s) = THEME_HEX_INPUT.lock() {
                    s.clear();
                }
            }
            save_config_to_env();
            refresh_theme_overlay_from_host();
            mark_theme_dirty();
            let _ = apply_theme_now();
            set_status(crate::embedded::i18n::tr_accent_cleared());
            notify_redraw();
        }
        k if (KEY_THEME_TARGET_BASE..KEY_THEME_TARGET_BASE + 8).contains(&k) => {
            let idx = (k - KEY_THEME_TARGET_BASE) as usize;
            THEME_PICKER_TARGET.store(idx as u8, Ordering::Release);
            let current = current_theme_target_hex(idx).unwrap_or_default();
            if let Ok(mut s) = THEME_HEX_INPUT.lock() {
                *s = current;
            }
            notify_redraw();
        }
        k if (KEY_THEME_PICKER_SWATCH_BASE..KEY_THEME_PICKER_SWATCH_BASE + 12).contains(&k) => {
            let s_idx = (k - KEY_THEME_PICKER_SWATCH_BASE) as usize;
            let t_idx = THEME_PICKER_TARGET.load(Ordering::Acquire) as usize;
            if let Some(hex) = THEME_PICKER_SWATCHES.get(s_idx) {
                apply_color_to_target(t_idx, Some((*hex).to_string()));
                if let Ok(mut s) = THEME_HEX_INPUT.lock() {
                    *s = (*hex).to_string();
                }
                set_status(crate::embedded::i18n::tr_theme_color_updated(
                    crate::embedded::i18n::tr_theme_target(t_idx),
                    hex,
                ));
                notify_redraw();
            }
        }
        KEY_THEME_HEX_FOCUS => {
            ensure_search_wndproc_installed();
            PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
            MCP_PHRASE_FOCUSED.store(false, Ordering::Release);
            MCP_SCOPE_INPUT_FOCUSED.store(false, Ordering::Release);
            if let Ok(mut f) = FOCUSED_PLUGIN_STR_IDX.lock() {
                *f = None;
            }
            THEME_HEX_INPUT_FOCUSED.store(true, Ordering::Release);
            notify_redraw();
        }
        KEY_THEME_HEX_APPLY => {
            apply_theme_hex_input();
            notify_redraw();
        }
        KEY_THEME_HEX_CLEAR => {
            let t_idx = THEME_PICKER_TARGET.load(Ordering::Acquire) as usize;
            apply_color_to_target(t_idx, None);
            if let Ok(mut s) = THEME_HEX_INPUT.lock() {
                s.clear();
            }
            set_status(crate::embedded::i18n::tr_theme_color_cleared(
                crate::embedded::i18n::tr_theme_target(t_idx),
            ));
            notify_redraw();
        }
        k if (KEY_THEME_RGB_DEC_BASE..KEY_THEME_RGB_DEC_BASE + 3).contains(&k) => {
            let ch = (k - KEY_THEME_RGB_DEC_BASE) as usize;
            adjust_theme_target_channel(ch, -16);
            notify_redraw();
        }
        k if (KEY_THEME_RGB_INC_BASE..KEY_THEME_RGB_INC_BASE + 3).contains(&k) => {
            let ch = (k - KEY_THEME_RGB_INC_BASE) as usize;
            adjust_theme_target_channel(ch, 16);
            notify_redraw();
        }
        k if (KEY_THEME_RGB_STEP_BASE..KEY_THEME_RGB_STEP_BASE + 48).contains(&k) => {
            let off = (k - KEY_THEME_RGB_STEP_BASE) as usize;
            let ch = off / 16;
            let seg = off % 16;
            let val = (seg * 17) as u8;
            set_theme_target_channel(ch, val);
            notify_redraw();
        }
        k if (KEY_THEME_PRESET_BASE..KEY_THEME_PRESET_BASE + 5).contains(&k) => {
            studio_close_on_external_css();
            let idx = (k - KEY_THEME_PRESET_BASE) as usize;
            let preset = match idx {
                1 => Some("dark".to_string()),
                2 => Some("light".to_string()),
                3 => Some("midnight".to_string()),
                4 => Some("darker".to_string()),
                _ => None,
            };
            let (disabled, clear_bg) = if let Ok(mut host) = host_state().lock() {
                let res = clear_conflicting_theme_modes(
                    &mut host.config.theme,
                    ThemeOverrideMode::Base,
                );
                host.config.theme.base_theme = preset;
                res
            } else {
                (Vec::new(), false)
            };
            if clear_bg {
                crate::backdrop::update_config(None);
            }
            save_config_to_env();
            refresh_theme_overlay_from_host();
            mark_theme_dirty();
            let _ = apply_theme_now();
            notify_disabled_conflicts(disabled, ThemeOverrideMode::Base);
            set_status(crate::embedded::i18n::tr_manatheme_preset_status(
                crate::embedded::i18n::tr_theme_preset(idx),
            ));
            notify_redraw();
        }
        k if (KEY_THEME_ACCENT_BASE..KEY_THEME_ACCENT_BASE + 6).contains(&k) => {
            let idx = (k - KEY_THEME_ACCENT_BASE) as usize;
            if let Some(hex) = THEME_ACCENT_HEX.get(idx) {
                if let Ok(mut host) = host_state().lock() {
                    host.config.theme.accent_hex = Some((*hex).to_string());
                }
                save_config_to_env();
                refresh_theme_overlay_from_host();
                mark_theme_dirty();
                let _ = apply_theme_now();
                set_status(crate::embedded::i18n::tr_accent_preset_status(
                    crate::embedded::i18n::tr_accent_preset(idx),
                ));
                notify_redraw();
            }
        }
        KEY_THEME_PACK_NEW => {
            if !require_studio_project() {
                return;
            }
            let ws = studio_workspace_dir();
            ensure_neutral_workspace(&ws);
            open_path_in_shell(&ws);
            set_status(crate::embedded::i18n::tr_theme_pack_workspace_ready(
                &ws.display().to_string(),
            ));
            notify_redraw();
        }
        KEY_THEME_PACK_EDIT_CSS => {
            if !require_studio_project() {
                return;
            }
            let ws = studio_workspace_dir();
            ensure_neutral_workspace(&ws);
            let css_path = ws.join("theme.css");
            open_path_in_shell(&css_path);
            set_status(crate::embedded::i18n::tr_theme_pack_workspace_ready(
                &css_path.display().to_string(),
            ));
            notify_redraw();
        }
        KEY_THEME_PACK_BUILD => {
            if !require_studio_project() {
                return;
            }
            let ws = studio_workspace_dir();
            ensure_neutral_workspace(&ws);
            let out_name = "my-custom-theme.pvtheme";
            let out_path = themes_dir().join(out_name);
            match pv_core::pack_theme_workspace(&ws, &out_path) {
                Ok(count) => {
                    set_status(crate::embedded::i18n::tr_theme_pack_built(out_name, count));
                }
                Err(e) => set_status(format!("Pack failed: {e}")),
            }
            notify_redraw();
        }
        KEY_THEME_PACK_UNPACK => {
            let active_pack = studio_non_editable_project()
                .and_then(|view| view.unpack_pack)
                .or_else(|| {
                    host_state()
                        .lock()
                        .ok()
                        .and_then(|h| h.config.theme.css_file.clone())
                        .filter(|s| pv_core::is_theme_pack_path(std::path::Path::new(s)))
                        .map(std::path::PathBuf::from)
                })
                .or_else(|| {
                    list_local_themes()
                        .into_iter()
                        .find(|p| pv_core::is_theme_pack_path(p))
                });
            if let Some(pack_path) = active_pack {
                unpack_pack_into_new_project(&pack_path);
            } else {
                set_status(crate::embedded::i18n::tr_theme_pack_none_found().to_string());
            }
            notify_redraw();
        }
        KEY_THEME_PACK_EXPORT => {
            let (css_text, base_theme, accent_hex, colors, active_css_file) = host_state()
                .lock()
                .map(|h| {
                    (
                        h.config.theme.css.clone().unwrap_or_default(),
                        h.config.theme.base_theme.clone(),
                        h.config.theme.accent_hex.clone(),
                        h.config.theme.colors.clone(),
                        h.config.theme.css_file.clone(),
                    )
                })
                .unwrap_or_default();
            let mut css_buf = String::from(":root {\n");
            if let Some(ref hex) = accent_hex {
                css_buf.push_str(&format!("  --brand-experiment: {hex};\n"));
                css_buf.push_str(&format!("  --accent-color: {hex};\n"));
            }
            for (k, v) in &colors {
                let norm = k.trim_start_matches('-');
                css_buf.push_str(&format!("  --{norm}: {v};\n"));
            }
            css_buf.push_str("}\n");
            if let Some(ref src_path) = active_css_file {
                if let Ok(existing) = std::fs::read_to_string(src_path) {
                    if !pv_core::is_theme_pack_path(std::path::Path::new(src_path)) {
                        css_buf.push_str("\n");
                        css_buf.push_str(&existing);
                        css_buf.push_str("\n");
                    }
                }
            }
            if !css_text.trim().is_empty() {
                css_buf.push_str("\n");
                css_buf.push_str(&css_text);
                css_buf.push_str("\n");
            }
            let mut assets: Vec<(String, Vec<u8>)> = Vec::new();
            let mut bg_entry: Option<String> = None;
            if let Some(bg_path_str) = crate::backdrop::cached_path() {
                let bg_path = std::path::Path::new(&bg_path_str);
                if let Ok(bytes) = std::fs::read(bg_path) {
                    let ext = bg_path
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("png")
                        .to_ascii_lowercase();
                    let rel = format!("assets/backdrop.{ext}");
                    bg_entry = Some(rel.clone());
                    assets.push((rel, bytes));
                }
            }
            let manifest = pv_core::ThemePackManifest {
                name: "Phoenix Custom Theme".to_string(),
                author: "User".to_string(),
                version: "1.0.0".to_string(),
                description: "Exported from PhoenixVencord".to_string(),
                css_entry: "theme.css".to_string(),
                background: bg_entry,
                background_display_name: None,
                base_theme,
            };
            let out_name = "custom-export.pvtheme";
            let out_path = themes_dir().join(out_name);
            let asset_refs: Vec<(&str, &[u8])> =
                assets.iter().map(|(k, v)| (k.as_str(), v.as_slice())).collect();
            match pv_core::create_theme_pack(&out_path, &manifest, &css_buf, &asset_refs) {
                Ok(()) => set_status(crate::embedded::i18n::tr_theme_pack_exported(out_name)),
                Err(e) => set_status(format!("Export failed: {e}")),
            }
            notify_redraw();
        }
        KEY_THEME_PACK_IMPORT => {
            let themes = list_local_themes();
            let pack = themes
                .iter()
                .find(|p| pv_core::is_theme_pack_path(p))
                .cloned();
            if let Some(path) = pack {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("theme.pvtheme")
                    .to_string();
                if apply_packaged_theme_readonly(&path) {
                    set_status(crate::embedded::i18n::tr_theme_pack_imported(&name));
                }
            } else {
                set_status(crate::embedded::i18n::tr_theme_pack_none_found().to_string());
            }
            notify_redraw();
        }
        k if (KEY_THEME_FILE_BASE..KEY_THEME_FILE_BASE + 64).contains(&k) => {
            let idx = (k - KEY_THEME_FILE_BASE) as usize;
            let themes = list_local_themes();
            if let Some(path) = themes.get(idx) {
                let path_str = path.to_string_lossy().to_string();
                let (is_currently_active, video_dismissed) = host_state()
                    .lock()
                    .map(|h| {
                        (
                            h.config.theme.css_file.as_deref() == Some(path_str.as_str()),
                            h.config.video.perf_warn_video_dismissed,
                        )
                    })
                    .unwrap_or((false, false));
                if !is_currently_active && !video_dismissed && theme_file_has_video_backdrop(path) {
                    crate::embedded::modal::open_perf_warn_modal(
                        crate::embedded::modal::PerfWarnKind::ActivateThemeFile(idx),
                    );
                    return;
                }
                activate_local_theme_by_idx(idx);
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
                                crate::embedded::show_hidden_channels_ui::sync_config_from_host(&host.config);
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
                                crate::embedded::show_hidden_channels_ui::sync_config_from_host(&host.config);
                                }
                            }
                            if plugin.setting_restart_needed(def.key) {
                                RESTART_REQUIRED.store(true, Ordering::Release);
                            }
                            save_config_to_env();
                            let p_name = pv_plugins::i18n::plugin_name(meta.id, meta.name);
                            let s_lbl = pv_plugins::i18n::setting_label(meta.id, def.key, def.key);
                            let c_raw = plugin
                                .setting_choice_labels(def.key)
                                .get(c_idx)
                                .copied()
                                .unwrap_or(choice);
                            let c_lbl = pv_plugins::i18n::setting_choice_label(
                                meta.id, def.key, c_idx, c_raw,
                            );
                            set_status(format!("{p_name}.{s_lbl}: {c_lbl}"));
                            notify_redraw();
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn normalize_hex_rgb(raw: &str) -> Option<String> {
    let s = raw.trim().trim_start_matches('#');
    match s.len() {
        3 if s.chars().all(|c| c.is_ascii_hexdigit()) => {
            let mut out = String::with_capacity(7);
            out.push('#');
            for ch in s.chars() {
                let lo = ch.to_ascii_lowercase();
                out.push(lo);
                out.push(lo);
            }
            Some(out)
        }
        6 if s.chars().all(|c| c.is_ascii_hexdigit()) => {
            Some(format!("#{}", s.to_ascii_lowercase()))
        }
        8 if s.chars().all(|c| c.is_ascii_hexdigit()) => {
            Some(format!("#{}", s.to_ascii_lowercase()))
        }
        _ => None,
    }
}

pub(super) fn current_theme_target_hex(target_idx: usize) -> Option<String> {
    let slot = THEME_COLOR_TARGETS.get(target_idx).copied().flatten();
    host_state().lock().ok().and_then(|h| match slot {
        None => h.config.theme.accent_hex.clone(),
        Some(tok) => h.config.theme.colors.get(tok).cloned(),
    })
}

fn effective_target_rgb(target_idx: usize) -> (u8, u8, u8) {
    if let Some(hex) = current_theme_target_hex(target_idx) {
        if let Some(rgba) = pv_core::config::parse_hex_rgba(&hex) {
            return (((rgba >> 24) & 0xFF) as u8, ((rgba >> 16) & 0xFF) as u8, ((rgba >> 8) & 0xFF) as u8);
        }
    }
    let p = crate::embedded::widgets::tokens::current_palette();
    let hsla = match target_idx {
        1 => p.bg_surface,
        2 => p.bg_card,
        3 => p.bg_input,
        4 => p.text_primary,
        5 => p.text_muted,
        6 => p.text_link,
        7 => p.border_subtle,
        _ => p.bg_accent,
    };
    crate::embedded::widgets::tokens::hsla_to_rgb_u8(hsla)
}

fn apply_color_to_target(target_idx: usize, hex: Option<String>) {
    let slot = THEME_COLOR_TARGETS.get(target_idx).copied().flatten();
    if let Ok(mut host) = host_state().lock() {
        match (slot, hex) {
            (None, v) => host.config.theme.accent_hex = v,
            (Some(tok), Some(v)) => {
                host.config.theme.colors.insert(tok.to_string(), v);
            }
            (Some(tok), None) => {
                host.config.theme.colors.remove(tok);
            }
        }
    }
    save_config_to_env();
    refresh_theme_overlay_from_host();
    mark_theme_dirty();
    let _ = apply_theme_now();
}

pub(super) fn apply_theme_hex_input() {
    let t_idx = THEME_PICKER_TARGET.load(Ordering::Acquire) as usize;
    let raw = THEME_HEX_INPUT.lock().map(|s| s.clone()).unwrap_or_default();
    if let Some(norm) = normalize_hex_rgb(&raw) {
        apply_color_to_target(t_idx, Some(norm.clone()));
        if let Ok(mut s) = THEME_HEX_INPUT.lock() {
            *s = norm.clone();
        }
        set_status(crate::embedded::i18n::tr_theme_color_updated(
            crate::embedded::i18n::tr_theme_target(t_idx),
            &norm,
        ));
    } else {
        set_status(crate::embedded::i18n::tr_theme_invalid_hex());
    }
}

fn theme_file_has_video_backdrop(path: &std::path::Path) -> bool {
    let css_text = if pv_core::is_theme_pack_path(path) {
        let pack_cache = crate::backdrop::cache_dir().join("themepacks");
        match pv_core::load_theme_pack(path, &pack_cache) {
            Ok(pack) => {
                if let Some(ref bg) = pack.manifest.background {
                    if crate::video_backdrop::is_video_extension(bg) {
                        return true;
                    }
                }
                pack.css_text
            }
            Err(_) => return false,
        }
    } else {
        std::fs::read_to_string(path).unwrap_or_default()
    };
    pv_core::parse_css_backdrop_config(&css_text, None)
        .is_some_and(|b| crate::video_backdrop::is_video_extension(&b.image_url))
}

fn activate_local_theme_by_idx(idx: usize) {
    let themes = list_local_themes();
    let Some(path) = themes.get(idx) else {
        return;
    };
    let path_str = path.to_string_lossy().to_string();
    let is_pack = pv_core::is_theme_pack_path(path);
    let mut active_now = false;
    let incoming = if is_studio_css_file(&path_str) {
        ThemeOverrideMode::Studio
    } else {
        ThemeOverrideMode::LocalFile
    };
    let (disabled, clear_bg) = if let Ok(mut host) = host_state().lock() {
        if host.config.theme.css_file.as_deref() == Some(path_str.as_str()) {
            host.config.theme.css_file = None;
            active_now = false;
            (Vec::new(), true)
        } else {
            let res = clear_conflicting_theme_modes(&mut host.config.theme, incoming);
            host.config.theme.css_file = Some(path_str);
            active_now = true;
            res
        }
    } else {
        (Vec::new(), false)
    };
    if clear_bg {
        crate::backdrop::update_config(None);
    }
    save_config_to_env();
    refresh_theme_overlay_from_host();
    mark_theme_dirty();
    let _ = apply_theme_now();
    if active_now {
        if incoming == ThemeOverrideMode::LocalFile {
            studio_close_on_external_css();
        }
        if is_pack {
            studio_show_non_editable_pack(path);
        } else {
            studio_clear_non_editable_project();
        }
        notify_disabled_conflicts(disabled, incoming);
    } else if is_pack {
        let same_pack = studio_non_editable_project()
            .and_then(|view| view.unpack_pack)
            .is_some_and(|p| p.as_path() == path.as_path());
        if same_pack {
            studio_clear_non_editable_project();
        }
    }
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("theme");
    set_status(crate::embedded::i18n::tr_local_theme_status(
        active_now, name,
    ));
    notify_redraw();
}

pub(super) fn save_studio_project_rename() {
    let new_name = STUDIO_RENAME_INPUT
        .lock()
        .map(|s| s.clone())
        .unwrap_or_default();
    if studio_project_rename_active(&new_name) {
        let trimmed = new_name.trim().to_string();
        set_status(crate::embedded::i18n::tr_studio_project_renamed(&trimmed));
    }
}

pub(super) fn require_studio_project() -> bool {
    if studio_non_editable_project().is_some() {
        set_status(crate::embedded::i18n::tr_studio_project_non_editable_locked());
        notify_redraw();
        return false;
    }
    if studio_project_source().is_some() {
        true
    } else {
        set_status(crate::embedded::i18n::tr_studio_project_required());
        notify_redraw();
        false
    }
}

fn ensure_neutral_workspace(ws: &std::path::Path) {
    let assets_dir = ws.join("assets");
    let _ = std::fs::create_dir_all(&assets_dir);
    let manifest_path = ws.join("manifest.json");
    if !manifest_path.exists() {
        let mf = pv_core::ThemePackManifest {
            name: "My Custom Theme".to_string(),
            author: "User".to_string(),
            version: "1.0.0".to_string(),
            description: "Custom theme workspace".to_string(),
            css_entry: "theme.css".to_string(),
            background: None,
            background_display_name: None,
            base_theme: None,
        };
        if let Ok(json) = serde_json::to_vec_pretty(&mf) {
            let _ = std::fs::write(&manifest_path, json);
        }
    }
    let css_path = ws.join("theme.css");
    if !css_path.exists() {
        let _ = std::fs::write(&css_path, "");
    }
}

/// Applies a packaged `.pvtheme` as the active local theme without unpacking it,
/// closes any editable Studio project, and shows the read-only packaged view.
fn apply_packaged_theme_readonly(path: &std::path::Path) -> bool {
    if !pv_core::is_theme_pack_path(path) {
        return false;
    }
    if studio_project_source().is_some() {
        studio_project_save_draft();
    }
    studio_project_clear_source();
    let path_str = path.to_string_lossy().to_string();
    let (disabled, clear_bg) = if let Ok(mut host) = host_state().lock() {
        let res = clear_conflicting_theme_modes(
            &mut host.config.theme,
            ThemeOverrideMode::LocalFile,
        );
        host.config.theme.css_file = Some(path_str);
        res
    } else {
        (Vec::new(), false)
    };
    if clear_bg {
        crate::backdrop::update_config(None);
    }
    save_config_to_env();
    refresh_theme_overlay_from_host();
    mark_theme_dirty();
    let _ = apply_theme_now();
    notify_disabled_conflicts(disabled, ThemeOverrideMode::LocalFile);
    studio_show_non_editable_pack(path);
    SELECTION.select(Some(VencordPage::ThemeStudio));
    true
}

/// Creates a fresh editable Studio project and unpacks `pack_path` into its
/// workspace (project directory is created *before* unpacking).
fn unpack_pack_into_new_project(pack_path: &std::path::Path) -> bool {
    if !pv_core::is_theme_pack_path(pack_path) || !pack_path.is_file() {
        set_status(crate::embedded::i18n::tr_theme_pack_none_found().to_string());
        return false;
    }
    if let Err(e) = studio_project_set_source(StudioProjectSource::Installed) {
        set_status(format!("Project error: {e}"));
        return false;
    }
    let ws = studio_workspace_dir();
    match pv_core::unpack_theme_pack(pack_path, &ws) {
        Ok(_) => {
            if let Ok(mut m) = THEME_STUDIO_MEDIA.lock() {
                *m = None;
            }
            apply_studio_draft_live();
            SELECTION.select(Some(VencordPage::ThemeStudio));
            set_status(crate::embedded::i18n::tr_theme_pack_workspace_ready(
                &ws.display().to_string(),
            ));
            true
        }
        Err(e) => {
            if let Some(id) = studio_active_project_id() {
                studio_project_delete(&id);
            }
            studio_project_clear_source();
            set_status(format!("Unpack failed: {e}"));
            false
        }
    }
}

fn create_studio_project(source: StudioProjectSource, installed_idx: Option<usize>) {
    let installed_src = if source == StudioProjectSource::Installed {
        let themes = list_local_themes();
        let Some(src_path) = installed_idx.and_then(|i| themes.get(i)).cloned() else {
            set_status(crate::embedded::i18n::tr_studio_project_installed_none());
            return;
        };
        if pv_core::is_theme_pack_path(&src_path) {
            if apply_packaged_theme_readonly(&src_path) {
                let name = src_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("theme.pvtheme");
                set_status(crate::embedded::i18n::tr_studio_project_non_editable_status(
                    name,
                ));
            }
            return;
        }
        Some(src_path)
    } else {
        None
    };
    if let Err(e) = studio_project_set_source(source) {
        set_status(format!("Project error: {e}"));
        return;
    }
    let ws = studio_workspace_dir();
    let _ = std::fs::create_dir_all(ws.join("assets"));
    match source {
        StudioProjectSource::Original => {
            let _ = std::fs::write(ws.join("theme.css"), "");
            let _ = std::fs::remove_file(ws.join("manifest.json"));
            ensure_neutral_workspace(&ws);
        }
        StudioProjectSource::Css => {
            let _ = std::fs::write(ws.join("theme.css"), "");
            let _ = std::fs::remove_file(ws.join("manifest.json"));
            ensure_neutral_workspace(&ws);
            open_path_in_shell(&ws.join("theme.css"));
        }
        StudioProjectSource::Installed => {
            let raw = installed_src
                .as_ref()
                .and_then(|p| std::fs::read_to_string(p).ok())
                .unwrap_or_default();
            let _ = std::fs::write(ws.join("theme.css"), raw);
            let _ = std::fs::remove_file(ws.join("manifest.json"));
            ensure_neutral_workspace(&ws);
        }
    }
    apply_studio_draft_live();
    set_status(crate::embedded::i18n::tr_studio_project_created(source.label()));
}

static PENDING_MEDIA_INSTALL:
    std::sync::Mutex<Option<Result<(std::path::PathBuf, String, String), String>>> =
        std::sync::Mutex::new(None);

fn start_async_media_item_install(item: pv_core::media_library::MediaItem) {
    if !require_studio_project() {
        return;
    }
    let ws = studio_workspace_dir();
    ensure_neutral_workspace(&ws);
    // Remove previous media files from `ws/assets/` BEFORE copying the new one so
    // replacing a video/image always takes effect immediately (otherwise `read_dir`
    // kept picking the old file first).
    let assets_dir = ws.join("assets");
    if let Ok(rd) = std::fs::read_dir(&assets_dir) {
        for ent in rd.flatten() {
            let _ = std::fs::remove_file(ent.path());
        }
    }
    let lib_dir = crate::media_library_dir();
    let disp = item.display_name.clone();
    crate::embedded::modal::set_media_lib_busy(Some((
        crate::embedded::i18n::tr_media_lib_applying(&disp, 0),
        0,
    )));
    notify_redraw();

    std::thread::Builder::new()
        .name("pv-install-media-lib".to_string())
        .spawn(move || {
            let mut last_pct: u8 = 0;
            let mut last_tick = std::time::Instant::now();
            let res = pv_core::media_library::install_media_to_workspace_with_progress(
                &lib_dir,
                &item,
                &ws,
                &mut |copied, total| {
                    let pct = if total > 0 {
                        ((copied.saturating_mul(100)) / total).min(100) as u8
                    } else {
                        0
                    };
                    if pct >= last_pct.saturating_add(2)
                        || pct == 100
                        || last_tick.elapsed() >= std::time::Duration::from_millis(120)
                    {
                        last_pct = pct;
                        last_tick = std::time::Instant::now();
                        crate::embedded::modal::set_media_lib_busy(Some((
                            crate::embedded::i18n::tr_media_lib_applying(&disp, pct),
                            pct,
                        )));
                        crate::embedded::gpui::request_redraw_from_worker();
                    }
                },
            )
            .map(|(dest_name, display_name)| (ws, dest_name, display_name));
            crate::embedded::modal::set_media_lib_busy(None);
            if let Ok(mut slot) = PENDING_MEDIA_INSTALL.lock() {
                *slot = Some(res);
            }
            crate::embedded::gpui::request_redraw_from_worker();
        })
        .ok();
}

pub(crate) fn flush_pending_media_install() {
    let res = PENDING_MEDIA_INSTALL
        .lock()
        .ok()
        .and_then(|mut g| g.take());
    let Some(res) = res else {
        return;
    };
    match res {
        Ok((ws, dest_name, display_name)) => {
            finish_media_item_install(&ws, &dest_name, &display_name);
            crate::embedded::modal::close_media_library_modal();
        }
        Err(e) => {
            set_status(format!("Media install error: {e}"));
            notify_redraw();
        }
    }
}

fn finish_media_item_install(ws: &std::path::Path, dest_name: &str, display_name: &str) {
    let dest = ws.join("assets").join(dest_name);
    if let Ok(mut m) = THEME_STUDIO_MEDIA.lock() {
        *m = Some(dest.to_string_lossy().to_string());
    }
    if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
        d.edited_mask &= !STUDIO_BIT_BG_CLEAR;
        // When applying a video/image onto the official Discord theme, automatically
        // switch unedited surface opacities to translucent glass so the media shows through.
        if studio_project_source() == Some(StudioProjectSource::Original) {
            let defaults: &[(usize, u8)] = &[
                (3, 20),  // serverlist
                (4, 25),  // left sidebar
                (5, 15),  // middle workspace
                (6, 0),   // right pane
                (7, 75),  // modals/popouts
                (10, 0),  // messages
                (11, 35), // composer
                (12, 25), // user panel
                (13, 18), // borders
                (16, 25), // cards
                (17, 0),  // header
                (18, 10), // hover
            ];
            for &(idx, val) in defaults {
                if d.edited_mask & (1u32 << idx) == 0 {
                    if let Some(slot) = d.field_mut(idx) {
                        *slot = val;
                    }
                    d.mark_edited(idx);
                }
            }
        }
    }
    // Persist original display_name in workspace manifest.json
    let manifest_path = ws.join("manifest.json");
    if let Ok(raw) = std::fs::read_to_string(&manifest_path) {
        if let Ok(mut mf) = serde_json::from_str::<pv_core::ThemePackManifest>(&raw) {
            mf.background = Some(format!("assets/{dest_name}"));
            mf.background_display_name = Some(display_name.to_string());
            if let Ok(updated) = serde_json::to_string_pretty(&mf) {
                let _ = std::fs::write(&manifest_path, updated);
            }
        }
    }
    studio_project_save_draft();
    apply_studio_draft_live();
    set_status(crate::embedded::i18n::tr_studio_media_uploaded(display_name));
    notify_redraw();
}

pub(super) fn apply_studio_draft_live() {
    if studio_project_source().is_none() {
        return;
    }
    let ws = studio_workspace_dir();
    ensure_neutral_workspace(&ws);
    let draft = THEME_STUDIO_DRAFT.lock().map(|d| *d).unwrap_or_default();
    let first_media = std::fs::read_dir(ws.join("assets"))
        .ok()
        .and_then(|rd| {
            rd.flatten().find_map(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                let l = name.to_ascii_lowercase();
                if l.ends_with(".png")
                    || l.ends_with(".jpg")
                    || l.ends_with(".jpeg")
                    || l.ends_with(".webp")
                    || l.ends_with(".bmp")
                    || l.ends_with(".gif")
                    || crate::video_backdrop::is_video_extension(&l)
                {
                    Some(format!("assets/{name}"))
                } else {
                    None
                }
            })
        });
    let accent_hex = (draft.edited_mask & STUDIO_BIT_ACCENT != 0).then(|| draft.accent_hex_string());
    let css = draft.to_css(accent_hex.as_deref(), first_media.as_deref());
    write_studio_css_block(&ws, &css);
    let ws_str = ws.to_string_lossy().to_string();
    let (disabled, clear_bg) = if let Ok(mut host) = host_state().lock() {
        let res = clear_conflicting_theme_modes(
            &mut host.config.theme,
            ThemeOverrideMode::Studio,
        );
        host.config.theme.css_file = Some(ws_str);
        res
    } else {
        (Vec::new(), false)
    };
    if clear_bg {
        crate::backdrop::update_config(None);
    }
    save_config_to_env();
    refresh_theme_overlay_from_host();
    mark_theme_dirty();
    let _ = apply_theme_now();
    notify_disabled_conflicts(disabled, ThemeOverrideMode::Studio);
    set_status(crate::embedded::i18n::tr_studio_applied().to_string());
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ThemeOverrideMode {
    Base,
    NitroPreset,
    NitroCustom,
    LocalFile,
    Studio,
}

fn theme_mode_label(mode: ThemeOverrideMode) -> &'static str {
    match mode {
        ThemeOverrideMode::Base => crate::embedded::i18n::tr_theme_kind_base(),
        ThemeOverrideMode::NitroPreset => crate::embedded::i18n::tr_theme_kind_nitro(),
        ThemeOverrideMode::NitroCustom => crate::embedded::i18n::tr_theme_kind_custom_nitro(),
        ThemeOverrideMode::LocalFile => crate::embedded::i18n::tr_theme_kind_local(),
        ThemeOverrideMode::Studio => crate::embedded::i18n::tr_theme_kind_studio(),
    }
}

fn is_studio_css_file(path: &str) -> bool {
    path.replace('\\', "/")
        .to_ascii_lowercase()
        .contains("/studio-projects/")
}

fn clear_conflicting_theme_modes(
    theme: &mut pv_core::config::ThemeConfig,
    incoming: ThemeOverrideMode,
) -> (Vec<&'static str>, bool) {
    let mut disabled = Vec::new();
    let mut clear_backdrop = false;
    if incoming != ThemeOverrideMode::Base && theme.base_theme.take().is_some() {
        disabled.push(theme_mode_label(ThemeOverrideMode::Base));
    }
    if incoming != ThemeOverrideMode::NitroPreset && theme.nitro_preset.take().is_some() {
        disabled.push(theme_mode_label(ThemeOverrideMode::NitroPreset));
    }
    if incoming != ThemeOverrideMode::NitroCustom && theme.nitro_custom.take().is_some() {
        disabled.push(theme_mode_label(ThemeOverrideMode::NitroCustom));
    }
    if incoming != ThemeOverrideMode::LocalFile && incoming != ThemeOverrideMode::Studio {
        if let Some(prev) = theme.css_file.take() {
            let prev_mode = if is_studio_css_file(&prev) {
                ThemeOverrideMode::Studio
            } else {
                ThemeOverrideMode::LocalFile
            };
            disabled.push(theme_mode_label(prev_mode));
            clear_backdrop = true;
        }
    } else if let Some(prev) = theme.css_file.as_deref() {
        let prev_mode = if is_studio_css_file(prev) {
            ThemeOverrideMode::Studio
        } else {
            ThemeOverrideMode::LocalFile
        };
        if prev_mode != incoming {
            disabled.push(theme_mode_label(prev_mode));
            theme.css_file = None;
            clear_backdrop = true;
        }
    }
    (disabled, clear_backdrop)
}

fn notify_disabled_conflicts(disabled: Vec<&'static str>, incoming: ThemeOverrideMode) {
    if disabled.is_empty() {
        return;
    }
    let old_list = disabled.join(", ");
    let new_label = theme_mode_label(incoming);
    crate::embedded::notifications::show_info_toast(
        crate::embedded::i18n::tr_theme_switch_toast_title(),
        &crate::embedded::i18n::tr_theme_disabled_conflict(&old_list, new_label),
    );
}

fn current_extra_picker_rgb() -> (u8, u8, u8) {
    let rgba = if SELECTION.current() == Some(VencordPage::ThemeStudio) {
        let tgt = STUDIO_PALETTE_TARGET.load(Ordering::Acquire);
        THEME_STUDIO_DRAFT
            .lock()
            .map(|d| match tgt {
                0 => d.accent_rgba,
                1 => d.tint_rgba,
                _ => d.panel_rgb(),
            })
            .unwrap_or(0x5865_f2ff)
    } else {
        let tgt = NITRO_PALETTE_TARGET.load(Ordering::Acquire);
        NITRO_CUSTOM_DRAFT
            .lock()
            .map(|nc| {
                let hex = if tgt == 0 { &nc.color1 } else { &nc.color2 };
                let fallback = if tgt == 0 { 0x5348_caff } else { 0x1407_30ff };
                if hex.is_empty() {
                    fallback
                } else {
                    pv_core::parse_hex_rgba(hex).unwrap_or(fallback)
                }
            })
            .unwrap_or(0x5348_caff)
    };
    (
        ((rgba >> 24) & 0xFF) as u8,
        ((rgba >> 16) & 0xFF) as u8,
        ((rgba >> 8) & 0xFF) as u8,
    )
}

fn apply_extra_picker_rgba(rgba: u32) {
    if SELECTION.current() == Some(VencordPage::ThemeStudio) {
        if !require_studio_project() {
            return;
        }
        let tgt = STUDIO_PALETTE_TARGET.load(Ordering::Acquire);
        if let Ok(mut d) = THEME_STUDIO_DRAFT.lock() {
            match tgt {
                0 => {
                    d.accent_rgba = rgba;
                    d.mark_bit(STUDIO_BIT_ACCENT);
                }
                1 => {
                    d.tint_rgba = rgba;
                    d.mark_bit(STUDIO_BIT_TINT);
                }
                _ => {
                    d.panel_rgba = Some(rgba);
                    d.mark_bit(STUDIO_BIT_PANEL);
                }
            }
        }
        schedule_studio_live_apply();
    } else {
        let hex = format!("#{:06x}", (rgba >> 8) & 0xFF_FFFF);
        let tgt = NITRO_PALETTE_TARGET.load(Ordering::Acquire);
        if let Ok(mut nc) = NITRO_CUSTOM_DRAFT.lock() {
            if nc.color1.is_empty() {
                *nc = pv_core::NitroCustomThemeConfig::default();
            }
            if tgt == 0 {
                nc.color1 = hex;
            } else {
                nc.color2 = hex;
            }
        }
    }
}

pub(super) fn set_extra_picker_channel(ch: usize, val: u8) {
    let (mut r, mut g, mut b) = current_extra_picker_rgb();
    match ch {
        0 => r = val,
        1 => g = val,
        2 => b = val,
        _ => return,
    }
    let rgba = ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | 0xFF;
    apply_extra_picker_rgba(rgba);
}

fn adjust_extra_picker_channel(ch: usize, delta: i16) {
    let (r, g, b) = current_extra_picker_rgb();
    let cur = match ch {
        0 => r,
        1 => g,
        2 => b,
        _ => return,
    };
    let next = (cur as i16 + delta).clamp(0, 255) as u8;
    set_extra_picker_channel(ch, next);
}

pub(super) fn set_theme_target_channel(ch: usize, val: u8) {
    let t_idx = THEME_PICKER_TARGET.load(Ordering::Acquire) as usize;
    let (mut r, mut g, mut b) = effective_target_rgb(t_idx);
    match ch {
        0 => r = val,
        1 => g = val,
        2 => b = val,
        _ => return,
    }
    let hex = format!("#{r:02x}{g:02x}{b:02x}");
    apply_color_to_target(t_idx, Some(hex.clone()));
    if let Ok(mut s) = THEME_HEX_INPUT.lock() {
        *s = hex.clone();
    }
    set_status(crate::embedded::i18n::tr_theme_color_updated(
        crate::embedded::i18n::tr_theme_target(t_idx),
        &hex,
    ));
}

fn adjust_theme_target_channel(ch: usize, delta: i16) {
    let t_idx = THEME_PICKER_TARGET.load(Ordering::Acquire) as usize;
    let (r, g, b) = effective_target_rgb(t_idx);
    let cur = match ch {
        0 => r,
        1 => g,
        2 => b,
        _ => return,
    };
    let next = (cur as i16 + delta).clamp(0, 255) as u8;
    set_theme_target_channel(ch, next);
}

#[cfg(test)]
mod tests {
    use super::is_studio_css_file;

    #[test]
    fn only_studio_projects_are_treated_as_studio_css() {
        assert!(is_studio_css_file(
            r"C:\Users\test\AppData\Local\PhoenixVencord\themes\studio-projects\proj-1\theme.css"
        ));
        assert!(!is_studio_css_file(
            r"C:\Users\test\AppData\Local\PhoenixVencord\themes\my-custom-theme.pvtheme"
        ));
        assert!(!is_studio_css_file(
            r"C:\Users\test\AppData\Local\PhoenixVencord\themes\custom-workspace\theme.css"
        ));
        assert!(!is_studio_css_file(
            r"C:\Users\test\AppData\Local\PhoenixVencord\themes\BasicBackground.theme.css"
        ));
    }
}
