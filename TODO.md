# TODO.md — PhoenixVencord 待辦清單

> 只保留**未完成**與新發現的工作；完成項目直接刪除（歷史在 git 與 `local/notes/` 歸檔）。
> 主線目標：將 `UiInteraction` 模式從外部 `IUIAutomation`/`HWND`/`PostMessageW` 徹底改為行程內嵌入式 AccessKit UI 讀寫（`0xf0a01a0` / `0xf03f040` / `ActionHandler::do_action`），並完成詳細審計日誌與工具開關驗證。

## E. 整體架構與基礎功能（目前主線，見 `docs/technical/architecture-plan.md`）
- [x] **外部 AI 評估修復（Build #48，已通過單元測試）**：
  - `send_chat_message` 正確傳遞 `dispatch_gpui_composer_send_text` 錯誤。
  - `scope_allows` 與 `scope_allows_args` 改為 fail-closed。
  - Loopback `POST /mcp` 加入 per-run Bearer token / `X-PV-MCP-Token` 驗證（401/200）。
- [x] **Phase 1 — 基礎設施收斂**（已全部完成，Build #67）：
  - `embedded/widgets.rs`、`hook_registry.rs`（已接入全部 8 處 `sigscan::resolve_hook`）、`embedded/keys.rs`（含不重疊單元測試）、`embedded/pages/` 完整拆分（`mod.rs` / `vencord.rs` / `plugins.rs` / `mcp.rs` / `themes.rs` / `misc.rs`）。
- [x] **Phase 2 — 核心功能與除錯閉環**（已於 Build #71 結案）：
  - `embedded/mcp/debug_tools.rs`（`pv_debug_status`、`pv_debug_logs`、`pv_debug_ui_tree`）、per-run loopback auth 落檔 (`mcp-auth-token`)、`set_nonblocking(false)` 修復 `10053/10054` 連線重置（連發 5 次穩定 `ok`）。
  - 隔離複本 Live 驗證通過：401/200 auth、`pv_debug_status`（11/11 hooks `ok`）、`pv_debug_logs`、`pv_debug_ui_tree`、`get_guild`、`list_messages` route match；確認 `READY` 與 `READY_SUPPLEMENTAL` 皆為 `data_mode: "partial"` 不含 guild `name`/`channels`。
  - 使用者已實機驗證 Build #67（QuickCSS 不凍結、開機自啟、頁尾 Build 小字、警告視窗不殘留、2 欄對齊）。
- [~] **Phase 3 — 穩定化與插件擴充**：
  - [x] 收斂 `pv-launcher` CLI/GUI Phoenix 路徑解析與安裝/下載邏輯一致性（重用 `resolve_phoenix_for_install()`）。
  - [~] **隨機閃退／卡頓診斷與鎖競爭修復**（Build #78 已加入 `install_crash_diagnostics`、`is_writable`/`memory_range_accessible` 與 `a6: f32` ABI 修正並通過隔離 Live 驗證）：
    - [x] `context_menu.rs` `inject_custom_items` 改用單次 `host_state().try_lock()` 並完成 `pages/mod.rs` 鎖稽核。
    - [~] **本機安裝版閃退日誌（Build #79 → Build #80，`%LOCALAPPDATA%\PhoenixVencord\pv-loader.log`）**：
      - [x] 修復 `pv_loader.dll+0x230a9f`（`std::str::from_utf8` `target=0x20000000002`）：`lib.rs` 中 `try_read_rust_string` / `try_read_bytes_slice` / `observe_http_send` / `observe_gateway_inflate` 補齊 `memory_range_accessible(..., false)`，並為 `veh_crash_logger` 加上 `VirtualQuery` 區域與 `RtlCaptureStackBackTrace` 堆疊記錄。
      - [~] **定位 `mod=unknown addr=0x7ffb0f27c051`（已確認為 Windows CFG `ntdll!LdrpDispatchUserCallTarget` 檢查無效 `RAX` 函式指標）**：
        - [x] Build #81 已於 `veh_crash_logger()` 加入 `regs=[...]` 與 `stk=[...]`（`[rsp..rsp+0x140]` 模組返回位址掃描），並同步 `local/PhoenixVencord-Beta/pv_loader.dll`（`4,282,368` bytes）。
        - [ ] 更新本機安裝版為 Build #81 後重開觸發一次，依新 log 的 `regs` / `stk` 鎖定呼叫 CFG 檢查的實際函式並修復。
  - [~] **`MessageLogger` 1:1 原版還原**（依使用者 7 張截圖回饋深挖修復）：
    - [x] **右鍵訊息閃退修復（Build #83 已驗證）**：`context_menu.rs` 以 `NATIVE_CONTEXT_MENU_INJECTION_ENABLED = false` 停用原生 `MenuVec` 自訂項目注入，保留刪除訊息按鈕過濾與渲染功能；`pv-loader` 92 tests passed、release build `4,249,600` bytes 已同步 `local/PhoenixVencord-Beta/`，隔離複本啟用 `MessageLogger` 實測 50 次 `[ctx]` / 0 crash，技術文件已更新 `docs/technical/message-logger-native-ui-2.0.101989.md`。
    - [ ] 待有可驗證的原生 `MenuItem` 建構/clone API（或 GPUI 自繪選單）後，恢復 `MessageLogger` 的 `Clear Message Log` / `Toggle Deleted Highlight` / `Clear Message History` 右鍵項目（目前以設定頁與 hover `Clear history` 替代；通用注入亦暫停）。
    - [x] 觀察上游 `../Vencord/src/plugins/messageLogger/` UI 與互動。
    - [x] `ml-remove-history` / `vc-ml-clear-channel` / `clear_all` 移除多餘 `MessageBox` 並同步 `drain_host_ui_signals`。
    - [x] **修復 #1~#4 實作與離線測試**：已完成 `context_menu.rs`（`last_hovered_message_id`、`buttonsToRemove`、項目過濾）、`message_logger_ui.rs`（`message_content_detour`、`message_inner_layout_detour`、`hover_bar_detour`、點擊 `(已編輯)` 開啟 `HistoryModal`）、`keys.rs`、`pages/mod.rs`、`build.rs` 與 `docs/technical/message-logger-native-ui-2.0.101989.md`；`pv-loader` 92 tests + `pv-plugins` 8 tests + release build (`4,273,664` bytes) 已同步 `local/PhoenixVencord-Beta/`。
    - [x] **隔離複本 Live 驗證**：`local/phoenix-iso-test/Discord.exe` (`2.0.101989`) `pv_debug_status` **14/14 hooks `ok`**（含 `message_content=0x7dce4ed`、`message_inner_layout=0x7e62255`、`hover_bar_2=0x7e651b1`），0 筆 `[crash-veh]`/`[crash-panic]`，已清理行程。
    - [ ] **實機互動與截圖確認**：請使用者於真實頻道/DM 觸發刪除、編輯、右鍵選單與點擊 `(已編輯)` 開啟 `HistoryModal`，確認無誤後再提交。
  - [ ] （選做）在需要真實互動時，以使用者聚焦視窗驗證 `nav::QuickSwitcher` 與 `dispatch_gpui_composer_send_text`（`POST /messages`）。

## D. 其他長期項目
- [ ] 驗證官方 Phoenix 安裝器是否辨識既有 `phoenix-<version>` 目錄（用隔離乾淨 `Discord.exe`）。
- [ ] GUI 實作點擊完整下載/安裝流程（CLI 端到端已做）。
- [ ] 使用者正常關閉 Discord 後刪除 repo 殘留的 `pv_loader.dll`（不可自行終止正式程序）。
- [ ] `2.0.101989` blocked 帳號的 access-gate bypass 實測（需隔離 Windows 帳戶/VM）。
- [ ] 觀察並記錄新版 root `Discord.exe`/`Discord.exe.pv-backup` 行為。