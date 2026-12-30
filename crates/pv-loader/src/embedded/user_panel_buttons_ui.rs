//! Native GPUI bottom-left account-panel toggle button for `gameActivityToggle`.
//!
//! Upstream Vencord reference:
//! - `../Vencord/src/plugins/gameActivityToggle/index.tsx` (GPL-3.0-or-later)
//!
//! On Discord Phoenix `2.0.102170`, `sub_152B5FB9E` constructs `account-rowbuttons`
//! by pushing Mute (`sub_152B63216(0, ...)`), Deafen (`sub_152B63216(1, ...)`),
//! and Settings Cog (`sub_152B6647D`, RVA `0x12b6_647d`, returning `Arc<DivInner>`).
//! When `gameActivityToggle` is enabled, this hook wraps the returned Settings Cog
//! `Arc<DivInner>` alongside a `GameController.svg` toggle button inside a horizontal
//! `Arc<DivInner>` row.

use super::composer_buttons_ui::notify_app_entities;
use super::gpui::{self, notify_redraw, AnySlot, Builders};
use super::keys::KEY_USER_PANEL_GAME_ACTIVITY_TOGGLE;
use super::memory::is_writable;
use super::style::{self, Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER};
use super::widgets::tokens::{bg_danger, text_muted};
use crate::{build, detour};
use pv_core::{pv_log, LogCategory, LogLevel};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

static INSTALLED: AtomicBool = AtomicBool::new(false);
static TRAMP: AtomicU64 = AtomicU64::new(0);
static BASE_ADDR: AtomicUsize = AtomicUsize::new(0);
static HITS: AtomicU64 = AtomicU64::new(0);

type UserPanelCogFn = unsafe extern "C" fn(usize, usize, usize, u8) -> usize;
type ArcDivNewFn = unsafe extern "C" fn() -> usize;
type ArcDivStyleMutFn = unsafe extern "C" fn(*mut usize) -> *mut u8;
type ArcDivPushDivFn = unsafe extern "C" fn(usize, usize) -> usize;
type DivMutFn = unsafe extern "C" fn(usize) -> usize;
type VecPushAnyFn = unsafe extern "C" fn(usize, *const AnySlot) -> usize;

const CHILDREN_VEC_OFFSET: usize = 0xb0;

fn get_bool_setting(cfg: &pv_core::Config, id: &str, key: &str, default: bool) -> bool {
    cfg.plugins
        .get(id)
        .and_then(|p| p.settings.get(key))
        .and_then(|v| v.as_bool())
        .unwrap_or(default)
}

fn read_game_activity_state() -> (bool, bool) {
    let Ok(hs) = crate::host_state().try_lock() else {
        return (false, false);
    };
    let enabled = hs.config.is_enabled("gameActivityToggle", false);
    let hide_activity = if enabled {
        get_bool_setting(&hs.config, "gameActivityToggle", "hideActivity", true)
    } else {
        false
    };
    (enabled, hide_activity)
}

/// Handles a click on the account-panel `gameActivityToggle` button.
pub fn handle_game_activity_toggle_click() -> bool {
    let mut next_val = true;
    if let Ok(mut hs) = crate::host_state().lock() {
        let cur = get_bool_setting(&hs.config, "gameActivityToggle", "hideActivity", true);
        next_val = !cur;
        hs.config.set_setting(
            "gameActivityToggle",
            "hideActivity",
            pv_core::SettingValue::Bool(next_val),
        );
    }
    pv_log!(
        LogCategory::Ui,
        LogLevel::Info,
        "pv-loader/user_panel_buttons_ui",
        "toggled gameActivityToggle.hideActivity -> {next_val}"
    );
    notify_redraw();
    if let Some((_ev, _win, app)) = gpui::current_click_ctx() {
        unsafe { notify_app_entities(app) };
    }
    next_val
}

unsafe fn build_game_activity_button(b: &Builders, hide_activity: bool) -> AnySlot {
    let (bg, border, icon_color) = if hide_activity {
        let danger = bg_danger();
        (
            danger.with_alpha(0.20),
            Some((1.0, danger.with_alpha(0.55))),
            danger,
        )
    } else {
        (Hsla::rgba(0x0000_0000), None, text_muted())
    };

    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.justify = Some(JUSTIFY_CENTER);
    st.width = Some(Length::Px(32.0));
    st.height = Some(Length::Px(32.0));
    st.radius = Some(8.0);
    st.background = Some(bg);
    st.border = border;
    st.pointer = true;

    let icon_children = b
        .icon("icons/GameController.svg", 18.0, icon_color)
        .into_iter()
        .collect();
    b.div_box(
        Some(false),
        Some(&st),
        Some((
            KEY_USER_PANEL_GAME_ACTIVITY_TOGGLE,
            "pv-user-panel-game-activity",
        )),
        icon_children,
    )
}

unsafe extern "C" fn user_panel_cog_detour(
    a1: usize,
    a2: usize,
    a3: usize,
    a4: u8,
) -> usize {
    let tramp = TRAMP.load(Ordering::Acquire);
    if tramp == 0 {
        return 0;
    }
    let orig: UserPanelCogFn = std::mem::transmute(tramp);
    let orig_cog_div = orig(a1, a2, a3, a4);
    if orig_cog_div < 0x10000 {
        return orig_cog_div;
    }

    let (enabled, hide_activity) = read_game_activity_state();
    if !enabled {
        return orig_cog_div;
    }

    let base = BASE_ADDR.load(Ordering::Acquire);
    let prof = build::current();
    if base == 0
        || prof.rva_arc_div_new == 0
        || prof.rva_arc_div_style_mut == 0
        || prof.rva_arc_div_push_div == 0
        || prof.rva_div_mut == 0
        || prof.rva_vec_push_any == 0
    {
        return orig_cog_div;
    }

    let arc_div_new: ArcDivNewFn = std::mem::transmute(base + prof.rva_arc_div_new);
    let style_mut_fn: ArcDivStyleMutFn = std::mem::transmute(base + prof.rva_arc_div_style_mut);
    let push_div: ArcDivPushDivFn = std::mem::transmute(base + prof.rva_arc_div_push_div);
    let div_mut: DivMutFn = std::mem::transmute(base + prof.rva_div_mut);
    let vec_push_any: VecPushAnyFn = std::mem::transmute(base + prof.rva_vec_push_any);

    let mut row_div = arc_div_new();
    if row_div < 0x10000 {
        return orig_cog_div;
    }
    let mut row_st = Style::row();
    row_st.align = Some(ALIGN_CENTER);
    row_st.gap = Some(2.0);
    let style_ptr = style_mut_fn((&raw mut row_div) as *mut usize);
    if style_ptr as usize >= 0x10000 && is_writable(style_ptr as usize, style::SIZE) {
        let _ = style::write(style_ptr, &row_st);
    }

    let b = Builders::from_base(base);
    let btn = build_game_activity_button(&b, hide_activity);
    let div_inner = div_mut((&raw mut row_div) as usize);
    if div_inner < 0x10000 || !is_writable(div_inner + CHILDREN_VEC_OFFSET, 0x28) {
        return orig_cog_div;
    }
    vec_push_any(div_inner, &btn as *const AnySlot);
    row_div = push_div(row_div, orig_cog_div);

    let n = HITS.fetch_add(1, Ordering::Relaxed) + 1;
    if n <= 3 {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/user_panel_buttons_ui",
            "injected account-panel gameActivityToggle (#{n}) hide_activity={hide_activity}"
        );
    }

    row_div
}

pub fn install(base: usize) -> Result<(), String> {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    let prof = build::current();
    if prof.user_panel_cog.rva == 0 {
        INSTALLED.store(false, Ordering::Release);
        return Err("user_panel_cog hook not mapped for this build".into());
    }
    BASE_ADDR.store(base, Ordering::Release);
    let target = detour::HookTarget {
        name: prof.user_panel_cog.name,
        rva: prof.user_panel_cog.rva,
        expected_prologue: prof.user_panel_cog.expected_prologue,
        fallback_sig: prof.user_panel_cog.fallback_sig,
    };
    match detour::install_wrapper_detour(
        base,
        &target,
        user_panel_cog_detour as *const () as usize,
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
    fn game_activity_setting_defaults_and_toggles() {
        let mut cfg = pv_core::Config::default();
        assert!(get_bool_setting(&cfg, "gameActivityToggle", "hideActivity", true));

        cfg.set_setting(
            "gameActivityToggle",
            "hideActivity",
            pv_core::SettingValue::Bool(false),
        );
        assert!(!get_bool_setting(&cfg, "gameActivityToggle", "hideActivity", true));
    }
}
