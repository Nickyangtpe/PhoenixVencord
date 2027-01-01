//! Plugin execution chain and in-memory host state.

use crate::config::{Config, NotificationsConfig};
use crate::event::{Event, EventKind, HttpMethod, Verdict};
use crate::logging::{self, LogCategory, LogLevel};
use crate::plugin::{Host, Plugin, SettingValue};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub type NotificationListener = fn(&NotificationEntry, &NotificationsConfig);
static NOTIFICATION_LISTENER: OnceLock<NotificationListener> = OnceLock::new();

/// Registers an optional host callback invoked whenever a notification is pushed.
/// Callers should keep the listener non-blocking because `HostState` may be locked.
pub fn set_notification_listener(listener: NotificationListener) {
    let _ = NOTIFICATION_LISTENER.set(listener);
}

const MAX_HOST_LOGS: usize = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct NotificationEntry {
    pub id: u64,
    pub timestamp: String,
    pub title: String,
    pub body: String,
    pub source: String,
    pub kind: NotificationKind,
}

#[derive(Debug, Clone)]
pub struct PendingRestRequest {
    pub plugin_id: String,
    pub method: HttpMethod,
    pub route: String,
    pub body: Option<Value>,
}

#[derive(Debug, Default)]
pub struct HostState {
    pub config: Config,
    pub kv: BTreeMap<String, BTreeMap<String, Value>>,
    pub logs: Vec<String>,
    pub notifications: Vec<NotificationEntry>,
    pub next_notification_id: u64,
    pub pending_rest: Vec<PendingRestRequest>,
}

impl HostState {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            kv: BTreeMap::new(),
            logs: Vec::new(),
            notifications: Vec::new(),
            next_notification_id: 1,
            pending_rest: Vec::new(),
        }
    }

    pub fn drain_pending_rest(&mut self) -> Vec<PendingRestRequest> {
        std::mem::take(&mut self.pending_rest)
    }

    pub fn push_notification(
        &mut self,
        title: impl Into<String>,
        body: impl Into<String>,
        source: impl Into<String>,
        kind: NotificationKind,
    ) {
        let limit = self.config.notifications.log_limit;
        let id = self.next_notification_id.max(1);
        self.next_notification_id = id + 1;
        let unix_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let timestamp = logging::format_utc_timestamp(unix_ms);
        let entry = NotificationEntry {
            id,
            timestamp,
            title: title.into(),
            body: body.into(),
            source: source.into(),
            kind,
        };
        if self.config.notifications.kind_enabled(kind) {
            if let Some(listener) = NOTIFICATION_LISTENER.get() {
                listener(&entry, &self.config.notifications);
            }
        }
        if limit > 0 {
            self.notifications.insert(0, entry);
            if self.notifications.len() > limit {
                self.notifications.truncate(limit);
            }
        }
    }

    pub fn delete_notification(&mut self, id: u64) -> bool {
        let before = self.notifications.len();
        self.notifications.retain(|n| n.id != id);
        self.notifications.len() != before
    }

    pub fn clear_notifications(&mut self) {
        self.notifications.clear();
    }

    pub fn push_log(&mut self, line: String) {
        if self.logs.len() >= MAX_HOST_LOGS {
            let drop = self.logs.len() - MAX_HOST_LOGS + 1;
            self.logs.drain(..drop);
        }
        self.logs.push(line);
    }

    pub fn run_plugin_action(&mut self, plugin: &dyn Plugin, action_id: &str) {
        let meta = plugin.meta();
        if logging::enabled(LogCategory::Plugin, LogLevel::Debug) {
            logging::emit(
                LogCategory::Plugin,
                LogLevel::Debug,
                "pv-core/action",
                format!("plugin_action start plugin={} action={action_id}", meta.id),
            );
        }
        let mut host = ScopedHost {
            plugin_id: meta.id,
            defaults: meta.settings,
            state: self,
        };
        plugin.on_plugin_action(&mut host, action_id);
        if logging::enabled(LogCategory::Plugin, LogLevel::Debug) {
            logging::emit(
                LogCategory::Plugin,
                LogLevel::Debug,
                "pv-core/action",
                format!("plugin_action done plugin={} action={action_id}", meta.id),
            );
        }
    }
}

struct ScopedHost<'a> {
    plugin_id: &'a str,
    defaults: &'a [crate::plugin::SettingDef],
    state: &'a mut HostState,
}

impl<'a> Host for ScopedHost<'a> {
    fn get_setting(&self, key: &str) -> Option<SettingValue> {
        if let Some(v) = self
            .state
            .config
            .plugins
            .get(self.plugin_id)
            .and_then(|p| p.settings.get(key))
        {
            return Some(v.clone());
        }
        self.defaults
            .iter()
            .find(|d| d.key == key)
            .map(|d| d.default.clone())
    }

    fn kv_get(&self, key: &str) -> Option<&Value> {
        self.state.kv.get(self.plugin_id)?.get(key)
    }

    fn kv_set(&mut self, key: String, value: Value) {
        if logging::plugin_enabled(self.plugin_id, LogLevel::Trace) {
            logging::emit_plugin(
                self.plugin_id,
                LogLevel::Trace,
                "pv-core/kv",
                format!("kv_set key={key} value={value}"),
            );
        }
        self.state
            .kv
            .entry(self.plugin_id.to_string())
            .or_default()
            .insert(key, value);
    }

    fn kv_remove(&mut self, key: &str) -> Option<Value> {
        let removed = self.state.kv.get_mut(self.plugin_id)?.remove(key);
        if logging::plugin_enabled(self.plugin_id, LogLevel::Trace) {
            logging::emit_plugin(
                self.plugin_id,
                LogLevel::Trace,
                "pv-core/kv",
                format!("kv_remove key={key} removed={}", removed.is_some()),
            );
        }
        removed
    }

    fn log(&mut self, level: &str, msg: &str) {
        let level_enum = LogLevel::parse(level).unwrap_or(LogLevel::Info);
        let line = format!("[{level}][{}] {msg}", self.plugin_id);
        self.state.push_log(line);
        if logging::plugin_enabled(self.plugin_id, level_enum) {
            logging::emit_plugin(
                self.plugin_id,
                level_enum,
                "pv-plugin",
                msg.to_string(),
            );
        }
    }

    fn notify(&mut self, title: &str, body: &str, kind: NotificationKind) {
        self.state
            .push_notification(title, body, self.plugin_id, kind);
    }

    fn queue_rest(&mut self, method: HttpMethod, route: &str, body: Option<Value>) {
        if self.state.pending_rest.len() >= 64 {
            self.state.pending_rest.remove(0);
        }
        self.state.pending_rest.push(PendingRestRequest {
            plugin_id: self.plugin_id.to_string(),
            method,
            route: route.to_string(),
            body,
        });
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChainOutcome {
    Pass,
    Changed,
    Drop,
    Reply { status: u16, body: Option<Value> },
}

fn outcome_tag(outcome: &ChainOutcome) -> String {
    match outcome {
        ChainOutcome::Pass => "Pass".to_string(),
        ChainOutcome::Changed => "Changed".to_string(),
        ChainOutcome::Drop => "Drop".to_string(),
        ChainOutcome::Reply { status, body } => {
            format!("Reply(status={status}, has_body={})", body.is_some())
        }
    }
}

fn verdict_name(verdict: &Verdict) -> &'static str {
    match verdict {
        Verdict::Pass => "Pass",
        Verdict::Changed => "Changed",
        Verdict::Drop => "Drop",
        Verdict::Reply { .. } => "Reply",
    }
}

pub struct Chain {
    plugins: Vec<Box<dyn Plugin>>,
}

impl Chain {
    pub fn new(plugins: Vec<Box<dyn Plugin>>) -> Self {
        Self { plugins }
    }

    pub fn plugins(&self) -> &[Box<dyn Plugin>] {
        &self.plugins
    }

    pub fn wants(&self, state: &HostState, kind: &EventKind<'_>) -> bool {
        let any = self.plugins.iter().any(|p| {
            let meta = p.meta();
            state.config.is_enabled(meta.id, meta.required) && p.wants(kind)
        });
        if logging::enabled(LogCategory::Plugin, LogLevel::Trace) {
            logging::emit(
                LogCategory::Plugin,
                LogLevel::Trace,
                "pv-core/chain",
                format!("wants any={any} kind={kind:?}"),
            );
        }
        any
    }

    fn enabled_plugins<'a>(
        &'a self,
        state: &HostState,
        kind: &EventKind<'_>,
        event_label: &str,
    ) -> Vec<(usize, &'a dyn Plugin)> {
        let trace = logging::enabled(LogCategory::Plugin, LogLevel::Trace);
        let mut out = Vec::new();
        for (idx, p) in self.plugins.iter().enumerate() {
            let meta = p.meta();
            let enabled = state.config.is_enabled(meta.id, meta.required);
            if !enabled {
                if trace {
                    logging::emit(
                        LogCategory::Plugin,
                        LogLevel::Trace,
                        "pv-core/chain",
                        format!("chain {event_label} skip plugin={} reason=disabled", meta.id),
                    );
                }
                continue;
            }
            let wants = p.wants(kind);
            if !wants {
                if trace {
                    logging::emit(
                        LogCategory::Plugin,
                        LogLevel::Trace,
                        "pv-core/chain",
                        format!("chain {event_label} skip plugin={} reason=not_interested", meta.id),
                    );
                }
                continue;
            }
            if trace {
                logging::emit(
                    LogCategory::Plugin,
                    LogLevel::Trace,
                    "pv-core/chain",
                    format!("chain {event_label} invoke plugin={} idx={idx}", meta.id),
                );
            }
            out.push((idx, p.as_ref()));
        }
        out
    }

    pub fn run_rest_request(
        &self,
        state: &mut HostState,
        method: HttpMethod,
        route: &str,
        query: Option<&str>,
        body: &mut Option<Value>,
    ) -> ChainOutcome {
        let mut changed = false;
        let kind = EventKind::RestRequest { method, route };
        let event_label = format!("rest_request method={} route={route}", method.as_str());
        if logging::enabled(LogCategory::Rest, LogLevel::Trace) {
            logging::emit(
                LogCategory::Rest,
                LogLevel::Trace,
                "pv-core/chain",
                format!(
                    "chain {event_label} query={:?} body_len={}",
                    query,
                    body.as_ref().map(|b| b.to_string().len()).unwrap_or(0)
                ),
            );
        }
        let candidates = self.enabled_plugins(state, &kind, &event_label);
        let decided_by: Option<&'static str> = None;
        for (_, p) in candidates {
            let meta = p.meta();
            let mut host = ScopedHost {
                plugin_id: meta.id,
                defaults: meta.settings,
                state,
            };
            let ev = Event::RestRequest {
                method,
                route,
                query,
                body,
            };
            let verdict = p.on_event(&mut host, ev);
            let is_interesting = matches!(verdict, Verdict::Drop | Verdict::Reply { .. })
                || logging::plugin_enabled(meta.id, LogLevel::Trace);
            if is_interesting {
                let lvl = if matches!(verdict, Verdict::Drop | Verdict::Reply { .. }) {
                    LogLevel::Debug
                } else {
                    LogLevel::Trace
                };
                logging::emit_plugin(
                    meta.id,
                    lvl,
                    "pv-core/chain",
                    format!(
                        "rest_request method={} route={route} verdict={}",
                        method.as_str(),
                        verdict_name(&verdict)
                    ),
                );
            }
            match verdict {
                Verdict::Pass => {}
                Verdict::Changed => changed = true,
                Verdict::Drop => {
                    if logging::enabled(LogCategory::Rest, LogLevel::Debug) {
                        logging::emit(
                            LogCategory::Rest,
                            LogLevel::Debug,
                            "pv-core/chain",
                            format!(
                                "rest_request outcome=Drop by={} method={} route={route}",
                                meta.id,
                                method.as_str()
                            ),
                        );
                    }
                    return ChainOutcome::Drop;
                }
                Verdict::Reply { status, body } => {
                    if logging::enabled(LogCategory::Rest, LogLevel::Debug) {
                        logging::emit(
                            LogCategory::Rest,
                            LogLevel::Debug,
                            "pv-core/chain",
                            format!(
                                "rest_request outcome=Reply status={status} by={} method={} route={route}",
                                meta.id,
                                method.as_str()
                            ),
                        );
                    }
                    return ChainOutcome::Reply { status, body };
                }
            }
        }
        let outcome = if changed {
            ChainOutcome::Changed
        } else {
            ChainOutcome::Pass
        };
        if logging::enabled(LogCategory::Rest, LogLevel::Debug) {
            logging::emit(
                LogCategory::Rest,
                LogLevel::Debug,
                "pv-core/chain",
                format!(
                    "rest_request done method={} route={route} outcome={} by={}",
                    method.as_str(),
                    outcome_tag(&outcome),
                    decided_by.unwrap_or("-")
                ),
            );
        }
        outcome
    }

    pub fn run_rest_response(
        &self,
        state: &mut HostState,
        method: HttpMethod,
        route: &str,
        status: u16,
        body: &mut Option<Value>,
    ) -> ChainOutcome {
        let mut changed = false;
        let kind = EventKind::RestResponse {
            method,
            route,
            status,
        };
        let event_label = format!(
            "rest_response method={} route={route} status={status}",
            method.as_str()
        );
        if logging::enabled(LogCategory::Rest, LogLevel::Debug) {
            logging::emit(
                LogCategory::Rest,
                LogLevel::Debug,
                "pv-core/chain",
                format!(
                    "chain {event_label} body_len={}",
                    body.as_ref().map(|b| b.to_string().len()).unwrap_or(0)
                ),
            );
        }
        let candidates = self.enabled_plugins(state, &kind, &event_label);
        for (_, p) in candidates {
            let meta = p.meta();
            let mut host = ScopedHost {
                plugin_id: meta.id,
                defaults: meta.settings,
                state,
            };
            let ev = Event::RestResponse {
                method,
                route,
                status,
                body,
            };
            let verdict = p.on_event(&mut host, ev);
            if logging::plugin_enabled(meta.id, LogLevel::Trace) {
                logging::emit_plugin(
                    meta.id,
                    LogLevel::Trace,
                    "pv-core/chain",
                    format!(
                        "rest_response method={} route={route} status={status} verdict={}",
                        method.as_str(),
                        verdict_name(&verdict)
                    ),
                );
            }
            match verdict {
                Verdict::Pass => {}
                Verdict::Changed => changed = true,
                Verdict::Drop => {
                    if logging::enabled(LogCategory::Rest, LogLevel::Debug) {
                        logging::emit(
                            LogCategory::Rest,
                            LogLevel::Debug,
                            "pv-core/chain",
                            format!(
                                "rest_response outcome=Drop by={} method={} route={route}",
                                meta.id,
                                method.as_str()
                            ),
                        );
                    }
                    return ChainOutcome::Drop;
                }
                Verdict::Reply { .. } => {}
            }
        }
        let outcome = if changed {
            ChainOutcome::Changed
        } else {
            ChainOutcome::Pass
        };
        if logging::enabled(LogCategory::Rest, LogLevel::Debug) {
            logging::emit(
                LogCategory::Rest,
                LogLevel::Debug,
                "pv-core/chain",
                format!("rest_response done {event_label} outcome={}", outcome_tag(&outcome)),
            );
        }
        outcome
    }

    pub fn run_dispatch(
        &self,
        state: &mut HostState,
        event_name: &str,
        d: &mut Value,
    ) -> ChainOutcome {
        let mut changed = false;
        let kind = EventKind::GatewayDispatch { event_name };
        let event_label = format!("gateway_dispatch event={event_name}");
        if logging::enabled(LogCategory::Plugin, LogLevel::Trace) {
            logging::emit(
                LogCategory::Plugin,
                LogLevel::Trace,
                "pv-core/chain",
                format!(
                    "chain {event_label} payload_bytes={}",
                    d.to_string().len()
                ),
            );
        }
        let candidates = self.enabled_plugins(state, &kind, &event_label);
        for (_, p) in candidates {
            let meta = p.meta();
            let mut host = ScopedHost {
                plugin_id: meta.id,
                defaults: meta.settings,
                state,
            };
            let ev = Event::GatewayDispatch { event_name, d };
            let verdict = p.on_event(&mut host, ev);
            let interesting = matches!(verdict, Verdict::Changed | Verdict::Drop)
                || logging::plugin_enabled(meta.id, LogLevel::Debug);
            if interesting {
                let lvl = if matches!(verdict, Verdict::Changed | Verdict::Drop) {
                    LogLevel::Debug
                } else {
                    LogLevel::Trace
                };
                logging::emit_plugin(
                    meta.id,
                    lvl,
                    "pv-core/chain",
                    format!(
                        "gateway_dispatch event={event_name} verdict={}",
                        verdict_name(&verdict)
                    ),
                );
            }
            match verdict {
                Verdict::Pass => {}
                Verdict::Changed => changed = true,
                Verdict::Drop => {
                    if logging::enabled(LogCategory::Gateway, LogLevel::Debug) {
                        logging::emit(
                            LogCategory::Gateway,
                            LogLevel::Debug,
                            "pv-core/chain",
                            format!("gateway_dispatch event={event_name} outcome=Drop by={}", meta.id),
                        );
                    }
                    return ChainOutcome::Drop;
                }
                Verdict::Reply { .. } => {}
            }
        }
        let outcome = if changed {
            ChainOutcome::Changed
        } else {
            ChainOutcome::Pass
        };
        if logging::enabled(LogCategory::Plugin, LogLevel::Trace) {
            logging::emit(
                LogCategory::Plugin,
                LogLevel::Trace,
                "pv-core/chain",
                format!("chain {event_label} outcome={}", outcome_tag(&outcome)),
            );
        }
        outcome
    }

    pub fn run_send(&self, state: &mut HostState, op: u8, frame: &mut Value) -> ChainOutcome {
        let mut changed = false;
        let kind = EventKind::GatewaySend { op };
        let event_label = format!("gateway_send op={op}");
        let candidates = self.enabled_plugins(state, &kind, &event_label);
        for (_, p) in candidates {
            let meta = p.meta();
            let mut host = ScopedHost {
                plugin_id: meta.id,
                defaults: meta.settings,
                state,
            };
            let ev = Event::GatewaySend { op, frame };
            let verdict = p.on_event(&mut host, ev);
            let interesting = matches!(verdict, Verdict::Changed | Verdict::Drop)
                || logging::plugin_enabled(meta.id, LogLevel::Trace);
            if interesting {
                let lvl = if matches!(verdict, Verdict::Changed | Verdict::Drop) {
                    LogLevel::Debug
                } else {
                    LogLevel::Trace
                };
                logging::emit_plugin(
                    meta.id,
                    lvl,
                    "pv-core/chain",
                    format!("gateway_send op={op} verdict={}", verdict_name(&verdict)),
                );
            }
            match verdict {
                Verdict::Pass => {}
                Verdict::Changed => changed = true,
                Verdict::Drop => {
                    if logging::enabled(LogCategory::Gateway, LogLevel::Debug) {
                        logging::emit(
                            LogCategory::Gateway,
                            LogLevel::Debug,
                            "pv-core/chain",
                            format!("gateway_send op={op} outcome=Drop by={}", meta.id),
                        );
                    }
                    return ChainOutcome::Drop;
                }
                Verdict::Reply { .. } => {}
            }
        }
        let outcome = if changed {
            ChainOutcome::Changed
        } else {
            ChainOutcome::Pass
        };
        if logging::enabled(LogCategory::Gateway, LogLevel::Trace) {
            logging::emit(
                LogCategory::Gateway,
                LogLevel::Trace,
                "pv-core/chain",
                format!("gateway_send op={op} outcome={}", outcome_tag(&outcome)),
            );
        }
        outcome
    }

    pub fn dispatch_context_menu_action(
        &self,
        state: &mut HostState,
        plugin_id: &str,
        action_id: &str,
        target: &crate::ui::ContextMenuTarget,
    ) -> bool {
        let Some(plugin) = self.plugins.iter().find(|p| p.meta().id == plugin_id) else {
            if logging::enabled(LogCategory::ContextMenu, LogLevel::Warn) {
                logging::emit(
                    LogCategory::ContextMenu,
                    LogLevel::Warn,
                    "pv-core/chain",
                    format!(
                        "context_menu_action plugin_not_found plugin={plugin_id} action={action_id}"
                    ),
                );
            }
            return false;
        };
        let meta = plugin.meta();
        if !state.config.is_enabled(meta.id, meta.required) {
            if logging::enabled(LogCategory::ContextMenu, LogLevel::Debug) {
                logging::emit(
                    LogCategory::ContextMenu,
                    LogLevel::Debug,
                    "pv-core/chain",
                    format!(
                        "context_menu_action skipped plugin={} disabled action={action_id}",
                        meta.id
                    ),
                );
            }
            return false;
        }
        if logging::enabled(LogCategory::ContextMenu, LogLevel::Debug) {
            logging::emit(
                LogCategory::ContextMenu,
                LogLevel::Debug,
                "pv-core/chain",
                format!(
                    "context_menu_action start plugin={} action={action_id} target_kind={:?} target_id={:?}",
                    meta.id, target.kind, target.id
                ),
            );
        }
        let mut host = ScopedHost {
            plugin_id: meta.id,
            defaults: meta.settings,
            state,
        };
        let handled = plugin.on_context_menu_action(&mut host, action_id, target);
        if logging::enabled(LogCategory::ContextMenu, LogLevel::Debug) {
            logging::emit(
                LogCategory::ContextMenu,
                LogLevel::Debug,
                "pv-core/chain",
                format!(
                    "context_menu_action done plugin={} action={action_id} handled={handled}",
                    meta.id
                ),
            );
        }
        handled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Verdict;
    use crate::plugin::{PluginAction, PluginMeta};
    use std::sync::Arc;

    struct DemoPlugin {
        meta: PluginMeta,
        observed: Arc<Mutex<Vec<String>>>,
    }

    use std::sync::Mutex;

    static SETTINGS: &[crate::plugin::SettingDef] = &[];

    impl Plugin for DemoPlugin {
        fn meta(&self) -> &PluginMeta {
            &self.meta
        }
        fn wants(&self, _kind: &EventKind<'_>) -> bool {
            true
        }
        fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
            match event {
                Event::GatewayDispatch { event_name, .. } => {
                    host.log("debug", &format!("observed {event_name}"));
                    self.observed
                        .lock()
                        .unwrap()
                        .push(format!("dispatch:{event_name}"));
                    Verdict::Changed
                }
                _ => Verdict::Pass,
            }
        }
    }

    #[test]
    fn host_log_is_capped_and_mirrored() {
        let mut state = HostState::new(Config::default());
        for i in 0..(MAX_HOST_LOGS + 5) {
            state.push_log(format!("line-{i}"));
        }
        assert_eq!(state.logs.len(), MAX_HOST_LOGS);
        assert_eq!(state.logs[0], "line-5");
    }

    #[test]
    fn dispatch_logs_plugin_changes() {
        logging::apply_config(&crate::LoggingConfig::default());
        let observed = Arc::new(Mutex::new(Vec::new()));
        let chain = Chain::new(vec![Box::new(DemoPlugin {
            meta: PluginMeta {
                id: "demoPlugin",
                name: "Demo",
                description: "demo",
                vencord_source: "test",
                required: true,
                settings: SETTINGS,
            },
            observed: observed.clone(),
        })]);
        let mut state = HostState::new(Config::default());
        let mut payload = serde_json::json!({"id": "1"});
        let outcome = chain.run_dispatch(&mut state, "MESSAGE_CREATE", &mut payload);
        assert!(matches!(outcome, ChainOutcome::Changed));
        assert_eq!(observed.lock().unwrap().as_slice(), ["dispatch:MESSAGE_CREATE"]);
        assert!(state.logs.iter().any(|l| l.contains("observed MESSAGE_CREATE")));
    }

    #[test]
    fn plugin_action_and_menu_missing_paths() {
        let mut state = HostState::new(Config::default());
        let chain = Chain::new(Vec::new());
        let target = crate::ui::ContextMenuTarget {
            kind: crate::ui::ContextMenuKind::Message,
            id: Some(7),
            secondary_id: None,
        };
        assert!(!chain.dispatch_context_menu_action(&mut state, "missing", "act", &target));
        let _ = PluginAction {
            id: "a",
            label: "A",
            danger: false,
        };
    }
}
