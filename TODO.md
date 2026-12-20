# TODO — PhoenixVencord 工作清單

> 持續更新的待辦清單，避免多輪對話後失焦。每完成一項就勾選並在 `HANDOFF.md` 記下證據；新發現的任務直接加進來。開始工作前先看這份清單與 `HANDOFF.md`。

最後更新：2026-12-20
> 進度同步（最新，2026-12-20）：**Plugins 分頁改用原生 GPUI `Svg` 向量圖標並對齊截圖**
> - 於 `build.rs`、`gpui.rs`、`pages.rs` 實作 `Builders::icon`，將 `Settings.svg`、`CircleInformation.svg`、`Star.svg`、`ChevronSmallRight.svg`、`ChevronSmallDown.svg`、`CheckmarkSmallBold.svg` 直接接上 Discord 原生向量圖標，並對齊卡片高度與排版細節。
> - 驗證：`cargo test --workspace --offline` = **153 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已更新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`。
>
> 進度同步（前一波，2026-12-20）：**Plugins 分頁字重、卡片高度對齊與細節對齊上游示範圖**
> - 於 `crates/pv-loader/src/embedded/style.rs` 新增 `FONT_WEIGHT`（offset `0x30`）支援，為 `pages.rs` 標題與卡片名稱補上 `WEIGHT_BOLD` / `WEIGHT_SEMIBOLD`。
> - 卡片簡介改以 `truncate_card_desc` 截斷至固定 2 行 `36px`（對齊 `AddonCard.css` 的 `line-clamp: 2` 且不觸發巢狀 clip），搜尋框與右側下拉標籤改回上游純文字（`Search for a plugin...`、`Filter by Tags ▾`），`info_btn` 改用 `ⓘ`/`⚙`，底色調深至 `#1a1b1f`。
> - 驗證：`cargo test --workspace --offline` = **153 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已更新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`。
>
> 進度同步（前一波，2026-12-20）：**修正 GPUI 設定頁區塊白色閃爍與 `ElementId` 衝突**
> - 於 `crates/pv-loader/src/embedded/gpui.rs` 新增 `unique_click_element_id(key, prefix)` 消除 `info_btn`／`switch_only` 與彈窗/主題按鈕的 `ElementId` 衝突，並補單元測試；於 `pages.rs` 與 `modal.rs` 移除 132+ 層冗餘巢狀 `clip` 與必要插件 `opacity: 0.6`（改用 `BG_CARD_ALT` / `TEXT_MUTED`）；並為 `build_page` 根捲動容器補上實色底 `BG_SURFACE`。
> - 驗證：`cargo test --workspace --offline` = **153 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已刷新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,497,178 bytes）。
>
> 進度同步（前一波，2026-12-20）：**直接翻譯移植上游 Vencord `Plugins` 分頁 + 獨立浮動 `PluginModal` + 下拉式 `Select` 篩選**
> - 在 `crates/pv-loader/src/embedded/pages.rs` 對齊 Discord 暗色主題 CSS 變數色票、移除網格內展開改為真正的 620px 浮動 `PluginModal`（含 `★ Favorite` 持久化、`Source`、`×`、可捲動 `Settings` 與 `plugin_actions()`）、新增下拉式 `Select`（`All` / `Favorites` / `Enabled` / `Disabled`）、字母排序＋收藏置頂、末列半寬佔位與固定 `height: 36px` 描述區。
> - 驗證：`cargo test --workspace --offline` = **152 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已刷新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,495,305 bytes）。
>
> 進度同步（前一波，2026-12-20）：**直接對照上游 Vencord 源碼還原 `Plugins` 分頁介面範例**
> - 參考 `../Vencord/src/components/settings/tabs/plugins/{index.tsx,styles.css,UIElements.tsx,PluginCard.tsx,PluginModal.css}` 與 `AddonCard.{tsx,css}` / `Card.{tsx,css}`，重構 `crates/pv-loader/src/embedded/pages.rs` 的 `build_plugins_tab`：
>   - `ReloadRequiredCard`（中性預設／`restartNeeded` 警告卡片）、`UIElementsButton` 卡片、40px 搜尋框 + 兩欄 `Filters` 列、`Plugins` / `Required Plugins` 兩欄分區（`gap: 16px`、固定 `24×24` `⚙`/`i` 按鈕、`min_height: 36px` 描述對齊、必要插件 `opacity: 0.6` 且鎖定開關）、展開後顯示 `Source` 標籤與完整設定／按鈕。
> - 驗證：`cargo test --workspace --offline` = **152 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已刷新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,488,513 bytes）。
>
> 進度同步（前一波，2026-12-20）：**修正嵌入式 GPUI 設定介面（上下滑動、浮動彈窗、重開設定重設高亮、按鈕／開關與版面）**
> - `sidebar.rs`：偵測 client 目前選中非 `CARRIER (17)` 頁面時自動 `SELECTION.select(None)`，修復重開設定後舊的 Vencord 側欄項目仍維持高亮的問題。
> - `style.rs`：修復 `POSITION` 寫入檢查 `NO_POSITION=2`（原誤用 `NO_ENUM=0xff`），讓 `inset` 絕對定位可生效。
> - `gpui.rs` / `pages.rs` / `modal.rs`：新增 `div_scroll_box` 並套用至頁面根容器與彈窗內文，`modal_overlay` 改用 `inset: 0` 浮動置中覆蓋；修復 `Enable Custom CSS` 與多個原本誤接 `KEY_QUICK_LOG` / `KEY_QUICK_WIN32_UI` 的按鈕／開關；補齊分隔線、移除底部巨型 Status 卡片、修正 Plugins 兩欄溢出、動態顯示 `build::current()` 版本與實際 RVAs。
> - 驗證：`cargo test --workspace --offline` = **152 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已刷新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,484,513 bytes）。
>
> 進度同步（前一波，2026-12-20）：**`message_logger.rs` 升級為 1:1 Vencord 完整範例（設定介面／分頁 `HistoryModal`／右鍵選單／完整 Gateway 邏輯）**
> - `pv-core` 新增 `PluginAction`、`setting_choice_labels`、`setting_restart_needed`、`plugin_actions`/`on_plugin_action`、`ModalTab`/`ModalDef::tabs` 與 `HostState::run_plugin_action`。
> - `pv-loader/src/embedded/{modal,pages}.rs` 實作分頁 `HistoryModal`（預設最新分頁、disabled 分頁）、選項顯示標籤與預設高亮、`Restart needed` 標示、及外掛互動按鈕列。
> - `crates/pv-plugins/src/message_logger.rs` 完整對齊 Vencord `messageLogger`（11 項設定、分類 `parent_id`/`ignoreGuilds` 追蹤、`normalize_nonce`、多段 `editHistory`、已刪除附件 `deleted: true`、`build_history_modal`、設定頁互動按鈕與右鍵選單）。
> - 驗證：`cargo test --workspace --offline` = **151 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已刷新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,481,476 bytes）。
>
> 進度同步（前一波，2026-12-20）：**對照上游 `../Vencord/src/plugins/` 審計全部 44 個外掛並修正邏輯／預設值／選項**
> - 逐一比對全部 44 個內建外掛與上游原始碼（`customCommands` 無上游目錄；其餘 43 個均已核對），修正 12 個檔案：`copy_user_urls`（`<url>`）、`anonymise_file_names`（隨機字元集）、`custom_idle`（`idleTimeout=10`、`remainInIdle=true`）、`custom_rpc`（新增 `"time"` 模式）、`fake_nitro`（`emojiSize`/`stickerSize` 上限 1024）、`ignore_activities`（`Whitelist` 預設＋空清單保留活動）、`message_logger`（`logDeletedAttachments=true`）、`new_guild_settings`（`showAllChannels=true`）、`no_server_emojis`（`shownEmojis` 選項）、`super_reaction_tweaks`（`superReactionPlayingLimit` 範圍 `0..=100` step `5`）、`view_icons`（`format`/`imgSize` 選項）、`view_raw`（`messageContextMenu=false`）。
> - 驗證：`cargo test --workspace --offline` = **149 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已刷新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,395,954 bytes）。
>
> 進度同步（前一波，2026-12-20）：**修正 `2.0.101989` 點選 Vencord 側欄顯示開發者設定頁的問題**
> - 原因：`PROFILE_101989.rva_developer_render` 原設為 `None`，但 `2.0.101989` 的 `settings_section` `case 17` 仍走獨立 view 渲染（`DeveloperPage::render` = `RVA 0x077c_5729`）。
> - 修正：在 `crates/pv-loader/src/build.rs` 填入 `rva_developer_render: Some(0x077c_5729)`；已重建 `local/PhoenixVencord-Beta/pv_loader.dll`（1,575,424 bytes）與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,395,262 bytes）。
> - 驗證：`cargo test --workspace --offline` = **148 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0。
>
> 進度同步（前一波，2026-12-20）：**`2.0.101989` 嵌入式 GPUI 設定／右鍵選單／網路與主題 observer 移植完成**
> 1. 新增 `crates/pv-loader/src/build.rs` 版本分派（`PROFILE_101652` + `PROFILE_101989`，以 PE `TimeDateStamp` + `SizeOfImage` 辨識並 fail-closed），更新 `embedded/{sidebar,section,gpui,stub,context_menu}.rs` 與 `lib.rs`。
> 2. 靜態確認 `2.0.101989` 全 13 個 hook prologue 位元組（13/13 `ok=True`）及 HTTP request／`ManaTheme`／`MenuItem` 結構偏移；技術報告寫入 `docs/technical/embedded-gpui-settings-2.0.101989.md`。
> 3. 驗證通過：`cargo test --workspace --offline` = **148 passed, 0 failed, 1 ignored**（0 warnings）；`cargo build --workspace --release --offline` exit 0；`local/e2e-auto-inject/run-auto-inject-e2e.ps1` = `ALL AUTO-INJECT E2E CHECKS PASSED`。
> 4. 已更新 `local/PhoenixVencord-Beta/`（`pv_loader.dll` 1,575,424 bytes）與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,395,262 bytes）。待使用者重裝後實測 `2.0.101989` 活體執行。
>
> 進度同步（前一波，2026-12-20）：**GUI `Install` 與 `Install (Installed)` 合併、發布檔移出 repo 根目錄**
> 1. **GUI 合併**：`crates/pv-launcher/src/gui.rs` 移除 `Install (Installed)` 按鈕與舊 `Install / Update` 分支，只保留單一 `Install`；安裝資料夾欄位改為唯讀 `%LOCALAPPDATA%\PhoenixVencord`，按下後以 worker thread 呼叫 `install_installed_edition`（安裝／更新二進位、`pv-edition.txt`、捷徑、Discord 預設 Phoenix、`pv-shim` 自動注入）。Launch／Open folder／Uninstall 均以 Installed 目錄為準。
> 2. **CLI 與測試隔離**：`pv-launcher install [exe]` 與 `setup [exe]` 皆安裝 Installed 版；`install-portable [dest] [exe]` 保留為開發／隔離用。`uninstall_bundle` 抽出 `uninstall_bundle_with_shortcuts` 並支援 `PV_SKIP_SHORTCUTS=1`，單元測試與隔離 e2e 不再碰真實桌面／開始功能表捷徑。
> 3. **發布檔移出根目錄**：刪除 repo 根目錄的 `pv-inject.exe`、`pv-launcher.exe`、`pv-proxy.exe`、`pv-shim.exe`、`config.toml`、`Launch-PhoenixVencord.cmd`、`pv-loader.log` 與空 `PhoenixVencord-Beta/`；封裝只保留在 gitignore 的 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`。本機根目錄 `pv_loader.dll` 因正被執行中的正式 Discord 行程載入而無法刪除（依安全規則不終止行程），關閉 Discord 後可移除。
> 4. **文件與封裝**：更新 `README.md`、`TODO.md`、`HANDOFF.md`、`docs/technical/{auto-inject,official-phoenix-downloader,access-gate-bypass}.md`、`local/PhoenixVencord-Beta/README-BETA.txt`；重建 `local/PhoenixVencord-Beta/` 五個二進位與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（2,724,923 bytes，SHA-256 `e977ed81a093a4b443d5bd5a41b7b7ae95f96b2f8cb9410628972bcedf720334`）。
> 5. **測試**：`cargo test --workspace --offline` = **138 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；`local/e2e-auto-inject/run-auto-inject-e2e.ps1` exit 0（`ALL AUTO-INJECT E2E CHECKS PASSED`）。
>
> 進度同步（前一波，2026-12-19）：**正常開啟 Discord 自動注入（`pv-shim` 檔案替換＋備份、無常駐、不碰 registry）、單元＋隔離端到端測試通過**
> 1. **需求**：使用者要求直接正常開啟 Discord（不經 PhoenixVencord 捷徑）也要在 Phoenix 發行版自動注入；不要常駐背景、不要碰 registry，允許 Patch 但要有備份／還原或改檔案成自己的啟動器。
> 2. **設計**：新增 `crates/pv-shim`（Windows GUI subsystem `pv-shim.exe`，標記 `PHOENIXVENCORD_AUTO_INJECT_SHIM_V1`）。安裝版由 `install_installed_edition`／Installed `install`／GUI `Install (Installed)`／`Install / Update` 呼叫 `pv_shim::install_auto_inject`：備份 `%LOCALAPPDATA%\Discord\Discord.exe` 為 `Discord.exe.pv-backup`，原子替換 root 為 shim，寫入 `%LOCALAPPDATA%\PhoenixVencord\auto-inject.json`（scheme 1、官方／shim SHA-256 與大小）。
> 3. **Shim 執行行為**：一般啟動或 `--processStart Discord.exe [--process-start-args ...]` 且 `launcher_settings.toml` 唯一 `distribution = "phoenix"` 時，以 bundle 的 `pv-inject.exe` 注入最新官方 `phoenix-*\Discord.exe`（數字版本比較），環境變數 `PV_MODE=net-active`、`PV_CONFIG`、`PV_LOG`，基礎參數 `--multi-instance --no-store --secrets file`；過濾 `--start-minimized`。管理旗標（`--install`/`--uninstall`/`--download`/`--update`/`--check`/`--checkForUpdate`/`--updateSelf`/`--createShortcut`/`--removeShortcut`/`--releasify`/`--processStartAndWait`）、其他目標、未知參數或非 Phoenix distribution 則以 `CreateProcessW` 委派備份官方 launcher（不等待）。注入失敗寫 `pv-shim.log` 並 fallback 官方備份，備份缺失則直接啟動最新 Phoenix（未注入）。
> 4. **還原與修復**：`uninstall_auto_inject` 在 root 仍是 shim 或不存在時以備份還原官方 `Discord.exe`、刪除備份與狀態；若 root 已被較新官方更新取代則保留新官方 root 只清過期備份／狀態；備份雜湊不符或無法還原時中止解除安裝並保留 bundle 檔案。缺備份時嘗試由最新 `app-*\updater_launcher.exe`（唯讀觀察與官方 root launcher 相同）修復。
> 5. **Launcher 整合**：`install_bundle` 複製 `pv-shim.exe`（共 6 檔）；`uninstall_bundle` 先還原官方 root 再移除 `pv-shim.exe`／`auto-inject.json` 等；`status`／`discover`／GUI 初始狀態顯示 `Auto-inject (normal Discord.exe launch): …`；`discover_phoenix_under` 改為數字版本排序（修正純字串排序會讓 `2.0.99999` 排在 `2.0.101652` 之後的問題，測試新增 `2.0.99999` vs `2.0.101652`）。
> 6. **測試**：`cargo test --workspace --offline` = **138 passed, 0 failed, 1 ignored**（9 pv-core + 2 pv-inject + 21 pv-launcher + 32 pv-loader + 60 pv-plugins + 4 pv-proxy + 10 pv-shim）；`cargo build --workspace --release --offline` exit 0。`local/e2e-auto-inject/run-auto-inject-e2e.ps1` exit 0：`ALL AUTO-INJECT E2E CHECKS PASSED`（一般啟動注入最新 Phoenix／base args／env、`--processStart` 與過濾 `--start-minimized`、非 Phoenix 與 `--update` 委派、注入失敗 fallback＋log、官方更新覆寫後重裝、解除安裝還原、缺備份直接 fallback、正式 root hash 不變）。
> 7. **文件與封裝**：新增 `docs/technical/auto-inject.md` 與索引；更新 `README.md`、`TODO.md`、`HANDOFF.md`、`local/PhoenixVencord-Beta/README-BETA.txt`；重建 Beta 目錄與 zip（加入 `pv-shim.exe` 與最新 `pv-launcher.exe`）。
> 8. **未驗證**：代理未在正式安裝部署 shim 或啟動正式 Discord；既有 Installed 版需使用者以新封裝重跑 `pv-launcher.exe setup`／GUI `Install (Installed)` 才會部署 `pv-shim.exe`、新 `pv_loader.dll` 與自動注入；官方更新是否覆寫 root／清除備份、重導向 `%LOCALAPPDATA%` 行為仍屬未知；2.0.101989 blocked 帳號的 mapper patch 效果仍待使用者重啟或隔離 Windows 帳戶／VM 驗證。
>
> 進度同步（前一波，2026-12-19）：**重啟仍見 No Access 修正（ClientAccessGate mapper patch）、`pv-launcher launch` 重啟安全啟動路徑、Known Folder 捷徑**
> 1. **2.0.101989 重啟仍 No Access 根因**：使用者回報後唯讀檢查正式 `pv-loader.log` 確認兩個 evaluator 已修補為 `B0 01 C3`、`mode=net-active`，但 route handler 由 `ClientAccessGate` 元件位元組映射決定。靜態分析定位 leaf mapper `0x1508c419d`（原始 bytes `80 f9 ff 0f b6 c9 b8 02 00 00 00 0f 45 c1 c3`，全 `.text` 唯一命中、唯一 caller `0x146752658`，位於 `0x146752590`）。
> 2. **Mapper patch**：`crates/pv-loader/src/access_gate.rs` 新增 `GATE_MAPPER_PATTERN`、`RETURN_NO_GATE`、`locate_gate_mapper()`（缺簽章或 >1 命中 fail-closed）、`apply_gate_mapper_bypass()`（先驗 15 bytes 再寫 6 bytes `B8 02 00 00 00 C3`，不覆寫 leaf 尾端）；`lib.rs::install_gate_bypass()` 在非 legacy 路徑先嘗試 evaluator 後嘗試 mapper，以 mapper 成功為新版成功條件。`0x146752590` 的 7 個 caller 都只判斷 `al == 2` 是否跳過 gate 分支（route handler 回傳 2 時走 `0x1467dc266` normal page）。
> 3. **重啟啟動路徑**：`Launch-PhoenixVencord.cmd` 改為設定 `PV_MODE=net-active`、`PV_CONFIG`、`PV_LOG`、`PV_PHOENIX` 後執行 `"%~dp0pv-launcher.exe" launch %*`；`pv-launcher launch` 每次重新探索最新官方 `%LOCALAPPDATA%\Discord\phoenix-*\Discord.exe`，找不到才用 `PV_PHOENIX` 後備，再以 `pv-inject.exe --multi-instance --no-store --secrets file` 注入 `pv_loader.dll`。
> 4. **捷徑**：`shortcut_paths()` 改用 `SHGetKnownFolderPath`（`FOLDERID_Desktop`／`FOLDERID_Programs`，`shell32`／`ole32` FFI），失敗才退回環境變數，並去重。
> 5. **測試**：`cargo test --workspace --offline` = **127 passed, 0 failed, 1 ignored**（9 pv-core + 2 pv-inject + 20 pv-launcher + 32 pv-loader + 60 pv-plugins + 4 pv-proxy）；`cargo build --workspace --release --offline` exit 0。新增 `access_gate.rs` mapper 2 測試與 `pv-launcher` launch 測試。
> 6. **文件與封裝**：`docs/technical/access-gate-bypass.md` §3.6 與 `README.md` 更新；`local/PhoenixVencord-Beta/` 更新四個 release 二進位（`pv_loader.dll` 1,571,328 bytes `fcb416ac...`、`pv-launcher.exe` 1,243,648 bytes `bc8661ba...`、`pv-inject.exe` 174,080 bytes `6d375748...`、`pv-proxy.exe` 2,777,600 bytes `1cd07f04...`）與 `README-BETA.txt`，重建 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（2,541,189 bytes，SHA-256 `7a156f4d6bcb49b5207143351ebe0d470afc45655de7ab142748c2542bc9ad6b`）。
> 7. **未驗證**：正式安裝的 `pv_loader.dll` 仍是舊版（無 mapper patch）；依安全規則代理不更新正式安裝，需使用者以新封裝重跑 `setup`／GUI `Install (Installed)` 並從 PhoenixVencord 捷徑重啟；更新後在真實 blocked 帳號的動態效果仍需隔離帳號／VM 或使用者重啟驗證。
>
> 進度同步（前一波，2026-12-19）：**官方 Phoenix 自動下載器完成、隔離端到端測試通過、文件與 Beta 套件同步到最新**
> 1. **官方下載器**：新增 `crates/pv-launcher/src/phoenix_download.rs`：抓取官方 manifest → 下載 `full.distro` → 驗證 SHA-256（`download-app/<sha256>` 快取、`.part` Range 續傳、失敗重試一次）→ `brotli-decompressor` 解壓（`DMTBR001` metadata meta-block 由標準 Brotli 解碼器跳過）→ ustar TAR `delta_manifest.json` 逐檔驗證（只接受 `New`、嚴格路徑與型別限制、內容 SHA-256）→ 原子安裝到 `%LOCALAPPDATA%\Discord\phoenix-<version>\` → 更新 `install-state/phoenix.toml` 的 `next`（`.pv-backup`）。
> 2. **整合**：`resolve_phoenix_for_install_in`（CLI `install`／`setup`）與 GUI 的 `Install`／`Install (Installed)`；明確 `<exe>` 只驗證不下載，省略時重用既有安裝，全都沒有才下載；GUI 改用背景執行緒 + `PostMessageW`（`WM_APP_STATUS`／`WM_APP_DONE`）避免凍結。
> 3. **依賴與授權**：`serde_json`、`sha2`、`brotli-decompressor` 加入 `crates/pv-launcher/Cargo.toml`，`Cargo.lock` 離線更新，`licenses/README.md` 新增 crate 授權表。
> 4. **測試與報告**：`crates/pv-launcher/tests/fixtures/` 9 個合成 `.distro` fixtures；`cargo test -p pv-launcher --offline` 19 passed（1 ignored）；`cargo test --workspace --offline` **124 passed, 0 failed, 1 ignored**；release build exit 0；live manifest 測試 1 passed。技術報告：`docs/technical/official-phoenix-downloader.md`。
> 5. **隔離端到端測試（2026-12-19 使用者「開始測試」後）**：在 `local/e2e-official-download/` 覆寫 `LOCALAPPDATA`／`APPDATA`／`USERPROFILE` 完成官方 `full.distro` 下載安裝：231,400,509 bytes、約 6.1 秒、SHA-256 驗證通過、解壓 26/26、獨立重算 26 檔 SHA-256 全吻合（0 缺少／0 多餘）、安裝樹 748,417,821 bytes、`Discord.exe` SHA-256 一致、`install-state/phoenix.toml` = `next = "2.0.101989"`、無 `.pv-staging-*` 殘留、TAR 27 member 全為 regular file／mode `0000644`／magic `ustar  \0`／尾端 1024 bytes 零；重複 `install` 重用既有安裝不下載；`setup` 安裝 Installed 版（6 檔案、`pv-edition.txt=installed`）、建立隔離捷徑、設定 `distribution = "phoenix"`；正式 `%LOCALAPPDATA%\Discord\` 測試前後 3415 files / 2,157,989,468 bytes / 最新 mtime 完全不變。相關原始清單：`local/notes/full_distro_tar_members.txt`。
> 6. **文件與封裝同步**：`README.md`、`TODO.md`、`HANDOFF.md`、`docs/technical/README.md`、`docs/technical/official-phoenix-downloader.md` 已同步到最新；`local/PhoenixVencord-Beta/` 更新最新 `pv-launcher.exe`（1,225,728 bytes，SHA-256 與 `target/release/pv-launcher.exe` 相同：`a5d117fc9e0d9c51...`）與 `README-BETA.txt`，重建 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（2,532,730 bytes，SHA-256 `f902d250fc4fb0b37bdde46533b6b61aa112133a72ab47f1ed64ad14498bf8d9`；排除 `pv-loader.log` 與含本機測試路徑的舊 `Launch-PhoenixVencord.cmd`，該檔由 Install/Update 自動產生）。
> 7. **未完成／未知**：未啟動隔離下載的 `Discord.exe`（Known Folder API 可能指向正式資料），官方啟動器辨識與 `installer.db` 記錄需求仍待驗證；GUI 完整下載安裝流程尚未實機點擊。
>
> 進度同步（前一波，`31bb394` 後）：**跨版本 access-gate bypass、Portable/Installed Launcher、既有 Phoenix 安裝支援、預設 Phoenix、解除安裝與授權／README 整理**
> 1. **跨版本 access-gate bypass**：新增 `crates/pv-loader/src/access_gate.rs`，對 2.0.101652 保留 `ClientAccessGate` reader `RVA 0x757ce62` → `B0 02 C3`；對 2.0.101989 依 Vendicated/DiscordPhoenixPatcher 行為規則以 Rust 重寫 experiment-slot / RIP-reference / `.pdata`（含 chained unwind、tiny-leaf `0xcc` fallback）定位 evaluator 並以 `B0 01 C3` 修補，整合進 `PV_MODE=net-active` 與 legacy 模式，fail-closed 並加合成 PE 單元測試 4 個。
>    - 靜態結果（2.0.101989）：slot-ref evaluators `0x15085bd71`、`0x1508c426c`；實際 blocked 帳號動態效果尚未驗證（需隔離帳號／VM）。
> 2. **Launcher 分移動版（Portable）與安裝版（Installed）**：`crates/pv-launcher/src/main.rs` 新增 `Edition`、`pv-edition.txt` 標記、`setup`、`set-default`；Portable 在原資料夾運作，Installed 安裝到 `%LOCALAPPDATA%\PhoenixVencord`、建立捷徑並設定 Discord 預設 Phoenix；GUI 同步更新。
> 3. **使用既有 Phoenix 安裝**：`pv-launcher` 與 `pv-inject` 產品模式接受 `%LOCALAPPDATA%\Discord\phoenix-*\Discord.exe` 原路徑，不重新下載、不動 Phoenix 本體；保留 `local/` 隔離檢查供開發測試。
> 4. **讓 Discord 預設使用 Phoenix**：`ensure_default_phoenix()` 修改 `launcher_settings.toml` 的 `distribution = "phoenix"`，先備份 `.pv-backup`、保留其他設定、重複 `distribution` fail-closed、冪等；只在 temp fixture 測試，未修改正式安裝設定。
> 5. **解除安裝只移除 PhoenixVencord 檔案**：保留 `config.toml`、Phoenix 安裝與 Discord 設定；已加測試。
> 6. **文件與授權**：新增 `licenses/` 專門資料夾與 `licenses/README.md`（Vencord、PhoeCord、Sunbird、Ashcord、cinder、phoenix-themes；記載 DiscordPhoenixPatcher 無 LICENSE、僅行為參考）；完整重整 `README.md` 並加入「引用內容總表（主要引用了什麼）」；更新 `HANDOFF.md`。
> 7. `cargo test --workspace --offline` **110 passed（0 failed）**；`cargo build --workspace --release --offline` 成功；封裝資訊見 HANDOFF。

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
- [x] 單元測試：layout/state/頁面模型/設定序號化（不需 Phoenix）；包含 call patch、abs jmp、stub bytes、near allocator、selection、captures 驗證、wrapper vtable、style writer、`.text` 唯一簽章掃描。（最新 `cargo test --workspace --offline` = 138 passed, 0 failed, 1 ignored）
- [x] 動態 smoke test：已在 `local/` 複本實機確認全 7 個分頁渲染、頁內點擊重繪、無 crash，日誌只在 `%LOCALAPPDATA%\DiscordPhoenix\`。
- [x] 確認不影響生產安裝、不讀取憑證、無 `--start-minimized`。
- [x] 執行 `cargo test --workspace --offline`（最新 138 passed, 0 failed, 1 ignored）與 `cargo build --workspace --release --offline`（exit 0）。
- [x] 重建 Beta 套件與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（2026-12-19 最新重建資訊見 HANDOFF 最新區塊；含 `pv-launcher.exe`、`pv-shim.exe`、`pv_loader.dll`、`pv-inject.exe`、`pv-proxy.exe`、更新後 `README-BETA.txt`；排除測試 log 與舊 `Launch-PhoenixVencord.cmd`）。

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
- [ ] **2.0.101989 原生 hook 移植**：將嵌入式 GPUI 設定、右鍵選單、網路 hook 的 2.0.101652 RVA 對應到新版本或補上跨版本定位器（目前 access-gate 已支援跨版本；其他 hook 仍以 2.0.101652 動態驗證）。

## C. UI 精細還原（暫緩，待 B 完成後推進）
- [ ] 側邊欄位置（移至 `通知` 下方、`帳單` 上方）與對應圖示（齒輪/插頭/畫筆等）。
- [ ] `Plugins` 搜尋輸入框（`element_input_*` ABI 逆向）與 Tag 下拉篩選。
- [ ] Plugin 詳細設定 Modal 與更多 `Vencord` 分頁原生元件。

## D. 本輪新增：Access-gate、Launcher 雙版本、安裝／解除安裝與文件（已完成）
### D1. 跨版本 Access-gate Bypass
- [x] 新增 `crates/pv-loader/src/access_gate.rs`：9 個 Phoenix app-access experiment 名稱、`.rdata` 字串搜尋、非可執行資料 section 的 8-byte 對齊 slot 掃描、前置 slice 候選（`-2*width`、`-4*width`，`0<len<=256`、inline data pointer）、一層指標表追蹤。
- [x] x64 RIP-relative 參考掃描（opcode `0x8b`/`0x8d`、prefix `0x48`/`0x4c`、`modrm & 0xc7 == 5`）與 `.pdata` function lookup（`primaryX64` chained unwind、循環偵測、tiny-leaf `0xcc` padding fallback）。
- [x] 每個唯一 evaluator 入口寫入 `B0 01 C3`（`Some(true)`）；至少需存在 1 個 experiment 與 1 個 evaluator，否則 fail-closed；拒絕可疑 `0x00`/`0xcc` 入口。
- [x] 保留 2.0.101652 legacy 路徑：`ClientAccessGate` reader `RVA 0x757ce62` → `B0 02 C3`；`PV_MODE=net-active` 整合兩種版本，錯誤只記錄 log 不 panic。
- [x] 單元測試 6 個：合成 PE 的 slot + 指標表定位、x64 chained unwind 追蹤、無 experiment fail-closed、evaluator patch 驗證、唯一 gate mapper patch（`B8 02 00 00 00 C3`，leaf 尾端不覆寫）、mapper 缺少或重複時 fail-closed。
- [x] 2026-12-19 追加：2.0.101989 重啟仍 No Access → 定位 `ClientAccessGate` leaf mapper `0x1508c419d`，`apply_gate_mapper_bypass()` 改寫為 `mov eax, 2; ret`；`install_gate_bypass()` 在 experiment 路徑先嘗試 evaluator 再嘗試 mapper（mapper 成功即成功，mapper 失敗 fail-closed）。`0x146752590` 7 個 caller 均只判斷 `al == 2`；靜態證據寫入 `docs/technical/access-gate-bypass.md` §3.6。
- [x] 重啟安全啟動：`Launch-PhoenixVencord.cmd` 改由 `pv-launcher.exe launch` 每次探索最新官方 Phoenix 後注入；`shortcut_paths()` 改用 `SHGetKnownFolderPath`（Desktop／Programs）。
- [x] 對 2.0.101989 唯讀靜態分析確認 slot-ref evaluators：`0x15085bd71`、`0x1508c426c`；直接字串引用函式不列入 patch（除非也經 slot scan 命中）。
- [x] 將完整逆向分析（目標 SHA-256、experiment 字串/slot 位址、9 條定位規則、`.pdata` chain unwind、evaluator RVA/範圍、call graph、verify 證據與未知）寫入 `docs/technical/access-gate-bypass.md`，並更新 `docs/technical/README.md` 索引與 `HANDOFF.md` 指標。
- [ ] 2.0.101989 blocked 帳號的實際 bypass 動態驗證（需隔離 Windows 帳戶／VM；目前沒有 blocked 帳號）。

### D2. Launcher 移動版／安裝版與既有 Phoenix 支援
- [x] `crates/pv-launcher/src/main.rs`：新增 `Edition`（Portable / Installed）、`EDITION_MARKER = "pv-edition.txt"`、`detect_edition`、`install_installed_edition`、`setup`、`set-default`、`install-portable` 指令與使用說明。
- [x] 產品路徑政策：`is_allowed_phoenix_exe` 接受既有 `%LOCALAPPDATA%\Discord\phoenix-*\Discord.exe` 與隔離 `PhoenixVencord\local\` 複本；`pv-inject` 同步允許原路徑，保留 `is_isolated_local_exe` 拒絕正式路徑與 `..` 逃逸。
- [x] 使用既有 Phoenix 原路徑啟動／安裝，不重新下載、不修改 Phoenix 本體；產生的 `Launch-PhoenixVencord.cmd` 維持 `PV_MODE=net-active`、`--multi-instance --no-store --secrets file`，不加 `--start-minimized`。
- [x] `crates/pv-launcher/src/gui.rs`：更新為 Portable/Installed 標題與狀態、既有 Phoenix 優先自動探索、Browse/Install 驗證放寬至產品允許路徑、新增 `Install (Installed)` 按鈕（建立安裝版、捷徑與預設 Phoenix）。
- [x] 單元測試：路徑政策（含拒絕 `app-*` 與任意路徑）、Phoenix 探索、Portable 安裝／卸載、Installed 版本標記＋捷徑邏輯＋預設 Phoenix 設定（暫存 fixture）、注入器隔離與產品路徑守衛。

### D3. 預設 Phoenix 與解除安裝
- [x] `ensure_default_phoenix(discord_dir)`：改寫 `launcher_settings.toml` 為 `distribution = "phoenix"`；保留其他行與換行；先寫入 `launcher_settings.toml.pv-backup`；多個 `distribution` 或過大檔案 fail-closed；重複執行冪等。
- [x] `uninstall_bundle`：只移除 `pv-inject.exe`、`pv_loader.dll`、`Launch-PhoenixVencord.cmd`、`pv-launcher.exe`（非執行中自身）、`pv-edition.txt` 與安裝版捷徑；保留 `config.toml`、Phoenix 安裝、`launcher_settings.toml` 與 `.pv-backup`。
- [x] 暫存 fixture 測試通過；代理未修改、未注入、未終止正式安裝或讀取憑證。
- [x] 在 `README.md` 記錄 Portable/Installed、既有 Phoenix 原路徑、預設 Phoenix、解除安裝與安全邊界。

### D4. 文件與參考授權
- [x] 新增 `licenses/`：`Vencord-GPL-3.0-or-later.txt`、`PhoeCord-GPL-3.0-or-later.txt`、`PhoeCord-NOTICE.txt`、`Sunbird-EUPL-1.2.txt`、`Ashcord-MIT.txt`、`cinder-Apache-2.0.txt`、`phoenix-themes-MIT.txt` 與 `licenses/README.md`（含 DiscordPhoenixPatcher 查無 LICENSE、僅行為參考的說明）。
- [x] 完整重整 `README.md` 章節結構（功能、Launcher 雙版本、Access-gate、架構、建置測試、引用內容總表、環境觀察、計畫、風險、相關文件）。
- [x] `README.md` 加入「引用內容總表（主要引用了什麼）」與 `licenses/` 連結。
- [x] 更新 `TODO.md` 與 `HANDOFF.md` 記錄本輪實作、靜態證據與測試結果。

### D5. 逆向工程資料成文規則
- [x] 更新 `AGENTS.md`：任何逆向工程資料（PE 布局、RVA/offset/VA、slot/string 位址、函式邊界、unwind、ABI/layout、定位規則、patch bytes、靜態/動態證據、失敗方向與推論）都必須寫進 `docs/technical/` 技術報告，不能只留在對話、README 或 `local/notes/`。
- [x] 技術報告需含觀察／推論／未知分類、目標版本與 SHA-256、工具與重現指令；`local/notes/` 原始 dump 僅作附件並由報告指向。

### D6. 官方 Phoenix 自動下載與安裝
- [x] 新增 `crates/pv-launcher/src/phoenix_download.rs`：官方 manifest 解析與 HTTPS 驗證、WinHTTP FFI（停用 cookies、禁止 HTTPS→HTTP 降級、逾時設定、不修改全域代理）、`Content-Length`／`Content-Range` 以字串解析 `u64`。
- [x] 下載快取 `download-app/<sha256>`、`.part` Range 續傳（驗證 206 起點）、SHA-256 驗證、失敗重試一次（網路錯誤保留 partial；416／起點不符／雜湊不符清除重試）。
- [x] 解壓器：標準 Brotli 串流（`DMTBR001` metadata 自動跳過）→ ustar TAR；TAR checksum／magic／結尾零 block；只接受 regular file 與目錄（結尾 `/` 處理）；嚴格路徑安全（拒絕 `..`、反斜線、冒號／ADS、控制字元、Windows 保留裝置名、結尾點／空白）；大小與檔案數上限。
- [x] `delta_manifest.json` 驗證：`manifest_version = 1`、只接受 `New`、必要檔案 `Discord.exe`／`discord-packaging.json`、大小寫不敏感重複拒絕、TAR 檔案大小寫需完全一致、未列出／重複／缺少檔案拒絕、逐檔 SHA-256。
- [x] 暫存 `.pv-staging-<version>-<pid>` + 成功後原子 rename 至 `phoenix-<version>`；`validate_install_tree` 驗證 `Discord.exe` MZ 與 `discord-packaging.json` 的 `version=2`／`platform=win`／`channel=stable`／`runtime_executable=Discord.exe`。
- [x] `ensure_install_state_next` 更新 `install-state/phoenix.toml` 的 `next`（`.pv-backup`、保留其他行與換行、重複鍵 fail-closed、冪等）。
- [x] CLI `install`／`install-portable`／`setup` 與 GUI `Install`／`Install (Installed)` 整合；明確 `<exe>` 不下載、既有安裝優先、GUI 背景執行緒 + `PostMessageW` + `Mutex` slots。
- [x] 合成 fixtures `crates/pv-launcher/tests/fixtures/`（9 個 `.distro`、`generate_fixtures.py`、`README.md`）與 14 個新測試（含本機 HTTP 轉址／續傳／雜湊重試／原子安裝／既有安裝重用／resolver 路徑政策）。
- [x] 新增 `docs/technical/official-phoenix-downloader.md`，更新 `docs/technical/README.md`、`README.md`、`HANDOFF.md`、`licenses/README.md`（Rust crate 授權表）。
- [x] 執行 `cargo test --workspace --offline`（124 passed, 0 failed, 1 ignored）、`cargo build --workspace --release --offline`（exit 0）、live manifest 測試 1 passed（只抓小型 manifest）。
- [x] 在 `local/e2e-official-download/` 隔離環境執行完整官方 `full.distro` 端到端下載安裝測試（2026-12-19，使用者指示「開始測試」）：231,400,509 bytes、SHA-256 驗證、26/26 解壓、獨立核對 26 檔／748,417,821 bytes／0 bad／0 extra、TAR 27 member 全 regular file、`install-state/phoenix.toml`、重複 install 不下載、`setup` Installed 版＋捷徑＋`distribution = "phoenix"`、正式安裝不變。詳見 `docs/technical/official-phoenix-downloader.md` §3.5。
- [x] 將端到端測試證據同步寫入 `README.md`、`HANDOFF.md`、`TODO.md`、`docs/technical/official-phoenix-downloader.md`、`docs/technical/README.md`；以最新 release 建置重建 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（2,532,730 bytes、SHA-256 `f902d250...`），並重新打包前驗證四個二進位與 `target/release` 一致。
- [ ] 驗證官方啟動器是否辨識手動安裝的 `phoenix-<version>` 目錄，以及乾淨機器是否需要更新 `installer.db`（未啟動隔離新 `Discord.exe`，避免 Known Folder API 指向正式資料）。
- [ ] 在 GUI 實際點擊完整下載安裝流程（CLI 端到端與底層單元測試已通過，GUI 僅編譯通過）。

### D7. 正常開啟 Discord 自動注入（`pv-shim`）
- [x] 新增 `crates/pv-shim`（Windows GUI subsystem）：`install_auto_inject`、`uninstall_auto_inject`、`auto_inject_status`、`plan_launch`、`run_shim`、`show_error_dialog`；10 個單元測試。
- [x] 安裝：備份 root `Discord.exe` 為 `Discord.exe.pv-backup`（SHA-256 驗證、原子複製）、原子替換 root 為 `pv-shim.exe`（需含 `PHOENIXVENCORD_AUTO_INJECT_SHIM_V1` 標記）、寫入 `auto-inject.json`；冪等、官方更新覆寫後可重裝。
- [x] Shim 行為：一般啟動／`--processStart Discord.exe [--process-start-args ...]` 以 bundle `pv-inject.exe` 注入最新官方 Phoenix（數字版本比較），設定 `PV_MODE=net-active`／`PV_CONFIG`／`PV_LOG`、base args、過濾 `--start-minimized`；管理旗標／其他目標／未知參數／非 Phoenix distribution 委派官方備份（不等待）；注入失敗寫 `pv-shim.log` 並 fallback 官方備份或直接啟動最新 Phoenix；不常駐、不碰 registry。
- [x] 還原：解除安裝先還原官方 root（root 仍是 shim 或不存在時；保留較新官方更新），備份雜湊不符或無法還原時中止並保留 bundle；缺備份時可由最新 `app-*\updater_launcher.exe` 修復。
- [x] Launcher 整合：`install_bundle` 複製 `pv-shim.exe`、`install_installed_edition`／Installed `install`／GUI `Install (Installed)` 與 `Install / Update` 套用 auto-inject、`uninstall_bundle` 先還原、`status`／GUI 顯示狀態、`discover_phoenix_under` 數字版本排序。
- [x] 測試：`pv-shim` 10 passed；workspace **138 passed, 0 failed, 1 ignored**；release build exit 0；`local/e2e-auto-inject/run-auto-inject-e2e.ps1` exit 0。
- [x] 技術報告 `docs/technical/auto-inject.md` 與文件／Beta 套件同步。
- [x] 使用者在正式安裝以新封裝重跑 `install`／`setup`／GUI `Install` 後，實測正常開啟官方捷徑自動注入。
- [ ] 觀察官方更新對 root `Discord.exe`／`Discord.exe.pv-backup` 的實際行為，以及重導向 `%LOCALAPPDATA%` 環境。

### D8. GUI Install 合併與發布檔移出根目錄（2026-12-20）
- [x] `crates/pv-launcher/src/gui.rs`：移除 `Install (Installed)` 按鈕與舊 `Install / Update`／Portable 分支，單一 `Install` 執行 `install_installed_edition`（Installed 版、捷徑、預設 Phoenix、auto-inject）；安裝資料夾欄位改為唯讀 `%LOCALAPPDATA%\PhoenixVencord`，Launch／Open folder／Uninstall 對齊 Installed 目錄。
- [x] CLI：`install [exe]` 與 `setup [exe]` 同為安裝 Installed 版；`install-portable [dest] [exe]` 保留為開發／隔離用；使用說明更新。
- [x] `pv-shim` 狀態字串改為提示重跑 `Install or setup`。
- [x] 測試隔離：`uninstall_bundle_with_shortcuts` 讓單元測試不碰真實捷徑；`PV_SKIP_SHORTCUTS=1` 供 e2e 使用，修正先前測試可能受真實桌面捷徑數量影響的 flake。
- [x] 根目錄清理：移除 release 二進位、`config.toml`、`Launch-PhoenixVencord.cmd`、`pv-loader.log`、空 `PhoenixVencord-Beta/`；`pv_loader.dll` 因正式 Discord 載入中無法刪除（不終止行程），其餘皆已移出。
- [x] 重建 release 與 Beta 套件：`pv-launcher.exe` 1,319,936 bytes `f63d0298ab89bb9d…`、`pv-shim.exe` 326,144 bytes `8cc1e9aa6a130ccc…`；zip 2,724,923 bytes SHA-256 `e977ed81a093a4b443d5bd5a41b7b7ae95f96b2f8cb9410628972bcedf720334`。
- [x] 測試：`cargo test --workspace --offline` = 138 passed, 0 failed, 1 ignored；release build exit 0；`local/e2e-auto-inject/run-auto-inject-e2e.ps1` exit 0。
- [ ] 使用者關閉正式 Discord 後手動刪除 repo 根目錄遺留的鎖定 `pv_loader.dll`（代理不可終止正式行程）。

## E. 嵌入式 MCP 設定類別與雙模式架構（2026-12-20，進行中）
> 需求：在嵌入式設定側欄 `Plugins` 下方新增 `MCP` 分頁，提供兩種互動模式，且所有設定、審核佇列與稽核紀錄**直接嵌入原生 GPUI 介面（不使用 HTML dashboard）**。
> - 參考來源：[`discord-user-mcp`](https://github.com/Nickyangtpe/discord-user-mcp)（MIT；只作架構與行為參考，依其「server-side human approval gate、read-only 開關、loopback only、redacted audit log、無 HTML」原則以 Rust 重新實作於 `pv-loader`）。
> - 風險說明：`API 請求` 模式屬於自動化一般使用者帳號（self-bot），可能違反 Discord ToS 並有封號風險；預設維持 `透過介面互動（推薦）` 且 `read_only = true`、`require_approval = true`。

### E1. 側欄與嵌入式原生 GPUI `MCP` 分頁
- [x] 在 `selection.rs` 新增 `VencordPage::Mcp` 並排在 `Plugins` 正下方（`Vencord` → `Plugins` → `MCP` → `Themes` → `Updater` → `Cloud` → `Backup & Restore` → `Patch Helper`）；`WRAPPER_VTABLES` 與 `sidebar.rs` 擴充為 `0..=8`。
- [x] 在 `crates/pv-loader/src/embedded/pages.rs` 新增原生 GPUI `build_mcp_tab`（不使用 HTML）：伺服器啟停、模式切換、安全開關（`Read-Only` / `Require Approval` / `Approval TTL` / `Port`）、範圍白名單顯示、待審核請求清單（含核准／拒絕按鈕與高風險標示）及最近稽核紀錄。

### E2. 優先項目：API 請求模式（`crates/pv-loader/src/embedded/mcp.rs`）
- [x] 實作 Rust 版 loopback MCP server（`127.0.0.1:<port>`，`POST /mcp` JSON-RPC 2.0：`initialize`、`tools/list`、`tools/call`，無 CORS、無 HTML dashboard）。
- [x] 實作 server-side 人類審核閘道：`RiskLevel`（`read` / `write` / `admin` / `destructive` / `sensitive`）、單次狀態轉移（`pending -> approved | denied | cancelled`）、TTL 過期檢查、禁止 MCP 工具自行核准、範圍白名單守衛（user / channel / guild allow-list）、紅字遮罩稽核紀錄 ring buffer。
- [x] 設定持久化：`%LOCALAPPDATA%\PhoenixVencord\mcp-settings.json`（含 `mode`、`bind_port`、`read_only`、`require_approval`、`approval_ttl_secs`、allow-list）。
- [x] 單元測試：審核閘道狀態機（核准／拒絕／取消／過期／防重放）、read-only 鎖定、範圍守衛、JSON-RPC MCP 呼叫流程與 `127.0.0.1:0` loopback HTTP 伺服器往返測試。
- [ ] 實接 Discord REST outbound executor（透過 `pv-loader` 或系統 WinHTTP，絕不記錄/回傳 token，並支援 429 bucket backoff 與 dry-run）。
- [ ] 補齊完整工具集（對齊 `discord-user-mcp` 常用讀寫／搜尋／頻道／訊息管理工具與參數驗證）。

### E3. 規劃項目：透過介面互動模式（推薦）
- [ ] 設計原生 GPUI / Win32 介面互動後端（導航頻道、讀取可見訊息列表、填寫輸入框與觸發按鈕，不直接呼叫 self-bot REST API 或碰觸 token）。
- [ ] 與審核閘道及範圍白名單整合（可限制僅允許互動指定頻道／伺服器）。
