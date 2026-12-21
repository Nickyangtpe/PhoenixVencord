# TODO.md — PhoenixVencord 待辦清單

> 只保留**未完成**與新發現的工作；完成項目直接刪除（歷史在 git 與 `local/notes/` 歸檔）。
> 主線目標：將 `UiInteraction` 模式從外部 `IUIAutomation`/`HWND`/`PostMessageW` 徹底改為行程內嵌入式 AccessKit UI 讀寫（`0xf0a01a0` / `0xf03f040` / `ActionHandler::do_action`），並完成詳細審計日誌與工具開關驗證。

## E. 嵌入式 MCP 設定類別（進行中）
- [x] 依 live `[ak-probe]` / `[ak-prop]` 已鎖定的 `accesskit::Node` 布局（`+0x00 cap`, `+0x08 props_ptr`, `+0x10 props_len`, `+0x18 indices: [u8; 0x57]`, `+0x7c Role`, `+0x7d flags`）與 `PropertyId`（`0x0f Name`, `0x11 Description`, `0x13 AuthorId`, `0x1c Value`），完成 `crates/pv-loader/src/embedded/ui_accesskit.rs` 直接欄位讀取。
- [x] 在隔離複本 `local/phoenix-iso-test/Discord.exe` 實測 `ui_accesskit` hook、`disabled_tools`（`tools/list` 257→256 與 `tool_disabled`）、`get_current_user`、`get_basic_guild`、`list_private_channels`（`ActionHandler::do_action(Click)` 無 crash）、`send_message` (`dry_run: true`) 與審計日誌，並停止複本行程、還原設定。
- [x] 更新 `docs/technical/mcp-ui-mode-2.0.101989.md`、`HANDOFF.md`、`TODO.md` 並同步 git。
- [ ] 待使用者確認 `crates/pv-loader/src/embedded/pages.rs` UI 變更後提交。

## D. 其他長期項目
- [ ] 驗證官方 Phoenix 安裝器是否辨識既有 `phoenix-<version>` 目錄（用隔離乾淨 `Discord.exe`）。
- [ ] GUI 實作點擊完整下載/安裝流程（CLI 端到端已做）。
- [ ] 使用者正常關閉 Discord 後刪除 repo 殘留的 `pv_loader.dll`（不可自行終止正式程序）。
- [ ] `2.0.101989` blocked 帳號的 access-gate bypass 實測（需隔離 Windows 帳戶/VM）。
- [ ] 觀察並記錄新版 root `Discord.exe`/`Discord.exe.pv-backup` 行為。