# 全專案結構化日誌架構（Logging Architecture）

本報告說明 PhoenixVencord 全專案（`pv-core`、`pv-loader`、`pv-plugins`、`pv-inject`）的結構化日誌系統：分級與分類模型、執行期開關、設定頁面 UI、`config.toml` 的 `[logging]` 區段、輸出格式、敏感資料遮罩與驗證方式。

- 對象版本：Phoenix 2.0.101989 stable/win（一般 Rust crate 實作，不依賴 Phoenix 專有位址）
- 證據分類：**觀察**（原始碼與實際執行的 `cargo test` 輸出）、**推論**（依程式碼路徑推得的行為）、**待 live 驗證**（隔離複本實測）
- 相關程式碼：
  - `crates/pv-core/src/logging.rs`：日誌核心 API、等級／分類、全域過濾器、sink、格式器、巨集、單元測試
  - `crates/pv-core/src/config.rs`：`Config.logging`（`[logging]` TOML 區段）
  - `crates/pv-core/src/chain.rs`：外掛鏈派發日誌（`LogCategory::Plugin` 與 `pv_plugin_log!`）
  - `crates/pv-loader/src/lib.rs`：worker/日誌檔 sink、設定載入、REST/Gateway/主題／記憶體／待刪訊息日誌
  - `crates/pv-loader/src/embedded/**`：UI、設定頁、Logging 頁、MCP、右鍵選單、Modal、overlay host、MessageLogger UI
  - `crates/pv-plugins/src/message_logger.rs`、`view_raw.rs`：外掛層事件日誌（`pv_plugin_log!`）
  - `crates/pv-inject/src/main.rs`、`crash_dialog.rs`：注入器、crash watcher、閃退對話框日誌

## 1. 模型（觀察）

### 1.1 等級（`pv_core::LogLevel`）

`Off(0) < Error(1) < Warn(2) < Info(3) < Debug(4) < Trace(5)`。

`LoggingConfig` 預設值：

| 欄位 | 預設 | 說明 |
|---|---|---|
| `enabled` | `true` | 日誌檔 sink 總開關；關閉時所有分類與外掛等級都視為 `Off` |
| `level` | `"info"` | 全域最低等級；`Debug`/`Trace` 為逐事件細節（進入點、參數、hook 進出、UI 派發） |
| `categories` | 空 | 分類覆寫 `category -> level`（含 `"off"`） |
| `plugins` | 空 | 外掛覆寫 `plugin id -> level`（含 `"off"`，未設定時繼承 `plugin` 分類） |
| `log_payloads` | `false` | 僅在開啟時，於 REST/Gateway 日誌附加最多 512 字元、已遮罩的 payload 預覽 |

實際有效等級：

- 分類：`effective_category_level(cat)` = `enabled ? (categories[cat] 或 level) : Off`
- 外掛：`effective_plugin_level(id)` = `enabled ? (plugins[id] 或 effective_category_level(Plugin)) : Off`
- 快速過濾：`pv_log!` 先檢查 `logging::enabled(cat, lvl)` 才 `format!`，未啟用時不付出格式化成本；`pv_plugin_log!` 同理。

### 1.2 分類（`LogCategory`，共 18 個）

| 編號 | 字串 | 標題 | 涵蓋範圍 |
|---|---|---|---|
| 0 | `core` | Core | DLL 生命週期、worker 迴圈、一般診斷與剪貼簿 |
| 1 | `startup` | Startup | 行程附加、PE 偵測、設定啟動、hook 安裝 |
| 2 | `config` | Config | `config.toml` / `mcp-settings.json` 載入、儲存與遮罩 |
| 3 | `plugin` | Plugin Chain | 外掛鏈派發、各外掛事件（`pv_plugin_log!` 也輸出至此分類並附 `plugin=<id>`） |
| 4 | `rest` | REST | Discord REST HTTP 攔截、送出、重試與鏈結果（payload 預覽受 `log_payloads` 控制） |
| 5 | `gateway` | Gateway | Gateway send、inflate、frame decode、dispatch 結果 |
| 6 | `hook` | Hooks | Detour 進出/參數、RVA 定位與安裝結果、hover 觀察 |
| 7 | `ui` | Embedded UI | 嵌入式 GPUI 設定、側欄/區段 hook、overlay、通知 |
| 8 | `settings` | Settings Page | 設定頁點擊、開關、分頁切換與狀態訊息 |
| 9 | `context_menu` | Context Menu | 原生右鍵選單分類、注入、過濾與導向 |
| 10 | `modal` | Modals | Modal 堆疊、View Edit History、確認對話框 |
| 11 | `message_logger` | MessageLogger | 刪除/編輯訊息列處理、編輯歷史與標記 |
| 12 | `mcp` | MCP Server | MCP 伺服器生命週期、請求、工具呼叫與 approval |
| 13 | `theme` | Themes | ManaTheme、QuickCSS、調色盤套用 |
| 14 | `inject` | Injector | `pv-inject` 啟動器、注入與 crash watcher |
| 15 | `crash` | Crash Diagnostics | VEH、crash watcher、崩潰報告與閃退對話框 |
| 16 | `access_gate` | Access Gate | Access gate 錨點搜尋、繞過 patch 與驗證 |
| 17 | `memory` | Memory | 週期記憶體統計與 MessageLogger render 計數 |

## 2. 執行期 API（觀察）

- `logging::set_sink(Box<dyn Fn(&LogEvent) + Send + Sync>)`：註冊全域 sink（loader 與 injector 各自安裝行程內 sink）。
- `logging::apply_config(&LoggingConfig)`：把設定寫入原子過濾器（`ENABLED`、`DEFAULT_LEVEL`、`CATEGORY_LEVELS`、`PAYLOADS`、外掛等級表）。
- `logging::emit` / `emit_plugin`：產生 `LogEvent { unix_ms, seq, category, level, source, plugin, message }`；序列號使用 `AtomicU64`（`AtomicU128` 在 stable Rust 不穩定，故不採用）。
- `pv_log!(category, level, source, fmt...)`：分類日誌巨集。
- `pv_plugin_log!(plugin_id, level, source, fmt...)`：外掛日誌巨集（需 `use pv_core::pv_plugin_log;`，因 `macro_export` 位於 crate 根）。
- `logging::payloads_enabled()`：REST/Gateway 判斷是否附加 payload 預覽。
- `logging::default_log_file()`：`PV_LOG` 優先，否則 `%LOCALAPPDATA%\PhoenixVencord\pv-loader.log`。
- `logging::default_config_file()`：`PV_CONFIG` 優先，否則 `%LOCALAPPDATA%\PhoenixVencord\config.toml`。
- `logging::apply_from_config_file(path)`：從 TOML 讀取 `[logging]` 並套用。

### 2.1 輸出格式（觀察）

`format_event` 產生單行文字，UTC 時間戳（`YYYY-MM-DDTHH:MM:SS.mmmZ`）：

```text
2026-12-23T12:34:56.789Z DEBUG [gateway      ] pv-loader/gateway     seq=1234   MESSAGE_CREATE ...
2026-12-23T12:34:56.790Z INFO  [plugin       ] pv-plugins/message_logger seq=1235   plugin=messageLogger MESSAGE_DELETE ...
```

- `pv-loader` 的 sink 先以 `format_event` 產生單行再送入 `abi_log` 佇列；佇列上限 `ABI_LINES = 65536`，超出時累計 `ABI_LINES_DROPPED` 並由 heartbeat 回報；既有 `[abi]` / `[emb]` / `[ml-ui]` / `[ctx]` / `[plugin]` / `[overlay]` / `[crash-veh]` / `[crash-watch]` / `[mem]` 標籤保留供既有文件與測試對照。
- `pv-inject`（含 `pv_inject --crash-watch`）透過 `pv_core::logging::install_file_sink` 寫入相同格式與路徑（`PV_LOG`）。

### 2.2 敏感資料原則（觀察／設計）

- 預設不記錄 `Authorization`、`Cookie`、token、session、帳號個資；REST/Gateway 僅記錄方法、路徑、狀態碼、位元組數、重試次數與耗時。
- 只有 `log_payloads = true` 且日誌等級足夠時，才附加遮罩後的 512 字元預覽（`logging::payloads_enabled()` 閘控）。
- 設定頁的 `Include Redacted Payload Previews` 開關明確標示 payload 會遮罩 token / Authorization / Cookie。

## 3. 設定檔（觀察）

`config.toml` 新增 `[logging]`：

```toml
[logging]
enabled = true
level = "info"
log_payloads = false

[logging.categories]
gateway = "debug"
memory = "off"
hook = "trace"

[logging.plugins]
messageLogger = "debug"
```

`LoggingConfig` 以 serde default 解析，舊版沒有 `[logging]` 的 `config.toml` 會得到預設值，不影響相容性。`Config` 的 TOML roundtrip 測試已涵蓋 `[logging]`。

## 4. 設定頁面（觀察）

設定頁新增第 9 個分頁 `Logging`（`VencordPage::Logging = 9`，id `vencord_logging`；分頁鍵 `KEY_TAB_BASE + 1..=9`；圖示數組與 wrapper vtable 同步擴充至 10）。

頁面控制項：

| 控制項 | 按鍵常數 | 行為 |
|---|---|---|
| `Enable File Logging` 開關 | `KEY_LOG_TOGGLE_ENABLED` | 更新 `logging.enabled`、立即 `apply_logging_runtime` 並寫回 `config.toml` |
| `Include Redacted Payload Previews` 開關 | `KEY_LOG_PAYLOADS` | 更新 `logging.log_payloads` |
| `Global Log Level`（`-` / `+`） | `KEY_LOG_LEVEL_PREV` / `KEY_LOG_LEVEL_NEXT` | 在 `Error < Warn < Info < Debug < Trace` 間循環 |
| `Open Settings Folder` | `KEY_LOG_OPEN_FOLDER` | 開啟設定目錄 |
| `Show Log Paths` | `KEY_LOG_SHOW_PATH` | 顯示 loader log 與 config 路徑 |
| `Reset Logging Defaults` | `KEY_LOG_RESET` | 還原 `LoggingConfig::default()` |
| 18 個分類切換按鈕 | `KEY_LOG_CATEGORY_BASE + idx`（6400..6432） | 循環 `inherit -> off -> error -> warn -> info -> debug -> trace -> inherit`；依有效等級顯示綠色/灰色 |
| 每個外掛覆寫按鈕（最多 64 個） | `KEY_LOG_PLUGIN_BASE + idx`（6500..6564） | 同上，寫入 `[logging.plugins]` |

所有變更由 `update_logging_config` 處理：更新 `host_state().config.logging` → `apply_logging_runtime`（套用至全域原子過濾器）→ `save_config_to_env()` 同步持久化 → `notify_redraw()`，並輸出 `settings` 與 `config` 日誌。

## 5. 覆蓋範圍（觀察）

- `pv-core`：外掛鏈派發（`chain.rs`）、UI modal 堆疊／右鍵選單收集／剪貼簿（`ui.rs`）、日誌核心與設定（`logging.rs`、`config.rs`）。
- `pv-loader`：DllMain/worker/日誌檔（`lib.rs`）、設定載入儲存、hook 註冊與 detour 入口、REST/Gateway/主題/記憶體/access-gate、嵌入式設定頁、側欄/區段（`sidebar.rs`、`section.rs`、`selection.rs`、`gpui.rs`、`pages/mod.rs`、`pages/logging.rs`）、MCP（`mcp.rs`、`mcp/http.rs`、`mcp/exec.rs`、`mcp/approval.rs`、`mcp/ui_backend.rs`）、右鍵選單（`context_menu.rs`）、modal/overlay host（`modal.rs`、`overlay_host.rs`）、MessageLogger UI（`message_logger_ui.rs`）。
- `pv-plugins`：`message_logger.rs`（MESSAGE_CREATE/UPDATE/DELETE/DELETE_BULK、編輯歷史、context menu 動作、清除日誌、HistoryModal）、`view_raw.rs`（開啟/複製）。
- `pv-inject`：啟動流程、injection/APC、crash watcher、`crash_dialog.rs`（顯示、Restart/Copy/OK、關閉）。

## 6. 驗證（觀察）

已實際執行：

- `cargo check --offline -p pv-core -p pv-inject -p pv-loader -p pv-plugins`：通過。
- `cargo test -p pv-core -p pv-loader -p pv-plugins -p pv-inject --offline -- --test-threads=1`：
  - `pv-core`: 18 passed; 0 failed（含 logging 解析/過濾/sink/時間戳/格式測試）
  - `pv-inject`: 2 passed; 0 failed
  - `pv-loader`: 94 passed; 0 failed
  - `pv-plugins`: 66 passed; 0 failed
  - 合計 180 passed; 0 failed
- 單元測試修正：`synthesized_menu_action_item_layout_valid` 原本依賴執行環境的 `config.toml` 是否啟用 `messageLogger`；已改為測試內暫時開啟 `messageLogger` 後還原，避免受本機設定影響。

### 6.1 隔離複本 live 驗證（2026-12-23）

環境：`local/phoenix-iso-test/Discord.exe` 隔離複本，`PV_MODE=net-active`、`PV_CONFIG=local/iso-bundle/config*.toml`、`PV_LOG=local/iso-bundle/pv-loader-logging*.log`、`PV_NO_CRASH_DIALOG=1`，以 `local/iso-bundle/pv-inject.exe` 啟動，MCP 為 `api_request` 模式（`127.0.0.1:38421`）。

1. **預設設定（無 `[logging]` 區段）**：
   - 日誌檔出現 `pv-inject` 與 `pv-loader` 共用格式的結構化行；單次啟動共 190 行，其中 46 行為結構化日誌，涵蓋 `inject`、`startup`、`access_gate`、`hook`、`ui`、`message_logger`、`config`、`core`、`mcp`、`rest` 等分類。
   - 例：`2026-12-23T15:40:07.260Z INFO  [startup      ] pv-loader/dllmain seq=0 DLL_PROCESS_ATTACH pid=... mode=net-active`。
   - 透過 MCP `pv_debug_status` 確認 17 個 hook entries 全部 `ok`（17/17），程序存活無閃退。
2. **覆寫設定（`level = "debug"`、`categories.gateway = "trace"`、`categories.memory = "off"`、`log_payloads = true`、`plugins.messageLogger = "debug"`）**：
   - 單次啟動共 369 行；出現 `TRACE [gateway]` 35 行、`DEBUG [rest]` 76 行、`DEBUG [message_logger]` 2 行、`DEBUG [theme]` 6 行，且 `[memory]` 結構化行數為 **0**（`off` 覆寫生效）。
   - `payload_preview=` 欄位僅在 `log_payloads = true` 時出現；掃描整份日誌對 `bearer `、`authorization:`、`cookie:` 等標記的命中數為 **0**。
3. **總開關關閉（`enabled = false`、`level = "trace"`）**：
   - 修正後（見 §6.2）單次啟動結構化行數為 **0**，僅保留既有的非結構化 legacy 行（例如 `[crash-watch]`、`pv-loader attached` 等 141 行）。
4. **修正的 live 驗證缺陷（§6.2）**：上述第 2、3 項在初版各發現一個真實缺陷，修正並重建後重跑通過。

### 6.2 live 驗證發現並修正的缺陷

1. **分類 `off` 覆寫被誤當成 inherit**：`apply_config` 原以 `0` 同時表示「無覆寫」與 `LogLevel::Off`，導致 `[logging.categories] memory = "off"` 仍以全域等級輸出 `DEBUG [memory]`。已新增 `CATEGORY_INHERIT = 0xFF` 作為「繼承」sentinel，`Off(0)` 成為有效覆寫，並在 `runtime_filters_and_sink_capture` 測試加入 `Memory` 關閉斷言；重建後 live 確認 `memory` 結構化行為 0。
2. **`[logging]` 太晚套用**：原本在 `host_state()` 初始化時才 `apply_config`，使 `enabled = false` 時 `DllMain` 與早期 hook 安裝仍輸出結構化日誌（31 行）。已在 `DllMain` 的 `DLL_PROCESS_ATTACH` 一開始（安裝 sink 後）呼叫 `pvlog::apply_from_config_file(&config_file_path())`，重建後 live 確認結構化行數降為 0。

### 6.3 尚未由自動化 live 點擊驗證的項目

- 隔離複本採用 MCP `api_request` 模式（不提供 UI 點擊工具），因此「實際以滑鼠點擊 Logging 設定頁開關／分類按鈕」尚未自動化重現；已驗證的是設定頁按鍵處理程式碼、`update_logging_config` 的 `apply_logging_runtime` + `save_config_to_env` 路徑、以及 `config.toml` 的 `[logging]` 載入與即時套用（live 上述 3 組設定）。設定頁的 `Logging` 分頁本身列在既有 9 分頁擴充與單元測試範圍內，仍需一次實機 UI 點擊確認（見 `TODO.md`）。

## 7. 未驗證與限制

- 尚未在 live 客戶端量測 `Trace` 全開時的 log 體積與效能影響（推論：高頻 hook 的 Trace 會顯著增加 I/O，`ABI_LINES` 佇列上限與每行 flush 設計可避免無界記憶體成長）。
- `pv-loader` 的 sink 仍保留舊 `abi_log` 緩衝管線與新結構化 sink 兩套輸出（互補，尚未合併為單一管線）。
- `pv-inject` 的 `crash_dialog` 只在實際崩潰流程觸發（live 崩潰無法刻意重現），目前僅通過編譯與單元測試，未做 live 對話框點擊驗證。
- `idat.exe` 在目前環境仍回報 `Failed to initialize IDA as library (error code 4)`；本日誌功能不依賴 IDA 反編譯。
