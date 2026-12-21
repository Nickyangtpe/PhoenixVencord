# TODO.md — PhoenixVencord 待辦清單

> 只保留**未完成**與新發現的工作；完成項目直接刪除（歷史在 git 與 `local/notes/` 歸檔）。
> 主線目標：MCP API 模式已完成驗證，下一步進入 E3（GUI 互動模式）。

## E. 嵌入式 MCP 設定類別（進行中）

### E3. UI Interaction 模式（下一步主線）
- [ ] 研究 Phoenix GPUI 介面互動方式（頻道切換、訊息列表讀取、輸入框填寫、觸發送出），
      不直接呼叫 self-bot REST、不使用 raw token。
- [ ] 設計並實作 `UiInteraction` 後端，並將審核與 allow-list（DM/頻道/伺服器範圍）套用到 UI 操作。
- [ ] 補齊單元測試與隔離複本實測驗證。

## D. 其他長期項目
- [ ] 驗證官方 Phoenix 安裝器是否辨識既有 `phoenix-<version>` 目錄（用隔離乾淨 `Discord.exe`）。
- [ ] GUI 實作點擊完整下載/安裝流程（CLI 端到端已做）。
- [ ] 使用者正常關閉 Discord 後刪除 repo 殘留的 `pv_loader.dll`（不可自行終止正式程序）。
- [ ] `2.0.101989` blocked 帳號的 access-gate bypass 實測（需隔離 Windows 帳戶/VM）。
- [ ] 觀察並記錄新版 root `Discord.exe`/`Discord.exe.pv-backup` 行為。
