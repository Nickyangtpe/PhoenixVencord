# TODO.md — PhoenixVencord 待辦清單

> 只保留**未完成**與新發現的工作；完成項目直接刪除（歷史在 git 與 `local/notes/` 歸檔）。
> 主線目標：將 `UiInteraction` 模式從外部 `IUIAutomation`/`HWND`/`PostMessageW` 徹底改為行程內嵌入式 AccessKit UI 讀寫（`0xf0a01a0` / `0xf03f040` / `ActionHandler::do_action`），並完成詳細審計日誌與工具開關驗證。

## E. 嵌入式 MCP 設定類別（進行中）
- [ ] 使用者以新版 `local/PhoenixVencord-Beta/` 部署新版 `pv-shim.exe` / `pv_loader.dll`（Build #43），實機驗證：
  1. 開機自啟（`Update.exe`）直接開啟注入後的 Phoenix 且不再要求重新登入。
  2. Vencord 主頁無 `Hint: ...` 文字，最底部顯示 `PhoenixVencord · Build #43 (...)` 灰色小字；切換設定分頁時側欄 Vencord 圖示不閃跳。
  3. 關閉再重開設定時，MCP 警告視窗（Self-Bot & Ban Risk + AI 讀取風險）不會殘留重複跳出；MCP 主畫面精簡、`Tools` 2 欄卡片等寬等高對齊、勾選框不跳動、`Scope Allow-List` 全介面增刪正常。
- [ ] **Git 同步確認**：本次含 UI 變更（依 `AGENTS.md` 規則 #6 需使用者明確點頭後再 `git commit` / `git push origin main`）。
- [ ] **整體架構與 Debug 用 MCP 基礎建設**：完成 MCP 自訂除錯工具（即時 log/狀態/AccessKit 節點快照/UI 樹查詢）與 `pv-loader` 模組分層規劃，並完成 `nav::QuickSwitcher` 與 `chat-composer` 真實送訊的 live 驗證。

## D. 其他長期項目
- [ ] 驗證官方 Phoenix 安裝器是否辨識既有 `phoenix-<version>` 目錄（用隔離乾淨 `Discord.exe`）。
- [ ] GUI 實作點擊完整下載/安裝流程（CLI 端到端已做）。
- [ ] 使用者正常關閉 Discord 後刪除 repo 殘留的 `pv_loader.dll`（不可自行終止正式程序）。
- [ ] `2.0.101989` blocked 帳號的 access-gate bypass 實測（需隔離 Windows 帳戶/VM）。
- [ ] 觀察並記錄新版 root `Discord.exe`/`Discord.exe.pv-backup` 行為。