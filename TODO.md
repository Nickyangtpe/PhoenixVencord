# TODO.md — PhoenixVencord 待辦清單

> 只保留**未完成**與新發現的工作；完成項目直接刪除（歷史在 git 與 `local/notes/` 歸檔）。
> 主線目標：MCP API 模式與 E3（UI Interaction 模式初版）已完成驗證，待使用者確認 MCP UI 修改後可接續實機送訊與 DM 清單補齊或 D 項長期任務。

## E. 嵌入式 MCP 設定類別（收尾）
- [ ] 補齊 `UiInteraction` 模式在 `rail-home`（私人訊息）側邊欄的 `AutomationId` 探測，讓 `list_private_channels` 能列出 DM 項目。
- [ ] （可選）在授權測試頻道實測 `UiInteraction` 模式下核准後實際送出一則訊息（`SetValue` + `VK_RETURN`）。

## D. 其他長期項目
- [ ] 驗證官方 Phoenix 安裝器是否辨識既有 `phoenix-<version>` 目錄（用隔離乾淨 `Discord.exe`）。
- [ ] GUI 實作點擊完整下載/安裝流程（CLI 端到端已做）。
- [ ] 使用者正常關閉 Discord 後刪除 repo 殘留的 `pv_loader.dll`（不可自行終止正式程序）。
- [ ] `2.0.101989` blocked 帳號的 access-gate bypass 實測（需隔離 Windows 帳戶/VM）。
- [ ] 觀察並記錄新版 root `Discord.exe`/`Discord.exe.pv-backup` 行為。