# HANDOFF.md — PhoenixVencord 交接報告

> 本檔只保留**目前狀態、仍需要的資源、已排除方向與下一步**。歷史紀錄已歸檔至 `local/notes/handoff-archive-2026-12-23.md`（更早紀錄在 `local/notes/handoff-archive-2026-12-21.md`，皆由 git 忽略）。

最後更新：2026-12-23（全專案結構化日誌已實作、通過 180 個單元測試並完成隔離複本 live 驗證；release 已建置並同步 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`：`pv_loader.dll` `4,486,144` bytes、`pv-inject.exe` `723,968` bytes；`%LOCALAPPDATA%\PhoenixVencord\` 因舊檔被既有程序鎖住未覆蓋）

## 目前使用者提示詞（完整原文）

1. （2026-12-23）：
   > 你現在去看原版vencord代碼 確保所有跟Messagelogger相關的任何代碼 確保完整還原邏輯和任何東西
   > 並先給我一的報告再開始
2. （2026-12-23）：
   > 請完整完成
3. （2026-12-23）：
   > 完成IDA驗證然後
   > 然後如果我直接右鍵訊息它不會顯示messageloggger選項 要第二次 或是已經對任意訊息又見開啟右鍵菜單再右鍵目標訊息才會
   > 並且View Edit History我要是嵌入式UI(原版樣式 @螢幕擷取畫面 2026-12-22 195636.png ) 然後被編輯後的訊息要能選白(文字) 我後來發現他確實有顯示嵌入式UI但是顯示位置錯誤 應該是在整個UI上面而不是設定頁面
   > 然後一樣還是要手動重新開啟才會有用
   > 然後非本地動作過濾針對的是被編輯訊息不是編輯過的訊息 要分開當作不同訊息 而且就算是過濾了也沒過濾乾淨 表情符號那些沒有過濾乾淨
4. （2026-12-23）：
   > 編輯Agents.md避免上下文過長因此把所有研究進度 過程 結果等 寫入handoff並且也要同時寫入使用者的完整提示詞
5. （2026-12-23）：
   > 1. 一樣還是在下面 @pasted-image-1.png
   > 2.  View Edit History確實顯示全畫面但是它有打開設定介面才出現
   > 3. 被刪除文字要是細體
   > 4. 被編輯文字一樣沒辦法選白 我要你完整看我所有之前到現在的請求 完成之前不要給我
6. （2026-12-23）：
   > 盡量都自行透過逆向驗證
7. （2026-12-23）：
   > 寫入技術文檔
8. （2026-12-23）：
   > 你為什麼就是沒辦法改好 @pasted-image-1.png  完整逆向改好
   > 被刪除的文字要稍微灰一點 紅色+一點灰色 變深

11. （2026-12-23，Build #96 實測回報）：
   > View Edit History雖然有顯示但位置和圖層根本不對 @pasted-image-1.png  跑到視窗邊框
   > 然後編輯訊息log直接不見
12. （2026-12-23）：
   > 我希望你能把整個專案的log做詳細點會更好debug 而不是只有零碎log 越詳細越好然後現在寫入todo和技術文檔 現在針對不只是messagelogger而是整個專案任何功能都要有詳細log 並且可以在設定頁面中開關 預設可以不用全開
13. （2026-12-23，Build #99 實測回報）：
    > MCP的圖標和Logging要不一樣
    > 然後修正編輯文字記錄在使用者上面 如果是在第一則訊息 @pasted-image-1.png
14. （2026-12-23）：
    > 先同步git再繼續
15. （2026-12-23）：
    > 回報狀況 寫入文檔 並繼續任務
16. （2026-12-23）：
    > 給我回報狀況 寫入文檔 並繼續任務 現在立馬
17. （2026-12-23）：
    > 立馬把現在所有研究內容寫成技術文檔
18. （2026-12-24）：
    > 目前狀態:@pasted-image-1.png 
    > 期望(原版): @pasted-image-2.png
    > 解決MessageLogger UI位置不對 只修復位置問題
19. （2026-12-24）：
    > 要記得自行同步git

## 目前進行中

### Phase 3 — MCP/Logging 圖示區分與第一則訊息 inline edit 位置修正（Build #100，已完成實作、技術文件、180 個單元測試與二進位同步）

- **使用者回報**：
  1. MCP 的圖標和 Logging 要不一樣。
  2. 修正編輯文字記錄在使用者上面（如果是在第一則訊息）。
- **技術文件落盤**：
  - 新增 [`docs/technical/cozy-inline-edits-and-sidebar-icons-2.0.101989.md`](docs/technical/cozy-inline-edits-and-sidebar-icons-2.0.101989.md)（第 11 份技術報告），並更新 [`docs/technical/README.md`](docs/technical/README.md) 索引。
- **逆向發現與架構實作**：
  1. **Settings 側欄圖示映射表（觀察）**：
     - 反組譯 `0x1401747ef..0x140174801`，讀取 `.rdata` `0x15412bbe0`（RVA `0x1412bbe0`），解析出 32 client pages 完整圖示映射表。
     - Client Page 19（`ConnectedApps`）：圖示 382（`Link`）。
     - Client Page 14（`System`）：圖示 375（`Keyboard`）。
     - Client Page 8（`Notifications`）：圖示 47（`Bell`）。
     - Client Page 16（`Phoenix`）：圖示 300（`Fire`）。
     - Client Page 17（`CARRIER` / `Developer`）：圖示 7（`AngleBrackets`）。
     - **實作修正**（`crates/pv-loader/src/embedded/selection.rs`）：
       - `VencordPage::Mcp` 改為 `&[19, 16, CARRIER]`（匹配 Client Page 19 圖示 382 `Link`）。
       - `VencordPage::Logging` 改為 `&[14, 8, 22, 16, CARRIER]`（匹配 Client Page 14 圖示 375 `Keyboard` 或 8 圖示 47 `Bell`）。兩者圖示徹底分離且具功能語意。
  2. **Cozy 第一則訊息 Inline Edit 位置根因（觀察與反編譯推論）**：
     - 全二進位僅有 2 處呼叫 `cozy_append_body`（`0x147ebe770`），皆位於 `body_colors_build`（`0x147f7c7cd`）：
       - 分支 1（有 Header，第一則訊息）：呼叫點 `0x147f7f7d3`，返回位址 `0x147f7f7d8`（RVA `0x07f7_f7d8`）。傳入之 `col_div` 先經 `sub_14A0055AD(v431[0], v292)` 推入 Header，進入時已有 Header 子節點。
       - 分支 2（無 Header，延續訊息）：呼叫點 `0x147f7f8ad`，返回位址 `0x147f7f8b2`（RVA `0x07f7_f8b2`）。
     - **Build #99 失敗根因**：原先以 `args_ptr + 0x68 != 0` 判定 Header，但反編譯證實 `args_ptr + 0x68` 是可選的引用回覆／附加節點，正常第一則發言時為 `0`，導致 `has_header` 恆為 `false`，進而以 `insert_idx = 0` 旋轉整個陣列，將 inline edits 旋轉至 Header 之前（使用者名稱上方）。
     - **實作修正**（`crates/pv-loader/src/build.rs` 與 `crates/pv-loader/src/embedded/message_logger_ui.rs`）：
       - `BuildProfile` 新增 `rva_cozy_append_body_hdr_ret: 0x07f7_f7d8`。
       - `cozy_append_body_detour` 透過 Windows `RtlCaptureStackBackTrace(1, 1, ...)` 擷取呼叫端返回位址 `caller_rva`，並輔以 `col_div_initial_children_len > 0` 作為雙重防護。
       - 第一則訊息（`has_header = true`）：`insert_idx = 1`，旋轉 `[1..len]`，使 edits 位於 Header 下方、內文上方。
       - 延續訊息（`has_header = false`）：`insert_idx = 0`，旋轉 `[0..len]`，使 edits 位於內文上方。
- **測試與建置結果**：
  - `cargo test -p pv-core -p pv-loader -p pv-plugins -p pv-inject --offline -- --test-threads=1` 通過全部 180 個單元測試（0 failure）。
  - `cargo build --release -p pv-loader -p pv-inject` 編譯成功。
  - 同步二進位至 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`：
    - `pv_loader.dll`：`4,486,144` bytes
    - `pv-inject.exe`：`723,968` bytes
  - 啟動隔離複本測試驗證：全部 20 個 hook 安裝成功，包含 `body_colors_build=0x7f7c7cd`、`cozy_append_body=0x7ebe770`、`sidebar_list_call`。無任何 crash。
- **下一步**：進行 git 變更檢視，確認是否可依規則提交或進行實機顯示檢查。

### Phase 3 — 全專案結構化日誌（Build #99 以上，已完成單元測試、release 與隔離複本 live 驗證；僅剩設定頁實際滑鼠點擊確認）

- **最新狀態（2026-12-23）**：
  - `crates/pv-core/src/logging.rs`：`LogLevel`（Off/Error/Warn/Info/Debug/Trace）、18 個 `LogCategory`、`LoggingConfig`（`enabled`、`level`、`categories`、`plugins`、`log_payloads`）、原子過濾器、`pv_log!`／`pv_plugin_log!`、UTC 單行格式（`ts LEVEL [category] source seq=N message`）、`install_file_sink`、`default_log_file`／`default_config_file`、`apply_from_config_file`；`Config.logging` 已加入 `[logging]` TOML 區段。
  - `pv-loader`：DllMain/worker/config/hook/REST/Gateway/theme/memory/access-gate/pending-delete 日誌；embedded settings/sidebar/section/selection/gpui/pages/MCP/context-menu/modal/overlay-host/MessageLogger UI 日誌；MCP http/exec/approval/ui_backend 已 instrument（payload 預覽受 `payloads_enabled()` 控管，token/Authorization/Cookie 遮罩）。
  - `pv-plugins`：`message_logger.rs`（MESSAGE_CREATE/UPDATE/DELETE/DELETE_BULK、record_message、clear_all_logs、build_history_modal、context menu 動作、plugin action）、`view_raw.rs` 使用 `pv_plugin_log!`。
  - `pv-inject`：`main.rs` 啟動/注入/crash watcher 與 `crash_dialog.rs`（顯示、Restart/Copy/OK、關閉）日誌，新增對 `pv-core` 的依賴。
  - 設定頁第 9 分頁 `Logging`（`VencordPage::Logging = 9`）：總開關、遮罩 payload 預覽開關、全域等級前後切換、開啟資料夾/顯示路徑/重設、18 分類循環按鈕（`KEY_LOG_CATEGORY_BASE + idx`，6400 起）、每外掛覆寫循環按鈕（`KEY_LOG_PLUGIN_BASE + idx`，6500 起，最多 64 個）；變更由 `update_logging_config` 即時 `apply_logging_runtime` 並寫回 `config.toml`。
  - 文件：新增 [`docs/technical/logging-architecture.md`](docs/technical/logging-architecture.md)，更新 [`docs/technical/README.md`](docs/technical/README.md) 索引（第 10 份報告）與 `TODO.md`。
  - 測試：`cargo test -p pv-core -p pv-loader -p pv-plugins -p pv-inject --offline -- --test-threads=1` → `pv-core 18 passed`、`pv-loader 94 passed`、`pv-plugins 66 passed`、`pv-inject 2 passed`（合計 180 passed, 0 failed）。另修復 `synthesized_menu_action_item_layout_valid` 對本機 `config.toml` 的依賴（測試內暫時啟用 messageLogger 後還原）。
  - Release build／同步（2026-12-23）：`pv_loader.dll` `4,486,144` bytes、`pv-inject.exe` `723,968` bytes，已同步 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`；`%LOCALAPPDATA%\PhoenixVencord\` 因既有 process（PID 30436 等）鎖住舊檔，複製失敗未覆蓋（不觸碰使用者執行中的程序）。
  - **隔離複本 live 驗證結果（2026-12-23，`local/iso-bundle/pv-loader-logging*.log`）**：
    1. 預設設定（無 `[logging]`）：190 行、46 行結構化；`pv-inject` 與 `pv-loader` 共用格式；MCP `pv_debug_status` 17/17 hooks ok；程序存活。
    2. 覆寫設定（debug、gateway=trace、memory=off、log_payloads=true、messageLogger=debug）：369 行；有 `TRACE [gateway]`、`DEBUG [rest]`、`DEBUG [message_logger]`；`[memory]` 結構化行 0；掃描 `bearer `／`authorization:`／`cookie:` 命中 0。
    3. 總開關關閉（enabled=false）：修正後結構化行 0，僅剩 legacy 非結構化行（141 行）。
    4. 發現並修正的 live 缺陷：
       - `apply_config` 原以 `0` 同時當「繼承」與 `Off`，導致分類 `off` 失效；已改 `CATEGORY_INHERIT = 0xFF` sentinel 並補測試，重建後 memory=off 生效。
       - `[logging]` 原本到 `host_state()` 才套用，DllMain 早期仍輸出 31 行結構化日誌；已在 `DllMain` 開頭（sink 安裝後）呼叫 `pvlog::apply_from_config_file(&config_file_path())`，重建後 enabled=false 結構化行降為 0。
  - 尚未自動化驗證：隔離複本用 MCP `api_request` 模式沒有 UI 點擊工具，尚未用滑鼠實際點擊 Logging 分頁；已驗證設定檔載入/即時套用與 `update_logging_config` 路徑，待一次實機 UI 點擊確認。
  - 待辦：Build #99 MessageLogger live 確認（刪除訊息紅字/灰字/細體、inline edit 位置與可選取文字、全視窗 `View Edit History`、右鍵 `Clear Message Log` 等）。

### Phase 3 — MessageLogger Build #99 修正與 live 驗證（待 live 檢查）

- **Build #99（接續 Build #98）**：
  - `crates/pv-loader/src/build.rs`／`embedded/message_logger_ui.rs`：新增 `build_arc_inline_edits_column`，以 `arc_div_new` (`0x0af97d60`) → `arc_div_style_mut` (`0x0a163d12`) → `arc_div_push_text` (`0x0a0054d0`, `rcx=Arc<DivInner>`, `rdx=*const SharedString`) → `arc_div_push_div` (`0x0a0055ad`, Tag `0` child) 建立 inline edit 欄位。
  - 隔離複本以 MCP `api_request` 成功 `edit_message`（channel `1266389313575452723`、message `1585269450893168691`），`pv_debug_status` 顯示 17/17 hooks ok、`pv_debug_ui_tree` 可用。
  - 待 live 確認：刪除訊息紅字／灰字與細體、編輯訊息 inline edit 位置（使用者名稱/頭像下方、內文上方）、可選取文字、`(已編輯)` 尺寸、全視窗 `View Edit History` 不需開 Settings、右鍵非本地動作過濾（僅刪除訊息）與頻道/DM/語音 `Clear Message Log` 僅在有紀錄時出現。

### Phase 3 — MessageLogger Build #92 修正、Discord 風格閃退視窗與英文程式碼規範（歷史，已建置）

- **Build #92 與 IDA `decompiled_hover_btns.c` / `decompiled_cozy_and_ctx.txt` 精確驗證（進行中，2026-12-23）**：
  - `idat.exe` 查詢 `message_inner_layout` (`0x147E62255`)、`hover_bar_container_2` (`0x147DD6D1F`)、`open_context_menu` (`0x14633BF23`)、`message_row_render` (`0x14DF31426`) XREFs 到 `local/notes/decompiled_cozy_and_ctx.txt` 與 `decompiled_cozy_xrefs.txt`：
    - `message_inner_layout` 僅 1 個直接呼叫點（`0x147dd0af2`，位於 `message_content` `0x147dce4ed` 內，Compact 模式）。
    - `hover_bar_container_2`、`open_context_menu`、`message_row_render` 皆為 `0` 直接 xref（透過 vtable/closure 間接派發）。
    - `.rdata` 找到 `"message-content"` (`0x15495f3ae`)、`"message-header"` (`0x15490c47e`)、`"message-edited"` (`0x157156ea0`)、`"MESSAGE_EDITED"` (`0x1571551ca`)。
  - **已確認 live log (`%LOCALAPPDATA%\PhoenixVencord\pv-loader.log` session 15185, PID `30456`) 兩項關鍵事實**：
    1. `kind=Message hovered=0` 在該 session 為 **`0` 次**（`hover_bar_container` 有正確寫入 `LAST_HOVERED_MSG_ID`），但 `context_menu.rs` 原本將 `is_deleted || has_edits` 一起過濾非本地按鈕；現已修正為**僅過濾 `is_deleted`**（對齊上游 `index.tsx:187`），編輯過的訊息保留正常右鍵動作。
    2. **本機安裝版 `%LOCALAPPDATA%\PhoenixVencord\pv_loader.dll`（`4,302,336` bytes）已同步 Build #92 產物**；接下來將本次 `HOVER_BAR_HIDE_FLAGS`（補 `49 -> 0` 隱藏快速表情列、修正 `137 -> 2` 隱藏 Publish）、`context_menu.rs` 分離刪除/編輯過濾與補齊 emoji/reaction 關鍵字重新編譯並同步。
  - 以 `idat.exe` + `local/ida/discord-2.0.101989.i64` 反編譯全部 10 個 `hover_bar_container_2` 按鈕 helper 到 `local/notes/decompiled_hover_btns.c`：
    - `a1 + 49`：Hover bar 快速表情列（`0` 隱藏，原本漏清！）
    - `a1 + 100` (`0x147E659AA`)：Add Reaction (`== 1` 顯示)
    - `a1 + 101` (`0x147E65ADD`)：Edit (`== 1` 顯示)
    - `a1 + 102` (`0x147E65C02`)：Reply (`== 1` 顯示)
    - `a1 + 105` (`0x147E65D42`)：Forward (`== 1` 顯示)
    - `a1 + 50`  (`0x147E65E82`)：Create Thread (`== 1` 顯示)
    - `a1 + 51`  (`0x147E65FA8`)：View Thread (`== 1` 顯示)
    - `a1 + 129` (`0x147E660CE`)：Mark/Unmark as Official (`== 1` 顯示)
    - `a1 + 137` (`0x147E7532C`)：Publish/Published（**`!= 2` 顯示！** 原本誤設為 `0`，必須設為 `2` 才會隱藏！）
    - `a1 + 52`  (`0x147E662A0`)：Delete (icon 648 Trash, `== 1` 顯示)
    - `a1 + 53`  (`0x147E663C5`)：More (icon 423, `== 1` 顯示)
  - 檢查最新 live log（session 15185, PID `30456`）：
    - `synced startup config (messageLogger enabled=true)` 已在啟動時成功印出。
    - `[ml-ui] filtered 5 hover bar flag(s) for deleted msg_id=...` 與 `row_colors dump` 有實際觸發。
    - `[ctx] filtered 6 non-local item(s) for msg_id=... (before=19 after=13)` 有實際觸發。
    - `sample_labels` 顯示右鍵選單內的快速表情列是獨立子選單（`[":CeyB", ":emoj", ..., "檢視較多資訊"]`），提醒是 `["30 分", "明天上", "自訂..."]`。
    - `View Edit History` 內嵌 UI 確實會畫，但 `modal::build_modal_layer` 目前只掛在 `pages/mod.rs:1995`（設定頁面內），而非全視窗最上層。
- **Build #92 已同步（最新 build：`pv_loader.dll` `4,298,752` bytes、`pv-inject.exe` `364,032` bytes，2026-12-23 20:0x）**：
  - `context_menu.rs`：
    - 非本地按鈕過濾改為**僅針對 `is_deleted`**（分離刪除與編輯訊息，編輯訊息保留正常右鍵動作）；補齊 `view reactions`、`reaction`、`emoji`、`檢視反應`、`反應`、`表情`。
    - 新增刪除訊息過濾後的 `[ctx] deleted menu pre={before} kept=...` 診斷 log，輸出每個保留項目的 `tag` 與 `label`，用來確認 19 筆項目中未帶 `+0xb0` label 的 7 筆（分隔線/快速表情列/子選單）結構。
    - 新增單元測試 `non_local_message_button_filter_strips_reactions_and_keeps_local`。
  - `message_logger_ui.rs`：`HOVER_BAR_HIDE_FLAGS` 補上 `49 -> 0`（隱藏快速表情列）並修正 `137 -> 2`（隱藏 Publish/Published，依 `decompiled_hover_btns.c`）。
  - 測試通過：`pv-loader` `94 passed; 0 failed`、`pv-plugins` `66 passed; 0 failed`；Release build 完成（僅既有 `switch_row_len` warning），已同步 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`。
- **Build #94 已同步（最新 build：`window_chrome_render` 全視窗 overlay host、細體刪除文字、inline edit 置頂、tag-1/separator/轉發過濾）**：
  - **關鍵 live log 證據**：
    - `message_content #`: `0`、`inner_layout #`: `0`（兩者在 Cozy 模式下皆未觸發），但 `body_colors #`: `35`、`row_render #`: `35`、`hover_bar_container #`: `70`、`rendered inline edit history`: `70`。
    - `layer_host_render` (`0x08ad_54a7`) 只在開啟 Settings 頁面時才被呼叫，導致 `View Edit History` 必須開設定介面才會出現。
    - `[ctx] deleted menu pre=19 kept=["#0:t1:", "#1:t4:", "#2:t2:轉發", "#3:t4:", "#4:t2:複製文字", "#5:t1:", "#6:t1:", "#7:t2:複製訊息連結", "#8:t2:分享連結", "#9:t2:語音訊息", "#10:t4:", "#11:t4:", "#12:t2:複製訊息 ID"]`。
  - **Build #94 實際修改**：
    1. `build.rs` / `embedded/overlay_host.rs`：改 hook `window_chrome_render` / `Workspace::render`（RVA `0x08da_49ed`，64B 簽章 `.text` 唯一命中 `['0x8da49ed']`，尾端確認寫入 `0x20` bytes `AnyElement` 到 `rdi`/`sret`），無需開 Settings 即可在聊天室直接顯示全視窗嵌入式 modal。
    2. `embedded/style.rs`：新增 `WEIGHT_LIGHT = 300.0`。
    3. `embedded/message_logger_ui.rs`：
       - 將 inline edit history 改放 `orig_elem` **上方**（不再放在訊息下方），並把 `KEY_ML_EDIT_HISTORY_BASE` 點擊區域獨立掛在 `(已編輯)` 標籤 div 上。
       - 刪除訊息（text/gray 模式）在 `wrap_row_element` 與 `build_inline_edits_column` 套用 `font_weight = Some(style::WEIGHT_LIGHT)`（細體），且 `needs_wrap` 涵蓋所有 `mark.deleted`。
    4. `embedded/context_menu.rs`：
       - 補齊 `"\u{8f49}\u{767c}"`（「轉發」，zh-TW 實際字串與先前「轉寄」不同）到 `classify_menu` 與 `is_non_local_message_button`。
       - `remove_non_local_message_buttons` 一併剔除 **tag 1**（快速表情/子選單 widget，無 `+0xb0` label）並收斂首尾與連續的 **tag 4** separator。
  - **驗證結果**：`cargo test -p pv-loader --offline -- --test-threads=1`（`94 passed; 0 failed`），`cargo build --release --offline -p pv-loader -p pv-inject` 成功（僅既有 `switch_row_len` dead_code warning），已同步 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`（`pv_loader.dll` `4,309,504` bytes、`pv-inject.exe` `364,032` bytes）。
  - **目前逆向驗證結果（2026-12-23，Build #94 之後）**：
  - `window_chrome_render` (`0x08da_49ed..0x08da_55a1`) 已完整驗證：
    - 唯一呼叫點：`0x068d4fbd`（位於 `0x068d4f30..0x068d5031`）。
    - 唯一 `ret`：`0x148da5502`（`mov rax, rdi; ... ret`）。
    - 呼叫端緊接 `0x143865ae0`（32-byte `movups` copy），完全確認 `sret` 為 `0x20` bytes `AnyElement`。
  - `body_colors_build` (`0x07f7_c7cd..0x07f8_0921`) 已確認是 Cozy row builder 主體：
    - 唯一直接呼叫點：`0x07ddb8b2`（wrapper `0x07ddb84a`，再由 `0x07f88a96` 呼叫；上層兩個呼叫點 `0x0645dc6a` 與 `0x064bf2af`）。
    - 內部直接呼叫 `hover_bar_wrapper` (`0x07ddb7d8` → `0x07dd6d1f` `hover_bar_container`) 於 `0x147f8064b`，以及 `author-avatar` (`0x147e6de7c`) 於 `0x147f7f62d`。
  - `MESSAGE_EDITED` 字串（`0x1571551ca`）唯一 RIP xref 在 `0x07f3633e`（函式 `0x07f35c6d..0x07f36679`）：
    - 由 `0x07f30510` 與 `0x07f30b96`（`useMessageConversation`）呼叫；`0x07f350ce` 則在 `[r9 + 0x518] != -1` 時轉交 `0x07f30510`。
    - `0x07f30b96..0x07f33575` 內未發現 `300.0/400.0/500.0/600.0/700.0` 寫死的 `font_weight` 浮點常數。
  - `open_context_menu` (`0x0633_bf23`) 在 `.text` 共有 3 個直接呼叫點：`0x0600bbd6`、`0x06405329`、`0x0643aaea`（後兩者為閉包 trampoline，經 indirect call 解出 `MenuVec` 後呼叫 `0x14633bf23`）。
  - 2026-12-23 第二輪逆向補充：
    - `0x064bf280..0x064bf2ba`（`0x07f88a96` 的第 2 個呼叫點）是一段 thunk，只負責轉傳參數呼叫 `0x147f88a96`。
    - `body_colors_build` (`0x07f7_c7cd..0x07f8_0921`) 內**完全沒有**寫死的 `300.0/400.0/500.0/600.0/700.0` `font_weight` 常數，且在 `.rdata` 中無直接 qword 指標引用（僅由 `0x07ddb8b2` 直接呼叫）。
    - `0x07f30510` / `0x07f350ce` / `0x07f35c6d` 的進一步上層：`0x064593f5` 由 `0x05f9112c`（`0x05f91090..0x05f91196`）呼叫，`0x0656ec40` 無直接 `call rel32`（間接呼叫）。
    - 因此，刪除訊息「細體」仍需透過 `overlay`/樣式實測確認 `StyleRefinement::FONT_WEIGHT` (`0x30`) 是否會繼承到 Discord 原生文字節點。
  - 已完整寫入技術報告：[`docs/technical/message-logger-native-ui-2.0.101989.md`](docs/technical/message-logger-native-ui-2.0.101989.md)（「Build #92–#94 逆向驗證與修復」）並更新 [`docs/technical/README.md`](docs/technical/README.md) 索引。
- **Build #95（2026-12-23，提示詞 #8）**：
  - 依使用者要求「被刪除的文字要稍微灰一點 紅色+一點灰色 變深」，將 `crates/pv-loader/src/embedded/message_logger_ui.rs` 的刪除文字調色盤從 `#f04747` / `#be3535` 調整為更深且帶灰調的 **`#b55656`（`DELETED_TEXT_RGB`）** 與 **`#944343`（`DELETED_ACCENT_RGB`）**，同步更新對應單元測試。
  - 靜態逆向補齊 Cozy `body_colors_build` 內部 vtable `0x15496c6f0`：
    - 確認 `slot +0x18` (`0x14656fee0`, `.rdata` 唯一 xref `0x15496c708`, 48B 簽章 `.text` 唯一命中 `['0x656fee0']`, 單一 `ret` 於 `0x146570c5f`, `mov rax, rsi`) 是 Cozy 版面組裝函式（接收 `r8` / `r9` / stack `arg5..arg8`）。
    - **關鍵確認**：先前誤以為使用者截圖中的 `inline_edits` 位置未更新是因為 `build_inline_edits_column` 的結構；實查 `%LOCALAPPDATA%\PhoenixVencord\pv-loader.log` PID `30904`（最新 Build #94）**證實 `window_chrome_render` (`0x08da49ed`) 已實際安裝並觸發 3 次**，但該 session 尚未有 `deleted menu` 或 `wrapped deleted row` 觸發紀錄（最後一筆 `deleted menu` 在舊 PID `28456` / `0x8ad54a7`）。
    - **Build #96 已實作並同步（2026-12-23，待使用者重開測試）**：
    - **`cozy_append_body` (`0x07ebe770`) Hook 實作**（`build.rs`、`message_logger_ui.rs`）：
      - 於 `PROFILE_101989` 新增 `rva_cozy_append_body = 0x07eb_e770`、`cozy_append_body_prologue`（19B）與 32B 唯一簽章 `55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec e8 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 60 fe`，`cozy_append_body_msg_id_offset = 0x1f8`。
      - `cozy_append_body_detour(args_ptr, col_div_ptr)` 於呼叫 `orig(args_ptr, col_div_ptr)` **之前**讀取 `[args_ptr + 0x00]` (`msg_ptr`) 與 `msg_id`，若有編輯歷史則呼叫 `div_mut(col_div_ptr)` + `vec_push_any` 插入 `inline_edits`（放在 Cozy header `0x147e4081f` 之後、訊息主體 `0x147e68cfc` 之前）；並透過 `inline_handled_by_cozy_append()` 避免 `message_row_render_detour` 重複包裝。
    - **消除 `try_lock()` 靜默降級**（`context_menu.rs:458`、`lib.rs:1438` & `1650`、`message_logger_ui.rs::is_enabled`）：
      - `context_menu.rs:458` 改用 `host_state().lock()`（異常時亦 fallback `message_logger_ui::is_enabled()`），避免鎖競爭時回退成 `meta.required = false`。
      - `lib.rs:1438`（`should_suppress_pending_delete`）與 `lib.rs:1650`（Gateway dispatch bridge）改用 `host_state().lock()`，避免啟動／高併發時靜默略過 `PendingDelete` 抑制或訊息紀錄同步。
    - **Build #97 修復與產物（2026-12-23）**：
      - **Modal 全視窗圖層與排版修復**（`crates/pv-loader/src/build.rs`、`crates/pv-loader/src/embedded/overlay_host.rs`、`crates/pv-loader/src/embedded/modal.rs`）：
        - `rva_layer_host_render` 從內層 `Workspace::render` (`0x08da_49ed`) 改掛至頂層 `mana_root::root::Root` render closure (`0x0894_7000`，19-byte prologue + 48-byte 唯一 sig)，取得 `sret` 回傳值，將 `[orig_elem, modal_overlay]` 包在 `grow=1.0, shrink=1.0, width/height=100%` 的 `stack_st` 內。
        - `modal.rs` 移除 `backdrop_st` 與 `overlay_st` 上與 `inset = 0` 衝突的 `width/height: Fraction(1.0)`，保留 `POSITION = ABSOLUTE` + `inset = [0,0,0,0]` 填滿外層容器並置中 `card`。
      - **Cozy 編輯訊息 log 消失修復**（`crates/pv-loader/src/embedded/message_logger_ui.rs`）：
        - 靜態反組譯 `0x14e6f0152` 確認 `cozy_append_body` 回傳 `*mut DivWrapper`（且開頭可能 via `div_mut` COW/reallocate），原 Build #96 在 `orig` 前對舊 `col_div_ptr` 寫入可能因 COW 分離或未重繪而無效。
        - Build #97 改為：於 `set_edit_history` 與 `mark_deleted` 補呼叫 `notify_redraw()`；於 `cozy_append_body_detour` 先執行 `let mut ret = orig(args_ptr, col_div_ptr);`，再對 `ret` 呼叫 `div_mut` + `vec_push_any`，並依 `has_header = (*(args_ptr + 0x68) != 0)` 將新插入的 `inline_edits` 旋轉（`rotate_right(1)`）至 Cozy header 之後、訊息主體之前（`insert_idx = 1` 或 `0`）。
      - **Build #97 測試與同步**：
        - `cargo test -p pv-loader -p pv-plugins -p pv-inject --offline -- --test-threads=1`：`pv-inject` `2 passed`、`pv-loader` `94 passed`、`pv-plugins` `66 passed`（合計 162 passed, 0 failed）。
        - `cargo build --release --offline -p pv-loader -p pv-inject` 成功，已同步至 `local/PhoenixVencord-Beta/`、`local/iso-bundle/` 與 `%LOCALAPPDATA%\PhoenixVencord\`（`pv_loader.dll` `4,316,672` bytes、`pv-inject.exe` `364,032` bytes）。
  - **Build #96 實測與靜態逆向追蹤結果（2026-12-23，PID `22024`）**：
    - **已驗證正常**：
      - `synced startup config (messageLogger enabled=true)`、`config.toml` `inlineEdits = true` / `deleteStyle = "text"` / `collapseDeleted = false`。
      - 刪除訊息：`del_rows=168 del_colors=168`，`row_colors dump` 正常觸發，`filtered 5..10 hover bar flag(s)` 正常觸發，`deleted menu pre=19 -> kept=6`（成功剔除 `轉發`、`tag == 1` 與重複分隔線）。
      - `overlay_host`（`Workspace::render` `0x08da_49ed`）：點擊 `ml-view-history` 後跳過 Win32 fallback，並實際觸發 `[overlay] mounted global modal layer (#1..#5)`。
    - **編輯訊息 log 消失原因（`edited_rows=0`）**：
      - Log 顯示 `cozy_append_body` (`0x07ebe770`) 在啟動初期 `18672..18688` 命中 `#1..#8`（有讀到正確 `msg_id`），`set_edit_history` 在較晚的 `18967..20008` 才收到 5 筆編輯紀錄；之後 `rows` / `body` 雖成長到 `5934`，但 `edited_rows` 始終為 `0`，且 `inline_handled_by_cozy_append()` 停用了 `message_row_render_detour` fallback，導致完全不顯示。
      - 靜態確認 `cozy_append_body` (`0x147ebe770`) 在 `.text` 僅 2 個呼叫點，皆在 `body_colors_build` 內：`0x147f7f7d3`（帶 header `0x147e4081f`）與 `0x147f7f8ad`（無 header）。函式開頭呼叫 `0x14e6f0152`（對 `rdx`/`col_div_ptr` 呼叫 `div_mut` `0x14b01ece0` -> `0x14afbaa30`）。
      - 下一步：於 `set_edit_history` 補 `notify_redraw()` 並在 `cozy_append_body_detour` 補診斷 log，確認 `lookup_mark` / `div_mut` / `is_writable(div_inner + 0xb0, 0x28)` 為何未寫入。
    - **Modal 跑到視窗邊框原因（圖層與排版定位）**：
      - `ChromeView::render` (`0x1468d4f30..0x1468d5031`, `.rdata` `0x15508ba60`) 於 `0x1468d4fbd` 呼叫 `Workspace::render` (`0x148da49ed`)；再往上是 `mana_root::root::Root`（`.rdata` `0x154348db0`），其 `Root::render` 為 `0x148ac93de..0x148ac9424`（由 `0x148947000` 呼叫）。
      - 目前 `overlay_host.rs` hook 在 `Workspace::render` 內層並以 `Style::column()` 包裹 `[orig_elem, modal_overlay]`，且 `modal.rs` 同時對 `overlay_st` 與 `backdrop_st` 設 `inset = 0`（`POSITION = ABSOLUTE`）。待改掛更外層 `Root::render`（或 `ChromeView::render`）並修正絕對定位／視窗填滿排版。
    - **可選取白字（`SelectableText`）& 細體（`WEIGHT_LIGHT`）**：
      - `.rdata` 找到 `SelectableText` RTTI（`0x157546534`）與 vtable（`0x157e5e228` / `0x157e5e250` -> `0x14b25da40` -> `0x14b457490`）、`InteractiveText`（`0x157547f4d`）；訊息主體建構函式為 `0x147e68cfc..0x147e692db`。
      - `idat.exe` 仍回報 `Failed to initialize IDA as library (error code 4)`；持續以 Python `mmap` + `capstone` 有界反組譯。
  - Release build 完成並同步 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`：`pv_loader.dll` `4,309,504` bytes、`pv-inject.exe` `364,032` bytes。
- **Build #92 已完成並同步**：
  1. **刪除訊息紅字 / 灰字**：`crates/pv-loader/src/embedded/message_logger_ui.rs` 補入 `0x00`（`PRIMARY_COLOR_OFFSETS`）與 `0x14`（`ACCENT_COLOR_OFFSETS`），依據 Build #91 live `row_colors dump`（`0x00=0xefeff1ff`, `0x14=0x798df9ff`）；更新單元測試。
  2. **`View Edit History` 立即彈窗**：`drain_host_ui_signals` 不再以 `!gpui::has_redraw_context()` 擋住 Win32 `MessageBoxW` fallback（因為 Settings 開過一次後 `has_redraw_context()` 永遠為 `true`，但 `modal::build_modal_layer` 只掛在 Settings 頁面內）。
  3. **啟動即生效（免切換開關）**：`crates/pv-loader/src/lib.rs` 在 `embedded::install(base)` 之後立即呼叫 `embedded::pages::ensure_handlers_registered()` 與 `embedded::message_logger_ui::sync_config_from_host(&hs.config)`。
  4. **Hover bar 安全過濾**：`hover_bar_container_detour` (`0x07dd_6d1f`) 依據 `local/notes/decompiled_hover_bar_real.c` 在呼叫 `orig(...)` 前後暫存/歸零/還原 `a1 + 50/51/52/53/100/101/102/105/129/137` 等 action byte flags（不碰回傳值，避免 Build #90 的 `0xac9d104` 崩潰）。
  5. **右鍵選單診斷**：`context_menu.rs` 在刪除/編輯訊息過濾非本地按鈕時輸出 `[ctx] filtered N non-local item(s)`，並在 `labels.len() >= 4` 且未分類時印出最多 16 個 `sample_labels`，方便從下次 log 定位頻道/DM/語音選單。
  6. **Discord 風格深色閃退視窗**：新增 `crates/pv-inject/src/crash_dialog.rs`（純 Win32 FFI、`#313338` 深色底、`#F24245` 頂部細條、DWM dark titlebar、可捲動報告框、三個明確按鈕 **Restart** / **Copy** / **OK**），取代原本的 `MessageBoxW(MB_ABORTRETRYIGNORE)`。
  7. **程式碼全英文規範**：`crates/` 下所有 `.rs` 檔已清為 `0` 行中文字元；繁體中文執行期 UI 字串比對／顯示改用 `\u{...}` 跳脫序列。
  8. **文件更新**：`TODO.md` 已完整列出所有使用者需求；新增 [`docs/lessons-learned.md`](docs/lessons-learned.md) 並於 `AGENTS.md` 加入索引（同時補回 `待辦清單` 行）。
- **Build #92 與 Vencord 原版逐項對照稽核（已完成資料層 4 項修補與 Build #92 同步）**：
  - 已完整讀取上游 `../Vencord/src/plugins/messageLogger/` 全部 5 檔（`index.tsx`、`HistoryModal.tsx`、`messageLogger.css`、`deleteStyleText.css`、`deleteStyleOverlay.css`）及跨檔引用（`viewRaw/index.tsx`、`messageClickActions/index.ts`、`api/MessageUpdater.ts`、`api/MessagePopover.tsx`）。
  - **已立即修補**：
    1. `crates/pv-loader/src/embedded/context_menu.rs`：`is_non_local_message_button` 補齊原版 `buttonsToRemove` 缺少的 `apps`、`bookmark`、`reminder`（含中文）。
    2. `crates/pv-plugins/src/message_logger.rs`：
       - `record_message` 若訊息已被標記 `deleted == true`，不再覆蓋回 `deleted: false`。
       - `MESSAGE_UPDATE` 加上 `!edited_ts.is_empty()` 判斷（對齊 `index.tsx:508`），避免非編輯更新誤記為編輯歷史。
       - `MESSAGE_DELETE_BULK` 同步將已快取訊息的 `attachments[*].deleted` 設為 `true`（對齊 `index.tsx:366-368`）。
    3. `crates/pv-plugins/src/view_raw.rs`：新增 `strip_message_logger_fields` helper（對齊 `viewRaw/index.tsx:90-99`），移除 `editHistory`、`deleted`、`firstEditTimestamp`、`attachment.deleted`。
    4. `crates/pv-loader/src/embedded/message_logger_ui.rs` + `lib.rs`：`MessageMark` 新增 `has_deleted_attachments`、`has_history()` 納入已刪除附件（對齊 `index.tsx:177-180`），並在 `MESSAGE_UPDATE` 分派同步標記。
  - **尚未完成（需 Build #93 / live log 或 IDA 反編譯）**：
    - `inlineEdits` 移到 Cozy 頭像/名稱下方、內文上方，修復 `ml_inline_edit` 點擊互動與原生 `(已編輯)` 尺寸。
    - Cozy hover bar 安全新增 `Clear history` 按鈕。
    - 依 Build #92 `sample_labels` 補齊頻道／DM／語音選單分類與 `Clear Message Log`。
    - 原生端進階項目：已刪除附件灰階、spoiler warning 紅字、`ReferencedMessageStore`、`getLastEditableMessage`/`getReactionTarget`、`collapseDeleted` 群組折疊。
- **已跑過的測試與建置**：
  - `cargo test -p pv-loader --offline -- --test-threads=1`：`93 passed; 0 failed`
  - `cargo test -p pv-plugins --offline`：`66 passed; 0 failed`
  - `cargo test -p pv-inject --offline`：`2 passed; 0 failed`
  - `cargo build --release --offline -p pv-loader -p pv-inject`：成功（僅 1 個既有的 `switch_row_len` dead_code warning）
  - 已同步 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`：
    - `pv_loader.dll`: `4,301,312` bytes (`2026-12-23 19:2x`)
    - `pv-inject.exe`: `364,032` bytes (`2026-12-23 19:2x`)
- **待 live 驗證 / 下一步（Build #93）**：
  - 請在已安裝/測試複本確認：刪除訊息紅字/灰字、啟動即生效、`View Edit History` 彈窗、hover bar 過濾、右鍵非本地項目過濾、頻道/DM/語音選單 `sample_labels`。
  - 精準移動 inline edit history 到「使用者名稱/頭像下面、訊息內文上面」、修正 inline edit click 互動、以及對齊原版 `(edited)` 尺寸。
  - 在 hover bar 補上 `Clear message` 按鈕（需確認安全插入點）。
  - 以上全部驗證完成後，再抽出可複用的 UI 修改/互動 helpers 共用模組。

### Phase 3 — MessageLogger 三大問題修正與可複用 UI 模組重構（Build #90，歷史紀錄）

- **目標**：
  1. 修復右鍵選單點擊無效果（`ml-toggle-style` / `ml-view-history` / `ml-remove-history` / `vc-ml-clear-channel`）。
  2. 修復編輯訊息未顯示編輯歷史。
  3. 修復刪除訊息樣式：必須為**紅字**（`#f04747`）而非紅底；取消強調（`highlight_hidden`）時改為**灰字**。
  4. 以上與 `AGENTS.md` 更新完成後，將 UI 修改／互動 helpers 抽成可複用共用模組供各插件呼叫。
- **已完成**：
  - 在 `AGENTS.md` 補充使用 `idat.exe` 生成偽 C++ 的規則，並明確註明 `.i64` 保留在 `local/ida/` 可重複利用、不需刪除。
  - 以 `idat.exe` 產出 `local/notes/decompiled_menu_click_cb.c` 確認右鍵點擊 callback ABI：`sub_1414008F0` / `sub_1413D52B0` 呼叫 `(a1[3] + 40)(a1[2] + ((*(a1[3]+16)-1) & !15) + 16, a2, a3, a4)`，與 `context_menu.rs` 的 `rc_box` (`+16` = `closure`) 與 `vtable[5]` (`+40` = `on_menu_item_click`) 一致。
  - `cargo test -p pv-loader --offline -- --test-threads=1`：`93 passed; 0 failed`（新增 `deleted_text_palette_preserves_alpha_skips_bg_and_sets_red_or_gray`）。
  - `cargo test -p pv-plugins --offline`：`66 passed; 0 failed`。
  - `cargo build --release --offline -p pv-loader -p pv-inject -p pv-launcher -p pv-proxy` 成功，已同步 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`：`pv_loader.dll` `4,284,416` bytes、`pv-inject.exe` `342,016` bytes、`pv-launcher.exe`/`PhoenixVencord.exe` `1,487,360` bytes、`pv-proxy.exe` `2,899,968` bytes（2026-12-23 18:11-18:12）。
- **已套用的修正與診斷（Build #90）**：
  1. `crates/pv-loader/src/embedded/context_menu.rs`：`on_menu_item_click` 加入 `[ctx] click ...` / `[ctx] click done ...` / `missing from ACTION_REGISTRY` / `lock error` 日誌；`inject_custom_items` 日誌補充 `hovered={hovered_msg_id}`。
  2. `crates/pv-plugins/src/message_logger.rs`：`ml-toggle-style` 優先使用 `target.id`；`ml-remove-history` 在找不到 cache 紀錄時也 fallback 清除 `target.id`；`ml-view-history` 在 `open_modal` 之外同時寫入 `_pv_ml_history_fallback`。
  3. `crates/pv-loader/src/embedded/message_logger_ui.rs` + `gpui.rs`：
     - `replace_rgb_keep_alpha` 不再把 `alpha == 0` 轉成不透明 `0xFF`。
     - `apply_text_palette` 略過低 alpha（`< 0x80`）背景色槽，避免將 mention/reply 背景染成紅底。
     - 新增 `DELETED_MUTED_GRAY_RGB = 0x80848E` 與 `apply_deleted_muted_palette`；`body_colors_detour` 與 `message_content_detour` 在 `mark.highlight_hidden == true` 時改為灰字。
     - `set_edit_history` 與 `toggle_deleted_highlight` 加入 `[ml-ui]` 診斷 log。
     - `drain_host_ui_signals` 在未開啟設定頁（`!gpui::has_redraw_context()`）時改用 Win32 `MessageBoxW` fallback 顯示編輯歷史，讓點擊 `View Edit History` 立刻可見。
  - **重要實測發現（Build #90 隔離 Discord PID `17564`，2026-12-23，已結束複本）**：
    - 截圖 `local/iso-bundle/b90-ctx-scrolled.png` 確認三個右鍵項目與左側原生圖示正常顯示：`Toggle Deleted Highlight` (Eye)、`View Edit History` (PaperClock)、`Clear Message History` (ClockX，紅字)。
    - 點擊 `View Edit History` 成功進入 Rust `on_menu_item_click`（非 ABI/vtable 問題！）：
      `[ctx] click key=164 plugin=Some("messageLogger") item=ml-view-history target_kind=Message target_id=None`
      `[ctx] click done key=164 item=ml-view-history handled=true`
    - **已證實的右鍵無效果根因（雙重問題）**：
      1. 連續 30+ 次右鍵訊息都是 `hovered=0` → `target_id=None`（`hover_bar_detour` 未更新 `LAST_HOVERED_MSG_ID`），導致所有需要訊息 ID 的操作變成 no-op 或抓錯訊息。
      2. `ml-view-history` 的 `show_message_box` 只塞進 `pv_core::modal_stack`，但 `modal::build_modal_layer` 只掛在設定頁（`pages/mod.rs:1995`），聊天畫面不會顯示。已補 `_pv_ml_history_fallback`（含無紀錄分支）走 Win32 `MessageBoxW` fallback。
    - **重大突破（Build #90 實測 PID `29168` + `idat.exe` 偽 C++，2026-12-23）**：
    - 在 `hover_bar_detour` 與 `message_inner_layout_detour` 加入入口診斷 log 後，開啟 DM 並 hover/right-click 訊息，結果 **`inner_layout` 與 `hover_bar_2` 一次都沒被呼叫！**
    - 對照 `local/notes/decompiled_ml_ui.c` 第 41/47 行證實：
      - `message_inner_layout` (`0x07e6_2255`) 字串是 `"message-compact-contents"` / `"message-compact-header"` — **只在 Compact 模式執行**，一般 Cozy 模式完全不會進去！
      - `hover_bar_2` (`0x07e6_51b1`) 就在其旁，同樣不是一般 Cozy 模式的 hover bar。
    - **這同時解釋兩個核心問題**：
      1. **右鍵 `hovered=0` → `target_id=None`**：因為 `hover_bar_2` 從未執行，`LAST_HOVERED_MSG_ID` 永遠為 `0`！
      2. **編輯歷史完全不顯示（`edited_rows=0`）**：`message_inner_layout` 在 Cozy 模式從未執行，且 `message_row_render_detour` 因為 `prof.rva_message_inner_layout != 0` 直接跳過 fallback (`inline_handled_by_inner = true`)，同時 `message_logger.rs` 因為 `_pv_native_ui == true` 也跳過文字 fallback！
    - **下一步**：檢查 `local/notes/decompiled_ml_hover_row.c` 與 `local/ida/discord-2.0.101989.i64` 找出 Cozy 模式真正的 message row / inline edits / hover 路徑，並確認 `message_row_render_detour` 的 fallback 是否立刻可顯示編輯歷史。
  - **Build #91 閃退與回饋修正（2026-12-23，已 rebuild + 同步 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`，`pv_loader.dll` `4,296,704` bytes、`pv-inject.exe` `359,936` bytes）**：
    - **已讀本地安裝版 log**：`%LOCALAPPDATA%\PhoenixVencord\pv-loader.log`（最後一行 `13756`），確認 PID `29628` 收到 `MESSAGE_DELETE` 後發生 `0xc0000005`（`Discord-original.exe+0xac9d104` jump table dispatch，`rax=0xb78f6900`，exit code `0xc000041d`）。
    - **修復刪除訊息閃退**：還原 `hover_bar_container_detour` (`0x07dd_6d1f`) 為唯讀記錄 `LAST_HOVERED_MSG_ID`（`orig(a1, a2, a3)`），移除誤把回傳值當裸 `Div` 指標呼叫 `div_mut` 的邏輯。
    - **編輯訊息排版調整**：`wrap_row_element` 改將 `orig_elem`（頭像 + 使用者名稱 + 原訊息）放前面、`edits_wrap` 放後面，避免推開頭像與使用者名稱；若要精準插在「使用者名稱/頭像下面、訊息上面」，下一步需改 hook Cozy 訊息內文 builder。
    - **閃退報告彈窗**：`pv-inject.exe` 的 out-of-process crash watcher 在 `second-chance` 崩潰時呼叫 `show_crash_dialog`（顯示錯誤碼、PID、Log 路徑、崩潰摘要，提供三個選項：中止=重啟、重試=複製完整報告到剪貼簿、忽略=確定關閉；`PV_NO_CRASH_DIALOG=1` 可關閉）。
    - **測試**：`pv-loader` `93 passed; 0 failed`、`pv-inject` `2 passed; 0 failed`。

### Phase 3 — 開啟設定閃退診斷與修復（Build #89，2026-12-23 已修復）

- **目前狀態：Build #89 已修復並通過隔離實測**。
  - **根因（已證實）**：Build #86 (`bfc5876`) 加入全域 `-C control-flow-guard=y`，使 `pv_loader` 內所有函式指標呼叫改走 `__guard_dispatch_icall_fptr`。開啟設定擴充 sidebar 時，`sidebar::extend_sidebar_list`（`.pdata` `0x0d1b90..0x0d32fb`）內聯 `clone_captures` 於 `pv_loader.dll+0xd300b` 間接呼叫 `clone_weak`；目標 `Discord.exe+0x0b8f97a0`（`PROFILE_101989.rva_clone_weak`，`BuildProfile+0x2f0`）不在 `Discord.exe` 的 `GuardCFFunctionTable`（`GuardFlags=0x10500`, RVA `0x1adf5abc`, count `208308`, 4-byte stride）內，立即觸發 `FAST_FAIL_GUARD_ICALL_CHECK_FAILURE`（`0xC0000409`，`params=[0xa]`）。
  - 外部 watcher（`StackWalk64` + `SymInitialize` 已完成，`dbghelp init ok=1 err=0`）記錄：`second-chance pid=29520 code=0xc0000409 flags=0x1 params=[0xa] ... bt=[#0 ntdll+0x127670 | #1 ntdll+0x14bd4d | #2 ntdll+0x127488 | #3 pv_loader.dll+0xd3011 | ...]`；`0xd3011` 即 `__guard_dispatch_icall_fptr` 呼叫的下一條指令，`rcx=&out`、`rdx=donor+0x38`。
  - 因為 fastfail 發生在 200ms `abi_log` flush 前，`[emb] on_list_call` 等排隊日誌全部遺失；VEH 也不會執行，所以沒有 `[crash-veh]`/`[crash-panic]`。
  - 對照實驗（`local/tmp/cfgdll`）：CFG 插樁 host 透過函式指標呼叫**未啟用 CFG** 的 DLL 匯出函式成功（`result=42`）；Windows 一般 CFG 模式會把非 CFG 模組視為有效呼叫目標。Build #84/#85 崩潰實際是 `MenuItem` layout/refcount 問題，與回呼 CFG 無關。
- **修復內容**：
  - 刪除 `.cargo/config.toml`（移除 `-C control-flow-guard=y`；Build #86 回歸來源）。
  - `cargo build --release --offline` 重建；`pv_loader.dll` 變為 `DllCharacteristics=0x160`、`GuardFlags=0x100`、`GuardCFFunctionCount=0`、`4,270,080` bytes。
  - 已同步 `local/PhoenixVencord-Beta/`（`pv_loader.dll`、`pv_loader.pdb`、`pv-inject.exe` `342,016` bytes、`pv-launcher.exe`/`PhoenixVencord.exe` `1,483,776` bytes、`pv-proxy.exe` `2,897,408` bytes）與 `local/iso-bundle/`（`pv_loader.dll`、`pv_loader.pdb`、`pv-inject.exe`）。
- **Build #89 隔離驗證（PID `29060`，`local/iso-bundle/pv-loader.log`）**：
  - `local/tools/launch_iso.ps1` + `Ctrl+,`：行程持續存活 `Responding=True`；日誌出現 `[emb] on_list_call: ... cap=Some(32) ... len=Some(30)` 與 `[emb] sidebar extended: client_rows=19 donor_icon=659 new_len=Some(40)`；截圖 `local/iso-bundle/window-build89-settings.png` 顯示設定視窗正常開啟；無 `[crash-watch]` 例外、無 `[crash-veh]`。
  - 右鍵訊息：`[ctx] menu labels=14 kind=Message injected=3`；截圖 `local/iso-bundle/window-build89-ctx-scroll.png` 顯示三個自訂項目（`Toggle Deleted Highlight`/`View Edit History`/`Clear Message History`）與原生左側圖示；點擊 `Toggle Deleted Highlight` 後選單關閉、訊息列樣式切換（`window-build89-click.png`），行程仍存活、無崩潰，證明 Discord 對非 CFG `pv_loader.dll` 回呼的間接呼叫正常通過。
- **下一步**：
  1. 實測 `View Edit History`、`Clear Message History` 功能與 `HistoryModal` 互動。
  2. 補上 `[emb]` 同步 append+flush 日誌（輔助未來診斷，非目前阻塞）。
  3. 詳細技術紀錄見 `docs/technical/message-logger-native-ui-2.0.101989.md`（Build #89 章節）。
- **已完成 — 外部 crash handler（`pv-inject` crash watcher）**：
  - `pv-inject.exe --crash-watch <pid> [log]`：`DebugActiveProcess` + `DebugSetProcessKillOnExit(FALSE)`，所有例外回 `DBG_EXCEPTION_NOT_HANDLED`（保留 in-process VEH）；記錄 first-chance 致命例外、second-chance 例外（代碼/flags/位址/params/RAX..R15/RIP/RSP/raw stack + dbghelp `StackWalk64` unwind backtrace）、`EXIT_PROCESS` exit code；`PV_CRASH_DUMP=1` 可存 MiniDump。
  - 注入成功 ResumeThread 後自動 detached 啟動 watcher（`PV_NO_CRASH_WATCH=1` 停用），日誌寫入 `PV_LOG`（未設定時寫 `pv-inject.exe` 同目錄 `pv-crash.log`）。`bad_delay.exe` 實測 first-chance `0xC0000005`、second-chance `0xC0000409`、minidump 49,313 bytes、exit `0xC0000409`；隔離 Discord 成功捕捉真實 fastfail 並以 `StackWalk64` 定位呼叫端。
  - 已知限制：watcher 在 `ResumeThread` 後才 attach，若目標在 attach 前瞬間死亡會 `attach failed`；`ntdll` 位址解析以模組 SizeOfImage + slack 近似；`SymInitialize(h_process, null, TRUE)` 對目標行程符號解析依 dbghelp 搜尋路徑（隔離 bundle 已放 `pv_loader.pdb`）。

### Phase 3 — `MessageLogger` 原生右鍵選單修復與原版對齊

- **最新問題回報（2026-12-23，安裝版 `%LOCALAPPDATA%\PhoenixVencord\pv-loader.log`）**：
  - 使用者回報安裝版嘗試開啟設定時閃退；檢查 `%LOCALAPPDATA%\PhoenixVencord\pv_loader.dll` 確為 Build #88（`4,280,320` bytes）。
  - `pid=13608` 正常運作至 `tick=1525`（`ws=793MB private=252MB`, `[ctx] menu labels=12 kind=Message injected=3`）；`pid=17812` 止於 `tick=18`（`ws=800MB private=263MB`），**尾端沒有 `[crash-veh]`**，Windows Application Event Log 也沒有 `Discord.exe` `Id=1000` 紀錄。
  - 舊日誌的 8 筆 `[crash-veh]`（`pid=4624..23548`，皆在 `0x7ffb0f27c051`）堆疊全都在 `Discord-original.exe+0x6405314 -> +0x632b612 -> +0x6329af1`（context menu 的 `__guard_dispatch_icall_fptr` `0x1aec11a0` 呼叫 `[vtable+0x28]`），發生在啟用 `-C control-flow-guard=y` 之前；Build #88 開設定無 `[crash-veh]`，需在隔離複本實際點擊開啟設定重現（或確認是否為 `__fastfail`/`0xc0000409`）。
- **目前狀態**：**Build #88 圖示已實機截圖驗證通過**（commit `bf29cfb`）。
  - 隔離複本 `local/phoenix-iso-test/Discord.exe`（`2.0.101989`）右鍵訊息穩定顯示與原生 `複製訊息 ID` 對齊的三個項目（左側原生圖示、右側無佔位符號、無崩潰）：
    - `ml-toggle-style` -> `287`（`Eye`）
    - `ml-view-history` -> `449`（`PaperClock`）
    - `ml-remove-history` -> `138`（`ClockX`，紅色 danger 樣式）
    - `vc-ml-clear-channel` -> `648`（`Trash`）
    - 其他 -> `0xFFFF`（`None`）；右側圖示 `item + 0x1fe` 維持 `0xFFFF`。
  - `local/iso-bundle/pv-loader.log` 連續記錄 `[ctx] menu labels=12 kind=Message injected=3`，**0 筆 `[crash-veh]`**。
  - 離線測試：`cargo test -p pv-loader --offline -- --test-threads=1`（**93 passed, 0 failed**）。
  - Release 建置：`target/release/pv_loader.dll`（`4,280,320` bytes，`DllCharacteristics = 0x4160`，`GuardCFFunctionCount = 923`），已同步 `local/PhoenixVencord-Beta/pv_loader.dll` 與 `local/iso-bundle/pv_loader.dll`。
- **已驗證的關鍵技術結論**（詳見 `docs/technical/message-logger-native-ui-2.0.101989.md`）：
  - **目標身分**：`..\IDA\Discord-original.exe` 與 `local/phoenix-iso-test/Discord.exe` 為同一檔案（`569,340,856` bytes，SHA-256 `12419bc30b7ed74ed5d02dbbf6da0a9ae6df7266c8d2153a9c93f461b2737085`）。
  - **Windows CFG（Build #89 修正）**：Build #86–#88 曾於 `.cargo/config.toml` 啟用 `-C control-flow-guard=y`，但造成 pv_loader 對 Discord 內部非 GFIDS 函式的間接呼叫 fastfail；Build #89 已移除該檔。實測非 CFG 的 `pv_loader.dll` 回呼（`on_menu_item_click`）仍可被 Discord 正常間接呼叫，右鍵三個項目顯示與點擊皆正常。
  - **Canonical `MenuItem::Action`（`0x220 = 544` bytes，零借用指標）**：
    - `write_bytes(dest, 0, item_size)` 清零起始緩衝。
    - `+0x00`: `tag = 2`（Action）、`+0x08`: `slot_kind = 0`、`+0x10`: leaked `MenuItemRcBox`、`+0x18`: 6-slot CFG vtable `[noop_drop, 16, 8, on_click, on_click, on_click]`。
    - `None` sentinels（由 `sub_148BCEDAC` / `sub_148D4D1DC` / `sub_14A9FBAE0` 反編譯證實）：`+0x20 = -2i64`、`+0x88 = 2`、`+0xa8 = 0xff`、`+0xe0/+0xf8/+0x110/+0x128/+0x140/+0x158/+0x178 = 0xff`、`+0x1f8..+0x200 = u64::MAX`（`0xFFFF` = `None<Icon>`，清零成 `0` 會渲染 `'A'` 字形）。
    - `+0xb0`: 靜態 `SharedString`（`form = 0x18`）；`+0xc8`: inline `element_id`（`[len, bytes...]`）；`+0x20e`: `variant`（`2` = danger、`0` = default）。
- **已排除的方向（避免重複踩坑）**：
  - **Build #83 停用 `NATIVE_CONTEXT_MENU_INJECTION_ENABLED`**：使用者明確否決（要求保留三個右鍵項目）。
  - **Build #84 全清零 `MenuItem` 不填 `None` sentinel**：`item + 0x178` 變 `0`（`Some`），崩潰於 `Discord.exe+0x8d4c100`（`inc qword ptr [r8]`，`target=0x0`）。
  - **Build #85 克隆 `vec[0]` 作為基底**：未增加 refcount 複製 `SharedString`/`Rc`/`Vec` 指標，釋放時於 `Discord.exe+0x344e`（`SharedString::drop`，`item + 0xe0`）double-free。

### 已完成的基礎與其他模組（摘要）

- **Phase 1（基礎設施收斂，Build #67）**：`embedded/widgets.rs`、`hook_registry.rs`、`embedded/keys.rs`、`embedded/pages/` 拆分完成。
- **Phase 2（MCP API/UI 閉環，Build #71）**：Loopback JSON-RPC 2.0、per-run token 認證（`mcp-auth-token`）、`pv_debug_status` / `pv_debug_logs` / `pv_debug_ui_tree`、Gateway `READY` 被動索引與 AccessKit UI backend；詳見 `docs/technical/mcp-api-mode-2.0.101989.md` 與 `docs/technical/mcp-ui-mode-2.0.101989.md`。
- **Build #80~#81 ABI 稽核待處理項目**：
  - `pv_loader.dll+0x230a9f`（`from_utf8` 未檢查可讀性）已於 Build #80 修復。
  - `hover_bar_detour` 在 `cap < 2` 時不可寫 `[div_inner+0xb8]`（內聯 `AnyElement` 資料）。
  - `open_context_menu_detour` sret 回傳值需與原生 `mov rax, rsi` 契約對齊。

## 重要資源與工具

- **技術文件索引**：`docs/technical/README.md`（10 份技術報告）。
- **IDA Pro 9.4（可重複利用 `.i64`）**：`%APPDATA%\Hex-Rays\IDA Pro\idat.exe -A -a -c -o<local/ida/discord-2.0.101989.i64> -S<script.py> ..\IDA\Discord-original.exe`（已建好 `.i64` 後直接重複利用，不需刪除；腳本內呼叫 `ida_auto.plan_and_wait(ea_start, ea_end)`）。
- **近期反編譯輸出（`local/notes/`，git 忽略）**：
  - `decompiled_context_menu_cpp.c`（`open_context_menu`、`transform_items_633772a`、`submenu_thunk_64052e0`、`wrap_closure_60a8fc5`、`drop_item_62f983c`、`drop_props_630a87b`）
  - `decompiled_crash_344e.c`（`sub_148BCEDAC`、`sub_148BC0EF5`、`sub_148BD9BA2`、`sub_146329E6C`、`sub_148D4BD06`）
  - `decompiled_render_props.c`（`sub_148D4D1DC`）
  - `decompiled_a9fbae0.c`（`sub_14A9FBAE0`）
  - `handoff-archive-2026-12-23.md`（完整歷史交接封存）
- **隔離測試環境**：`local/tools/launch_iso.ps1`、`local/phoenix-iso-test/Discord.exe`、`local/iso-bundle/pv_loader.dll`、`local/iso-bundle/pv-loader.log`。
- **Release 同步目錄**：`local/PhoenixVencord-Beta/pv_loader.dll`。
- **上游行為基準**：`../Vencord/`（GPL-3.0-or-later）。

## 下一步（依序）

1. **完成 MessageLogger 右鍵三個項目的點擊功能驗證**：`Toggle Deleted Highlight` 已於 Build #89 隔離實測點擊成功（選單關閉、樣式切換、不崩潰）；接續實測 `View Edit History`、`Clear Message History` 與 `HistoryModal`。
2. **對齊原版 Vencord 右鍵項目外觀與驗證點擊**：依原版截圖找出 `Toggle Deleted Highlight`（eye/hide）與 `Clear Message History`（history arrow）對應的原生左側 `Icon` 索引（`item + 0x1f8`），並實測點擊三個項目的實際功能與 `HistoryModal`。
3. **ABI 安全收尾**：修正 `hover_bar_detour`（`cap < 2` 不寫 `+0xb8`）與確認 `open_context_menu_detour` sret 回傳值。
4. **本機安裝版診斷**：若仍有 `mod=unknown addr=0x7ffb0f27c051`（CFG 檢查失敗），依新 Build 的 `regs` / `stk` 紀錄定位呼叫點。
5. **長期項目**：官方 Phoenix 安裝器辨識測試、GUI 一鍵下載安裝、`2.0.101989` blocked 帳號 access-gate 動態驗證。
