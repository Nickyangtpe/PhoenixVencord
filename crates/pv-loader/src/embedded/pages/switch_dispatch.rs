//! Native Switch toggle event dispatch for embedded GPUI settings pages.

use super::*;

pub(super) fn handle_switch(key: u64, on: bool) {
    pv_log!(
        LogCategory::Settings,
        LogLevel::Debug,
        "pv-loader/settings",
        "handle_switch key={key} on={on}"
    );
    if key == KEY_PLUGINS_SHOW_TAGS_TOGGLE {
        SHOW_PLUGIN_TAGS.store(on, Ordering::Release);
        if let Ok(mut h) = host_state().lock() {
            h.config.show_plugin_tags = on;
        }
        save_config_to_env();
        notify_redraw();
        return;
    }
    if key == KEY_PLUGINS_SHOW_VERIFIED_TOGGLE {
        SHOW_VERIFIED_BADGES.store(on, Ordering::Release);
        if let Ok(mut h) = host_state().lock() {
            h.config.show_verified_badges = on;
        }
        save_config_to_env();
        notify_redraw();
        return;
    }
    if key == KEY_LOG_TOGGLE_ENABLED {
        update_logging_config(crate::embedded::i18n::tr_log_file_logging(on), |cfg| {
            cfg.enabled = on
        });
        return;
    }
    if key == KEY_LOG_PAYLOADS {
        update_logging_config(
            crate::embedded::i18n::tr_log_payload_previews(on),
            |cfg| cfg.log_payloads = on,
        );
        return;
    }
    if key == KEY_ENABLE_CSS {
        // QuickCSS only manages `theme.css`; never clobber the local
        // `.theme.css` selection (`theme.css_file`) or token color overrides.
        if on {
            let dismissed = host_state()
                .lock()
                .map(|h| h.config.video.perf_warn_quickcss_dismissed)
                .unwrap_or(false);
            if !dismissed {
                crate::embedded::modal::open_perf_warn_modal(
                    crate::embedded::modal::PerfWarnKind::QuickCssEnable,
                );
                notify_redraw();
                return;
            }
        }
        if on {
            studio_close_on_external_css();
        }
        let _ = set_quickcss_enabled(on);
        set_status(crate::embedded::i18n::tr_quickcss_toggled_status(on));
        notify_redraw();
        return;
    }
    if key == KEY_CLOUD_INFO {
        show_message_box(
            crate::embedded::i18n::tr_cloud_inactive_title(),
            crate::embedded::i18n::tr_cloud_inactive_body(),
        );
        notify_redraw();
        return;
    }
    if key == KEY_QUICK_ANALYTICS {
        if let Ok(mut host) = host_state().lock() {
            host.config
                .set_setting("noTrack", "disableAnalytics", SettingValue::Bool(on));
        }
        save_config_to_env();
        notify_redraw();
        return;
    }
    if key == KEY_QUICK_BADGE_TRACK {
        if let Ok(mut host) = host_state().lock() {
            host.config
                .set_setting("noTrack", "allowBadgeTracking", SettingValue::Bool(on));
        }
        save_config_to_env();
        notify_redraw();
        return;
    }
    if key == KEY_MCP_TOGGLE_READONLY {
        if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
            s.config.read_only = on;
            s.push_audit(
                "setting_changed",
                serde_json::json!({"setting": "read_only", "value": on}),
            );
            let _ = crate::embedded::mcp::save_mcp_config(&s.config);
        }
        set_mcp_feedback(crate::embedded::i18n::tr_mcp_readonly_status(on));
        notify_redraw();
        return;
    }
    if key == KEY_MCP_TOGGLE_APPROVAL {
        if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
            s.config.require_approval = on;
            s.push_audit(
                "setting_changed",
                serde_json::json!({"setting": "require_approval", "value": on}),
            );
            let _ = crate::embedded::mcp::save_mcp_config(&s.config);
        }
        set_mcp_feedback(crate::embedded::i18n::tr_mcp_approval_status(on));
        notify_redraw();
        return;
    }
    if key == KEY_MCP_TOGGLE_AUDIT {
        if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
            s.config.audit_enabled = on;
            s.push_audit(
                "setting_changed",
                serde_json::json!({"setting": "audit_enabled", "value": on}),
            );
            let _ = crate::embedded::mcp::save_mcp_config(&s.config);
        }
        set_mcp_feedback(crate::embedded::i18n::tr_mcp_audit_status(on));
        notify_redraw();
        return;
    }
    if key == KEY_MCP_API_GROUP_TOGGLE {
        let all_names: Vec<String> = crate::embedded::mcp::catalog_categories()
            .into_iter()
            .flat_map(|(_, list)| list.into_iter().map(|t| t.name.clone()))
            .collect();
        if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
            if on {
                s.config.disabled_tools.clear();
            } else {
                s.config.disabled_tools = all_names.iter().cloned().collect();
            }
            s.push_audit(
                "category_toggled",
                serde_json::json!({"category": "api_requests", "enabled": on, "count": all_names.len()}),
            );
            let _ = crate::embedded::mcp::save_mcp_config(&s.config);
        }
        set_mcp_feedback(crate::embedded::i18n::tr_mcp_api_tools_toggled(
            on,
            all_names.len(),
        ));
        notify_redraw();
        return;
    }
    if (KEY_MCP_UI_SUBCAT_TOGGLE_BASE..KEY_MCP_UI_SUBCAT_TOGGLE_BASE + 16).contains(&key) {
        let idx = (key - KEY_MCP_UI_SUBCAT_TOGGLE_BASE) as usize;
        let ui_tools: Vec<_> = crate::embedded::mcp::catalog_categories()
            .into_iter()
            .flat_map(|(_, list)| list.into_iter())
            .filter(|t| crate::embedded::mcp::ui_backend::is_supported_ui_tool(&t.name))
            .collect();
        let mut subcats: Vec<String> = ui_tools
            .iter()
            .map(|t| crate::embedded::mcp::ui_backend::ui_tool_subcategory(&t.name).to_string())
            .collect();
        subcats.sort();
        subcats.dedup();
        if let Some(sub_name) = subcats.get(idx) {
            let names: Vec<String> = ui_tools
                .iter()
                .filter(|t| crate::embedded::mcp::ui_backend::ui_tool_subcategory(&t.name) == sub_name)
                .map(|t| t.name.clone())
                .collect();
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                for name in &names {
                    if on {
                        s.config.disabled_tools.remove(name);
                    } else {
                        s.config.disabled_tools.insert(name.clone());
                    }
                }
                s.push_audit(
                    "category_toggled",
                    serde_json::json!({"category": format!("ui:{sub_name}"), "enabled": on, "count": names.len()}),
                );
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_ui_sub_toggled(
                sub_name,
                on,
                names.len(),
            ));
        }
        notify_redraw();
        return;
    }
    if key == KEY_MCP_UI_GROUP_TOGGLE {
        let ui_names: Vec<String> = crate::embedded::mcp::catalog_categories()
            .into_iter()
            .flat_map(|(_, list)| list.into_iter())
            .filter(|t| crate::embedded::mcp::ui_backend::is_supported_ui_tool(&t.name))
            .map(|t| t.name.clone())
            .collect();
        if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
            for name in &ui_names {
                if on {
                    s.config.disabled_tools.remove(name);
                } else {
                    s.config.disabled_tools.insert(name.clone());
                }
            }
            s.push_audit(
                "category_toggled",
                serde_json::json!({"category": "ui_interaction", "enabled": on, "count": ui_names.len()}),
            );
            let _ = crate::embedded::mcp::save_mcp_config(&s.config);
        }
        set_mcp_feedback(crate::embedded::i18n::tr_mcp_ui_tools_toggled(
            on,
            ui_names.len(),
        ));
        notify_redraw();
        return;
    }
    if (KEY_MCP_UI_TOOL_TOGGLE_BASE..KEY_MCP_UI_TOOL_TOGGLE_BASE + 64).contains(&key) {
        let idx = (key - KEY_MCP_UI_TOOL_TOGGLE_BASE) as usize;
        let ui_name: Option<String> = crate::embedded::mcp::catalog_categories()
            .into_iter()
            .flat_map(|(_, list)| list.into_iter())
            .filter(|t| crate::embedded::mcp::ui_backend::is_supported_ui_tool(&t.name))
            .nth(idx)
            .map(|t| t.name.clone());
        if let Some(name) = ui_name {
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                if on {
                    s.config.disabled_tools.remove(&name);
                } else {
                    s.config.disabled_tools.insert(name.clone());
                }
                s.push_audit(
                    "tool_toggled",
                    serde_json::json!({"tool": name, "enabled": on}),
                );
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_tool_toggled(&name, on));
        }
        notify_redraw();
        return;
    }
    if (KEY_MCP_CAT_TOGGLE_BASE..KEY_MCP_CAT_TOGGLE_BASE + 64).contains(&key) {
        let idx = (key - KEY_MCP_CAT_TOGGLE_BASE) as usize;
        let cats = crate::embedded::mcp::catalog_categories();
        if let Some((cat_name, tools)) = cats.get(idx) {
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                for t in tools {
                    if on {
                        s.config.disabled_tools.remove(&t.name);
                    } else {
                        s.config.disabled_tools.insert(t.name.clone());
                    }
                }
                s.push_audit(
                    "category_toggled",
                    serde_json::json!({"category": cat_name, "enabled": on, "count": tools.len()}),
                );
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_category_toggled(
                cat_name,
                on,
                tools.len(),
            ));
        }
        notify_redraw();
        return;
    }
    if (KEY_MCP_TOOL_TOGGLE_BASE..KEY_MCP_TOOL_TOGGLE_BASE + 400).contains(&key) {
        let idx = (key - KEY_MCP_TOOL_TOGGLE_BASE) as usize;
        let tools_by_cat = crate::embedded::mcp::catalog_categories();
        let flat_name: Option<String> = tools_by_cat
            .into_iter()
            .flat_map(|(_, list)| list.into_iter())
            .nth(idx)
            .map(|t| t.name.clone());
        if let Some(name) = flat_name {
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                if on {
                    s.config.disabled_tools.remove(&name);
                } else {
                    s.config.disabled_tools.insert(name.clone());
                }
                s.push_audit(
                    "tool_toggled",
                    serde_json::json!({"tool": name, "enabled": on}),
                );
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_tool_toggled(&name, on));
        }
        notify_redraw();
        return;
    }
    if (KEY_PLUGIN_TOGGLE_BASE..KEY_PLUGIN_TOGGLE_BASE + 512).contains(&key) {
        let idx = (key - KEY_PLUGIN_TOGGLE_BASE) as usize;
        let plugins = plugin_chain().plugins();
        if let Some(plugin) = plugins.get(idx) {
            if plugin.meta().required {
                notify_redraw();
                return;
            }
            let id = plugin.meta().id.to_string();
            let name = plugin.meta().name.to_string();
            if let Ok(mut host) = host_state().lock() {
                host.config.set_enabled(&id, on);
                if id == "messageLogger" {
                    crate::embedded::message_logger_ui::sync_config_from_host(&host.config);
                    crate::embedded::show_hidden_channels_ui::sync_config_from_host(&host.config);
                }
            }
            save_config_to_env();
            ensure_plugins_subview_available();
            set_status(format!(
                "{} {}",
                name,
                if on {
                    crate::embedded::i18n::tr_state_enabled()
                } else {
                    crate::embedded::i18n::tr_state_disabled()
                }
            ));
            notify_redraw();
        }
        return;
    }

    if (KEY_SETTING_TOGGLE_BASE..KEY_SETTING_TOGGLE_BASE + 128).contains(&key) {
        let s_idx = (key - KEY_SETTING_TOGGLE_BASE) as usize;
        let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
        if let Some(p_idx) = sel_idx {
            let plugins = plugin_chain().plugins();
            if let Some(plugin) = plugins.get(p_idx) {
                let meta = plugin.meta();
                if let Some(def) = meta.settings.get(s_idx) {
                    if let Ok(mut host) = host_state().lock() {
                        host.config
                            .set_setting(meta.id, def.key, SettingValue::Bool(on));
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
}
