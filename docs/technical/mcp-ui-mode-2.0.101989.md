# MCP `UiInteraction` Mode — Discord Phoenix 2.0.101989

## Goal

Implement TODO E3 (`1. UI Interaction (Recommended)` / `McpMode::UiInteraction`) so the embedded MCP server drives Discord Phoenix's native UI directly without calling self-bot REST endpoints or reading the raw user token.

## Target Binary

- Build: Discord Phoenix `2.0.101989` (Windows x64)
- Isolated test copy: `local/phoenix-iso-test/Discord.exe` (size `569,340,856` bytes)

## Observations (Verified on `Discord.exe` `2.0.101989` + Live Isolated UIA Probe)

1. **AccessKit + Windows UI Automation (`uiautomationcore.dll`)**:
   - Static string scan confirms `accesskit-0.25.2`, `accesskit_windows`, and `uiautomationcore.dll` import.
   - Live `UIAutomationClient` enumeration against the isolated `Zed::Window` (`GetCurrentProcessId()`) exposes structured `AutomationId`s and standard UIA patterns:
     - `TreeItem#rail-home` (`SelectionItemPattern`): Direct Messages / Home view.
     - `TreeItem#rail-guild` (`SelectionItemPattern`): Guild rail items.
     - `Hyperlink#sidebar-channel` / `Button#sidebar-channel` (`InvokePattern` / `SelectionItemPattern`): Channel sidebar entries, paired immediately with `Group#channel-actions-<channel_id>`.
     - `Group#chat-messages-<channel_id>-<message_id>`: Message rows (`Name` contains author/summary).
     - `Group#message-content-<message_id>`: Message body text (`Name` contains message content).
     - `Edit#chat-composer` (`ValuePattern`, `ExpandCollapsePattern`, `TextPattern`): Chat input box; read-only channels report `ValuePattern.IsReadOnly == true` or permission placeholder.
     - `Button#user-panel-account`: Current user account panel button.

2. **COM `IUIAutomation` Binding (`crates/pv-loader/src/embedded/mcp/ui_backend.rs`)**:
   - Verified vtable slot indices against Windows SDK `10.0.26100.0\um\UIAutomationClient.h`:
     - `IUIAutomation`: `ElementFromHandle` `[6]`, `CreateTrueCondition` `[21]`, `CreatePropertyCondition` `[23]` (Win64 passes 24-byte `VARIANT` by `*const Variant`).
     - `IUIAutomationElement`: `SetFocus` `[3]`, `FindAll` `[6]`, `GetCurrentPattern` `[16]`, `get_CurrentName` `[23]`, `get_CurrentAutomationId` `[29]`.
     - `IUIAutomationElementArray`: `get_Length` `[3]`, `GetElement` `[4]`.
     - `IUIAutomationInvokePattern`: `Invoke` `[3]`.
     - `IUIAutomationValuePattern`: `SetValue` `[3]`, `get_CurrentIsReadOnly` `[5]`.
     - `IUIAutomationSelectionItemPattern`: `Select` `[3]`, `get_CurrentIsSelected` `[6]`.

3. **Safety & Gate Integration (`crates/pv-loader/src/embedded/mcp/exec.rs`)**:
   - `dispatch_inner` and `execute_approved_tool` route `McpMode::UiInteraction` calls through `ui_backend::execute_ui_tool_with(&Win32UiaDriver, ...)`.
   - `read_only`, `require_approval`, `dry_run`, and `allowed_channels` / `allowed_guilds` / `allowed_users` apply identically to UI operations, including a runtime check against the active UI `channel_id` before typing/sending.
   - Tools without a native UI counterpart fail closed with `unsupported_in_ui_mode`.

### 4. In-Process Embedded AccessKit ABI (`Discord.exe` `2.0.101989`, 2026-12-21)

Per user direction, `UiInteraction` mode is pivoting away from external `IUIAutomation` COM / `HWND` / `PostMessageW` window manipulation to **direct in-process embedded AccessKit hooks** inside `Discord.exe`.

**Observed static facts (bounded disassembly via `local/tools/disasm_rva.py`)**:
- **`WindowsWindow` AccessKit fields**:
  - `0x0f0a_01a0` (`update_if_active`, vtable slot `.rdata` `0x18a4e1e8`): prologue `55 56 57 53 48 81 ec 28 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 a0 00`. Called with `rcx = *const *mut WindowsWindowInner`, `rdx = *mut TreeUpdate`.
  - `win + 0x1980`: `RefCell` borrow counter (`0` unborrowed, `-1` mutably borrowed).
  - `win + 0x1988`: `Option<accesskit_windows::Adapter>` (tag `0xff` = `None`, `0` = inactive, `1` = initial, `2` = active).
  - `win + 0x19a8` (`r15 + 0x1998` inside `0xf074000` `handle_wm_getobject`): `ActivationHandler` fat pointer `(data, vtable)`; `0xf03fa9e` calls `vtable + 0x28` (`request_initial_tree`).
  - Even when `win + 0x1988 == 0xff`, `0xf0a01a0` receives the live `TreeUpdate` before dropping it at `0xf0a02c2`.
- **`TreeUpdate` (`0x68` bytes at `rdx` of `0xf0a01a0`)**:
  - `+0x00`: `Vec<(NodeId, Node)>` (`cap`, `ptr`, `len`), element stride `0x88` bytes (`0x12130eda`: `NodeId` `u64` at `+0x00`, `Node` `0x80` bytes at `+0x08`).
  - `+0x18`: `Option<Tree>` (56 bytes, `0xfffffffffffffffe` = `None`).
  - `+0x50`: `TreeId` (16 bytes, `0` = `TreeId::ROOT`).
  - `+0x60`: `focus: NodeId` (`u64`).
- **`AdapterInner` & `ActionHandler::do_action` (`0xda494c9`, `0x2d0` bytes)**:
  - Only two callers in `.text`: `0xf03fb61` and `0xf03fd4c`.
  - Signature: `(rcx=hwnd, rdx=*mut Tree, r8=action_handler.data, r9=action_handler.vtable, stack+0x20=is_focused: u8) -> *mut AdapterInner`.
  - Prologue: `55 41 56 56 57 53 48 81 ec a0 05 00 00 48 8d ac 24 80 00 00 00 48 c7 85`.
  - `AdapterInner + 0x10` = `action_handler.data` (`Arc`), `+ 0x18` = `action_handler.vtable`.
  - `vtable + 0x18` = `fn do_action(&mut self, request: ActionRequest)` (dispatched via CFG thunk `0x1aec11a0`).
- **`ActionRequest` (`0x48` bytes, stack-constructed in `accesskit_windows`)**:
  - `+0x00`: `ActionData` discriminant (`0xffffffff` = `None`, `1` = `Value(String)` with ptr at `+0x08` and len at `+0x10`, `2` = `NumericValue(f64)`).
  - `+0x18..+0x38`: target tree/node (`TreeId` + `NodeId`).
  - `+0x38`: extra.
  - `+0x40`: `u8` `Action` discriminant (`0x00`=`Click`, `0x01`=`Focus`, `0x0f`=`ScrollIntoView`, `0x12`=`ShowContextMenu`?, `0x14`=`SetValue`).
- **`PropertyValue` (`0x28` bytes, `0x113258d9` / `0x11d76984`..`0x11d76acc`)**:
  - Tag `3` = `String` (`+0x10` ptr, `+0x18` len); tag `4` = `f64` (`+0x08`); tag `5` = `f32` (`+0x04`); tag `6` = `usize` (`+0x08`); tag `10` = string slice (`+0x10` ptr, `+0x18` len); tag `11` = `u8` enum (`+0x01`).
- **Known `AutomationId` literals in `.rdata`**:
  - `rail-home` (`0x143c9732`), `rail-guild` (`0x143ca181`), `sidebar-channel` (`0x1462527c`), `channel-actions-` (`0x1702d8dd`), `chat-messages-` (`0x14952780`), `message-content-` (`0x1495f3ae`), `chat-composer` (`0x148f7f42`), `user-panel-account` (`0x1a605905`).

- **Observed live on `local/phoenix-iso-test/Discord.exe` (`2.0.101989`, 2026-12-21)**:
  - Both in-process hooks installed cleanly and fired:
    - `ui_accesskit: hooked accesskit_update at RVA 0xf0a01a0`
    - `ui_accesskit: hooked accesskit_adapter_new at RVA 0xda494c9`
    - `[ak] adapter_new #1: captured ActionHandler data=... vtable=... focused=0`
    - `[ak] update #1..#3: nodes=7 has_tree=true tree_id=(0x0,0x0) focus=0x0`
  - Live `[ak-prop]` probe (2026-12-22) confirmed exact `accesskit::Node` (`0x80` bytes) layout and `PropertyId` indices:
    - `+0x00`: `cap: u64`
    - `+0x08`: `props_ptr: *const PropertyValue` (stride `0x28` bytes)
    - `+0x10`: `props_len: u64`
    - `+0x18`: `indices: [u8; 0x57]` (`0x57` sentinel for unset property)
    - `+0x7c`: `Role: u8` (`0x09` = Button)
    - `+0x7d`: `flags: u8`
    - `PropertyId 0x0f`: `Label` / accessible name on GPUI buttons (`rail-home`, `rail-guild`)
    - `PropertyId 0x11`: `Description` / secondary label (verified via `0xda447be`)
    - `PropertyId 0x13`: `AuthorId` (`AutomationId`, e.g. `"rail-home"`, `"rail-guild"`)
    - `PropertyId 0x1c`: `Value` (verified via `0xda45228`)
  - Live MCP calls (`mode: "ui_interaction"`, zero `IUIAutomation`/`HWND`/`PostMessageW`, zero REST, zero raw token):
    - `get_current_user` returned `{"source":"embedded_accesskit","display_label":"管理個人資料和狀態"}`.
    - `get_basic_guild` returned live `visible_guilds` from the in-process tree.
    - `list_private_channels` dispatched `ActionHandler::do_action(ActionKind::Click)` on `rail-home` without crashing and returned `status: "ok"`.
    - `disabled_tools: ["list_private_channels"]` filtered `tools/list` from `257` to `256` and returned `tool_disabled` on `tools/call`.
    - `send_message` with `dry_run: true` returned `approval_would_be_required: true, mode: "ui_interaction"`.
    - `get_guild_audit_log` returned `unsupported_in_ui_mode`.
    - `mcp-audit.jsonl` recorded detailed `tool_called` entries (`mode`, `outcome`, `risk`, `duration_ms`, `args`).
  - All `local/phoenix-iso-test/Discord.exe` processes were stopped after testing and `local/iso-bundle/mcp-settings.json` was restored to `"mode": "api_request"`, `"disabled_tools": []`.

**Remaining / Next**:
- Confirm and commit the GPUI `MCP` tab UI changes in `crates/pv-loader/src/embedded/pages.rs`.
- Optional: add dedicated UI guild-selection navigation helper if needed for automated channel/message switching when no guild is initially selected.

## Live Verification Update (Embedded AccessKit, `2.0.101989`)

- **Observed & Verified**:
  - Replaced external `IUIAutomation` / `HWND` / `PostMessageW` with in-process `EmbeddedAccessKitDriver` (`crates/pv-loader/src/embedded/ui_accesskit.rs`).
  - Verified live hooks on `local/phoenix-iso-test/Discord.exe` with zero crashes:
    - `accesskit_update` (`RVA 0x0f0a_01a0`, unique 40-byte auto-relocation signature)
    - `accesskit_adapter_new` (`RVA 0x0da4_94c9`, unique 40-byte auto-relocation signature)
    - `gpui_handle_a11y_action` (`RVA 0x0b96_3fa0`, unique 48-byte auto-relocation signature)
  - Verified `accesskit::Node` (`0x80` bytes) layout: `+0x70 actions: u32` bitmask (`rail-home`/`rail-guild` = `0x3` Click|Focus; `user-panel-account` = `0x1b` Click|Focus|Collapse|Expand).
  - Verified `ActionHandler::do_action` (`vtable 0x18a7_87d0`, `+0x18` `0xee9c810`) -> inner callback `0xb8b0cc0` -> `0xcf36280` -> `0xcf369b0` -> `0xcfe4d80` -> `0xb81fe30` -> `0xb885800` -> `0xb963fa0` (`handle_accessibility_action`).
  - Verified `handle_accessibility_action` (`0xb963fa0`) checks custom handlers at `[window + 0x2918]` and falls back only to `Click` (`0`), `Focus` (`1`), and `Blur` (`2`); unhandled actions log `"Unhandled a11y action: "` (`.rdata` `0x17e88ff0`).
  - Verified `DispatchTree.nodes.len()` at `[window + 0xa80 + 0x58]` (`0xad8`, observed `3817`).
  - Verified `nav::JumpToGuild` (`vtable 0x1720_e4e8`) expects a rail index (`Ctrl/Cmd + 1–9`), not a guild snowflake ID.
  - Verified `nav::QuickSwitcher` (`vtable 0x1720_f128`, ZST) executes cleanly on the UI thread via `dispatch_action_on_node` (`0xb96a100`).
  - Verified AccessKit Link nodes (`role=0x5`) carry route URLs (e.g. `"/channels/@me/<channel_id>"`) in `placeholder` even when `author_id` is empty.
  - Live `send_message` in `ui_interaction` mode returned `status: "ok"`, `method: "embedded_accesskit"`, `sent: true` after matching the Link route and dispatching to `chat-composer`.
- **Inferences & Unknowns**:
  - **Live Verified Negative Result (`send_message`)**: On `2.0.101989` with the latest Release build (`3e22311`), all 20 hooks installed cleanly and `send_message` in `ui_interaction` mode returned `status: "ok", sent: true` after matching `/channels/@me/1266389313575452723` and targeting `chat-composer` (`id=0x608800f2ea3b1c33`), **but zero `POST /messages` requests were observed in `http_send` and `list_messages` did not show the marker after 3s**. `Focus` → `SetValue` → `Click` does not submit the message; actual submission requires GPUI keystroke (`Enter`) or `SendMessage` / `TextInput` action dispatch.
  - **Verified `dispatch_action_on_node` (`0xb96a100`) & `DispatchTree::dispatch_path` (`0xcf9e590`)**:
    - Direct callers of `0xb96a100`: `0xb8964d9`, `0xb95f446`, `0xb9690bd`.
    - `0xcf9e590` walks `[window + 0xa80 + 0x50]` (`nodes.ptr`, stride `0x80`, length `[window + 0xa80 + 0x58]`, `+0x00 has_parent: u8`, `+0x08 parent_id: usize`) up to root.
    - `0xb96a100` calls `action_vtable + 0x18` for `TypeId`, checks `cx + 0x3e8` (`global_action_listeners`), then invokes node listeners at `window + 0x2f20`.
    - **Verified correction (2026-12-22)**: `0xb96a100` calls `[action_vtable + 0x18]` with hidden sret `rcx = &mut TypeId` (`0x1720_f128 + 0x18 = 0x8ac8e80` writes `0xbf26ddeb900bc320, 0x0c7242801b5cf6ee` for `nav::QuickSwitcher`; `0x1490_1450 + 0x18 = 0x61318f0` writes `0xb49fa65450be7f13, 0xa867f8ac3bfd0108` for `chat::ComposerSubmit`). Therefore `0x1720_f128` / `0x1720_e4e8` / `0x1490_1450` are the **correct** dispatch vtables, NOT `0x1724_b398` / `0x1724_a758` (where `+0x18` is `name()`).
    - Also verified `chat::ComposerSubmit` listener (`0x5f66d10`) compares `[action_vtable + 0x18]` against `0x1491_5700` (`b49fa65450be7f13 a867f8ac3bfd0108`), calls `0x5f15360` → `0x5fc5de0` → `jmp 0x617d51a`.
    - Inside `0x617d51a`: reads `Entity<RichTextState>` at `ChatPaneView + 0x1aa8` (`slot`/`gen`), resolves `r12` via `0xb8ed1a0(&mut cx.entities, slot, gen)`, calls `0xb2db160(r12)` (`cursor_start = [r12+0x1c0]`, `cursor_end = [r12+0x1c8]`) and `0xa130980([r12+0x38], [r12+0x40], rax)`, and takes the submit path at `0x617d638` (`0x5ee9ec4`).
    - Verified `RichTextState` text mutation path: `0x5fc36c0` (`ComposerNewline`) calls `0xb2df5c0(state, text, len, emit_cx)` which computes selection/cursor range (`[rcx+0x08]/[rcx+0x10]` or `[rcx+0x1c0]/[rcx+0x1c8]`) and calls `0xb2e1000(state, start, end, text_ptr, text_len, flag0=0, flag1=0)` (`[rsp+0x20]=text_len`, `[rsp+0x28]=0`, `[rsp+0x30]=0`; verified at `0xb2df73a..0xb2df751`, `0xb2e1125`, `0xb2e121d`).
    - Next step: wire `RichTextState` insertion + `chat::ComposerSubmit` (pairing `EntityMap::lease` or using `cx` safely) and verify real `POST /messages` and `nav::QuickSwitcher` modal live on the isolated copy.
  - `crates/pv-loader/build.rs` now generates `PV_BUILD_COUNT`, `PV_BUILD_ID`, and `PV_BUILD_LABEL` on every build and displays them on the Vencord settings tab (`crates/pv-loader/src/embedded/pages.rs`).
  - `crates/pv-loader/src/sigscan.rs` now provides `resolve_hook` (O(1) RVA check with fail-closed unique `.text` signature fallback), wired into **all 20 hooks across `pv-loader`** (all verified 20/20 unique exact matches on `Discord.exe` `2.0.101989`):
    - Core (`build.rs` / `lib.rs`): `http_send`, `http_poll`, `gateway_send_text`, `gateway_inflate`, `gateway_frame`, `mana_set_global`, `mana_theme_sync`, `overlay_render`, `rust_alloc`, `pending_delete_record`
    - `embedded/message_logger_ui.rs`: `message_row_render`, `body_colors_build`
    - `embedded/context_menu.rs`: `open_context_menu`
    - `embedded/section.rs`: `settings_section`, `settings_title`, `developer_render`
    - `embedded/sidebar.rs`: `list_call`
    - `embedded/ui_accesskit.rs`: `accesskit_update`, `accesskit_adapter_new`, `gpui_handle_a11y_action`
