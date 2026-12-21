# HANDOFF.md — PhoenixVencord 交接報告

> 本檔只保留**目前狀態、仍需要的資源、未驗證假設與下一步**。已完成且被取代的歷史已歸檔到
> `local/notes/handoff-archive-2026-12-21.md`（`local/` 不進 git）。每次完成一個小階段就更新
> `## 目前進行中`，並同步修剪 `TODO.md`。

最後更新：2026-12-21

## 目前進行中（MCP API 模式已完成並驗證 → 準備進入 TODO E3：UI Interaction 模式）

### 正在做什麼
- **MCP API 模式（`ApiRequest`）已全部完成、通過離線單元/stub 測試與隔離複本 live 驗證**，技術報告見
  `docs/technical/mcp-api-mode-2.0.101989.md`，Release 產物已更新至 `local/PhoenixVencord-Beta/` 與
  `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`。
- 下一步主線：TODO E3 — 設計並實作 `1. 透過介面互動（推薦）`（`UiInteraction` 模式，透過 GPUI/Win32
  介面互動而不直接呼叫 self-bot REST / 不使用 raw token）。

### 剛完成的關鍵項目
1. `crates/pv-loader/src/lib.rs`：
   - `PV_MODE=net-active` 初始化完成時，若 `mcp-settings.json` 的 `enabled == true` 會自動啟動 loopback MCP 伺服器。
   - 修正 `capture_auth_token_from_request`（`ctx + 0x90` / `ctx + 0x98` 布局），在 `2.0.101989` 隔離複本登入後成功於記憶體擷取 token。
2. 隔離複本 live 驗證（`local/phoenix-iso-test/`，日誌隔離於 `%LOCALAPPDATA%\DiscordPhoenix\`）：
   - `GET /health` 回傳 `{"port":38421,"running":true,"status":"ok"}`。
   - `get_server_status`：`token.configured = true`（`sha256:` 指紋）、`mode_selected = "api_request"`、`ui = "embedded_gpui_no_html"`。
   - 受限範圍實測 `get_current_user`、`list_messages`、`get_basic_guild` 皆回傳 `ok`；allow-list 外 ID 回傳 `scope_denied`；`identity` 自動填入；`pv-loader.log` / `mcp-audit.jsonl` / `mcp-settings.json` 掃描 token regex 皆 `0` 筆命中；測試後已停止隔離複本。
3. 完整建置與打包：
   - `cargo test --workspace --offline` 全綠（`pv-loader` 77 passed）。
   - `cargo build --workspace --release --offline` 成功並更新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`。

### 核心檔案與資源清單
- `crates/pv-loader/src/embedded/pages.rs`：原生 GPUI `MCP` 分頁（`build_mcp_tab`、`KEY_MCP_*` handlers、`APPROVE` 輸入框）。
- `crates/pv-loader/src/embedded/mcp.rs` + `mcp/`：`sha256.rs`、`redact.rs`、`token.rs`、`catalog.rs`（`catalog.json` 257 tools / `registry.json` 979 endpoints）、`audit.rs`、`http.rs`、`exec.rs`（+ `exec/tests.rs`）、`approval.rs`、`test_support.rs`。
- `docs/technical/mcp-api-mode-2.0.101989.md`：MCP API 模式技術報告（觀察/推論/未知）。
- `local/phoenix-iso-test/` + `local/iso-bundle/` + `local/tools/launch_iso.ps1`：隔離測試複本與啟動腳本（使用 `%LOCALAPPDATA%\DiscordPhoenix\`）。
- `local/ida/phoenix-2.0.101652.i64`、`%APPDATA%\Hex-Rays\IDA Pro\idat.exe`、`local/tools/`：靜態逆向工具。
- `local/refs/discord-user-mcp/`：參考原始碼（行為契約已整理，勿重讀整份）。

### 尚未驗證 / 注意事項
- GPUI `MCP` 分頁手動輸入 `APPROVE` 點擊核准的實機互動由單元/stub 測試與程式碼檢查覆蓋，尚未在實機 UI 上手動點擊測試（需要時可由隔離複本開啟設定測試）。
- `TODO.md` E3（UI Interaction 模式）尚未開始。

## 下一步（依序）
1. 研究 Phoenix `2.0.101989` GPUI 元件樹／文字輸入／發送訊息事件或 Win32 UI 互動機制，設計 TODO E3（`UiInteraction` 模式，不使用 raw token / self-bot REST）。
2. 在隔離複本實作並驗證 `UiInteraction` 的安全範圍（allow-list 與審核閘門）。
