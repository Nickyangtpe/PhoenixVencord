# TODO.md — PhoenixVencord 待辦清單

> 只保留**未完成**與新發現的工作；完成項目直接刪除（歷史在 git commit 與 `local/notes/handoff-archive-2026-12-23.md`）。

## Phase 3 — 穩定化與 `MessageLogger` 還原
- [ ] **對齊原版 Vencord 右鍵項目圖示與功能實測（Build #87 後續）**：
  - [ ] 找出並填入原生左側 `Icon` 索引（`item + 0x1f8`）：`Toggle Deleted Highlight`（eye/hide）、`Clear Message History`（history arrow）。
  - [ ] 實測點擊 `Toggle Deleted Highlight`、`View Edit History`、`Clear Message History` 三個項目的功能觸發與狀態更新。
- [ ] **實機互動與視覺確認**：於真實頻道/DM 驗證刪除染色、編輯歷史、`row_colors`（embed / link / compact）與點擊 `(已編輯)` 開啟 `HistoryModal`。
- [ ] **ABI 安全收尾**：
  - [ ] 修正 `hover_bar_detour` 依 `cap` 判斷（`cap < 2` 不得寫 `[div_inner+0xb8]` 內聯 `AnyElement`）。
  - [ ] 確認 `open_context_menu_detour` 的 sret 回傳值與原生 `mov rax, rsi` 契約一致。
- [ ] **記憶體與偶發 CFG 崩潰追蹤**：
  - [ ] 若本機安裝版再觸發 `ntdll!LdrpDispatchUserCallTarget`（`0x7ffb0f27c051`），依 Build #81+ 的 `regs` / `stk` 紀錄定位呼叫點並修復。
  - [ ] 視需要加入週期性記憶體 telemetry（`K32GetProcessMemoryInfo`）確認長期執行記憶體用量。
- [ ] （選做）以聚焦視窗驗證 `nav::QuickSwitcher` 與 `dispatch_gpui_composer_send_text`（`POST /messages`）。

## 長期項目
- [ ] 驗證官方 Phoenix 安裝器是否辨識既有 `phoenix-<version>` 目錄（隔離乾淨環境）。
- [ ] GUI 實作點擊完整下載／安裝流程（CLI 端到端已完成）。
- [ ] 使用者正常關閉 Discord 後清理 repo 殘留的 `pv_loader.dll`（不可自行終止正式程序）。
- [ ] `2.0.101989` blocked 帳號的 access-gate bypass 動態實測（需隔離 Windows 帳戶/VM）。
- [ ] 觀察並記錄新版 root `Discord.exe` / `Discord.exe.pv-backup` 官方更新行為。
