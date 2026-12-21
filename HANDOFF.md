# HANDOFF.md — PhoenixVencord 交接報告

> 本檔只保留**目前狀態、仍需要的資源、未驗證假設與下一步**。已完成且被取代的歷史已歸檔到
> `local/notes/handoff-archive-2026-12-21.md`（`local/` 不進 git）。每次完成一個小階段就更新
> `## 目前進行中`，並同步修剪 `TODO.md`。

最後更新：2026-12-21

## 目前進行中（MCP API 模式與 E3 UI Interaction 初版皆已實作並通過離線/隔離複本驗證）

### 正在做什麼
- **MCP API 模式（`ApiRequest`）**與 **E3 `UiInteraction` 模式（Windows UI Automation / AccessKit 後端）** 皆已實作並通過離線測試與隔離複本實測；技術報告見 `docs/technical/mcp-api-mode-2.0.101989.md` 與 `docs/technical/mcp-ui-mode-2.0.101989.md`。
- GPUI `MCP` 分頁介面重構（`crates/pv-loader/src/embedded/pages.rs`）已更新於本機與 beta zip，依規則待使用者確認後再 commit。

### 剛完成的關鍵項目
1. **TODO E3：`UiInteraction` 後端（`crates/pv-loader/src/embedded/mcp/ui_backend.rs` + `exec.rs`）**：
   - 以原生 Windows `IUIAutomation`（`uiautomationcore.dll`）與 Discord Phoenix 內建 AccessKit 節點對接（`rail-home`、`rail-guild`、`sidebar-channel`、`channel-actions-<id>`、`chat-messages-<ch>-<msg>`、`message-content-<msg>`、`chat-composer`、`user-panel-account`），零 self-bot REST、零 raw token。
   - 沿用 `read_only`、`require_approval`、`dry_run` 與 `allowed_channels`/`allowed_guilds`/`allowed_users` 範圍檢查；不支援的 REST 工具明確回傳 `unsupported_in_ui_mode`。
   - 隔離複本（`local/phoenix-iso-test/Discord.exe`）實測通過：`get_current_user`、`get_basic_guild`（13）、`list_guild_channels`（10）、`list_messages`、`send_message`（`dry_run` + `approval_required` + `cancel_approval`）、`unsupported_in_ui_mode`。
2. **MCP GPUI 介面重構（`crates/pv-loader/src/embedded/pages.rs`，尚未 commit，待使用者確認）**：
   - 統一全英文、產品語氣、4 層結構（Command Bar / 4-Tile KPI Strip / 3 Segmented Sub-Tabs / 低飽和中性標籤）。
3. **規則更新（`AGENTS.md`）**：
   - 明確記錄「完成階段時，若非 UI 修改或插件相關變更，可自行 `git commit` / `git push origin main`」。

### 核心檔案與資源清單
- `crates/pv-loader/src/embedded/pages.rs`：原生 GPUI `MCP` 分頁（`build_mcp_tab`、`KEY_MCP_*` handlers、`APPROVE` 輸入框）。
- `crates/pv-loader/src/embedded/mcp.rs` + `mcp/`：`ui_backend.rs`、`sha256.rs`、`redact.rs`、`token.rs`、`catalog.rs`（`catalog.json` 257 tools / `registry.json` 979 endpoints）、`audit.rs`、`http.rs`、`exec.rs`（+ `exec/tests.rs`）、`approval.rs`、`test_support.rs`。
- `docs/technical/mcp-api-mode-2.0.101989.md` 與 `docs/technical/mcp-ui-mode-2.0.101989.md`：技術報告（觀察/推論/未知）。
- `local/phoenix-iso-test/` + `local/iso-bundle/` + `local/tools/launch_iso.ps1`：隔離測試複本與啟動腳本（使用 `%LOCALAPPDATA%\DiscordPhoenix\`）。
- `local/ida/phoenix-2.0.101652.i64`、`%APPDATA%\Hex-Rays\IDA Pro\idat.exe`、`local/tools/`：靜態逆向工具。

### 尚未驗證 / 注意事項
- `list_private_channels` 在 `rail-home` 頁面回傳 `0` 筆，推測 DM 側邊欄項目使用不同於 `channel-actions-<id>` 的 `AutomationId`。
- `UiInteraction` 模式下人類按下 `Approve` 後實際透過 `SetValue` + `VK_RETURN` 送出訊息，尚待在授權頻道實機驗證。
- `crates/pv-loader/src/embedded/pages.rs` 為 UI 修改，暫留工作區待使用者確認後再 commit。

## 下一步（依序）
1. 探測 `rail-home`（私人訊息）側邊欄 DM 列表的 UIA `AutomationId`，補齊 `list_private_channels` 的 `UiInteraction` 實作。
2. 等待使用者確認 `pages.rs` 的 MCP UI 重構，或接續 `TODO.md` 的 D 項長期任務。
