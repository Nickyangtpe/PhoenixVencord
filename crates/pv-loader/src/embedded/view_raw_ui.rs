//! Standalone GPUI raw-data inspector overlay for `viewRaw`.
//!
//! Replaces the generic `ModalDef` plain-text dialog with a dedicated
//! developer-friendly JSON viewer featuring line numbers, syntax coloring,
//! live sort/privacy/compact toggles, and one-click ID / JSON copy.

use super::gpui::{notify_redraw, AnySlot, Builders, SharedString};
use super::keys::{
    KEY_MODAL_ABSORB, KEY_VIEW_RAW_BACKDROP, KEY_VIEW_RAW_CLOSE, KEY_VIEW_RAW_COPY_ID,
    KEY_VIEW_RAW_COPY_JSON, KEY_VIEW_RAW_TOGGLE_MODE, KEY_VIEW_RAW_TOGGLE_SENSITIVE,
    KEY_VIEW_RAW_TOGGLE_SORT,
};
use super::style::{Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_SPACE_BETWEEN};
use super::widgets::tokens::{bg_accent, bg_card, bg_card_alt, bg_input, bg_pill, bg_scrim, bg_success, border_subtle, is_light_theme, text_muted, text_primary, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use pv_core::{copy_to_clipboard, pv_log, ContextMenuTarget, LogCategory, LogLevel};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

fn json_key_color() -> Hsla {
    if is_light_theme() { Hsla::rgb(0x0550ae, 1.0) } else { Hsla { h: 0.58, s: 0.90, l: 0.74, a: 1.0 } }
}
fn json_str_color() -> Hsla {
    if is_light_theme() { Hsla::rgb(0x116329, 1.0) } else { Hsla { h: 0.37, s: 0.65, l: 0.68, a: 1.0 } }
}
fn json_num_color() -> Hsla {
    if is_light_theme() { Hsla::rgb(0x953800, 1.0) } else { Hsla { h: 0.08, s: 0.92, l: 0.67, a: 1.0 } }
}
fn json_bool_color() -> Hsla {
    if is_light_theme() { Hsla::rgb(0x6639ba, 1.0) } else { Hsla { h: 0.76, s: 0.85, l: 0.78, a: 1.0 } }
}

const MAX_RENDERED_LINES: usize = 220;

#[derive(Clone)]
struct ViewerState {
    target: ContextMenuTarget,
    sort_keys: bool,
    strip_sensitive: bool,
    compact: bool,
    copied_until_ms: u64,
}

static VIEWER_STATE: Mutex<Option<ViewerState>> = Mutex::new(None);

fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

pub fn is_open() -> bool {
    VIEWER_STATE.lock().map(|g| g.is_some()).unwrap_or(false)
}

pub fn open(target: &ContextMenuTarget) {
    let (sort_keys, strip_sensitive) = crate::host_state()
        .lock()
        .map(|hs| {
            let p = hs.config.plugins.get("viewRaw");
            let sort = p
                .and_then(|c| c.settings.get("sortKeys"))
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let strip = p
                .and_then(|c| c.settings.get("stripSensitiveData"))
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            (sort, strip)
        })
        .unwrap_or((true, true));

    if let Ok(mut g) = VIEWER_STATE.lock() {
        *g = Some(ViewerState {
            target: target.clone(),
            sort_keys,
            strip_sensitive,
            compact: false,
            copied_until_ms: 0,
        });
    }
    pv_log!(
        LogCategory::Modal,
        LogLevel::Info,
        "pv-loader/view_raw_ui",
        "opened standalone raw viewer kind={:?} id={:?}",
        target.kind,
        target.id
    );
    notify_redraw();
}

pub fn close() {
    if let Ok(mut g) = VIEWER_STATE.lock() {
        *g = None;
    }
    notify_redraw();
}

fn format_json(state: &ViewerState) -> (String, usize) {
    let data = pv_plugins::view_raw::resolve_raw_data(
        &state.target,
        state.sort_keys,
        state.strip_sensitive,
    );
    let text = if state.compact {
        serde_json::to_string(&data).unwrap_or_default()
    } else {
        serde_json::to_string_pretty(&data).unwrap_or_default()
    };
    let total_lines = text.lines().count().max(1);
    (text, total_lines)
}

pub fn handle_click(key: u64) -> bool {
    match key {
        KEY_VIEW_RAW_BACKDROP | KEY_VIEW_RAW_CLOSE => {
            if is_open() {
                close();
                return true;
            }
            false
        }
        KEY_VIEW_RAW_TOGGLE_SORT => {
            if let Ok(mut g) = VIEWER_STATE.lock() {
                if let Some(st) = g.as_mut() {
                    st.sort_keys = !st.sort_keys;
                    notify_redraw();
                    return true;
                }
            }
            false
        }
        KEY_VIEW_RAW_TOGGLE_SENSITIVE => {
            if let Ok(mut g) = VIEWER_STATE.lock() {
                if let Some(st) = g.as_mut() {
                    st.strip_sensitive = !st.strip_sensitive;
                    notify_redraw();
                    return true;
                }
            }
            false
        }
        KEY_VIEW_RAW_TOGGLE_MODE => {
            if let Ok(mut g) = VIEWER_STATE.lock() {
                if let Some(st) = g.as_mut() {
                    st.compact = !st.compact;
                    notify_redraw();
                    return true;
                }
            }
            false
        }
        KEY_VIEW_RAW_COPY_ID => {
            let id_opt = VIEWER_STATE
                .lock()
                .ok()
                .and_then(|g| g.as_ref().and_then(|st| st.target.id));
            if let Some(id) = id_opt.filter(|&v| v != 0) {
                copy_to_clipboard(&id.to_string());
                if let Ok(mut g) = VIEWER_STATE.lock() {
                    if let Some(st) = g.as_mut() {
                        st.copied_until_ms = now_ms() + 1800;
                    }
                }
                notify_redraw();
                return true;
            }
            false
        }
        KEY_VIEW_RAW_COPY_JSON => {
            let snapshot = VIEWER_STATE.lock().ok().and_then(|g| g.clone());
            if let Some(st) = snapshot {
                let (json_text, _) = format_json(&st);
                copy_to_clipboard(&json_text);
                if let Ok(mut g) = VIEWER_STATE.lock() {
                    if let Some(cur) = g.as_mut() {
                        cur.copied_until_ms = now_ms() + 1800;
                    }
                }
                notify_redraw();
                return true;
            }
            false
        }
        _ => false,
    }
}

unsafe fn owned_text(
    b: &Builders,
    text: String,
    size: f32,
    color: Hsla,
    weight: Option<f32>,
) -> AnySlot {
    let txt = b.text(SharedString::from_owned(text));
    let mut st = Style::default();
    st.text_size = Some(size);
    st.text_color = Some(color);
    st.font_weight = weight;
    b.div_box(None, Some(&st), None, vec![txt])
}

unsafe fn static_text(
    b: &Builders,
    text: &'static str,
    size: f32,
    color: Hsla,
    weight: Option<f32>,
) -> AnySlot {
    let txt = b.text(SharedString::of(text));
    let mut st = Style::default();
    st.text_size = Some(size);
    st.text_color = Some(color);
    st.font_weight = weight;
    b.div_box(None, Some(&st), None, vec![txt])
}

unsafe fn toggle_chip(
    b: &Builders,
    label: &'static str,
    active: bool,
    key: u64,
    elem_id: &'static str,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.gap = Some(5.0);
    st.padding = Some([5.0, 10.0, 5.0, 10.0]);
    st.radius = Some(6.0);
    st.background = Some(if active {
        bg_accent().with_alpha(0.22)
    } else {
        bg_pill()
    });
    st.border = Some((
        1.0,
        if active { bg_accent() } else { border_subtle() },
    ));
    st.pointer = true;
    let mut children = Vec::with_capacity(2);
    if active {
        if let Some(ic) = b.icon("icons/CheckmarkSmallBold.svg", 12.0, text_primary()) {
            children.push(ic);
        }
    }
    children.push(static_text(
        b,
        label,
        12.0,
        if active { text_primary() } else { text_muted() },
        Some(WEIGHT_MEDIUM),
    ));
    b.div_box(Some(false), Some(&st), Some((key, elem_id)), children)
}

unsafe fn action_chip(
    b: &Builders,
    icon_path: &'static str,
    label: &'static str,
    bg: Hsla,
    border: Option<Hsla>,
    key: u64,
    elem_id: &'static str,
) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.gap = Some(5.0);
    st.padding = Some([5.0, 12.0, 5.0, 12.0]);
    st.radius = Some(6.0);
    st.background = Some(bg);
    if let Some(bc) = border {
        st.border = Some((1.0, bc));
    }
    st.pointer = true;
    let mut children = Vec::with_capacity(2);
    if let Some(ic) = b.icon(icon_path, 13.0, text_primary()) {
        children.push(ic);
    }
    children.push(static_text(b, label, 12.0, text_primary(), Some(WEIGHT_SEMIBOLD)));
    b.div_box(Some(false), Some(&st), Some((key, elem_id)), children)
}

fn value_color(trimmed_val: &str) -> Hsla {
    let v = trimmed_val.trim_end_matches(',').trim();
    if v.starts_with('"') {
        json_str_color()
    } else if v == "true" || v == "false" || v == "null" {
        json_bool_color()
    } else if v.starts_with('{') || v.starts_with('}') || v.starts_with('[') || v.starts_with(']') {
        text_muted()
    } else {
        json_num_color()
    }
}

unsafe fn render_json_line(b: &Builders, line_no: usize, line: &str) -> AnySlot {
    let mut row_st = Style::row();
    row_st.width = Some(Length::Fraction(1.0));
    row_st.gap = Some(10.0);
    row_st.padding = Some([1.0, 4.0, 1.0, 4.0]);

    let mut num_st = Style::row();
    num_st.width = Some(Length::Px(34.0));
    num_st.min_width = Some(Length::Px(34.0));
    num_st.shrink = Some(0.0);
    let num_lbl = owned_text(b, format!("{line_no:>3}"), 12.0, text_muted(), None);
    let num_col = b.div_box(Some(false), Some(&num_st), None, vec![num_lbl]);

    let mut code_st = Style::row();
    code_st.wrap = true;
    code_st.grow = Some(1.0);
    code_st.shrink = Some(1.0);
    code_st.min_width = Some(Length::Px(0.0));

    let content = if let Some(colon_pos) = line.find("\": ") {
        let key_end = colon_pos + 1;
        let key_part = line[..key_end].to_string();
        let sep_part = ": ";
        let val_part = line[colon_pos + 3..].to_string();
        let val_col = value_color(&val_part);
        let key_el = owned_text(b, key_part, 12.5, json_key_color(), Some(WEIGHT_MEDIUM));
        let sep_el = static_text(b, sep_part, 12.5, text_muted(), None);
        let val_el = owned_text(b, val_part, 12.5, val_col, None);
        b.div_box(Some(false), Some(&code_st), None, vec![key_el, sep_el, val_el])
    } else {
        let col = value_color(line.trim());
        let txt = owned_text(b, line.to_string(), 12.5, col, None);
        b.div_box(Some(false), Some(&code_st), None, vec![txt])
    };

    b.div_box(Some(false), Some(&row_st), None, vec![num_col, content])
}

pub unsafe fn build_layer(b: &Builders) -> Option<AnySlot> {
    let state = VIEWER_STATE.lock().ok().and_then(|g| g.clone())?;
    let type_name = pv_plugins::view_raw::localized_type_name(&state.target.kind);
    let title_str = pv_plugins::i18n::tr_raw_title(type_name);
    let id_val = state.target.id.unwrap_or(0);
    let copied = state.copied_until_ms > now_ms();
    let (json_text, total_lines) = format_json(&state);

    // 1. Header
    let mut title_left_st = Style::row();
    title_left_st.align = Some(ALIGN_CENTER);
    title_left_st.gap = Some(10.0);
    let mut title_left_items = Vec::new();
    if let Some(ic) = b.icon("icons/Paper.svg", 18.0, bg_accent()) {
        title_left_items.push(ic);
    }
    title_left_items.push(owned_text(b, title_str, 17.0, text_primary(), Some(WEIGHT_BOLD)));
    if id_val != 0 {
        let mut id_pill_st = Style::row();
        id_pill_st.align = Some(ALIGN_CENTER);
        id_pill_st.padding = Some([3.0, 8.0, 3.0, 8.0]);
        id_pill_st.radius = Some(6.0);
        id_pill_st.background = Some(bg_input());
        id_pill_st.border = Some((1.0, border_subtle()));
        title_left_items.push(b.div_box(
            Some(false),
            Some(&id_pill_st),
            None,
            vec![owned_text(b, format!("ID {id_val}"), 11.5, text_muted(), Some(WEIGHT_MEDIUM))],
        ));
    }
    let title_left = b.div_box(Some(false), Some(&title_left_st), None, title_left_items);

    let mut close_st = Style::row();
    close_st.align = Some(ALIGN_CENTER);
    close_st.justify = Some(JUSTIFY_CENTER);
    close_st.width = Some(Length::Px(30.0));
    close_st.height = Some(Length::Px(30.0));
    close_st.radius = Some(15.0);
    close_st.background = Some(bg_pill());
    close_st.border = Some((1.0, border_subtle()));
    close_st.pointer = true;
    let close_children = b.icon("icons/XSmallBold.svg", 15.0, text_primary()).into_iter().collect();
    let close_btn = b.div_box(
        Some(false),
        Some(&close_st),
        Some((KEY_VIEW_RAW_CLOSE, "pv_view_raw_close")),
        close_children,
    );

    let mut hdr_st = Style::row();
    hdr_st.align = Some(ALIGN_CENTER);
    hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    hdr_st.width = Some(Length::Fraction(1.0));
    hdr_st.padding = Some([16.0, 20.0, 14.0, 20.0]);
    hdr_st.background = Some(bg_card_alt());
    let header = b.div_box(Some(false), Some(&hdr_st), None, vec![title_left, close_btn]);

    // 2. Toolbar
    let mut left_tools_st = Style::row();
    left_tools_st.align = Some(ALIGN_CENTER);
    left_tools_st.gap = Some(8.0);
    left_tools_st.wrap = true;
    let left_tools = b.div_box(
        Some(false),
        Some(&left_tools_st),
        None,
        vec![
            toggle_chip(
                b,
                super::i18n::tr_view_raw_sort_keys(),
                state.sort_keys,
                KEY_VIEW_RAW_TOGGLE_SORT,
                "pv_view_raw_sort",
            ),
            toggle_chip(
                b,
                super::i18n::tr_view_raw_strip_sensitive(),
                state.strip_sensitive,
                KEY_VIEW_RAW_TOGGLE_SENSITIVE,
                "pv_view_raw_strip",
            ),
            toggle_chip(
                b,
                super::i18n::tr_view_raw_compact(),
                state.compact,
                KEY_VIEW_RAW_TOGGLE_MODE,
                "pv_view_raw_compact",
            ),
        ],
    );

    let mut right_tools_st = Style::row();
    right_tools_st.align = Some(ALIGN_CENTER);
    right_tools_st.gap = Some(8.0);
    right_tools_st.shrink = Some(0.0);
    let mut right_btns = Vec::new();
    if id_val != 0 {
        right_btns.push(action_chip(
            b,
            "icons/Copy.svg",
            super::i18n::tr_view_raw_copy_id(),
            bg_pill(),
            Some(border_subtle()),
            KEY_VIEW_RAW_COPY_ID,
            "pv_view_raw_copy_id",
        ));
    }
    right_btns.push(action_chip(
        b,
        if copied { "icons/ClipboardCheck.svg" } else { "icons/Copy.svg" },
        if copied {
            super::i18n::tr_view_raw_copied()
        } else {
            super::i18n::tr_view_raw_copy_json()
        },
        if copied { bg_success() } else { bg_accent() },
        None,
        KEY_VIEW_RAW_COPY_JSON,
        "pv_view_raw_copy_json",
    ));
    let right_tools = b.div_box(Some(false), Some(&right_tools_st), None, right_btns);

    let mut toolbar_st = Style::row();
    toolbar_st.align = Some(ALIGN_CENTER);
    toolbar_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    toolbar_st.gap = Some(12.0);
    toolbar_st.width = Some(Length::Fraction(1.0));
    toolbar_st.padding = Some([10.0, 20.0, 10.0, 20.0]);
    let toolbar = b.div_box(Some(false), Some(&toolbar_st), None, vec![left_tools, right_tools]);

    // 3. Code body
    let mut code_lines = Vec::new();
    for (idx, line) in json_text.lines().take(MAX_RENDERED_LINES).enumerate() {
        code_lines.push(render_json_line(b, idx + 1, line));
    }
    if total_lines > MAX_RENDERED_LINES {
        code_lines.push(static_text(
            b,
            super::i18n::tr_view_raw_truncated(),
            12.0,
            text_muted(),
            Some(WEIGHT_MEDIUM),
        ));
    }
    let mut code_inner_st = Style::column();
    code_inner_st.width = Some(Length::Fraction(1.0));
    code_inner_st.gap = Some(2.0);
    let code_inner = b.div_box(Some(false), Some(&code_inner_st), None, code_lines);

    let mut scroll_st = Style::column();
    scroll_st.width = Some(Length::Fraction(1.0));
    scroll_st.min_height = Some(Length::Px(140.0));
    scroll_st.max_height = Some(Length::Px(420.0));
    scroll_st.shrink = Some(1.0);
    scroll_st.scroll_y = true;
    scroll_st.clip = true;
    scroll_st.padding = Some([12.0, 14.0, 12.0, 10.0]);
    scroll_st.radius = Some(8.0);
    scroll_st.background = Some(bg_input());
    scroll_st.border = Some((1.0, border_subtle()));
    let code_scroll = b.div_scroll_box("pv_view_raw_code_scroll", &scroll_st, vec![code_inner]);

    let mut body_wrap_st = Style::column();
    body_wrap_st.width = Some(Length::Fraction(1.0));
    body_wrap_st.padding = Some([14.0, 20.0, 18.0, 20.0]);
    let body_wrap = b.div_box(Some(false), Some(&body_wrap_st), None, vec![code_scroll]);

    // 4. Card
    let mut card_st = Style::column();
    card_st.background = Some(bg_card());
    card_st.border = Some((1.0, border_subtle()));
    card_st.radius = Some(12.0);
    card_st.width = Some(Length::Px(740.0));
    card_st.max_height = Some(Length::Px(640.0));
    card_st.clip = true;
    let mut div_st = Style::default();
    div_st.width = Some(Length::Fraction(1.0));
    div_st.height = Some(Length::Px(1.0));
    div_st.background = Some(border_subtle());
    let div1 = b.div_box(None, Some(&div_st), None, Vec::new());
    let div2 = b.div_box(None, Some(&div_st), None, Vec::new());
    let card = b.div_box_occlude(
        Some(true),
        Some(&card_st),
        Some((KEY_MODAL_ABSORB, "pv_view_raw_card")),
        vec![header, div1, toolbar, div2, body_wrap],
    );

    // 5. Fullscreen scrim backdrop
    let mut backdrop_st = Style::default();
    backdrop_st.inset = Some([Some(0.0); 4]);
    backdrop_st.width = Some(Length::Fraction(1.0));
    backdrop_st.height = Some(Length::Fraction(1.0));
    backdrop_st.background = Some(bg_scrim());
    backdrop_st.pointer = true;
    let backdrop = b.div_box_occlude(
        None,
        Some(&backdrop_st),
        Some((KEY_VIEW_RAW_BACKDROP, "pv_view_raw_backdrop")),
        Vec::new(),
    );

    let mut overlay_st = Style::column();
    overlay_st.inset = Some([Some(0.0); 4]);
    overlay_st.width = Some(Length::Fraction(1.0));
    overlay_st.height = Some(Length::Fraction(1.0));
    overlay_st.align = Some(ALIGN_CENTER);
    overlay_st.justify = Some(JUSTIFY_CENTER);
    Some(b.div_box_occlude(
        Some(true),
        Some(&overlay_st),
        Some((KEY_MODAL_ABSORB, "pv_view_raw_overlay")),
        vec![backdrop, card],
    ))
}
