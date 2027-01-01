//! In-window GPUI toast notifications + native Windows desktop toast dispatch.
//!
//! Follows upstream Vencord's `useNative` semantics:
//! - `"always"`      -> native Windows Action Center toast notification
//! - `"not-focused"` -> in-app GPUI toast when Discord is focused; native OS toast when unfocused
//! - `"never"`       -> always in-app GPUI toast inside the Discord window
//!
//! In-app toasts are rendered inside `overlay_host.rs` (`Deferred` layer inside
//! Discord's GPUI `Root`), so they never detach from the Discord window or cover
//! other applications. Animations are driven exclusively by the main UI thread's
//! `WM_TIMER` pump (`gpui::request_anim_frame`) to avoid GPUI `RefCell` races.

use super::gpui::{request_anim_frame, AnySlot, Builders, SharedString};
use super::keys::KEY_NOTIF_TOAST_DISMISS_BASE;
use super::style::{
    Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_SPACE_BETWEEN, WEIGHT_SEMIBOLD,
};
use pv_core::{NotificationEntry, NotificationKind, NotificationsConfig};
use std::cell::Cell;
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

const MAX_ACTIVE_TOASTS: usize = 5;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const DISCORD_AUMID_FALLBACK: &str = "com.squirrel.Discord.Discord";

const ENTER_MS: f32 = 240.0;
const EXIT_MS: f32 = 180.0;
const SLIDE_PX: f32 = 40.0;

use super::widgets::tokens::{current_palette, ThemePalette};

const ACCENT_WARNING: Hsla = Hsla { h: 0.11, s: 0.86, l: 0.57, a: 1.0 };

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcessId() -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> *mut c_void;
    fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
}

fn is_discord_foreground() -> bool {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        let mut fg_pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut fg_pid);
        fg_pid == GetCurrentProcessId()
    }
}

#[derive(Clone)]
struct ActiveToast {
    title: String,
    body: String,
    source: String,
    kind: NotificationKind,
    position: String,
    created_at: Instant,
    duration_ms: u64,
    dismissing_at: Option<Instant>,
}

static TOASTS: OnceLock<Mutex<Vec<ActiveToast>>> = OnceLock::new();

fn toasts() -> &'static Mutex<Vec<ActiveToast>> {
    TOASTS.get_or_init(|| Mutex::new(Vec::new()))
}

thread_local! {
    static SUPPRESS_LISTENER: Cell<bool> = const { Cell::new(false) };
}

pub fn install_listener() {
    pv_core::set_notification_listener(on_core_notification);
}

pub fn with_listener_suppressed<R>(f: impl FnOnce() -> R) -> R {
    let prev = SUPPRESS_LISTENER.with(|c| c.replace(true));
    let out = f();
    SUPPRESS_LISTENER.with(|c| c.set(prev));
    out
}

fn on_core_notification(entry: &NotificationEntry, cfg: &NotificationsConfig) {
    if SUPPRESS_LISTENER.with(|c| c.get()) {
        return;
    }
    dispatch_notification(entry, cfg);
}

pub fn dispatch_notification(entry: &NotificationEntry, cfg: &NotificationsConfig) {
    let use_desktop = match cfg.style.as_str() {
        "always" => true,
        "never" => false,
        _ => !is_discord_foreground(),
    };
    if use_desktop {
        let desktop_entry = entry.clone();
        let _ = std::thread::Builder::new()
            .name("pv-win-toast".into())
            .spawn(move || {
                let _ = send_windows_toast(&desktop_entry);
            });
    } else {
        show_in_app_toast(entry, cfg);
    }
}

/// Sends a Windows Action Center toast attributed to Discord's registered AUMID
/// so Windows displays Discord's name and icon instead of PowerShell.
fn send_windows_toast(entry: &NotificationEntry) -> bool {
    let script = format!(
        "$ErrorActionPreference = 'Stop'; \
         [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null; \
         [Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null; \
         $t = [System.Security.SecurityElement]::Escape($env:PV_TOAST_TITLE); \
         $b = [System.Security.SecurityElement]::Escape($env:PV_TOAST_BODY); \
         $s = [System.Security.SecurityElement]::Escape($env:PV_TOAST_SRC); \
         $h = if ($s) {{ \"$t - $s\" }} else {{ $t }}; \
         $xml = New-Object Windows.Data.Xml.Dom.XmlDocument; \
         $xml.LoadXml(\"<toast><visual><binding template='ToastGeneric'><text>$h</text><text>$b</text></binding></visual></toast>\"); \
         $appId = (Get-StartApps | Where-Object {{ $_.Name -eq 'Discord' }} | Select-Object -First 1 -ExpandProperty AppID); \
         if (-not $appId) {{ $appId = '{DISCORD_AUMID_FALLBACK}'; }} \
         [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($appId).Show([Windows.UI.Notifications.ToastNotification]::new($xml))"
    );
    Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .env("PV_TOAST_TITLE", &entry.title)
        .env("PV_TOAST_BODY", &entry.body)
        .env("PV_TOAST_SRC", &entry.source)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn show_in_app_toast(entry: &NotificationEntry, cfg: &NotificationsConfig) {
    let now = Instant::now();
    if let Ok(mut list) = toasts().lock() {
        list.insert(
            0,
            ActiveToast {
                title: entry.title.clone(),
                body: entry.body.clone(),
                source: entry.source.clone(),
                kind: entry.kind,
                position: cfg.position.clone(),
                created_at: now,
                duration_ms: cfg.timeout_ms,
                dismissing_at: None,
            },
        );
        if list.len() > MAX_ACTIVE_TOASTS {
            list.truncate(MAX_ACTIVE_TOASTS);
        }
    }
    // Safe: schedules redraw via the main UI thread WM_TIMER pump.
    request_anim_frame();
}

/// Shows a transient in-app PV toast notification immediately inside the
/// Discord window (used for theme mutual-exclusion notices and quick feedback).
pub fn show_info_toast(title: &str, body: &str) {
    let cfg = crate::host_state()
        .lock()
        .map(|h| h.config.notifications.clone())
        .unwrap_or_default();
    let entry = NotificationEntry {
        id: 0,
        timestamp: String::new(),
        title: title.to_string(),
        body: body.to_string(),
        source: "PhoenixVencord".to_string(),
        kind: NotificationKind::Info,
    };
    show_in_app_toast(&entry, &cfg);
}

pub fn has_active_toasts() -> bool {
    toasts().lock().map(|l| !l.is_empty()).unwrap_or(false)
}

pub fn handle_click(key: u64) -> bool {
    if !(KEY_NOTIF_TOAST_DISMISS_BASE..KEY_NOTIF_TOAST_DISMISS_BASE + MAX_ACTIVE_TOASTS as u64)
        .contains(&key)
    {
        return false;
    }
    let idx = (key - KEY_NOTIF_TOAST_DISMISS_BASE) as usize;
    if let Ok(mut list) = toasts().lock() {
        if let Some(t) = list.get_mut(idx) {
            if t.dismissing_at.is_none() {
                t.dismissing_at = Some(Instant::now());
            }
        }
    }
    request_anim_frame();
    true
}

use crate::win32::ease_out_cubic;

fn ease_in_cubic(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * x
}

fn toast_anim_params(toast: &ActiveToast, now: Instant) -> (f32, f32, Option<f32>) {
    let age_ms = now.duration_since(toast.created_at).as_secs_f32() * 1000.0;
    let (opacity, offset_x) = if let Some(dismissed_at) = toast.dismissing_at {
        let exit_ms = now.duration_since(dismissed_at).as_secs_f32() * 1000.0;
        let e = ease_in_cubic(exit_ms / EXIT_MS);
        ((1.0 - e).clamp(0.0, 1.0), SLIDE_PX * e)
    } else if age_ms < ENTER_MS {
        let e = ease_out_cubic(age_ms / ENTER_MS);
        (e.clamp(0.0, 1.0), SLIDE_PX * (1.0 - e))
    } else {
        (1.0, 0.0)
    };
    let progress = if toast.duration_ms > 0 {
        Some((1.0 - age_ms / toast.duration_ms as f32).clamp(0.0, 1.0))
    } else {
        None
    };
    (opacity, offset_x, progress)
}

fn kind_visual(kind: NotificationKind, p: ThemePalette) -> (&'static str, Hsla, Hsla) {
    match kind {
        NotificationKind::Success => (
            "icons/CheckmarkSmallBold.svg",
            p.bg_success,
            p.bg_success.with_alpha(0.18),
        ),
        NotificationKind::Warning => ("icons/Warning.svg", ACCENT_WARNING, ACCENT_WARNING.with_alpha(0.18)),
        NotificationKind::Error => ("icons/Warning.svg", p.bg_danger, p.bg_danger.with_alpha(0.18)),
        NotificationKind::Info => ("icons/CircleInformation.svg", p.bg_accent, p.bg_accent.with_alpha(0.18)),
    }
}

unsafe fn owned_text(
    b: &Builders,
    text: String,
    size: f32,
    color: Hsla,
    weight: Option<f32>,
) -> AnySlot {
    let ss = SharedString::from_owned(text);
    let txt = b.text(ss);
    let mut st = Style::default();
    st.text_size = Some(size);
    st.text_color = Some(color);
    st.font_weight = weight;
    b.div_box(None, Some(&st), None, vec![txt])
}

pub unsafe fn build_toast_layer(b: &Builders) -> Option<AnySlot> {
    let now = Instant::now();
    let snapshot: Vec<ActiveToast> = {
        let mut list = toasts().lock().ok()?;
        for t in list.iter_mut() {
            if t.dismissing_at.is_none() && t.duration_ms > 0 {
                let elapsed = now.duration_since(t.created_at).as_secs_f32() * 1000.0;
                if elapsed >= t.duration_ms as f32 {
                    t.dismissing_at = Some(now);
                }
            }
        }
        list.retain(|t| match t.dismissing_at {
            Some(d) => now.duration_since(d).as_secs_f32() * 1000.0 < EXIT_MS,
            None => true,
        });
        list.clone()
    };
    if snapshot.is_empty() {
        return None;
    }

    // Keep the main UI thread WM_TIMER pump running while any toast is animating or counting down.
    let needs_tick = snapshot.iter().any(|t| {
        let age_ms = now.duration_since(t.created_at).as_secs_f32() * 1000.0;
        t.dismissing_at.is_some() || age_ms < ENTER_MS + 20.0 || t.duration_ms > 0
    });
    if needs_tick {
        request_anim_frame();
    }

    let p = current_palette();
    let top_right = snapshot[0].position == "top-right";
    let mut cards: Vec<AnySlot> = Vec::with_capacity(snapshot.len());
    for (idx, toast) in snapshot.iter().enumerate() {
        let (opacity, offset_x, progress) = toast_anim_params(toast, now);
        let height_scale = if let Some(dismissed_at) = toast.dismissing_at {
            let exit_ms = now.duration_since(dismissed_at).as_secs_f32() * 1000.0;
            let e = ease_in_cubic(exit_ms / EXIT_MS);
            (1.0 - e).clamp(0.0, 1.0)
        } else if now.duration_since(toast.created_at).as_secs_f32() * 1000.0 < ENTER_MS {
            let age_ms = now.duration_since(toast.created_at).as_secs_f32() * 1000.0;
            ease_out_cubic(age_ms / ENTER_MS).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let (icon_path, accent, accent_bg) = kind_visual(toast.kind, p);
        let dismiss_key = KEY_NOTIF_TOAST_DISMISS_BASE + idx as u64;

        let mut bar_st = Style::default();
        bar_st.width = Some(Length::Px(3.0));
        bar_st.height = Some(Length::Fraction(1.0));
        bar_st.radius = Some(2.0);
        bar_st.background = Some(accent);
        let accent_bar = b.div_box(None, Some(&bar_st), None, Vec::new());

        let mut badge_st = Style::row();
        badge_st.width = Some(Length::Px(28.0));
        badge_st.height = Some(Length::Px(28.0));
        badge_st.align = Some(ALIGN_CENTER);
        badge_st.justify = Some(JUSTIFY_CENTER);
        badge_st.radius = Some(14.0);
        badge_st.background = Some(accent_bg);
        badge_st.shrink = Some(0.0);
        let badge_children = b.icon(icon_path, 15.0, accent).into_iter().collect();
        let icon_badge = b.div_box(Some(false), Some(&badge_st), None, badge_children);

        let title_elem = owned_text(
            b,
            toast.title.clone(),
            13.0,
            p.text_primary,
            Some(WEIGHT_SEMIBOLD),
        );
        let src_elem = owned_text(b, toast.source.clone(), 11.0, p.text_muted, None);
        let mut hdr_st = Style::row();
        hdr_st.align = Some(ALIGN_CENTER);
        hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        hdr_st.gap = Some(8.0);
        hdr_st.width = Some(Length::Fraction(1.0));
        let header = b.div_box(Some(false), Some(&hdr_st), None, vec![title_elem, src_elem]);

        let body_elem = owned_text(b, toast.body.clone(), 12.5, p.text_primary, None);
        let mut col_st = Style::column();
        col_st.grow = Some(1.0);
        col_st.shrink = Some(1.0);
        col_st.min_width = Some(Length::Px(0.0));
        col_st.gap = Some(3.0);
        let content = b.div_box(Some(false), Some(&col_st), None, vec![header, body_elem]);

        let mut close_st = Style::row();
        close_st.width = Some(Length::Px(20.0));
        close_st.height = Some(Length::Px(20.0));
        close_st.align = Some(ALIGN_CENTER);
        close_st.justify = Some(JUSTIFY_CENTER);
        close_st.radius = Some(4.0);
        close_st.shrink = Some(0.0);
        close_st.pointer = true;
        let close_children = b.icon("icons/XSmall.svg", 14.0, p.text_muted).into_iter().collect();
        let close_btn = b.div_box(
            Some(false),
            Some(&close_st),
            Some((dismiss_key, "toast_close")),
            close_children,
        );

        let mut row_st = Style::row();
        row_st.width = Some(Length::Fraction(1.0));
        row_st.align = Some(ALIGN_CENTER);
        row_st.gap = Some(10.0);
        row_st.padding = Some([12.0, 12.0, if progress.is_some() { 10.0 } else { 12.0 }, 10.0]);
        let body_row = b.div_box(
            Some(false),
            Some(&row_st),
            None,
            vec![accent_bar, icon_badge, content, close_btn],
        );

        let mut card_children = vec![body_row];
        if let Some(frac) = progress {
            let mut fill_st = Style::default();
            fill_st.width = Some(Length::Fraction(frac));
            fill_st.height = Some(Length::Px(2.5));
            fill_st.background = Some(accent);
            let fill = b.div_box(None, Some(&fill_st), None, Vec::new());

            let mut track_st = Style::row();
            track_st.width = Some(Length::Fraction(1.0));
            track_st.height = Some(Length::Px(2.5));
            track_st.background = Some(p.border_subtle.with_alpha(0.65));
            let track = b.div_box(None, Some(&track_st), None, vec![fill]);
            card_children.push(track);
        }

        let mut card_st = Style::column();
        card_st.width = Some(Length::Px(340.0));
        card_st.max_height = Some(Length::Px(120.0 * height_scale));
        card_st.radius = Some(10.0);
        card_st.background = Some(p.bg_modal.with_alpha(0.98));
        card_st.border = Some((1.0, p.border_subtle));
        card_st.clip = true;
        card_st.opacity = Some(opacity);
        if offset_x > 0.05 {
            card_st.margin = Some([0.0, -offset_x, 0.0, offset_x]);
        }
        card_st.pointer = true;
        let card = b.div_box_occlude(
            Some(false),
            Some(&card_st),
            Some((dismiss_key, "toast_card")),
            card_children,
        );
        // Smoothly collapse vertical slot height & gap during exit/enter so
        // adjacent toasts glide instead of snapping downward abruptly.
        let mut slot_st = Style::column();
        slot_st.width = Some(Length::Px(340.0));
        slot_st.padding = Some([0.0, 0.0, 8.0 * height_scale, 0.0]);
        slot_st.clip = true;
        cards.push(b.div_box(Some(false), Some(&slot_st), None, vec![card]));
    }

    let mut stack_st = Style::column();
    stack_st.inset = if top_right {
        Some([Some(44.0), Some(20.0), None, None])
    } else {
        Some([None, Some(20.0), Some(20.0), None])
    };
    Some(b.div_box(Some(false), Some(&stack_st), None, cards))
}
