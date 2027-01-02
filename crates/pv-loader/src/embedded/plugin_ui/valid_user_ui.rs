//! Native mention lookup and hover-priority hook for `validUser` on Discord Phoenix.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/validUser/index.tsx` (GPL-3.0-or-later).
//!
//! Hooks `sub_14CB9BA90` (`RVA 0x0cb9_ba90`), the central user-store lookup
//! `(out: *mut i64, store, uid_u64)` that writes `-1` to `*out` on a cache miss.
//! When `autoFix` is enabled, cache misses immediately queue a prioritized
//! `GET /users/{uid}` fetch. When `autoFix` is off (default), missed snowflake
//! IDs are recorded locally and only fetched with priority once the cursor
//! enters an `@未知使用者` / `@unknown-user` mention button (detected via
//! `WM_MOUSEMOVE` + cached AccessKit bounds in `win32_input.rs`).

use crate::{build, detour};
use pv_core::config::Config;
use pv_core::{pv_log, LogCategory, LogLevel};
use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// Minimum plausible Discord snowflake (timestamp > 0, `1 << 22`).
const MIN_SNOWFLAKE: u64 = 1 << 22;
const MAX_SEEN_UIDS: usize = 512;
const MAX_PENDING_UIDS: usize = 64;
const HOVER_DEBOUNCE_MS: u64 = 120;

static INSTALLED: AtomicBool = AtomicBool::new(false);
static ENABLED: AtomicBool = AtomicBool::new(false);
static AUTO_FIX: AtomicBool = AtomicBool::new(false);
static STORE_LOOKUP_TRAMP: AtomicU64 = AtomicU64::new(0);
static STORE_LOOKUP_MISSES: AtomicU64 = AtomicU64::new(0);
static DISPATCHED: AtomicU64 = AtomicU64::new(0);
static LAST_UID: AtomicU64 = AtomicU64::new(0);
static LAST_HOVER_CHECK_MS: AtomicU64 = AtomicU64::new(0);

type StoreUserLookupFn = unsafe extern "C" fn(usize, usize, u64) -> usize;

#[link(name = "user32")]
extern "system" {
    fn GetDpiForWindow(hwnd: *mut std::ffi::c_void) -> u32;
}

#[derive(Default)]
struct BoundedUidQueue {
    set: HashSet<u64>,
    order: VecDeque<u64>,
}

impl BoundedUidQueue {
    fn insert(&mut self, uid: u64, limit: usize) -> bool {
        if self.set.contains(&uid) {
            return false;
        }
        while self.order.len() >= limit {
            if let Some(old) = self.order.pop_front() {
                self.set.remove(&old);
            } else {
                break;
            }
        }
        self.set.insert(uid);
        self.order.push_back(uid);
        true
    }

    fn drain_all(&mut self) -> Vec<u64> {
        self.set.clear();
        self.order.drain(..).collect()
    }
}

fn seen_uids() -> &'static Mutex<BoundedUidQueue> {
    static SEEN: OnceLock<Mutex<BoundedUidQueue>> = OnceLock::new();
    SEEN.get_or_init(|| Mutex::new(BoundedUidQueue::default()))
}

fn pending_unknown_uids() -> &'static Mutex<BoundedUidQueue> {
    static PENDING: OnceLock<Mutex<BoundedUidQueue>> = OnceLock::new();
    PENDING.get_or_init(|| Mutex::new(BoundedUidQueue::default()))
}

fn mark_uid_seen(uid: u64) -> bool {
    if LAST_UID.load(Ordering::Relaxed) == uid {
        return false;
    }
    LAST_UID.store(uid, Ordering::Relaxed);
    seen_uids()
        .lock()
        .map(|mut g| g.insert(uid, MAX_SEEN_UIDS))
        .unwrap_or(false)
}

fn record_pending_unknown_uid(uid: u64) {
    if let Ok(mut g) = pending_unknown_uids().lock() {
        let _ = g.insert(uid, MAX_PENDING_UIDS);
    }
}

fn take_pending_unknown_uids() -> Vec<u64> {
    pending_unknown_uids()
        .lock()
        .map(|mut g| g.drain_all())
        .unwrap_or_default()
}

fn is_unknown_mention_label(name: &str) -> bool {
    let t = name.trim();
    t == "@未知使用者"
        || t == "@unknown-user"
        || t == "@Unknown User"
        || (t.starts_with('@') && (t.contains("未知使用者") || t.contains("unknown-user")))
}

fn hovered_unknown_mention_hit(x: i32, y: i32) -> bool {
    let fx = x as f64;
    let fy = y as f64;
    let hwnd = crate::embedded::ui_accesskit::last_hwnd();
    let dpi_scale = if hwnd != 0 {
        let dpi = unsafe { GetDpiForWindow(hwnd as *mut std::ffi::c_void) };
        if dpi > 96 {
            Some(dpi as f64 / 96.0)
        } else {
            None
        }
    } else {
        None
    };

    crate::embedded::ui_accesskit::cached_nodes()
        .into_iter()
        .any(|n| {
            if !is_unknown_mention_label(&n.name) {
                return false;
            }
            let Some(b) = n.bounds else {
                return false;
            };
            if fx >= b.x0 && fx <= b.x1 && fy >= b.y0 && fy <= b.y1 {
                return true;
            }
            // Compare logical 100%-scale coords when Windows DPI scaling differs
            // between Win32 WM_MOUSEMOVE lParam and AccessKit bounds.
            if let Some(scale) = dpi_scale {
                let lx = fx / scale;
                let ly = fy / scale;
                return lx >= b.x0 && lx <= b.x1 && ly >= b.y0 && ly <= b.y1;
            }
            false
        })
}

/// Returns whether the native `sub_14CB9BA90` hook is installed for this build.
pub fn is_native_ui_installed() -> bool {
    INSTALLED.load(Ordering::Acquire)
}

/// Mirrors `validUser` enablement and `autoFix` into atomic flags so the hot
/// user-lookup detour never locks `host_state`.
pub fn sync_config_from_host(cfg: &Config) {
    let on = cfg.is_enabled("validUser", false);
    let auto_fix = cfg
        .plugins
        .get("validUser")
        .and_then(|p| p.settings.get("autoFix"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let prev_on = ENABLED.swap(on, Ordering::AcqRel);
    let prev_auto = AUTO_FIX.swap(auto_fix, Ordering::AcqRel);
    if prev_on != on || prev_auto != auto_fix {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/valid_user_ui",
            "synced enabled={on} auto_fix={auto_fix} installed={}",
            is_native_ui_installed()
        );
    }
}

/// Called from `win32_input::search_wnd_proc` on `WM_MOUSEMOVE` to prioritize
/// resolving `@未知使用者` / `@unknown-user` mentions under the cursor.
pub fn on_hover_unknown_mention_at(x: i32, y: i32) {
    if !ENABLED.load(Ordering::Relaxed) {
        return;
    }
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let prev = LAST_HOVER_CHECK_MS.load(Ordering::Relaxed);
    if now_ms.saturating_sub(prev) < HOVER_DEBOUNCE_MS {
        return;
    }
    if LAST_HOVER_CHECK_MS
        .compare_exchange(prev, now_ms, Ordering::AcqRel, Ordering::Relaxed)
        .is_err()
    {
        return;
    }
    if !hovered_unknown_mention_hit(x, y) {
        return;
    }
    let pending = take_pending_unknown_uids();
    for uid_u64 in pending {
        let uid = uid_u64.to_string();
        crate::abi_log(format!(
            "[validUser] hover_unknown_mention at ({x},{y}) -> priority fetch uid={uid}"
        ));
        crate::dispatch_valid_user_priority(uid);
    }
}

unsafe extern "C" fn store_user_lookup_detour(out: usize, store: usize, uid_u64: u64) -> usize {
    let orig: StoreUserLookupFn = std::mem::transmute(STORE_LOOKUP_TRAMP.load(Ordering::Acquire));
    let ret = orig(out, store, uid_u64);
    if ENABLED.load(Ordering::Relaxed)
        && uid_u64 >= MIN_SNOWFLAKE
        && (0x10000..0x0000_7FFF_FFFF_FFFF).contains(&out)
    {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if std::ptr::read_unaligned(out as *const i64) == -1 {
                let miss = STORE_LOOKUP_MISSES.fetch_add(1, Ordering::Relaxed) + 1;
                if mark_uid_seen(uid_u64) {
                    let uid = uid_u64.to_string();
                    let auto_fix = AUTO_FIX.load(Ordering::Relaxed);
                    let n = DISPATCHED.fetch_add(1, Ordering::Relaxed) + 1;
                    if n <= 32 {
                        crate::abi_log(format!(
                            "[validUser] store_lookup_miss #{miss} unique=#{n} uid={uid} auto_fix={auto_fix}"
                        ));
                    }
                    if auto_fix {
                        crate::dispatch_valid_user_priority(uid);
                    } else {
                        record_pending_unknown_uid(uid_u64);
                    }
                }
            }
        }));
    }
    ret
}

pub fn install(base: usize) -> Result<(), String> {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    let prof = build::current();
    if prof.valid_user_store_lookup.rva == 0 {
        INSTALLED.store(false, Ordering::Release);
        return Err("valid_user_ui hook not mapped for this build".into());
    }
    let target = detour::HookTarget {
        name: prof.valid_user_store_lookup.name,
        rva: prof.valid_user_store_lookup.rva,
        expected_prologue: prof.valid_user_store_lookup.expected_prologue,
        fallback_sig: prof.valid_user_store_lookup.fallback_sig,
    };
    match detour::install_wrapper_detour(
        base,
        &target,
        store_user_lookup_detour as *const () as usize,
    ) {
        Ok((_page, tramp)) => {
            STORE_LOOKUP_TRAMP.store(tramp as u64, Ordering::Release);
            pv_log!(
                LogCategory::Hook,
                LogLevel::Info,
                "pv-loader/valid_user_ui",
                "installed store_lookup hook rva={:#x}",
                prof.valid_user_store_lookup.rva
            );
            Ok(())
        }
        Err(e) => {
            INSTALLED.store(false, Ordering::Release);
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedups_and_bounds_uid_queue() {
        let mut q = BoundedUidQueue::default();
        assert!(q.insert(100, 2));
        assert!(!q.insert(100, 2));
        assert!(q.insert(200, 2));
        assert!(q.insert(300, 2));
        assert_eq!(q.drain_all(), vec![200, 300]);
        assert!(q.drain_all().is_empty());
    }

    #[test]
    fn recognizes_unknown_mention_labels() {
        assert!(is_unknown_mention_label("@未知使用者"));
        assert!(is_unknown_mention_label(" @unknown-user "));
        assert!(is_unknown_mention_label("@Unknown User"));
        assert!(!is_unknown_mention_label("@Dyno"));
        assert!(!is_unknown_mention_label("未知使用者"));
    }

    #[test]
    fn ignores_non_snowflake_values_and_dedups() {
        assert!(0u64 < MIN_SNOWFLAKE);
        assert!(mark_uid_seen(123456789012345678));
        assert!(!mark_uid_seen(123456789012345678));
    }
}
