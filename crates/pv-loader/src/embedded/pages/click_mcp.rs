//! Click event handlers for the MCP settings page.

use super::*;

pub(super) fn handle_mcp_click(key: u64) -> bool {
    match key {
        KEY_MCP_TOGGLE_SERVER => {
            if crate::embedded::mcp::is_server_running() {
                crate::embedded::mcp::stop_server();
                set_status(crate::embedded::i18n::tr_mcp_stopped());
                set_mcp_feedback(crate::embedded::i18n::tr_mcp_stopped());
            } else {
                let skip_warning = crate::embedded::mcp::mcp_state()
                    .lock()
                    .map(|s| s.config.skip_enable_warning)
                    .unwrap_or(false);
                if skip_warning {
                    start_mcp_server_with_feedback();
                } else {
                    open_mcp_risk_warning_modal();
                }
            }
            notify_redraw();
        }
        KEY_MCP_MODE_UI => {
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                s.config.mode = crate::embedded::mcp::McpMode::UiInteraction;
                s.push_audit("mode_changed", serde_json::json!({"mode": "ui_interaction"}));
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_mode_set_ui());
            notify_redraw();
        }
        KEY_MCP_MODE_API => {
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                s.config.mode = crate::embedded::mcp::McpMode::ApiRequest;
                s.push_audit("mode_changed", serde_json::json!({"mode": "api_request"}));
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_mode_set_api());
            notify_redraw();
        }
        KEY_MCP_API_SRC => {
            let url = std::path::Path::new("https://github.com/Nickyangtpe/discord-user-mcp");
            open_path_in_shell(url);
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_opened_source().to_string());
            notify_redraw();
        }
        KEY_MCP_TOGGLE_READONLY => {
            let mut ro = false;
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                s.config.read_only = !s.config.read_only;
                ro = s.config.read_only;
                s.push_audit(
                    "setting_changed",
                    serde_json::json!({"setting": "read_only", "value": ro}),
                );
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_readonly_status(ro));
            notify_redraw();
        }
        KEY_MCP_TOGGLE_APPROVAL => {
            let mut ra = false;
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                s.config.require_approval = !s.config.require_approval;
                ra = s.config.require_approval;
                s.push_audit(
                    "setting_changed",
                    serde_json::json!({"setting": "require_approval", "value": ra}),
                );
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_approval_status(ra));
            notify_redraw();
        }
        KEY_MCP_TOGGLE_AUDIT => {
            let mut ae = false;
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                s.config.audit_enabled = !s.config.audit_enabled;
                ae = s.config.audit_enabled;
                s.push_audit(
                    "setting_changed",
                    serde_json::json!({"setting": "audit_enabled", "value": ae}),
                );
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_audit_status(ae));
            notify_redraw();
        }
        KEY_MCP_TTL_DEC => {
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                let cur = s.config.clamped_ttl();
                s.config.approval_ttl_secs = cur
                    .saturating_sub(30)
                    .max(crate::embedded::mcp::MIN_APPROVAL_TTL_SECS);
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            notify_redraw();
        }
        KEY_MCP_TTL_INC => {
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                let cur = s.config.clamped_ttl();
                s.config.approval_ttl_secs = cur
                    .saturating_add(30)
                    .min(crate::embedded::mcp::MAX_APPROVAL_TTL_SECS);
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            notify_redraw();
        }
        KEY_MCP_PORT_DEC => {
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                if s.config.bind_port > 1025 {
                    s.config.bind_port -= 1;
                    let _ = crate::embedded::mcp::save_mcp_config(&s.config);
                }
            }
            notify_redraw();
        }
        KEY_MCP_PORT_INC => {
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                if s.config.bind_port < 65534 {
                    s.config.bind_port += 1;
                    let _ = crate::embedded::mcp::save_mcp_config(&s.config);
                }
            }
            notify_redraw();
        }
        KEY_MCP_TEST_QUEUED_APPROVAL => {
            let mut queued_id = None;
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let req = s.create_approval(
                    "send_message",
                    "POST",
                    "/channels/{channel_id}/messages",
                    crate::embedded::mcp::RiskLevel::Write,
                    crate::embedded::i18n::tr_mcp_synthetic_desc().to_string(),
                    serde_json::json!({ "content": "[test] approval gate check", "dry_run": true }),
                    now,
                );
                queued_id = Some(req.id);
            }
            set_mcp_feedback(match queued_id {
                Some(id) => crate::embedded::i18n::tr_mcp_synthetic_queued(&id),
                None => crate::embedded::i18n::tr_mcp_synthetic_unavailable().to_string(),
            });
            notify_redraw();
        }
        KEY_MCP_CLEAR_AUDIT => {
            crate::embedded::mcp::clear_audit_log();
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_audit_cleared());
            notify_redraw();
        }
        KEY_MCP_PHRASE_FOCUS => {
            ensure_search_wndproc_installed();
            PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
            MCP_PHRASE_FOCUSED.store(true, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_PHRASE_CLEAR => {
            if let Ok(mut p) = MCP_APPROVE_PHRASE.lock() {
                p.clear();
            }
            ensure_search_wndproc_installed();
            PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
            MCP_PHRASE_FOCUSED.store(true, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SUBTAB_OVERVIEW => {
            MCP_SUBTAB.store(0, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SUBTAB_APPROVALS => {
            MCP_SUBTAB.store(1, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SUBTAB_TOOLS => {
            MCP_SUBTAB.store(2, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SUBTAB_AUDIT => {
            MCP_SUBTAB.store(3, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_TOOLS_ENABLE_ALL => {
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                s.config.disabled_tools.clear();
                s.push_audit("tools_bulk_changed", serde_json::json!({"action": "enable_all"}));
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_all_tools_enabled());
            notify_redraw();
        }
        KEY_MCP_TOOLS_DISABLE_ALL => {
            let names: Vec<String> = crate::embedded::mcp::catalog_categories()
                .into_iter()
                .flat_map(|(_, list)| list.into_iter().map(|t| t.name.clone()))
                .collect();
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                s.config.disabled_tools = names.into_iter().collect();
                s.push_audit("tools_bulk_changed", serde_json::json!({"action": "disable_all"}));
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_all_tools_disabled());
            notify_redraw();
        }
        KEY_MCP_TOOLS_RESET_DEFAULTS => {
            let defaults = crate::embedded::mcp::default_disabled_tools();
            let disabled_count = defaults.len();
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                s.config.disabled_tools = defaults;
                s.push_audit(
                    "tools_bulk_changed",
                    serde_json::json!({"action": "reset_defaults", "disabled": disabled_count}),
                );
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_reset_defaults(disabled_count));
            notify_redraw();
        }
        KEY_MCP_TOOLS_EXPAND_ALL => {
            MCP_UI_GROUP_EXPANDED.store(true, Ordering::Release);
            MCP_API_GROUP_EXPANDED.store(true, Ordering::Release);
            let ui_subcats: std::collections::HashSet<String> = crate::embedded::mcp::catalog_categories()
                .into_iter()
                .flat_map(|(_, list)| list.into_iter())
                .filter(|t| crate::embedded::mcp::ui_backend::is_supported_ui_tool(&t.name))
                .map(|t| crate::embedded::mcp::ui_backend::ui_tool_subcategory(&t.name).to_string())
                .collect();
            if let Ok(mut g) = MCP_UI_EXPANDED_SUBCATS.lock() {
                *g = Some(ui_subcats);
            }
            let cats: std::collections::HashSet<String> = crate::embedded::mcp::catalog_categories()
                .into_iter()
                .map(|(c, _)| c)
                .collect();
            if let Ok(mut g) = MCP_EXPANDED_CATS.lock() {
                *g = Some(cats);
            }
            notify_redraw();
        }
        KEY_MCP_TOOLS_COLLAPSE_ALL => {
            MCP_UI_GROUP_EXPANDED.store(false, Ordering::Release);
            MCP_API_GROUP_EXPANDED.store(false, Ordering::Release);
            if let Ok(mut g) = MCP_UI_EXPANDED_SUBCATS.lock() {
                *g = Some(std::collections::HashSet::new());
            }
            if let Ok(mut g) = MCP_EXPANDED_CATS.lock() {
                *g = Some(std::collections::HashSet::new());
            }
            notify_redraw();
        }
        KEY_MCP_UI_GROUP_EXPAND => {
            let cur = MCP_UI_GROUP_EXPANDED.load(Ordering::Acquire);
            MCP_UI_GROUP_EXPANDED.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_API_GROUP_EXPAND => {
            let cur = MCP_API_GROUP_EXPANDED.load(Ordering::Acquire);
            MCP_API_GROUP_EXPANDED.store(!cur, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_UI_GROUP_TOGGLE => {
            let ui_names: Vec<String> = crate::embedded::mcp::catalog_categories()
                .into_iter()
                .flat_map(|(_, list)| list.into_iter())
                .filter(|t| crate::embedded::mcp::ui_backend::is_supported_ui_tool(&t.name))
                .map(|t| t.name.clone())
                .collect();
        let mut next_on = true;
        if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
            let all_on = !ui_names.is_empty()
                && ui_names.iter().all(|n| s.config.is_tool_enabled(n));
            next_on = !all_on;
                for name in &ui_names {
                    if next_on {
                        s.config.disabled_tools.remove(name);
                    } else {
                        s.config.disabled_tools.insert(name.clone());
                    }
                }
                s.push_audit(
                    "category_toggled",
                    serde_json::json!({"category": "ui_interaction", "enabled": next_on, "count": ui_names.len()}),
                );
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_ui_tools_toggled(
                next_on,
                ui_names.len(),
            ));
            notify_redraw();
        }
        KEY_MCP_API_GROUP_TOGGLE => {
            let all_names: Vec<String> = crate::embedded::mcp::catalog_categories()
                .into_iter()
                .flat_map(|(_, list)| list.into_iter().map(|t| t.name.clone()))
                .collect();
            let mut next_on = true;
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                let all_on = !all_names.is_empty()
                    && all_names.iter().all(|n| s.config.is_tool_enabled(n));
                next_on = !all_on;
                if next_on {
                    s.config.disabled_tools.clear();
                } else {
                    s.config.disabled_tools = all_names.iter().cloned().collect();
                }
                s.push_audit(
                    "category_toggled",
                    serde_json::json!({"category": "api_requests", "enabled": next_on, "count": all_names.len()}),
                );
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_api_tools_toggled(
                next_on,
                all_names.len(),
            ));
            notify_redraw();
        }
        k if (KEY_MCP_UI_SUBCAT_TOGGLE_BASE..KEY_MCP_UI_SUBCAT_TOGGLE_BASE + 16).contains(&k) => {
            let idx = (k - KEY_MCP_UI_SUBCAT_TOGGLE_BASE) as usize;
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
                let mut next_on = true;
                if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                    let all_on = !names.is_empty()
                        && names.iter().all(|n| s.config.is_tool_enabled(n));
                    next_on = !all_on;
                    for name in &names {
                        if next_on {
                            s.config.disabled_tools.remove(name);
                        } else {
                            s.config.disabled_tools.insert(name.clone());
                        }
                    }
                    s.push_audit(
                        "category_toggled",
                        serde_json::json!({"category": format!("ui:{sub_name}"), "enabled": next_on, "count": names.len()}),
                    );
                    let _ = crate::embedded::mcp::save_mcp_config(&s.config);
                }
                set_mcp_feedback(crate::embedded::i18n::tr_mcp_ui_sub_toggled(
                    crate::embedded::i18n::tr_mcp_ui_subcat(sub_name),
                    next_on,
                    names.len(),
                ));
            }
            notify_redraw();
        }
        k if (KEY_MCP_UI_TOOL_TOGGLE_BASE..KEY_MCP_UI_TOOL_TOGGLE_BASE + 64).contains(&k) => {
            let idx = (k - KEY_MCP_UI_TOOL_TOGGLE_BASE) as usize;
            let ui_name: Option<String> = crate::embedded::mcp::catalog_categories()
                .into_iter()
                .flat_map(|(_, list)| list.into_iter())
                .filter(|t| crate::embedded::mcp::ui_backend::is_supported_ui_tool(&t.name))
                .nth(idx)
                .map(|t| t.name.clone());
            if let Some(name) = ui_name {
                let mut next_on = true;
                if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                    next_on = !s.config.is_tool_enabled(&name);
                    if next_on {
                        s.config.disabled_tools.remove(&name);
                    } else {
                        s.config.disabled_tools.insert(name.clone());
                    }
                    s.push_audit(
                        "tool_toggled",
                        serde_json::json!({"tool": name, "enabled": next_on}),
                    );
                    let _ = crate::embedded::mcp::save_mcp_config(&s.config);
                }
                set_mcp_feedback(crate::embedded::i18n::tr_mcp_tool_toggled(&name, next_on));
            }
            notify_redraw();
        }
        k if (KEY_MCP_CAT_TOGGLE_BASE..KEY_MCP_CAT_TOGGLE_BASE + 64).contains(&k) => {
            let idx = (k - KEY_MCP_CAT_TOGGLE_BASE) as usize;
            let cats = crate::embedded::mcp::catalog_categories();
            if let Some((cat_name, tools)) = cats.get(idx) {
                let mut next_on = true;
                if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                    let all_on = !tools.is_empty()
                        && tools.iter().all(|t| s.config.is_tool_enabled(&t.name));
                    next_on = !all_on;
                    for t in tools {
                        if next_on {
                            s.config.disabled_tools.remove(&t.name);
                        } else {
                            s.config.disabled_tools.insert(t.name.clone());
                        }
                    }
                    s.push_audit(
                        "category_toggled",
                        serde_json::json!({"category": cat_name, "enabled": next_on, "count": tools.len()}),
                    );
                    let _ = crate::embedded::mcp::save_mcp_config(&s.config);
                }
                set_mcp_feedback(crate::embedded::i18n::tr_mcp_category_toggled(
                    crate::embedded::i18n::tr_mcp_category(cat_name),
                    next_on,
                    tools.len(),
                ));
            }
            notify_redraw();
        }
        k if (KEY_MCP_TOOL_TOGGLE_BASE..KEY_MCP_TOOL_TOGGLE_BASE + 400).contains(&k) => {
            let idx = (k - KEY_MCP_TOOL_TOGGLE_BASE) as usize;
            let tools_by_cat = crate::embedded::mcp::catalog_categories();
            let flat_name: Option<String> = tools_by_cat
                .into_iter()
                .flat_map(|(_, list)| list.into_iter())
                .nth(idx)
                .map(|t| t.name.clone());
            if let Some(name) = flat_name {
                let mut next_on = true;
                if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                    next_on = !s.config.is_tool_enabled(&name);
                    if next_on {
                        s.config.disabled_tools.remove(&name);
                    } else {
                        s.config.disabled_tools.insert(name.clone());
                    }
                    s.push_audit(
                        "tool_toggled",
                        serde_json::json!({"tool": name, "enabled": next_on}),
                    );
                    let _ = crate::embedded::mcp::save_mcp_config(&s.config);
                }
                set_mcp_feedback(crate::embedded::i18n::tr_mcp_tool_toggled(&name, next_on));
            }
            notify_redraw();
        }
        k if (KEY_MCP_UI_SUBCAT_EXPAND_BASE..KEY_MCP_UI_SUBCAT_EXPAND_BASE + 16).contains(&k) => {
            let idx = (k - KEY_MCP_UI_SUBCAT_EXPAND_BASE) as usize;
            let mut subcats: Vec<String> = crate::embedded::mcp::catalog_categories()
                .into_iter()
                .flat_map(|(_, list)| list.into_iter())
                .filter(|t| crate::embedded::mcp::ui_backend::is_supported_ui_tool(&t.name))
                .map(|t| crate::embedded::mcp::ui_backend::ui_tool_subcategory(&t.name).to_string())
                .collect();
            subcats.sort();
            subcats.dedup();
            if let Some(name) = subcats.get(idx) {
                if let Ok(mut g) = MCP_UI_EXPANDED_SUBCATS.lock() {
                    let set = g.get_or_insert_with(|| subcats.iter().cloned().collect());
                    if !set.remove(name) {
                        set.insert(name.clone());
                    }
                }
            }
            notify_redraw();
        }
        KEY_MCP_SCOPE_USERS_TAB => {
            MCP_SCOPE_TAB.store(0, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SCOPE_CHANNELS_TAB => {
            MCP_SCOPE_TAB.store(1, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SCOPE_GUILDS_TAB => {
            MCP_SCOPE_TAB.store(2, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SCOPE_INPUT_FOCUS => {
            ensure_search_wndproc_installed();
            PLUGIN_SEARCH_FOCUSED.store(false, Ordering::Release);
            MCP_PHRASE_FOCUSED.store(false, Ordering::Release);
            MCP_SCOPE_INPUT_FOCUSED.store(true, Ordering::Release);
            notify_redraw();
        }
        KEY_MCP_SCOPE_ADD => {
            let id = current_mcp_scope_input().trim().to_string();
            if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
                set_mcp_feedback(crate::embedded::i18n::tr_mcp_enter_id_first());
            } else {
                let tab = MCP_SCOPE_TAB.load(Ordering::Acquire);
                let mut added = false;
                if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                    let (list, label) = match tab {
                        0 => (&mut s.config.allowed_users, "allowed_users"),
                        1 => (&mut s.config.allowed_channels, "allowed_channels"),
                        _ => (&mut s.config.allowed_guilds, "allowed_guilds"),
                    };
                    if !list.iter().any(|x| x == &id) {
                        list.push(id.clone());
                        added = true;
                        s.push_audit(
                            "setting_changed",
                            serde_json::json!({"setting": label, "action": "add", "id": id}),
                        );
                        let _ = crate::embedded::mcp::save_mcp_config(&s.config);
                    }
                }
                if let Ok(mut inp) = MCP_SCOPE_INPUT.lock() {
                    inp.clear();
                }
                set_mcp_feedback(if added {
                    crate::embedded::i18n::tr_mcp_added_allow_list(&id)
                } else {
                    crate::embedded::i18n::tr_mcp_already_allow_list(&id)
                });
            }
            notify_redraw();
        }
        KEY_MCP_SCOPE_CLEAR_LIST => {
            let tab = MCP_SCOPE_TAB.load(Ordering::Acquire);
            let label = match tab {
                0 => "Users",
                1 => "Channels",
                _ => "Guilds",
            };
            let localized_label = match tab {
                0 => crate::embedded::i18n::tr_mcp_scope_users(),
                1 => crate::embedded::i18n::tr_mcp_scope_channels(),
                _ => crate::embedded::i18n::tr_mcp_scope_guilds(),
            };
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                match tab {
                    0 => s.config.allowed_users.clear(),
                    1 => s.config.allowed_channels.clear(),
                    _ => s.config.allowed_guilds.clear(),
                }
                s.push_audit(
                    "setting_changed",
                    serde_json::json!({"setting": label, "action": "clear"}),
                );
                let _ = crate::embedded::mcp::save_mcp_config(&s.config);
            }
            set_mcp_feedback(crate::embedded::i18n::tr_mcp_allow_list_cleared(
                localized_label,
            ));
            notify_redraw();
        }
        k if (KEY_MCP_SCOPE_REM_USER_BASE..KEY_MCP_SCOPE_REM_USER_BASE + 64).contains(&k) => {
            let idx = (k - KEY_MCP_SCOPE_REM_USER_BASE) as usize;
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                if idx < s.config.allowed_users.len() {
                    let removed = s.config.allowed_users.remove(idx);
                    s.push_audit(
                        "setting_changed",
                        serde_json::json!({"setting": "allowed_users", "action": "remove", "id": removed}),
                    );
                    let _ = crate::embedded::mcp::save_mcp_config(&s.config);
                }
            }
            notify_redraw();
        }
        k if (KEY_MCP_SCOPE_REM_CHAN_BASE..KEY_MCP_SCOPE_REM_CHAN_BASE + 64).contains(&k) => {
            let idx = (k - KEY_MCP_SCOPE_REM_CHAN_BASE) as usize;
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                if idx < s.config.allowed_channels.len() {
                    let removed = s.config.allowed_channels.remove(idx);
                    s.push_audit(
                        "setting_changed",
                        serde_json::json!({"setting": "allowed_channels", "action": "remove", "id": removed}),
                    );
                    let _ = crate::embedded::mcp::save_mcp_config(&s.config);
                }
            }
            notify_redraw();
        }
        k if (KEY_MCP_SCOPE_REM_GUILD_BASE..KEY_MCP_SCOPE_REM_GUILD_BASE + 64).contains(&k) => {
            let idx = (k - KEY_MCP_SCOPE_REM_GUILD_BASE) as usize;
            if let Ok(mut s) = crate::embedded::mcp::mcp_state().lock() {
                if idx < s.config.allowed_guilds.len() {
                    let removed = s.config.allowed_guilds.remove(idx);
                    s.push_audit(
                        "setting_changed",
                        serde_json::json!({"setting": "allowed_guilds", "action": "remove", "id": removed}),
                    );
                    let _ = crate::embedded::mcp::save_mcp_config(&s.config);
                }
            }
            notify_redraw();
        }
        k if (KEY_MCP_CAT_EXPAND_BASE..KEY_MCP_CAT_EXPAND_BASE + 64).contains(&k) => {
            let idx = (k - KEY_MCP_CAT_EXPAND_BASE) as usize;
            let cats = crate::embedded::mcp::catalog_categories();
            if let Some((cat_name, _)) = cats.get(idx) {
                if let Ok(mut g) = MCP_EXPANDED_CATS.lock() {
                    let set = g.get_or_insert_with(std::collections::HashSet::new);
                    if !set.remove(cat_name) {
                        set.insert(cat_name.clone());
                    }
                }
            }
            notify_redraw();
        }
        k if (KEY_MCP_APPROVE_BASE..KEY_MCP_APPROVE_BASE + 50).contains(&k) => {
            let idx = (k - KEY_MCP_APPROVE_BASE) as usize;
            let target = crate::embedded::mcp::mcp_state()
                .lock()
                .ok()
                .and_then(|s| mcp_pending_ids(&s).get(idx).cloned());
            if let Some(id) = target {
                let phrase = current_mcp_phrase();
                match crate::embedded::mcp::ui_approve(&id, Some(phrase.trim())) {
                    Ok(req) => {
                        if let Ok(mut p) = MCP_APPROVE_PHRASE.lock() {
                            p.clear();
                        }
                        set_mcp_feedback(crate::embedded::i18n::tr_mcp_approved(
                            &req.id, &req.tool,
                        ));
                    }
                    Err(code) => {
                        let msg = crate::embedded::mcp::approval_error_message(&code);
                        set_mcp_feedback(crate::embedded::i18n::tr_mcp_cannot_approve(
                            &id, &msg,
                        ));
                    }
                }
            }
            notify_redraw();
        }
        k if (KEY_MCP_DENY_BASE..KEY_MCP_DENY_BASE + 50).contains(&k) => {
            let idx = (k - KEY_MCP_DENY_BASE) as usize;
            let target = crate::embedded::mcp::mcp_state()
                .lock()
                .ok()
                .and_then(|s| mcp_pending_ids(&s).get(idx).cloned());
            if let Some(id) = target {
                match crate::embedded::mcp::ui_deny(&id) {
                    Ok(req) => {
                        set_mcp_feedback(crate::embedded::i18n::tr_mcp_denied(&req.id, &req.tool))
                    }
                    Err(code) => {
                        let msg = crate::embedded::mcp::approval_error_message(&code);
                        set_mcp_feedback(crate::embedded::i18n::tr_mcp_cannot_deny(&id, &msg));
                    }
                }
            }
            notify_redraw();
        }
        _ => return false,
    }
    true
}
