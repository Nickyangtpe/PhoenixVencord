//! Native GPUI hook prototype for `forceOwnerCrown` on Discord Phoenix.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/forceOwnerCrown/index.ts` (GPL-3.0-or-later).
//!
//! On Discord Phoenix `2.0.102170`, both member-row renderers (`sub_14DDF1360` at
//! RVA `0x0ddf_1360` and `sub_14DDF6EA1` at RVA `0x0ddf_6ea1`) accept the exact
//! 5-argument signature `(sret, props, a3, a4, a5) -> sret` and read:
//! - `props + 0x00`: `u64` Option discriminant (`1` = `Some(guild_id)`)
//! - `props + 0x08`: `u64` `guild_id` snowflake
//! - `props + 0x240`: inline SSO display name / username string
//! - `props + 0x270` / `0x278`: `u64` member `user_id` snowflake
//! - `props + 0x29E` (`670`): `u8` bool `is_owner`
//!
//! All offsets above were confirmed from live `[foc]` traces on
//! `local/phoenix-iso-test-102170/Discord.exe` (2026-12-26).

use super::memory::{is_readable, is_writable};
use crate::{build, detour};
use pv_core::{pv_log, LogCategory, LogLevel};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const MEMBER_ROW_GUILD_TAG_OFFSET: usize = 0x00;
const MEMBER_ROW_GUILD_ID_OFFSET: usize = 0x08;
const MEMBER_ROW_USER_ID_OFFSET: usize = 0x270;
const MEMBER_ROW_IS_OWNER_OFFSET: usize = 0x29E;

static INSTALLED: AtomicBool = AtomicBool::new(false);
static TRAMP_A: AtomicU64 = AtomicU64::new(0);
static TRAMP_B: AtomicU64 = AtomicU64::new(0);
static HITS_A: AtomicU64 = AtomicU64::new(0);
static HITS_B: AtomicU64 = AtomicU64::new(0);
static OWNER_HITS: AtomicU64 = AtomicU64::new(0);
static FORCED_COUNT: AtomicU64 = AtomicU64::new(0);

type MemberRowRenderFn = unsafe extern "C" fn(usize, usize, usize, usize, usize) -> usize;

/// Reads `(enabled, optional owner_id)` for `guild_id` without blocking the GPUI render thread.
fn lookup_plugin_owner_id(guild_id: u64) -> (bool, Option<u64>) {
    if guild_id == 0 {
        return (false, None);
    }
    let Ok(hs) = crate::host_state().try_lock() else {
        return (false, None);
    };
    if !hs.config.is_enabled("forceOwnerCrown", false) {
        return (false, None);
    }
    let owner_id = hs
        .kv
        .get("forceOwnerCrown")
        .and_then(|map| map.get(&format!("owner:{guild_id}")))
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<u64>().ok());
    (true, owner_id)
}

fn should_force_owner_crown(enabled: bool, is_owner: u8, owner_id: Option<u64>, user_id: u64) -> bool {
    enabled && is_owner == 0 && user_id != 0 && owner_id == Some(user_id)
}

unsafe fn read_u64_at(base: usize, offset: usize) -> u64 {
    let addr = base.wrapping_add(offset);
    if base < 0x10000 || !is_readable(addr, 8) {
        return 0;
    }
    std::ptr::read_unaligned(addr as *const u64)
}

unsafe fn handle_member_row(
    variant: &'static str,
    tramp: u64,
    hits: &AtomicU64,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
) -> usize {
    let orig: MemberRowRenderFn = std::mem::transmute(tramp);
    if a2 < 0x10000 || !is_readable(a2, MEMBER_ROW_IS_OWNER_OFFSET + 1) {
        return orig(a1, a2, a3, a4, a5);
    }

    let guild_tag = read_u64_at(a2, MEMBER_ROW_GUILD_TAG_OFFSET);
    if guild_tag != 1 {
        return orig(a1, a2, a3, a4, a5);
    }
    let guild_id = read_u64_at(a2, MEMBER_ROW_GUILD_ID_OFFSET);
    let user_id = read_u64_at(a2, MEMBER_ROW_USER_ID_OFFSET);
    let is_owner = std::ptr::read_unaligned((a2 + MEMBER_ROW_IS_OWNER_OFFSET) as *const u8);
    let (enabled, owner_id) = lookup_plugin_owner_id(guild_id);
    let hit = hits.fetch_add(1, Ordering::Relaxed) + 1;

    let trace_normal = hit <= 4 && guild_id != 0;
    let trace_owner = is_owner != 0 && OWNER_HITS.fetch_add(1, Ordering::Relaxed) < 8;
    if trace_normal || trace_owner {
        let msg = format!(
            "[foc] {variant} #{hit} guild={guild_id} user={user_id} is_owner={is_owner} en={enabled} kv_owner={owner_id:?}"
        );
        crate::abi_log(msg.clone());
        pv_log!(
            LogCategory::Hook,
            LogLevel::Debug,
            "pv-loader/force_owner_crown_ui",
            "{msg}"
        );
    }

    if should_force_owner_crown(enabled, is_owner, owner_id, user_id)
        && is_writable(a2 + MEMBER_ROW_IS_OWNER_OFFSET, 1)
    {
        let owner_ptr = (a2 + MEMBER_ROW_IS_OWNER_OFFSET) as *mut u8;
        std::ptr::write_unaligned(owner_ptr, 1);
        let ret = orig(a1, a2, a3, a4, a5);
        std::ptr::write_unaligned(owner_ptr, is_owner);
        let n = FORCED_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 16 {
            crate::abi_log(format!(
                "[foc] FORCED {variant} guild={guild_id} user={user_id} (#{n})"
            ));
            pv_log!(
                LogCategory::Hook,
                LogLevel::Info,
                "pv-loader/force_owner_crown_ui",
                "forced owner crown on {variant} guild={guild_id} user={user_id} (#{n})"
            );
        }
        return ret;
    }

    orig(a1, a2, a3, a4, a5)
}

unsafe extern "C" fn member_row_a_detour(
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
) -> usize {
    let tramp = TRAMP_A.load(Ordering::Acquire);
    handle_member_row("A", tramp, &HITS_A, a1, a2, a3, a4, a5)
}

unsafe extern "C" fn member_row_b_detour(
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
) -> usize {
    let tramp = TRAMP_B.load(Ordering::Acquire);
    handle_member_row("B", tramp, &HITS_B, a1, a2, a3, a4, a5)
}

pub fn install(base: usize) -> Result<(), String> {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    let prof = build::current();
    if prof.member_row_crown_a.rva == 0 && prof.member_row_crown_b.rva == 0 {
        return Err("force_owner_crown_ui hooks not mapped for this build".into());
    }

    let mut ok_count = 0usize;
    let mut errs = Vec::new();

    if prof.member_row_crown_a.rva != 0 {
        let target = detour::HookTarget {
            name: prof.member_row_crown_a.name,
            rva: prof.member_row_crown_a.rva,
            expected_prologue: prof.member_row_crown_a.expected_prologue,
            fallback_sig: prof.member_row_crown_a.fallback_sig,
        };
        match detour::install_wrapper_detour(
            base,
            &target,
            member_row_a_detour as *const () as usize,
        ) {
            Ok((_page, tramp)) => {
                TRAMP_A.store(tramp as u64, Ordering::Release);
                ok_count += 1;
            }
            Err(e) => errs.push(e),
        }
    }

    if prof.member_row_crown_b.rva != 0 {
        let target = detour::HookTarget {
            name: prof.member_row_crown_b.name,
            rva: prof.member_row_crown_b.rva,
            expected_prologue: prof.member_row_crown_b.expected_prologue,
            fallback_sig: prof.member_row_crown_b.fallback_sig,
        };
        match detour::install_wrapper_detour(
            base,
            &target,
            member_row_b_detour as *const () as usize,
        ) {
            Ok((_page, tramp)) => {
                TRAMP_B.store(tramp as u64, Ordering::Release);
                ok_count += 1;
            }
            Err(e) => errs.push(e),
        }
    }

    if ok_count == 0 {
        INSTALLED.store(false, Ordering::Release);
        return Err(errs.join("; "));
    }
    if !errs.is_empty() {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Warn,
            "pv-loader/force_owner_crown_ui",
            "partial install ({ok_count}/2): {}",
            errs.join("; ")
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forces_crown_only_when_enabled_and_owner_matches() {
        assert!(should_force_owner_crown(true, 0, Some(42), 42));
        assert!(!should_force_owner_crown(false, 0, Some(42), 42));
        assert!(!should_force_owner_crown(true, 1, Some(42), 42));
        assert!(!should_force_owner_crown(true, 0, Some(99), 42));
        assert!(!should_force_owner_crown(true, 0, None, 42));
        assert!(!should_force_owner_crown(true, 0, Some(0), 0));
    }
}
