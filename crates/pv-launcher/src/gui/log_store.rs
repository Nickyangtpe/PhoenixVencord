//! In-memory session log store powering both the Logs tab and the expandable
//! operation details panel (adapted from `Vencord/Installer/gui/logs.go`, GPL-3.0).

use std::sync::{Mutex, OnceLock};

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub fn label(self) -> &'static str {
        match self {
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        }
    }
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub id: usize,
    pub time: String,
    pub level: LogLevel,
    pub category: &'static str,
    pub message: String,
}

impl LogEntry {
    pub fn format_line(&self) -> String {
        format!(
            "{} {:<5} {:<8} {}",
            self.time,
            self.level.label(),
            self.category,
            self.message
        )
    }
}

struct Store {
    next_id: usize,
    entries: Vec<LogEntry>,
}

fn store() -> &'static Mutex<Store> {
    static STORE: OnceLock<Mutex<Store>> = OnceLock::new();
    STORE.get_or_init(|| {
        Mutex::new(Store {
            next_id: 1,
            entries: Vec::new(),
        })
    })
}

fn local_time_hms() -> String {
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTime);
    }
    let mut st = SystemTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe { GetLocalTime(&mut st) };
    format!("{:02}:{:02}:{:02}", st.hour, st.minute, st.second)
}

pub fn push(level: LogLevel, category: &'static str, message: impl Into<String>) {
    let msg = message.into();
    if let Ok(mut s) = store().lock() {
        let id = s.next_id;
        s.next_id += 1;
        s.entries.push(LogEntry {
            id,
            time: local_time_hms(),
            level,
            category,
            message: msg,
        });
        if s.entries.len() > 2000 {
            let overflow = s.entries.len() - 2000;
            s.entries.drain(0..overflow);
        }
    }
}

pub fn last_id() -> usize {
    store().lock().map(|s| s.next_id.saturating_sub(1)).unwrap_or(0)
}

pub fn snapshot() -> Vec<LogEntry> {
    store().lock().map(|s| s.entries.clone()).unwrap_or_default()
}

pub fn since(id: usize) -> Vec<LogEntry> {
    store()
        .lock()
        .map(|s| s.entries.iter().filter(|e| e.id > id).cloned().collect())
        .unwrap_or_default()
}
