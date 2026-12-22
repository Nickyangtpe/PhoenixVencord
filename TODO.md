# TODO.md — PhoenixVencord 待辦清單

> 只保留**未完成**與新發現的工作；完成項目直接刪除（歷史在 git commit 與 `local/notes/handoff-archive-2026-12-23.md`）。

## Phase 3 — 開啟設定閃退診斷（Build #89 已修復）
- [x] 實作 `pv-inject --crash-watch <pid>` 外部 crash handler（DebugActiveProcess 監看 fastfail、記錄 `[crash-watch]`、可選 MiniDump），由 `pv-inject` 注入後自動以 detached 方式啟動（`PV_NO_CRASH_WATCH=1` 停用）。
- [x] 用 `local/tmp/cfgtest/bad_delay.exe` 與隔離 Discord 驗證 watcher；已捕捉開啟設定時的 `0xC0000409` (`FAST_FAIL_GUARD_ICALL_CHECK_FAILURE`, params=[0xa])，exit code `0xc0000409`。
- [x] 在 watcher 加入 dbghelp `StackWalk64` 完整 unwind backtrace（含符號），定位 CFG 失敗的確切呼叫端與無效間接呼叫目標：確認是 `sidebar::extend_sidebar_list` (`0xd300b` 的 `__guard_dispatch_icall_fptr`) 間接呼叫 `Discord.exe+0xb8f97a0`（`rva_clone_weak`），目標不在 Discord CFG table。
- [x] 移除 `.cargo/config.toml` 的全域 `-C control-flow-guard=y` 回歸來源並重建；已驗證右鍵 native menu 回呼仍可通過非 CFG 模組預設有效規則（`Toggle Deleted Highlight` 點擊成功、無崩潰）。
- [x] 隔離複本重現（`local/tools/launch_iso.ps1`，Build #89）：開啟設定不閃退（`[emb] on_list_call`、`[emb] sidebar extended` 正常記錄），右鍵 menu 注入=3、三個項目圖示正常且可點擊。
- [ ] 補強診斷（選做）：在 `abi_log` 對 `[emb]` 改同步 append+flush `PV_LOG`，並於 settings hooks 入口加入日誌（輔助未來 fastfail 前最後到達點）。

## Phase 3 — 穩定化與 `MessageLogger` 還原
- [ ] **對齊原版 Vencord 右鍵項目點擊功能實測（Build #88/#89）**：
  - [x] `Toggle Deleted Highlight`：Build #89 隔離實測點擊成功（選單關閉、訊息列樣式切換、行程存活）。
  - [ ] 實測 `View Edit History` 與 `Clear Message History` 的功能觸發與狀態更新。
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
