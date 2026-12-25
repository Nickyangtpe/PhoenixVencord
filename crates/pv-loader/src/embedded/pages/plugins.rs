//! Plugins embedded GPUI settings tab, card grid, and plugin settings modal.

use crate::embedded::gpui::{request_anim_frame, AnySlot, Builders, SharedString};
use crate::embedded::keys::*;
use crate::embedded::style::{Hsla, Length, Style, ALIGN_CENTER, JUSTIFY_CENTER, JUSTIFY_SPACE_BETWEEN};
use crate::{host_state, plugin_chain};
use std::sync::atomic::Ordering;
use std::sync::Mutex;

use super::{
    build_divider, build_styled_button, current_filter, current_search_query, current_tag_filter,
    is_plugin_favorite, label_text, label_text_bold, label_text_semibold, plugin_matches_query,
    styled_text, truncate_card_desc, PluginFilter, PluginTagFilter, BG_ACCENT, BG_CARD,
    BG_CARD_ALT, BG_INPUT, BG_MODAL, BG_PILL, BG_WARN, BG_WARN_BTN, BORDER_SUBTLE, BORDER_WARN,
    FILTER_DROPDOWN_OPEN, PLUGIN_SEARCH_FOCUSED, RESTART_REQUIRED, TAG_DROPDOWN_OPEN,
    TEXT_FAVORITE, TEXT_MUTED, TEXT_PRIMARY,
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
    active_idx: Option<usize>,
    opening: bool,
    start_ms: u64,
    from: f32,
    cur: f32,
}

static MODAL_ANIM: Mutex<ModalAnimState> = Mutex::new(ModalAnimState {
    active_idx: None,
    opening: false,
    start_ms: 0,
    from: 0.0,
    cur: 0.0,
});

pub(crate) fn reset_modal_anim() {
    if let Ok(mut st) = MODAL_ANIM.lock() {
        st.active_idx = None;
        st.opening = false;
        st.start_ms = 0;
        st.from = 0.0;
        st.cur = 0.0;
    }
}

pub(super) fn plugin_modal_anim_step(target_sel: Option<usize>) -> (Option<usize>, f32) {
    let Ok(mut st) = MODAL_ANIM.lock() else {
        return (target_sel, if target_sel.is_some() { 1.0 } else { 0.0 });
    };
    let now = now_ms();
    if let Some(new_idx) = target_sel {
        if st.active_idx != Some(new_idx) || !st.opening {
            st.active_idx = Some(new_idx);
            st.opening = true;
            st.start_ms = now;
            st.from = st.cur;
        }
    } else if st.opening {
        st.opening = false;
        st.start_ms = now;
        st.from = st.cur;
    }

    if st.start_ms == 0 {
        if st.opening {
            st.cur = 1.0;
            return (st.active_idx, 1.0);
        } else {
            st.active_idx = None;
            st.cur = 0.0;
            return (None, 0.0);
        }
    }

    let elapsed = now.saturating_sub(st.start_ms) as f32;
    let duration = if st.opening { 160.0 } else { 130.0 };
    let raw = (elapsed / duration).clamp(0.0, 1.0);
    let eased = ease_out_cubic(raw);
    let target = if st.opening { 1.0 } else { 0.0 };
    st.cur = st.from + (target - st.from) * eased;

    if raw >= 1.0 {
        st.start_ms = 0;
        st.cur = target;
        if !st.opening {
            st.active_idx = None;
            return (None, 0.0);
        }
        return (st.active_idx, 1.0);
    }

    request_anim_frame();
    (st.active_idx, st.cur)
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
    request_anim_frame();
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
    let p_name = pv_plugins::i18n::plugin_name(meta.id, meta.name);
    let p_desc = pv_plugins::i18n::plugin_desc(meta.id, meta.description);
    let mut name_items = vec![label_text_bold(b, p_name, 14.5, title_color)];
    if is_favorite {
        if let Some(ic) = b.icon("icons/Star.svg", 14.0, TEXT_FAVORITE) {
            name_items.push(ic);
        }
    }
    let name_col = b.div_box(Some(false), Some(&name_row_st), None, name_items);

    // .vc-plugins-info-button { width: 24px; height: 24px; padding: 0; background: transparent; }
    let icon_path = if !meta.settings.is_empty() {
        "icons/Settings.svg"
    } else {
        "icons/CircleInformation.svg"
    };
    let mut info_btn_st = Style::row();
    info_btn_st.align = Some(ALIGN_CENTER);
    info_btn_st.justify = Some(JUSTIFY_CENTER);
    info_btn_st.width = Some(Length::Px(24.0));
    info_btn_st.height = Some(Length::Px(24.0));
    info_btn_st.radius = Some(4.0);
    info_btn_st.shrink = Some(0.0);
    info_btn_st.pointer = true;
    let info_children = b.icon(icon_path, 20.0, TEXT_MUTED).into_iter().collect();
    let info_btn = b.div_box(
        Some(false),
        Some(&info_btn_st),
        Some((KEY_PLUGIN_SELECT_BASE + idx as u64, p_name)),
        info_children,
    );

    let sw = b.switch_only(p_name, enabled, KEY_PLUGIN_TOGGLE_BASE + idx as u64);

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
        vec![styled_text(b, truncate_card_desc(p_desc), 13.8, desc_color)],
    );

    // .vc-addon-card { background: --card-background-default; border: 1px solid --border-subtle;
    //                  border-radius: 8px; padding: 12px; width: 100%; }
    let mut card_st = Style::column();
    card_st.gap = Some(6.0);
    card_st.padding = Some([14.0, 14.0, 14.0, 14.0]);
    card_st.radius = Some(8.0);
    card_st.background = Some(if is_required { BG_CARD_ALT } else { BG_CARD });
    card_st.border = Some((
        1.0,
        if enabled && !is_required {
            Hsla { h: 0.65, s: 0.45, l: 0.36, a: 0.55 }
        } else {
            BORDER_SUBTLE
        },
    ));
    card_st.grow = Some(1.0);
    card_st.shrink = Some(1.0);
    card_st.width = Some(Length::Fraction(0.5));
    card_st.min_width = Some(Length::Px(0.0));
    b.div_box(Some(true), Some(&card_st), None, vec![header, desc])
}

pub(super) unsafe fn build_round_icon_button(
    b: &Builders,
    icon_path: &'static str,
    icon_size: f32,
    icon_color: Hsla,
    key: u64,
    elem_id: &'static str,
    bg_color: Hsla,
    border_color: Option<Hsla>,
) -> AnySlot {
    let mut btn_st = Style::row();
    btn_st.align = Some(ALIGN_CENTER);
    btn_st.justify = Some(JUSTIFY_CENTER);
    btn_st.width = Some(Length::Px(32.0));
    btn_st.height = Some(Length::Px(32.0));
    btn_st.radius = Some(16.0);
    btn_st.background = Some(bg_color);
    if let Some(bc) = border_color {
        btn_st.border = Some((1.0, bc));
    }
    btn_st.shrink = Some(0.0);
    btn_st.pointer = true;
    let mut children = Vec::new();
    if let Some(ic) = b.icon(icon_path, icon_size, icon_color) {
        children.push(ic);
    }
    b.div_box(Some(false), Some(&btn_st), Some((key, elem_id)), children)
}

pub(crate) fn plugin_upstream_meta(id: &str) -> (&'static [&'static str], &'static [&'static str], &'static str) {
    match id {
        "alwaysAnimate" => (&["Fiery"], &["Appearance", "Fun"], "alwaysAnimate"),
        "anonymiseFileNames" => (&["fawn"], &["Privacy", "Utility"], "anonymiseFileNames"),
        "autoDndWhilePlaying" => (&["thororen"], &["Activity", "Utility"], "autoDndWhilePlaying.discordDesktop"),
        "clearURLs" => (&["adryd", "thororen"], &["Privacy", "Utility"], "clearURLs"),
        "copyUserUrls" => (&["castdrian"], &["Utility", "Friends"], "copyUserURLs"),
        "customCommands" => (&["V", "Luny"], &["Commands", "Customisation", "Utility"], "customCommands"),
        "customIdle" => (&["newwares"], &["Activity", "Customisation"], "customIdle"),
        "customRPC" => (&["Captain", "AutumnVN", "nin0dev", "c0nnorgg"], &["Activity", "Customisation"], "customRPC"),
        "disableCallIdle" => (&["Nuckyz"], &["Voice", "Utility"], "disableCallIdle"),
        "experiments" => (&["Megumin", "V", "Nickyux", "BanTheNons", "Nuckyz"], &["Developers", "Utility"], "experiments"),
        "fakeNitro" => (&["ArjixWasTaken", "D3SOX", "V", "fawn", "Captain", "Nuckyz", "AutumnVN", "sadan"], &["Emotes", "Appearance", "Customisation", "Chat"], "fakeNitro"),
        "fakeProfileThemes" => (&["Alyxia Sother", "Remty"], &["Appearance", "Customisation"], "fakeProfileThemes"),
        "fixImagesQuality" => (&["Nuckyz", "V"], &["Media", "Appearance"], "fixImagesQuality"),
        "forceOwnerCrown" => (&["D3SOX", "Nickyux"], &["Roles", "Appearance", "Servers"], "forceOwnerCrown"),
        "gameActivityToggle" => (&["Nuckyz", "RuukuLada"], &["Activity", "Shortcuts"], "gameActivityToggle"),
        "hideAttachments" => (&["V", "c0nnorgg"], &["Chat", "Appearance"], "hideAttachments"),
        "iLoveSpam" => (&["botato", "nyako"], &["Utility", "Chat"], "iLoveSpam"),
        "ignoreActivities" => (&["Nuckyz", "Cookie"], &["Activity", "Privacy", "Customisation"], "ignoreActivities"),
        "messageLogger" => (&["rushii", "V", "AutumnVN", "Nickyux", "Kyuuhachi", "sadan", "f3tch"], &["Chat", "Utility"], "messageLogger"),
        "newGuildSettings" => (&["Glitchy", "Nuckyz", "carince", "Mopi", "GabiRP"], &["Servers", "Customisation"], "newGuildSettings"),
        "noBlockedMessages" => (&["rushii", "Samu", "jamesbt365"], &["Accessibility", "Chat"], "noBlockedMessages"),
        "noOnboardingDelay" => (&["nekohaxx"], &["Utility", "Servers"], "noOnboardingDelay"),
        "noPendingCount" => (&["amia"], &["Notifications", "Appearance"], "noPendingCount"),
        "noProfileThemes" => (&["TheKodeToad"], &["Appearance"], "noProfileThemes"),
        "noReplyMention" => (&["DustyAngel47", "rae", "pylix", "outfoxxed"], &["Chat", "Notifications"], "noReplyMention"),
        "noServerEmojis" => (&["UlyssesZhan"], &["Emotes", "Servers"], "noServerEmojis"),
        "noTrack" => (&[], &[], "_core"),
        "noTypingAnimation" => (&["AutumnVN"], &["Appearance"], "noTypingAnimation"),
        "onePingPerDM" => (&["ProffDea"], &["Notifications", "Customisation"], "onePingPerDM"),
        "pauseInvitesForever" => (&["Dolfies", "amia"], &["Servers"], "pauseInvitesForever"),
        "relationshipNotifier" => (&["nick"], &["Friends", "Notifications"], "relationshipNotifier"),
        "sendTimestamps" => (&["V", "GGTyler", "Grzesiek11"], &["Chat", "Commands"], "sendTimestamps"),
        "showHiddenChannels" => (&["BigDuck", "Average React Enjoyer", "D3SOX", "V", "Nuckyz", "Nickyux", "rini"], &["Servers", "Utility"], "showHiddenChannels"),
        "silentMessageToggle" => (&["Nuckyz", "CatNoir"], &["Chat", "Utility"], "silentMessageToggle"),
        "silentTyping" => (&["V", "rini", "Im_Banana"], &["Chat", "Privacy"], "silentTyping"),
        "spotifyCrack" => (&["Cynosphere", "Nuckyz"], &["Media", "Utility", "Activity"], "spotifyCrack"),
        "streamerModeOnStream" => (&["icedmarina"], &["Privacy", "Utility"], "streamerModeOnStream"),
        "superReactionTweaks" => (&["Fiery", "ant0n"], &["Reactions", "Emotes"], "superReactionTweaks"),
        "textReplace" => (&["AutumnVN", "TheKodeToad"], &["Chat", "Customisation", "Utility"], "textReplace"),
        "unindent" => (&["V"], &["Chat", "Utility"], "unindent"),
        "unsuppressEmbeds" => (&["rad", "HypedDomi"], &["Chat", "Utility"], "unsuppressEmbeds"),
        "validReply" => (&["newwares"], &["Chat", "Utility"], "validReply"),
        "viewIcons" => (&["V", "TheKodeToad", "Nuckyz", "verticalsync."], &["Media", "Servers", "Appearance"], "viewIcons"),
        "viewRaw" => (&["King Fish", "V", "rad", "lillith <3"], &["Chat", "Developers"], "viewRaw"),
        _ => (&[], &[], ""),
    }
}

pub(super) unsafe fn build_plugin_modal_layer(b: &Builders) -> Option<AnySlot> {
    super::plugins_modal::build_plugin_modal_layer(b)
}

struct PluginFilterCache {
    query: String,
    filter: u8,
    tag_filter: u8,
    plugin_count: usize,
    // Fingerprint of enabled + favorite + modified flags so toggles invalidate immediately.
    state_hash: u64,
    optional: Vec<(usize, bool, bool)>,
    required: Vec<(usize, bool, bool)>,
}

static PLUGIN_FILTER_CACHE: Mutex<Option<PluginFilterCache>> = Mutex::new(None);

fn hash_plugin_state(plugins: &[Box<dyn pv_core::Plugin>], config: &pv_core::Config) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for p in plugins {
        let meta = p.meta();
        meta.id.hash(&mut hasher);
        config.is_enabled(meta.id, meta.required).hash(&mut hasher);
        is_plugin_favorite(config, meta.id).hash(&mut hasher);
        config
            .plugins
            .get(meta.id)
            .is_some_and(|e| e.settings.keys().any(|k| k != "isFavorite"))
            .hash(&mut hasher);
    }
    hasher.finish()
}

fn filter_key(filter: PluginFilter) -> u8 {
    match filter {
        PluginFilter::All => 0,
        PluginFilter::Favorites => 1,
        PluginFilter::Enabled => 2,
        PluginFilter::Disabled => 3,
    }
}

fn tag_filter_key(tag_filter: PluginTagFilter) -> u8 {
    match tag_filter {
        PluginTagFilter::All => 0,
        PluginTagFilter::HasSettings => 1,
        PluginTagFilter::Required => 2,
        PluginTagFilter::Optional => 3,
        PluginTagFilter::Modified => 4,
    }
}

fn cached_filtered_plugin_indices(
    plugins: &[Box<dyn pv_core::Plugin>],
    config_snap: &pv_core::Config,
    filter: PluginFilter,
    tag_filter: PluginTagFilter,
    search_query_lower: &str,
) -> (Vec<(usize, bool, bool)>, Vec<(usize, bool, bool)>) {
    let f_key = filter_key(filter);
    let t_key = tag_filter_key(tag_filter);
    let state_hash = hash_plugin_state(plugins, config_snap);
    if let Ok(guard) = PLUGIN_FILTER_CACHE.lock() {
        if let Some(c) = guard.as_ref() {
            if c.plugin_count == plugins.len()
                && c.filter == f_key
                && c.tag_filter == t_key
                && c.state_hash == state_hash
                && c.query == search_query_lower
            {
                return (c.optional.clone(), c.required.clone());
            }
        }
    }

    let mut optional_entries = Vec::new();
    let mut required_entries = Vec::new();
    for (idx, plugin) in plugins.iter().enumerate() {
        let meta = plugin.meta();
        let enabled = config_snap.is_enabled(meta.id, meta.required);
        let is_fav = is_plugin_favorite(config_snap, meta.id);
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
        if !plugin_matches_query(meta, search_query_lower) {
            continue;
        }
        let disp_name = pv_plugins::i18n::plugin_name(meta.id, meta.name);
        if meta.required {
            required_entries.push((is_fav, disp_name, idx, enabled));
        } else {
            optional_entries.push((is_fav, disp_name, idx, enabled));
        }
    }
    optional_entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    required_entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));

    let optional: Vec<(usize, bool, bool)> = optional_entries
        .into_iter()
        .map(|(is_fav, _, idx, enabled)| (idx, is_fav, enabled))
        .collect();
    let required: Vec<(usize, bool, bool)> = required_entries
        .into_iter()
        .map(|(is_fav, _, idx, enabled)| (idx, is_fav, enabled))
        .collect();

    if let Ok(mut guard) = PLUGIN_FILTER_CACHE.lock() {
        *guard = Some(PluginFilterCache {
            query: search_query_lower.to_string(),
            filter: f_key,
            tag_filter: t_key,
            plugin_count: plugins.len(),
            state_hash,
            optional: optional.clone(),
            required: required.clone(),
        });
    }
    (optional, required)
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
                    label_text_bold(b, crate::embedded::i18n::tr_restart_required(), 16.0, TEXT_PRIMARY),
                    label_text(
                        b,
                        crate::embedded::i18n::tr_restart_required_desc(),
                        13.5,
                        TEXT_PRIMARY,
                    ),
                    build_styled_button(
                        b,
                        crate::embedded::i18n::tr_restart(),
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
                    label_text_bold(b, crate::embedded::i18n::tr_plugin_management(), 16.0, TEXT_PRIMARY),
                    label_text(
                        b,
                        crate::embedded::i18n::tr_plugin_mgmt_tip1(),
                        13.5,
                        TEXT_PRIMARY,
                    ),
                    label_text(
                        b,
                        crate::embedded::i18n::tr_plugin_mgmt_tip2(),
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
                label_text_semibold(b, crate::embedded::i18n::tr_manage_ui_elements(), 14.0, TEXT_PRIMARY),
                label_text(
                    b,
                    crate::embedded::i18n::tr_manage_ui_elements_desc(),
                    12.0,
                    TEXT_MUTED,
                ),
            ],
        );
        let mut card_children = vec![left];
        if let Some(arrow) = b.icon("icons/ChevronSmallRight.svg", 22.0, TEXT_MUTED) {
            card_children.push(arrow);
        }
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
            card_children,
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
                label_text(b, crate::embedded::i18n::tr_search_plugins(), 14.0, TEXT_MUTED)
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
            let clear_children =
                b.icon("icons/XSmall.svg", 16.0, TEXT_MUTED).into_iter().collect();
            search_children.push(b.div_box(
                Some(false),
                Some(&clear_st),
                Some((KEY_PLUGIN_SEARCH_CLEAR, "pv_plugin_search_clear")),
                clear_children,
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
        select_st.width = Some(Length::Fraction(1.0));
        select_st.pointer = true;
        let mut select_children = vec![label_text(b, filter.label(), 13.5, TEXT_PRIMARY)];
        if let Some(ic) = b.icon(
            if dropdown_open {
                "icons/ChevronSmallUp.svg"
            } else {
                "icons/ChevronSmallDown.svg"
            },
            18.0,
            TEXT_MUTED,
        ) {
            select_children.push(ic);
        }
        let select_box = b.div_box(
            Some(false),
            Some(&select_st),
            Some((KEY_FILTER_DROPDOWN_TOGGLE, "pv_filter_select")),
            select_children,
        );

        let mut left_items = vec![select_box];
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
                let mut row_items = vec![label_text(b, opt.label(), 13.0, TEXT_PRIMARY)];
                if active {
                    if let Some(ic) = b.icon("icons/CheckmarkSmallBold.svg", 16.0, BG_ACCENT) {
                        row_items.push(ic);
                    }
                }
                menu_items.push(b.div_box(
                    Some(false),
                    Some(&item_st),
                    Some((key, elem_id)),
                    row_items,
                ));
            }
            let full_h = 8.0 + 4.0 * 34.0 + 3.0 * 2.0 + 2.0;
            let mut menu_st = Style::column();
            menu_st.padding = Some([4.0, 4.0, 4.0, 4.0]);
            menu_st.gap = Some(2.0);
            menu_st.radius = Some(8.0);
            menu_st.background = Some(BG_MODAL);
            menu_st.border = Some((1.0, BORDER_SUBTLE));
            menu_st.width = Some(Length::Fraction(1.0));
            if filter_dd_prog < 0.999 {
                menu_st.clip = true;
                menu_st.height = Some(Length::Px(full_h * filter_dd_prog));
                menu_st.opacity = Some(filter_dd_prog);
            }
            left_items.push(b.div_box(Some(true), Some(&menu_st), None, menu_items));
        }

        let mut left_col_st = Style::column();
        left_col_st.gap = Some(4.0);
        left_col_st.grow = Some(1.0);
        left_col_st.shrink = Some(1.0);
        left_col_st.width = Some(Length::Fraction(0.5));
        left_col_st.min_width = Some(Length::Px(0.0));
        let left_col = b.div_box(Some(true), Some(&left_col_st), None, left_items);

        // Right half: interactive Tag Filter dropdown ("Filter by Tags ▾").
        let mut tags_box_st = Style::row();
        tags_box_st.align = Some(ALIGN_CENTER);
        tags_box_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        tags_box_st.height = Some(Length::Px(40.0));
        tags_box_st.padding = Some([0.0, 12.0, 0.0, 12.0]);
        tags_box_st.radius = Some(8.0);
        tags_box_st.background = Some(BG_INPUT);
        tags_box_st.border = Some((1.0, if tag_dropdown_open { BG_ACCENT } else { BORDER_SUBTLE }));
        tags_box_st.width = Some(Length::Fraction(1.0));
        tags_box_st.pointer = true;
        let mut tags_children = vec![label_text(
            b,
            tag_filter.label(),
            13.5,
            if tag_filter == PluginTagFilter::All {
                TEXT_MUTED
            } else {
                TEXT_PRIMARY
            },
        )];
        if let Some(ic) = b.icon(
            if tag_dropdown_open {
                "icons/ChevronSmallUp.svg"
            } else {
                "icons/ChevronSmallDown.svg"
            },
            18.0,
            TEXT_MUTED,
        ) {
            tags_children.push(ic);
        }
        let tags_box = b.div_box(
            Some(false),
            Some(&tags_box_st),
            Some((KEY_FILTER_TAGS_TOGGLE, "pv_filter_tags")),
            tags_children,
        );

        let mut right_items = vec![tags_box];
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
                let mut row_items = vec![label_text(b, opt.label(), 13.0, TEXT_PRIMARY)];
                if active {
                    if let Some(ic) = b.icon("icons/CheckmarkSmallBold.svg", 16.0, BG_ACCENT) {
                        row_items.push(ic);
                    }
                }
                menu_items.push(b.div_box(
                    Some(false),
                    Some(&item_st),
                    Some((key, elem_id)),
                    row_items,
                ));
            }
            let full_h = 8.0 + 5.0 * 34.0 + 4.0 * 2.0 + 2.0;
            let mut menu_st = Style::column();
            menu_st.padding = Some([4.0, 4.0, 4.0, 4.0]);
            menu_st.gap = Some(2.0);
            menu_st.radius = Some(8.0);
            menu_st.background = Some(BG_MODAL);
            menu_st.border = Some((1.0, BORDER_SUBTLE));
            menu_st.width = Some(Length::Fraction(1.0));
            if tag_dd_prog < 0.999 {
                menu_st.clip = true;
                menu_st.height = Some(Length::Px(full_h * tag_dd_prog));
                menu_st.opacity = Some(tag_dd_prog);
            }
            right_items.push(b.div_box(Some(true), Some(&menu_st), None, menu_items));
        }

        let mut right_col_st = Style::column();
        right_col_st.gap = Some(4.0);
        right_col_st.grow = Some(1.0);
        right_col_st.shrink = Some(1.0);
        right_col_st.width = Some(Length::Fraction(0.5));
        right_col_st.min_width = Some(Length::Px(0.0));
        let right_col = b.div_box(Some(true), Some(&right_col_st), None, right_items);

        let mut ctrl_row_st = Style::row();
        ctrl_row_st.gap = Some(10.0);
        ctrl_row_st.width = Some(Length::Fraction(1.0));
        let ctrl_row =
            b.div_box(Some(false), Some(&ctrl_row_st), None, vec![left_col, right_col]);

        let sec_items = vec![
            label_text_bold(b, crate::embedded::i18n::tr_filters(), 16.0, TEXT_PRIMARY),
            search_box,
            ctrl_row,
        ];

        let mut sec_st = Style::column();
        sec_st.gap = Some(8.0);
        sec_st.padding = Some([4.0, 0.0, 4.0, 0.0]);
        b.div_box(Some(true), Some(&sec_st), None, sec_items)
    };

    // 4. Split plugins into optional & required, sorted alphabetically like upstream index.tsx
    //    with favorites floated to the top. Reuse the cached sorted indices when inputs
    //    (query, filter, tag_filter, plugin count, config version) have not changed.
    let (optional_order, required_order) = cached_filtered_plugin_indices(
        plugins,
        &config_snap,
        filter,
        tag_filter,
        &search_query_lower,
    );

    let optional_cards: Vec<AnySlot> = optional_order
        .into_iter()
        .map(|(idx, is_fav, enabled)| {
            build_plugin_card(b, idx, plugins[idx].as_ref(), enabled, false, is_fav)
        })
        .collect();
    let required_cards: Vec<AnySlot> = required_order
        .into_iter()
        .map(|(idx, is_fav, enabled)| {
            build_plugin_card(b, idx, plugins[idx].as_ref(), enabled, true, is_fav)
        })
        .collect();

    let mut top_cards_st = Style::column();
    top_cards_st.gap = Some(8.0);
    top_cards_st.width = Some(Length::Fraction(1.0));
    let top_cards = b.div_box(Some(true), Some(&top_cards_st), None, vec![info_card, ui_elements_card]);

    let mut children = vec![
        top_cards,
        filter_section,
        label_text_bold(b, crate::embedded::i18n::tr_page_label(crate::embedded::selection::VencordPage::Plugins.number()), 16.0, TEXT_PRIMARY),
    ];
    if optional_cards.is_empty() {
        children.push(label_text(
            b,
            crate::embedded::i18n::tr_no_plugins_match(),
            13.5,
            TEXT_MUTED,
        ));
    } else {
        children.extend(build_plugin_grid_rows(b, optional_cards));
    }

    // 5. Divider + Required Plugins section matching upstream.
    children.push(build_divider(b));
    children.push(label_text_bold(b, crate::embedded::i18n::tr_required_plugins(), 16.0, TEXT_PRIMARY));
    if required_cards.is_empty() {
        children.push(label_text(
            b,
            crate::embedded::i18n::tr_no_plugins_match(),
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

