//! Native GPUI/store hook prototype for `noServerEmojis` on Discord Phoenix.
//!
//! Upstream Vencord reference: `../Vencord/src/plugins/noServerEmojis/index.ts` (GPL-3.0-or-later).
//!
//! On Discord Phoenix `2.0.102170`, `sub_14E89B36D` (RVA `0x0e89_b36d`) evaluates
//! whether a custom guild emoji may be used/shown in the current context:
//! `(ctx, emoji_guild_id, roles_ptr, roles_len, emoji_ptr) -> u8`
//! - `ctx + 0x00`: `u8` `has_channel_guild`
//! - `ctx + 0x08`: `u64` `channel_guild_id`
//! - `ctx + 0x1C`: `u8` `intention` (e.g. `3` in autocomplete `sub_14FBD41CB`)
//! - return `0xFF` = allowed; any other byte (e.g. `0`, `2`, `3`) = disallowed/skipped.

use super::memory::is_readable;
use crate::{build, detour};
use pv_core::{pv_log, LogCategory, LogLevel};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const CTX_HAS_CHANNEL_GUILD_OFFSET: usize = 0x00;
const CTX_CHANNEL_GUILD_ID_OFFSET: usize = 0x08;
const CTX_INTENTION_OFFSET: usize = 0x1C;
const CTX_MIN_READ_LEN: usize = 0x1D;
const EMOJI_DISALLOWED: u8 = 0;

/// On Discord Phoenix `2.0.102170`, `sub_14E89B36D` returns an `EmojiDisabledReason`-like
/// enum byte:
/// - `0xFF`: enabled / fully usable
/// - `0`: disallowed (e.g. `DISALLOW_EXTERNAL` / role restriction)
/// - `1`: disallowed in `sub_1500066F0` (returns `0`) and skipped in `sub_14E899B8D`
/// - `2`: premium-locked / usable-in-picker-only in some callers (`sub_14E899B8D` treats `2|4` as visible!)
/// Returning `0` ensures every known caller (`sub_14E899B8D`, `sub_14ECF58A0`, `sub_14FBD8851`)
/// treats the emoji as disallowed. (`sub_1500066F0` only rejects `1` or `2`.)

static INSTALLED: AtomicBool = AtomicBool::new(false);
static TRAMP: AtomicU64 = AtomicU64::new(0);
static HITS: AtomicU64 = AtomicU64::new(0);
static BLOCKED_COUNT: AtomicU64 = AtomicU64::new(0);

type EmojiFilterFn = unsafe extern "C" fn(usize, u64, usize, usize, usize) -> u8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShownEmojisMode {
    OnlyUnicode,
    CurrentServer,
    All,
}

fn parse_mode(value: &str) -> ShownEmojisMode {
    if value.is_empty() || value.eq_ignore_ascii_case("onlyUnicode") {
        ShownEmojisMode::OnlyUnicode
    } else if value.eq_ignore_ascii_case("currentServer") {
        ShownEmojisMode::CurrentServer
    } else {
        ShownEmojisMode::All
    }
}

/// Reads `(enabled, mode)` for `noServerEmojis` without blocking the UI thread.
fn lookup_plugin_mode() -> Option<ShownEmojisMode> {
    let hs = crate::host_state().try_lock().ok()?;
    if !hs.config.is_enabled("noServerEmojis", false) {
        return None;
    }
    let val = hs
        .config
        .plugins
        .get("noServerEmojis")
        .and_then(|p| p.settings.get("shownEmojis"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    Some(parse_mode(val))
}

fn should_block_emoji(
    mode: ShownEmojisMode,
    has_channel_guild: u8,
    channel_guild_id: u64,
    emoji_guild_id: u64,
) -> bool {
    if emoji_guild_id == 0 {
        return false;
    }
    match mode {
        ShownEmojisMode::OnlyUnicode => true,
        ShownEmojisMode::CurrentServer => {
            has_channel_guild == 0 || emoji_guild_id != channel_guild_id
        }
        ShownEmojisMode::All => false,
    }
}

unsafe extern "C" fn emoji_filter_detour(
    ctx: usize,
    emoji_guild_id: u64,
    roles_ptr: usize,
    roles_len: usize,
    emoji_ptr: usize,
) -> u8 {
    let orig: EmojiFilterFn = std::mem::transmute(TRAMP.load(Ordering::Acquire));
    if ctx < 0x10000 || !is_readable(ctx, CTX_MIN_READ_LEN) {
        return orig(ctx, emoji_guild_id, roles_ptr, roles_len, emoji_ptr);
    }

    let has_guild = std::ptr::read_unaligned((ctx + CTX_HAS_CHANNEL_GUILD_OFFSET) as *const u8);
    let channel_guild_id =
        std::ptr::read_unaligned((ctx + CTX_CHANNEL_GUILD_ID_OFFSET) as *const u64);
    let intention = std::ptr::read_unaligned((ctx + CTX_INTENTION_OFFSET) as *const u8);
    let mode = lookup_plugin_mode();
    let hit = HITS.fetch_add(1, Ordering::Relaxed) + 1;

    if let Some(m) = mode {
        if should_block_emoji(m, has_guild, channel_guild_id, emoji_guild_id) {
            let n = BLOCKED_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
            if n <= 16 {
                let msg = format!(
                    "[nse] BLOCKED #{n} mode={m:?} intention={intention} has_guild={has_guild} ch_guild={channel_guild_id} emoji_guild={emoji_guild_id}"
                );
                crate::abi_log(msg.clone());
                pv_log!(
                    LogCategory::Hook,
                    LogLevel::Info,
                    "pv-loader/no_server_emojis_ui",
                    "{msg}"
                );
            }
            return EMOJI_DISALLOWED;
        }
    }

    let ret = orig(ctx, emoji_guild_id, roles_ptr, roles_len, emoji_ptr);
    if hit <= 8 {
        let msg = format!(
            "[nse] #{hit} mode={mode:?} intention={intention} has_guild={has_guild} ch_guild={channel_guild_id} emoji_guild={emoji_guild_id} ret={ret:#x}"
        );
        crate::abi_log(msg.clone());
        pv_log!(
            LogCategory::Hook,
            LogLevel::Debug,
            "pv-loader/no_server_emojis_ui",
            "{msg}"
        );
    }
    ret
}

pub fn install(base: usize) -> Result<(), String> {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    let prof = build::current();
    if prof.emoji_filter.rva == 0 {
        return Err("no_server_emojis_ui hook not mapped for this build".into());
    }
    let target = detour::HookTarget {
        name: prof.emoji_filter.name,
        rva: prof.emoji_filter.rva,
        expected_prologue: prof.emoji_filter.expected_prologue,
        fallback_sig: prof.emoji_filter.fallback_sig,
    };
    match detour::install_wrapper_detour(
        base,
        &target,
        emoji_filter_detour as *const () as usize,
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
    fn parses_modes_matching_plugin_defaults() {
        assert_eq!(parse_mode(""), ShownEmojisMode::OnlyUnicode);
        assert_eq!(parse_mode("onlyUnicode"), ShownEmojisMode::OnlyUnicode);
        assert_eq!(parse_mode("currentServer"), ShownEmojisMode::CurrentServer);
        assert_eq!(parse_mode("all"), ShownEmojisMode::All);
    }

    #[test]
    fn blocks_according_to_mode() {
        assert!(should_block_emoji(ShownEmojisMode::OnlyUnicode, 1, 10, 10));
        assert!(should_block_emoji(ShownEmojisMode::OnlyUnicode, 0, 0, 10));
        assert!(!should_block_emoji(ShownEmojisMode::OnlyUnicode, 1, 10, 0));
        assert!(!should_block_emoji(ShownEmojisMode::CurrentServer, 1, 10, 10));
        assert!(should_block_emoji(ShownEmojisMode::CurrentServer, 1, 10, 20));
        assert!(should_block_emoji(ShownEmojisMode::CurrentServer, 0, 0, 20));
        assert!(!should_block_emoji(ShownEmojisMode::All, 1, 10, 20));
    }
}
