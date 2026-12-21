# Embedded MCP API 模式技術報告（Discord Phoenix 2.0.101989）

最後更新：2026-12-21  
目標版本：Discord Phoenix `2.0.101989`（隔離測試目錄 `local/phoenix-iso-test/Discord.exe`）  
架構範圍：`crates/pv-loader/src/embedded/mcp.rs`、`crates/pv-loader/src/embedded/mcp/*`、`crates/pv-loader/src/embedded/pages.rs`、`crates/pv-loader/src/lib.rs`

> 證據分類依專案規則標示：**觀察**（實測、反組譯或程式輸出讀到）、**推論**（合理推導但未單獨驗證）、**未知/待驗證**。  
> 本文不含任何 token、Cookie、Authorization、個人帳號/頻道/伺服器 ID 或含使用者名稱的絕對路徑。

---

## 1. 架構與安全設計（觀察）

1. **無 HTML Dashboard、純原生 GPUI 嵌入**
   - 原本外部參考專案（`local/refs/discord-user-mcp/`，MIT，僅作行為契約參考）使用本地網頁 console；本實作改為直接嵌入 Phoenix 原生 GPUI 設定頁（`Discord Settings -> Vencord Settings -> MCP`，位於 `Plugins` 下方）。
   - `POST /mcp`（JSON-RPC 2.0）與 `GET /health` 僅綁定 `127.0.0.1:<port>`（預設 `38421`），不輸出 CORS 標頭、不提供任何 HTML 頁面；其他路徑回傳 `404 not_found`。
   - `get_server_status` 回報 `ui = "embedded_gpui_no_html"`、`embedded_ui = "embedded_gpui_no_html"`、`mode.approval_console.panel = "embedded_gpui_approval_panel"`。

2. **雙模式切換**
   - UI 支援兩種模式標籤：`1. 透過介面互動（推薦）`（`UiInteraction`）與 `2. API 請求（風險）`（`ApiRequest`）。
   - 本報告涵蓋已完成並驗證的 **API 請求模式**；介面互動模式列為下一階段（TODO E3）。

3. **自動啟動（net-active）**
   - `crates/pv-loader/src/lib.rs` 在 `PV_MODE=net-active` 初始化完成時讀取 `%LOCALAPPDATA%\PhoenixVencord\mcp-settings.json`（或 `PV_CONFIG` 同目錄）；若 `enabled = true`，自動啟動 loopback MCP 伺服器並記錄 `MCP server auto-started on 127.0.0.1:<port>/mcp`（不含 token）。

---

## 2. 記憶體內 Token 擷取（觀察）

1. **觀測位置與結構**
   - 在 `observe_http_send(_self_ptr, req_ptr, ...)`（hook RVA `0x102ff1e0` on `2.0.101989`）中，`capture_auth_token_from_request(req_ptr)` 透過 `VirtualQuery` 安全檢查指標可讀性：
     - `*(req_ptr + 0x8)` 指向 session/auth context（`ctx`）。
     - 在已登入狀態的 `2.0.101989` 隔離實測中，`ctx + 0x90` 三個 machine word 為 `(len_or_cap, ptr, len_or_cap)`，`ctx + 0x98` 指向 70 字元 token 位元組緩衝區。
     - `capture_auth_token_from_request` 先嘗試 `try_read_rust_string(ctx + 0x90)` 與 `ctx + 0x98`，若 word 順序為 `(cap_or_flag, ptr, len)` 則讀取 `[ptr .. ptr + len]` 並以 `looks_like_discord_token` 驗證：長度 `40..=200`、字元集 `[A-Za-z0-9._-]`、三段以 `.` 分隔、第一段 base64url 解碼全為 ASCII 數字。
2. **實測結果（觀察）**
   - 隔離複本登入後，在 `pv-loader` 送出 REST 請求或登入完成後的請求時成功擷取並快取 token。
   - `get_server_status` 回報 `token.configured = true`、`token.source = "discord_client_memory"`、`token.fingerprint = "sha256:<12 hex>"`、`token.bot_tokens_supported = false`。
   - 整個流程**不讀取** `%APPDATA%\discord\phoenix\session.json`、`accounts.json` 或認證管理員憑證，token 僅存於行程記憶體 `OnceLock<Mutex<Option<String>>>`，並立即註冊進 `redact::register_secret`。

---

## 3. Outbound HTTP、Rate Limit 與 Tool Catalog（觀察）

1. **WinHTTP 傳輸（`crates/pv-loader/src/embedded/mcp/http.rs`）**
   - 直接使用 Windows WinHTTP FFI（參考 `crates/pv-launcher/src/phoenix_download.rs` 風格），預設目標 `https://discord.com/api/v10`（測試可注入 loopback stub URL）。
   - 使用 raw user token 放 `Authorization`（不加 `Bot `），搭配 `Accept: */*`、`Accept-Language: en-US,en;q=0.9`、`User-Agent`、`X-Discord-Locale: en-US`、`X-Discord-Timezone: Etc/UTC`、`X-Audit-Log-Reason`（percent-encoded，上限 512）。
   - 停用自動 redirect；`401` 不重試；`429` 依 `retry_after` / `retry-after` / `x-ratelimit-reset` 做 per-bucket 與 global backoff；`500/502/503/504` 指數退避加 jitter；網路錯誤僅重試 idempotent 方法（`GET`/`HEAD`/`OPTIONS`/`PUT`/`DELETE`）。
2. **工具目錄與註冊表（`crates/pv-loader/src/embedded/mcp/catalog.rs`）**
   - 內嵌 `catalog.json`（257 tools：8 local + 110 core REST + 139 extended；風險分布 read 152 / write 35 / admin 34 / destructive 20 / sensitive 16）與 `registry.json`（979 endpoints：implemented 243 / documented 523 / unsupported 213）。
   - 實作 8 個本地系統/審核/限流/registry 工具，以及完整輸入驗證與 10 個特殊 request builder（含 `list_messages`、`send_message`、`edit_message`、`update_channel`、`create_group_dm`、`reorder_guild_roles`、`create_scheduled_event`、`set_custom_status` 等）。

---

## 4. 審核狀態機、Redaction 與稽核日誌（觀察）

1. **審核狀態機（`mcp.rs` + `mcp/approval.rs`）**
   - 狀態：`pending -> approved -> executing -> completed | failed | expired | denied | cancelled`。
   - Read-only 模式阻擋所有 mutating 工具；allow-list 可限制 `allowed_users` / `allowed_channels` / `allowed_guilds`。
   - High-risk（`admin` / `destructive` / `sensitive`）需在 GPUI `MCP` 面板輸入 `APPROVE` 才能核准；No MCP tool 可自行核准（僅提供 `cancel_approval`）。
   - 執行前再次檢查逾期（`approval_expired`）與 `sha256:` canonical JSON 參數雜湊（`approval_arguments_tampered`），單次 claim 防止重放；超過 256 KiB 結果自動截斷；重啟時殘留 `approved`/`executing` 標記為 `failed`（`server_restarted`）。
2. **稽核與遮罩（`mcp/audit.rs` + `mcp/redact.rs`）**
   - `mcp-audit.jsonl`（5 MiB 輪替至 `.1`）以平鋪 `{ts, event, ...fields}` 寫入，並對 `Authorization`、`Cookie`、token 形狀與已註冊 secret 遞迴遮罩。

---

## 5. 測試與隔離驗證結果（觀察）

1. **自動化測試**
   - `cargo test --workspace --offline`：全數通過（含 `pv-loader` 77 passed, 0 failed，覆蓋 loopback stub server 讀寫、approval worker、tamper/expiry/orphan、rate limit、audit 輪替與 redaction）。
   - `cargo build --workspace --release --offline`：建置成功。
2. **隔離複本 Live 驗證（`local/phoenix-iso-test/`，日誌隔離於 `%LOCALAPPDATA%\DiscordPhoenix\`）**
   - `GET /health` 回傳 `{"port":38421,"running":true,"status":"ok"}`。
   - `get_server_status` 回傳 `token.configured = true`（`sha256:` 指紋）、`mode_selected = "api_request"`、`ui = "embedded_gpui_no_html"`。
   - 受限範圍內實測 `get_current_user`（`users.me`）、`list_messages`（allow-list 內 DM channel）與 `get_basic_guild`（allow-list 內 guild）皆回傳 `status = "ok"`；allow-list 外的 channel ID 被拒絕並回傳 `scope_denied`。
   - `identity` 自動填入 `user_id`/`username`/`global_name`；對 `pv-loader.log`、`mcp-audit.jsonl`、`mcp-settings.json` 進行 token regex 掃描皆為 `0` 筆命中。
   - 測試結束後已停止由 `local/` 啟動的隔離複本程序，未觸碰正式 Discord 安裝與資料。

---

## 6. 推論與未知 / 下一步

- **推論**：`ctx + 0x90` 在 `2.0.101989` 對應 Rust struct 欄位布局使 `ptr` 位於 `+0x98`，與單純 `(cap, ptr, len)` 假設不同，故需保留雙順序讀取檢查；其他版本 Phoenix 若 struct 欄位重排需重新核對 offset。
- **未知 / 待驗證**：
  - GPUI `MCP` 設定分頁中手動輸入 `APPROVE` 核准 write/high-risk 工具的即時互動體驗（目前透過自動化單元/stub 測試與 UI 程式碼檢查覆蓋，實機按鈕點擊待使用者視需要手測）。
  - TODO E3：UI Interaction 模式（透過 GPUI/Win32 介面操作而非直接 REST API）。
