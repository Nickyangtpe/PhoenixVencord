//! Plugins embedded GPUI settings tab, card grid, and plugin settings modal.

use crate::embedded::gpui::{notify_redraw, AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::style::{Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_SPACE_BETWEEN};
use crate::{host_state, plugin_chain};
use pv_core::SettingValue;
use std::sync::atomic::Ordering;
use std::sync::Mutex;

use super::{
    build_divider, build_styled_button, current_filter, current_focused_plugin_str_idx,
    current_search_query, current_tag_filter, icon_or_text, is_plugin_favorite, label_text,
    label_text_bold, label_text_semibold, plugin_matches_query, styled_text, truncate_card_desc,
    PluginFilter, PluginTagFilter, BG_ACCENT, BG_CARD, BG_CARD_ALT, BG_DANGER, BG_INPUT, BG_MODAL,
    BG_PILL, BG_SCRIM, BG_WARN, BG_WARN_BTN, BORDER_SUBTLE, BORDER_WARN, FILTER_DROPDOWN_OPEN,
    PLUGIN_SEARCH_FOCUSED, RESTART_REQUIRED, SELECTED_PLUGIN, TAG_DROPDOWN_OPEN, TEXT_FAVORITE,
    TEXT_MUTED, TEXT_PRIMARY,
};

fn now_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

#[derive(Clone, Copy)]
struct ModalAnimState {
    last_sel: Option<usize>,
    start_ms: u64,
    progress: f32,
}

static MODAL_ANIM: Mutex<ModalAnimState> = Mutex::new(ModalAnimState {
    last_sel: None,
    start_ms: 0,
    progress: 0.0,
});

fn plugin_modal_anim_step(sel: Option<usize>) -> f32 {
    let Ok(mut st) = MODAL_ANIM.lock() else {
        return if sel.is_some() { 1.0 } else { 0.0 };
    };
    let now = now_ms();
    if st.last_sel != sel {
        st.last_sel = sel;
        if sel.is_some() {
            st.start_ms = now;
            st.progress = 0.0;
        } else {
            st.start_ms = 0;
            st.progress = 0.0;
            return 0.0;
        }
    }
    if sel.is_none() || st.start_ms == 0 {
        return if sel.is_some() { 1.0 } else { 0.0 };
    }
    let elapsed = now.saturating_sub(st.start_ms) as f32;
    let raw = (elapsed / 160.0).clamp(0.0, 1.0);
    let eased = ease_out_cubic(raw);
    st.progress = eased;
    if raw >= 1.0 {
        st.start_ms = 0;
        st.progress = 1.0;
        return 1.0;
    }
    notify_redraw();
    eased
}

#[derive(Clone, Copy)]
struct DropdownAnimState {
    open: bool,
    start_ms: u64,
    from: f32,
    cur: f32,
}

impl DropdownAnimState {
    const fn closed() -> Self {
        Self {
            open: false,
            start_ms: 0,
            from: 0.0,
            cur: 0.0,
        }
    }
}

static FILTER_DD_ANIM: Mutex<DropdownAnimState> = Mutex::new(DropdownAnimState::closed());
static TAG_DD_ANIM: Mutex<DropdownAnimState> = Mutex::new(DropdownAnimState::closed());

fn dropdown_anim_step(lock: &Mutex<DropdownAnimState>, open: bool) -> f32 {
    let target = if open { 1.0 } else { 0.0 };
    let Ok(mut st) = lock.lock() else {
        return target;
    };
    let now = now_ms();
    if st.open != open {
        st.open = open;
        st.start_ms = now;
        st.from = st.cur;
    }
    if st.start_ms == 0 {
        st.cur = target;
        return target;
    }
    let elapsed = now.saturating_sub(st.start_ms) as f32;
    let raw = (elapsed / 140.0).clamp(0.0, 1.0);
    let eased = ease_out_cubic(raw);
    st.cur = st.from + (target - st.from) * eased;
    if raw >= 1.0 {
        st.start_ms = 0;
        st.cur = target;
        return target;
    }
    notify_redraw();
    st.cur
}

unsafe fn build_plugin_card(
    b: &Builders,
    idx: usize,
    plugin: &dyn pv_core::Plugin,
    enabled: bool,
    is_required: bool,
    is_favorite: bool,
) -> AnySlot {
    let meta = plugin.meta();

    // Direct translation of AddonCard.tsx + AddonCard.css:
    //   .vc-addon-header { display: flex; align-items: center; gap: 8px; margin-bottom: 0.5em; }
    //   [ title (+ ★ badge if favorite) ] [ 24×24 ⚙/i button ] [ Switch ]
    let mut name_row_st = Style::row();
    name_row_st.align = Some(ALIGN_CENTER);
    name_row_st.gap = Some(6.0);
    name_row_st.grow = Some(1.0);
    name_row_st.shrink = Some(1.0);
    name_row_st.min_width = Some(Length::Px(0.0));
    let title_color = if is_required { TEXT_MUTED } else { TEXT_PRIMARY };
    let mut name_items = vec![label_text_bold(b, meta.name, 14.5, title_color)];
    if is_favorite {
        name_items.push(icon_or_text(b, "icons/Star.svg", 14.0, TEXT_FAVORITE, "★"));
    }
    let name_col = b.div_box(Some(false), Some(&name_row_st), None, name_items);

    // .vc-plugins-info-button { width: 24px; height: 24px; padding: 0; background: transparent; }
    let (icon_path, fallback_glyph) = if !meta.settings.is_empty() {
        ("icons/Settings.svg", "⚙")
    } else {
        ("icons/CircleInformation.svg", "ⓘ")
    };
    let mut info_btn_st = Style::row();
    info_btn_st.align = Some(ALIGN_CENTER);
    info_btn_st.justify = Some(JUSTIFY_CENTER);
    info_btn_st.width = Some(Length::Px(24.0));
    info_btn_st.height = Some(Length::Px(24.0));
    info_btn_st.radius = Some(4.0);
    info_btn_st.shrink = Some(0.0);
    info_btn_st.pointer = true;
    let info_btn = b.div_box(
        Some(false),
        Some(&info_btn_st),
        Some((KEY_PLUGIN_SELECT_BASE + idx as u64, meta.name)),
        vec![icon_or_text(b, icon_path, 20.0, TEXT_MUTED, fallback_glyph)],
    );

    let sw = b.switch_only(meta.name, enabled, KEY_PLUGIN_TOGGLE_BASE + idx as u64);

    let mut right_st = Style::row();
    right_st.align = Some(ALIGN_CENTER);
    right_st.gap = Some(8.0);
    right_st.shrink = Some(0.0);
    let right = b.div_box(Some(false), Some(&right_st), None, vec![info_btn, sw]);

    let mut header_st = Style::row();
    header_st.align = Some(ALIGN_CENTER);
    header_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    header_st.gap = Some(8.0);
    header_st.width = Some(Length::Fraction(1.0));
    header_st.min_width = Some(Length::Px(0.0));
    let header = b.div_box(Some(false), Some(&header_st), None, vec![name_col, right]);

    // .vc-addon-note { height: 36px; overflow: hidden; }
    // Clamp description text length in Rust rather than using nested `overflow: clip`
    // so every card keeps uniform 2-line height without GPUI clip-mask thrashing.
    let mut note_st = Style::column();
    note_st.height = Some(Length::Px(36.0));
    note_st.width = Some(Length::Fraction(1.0));
    note_st.min_width = Some(Length::Px(0.0));
    let desc_color = if is_required {
        Hsla { a: 0.6, ..TEXT_MUTED }
    } else {
        TEXT_MUTED
    };
    let desc = b.div_box(
        Some(true),
        Some(&note_st),
        None,
        vec![styled_text(b, truncate_card_desc(meta.description), 13.8, desc_color)],
    );

    // .vc-addon-card { background: --card-background-default; border: 1px solid --border-subtle;
    //                  border-radius: 8px; padding: 12px; width: 100%; }
    let mut card_st = Style::column();
    card_st.gap = Some(8.0);
    card_st.padding = Some([12.0, 12.0, 12.0, 12.0]);
    card_st.radius = Some(8.0);
    card_st.background = Some(if is_required { BG_CARD_ALT } else { BG_CARD });
    card_st.border = Some((1.0, BORDER_SUBTLE));
    card_st.grow = Some(1.0);
    card_st.shrink = Some(1.0);
    card_st.width = Some(Length::Fraction(0.5));
    card_st.min_width = Some(Length::Px(0.0));
    b.div_box(Some(true), Some(&card_st), None, vec![header, desc])
}

/// Direct translation of upstream PluginModal.tsx + PluginModal.css.
/// Floats above the Plugins tab when a user clicks the cogwheel / info icon.
pub(super) unsafe fn build_plugin_modal_layer(b: &Builders) -> Option<AnySlot> {
    let sel_opt = SELECTED_PLUGIN.lock().ok().and_then(|g| *g);
    let modal_prog = plugin_modal_anim_step(sel_opt);
    let sel_idx = sel_opt?;
    let plugins = plugin_chain().plugins();
    let plugin = plugins.get(sel_idx)?;
    let meta = plugin.meta();
    let config_snap = host_state()
        .lock()
        .map(|h| h.config.clone())
        .unwrap_or_default();
    let is_fav = is_plugin_favorite(&config_snap, meta.id);
    let is_enabled = config_snap.is_enabled(meta.id, meta.required);
    let focused_str_idx = current_focused_plugin_str_idx();

    // 1. Header: title (left) + [Favorite ★] [Source] [Close ×] (right).
    let mut title_wrap_st = Style::row();
    title_wrap_st.grow = Some(1.0);
    title_wrap_st.shrink = Some(1.0);
    title_wrap_st.min_width = Some(Length::Px(0.0));
    let title = b.div_box(
        Some(false),
        Some(&title_wrap_st),
        None,
        vec![label_text_bold(b, meta.name, 20.0, TEXT_PRIMARY)],
    );

    let fav_btn = build_styled_button(
        b,
        if is_fav { "★ Favorited" } else { "☆ Favorite" },
        KEY_PLUGIN_MODAL_FAVORITE,
        "pv_plugin_modal_fav",
        if is_fav { BG_WARN_BTN } else { BG_PILL },
    );
    let toggle_btn = if meta.required {
        build_styled_button(
            b,
            "Required",
            KEY_PLUGIN_MODAL_TOGGLE,
            "pv_plugin_modal_toggle",
            BG_CARD_ALT,
        )
    } else {
        build_styled_button(
            b,
            if is_enabled { "Enabled" } else { "Disabled" },
            KEY_PLUGIN_MODAL_TOGGLE,
            "pv_plugin_modal_toggle",
            if is_enabled { BG_ACCENT } else { BG_PILL },
        )
    };
    let src_btn = build_styled_button(
        b,
        "Source",
        KEY_PLUGIN_MODAL_SOURCE,
        "pv_plugin_modal_src",
        BG_PILL,
    );
    let close_btn = build_styled_button(
        b,
        "×",
        KEY_PLUGIN_MODAL_CLOSE,
        "pv_plugin_modal_close",
        BG_PILL,
    );

    let mut actions_st = Style::row();
    actions_st.align = Some(ALIGN_CENTER);
    actions_st.gap = Some(8.0);
    actions_st.shrink = Some(0.0);
    let actions = b.div_box(
        Some(false),
        Some(&actions_st),
        None,
        vec![toggle_btn, fav_btn, src_btn, close_btn],
    );

    let mut hdr_st = Style::row();
    hdr_st.align = Some(ALIGN_CENTER);
    hdr_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    hdr_st.gap = Some(12.0);
    hdr_st.width = Some(Length::Fraction(1.0));
    let header = b.div_box(Some(false), Some(&hdr_st), None, vec![title, actions]);

    // 2. Subtitle: description + .vc-plugin-modal-tag pill.
    let mut tag_st = Style::row();
    tag_st.align = Some(ALIGN_CENTER);
    tag_st.padding = Some([4.0, 12.0, 4.0, 12.0]);
    tag_st.radius = Some(999.0);
    tag_st.border = Some((1.0, BORDER_SUBTLE));
    let source_tag = b.div_box(
        Some(false),
        Some(&tag_st),
        None,
        vec![styled_text(
            b,
            SharedString::from_owned(meta.vencord_source.to_string()),
            12.0,
            TEXT_PRIMARY,
        )],
    );
    let mut tags_row_st = Style::row();
    tags_row_st.wrap = true;
    tags_row_st.gap = Some(6.0);
    let mut tag_items = vec![source_tag];
    if meta.required {
        let mut req_tag_st = Style::row();
        req_tag_st.align = Some(ALIGN_CENTER);
        req_tag_st.padding = Some([4.0, 12.0, 4.0, 12.0]);
        req_tag_st.radius = Some(999.0);
        req_tag_st.background = Some(BG_ACCENT);
        tag_items.push(b.div_box(
            Some(false),
            Some(&req_tag_st),
            None,
            vec![label_text(b, "Required", 12.0, TEXT_PRIMARY)],
        ));
    }
    let tags_row = b.div_box(Some(false), Some(&tags_row_st), None, tag_items);

    let mut sub_st = Style::column();
    sub_st.gap = Some(8.0);
    sub_st.width = Some(Length::Fraction(1.0));
    let subtitle = b.div_box(
        Some(true),
        Some(&sub_st),
        None,
        vec![label_text(b, meta.description, 14.0, TEXT_MUTED), tags_row],
    );

    // 3. Scrollable Settings section (.vc-plugins-settings { gap: 1.25em (20px) }).
    let mut settings_items = vec![label_text(b, "Settings", 16.0, TEXT_PRIMARY)];
    if meta.settings.is_empty() {
        settings_items.push(label_text(
            b,
            "There are no settings for this plugin.",
            13.5,
            TEXT_MUTED,
        ));
    } else {
        for (s_idx, def) in meta.settings.iter().enumerate() {
            let stored = config_snap
                .plugins
                .get(meta.id)
                .and_then(|p| p.settings.get(def.key));
            let restart_note = if plugin.setting_restart_needed(def.key) {
                format!("{} (Restart needed)", def.description)
            } else {
                def.description.to_string()
            };
            match &def.default {
                SettingValue::Bool(default_b) => {
                    let cur = stored.and_then(|v| v.as_bool()).unwrap_or(*default_b);
                    settings_items.push(b.switch_row(
                        def.key,
                        def.key,
                        Some(def.description),
                        cur,
                        KEY_SETTING_TOGGLE_BASE + s_idx as u64,
                    ));
                    if plugin.setting_restart_needed(def.key) {
                        settings_items.push(label_text(
                            b,
                            "Restart needed for this setting",
                            11.5,
                            TEXT_FAVORITE,
                        ));
                    }
                }
                SettingValue::Integer(default_i) => {
                    let cur = stored.and_then(|v| v.as_i64()).unwrap_or(*default_i);
                    let mut left_col = Style::column();
                    left_col.gap = Some(2.0);
                    left_col.grow = Some(1.0);
                    left_col.min_width = Some(Length::Px(0.0));
                    let left = b.div_box(
                        Some(true),
                        Some(&left_col),
                        None,
                        vec![
                            label_text(b, def.key, 13.5, TEXT_PRIMARY),
                            styled_text(
                                b,
                                SharedString::from_owned(restart_note.clone()),
                                12.0,
                                TEXT_MUTED,
                            ),
                        ],
                    );
                    let mut ctrl_st = Style::row();
                    ctrl_st.align = Some(ALIGN_CENTER);
                    ctrl_st.gap = Some(8.0);
                    ctrl_st.shrink = Some(0.0);
                    let ctrls = b.div_box(
                        Some(false),
                        Some(&ctrl_st),
                        None,
                        vec![
                            build_styled_button(
                                b,
                                "-",
                                KEY_SETTING_INT_DEC_BASE + s_idx as u64,
                                "pv_int_dec",
                                BG_PILL,
                            ),
                            styled_text(
                                b,
                                SharedString::from_owned(cur.to_string()),
                                13.5,
                                TEXT_PRIMARY,
                            ),
                            build_styled_button(
                                b,
                                "+",
                                KEY_SETTING_INT_INC_BASE + s_idx as u64,
                                "pv_int_inc",
                                BG_PILL,
                            ),
                        ],
                    );
                    let mut row_st = Style::row();
                    row_st.align = Some(ALIGN_CENTER);
                    row_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
                    row_st.gap = Some(10.0);
                    settings_items.push(b.div_box(
                        Some(false),
                        Some(&row_st),
                        None,
                        vec![left, ctrls],
                    ));
                }
                SettingValue::String(default_s) => {
                    let cur = stored
                        .and_then(|v| v.as_str())
                        .unwrap_or(default_s.as_str());
                    let choices = plugin.setting_choices(def.key);
                    let choice_labels = plugin.setting_choice_labels(def.key);
                    let mut box_st = Style::column();
                    box_st.gap = Some(6.0);
                    let mut inner = vec![
                        label_text(b, def.key, 13.5, TEXT_PRIMARY),
                        styled_text(
                            b,
                            SharedString::from_owned(restart_note.clone()),
                            12.0,
                            TEXT_MUTED,
                        ),
                    ];
                    if !choices.is_empty() && s_idx < 32 {
                        let effective = if cur.is_empty() { choices[0] } else { cur };
                        let mut pill_row = Style::row();
                        pill_row.wrap = true;
                        pill_row.gap = Some(6.0);
                        let mut pills = Vec::new();
                        for (c_idx, &choice) in choices.iter().take(16).enumerate() {
                            let active = effective.eq_ignore_ascii_case(choice);
                            let bg = if active { BG_ACCENT } else { BG_PILL };
                            let label = choice_labels.get(c_idx).copied().unwrap_or(choice);
                            pills.push(build_styled_button(
                                b,
                                label,
                                KEY_SETTING_CHOICE_BASE + (s_idx * 16 + c_idx) as u64,
                                "pv_choice_pill",
                                bg,
                            ));
                        }
                        inner.push(b.div_box(Some(false), Some(&pill_row), None, pills));
                    } else {
                        let is_focused = focused_str_idx == Some(s_idx);
                        let display_val = if cur.is_empty() {
                            if is_focused {
                                "|".to_string()
                            } else {
                                "Click to type value...".to_string()
                            }
                        } else if is_focused {
                            format!("{cur}|")
                        } else {
                            cur.to_string()
                        };
                        let mut val_row = Style::row();
                        val_row.align = Some(ALIGN_CENTER);
                        val_row.justify = Some(JUSTIFY_SPACE_BETWEEN);
                        val_row.gap = Some(8.0);
                        val_row.padding = Some([8.0, 12.0, 8.0, 12.0]);
                        val_row.radius = Some(6.0);
                        val_row.background = Some(BG_INPUT);
                        val_row.border = Some((1.0, if is_focused { BG_ACCENT } else { BORDER_SUBTLE }));
                        val_row.pointer = true;
                        let mut row_children = vec![styled_text(
                            b,
                            SharedString::from_owned(display_val),
                            12.5,
                            if cur.is_empty() && !is_focused {
                                TEXT_MUTED
                            } else {
                                TEXT_PRIMARY
                            },
                        )];
                        if !cur.is_empty() && s_idx < 64 {
                            let mut clr_st = Style::row();
                            clr_st.align = Some(ALIGN_CENTER);
                            clr_st.justify = Some(JUSTIFY_CENTER);
                            clr_st.padding = Some([2.0, 6.0, 2.0, 6.0]);
                            clr_st.radius = Some(4.0);
                            clr_st.background = Some(BG_PILL);
                            clr_st.pointer = true;
                            row_children.push(b.div_box(
                                Some(false),
                                Some(&clr_st),
                                Some((KEY_SETTING_STR_CLEAR_BASE + s_idx as u64, "pv_str_clr")),
                                vec![label_text(b, "×", 13.0, TEXT_MUTED)],
                            ));
                        }
                        let focus_key = if s_idx < 64 {
                            Some((KEY_SETTING_STR_FOCUS_BASE + s_idx as u64, "pv_str_focus"))
                        } else {
                            None
                        };
                        inner.push(b.div_box(
                            Some(false),
                            Some(&val_row),
                            focus_key,
                            row_children,
                        ));
                    }
                    settings_items.push(b.div_box(Some(true), Some(&box_st), None, inner));
                }
            }
        }
    }

    let plugin_actions = plugin.plugin_actions();
    if !plugin_actions.is_empty() {
        settings_items.push(build_divider(b));
        let mut act_row = Style::row();
        act_row.wrap = true;
        act_row.gap = Some(8.0);
        let mut act_btns = Vec::new();
        for (a_idx, act) in plugin_actions.iter().take(32).enumerate() {
            let bg = if act.danger { BG_DANGER } else { BG_ACCENT };
            act_btns.push(build_styled_button(
                b,
                act.label,
                KEY_PLUGIN_ACTION_BASE + a_idx as u64,
                "pv_plugin_action",
                bg,
            ));
        }
        settings_items.push(b.div_box(Some(false), Some(&act_row), None, act_btns));
    }

    let mut body_st = Style::column();
    body_st.gap = Some(16.0);
    body_st.width = Some(Length::Fraction(1.0));
    body_st.min_height = Some(Length::Px(0.0));
    body_st.max_height = Some(Length::Px(420.0));
    body_st.shrink = Some(1.0);
    body_st.scroll_y = true;
    body_st.clip = true;
    body_st.padding = Some([4.0, 4.0, 4.0, 0.0]);
    let body = b.div_scroll_box("pv_plugin_modal_scroll", &body_st, settings_items);

    // 4. Modal card (size="lg": 620px wide, rounded 8px) + Reset button + smooth open animation.
    let mut footer_st = Style::row();
    footer_st.align = Some(ALIGN_CENTER);
    footer_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    footer_st.width = Some(Length::Fraction(1.0));
    let footer_left = if meta.settings.is_empty() {
        label_text(b, "", 12.0, TEXT_MUTED)
    } else {
        build_styled_button(
            b,
            "Reset to Defaults",
            KEY_PLUGIN_MODAL_RESET,
            "pv_plugin_modal_reset",
            BG_PILL,
        )
    };
    let footer_close = build_styled_button(
        b,
        "Close",
        KEY_PLUGIN_MODAL_CLOSE,
        "pv_plugin_modal_done",
        BG_ACCENT,
    );
    let footer = b.div_box(Some(false), Some(&footer_st), None, vec![footer_left, footer_close]);

    let mut card_st = Style::column();
    card_st.background = Some(BG_MODAL);
    card_st.border = Some((1.0, BORDER_SUBTLE));
    card_st.radius = Some(8.0);
    card_st.padding = Some([24.0, 24.0, 24.0, 24.0]);
    card_st.gap = Some(16.0);
    card_st.width = Some(Length::Px(620.0));
    card_st.max_height = Some(Length::Px(660.0));
    if modal_prog < 0.999 {
        card_st.opacity = Some(modal_prog);
        card_st.margin = Some([(1.0 - modal_prog) * 14.0, 0.0, 0.0, 0.0]);
    }
    let card = b.div_box_occlude(
        Some(true),
        Some(&card_st),
        None,
        vec![header, subtitle, build_divider(b), body, build_divider(b), footer],
    );

    // 5. Full-screen floating overlay: backdrop is a sibling behind `card` so
    //    clicks inside `card` never bubble to the backdrop close handler.
    let mut backdrop_st = Style::default();
    backdrop_st.inset = Some([Some(0.0); 4]);
    backdrop_st.background = Some(Hsla {
        a: BG_SCRIM.a * modal_prog,
        ..BG_SCRIM
    });
    backdrop_st.width = Some(Length::Fraction(1.0));
    backdrop_st.height = Some(Length::Fraction(1.0));
    backdrop_st.pointer = true;
    let backdrop = b.div_box(
        None,
        Some(&backdrop_st),
        Some((KEY_PLUGIN_MODAL_CLOSE, "pv_plugin_modal_scrim")),
        Vec::new(),
    );

    let mut overlay_st = Style::column();
    overlay_st.inset = Some([Some(0.0); 4]);
    overlay_st.align = Some(ALIGN_CENTER);
    overlay_st.justify = Some(JUSTIFY_CENTER);
    overlay_st.width = Some(Length::Fraction(1.0));
    overlay_st.height = Some(Length::Fraction(1.0));
    Some(b.div_box(
        Some(true),
        Some(&overlay_st),
        None,
        vec![backdrop, card],
    ))
}

unsafe fn build_plugin_grid_rows(b: &Builders, cards: Vec<AnySlot>) -> Vec<AnySlot> {
    let mut grid_rows = Vec::new();
    let mut iter = cards.into_iter();
    while let Some(c1) = iter.next() {
        if let Some(c2) = iter.next() {
            let mut pair_st = Style::row();
            pair_st.gap = Some(16.0);
            pair_st.width = Some(Length::Fraction(1.0));
            pair_st.min_width = Some(Length::Px(0.0));
            grid_rows.push(b.div_box(Some(false), Some(&pair_st), None, vec![c1, c2]));
        } else {
            // Keep single trailing card half-width matching a 2-column CSS grid.
            let mut spacer_st = Style::default();
            spacer_st.grow = Some(1.0);
            spacer_st.shrink = Some(1.0);
            spacer_st.width = Some(Length::Fraction(0.5));
            spacer_st.min_width = Some(Length::Px(0.0));
            let spacer = b.div_box(None, Some(&spacer_st), None, Vec::new());
            let mut pair_st = Style::row();
            pair_st.gap = Some(16.0);
            pair_st.width = Some(Length::Fraction(1.0));
            pair_st.min_width = Some(Length::Px(0.0));
            grid_rows.push(b.div_box(Some(false), Some(&pair_st), None, vec![c1, spacer]));
        }
    }
    grid_rows
}

pub(super) unsafe fn build_plugins_tab(b: &Builders) -> AnySlot {
    // 1. ReloadRequiredCard (direct translation of index.tsx + styles.css .vc-plugins-info-card).
    let restart_needed = RESTART_REQUIRED.load(Ordering::Acquire);
    let info_card = {
        let mut st = Style::column();
        st.gap = Some(4.0);
        st.padding = Some([16.0, 16.0, 16.0, 16.0]);
        st.radius = Some(8.0);
        st.width = Some(Length::Fraction(1.0));
        if restart_needed {
            st.background = Some(BG_WARN);
            st.border = Some((1.0, BORDER_WARN));
            b.div_box(
                Some(true),
                Some(&st),
                None,
                vec![
                    label_text_bold(b, "Restart required!", 16.0, TEXT_PRIMARY),
                    label_text(
                        b,
                        "Restart now to apply new plugins and their settings",
                        13.5,
                        TEXT_PRIMARY,
                    ),
                    build_styled_button(
                        b,
                        "Restart",
                        KEY_PLUGIN_RESTART_NOTICE,
                        "pv_plugins_restart",
                        BG_WARN_BTN,
                    ),
                ],
            )
        } else {
            st.background = Some(BG_CARD);
            st.border = Some((1.0, BORDER_SUBTLE));
            b.div_box(
                Some(true),
                Some(&st),
                None,
                vec![
                    label_text_bold(b, "Plugin Management", 16.0, TEXT_PRIMARY),
                    label_text(
                        b,
                        "Press the cog wheel or info icon to get more info on a plugin",
                        13.5,
                        TEXT_PRIMARY,
                    ),
                    label_text(
                        b,
                        "Plugins with a cog wheel have settings you can modify!",
                        13.5,
                        TEXT_PRIMARY,
                    ),
                ],
            )
        }
    };

    // 2. UIElementsButton card (direct translation of UIElements.tsx).
    let ui_elements_card = {
        let mut left_st = Style::column();
        left_st.gap = Some(2.0);
        left_st.grow = Some(1.0);
        let left = b.div_box(
            Some(true),
            Some(&left_st),
            None,
            vec![
                label_text_semibold(b, "Manage plugin UI elements", 14.0, TEXT_PRIMARY),
                label_text(
                    b,
                    "Allows you to hide buttons you don't like",
                    12.0,
                    TEXT_MUTED,
                ),
            ],
        );
        let arrow = icon_or_text(b, "icons/ChevronSmallRight.svg", 22.0, TEXT_MUTED, ">");
        let mut card_st = Style::row();
        card_st.align = Some(ALIGN_CENTER);
        card_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        card_st.padding = Some([16.0, 16.0, 16.0, 16.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(BG_CARD);
        card_st.border = Some((1.0, BORDER_SUBTLE));
        card_st.width = Some(Length::Fraction(1.0));
        card_st.pointer = true;
        b.div_box(
            Some(false),
            Some(&card_st),
            Some((KEY_PLUGIN_UI_ELEMENTS, "pv_ui_elements")),
            vec![left, arrow],
        )
    };

    let plugins = plugin_chain().plugins();
    let config_snap = host_state()
        .lock()
        .map(|h| h.config.clone())
        .unwrap_or_default();

    // 3. Filters section (direct translation of index.tsx lines 267-308 + .vc-plugins-filter-controls).
    let filter = current_filter();
    let tag_filter = current_tag_filter();
    let dropdown_open = FILTER_DROPDOWN_OPEN.load(Ordering::Acquire);
    let tag_dropdown_open = TAG_DROPDOWN_OPEN.load(Ordering::Acquire);
    let filter_dd_prog = dropdown_anim_step(&FILTER_DD_ANIM, dropdown_open);
    let tag_dd_prog = dropdown_anim_step(&TAG_DD_ANIM, tag_dropdown_open);
    let search_focused = PLUGIN_SEARCH_FOCUSED.load(Ordering::Acquire);
    let search_query = current_search_query();
    let search_query_lower = search_query.trim().to_lowercase();
    let filter_section = {
        let mut search_st = Style::row();
        search_st.align = Some(ALIGN_CENTER);
        search_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        search_st.height = Some(Length::Px(40.0));
        search_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
        search_st.radius = Some(8.0);
        search_st.background = Some(BG_INPUT);
        search_st.border = Some((1.0, if search_focused { BG_ACCENT } else { BORDER_SUBTLE }));
        search_st.width = Some(Length::Fraction(1.0));
        search_st.pointer = true;
        let search_text = if search_query.is_empty() {
            if search_focused {
                styled_text(b, SharedString::of("|"), 14.0, TEXT_PRIMARY)
            } else {
                label_text(b, "Search for a plugin...", 14.0, TEXT_MUTED)
            }
        } else {
            let display = if search_focused {
                format!("{search_query}|")
            } else {
                search_query.clone()
            };
            styled_text(b, SharedString::from_owned(display), 14.0, TEXT_PRIMARY)
        };
        let mut search_children = vec![search_text];
        if !search_query.is_empty() {
            let mut clear_st = Style::row();
            clear_st.align = Some(ALIGN_CENTER);
            clear_st.justify = Some(JUSTIFY_CENTER);
            clear_st.padding = Some([2.0, 6.0, 2.0, 6.0]);
            clear_st.radius = Some(4.0);
            clear_st.pointer = true;
            search_children.push(b.div_box(
                Some(false),
                Some(&clear_st),
                Some((KEY_PLUGIN_SEARCH_CLEAR, "pv_plugin_search_clear")),
                vec![label_text(b, "×", 16.0, TEXT_MUTED)],
            ));
        }
        let search_box = b.div_box(
            Some(false),
            Some(&search_st),
            Some((KEY_PLUGIN_SEARCH_FOCUS, "pv_plugin_search_box")),
            search_children,
        );

        // Left half: Select dropdown matching upstream Select ("Show All ▾").
        let mut select_st = Style::row();
        select_st.align = Some(ALIGN_CENTER);
        select_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        select_st.height = Some(Length::Px(40.0));
        select_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
        select_st.radius = Some(8.0);
        select_st.background = Some(BG_INPUT);
        select_st.border = Some((1.0, if dropdown_open { BG_ACCENT } else { BORDER_SUBTLE }));
        select_st.grow = Some(1.0);
        select_st.shrink = Some(1.0);
        select_st.width = Some(Length::Fraction(0.5));
        select_st.min_width = Some(Length::Px(0.0));
        select_st.pointer = true;
        let select_box = b.div_box(
            Some(false),
            Some(&select_st),
            Some((KEY_FILTER_DROPDOWN_TOGGLE, "pv_filter_select")),
            vec![
                label_text(b, filter.label(), 13.5, TEXT_PRIMARY),
                icon_or_text(
                    b,
                    if dropdown_open {
                        "icons/ChevronSmallUp.svg"
                    } else {
                        "icons/ChevronSmallDown.svg"
                    },
                    18.0,
                    TEXT_MUTED,
                    if dropdown_open { "▴" } else { "▾" },
                ),
            ],
        );

        // Right half: interactive Tag Filter dropdown ("Filter by Tags ▾").
        let mut tags_box_st = Style::row();
        tags_box_st.align = Some(ALIGN_CENTER);
        tags_box_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        tags_box_st.height = Some(Length::Px(40.0));
        tags_box_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
        tags_box_st.radius = Some(8.0);
        tags_box_st.background = Some(BG_INPUT);
        tags_box_st.border = Some((1.0, if tag_dropdown_open { BG_ACCENT } else { BORDER_SUBTLE }));
        tags_box_st.grow = Some(1.0);
        tags_box_st.shrink = Some(1.0);
        tags_box_st.width = Some(Length::Fraction(0.5));
        tags_box_st.min_width = Some(Length::Px(0.0));
        tags_box_st.pointer = true;
        let tags_box = b.div_box(
            Some(false),
            Some(&tags_box_st),
            Some((KEY_FILTER_TAGS_TOGGLE, "pv_filter_tags")),
            vec![
                label_text(
                    b,
                    tag_filter.label(),
                    13.5,
                    if tag_filter == PluginTagFilter::All {
                        TEXT_MUTED
                    } else {
                        TEXT_PRIMARY
                    },
                ),
                icon_or_text(
                    b,
                    if tag_dropdown_open {
                        "icons/ChevronSmallUp.svg"
                    } else {
                        "icons/ChevronSmallDown.svg"
                    },
                    18.0,
                    TEXT_MUTED,
                    if tag_dropdown_open { "▴" } else { "▾" },
                ),
            ],
        );

        let mut ctrl_row_st = Style::row();
        ctrl_row_st.gap = Some(10.0);
        ctrl_row_st.width = Some(Length::Fraction(1.0));
        let ctrl_row =
            b.div_box(Some(false), Some(&ctrl_row_st), None, vec![select_box, tags_box]);

        let mut sec_items = vec![
            label_text_bold(b, "Filters", 16.0, TEXT_PRIMARY),
            search_box,
            ctrl_row,
        ];

        if filter_dd_prog > 0.001 {
            let options = [
                (PluginFilter::All, KEY_FILTER_ALL, "pv_opt_all"),
                (PluginFilter::Favorites, KEY_FILTER_FAVORITES, "pv_opt_fav"),
                (PluginFilter::Enabled, KEY_FILTER_ENABLED, "pv_opt_en"),
                (PluginFilter::Disabled, KEY_FILTER_DISABLED, "pv_opt_dis"),
            ];
            let mut menu_items = Vec::new();
            for (opt, key, elem_id) in options {
                let active = filter == opt;
                let mut item_st = Style::row();
                item_st.align = Some(ALIGN_CENTER);
                item_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
                item_st.height = Some(Length::Px(34.0));
                item_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
                item_st.radius = Some(6.0);
                item_st.width = Some(Length::Fraction(1.0));
                item_st.pointer = true;
                if active {
                    item_st.background = Some(BG_PILL);
                }
                menu_items.push(b.div_box(
                    Some(false),
                    Some(&item_st),
                    Some((key, elem_id)),
                    vec![
                        label_text(b, opt.label(), 13.0, TEXT_PRIMARY),
                        if active {
                            icon_or_text(b, "icons/CheckmarkSmallBold.svg", 16.0, BG_ACCENT, "✓")
                        } else {
                            label_text(b, "", 13.0, BG_ACCENT)
                        },
                    ],
                ));
            }
            let full_h = 8.0 + 4.0 * 34.0 + 3.0 * 2.0 + 2.0;
            let mut menu_st = Style::column();
            menu_st.padding = Some([4.0, 4.0, 4.0, 4.0]);
            menu_st.gap = Some(2.0);
            menu_st.radius = Some(8.0);
            menu_st.background = Some(BG_MODAL);
            menu_st.border = Some((1.0, BORDER_SUBTLE));
            menu_st.width = Some(Length::Fraction(0.5));
            if filter_dd_prog < 0.999 {
                menu_st.clip = true;
                menu_st.height = Some(Length::Px(full_h * filter_dd_prog));
                menu_st.opacity = Some(filter_dd_prog);
            }
            sec_items.push(b.div_box(Some(true), Some(&menu_st), None, menu_items));
        }

        if tag_dd_prog > 0.001 {
            let tag_options = [
                (PluginTagFilter::All, KEY_FILTER_TAG_BASE, "pv_tag_all"),
                (PluginTagFilter::HasSettings, KEY_FILTER_TAG_BASE + 1, "pv_tag_settings"),
                (PluginTagFilter::Required, KEY_FILTER_TAG_BASE + 2, "pv_tag_req"),
                (PluginTagFilter::Optional, KEY_FILTER_TAG_BASE + 3, "pv_tag_opt"),
                (PluginTagFilter::Modified, KEY_FILTER_TAG_BASE + 4, "pv_tag_mod"),
            ];
            let mut menu_items = Vec::new();
            for (opt, key, elem_id) in tag_options {
                let active = tag_filter == opt;
                let mut item_st = Style::row();
                item_st.align = Some(ALIGN_CENTER);
                item_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
                item_st.height = Some(Length::Px(34.0));
                item_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
                item_st.radius = Some(6.0);
                item_st.width = Some(Length::Fraction(1.0));
                item_st.pointer = true;
                if active {
                    item_st.background = Some(BG_PILL);
                }
                menu_items.push(b.div_box(
                    Some(false),
                    Some(&item_st),
                    Some((key, elem_id)),
                    vec![
                        label_text(b, opt.label(), 13.0, TEXT_PRIMARY),
                        if active {
                            icon_or_text(b, "icons/CheckmarkSmallBold.svg", 16.0, BG_ACCENT, "✓")
                        } else {
                            label_text(b, "", 13.0, BG_ACCENT)
                        },
                    ],
                ));
            }
            let full_h = 8.0 + 5.0 * 34.0 + 4.0 * 2.0 + 2.0;
            let mut menu_st = Style::column();
            menu_st.padding = Some([4.0, 4.0, 4.0, 4.0]);
            menu_st.gap = Some(2.0);
            menu_st.radius = Some(8.0);
            menu_st.background = Some(BG_MODAL);
            menu_st.border = Some((1.0, BORDER_SUBTLE));
            menu_st.width = Some(Length::Fraction(0.5));
            if tag_dd_prog < 0.999 {
                menu_st.clip = true;
                menu_st.height = Some(Length::Px(full_h * tag_dd_prog));
                menu_st.opacity = Some(tag_dd_prog);
            }
            let mut right_wrap_st = Style::row();
            right_wrap_st.justify = Some(super::super::style::JUSTIFY_END);
            right_wrap_st.width = Some(Length::Fraction(1.0));
            let menu = b.div_box(Some(true), Some(&menu_st), None, menu_items);
            sec_items.push(b.div_box(Some(false), Some(&right_wrap_st), None, vec![menu]));
        }

        let mut sec_st = Style::column();
        sec_st.gap = Some(8.0);
        sec_st.padding = Some([4.0, 0.0, 4.0, 0.0]);
        b.div_box(Some(true), Some(&sec_st), None, sec_items)
    };

    // 4. Split plugins into optional & required, sorted alphabetically like upstream index.tsx
    //    with favorites floated to the top.
    let mut optional_entries = Vec::new();
    let mut required_entries = Vec::new();
    for (idx, plugin) in plugins.iter().enumerate() {
        let meta = plugin.meta();
        let enabled = config_snap.is_enabled(meta.id, meta.required);
        let is_fav = is_plugin_favorite(&config_snap, meta.id);
        match filter {
            PluginFilter::Favorites if !is_fav => continue,
            PluginFilter::Enabled if !enabled => continue,
            PluginFilter::Disabled if enabled => continue,
            _ => {}
        }
        match tag_filter {
            PluginTagFilter::HasSettings if meta.settings.is_empty() => continue,
            PluginTagFilter::Required if !meta.required => continue,
            PluginTagFilter::Optional if meta.required => continue,
            PluginTagFilter::Modified => {
                let has_custom = config_snap
                    .plugins
                    .get(meta.id)
                    .is_some_and(|p| p.settings.keys().any(|k| k != "isFavorite"));
                if !has_custom {
                    continue;
                }
            }
            _ => {}
        }
        if !plugin_matches_query(meta, &search_query_lower) {
            continue;
        }
        if meta.required {
            required_entries.push((is_fav, meta.name, idx, plugin, enabled));
        } else {
            optional_entries.push((is_fav, meta.name, idx, plugin, enabled));
        }
    }
    optional_entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    required_entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));

    let optional_cards: Vec<AnySlot> = optional_entries
        .into_iter()
        .map(|(is_fav, _, idx, plugin, enabled)| {
            build_plugin_card(b, idx, plugin.as_ref(), enabled, false, is_fav)
        })
        .collect();
    let required_cards: Vec<AnySlot> = required_entries
        .into_iter()
        .map(|(is_fav, _, idx, plugin, enabled)| {
            build_plugin_card(b, idx, plugin.as_ref(), enabled, true, is_fav)
        })
        .collect();

    let mut top_cards_st = Style::column();
    top_cards_st.gap = Some(8.0);
    top_cards_st.width = Some(Length::Fraction(1.0));
    let top_cards = b.div_box(Some(true), Some(&top_cards_st), None, vec![info_card, ui_elements_card]);

    let mut children = vec![
        top_cards,
        filter_section,
        label_text_bold(b, "Plugins", 16.0, TEXT_PRIMARY),
    ];
    if optional_cards.is_empty() {
        children.push(label_text(
            b,
            "No plugins meet the search criteria.",
            13.5,
            TEXT_MUTED,
        ));
    } else {
        children.extend(build_plugin_grid_rows(b, optional_cards));
    }

    // 5. Divider + Required Plugins section matching upstream.
    children.push(build_divider(b));
    children.push(label_text_bold(b, "Required Plugins", 16.0, TEXT_PRIMARY));
    if required_cards.is_empty() {
        children.push(label_text(
            b,
            "No plugins meet the search criteria.",
            13.5,
            TEXT_MUTED,
        ));
    } else {
        children.extend(build_plugin_grid_rows(b, required_cards));
    }

    let mut col_st = Style::column();
    col_st.gap = Some(16.0);
    b.div_box(Some(true), Some(&col_st), None, children)
}

