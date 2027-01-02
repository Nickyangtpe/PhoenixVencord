# ValidUser 逆向筆記 (Discord Phoenix 2.0.102170)

目標執行檔：`Discord-original.exe`（SHA-256 `603a3b6a4b431b7249705f63b1ecaad4e4c4655caa3a886cdf420afd86270a10`，ImageBase `0x140000000`）。

## 觀察 (Observed — IDA MCP + 程式碼)

1. **`@unknown-user` 渲染回退路徑**：
   - `sub_14A10F16F`（`0x14a10f16f`）與 `sub_14FE50332`（`0x14fe50332`）在查無使用者時回退到字串 `"unknown-user"` / `"UNKNOWN_USER_MENTION_PLACEHOLDER"`。
   - 查詢目標是 client state 的 user map：`store + 0x3a90`（`14992` / `a1 + 1874`），後端陣列為 `store + 0x3ab8`（`a1[1879]`，每筆 144 bytes）。

2. **user store upsert 核心路徑**：
   - `sub_14CD15310`（`0x14cd15310`）檢查 `sub_14CA98990(a1 + 1874, a2 + 5)`，呼叫 `sub_14CD7ED40(a1 + 426, ...)` 通知更新，並覆寫/更新 `a1[1879] + 144 * idx`。
   - `sub_14CD15230`（`0x14cd15230`）先呼叫 `sub_14CB9B910`，再查 `a1 + 1874` 並視需要呼叫 `sub_14CD15310`。
   - 其主要呼叫者：
     - `sub_14CD23F70`（被 `sub_14CD31060` 呼叫）：批次處理非 self（`user_id != *(a2 + 14488)`）使用者清單。
     - `sub_14CD25E70`：單一非 self 使用者 upsert（`a3=0`）。
     - `sub_14CBCC300`：權威使用者更新（`a3=1`）。
     - `sub_14CD16A90`：轉呼叫 `sub_14CD15230(..., a3=0)`。

3. **Gateway 分發器 `sub_14CD17140`**：
   - 依事件名稱長度分派：
     - `len=11`（`0x14cd172e1`）：`USER_UPDATE`，透過 `sub_14BD28D70` → `sub_14BDDA570` 解析 `id`，再經 `0x14cd1ab94` → `0x14cd18d70` → `sub_14BF0A470` 標記相關 UI view 需重繪。
     - `len=19`（`0x14cd17a9c`）：`GUILD_MEMBERS_CHUNK`，經 `sub_14BD28900` → `sub_14CB82BA0`。

4. **與上游 Vencord (`Vencord/src/plugins/validUser/index.tsx`) 的差異**：
   - 上游在 REST 取得使用者物件後，會呼叫 `FluxDispatcher.dispatch({ type: "USER_UPDATE", user })` 立即更新內部 store 並觸發 mention 重繪。
   - `PhoenixVencord` 原先在 `crates/pv-loader/src/lib.rs` 的 `dispatch_pending_rest` 中，只呼叫 `entity_cache::ingest_user(user_obj)` 與 `run_rest_response`，並未將解析完成的使用者物件透過 Gateway 注入 Discord Phoenix。

## 推論 (Inferred)

- 使用 `crates/pv-loader/src/hooks/gateway_hooks.rs` 既有的合成封包注入機制（替換下一個可安全替換的 `op == 11` / `TYPING_START` / `PRESENCE_UPDATE` 封包，不帶 `"s"` 序號），於 `validUser` 的 `GET /users/{uid}/profile` 成功時排入 `{"op":0,"t":"USER_UPDATE","d": user_obj}`（並排除 `current_user_id` 避免誤覆寫 `@me`），可對應上游 Vencord 的 `USER_UPDATE` 分發行為而不直接改寫 Phoenix 私有 heap 結構。

5. **聊天室使用者提及 ElementId / 互動掛鉤點（`sub_142CE3DA0`）**：
   - `sub_142C6FD31`（`RVA 0x02c6_fd31`）會在 `user-mention` 元素的 `interactivity + 0x160` 存放 vtable `0x154430448`（`sub_142CE3DA0` / `sub_142CFC390`）。
   - `sub_142CE3DA0`（`RVA 0x02ce_3da0`）簽章為 `(out: *mut String, uid_ptr: *const u64) -> *mut String`，格式化字串 `"user-mention:{user_id}"`。
   - 48-byte 唯一特徵碼（於 `.text` 出現 1 次）：`55 56 57 48 83 ec 60 48 8d 6c 24 60 48 c7 45 f8 fe ff ff ff 48 89 ce 4c 8d 45 e0 49 89 10 48 8d 05 2b 4c d8 08 49 89 40 08 48 8d 15 f7 2a 75 11`。
   - 實作 `crates/pv-loader/src/embedded/plugin_ui/valid_user_ui.rs` 掛鉤 `sub_142CE3DA0`，將 snowflake UID 透過 `dispatch_valid_user_priority` 排入優先佇列（5 個並發 worker + `enqueue_synthetic_gateway_json_front` 插隊合成 `USER_UPDATE`）。
   - `crates/pv-plugins/src/valid_user.rs` 新增 `autoFix` 設定（預設 `false`），關閉時不主動背景批次抓訊息內所有未知提及，但仍會注入快取使用者，且由原生掛鉤在觸發提及互動時優先更新。

6. **全部 `user-mention:` ElementId 閉包與 `@unknown-user` 回退路徑盤點**：
   - 已補掛所有 8 個 `user-mention:{uid}` monomorphized 閉包（`0x07e9_8d20`、`0x07cd_79d0`、`0x02ce_3da0`、`0x03c4_e1d0`、`0x0781_4ba0`、`0x07a4_ade0`、`0x1011_8540`、`0x120c_59a0`）及 `sub_14FE50332`（`RVA 0x0fe5_0332`，簽章 `(out, store, user_id_u64, a4, a5)`）。
   - 實測日誌顯示上述 9 個點位皆為 **0 hits**，因此進一步追查 `sub_14A10F16F`（`RVA 0x0a10_f16f`）的唯一兩個呼叫者：
     - `sub_142B8A270`（`RVA 0x02b8_a270`，`cnt48=1`，Win64 簽章 `(usize, usize, u64, usize, usize) -> usize`，第 3 參數 `r8` 為 `user_id`，第 5 參數在 `[rbp + 0x80]` = `entry_rsp + 0x28`）。
     - `sub_14A10F2EC`（`RVA 0x0a10_f2ec`，`cnt48=1`，Win64 簽章 `(usize, usize, u64, usize, usize) -> usize`，第 3 參數 `r8` 為 `user_id`，第 5 參數在 `[rbp + 0x90]` = `entry_rsp + 0x28`）。
   - 兩者皆透過 `sub_14cc56a50` 查詢 `store + 0x3aa0`，找不到時回退呼叫 `sub_14A10F16F(out, NULL, flag)`。已於 `valid_user_ui.rs` 新增 `mention_lookup_a_detour` / `mention_lookup_b_detour`。
   - 其餘尚待必要時追查的 `unknown-user` 回退候選：
     - `sub_14E5554BA`（`RVA 0x0e55_54ba`，呼叫者 `0x14e50fe55`）
     - `sub_14EF4C690`（呼叫者 `0x147b6ddf2`、`0x14e08ad7c`、`sub_14E0950F5` `RVA 0x0e09_50f5`）
     - `sub_14EF4C860`（呼叫者 `0x14eafa773`、`sub_14FF6F123` `RVA 0x0ff6_f123` ← `sub_151E28876`）
     - `sub_15235DED2`（`RVA 0x1235_ded2`，查 `sub_14cc569e0` / `sub_14cceaf20`，回退 `@unknown-user`）

7. **中央使用者查詢與 Rich-Text 提及掛鉤點（`sub_14CB9BA90`、`sub_14CCEACA0`、`sub_151E28876`）**：
   - `sub_151E28876`（`RVA 0x11e2_8876`，`cnt48=1`）：rich-text 提及解析器，先查 `sub_151E28217`，找不到時呼叫 `sub_14FF6F123(out, ctx, 0)` 回退為 `UNKNOWN_USER_MENTION_PLACEHOLDER`。第 7 參數為 `uid_u64`（`[rsp+0x30]` at entry）。
   - `sub_14CB9BA90`（`RVA 0x0cb9_ba90`，80-byte 唯一特徵碼）：中央 user store 查詢函式 `(out: *mut i64, store, uid_u64)`，查無使用者時寫入 `*out = -1`。
   - `sub_14CCEACA0`（`RVA 0x0cce_aca0`，`cnt48=1`）：Markdown / 訊息渲染使用的使用者實體查詢函式 `(store, a2, a3, uid_u64) -> *mut UserEntity`（被 `sub_14FF6BBB6` 與 `sub_14FE4CAAB` 等 17 處呼叫），查無使用者時回傳 `0`。
   - 已將上述 3 個點位加入 `valid_user_ui.rs`（`rich_mention` 無條件優先觸發；`store_lookup` / `store_entity` 於 `autoFix=true` 時觸發，於 `autoFix=false` 時先記錄 miss 供診斷）。

9. **目標頻道 `1542467828588879882`（`┃👋進出`）隔離實測與 API 限制確認（`pv-loader-1798890568-3192.log`）**：
   - `autoFix=false` 進入 `┃👋進出` 時，`sub_14CB9BA90`（`store_lookup`）捕獲 7 個未快取 UID：`1104238722003771494`、`1426427278702940170`、`1395209170390880266`、`1528575937980141588`、`1239052551870091394`、`972448265272455258`、`1492838367048761354`。
   - 滑鼠移到 `@未知使用者` `(519, 338)` 後立刻觸發全部 7 筆 `hover_unknown_mention -> priority fetch`：
     - `1239052551870091394`（`rrrrrrr123066`）：`GET /users/1239052551870091394/profile` 成功回傳 200 OK，已排入並於 `PRESENCE_UPDATE` 注入合成 `USER_UPDATE`。
     - 其餘 6 筆：`GET /users/{uid}/profile` 回傳 `404 (discord_code: 10013 Unknown User)`；fallback `GET /users/{uid}` 回傳 `403 (discord_code: 40333 internal network error)`（Discord 對 user token 的限制，與原版 Vencord 的 `GET /users/{id}` 相同會受限）。
   - **Token 擷取 401 修復**：`crates/pv-loader/src/net/http_send.rs` 改為只在已授權路由（`/users/@me`、`/guilds/`、`/channels/`、`/science`）擷取 token，並在 HTTP 401 時透過 `token::clear_auth_token()` 清除重抓（非測試建置）。

12. **已完全根治 `403 (40333)`：啟用 WinHTTP HTTP/2（`WINHTTP_OPTION_ENABLE_HTTP_PROTOCOL = 133`）**：
    - `pv-loader-1798894777-19644.log`（隔離環境目標頻道 `1542467828588879882` `┃👋進出`）：
      - 在 `WinHttpOpen` session 加上 `WINHTTP_OPTION_ENABLE_HTTP_PROTOCOL (133) = WINHTTP_PROTOCOL_FLAG_HTTP2 (1)` 後，原本全部被回 `403 (40333)` 的 `GET /users/{uid}` **30/30 筆全部成功 200 OK**，並成功排入合成 `USER_UPDATE` 注入 `PRESENCE_UPDATE`。
    - 已將 `crates/pv-plugins/src/valid_user.rs` 與 `crates/pv-loader/src/lib.rs` 統一改回直接呼叫原版 Vencord 同款的 `GET /users/{uid}`。

14. **效能優化（解決取得使用者太慢）**：
    - `crates/pv-loader/src/embedded/mcp/http.rs`：針對 `https://discord.com` 快取並重用單一 WinHTTP `session` / `connect` handle（HTTP/2 連線池多工），避免每次 `GET /users/{uid}` 都重複執行 DNS/TCP/TLS 握手。
    - `crates/pv-loader/src/lib.rs`：`MAX_PENDING_REST_WORKERS` 由 `5` 提升至 `12`，加快整頁多個未知提及同時懸停時的並發取得速度。
    - `crates/pv-loader/src/embedded/plugin_ui/valid_user_ui.rs`：移除 0 hits 的實驗性掛鉤（8 個 `user-mention:` ElementId 閉包、`unknown_user_fn`、`lookup_a/b`、`rich_mention`、`store_entity`），僅保留已驗證有效的 `sub_14CB9BA90`（`store_lookup`）；合併重複的 `BoundedUidQueue`。
    - `crates/pv-loader/src/embedded.rs`：集中 `sync_plugin_ui_config` / `sync_all_plugin_ui_configs`，取代散落在 `click_dispatch.rs`、`switch_dispatch.rs`、`win32_input.rs`、`gateway_hooks.rs`、`lib.rs` 的重複同步判斷。
    - `crates/pv-loader/src/lib.rs`：抽出 `maybe_queue_synthetic_user_update`，移除已不需要的 `/profile` 404 fallback 與重複 `USER_UPDATE` 排隊邏輯。
    - `crates/pv-loader/src/embedded/mcp/sha256.rs` & `http.rs`：抽出共用 `base64_std`，`default_super_properties` 改用 `OnceLock<String>` 快取。

## 實測驗證 / 待確認 (Status)

- 舊版單執行緒背景測試（`pv-loader-1798875807-27988.log`）已確認 76/76 筆不重複的合成 `USER_UPDATE` 封包成功排隊並於 `PRESENCE_UPDATE` 注入。
- `pv-loader-1798887147-7468.log`：已確認 `autoFix=false` 時渲染僅記錄 `store_lookup_miss`，滑鼠懸停 `@未知使用者` 時立即觸發優先查詢（`hover_unknown_mention`）。
