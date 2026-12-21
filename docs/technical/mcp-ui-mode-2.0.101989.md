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

## Inferences & Unknowns

- **Observed & Verified**: `get_current_user`, `get_basic_guild`, `list_guild_channels` (10 channels), `list_messages` (with message IDs and content), `send_message` (`dry_run` + `approval_required` + `cancel_approval`), and `unsupported_in_ui_mode` rejection on `local/phoenix-iso-test/Discord.exe`.
- **Unverified Live**:
  - `list_private_channels` returned `0` items when `rail-home` was selected on the Friends tab because DM entries in the sidebar may use a different `AutomationId` than `channel-actions-<id>` (needs a targeted UIA dump on the `rail-home` DM list).
  - Live `send_message` after human `Approve` (typing into `Edit#chat-composer` + `VK_RETURN`) was verified by unit tests (`FakeUiDriver`) and COM `SetValue` inspection, not yet by sending a real message on a live channel.
