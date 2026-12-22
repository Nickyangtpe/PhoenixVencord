# PhoenixVencord 整體架構與基礎功能規劃（2026-12-22）

> 目的：先把整體架構、模組邊界與基礎設施收斂清楚，優先完成核心地基，再往插件移植與進階功能擴充。
> 註記：內建 MCP Server 的主要用途是輔助本機開發與除錯（檢視行程內狀態、驗證 hook / AccessKit / UI 互動迴圈），而非一般終端功能堆疊。

## 一、目前痛點

1. **`embedded/pages.rs` 過度膨脹（約 5,400 行）**：所有分頁（Vencord / Plugins / MCP / Themes / Updater / Cloud / Backup / PatchHelper）、所有 click/switch 事件處理、所有 UI 元件 helper、以及鍵碼常數 `KEY_*` 都塞在同一檔。
2. **鍵碼與回呼空間缺少統一管理**：`KEY_*` 分散在各處手動編號（`240..272`、`500..582`、`820..`、`5000..5856`），容易撞號且難以維護；`MAX_CALLBACKS = 4096` 也有上限壓力。
3. **跨版本 hook 狀態缺少集中註冊表**：20 個 hook 各自呼叫 `sigscan::resolve_hook` 並寫入 log，沒有一個統一的 `HookRegistry` 記錄每個 hook 的名稱、目標 RVA、解析後 RVA、是否成功、是否自動重定位。
4. **UI 元件缺少共用 primitives 層**：自訂 GPUI 勾選框在 `modal.rs` 與 `pages.rs` 各寫一份；2 欄等寬 grid 排版在 plugins 與 mcp 也各寫一份。
5. **MCP 開發除錯迴圈尚未閉環**：目前已有 257 個 Discord API/UI 工具，但缺少直接觀察 PhoenixVencord 自身狀態的基礎除錯工具（Build / Hook 狀態 / 日誌尾端 / AccessKit 即時節點樹 / 當前頁面）。

---

## 二、目標分層架構

```
Layer 0 — 啟動與跨版本注入層（已完成主體，維持穩定）
├── pv-launcher       安裝、更新、啟動、狀態檢查
├── pv-shim           Update.exe + Discord.exe 純檔案 shim（保留 OS keychain）
├── pv-inject         DLL 注入與環境變數傳遞
└── pv-loader::sigscan / detour / build / hook_registry   [需補 HookRegistry]

Layer 1 — 核心狀態與設定層（pv-core，唯一真相來源）
├── Config / PluginConfig / ThemeConfig / ModalStack
└── 插件鏈與設定持久化（PV_CONFIG / JSON）

Layer 2 — 嵌入式 GPUI UI 框架層（embedded/）
├── gpui.rs           GPUI 原生元件橋接與 callback trampoline
├── style.rs          StyleRefinement 寫入與 HSLA 色票
├── widgets.rs        [規劃新增] 自訂 GPUI primitives：checkbox、card、badge、button、equal_grid_2col、divider
├── modal.rs          共用 modal 層（使用 widgets::checkbox，生命週期綁定 SELECTION）
├── sidebar.rs        側欄注入與 icon 快取防閃跳
├── selection.rs      頁面選擇狀態與暫態 modal 清理
└── pages/            [規劃拆解，取代單一 5,400 行 pages.rs]
    ├── mod.rs        build_page 路由、鍵碼區塊常數定義、事件分發
    ├── vencord.rs    Vencord 主頁
    ├── plugins.rs    Plugins 分頁與搜尋/篩選/設定彈窗
    ├── mcp.rs        MCP 分頁（Overview / Tools / Scope / Approvals / Audit）
    ├── themes.rs     Themes / QuickCSS 分頁
    └── misc.rs       Updater / Cloud / Backup / PatchHelper

Layer 3 — 行程內觀測與 MCP 除錯層（embedded/mcp/ + ui_accesskit.rs）
├── mcp.rs / exec.rs / approval.rs / audit.rs / redact.rs / http.rs / token.rs
├── ui_accesskit.rs   行程內 AccessKit 快照讀取、Gateway 狀態匯入、GPUI action 派發
├── ui_backend.rs     UiBackend trait 實作（僅限行程內，無外部自動化）
└── debug_tools.rs    [規劃新增] PhoenixVencord 自身除錯工具（唯讀優先）：
                      - pv_debug_status（Build 號、20 個 hook 安裝/重定位表、當前頁、MCP 狀態）
                      - pv_debug_logs（early_log / abi_log / audit 尾端 N 行）
                      - pv_debug_ui_tree（即時 AccessKit 節點快照、actions、bounds）

Layer 4 — 外掛層（最後再大量移植）
└── 網路層（REST/Gateway）與 UI 層（context_menu / message_logger_ui / theme）外掛
```

---

## 三、分階段執行順序

### Phase 1：基礎設施收斂（目前優先）
1. **建立 `embedded/widgets.rs`**：抽出共用 `build_checkbox`（含三態與 `modal.rs` 共用）、`build_badge`、`build_button`、`build_divider`、`build_equal_grid_2col`（嚴格 50/50 + `min_width: 0` + 固定/對齊高度）。
2. **建立 `hook_registry.rs`**：集中記錄所有 hook 的安裝結果（`ok` / `relocated` / `failed`、原始與實際 RVA、原因），啟動時一次彙整，並供 UI 與 debug MCP 查詢。
3. **統一 `KEY_*` 分段常數與 `pages/` 拆分**：先把 MCP 與 `widgets` 相關區塊拆出，避免一次大重構引入回歸；每拆一塊就跑 `cargo test -p pv-loader --offline -- --test-threads=1` 與 release build 同步 `local/PhoenixVencord-Beta/`。

### Phase 2：核心功能與除錯閉環
1. **實作 `debug_tools.rs`（唯讀優先）**：`pv_debug_status`、`pv_debug_logs`、`pv_debug_ui_tree`，並預設加入 MCP UI 工具清單中。
2. **隔離複本 Live 驗證**：
   - `nav::QuickSwitcher` 派發至 `qs_nodes=[16]` 彈窗驗證。
   - `dispatch_gpui_composer_send_text`（`RichTextState` + `ComposerSubmit`）真實送訊驗證。
   - 驗證 Build #43（`Update.exe` 開機自啟不需重登、頁尾 Build 小字、無 Hint、側欄 icon 不閃跳、警告視窗不殘留、Tools 2 欄對齊）。

### Phase 3：穩定化與插件擴充
1. 收斂 `pv-launcher` 完整安裝/更新流程與 CLI/GUI 一致性。
2. 在穩固的 Layer 2 (`widgets` + `pages/`) 與 Layer 3 (debug MCP) 基礎上，按優先序移植 Vencord 插件。
