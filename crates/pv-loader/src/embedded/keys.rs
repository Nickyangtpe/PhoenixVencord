//! Centralized callback key spaces for embedded GPUI pages and modals.
//!
//! Keeping every `KEY_*` constant and its range width in one file prevents
//! accidental collisions across tabs (note: `modal.rs` owns `500..=582`).

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Top-level navigation & general controls (100..=239)
// ---------------------------------------------------------------------------
pub const KEY_TAB_BASE: u64 = 100; // + 1..=9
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
pub const KEY_EDIT_QUICKCSS: u64 = 225;
pub const KEY_RELOAD_THEMES: u64 = 226;
pub const KEY_BACKUP_EXPORT: u64 = 227;
pub const KEY_BACKUP_IMPORT: u64 = 228;
pub const KEY_PLUGIN_SEARCH_FOCUS: u64 = 229;
pub const KEY_PLUGIN_SEARCH_CLEAR: u64 = 230;
pub const KEY_SIDEBAR_CAT_BASE: u64 = 231; // + 0..=1 (Appearance, Other)
pub const KEY_FILTER_TAGS_TOGGLE: u64 = 233;
pub const KEY_FILTER_TAG_BASE: u64 = 234; // + 0..=4 (All, HasSettings, Required, Optional, Modified)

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
// Indexed ranges (disjoint; modal.rs reserves 500..=582)
// ---------------------------------------------------------------------------
pub const KEY_THEME_PRESET_BASE: u64 = 300; // + idx (4 presets)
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
pub const KEY_MCP_UI_SUBCAT_EXPAND_BASE: u64 = 5820; // + idx (max 16)
pub const KEY_MCP_UI_SUBCAT_TOGGLE_BASE: u64 = 5840; // + idx (max 16)
pub const KEY_ML_EDIT_HISTORY_BASE: u64 = 5900; // + slot (max 64)
pub const KEY_ML_HOVER_CLEAR_BASE: u64 = 5964; // + slot (max 36)
pub const KEY_LOG_CATEGORY_BASE: u64 = 6400; // + category idx (max 32)
pub const KEY_LOG_PLUGIN_BASE: u64 = 6500; // + plugin idx (max 64)

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_ranges_do_not_overlap() {
        let ranges: &[(&str, u64, u64)] = &[
            ("tab", KEY_TAB_BASE, KEY_TAB_BASE + 9),
            ("general", KEY_QUICK_LOG, 239),
            ("mcp_single", KEY_MCP_TOGGLE_SERVER, 272),
            ("logging_single", KEY_LOG_OPEN_FOLDER, 279),
            ("theme_preset", KEY_THEME_PRESET_BASE, 399),
            ("modal_reserved", 500, 582),
            ("theme_file", KEY_THEME_FILE_BASE, 699),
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
            ("plugin_modal_extra", KEY_PLUGIN_MODAL_TOGGLE, 4301),
            ("mcp_tool_toggle", KEY_MCP_TOOL_TOGGLE_BASE, 5399),
            ("mcp_ui_tool_toggle", KEY_MCP_UI_TOOL_TOGGLE_BASE, 5563),
            ("mcp_scope_rem_user", KEY_MCP_SCOPE_REM_USER_BASE, 5663),
            ("mcp_scope_rem_chan", KEY_MCP_SCOPE_REM_CHAN_BASE, 5733),
            ("mcp_scope_rem_guild", KEY_MCP_SCOPE_REM_GUILD_BASE, 5803),
            ("mcp_ui_subcat_expand", KEY_MCP_UI_SUBCAT_EXPAND_BASE, 5835),
            ("mcp_ui_subcat_toggle", KEY_MCP_UI_SUBCAT_TOGGLE_BASE, 5855),
            ("ml_edit_history", KEY_ML_EDIT_HISTORY_BASE, 5963),
            ("ml_hover_clear", KEY_ML_HOVER_CLEAR_BASE, 5999),
            ("log_category", KEY_LOG_CATEGORY_BASE, 6431),
            ("log_plugin", KEY_LOG_PLUGIN_BASE, 6563),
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
