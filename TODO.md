# TODO — PhoenixVencord 工作清單

> 持續更新的待辦清單，避免多輪對話後失焦。每完成一項就勾選並在 `HANDOFF.md` 記下證據；新發現的任務直接加進來。開始工作前先看這份清單與 `HANDOFF.md`。

最後更新：2026-12-19
> 進度同步：**嵌入式原生 GPUI 全 7 頁已實機驗證通過**（`4cdce38`：保留左側 `開發人員` 標籤、右上標題替換、7 頁卡片結構對齊上游 Vencord）；`cargo test --workspace --offline` 80 passed、`cargo build --release -p pv-loader --offline` exit 0。

## A. 嵌入式原生 GPUI 設定（目前主線）

### A1. 靜態研究與 RVA/ABI 取得（2.0.101652）
> 完整證據：`docs/technical/embedded-gpui-settings-2.0.101652.md`（可提交技術報告，索引 `docs/technical/README.md`）；逐步筆記與未知清單：`local/notes/embedded-ui-2.0.101652.md`（摘要見 `HANDOFF.md` §3.2）。
- [x] 從 `local/ida/phoenix-2.0.101652.i64` / `local/tools/scan_refs.py` 確認 `settings_label`（頁面名稱函式）位置與 ABI（`sub_148EA3206`，頁面名稱 switch 已對照）。
- [ ] 確認 `settings_visibility` guard 位置（page 24 可見性）。
- [x] 確認 `settings_section`（user settings 頁面渲染）函式 RVA、`page_offset`（`0x614`）、captures/arguments ABI（`sub_140128BB8`，6 args，`rcx=out`、`rdx=self`；case 0x11 → 空元素；carrier 用 page 17/0x11）。
- [x] 確認 `settings_sidebar_rows`：sidebar render RVA（`0x15341e`）、list call `0x140157393`（CFG slot `0x1594b6e78` → `jmp rax` thunk `0x152bbf390`）、row builder `0x1402a0592`、growth `0x14034f2f0`（只做 grow，inline copy）、selected/icon/payload offsets、entry size `0xa8`、vtable `0x14130bd410`、captures layout 0x60。
- [ ] 確認 `settings_sidebar_group`：category/heading constructor、separator tag、圖示 ID（已確認 item kind 2=heading / 7=divider，其餘待確認）。
- [ ] 確認 `settings_title`、`settings_header`、`settings_page_changed` 的 RVA/用途（title/header 已看過；page_changed 未定位）。
- [x] 確認 `SwitchRow` 建立/切換函式與 layout（已確認 len 0x258、labelled 0x1e8、on_change 0x240；`switch_new 0x14de9be1b`、`switch_label 0x149848c40`、`switch_desc 0x14d47f34d`、`switch_on_change 0x14005ca88`、`switch_into_any 0x1400b0811`）。
- [ ] 確認 GPUI element builders 與 layout offsets：`element_div`、`element_into_any`、`element_push_child`、`element_style`、`element_text`、`element_group`、`element_style_default/element_layout` 已反編譯；`element_click`、`element_id`、interactivity accessor、input 系列、`dismiss_build/register`、`app_notify`、`frame_schedule` 待確認。
- [x] 把以上確切 RVA/layout/ABI 寫入 `HANDOFF.md` 與 `local/notes/embedded-ui-2.0.101652.md`（含驗證方式與未知清單）。
- [ ] 檢查 `local/ida/` 舊腳本（`inspect_abi.py` 輸出缺失）並補齊需要的反編譯摘錄。

### A2. 設計（以 Vencord 原始設計為原型）
- [x] 撰寫可提交技術報告 `docs/technical/embedded-gpui-settings-2.0.101652.md`（建立 `docs/technical/` 與索引 README），整理 RVA/ABI/layout、實作狀態與必驗清單。
- [ ] 設計 `pv-loader` 內獨立 GPUI native 模組（例如 `embedded_ui.rs`）：狀態機、選取頁面、hook 安裝、fail-closed 檢查。（設計、stub/ABI 對照與常數已整理進 `docs/technical/embedded-gpui-settings-2.0.101652.md`；目前僅建立 `embedded.rs` 外殼與 `embedded/style.rs`，`cargo test -p pv-loader --offline` 6 passed）
- [x] 同步第二次唯讀參考閱讀結果至技術報告與 `local/notes/embedded-ui-2.0.101652.md`：row kind/donor 驗證、captures clone、wrapper vtable 與 8 表需求、push_grows、list hook/stub、settings_section entry/trampoline、click attach、switch on_change、frames/entity。
- [x] 實作 `embedded.rs`：stub bytes builders、VirtualAlloc near allocator、`settings_sidebar` list call hook、selection + wrapper vtables、`settings_section` detour/trampoline/post-hook（含 `holds_element`）、頁面 builder、click/switch handlers、redraw；所有 hook 前驗證 prologue/bytes，不符 fail closed。（已實作於 `embedded/{memory,stub,selection,sidebar,gpui,pages,section}.rs` 並接上 `lib.rs` `net-active`；尚未 live 驗證）
- [x] 側欄：在 User Settings sidebar 加入 `Vencord Settings` 段落（Vencord、Plugins、Themes、Updater、Cloud、Backup & Restore、Patch Helper），實機確認顯示與切換正常。
- [x] 點擊處理：自有 row vtable / click wrapper 與 GPUI `on_click_trampoline` / `on_switch_trampoline`，實機確認篩選鈕與 `Settings` 展開可觸發 `notify_redraw` 即時重繪（修正 `on_click_trampoline` 原本誤將 `event` 座標 float 當作 count 擋掉的問題）。
- [x] 頁面替換：hook `DeveloperPage::render` (`0x0e07_0dcd`) 與 `settings_title` (`0x08ea_3206`)，選取 Vencord 分頁時取代頁面與右上標題，並保留左側 `開發人員` 標籤（`encode_title_entry` 過濾 sidebar caller RVAs）。
- [x] Vencord 分頁：紫色 `Support the Project` 卡片、`Quick Actions` 卡片、`Settings` 開關區（`Block Discord Analytics`、`Allow Badge Tracking`）。
- [x] Plugins 分頁：`Plugin Management` 說明卡、`All`/`Enabled`/`Disabled` 篩選鈕、可即時切換/展開設定的 plugin 卡片（待補：搜尋欄與雙欄網格）。
- [x] Themes 分頁：`Local Themes` / `Online Themes` 子分頁、黃色 `Theme Performance` 警告卡、ManaTheme 預設鈕與清除/瀏覽按鈕（待補：QuickCSS 與 `.theme.css` 列表）。
- [x] Updater / Cloud / Patch Helper 分頁：對齊上游卡片分區結構。
- [x] Backup & Restore 分頁：黃色 `Warning` 卡片、`Settings Export contains:` 清單與匯入/匯出按鈕。
- [x] 動態 smoke test：已在 `local/` 複本實機確認全 7 個分頁渲染（`all7-1-vencord.png`..`all7-7-patch.png`）、頁內點擊重繪、無 crash。
- [ ] 不可選取/關閉/重開設定時保持狀態一致；多次開關不洩漏記憶體或重複 hook。
- [ ] 對照上游 `../Vencord/src/plugins/_core/settings.tsx` 與 `src/components/settings/tabs/` 定義頁面結構、卡片、開關、modal、搜尋/篩選。

### A3. 頁面實作
- [ ] Vencord 分頁：Support Project/Donations 卡片、Contributions、Quick Actions（Notification Log、Edit QuickCSS、Relaunch Discord、Open Settings Folder、View Source Code）與設定開關。
- [ ] Plugins 分頁：重啟/資訊卡、搜尋/狀態/標籤篩選、favorites 優先排序、每列兩張卡片、啟用開關、齒輪/資訊 modal（描述、標籤、作者、各外掛設定、favorite、連結）。
- [ ] Themes 分頁：本地主題清單、啟用/停用、編輯器與 CSS 檔案存取（接 `pv-core`）。
- [ ] Updater / Cloud / Backup & Restore / Patch Helper 頁面（依 Phoenix 實際可用能力取適用子集，並記錄與 Vencord 差異）。
- [ ] 所有設定變更實際寫回 `pv-core`/`pv-plugins` 並即時生效；外掛清單與 35 個外掛一致。
- [ ] 文字輸入/點擊/開關在原生 GPUI 的 ABI 正確；不可用時 fallback 到獨立 Win32 設定視窗。

### A4. 測試與驗證
- [x] 單元測試：layout/state/頁面模型/設定序號化（不需 Phoenix）；包含 call patch、abs jmp、stub bytes、near allocator、selection、captures 驗證、wrapper vtable、style writer。（`cargo test --workspace --offline` 80 passed）
- [ ] 動態 smoke test：只在 `local/` 複本啟動，確認 setting sidebar 出現 Vencord 條目、點擊後頁面切換、無 crash，日誌只在 `%LOCALAPPDATA%\DiscordPhoenix\`。
- [ ] 確認不影響生產安裝、不讀取憑證、無 `--start-minimized`。
- [ ] 執行 `cargo test --workspace --offline`、`cargo build --workspace --release --offline`，記錄實際輸出。
- [ ] 更新 `HANDOFF.md`/README/notes，commit/push，重建 Beta 套件與 zip。

## B. 其他待辦
- [ ] 檢查 `local/beta-test/screen-settings-check2.png`：Win32 設定視窗靜態標籤是否仍不可見，必要時修正。
- [ ] 補齊 access gate / net hook 的隔離動態測試方案（需使用者同意隔離帳號或 VM）。
- [ ] 持續移植剩餘 Vencord 外掛與 Themes/quick actions 行為。
