# PhoenixVencord

> 把 Vencord 的外掛能力與原生設定體驗帶到 **Discord Phoenix**（Rust + GPUI）的獨立移植專案。
> 目標：用 Rust 從零重現實用的 Vencord 外掛、原生 UI 修改（右鍵選單、Modal/MessageBox、嵌入式設定頁），並提供可安裝在既有 Discord Phoenix 上的啟動器與安裝器。

目前版本：**v0.1.0-beta.2 開發中**（44 個內建外掛、跨版本 access-gate bypass（含 2.0.101989 元件 mapper patch）、嵌入式 GPUI 設定 7 頁、Windows CFG-enabled 原生右鍵選單 Hook（Build #87）、原生 `MessageLogger` UI、行程內 MCP Server（`ApiRequest` 與 `UiInteraction` 雙模式）、原生 Modal/MessageBox、Launcher（GUI 單一 `Install` 安裝／更新 Installed 版）、沒有既有 Phoenix 時自動下載並安裝官方 Phoenix、Installed 版正常開啟 Discord 自動注入 `pv-shim`）。

本文件最後更新：**2026-12-23**。文件中「觀察」代表實際唯讀檢查或執行過的結果；尚未動態驗證的項目會明確標示。完整技術報告索引見 [`docs/technical/README.md`](docs/technical/README.md)。

---

## 1. 專案定位

Discord Phoenix 是 Discord 以 Rust 重寫的新桌面用戶端，介面使用 GPUI。它沒有 Electron 的 `app.asar`、webpack 模組或 JavaScript runtime，因此 Vencord 原本的前端注入方式無法直接使用。

PhoenixVencord 以兩條路線重現 Vencord：

1. **網路層**：在 Phoenix 行程內攔截 REST / Gateway / HTTP，依 Vencord 外掛行為改寫請求、回應與事件。
2. **原生 UI 層**：解析 Phoenix PE、定位 GPUI 函式，使用 detour / patch 插入 Vencord 設定分頁、原生右鍵選單項目與 Modal/MessageBox 彈窗。

專案採自行從零實作；外部專案只作為研究參考與行為／測試對照，不直接複製其程式碼或二進位。參考專案授權與來源整理在 [`licenses/`](licenses/README.md)。

## 2. 功能總覽

### 2.1 已實作的內建外掛（44 個）

`alwaysAnimate`、`anonymiseFileNames`、`autoDndWhilePlaying`、`clearURLs`、`copyUserURLs`、`customCommands`、`customIdle`、`customRPC`、`disableCallIdle`、`experiments`、`fakeNitro`、`fakeProfileThemes`、`fixImagesQuality`、`forceOwnerCrown`、`gameActivityToggle`、`hideAttachments`、`iLoveSpam`、`ignoreActivities`、`messageLogger`、`newGuildSettings`、`noBlockedMessages`、`noOnboardingDelay`、`noPendingCount`、`noProfileThemes`、`noReplyMention`、`noServerEmojis`、`noTrack`、`noTypingAnimation`、`onePingPerDM`、`pauseInvitesForever`、`relationshipNotifier`、`sendTimestamps`、`showHiddenChannels`、`silentMessageToggle`、`silentTyping`、`spotifyCrack`、`streamerModeOnStream`、`superReactionTweaks`、`textReplace`、`unindent`、`unsuppressEmbeds`、`validReply`、`viewIcons`、`viewRaw`。

每個外掛以 `../Vencord/src/plugins/` 對應檔案為行為基準重新實作，並在原始碼註解標示上游來源、差異與單元測試。

### 2.2 原生 UI 修改

- **嵌入式 GPUI 設定頁（7 個分頁）**：`Vencord`、`Plugins`、`Themes`、`Updater`、`Cloud`、`Backup & Restore`、`Patch Helper`。
  - 透過 `crates/pv-loader/src/build.rs` 依 PE `TimeDateStamp` + `SizeOfImage` 自動分派並 fail-closed 驗證，同時支援 Discord Phoenix **`2.0.101652`** 與 **`2.0.101989`**（詳見 [`docs/technical/embedded-gpui-settings-2.0.101989.md`](docs/technical/embedded-gpui-settings-2.0.101989.md)）。
  - Hook `DeveloperPage::render`（`101652`: `RVA 0x0e07_0dcd`；`101989`: optional `None`）、`settings_section`（`101652`: `0x0012_8bb8`；`101989`: `0x0014_0dcd`）、`settings_title`（`101652`: `0x08ea_3206`；`101989`: `0x0a0a_0d46`）與 `settings_sidebar` list call（`101652`: `0x157393`；`101989`: `0x176225` arg4 `r9`）。
  - 支援點擊即時重繪、外掛開關與設定（布林／整數／選項／文字）、本地 `.theme.css` 掃描、QuickCSS 檔案、JSON Backup & Restore。
- **原生右鍵選單 Hook（Windows CFG 兼容，Build #87）**：攔截 `open_context_menu`（`101652`: `RVA 0x0549_781d` arg5 stack；`101989`: `RVA 0x0633_bf23` arg2 `rdx`），透過 `.cargo/config.toml` 啟用 `-C control-flow-guard=y` 並以 canonical `MenuItem::Action` 零借用指標合成（含完整 `None` 與 `0xFFFF` 圖示 sentinel）＋ `Vec<MenuItem>::grow_one`（`101652`: `0x07c5_5c1b`；`101989`: `0x08a3_3990`）追加外掛項目；已整合 `CopyUserURLs`、`ViewRaw`、`ViewIcons`、`MessageLogger`。詳見 [`docs/technical/message-logger-native-ui-2.0.101989.md`](docs/technical/message-logger-native-ui-2.0.101989.md)。
- **行程內 MCP Server（`ApiRequest` / `UiInteraction` 雙模式）**：Loopback JSON-RPC 2.0、per-run token 認證、approval gate、審計日誌、嵌入式 AccessKit UI 讀寫與 `pv_debug_*` 診斷工具；詳見 [`docs/technical/mcp-api-mode-2.0.101989.md`](docs/technical/mcp-api-mode-2.0.101989.md) 與 [`docs/technical/mcp-ui-mode-2.0.101989.md`](docs/technical/mcp-ui-mode-2.0.101989.md)。
- **原生 Modal / MessageBox 引擎**：在 GPUI 畫面根層級渲染 scrim 遮罩與 Discord 風格對話框，支援 Primary / Secondary / Critical 按鈕、核取方塊、Escape／遮罩關閉；另提供系統剪貼簿 API 與跨執行緒 Win32 `MessageBoxW` fallback。
- **主題／網路層**：in-process REST / Gateway / HTTP hook（`http_send`、`gateway_send_text`、`gateway_inflate`、`gateway_frame`）、ManaTheme 原生調色盤覆寫，以及可選的本地 MITM proxy crate。

### 2.3 跨版本 Access-gate bypass

`PV_MODE=net-active` 會自動套用「No Access」存取閘門繞過（2.0.101652 legacy reader patch；2.0.101989 experiment evaluator patch + `ClientAccessGate` mapper patch），見第 4 節。

## 3. Launcher、安裝與解除安裝

`pv-launcher` 使用同一份 `pv-launcher.exe`，GUI 只有一個 `Install` 按鈕：

| 模式 | 位置與行為 |
|---|---|
| **Install（安裝版；GUI 與 CLI 預設）** | 執行 `pv-launcher install [exe]`（`setup [exe]` 為相容別名）或 GUI 唯一的 `Install`：複製 bundle 到 `%LOCALAPPDATA%\PhoenixVencord`、寫入 `pv-edition.txt`（`installed`）、以 Windows Known Folder API（`SHGetKnownFolderPath`）解析桌面與開始功能表位置並建立捷徑，確保 Discord 預設使用 Phoenix，並安裝 `pv-shim` 自動注入（見 §3.2）。原本 GUI 的 `Install`／`Install / Update` 與 `Install (Installed)` 已合併為單一 `Install`，每次都安裝／更新 Installed 版。 |
| **Portable（開發／隔離用）** | `pv-launcher install-portable [dest] [exe]` 只把 bundle 複製到 `dest`，不建立捷徑、不改 Discord 預設發行版，適合隔離測試；直接執行解壓縮資料夾中的 `pv-launcher.exe` 開啟 GUI 時，按 `Install` 仍會安裝到 `%LOCALAPPDATA%\PhoenixVencord`。 |

> 封裝產物只放在 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（`local/` 由 git 忽略）；repo 根目錄不放置 release 二進位或安裝時產生的 `Launch-PhoenixVencord.cmd`／`config.toml`。

### 3.1 使用既有 Phoenix 安裝或自動下載官方 Phoenix

- 產品模式會自動探索 `%LOCALAPPDATA%\Discord\phoenix-<version>\Discord.exe`，直接使用既有安裝，**不會重新下載 Phoenix，也不會修改 Phoenix 本體檔案**。
- **若電腦上完全沒有 Phoenix 安裝**，當使用者執行 `pv-launcher install`／`setup` 或在 GUI 按 `Install` 時，Launcher 會自動下載並安裝官方 stable Phoenix：
  1. 抓取官方 manifest：`https://discord.com/api/updates/distributions/phoenix/manifests/latest?channel=stable&platform=win&arch=x64`（本機觀察版本 `2.0.101989`）。
  2. 下載 manifest 指定的 `full.distro` 官方套件，暫存於 `%LOCALAPPDATA%\Discord\download-app\<sha256>`（部分下載為 `.part`，支援 HTTP Range 續傳；下載或驗證失敗會自動重試一次）。
  3. 驗證套件的 SHA-256，再以標準 Brotli 解壓（開頭 `DMTBR001` metadata meta-block 由標準解碼器處理），讀取 ustar TAR：`delta_manifest.json` + `files/...`。
  4. 逐檔驗證 `delta_manifest.json` 的 `New.Sha256`、拒絕未列出的檔案／路徑穿越／symlink／重複或缺少檔案；檢查 `Discord.exe` 為 PE（`MZ`）且 `discord-packaging.json` 為 `version = 2`、`channel = stable`、`platform = win`、`runtime_executable = Discord.exe`。
  5. 先解到 `%LOCALAPPDATA%\Discord\.pv-staging-<version>-<pid>`，成功後原子改名為官方配置 `%LOCALAPPDATA%\Discord\phoenix-<version>\`，並更新 `install-state\phoenix.toml` 的 `next = "<version>"`（先保留 `.pv-backup`）。
- 若使用者明確指定 `<exe>` 路徑，只驗證並使用該路徑，**不會觸發下載**；GUI 欄位為空時會先找官方既有安裝，再找隔離 `local/` 複本，都沒有才下載。GUI 的下載與安裝在背景執行緒執行，狀態列即時更新，不凍結視窗。
- 測試策略：下載器開發期間以官方 manifest 實抓、合成 `.distro` fixtures 與本機 HTTP server 測試；2026-12-19 使用者指示「開始測試」後，於隔離目錄 `local/e2e-official-download/`（覆寫 `LOCALAPPDATA`／`APPDATA`／`USERPROFILE`）實際下載官方 `full.distro`（231,400,509 bytes，約 6.1 秒）並完成安裝：SHA-256 `4872f0c8...` 驗證通過、解壓 26/26 並獨立重新計算 26 個檔案 SHA-256 全部吻合、無多餘／缺少檔案、`Discord.exe` SHA-256 `12419BC3...` 與官方一致、安裝樹 748,417,821 bytes、`install-state/phoenix.toml` 為 `next = "2.0.101989"`、重複 `install` 重用既有安裝不再下載、`setup` 建立 Installed 版與捷徑並設定 `distribution = "phoenix"`（當時版本尚未包含 `pv-shim` 自動注入）；正式 `%LOCALAPPDATA%\Discord\` 測試前後完全不變。未啟動隔離下載的 `Discord.exe`（Windows Known Folder API 不受環境變數覆寫影響），因此官方啟動器辨識與 `installer.db` 是否需要同步登錄仍屬未知；詳見 [`docs/technical/official-phoenix-downloader.md`](docs/technical/official-phoenix-downloader.md) §3.5。
- 啟動時 `Launch-PhoenixVencord.cmd` 設定 `PV_MODE=net-active`、`PV_CONFIG`、`PV_LOG`、`PV_PHOENIX` 後呼叫 `pv-launcher.exe launch %*`；`pv-launcher launch` 每次重新探索 `%LOCALAPPDATA%\Discord\phoenix-*` 並選擇最新版本，再以 `pv-inject` 對該 `Discord.exe` 進行 suspended + APC 注入 `pv_loader.dll`，帶入 `--multi-instance --no-store --secrets file`；啟動腳本**不包含** `--start-minimized`。Phoenix 更新到新 `phoenix-<version>` 後不需重新產生捷徑。
- **重啟需求**：關閉後重新開啟時，Portable 版請使用 PhoenixVencord 的桌面／開始功能表捷徑、`Launch-PhoenixVencord.cmd` 或 Launcher 的 Launch 按鈕；直接執行官方 Phoenix `Discord.exe` 或官方啟動器不會經過 `pv-inject.exe`，因此不會載入 `pv_loader.dll`。**Installed 版**在部署 `pv-shim`（見 §3.2）後，直接正常開啟 Discord（官方捷徑／`Discord.exe`）也會自動注入。本專案不修改官方 Phoenix 版本目錄內的檔案，也不寫入 registry 或系統啟動項目。
- **更新既有 Installed 版**：以新封裝重新執行 `pv-launcher.exe install`（或 `setup`／GUI `Install`）會覆寫 `%LOCALAPPDATA%\PhoenixVencord` 內的二進位、重新產生 `Launch-PhoenixVencord.cmd` 與捷徑、更新 `pv-shim` 並重新套用自動注入；`config.toml` 會保留。更新前請先關閉 Phoenix。若官方更新把 root `Discord.exe` 換回官方版本，`pv-launcher status` 會顯示 `OverwrittenByOfficialUpdate`，重跑 `install`／`setup`／GUI `Install` 即可重新套用。
- 產品允許的 Phoenix 路徑：
  - 既有官方安裝：`%LOCALAPPDATA%\Discord\phoenix-*\Discord.exe`
  - 隔離測試複本：`PhoenixVencord\local\...\Discord.exe`（僅供開發／測試）
- 其他路徑（例如 Electron `app-*` 或任意 `Discord.exe`）會被拒絕。

常用指令：

```powershell
pv-launcher                      # 開啟 GUI
pv-launcher status               # 顯示版本、Phoenix 探索結果與外掛清單
pv-launcher discover             # 同 status：探索既有 Phoenix 與 launcher 設定
pv-launcher install [exe]         # 安裝／更新 Installed 版（%LOCALAPPDATA%\PhoenixVencord）、捷徑、預設 Phoenix 與自動注入
pv-launcher setup [exe]           # 同 install（相容別名）
pv-launcher install-portable [dest] [exe] # 只複製 bundle 到 dest（開發／隔離用）
pv-launcher set-default [dir]    # 確保 Discord launcher 預設使用 Phoenix
pv-launcher launch [args...]     # 解析最新官方 Phoenix 並以 pv-inject 注入 pv_loader.dll 啟動
pv-launcher uninstall [dir]      # 還原官方 Discord.exe 並只移除 PhoenixVencord 檔案（保留 config.toml 與 Phoenix）
```

### 3.2 正常開啟 Discord 自動注入（`pv-shim`，Installed 版）

使用者要求「直接開啟 Discord 也要自動注入」，且不要常駐背景、不要碰 registry，因此採用**檔案替換＋備份**：

- `pv-launcher install`／`setup`／GUI `Install` 會呼叫 `pv_shim::install_auto_inject`：
  1. 將 `%LOCALAPPDATA%\Discord\Discord.exe`（官方 root updater launcher，2.0.101989 安裝觀察為 677,304 bytes，SHA-256 `46b25d30…`，與 `app-*\updater_launcher.exe` 相同）以 SHA-256 驗證複製到 `Discord.exe.pv-backup`。
  2. 以原子 rename 把 root `Discord.exe` 換成 PhoenixVencord 的 `pv-shim.exe`，並寫入 `%LOCALAPPDATA%\PhoenixVencord\auto-inject.json`（記錄官方與 shim 的 SHA-256／大小）。
  3. 重複執行具冪等性；若官方更新已把 root 換回官方 launcher，會把新的官方 root 備份為 `Discord.exe.pv-backup` 後重新安裝 shim。
- **`pv-shim.exe` 行為**（Windows GUI subsystem，不是常駐程式；沒有 watcher、沒有 registry）：
  - 一般啟動（無參數）或 `--processStart Discord.exe [--process-start-args ...]`，且 `launcher_settings.toml` 為 `distribution = "phoenix"`：執行 bundle 內 `pv-inject.exe` 注入最新官方 `phoenix-*\Discord.exe`（版本以數字逐段比較），環境變數 `PV_MODE=net-active`、`PV_CONFIG`、`PV_LOG`，基礎參數 `--multi-instance --no-store --secrets file`；內層參數會轉送但過濾 `--start-minimized`。注入成功後 shim 立即結束，不等待也不常駐。
  - 管理／更新旗標（`--install`、`--uninstall`、`--download`、`--update`、`--check`、`--checkForUpdate`、`--updateSelf`、`--createShortcut`、`--removeShortcut`、`--releasify`、`--processStartAndWait`）、其他目標程式、未知參數，或 distribution 不是 `phoenix`：原參數交給備份的官方 `Discord.exe.pv-backup`（以 `CreateProcessW` 啟動，不等待）。
  - **Fallback**：注入失敗會寫入 `%LOCALAPPDATA%\PhoenixVencord\pv-shim.log`，改為啟動官方備份；若備份也不存在，一般 Phoenix 啟動會直接啟動最新 Phoenix（未注入），避免 Discord 無法開啟。
  - **缺備份修復**：若 root 已是 shim 但 `Discord.exe.pv-backup` 遺失／損壞，會嘗試從最新 `app-*\updater_launcher.exe`（觀察與官方 root launcher 位元組相同）複製還原檔。
- **解除安裝**：`pv-launcher uninstall`／GUI `Uninstall` 會先把 `Discord.exe.pv-backup` 還原成 root `Discord.exe`（僅在 root 仍是 shim 或不存在時；若 root 已被較新的官方版本取代則保留官方版本），再移除 bundle 內的 `pv-shim.exe`、`auto-inject.json` 等 PhoenixVencord 檔案。若備份無法還原，會中止並保留 PhoenixVencord 檔案，不讓 Discord 留下壞掉的 root。
- **狀態檢查**：`pv-launcher status` 與 GUI 初始狀態會顯示 `Auto-inject (normal Discord.exe launch): …`（`active`、`not installed`、`inactive (Discord.exe was replaced by an official update; run Install or setup to reapply)`、`backup missing`、`state unreadable`）。
- **已知限制**：尚未在正式安裝實際部署或啟動驗證；官方更新是否會覆寫 root 並清除備份仍未觀察；非預設／重導向 `%LOCALAPPDATA%` 路徑下的行為亦未驗證。詳細設計、觀察與測試見 [`docs/technical/auto-inject.md`](docs/technical/auto-inject.md)。

### 3.3 讓 Discord 預設使用 Phoenix

`ensure_default_phoenix(discord_dir)` 會處理 `<discord_dir>\launcher_settings.toml`：

- 將 `distribution = "app"` 改為 `distribution = "phoenix"`，保留其他行與換行格式。
- 修改前寫入 `launcher_settings.toml.pv-backup` 作為備份。
- 若檔案有多個 `distribution` 設定會 fail-closed 拒絕修改；檔案過大也會拒絕。
- 重複執行具冪等性；`setup` 會自動呼叫，`set-default` 可單獨執行。

> 備註：本機既有安裝觀察到 `launcher_settings.toml` 曾為 `distribution = "app"`，`install-state/handoff.toml` 記錄 `phoenix -> app`（`trigger = "settings_switch_back"`），而 `install-state/phoenix.toml` 仍有 `next = "2.0.101989"`；最新唯讀觀察已為 `distribution = "phoenix"` 並有 `.pv-backup`。安裝器只修改 `launcher_settings.toml` 的 `distribution` 並保留備份，不刪除或改寫 install-state；此策略在暫存 fixture 測試，代理開發期間不會修改正式安裝的設定。

### 3.4 解除安裝

`uninstall_bundle` 先還原官方 `Discord.exe`（見 §3.2），再只移除 PhoenixVencord 自己的檔案：

- `pv-inject.exe`
- `pv_loader.dll`
- `pv-shim.exe`
- `auto-inject.json`
- `Launch-PhoenixVencord.cmd`
- `pv-launcher.exe`（若正在執行自身則保留）
- `pv-edition.txt`
- 安裝版建立的桌面／開始功能表捷徑

**保留**：`config.toml`、整個 Phoenix 安裝目錄與其版本檔案、Discord 的 `launcher_settings.toml` 與 `.pv-backup`、日誌檔（`pv-loader.log`、`pv-shim.log`）。解除安裝不會刪除 Phoenix，也不會進行任何帳號或憑證操作。若 `Discord.exe` 無法安全還原（例如備份遺失且找不到 `app-*\updater_launcher.exe`），會中止並保留 PhoenixVencord 檔案。

### 3.5 安全與資料路徑

- 開發代理的動態測試只能使用 `local/` 下的 Phoenix 複本，日誌必須寫在 `%LOCALAPPDATA%\DiscordPhoenix\`，不可使用 `%LOCALAPPDATA%\Discord-PhoenixData\`。
- 不可測試或操作正式安裝行程；不可執行 `--logout` 或修改憑證；不可記錄 token、`Authorization`、`Cookie`、帳號 ID。
- 正式安裝路徑僅做唯讀分析。

## 4. Access-gate「No Access」Bypass

實作位於 `crates/pv-loader/src/access_gate.rs` 與 `crates/pv-loader/src/lib.rs`，在 `net-active` 與其他載入模式下自動執行，失敗時只記錄 log 並 fail-closed，不讓程式 panic。

### 4.1 Phoenix 2.0.101652（legacy 路徑）

- `.rdata` 定位 `desktop_access_gate_blocked` 字串與其 page function，找到 `ClientAccessGate` reader `RVA 0x757ce62`。
- 將 reader 入口改為 `B0 02 C3`（`mov al, 2; ret`，回傳「無閘門」狀態）。
- `PV_MODE=hook` 可改用 14-byte 絕對跳轉 hook。

### 4.2 新版 Phoenix（已對 2.0.101989 靜態分析）

新版移除舊字串錨點，改用 experiment 定義評估 app access。實作依 Vendicated/DiscordPhoenixPatcher 的**行為規則**以 Rust 獨立重寫：

1. 檢查 9 個 Phoenix app-access experiment 名稱：
   `2026-11-phoenix-app-access`、`2026-12-phoenix-app-access`、`2026-12-phoenix-app-access-desktop`、`2027-01-phoenix-app-access`、`2027-01-phoenix-app-access-desktop`、`2027-02-phoenix-app-access`、`2027-02-phoenix-app-access-desktop`、`2027-03-phoenix-app-access`、`2027-03-phoenix-app-access-desktop`。
2. 在 `.rdata` 找出存在的 experiment 名稱字串；掃描所有非可執行資料 section 的 8-byte 對齊位置，尋找 `{ptr, len, 0}` 且 `ptr` 指向名稱字串、`len` 等於名稱長度的 definition slot。
3. 往前延伸至多個 slice 候選：`-2*width`、`-4*width`（width=8），條件為 `0 < len <= 256` 且資料指標位於 `.rdata` 起點與影像資料結尾之間；不符合即停止。
4. 追蹤一層指標表：掃描資料 section 的對齊 qword，若值指向任一 definition slot，將該 qword 位址也加入 slot 集合。
5. 掃描 `.text` 的 x64 RIP-relative 指令：opcode `0x8b`/`0x8d`、前一 byte `0x48`/`0x4c`、`modrm & 0xc7 == 5`；計算 `target = pc + 7 + disp32`，若指向任一 slot 則記為參考。
6. 用 `.pdata` 的 `RUNTIME_FUNCTION`（12 bytes）二分搜尋所屬函式；若 unwind info 標記 `UNW_FLAG_CHAININFO`，依 `primaryX64` 規則讀取 chained entry 直到非 chained（偵測循環）；若查無邊界，套用 `.text` 中前後 `0xcc` padding 的 tiny-leaf fallback（最多 64 bytes）。
7. 確認函式位於 `.text`、`begin + 3 <= end`，且參考不超出函式結尾。
8. 對每個唯一 evaluator 函式入口寫入 `B0 01 C3`（`mov al, 1; ret`，回傳 `Some(true)`）。
9. Fail-closed：至少要存在一個 experiment 與一個 evaluator，否則回報錯誤；可疑的 `0x00`/`0xcc` prologue 或已可讀取檢查失敗時拒絕覆寫。

**2.0.101989 靜態掃描結果（觀察）**：舊的 `desktop_access_gate_blocked` 不存在；掃描到兩個 slot 參考 evaluator 函式 `0x15085bd71`（範圍 `0x15085bd71..0x15085bf57`）與 `0x1508c426c`（範圍 `0x1508c426c..0x1508c442a`），官方 patcher 邏輯會修補兩者入口。另有直接引用 experiment 字串的函式（`0x1508a2391`、`0x1508c4162`、`0x1508c46a1`），依規則不列入修補，除非它們也經由 slot 被掃到。

### 4.3 2026-12-19 補強：2.0.101989 重啟仍 No Access → `ClientAccessGate` mapper patch

使用者回報 Installed 版（2.0.101989）關閉再開啟後仍顯示「No Access」；唯讀檢查 `pv-loader.log` 確認兩個 evaluator 都已成功修補為 `B0 01 C3`、`mode=net-active`。追加靜態分析發現，路由頁面由 `ClientAccessGate` 元件位元組決定，而 evaluator 的 `Some(true)` 沒有讓該位元組變成「允許」：

- Route handler `0x1467db80a..0x1467dcd17` 在 `0x1467dbb83: call 0x146752590`；`0x1467dbb89: cmp al,2`、`setne al`、`sete dl`；`0x1467dbe72: test al,al`、`0x1467dbe74: je 0x1467dc266`（normal page builder）。回傳值 != 2 就進入 gate 分支，並在 `0x1467dc05a` 呼叫頁面狀態 getter `0x14a2b0411`。
- `0x146752590..0x146752676` 從 `router+0xe8` 讀取 `ClientAccessGate` 元件位元組（不存在時為 `0xff`），於 `0x146752658` 呼叫 leaf mapper `0x1508c419d`。
- Mapper 原始 15 bytes：`80 f9 ff 0f b6 c9 b8 02 00 00 00 0f 45 c1 c3`（`cmp cl,0xff; movzx ecx,cl; mov eax,2; cmovne eax,ecx; ret`）。`0xff` → `2`（無閘門）；其他值（如 `0`/`1`）原樣回傳並進入 gate。此簽章在 2.0.101989 `.text` 唯一命中 `0x1508c419d`，唯一 caller `0x146752658`。
- 修補：`apply_gate_mapper_bypass()` 驗證唯一簽章與原始 bytes 後，於 `0x1508c419d` 入口寫入 `B8 02 00 00 00 C3`（`mov eax, 2; ret`），不覆寫 leaf 尾端。`0x146752590` 的 7 個 caller（route handler、observer `0x146754d8b` 等）都只在回傳 2 時跳過 gate 分支，因此 route 固定走 `0x1467dc266` normal page，observer 不再送 `access_gate_shown` 類事件。
- 失敗策略：mapper 簽章缺少、重複、位址不可讀或 bytes 不符即拒絕修補；新版整合以 mapper 成功為成功條件（evaluator patch 仍會嘗試，失敗只記錄警告），mapper 失敗則整體回報錯誤（fail-closed）。2.0.101652 也有一個相同簽章（`0x14eefa091`），但該版本先走 legacy reader patch 並返回，不使用 mapper patch。
- 詳細證據、7 個 caller 表、producer 線索（`0x146899668`、`PhoenixSetting`、G1/G2、rollout 資料區）與未知清單見 [`docs/technical/access-gate-bypass.md`](docs/technical/access-gate-bypass.md) §3.6。

> **尚未由代理動態驗證**：目前隔離帳號沒有 blocked 狀態，代理也不能操作正式安裝；mapper patch 已通過靜態定位、合成 PE 單元測試與 release build，但是否在真实 blocked 帳號更新後重啟正常進入 Phoenix，仍需使用者以新封裝更新 Installed 版後重啟測試，或在隔離 Windows 帳戶／VM 驗證。不可把「patch 安裝成功、行程存活」宣稱成已動態繞過閘門。

## 5. 專案架構

```text
PhoenixVencord/
├── Cargo.toml
├── README.md / TODO.md / HANDOFF.md / AGENTS.md
├── licenses/                  # 參考專案授權文本與來源說明
├── docs/technical/            # 技術報告
├── crates/
│   ├── pv-core/               # Plugin trait、設定 TOML/JSON、UI modal state、路由與 event types
│   ├── pv-plugins/            # 44 個 Vencord 等價外掛（獨立 Rust 實作）
│   ├── pv-loader/             # DLL：PE 解析、detour/patch、access-gate、嵌入式 GPUI 設定、右鍵選單、Modal
│   ├── pv-inject/             # suspended CreateProcessW + APC LoadLibraryW 注入器
│   ├── pv-shim/               # 安裝版 root Discord.exe shim：正常開啟自動注入、備份／還原、fallback
│   ├── pv-launcher/           # Launcher、安裝器（GUI 單一 Install）、Portable 開發指令、官方 Phoenix 自動下載、預設 Phoenix、解除安裝
│   └── pv-proxy/              # 可選本地 CONNECT + TLS MITM proxy（ring/rustls/tokio）
└── local/                     # gitignore：測試複本、profile、日誌、研究筆記、參考下載
```

## 6. 建置與測試

```powershell
cargo test --workspace --offline
cargo build --workspace --release --offline
```

目前實際執行結果（2026-12-19）：

- `cargo test --workspace --offline`：**138 tests passed（0 failed，另 1 ignored）**
  - `pv-core` 9、`pv-inject` 2、`pv-launcher` 21（另 1 個 `#[ignore]` 是需要網路的 live manifest 測試）、`pv-loader` 32、`pv-plugins` 60、`pv-proxy` 4、`pv-shim` 10。
- `cargo build --workspace --release --offline`：成功（exit 0）。
- `pv-launcher` release：`pv-launcher.exe` 1,319,936 bytes，SHA-256 `f63d0298ab89bb9d…`；GUI 已合併為單一 `Install`（安裝／更新 Installed 版），CLI `install`／`setup` 同步安裝 Installed 版，`install-portable` 保留為開發／隔離指令。
- `pv-shim` release：`pv-shim.exe` 326,144 bytes，SHA-256 `8cc1e9aa6a130ccc…`，PE subsystem 2（GUI），含 `PHOENIXVENCORD_AUTO_INJECT_SHIM_V1` 標記（offset 246000）；單元測試 10 passed；`local/e2e-auto-inject/run-auto-inject-e2e.ps1` 隔離端到端全部通過（一般啟動、`--processStart` + 過濾 `--start-minimized`、非 Phoenix／管理旗標委派、注入失敗 fallback 與 log、官方更新覆寫後重裝、解除安裝還原、缺備份直接 fallback、正式 root hash 前後不變）。
- 官方 Phoenix 下載器：`cargo test -p pv-launcher --offline` 20 passed, 1 ignored（合成 `.distro` fixtures + 本機 HTTP server 測試）＋ live manifest 測試 1 passed（`--ignored`，只抓小型 manifest，輸出 `version=2.0.101989`、`sha256=4872f0c8...`）。
- Access-gate 新增測試：`access_gate::tests::patches_unique_gate_mapper_to_return_no_gate`、`fails_closed_on_missing_or_ambiguous_gate_mapper`；launcher 新增 `launch_prefers_newest_official_and_falls_back_to_env_hint` 與 `.cmd` 內容測試（皆通過）。
- 官方 Phoenix 下載器隔離端到端（CLI，`local/e2e-official-download/`）：空白環境 `install` 下載 231,400,509 bytes、驗證並安裝 26/26 檔案；獨立核對安裝樹 26 檔案 / 748,417,821 bytes、0 雜湊不符、0 缺少、0 多餘；重複 `install` 不下載；`setup` 安裝 Installed 版、建立捷徑、設定 `distribution = "phoenix"`；正式安裝前後檔案數／大小／mtime 不變。GUI 完整下載點擊流程未執行。
- 動態 smoke test 只使用 `local/phoenix-2.0.101652/Discord.exe` 複本；代理不曾注入、修改或終止正式安裝行程，也未啟動新下載的 `Discord.exe`（避免 Known Folder 指向正式資料）。
- 最新封裝（2026-12-20 重建，只放 `local/`、不放在 repo 根目錄）：`local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（2,724,923 bytes，SHA-256 `e977ed81a093a4b443d5bd5a41b7b7ae95f96b2f8cb9410628972bcedf720334`；已排除測試 log 與指向本機測試複本的舊 `Launch-PhoenixVencord.cmd`，該檔由單一 `Install` 自動產生；內含最新 `pv-launcher.exe` 1,319,936 bytes SHA-256 `f63d0298…`、`pv-shim.exe` 326,144 bytes SHA-256 `8cc1e9aa…`、`pv-inject.exe`、`pv_loader.dll`、`pv-proxy.exe`、`config.toml`、`themes/example.theme.css`、`README-BETA.txt`，打包後解壓檢查各檔 SHA-256 與 `target/release` 一致；詳細內容見 `HANDOFF.md`）。

## 7. 引用內容總表（主要引用了什麼）

以下列出本專案主要參考、比對或作為行為基準的內容；所有外部實作均為獨立重寫，未將參考專案的原始碼或二進位納入 repo。

| 引用內容 | 來源 | 使用方式 |
|---|---|---|
| Vencord 外掛行為、設定鍵、UX 與設定頁結構 | 本機上游 `../Vencord/`（`src/plugins/*`、`src/plugins/_core/settings.tsx`、`src/components/settings/tabs/*`；v1.15.22，commit `69557744`，GPL-3.0-or-later） | 作為 44 個外掛、嵌入式 7 分頁與原生選單／Modal 行為基準；各外掛註明對應上游檔案並以 Rust 重寫。 |
| Vencord 授權全文 | `../Vencord/LICENSE` | 保存於 [`licenses/Vencord-GPL-3.0-or-later.txt`](licenses/Vencord-GPL-3.0-or-later.txt)。 |
| PhoeCord v1.3.8 架構、結構化 locator、設定 hook 行為與安裝器 UX | `local/refs/phoecord-downloads/`、`local/refs/phoecord/`；官方 release zip 已驗證 SHA-256（GPL-3.0-or-later；SDK/WIT 為 MIT） | 僅作研究參考、唯讀 oracle 與行為／RVA 對照；未複製程式碼或二進位。授權見 [`licenses/PhoeCord-GPL-3.0-or-later.txt`](licenses/PhoeCord-GPL-3.0-or-later.txt) 與 [`licenses/PhoeCord-NOTICE.txt`](licenses/PhoeCord-NOTICE.txt)。 |
| Sunbird 注入與外掛 runtime 架構 | <https://github.com/sunbird-tools/sunbird>（EUPL-1.2） | 僅比較 APC 注入與 runtime 設計，未複製程式碼。授權見 [`licenses/Sunbird-EUPL-1.2.txt`](licenses/Sunbird-EUPL-1.2.txt)。 |
| Ashcord 代理式外掛架構 | <https://github.com/Tjabooo/ashcord>（MIT） | 僅作 REST/Gateway MITM proxy 與外掛分類參考，未複製程式碼。授權見 [`licenses/Ashcord-MIT.txt`](licenses/Ashcord-MIT.txt)。 |
| cinder 代理式 Phoenix 外掛架構 | <https://github.com/serdeza01/cinder>（Apache-2.0） | 僅作外掛與代理行為比較，未複製程式碼。授權見 [`licenses/cinder-Apache-2.0.txt`](licenses/cinder-Apache-2.0.txt)。 |
| phoenix-themes 的 D3D11 shader hook 主題思路 | <https://github.com/sh-ayu/phoenix-themes>（MIT） | 僅作主題／渲染層研究參考，未複製程式碼。授權見 [`licenses/phoenix-themes-MIT.txt`](licenses/phoenix-themes-MIT.txt)。 |
| Access-gate bypass 行為規則（9 個 experiment 名稱、slot/ref 掃描、evaluator patch bytes） | <https://github.com/Vendicated/DiscordPhoenixPatcher>（查無 LICENSE 檔案） | 作為跨版本行為規則與位址驗證參考；以 Rust 獨立實作於 `crates/pv-loader/src/access_gate.rs`，未複製原始碼或二進位；詳見 [`licenses/README.md`](licenses/README.md)。 |
| Phoenix 安裝器與 `--phoenix` 流程的公開說明 | <https://github.com/Matei02355/Vencord-Phoenix> | 僅參考安裝器偵測 Phoenix 的行為說明，未使用其程式碼。 |
| Phoenix 架構公開報導與公告 | InfoQ <https://www.infoq.com/news/2026/11/discord-rust-rewrite-gpui-zed>、Discord 官方 Trying Phoenix with Nitro Early Access 與 patch notes | 背景資料：Rust + GPUI、Early Access 時間、與 Electron/React Native 的差異。 |
| 本機正式安裝唯讀觀察 | `%LOCALAPPDATA%\Discord\`（dir 名稱、版本、`launcher_settings.toml`、`install-state\*.toml`、`discord-packaging.json`） | 僅讀取版本／設定／布局作為產品設計依據；未修改、未注入、未讀取帳號憑證或個資。 |
| 本機隔離測試複本與分析工具 | `local/phoenix-2.0.101652/`、`local/notes/`、`local/tools/` | 動態 smoke test、PE/Capstone 靜態分析、RVA/ABI 證據。 |
| 上游參考二進位的 ABI/RVA 事實 | 本專案自己的 PE scanner、Capstone、IDA 資料庫與隔離測試 | 用於 2.0.101652 的 hook/UI/選單定位；不提交二進位。 |

完整授權檔案與說明見 [`licenses/README.md`](licenses/README.md)。

## 8. 本機環境觀察與已知限制（唯讀）

| 項目 | 正式安裝觀察 | 隔離測試複本 |
|---|---|---|
| 路徑 | `%LOCALAPPDATA%\Discord\phoenix-2.0.101989\` | `local/phoenix-2.0.101652/` |
| 版本 | `2.0.101989` | `2.0.101652` |
| 說明 | 目前正式安裝；代理僅唯讀分析 | 所有動態測試只用此複本 |
| Discord launcher 設定 | `launcher_settings.toml`：`distribution = "phoenix"`（`.pv-backup` 存在） | 由本地啟動器控制 |
| install-state | `app.toml next = "1.0.9275"`、`phoenix.toml next = "2.0.101989"`、`handoff.toml` 記錄 `phoenix -> app` | 不適用 |
| 資料根目錄（觀察） | `%LOCALAPPDATA%\Discord-PhoenixData\` | `%LOCALAPPDATA%\DiscordPhoenix\` |

已知限制與未驗證項目：

- Access-gate bypass 對 blocked / 非 Nitro 帳號的實際效果尚未由代理動態驗證（需隔離帳號或 VM）；使用者回報 2.0.101989 重啟仍 No Access 後已追加 `ClientAccessGate` mapper patch（見 §4.3），待使用者以新封裝更新 Installed 版後重啟驗證。
- 正式安裝 2.0.101989 的嵌入式 GPUI / 右鍵選單 / 網路 hook RVA 尚未逐一移植；目前完整動態驗證的基準仍是 2.0.101652 複本。
- 2.0.101989 直接引用 experiment 字串的函式是否需要額外修補仍屬未知；目前除 slot-reference evaluator 外，另以 mapper patch 繞過元件位元組消費者。
- 登入狀態下的完整 REST/Gateway 改寫行為、本機複本登入狀態差異根因仍待釐清。
- `Plugins` 搜尋輸入框 ABI、`settings_visibility`/`page_changed` RVA 與部分精細 UI 尚待研究。
- 官方 Phoenix 自動下載器已在隔離環境完成完整 231 MB `full.distro` 的 CLI 端到端下載安裝（26/26 檔案逐一核對、重用既有安裝、`setup` 安裝 Installed 版）；尚未在乾淨機器啟動官方啟動器驗證是否辨識手動安裝的 `phoenix-<version>` 目錄，下載器也不寫入 `installer.db`。GUI 完整下載流程尚未實機點擊（底層由單元測試與 CLI 端到端覆蓋）。詳見 [`docs/technical/official-phoenix-downloader.md`](docs/technical/official-phoenix-downloader.md)。
- 正常開啟自動注入（`pv-shim`）已在 `local/` 隔離 fixture 通過單元與端到端測試，但代理依安全規則未在正式安裝部署或啟動正式 Discord；官方更新是否會覆寫 root `Discord.exe`、以及重導向 `%LOCALAPPDATA%` 下的行為仍屬未知。既有 Installed 版使用者需以新封裝重跑 `pv-launcher.exe install`（或 `setup`／GUI `Install`）才會部署 `pv-shim.exe`、新版 `pv_loader.dll` 與自動注入。詳見 [`docs/technical/auto-inject.md`](docs/technical/auto-inject.md)。

## 9. 分階段計畫

1. **Phase T（已完成大部分）**：PE 定位、注入、detour、網路 hook、access-gate、原生 UI 與彈窗 PoC。
2. **Phase 1–2（已完成）**：核心 crate 與網路／Gateway 層 44 個外掛、單元測試與隔離 smoke test。
3. **Phase 3（核心已完成）**：原生 GPUI UI、右鍵選單、Modal、跨版本 access-gate 與 Launcher/安裝器（Portable/Installed、既有 Phoenix 使用、官方 Phoenix 自動下載、預設 Phoenix、解除安裝）；剩餘項目（2.0.101989 原生 hook 移植、blocked 帳號與官方啟動器／GUI 實機驗證）列入 Phase 4。
4. **Phase 4（進行中／後續）**：移植其餘可等價重現的 Vencord 外掛、2.0.101989 原生 hook 定位、精細 UI 還原、隔離帳號動態驗證、GUI 完整下載安裝點擊測試與封裝發佈。

## 10. 風險與注意事項

- 修改 Discord 用戶端可能違反服務條款，使用風險自負；僅供個人研究／自用。
- Phoenix 是閉源且快速更新；RVA 與 ABI 可能每次版本變動，需持續以 fail-closed 方式檢查。
- Vencord 與 PhoeCord 為 GPL-3.0-or-later；若未來直接納入衍生程式碼，需遵守相容授權與標註。其他參考專案（MIT／Apache-2.0／EUPL-1.2）也必須保留對應授權與標註。
- 不散佈 Discord 二進位、遊戲檔案、token、Cookie、帳號 ID、真實個人路徑或個資；repo 內的參考資料僅為文件與公開授權文字。

## 11. 相關文件

- [`TODO.md`](TODO.md)：待辦清單與目前主線。
- [`HANDOFF.md`](HANDOFF.md)：交接報告、RVA/ABI 證據、資源路徑與已執行測試。
- [`docs/technical/README.md`](docs/technical/README.md)：技術報告索引（含 [`embedded-gpui-settings-2.0.101652.md`](docs/technical/embedded-gpui-settings-2.0.101652.md)、[`access-gate-bypass.md`](docs/technical/access-gate-bypass.md)、[`official-phoenix-downloader.md`](docs/technical/official-phoenix-downloader.md)、[`auto-inject.md`](docs/technical/auto-inject.md)）。
- [`licenses/README.md`](licenses/README.md)：參考專案授權與引用說明。
- [`AGENTS.md`](AGENTS.md)：代理工作規則與安全限制。
