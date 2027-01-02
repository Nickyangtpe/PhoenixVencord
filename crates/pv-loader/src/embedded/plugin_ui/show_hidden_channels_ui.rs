//! Native permission hook for `showHiddenChannels` on Discord Phoenix.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/showHiddenChannels/index.tsx` (GPL-3.0-or-later).
//!
//! Upstream Vencord does NOT strip `VIEW_CHANNEL` from Gateway `permission_overwrites` —
//! it leaves raw channel overwrites intact and overrides the client-side `VIEW_CHANNEL`
//! permission check (`PermissionStore.can`).
//!
//! On Discord Phoenix `2.0.102170`, `libdiscord`'s member list ID computation
//! (`sub_14BE9EA00` -> `sub_14BF0F190` -> `sub_153159F28` MurmurHash3-32 over sorted
//! `"allow:{id}"` / `"deny:{id}"` entries with `VIEW_CHANNEL`) reads the raw
//! `permission_overwrites` slice directly. Stripping `VIEW_CHANNEL` at the Gateway layer
//! changes the computed `list_id` (often to `"everyone"`), causing `sub_14C145C90` to drop
//! incoming `GUILD_MEMBER_LIST_UPDATE` frames (`a member list update names a list no
//! subscribed channel computes`) and leaving the right-side member list empty.
//!
//! Hooking `sub_14BE9F2F0` (`RVA 0x0be9_f2f0`) — which computes channel permission bits
//! from `(guild_role_info, base_perms, overwrites_ptr, overwrites_len) -> u64` — sets
//! `VIEW_CHANNEL` (`1 << 10`) only on the returned permission mask while leaving the raw
//! `permission_overwrites` slice untouched for `sub_14BE9EA00`.

use crate::{build, detour};
use pv_core::config::Config;
use pv_core::{pv_log, LogCategory, LogLevel};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const VIEW_CHANNEL_BIT: u64 = 1 << 10;
const ADMIN_SENTINEL: u64 = 0x003F_7FFF_FFFF_FFFF;

static INSTALLED: AtomicBool = AtomicBool::new(false);
static ENABLED: AtomicBool = AtomicBool::new(false);
static TRAMP: AtomicU64 = AtomicU64::new(0);
static HITS: AtomicU64 = AtomicU64::new(0);
static GRANTED_COUNT: AtomicU64 = AtomicU64::new(0);

type ChannelPermsFn = unsafe extern "C" fn(usize, u64, usize, usize) -> u64;

/// Returns whether the native `sub_14BE9F2F0` hook is installed for this build.
pub fn is_native_ui_installed() -> bool {
    INSTALLED.load(Ordering::Acquire)
}

/// Mirrors `showHiddenChannels` enablement and `showInReady` into an atomic flag
/// so the hot permission-computation detour never locks `host_state`.
pub fn sync_config_from_host(cfg: &Config) {
    let on = cfg.is_enabled("showHiddenChannels", false)
        && cfg
            .plugins
            .get("showHiddenChannels")
            .and_then(|p| p.settings.get("showInReady"))
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
    let prev = ENABLED.swap(on, Ordering::AcqRel);
    if prev != on {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/show_hidden_channels_ui",
            "synced enabled={on} installed={}",
            is_native_ui_installed()
        );
    }
}

fn apply_show_hidden_bit(enabled: bool, perms: u64) -> u64 {
    if enabled && perms != ADMIN_SENTINEL && (perms & VIEW_CHANNEL_BIT) == 0 {
        perms | VIEW_CHANNEL_BIT
    } else {
        perms
    }
}

unsafe extern "C" fn channel_perms_detour(
    a1: usize,
    a2: u64,
    a3: usize,
    a4: usize,
) -> u64 {
    let orig: ChannelPermsFn = std::mem::transmute(TRAMP.load(Ordering::Acquire));
    let raw = orig(a1, a2, a3, a4);
    let on = ENABLED.load(Ordering::Relaxed);
    let out = apply_show_hidden_bit(on, raw);
    let hit = HITS.fetch_add(1, Ordering::Relaxed) + 1;
    if out != raw {
        let n = GRANTED_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 8 {
            crate::abi_log(format!(
                "[shc] granted VIEW_CHANNEL #{n} (hit=#{hit}) raw={raw:#x} out={out:#x}"
            ));
        }
    }
    out
}

pub fn install(base: usize) -> Result<(), String> {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    let prof = build::current();
    if prof.channel_perms_overwrites.rva == 0 {
        INSTALLED.store(false, Ordering::Release);
        return Err("show_hidden_channels_ui hook not mapped for this build".into());
    }
    let target = detour::HookTarget {
        name: prof.channel_perms_overwrites.name,
        rva: prof.channel_perms_overwrites.rva,
        expected_prologue: prof.channel_perms_overwrites.expected_prologue,
        fallback_sig: prof.channel_perms_overwrites.fallback_sig,
    };
    match detour::install_wrapper_detour(
        base,
        &target,
        channel_perms_detour as *const () as usize,
    ) {
        Ok((_page, tramp)) => {
            TRAMP.store(tramp as u64, Ordering::Release);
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
    fn grants_view_channel_only_when_enabled_and_missing() {
        assert_eq!(apply_show_hidden_bit(false, 0), 0);
        assert_eq!(apply_show_hidden_bit(true, 0), VIEW_CHANNEL_BIT);
        assert_eq!(apply_show_hidden_bit(true, 0x10), 0x10 | VIEW_CHANNEL_BIT);
        assert_eq!(
            apply_show_hidden_bit(true, VIEW_CHANNEL_BIT | 0x20),
            VIEW_CHANNEL_BIT | 0x20
        );
        assert_eq!(apply_show_hidden_bit(true, ADMIN_SENTINEL), ADMIN_SENTINEL);
    }
}
