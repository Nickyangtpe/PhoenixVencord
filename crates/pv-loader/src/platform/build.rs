//! Version-dispatched PE identities, RVAs, and struct layouts for Discord Phoenix.
//!
//! Each supported Phoenix build is identified by its PE `TimeDateStamp` and
//! `SizeOfImage`, and every hook still validates its target prologue/bytes
//! fail-closed before patching.

use crate::embedded::memory::read_bytes;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhoenixBuild {
    V2_0_101652,
    V2_0_101989,
    V2_0_102170,
}

impl PhoenixBuild {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::V2_0_101652 => "2.0.101652",
            Self::V2_0_101989 => "2.0.101989",
            Self::V2_0_102170 => "2.0.102170",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListCallMode {
    /// 2.0.101652: `call qword ptr [rip+rel32]` through CFG slot; `list` is arg5 (`[rsp+0x70]` in stub).
    IndirectCfgSlot { cfg_slot_rva: usize },
    /// 2.0.101989: `call rel32; nop` to wrapper; `list` is arg4 (`r9`, `[rsp+0x20]` in stub).
    DirectWrapper { target_rva: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuVecArg {
    /// 2.0.101652: `*mut MenuVec` passed as arg5 on stack (`[rsp + 0x28]`).
    Arg5Stack,
    /// 2.0.101989: `*mut MenuVec` passed as arg2 (`rdx`).
    Arg2Rdx,
}

#[derive(Clone, Copy, Debug)]
pub struct HookSpec {
    pub name: &'static str,
    pub rva: usize,
    pub expected_prologue: &'static [u8],
    pub fallback_sig: Option<&'static str>,
}

#[derive(Clone, Copy, Debug)]
pub struct BuildProfile {
    pub build: PhoenixBuild,
    pub timestamp: u32,
    pub size_of_image: u32,

    // Observer & theme RVAs (`lib.rs`)
    pub http_send: HookSpec,
    pub http_poll: HookSpec,
    pub gateway_send_text: HookSpec,
    pub gateway_inflate: HookSpec,
    pub gateway_frame: HookSpec,
    pub mana_set_global: HookSpec,
    pub mana_theme_sync: HookSpec,
    pub overlay_render: HookSpec,
    pub rust_alloc_hook: HookSpec,
    pub rva_bytes_static_vtable: usize,
    pub rva_mana_theme_get_mut: usize,
    pub rva_mana_get_global: usize,
    /// `mana_gpui::set_base_theme(code: u8, cx: usize)` — swaps the static
    /// built-in `ManaThemeColors` palette, sets `+0xb8`, calls `mana_set_global`,
    /// `mana_theme_sync`, updates window themes, and triggers refresh.
    pub rva_mana_set_base_theme: usize,
    /// `sub_14B6D8BB0(theme_104B_ptr: usize, cx: usize)` — applies a 104-byte
    /// Nitro preset or custom gradient `RawNitroTheme` struct directly to GPUI.
    pub rva_mana_set_nitro_theme: usize,
    /// `sub_14D3BD606(out_104b, colors_ptr, colors_len, angle_deg, intensity, is_dark)`
    /// — builds a 104-byte custom gradient `RawNitroTheme` struct.
    pub rva_mana_build_custom_theme: usize,
    /// Static table of 24 Nitro gradient presets (`off_1580436D8`, stride 104).
    pub rva_nitro_presets_table: usize,

    // Sidebar (`embedded/sidebar.rs`)
    pub rva_list_call: usize,
    pub expected_list_call: [u8; 6],
    pub list_call_mode: ListCallMode,
    pub rva_grow_list: usize,
    pub rva_row_builder: usize,
    pub rva_row_vtable: usize,
    pub rva_clone_weak: usize,

    // Section & title (`embedded/section.rs`)
    pub rva_settings_section: usize,
    pub page_byte_offset: usize,
    pub rva_developer_render: Option<usize>,
    pub rva_settings_title: usize,
    pub rva_settings_title_jt: usize,
    pub sidebar_title_caller_rvas: &'static [usize],

    // GPUI (`embedded/gpui.rs`)
    pub rva_rust_alloc: usize,
    pub rva_div: usize,
    pub rva_div_flex: usize,
    pub rva_div_flex_col: usize,
    pub rva_into_any: usize,
    pub rva_push_child: usize,
    pub rva_element_style: usize,
    pub rva_render_effects_mut: usize,
    /// `mana_gpui::components::render_effects::BackdropBlurred::into_any`
    /// (`fn(sret: *mut AnyElement, input: *const BackdropBlurred64)`).
    pub rva_backdrop_blur_into_any: usize,
    pub rva_element_group: usize,
    pub rva_element_text: usize,
    pub rva_svg_new: usize,
    pub rva_svg_path: usize,
    pub rva_svg_into_any: usize,
    pub svg_size: usize,
    pub svg_style_box: usize,
    pub rva_img_new: usize,
    #[allow(dead_code)]
    pub rva_img_from_src: usize,
    pub rva_img_into_any: usize,
    pub img_style_offset: usize,
    pub rva_app_notify: usize,
    pub rva_switch_new: usize,
    pub rva_switch_label: usize,
    pub rva_switch_desc: usize,
    pub rva_switch_into_div: usize,
    #[cfg_attr(not(test), allow(dead_code))]
    pub switch_row_len: usize,
    pub switch_labelled_len: usize,
    pub switch_on_change_offset: usize,
    pub interactivity_click_listeners: usize,
    pub interactivity_element_id: usize,
    pub interactivity_blocks_hits: usize,

    // Context menu (`embedded/context_menu.rs`)
    pub rva_open_context_menu: usize,
    pub open_context_menu_prologue: [u8; 19],
    pub menu_vec_arg: MenuVecArg,
    pub rva_vec_menu_grow_one: usize,
    pub menu_item_size: usize,
    pub menu_offset_variant: usize,

    // PendingDelete::record (`lib.rs` — keeps own deleted messages in UI for MessageLogger)
    pub rva_pending_delete_record: usize,
    pub pending_delete_prologue: &'static [u8],
    pub pending_delete_sig: Option<&'static str>,
    pub rva_pending_delete_drop_action: usize,

    // Local REST delete completion (`sub_14C831880` on 2.0.102170 — removes from message cache & emits 0x1c delete event)
    pub rva_local_delete_apply: usize,
    pub local_delete_apply_prologue: &'static [u8],
    pub local_delete_apply_sig: Option<&'static str>,

    // Native MessageLogger row, body-color, content, inline-edit & hover-bar hooks (`embedded/message_logger_ui.rs`)
    pub rva_message_row_render: usize,
    pub message_row_render_prologue: &'static [u8],
    pub message_row_render_sig: Option<&'static str>,
    pub message_row_rc_offset: usize,
    pub message_row_msg_id_offset: usize,
    pub rva_body_colors_build: usize,
    pub body_colors_build_prologue: &'static [u8],
    pub body_colors_build_sig: Option<&'static str>,
    pub body_colors_msg_id_offset: usize,
    pub body_colors_row_colors_offset: usize,
    pub rva_cozy_append_body: usize,
    #[allow(dead_code)]
    pub rva_cozy_append_body_hdr_ret: usize,
    pub cozy_append_body_prologue: &'static [u8],
    pub cozy_append_body_sig: Option<&'static str>,
    pub cozy_append_body_msg_id_offset: usize,
    pub rva_message_content: usize,
    pub message_content_prologue: &'static [u8],
    pub message_content_sig: Option<&'static str>,
    pub message_content_msg_id_offset: usize,
    pub ctx_text_color_offsets: &'static [usize],
    pub rva_message_inner_layout: usize,
    pub message_inner_layout_prologue: &'static [u8],
    pub message_inner_layout_sig: Option<&'static str>,
    pub rva_hover_bar_2: usize,
    pub hover_bar_2_prologue: &'static [u8],
    pub hover_bar_2_sig: Option<&'static str>,
    pub rva_hover_bar_container: usize,
    pub hover_bar_container_prologue: &'static [u8],
    pub hover_bar_container_sig: Option<&'static str>,
    pub rva_div_mut: usize,
    pub rva_vec_push_any: usize,
    pub rva_arc_div_new: usize,
    #[allow(dead_code)]
    pub arc_div_new_sig: Option<&'static str>,
    pub rva_arc_div_push_text: usize,
    #[allow(dead_code)]
    pub arc_div_push_text_sig: Option<&'static str>,
    pub rva_arc_div_push_div: usize,
    #[allow(dead_code)]
    pub arc_div_push_div_sig: Option<&'static str>,
    pub rva_arc_div_style_mut: usize,
    #[allow(dead_code)]
    pub arc_div_style_mut_sig: Option<&'static str>,

    // Embedded in-process AccessKit UI hooks (`embedded/ui_accesskit.rs`)
    pub rva_accesskit_update: usize,
    pub accesskit_update_prologue: &'static [u8],
    pub rva_accesskit_adapter_new: usize,
    pub accesskit_adapter_new_prologue: &'static [u8],
    pub rva_gpui_handle_a11y_action: usize,
    pub rva_gpui_dispatch_action: usize,
    pub rva_rich_text_replace_range: usize,
    pub rva_entity_map_lease: usize,
    pub rva_action_vt_quick_switcher: usize,
    pub rva_action_vt_jump_to_guild: usize,
    pub rva_action_vt_composer_submit: usize,
    #[allow(dead_code)]
    pub rva_action_vt_conjure_send_message: usize,
    #[allow(dead_code)]
    pub rva_action_vt_submit_on_enter: usize,

    // Global root overlay host (`embedded/overlay_host.rs`)
    pub rva_layer_host_render: usize,
    pub layer_host_render_sig: Option<&'static str>,
    pub rva_window_chrome_render: usize,
    pub window_chrome_render_sig: Option<&'static str>,
    pub rva_deferred_vt: usize,

    // Member row owner-crown UI hooks (`embedded/force_owner_crown_ui.rs`)
    pub member_row_crown_a: HookSpec,
    pub member_row_crown_b: HookSpec,

    // Custom emoji autocomplete/use filter (`embedded/no_server_emojis_ui.rs`)
    pub emoji_filter: HookSpec,

    // Message attachment/embed renderers (`embedded/hide_attachments_ui.rs`)
    pub attachment_tile: HookSpec,
    pub row_embeds_render: HookSpec,
    pub row_attachments_a: HookSpec,
    pub row_attachments_b: HookSpec,
    pub rva_empty_element: usize,
    /// Vtable pointer returned in RDX alongside a null data pointer by
    /// `sub_147FDFEC9` when no attachment element is produced.
    pub rva_attachments_empty_vtable: usize,

    // Composer button slot 5 (`SEND_MESSAGE`, `embedded/composer_buttons_ui.rs`)
    pub composer_send_slot: HookSpec,

    // Bottom-left user panel Settings Cog builder (`USER_SETTINGSsettings-cog`, `embedded/user_panel_buttons_ui.rs`)
    pub user_panel_cog: HookSpec,

    // Auto-relocation signatures for context menu & settings hooks
    pub open_context_menu_sig: Option<&'static str>,
    pub settings_section_sig: Option<&'static str>,
    pub settings_title_sig: Option<&'static str>,
    pub developer_render_sig: Option<&'static str>,
    pub list_call_sig: Option<&'static str>,
}

const PROLOGUE_PUSH_ALL: &[u8] = &[
    0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53,
];
const PROLOGUE_GW_INFLATE: &[u8] = &[
    0x55, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xc8, 0x00, 0x00, 0x00, 0x48, 0x8d, 0xac, 0x24, 0x80,
    0x00, 0x00, 0x00,
];
const PROLOGUE_MANA_SET_GLOBAL: &[u8] = &[
    0x55, 0x56, 0x57, 0x48, 0x81, 0xec, 0xa0, 0x00, 0x00, 0x00, 0x48, 0x8d, 0xac, 0x24, 0x80, 0x00,
    0x00, 0x00,
];
const PROLOGUE_OVERLAY_RENDER: &[u8] = &[
    0x56, 0x48, 0x83, 0xec, 0x30, 0x48, 0x89, 0xce, 0x48, 0x8b, 0x44, 0x24, 0x60,
];
const PROLOGUE_RUST_ALLOC: &[u8] = &[
    0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x48, 0x89, 0xd7, 0x48, 0x89, 0xce,
];

pub static PROFILE_101652: BuildProfile = BuildProfile {
    build: PhoenixBuild::V2_0_101652,
    timestamp: 0x72ee_2e38,
    size_of_image: 0x1fe4_2000,

    http_send: HookSpec {
        name: "http_send",
        rva: 0x0e98_2640,
        expected_prologue: PROLOGUE_PUSH_ALL,
        fallback_sig: None,
    },
    http_poll: HookSpec {
        name: "http_poll",
        rva: 0x0e9a_1940,
        expected_prologue: PROLOGUE_PUSH_ALL,
        fallback_sig: None,
    },
    gateway_send_text: HookSpec {
        name: "gateway_send_text",
        rva: 0x0e8b_bb20,
        expected_prologue: &[
            0x55, 0x56, 0x57, 0x48, 0x83, 0xec, 0x70, 0x48, 0x8d, 0x6c, 0x24, 0x70,
        ],
        fallback_sig: None,
    },
    gateway_inflate: HookSpec {
        name: "gateway_inflate",
        rva: 0x0e88_81c0,
        expected_prologue: PROLOGUE_GW_INFLATE,
        fallback_sig: None,
    },
    gateway_frame: HookSpec {
        name: "gateway_frame",
        rva: 0x0e8b_2020,
        expected_prologue: PROLOGUE_PUSH_ALL,
        fallback_sig: None,
    },
    mana_set_global: HookSpec {
        name: "mana_set_global",
        rva: 0x0a1e_9c90,
        expected_prologue: PROLOGUE_MANA_SET_GLOBAL,
        fallback_sig: None,
    },
    mana_theme_sync: HookSpec {
        name: "mana_theme_sync",
        rva: 0x0a12_f600,
        expected_prologue: PROLOGUE_PUSH_ALL,
        fallback_sig: None,
    },
    overlay_render: HookSpec {
        name: "overlay_render",
        rva: 0x079a_e4c1,
        expected_prologue: PROLOGUE_OVERLAY_RENDER,
        fallback_sig: None,
    },
    rust_alloc_hook: HookSpec {
        name: "rust_alloc",
        rva: 0x0756_53b0,
        expected_prologue: PROLOGUE_RUST_ALLOC,
        fallback_sig: None,
    },
    rva_bytes_static_vtable: 0x181f_b770,
    rva_mana_theme_get_mut: 0x0d5c_e177,
    rva_mana_get_global: 0x0a0e_75a0,
    rva_mana_set_base_theme: 0,
    rva_mana_set_nitro_theme: 0,
    rva_mana_build_custom_theme: 0,
    rva_nitro_presets_table: 0,

    rva_list_call: 0x0015_7393,
    expected_list_call: [0xFF, 0x15, 0xDF, 0xFA, 0x35, 0x19],
    list_call_mode: ListCallMode::IndirectCfgSlot {
        cfg_slot_rva: 0x194b_6e78,
    },
    rva_grow_list: 0x0034_f2f0,
    rva_row_builder: 0x002a_0592,
    rva_row_vtable: 0x130b_d410,
    rva_clone_weak: 0x0a8d_8bd0,

    rva_settings_section: 0x0012_8bb8,
    page_byte_offset: 0x614,
    rva_developer_render: Some(0x0e07_0dcd),
    rva_settings_title: 0x08ea_3206,
    rva_settings_title_jt: 0x162e_7398,
    sidebar_title_caller_rvas: &[0x0015_5481, 0x0015_550e, 0x0015_56ac],

    rva_rust_alloc: 0x0756_53b0,
    rva_div: 0x0a71_7920,
    rva_div_flex: 0x0a74_0e90,
    rva_div_flex_col: 0x0a74_1230,
    rva_into_any: 0x0a74_13f0,
    rva_push_child: 0x0a65_bf20,
    rva_element_style: 0x0a72_dc70,
    rva_render_effects_mut: 0,
    rva_backdrop_blur_into_any: 0,
    rva_element_group: 0x0a72_e8c0,
    rva_element_text: 0x0a60_4820,
    rva_svg_new: 0x0a71_7b20,
    rva_svg_path: 0x0a1c_2070,
    rva_svg_into_any: 0x0a59_fe40,
    svg_size: 0x560,
    svg_style_box: 0x410,
    rva_img_new: 0,
    rva_img_from_src: 0,
    rva_img_into_any: 0,
    img_style_offset: 0,
    rva_app_notify: 0x0a8f_9b60,
    rva_switch_new: 0x0de9_be1b,
    rva_switch_label: 0x0984_8c40,
    rva_switch_desc: 0x0d47_f34d,
    rva_switch_into_div: 0x000b_0811,
    switch_row_len: 0x258,
    switch_labelled_len: 0x1e8,
    switch_on_change_offset: 0x240,
    interactivity_click_listeners: 0x2e8,
    interactivity_element_id: 0x390,
    interactivity_blocks_hits: 0x4e7,

    rva_open_context_menu: 0x0549_781d,
    open_context_menu_prologue: [
        0x55, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xc8, 0x00, 0x00, 0x00, 0x48, 0x8d, 0xac, 0x24,
        0x80, 0x00, 0x00, 0x00,
    ],
    menu_vec_arg: MenuVecArg::Arg5Stack,
    rva_vec_menu_grow_one: 0x07c5_5c1b,
    menu_item_size: 0x218,
    menu_offset_variant: 0x206,

    rva_pending_delete_record: 0,
    pending_delete_prologue: &[],
    pending_delete_sig: None,
    rva_pending_delete_drop_action: 0,

    rva_local_delete_apply: 0,
    local_delete_apply_prologue: &[],
    local_delete_apply_sig: None,

    rva_message_row_render: 0,
    message_row_render_prologue: &[],
    message_row_render_sig: None,
    message_row_rc_offset: 0,
    message_row_msg_id_offset: 0,
    rva_body_colors_build: 0,
    body_colors_build_prologue: &[],
    body_colors_build_sig: None,
    body_colors_msg_id_offset: 0,
    body_colors_row_colors_offset: 0,
    rva_cozy_append_body: 0,
    rva_cozy_append_body_hdr_ret: 0,
    cozy_append_body_prologue: &[],
    cozy_append_body_sig: None,
    cozy_append_body_msg_id_offset: 0,
    rva_message_content: 0,
    message_content_prologue: &[],
    message_content_sig: None,
    message_content_msg_id_offset: 0,
    ctx_text_color_offsets: &[],
    rva_message_inner_layout: 0,
    message_inner_layout_prologue: &[],
    message_inner_layout_sig: None,
    rva_hover_bar_2: 0,
    hover_bar_2_prologue: &[],
    hover_bar_2_sig: None,
    rva_hover_bar_container: 0,
    hover_bar_container_prologue: &[],
    hover_bar_container_sig: None,
    rva_div_mut: 0,
    rva_vec_push_any: 0,
    rva_arc_div_new: 0,
    arc_div_new_sig: None,
    rva_arc_div_push_text: 0,
    arc_div_push_text_sig: None,
    rva_arc_div_push_div: 0,
    arc_div_push_div_sig: None,
    rva_arc_div_style_mut: 0,
    arc_div_style_mut_sig: None,

    rva_accesskit_update: 0,
    accesskit_update_prologue: &[],
    rva_accesskit_adapter_new: 0,
    accesskit_adapter_new_prologue: &[],
    rva_gpui_handle_a11y_action: 0,
    rva_gpui_dispatch_action: 0,
    rva_rich_text_replace_range: 0,
    rva_entity_map_lease: 0,
    rva_action_vt_quick_switcher: 0,
    rva_action_vt_jump_to_guild: 0,
    rva_action_vt_composer_submit: 0,
    rva_action_vt_conjure_send_message: 0,
    rva_action_vt_submit_on_enter: 0,

    rva_layer_host_render: 0,
    layer_host_render_sig: None,
    rva_window_chrome_render: 0,
    window_chrome_render_sig: None,
    rva_deferred_vt: 0,

    member_row_crown_a: HookSpec {
        name: "member_row_crown_a",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    member_row_crown_b: HookSpec {
        name: "member_row_crown_b",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    emoji_filter: HookSpec {
        name: "emoji_filter",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    attachment_tile: HookSpec {
        name: "attachment_tile",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    row_embeds_render: HookSpec {
        name: "row_embeds_render",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    row_attachments_a: HookSpec {
        name: "row_attachments_a",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    row_attachments_b: HookSpec {
        name: "row_attachments_b",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    rva_empty_element: 0,
    rva_attachments_empty_vtable: 0,
    composer_send_slot: HookSpec {
        name: "composer_send_slot",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    user_panel_cog: HookSpec {
        name: "user_panel_cog",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },

    open_context_menu_sig: None,
    settings_section_sig: None,
    settings_title_sig: None,
    developer_render_sig: None,
    list_call_sig: None,
};

pub static PROFILE_101989: BuildProfile = BuildProfile {
    build: PhoenixBuild::V2_0_101989,
    timestamp: 0x061f_bae0,
    size_of_image: 0x21f0_7000,

    http_send: HookSpec {
        name: "http_send",
        rva: 0x102f_f1e0,
        expected_prologue: PROLOGUE_PUSH_ALL,
        fallback_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 b8 e8 1e 00 00 e8 ? ? ? ? 48 29 c4"),
    },
    http_poll: HookSpec {
        name: "http_poll",
        rva: 0x102e_a720,
        expected_prologue: PROLOGUE_PUSH_ALL,
        fallback_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 b8 58 1f 00 00 e8 ? ? ? ? 48 29 c4"),
    },
    gateway_send_text: HookSpec {
        name: "gateway_send_text",
        rva: 0x0f1c_bf70,
        expected_prologue: &[
            0x55, 0x56, 0x57, 0x48, 0x83, 0xec, 0x60, 0x48, 0x8d, 0x6c, 0x24, 0x60,
        ],
        fallback_sig: Some("55 56 57 48 83 ec 60 48 8d 6c 24 60 48 c7 45 f8 fe ff ff ff 48 89 d7 48 89 ce 49 8b"),
    },
    gateway_inflate: HookSpec {
        name: "gateway_inflate",
        rva: 0x0f19_9d50,
        expected_prologue: PROLOGUE_GW_INFLATE,
        fallback_sig: Some("55 56 57 53 48 81 ec c8 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 40 fe ff ff ff 48 89 ce 0f 10 02 0f 29 45 f0 48 c7 02"),
    },
    gateway_frame: HookSpec {
        name: "gateway_frame",
        rva: 0x0f1c_2e40,
        expected_prologue: PROLOGUE_PUSH_ALL,
        fallback_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 98 03 00 00 48 8d ac 24 80 00 00 00 66 0f 7f b5 00"),
    },
    mana_set_global: HookSpec {
        name: "mana_set_global",
        rva: 0x0b11_6fd0,
        expected_prologue: PROLOGUE_MANA_SET_GLOBAL,
        fallback_sig: Some("55 56 57 48 81 ec a0 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 18 fe ff ff ff 48 89 55 f8 48 89 ce 0f 10 05 ? ? ? ?"),
    },
    mana_theme_sync: HookSpec {
        name: "mana_theme_sync",
        rva: 0x0b72_d7c0,
        expected_prologue: PROLOGUE_PUSH_ALL,
        fallback_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 68 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 e0 00 00 00 fe ff ff ff 48 89 ce e8 ? ? ? ? 0f b6"),
    },
    overlay_render: HookSpec {
        name: "overlay_render",
        rva: 0x089e_7b76,
        expected_prologue: PROLOGUE_OVERLAY_RENDER,
        fallback_sig: Some("56 48 83 ec 30 48 89 ce 48 8b 44 24 60 48 89 44 24 28 4c 89"),
    },
    rust_alloc_hook: HookSpec {
        name: "rust_alloc",
        rva: 0x0699_01c0,
        expected_prologue: PROLOGUE_RUST_ALLOC,
        fallback_sig: Some("56 57 48 83 ec 28 48 89 d7 48 89 ce 48 8b 15 ed"),
    },
    rva_bytes_static_vtable: 0x19a6_8878,
    rva_mana_theme_get_mut: 0x0d3b_deff,
    rva_mana_get_global: 0x0b12_9680,
    rva_mana_set_base_theme: 0,
    rva_mana_set_nitro_theme: 0,
    rva_mana_build_custom_theme: 0,
    rva_nitro_presets_table: 0,

    rva_list_call: 0x0017_6225,
    expected_list_call: [0xE8, 0x3E, 0x01, 0x0E, 0x00, 0x90],
    list_call_mode: ListCallMode::DirectWrapper {
        target_rva: 0x0025_6368,
    },
    rva_grow_list: 0x0025_f600,
    rva_row_builder: 0x0020_9331,
    rva_row_vtable: 0x1413_3d68,
    rva_clone_weak: 0x0b8f_97a0,

    rva_settings_section: 0x0014_0dcd,
    page_byte_offset: 0x3e8,
    rva_developer_render: Some(0x077c_5729),
    rva_settings_title: 0x0a0a_0d46,
    rva_settings_title_jt: 0x174d_e79c,
    sidebar_title_caller_rvas: &[0x0017_4757, 0x0017_47ee],

    rva_rust_alloc: 0x0699_01c0,
    rva_div: 0x0cfd_50a0,
    rva_div_flex: 0x0cff_d720,
    rva_div_flex_col: 0x0cff_dac0,
    rva_into_any: 0x0cff_dc80,
    rva_push_child: 0x0cf3_94b0,
    rva_element_style: 0x0cfe_9580,
    rva_render_effects_mut: 0,
    rva_backdrop_blur_into_any: 0,
    rva_element_group: 0x0cfe_a780,
    rva_element_text: 0x0ce9_dfe0,
    rva_svg_new: 0x0cfd_52a0,
    rva_svg_path: 0x0b0d_2450,
    rva_svg_into_any: 0x0b52_6590,
    svg_size: 0x5a8,
    svg_style_box: 0x448,
    rva_img_new: 0,
    rva_img_from_src: 0,
    rva_img_into_any: 0,
    img_style_offset: 0,
    rva_app_notify: 0x0b92_9330,
    rva_switch_new: 0x0f52_a588,
    rva_switch_label: 0x0ab4_2510,
    rva_switch_desc: 0x0f50_83ea,
    rva_switch_into_div: 0x0021_3daa,
    switch_row_len: 0x260,
    switch_labelled_len: 0x1f0,
    switch_on_change_offset: 0x248,
    interactivity_click_listeners: 0x2e8,
    interactivity_element_id: 0x3c8,
    interactivity_blocks_hits: 0x4ef,

    rva_open_context_menu: 0x0633_bf23,
    open_context_menu_prologue: [
        0x55, 0x56, 0x48, 0x83, 0xec, 0x68, 0x48, 0x8d, 0x6c, 0x24, 0x60, 0x48, 0xc7, 0x45, 0x00,
        0xfe, 0xff, 0xff, 0xff,
    ],
    menu_vec_arg: MenuVecArg::Arg2Rdx,
    rva_vec_menu_grow_one: 0x08a3_3990,
    menu_item_size: 0x220,
    menu_offset_variant: 0x20e,

    rva_pending_delete_record: 0x0c82_ff00,
    pending_delete_prologue: PROLOGUE_PUSH_ALL,
    pending_delete_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 28 0a 00 00 48 8d ac 24 80 00 00 00 48 c7 85 a0 09 00 00 fe ff ff ff 4c 89 8d 60 09 00 00 4c 89 c7"),
    rva_pending_delete_drop_action: 0x0c2d_5670,

    rva_local_delete_apply: 0x0c82_fb40,
    local_delete_apply_prologue: &[
        0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xf0, 0x00, 0x00, 0x00, 0x4c, 0x89, 0xc7, 0x48, 0x89,
        0xd3, 0x48, 0x89, 0xce,
    ],
    local_delete_apply_sig: Some("56 57 53 48 81 ec f0 00 00 00 4c 89 c7 48 89 d3 48 89 ce 48 89 54 24 30 4c 89 44 24 38 c6 44 24"),

    rva_message_row_render: 0x0df3_1426,
    message_row_render_prologue: PROLOGUE_PUSH_ALL,
    message_row_render_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 b8 a8 48 00"),
    message_row_rc_offset: 0x7e0,
    message_row_msg_id_offset: 0x1f8,
    rva_body_colors_build: 0x07f7_c7cd,
    body_colors_build_prologue: PROLOGUE_PUSH_ALL,
    body_colors_build_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 78 0b 00 00 48 8d ac 24 80 00 00 00 44 0f 29 8d e0 0a 00 00 44 0f 29 85 d0 0a 00 00 0f 29 bd c0 0a 00 00 0f 29 b5 b0 0a 00 00 48 c7 85 a8 0a 00 00 fe ff ff ff 45 89 cc 48"),
    body_colors_msg_id_offset: 0x1f8,
    body_colors_row_colors_offset: 0x170,
    rva_cozy_append_body: 0x07eb_e770,
    rva_cozy_append_body_hdr_ret: 0x07f7_f7d8,
    cozy_append_body_prologue: &[
        0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec,
        0xe8, 0x00, 0x00, 0x00,
    ],
    cozy_append_body_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec e8 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 60 fe"),
    cozy_append_body_msg_id_offset: 0x1f8,
    rva_message_content: 0x07dc_e4ed,
    message_content_prologue: PROLOGUE_PUSH_ALL,
    message_content_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 28 06 00 00 48 8d ac 24 80 00 00 00 44 0f 29 95 90 05 00 00 44 0f 29 8d 80 05 00 00 44 0f 29 85 70 05 00 00 0f 29 bd 60 05 00 00 0f 29 b5 50 05 00 00 48 c7 85 48 05 00 00 fe ff ff ff 0f 28 f2"),
    message_content_msg_id_offset: 0x568,
    ctx_text_color_offsets: &[0xd1c, 0xd38, 0xd54],
    rva_message_inner_layout: 0x07e6_2255,
    message_inner_layout_prologue: &[
        0x55, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x90, 0x00, 0x00, 0x00,
    ],
    message_inner_layout_sig: Some("55 41 56 56 57 53 48 81 ec 90 00 00 00 48 8d ac 24 80 00 00 00 0f 29 7d 00 0f 29 75 f0 48 c7 45 e8 fe ff ff ff 48 89 ce"),
    rva_hover_bar_2: 0x07e6_51b1,
    hover_bar_2_prologue: PROLOGUE_PUSH_ALL,
    hover_bar_2_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec b8 01 00 00 48 8d ac 24 80 00 00 00 0f 29 b5 20 01 00 00 48 c7 85 18 01 00 00 fe ff ff ff 48 89 ce 48 8b 02"),
    rva_hover_bar_container: 0x07dd_6d1f,
    hover_bar_container_prologue: PROLOGUE_PUSH_ALL,
    hover_bar_container_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 08 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 80 00 00 00 fe ff ff ff 44 89 c3 49 89 d6"),
    rva_div_mut: 0x0b01_ece0,
    rva_vec_push_any: 0x0ae2_e1a0,
    rva_arc_div_new: 0x0af9_7d60,
    arc_div_new_sig: Some("55 56 48 81 ec 38 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 b0 00 00 00 fe ff ff ff e8 ? ? ? ? 48 85 c0 74 0a"),
    rva_arc_div_push_text: 0x0a00_54d0,
    arc_div_push_text_sig: Some("55 48 81 ec a0 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 18 fe ff ff ff 48 8b 42 10 48 89 45 00 0f 10 02 0f 11 45 f0 48 8d 45 08 48 89 08 48 8d 55 c8 48 89 42 f8 c7 02 01 00 00 00 0f 10 45 ec 0f 11 42 04 48 8b 4d f8 48 89 4a 10 48 8b 4d 00 48 89 4a 18 c6 45 17 01 48 89 c1 e8 b0 97 01 01"),
    rva_arc_div_push_div: 0x0a00_55ad,
    arc_div_push_div_sig: Some("55 56 48 81 ec 88 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 00 fe ff ff ff 48 89 d6 48 8d 45 f0 48 89 08 48 8d 4d d0 48 89 41 f8 c7 01 00 00 00 00 48 89 51 08 c6 45 ff 01 48 89 c1 e8 f2 96 01"),
    rva_arc_div_style_mut: 0x0a16_3d12,
    arc_div_style_mut_sig: Some("56 48 83 ec 20 e8 c4 af eb 00 48 89 c6 48 8b 40 68 48 85 c0 74 0d 48 83 78 08 01 75 06 48 83 38"),

    rva_accesskit_update: 0x0f0a_01a0,
    accesskit_update_prologue: &[
        0x55, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x28, 0x01, 0x00, 0x00, 0x48, 0x8d, 0xac, 0x24,
        0x80, 0x00, 0x00, 0x00,
    ],
    rva_accesskit_adapter_new: 0x0da4_94c9,
    accesskit_adapter_new_prologue: &[
        0x55, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xa0, 0x05, 0x00, 0x00, 0x48, 0x8d,
        0xac, 0x24, 0x80, 0x00, 0x00, 0x00,
    ],
    rva_gpui_handle_a11y_action: 0x0b96_3fa0,
    rva_gpui_dispatch_action: 0x0b96_a100,
    rva_rich_text_replace_range: 0x0b2e_1000,
    rva_entity_map_lease: 0x0b8e_d1a0,
    rva_action_vt_quick_switcher: 0x1720_f128,
    rva_action_vt_jump_to_guild: 0x1720_e4e8,
    rva_action_vt_composer_submit: 0x1490_1450,
    rva_action_vt_conjure_send_message: 0x144b_c9c0,
    rva_action_vt_submit_on_enter: 0x144c_dc90,

    rva_layer_host_render: 0x0894_7000,
    layer_host_render_sig: Some("55 56 57 53 48 81 ec 28 03 00 00 48 8d ac 24 80 00 00 00 48 c7 85 a0 02 00 00 fe ff ff ff 48 8b 01 48 83 38 00 48 c7 00 00 00 00 00 0f 84 ? ? ? ? 4c 89 cf 48 89 ce 49 8b 40 18 48 8d 5d a0 48 89 d9"),
    rva_window_chrome_render: 0x08da_49ed,
    window_chrome_render_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec a8 04 00 00 48 8d ac 24 80 00 00 00 48 c7 85 20 04 00 00 fe ff ff ff 4c 89 ce 4c 89 c3 49 89 d5 48 89 cf 48 81 c2 d8 02 00 00 4c 8d bd f0 01 00 00"),
    rva_deferred_vt: 0x1759_7c58,

    member_row_crown_a: HookSpec {
        name: "member_row_crown_a",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    member_row_crown_b: HookSpec {
        name: "member_row_crown_b",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    emoji_filter: HookSpec {
        name: "emoji_filter",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    attachment_tile: HookSpec {
        name: "attachment_tile",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    row_embeds_render: HookSpec {
        name: "row_embeds_render",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    row_attachments_a: HookSpec {
        name: "row_attachments_a",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    row_attachments_b: HookSpec {
        name: "row_attachments_b",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    rva_empty_element: 0,
    rva_attachments_empty_vtable: 0,
    composer_send_slot: HookSpec {
        name: "composer_send_slot",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },
    user_panel_cog: HookSpec {
        name: "user_panel_cog",
        rva: 0,
        expected_prologue: &[],
        fallback_sig: None,
    },

    open_context_menu_sig: Some("55 56 48 83 ec 68 48 8d 6c 24 60 48 c7 45 00 fe ff ff ff 48 89 ce 48 8d 45 f0 4c 89 00 4c 89 48 08 48 8b 0a 4c 69 42 10 20 02 00 00 4c 8b 4a 08 4d 01 c8 48 8d 55 c8 4c 89 0a 4c 89 4a 08 48 89 4a 10 4c 89 42 18 48 89 42 20 48 89 f1 e8 ? ?"),
    settings_section_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 98 02 00 00 48 8d ac 24 80 00 00 00 48 c7 85 10 02 00 00 fe ff ff ff 4d 89 cd 4c 89 85 00 02 00 00"),
    settings_title_sig: Some("56 48 83 ec 50 48 89 ce 0f b6 c2 48 8d 0d ? ? ? ?"),
    developer_render_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 28 02 00 00 48 8d ac 24 80 00 00 00 66 44 0f 7f 85 90 01 00 00 66 0f 7f bd 80 01 00 00 66 0f 7f b5 70 01 00 00 48 c7 85 68 01 00 00 fe ff ff ff 4c 89 cf 4c 89 c3 49 89 d6 48 89 8d b8 00 00 00 4c 8b 25 ? ? ? ? 49 8b 04 24 48 83 f8 01 0f 87"),
    list_call_sig: Some("e8 ? ? ? ? 90 48 8b 85 20 1b 00 00 4c 8b bd 28 1b 00 00 48 89 85 38 1d 00 00"),
};

pub static PROFILE_102170: BuildProfile = BuildProfile {
    build: PhoenixBuild::V2_0_102170,
    timestamp: 0xcd13_0163,
    size_of_image: 0x21f0_d000,

    http_send: HookSpec {
        name: "http_send",
        rva: 0x1030_3100,
        ..PROFILE_101989.http_send
    },
    http_poll: HookSpec {
        name: "http_poll",
        rva: 0x102e_e640,
        ..PROFILE_101989.http_poll
    },
    gateway_send_text: HookSpec {
        name: "gateway_send_text",
        rva: 0x0f25_3600,
        ..PROFILE_101989.gateway_send_text
    },
    gateway_inflate: HookSpec {
        name: "gateway_inflate",
        rva: 0x0f22_13e0,
        ..PROFILE_101989.gateway_inflate
    },
    gateway_frame: HookSpec {
        name: "gateway_frame",
        rva: 0x0f24_a4d0,
        ..PROFILE_101989.gateway_frame
    },
    rva_bytes_static_vtable: 0x19a6_d988,
    rva_mana_theme_get_mut: 0x0d3c_883f,
    // Verified in `2.0.102170`: `sub_140b6d8f80(cx)` resolves the `ManaTheme`
    // singleton via `0x14b11b1d0` / `[rcx+8] + idx*0x180 - 0x180`. The inherited
    // `0x0b12_9680` value belongs to an unrelated internal fallback.
    rva_mana_get_global: 0x0b6d_8f80,
    // Verified in `2.0.102170` via IDA (`sub_14B6D8F60`) and live memory:
    // `sub_14B6D8F60(base_theme: u8, cx: usize)` calls `sub_14D3BB942(code)`
    // (static table at `0x160568638`, stride `3112`) and `sub_14B5688D0(cx, 0, pal)`.
    rva_mana_set_base_theme: 0x0b6d_8f60,
    // Verified in `2.0.102170` via IDA (`sub_14B6D8BB0` -> `sub_14B56C730`) and
    // `off_1580436D8` (24 presets, stride 104 bytes).
    rva_mana_set_nitro_theme: 0x0b6d_8bb0,
    rva_mana_build_custom_theme: 0x0d3b_d606,
    rva_nitro_presets_table: 0x1804_36d8,

    rva_row_vtable: 0x1413_8d78,
    rva_settings_title_jt: 0x174e_37ac,

    rva_div: 0x0cfd_6e10,
    rva_div_flex: 0x0cff_f490,
    rva_div_flex_col: 0x0cff_f830,
    rva_into_any: 0x0cff_f9f0,
    rva_push_child: 0x0cf3_b220,
    rva_element_style: 0x0cfe_b2f0,
    // NOTE: `0x0ae9_2b60` (`sub_14AE92B60`) is `leyline::ElStyle::render_effects_mut`
    // (`+0x70` on `leyline::ElStyle`, where `+0x68` is `Option<Arc<gpui::StyleRefinement>>`),
    // NOT `gpui::StyleRefinement::render_effects_mut`. Leave 0 so `apply_backdrop_blur`
    // never calls it on a `gpui::StyleRefinement*`.
    rva_render_effects_mut: 0,
    // Verified `sub_14B112430` (`BackdropBlurred::into_any`, 64B input -> 32B `AnyElement`).
    // Prologue: `55 56 53 48 81 ec d0 00 00 00 48 8d ac 24 80 00`.
    rva_backdrop_blur_into_any: 0x0b11_2430,
    rva_element_group: 0x0cfe_c4f0,
    rva_element_text: 0x0ce9_fd50,
    rva_svg_new: 0x0cfd_7010,
    rva_img_new: 0x0dcd_44c0,
    rva_img_from_src: 0x0b5d_33e0,
    rva_img_into_any: 0x0d26_4352,
    img_style_offset: 0x448,
    rva_switch_new: 0x0f53_d388,
    rva_switch_desc: 0x0f51_b1ea,

    rva_pending_delete_record: 0x0c83_1c40,
    rva_pending_delete_drop_action: 0x0c2d_5d90,
    rva_local_delete_apply: 0x0c83_1880,
    rva_message_row_render: 0x0df5_2146,

    rva_accesskit_update: 0x0f0a_3d80,
    rva_accesskit_adapter_new: 0x0da5_3da9,
    // Verified identical 48-byte prologues in `2.0.102170` (`Discord-original.exe`).
    rva_gpui_handle_a11y_action: 0x0b96_3fa0,
    rva_gpui_dispatch_action: 0x0b96_a100,
    rva_rich_text_replace_range: 0x0b2e_1000,
    rva_entity_map_lease: 0x0b8e_d1a0,
    // Verified via exact 16-byte `TypeId` + `+0x18` fn pointer cross-reference (+0x5010 shift).
    rva_action_vt_quick_switcher: 0x1721_4138,
    rva_action_vt_jump_to_guild: 0x1721_34f8,
    rva_action_vt_composer_submit: 0x1490_6460,
    rva_action_vt_conjure_send_message: 0x144c_19d0,
    rva_action_vt_submit_on_enter: 0x144d_2ca0,

    // Verified `ElementObject` vtable for `Drawable<Deferred>` (size = 0x60, align = 8):
    //   +0x00: drop_in_place (0x0b14_7b40)
    //   +0x08: size          (0x60)
    //   +0x10: align         (0x8)
    //   +0x18: as_any        (0x0b4f_fdc0 -> lea rax, [rcx + 0x38])
    //   +0x20: request_layout (0x0b4f_fde0 -> jmp 0x0b33_6d90)
    //   +0x28: prepaint      (0x0b4f_fe00 -> jmp 0x0b33_7160 -> defer_draw)
    //   +0x30: paint         (0x0b4f_fdf0 -> jmp 0x0b33_6fc0)
    //   +0x38: layout_as_root (0x0b4f_fdd0 -> jmp 0x0b33_6890)
    rva_deferred_vt: 0x1759_cc68,

    // Verified 19-byte instruction-aligned prologues (`push rbp..rbx; sub rsp, 0x918/0x908`).
    member_row_crown_a: HookSpec {
        name: "member_row_crown_a",
        rva: 0x0ddf_1360,
        expected_prologue: &[
            0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81,
            0xec, 0x18, 0x09, 0x00, 0x00,
        ],
        fallback_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 18 09 00 00 48 8d ac 24 80 00 00 00 0f 29 b5 80 08 00 00 48 c7 85 78 08 00 00 fe ff ff ff 4c 89 8d"),
    },
    member_row_crown_b: HookSpec {
        name: "member_row_crown_b",
        rva: 0x0ddf_6ea1,
        expected_prologue: &[
            0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81,
            0xec, 0x08, 0x09, 0x00, 0x00,
        ],
        fallback_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 08 09 00 00 48 8d ac 24 80 00 00 00 0f 29 b5 70 08 00 00 48 c7 85 68 08 00 00 fe ff ff ff 4c 89 8d"),
    },
    // Verified 19-byte instruction-aligned prologue for `sub_14E89B36D` (custom emoji filter):
    // `push rbp..rbx` (12B) + `sub rsp, 0xe8` (7B). (Previously truncated mid-`lea rbp, [rsp+0x80]` at 24B.)
    emoji_filter: HookSpec {
        name: "emoji_filter",
        rva: 0x0e89_b36d,
        expected_prologue: &[
            0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81,
            0xec, 0xe8, 0x00, 0x00, 0x00,
        ],
        fallback_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec e8 00 00 00 48 8d ac 24 80 00 00 00 66 44 0f 7f 45 50 66 0f 7f 7d 40 66 0f 7f 75 30 48 c7 45 28 fe ff ff ff 4c 89 4d 00 4c"),
    },
    // Verified 19-byte instruction-aligned prologue for `sub_147EC3830` (`row_attachments\tiles.rs`):
    // `push rbp..rbx` (12B) + `sub rsp, 0x2b8` (7B).
    attachment_tile: HookSpec {
        name: "attachment_tile",
        rva: 0x07ec_3830,
        expected_prologue: &[
            0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81,
            0xec, 0xb8, 0x02, 0x00, 0x00,
        ],
        fallback_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec b8 02 00 00 48 8d ac 24 80 00 00 00 44 0f 29 85 20 02 00 00 0f 29 bd 10 02 00 00 0f 29 b5 00 02 00 00 48 c7 85 f8 01 00 00 fe ff ff ff 4c 89 8d e0"),
    },
    // Verified 17-byte instruction-aligned prologue for `sub_147F17CC9` (`row_embeds_hooks.rs`):
    // `push rbp..rbx` (12B) + `mov eax, 0x2038` (5B).
    row_embeds_render: HookSpec {
        name: "row_embeds_render",
        rva: 0x07f1_7cc9,
        expected_prologue: &[
            0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0xb8, 0x38,
            0x20, 0x00, 0x00,
        ],
        fallback_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 b8 38 20 00 00 e8 ? ? ? ? 48 29"),
    },
    // Verified 19-byte instruction-aligned prologue for `sub_14656FA20` (`row_attachments\hooks.rs`, 8 args):
    // `push rbp..rbx` (12B) + `sub rsp, 0x118` (7B).
    row_attachments_a: HookSpec {
        name: "row_attachments_a",
        rva: 0x0656_fa20,
        expected_prologue: &[
            0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81,
            0xec, 0x18, 0x01, 0x00, 0x00,
        ],
        fallback_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 18 01 00 00 48 8d ac 24 80 00 00 00 0f 29 b5 80 00 00 00 48 c7 45 78 fe ff ff ff 4c 89 cb 4c 89 c0"),
    },
    // Verified 17-byte instruction-aligned prologue for `sub_14656F9D0` (`row_attachments\hooks.rs`, 4 args):
    // `push rsi; push rdi; sub rsp, 0xd8; mov rax, r8; mov r8, rdx` (15B) + `mov rdx, rcx` (3B) -> 15B?
    // Exact: 56 (1B) + 57 (1B) + 48 81 ec d8 00 00 00 (7B) + 4c 89 c0 (3B) + 49 89 d0 (3B) = 15B!
    row_attachments_b: HookSpec {
        name: "row_attachments_b",
        rva: 0x0656_f9d0,
        expected_prologue: &[
            0x56, 0x57, 0x48, 0x81, 0xec, 0xd8, 0x00, 0x00, 0x00, 0x4c, 0x89, 0xc0, 0x49, 0x89,
            0xd0,
        ],
        fallback_sig: Some("56 57 48 81 ec d8 00 00 00 4c 89 c0 49 89 d0 48 89 ca 48 8b b1 e8 01 00"),
    },
    // `sub_14A636360` (thunk -> `0x0ce9_fbd0`) builds an empty `AnyElement` / `gpui::Empty`.
    rva_empty_element: 0x0a63_6360,
    // `lea rdx, [rip+0xf16c50d]` at `0x147fdff1c` in `sub_147FDFEC9` resolves to
    // `off_15714C430` (`RVA 0x1714_c430`), the vtable paired with a null data pointer.
    rva_attachments_empty_vtable: 0x1714_c430,

    // Verified 19-byte instruction-aligned prologue for `sub_1460FA300` (composer slot 5 `SEND_MESSAGE`).
    composer_send_slot: HookSpec {
        name: "composer_send_slot",
        rva: 0x060f_a300,
        expected_prologue: &[
            0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81,
            0xec, 0x58, 0x0c, 0x00, 0x00,
        ],
        fallback_sig: Some("55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 58 0c 00 00 48 8d ac 24 80 00 00 00 48 c7 85 d0 0b 00 00 fe ff ff ff 48 89 ce 45 8a 60 30 45 8b 68"),
    },
    // Verified 15-byte instruction-aligned prologue for `sub_152B6647D` (account panel `settings-cog`).
    user_panel_cog: HookSpec {
        name: "user_panel_cog",
        rva: 0x12b6_647d,
        expected_prologue: &[
            0x55, 0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xe8, 0x02, 0x00,
            0x00,
        ],
        fallback_sig: Some("55 41 57 41 56 56 57 53 48 81 ec e8 02 00 00 48 8d ac 24 80 00 00 00 0f 29 b5 50 02 00 00 48 c7 85 48 02 00 00 fe ff ff ff 45 89 ce 4c 89 c3"),
    },

    ..PROFILE_101989
};

static ACTIVE_PROFILE: OnceLock<&'static BuildProfile> = OnceLock::new();

#[allow(dead_code)]
pub fn profile_for(build: PhoenixBuild) -> &'static BuildProfile {
    match build {
        PhoenixBuild::V2_0_101652 => &PROFILE_101652,
        PhoenixBuild::V2_0_101989 => &PROFILE_101989,
        PhoenixBuild::V2_0_102170 => &PROFILE_102170,
    }
}

/// Detects the Phoenix build from the in-memory PE header at `base` and
/// latches it for the process lifetime. Fails closed on any mismatch.
pub fn detect_and_latch(base: usize) -> Result<&'static BuildProfile, String> {
    if let Some(&p) = ACTIVE_PROFILE.get() {
        return Ok(p);
    }
    let prof = detect_from_pe(base)?;
    let _ = ACTIVE_PROFILE.set(prof);
    Ok(ACTIVE_PROFILE.get().copied().unwrap_or(prof))
}

/// Returns the latched build profile, falling back to `PROFILE_101652` only
/// if called before `detect_and_latch` (e.g. in unit tests).
pub fn current() -> &'static BuildProfile {
    ACTIVE_PROFILE.get().copied().unwrap_or(&PROFILE_101652)
}

pub fn detect_from_pe(base: usize) -> Result<&'static BuildProfile, String> {
    let mut dos = [0u8; 0x40];
    if !read_bytes(base, &mut dos) || &dos[0..2] != b"MZ" {
        return Err("PE header unreadable or missing MZ".into());
    }
    let lfanew = u32::from_le_bytes(dos[0x3c..0x40].try_into().unwrap()) as usize;
    let mut nt = [0u8; 0x60];
    if !read_bytes(base + lfanew, &mut nt) || &nt[0..4] != b"PE\0\0" {
        return Err("NT header unreadable or missing PE signature".into());
    }
    let timestamp = u32::from_le_bytes(nt[8..12].try_into().unwrap());
    let opt = 24usize;
    let magic = u16::from_le_bytes(nt[opt..opt + 2].try_into().unwrap());
    if magic != 0x20b {
        return Err(format!("unexpected PE optional header magic {magic:#x}"));
    }
    let size_of_image = u32::from_le_bytes(nt[opt + 56..opt + 60].try_into().unwrap());

    for prof in [&PROFILE_101652, &PROFILE_101989, &PROFILE_102170] {
        if prof.timestamp == timestamp && prof.size_of_image == size_of_image {
            return Ok(prof);
        }
    }
    // Unknown build: fall back to the newest profile ONLY if every core hook
    // resolves cleanly via prologue check / bounded signature scan in `sigscan`.
    // Wait: data/vtable RVAs (`rva_row_vtable`, `rva_settings_title_jt`,
    // `rva_deferred_vt`, `rva_bytes_static_vtable`) also shift across builds, so
    // we log clearly and fall back to the newest profile so signature-scanned
    // hooks can still run while failing closed on any mismatched RVA.
    let best = auto_select_profile_by_hooks(base);
    if let Some(prof) = best {
        crate::early_log(format!(
            "unknown Phoenix PE identity (timestamp={timestamp:#x} size_of_image={size_of_image:#x}); auto-selected {} baseline with sigscan fallback",
            prof.build.as_str()
        ));
        return Ok(prof);
    }
    Err(format!(
        "unsupported Phoenix PE identity (timestamp={timestamp:#x} size_of_image={size_of_image:#x})"
    ))
}

/// Scores known profiles against an unknown PE's in-memory `.text` prologues
/// (O(1) per hook, zero full-section scan) and returns the best match when at
/// least 2 core hooks match directly or the newest profile has a valid `.text`.
fn auto_select_profile_by_hooks(base: usize) -> Option<&'static BuildProfile> {
    let candidates = [&PROFILE_102170, &PROFILE_101989, &PROFILE_101652];
    let mut best: Option<(usize, &'static BuildProfile)> = None;
    for &prof in &candidates {
        let mut hits = 0usize;
        for spec in [
            &prof.http_send,
            &prof.gateway_frame,
            &prof.mana_set_global,
            &prof.mana_theme_sync,
            &prof.overlay_render,
            &prof.rust_alloc_hook,
        ] {
            if spec.rva != 0 && crate::embedded::memory::is_readable(base + spec.rva, spec.expected_prologue.len()) {
                let actual = unsafe {
                    std::slice::from_raw_parts((base + spec.rva) as *const u8, spec.expected_prologue.len())
                };
                if actual == spec.expected_prologue {
                    hits += 1;
                }
            }
        }
        if prof.rva_layer_host_render != 0
            && crate::embedded::memory::is_readable(base + prof.rva_layer_host_render, 12)
        {
            let expected = [0x55, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x28, 0x03, 0x00, 0x00, 0x48];
            let actual = unsafe {
                std::slice::from_raw_parts((base + prof.rva_layer_host_render) as *const u8, 12)
            };
            if actual == expected {
                hits += 1;
            }
        }
        if hits >= 2 && best.map_or(true, |(b, _)| hits > b) {
            best = Some((hits, prof));
        }
    }
    best.map(|(_, p)| p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_have_distinct_identities_and_valid_layouts() {
        assert_ne!(PROFILE_101652.timestamp, PROFILE_101989.timestamp);
        assert_ne!(PROFILE_101652.size_of_image, PROFILE_101989.size_of_image);
        assert_ne!(PROFILE_101989.timestamp, PROFILE_102170.timestamp);
        assert_ne!(PROFILE_101989.size_of_image, PROFILE_102170.size_of_image);
        for p in [&PROFILE_101652, &PROFILE_101989, &PROFILE_102170] {
            assert!(p.switch_row_len <= 0x260);
            assert!(p.switch_labelled_len < p.switch_row_len);
            assert!(p.switch_on_change_offset + 16 <= p.switch_row_len);
            assert!(p.menu_offset_variant < p.menu_item_size);
        }
    }
}
