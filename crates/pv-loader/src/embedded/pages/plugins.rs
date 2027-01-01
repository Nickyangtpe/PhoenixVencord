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
    styled_text, truncate_card_desc, PluginFilter, PluginTagFilter, bg_accent, bg_card,
    bg_card_alt, bg_input, bg_modal, bg_pill, bg_surface, bg_warn, bg_warn_btn, border_subtle,
    border_warn, FILTER_DROPDOWN_OPEN, PLUGINS_EST_MAX_SCROLL_PX, PLUGINS_LIST_EXPANDED,
    PLUGINS_SB_DRAGGING, PLUGINS_SCROLL_RATIO_MILLI, PLUGINS_SHOW_SCROLLBAR, PLUGIN_SEARCH_FOCUSED,
    RESTART_REQUIRED,
    SHOW_PLUGIN_TAGS, SHOW_VERIFIED_BADGES, TAG_DROPDOWN_OPEN, text_favorite, text_muted,
    text_primary,
};

use crate::win32::{ease_out_cubic, now_ms};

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
static PLUGINS_EXPAND_ANIM: Mutex<DropdownAnimState> = Mutex::new(DropdownAnimState::closed());

fn expand_anim_step(open: bool) -> f32 {
    let target = if open { 1.0 } else { 0.0 };
    let Ok(mut st) = PLUGINS_EXPAND_ANIM.lock() else {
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
    let raw = (elapsed / 260.0).clamp(0.0, 1.0);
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

unsafe fn build_plugin_card_inner(
    b: &Builders,
    idx: usize,
    plugin: &dyn pv_core::Plugin,
    enabled: bool,
    is_required: bool,
    is_favorite: bool,
    width_fraction: f32,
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
    let title_color = if is_required { text_muted() } else { text_primary() };
    let p_name = pv_plugins::i18n::plugin_name(meta.id, meta.name);
    let p_desc = pv_plugins::i18n::plugin_desc(meta.id, meta.description);
    let mut name_items = vec![label_text_bold(b, p_name, 14.5, title_color)];
    if is_favorite {
        if let Some(ic) = b.icon("icons/Star.svg", 14.0, text_favorite()) {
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
    let info_children = b.icon(icon_path, 20.0, text_muted()).into_iter().collect();
    let info_btn = b.div_box(
        Some(false),
        Some(&info_btn_st),
        Some((KEY_PLUGIN_SELECT_BASE + idx as u64, p_name)),
        info_children,
    );

    let sw = b.switch_only(p_name, enabled, KEY_PLUGIN_TOGGLE_BASE + idx as u64);

    let mut right_items: Vec<AnySlot> = Vec::new();
    let (_, tags, _) = plugin_upstream_meta(meta.id);
    if SHOW_PLUGIN_TAGS.load(Ordering::Acquire) {
        for &tag in tags.iter().take(2) {
            right_items.push(build_plugin_tag_pill(b, tag));
        }
    }
    if SHOW_VERIFIED_BADGES.load(Ordering::Acquire) && is_verified_plugin(meta.id) {
        right_items.push(build_verified_badge(b));
    }
    right_items.push(info_btn);
    right_items.push(sw);

    let mut right_st = Style::row();
    right_st.align = Some(ALIGN_CENTER);
    right_st.gap = Some(6.0);
    right_st.shrink = Some(0.0);
    let right = b.div_box(Some(false), Some(&right_st), None, right_items);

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
        Hsla { a: 0.6, ..text_muted() }
    } else {
        text_muted()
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
    let card_children = vec![header, desc];
    card_st.background = Some(if is_required { bg_card_alt() } else { bg_card() });
    card_st.border = Some((
        1.0,
        if enabled && !is_required {
            Hsla { h: 0.65, s: 0.45, l: 0.36, a: 0.55 }
        } else {
            border_subtle()
        },
    ));
    card_st.grow = Some(1.0);
    card_st.shrink = Some(1.0);
    card_st.width = Some(Length::Fraction(width_fraction));
    card_st.min_width = Some(Length::Px(0.0));
    b.div_box(Some(true), Some(&card_st), None, card_children)
}

unsafe fn build_plugin_card(
    b: &Builders,
    idx: usize,
    plugin: &dyn pv_core::Plugin,
    enabled: bool,
    is_required: bool,
    is_favorite: bool,
) -> AnySlot {
    build_plugin_card_inner(b, idx, plugin, enabled, is_required, is_favorite, 0.5)
}

unsafe fn build_plugin_card_soft_blur(
    b: &Builders,
    idx: usize,
    plugin: &dyn pv_core::Plugin,
    enabled: bool,
    is_required: bool,
    is_favorite: bool,
    blur: f32,
) -> AnySlot {
    let s = blur.clamp(0.0, 1.0);
    // Keep the exact same DOM structure, sizes, gaps, icons, and real native
    // switch as `build_plugin_card` so collapsed row 2 and expanded row 2 align
    // pixel-for-pixel with zero shift. A smooth optical veil overlay fades the
    // card cleanly into the surface background without double-vision ghost text.
    let card = build_plugin_card_inner(b, idx, plugin, enabled, is_required, is_favorite, 1.0);
    if s <= 0.02 {
        return card;
    }

    let mut veil_st = Style::default();
    veil_st.inset = Some([Some(0.0), Some(0.0), Some(0.0), Some(0.0)]);
    veil_st.radius = Some(8.0);
    veil_st.background = Some(Hsla {
        h: bg_surface().h,
        s: bg_surface().s,
        l: bg_surface().l,
        a: (0.48 * s).clamp(0.0, 0.52),
    });
    let veil = b.div_box(None, Some(&veil_st), None, Vec::new());

    let mut wrap_st = Style::column();
    wrap_st.grow = Some(1.0);
    wrap_st.shrink = Some(1.0);
    wrap_st.width = Some(Length::Fraction(0.5));
    wrap_st.min_width = Some(Length::Px(0.0));
    wrap_st.radius = Some(8.0);
    wrap_st.clip = true;
    wrap_st.opacity = Some((1.0 - 0.52 * s).clamp(0.45, 1.0));
    b.div_box(Some(true), Some(&wrap_st), None, vec![card, veil])
}

pub(super) fn is_verified_plugin(id: &str) -> bool {
    matches!(
        id,
        "messageLogger"
            | "hideAttachments"
            | "noServerEmojis"
            | "forceOwnerCrown"
            | "silentTyping"
            | "silentMessageToggle"
            | "viewRaw"
    )
}

pub(super) unsafe fn build_plugin_tag_pill(b: &Builders, tag: &str) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.padding = Some([1.5, 5.0, 1.5, 5.0]);
    st.radius = Some(4.0);
    st.background = Some(bg_pill().with_alpha(0.9));
    st.shrink = Some(0.0);
    let label = crate::embedded::i18n::tr_plugin_tag(tag);
    let text_color = text_muted().with_alpha(0.92);
    b.div_box(
        Some(false),
        Some(&st),
        None,
        vec![label_text(b, label, 10.5, text_color)],
    )
}

pub(super) unsafe fn build_verified_badge(b: &Builders) -> AnySlot {
    let mut st = Style::row();
    st.align = Some(ALIGN_CENTER);
    st.gap = Some(4.0);
    st.padding = Some([2.0, 7.0, 2.0, 6.0]);
    st.radius = Some(9999.0);
    let success = super::bg_success();
    st.background = Some(success.with_alpha(0.16));
    st.border = Some((1.0, success.with_alpha(0.55)));
    st.shrink = Some(0.0);
    let mut children = Vec::with_capacity(2);
    if let Some(ic) = b.icon("icons/CircleCheck.svg", 12.0, success) {
        children.push(ic);
    }
    children.push(label_text_bold(
        b,
        crate::embedded::i18n::tr_verified_badge(),
        11.0,
        success,
    ));
    b.div_box(Some(false), Some(&st), None, children)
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
            st.background = Some(bg_warn());
            st.border = Some((1.0, border_warn()));
            b.div_box(
                Some(true),
                Some(&st),
                None,
                vec![
                    label_text_bold(b, crate::embedded::i18n::tr_restart_required(), 16.0, text_primary()),
                    label_text(
                        b,
                        crate::embedded::i18n::tr_restart_required_desc(),
                        13.5,
                        text_primary(),
                    ),
                    build_styled_button(
                        b,
                        crate::embedded::i18n::tr_restart(),
                        KEY_PLUGIN_RESTART_NOTICE,
                        "pv_plugins_restart",
                        bg_warn_btn(),
                    ),
                ],
            )
        } else {
            st.background = Some(bg_card());
            st.border = Some((1.0, border_subtle()));
            let info_children = vec![
                label_text_bold(b, crate::embedded::i18n::tr_plugin_management(), 16.0, text_primary()),
                label_text(
                    b,
                    crate::embedded::i18n::tr_plugin_mgmt_tip1(),
                    13.5,
                    text_primary(),
                ),
                label_text(
                    b,
                    crate::embedded::i18n::tr_plugin_mgmt_tip2(),
                    13.5,
                    text_primary(),
                ),
            ];
            b.div_box(Some(true), Some(&st), None, info_children)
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
                label_text_semibold(b, crate::embedded::i18n::tr_manage_ui_elements(), 14.0, text_primary()),
                label_text(
                    b,
                    crate::embedded::i18n::tr_manage_ui_elements_desc(),
                    12.0,
                    text_muted(),
                ),
            ],
        );
        let mut card_children = Vec::with_capacity(3);
        let mut card_st = Style::row();
        card_st.align = Some(ALIGN_CENTER);
        card_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
        card_st.padding = Some([16.0, 16.0, 16.0, 16.0]);
        card_st.radius = Some(8.0);
        card_st.background = Some(bg_card());
        card_st.border = Some((1.0, border_subtle()));
        card_children.push(left);
        if let Some(arrow) = b.icon("icons/ChevronSmallRight.svg", 22.0, text_muted()) {
            card_children.push(arrow);
        }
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
        search_st.background = Some(bg_input());
        search_st.border = Some((1.0, if search_focused { bg_accent() } else { border_subtle() }));
        search_st.width = Some(Length::Fraction(1.0));
        search_st.pointer = true;
        let search_text = if search_query.is_empty() {
            if search_focused {
                styled_text(b, SharedString::of("|"), 14.0, text_primary())
            } else {
                label_text(b, crate::embedded::i18n::tr_search_plugins(), 14.0, text_muted())
            }
        } else {
            let display = if search_focused {
                format!("{search_query}|")
            } else {
                search_query.clone()
            };
            styled_text(b, SharedString::from_owned(display), 14.0, text_primary())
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
                b.icon("icons/XSmall.svg", 16.0, text_muted()).into_iter().collect();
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
        select_st.background = Some(bg_input());
        select_st.border = Some((1.0, if dropdown_open { bg_accent() } else { border_subtle() }));
        select_st.width = Some(Length::Fraction(1.0));
        select_st.pointer = true;
        let mut select_children = vec![label_text(b, filter.label(), 13.5, text_primary())];
        if let Some(ic) = b.icon(
            if dropdown_open {
                "icons/ChevronSmallUp.svg"
            } else {
                "icons/ChevronSmallDown.svg"
            },
            18.0,
            text_muted(),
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
                    item_st.background = Some(bg_pill());
                }
                let mut row_items = vec![label_text(b, opt.label(), 13.0, text_primary())];
                if active {
                    if let Some(ic) = b.icon("icons/CheckmarkSmallBold.svg", 16.0, bg_accent()) {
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
            menu_st.background = Some(bg_modal());
            menu_st.border = Some((1.0, border_subtle()));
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
        tags_box_st.background = Some(bg_input());
        tags_box_st.border = Some((1.0, if tag_dropdown_open { bg_accent() } else { border_subtle() }));
        tags_box_st.width = Some(Length::Fraction(1.0));
        tags_box_st.pointer = true;
        let mut tags_children = vec![label_text(
            b,
            tag_filter.label(),
            13.5,
            if tag_filter == PluginTagFilter::All {
                text_muted()
            } else {
                text_primary()
            },
        )];
        if let Some(ic) = b.icon(
            if tag_dropdown_open {
                "icons/ChevronSmallUp.svg"
            } else {
                "icons/ChevronSmallDown.svg"
            },
            18.0,
            text_muted(),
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
                    item_st.background = Some(bg_pill());
                }
                let mut row_items = vec![label_text(b, opt.label(), 13.0, text_primary())];
                if active {
                    if let Some(ic) = b.icon("icons/CheckmarkSmallBold.svg", 16.0, bg_accent()) {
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
            menu_st.background = Some(bg_modal());
            menu_st.border = Some((1.0, border_subtle()));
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
            label_text_bold(b, crate::embedded::i18n::tr_filters(), 16.0, text_primary()),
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

    let has_active_filter = !search_query_lower.is_empty()
        || filter != PluginFilter::All
        || tag_filter != PluginTagFilter::All;
    let optional_count = optional_order.len();
    let optional_row_count_pre = optional_count.div_ceil(2);
    let can_collapse = !has_active_filter && optional_row_count_pre > 2;
    let expanded = if can_collapse {
        PLUGINS_LIST_EXPANDED.load(Ordering::Acquire)
    } else {
        true
    };
    let expand_prog = if can_collapse {
        expand_anim_step(expanded)
    } else {
        1.0
    };
    let fade_alpha = (1.0 - expand_prog).clamp(0.0, 1.0);

    // Exact scrollable range for the bounded plugin list viewport so the
    // custom Blurple scrollbar thumb stays 1:1 locked with real wheel scrolling and dragging.
    let full_optional_h = if optional_row_count_pre == 0 {
        0.0
    } else {
        (optional_row_count_pre as f32) * 136.0 - 16.0 + 8.0
    };
    let list_scrolls = (!can_collapse || (expanded && expand_prog >= 0.999))
        && full_optional_h > SB_LIST_HEIGHT + 8.0;
    let est_max_scroll = (full_optional_h - SB_LIST_HEIGHT).max(0.0).round() as u32;
    PLUGINS_EST_MAX_SCROLL_PX.store(est_max_scroll, Ordering::Release);
    PLUGINS_SHOW_SCROLLBAR.store(list_scrolls, Ordering::Release);

    // Only build GPUI card slots for the rows that are actually mounted in the
    // current state (collapsed / animating / windowed scroll) so scrolling never
    // wastes 40+ ms constructing off-screen plugin cards.
    let (card_start, card_end, scroll_offset_px, top_pad, bottom_pad) = if optional_count == 0 {
        (0, 0, 0.0, 0.0, 0.0)
    } else if can_collapse && expand_prog < 0.999 {
        let collapsed_h = 248.0_f32;
        let target_h = full_optional_h.min(SB_LIST_HEIGHT);
        let cur_h = collapsed_h + (target_h - collapsed_h) * expand_prog;
        let max_vis_rows = (((cur_h + 16.0) / 116.0).ceil() as usize + 1).max(2);
        let end = (max_vis_rows * 2).min(optional_count);
        (0, end, 0.0, 0.0, 0.0)
    } else if list_scrolls {
        let scroll_px = plugins_scroll_display_offset_px(est_max_scroll as f32);
        const ROW_STRIDE_PX: f32 = 136.0;
        let first_vis = ((scroll_px / ROW_STRIDE_PX).floor() as isize - 1)
            .clamp(0, optional_row_count_pre as isize) as usize;
        let last_vis = (((scroll_px + SB_LIST_HEIGHT) / ROW_STRIDE_PX).ceil() as usize + 1)
            .min(optional_row_count_pre);
        let top_p = (first_vis as f32) * ROW_STRIDE_PX;
        let bot_p = (optional_row_count_pre.saturating_sub(last_vis) as f32) * ROW_STRIDE_PX;
        let start = (first_vis * 2).min(optional_count);
        let end = (last_vis * 2).min(optional_count);
        (start, end, scroll_px, top_p, bot_p)
    } else {
        (0, optional_count, 0.0, 0.0, 0.0)
    };

    let optional_cards: Vec<AnySlot> = optional_order[card_start..card_end]
        .iter()
        .enumerate()
        .map(|(rel_pos, &(idx, is_fav, enabled))| {
            let pos = card_start + rel_pos;
            if can_collapse && fade_alpha > 0.02 && (pos == 2 || pos == 3) {
                build_plugin_card_soft_blur(
                    b,
                    idx,
                    plugins[idx].as_ref(),
                    enabled,
                    false,
                    is_fav,
                    fade_alpha,
                )
            } else {
                build_plugin_card(b, idx, plugins[idx].as_ref(), enabled, false, is_fav)
            }
        })
        .collect();
    let required_cards: Vec<AnySlot> = required_order
        .into_iter()
        .map(|(idx, is_fav, enabled)| {
            build_plugin_card(b, idx, plugins[idx].as_ref(), enabled, true, is_fav)
        })
        .collect();
    let optional_rows = build_plugin_grid_rows(b, optional_cards);

    let mut top_cards_st = Style::column();
    top_cards_st.gap = Some(8.0);
    top_cards_st.width = Some(Length::Fraction(1.0));
    let top_cards = b.div_box(Some(true), Some(&top_cards_st), None, vec![info_card, ui_elements_card]);

    let mut children = vec![
        top_cards,
        filter_section,
        label_text_bold(
            b,
            crate::embedded::i18n::tr_page_label(crate::embedded::selection::VencordPage::Plugins.number()),
            16.0,
            text_primary(),
        ),
    ];

    let sb_gutter = if can_collapse || list_scrolls {
        // Reserve identical right-side gutter whether collapsed, animating, or
        // expanded so plugin cards never snap wider at the end of collapse.
        SB_HIT_W + 8.0 + 4.0
    } else {
        0.0
    };

    if optional_rows.is_empty() {
        children.push(label_text(
            b,
            crate::embedded::i18n::tr_no_plugins_match(),
            13.5,
            text_muted(),
        ));
    } else if can_collapse && expand_prog < 0.999 {
        let collapsed_h = 248.0_f32;
        let target_h = full_optional_h.min(SB_LIST_HEIGHT);
        let cur_h = collapsed_h + (target_h - collapsed_h) * expand_prog;

        let mut grid_col_st = Style::column();
        grid_col_st.gap = Some(16.0);
        grid_col_st.width = Some(Length::Fraction(1.0));
        if sb_gutter > 0.0 {
            grid_col_st.padding = Some([0.0, sb_gutter, 0.0, 0.0]);
        }
        let grid_col = b.div_box(Some(true), Some(&grid_col_st), None, optional_rows);

        let mut clip_st = Style::column();
        clip_st.width = Some(Length::Fraction(1.0));
        clip_st.max_height = Some(Length::Px(cur_h));
        clip_st.clip = true;

        let mut wrap_items = vec![grid_col];
        if fade_alpha > 0.02 {
            // Smooth optical dissolve over the soft-focus 2nd row (24 thin bands
            // = 120px) following Perlin's C2 quintic smootherstep straight into
            // `bg_surface()` for a silky, artifact-free frosted fade.
            const STEPS: usize = 24;
            let mut band_nodes = Vec::with_capacity(STEPS);
            for i in 0..STEPS {
                let t = (i as f32 + 0.5) / (STEPS as f32);
                let smoother = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
                let base_a = (smoother * 0.995).clamp(0.0, 1.0);
                let col = Hsla {
                    h: bg_surface().h,
                    s: bg_surface().s,
                    l: bg_surface().l,
                    a: (base_a * fade_alpha).clamp(0.0, 1.0),
                };
                let mut bst = Style::default();
                bst.width = Some(Length::Fraction(1.0));
                bst.height = Some(Length::Px(5.0));
                bst.background = Some(col);
                band_nodes.push(b.div_box(None, Some(&bst), None, Vec::new()));
            }
            let mut fade_st = Style::column();
            fade_st.inset = Some([None, Some(0.0), Some(0.0), Some(0.0)]);
            fade_st.width = Some(Length::Fraction(1.0));
            wrap_items.push(b.div_box(Some(true), Some(&fade_st), None, band_nodes));
        }
        children.push(b.div_box(Some(true), Some(&clip_st), None, wrap_items));
    } else if list_scrolls {
        // Dedicated plugin list viewport with exponential smoothing, Blurple
        // scrollbar, and lazy row windowing so GPUI only constructs and lays
        // out visible cards per scroll frame.
        let display_ratio = if est_max_scroll > 0 {
            (scroll_offset_px / est_max_scroll as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let mut grid_col_st = Style::column();
        grid_col_st.gap = Some(16.0);
        grid_col_st.width = Some(Length::Fraction(1.0));
        grid_col_st.padding = Some([top_pad, 4.0, 8.0 + bottom_pad, 0.0]);
        grid_col_st.inset = Some([Some(-scroll_offset_px), Some(0.0), None, Some(0.0)]);
        let grid_col = b.div_box(Some(true), Some(&grid_col_st), None, optional_rows);

        let mut viewport_st = Style::column();
        viewport_st.grow = Some(1.0);
        viewport_st.shrink = Some(1.0);
        viewport_st.min_width = Some(Length::Px(0.0));
        viewport_st.height = Some(Length::Px(SB_LIST_HEIGHT));
        viewport_st.max_height = Some(Length::Px(SB_LIST_HEIGHT));
        viewport_st.min_height = Some(Length::Px(0.0));
        viewport_st.clip = true;
        let viewport = b.div_box(Some(true), Some(&viewport_st), None, vec![grid_col]);

        let sb_rail = build_plugins_scrollbar_overlay(b, display_ratio);
        let mut list_row_st = Style::row();
        list_row_st.align = Some(ALIGN_CENTER);
        list_row_st.gap = Some(8.0);
        list_row_st.width = Some(Length::Fraction(1.0));
        list_row_st.height = Some(Length::Px(SB_LIST_HEIGHT));
        children.push(b.div_box(Some(false), Some(&list_row_st), None, vec![viewport, sb_rail]));
    } else {
        let mut grid_col_st = Style::column();
        grid_col_st.gap = Some(16.0);
        grid_col_st.width = Some(Length::Fraction(1.0));
        if sb_gutter > 0.0 {
            grid_col_st.padding = Some([0.0, sb_gutter, 0.0, 0.0]);
        }
        children.push(b.div_box(Some(true), Some(&grid_col_st), None, optional_rows));
    }

    if can_collapse {
        let arrow_icon = if expanded {
            "icons/ChevronSmallUp.svg"
        } else {
            "icons/ChevronSmallDown.svg"
        };
        let mut btn_children = Vec::with_capacity(2);
        if let Some(ic) = b.icon(arrow_icon, 16.0, text_primary()) {
            btn_children.push(ic);
        }
        let btn_text = if expanded {
            crate::embedded::i18n::tr_collapse_plugins().to_string()
        } else {
            crate::embedded::i18n::tr_expand_plugins(optional_count)
        };
        btn_children.push(styled_text(b, SharedString::from_owned(btn_text), 13.0, text_primary()));

        // Modern Discord-native rounded button: neutral elevated surface + hairline border.
        let mut btn_st = Style::row();
        btn_st.align = Some(ALIGN_CENTER);
        btn_st.justify = Some(JUSTIFY_CENTER);
        btn_st.gap = Some(6.0);
        btn_st.padding = Some([8.0, 20.0, 8.0, 16.0]);
        btn_st.radius = Some(8.0);
        btn_st.background = Some(Hsla {
            h: 0.63,
            s: 0.06,
            l: 0.20,
            a: 1.0,
        });
        btn_st.border = Some((
            1.0,
            Hsla {
                h: 0.62,
                s: 0.06,
                l: 0.34,
                a: 0.42,
            },
        ));
        btn_st.pointer = true;
        let expand_btn = b.div_box(
            Some(false),
            Some(&btn_st),
            Some((KEY_PLUGINS_EXPAND_TOGGLE, "pv_plugins_expand_toggle")),
            btn_children,
        );

        let mut line_st = Style::default();
        line_st.grow = Some(1.0);
        line_st.height = Some(Length::Px(1.0));
        line_st.background = Some(border_subtle());
        let left_line = b.div_box(None, Some(&line_st), None, Vec::new());
        let right_line = b.div_box(None, Some(&line_st), None, Vec::new());

        let mut bar_st = Style::row();
        bar_st.align = Some(ALIGN_CENTER);
        bar_st.justify = Some(JUSTIFY_CENTER);
        bar_st.gap = Some(12.0);
        bar_st.width = Some(Length::Fraction(1.0));
        bar_st.padding = Some([6.0, 0.0, 4.0, 0.0]);
        children.push(b.div_box(Some(false), Some(&bar_st), None, vec![left_line, expand_btn, right_line]));
    }

    // 5. Divider + Required Plugins section (always visible, outside collapse).
    // When `can_collapse` is true, the expand/collapse bar above already serves as the divider.
    let show_required = true;
    if show_required {
        if !can_collapse {
            children.push(build_divider(b));
        }
        children.push(label_text_bold(
            b,
            crate::embedded::i18n::tr_required_plugins(),
            16.0,
            text_primary(),
        ));
        if required_cards.is_empty() {
            children.push(label_text(
                b,
                crate::embedded::i18n::tr_no_plugins_match(),
                13.5,
                text_muted(),
            ));
        } else {
            children.extend(build_plugin_grid_rows(b, required_cards));
        }
    }

    // 6. Bottom display toggles (both default off): normal tags above verified badges.
    if show_required {
        children.push(build_divider(b));
    }

    let show_tags = SHOW_PLUGIN_TAGS.load(Ordering::Acquire);
    let mut tags_left_st = Style::column();
    tags_left_st.gap = Some(2.0);
    tags_left_st.grow = Some(1.0);
    tags_left_st.min_width = Some(Length::Px(0.0));
    let tags_left = b.div_box(
        Some(true),
        Some(&tags_left_st),
        None,
        vec![
            label_text_semibold(b, crate::embedded::i18n::tr_show_plugin_tags(), 14.0, text_primary()),
            label_text(b, crate::embedded::i18n::tr_show_plugin_tags_desc(), 12.0, text_muted()),
        ],
    );
    let tags_sw = b.switch_only(
        crate::embedded::i18n::tr_show_plugin_tags(),
        show_tags,
        KEY_PLUGINS_SHOW_TAGS_TOGGLE,
    );
    let mut tags_card_st = Style::row();
    tags_card_st.align = Some(ALIGN_CENTER);
    tags_card_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    tags_card_st.gap = Some(12.0);
    tags_card_st.padding = Some([14.0, 16.0, 14.0, 16.0]);
    tags_card_st.radius = Some(8.0);
    tags_card_st.background = Some(bg_card());
    tags_card_st.border = Some((1.0, border_subtle()));
    tags_card_st.width = Some(Length::Fraction(1.0));
    children.push(b.div_box(
        Some(false),
        Some(&tags_card_st),
        None,
        vec![tags_left, tags_sw],
    ));

    let show_verified = SHOW_VERIFIED_BADGES.load(Ordering::Acquire);
    let mut verified_left_st = Style::column();
    verified_left_st.gap = Some(2.0);
    verified_left_st.grow = Some(1.0);
    verified_left_st.min_width = Some(Length::Px(0.0));
    let verified_left = b.div_box(
        Some(true),
        Some(&verified_left_st),
        None,
        vec![
            label_text_semibold(b, crate::embedded::i18n::tr_show_verified_badges(), 14.0, text_primary()),
            label_text(b, crate::embedded::i18n::tr_show_verified_badges_desc(), 12.0, text_muted()),
        ],
    );
    let verified_sw = b.switch_only(
        crate::embedded::i18n::tr_show_verified_badges(),
        show_verified,
        KEY_PLUGINS_SHOW_VERIFIED_TOGGLE,
    );
    let mut verified_card_st = Style::row();
    verified_card_st.align = Some(ALIGN_CENTER);
    verified_card_st.justify = Some(JUSTIFY_SPACE_BETWEEN);
    verified_card_st.gap = Some(12.0);
    verified_card_st.padding = Some([14.0, 16.0, 14.0, 16.0]);
    verified_card_st.radius = Some(8.0);
    verified_card_st.background = Some(bg_card());
    verified_card_st.border = Some((1.0, border_subtle()));
    verified_card_st.width = Some(Length::Fraction(1.0));
    children.push(b.div_box(
        Some(false),
        Some(&verified_card_st),
        None,
        vec![verified_left, verified_sw],
    ));

    let mut col_st = Style::column();
    col_st.gap = Some(16.0);
    b.div_box(Some(true), Some(&col_st), None, children)
}

pub(super) const SB_LIST_HEIGHT: f32 = 640.0;
pub(super) const SB_TRACK_H: f32 = 300.0;
pub(super) const SB_THUMB_H: f32 = 46.0;
pub(super) const SB_TRACK_W: f32 = 4.0;
pub(super) const SB_THUMB_W: f32 = 10.0;
pub(super) const SB_HIT_W: f32 = 24.0;

/// Critically-damped exponential scroll smoother driven on the UI timer.
/// Uses closed-form exponential decay (zero velocity oscillation / zero end
/// jitter, frame-rate independent) while dragging stays locked 1:1.
fn plugins_scroll_display_offset_px(max_scroll_px: f32) -> f32 {
    struct ScrollSmoothState {
        cur_px: f32,
        initialized: bool,
        last_at: std::time::Instant,
    }
    static SMOOTH: std::sync::OnceLock<std::sync::Mutex<ScrollSmoothState>> =
        std::sync::OnceLock::new();
    let target_ratio =
        (PLUGINS_SCROLL_RATIO_MILLI.load(Ordering::Acquire) as f32 / 1000.0).clamp(0.0, 1.0);
    let target_px = target_ratio * max_scroll_px;
    let lock = SMOOTH.get_or_init(|| {
        std::sync::Mutex::new(ScrollSmoothState {
            cur_px: target_px,
            initialized: false,
            last_at: std::time::Instant::now(),
        })
    });
    if PLUGINS_SB_DRAGGING.load(Ordering::Acquire) {
        if let Ok(mut st) = lock.lock() {
            st.cur_px = target_px;
            st.initialized = true;
            st.last_at = std::time::Instant::now();
        }
        return target_px;
    }
    let mut need_tick = false;
    let cur_px = lock
        .lock()
        .map(|mut st| {
            let now = std::time::Instant::now();
            if !st.initialized {
                st.cur_px = target_px;
                st.initialized = true;
                st.last_at = now;
                return target_px;
            }
            let dt = now.duration_since(st.last_at).as_secs_f32().clamp(0.001, 0.05);
            st.last_at = now;
            let diff = target_px - st.cur_px;
            if diff.abs() <= 0.5 {
                st.cur_px = target_px;
            } else {
                // Exponential decay (`RATE = 18.0`): brisk, monotonic, zero jitter.
                const RATE: f32 = 18.0;
                let alpha = 1.0 - (-RATE * dt).exp();
                st.cur_px += diff * alpha;
                if (target_px - st.cur_px).abs() > 0.5 {
                    need_tick = true;
                } else {
                    st.cur_px = target_px;
                }
            }
            st.cur_px
        })
        .unwrap_or(target_px);
    if need_tick {
        crate::embedded::gpui::request_anim_frame();
    }
    cur_px.round()
}

pub(super) unsafe fn build_plugins_scrollbar_overlay(b: &Builders, ratio: f32) -> AnySlot {
    let ratio = ratio.clamp(0.0, 1.0);
    let dragging = PLUGINS_SB_DRAGGING.load(Ordering::Acquire);
    let thumb_top = ratio * (SB_TRACK_H - SB_THUMB_H);

    let mut track_st = Style::default();
    track_st.width = Some(Length::Px(SB_TRACK_W));
    track_st.height = Some(Length::Px(SB_TRACK_H));
    track_st.radius = Some(9999.0);
    track_st.background = Some(border_subtle().with_alpha(0.55));
    let track_x = (SB_HIT_W - SB_TRACK_W) * 0.5;
    track_st.inset = Some([Some(0.0), Some(track_x), None, Some(track_x)]);
    let track = b.div_box(None, Some(&track_st), None, Vec::new());

    // Accent thumb, thicker than the thin track and mounted as a sibling so it is never clipped.
    let mut thumb_st = Style::default();
    thumb_st.width = Some(Length::Px(SB_THUMB_W));
    thumb_st.height = Some(Length::Px(SB_THUMB_H));
    thumb_st.radius = Some(9999.0);
    let accent = bg_accent();
    thumb_st.background = Some(if dragging {
        accent.with_alpha(0.92)
    } else {
        accent
    });
    thumb_st.border = Some((
        1.0,
        accent.with_alpha(if dragging { 0.55 } else { 0.30 }),
    ));
    let thumb_x = (SB_HIT_W - SB_THUMB_W) * 0.5;
    thumb_st.inset = Some([Some(thumb_top), Some(thumb_x), None, Some(thumb_x)]);
    thumb_st.pointer = true;
    let thumb = b.div_box(None, Some(&thumb_st), None, Vec::new());

    let mut segments = Vec::with_capacity(8);
    let seg_h = SB_TRACK_H / 8.0;
    for idx in 0..8u64 {
        let mut seg_st = Style::row();
        seg_st.width = Some(Length::Px(SB_HIT_W));
        seg_st.height = Some(Length::Px(seg_h));
        seg_st.background = Some(Hsla {
            h: 0.62,
            s: 0.0,
            l: 0.5,
            a: 0.005,
        });
        seg_st.pointer = true;
        let elem_id = match idx {
            0 => "pv_plugins_sb_0",
            1 => "pv_plugins_sb_1",
            2 => "pv_plugins_sb_2",
            3 => "pv_plugins_sb_3",
            4 => "pv_plugins_sb_4",
            5 => "pv_plugins_sb_5",
            6 => "pv_plugins_sb_6",
            _ => "pv_plugins_sb_7",
        };
        segments.push(b.div_box_occlude(
            Some(false),
            Some(&seg_st),
            Some((KEY_PLUGINS_SCROLLBAR_STEP_BASE + idx, elem_id)),
            Vec::new(),
        ));
    }

    let mut box_children = Vec::with_capacity(10);
    box_children.push(track);
    box_children.push(thumb);
    box_children.extend(segments);

    let mut box_st = Style::column();
    box_st.align = Some(ALIGN_CENTER);
    box_st.width = Some(Length::Px(SB_HIT_W));
    box_st.height = Some(Length::Px(SB_TRACK_H));
    let bar_box = b.div_box_occlude(Some(true), Some(&box_st), None, box_children);

    // Inline sibling rail right beside pv_plugins_grid_scroll so it scrolls
    // away with the plugin list and never floats beside Required Plugins or toggles.
    let mut wrap_st = Style::column();
    wrap_st.align = Some(ALIGN_CENTER);
    wrap_st.justify = Some(JUSTIFY_CENTER);
    wrap_st.shrink = Some(0.0);
    wrap_st.width = Some(Length::Px(SB_HIT_W));
    wrap_st.height = Some(Length::Px(SB_LIST_HEIGHT));
    b.div_box(Some(true), Some(&wrap_st), None, vec![bar_box])
}

