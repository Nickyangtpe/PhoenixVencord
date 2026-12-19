# TODO — PhoenixVencord 工作清單

> 持續更新的待辦清單，避免多輪對話後失焦。每完成一項就勾選並在 `HANDOFF.md` 記下證據；新發現的任務直接加進來。開始工作前先看這份清單與 `HANDOFF.md`。

最後更新：2026-12-19
> 進度同步（`c29aaa1` + 本輪）：**原生 UI 修改能力突破與外掛全面接線！**
> 1. **右鍵選單修改（Context Menu Hook）**：逆向定位 Phoenix 2.0.101652 原生 `open_context_menu`（`RVA 0x0549_781d`）與 `Vec<MenuItem>::grow_one`（`RVA 0x07c5_5c1b`）；掌握 `MenuItem` 二進位規格（大小 `0x218`，tag 2=Action，label 位於 `+0xb0`，variant 位於 `+0x206`）；實作 `crates/pv-loader/src/embedded/context_menu.rs` 攔截選單建構、自動分類選單情境（Message / User / Channel / Server / Attachment）並動態注入外掛項目與點擊回調。
> 2. **自訂彈窗與 MessageBox（Modal / Dialog Engine）**：實作 `crates/pv-core/src/ui.rs` 與 `crates/pv-loader/src/embedded/modal.rs`，提供完整 GPUI 原生 Modal 對話框（半透明遮罩 scrim、圓角卡片、標題、內文、核取方塊、多樣式操作按鈕 Primary/Secondary/Critical 與 Escape/遮罩關閉），以及跨執行緒 Win32 `MessageBoxW` fallback 與系統剪貼簿複製 `copy_to_clipboard`。
> 3. **新增 3 個原生 UI 外掛與外掛右鍵選單整合**：
>    - `CopyUserURLs`（使用者右鍵選單）
>    - `ViewRaw`（訊息/使用者/頻道/伺服器右鍵選單「View Raw」+ 原生 Modal 展示完整 JSON 與一鍵複製）
>    - `ViewIcons`（使用者/伺服器/頻道右鍵選單「View Avatar/Banner/Icon」+ 預覽 Modal 與複製連結）
>    - `MessageLogger`（整合訊息「Clear Message History」與頻道「Clear Message Log」原生確認彈窗）
>    - 累計 **44 個內建外掛**。
> 4. **Backup & Restore 彈窗整合**：匯出與還原設定完整串接原生確認對話框（`show_confirm_dialog`）與提示訊息（`show_message_box`）。
> 5. `cargo test --workspace --offline` **103 passed（0 failed）**；`cargo build --workspace --release --offline` exit 0；已刷新 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（2,303,011 bytes）。

## A. 嵌入式原生 GPUI 設定與 UI 修改（目前主線）

### A1. 靜態研究與 RVA/ABI 取得（2.0.101652）
> 完整證據：`docs/technical/embedded-gpui-settings-2.0.101652.md`（可提交技術報告，索引 `docs/technical/README.md`）；逐步筆記與未知清單：`local/notes/embedded-ui-2.0.101652.md`（摘要見 `HANDOFF.md` §3.2）。
- [x] 從 `local/ida/phoenix-2.0.101652.i64` / `local/tools/scan_refs.py` 確認 `settings_label`（頁面名稱函式）位置與 ABI（`sub_148EA3206`，頁面名稱 switch 已對照）。
- [x] 確認 Context Menu 二進位規格與 Hook 入口：`open_context_menu`（`RVA 0x0549_781d`，6 caller 全部走此處）、`MenuItem`（大小 `0x218`、tag `0x00`、label `0xb0`、closure `0x10`、vtable `0x18`、variant `0x206`）、`Vec<MenuItem>::grow_one`（`RVA 0x07c5_5c1b`）。
- [x] 確認 Modal 彈窗架構：GPUI 遮罩層與 Dialog Box 渲染規範，以及系統剪貼簿 Win32 ABI（`OpenClipboard`/`SetClipboardData`/`CF_UNICODETEXT`）。
- [ ] 確認 `settings_visibility` guard 位置（page 24 可見性）。
- [x] 確認 `settings_section`（user settings 頁面渲染）函式 RVA、`page_offset`（`0x614`）、captures/arguments ABI（`sub_140128BB8`，6 args，`rcx=out`、`rdx=self`；case 0x11 → 空元素；carrier 用 page 17/0x11）。
- [x] 確認 `settings_sidebar_rows`：sidebar render RVA（`0x15341e`）、list call `0x140157393`（CFG slot `0x1594b6e78` → `jmp rax` thunk `0x152bbf390`）、row builder `0x1402a0592`、growth `0x14034f2f0`（只做 grow，inline copy）、selected/icon/payload offsets、entry size `0xa8`、vtable `0x14130bd410`、captures layout 0x60。
- [ ] 確認 `settings_sidebar_group`：category/heading constructor、separator tag、圖示 ID（已確認 item kind 2=heading / 7=divider，其餘待確認）。
- [x] 確認 `settings_title`、`settings_header`、`settings_page_changed` 的 RVA/用途（`settings_title 0x08ea_3206` 與 `settings_header 0x07ec_4ef4` 已實作並實機驗證；`page_changed` 仍未定位）。
- [x] 確認 `SwitchRow` 建立/切換函式與 layout（已確認 len 0x258、labelled 0x1e8、on_change 0x240；`switch_new 0x14de9be1b`、`switch_label 0x149848c40`、`switch_desc 0x14d47f34d`、`switch_on_change 0x14005ca88`、`switch_into_any 0x1400b0811`）。
- [x] 把以上確切 RVA/layout/ABI 寫入 `HANDOFF.md` 與 `local/notes/embedded-ui-2.0.101652.md`（含驗證方式與未知清單）。

### A2. 設計與原生 UI 修改（以 Vencord 原始設計為原型）
- [x] 撰寫可提交技術報告 `docs/technical/embedded-gpui-settings-2.0.101652.md`。
- [x] 實作原生右鍵選單 Hook（`crates/pv-loader/src/embedded/context_menu.rs`）：拦截 `open_context_menu`，安全動態追加外掛 custom menu items。
- [x] 實作自訂原生 Modal / MessageBox 引擎（`crates/pv-loader/src/embedded/modal.rs` 與 `crates/pv-core/src/ui.rs`）：提供 `open_modal`、`show_message_box`、`show_confirm_dialog` 與遮罩點擊處理。
- [x] 側欄：在 User Settings sidebar 加入 `Vencord Settings` 段落（Vencord、Plugins、Themes、Updater、Cloud、Backup & Restore、Patch Helper），實機確認顯示與切換正常。
- [x] 點擊處理：自有 row vtable / click wrapper 與 GPUI `on_click_trampoline` / `on_switch_trampoline`，實機確認篩選鈕與 `Settings` 展開可觸發 `notify_redraw` 即時重繪。
- [x] 頁面替換：hook `DeveloperPage::render` (`0x0e07_0dcd`) 與 `settings_title` (`0x08ea_3206`)，選取 Vencord 分頁時取代頁面與右上標題，並保留左側 `開發人員` 標籤。
- [x] Vencord、Plugins、Themes、Updater、Cloud、Backup & Restore、Patch Helper 7 個分頁版面與操作功能接線。
- [x] 動態 smoke test：已在 `local/` 複本實機確認全 7 個分頁渲染、頁內點擊重繪、無 crash。

### A3. 頁面實作與外掛 UI
- [x] Vencord 分頁基礎版面與開關接線（`Quick Actions`、`Settings`、`Notifications` 基礎結構；QuickCSS/開啟設定資料夾實際動作已接線）。
- [x] Plugins 分頁版面與開關/篩選接線（44 個外掛雙欄 `AddonCard`、啟用開關、展開設定支援布林/整數/選項）。
- [x] Themes 分頁：本地 `.theme.css` 目錄掃描、啟用/停用、QuickCSS 檔案存取（接 `pv-core`）。
- [x] Backup & Restore 分頁：JSON 匯出/匯入實作，結合原生 Confirm Modal 與 Alert。
- [x] 右鍵選單與 Modal 外掛接線：`CopyUserURLs`、`ViewRaw`、`ViewIcons` 與 `MessageLogger` 原生功能運作。

### A4. 測試與驗證
- [x] 單元測試：layout/state/頁面模型/設定序號化（不需 Phoenix）；包含 call patch、abs jmp、stub bytes、near allocator、selection、captures 驗證、wrapper vtable、style writer、`.text` 唯一簽章掃描。（`cargo test --workspace --offline` 103 passed）
- [x] 動態 smoke test：已在 `local/` 複本實機確認全 7 個分頁渲染、頁內點擊重繪、無 crash，日誌只在 `%LOCALAPPDATA%\DiscordPhoenix\`。
- [x] 確認不影響生產安裝、不讀取憑證、無 `--start-minimized`。
- [x] 執行 `cargo test --workspace --offline`（103 passed）與 `cargo build --workspace --release --offline`（exit 0）。
- [x] 重建 Beta 套件與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（含最新 `pv_loader.dll`、`pv-launcher.exe`、`pv-inject.exe`）。

## B. 架構與功能主線（目前優先）
- [x] **設定持久化與熱重載閉環**：`config_file_path()` 在未設 `PV_CONFIG` 時自動回落至 `%LOCALAPPDATA%\PhoenixVencord\config.toml` 並建立目錄；切換主題/預設時補上 `refresh_theme_overlay_from_host()`（修正先前只設 `THEME_DIRTY` 未重建 overlay 的 bug）。
- [x] **Themes 實檔掃描與套用**：實作 `list_local_themes()`（掃描 `themes/*.theme.css`）、`ensure_quickcss_file()`、`reload_quickcss()`，並接上嵌入式 `Themes` 分頁按鈕（單擊切換啟用/停用並立即刷新 overlay）。
- [x] **Backup & Restore 實作**：`pv-core` 新增 `Config::from_json` / `to_json_pretty`；`pv-loader` 實作 `export_settings_json()` / `import_settings_json()`（`vencord-backup.json`），已接上嵌入式按鈕並附單元測試與原生 Confirm 彈窗。
- [x] **Quick Actions 實際接線**：`Open Settings Folder`、`Open Themes Folder`、`Edit QuickCSS` 透過 `explorer` 開啟實際路徑。
- [x] **Plugins 行為稽核與原版對齊（44/44）**：已逐一比對全部 44 個外掛與上游 `../Vencord/src/plugins/`，修正設定鍵一致性（`embedded/pages.rs` 改用 `meta.id`）、`pv-proxy` 補接 `run_rest_response`，並完成兩輪深度升級（`clearURLs`、`customCommands`、`textReplace`、`customRPC`、`fakeNitro`、`noReplyMention`、`onePingPerDM`、`anonymiseFileNames`、`autoDndWhilePlaying`、`noBlockedMessages`、`noProfileThemes`、`fakeProfileThemes`、`messageLogger`、`newGuildSettings`、`ignoreActivities`、`superReactionTweaks`、`customIdle`、`relationshipNotifier`、`copyUserURLs`、`viewRaw`、`viewIcons` 等），且 `embedded/pages.rs` 已支援 `Integer`（`[-]`/`[+]`）與 `String`（選擇膠囊 / `Edit`）設定渲染。
- [ ] **Plugins 持續擴充**：持續檢視其餘可於網路/Gateway 層直接運作的上游外掛 (`../Vencord/src/plugins/`)。
- [x] **跨版本韌性 / 簽章掃描基礎**：新增 `crates/pv-loader/src/sigscan.rs` 與 `detour::resolve_hook_target`，保留 O(1) RVA 快速路徑並支援 `.text` 唯一簽章 fallback（0 或 >1 筆皆 fail-closed），後續可依需求為各 hook target 補上實測唯一簽章。
- [x] 檢查 `local/beta-test/screen-settings-check2.png`：已確認透明效果來自使用者系統插件；同時於 `crates/pv-loader/src/ui.rs` `WM_CTLCOLORSTATIC` 補上 `SetTextColor(0x001E_1F22)` 與 `SetBkColor(BG_COLOR_REF)` 確保 `STATIC` 標籤清晰可讀。
- [ ] 補齊 access gate / net hook 的隔離動態測試方案（需使用者同意隔離帳號或 VM）。

## C. UI 精細還原（暫緩，待 B 完成後推進）
- [ ] 側邊欄位置（移至 `通知` 下方、`帳單` 上方）與對應圖示（齒輪/插頭/畫筆等）。
- [ ] `Plugins` 搜尋輸入框（`element_input_*` ABI 逆向）與 Tag 下拉篩選。
- [ ] Plugin 詳細設定 Modal 與更多 `Vencord` 分頁原生元件。
