//! Plugin execution chain and in-memory host state.

use crate::config::Config;
use crate::event::{Event, EventKind, HttpMethod, Verdict};
use crate::plugin::{Host, Plugin, SettingValue};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub struct HostState {
    pub config: Config,
    pub kv: BTreeMap<String, BTreeMap<String, Value>>,
    pub logs: Vec<String>,
}

impl HostState {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            kv: BTreeMap::new(),
            logs: Vec::new(),
        }
    }

    pub fn run_plugin_action(&mut self, plugin: &dyn Plugin, action_id: &str) {
        let meta = plugin.meta();
        let mut host = ScopedHost {
            plugin_id: meta.id,
            defaults: meta.settings,
            state: self,
        };
        plugin.on_plugin_action(&mut host, action_id);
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
        self.state
            .kv
            .entry(self.plugin_id.to_string())
            .or_default()
            .insert(key, value);
    }

    fn kv_remove(&mut self, key: &str) -> Option<Value> {
        self.state.kv.get_mut(self.plugin_id)?.remove(key)
    }

    fn log(&mut self, level: &str, msg: &str) {
        self.state
            .logs
            .push(format!("[{level}][{}] {msg}", self.plugin_id));
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChainOutcome {
    Pass,
    Changed,
    Drop,
    Reply { status: u16, body: Option<Value> },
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
        self.plugins.iter().any(|p| {
            let meta = p.meta();
            state.config.is_enabled(meta.id, meta.required) && p.wants(kind)
        })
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
        for p in &self.plugins {
            let meta = p.meta();
            if !state.config.is_enabled(meta.id, meta.required) || !p.wants(&kind) {
                continue;
            }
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
            match p.on_event(&mut host, ev) {
                Verdict::Pass => {}
                Verdict::Changed => changed = true,
                Verdict::Drop => return ChainOutcome::Drop,
                Verdict::Reply { status, body } => return ChainOutcome::Reply { status, body },
            }
        }
        if changed {
            ChainOutcome::Changed
        } else {
            ChainOutcome::Pass
        }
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
        for p in &self.plugins {
            let meta = p.meta();
            if !state.config.is_enabled(meta.id, meta.required) || !p.wants(&kind) {
                continue;
            }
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
            match p.on_event(&mut host, ev) {
                Verdict::Pass => {}
                Verdict::Changed => changed = true,
                Verdict::Drop => return ChainOutcome::Drop,
                Verdict::Reply { .. } => {}
            }
        }
        if changed {
            ChainOutcome::Changed
        } else {
            ChainOutcome::Pass
        }
    }

    pub fn run_dispatch(
        &self,
        state: &mut HostState,
        event_name: &str,
        d: &mut Value,
    ) -> ChainOutcome {
        let mut changed = false;
        let kind = EventKind::GatewayDispatch { event_name };
        for p in &self.plugins {
            let meta = p.meta();
            if !state.config.is_enabled(meta.id, meta.required) || !p.wants(&kind) {
                continue;
            }
            let mut host = ScopedHost {
                plugin_id: meta.id,
                defaults: meta.settings,
                state,
            };
            let ev = Event::GatewayDispatch { event_name, d };
            match p.on_event(&mut host, ev) {
                Verdict::Pass => {}
                Verdict::Changed => changed = true,
                Verdict::Drop => return ChainOutcome::Drop,
                Verdict::Reply { .. } => {}
            }
        }
        if changed {
            ChainOutcome::Changed
        } else {
            ChainOutcome::Pass
        }
    }

    pub fn run_send(&self, state: &mut HostState, op: u8, frame: &mut Value) -> ChainOutcome {
        let mut changed = false;
        let kind = EventKind::GatewaySend { op };
        for p in &self.plugins {
            let meta = p.meta();
            if !state.config.is_enabled(meta.id, meta.required) || !p.wants(&kind) {
                continue;
            }
            let mut host = ScopedHost {
                plugin_id: meta.id,
                defaults: meta.settings,
                state,
            };
            let ev = Event::GatewaySend { op, frame };
            match p.on_event(&mut host, ev) {
                Verdict::Pass => {}
                Verdict::Changed => changed = true,
                Verdict::Drop => return ChainOutcome::Drop,
                Verdict::Reply { .. } => {}
            }
        }
        if changed {
            ChainOutcome::Changed
        } else {
            ChainOutcome::Pass
        }
    }

    pub fn dispatch_context_menu_action(
        &self,
        state: &mut HostState,
        plugin_id: &str,
        action_id: &str,
        target: &crate::ui::ContextMenuTarget,
    ) -> bool {
        let Some(plugin) = self.plugins.iter().find(|p| p.meta().id == plugin_id) else {
            return false;
        };
        let meta = plugin.meta();
        if !state.config.is_enabled(meta.id, meta.required) {
            return false;
        }
        let mut host = ScopedHost {
            plugin_id: meta.id,
            defaults: meta.settings,
            state,
        };
        plugin.on_context_menu_action(&mut host, action_id, target)
    }
}
