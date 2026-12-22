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
- [~] **Phase 2 — 核心功能與除錯閉環**：
  - [x] 新增 `embedded/mcp/debug_tools.rs`（`pv_debug_status`、`pv_debug_logs`、`pv_debug_ui_tree`）並接入 `tools/list` 與 `tools/call`。
  - [x] 隔離複本 Live 驗證：loopback 401/200 auth、`pv_debug_status`（11/11 hooks `ok`）、`pv_debug_logs`、`pv_debug_ui_tree`（779 節點）。
  - [ ] 隔離複本 Live 驗證（互動類）：進入頻道後驗證 `nav::QuickSwitcher`、`dispatch_gpui_composer_send_text`（`POST /messages`），以及實機確認 QuickCSS 開啟不凍結、開機自啟、頁尾 Build 小字、警告視窗不殘留、2 欄對齊。
- [ ] 使用者以新版 `local/PhoenixVencord-Beta/` 部署新版 `pv-shim.exe` / `pv_loader.dll`（Build #43），實機驗證：
  1. 開機自啟（`Update.exe`）直接開啟注入後的 Phoenix 且不再要求重新登入。
  2. Vencord 主頁無 `Hint: ...` 文字，最底部顯示 `PhoenixVencord · Build #43 (...)` 灰色小字；切換設定分頁時側欄 Vencord 圖示不閃跳。
  3. 關閉再重開設定時，MCP 警告視窗（Self-Bot & Ban Risk + AI 讀取風險）不會殘留重複跳出；MCP 主畫面精簡、`Tools` 2 欄卡片等寬等高對齊、勾選框不跳動、`Scope Allow-List` 全介面增刪正常。

## D. 其他長期項目
- [ ] 驗證官方 Phoenix 安裝器是否辨識既有 `phoenix-<version>` 目錄（用隔離乾淨 `Discord.exe`）。
- [ ] GUI 實作點擊完整下載/安裝流程（CLI 端到端已做）。
- [ ] 使用者正常關閉 Discord 後刪除 repo 殘留的 `pv_loader.dll`（不可自行終止正式程序）。
- [ ] `2.0.101989` blocked 帳號的 access-gate bypass 實測（需隔離 Windows 帳戶/VM）。
- [ ] 觀察並記錄新版 root `Discord.exe`/`Discord.exe.pv-backup` 行為。