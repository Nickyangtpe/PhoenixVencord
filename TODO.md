# TODO.md — PhoenixVencord 待辦清單

> 只保留**未完成**與新發現的工作；完成項目直接刪除（歷史在 git 與 `local/notes/` 歸檔）。
> 主線目標：將 `UiInteraction` 模式從外部 `IUIAutomation`/`HWND`/`PostMessageW` 徹底改為行程內嵌入式 AccessKit UI 讀寫（`0xf0a01a0` / `0xf03f040` / `ActionHandler::do_action`），並完成詳細審計日誌與工具開關驗證。

## E. 嵌入式 MCP 設定類別（進行中）
- [ ] 修正 `ui_accesskit.rs` 的 `RVA_ACTION_VT_QUICK_SWITCHER` / `RVA_ACTION_VT_JUMP_TO_GUILD` vtable 對應並實測（已確認 `0x1720f128` 為 `+0x18 type_id` helper vtable，而 `0x1724b398` 為 `+0x18 name()` vtable；另需確認 `dispatch_path` 目標節點是否含 Workspace 祖先，不要只猜 `tree_len - 1`）。
- [ ] 實作真正的 `chat-composer` 送出機制（已 live 證實 `Focus` → `SetValue` → `Click` 不會發出 `POST /messages`；需追蹤 `leyline::hosted::text_input::TextInput` 與 `chat-composer` 送出 action / keystroke 派發）。

## D. 其他長期項目
- [ ] 驗證官方 Phoenix 安裝器是否辨識既有 `phoenix-<version>` 目錄（用隔離乾淨 `Discord.exe`）。
- [ ] GUI 實作點擊完整下載/安裝流程（CLI 端到端已做）。
- [ ] 使用者正常關閉 Discord 後刪除 repo 殘留的 `pv_loader.dll`（不可自行終止正式程序）。
- [ ] `2.0.101989` blocked 帳號的 access-gate bypass 實測（需隔離 Windows 帳戶/VM）。
- [ ] 觀察並記錄新版 root `Discord.exe`/`Discord.exe.pv-backup` 行為。