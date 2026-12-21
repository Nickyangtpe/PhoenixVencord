# TODO.md — PhoenixVencord 待辦清單

> 只保留**未完成**與新發現的工作；完成項目直接刪除（歷史在 git 與 `local/notes/` 歸檔）。
> 主線目標：將 `UiInteraction` 模式從外部 `IUIAutomation`/`HWND`/`PostMessageW` 徹底改為行程內嵌入式 AccessKit UI 讀寫（`0xf0a01a0` / `0xf03f040` / `ActionHandler::do_action`），並完成詳細審計日誌與工具開關驗證。

## E. 嵌入式 MCP 設定類別（進行中）
- [ ] 確認 `nav::QuickSwitcher` 真正註冊的 `DispatchNodeId` / `cx` listener table，讓 83+ 虛擬化伺服器清單可透過 Quick Switcher 直接跳轉任意 `guild_id`（目前 `ui_interaction` 僅靠 `role=0x5` link route 可直接點進已掛載頻道）。
- [ ] 確認 `chat-composer` `SetValue` + `Click` 是否實際觸發送出（若僅填入文字未送出，補上送出按鈕或 in-process GPUI key/action 觸發）。
- [ ] 將 `0xb963fa0` (`handle_accessibility_action`)、`0xb96a100` (`dispatch_action_on_node`)、`DispatchTree` (`window + 0xa80`) 與 `role=0x5` link route 實測結論補寫至 `docs/technical/mcp-ui-mode-2.0.101989.md`。
- [ ] 待使用者確認 `crates/pv-loader/src/embedded/pages.rs` UI 變更後提交。

## D. 其他長期項目
- [ ] 驗證官方 Phoenix 安裝器是否辨識既有 `phoenix-<version>` 目錄（用隔離乾淨 `Discord.exe`）。
- [ ] GUI 實作點擊完整下載/安裝流程（CLI 端到端已做）。
- [ ] 使用者正常關閉 Discord 後刪除 repo 殘留的 `pv_loader.dll`（不可自行終止正式程序）。
- [ ] `2.0.101989` blocked 帳號的 access-gate bypass 實測（需隔離 Windows 帳戶/VM）。
- [ ] 觀察並記錄新版 root `Discord.exe`/`Discord.exe.pv-backup` 行為。