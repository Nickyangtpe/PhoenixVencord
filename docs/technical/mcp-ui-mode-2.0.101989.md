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

## 2026-12-25 Update — `nav::QuickSwitcher`, `ComposerSendText` & Generic AI-Driven UI MCP Tools

### 1. Target Identity Check (Observation)
- Isolated test binary `local/phoenix-iso-test/Discord.exe` was verified via PE header to be **`2.0.101989`** (`TimeDateStamp = 0x061fbae0`, `SizeOfImage = 0x21f07000`, `569,340,856` bytes), matching the hardcoded RVAs in `crates/pv-loader/src/embedded/ui_accesskit.rs`.
- `%LOCALAPPDATA%\Discord\phoenix-2.0.102170\Discord-original.exe` is `2.0.102170` (`569,367,480` bytes) and was left untouched.

### 2. Live Verification: `nav::QuickSwitcher` & `dispatch_gpui_composer_send_text` (Observation)
Executed on `local/phoenix-iso-test/Discord.exe` (`2.0.101989`) with `mode: "ui_interaction"` (restored to `"api_request"` after test). Hooks installed cleanly:
- `accesskit_update` (`RVA 0x0f0a_01a0`)
- `accesskit_adapter_new` (`RVA 0x0da4_94c9`)
- `gpui_handle_a11y_action` (`RVA 0x0b96_3fa0`)

1. **`nav::QuickSwitcher` — Pass**:
   - Triggered via MCP `list_guild_channels` (Strategy 1).
   - Scanned `DispatchTree` on the UI thread (`total_nodes=3952`, `listeners=275`), matched real listener node `16` (`vt=0x7ff6ebc51018`, `fn_rva=0xb89a810`), and dispatched `#1` with no crash.
2. **`dispatch_gpui_composer_send_text` — Partial (listener matched, text injection did not trigger)**:
   - Triggered via MCP `send_message` (`channel_id=1266389313575452723`, `content="pv-test"`).
   - Matched channel route link `id=0xc465b3bad10786b4` (`href="/channels/@me/1266389313575452723"`), focused composer `id=0x465feb31c239cea0` (`role=0x1f`, `actions=0x2`), scanned `DispatchTree` (`total_nodes=2397`, `listeners=371`), and matched `CS listener` node `1861` (`method_rva=0x5f66d10`, `view=0x19a3948a460`, `view_vt=0x7ff6e86e56d0`, `data=[0x19a3948a460, 0x7ff6e86e56d0, 0x10014, 0x8bf836e69772e, 0x1, 0x1]`).
   - Did **not** log `injected ... bytes into RichTextState` or `lease TypeId mismatch`.
   - Subsequently recorded `[crash-watch] exited pid=34572 exit_code=0x00000065` (exit 101); isolated child process was cleaned up afterward.

### 3. Bounded Static Disassembly of `cs_listener` & `entity_map_lease` (Observation)
Inspected small ranges of `local/phoenix-iso-test/Discord.exe` (`2.0.101989`) via Capstone:
- `RVA 0x0b8ed1a0` (`EntityMap::lease`):
  - Checks `cmp qword ptr [rcx + 0x48], 0` (panics via `0x13ec8780` + `ud2` if already leased), sets `[rcx + 0x48] = -1`, resolves slot/gen via `0xb8dc490`, increments `[rcx + 0x48]`, and returns slot entry pointer/vtable.
- `RVA 0x0b2e1000` (`RichTextState::replace_range`):
  - Reads current buffer pointer at `[rcx + 0x38]` and byte length at `[rcx + 0x40]`, clamps `start` (`rdx`) to length.
- `RVA 0x05f15360` (called by `cs_listener` `0x05f66d10`):
  - Takes `rcx` (passed to `0xb92fe40`), `rdx`, `r8`, `r9`; checks tag at `[rdi]` and calls `0xb5582` with length `0xf` before reading `[rbp + 0xa0]`.

**Inference**:
- The current `ui_accesskit.rs` lookup reads `words[0] + CHAT_PANE_RICH_TEXT_ENTITY_OFFSET (0x1aa8)` from the `CS listener` capture, which did not yield a valid `RichTextState` `(slot, gen)` for node `1861`. The `exit_code=0x65` (Rust panic exit code 101) occurred after `#2 ComposerSendText` and needs verification against the exact `EntityMap::lease` / `0x5f15360` frame layout.

### 4. Architecture Pivot: Generic AI-Driven UI MCP Tools (`crates/pv-loader/src/embedded/mcp/ui_tools.rs`)
Per user direction, instead of forcing all UI interactions through the 10 fixed REST-shaped Discord wrapper tools in `ui_backend.rs` (kept as optional), `mcp.rs` now exposes three general-purpose tools backed directly by `ui_accesskit`:
- **`ui_snapshot`** (read-only): returns cached AccessKit elements with human-readable `role` names (`role_name(u8)`), `actions` string arrays (`action_names(u32)`), `author_id`, `value`, `placeholder`, `focused`, `selected`, `read_only`, `focus_node_id`, and `update_count`. Supports `contains`, `role`, `interactive_only`, `limit` (`1..=500`, default `150`), and `offset`.
- **`ui_action`** (mutating): accepts `node_id` (`"0x..."` or decimal), `action` (`parse_action_name`), optional `value` (required for `set_value`), and optional `wait_ms` (`0..=5000`). Enforces `state.config.read_only` and records invocations to the MCP audit trail.
- **`ui_wait_change`** (read-only): waits up to `timeout_ms` (`0..=10000`, default `1500`) for `update_count` to exceed `since_update`.

Helper functions added to `crates/pv-loader/src/embedded/ui_accesskit.rs`:
- `CachedNode::is_interactive()`
- `role_name(u8)` (strictly maps observed/verified role discriminants; others return `"unknown"`)
- `action_names(u32)` / `parse_action_name(&str)`
- `parse_node_id(&str)`
- `update_count()` / `wait_for_update_since(prev_count, timeout_ms)`

### 5. Verification Summary (Observation)
- **Unit tests**: `cargo test -p pv-loader -- --test-threads=1` → **`106 passed, 0 failed, 0 ignored`** (includes 3 new tests in `embedded::mcp::ui_tools::tests` and updated `tools/list` count assertion `257 - 36 + 3 + 3 = 227`).
- **Release build**: `cargo build --release -p pv-loader` succeeded; synced `pv_loader.dll` (`4,972,544` bytes) to `local/PhoenixVencord-Beta/pv_loader.dll` and `local/iso-bundle/pv_loader.dll`.
- **Live isolated test** (`local/phoenix-iso-test/Discord.exe`, `2.0.101989`):
  - `tools/list` includes `['ui_action', 'ui_snapshot', 'ui_wait_change']`.
  - `ui_snapshot(interactive_only=true)` returned `hook_installed: true`, `has_action_handler: true`, `update_count: 16`, `total_cached_nodes: 18`, `total_matched: 6` (titlebar buttons, `discordstatus.com` / `twitter.com` links, cancel button).
  - `ui_wait_change(since_update=16, timeout_ms=100)` returned `status: "ok"`.
  - `ui_action(node_id="0x688102728b92f819", action="click", wait_ms=500)` returned `status: "ok"` with no crash.
  - Isolated processes were terminated cleanly afterward.

### 6. Unknowns / Next Steps
- **Login-state live test**: During the `ui_tools` live check, the isolated client was on the connecting screen; clicking `rail-home`/channels and `set_value` in the logged-in main view remain to be verified via `ui_snapshot` + `ui_action`.
- **Layout hierarchy & bounds (Step 2)**: `accesskit::Node` `children` (`Vec<NodeId>`), `bounds` (`Rect`), and `read_only` are not yet parsed in `parse_node_direct()`; once verified via `local/ida/discord-2.0.101989.i64`, `ui_snapshot` will expose full layout coordinates and parent-child structure.
- **`ComposerSendText` & `exit_code=0x65`**: Exact `cs_listener` capture layout (`0x5f66d10` → `0x5f15360`) and the cause of exit 101 remain open.
- **2.0.102170 port**: Hardcoded RVAs in `ui_accesskit.rs` (`RVA_GPUI_HANDLE_A11Y_ACTION`, `RVA_GPUI_DISPATCH_ACTION`, `RVA_RICH_TEXT_REPLACE_RANGE`, `RVA_ENTITY_MAP_LEASE`, `RVA_ACTION_VT_*`) have not yet been moved into `BuildProfile` or located on `2.0.102170`.

### 7. Step 2 Update — `children`, `bounds`, and Live Verification on `2.0.102170` (Observation)
- **Static verification (`Discord.exe` `2.0.101989`, bounded Capstone disassembly)**:
  - `0x11d76c98` (`get_node_id_vec`): checks `tag == 1`, returns `ptr` at `[entry + 0x10]` and `len` at `[entry + 0x18]`; 10 GPUI callers in `0xb872c40..0xb943a07` pass `r9b = 0x00` (`PROP_CHILDREN = 0x00`).
  - `0x11d76a5a` (`get_rect`): checks `tag == 0x19`, reads 32 bytes (`[entry + 0x08..+0x28]`, 4× `f64`: `x0, y0, x1, y1`); GPUI caller at `0xb91bf84` passes `r9b = 0x53` (`PROP_BOUNDS = 0x53`).
- **Code changes**:
  - `crates/pv-loader/src/embedded/ui_accesskit.rs`: added `NodeBounds`, `read_prop_children()`, `read_prop_bounds()`, and relaxed `parse_node_direct()` to keep container nodes with non-empty `children` or `bounds`.
  - `crates/pv-loader/src/embedded/mcp/ui_tools.rs`: outputs `bounds: {x, y, w, h}` (rounded to 0.1) and `children` hex ID array.
- **Isolated `2.0.102170` test environment**:
  - Copied `%LOCALAPPDATA%\Discord\phoenix-2.0.102170\` to `local/phoenix-iso-test-102170/` (`Discord-original.exe` copied as `Discord.exe`, PE `TimeDateStamp = 0xcd130163`, `SizeOfImage = 0x21f0d000`, `569,367,480` bytes), launched via `local/tools/launch_iso_102170.ps1`.
- **Verification**:
  - Unit tests: `cargo test -p pv-loader -- --test-threads=1` → **`106 passed, 0 failed`**.
  - Release build: `pv_loader.dll` (`4,967,424` bytes) synced to `local/PhoenixVencord-Beta/` and `local/iso-bundle/`.
  - Live `2.0.101989`: `total_cached: 746`, `bounds` present on `28/30` sampled nodes, `children` on `6/30`; `ui_action(click, rail-home)` returned `status: "ok"`, `changed: true` (`50 -> 51`).
  - Live `2.0.102170`: `build=2.0.102170`, all hooks installed (`accesskit_update=0xf0a3d80`, `accesskit_adapter_new=0xda53da9`, `gpui_handle_a11y_action=0xb963fa0` auto-relocated), `ui_snapshot` returned `hook_installed: true`, `has_action_handler: true`, `update_count: 62`, `total_cached: 829`, `bounds` on `24/25`, `children` on `7/25`; `ui_action(click, rail-home)` returned `status: "ok"`, `changed: true` (`62 -> 63`), no crash.

### 8. `BuildProfile` Migration of `ui_accesskit.rs` RVAs & `2.0.102170` Action VTables (Observation)
- **Code RVAs (identical 48-byte prologues in both `2.0.101989` and `2.0.102170`)**:
  - `rva_gpui_handle_a11y_action`: `0x0b96_3fa0`
  - `rva_gpui_dispatch_action`: `0x0b96_a100`
  - `rva_rich_text_replace_range`: `0x0b2e_1000`
  - `rva_entity_map_lease`: `0x0b8e_d1a0`
- **Action vtables (`+0x5010` `.rdata` shift in `2.0.102170`, verified by exact 16-byte `TypeId` + `+0x18` fn pointer cross-reference)**:
  - `rva_action_vt_quick_switcher`: `0x1720_f128` (`2.0.101989`) -> `0x1721_4138` (`2.0.102170`), `fn = 0x8ac8e80`, `size = 0`, `align = 1`
  - `rva_action_vt_jump_to_guild`: `0x1720_e4e8` (`2.0.101989`) -> `0x1721_34f8` (`2.0.102170`), `fn = 0x8ac9010`, `size = 8`, `align = 8`
  - `rva_action_vt_composer_submit`: `0x1490_1450` (`2.0.101989`) -> `0x1490_6460` (`2.0.102170`), `fn = 0x61318f0`, `size = 0`, `align = 1`
  - `rva_action_vt_conjure_send_message`: `0x144b_c9c0` (`2.0.101989`) -> `0x144c_19d0` (`2.0.102170`), `fn = 0x34a45d0`, `size = 0`, `align = 1`
  - `rva_action_vt_submit_on_enter`: `0x144c_dc90` (`2.0.101989`) -> `0x144d_2ca0` (`2.0.102170`), `fn = 0x39e6d90`, `size = 0`, `align = 1`
- **Verification**:
  - Moved all 9 RVAs into `BuildProfile` (`crates/pv-loader/src/build.rs`) and replaced hardcoded runtime uses in `crates/pv-loader/src/embedded/ui_accesskit.rs`.
  - Unit tests: `cargo test -p pv-loader -- --test-threads=1` -> **`106 passed, 0 failed`**.
  - Release build: `pv_loader.dll` (`4,967,936` bytes) synced to `local/PhoenixVencord-Beta/` and `local/iso-bundle/`.
  - Live `2.0.102170` (`local/phoenix-iso-test-102170/`): `ui_snapshot` returned `hook_installed: true`, `has_action_handler: true`, `update_count: 37`, `total_cached: 776`; `ui_action(click, rail-home)` returned `status: "ok"`, `changed: true` (`37 -> 38`). Isolated PIDs `12820`/`32356` stopped afterward.

### 9. `ComposerSendText` `cs_listener` Capture Layout & ABI Fixes (Observation + Live Verification)
- **Disassembly (`Discord.exe` `2.0.101989`, Capstone bounded ranges)**:
  - `cs_listener` (`0x05f6_6d10`): receives `self` in `rcx` (`rsi`), verifies `chat::ComposerSubmit` `TypeId`, sets `[r9] = rsi + 0x20`, and calls `0x05f1_5360` with `rcx = rsi` and callback vtable `0x1491_75d8` (`fn[3] = 0x05fc_5de0` -> `jmp 0x0617_d51a`).
  - `0x05f1_5360` -> `0x0b92_fe40`: reads `Weak<...>` control block pointer at `[rdx + 0x08]`, confirming `closure + 0x00` is `WeakEntity<ChatPaneView>` (`EntityId { slot: u32, gen: u32 }`, weak ptr at `+0x08`).
  - `submit_handler` (`0x0617_d51a`): leases `RichTextState` using `[rsi + 0x1aa8]` (`slot: u32`) and `[rsi + 0x1aac]` (`gen: u32`) via `EntityMap::lease` (`0x0b8e_d1a0`), checks `TypeId` against `RICH_TEXT_STATE_TYPE_ID`, and reads buffer pointer/len at `[r12 + 0x38]`/`[r12 + 0x40]`.
  - **`EntityMap::lease` (`0x0b8e_d1a0`) ABI trap (caused `exit_code=0x65`)**: on Windows x64, Rust returns the 16-byte `Option<&mut dyn Any>` as scalar registers `(rax, rdx)` rather than via a hidden `sret` pointer in `rcx`. Declaring `extern "C" fn(*mut c_void, u32, u32) -> LeaseResult` shifted `rcx` to a stack `sret` pointer and crashed.
  - **`RichTextState::replace_range` (`0x0b2e_1000`) ABI trap (caused `0xc0000005`)**:
    1. Takes **8 arguments**, not 7 (`0x0b2d_f735..0x0b2d_f751`, `0x0b2e_1304..0x0b2e_133f`).
    2. The 8th argument is **`*mut *mut c_void` (`&mut Context`)**, not raw `cx` (`0x0b2d_613a`: `mov rbx, qword ptr [rsi]` -> `0x11f2_9fc4: cmp [rcx + 0x4e0], 0`).
- **Fixes in `crates/pv-loader/src/embedded/ui_accesskit.rs`**:
  1. Two-step `EntityMap::lease`: read `(view_slot, view_gen)` from `closure_ptr + 0x00`, lease `ChatPaneView`, read `RichTextState` `EntityId` at `+0x1aa8`, restore lease flag, lease `RichTextState`, verify `TypeId`, call `replace_range`, restore lease flag.
  2. `call_entity_map_lease` inline-asm wrapper passing `(rcx=entities, edx=slot, r8d=gen)` and reading `(rax=data, rdx=vtable)`.
  3. Updated `RichTextReplaceRangeFn` to 8 args passing `&mut cx_slot` (`*mut *mut c_void`).
  4. Added diagnostic logging before dispatching `ComposerSubmit` (`[ak-gpui] dispatching ComposerSubmit on node ...`).
- **Verification**:
  - Unit tests: `cargo test -p pv-loader -- --test-threads=1` -> **`106 passed, 0 failed`**.
  - Release build: `pv_loader.dll` (`4,964,352` bytes) synced to `local/PhoenixVencord-Beta/` and `local/iso-bundle/`.
  - Live `2.0.101989` (`local/phoenix-iso-test/`, channel `1266389313575452723`):
    - **Before `sret` fix**: `exit_code=0x00000065` immediately after `#1 ComposerSendText`.
    - **After `sret` fix, before 8th-arg fix**: `0xc0000005` in `Discord.exe+0xb2d613a` (`mov rbx, [rsi]`).
    - **After 8th-arg (`*mut c_void`) fix**: `0xc0000005` in `Discord.exe+0x11f29fc4` (`cmp [rcx+0x4e0], 0` with `rcx=0x1`).
    - **After `&mut cx_slot` (`*mut *mut c_void`) fix**: **no crash, no `exit_code=0x65`**! Log confirmed:
      - `[ak-gpui] #1: ComposerSendText len=10 cs_nodes=[2664] view_eids=[(1, 99)]`
      - `[ak-gpui] injected 10 bytes into RichTextState=0x2212f256270 (prev_len=0, view=(0x1,0x63), rt=(0x1,0x64))`
      - `[ak-gpui] #2: ComposerSendText len=9 cs_nodes=[2664] view_eids=[(1, 99)]`
      - `[ak-gpui] injected 9 bytes into RichTextState=0x2212f256270 (prev_len=0, view=(0x1,0x63), rt=(0x1,0x64))`
      - Both calls kept `Discord.exe` alive and responding (`@Chatgpt - Discord`).
- **Remaining note / resolved**:
  - **2026-12-25 follow-up (RESOLVED, end-to-end verified on `2.0.102170`)**:
    - Added `post_len` logging after `replace_fn(...)` in `ui_accesskit.rs`.
    - Live test on `local/phoenix-iso-test-102170/` (`build=2.0.102170`, DM channel `1266389313575452723`):
      - `ui_action(click, 0x56195c45e57def5d)` navigated into `@Chatgpt` (`update_count: 68 -> 69`, `changed: true`).
      - `send_message(channel_id="1266389313575452723", content="pv-test-102170")` logged:
        - `[ak-gpui] #1: ComposerSendText len=14 cs_nodes=[2781] view_eids=[(1, 92)]`
        - `[ak-gpui] injected 14 bytes into RichTextState=0x22ce5157a70 (prev_len=0, post_len=14, view=(0x1,0x5c), rt=(0x1,0x5d))`
        - `[ak-gpui] dispatching ComposerSubmit on node 2781 (vt_rva=0x14906460)`
      - **`ui_snapshot(contains="pv-test")` confirmed all three messages landed in channel `1266389313575452723`**:
        - `chat-messages-1266389313575452723-1585963312754073621` -> `pv-test-ok` (sent in earlier `2.0.101989` run!)
        - `chat-messages-1266389313575452723-1585963632452173846` -> `pv-test-2` (sent in earlier `2.0.101989` run!)
        - `chat-messages-1266389313575452723-1585965522489442304` -> `pv-test-102170` (sent in this `2.0.102170` run!)
      - All three test sends landed without crashing; the earlier assumption that `http_send` would show `POST /channels/.../messages` was misleading because Phoenix's message-send path didn't hit that `http_send` log line (likely sent through a separate path or unlogged body/route).
      - Also observed that calling `ui_action` + `send_message` in the same run caused `pv-test-102170` to appear cleanly as a delivered message (note: two entries with IDs `1585965522489442304` and `1585965523680895007` appeared in `ui_snapshot`, worth noting as a potential UI/cache duplicate or double-submit observation).
