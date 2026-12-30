//! Native GPUI composer bar toggle buttons for `silentTyping` and `silentMessageToggle`.
//!
//! Upstream Vencord references:
//! - `../Vencord/src/plugins/silentTyping/index.tsx` (GPL-3.0-or-later)
//! - `../Vencord/src/plugins/silentMessageToggle/index.tsx` (GPL-3.0-or-later)
//!
//! On Discord Phoenix `2.0.102170`, `sub_146182557` loops over composer button
//! slots and calls `sub_1460FA300` (RVA `0x060f_a300`) for slot 5 (`SEND_MESSAGE`).
//! `sub_1460FA300(sret, a2, a3, a4, a5) -> sret` writes a 32-byte `AnyElement` to
//! `sret` (with `*sret == 0` when the Send button is omitted). This hook wraps
//! any enabled `silentTyping` / `silentMessageToggle` toggle buttons alongside the
//! original slot-5 element inside a horizontal `div_box`.

use super::gpui::{self, notify_redraw, request_anim_frame, AnySlot, AppNotifyFn, Builders};
use super::keys::{
    KEY_COMPOSER_SEND_TIMESTAMPS, KEY_COMPOSER_SILENT_MESSAGE_TOGGLE,
    KEY_COMPOSER_SILENT_TYPING_TOGGLE,
};
use super::memory::is_readable;
use super::style::{Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER};
use super::widgets::controls::icon_only_button;
use super::widgets::tokens::{bg_accent, bg_card_alt, border_subtle, text_muted, text_primary};
use crate::{build, detour};
use pv_core::{pv_log, LogCategory, LogLevel};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[derive(Clone, Copy)]
struct ToggleAnimState {
    initialized: bool,
    target_active: bool,
    start_ms: u64,
    from: f32,
    cur: f32,
}

static SILENT_MSG_ANIM: Mutex<ToggleAnimState> = Mutex::new(ToggleAnimState {
    initialized: false,
    target_active: false,
    start_ms: 0,
    from: 0.0,
    cur: 0.0,
});

fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_hsla(a: Hsla, b: Hsla, t: f32) -> Hsla {
    Hsla {
        h: lerp(a.h, b.h, t),
        s: lerp(a.s, b.s, t),
        l: lerp(a.l, b.l, t),
        a: lerp(a.a, b.a, t),
    }
}

fn silent_msg_anim_step(active: bool) -> (f32, f32) {
    let target = if active { 1.0 } else { 0.0 };
    let Ok(mut st) = SILENT_MSG_ANIM.lock() else {
        return (target, 0.0);
    };
    if !st.initialized {
        st.initialized = true;
        st.target_active = active;
        st.start_ms = 0;
        st.from = target;
        st.cur = target;
        return (target, 0.0);
    }
    let now = now_ms();
    if st.target_active != active {
        st.target_active = active;
        st.start_ms = now;
        st.from = st.cur;
    }
    if st.start_ms == 0 {
        st.cur = target;
        return (target, 0.0);
    }
    let elapsed = now.saturating_sub(st.start_ms) as f32;
    let raw = (elapsed / 220.0).clamp(0.0, 1.0);
    let eased = ease_out_cubic(raw);
    st.cur = lerp(st.from, target, eased);
    let pulse = (raw * std::f32::consts::PI).sin().max(0.0);
    if raw >= 1.0 {
        st.start_ms = 0;
        st.cur = target;
        return (target, 0.0);
    }
    request_anim_frame();
    (st.cur, pulse)
}

static INSTALLED: AtomicBool = AtomicBool::new(false);
static TRAMP: AtomicU64 = AtomicU64::new(0);
static BASE_ADDR: AtomicUsize = AtomicUsize::new(0);
static HITS: AtomicU64 = AtomicU64::new(0);

type ComposerSendSlotFn = unsafe extern "C" fn(usize, usize, usize, usize, usize) -> usize;

fn get_bool_setting(cfg: &pv_core::Config, id: &str, key: &str, default: bool) -> bool {
    cfg.plugins
        .get(id)
        .and_then(|p| p.settings.get(key))
        .and_then(|v| v.as_bool())
        .unwrap_or(default)
}

fn read_toggle_states() -> (bool, bool, bool, bool, bool) {
    let Ok(hs) = crate::host_state().try_lock() else {
        return (false, false, false, false, false);
    };
    let show_typing = hs.config.is_enabled("silentTyping", false);
    let typing_active = if show_typing {
        get_bool_setting(&hs.config, "silentTyping", "isEnabled", true)
    } else {
        false
    };
    let show_silent_msg = hs.config.is_enabled("silentMessageToggle", false);
    let silent_msg_active = if show_silent_msg {
        get_bool_setting(&hs.config, "silentMessageToggle", "enabled", true)
    } else {
        false
    };
    let show_timestamps = hs.config.is_enabled("sendTimestamps", false);
    (
        show_typing,
        typing_active,
        show_silent_msg,
        silent_msg_active,
        show_timestamps,
    )
}

/// Notifies all live GPUI entities in `app`'s `EntityMap` (`app + 0x28`) so the
/// composer bar redraws immediately after toggling a button.
pub(super) unsafe fn notify_app_entities(app: usize) {
    let base = BASE_ADDR.load(Ordering::Acquire);
    if base == 0 || app < 0x10000 {
        return;
    }
    let rva = build::current().rva_app_notify;
    if rva == 0 {
        return;
    }
    let notify_fn: AppNotifyFn = std::mem::transmute(base + rva);
    let entities_addr = app + 0x28;
    if !is_readable(entities_addr + 0x08, 16) {
        return;
    }
    let slots_ptr = std::ptr::read_unaligned((entities_addr + 0x08) as *const usize);
    let slots_len = std::ptr::read_unaligned((entities_addr + 0x10) as *const usize);
    if slots_ptr == 0 || slots_len == 0 || slots_len > 16_384 || !is_readable(slots_ptr, slots_len * 24) {
        return;
    }
    for idx in 0..slots_len {
        let slot_addr = slots_ptr + idx * 24;
        let tag = std::ptr::read_unaligned(slot_addr as *const u8);
        if tag == 0 {
            let gen_val = std::ptr::read_unaligned((slot_addr + 4) as *const u32);
            notify_fn(app, gen_val, idx as u32);
        }
    }
}

/// Handles a click on one of the composer toggle buttons.
pub fn handle_toggle_click(plugin_id: &'static str, setting_key: &'static str) -> bool {
    let mut next_val = true;
    if let Ok(mut hs) = crate::host_state().lock() {
        let cur = get_bool_setting(&hs.config, plugin_id, setting_key, true);
        next_val = !cur;
        hs.config.set_setting(
            plugin_id,
            setting_key,
            pv_core::SettingValue::Bool(next_val),
        );
    }
    pv_log!(
        LogCategory::Ui,
        LogLevel::Info,
        "pv-loader/composer_buttons_ui",
        "toggled {plugin_id}.{setting_key} -> {next_val}"
    );
    notify_redraw();
    if let Some((_ev, _win, app)) = gpui::current_click_ctx() {
        unsafe { notify_app_entities(app) };
    }
    next_val
}

unsafe extern "C" fn composer_send_slot_detour(
    sret: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
) -> usize {
    let tramp = TRAMP.load(Ordering::Acquire);
    if tramp == 0 {
        return sret;
    }
    let orig: ComposerSendSlotFn = std::mem::transmute(tramp);
    let ret = orig(sret, a2, a3, a4, a5);

    let (show_typing, typing_active, show_silent_msg, silent_msg_active, show_timestamps) =
        read_toggle_states();
    if !show_typing && !show_silent_msg && !show_timestamps {
        return ret;
    }

    let base = BASE_ADDR.load(Ordering::Acquire);
    if base == 0 || sret == 0 {
        return ret;
    }

    let b = Builders::from_base(base);
    let mut children: Vec<AnySlot> = Vec::with_capacity(4);

    if show_timestamps {
        let picker_open = super::modal::is_timestamp_modal_open();
        let (bg, icon_color) = if picker_open {
            (bg_accent(), text_primary())
        } else {
            (bg_card_alt(), text_muted())
        };
        children.push(icon_only_button(
            &b,
            "icons/Clock.svg",
            16.0,
            icon_color,
            KEY_COMPOSER_SEND_TIMESTAMPS,
            "pv-composer-send-timestamps",
            bg,
        ));
    }

    if show_typing {
        let (bg, icon_color) = if typing_active {
            (bg_accent(), text_primary())
        } else {
            (bg_card_alt(), text_muted())
        };
        children.push(icon_only_button(
            &b,
            "icons/Keyboard.svg",
            16.0,
            icon_color,
            KEY_COMPOSER_SILENT_TYPING_TOGGLE,
            "pv-composer-silent-typing",
            bg,
        ));
    }

    if show_silent_msg {
        let (prog, pulse) = silent_msg_anim_step(silent_msg_active);
        let bg = lerp_hsla(bg_card_alt(), bg_accent(), prog);
        let icon_color = lerp_hsla(text_muted(), text_primary(), prog);
        let icon_size = 16.0 + 3.0 * pulse;
        let border_col = if pulse > 0.01 {
            bg_accent().with_alpha(0.85 * pulse)
        } else if silent_msg_active {
            bg_accent().with_alpha(0.45)
        } else {
            border_subtle()
        };
        let mut st = Style::row();
        st.align = Some(ALIGN_CENTER);
        st.justify = Some(JUSTIFY_CENTER);
        st.width = Some(Length::Px(32.0));
        st.height = Some(Length::Px(28.0));
        st.radius = Some(6.0);
        st.background = Some(bg);
        st.border = Some((1.0 + 0.5 * pulse, border_col));
        st.pointer = true;
        let btn_children = b
            .icon("icons/BellSlash.svg", icon_size, icon_color)
            .into_iter()
            .collect();
        children.push(b.div_box(
            Some(false),
            Some(&st),
            Some((
                KEY_COMPOSER_SILENT_MESSAGE_TOGGLE,
                "pv-composer-silent-message",
            )),
            btn_children,
        ));
    }

    let orig_slot = std::ptr::read(sret as *const AnySlot);
    if orig_slot.0[0] != 0 {
        children.push(orig_slot);
    }

    let mut row_st = Style::row();
    row_st.align = Some(ALIGN_CENTER);
    row_st.gap = Some(4.0);
    let wrapped = b.div_box(Some(false), Some(&row_st), None, children);
    std::ptr::write(sret as *mut AnySlot, wrapped);

    let n = HITS.fetch_add(1, Ordering::Relaxed) + 1;
    if n <= 3 {
        pv_log!(
            LogCategory::Hook,
            LogLevel::Info,
            "pv-loader/composer_buttons_ui",
            "injected composer toggles (#{n}) typing={show_typing}:{typing_active} silent_msg={show_silent_msg}:{silent_msg_active}"
        );
    }

    ret
}

pub fn install(base: usize) -> Result<(), String> {
    if INSTALLED.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    let prof = build::current();
    if prof.composer_send_slot.rva == 0 {
        INSTALLED.store(false, Ordering::Release);
        return Err("composer_send_slot hook not mapped for this build".into());
    }
    BASE_ADDR.store(base, Ordering::Release);
    let target = detour::HookTarget {
        name: prof.composer_send_slot.name,
        rva: prof.composer_send_slot.rva,
        expected_prologue: prof.composer_send_slot.expected_prologue,
        fallback_sig: prof.composer_send_slot.fallback_sig,
    };
    match detour::install_wrapper_detour(
        base,
        &target,
        composer_send_slot_detour as *const () as usize,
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
    fn get_bool_setting_defaults_and_reads_override() {
        let mut cfg = pv_core::Config::default();
        assert!(get_bool_setting(&cfg, "silentTyping", "isEnabled", true));
        assert!(!get_bool_setting(&cfg, "silentMessageToggle", "enabled", false));

        cfg.set_setting("silentTyping", "isEnabled", pv_core::SettingValue::Bool(false));
        cfg.set_setting("silentMessageToggle", "enabled", pv_core::SettingValue::Bool(true));
        assert!(!get_bool_setting(&cfg, "silentTyping", "isEnabled", true));
        assert!(get_bool_setting(&cfg, "silentMessageToggle", "enabled", false));
    }
}
