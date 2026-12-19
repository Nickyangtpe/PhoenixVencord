# TODO — PhoenixVencord 工作清單

> 持續更新的待辦清單，避免多輪對話後失焦。每完成一項就勾選並在 `HANDOFF.md` 記下證據；新發現的任務直接加進來。開始工作前先看這份清單與 `HANDOFF.md`。

最後更新：2026-12-19
> 進度同步（`55e2bd1`）：**嵌入式原生 GPUI 全 7 頁已實機驗證通過**（保留左側 `開發人員` 標籤、右上標題替換、頁內點擊即時重繪、依原版截圖完成 1:1 基礎布局與 `AddonCard` 雙欄網格）；`cargo test --workspace --offline` 80 passed、`cargo build --release -p pv-loader --offline` exit 0。**目前優先順序：先完善架構與功能（外掛深度、Themes 實檔掃描/QuickCSS、設定持久化、Beta zip 重打包），UI 細節精修排後。**

## A. 嵌入式原生 GPUI 設定（目前主線）

### A1. 靜態研究與 RVA/ABI 取得（2.0.101652）
> 完整證據：`docs/technical/embedded-gpui-settings-2.0.101652.md`（可提交技術報告，索引 `docs/technical/README.md`）；逐步筆記與未知清單：`local/notes/embedded-ui-2.0.101652.md`（摘要見 `HANDOFF.md` §3.2）。
- [x] 從 `local/ida/phoenix-2.0.101652.i64` / `local/tools/scan_refs.py` 確認 `settings_label`（頁面名稱函式）位置與 ABI（`sub_148EA3206`，頁面名稱 switch 已對照）。
- [ ] 確認 `settings_visibility` guard 位置（page 24 可見性）。
- [x] 確認 `settings_section`（user settings 頁面渲染）函式 RVA、`page_offset`（`0x614`）、captures/arguments ABI（`sub_140128BB8`，6 args，`rcx=out`、`rdx=self`；case 0x11 → 空元素；carrier 用 page 17/0x11）。
- [x] 確認 `settings_sidebar_rows`：sidebar render RVA（`0x15341e`）、list call `0x140157393`（CFG slot `0x1594b6e78` → `jmp rax` thunk `0x152bbf390`）、row builder `0x1402a0592`、growth `0x14034f2f0`（只做 grow，inline copy）、selected/icon/payload offsets、entry size `0xa8`、vtable `0x14130bd410`、captures layout 0x60。
- [ ] 確認 `settings_sidebar_group`：category/heading constructor、separator tag、圖示 ID（已確認 item kind 2=heading / 7=divider，其餘待確認）。
- [x] 確認 `settings_title`、`settings_header`、`settings_page_changed` 的 RVA/用途（`settings_title 0x08ea_3206` 與 `settings_header 0x07ec_4ef4` 已實作並實機驗證；`page_changed` 仍未定位）。
- [x] 確認 `SwitchRow` 建立/切換函式與 layout（已確認 len 0x258、labelled 0x1e8、on_change 0x240；`switch_new 0x14de9be1b`、`switch_label 0x149848c40`、`switch_desc 0x14d47f34d`、`switch_on_change 0x14005ca88`、`switch_into_any 0x1400b0811`）。
- [ ] 確認 GPUI element builders 與 layout offsets：`element_div`、`element_into_any`、`element_push_child`、`element_style`、`element_text`、`element_group`、`element_style_default/element_layout` 已反編譯；`element_click`、`element_id`、interactivity accessor、input 系列、`dismiss_build/register`、`app_notify`、`frame_schedule` 待確認。
- [x] 把以上確切 RVA/layout/ABI 寫入 `HANDOFF.md` 與 `local/notes/embedded-ui-2.0.101652.md`（含驗證方式與未知清單）。
- [ ] 檢查 `local/ida/` 舊腳本（`inspect_abi.py` 輸出缺失）並補齊需要的反編譯摘錄。

### A2. 設計（以 Vencord 原始設計為原型）
- [x] 撰寫可提交技術報告 `docs/technical/embedded-gpui-settings-2.0.101652.md`（建立 `docs/technical/` 與索引 README），整理 RVA/ABI/layout、實作狀態與必驗清單。
- [x] 設計 `pv-loader` 內獨立 GPUI native 模組（`crates/pv-loader/src/embedded/`）：狀態機、選取頁面、hook 安裝、fail-closed 檢查。
- [x] 同步第二次唯讀參考閱讀結果至技術報告與 `local/notes/embedded-ui-2.0.101652.md`：row kind/donor 驗證、captures clone、wrapper vtable 與 8 表需求、push_grows、list hook/stub、settings_section entry/trampoline、click attach、switch on_change、frames/entity。
- [x] 實作 `embedded.rs`：stub bytes builders、VirtualAlloc near allocator、`settings_sidebar` list call hook、selection + wrapper vtables、`settings_section` detour/trampoline/post-hook（含 `holds_element`）、頁面 builder、click/switch handlers、redraw；所有 hook 前驗證 prologue/bytes，不符 fail closed。（已實作於 `embedded/{memory,stub,selection,sidebar,gpui,pages,section}.rs` 並接上 `lib.rs` `net-active`，已在 `local/` 複本 live 驗證）
- [x] 側欄：在 User Settings sidebar 加入 `Vencord Settings` 段落（Vencord、Plugins、Themes、Updater、Cloud、Backup & Restore、Patch Helper），實機確認顯示與切換正常。
- [x] 點擊處理：自有 row vtable / click wrapper 與 GPUI `on_click_trampoline` / `on_switch_trampoline`，實機確認篩選鈕與 `Settings` 展開可觸發 `notify_redraw` 即時重繪（修正 `on_click_trampoline` 原本誤將 `event` 座標 float 當作 count 擋掉的問題）。
- [x] 頁面替換：hook `DeveloperPage::render` (`0x0e07_0dcd`) 與 `settings_title` (`0x08ea_3206`)，選取 Vencord 分頁時取代頁面與右上標題，並保留左側 `開發人員` 標籤（`encode_title_entry` 過濾 sidebar caller RVAs）。
- [x] Vencord 分頁：薰衣草粉 `Support the Project` 橫幅、`Quick Actions` 按鈕區、平面 `Settings` 開關區 + `Notifications` 區（已對齊 `pasted-image-2.png` 基礎版面）。
- [x] Plugins 分頁：深綠 `Plugin Management` 說明卡、`Show All`/`Show Enabled`/`Show Disabled` 篩選鈕、雙欄 `AddonCard` 網格（左名稱、右 `[Settings] [Toggle]`、下方說明）。
- [x] Themes 分頁：`Local Themes` / `Online Themes` 子分頁、深綠 `Theme Performance` 警告卡、`Find Themes` / `External Resources` / `Local Themes` 操作列與 ManaTheme 預設切換（待補：`.theme.css` 實檔列表與 QuickCSS 讀寫）。
- [x] Updater / Cloud / Patch Helper 分頁：對齊上游卡片分區結構。
- [x] Backup & Restore 分頁：深綠 `Warning` 卡片、`Settings Export contains:` 清單與匯入/匯出按鈕（待補：JSON 匯出/匯入實作）。
- [x] 動態 smoke test：已在 `local/` 複本實機確認全 7 個分頁渲染（`exact-1-vencord.png`..`exact-6-backup.png`、`addoncard-plugins.png`）、頁內點擊重繪、無 crash。
- [ ] 不可選取/關閉/重開設定時保持狀態一致；多次開關不洩漏記憶體或重複 hook。
- [ ] 對照上游 `../Vencord/src/plugins/_core/settings.tsx` 與 `src/components/settings/tabs/` 定義頁面結構、卡片、開關、modal、搜尋/篩選。

### A3. 頁面實作（功能串接優先，UI 細節精修列於 §C）
- [x] Vencord 分頁基礎版面與開關接線（`Quick Actions`、`Settings`、`Notifications` 基礎結構；待補 QuickCSS/開啟設定資料夾實際動作）。
- [x] Plugins 分頁基礎版面與開關/篩選接線（35 個外掛雙欄 `AddonCard`、啟用開關、展開設定；搜尋欄與 Modal 移至 §C）。
- [x] Themes 分頁：本地 `.theme.css` 目錄掃描、啟用/停用、QuickCSS 檔案存取（接 `pv-core`）。
- [x] Updater / Cloud / Backup & Restore / Patch Helper 頁面功能接線（已實作 Backup & Restore JSON 匯出/匯入；Cloud / Updater 基礎按鈕與狀態已接線）。
- [x] 所有設定變更實際寫回持久化設定檔（不只 `PV_CONFIG` env）並即時生效；外掛清單與 41 個外掛一致。
- [ ] 文字輸入/對話框 ABI（若 GPUI 原生不可用則持續保留獨立 Win32 設定視窗 fallback）。

### A4. 測試與驗證
- [x] 單元測試：layout/state/頁面模型/設定序號化（不需 Phoenix）；包含 call patch、abs jmp、stub bytes、near allocator、selection、captures 驗證、wrapper vtable、style writer、`.text` 唯一簽章掃描。（`cargo test --workspace --offline` 91 passed）
- [x] 動態 smoke test：已在 `local/` 複本實機確認全 7 個分頁渲染、頁內點擊重繪、無 crash，日誌只在 `%LOCALAPPDATA%\DiscordPhoenix\`。
- [x] 確認不影響生產安裝、不讀取憑證、無 `--start-minimized`。
- [x] 執行 `cargo test --workspace --offline`（91 passed）與 `cargo build --workspace --release --offline`（exit 0）。
- [x] 重建 Beta 套件與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（含最新 `pv_loader.dll`、`pv-launcher.exe`、`pv-inject.exe`）。

## B. 架構與功能主線（目前優先）
- [x] **設定持久化與熱重載閉環**：`config_file_path()` 在未設 `PV_CONFIG` 時自動回落至 `%LOCALAPPDATA%\PhoenixVencord\config.toml` 並建立目錄；切換主題/預設時補上 `refresh_theme_overlay_from_host()`（修正先前只設 `THEME_DIRTY` 未重建 overlay 的 bug）。
- [x] **Themes 實檔掃描與套用**：實作 `list_local_themes()`（掃描 `themes/*.theme.css`）、`ensure_quickcss_file()`、`reload_quickcss()`，並接上嵌入式 `Themes` 分頁按鈕（單擊切換啟用/停用並立即刷新 overlay）。
- [x] **Backup & Restore 實作**：`pv-core` 新增 `Config::from_json` / `to_json_pretty`；`pv-loader` 實作 `export_settings_json()` / `import_settings_json()`（`vencord-backup.json`），已接上嵌入式按鈕並附單元測試。
- [x] **Quick Actions 實際接線**：`Open Settings Folder`、`Open Themes Folder`、`Edit QuickCSS` 透過 `explorer` 開啟實際路徑。
- [x] **Plugins 行為稽核與原版對齊（41/41）**：已逐一比對全部 41 個外掛與上游 `../Vencord/src/plugins/`，修正設定鍵一致性（`embedded/pages.rs` 改用 `meta.id`）、`pv-proxy` 補接 `run_rest_response`，並完成兩輪深度升級（`clearURLs`、`customCommands`、`textReplace`、`customRPC`、`fakeNitro`、`noReplyMention`、`onePingPerDM`、`anonymiseFileNames`、`autoDndWhilePlaying`、`noBlockedMessages`、`noProfileThemes`、`fakeProfileThemes`、`messageLogger`、`newGuildSettings`、`ignoreActivities`、`superReactionTweaks`、`customIdle`、`relationshipNotifier` 等），且 `embedded/pages.rs` 已支援 `Integer`（`[-]`/`[+]`）與 `String`（選擇膠囊 / `Edit`）設定渲染。
- [ ] **Plugins 持續擴充**：持續檢視其餘可於網路/Gateway 層直接運作的上游外掛 (`../Vencord/src/plugins/`)。
- [x] **跨版本韌性 / 簽章掃描基礎**：新增 `crates/pv-loader/src/sigscan.rs` 與 `detour::resolve_hook_target`，保留 O(1) RVA 快速路徑並支援 `.text` 唯一簽章 fallback（0 或 >1 筆皆 fail-closed），後續可依需求為各 hook target 補上實測唯一簽章。
- [x] 檢查 `local/beta-test/screen-settings-check2.png`：已確認透明效果來自使用者系統插件；同時於 `crates/pv-loader/src/ui.rs` `WM_CTLCOLORSTATIC` 補上 `SetTextColor(0x001E_1F22)` 與 `SetBkColor(BG_COLOR_REF)` 確保 `STATIC` 標籤清晰可讀。
- [ ] 補齊 access gate / net hook 的隔離動態測試方案（需使用者同意隔離帳號或 VM）。

## C. UI 精細還原（暫緩，待 B 完成後推進）
- [ ] 側邊欄位置（移至 `通知` 下方、`帳單` 上方）與對應圖示（齒輪/插頭/畫筆等）。
- [ ] `Plugins` 搜尋輸入框（`element_input_*` ABI 逆向）與 Tag 下拉篩選。
- [ ] Plugin 詳細設定 Modal 與更多 `Vencord` 分頁原生元件。
