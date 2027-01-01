//! Click event handlers for MessageLogger, Notifications, and sidebar subviews.

use super::*;

pub(super) fn handle_subview_click(key: u64) -> bool {
    match key {
        KEY_ML_VIEW_BACK => {
            PLUGINS_SUBVIEW.store(0, Ordering::Release);
            notify_redraw();
        }
        KEY_ML_VIEW_TAB_LOG => {
            PLUGINS_SUBVIEW.store(1, Ordering::Release);
            crate::embedded::sidebar::expand_plugins_extra();
            notify_redraw();
        }
        KEY_ML_VIEW_TAB_HISTORY => {
            PLUGINS_SUBVIEW.store(2, Ordering::Release);
            ML_HIST_VER_IDX.store(0, Ordering::Release);
            crate::embedded::sidebar::expand_plugins_extra();
            notify_redraw();
        }
        KEY_ML_LOG_FILTER_ALL => {
            ML_LOG_FILTER.store(0, Ordering::Release);
            notify_redraw();
        }
        KEY_ML_LOG_FILTER_DELETED => {
            ML_LOG_FILTER.store(1, Ordering::Release);
            notify_redraw();
        }
        KEY_ML_LOG_FILTER_EDITED => {
            ML_LOG_FILTER.store(2, Ordering::Release);
            notify_redraw();
        }
        KEY_ML_LOG_CLEAR_ALL => {
            let plugins = plugin_chain().plugins();
            if let Some(plugin) = plugins.iter().find(|p| p.meta().id == "messageLogger") {
                if let Ok(mut host) = host_state().lock() {
                    host.run_plugin_action(plugin.as_ref(), "clear_all");
                    crate::embedded::message_logger_ui::drain_host_ui_signals(&mut host);
                    let msg = crate::embedded::i18n::tr_notif_log_cleared();
                    host.push_notification(
                        crate::embedded::i18n::tr_message_log(),
                        msg,
                        "MessageLogger",
                        pv_core::NotificationKind::Info,
                    );
                }
            }
            notify_redraw();
        }
        KEY_NOTIF_VIEW_BACK => {
            VENCORD_SUBVIEW.store(0, Ordering::Release);
            notify_redraw();
        }
        KEY_NOTIF_VIEW_TAB_SETTINGS => {
            VENCORD_SUBVIEW.store(1, Ordering::Release);
            crate::embedded::sidebar::expand_vencord_extra();
            notify_redraw();
        }
        KEY_NOTIF_VIEW_TAB_LOG => {
            VENCORD_SUBVIEW.store(2, Ordering::Release);
            crate::embedded::sidebar::expand_vencord_extra();
            notify_redraw();
        }
        KEY_NOTIF_STYLE_NOT_FOCUSED | KEY_NOTIF_STYLE_ALWAYS | KEY_NOTIF_STYLE_NEVER => {
            let val = match key {
                KEY_NOTIF_STYLE_ALWAYS => "always",
                KEY_NOTIF_STYLE_NEVER => "never",
                _ => "not-focused",
            };
            if let Ok(mut h) = host_state().lock() {
                h.config.notifications.style = val.to_string();
            }
            save_config_to_env();
            let label = match val {
                "always" => crate::embedded::i18n::tr_notif_opt_always(),
                "never" => crate::embedded::i18n::tr_notif_opt_never(),
                _ => crate::embedded::i18n::tr_notif_opt_not_focused(),
            };
            set_status(crate::embedded::i18n::tr_notif_style_status(label));
            notify_redraw();
        }
        KEY_NOTIF_POS_BOTTOM_RIGHT | KEY_NOTIF_POS_TOP_RIGHT => {
            let val = if key == KEY_NOTIF_POS_TOP_RIGHT {
                "top-right"
            } else {
                "bottom-right"
            };
            if let Ok(mut h) = host_state().lock() {
                h.config.notifications.position = val.to_string();
            }
            save_config_to_env();
            let label = if key == KEY_NOTIF_POS_TOP_RIGHT {
                crate::embedded::i18n::tr_top_right()
            } else {
                crate::embedded::i18n::tr_bottom_right()
            };
            set_status(crate::embedded::i18n::tr_notif_position_status(label));
            notify_redraw();
        }
        KEY_NOTIF_TIMEOUT_DEC => {
            if let Ok(mut h) = host_state().lock() {
                h.config.notifications.timeout_ms =
                    h.config.notifications.timeout_ms.saturating_sub(1000);
            }
            save_config_to_env();
            notify_redraw();
        }
        KEY_NOTIF_TIMEOUT_INC => {
            if let Ok(mut h) = host_state().lock() {
                let next = (h.config.notifications.timeout_ms + 1000).min(20_000);
                h.config.notifications.timeout_ms = next;
            }
            save_config_to_env();
            notify_redraw();
        }
        k if (KEY_NOTIF_TIMEOUT_PRESET_BASE..KEY_NOTIF_TIMEOUT_PRESET_BASE + 5).contains(&k) => {
            let idx = (k - KEY_NOTIF_TIMEOUT_PRESET_BASE) as usize;
            if let Some(&ms) = notif_views::TIMEOUT_PRESETS_MS.get(idx) {
                if let Ok(mut h) = host_state().lock() {
                    h.config.notifications.timeout_ms = ms;
                }
                save_config_to_env();
                notify_redraw();
            }
        }
        KEY_NOTIF_LIMIT_DEC => {
            if let Ok(mut h) = host_state().lock() {
                h.config.notifications.log_limit =
                    h.config.notifications.log_limit.saturating_sub(25);
            }
            save_config_to_env();
            notify_redraw();
        }
        KEY_NOTIF_LIMIT_INC => {
            if let Ok(mut h) = host_state().lock() {
                let next = (h.config.notifications.log_limit + 25).min(200);
                h.config.notifications.log_limit = next;
            }
            save_config_to_env();
            notify_redraw();
        }
        k if (KEY_NOTIF_LIMIT_PRESET_BASE..KEY_NOTIF_LIMIT_PRESET_BASE + 5).contains(&k) => {
            let idx = (k - KEY_NOTIF_LIMIT_PRESET_BASE) as usize;
            if let Some(&lim) = notif_views::LIMIT_PRESETS.get(idx) {
                if let Ok(mut h) = host_state().lock() {
                    h.config.notifications.log_limit = lim;
                }
                save_config_to_env();
                notify_redraw();
            }
        }
        KEY_NOTIF_TEST_SEND => {
            let mut forced_toast: Option<(pv_core::NotificationEntry, pv_core::NotificationsConfig)> = None;
            if let Ok(mut h) = host_state().lock() {
                let enabled_cnt = plugin_chain()
                    .plugins()
                    .iter()
                    .filter(|p| h.config.is_enabled(p.meta().id, p.meta().required))
                    .count();
                let msg = crate::embedded::i18n::tr_notif_test_delivered(
                    enabled_cnt,
                    h.config.notifications.style.as_str(),
                    h.config.notifications.position.as_str(),
                );
                let title = crate::embedded::i18n::tr_notif_title();
                let prev_limit = h.config.notifications.log_limit;
                let notif_cfg = h.config.notifications.clone();
                // Temporarily ensure we get an entry even if log is disabled; only push to log if limit > 0.
                if prev_limit > 0 {
                    // Suppress the automatic listener so the forced preview toast below does not duplicate.
                    crate::embedded::notifications::with_listener_suppressed(|| {
                        h.push_notification(title, msg.clone(), "Vencord", pv_core::NotificationKind::Info);
                    });
                }
                forced_toast = Some((
                    pv_core::NotificationEntry {
                        id: 0,
                        timestamp: String::new(),
                        title: title.to_string(),
                        body: msg,
                        source: "Vencord".to_string(),
                        kind: pv_core::NotificationKind::Info,
                    },
                    notif_cfg,
                ));
            }
            if let Some((entry, cfg)) = forced_toast {
                // Respect the configured desktop notification style so users can test
                // both in-app GPUI toasts and native OS desktop notifications.
                crate::embedded::notifications::dispatch_notification(&entry, &cfg);
            }
            set_status(crate::embedded::i18n::tr_notif_sent_to_log());
            notify_redraw();
        }
        KEY_NOTIF_LOG_CLEAR_ALL => {
            if let Ok(mut h) = host_state().lock() {
                h.clear_notifications();
            }
            set_status(crate::embedded::i18n::tr_notif_log_cleared());
            notify_redraw();
        }
        KEY_NOTIF_LOG_FILTER_ALL => {
            NOTIF_LOG_FILTER.store(0, Ordering::Release);
            notify_redraw();
        }
        KEY_NOTIF_LOG_FILTER_PLUGIN => {
            NOTIF_LOG_FILTER.store(1, Ordering::Release);
            notify_redraw();
        }
        KEY_NOTIF_LOG_FILTER_SYSTEM => {
            NOTIF_LOG_FILTER.store(2, Ordering::Release);
            notify_redraw();
        }
        k if (KEY_NOTIF_LOG_DELETE_BASE..KEY_NOTIF_LOG_DELETE_BASE + 100).contains(&k) => {
            let slot = (k - KEY_NOTIF_LOG_DELETE_BASE) as usize;
            let filter = current_notif_log_filter();
            if let Ok(mut h) = host_state().lock() {
                let target_id = h
                    .notifications
                    .iter()
                    .filter(|e| match filter {
                        NotifLogFilter::All => true,
                        NotifLogFilter::Plugin => {
                            !e.source.eq_ignore_ascii_case("system")
                                && !e.source.eq_ignore_ascii_case("vencord")
                        }
                        NotifLogFilter::System => {
                            e.source.eq_ignore_ascii_case("system")
                                || e.source.eq_ignore_ascii_case("vencord")
                        }
                    })
                    .nth(slot)
                    .map(|e| e.id);
                if let Some(id) = target_id {
                    h.delete_notification(id);
                }
            }
            notify_redraw();
        }
        k if (KEY_ML_HIST_VER_BASE..KEY_ML_HIST_VER_BASE + 32).contains(&k) => {
            let v_idx = (k - KEY_ML_HIST_VER_BASE) as usize;
            ML_HIST_VER_IDX.store(v_idx, Ordering::Release);
            notify_redraw();
        }
        KEY_NOTIF_KIND_INFO_TOGGLE
        | KEY_NOTIF_KIND_SUCCESS_TOGGLE
        | KEY_NOTIF_KIND_WARNING_TOGGLE
        | KEY_NOTIF_KIND_ERROR_TOGGLE => {
            if let Ok(mut h) = host_state().lock() {
                match key {
                    KEY_NOTIF_KIND_INFO_TOGGLE => {
                        h.config.notifications.kind_info = !h.config.notifications.kind_info;
                    }
                    KEY_NOTIF_KIND_SUCCESS_TOGGLE => {
                        h.config.notifications.kind_success = !h.config.notifications.kind_success;
                    }
                    KEY_NOTIF_KIND_WARNING_TOGGLE => {
                        h.config.notifications.kind_warning = !h.config.notifications.kind_warning;
                    }
                    _ => {
                        h.config.notifications.kind_error = !h.config.notifications.kind_error;
                    }
                }
            }
            save_config_to_env();
            notify_redraw();
        }
        k if (KEY_ML_LOG_OPEN_CHAN_BASE..KEY_ML_LOG_OPEN_CHAN_BASE + 100).contains(&k) => {
            let slot_idx = (k - KEY_ML_LOG_OPEN_CHAN_BASE) as usize;
            let filter = current_ml_log_filter();
            let target_ch = host_state().lock().ok().and_then(|hs| {
                let map = hs.kv.get("messageLogger")?;
                let mut rows: Vec<(u64, String, bool, bool)> = map
                    .iter()
                    .filter(|(k, _)| k.starts_with("msg:"))
                    .filter_map(|(_, v)| {
                        let del = v.get("deleted").and_then(serde_json::Value::as_bool).unwrap_or(false);
                        let has_ed = v
                            .get("editHistory")
                            .and_then(serde_json::Value::as_array)
                            .is_some_and(|a| !a.is_empty());
                        if !del && !has_ed {
                            return None;
                        }
                        let id = v.get("id").and_then(serde_json::Value::as_str)?;
                        let ch = v.get("channel_id").and_then(serde_json::Value::as_str)?;
                        Some((id.parse::<u64>().unwrap_or(0), ch.to_string(), del, has_ed))
                    })
                    .collect();
                rows.sort_by(|a, b| b.0.cmp(&a.0));
                rows.into_iter()
                    .filter(|(_, _, del, has_ed)| match filter {
                        MlLogFilter::All => true,
                        MlLogFilter::Deleted => *del,
                        MlLogFilter::Edited => *has_ed,
                    })
                    .nth(slot_idx)
                    .map(|(_, ch, _, _)| ch)
            });
            if let Some(ch_id) = target_ch {
                win32_input::post_escape_to_close_settings();
                let ch_owned = ch_id.clone();
                let cached_gid = host_state().lock().ok().and_then(|hs| {
                    let map = hs.kv.get("messageLogger")?;
                    map.iter().find_map(|(k, v)| {
                        if k.starts_with("msg:")
                            && v.get("channel_id").and_then(serde_json::Value::as_str)
                                == Some(ch_owned.as_str())
                        {
                            v.get("guild_id")
                                .and_then(serde_json::Value::as_str)
                                .and_then(|g| g.parse::<u64>().ok())
                        } else {
                            None
                        }
                    })
                });
                let _ = std::thread::Builder::new()
                    .name("pv-ml-open-chan".into())
                    .spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(160));
                        let target = format!("channel-actions-{ch_owned}");
                        let gid_opt = cached_gid.or_else(|| {
                            crate::embedded::ui_accesskit::lookup_guild_for_channel(&ch_owned)
                                .and_then(|g| g.parse::<u64>().ok())
                        });
                        // Switch to the target server (via rail-guild name click, NOT
                        // `JumpToGuild` which expects a 1..9 hotkey index) or DM home
                        // (`rail-home`) before clicking the target channel.
                        let mut switched_context = false;
                        if let Some(guild_id) = gid_opt {
                            if let Some(g_name) =
                                crate::embedded::ui_accesskit::lookup_guild_name(&guild_id.to_string())
                            {
                                let q = g_name.to_ascii_lowercase();
                                if let Some(rail) = crate::embedded::ui_accesskit::cached_nodes()
                                    .into_iter()
                                    .find(|n| {
                                        n.author_id == "rail-guild"
                                            && n.name.to_ascii_lowercase().contains(&q)
                                    })
                                {
                                    let res = crate::embedded::ui_accesskit::dispatch_action(
                                        rail.id,
                                        crate::embedded::ui_accesskit::ActionKind::Click,
                                        None,
                                    );
                                    crate::abi_log(format!(
                                        "[ml-open-chan] clicked rail-guild={guild_id} ({g_name:?}) res={res:?}"
                                    ));
                                    switched_context = res.is_ok();
                                }
                            }
                        } else if let Some(home) = crate::embedded::ui_accesskit::cached_nodes()
                            .into_iter()
                            .find(|n| n.author_id == "rail-home")
                        {
                            let res = crate::embedded::ui_accesskit::dispatch_action(
                                home.id,
                                crate::embedded::ui_accesskit::ActionKind::Click,
                                None,
                            );
                            crate::abi_log(format!("[ml-open-chan] clicked rail-home res={res:?}"));
                            switched_context = res.is_ok();
                        }
                        if switched_context {
                            std::thread::sleep(std::time::Duration::from_millis(320));
                        }
                        let mut clicked = false;
                        let suffix = format!("/{ch_owned}");
                        for _ in 0..8 {
                            let nodes = crate::embedded::ui_accesskit::cached_nodes();
                            let matched_id = if let Some(pos) =
                                nodes.iter().position(|n| n.author_id == target)
                            {
                                if pos > 0 && nodes[pos - 1].author_id == "sidebar-channel" {
                                    Some(nodes[pos - 1].id)
                                } else {
                                    Some(nodes[pos].id)
                                }
                            } else {
                                nodes
                                    .iter()
                                    .find(|n| {
                                        (n.role == 0x5 && n.placeholder.ends_with(&suffix))
                                            || n.value.ends_with(&suffix)
                                    })
                                    .map(|n| n.id)
                            };
                            if let Some(node_id) = matched_id {
                                let res = crate::embedded::ui_accesskit::dispatch_action(
                                    node_id,
                                    crate::embedded::ui_accesskit::ActionKind::Click,
                                    None,
                                );
                                crate::abi_log(format!(
                                    "[ml-open-chan] clicked node={node_id:#x} ch={ch_owned} res={res:?}"
                                ));
                                clicked = true;
                                break;
                            }
                            std::thread::sleep(std::time::Duration::from_millis(120));
                        }
                        if !clicked {
                            crate::abi_log(format!(
                                "[ml-open-chan] channel node not found ch={ch_owned} gid={gid_opt:?}"
                            ));
                        }
                    });
            }
        }
        k if (KEY_ML_LOG_OPEN_HIST_BASE..KEY_ML_LOG_OPEN_HIST_BASE + 100).contains(&k) => {
            let slot_idx = (k - KEY_ML_LOG_OPEN_HIST_BASE) as usize;
            let filter = current_ml_log_filter();
            let target_id = host_state().lock().ok().and_then(|hs| {
                let map = hs.kv.get("messageLogger")?;
                let mut rows: Vec<(u64, String, bool, bool)> = map
                    .iter()
                    .filter(|(k, _)| k.starts_with("msg:"))
                    .filter_map(|(k, v)| {
                        let del = v.get("deleted").and_then(serde_json::Value::as_bool).unwrap_or(false);
                        let has_ed = v
                            .get("editHistory")
                            .and_then(serde_json::Value::as_array)
                            .is_some_and(|a| !a.is_empty());
                        if !del && !has_ed {
                            return None;
                        }
                        let id = v
                            .get("id")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or_else(|| k.strip_prefix("msg:").unwrap_or(""))
                            .to_string();
                        Some((id.parse::<u64>().unwrap_or(0), id, del, has_ed))
                    })
                    .collect();
                rows.sort_by(|a, b| b.0.cmp(&a.0));
                rows.into_iter()
                    .filter(|(_, _, del, has_ed)| match filter {
                        MlLogFilter::All => true,
                        MlLogFilter::Deleted => *del,
                        MlLogFilter::Edited => *has_ed,
                    })
                    .nth(slot_idx)
                    .map(|(_, id, _, _)| id)
            });
            if let Some(id) = target_id {
                if let Ok(mut g) = ML_HIST_SELECTED_MSG_ID.lock() {
                    *g = Some(id);
                }
                ML_HIST_VER_IDX.store(0, Ordering::Release);
                PLUGINS_SUBVIEW.store(2, Ordering::Release);
                crate::embedded::sidebar::expand_plugins_extra();
                notify_redraw();
            }
        }
        k if (KEY_ML_LOG_CLEAR_MSG_BASE..KEY_ML_LOG_CLEAR_MSG_BASE + 100).contains(&k) => {
            let slot_idx = (k - KEY_ML_LOG_CLEAR_MSG_BASE) as usize;
            let filter = current_ml_log_filter();
            let target_id = host_state().lock().ok().and_then(|hs| {
                let map = hs.kv.get("messageLogger")?;
                let mut rows: Vec<(u64, String, bool, bool)> = map
                    .iter()
                    .filter(|(k, _)| k.starts_with("msg:"))
                    .filter_map(|(k, v)| {
                        let del = v.get("deleted").and_then(serde_json::Value::as_bool).unwrap_or(false);
                        let has_ed = v
                            .get("editHistory")
                            .and_then(serde_json::Value::as_array)
                            .is_some_and(|a| !a.is_empty());
                        if !del && !has_ed {
                            return None;
                        }
                        let id = v
                            .get("id")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or_else(|| k.strip_prefix("msg:").unwrap_or(""))
                            .to_string();
                        Some((id.parse::<u64>().unwrap_or(0), id, del, has_ed))
                    })
                    .collect();
                rows.sort_by(|a, b| b.0.cmp(&a.0));
                rows.into_iter()
                    .filter(|(_, _, del, has_ed)| match filter {
                        MlLogFilter::All => true,
                        MlLogFilter::Deleted => *del,
                        MlLogFilter::Edited => *has_ed,
                    })
                    .nth(slot_idx)
                    .map(|(_, id, _, _)| id)
            });
            if let Some(id_str) = target_id {
                if let Ok(msg_id) = id_str.parse::<u64>() {
                    if let Ok(mut hs) = host_state().lock() {
                        let target = pv_core::ContextMenuTarget {
                            kind: pv_core::ContextMenuKind::Message,
                            id: Some(msg_id),
                            secondary_id: None,
                        };
                        let _ = plugin_chain().dispatch_context_menu_action(
                            &mut hs,
                            "messageLogger",
                            "ml-remove-history",
                            &target,
                        );
                        crate::embedded::message_logger_ui::drain_host_ui_signals(&mut hs);
                    }
                    notify_redraw();
                }
            }
        }
        k if (KEY_ML_HIST_SELECT_MSG_BASE..KEY_ML_HIST_SELECT_MSG_BASE + 100).contains(&k) => {
            let sel_idx = (k - KEY_ML_HIST_SELECT_MSG_BASE) as usize;
            let target_id = host_state().lock().ok().and_then(|hs| {
                let map = hs.kv.get("messageLogger")?;
                let mut rows: Vec<(u64, String)> = map
                    .iter()
                    .filter(|(k, _)| k.starts_with("msg:"))
                    .filter_map(|(k, v)| {
                        let has_ed = v
                            .get("editHistory")
                            .and_then(serde_json::Value::as_array)
                            .is_some_and(|a| !a.is_empty());
                        if !has_ed {
                            return None;
                        }
                        let id = v
                            .get("id")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or_else(|| k.strip_prefix("msg:").unwrap_or(""))
                            .to_string();
                        Some((id.parse::<u64>().unwrap_or(0), id))
                    })
                    .collect();
                rows.sort_by(|a, b| b.0.cmp(&a.0));
                rows.into_iter().nth(sel_idx).map(|(_, id)| id)
            });
            if let Some(id) = target_id {
                if let Ok(mut g) = ML_HIST_SELECTED_MSG_ID.lock() {
                    *g = Some(id);
                }
                ML_HIST_VER_IDX.store(0, Ordering::Release);
                notify_redraw();
            }
        }
        k if (KEY_PLUGIN_ACTION_BASE..KEY_PLUGIN_ACTION_BASE + 32).contains(&k) => {
            let a_idx = (k - KEY_PLUGIN_ACTION_BASE) as usize;
            let sel_idx = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
            if let Some(p_idx) = sel_idx {
                let plugins = plugin_chain().plugins();
                if let Some(plugin) = plugins.get(p_idx) {
                    if let Some(action) = plugin.plugin_actions().get(a_idx) {
                        pv_log!(
                            LogCategory::Plugin,
                            LogLevel::Debug,
                            "pv-loader/pages",
                            "settings plugin action button plugin={} action_id={}",
                            plugin.meta().id,
                            action.id
                        );
                        if plugin.meta().id == "messageLogger"
                            && (action.id == "view_log" || action.id == "view_latest_history")
                        {
                            if let Ok(mut sel) = SELECTED_PLUGIN.lock() {
                                *sel = None;
                            }
                            if let Ok(mut f) = FOCUSED_PLUGIN_STR_IDX.lock() {
                                *f = None;
                            }
                            if action.id == "view_log" {
                                PLUGINS_SUBVIEW.store(1, Ordering::Release);
                            } else {
                                ML_HIST_VER_IDX.store(0, Ordering::Release);
                                PLUGINS_SUBVIEW.store(2, Ordering::Release);
                            }
                            crate::embedded::sidebar::expand_plugins_extra();
                            notify_redraw();
                            return true;
                        }
                        if let Ok(mut host) = host_state().lock() {
                            host.run_plugin_action(plugin.as_ref(), action.id);
                            if plugin.meta().id == "messageLogger" {
                                crate::embedded::message_logger_ui::drain_host_ui_signals(&mut host);
                            }
                        }
                        save_config_to_env();
                        notify_redraw();
                    }
                }
            }
        }
        k if (KEY_PLUGIN_EXTRA_SUBVIEW_BASE..KEY_PLUGIN_EXTRA_SUBVIEW_BASE + 32).contains(&k) => {
            let subview = (k - KEY_PLUGIN_EXTRA_SUBVIEW_BASE) as u8;
            if plugin_extra_subview_available(subview) {
                SELECTION.select(Some(VencordPage::Plugins));
                PLUGINS_SUBVIEW.store(subview, Ordering::Release);
                crate::embedded::sidebar::expand_plugins_extra();
                crate::embedded::sidebar::try_switch_to_carrier_from_click();
                notify_redraw();
            }
        }
        k if (KEY_VENCORD_SUBVIEW_BASE..KEY_VENCORD_SUBVIEW_BASE + 16).contains(&k) => {
            let subview = (k - KEY_VENCORD_SUBVIEW_BASE) as u8;
            if matches!(subview, 1 | 2) {
                SELECTION.select(Some(VencordPage::Vencord));
                VENCORD_SUBVIEW.store(subview, Ordering::Release);
                crate::embedded::sidebar::expand_vencord_extra();
                crate::embedded::sidebar::try_switch_to_carrier_from_click();
                notify_redraw();
            }
        }
        _ => return false,
    }
    true
}
