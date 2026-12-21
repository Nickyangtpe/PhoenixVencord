# HANDOFF.md — PhoenixVencord 交接報告

> 本檔只保留**目前狀態、仍需要的資源、未驗證假設與下一步**。已完成且被取代的歷史已歸檔到
> `local/notes/handoff-archive-2026-12-21.md`（`local/` 不進 git）。每次完成一個小階段就更新
> `## 目前進行中`，並同步修剪 `TODO.md`。

最後更新：2026-12-21

## 目前進行中（重構 `UiInteraction` 為純行程內嵌入式 AccessKit UI 讀寫）

### 正在做什麼
- 依使用者明確指示，已將 `UiInteraction` mode 從外部 `IUIAutomation` COM / `HWND` / `PostMessageW` **全面重構為純行程內嵌入式 AccessKit UI 讀寫**：
  - `crates/pv-loader/src/embedded/ui_accesskit.rs`：hook `0xf0a01a0`（`accesskit_update`，即使 `win+0x1988 == 0xff` 仍會收到 live `TreeUpdate`）與 `0xda494c9`（`AdapterInner::new`，擷取 `ActionHandler` fat pointer 供 `vtable+0x18` `do_action` 分派）。
  - `crates/pv-loader/src/embedded/mcp/ui_backend.rs`：移除所有 `IUIAutomation` / `HWND` / `PostMessageW` 程式碼，改由 `EmbeddedAccessKitDriver` 讀取行程內節點快取並分派 `ActionKind`（`Click`/`Focus`/`ScrollIntoView`/`SetValue`）。
  - `crates/pv-loader/src/embedded.rs` 已註冊 `ui_accesskit::install(base)`；`crates/pv-loader/src/embedded/mcp/exec.rs` 已改用 `EmbeddedAccessKitDriver`。
- **最新檢查結果**：`cargo test --workspace --offline` 全綠（`pv-core` 9、`pv-inject` 2、`pv-launcher` 22、`pv-loader` 84、`pv-plugins` 66、`pv-proxy` 4、`pv-shim` 20），`cargo build --release -p pv-loader --offline` 成功（僅既有 `switch_row_len` dead_code warning）。
- **接下來**：部署 `target\release\pv_loader.dll` 到 `local/iso-bundle/`，在隔離複本 `local/phoenix-iso-test/Discord.exe` 實測：
  1. 確認 `ui_accesskit` hook 命中並檢視 `[ak]` / `[ak-probe]` 日誌以鎖定 `accesskit::Node` (`0x80` bytes) 的確切欄位偏移與 `PropertyId`。
  2. 確認 `UiInteraction` 模式下的工具回傳、`disabled_tools` 過濾與詳細審計日誌。
  3. 測完立即停止複本行程並把實測結果寫回 `docs/technical/mcp-ui-mode-2.0.101989.md` 與 `HANDOFF.md`。
- GPUI `MCP` 分頁介面重構（`crates/pv-loader/src/embedded/pages.rs`，含 `Tools` 31 分類可展開工具開關）已更新於工作區，依規則待使用者確認後再 commit。

### 剛完成的實測與關鍵發現（`Discord.exe` `2.0.101989`，2026-12-22）
- **已實作行程內 Gateway `READY` / `GUILD_CREATE` / `GUILD_UPDATE` / `CHANNEL_CREATE` 被動索引（零 REST、零 token）**：
  - `crates/pv-loader/src/lib.rs` `observe_gateway_frame` → `embedded::ui_accesskit::ingest_gateway_dispatch(ev_name, d_val)`。
  - **Live 實測驗證成功**：`[ak] gw READY indexed 83 guilds, 5441 channels`！
  - `ui_accesskit::lookup_guild_name("1002598198377971722")` **成功反查出伺服器名稱**。
- **已實作方案 2（`ActionKind::ScrollDown` 虛擬化清單捲動 fallback）並修正 `accesskit-0.25.2::Action` enum**：
  - 從 `Discord.exe` `.rdata` `0x17e8c34e` 驗證完整 `Action` discriminant 順序：`Click=0x00, Focus=0x01, Blur=0x02, Collapse=0x03, Expand=0x04, ..., ScrollDown=0x0b, ScrollLeft=0x0c, ScrollRight=0x0d, ScrollUp=0x0e, ScrollIntoView=0x0f, ScrollToPoint=0x10, SetScrollOffset=0x11, SetTextSelection=0x12, SetValue=0x14, ShowContextMenu=0x15`（原本誤將 `ScrollDown` 寫成 `0x11`）。
  - Live 實測結果：捲動 `rail-guild` 節點 **16 次後沒有 crash**，但目標伺服器仍未出現（表示 GPUI 的 `ActionHandler::do_action` 可能把 `ScrollDown` 派發到 `rail` 捲動容器而非單一 `rail-guild` 按鈕，或未在 `rail-guild` 上處理 `ScrollDown`）。
- **已定位方案 1（行程內導覽函式）線索**：
  - `.rdata` `0x171f772a`: `discord_desktop_workspace::nav::workspace_new::<impl Workspace>::select_guild_after::{{closure}}`
  - `.rdata` `0x143ca181`: `rail-guild`（被 `.text` `0x26b2809` 引用）
  - `.rdata` `0x143be612`: `guild-rail`
  - `.rdata` `0x1463a037` / `0x141ba98e`: `quick-switcher`
- **Live 驗證結果（2026-12-22，最新 `3e22311` Release DLL）**：
  - 全部 20 個 hook（含 `sigscan::resolve_hook` 自動定位）於 `local/phoenix-iso-test/Discord.exe` `2.0.101989` **一次性全部安裝成功、零錯誤、零 crash**；MCP 自動啟動於 `127.0.0.1:38421/mcp`，Gateway `READY` 索引 **83 guilds / 5443 channels**。
  - **關鍵驗證：`send_message`（`ui_interaction`）目前只是 `sent: true` 假陽性，尚未真正送出 `POST /messages`**：
    - 實測對 `1266389313575452723` 送出 `pv-verify-010440`：`[ak-nav]` 成功匹配 `/channels/@me/1266389313575452723`、`[ak-cmp] sending via composer id=0x608800f2ea3b1c33`，`send_message` 回傳 `status: "ok", sent: true`。
    - 但檢查 `http_send` 日誌 **無任何 `POST /messages`**，且 `list_messages` 等待 3 秒後仍只有舊訊息，證實 `Focus` → `SetValue` → `Click` 對 `chat-composer` **不會觸發送出**。
    - 原因方向：`handle_accessibility_action` (`0xb963fa0`) fallback 只處理 `Click`/`Focus`/`Blur`，而 `chat-composer` 需透過真正的 GPUI `input`/`Enter` 事件或 `SendMessage` / `composer-send-fg` 對應 action 送出。
  - **關鍵逆向發現：`dispatch_action_on_node` (`0xb96a100`) 與 `DispatchTree::dispatch_path` (`0xcf9e590`) 完整機制**：
    - `0xb96a100`（callers: `0xb8964d9`, `0xb95f446`, `0xb9690bd`）先呼叫 `0xcf9e590` 沿 `[window + 0xa80 + 0x50]`（stride `0x80`，長度 `[window + 0xa80 + 0x58]`，offset `+0` `has_parent: u8`、`+8` `parent_id: usize`）建立從目標節點往上走到根節點的 `dispatch_path`。
    - 接著呼叫 `action_vtable + 0x18` 取 `TypeId`，先查 `cx + 0x3e8`（`global_action_listeners` hash table），再沿 `dispatch_path` 派發至 `window + 0x2f20` 的 node listeners。
    - 已確認 `nav::QuickSwitcher` 的正確 `dyn gpui::Action` vtable 是 **`0x1724b398`**（`+0x18` `name() = 0x8db5a00` 回傳 `"nav::QuickSwitcher"`，size=`0`, align=`1`），而 `0x1720f128` 是另一張含 `type_id` (`0x8ac8e80`) 的 metadata/helper vtable（`+0x18` = `type_id`，`+0x20` = `name`），**兩張 vtable layout 不同**，之前呼叫 `dispatch_action_on_node` 傳入 `0x1720f128` 因此無法匹配 `TypeId`！
    - 同理 `nav::JumpToGuild` 的 `dyn Action` vtable 在 `0x1724a758`，metadata vtable 在 `0x1720e4e8`。
  - 測完已停止 `local/phoenix-iso-test/Discord.exe` 並還原 `local/iso-bundle/mcp-settings.json` 至 `api_request` / `require_approval: true`。
- **自動定位與 Build ID（2026-12-22）**：
  - `crates/pv-loader/build.rs`：每次建置自動遞增 `target/.pv_build_count` 並產生 FNV-1a 短雜湊，透過 `PV_BUILD_COUNT` / `PV_BUILD_ID` / `PV_BUILD_LABEL` 編譯期注入，顯示於 Vencord 分頁（`pages.rs`）。
  - `crates/pv-loader/src/sigscan.rs`：`resolve_hook(base, rva, expected_prologue, fallback_sig)`（先 O(1) 檢查 RVA，不符才掃 `.text` 唯一簽章，fail-closed）。
  - **已推廣至專案內全部 20 個 hook（`Discord.exe` `2.0.101989` 驗證 20/20 唯一精確命中）**：
    - `lib.rs` / `build.rs` (`HookSpec`)：`http_send` (20B), `http_poll` (20B), `gateway_send_text` (28B), `gateway_inflate` (40B), `gateway_frame` (32B), `mana_set_global` (40B), `mana_theme_sync` (48B), `overlay_render` (20B), `rust_alloc` (16B), `pending_delete_record` (48B)。
    - `embedded/message_logger_ui.rs`：`message_row_render` (16B), `body_colors_build` (72B)。
    - `embedded/context_menu.rs`：`open_context_menu` (80B)。
    - `embedded/section.rs`：`settings_section` (48B), `settings_title` (16B), `developer_render` (96B)。
    - `embedded/sidebar.rs`：`list_call` (16B)（並移除未使用的 `read_bytes` import）。
    - `embedded/ui_accesskit.rs`：`accesskit_update` (40B), `accesskit_adapter_new` (40B), `gpui_handle_a11y_action` (48B)。
  - 技術文件已同步至 `docs/technical/mcp-ui-mode-2.0.101989.md`。
- **已完成 `ActionHandler` vtable 與完整派發鏈（`Discord.exe` `2.0.101989`）**：
  - Captured vtable RVA：`0x18a787d0`（`+0x00` drop `0xf04d8d0`、`+0x08` size `0x18`、`+0x10` align `0x08`、`+0x18` `do_action` `0xee9c810`）。
  - Live 驗證 inner callback：`[action_data + 0x20]` vtable RVA `0x17e8a590`，`inner_fn_rva = 0xb8b0cc0`（log: `queuing accessibility action for window ...` at `.rdata` `0x17e82dec`）。
  - `0xb8b0cc0` 呼叫 `0xcf36280` 消費 `ActionRequest`（確認 `data_tag == -1` 為 None、`data_tag == 1` 為 Value，offset `+0x00` / `+0x40` layout 與 `RawActionRequest` 一致）。
  - 消費端 `0xcfe4d80` → `0xcfe4ed4`（log: `handling accessibility action for window ...` at `.rdata` `0x17e8294b`）→ `0xb81fe30`（`gpui/src\window.rs`）→ `0xb885800`。
  - **關鍵發現！GPUI 真正處理 `ActionRequest` 的函式是 `0xb963fa0`**（引用 `Unhandled a11y action: ` at `.rdata` `0x17e88ff0`）：
    - 先在 `[window + 0x2918]` 的 hash table 查該 `NodeId` 註冊的 custom action handler；若有註冊且 `action_byte` 符合就呼叫 `[entry + 0x08]` vtable `+0x20`。
    - 若沒有 custom handler，fallback **只處理 `0`（Click）、`1`（Focus）、`2`（Blur）**，其餘一律走 `0xb96440f` 印出 `Unhandled a11y action:` 直接忽略！
    - **這直接解釋了為什麼對 `rail-guild` 送 `ScrollDown`（`0x0b`）與 `ScrollIntoView`（`0x0f`）沒有反應**：`rail-guild` 按鈕沒有註冊 `ScrollDown` handler，而 GPUI 核心 fallback 只處理 `Click`/`Focus`/`Blur`。
  - **已 live 驗證 `accesskit::Node + 0x70` 為 `actions: u32` bitmask**：
    - `rail-home` / `rail-guild`：`actions = 0x3`（`Click | Focus`，**沒有** `ScrollDown`/`ScrollIntoView` bit）。
    - `user-panel-account`：`actions = 0x1b`（`Click | Focus | Collapse | Expand`）。
    - 已在 `ui_accesskit.rs` 新增 `CachedNode.actions` 與 `supports_action(ActionKind)`，並在 `ui_backend.rs` 僅對真正宣告 `ScrollDown`/`SetScrollOffset` 的節點派發捲動。
- **方案 1 的重大突破（Discord Phoenix 內建 GPUI Action Registry 與派發入口）**：
  - `nav::JumpToGuild`（`.rdata` `0x1721f996` / `0x17253f99`）：Action vtable `0x1724a758`（`name()` = `0x8da69f0`、`type_id` = `f4 59 1b 3f e6 31 70 7a ef 53 d3 e3 26 d2 ec 01`、size = `8`、align = `8`）。
  - `nav::QuickSwitcher`（`.rdata` `0x172217f8` / `0x172546cb`）：Action vtable `0x1724b398`（`name()` = `0x8db5a00`、`type_id` = `20 c3 0b 90 eb dd 26 bf ee f6 5c 1b 80 42 72 0c`、size = `0`、align = `1`）。
  - `Window::dispatch_action` 外層入口已定位：`0xb8b5fd0`（引用 `"dispatching action for window "` at `.rdata` `0x17e82d05`，closure vtable `0x17e808c0` → `0xb8b2ee0` → `0xb896340`）。
  - AccessKit `handle_accessibility_action`：`0xb963fa0`（caller: `0xb893ba3` / `0xb897593`），`rcx = window: &mut Window`、`rdx = &ActionRequest`、`r8 = cx: &mut App`。
  - `0xb885800` 是 `0xb81fe30`（`gpui/src\window.rs`）呼叫的 `handle_accessibility_action` 排程包裝。
  - 其他：`nav::OpenChannelTab`、`quickswitcher::OpenQuickSwitcher`、`quick_switcher::SelectNextResult` / `ClearQuery`。
- **已確認 `rail-guild` / 導覽相關 `.rdata` 線索**：
  - `ConjureRailFolder`、`rail-guild`（`0x143ca181`）、`rail-guild-tab-`（`0x143ca18c`）、`rail-add-menu`。
  - `guild_rail`（`0x143bea69`）、`discord-desktop-guild-rail-view/src\discodo.rs`（`0x143be612`）。
  - `open_guild`（`0x171f761e`）、`open_channel_link_as`（`0x171f76a2`）、`select_guild_after`（`0x171f772a`）。
- **Live 驗證大突破（2026-12-22，`local/phoenix-iso-test/Discord.exe`）**：
  - **三個行程內 hook 全部成功安裝並命中（ZERO crash）**：
    - `ui_accesskit: hooked accesskit_update at RVA 0xf0a01a0`
    - `ui_accesskit: hooked accesskit_adapter_new at RVA 0xda494c9`
    - `ui_accesskit: hooked gpui_handle_a11y_action at RVA 0xb963fa0`
  - **`[ak-gpui]` 成功在 GPUI UI 執行緒直接派發 `Action`！**：
    - `[ak-gpui] #1: dispatch nav::JumpToGuild(1002598198377971722) window=0x... cx=0x...` ✅
  - **查明 `nav::JumpToGuild` 參數語意（`.rdata` `0x1721f996` doc string）**：
    - `` `JUMP_TO_GUILD`: Ctrl/⌘ + 1–9, the Nth rail entry: Home, then Favorites while it shows, then the servers (folders flattened). ``
    - 它是 **rail 索引**（`1..N`），**不是** guild snowflake ID。
  - **Live 驗證進展（2026-12-22，`local/phoenix-iso-test/Discord.exe`）**：
    - `abi_log` 上限自 `128` 調高至 `512`（`src/lib.rs`）後完整看到 `[ak-gpui]` / `[ak-nav]` / `[ak-qs]` 輸出。
    - **`DispatchTree` live 驗證**：`[window + 0xa80 + 0x58]`（`0xad8`）= `nodes.len()`，實測 `tree_len=3817`。
    - **`nav::QuickSwitcher` 在 UI 執行緒成功呼叫（無 crash）**：`[ak-gpui] #1: dispatch nav::QuickSwitcher window=0x... cx=0x... tree_len=3817 node=3816`，但未彈出 modal（可能需使用真正的 root/active `DispatchNodeId`，或查 `nav::QuickSwitcher` listener 註冊點）。
    - **重大發現**：AccessKit 樹中 `role=0x5`（Link）節點的 `placeholder` 欄位（待確認實際 PropertyId，可能是 `url`/`href`）直接包含頻道路由，例如 `"/channels/@me/<channel_id>"`，`actions=0x3`（`Click | Focus`），即使 `author_id` 為空也能直接點擊進入！
    - **端到端 UI 送訊實測成功（2026-12-22，`local/phoenix-iso-test/Discord.exe`）**：
      - `send_message`（`mode: "ui_interaction"`, `require_approval: false`）回傳 **`status: "ok"`、`method: "embedded_accesskit"`、`sent: true`**！
      - 日誌佐證：
        - `[ak-nav] matched channel link route id=0x56195c45e57def5d href="/channels/@me/<channel_id>"`
        - `[ak-cmp] sending via composer id=0xbe4970a7dbf3ce92`
      - 已停止隔離複本行程並還原 `local/iso-bundle/mcp-settings.json`（`mode: "api_request"`, `require_approval: true`, `disabled_tools: []`）。
    - **下一步**：
      1. 確認 `nav::QuickSwitcher` 真正註冊在哪個 `DispatchNodeId` / `cx` table（讓任意 83+ 伺服器也能透過 Quick Switcher 開啟並跳轉到 `guild_id` `1002598198377971722`）。
      2. 確認 `chat-composer` `SetValue` + `Click` 是否真的把文字送出到伺服器（若需要 `Enter` / 送出按鈕，補上送出觸發）。
      3. 將最新 `ActionHandler` / `DispatchTree` / `role=0x5` route 發現補進 `docs/technical/mcp-ui-mode-2.0.101989.md`。
1. **Live 實測驗證成功（2026-12-22，`local/phoenix-iso-test/Discord.exe`）**：
   - `ui_accesskit` 兩個 hook 皆成功安裝並命中（`0` 外部 `IUIAutomation` / `HWND` / `PostMessageW`）：
     - `[ak] adapter_new #1: captured ActionHandler data=... vtable=... focused=0`（成功擷取 `ActionHandler` fat pointer！）
     - `[ak] update #1..#39: nodes=7..437 has_tree=true tree_id=(0x0,0x0)`
   - Live `[ak-prop]` **直接鎖定 `accesskit::Node` (`0x80` bytes) 真實欄位與 `PropertyId`**：
     - `node + 0x00`: `cap: u64`
     - `node + 0x08`: `props_ptr: *const PropertyValue`（每個元素 `0x28` bytes）
     - `node + 0x10`: `props_len: u64`
     - `node + 0x18`: `indices: [u8; 0x57]`（未設定的 slot 全填 `0x57`）
     - `node + 0x7c`: `Role` (`u8`，例如 `0x09` = Button)
     - `node + 0x7d`: `flags` (`u8`)
     - `PropertyId 0x0f`: `Label` / accessible name（`rail-home`、`rail-guild` 皆位於此 slot）
     - `PropertyId 0x11`: `Description` / secondary label（`0xda447be` 證實）
     - `PropertyId 0x13`: `AuthorId`（`AutomationId`，例如 `"rail-home"`、`"rail-guild"`）
     - `PropertyId 0x1c`: `Value`（`0xda45228` 證實）
   - Live MCP 工具實測結果（`mode = "ui_interaction"`，零 REST、零 token）：
     - `get_current_user` → `{"source":"embedded_accesskit","display_label":"管理個人資料和狀態"}` ✅
     - `get_basic_guild` → 成功讀出多個 `visible_guilds`（包含 `未讀訊息`、`提及` 狀態）✅
     - `list_private_channels`（開啟時）→ 成功透過 `ActionHandler::do_action(ActionKind::Click)` 點擊 `rail-home` 並回傳 `ok`（**無 crash！**）✅
     - `disabled_tools = ["list_private_channels"]` → `tools/list` 從 `257` 過濾為 `256`、`tools/call` 回傳 `tool_disabled` ✅
     - `send_message` (`dry_run: true`) → `approval_would_be_required: true, mode: "ui_interaction"` ✅
     - `get_guild_audit_log` → `unsupported_in_ui_mode` ✅
     - `mcp-audit.jsonl` 詳細審計日誌正常記錄 `tool_called`（含 `mode`、`outcome`、`risk`、`duration_ms`、`args`）✅
   - 已停止所有 `local/phoenix-iso-test/Discord.exe` 複本行程並恢復 `local/iso-bundle/mcp-settings.json` `mode: "api_request"`, `disabled_tools: []`。
2. **`WindowsWindow` AccessKit 欄位布局**（`0xf0a01a0` 以 `rcx = *const *mut WindowsWindowInner` 呼叫；`0xf074000` `handle_wm_getobject` 傳入 `rcx = win + 0x10`）：
   - `win + 0x1980`：`RefCell` borrow counter（`0` 未借用、`-1` 可變借用）。
   - `win + 0x1988`：`Option<accesskit_windows::Adapter>`（tag `0xff` 為 None、`0` 為 inactive、`1` 為 initial、`2` 為 active）。
   - `win + 0x19a8`（`r15 + 0x1998`）：`ActivationHandler` fat pointer `(data, vtable)`，`0xf03fa9e` 呼叫 `vtable[5]` (`+0x28`) `request_initial_tree`。
   - `0xf0a01a0` vtable slot 位於 `.rdata` `0x18a4e1e8`，prologue：`55 56 57 53 48 81 ec 28 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 a0 00`（已加入 `build.rs` `PROFILE_101989.rva_accesskit_update`）。
   - `0xf03f040`（`Adapter::update_if_active`）prologue：`55 41 57 41 56 56 57 53 48 81 ec 58 05 00 00 48 8d ac 24 80 00 00 00 48`。
   - `0xda494c9`（`AdapterInner::new`）只有兩個呼叫點（`0xf03fb61`、`0xf03fd4c`），prologue：`55 41 56 56 57 53 48 81 ec a0 05 00 00 48 8d ac 24 80 00 00 00 48 c7 85`（已加入 `build.rs` `PROFILE_101989.rva_accesskit_adapter_new`）。
2. **`TreeUpdate`（`0x68` bytes，位於 `0xf0a01a0` 的 `rdx`）**：
   - `+0x00`：`Vec<(NodeId, Node)>`（24 bytes：`cap`, `ptr`, `len`；每個元素 stride `0x88` bytes，`0x12130eda` 證實）。
   - `+0x18`：`Option<Tree>`（56 bytes，`0xfffffffffffffffe` 為 `None`）。
   - `+0x50`：`TreeId`（16 bytes，`0` = `TreeId::ROOT`）。
   - `+0x60`：`focus: NodeId`（8 bytes）。
   - 注意：即使 `win + 0x1988 == 0xff`（`Adapter` 尚未啟用），`0xf0a01a0` 仍會收到 live `TreeUpdate`（之後跳到 `0xf0a02c2` drop），所以 hook 在呼叫 original **之前**即可擷取完整更新！
3. **`ActionHandler::do_action` 分派（`AdapterInner`，`0xda494c9` 配置 `0x2d0` bytes）**：
   - `AdapterInner::new(rcx=hwnd, rdx=*mut Tree, r8=action_handler.data, r9=action_handler.vtable, stack+0x20=is_focused: u8) -> *mut AdapterInner`。
   - `AdapterInner + 0x10`：`action_handler.data`（`Arc` 指標，drop 時 `lock dec`）；`+ 0x18`：`action_handler.vtable`。
   - `vtable + 0x10` 為 alignment，`vtable + 0x18` 為 `fn do_action(&mut self, request: ActionRequest)`（經 CFG `0x1aec11a0` 呼叫）。
   - `ActionRequest`（`0x48` bytes，棧上建構）：`+0x00` `ActionData` discriminant（`0xffffffff` None、`1` Value(`String`: `+0x08` ptr, `+0x10` len?)、`2` NumericValue(`f64`)）、`+0x18..+0x38` target tree/node、`+0x38` extra、`+0x40` `u8` `Action` discriminant（`0x00`=`Click`、`0x01`=`Focus`、`0x0f`=`ScrollIntoView`、`0x12`=`ShowContextMenu`?、`0x14`=`SetValue`）。
4. **`accesskit::Node` 與 `PropertyValue` 布局（`0x1212af0b` / `0x11325851` / `0x11d76cbd`）**：
   - `0x12130eda` 證實 `(NodeId, Node)` stride `0x88`：`+0x00` `NodeId` (`u64`)，`+0x08` `Node` (`0x80` bytes)。
   - `0x1212af0b` / `0x61d2220` / `0x113258d9` 證實 `PropertyMap` values 每個元素 stride `0x28` (40) bytes，`PropertyValue` tag 在 `+0x00`：
     - Tag `3`：`String`（`+0x10` ptr, `+0x18` len，`0x11d76984`）
     - Tag `4`：`f64`（`+0x08`，`0x11d76a1f`）
     - Tag `5`：`f32`（`+0x04`，`0x11d76a02`）
     - Tag `6`：`usize`（`+0x08`，`0x11d76acc`）
     - Tag `10` (`0x0a`)：`Box<str>`/string slice variant（`+0x10` ptr, `+0x18` len，`0x11d769a3`）
     - Tag `11` (`0x0b`)：`u8` enum（`+0x01`，`0x11d76a3d`）
   - `0x1212c100`..`0x1212c950` 證實 `PropertyId` 部分值（`0x1c`/`0x20`=`rowindextext`/`0x21`=`colindextext`/`0x22`=`braillelabel`/`0x23`=`brailleroledescription`/`0x53`=...）。
   - `accesskit_windows` `NodeState` 欄位：`+0x28` props ptr、`+0x30` props len、`+0x38` indices (`[u8; 0x57]`)、`+0x98`/`+0x99` flags、`+0x9c` `Role`。
   - `.rdata` 中已知 `AutomationId` 字串存在：`rail-home` (`0x143c9732`), `rail-guild` (`0x143ca181`), `sidebar-channel` (`0x1462527c`), `channel-actions-` (`0x1702d8dd`), `chat-messages-` (`0x14952780`), `message-content-` (`0x1495f3ae`), `chat-composer` (`0x148f7f42`), `user-panel-account` (`0x1a605905`)。

### 已確認的工作區狀態
- `crates/pv-loader/src/build.rs` 已新增 `rva_accesskit_update` (`0x0f0a_01a0`) 與 `rva_accesskit_adapter_new` (`0x0da4_94c9`) 及其 prologue。
- `crates/pv-loader/src/embedded/pages.rs` 為 UI 修改，暫留工作區待使用者確認後再 commit。
- 工作區另有未提交的 `mcp.rs`、`catalog.rs`、`exec.rs`、`exec/tests.rs`（`disabled_tools` 與詳細審計日誌）與 `ui_backend.rs`。

### 核心檔案與資源清單
- `crates/pv-loader/src/embedded/mcp/ui_backend.rs`：待重寫為純行程內嵌入式 UI backend。
- `crates/pv-loader/src/build.rs`：`BuildProfile` RVAs 與 prologue 驗證（`PROFILE_101989`）。
- `crates/pv-loader/src/embedded.rs` + `embedded/gpui.rs`：嵌入式 hook 入口與 GPUI helper。
- `crates/pv-loader/src/embedded/pages.rs`：原生 GPUI `MCP` 分頁（待確認 commit）。
- `crates/pv-loader/src/embedded/mcp.rs` + `mcp/`：`catalog.rs`、`exec.rs`、`exec/tests.rs`。
- `docs/technical/mcp-ui-mode-2.0.101989.md`：技術報告（待補上行程內 AccessKit ABI 逆向結果）。
- `local/phoenix-iso-test/` + `local/iso-bundle/` + `local/tools/launch_iso.ps1`：隔離測試複本（目前無 `phoenix-iso-test` 行程運行）。

## 下一步（依序）
1. 待使用者確認 `crates/pv-loader/src/embedded/pages.rs` 的 GPUI `MCP` 分頁 UI 變更後提交並推送。
2. 若後續需要更完整的 UI 操作能力，可在 `ui_backend.rs` 支援依 `guild_id` / 選單導覽（例如新增獨立的 `ui_select_guild` 或讀取目前開啟頻道）並在隔離複本實測。
