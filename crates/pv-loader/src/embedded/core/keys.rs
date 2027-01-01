//! Centralized callback key spaces for embedded GPUI pages and modals.
//!
//! Keeping every `KEY_*` constant and its range width in one file prevents
//! accidental collisions across tabs (note: `modal.rs` owns `500..=582`).

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Top-level navigation & general controls (100..=239)
// ---------------------------------------------------------------------------
pub const KEY_TAB_BASE: u64 = 100; // + 1..=12 (1..=9 core + 10..=12 Appearance split pages)
pub const KEY_QUICK_LOG: u64 = 200;
pub const KEY_QUICK_WIN32_UI: u64 = 201;
pub const KEY_QUICK_ANALYTICS: u64 = 202;
pub const KEY_QUICK_BADGE_TRACK: u64 = 203;
pub const KEY_ENABLE_CSS: u64 = 204;
pub const KEY_DONATE_INFO: u64 = 205;
pub const KEY_OPEN_SOURCE: u64 = 206;
pub const KEY_NOTIF_SETTINGS: u64 = 207;
pub const KEY_UPDATER_BUILD_INFO: u64 = 208;
pub const KEY_CLOUD_INFO: u64 = 209;
pub const KEY_FILTER_ALL: u64 = 210;
pub const KEY_FILTER_ENABLED: u64 = 211;
pub const KEY_FILTER_DISABLED: u64 = 212;
pub const KEY_PLUGIN_UI_ELEMENTS: u64 = 213;
pub const KEY_PLUGIN_RESTART_NOTICE: u64 = 214;
pub const KEY_FILTER_DROPDOWN_TOGGLE: u64 = 215;
pub const KEY_FILTER_FAVORITES: u64 = 216;
pub const KEY_PLUGIN_MODAL_CLOSE: u64 = 217;
pub const KEY_PLUGIN_MODAL_FAVORITE: u64 = 218;
pub const KEY_PLUGIN_MODAL_SOURCE: u64 = 219;
pub const KEY_CLEAR_THEME: u64 = 220;
pub const KEY_THEME_TAB_LOCAL: u64 = 221;
pub const KEY_THEME_TAB_ONLINE: u64 = 222;
pub const KEY_OPEN_SETTINGS_DIR: u64 = 223;
pub const KEY_OPEN_THEMES_DIR: u64 = 224;
pub const KEY_RELOAD_THEMES: u64 = 226;
pub const KEY_BACKUP_EXPORT: u64 = 227;
pub const KEY_BACKUP_IMPORT: u64 = 228;
pub const KEY_PLUGIN_SEARCH_FOCUS: u64 = 229;
pub const KEY_PLUGIN_SEARCH_CLEAR: u64 = 230;
pub const KEY_SIDEBAR_CAT_BASE: u64 = 231; // + 0..=1 (Appearance, Other)
pub const KEY_FILTER_TAGS_TOGGLE: u64 = 233;
pub const KEY_FILTER_TAG_BASE: u64 = 234; // + 0..=4 (All, HasSettings, Required, Optional, Modified)
pub const KEY_CLEAR_UNUSED_CACHE: u64 = 239;

// ---------------------------------------------------------------------------
// MCP single controls (240..=299)
// ---------------------------------------------------------------------------
pub const KEY_MCP_TOGGLE_SERVER: u64 = 240;
pub const KEY_MCP_MODE_UI: u64 = 241;
pub const KEY_MCP_MODE_API: u64 = 242;
pub const KEY_MCP_TOGGLE_READONLY: u64 = 243;
pub const KEY_MCP_TOGGLE_APPROVAL: u64 = 244;
pub const KEY_MCP_TOGGLE_AUDIT: u64 = 245;
pub const KEY_MCP_TTL_DEC: u64 = 246;
pub const KEY_MCP_TTL_INC: u64 = 247;
pub const KEY_MCP_PORT_DEC: u64 = 248;
pub const KEY_MCP_PORT_INC: u64 = 249;
pub const KEY_MCP_TEST_QUEUED_APPROVAL: u64 = 250;
pub const KEY_MCP_CLEAR_AUDIT: u64 = 251;
pub const KEY_MCP_PHRASE_FOCUS: u64 = 252;
pub const KEY_MCP_PHRASE_CLEAR: u64 = 253;
pub const KEY_MCP_SUBTAB_OVERVIEW: u64 = 254;
pub const KEY_MCP_SUBTAB_APPROVALS: u64 = 255;
pub const KEY_MCP_SUBTAB_AUDIT: u64 = 256;
pub const KEY_MCP_SUBTAB_TOOLS: u64 = 257;
pub const KEY_MCP_TOOLS_ENABLE_ALL: u64 = 258;
pub const KEY_MCP_TOOLS_DISABLE_ALL: u64 = 259;
pub const KEY_MCP_TOOLS_EXPAND_ALL: u64 = 260;
pub const KEY_MCP_TOOLS_COLLAPSE_ALL: u64 = 261;
pub const KEY_MCP_UI_GROUP_TOGGLE: u64 = 262;
pub const KEY_MCP_UI_GROUP_EXPAND: u64 = 263;
pub const KEY_MCP_SCOPE_USERS_TAB: u64 = 264;
pub const KEY_MCP_SCOPE_CHANNELS_TAB: u64 = 265;
pub const KEY_MCP_SCOPE_GUILDS_TAB: u64 = 266;
pub const KEY_MCP_SCOPE_INPUT_FOCUS: u64 = 267;
pub const KEY_MCP_SCOPE_ADD: u64 = 268;
pub const KEY_MCP_SCOPE_CLEAR_LIST: u64 = 269;
pub const KEY_MCP_API_GROUP_TOGGLE: u64 = 270;
pub const KEY_MCP_API_GROUP_EXPAND: u64 = 271;
pub const KEY_MCP_TOOLS_RESET_DEFAULTS: u64 = 272;

// ---------------------------------------------------------------------------
// Logging page single controls (273..=279)
// ---------------------------------------------------------------------------
pub const KEY_LOG_OPEN_FOLDER: u64 = 273;
pub const KEY_LOG_SHOW_PATH: u64 = 274;
pub const KEY_LOG_RESET: u64 = 275;
pub const KEY_LOG_TOGGLE_ENABLED: u64 = 276;
pub const KEY_LOG_PAYLOADS: u64 = 277;
pub const KEY_LOG_LEVEL_PREV: u64 = 278;
pub const KEY_LOG_LEVEL_NEXT: u64 = 279;

// ---------------------------------------------------------------------------
// MessageLogger dedicated embedded views (280..=299)
// ---------------------------------------------------------------------------
pub const KEY_ML_VIEW_BACK: u64 = 280;
pub const KEY_ML_VIEW_TAB_LOG: u64 = 281;
pub const KEY_ML_VIEW_TAB_HISTORY: u64 = 282;
pub const KEY_ML_LOG_FILTER_ALL: u64 = 283;
pub const KEY_ML_LOG_FILTER_DELETED: u64 = 284;
pub const KEY_ML_LOG_FILTER_EDITED: u64 = 285;
pub const KEY_ML_LOG_CLEAR_ALL: u64 = 286;

// ---------------------------------------------------------------------------
// Notification Settings & Notification Log dedicated views (287..=299, 6600..=6699)
// ---------------------------------------------------------------------------
pub const KEY_NOTIF_VIEW_BACK: u64 = 287;
pub const KEY_NOTIF_VIEW_TAB_SETTINGS: u64 = 288;
pub const KEY_NOTIF_VIEW_TAB_LOG: u64 = 289;
pub const KEY_NOTIF_STYLE_NOT_FOCUSED: u64 = 290;
pub const KEY_NOTIF_STYLE_ALWAYS: u64 = 291;
pub const KEY_NOTIF_STYLE_NEVER: u64 = 292;
pub const KEY_NOTIF_POS_BOTTOM_RIGHT: u64 = 293;
pub const KEY_NOTIF_POS_TOP_RIGHT: u64 = 294;
pub const KEY_NOTIF_TIMEOUT_DEC: u64 = 295;
pub const KEY_NOTIF_TIMEOUT_INC: u64 = 296;
pub const KEY_NOTIF_LIMIT_DEC: u64 = 297;
pub const KEY_NOTIF_LIMIT_INC: u64 = 298;
pub const KEY_NOTIF_TEST_SEND: u64 = 299;
pub const KEY_NOTIF_KIND_INFO_TOGGLE: u64 = 6624;
pub const KEY_NOTIF_KIND_SUCCESS_TOGGLE: u64 = 6625;
pub const KEY_NOTIF_KIND_WARNING_TOGGLE: u64 = 6626;
pub const KEY_NOTIF_KIND_ERROR_TOGGLE: u64 = 6627;

// ---------------------------------------------------------------------------
// Indexed ranges (disjoint; modal.rs reserves 500..=582)
// ---------------------------------------------------------------------------
pub const KEY_THEME_PRESET_BASE: u64 = 300; // + idx (5 base theme presets)
pub const KEY_THEME_ACCENT_BASE: u64 = 310; // + idx (6 accent swatches)
pub const KEY_THEME_CLEAR_ACCENT: u64 = 320;
pub const KEY_THEME_FILE_BASE: u64 = 600; // + idx in list_local_themes()
pub const KEY_MCP_APPROVE_BASE: u64 = 700; // + idx (max 50)
pub const KEY_MCP_DENY_BASE: u64 = 760; // + idx (max 50)
pub const KEY_MCP_CAT_TOGGLE_BASE: u64 = 820; // + cat_idx (max 64)
pub const KEY_MCP_CAT_EXPAND_BASE: u64 = 890; // + cat_idx (max 64)
pub const KEY_PLUGIN_TOGGLE_BASE: u64 = 1000; // + plugin index
pub const KEY_PLUGIN_SELECT_BASE: u64 = 2000; // + plugin index
pub const KEY_SETTING_TOGGLE_BASE: u64 = 3000; // + setting idx for selected plugin
pub const KEY_SETTING_INT_DEC_BASE: u64 = 3200; // + setting idx
pub const KEY_SETTING_INT_INC_BASE: u64 = 3300; // + setting idx
pub const KEY_SETTING_CHOICE_BASE: u64 = 3400; // + setting_idx * 16 + choice_idx (max 32 * 16)
pub const KEY_PLUGIN_ACTION_BASE: u64 = 4000; // + action_idx (max 32)
pub const KEY_SETTING_STR_FOCUS_BASE: u64 = 4100; // + setting_idx (max 64)
pub const KEY_SETTING_STR_CLEAR_BASE: u64 = 4200; // + setting_idx (max 64)
pub const KEY_PLUGIN_MODAL_TOGGLE: u64 = 4300;
pub const KEY_PLUGIN_MODAL_RESET: u64 = 4301;
pub const KEY_MCP_TOOL_TOGGLE_BASE: u64 = 5000; // + tool_idx in catalog (max 400)
pub const KEY_MCP_UI_TOOL_TOGGLE_BASE: u64 = 5500; // + ui_tool_idx (max 64)
pub const KEY_MCP_SCOPE_REM_USER_BASE: u64 = 5600; // + idx (max 64)
pub const KEY_MCP_SCOPE_REM_CHAN_BASE: u64 = 5670; // + idx (max 64)
pub const KEY_MCP_SCOPE_REM_GUILD_BASE: u64 = 5740; // + idx (max 64)
pub const KEY_MCP_API_SRC: u64 = 5810;
pub const KEY_MCP_UI_SUBCAT_EXPAND_BASE: u64 = 5820; // + idx (max 16)
pub const KEY_MCP_UI_SUBCAT_TOGGLE_BASE: u64 = 5840; // + idx (max 16)
pub const KEY_ML_EDIT_HISTORY_BASE: u64 = 5900; // + slot (max 64)
pub const KEY_ML_HOVER_CLEAR_BASE: u64 = 5964; // + slot (max 36)
pub const KEY_ML_HIST_VER_BASE: u64 = 6000; // + version idx (max 32)
pub const KEY_ML_LOG_OPEN_HIST_BASE: u64 = 6050; // + msg idx (max 100)
pub const KEY_ML_LOG_CLEAR_MSG_BASE: u64 = 6150; // + msg idx (max 100)
pub const KEY_ML_HIST_SELECT_MSG_BASE: u64 = 6250; // + msg idx (max 100)
pub const KEY_ML_LOG_OPEN_CHAN_BASE: u64 = 8130; // + msg idx (max 100)
pub const KEY_LOG_CATEGORY_BASE: u64 = 6400; // + category idx (max 32)
pub const KEY_LOG_PLUGIN_BASE: u64 = 6500; // + plugin idx (max 64)
pub const KEY_NOTIF_TIMEOUT_PRESET_BASE: u64 = 6600; // + idx (5 presets)
pub const KEY_NOTIF_LIMIT_PRESET_BASE: u64 = 6610; // + idx (5 presets)
pub const KEY_NOTIF_LOG_CLEAR_ALL: u64 = 6620;
pub const KEY_NOTIF_LOG_FILTER_ALL: u64 = 6621;
pub const KEY_NOTIF_LOG_FILTER_PLUGIN: u64 = 6622;
pub const KEY_NOTIF_LOG_FILTER_SYSTEM: u64 = 6623;
pub const KEY_NOTIF_LOG_DELETE_BASE: u64 = 6650; // + slot idx (max 100)
pub const KEY_PLUGIN_MODAL_WEBSITE: u64 = 4302;
pub const KEY_PLUGIN_EXTRA_SUBVIEW_BASE: u64 = 6760; // + subview id (max 32)
pub const KEY_VENCORD_SUBVIEW_BASE: u64 = 6800; // + subview id (max 16)
pub const KEY_LANG_CYCLE: u64 = 6820;
pub const KEY_LANG_DROPDOWN_TOGGLE: u64 = 6821;
pub const KEY_LANG_OPTION_AUTO: u64 = 6822;
pub const KEY_LANG_OPTION_BASE: u64 = 6823; // + idx (10 langs -> 6823..=6832)
pub const KEY_NOTIF_TOAST_DISMISS_BASE: u64 = 6840; // + slot idx (max 10)
pub const KEY_COMPOSER_SILENT_TYPING_TOGGLE: u64 = 6850;
pub const KEY_COMPOSER_SILENT_MESSAGE_TOGGLE: u64 = 6851;
pub const KEY_COMPOSER_SEND_TIMESTAMPS: u64 = 6852;
pub const KEY_USER_PANEL_GAME_ACTIVITY_TOGGLE: u64 = 6853;
pub const KEY_VIEW_RAW_BACKDROP: u64 = 6860;
pub const KEY_VIEW_RAW_CLOSE: u64 = 6861;
pub const KEY_VIEW_RAW_COPY_JSON: u64 = 6862;
pub const KEY_VIEW_RAW_COPY_ID: u64 = 6863;
pub const KEY_VIEW_RAW_TOGGLE_SORT: u64 = 6864;
pub const KEY_VIEW_RAW_TOGGLE_SENSITIVE: u64 = 6865;
pub const KEY_VIEW_RAW_TOGGLE_MODE: u64 = 6866;
pub const KEY_PLUGINS_EXPAND_TOGGLE: u64 = 6880;
pub const KEY_PLUGINS_SHOW_VERIFIED_TOGGLE: u64 = 6881;
pub const KEY_PLUGINS_SCROLL_TOP: u64 = 6882;
pub const KEY_PLUGINS_SCROLLBAR_STEP_BASE: u64 = 6883; // + 0..=7 (8 segments)
pub const KEY_PLUGINS_SHOW_TAGS_TOGGLE: u64 = 6891;
pub const KEY_THEME_TARGET_BASE: u64 = 6900; // + 0..=7 (8 customizable color targets)
pub const KEY_THEME_PICKER_SWATCH_BASE: u64 = 6910; // + 0..=11 (12 curated swatches)
pub const KEY_THEME_HEX_FOCUS: u64 = 6925;
pub const KEY_THEME_HEX_APPLY: u64 = 6926;
pub const KEY_THEME_HEX_CLEAR: u64 = 6927;
pub const KEY_THEME_RGB_DEC_BASE: u64 = 6930; // + 0..=2 (R, G, B)
pub const KEY_THEME_RGB_INC_BASE: u64 = 6933; // + 0..=2 (R, G, B)
pub const KEY_THEME_RGB_STEP_BASE: u64 = 6940; // + ch * 16 + seg (0..48 -> 6940..=6987)
pub const KEY_THEME_PACK_EXPORT: u64 = 6988; // export current theme + backdrop to .pvtheme package
pub const KEY_THEME_PACK_IMPORT: u64 = 6989; // import a .pvtheme / .pvtheme.zip package
pub const KEY_THEME_PACK_NEW: u64 = 6990; // scaffold editable custom theme folder (manifest.json, theme.css, assets/)
pub const KEY_THEME_PACK_EDIT_CSS: u64 = 6991; // open theme.css inside active custom theme workspace
pub const KEY_THEME_PACK_BUILD: u64 = 6992; // export custom theme workspace folder into .pvtheme
pub const KEY_THEME_PACK_UNPACK: u64 = 6993; // unpack .pvtheme archive into editable workspace folder
// Theme subtabs & visual Studio builder controls (7000..=7099)
pub const KEY_THEME_TAB_COLORS: u64 = 7000;
pub const KEY_THEME_TAB_STUDIO: u64 = 7001;
pub const KEY_THEME_STUDIO_DEC_BASE: u64 = 7010; // + 0..=15 (full CSS visual parameters)
pub const KEY_THEME_STUDIO_INC_BASE: u64 = 7030; // + 0..=15
pub const KEY_THEME_STUDIO_PRESET_BASE: u64 = 7050; // + 0..=7 (8 Studio presets)
pub const KEY_THEME_STUDIO_ACCENT_BASE: u64 = 7060; // + 0..=7 (8 accent swatches)
pub const KEY_THEME_STUDIO_TINT_BASE: u64 = 7070; // + 0..=7 (8 tint swatches)
pub const KEY_THEME_STUDIO_PANEL_BASE: u64 = 7080; // + 0..=7 (8 user panel swatches)
pub const KEY_THEME_STUDIO_OPEN_ASSETS: u64 = 7090;
pub const KEY_THEME_STUDIO_APPLY_PREVIEW: u64 = 7091;
pub const KEY_THEME_STUDIO_RESET: u64 = 7092;
pub const KEY_THEME_STUDIO_BLUR_MODE_BASE: u64 = 7093; // + 0..=3 (Gaussian, Acrylic, Bloom, Off)
// Studio media upload & video backdrop controls (7100..=7149)
pub const KEY_THEME_STUDIO_UPLOAD_MEDIA: u64 = 7100;
pub const KEY_THEME_STUDIO_CLEAR_MEDIA: u64 = 7101;
pub const KEY_THEME_VIDEO_PLAY_PAUSE: u64 = 7102;
pub const KEY_THEME_VIDEO_LOOP_BASE: u64 = 7103; // + 0..=2 (Loop, PingPong, Once)
pub const KEY_THEME_VIDEO_SPEED_DEC: u64 = 7106;
pub const KEY_THEME_VIDEO_SPEED_INC: u64 = 7107;
pub const KEY_THEME_VIDEO_MIRROR: u64 = 7108;
pub const KEY_THEME_VIDEO_GRAYSCALE: u64 = 7109;
pub const KEY_THEME_VIDEO_VIGNETTE_DEC: u64 = 7110;
pub const KEY_THEME_VIDEO_VIGNETTE_INC: u64 = 7111;
pub const KEY_THEME_VIDEO_FPS_BASE: u64 = 7112;     // + 0..=7 (Auto, 15, 24, 30, 60, 120, 144, 240)
pub const KEY_THEME_VIDEO_QUALITY_BASE: u64 = 7120; // + 0..=6 (270p, 360p, 540p, 720p, 1080p, 1440p, 2160p)
pub const KEY_VIDEO_AUDIO_TOGGLE: u64 = 7127;
pub const KEY_VIDEO_AUDIO_VOL_DEC: u64 = 7128;
pub const KEY_VIDEO_AUDIO_VOL_INC: u64 = 7129;
pub const KEY_VIDEO_VC_MODE_BASE: u64 = 7130;     // + 0..=2 (Keep, Mute, Pause)
pub const KEY_VIDEO_OTHER_APP_BASE: u64 = 7133;   // + 0..=2 (Keep, Mute, Pause)
pub const KEY_VIDEO_AUTOPAUSE_BASE: u64 = 7136;   // + 0..=2 (Never, Minimized, Unfocused)
pub const KEY_VIDEO_UNFOCUSED_LOW_FPS: u64 = 7139;
pub const KEY_VIDEO_BG_FIT_BASE: u64 = 7140;      // + 0..=3 (Fill, Contain, Cover, ScaleDown)
pub const KEY_THEME_VIDEO_SEEK_BACK_10S: u64 = 7144;
pub const KEY_THEME_VIDEO_SEEK_FWD_10S: u64 = 7145;
pub const KEY_THEME_VIDEO_TIMELINE_TRACK: u64 = 7146;
pub const KEY_VIDEO_VC_STREAM_PAUSE: u64 = 7147;
// Forced Nitro base themes & custom Nitro gradient (7150..=7249)
pub const KEY_THEME_NITRO_PRESET_BASE: u64 = 7150; // + 0..=23 (24 Discord Nitro presets)
pub const KEY_THEME_NITRO_CUSTOM_APPLY: u64 = 7180;
pub const KEY_THEME_NITRO_CUSTOM_DARK_TOGGLE: u64 = 7181;
pub const KEY_THEME_NITRO_CUSTOM_ANGLE_BASE: u64 = 7182; // + 0..=7 (8 angle presets)
pub const KEY_THEME_NITRO_CUSTOM_INTENSITY_DEC: u64 = 7190;
pub const KEY_THEME_NITRO_CUSTOM_INTENSITY_INC: u64 = 7191;
pub const KEY_THEME_NITRO_CUSTOM_TARGET_C1: u64 = 7192;
pub const KEY_THEME_NITRO_CUSTOM_TARGET_C2: u64 = 7193;
pub const KEY_THEME_NITRO_CLEAR: u64 = 7194;
// Target selector & auto-reset keys for Studio / Custom Nitro color picker (7250..=7349)
pub const KEY_PALETTE_TARGET_BASE: u64 = 7250; // + 0..=4 (Studio Accent/Tint/Panel, Nitro C1/C2)
pub const KEY_PALETTE_PANEL_AUTO: u64 = 7335;
// Collapsible section headers for Themes & Studio pages (7350..=7369)
pub const KEY_SECTION_NITRO_TOGGLE: u64 = 7350;
pub const KEY_SECTION_NITRO_CUSTOM_TOGGLE: u64 = 7351;
pub const KEY_SECTION_COLOR_PICKER_TOGGLE: u64 = 7352;
pub const KEY_SECTION_STUDIO_MEDIA_TOGGLE: u64 = 7353;
pub const KEY_SECTION_STUDIO_COLORS_TOGGLE: u64 = 7354;
pub const KEY_SECTION_STUDIO_SLIDERS_TOGGLE: u64 = 7355;
pub const KEY_SECTION_STUDIO_PACK_TOGGLE: u64 = 7356;
pub const KEY_SECTION_VIDEO_VFX_TOGGLE: u64 = 7357;
// Original-style swatch/RGB picker controls for Studio & Custom Nitro (7370..=7439)
pub const KEY_COLOR_SWATCH_EXTRA_BASE: u64 = 7370; // + 0..=11
pub const KEY_COLOR_RGB_DEC_EXTRA_BASE: u64 = 7385; // + 0..=2
pub const KEY_COLOR_RGB_INC_EXTRA_BASE: u64 = 7388; // + 0..=2
pub const KEY_COLOR_RGB_STEP_EXTRA_BASE: u64 = 7391; // + ch * 16 + seg (0..48 -> 7391..=7438)
// Media Library & Performance Warning Modals (7440..=7599)
pub const KEY_MEDIA_LIB_CLOSE: u64 = 7440;
pub const KEY_MEDIA_LIB_IMPORT_NEW: u64 = 7441;
pub const KEY_MEDIA_LIB_OPEN_PRESETS: u64 = 7442;
pub const KEY_MEDIA_LIB_ITEM_BASE: u64 = 7450; // + 0..=99
pub const KEY_PERF_WARN_CONTINUE: u64 = 7560;
pub const KEY_PERF_WARN_CANCEL: u64 = 7561;
pub const KEY_PERF_WARN_DONT_SHOW: u64 = 7562;
// Studio project creation flow (7563..=7589)
pub const KEY_THEME_STUDIO_PROJECT_ORIGINAL: u64 = 7563;
pub const KEY_THEME_STUDIO_PROJECT_CSS: u64 = 7564;
pub const KEY_THEME_STUDIO_PROJECT_CLOSE: u64 = 7565;
pub const KEY_THEME_STUDIO_PROJECT_INSTALLED_BASE: u64 = 7570; // + 0..=19
// Invisible modal click absorber (prevents click-through on non-button areas)
pub const KEY_MODAL_ABSORB: u64 = 7590;
// Studio v2/v3: slider tracks, close-save modal, per-panel object customizer, projects (7600..=7999)
pub const KEY_THEME_STUDIO_TRACK_BASE: u64 = 7600; // + 0..=31
pub const KEY_THEME_RGB_TRACK_BASE: u64 = 7632; // + 0..=2
pub const KEY_THEME_RGB_EXTRA_TRACK_BASE: u64 = 7635; // + 0..=2
pub const KEY_THEME_STUDIO_OBJ_TRACK_BASE: u64 = 7638; // + 0..=3 (bg, border, accent, text opacity)
pub const KEY_STUDIO_CLOSE_SAVE: u64 = 7650;
pub const KEY_STUDIO_CLOSE_DISCARD: u64 = 7651;
pub const KEY_STUDIO_CLOSE_CANCEL: u64 = 7652;
pub const KEY_SECTION_STUDIO_OBJECTS_TOGGLE: u64 = 7660;
pub const KEY_STUDIO_OBJ_BG_SWATCH_BASE: u64 = 7680; // + 0..=7
pub const KEY_STUDIO_OBJ_BG_AUTO: u64 = 7688;
pub const KEY_STUDIO_OBJ_BORDER_SWATCH_BASE: u64 = 7690; // + 0..=7
pub const KEY_STUDIO_OBJ_BORDER_AUTO: u64 = 7698;
pub const KEY_STUDIO_OBJ_ALPHA_DEC: u64 = 7700;
pub const KEY_STUDIO_OBJ_ALPHA_INC: u64 = 7701;
pub const KEY_STUDIO_OBJ_BORDER_ALPHA_DEC: u64 = 7702;
pub const KEY_STUDIO_OBJ_BORDER_ALPHA_INC: u64 = 7703;
pub const KEY_STUDIO_OBJ_RESET: u64 = 7704;
pub const KEY_THEME_STUDIO_RESET_PARAM_BASE: u64 = 7710; // + 0..=31
pub const KEY_STUDIO_OBJ_SELECT_BASE: u64 = 7742; // + 0..=15 (14 objects)
pub const KEY_STUDIO_OBJ_SELECT_GLOBAL: u64 = 7758;
pub const KEY_STUDIO_OBJ_ACCENT_SWATCH_BASE: u64 = 7760; // + 0..=7
pub const KEY_STUDIO_OBJ_ACCENT_AUTO: u64 = 7768;
pub const KEY_STUDIO_OBJ_TEXT_SWATCH_BASE: u64 = 7770; // + 0..=7
pub const KEY_STUDIO_OBJ_TEXT_AUTO: u64 = 7778;
pub const KEY_STUDIO_OBJ_ACCENT_ALPHA_DEC: u64 = 7780;
pub const KEY_STUDIO_OBJ_ACCENT_ALPHA_INC: u64 = 7781;
pub const KEY_STUDIO_OBJ_TEXT_ALPHA_DEC: u64 = 7782;
pub const KEY_STUDIO_OBJ_TEXT_ALPHA_INC: u64 = 7783;
pub const KEY_STUDIO_OBJ_ALPHA_RESET: u64 = 7784;
pub const KEY_STUDIO_OBJ_BORDER_ALPHA_RESET: u64 = 7785;
pub const KEY_STUDIO_OBJ_ACCENT_ALPHA_RESET: u64 = 7786;
pub const KEY_STUDIO_OBJ_TEXT_ALPHA_RESET: u64 = 7787;
pub const KEY_STUDIO_GLOBAL_TINT_RESET: u64 = 7788;
pub const KEY_STUDIO_GLOBAL_USER_PANEL_RESET: u64 = 7789;
pub const KEY_STUDIO_PROJECT_NEW: u64 = 7800;
pub const KEY_STUDIO_PROJECT_RENAME_FOCUS: u64 = 7801;
pub const KEY_STUDIO_PROJECT_RENAME_SAVE: u64 = 7802;
pub const KEY_STUDIO_PROJECT_EXPORT: u64 = 7803;
pub const KEY_STUDIO_PROJECT_SWITCH_BASE: u64 = 7810; // + 0..=29
pub const KEY_STUDIO_PROJECT_DELETE_BASE: u64 = 7840; // + 0..=29
pub const KEY_STUDIO_PROJECT_NEW_CANCEL: u64 = 7870;
pub const KEY_STUDIO_PROJECT_SWITCH_TOGGLE: u64 = 7871;
pub const KEY_STUDIO_PROJECT_NON_EDITABLE_BACK: u64 = 7872;
pub const KEY_STUDIO_PROJECT_NON_EDITABLE_DELETE: u64 = 7873;
pub const KEY_STUDIO_PROJECT_NON_EDITABLE_UNPACK: u64 = 7874;
pub const KEY_THEME_STUDIO_DEC_EXT_BASE: u64 = 7880; // + 0..=11 (studio param idx 20..=31)
pub const KEY_THEME_STUDIO_INC_EXT_BASE: u64 = 7900; // + 0..=11 (studio param idx 20..=31)

pub fn studio_dec_key(idx: usize) -> u64 {
    if idx < 20 {
        KEY_THEME_STUDIO_DEC_BASE + idx as u64
    } else {
        KEY_THEME_STUDIO_DEC_EXT_BASE + (idx - 20) as u64
    }
}

pub fn studio_inc_key(idx: usize) -> u64 {
    if idx < 20 {
        KEY_THEME_STUDIO_INC_BASE + idx as u64
    } else {
        KEY_THEME_STUDIO_INC_EXT_BASE + (idx - 20) as u64
    }
}

pub fn studio_dec_idx(key: u64, count: usize) -> Option<usize> {
    if (KEY_THEME_STUDIO_DEC_BASE..KEY_THEME_STUDIO_DEC_BASE + count.min(20) as u64).contains(&key)
    {
        Some((key - KEY_THEME_STUDIO_DEC_BASE) as usize)
    } else if count > 20
        && (KEY_THEME_STUDIO_DEC_EXT_BASE..KEY_THEME_STUDIO_DEC_EXT_BASE + (count - 20) as u64)
            .contains(&key)
    {
        Some(20 + (key - KEY_THEME_STUDIO_DEC_EXT_BASE) as usize)
    } else {
        None
    }
}

pub fn studio_inc_idx(key: u64, count: usize) -> Option<usize> {
    if (KEY_THEME_STUDIO_INC_BASE..KEY_THEME_STUDIO_INC_BASE + count.min(20) as u64).contains(&key)
    {
        Some((key - KEY_THEME_STUDIO_INC_BASE) as usize)
    } else if count > 20
        && (KEY_THEME_STUDIO_INC_EXT_BASE..KEY_THEME_STUDIO_INC_EXT_BASE + (count - 20) as u64)
            .contains(&key)
    {
        Some(20 + (key - KEY_THEME_STUDIO_INC_EXT_BASE) as usize)
    } else {
        None
    }
}
// SendTimestamps modal picker controls (8000..=8029)
pub const KEY_TIMESTAMP_MODAL_CLOSE: u64 = 8000;
pub const KEY_TIMESTAMP_PRESET_BASE: u64 = 8001; // + 0..=6 (Now, +5m, +15m, +30m, +1h, +3h, +1d)
pub const KEY_TIMESTAMP_ADJ_BASE: u64 = 8010;    // + 0..=5 (-1h, +1h, -5m, +5m, -1m, +1m)
pub const KEY_TIMESTAMP_FMT_BASE: u64 = 8016;    // + 0..=6 (t, T, d, D, f, F, R)
pub const KEY_TIMESTAMP_COPY: u64 = 8025;
// Media Library delete buttons (8030..=8129)
pub const KEY_MEDIA_LIB_DELETE_BASE: u64 = 8030; // + 0..=99

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_ranges_do_not_overlap() {
        let ranges: &[(&str, u64, u64)] = &[
            ("tab", KEY_TAB_BASE, KEY_TAB_BASE + 12),
            ("general", KEY_QUICK_LOG, 239),
            ("mcp_single", KEY_MCP_TOGGLE_SERVER, 272),
            ("logging_single", KEY_LOG_OPEN_FOLDER, 279),
            ("ml_view_single", KEY_ML_VIEW_BACK, 286),
            ("notif_view_single", KEY_NOTIF_VIEW_BACK, 299),
            ("theme_presets", KEY_THEME_PRESET_BASE, KEY_THEME_PRESET_BASE + 9),
            ("theme_accents", KEY_THEME_ACCENT_BASE, KEY_THEME_ACCENT_BASE + 5),
            ("theme_clear_accent", KEY_THEME_CLEAR_ACCENT, KEY_THEME_CLEAR_ACCENT),
            ("modal_reserved", 500, 582),
            ("theme_file", KEY_THEME_FILE_BASE, KEY_THEME_FILE_BASE + 63),
            ("mcp_approve", KEY_MCP_APPROVE_BASE, 750),
            ("mcp_deny", KEY_MCP_DENY_BASE, 810),
            ("mcp_cat_toggle", KEY_MCP_CAT_TOGGLE_BASE, 884),
            ("mcp_cat_expand", KEY_MCP_CAT_EXPAND_BASE, 954),
            ("plugin_toggle", KEY_PLUGIN_TOGGLE_BASE, 1999),
            ("plugin_select", KEY_PLUGIN_SELECT_BASE, 2999),
            ("setting_toggle", KEY_SETTING_TOGGLE_BASE, 3199),
            ("setting_int_dec", KEY_SETTING_INT_DEC_BASE, 3299),
            ("setting_int_inc", KEY_SETTING_INT_INC_BASE, 3399),
            ("setting_choice", KEY_SETTING_CHOICE_BASE, 3911),
            ("plugin_action", KEY_PLUGIN_ACTION_BASE, 4031),
            ("setting_str_focus", KEY_SETTING_STR_FOCUS_BASE, 4163),
            ("setting_str_clear", KEY_SETTING_STR_CLEAR_BASE, 4263),
            ("plugin_modal_extra", KEY_PLUGIN_MODAL_TOGGLE, 4302),
            ("mcp_tool_toggle", KEY_MCP_TOOL_TOGGLE_BASE, 5399),
            ("mcp_ui_tool_toggle", KEY_MCP_UI_TOOL_TOGGLE_BASE, 5563),
            ("mcp_scope_rem_user", KEY_MCP_SCOPE_REM_USER_BASE, 5663),
            ("mcp_scope_rem_chan", KEY_MCP_SCOPE_REM_CHAN_BASE, 5733),
            ("mcp_scope_rem_guild", KEY_MCP_SCOPE_REM_GUILD_BASE, 5803),
            ("mcp_ui_subcat_expand", KEY_MCP_UI_SUBCAT_EXPAND_BASE, 5835),
            ("mcp_ui_subcat_toggle", KEY_MCP_UI_SUBCAT_TOGGLE_BASE, 5855),
            ("ml_edit_history", KEY_ML_EDIT_HISTORY_BASE, 5963),
            ("ml_hover_clear", KEY_ML_HOVER_CLEAR_BASE, 5999),
            ("ml_hist_ver", KEY_ML_HIST_VER_BASE, 6031),
            ("ml_log_open_hist", KEY_ML_LOG_OPEN_HIST_BASE, 6149),
            ("ml_log_clear_msg", KEY_ML_LOG_CLEAR_MSG_BASE, 6249),
            ("ml_hist_select_msg", KEY_ML_HIST_SELECT_MSG_BASE, 6349),
            ("log_category", KEY_LOG_CATEGORY_BASE, 6431),
            ("log_plugin", KEY_LOG_PLUGIN_BASE, 6563),
            ("notif_timeout_preset", KEY_NOTIF_TIMEOUT_PRESET_BASE, 6604),
            ("notif_limit_preset", KEY_NOTIF_LIMIT_PRESET_BASE, 6614),
            ("notif_log_controls", KEY_NOTIF_LOG_CLEAR_ALL, 6627),
            ("notif_log_delete", KEY_NOTIF_LOG_DELETE_BASE, 6749),
            ("plugin_extra_subview", KEY_PLUGIN_EXTRA_SUBVIEW_BASE, 6792),
            ("vencord_subview", KEY_VENCORD_SUBVIEW_BASE, 6816),
            ("lang_controls", KEY_LANG_CYCLE, 6835),
            ("notif_toast_dismiss", KEY_NOTIF_TOAST_DISMISS_BASE, 6849),
            ("composer_toggles", KEY_COMPOSER_SILENT_TYPING_TOGGLE, 6859),
            ("view_raw_viewer", KEY_VIEW_RAW_BACKDROP, 6879),
            ("plugins_ui_controls", KEY_PLUGINS_EXPAND_TOGGLE, 6899),
            ("theme_custom_picker", KEY_THEME_TARGET_BASE, 6999),
            ("theme_studio_builder", KEY_THEME_TAB_COLORS, 7099),
            ("theme_studio_media", KEY_THEME_STUDIO_UPLOAD_MEDIA, 7149),
            ("theme_nitro", KEY_THEME_NITRO_PRESET_BASE, 7249),
            ("theme_palette", KEY_PALETTE_TARGET_BASE, 7349),
            ("theme_sections", KEY_SECTION_NITRO_TOGGLE, 7369),
            ("theme_extra_picker", KEY_COLOR_SWATCH_EXTRA_BASE, 7439),
            ("media_lib_and_warn", KEY_MEDIA_LIB_CLOSE, 7599),
            ("theme_studio_v2", KEY_THEME_STUDIO_TRACK_BASE, 7999),
            ("timestamp_picker", KEY_TIMESTAMP_MODAL_CLOSE, 8029),
            ("media_lib_delete", KEY_MEDIA_LIB_DELETE_BASE, 8129),
            ("ml_log_open_chan", KEY_ML_LOG_OPEN_CHAN_BASE, 8229),
        ];
        for i in 0..ranges.len() {
            for j in (i + 1)..ranges.len() {
                let (n1, s1, e1) = ranges[i];
                let (n2, s2, e2) = ranges[j];
                assert!(
                    e1 < s2 || e2 < s1,
                    "KEY range overlap between {n1} ({s1}..={e1}) and {n2} ({s2}..={e2})"
                );
            }
        }
    }
}
