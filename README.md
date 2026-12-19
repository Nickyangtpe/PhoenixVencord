# PhoenixVencord

> 把 Vencord 的外掛能力帶到 Discord 新版原生用戶端 **Discord Phoenix**（Rust + GPUI）的移植專案。
> **最終目標：讓幾乎所有 Vencord 插件都能移植到 Phoenix；使用體驗要與原版 Vencord 幾乎一樣（只是換成 Phoenix 版），並且提供安裝器可直接安裝。**
> 做法：**先測試與驗證，再逐步完成移植；完整移植放在最後階段。**
> 目前階段：**Beta v0.1.0-beta.2**（44 個內建外掛、103 個單元測試、網路/Gateway/ManaTheme hook、**7 個嵌入式原生 GPUI 設定頁面**、**原生右鍵選單 Hook** 與 **自訂 Modal/MessageBox 彈窗引擎** 已於 `local/` 複本實機驗證通過；後續持續完善架構與功能，再推進精細 UI 還原與安裝器）。

本文件記錄截至 **2026-12-19** 的研究結果、本機唯讀觀察、可行性分析與移植路線圖。
所有「未驗證」的推論都明確標示；不要把它們當成已證實的事實。

---

## 1. 現況摘要

- Discord Phoenix 是 Discord 官方以 **Rust** 從頭改寫的新用戶端，桌面端以 **GPUI** 繪製 UI，取代舊的 Electron（`app.asar`）架構；行動端取代 React Native。
- Phoenix 自 **2026-12-10** 起對 Nitro 訂閱者開放 Early Access（Desktop / iOS / Android；各媒體對 Linux 是否在第一波有互相矛盾的說法，視為未定）。
- **Vencord 原本的注入方式在 Phoenix 上完全失效**：Vencord 依賴 Electron 的 `preload`、Discord 網頁版的 webpack 模組與 React/DOM，以及 CSS 注入。Phoenix 主介面是編譯後的 Rust 原生程式，沒有 JavaScript 執行環境、沒有 webpack、沒有 `app.asar`。
- 因此移植不是「把 Vencord 打包進去」，而是**用新的機制重現 Vencord 外掛的行為**：
  - 網路層外掛（REST / Gateway 事件）→ 可透過**本機代理（MITM）**重現（如同 Ashcord / cinder 的做法）。
  - UI / 主題 / 需要 React 元件的外掛 → 需要針對 GPUI 原生介面做二進位修補、注入或自行實作 UI 層（高難度、版本脆弱），列為後期階段。
- 目標：**把 Vencord 的插件還原到 Phoenix 上，最終涵蓋幾乎所有插件**。先從網路層可移植的外掛開始測試與實作，逐步擴充；UI／原生層與完整移植排在最後。
- **產品體驗要求（使用者 2026-12-19 補充）**：最終成品要像原版 Vencord 一樣好用，包括外掛設定介面、外掛開關與安裝流程；安裝時提供安裝器一鍵完成（偵測 Phoenix、安裝 loader/runtime、建立捷徑、更新與解除安裝），而不是要求使用者手動注入 DLL。

## 2. 本機環境與身分識別（唯讀觀察）

以下為 2026-12-19 對本機安裝的唯讀檢查結果；**未啟動、未修改、未注入任何 Phoenix 行程**，也未更動正在運行的 Discord。

| 項目 | 值 |
|---|---|
| 安裝目錄 | `%LOCALAPPDATA%\Discord\phoenix-2.0.101652\` |
| 主程式 | `Discord.exe`，PE x64，**534,979,000 bytes** |
| FileVersion / ProductVersion | `2.0.101652` |
| SHA-256 | `5936E95F13AA4112B1115AFC9C2BD158B7D802681145F73D2F823DD202CE93B0` |
| `launcher_settings.toml` | `distribution = "phoenix"` |
| `install-state\phoenix.toml` | `next = "2.0.101652"` |
| `discord-packaging.json` | `channel: stable`, `platform: win`, `runtime_executable: Discord.exe`，含 helper DLL/EXE 的 preserved SHA-256 |
| 使用者資料（整合安裝） | 實際資料根目錄為 `%LOCALAPPDATA%\Discord-PhoenixData\`（`accounts`、`device_prefs.json`、`logs`、`cache` 等）；`%APPDATA%\discord\phoenix\` 另有 `roaming_prefs.json`、`session.json`、`accounts.json`、`accounts/` |
| 使用者資料（複本/獨立執行） | `%LOCALAPPDATA%\DiscordPhoenix\`（無連字號），與整合安裝分離 |
| 同目錄其他檔案 | `DiscordHook.dll`、`DiscordHook64.dll`、`DiscordHookHelper(64).exe`、`DiscordSystemHelper.exe`、`discord_media.exe`、`discord_media_core.dll`、`modules\discord_clips-0\`、Krisp `.kef` 模型、`video-codec-probe.exe` |

> 隱私：`roaming_prefs.json` 含有帳號相關設定（例如主要帳號 ID），**不得**把其內容或路徑中的使用者名稱寫進 repo。

### 2.1 從 `Discord.exe` 字串得到的架構線索（觀察）

- 內部路徑：`external/+desktop_crates+ld_desktop_src/misc/incubator/libdiscord/desktop/...`，內含 vendored 的 `vendor/gpui-pre`（GPUI）。
- 版本字串：`discord-desktop-phoenix@0.1.0-dev.20261211181015.2026-12-11.g5d078b9+integrated...`，Sentry release：`release/phoenix_desktop/stable`。
- **沒有** Electron / `app.asar` / `webpack` / QuickJS / V8 JS runtime 的跡象（`electron` 字串只出現在舊 Electron 工作階段同步訊息）。
- 有 `webview.rs`（`discord-desktop-platform`），但 Go-To 是內嵌卡片/活動頁（"card entry's page"），且主程式會拒絕對卡片頁做 DevTools 呼叫；**主 UI 不是 WebView**。
- 網路堆疊：`reqwest 0.13.5`、`hyper-util 0.1.21`、`tokio-tungstenite 0.30.0`、`rustls 0.23.46`、`rustls-native-certs 0.8.5`（Windows 憑證存放區）、`aws-lc-rs 1.18.2`、`zstd`、`discord_erlpack`（ETF）。
- 端點字串：`https://discord.com/api/v9`、`wss://gateway.discord.gg`、`wss://remote-auth-gateway.discord.gg/?v=2`、`https://latency.discord.media/rtc`、`https://router.discordapp.net`，以及 staging / localhost 開發端點（`127.0.0.1:3000` 等）。
- 讀取 Windows 系統代理設定：登錄檔 `HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings` 的 `ProxyEnable` / `ProxyServer` / `ProxyOverride`（`hyper-util` 代理比對、updater 的 proxy 字串）。
- 環境變數 `DISCORD_USER_DATA_DIR` 存在；另有單一實例鎖與「每個 data root 的 session slot」字串。
- CLI 相關字串：`--enable-logging`、`--console`、`--help` / `-h`、`--startup-self-test`、`--krisp-self-test`、`--update`。
- 實驗旗標名稱：`2026-11-phoenix-app-access`、`2026-12-phoenix-app-access-desktop`、`2026-11-phoenix-rollout`、`2026-12-phoenix-rollout-desktop`、`2026-11-phoenix-switch-entrypoint`（與 Vendicated 的 DiscordPhoenixPatcher 目標一致）。
- 本機 RPC 相關字串：`rpc: ports 6463-6472`、`rpc: an account listens on 127.0.0.1`、`HTTP/1.1 101 Switching Protocols`（Discord RPC 伺服器）。
- SuperProperties 欄位清單含 `has_client_mods`（Phoenix 可能會回報是否有用戶端修改，需進一步確認）。

### 2.2 推論與未知（尚未實測）

- **推論**：字串中的 `DISCORD_USER_DATA_DIR` 推測不是 Phoenix 的資料根目錄覆寫（實測 `--help` 時未生效，日誌仍寫到 `%LOCALAPPDATA%\DiscordPhoenix\logs`）；待進一步驗證其真正用途。
- **推論**：因為使用 `rustls-native-certs` 讀 Windows 憑證存放區，若將自簽 CA（限制在 `discord.com` / `discordapp.com` / `discord.gg`）加入目前使用者的信任根，MITM 代理在 TLS 層可能可行；但**尚未驗證** Phoenix 是否另有憑證 pinning。
- **推論**：`hyper-util` 會讀取全域 Windows 系統代理，故「改系統代理」會同時影響正在運行的用戶端（不允許）；需要逐行程攔截（例如 WinDivert/重導向）或在隔離的 OS 帳戶/VM 中測試。
- **未知**：Phoenix 是否接受命令列 `--proxy-server`（字串中找不到）；是否讀取 `HTTPS_PROXY` 環境變數；是否使用 HTTP/2 或 QUIC 於 Gateway；Gateway 實際編碼/壓縮組合；`has_client_mods` 何時為 true。
- **未知**：非 Nitro 帳號、Linux 版本狀態、Phoenix 之後是否會開放擴充機制。

### 2.3 首次隔離動態測試（2026-12-19，觀察）

- 已將 `phoenix-2.0.101652` 完整複製到 `local/phoenix-2.0.101652/`（複本 `Discord.exe` SHA-256 與原檔一致）。
- 以該複本執行 `Discord.exe --help`（唯讀 CLI 查詢，未影響執行中的原始用戶端 Process 33688）：
  - 複本執行時日誌寫入 `%LOCALAPPDATA%\DiscordPhoenix\logs\`（新資料夾），**沒有**寫入原安裝在 `%LOCALAPPDATA%\Discord\...` 或執行中用戶端的資料；可作為隔離測試方向，但仍需確認是否會與未來執行的複本共用資料。
  - 程序很快自行結束；內建 updater 報告 `install=standalone`, `Updates are off`。
  - 版本資訊：`version=0.1.0`、`sha=5d078b930953ca14233a6ffbad37d9658dde23c4`、`client_build_number=693288`、voice engine `PhoenixMediaEngine (rust, linked)`、正式環境 endpoints：`discord.com` / `gateway.discord.gg` / `remote-auth-gateway.discord.gg`。
- `--help` 顯示的 CLI 參數（重要）：
  - UI：`--theme dark|light|midnight|darker`、`--size WxH`、`--no-store`、`--secrets auto|keychain|file`、`--logout`、`--start-minimized`、`--no-tray`、`--in-window-popups`
  - 多帳號／多開：`--account USER_ID`、`--open-account USER_ID`、**`--multi-instance`**（可在既有實例旁再開一個）
  - 診斷：`--diag-dump PATH.json`、`--enable-logging`、`--print-voice-engine`、`--bench [--bench-pages N] [--bench-out PATH] [--bench-channel ID]`
  - 其他：`discord://URL`、`--url -- discord://URL`、`--share-text`、`--share-files`
  - 環境變數：`LIBDISCORD_ENV=local`、`LIBDISCORD_FAKE_AUDIO`、`LIBDISCORD_FAKE_VIDEO`
- 注意：執行複本時仍可能在 `%LOCALAPPDATA%\DiscordPhoenix` 建立日誌／`.roaming-moved`；後續測試前先確認其資料根目錄與原用戶端完全分離。

### 2.4 隔離啟動與代理行為測試（2026-12-19，觀察）

- **資料根目錄分離（重要）**：
  - 原安裝（整合在 Electron 安裝目錄的 Phoenix，執行中的用戶端使用）的資料根目錄是 `%LOCALAPPDATA%\Discord-PhoenixData\`（內含 `accounts`、`device_prefs.json`、`logs`、`app.lock`、`app.port` 等）。
  - 從 `local\phoenix-2.0.101652\` 啟動的**複本行程**實際使用 `%LOCALAPPDATA%\DiscordPhoenix\`（無連字號），會自動建立 `logs`、`device_prefs.json`、`cache`、`clips`、`modules`、`voice-data` 等，與原用戶端資料分離。
  - 因此目前可安全地用「複製到 `local/`」的方式做隔離動態測試；但每次啟動前仍要先確認日誌路徑在 `DiscordPhoenix` 而非 `Discord-PhoenixData`。
- 複本以 `--multi-instance --no-store --secrets file --start-minimized` 可完整啟動（登入前的視窗）：
  - 啟動日誌：`startup: fully loaded at 244 ms (signed out)`、`main init 62`、`interactive 244`；GPU 以 D3D11 在 RTX 5060 Ti 上初始化；`video-codec-probe.exe` 使用複本目錄下的 helper；`clips` 載入複本目錄的 `modules\discord_clips-0`。
  - 視窗顯示後約 6 秒收到 `Quit`（`quit: closing every window ... windows:1, accounts:1`）並正常結束；測試中以 `Stop-Process` 只結束複本路徑下的行程，未影響其他行程。
- **代理行為（觀察／推論）**：
  - 日誌出現 `target: "net::proxy"`：`proxy auto-config unavailable; using the manual settings`、`error: "auto-detect: WinHttpGetProxyForUrl: 0x80072F94"`，代表 Phoenix 會嘗試 WinHTTP 自動代理設定（PAC/WPAD），失敗時改用手動設定（Windows Internet Settings 登錄檔）。
  - 以環境變數 `HTTP_PROXY` / `HTTPS_PROXY` / `ALL_PROXY` 指向 `127.0.0.1:18888` 的測試監聽器，啟動複本 9 秒內**監聽器收到 0 個連線**；推論 Phoenix 不採用這些環境變數（或 signed-out 畫面未發出網路請求），總之不能依賴環境變數代理。
  - 尚未測試：在系統 Internet Settings 設定手動代理（會影響全域，包括正在運行的用戶端，需隔離 Windows 帳戶或 VM 才能測）、自訂 CA（`rustls-native-certs` 讀 Windows 憑證存放區）是否被接受、是否有憑證 pinning。

### 2.5 系統代理 + 自訂 CA（MITM）測試（2026-12-19，觀察）

（測試時使用者已關閉所有 Discord；測試在 `finally` 中還原系統代理設定並移除測試 CA。）

- **Phoenix 會使用 Windows 系統手動代理**（`HKCU\...\Internet Settings` 的 `ProxyEnable` / `ProxyServer` / `ProxyOverride`）：將代理指向本機 `127.0.0.1:18899` 後，複本發出 `CONNECT status.discord.com:443`、`CONNECT discord.com:443`、`CONNECT cdn.discordapp.com:443` 等請求。
- **自訂 CA 被接受**：把測試 CA 加入 `Cert:\CurrentUser\Root` 後，`rustls-native-certs`（libdiscord）對 `status.discord.com`、`discord.com`、`cdn.discordapp.com` 的 TLS 握手成功（MITM 解密看到 HTTP 請求）。→ 代理式外掛在 TLS 層可行，**未觀察到憑證 pinning**（至少 API/CDN/status 主機沒有）。
  - 測試用憑證的 SAN 未涵蓋的無關網域（`beacons*.gvt2.com`、`reddit.com`、`redditstatic.com`、`matrix.redditspace.com` 等）TLS 失敗屬預期；這些來自內嵌 WebView/Chromium 的卡片或活動內容，也說明 WebView 頁面會走同一系統代理。
- **重要風險：複本會自動使用真實已登入帳號**。即使資料根目錄獨立、且傳入 `--secrets file`，複本仍從 OS keychain（Windows 認證管理員）取得現有帳號 token 並自動登入，發出帶 `Authorization` 的 `/api/v9/science` 等請求。因此：
  - 複本測試會以使用者真實帳號連線到 Discord，可能被視為新的工作階段或產生遙測。
  - **絕對不要在複本上執行 `--logout` 或任何憑證操作**，OS keychain 與正式用戶端共用，可能導致正式登入被登出。
  - 要完全不使用真實帳號，必須用獨立 Windows 帳戶或 VM，或先研究如何讓 Phoenix 不讀 OS keychain（未知）。
  - 測試擷取到的任何 proxy log 可能含 token，已在測試後刪除；代理工具必須遮罩 `Authorization` / `Cookie` 等標頭。
- `status.discord.com` 請求的 User-Agent 顯示 Electron 相容字串（Discord/1.0.9273、Electron/44.12.1）；CDN/WebView 請求則是 Chrome UA（Chrome/159）；libdiscord 的 API 請求走自己的 HTTP stack。
- 觀察到 libdiscord 在啟動後會呼叫 `POST /api/v9/science`（遙測）與 `/error-reporting-proxy/web`；NoTrack 類外掛有明確的攔截目標。
- 測試後已還原：`ProxyEnable=0`、`ProxyServer` 清空、`ProxyOverride` 清空，且已移除 CurrentUser Root/My 中的測試 CA 與憑證。

### 2.6 原生注入與 access gate 定位 PoC（2026-12-19，觀察）

- 使用者提供本機 IDA Pro 9.4：`%APPDATA%\Hex-Rays\IDA Pro`（已確認 `idat.exe`、Windows x64 處理器模組、Hex-Rays 外掛與 Python 3.11 存在；另提供 `mcp-plugin.py`，但本輪先用 headless `idat -A -S` 建立資料庫，分析 534 MB 主程式可能需較長時間）。
- 建立最小原生 PoC（Rust，無外部 crate；原始碼在 `crates/pv-inject`、`crates/pv-loader`）：
  - `pv-inject`：以 `CreateProcessW(CREATE_SUSPENDED)` 啟動 `local/phoenix-2.0.101652/Discord.exe`（參數 `--multi-instance --no-store --secrets file --start-minimized`），在目標行程配置 DLL 路徑，`QueueUserAPC(LoadLibraryW)` 後 `ResumeThread`。此流程與 Sunbird、PhoeCord 文件所述相同。
  - `pv-loader`：`DllMain` 內同步解析已映射 PE、執行結構化 locator，另起執行緒寫出僅含 RVA/狀態的日誌；不讀取帳號或 token。
- **在 2.0.101652 上實際定位結果（觀察）**：
  - `desktop_access_gate_blocked` 字串 RVA `0x13ad3248`（`.rdata`）。
  - 唯一 RIP-relative `lea rcx, [rip+...]` 位於 RVA `0x757f654`，所屬 page function 範圍 `0x757f59f..0x757f673`。
  - 此版本的 compiler 已把 <=64-byte stub inline 掉：page 直接兩次 `call 0x757ce62`，第一次呼叫後緊接 `cmp al, 2`（`3C 02`），符合 PhoeCord/Sunbird 的 inlined 形狀；第二個呼叫後是 `test al, 1`。
  - 以 Capstone 反組譯 page function 確認語意（觀察 + 推論）：第一次 `reader()` 回傳 `2` 時直接 `je` 到函式結尾（不設 blocked 狀態）；否則第二次 `reader()` 測試 bit0，若為 1 才寫入 `[rsi+0x30..0x40]` 狀態並呼叫輸出 `desktop_access_gate_blocked` 的函式 `0x151161da0`。因此把 reader 入口改成回傳 `2` 會讓兩次呼叫都走第一個 early-return，理論上等於 bypass（**尚未以 blocked 帳號動態驗證**）。
  - 因此 `ClientAccessGate` reader RVA = **`0x757ce62`**；reader 開頭原始 bytes 為 `55 56 57 53 48 83 ec 68 ...`（正常函式 prologue，非 stub）。
- **動態注入實測（僅 `local/` 複本；測試後只終止該路徑行程）**：
  - `PV_MODE=probe`：DLL 成功載入並定位到 reader RVA `0x757ce62`；`Discord.exe` 與其同路徑子行程持續運行，日誌完整寫出，無 crash。
  - `PV_MODE=hook`：`DllMain` 同步安裝 14-byte 絕對跳轉 `FF 25 00 00 00 00 <hook_addr>` 到計數 hook（回傳 `eax=2`）；`early_install` 花費約 **327 ms**；讀回記憶體確認 patch 已寫入；Discord 行程持續存活 20 秒以上且無 crash。
  - `PV_MODE=patch`：`DllMain` 同步把 entry 改成 `B0 02 C3`（`mov al, 2; ret`）；`early_install` 約 **359 ms**；讀回 bytes 為 `b0 02 c3 53 48...`；行程持續存活，無 crash。
  - **未觀察到 hook 被呼叫**（20 秒內 hits=0）：可能因為此複本帳號本來就有存取權，gate 頁面/檢查路徑未被執行，或呼叫時機晚於觀察窗；因此「 bypass 實際效果」在目前帳號上**尚未獨立驗證**，不可宣稱已繞過存取閘門。已驗證的是：注入、PE 解析、locator、patch 安裝、穩定性。
- 測試日誌（`local/pv-probe.log`、`local/pv-hook.log`）只含 RVA、位址、狀態與計數，不含 token/帳號資訊；未修改原安裝、未讀取憑證檔案。

### 2.7 網路 hook 目標與 detour 機制驗證（2026-12-19，觀察）

- 以 PhoeCord 官方 release v1.3.8 的唯讀命令 `phoecord check <local Discord.exe>` 作獨立參考（隔離的 `PHOECORD_CONFIG`/`PHOECORD_DATA`、不注入、不連網），取得 2.0.101652 的結構化 locator 目標，並用本專案自己的 PE scanner / Capstone 驗證函式邊界與開頭 bytes。**PhoeCord 只作參考與測試對照，未把其程式碼或二進位納入 repo。**
  - `http_send` RVA `0x0e982640`；`http_poll` vtable `0x17d1c5d0` / poll RVA `0x0e9a1940`；http request layout size `0x168`（body `+0x78`, url `+0xb0`, method `+0xf8`）；http response layout `Streamed { status: 0x1c0 }`。
  - `rust_alloc` `0x075653b0`、`rust_dealloc` `0x07565410`。
  - `gateway_inflate` `0x0e8881c0`、`gateway_frame` `0x0e8b2020`、`gateway_send` `0x0e8abc30`、`gateway_send_text` `0x0e8bbb20`。
  - `client_state` `0x0e870df0`（state arg 1, `guild_versions +0x88`）；`bytes_static_vtable` `0x181fb770`；`frame_schedule` `0x09100d30`；`app_notify` `0x0a8f9b60`。
  - PhoeCord `sigs` 在此 build 回報 129/129 structural locators found（另有部分 UI 選單/渲染 locator missed，狀態與其 README 2.0.101652 相符）；`check` 回報 16/16 structural hook locators found。
- 實作可重用 12-byte inline detour（本專案自寫，Rust/winapi FFI）：`mov rax, imm64; jmp rax` 覆寫函式入口，於 `VirtualAlloc` 頁面建立 detour stub（儲存 rax/flags、atomic 計數、跳 trampoline）與 trampoline（複製被覆寫的 12 bytes 後跳回原函式 +12）。只針對開頭 12 bytes 為完整指令邊界且無 RIP-relative 的目標；套用前驗證原始 bytes，不符則 fail closed。
- **動態驗證（僅 `local/` 複本）**：
  - `PV_MODE=alloc-hook` 對 `rust_alloc` 安裝 detour：`DllMain` 階段完成（約 <1 ms），過程中共觀察到 **43,117 次**呼叫；`Discord.exe` 行程群存活 30 秒以上、無 crash，計數持續增加；證明 detour stub + trampoline + 還原執行流程在真實 Phoenix 2.0.101652 上可用。
  - `PV_MODE=net-hook` 對 `gateway_send_text` 安裝 detour：patch 寫入成功、行程存活無 crash，但 30 秒內 hits=0。原因是此次以 `--multi-instance --no-store --secrets file --start-minimized` 啟動的複本日誌顯示 `signed out`、`http 0 req`，沒有 gateway 連線；因此網路 hook 的「實際收到/改寫封包」尚未在登入狀態下驗證。
  - **矛盾/修正**：2.5 曾描述複本會自動取得 keychain token 並發出帶 `Authorization` 的 `/science` 請求；但上述啟動參數下的日誌明確記載 signed out 且 http 0 req。可能與啟動參數或 profile/憑證狀態有關，**尚未釐清**；在釐清前仍不得讀取/操作憑證，也不對正式用戶端做任何測試。
  - `local/notes/` 保存了 PhoeCord `check`/`sigs` 的唯讀輸出（僅位址/狀態，無帳號資料），以及 `local/tools/scan_refs.py` 可重用的 PE/Capstone 分析工具。

### 2.8 Phase 1 基礎框架與多點網路 Detour 動態驗證（2026-12-19，觀察）

- **核心框架與第一批從零實作的 Vencord 外掛（24 個測試全數通過）**：
  - `crates/pv-core/`：`Plugin` trait、`PluginMeta`、`SettingDef`/`SettingValue`、TOML 設定（`Config`）、路由正規化與萬用字元比對（`normalize_route`/`route_matches`）、事件型別（`RestRequest` / `RestResponse` / `GatewayDispatch` / `GatewaySend`）與 `Chain` 執行鏈。
  - `crates/pv-plugins/`：依 `../Vencord/src/plugins/` 行為自行從零實作 6 個代表性外掛並附單元測試：
    - `noTrack`（`_core/noTrack.ts`）：攔截 `POST /science`、`POST /metrics`、`POST /error-reporting-proxy*`；支援 `allowBadgeTracking` 僅保留 badge 事件。
    - `silentTyping`（`silentTyping/index.tsx`）：攔截 `POST /channels/*/typing` 本地回覆 204，支援 `showTypingIn` 白名單。
    - `unindent`（`unindent/index.ts`）：改寫 `POST /channels/*/messages` 與 `PATCH /channels/*/messages/*` 的 fenced codeblock 共同縮排。
    - `messageLogger`（`messageLogger/index.tsx`）：快取 `MESSAGE_CREATE`（上限 512 筆 FIFO）、於 `MESSAGE_UPDATE` 保留舊內容、於 `MESSAGE_DELETE` 攔截刪除並忽略 bot。
    - `noReplyMention`（`noReplyMention/index.tsx`）：為帶 `message_reference` 的回覆訊息設定 `allowed_mentions.replied_user = false`，支援 `userList`/`shouldPingListed`。
    - `clearURLs`（`clearURLs/index.ts`）：清除發出訊息中常見追蹤參數（`utm_*`、`fbclid`、`gclid`、`si` 等）。
  - `crates/pv-proxy/`：以 `ring`（ECDSA P-256 + X.509 `NameConstraints` 限 Discord 網域）+ `rustls` + `tokio` 實作可選備援本地 `CONNECT` + TLS MITM 代理，不依賴外部 OpenSSL。本機端對端 TLS MITM 測試驗證 `/science` 204、`/typing` 204、`/messages` Unindent 改寫三條路徑同時成立。
- **多點原生網路 Hook Detour 動態驗證（`2.0.101652` 複本）**：
  - 將 `crates/pv-loader/src/detour.rs` 抽成獨立模組，支援任意 `>=12` bytes 且無 RIP-relative 指令的 prologue 長度搬移（`http_send` 12B、`http_poll` 12B、`gateway_send_text` 12B、`gateway_inflate` 19B）。
  - 以 `pv-inject.exe` 啟動 `local/phoenix-2.0.101652/Discord.exe`（`PV_MODE=net-hook`、`--multi-instance --no-store --secrets file --start-minimized`），在 `DllMain`（`0 ms`）同時安裝 4 個網路 hook，8 秒內觀察到全部命中且行程存活無 crash：
    - `http_send`（RVA `0x0e982640`）：59 hits
    - `http_poll`（RVA `0x0e9a1940`）：195 hits
    - `gateway_send_text`（RVA `0x0e8bbb20`）：8 hits
    - `gateway_inflate`（RVA `0x0e8881c0`）：25 hits
  - 確認日誌寫入 `%LOCALAPPDATA%\DiscordPhoenix\logs\libdiscord.log`，且無任何非 `local/` 行程受影響；測試後已結束複本行程並清理臨時 log。
- **ABI 探針與 `pv-core::Chain` 乾跑驗證（`PV_MODE=abi-probe`，2026-12-19，觀察）**：
  - 在 `crates/pv-loader/src/detour.rs` 新增 `install_observer_detour`（保存 `rcx/rdx/r8/r9/r10/r11/rax/rflags`，呼叫 observer 後透過 trampoline 繼續執行原函式）。
  - 於 `2.0.101652` 複本動態驗證並接上 `pv-core::Chain`：
    - `http_send`（`rdx` = Request struct）：確認 `req + 0xb0` 的 Rust `String` 記憶體布局為 `(cap, ptr, len)`（`ptr` 在第 1 個 `usize`、`len` 在第 2 個），可正確讀出請求 URL；`req + 0xf8` 首 byte `0x01` 對應 `GET`、`0x02` 對應 `POST`。
    - 接上 `pv-core::Chain` 乾跑（不改寫記憶體、不記錄 token/ID）：`POST /science` 實測回傳 `Reply(204)`，其餘 `GET /promotions`、`GET /quests/@me` 等回傳 `Pass`。
    - `gateway_send_text`（`r8` = Rust `String` 指標，`ptr_idx=1`）：實測讀出 `op=40`（`len=34`、`len=81`）等 JSON 幀。
    - `gateway_inflate`（`r8` = buffer `ptr`、`r9` = `len`）：實測讀出首幀 `28 b5 2f fd`（zstd magic header）與後續串流 zstd frame。
  - 新增 `crates/pv-launcher/`（唯讀探索 `%LOCALAPPDATA%\Discord\phoenix-*` 與強制檢查 `local/` 隔離路徑），全 workspace 26 個單元測試全數通過。

### 2.9 主動網路攔截（`PV_MODE=net-active`）與第 2 批外掛（2026-12-19，觀察）

- **新增 3 個從零實作的 Vencord 外掛（全 workspace 增至 9 個外掛、32 個單元測試全數通過）**：
  - `sendTimestamps`（`../Vencord/src/plugins/sendTimestamps/index.tsx`）：將訊息中的 `` `HH:MM` `` / `` `H:MM AM/PM` `` 轉換為 Discord `<t:UNIX:t>` 時間戳（支援 12/24 小時制與跨日進位）。
  - `anonymiseFileNames`（`../Vencord/src/plugins/anonymiseFileNames/index.tsx`）：在 `POST /channels/*/attachments` 與 `POST /channels/*/messages` 匿名化上傳檔名（支援 `random` / `consistent` / `timestamp` 模式，保留 `.tar.*` 等複合副檔名）。
  - `textReplace`（`../Vencord/src/plugins/textReplace/index.tsx`）：依設定檔 `stringRules`（`find=replace`）改寫送出/編輯訊息內容。
- **`http_send` body 與 `bytes::Bytes` ABI 驗證（2.0.101652，Capstone + 實機觀察）**：
  - `req + 0x78` 為 body discriminant：`2` = 無 body（`GET` 請求實測 `body_disc=2`）、`3` = `bytes::Bytes`（`POST /science` 實測 `body_disc=3`）。
  - `req + 0x80`（`body_disc=3`）為 32-byte `bytes::Bytes` 結構 `(vtable, ptr, len, data)`，實機讀出並解析 `POST /science` JSON（`json=true`）；另確認 `.rdata` `0x181fb770` 為 `bytes::Bytes::from_static` vtable（`[0]=0x111762e0` clone、`[3]=0x224dd0` no-op）。
- **`PV_MODE=net-active` 隔離動態驗證（`local/phoenix-2.0.101652/Discord.exe`）**：
  - 啟用 `http_send`、`gateway_send_text`、`gateway_inflate` 三條 hook 並對 `ChainOutcome::Reply { status: 204 }` / `Drop` 執行 in-place URL 阻斷改寫（`http://127.0.0.1:0/pv-blocked`）、對 `ChainOutcome::Changed` 執行 in-place body / gateway JSON 改寫。
  - 實測 10 秒運行無 crash（`local_pids=13980,33192`），`POST /science` 實際命中並輸出 `chain=Reply(204) [blocked-in-place]`，同時觀察到 `gateway_send_text`（`op=2/3/4/40/41`）與 `gateway_inflate`（`28 b5 2f fd` zstd 幀）正常運作；`%LOCALAPPDATA%\DiscordPhoenix\logs\libdiscord.log` 無異常錯誤。

### 2.10 `gateway_frame` 入站派發攔截、大緩衝改寫與第 3 批外掛（2026-12-19，觀察）

- **新增 3 個從零實作的 Vencord 等價外掛（全 workspace 增至 12 個外掛、35 個單元測試全數通過）**：
  - `silentMessageToggle`（`../Vencord/src/plugins/silentMessageToggle/index.tsx`）：於 `POST /channels/*/messages` 自動附加 `SUPPRESS_NOTIFICATIONS`（`flags |= 4096`）。
  - `gameActivityToggle`（`../Vencord/src/plugins/gameActivityToggle/index.tsx`）：於 Gateway 送出 `op: 3`（`PRESENCE_UPDATE`）時清除 `d.activities`。
  - `relationshipNotifier`（`../Vencord/src/plugins/relationshipNotifier/index.ts`）：追蹤 `READY` / `GUILD_CREATE` / `GUILD_DELETE` / `CHANNEL_CREATE` / `CHANNEL_DELETE` / `RELATIONSHIP_ADD` / `RELATIONSHIP_REMOVE` 並在遭解除好友、移出群組或移出伺服器時記錄通知。
- **入站 Gateway 派發攔截（`gateway_frame` RVA `0x0e8b2020`）**：
  - 確認 `gateway_frame` 的 `r8` 參數結構：當 `w[0] == 0` 時 `w[1]` 指向 `(meta, ptr, len)`，否則 `(w[0], w[1])` 直接為 `(ptr, len)`。
  - 在 `PV_MODE=net-active` 實測（10 秒無 crash，`local_pids=4020,33848`），成功對真實入站 `READY`（583 KB）、`READY_SUPPLEMENTAL`（355 KB）、`MESSAGE_CREATE`、`MESSAGE_UPDATE`、`PRESENCE_UPDATE` 執行 `Chain::run_dispatch`。
  - 實作 `ChainOutcome::Drop`（以 `{"op":11}` 就地覆寫並更新長度，供 `MessageLogger` 阻斷 `MESSAGE_DELETE`）與 `ChainOutcome::Changed` 就地改寫。
- **大緩衝配置 / 靜態 vtable 替換**：
  - `try_rewrite_bytes_in_place` 在新內容大於原 `Bytes` 長度時，改用已確認的 `bytes::Bytes::from_static` vtable（`0x181fb770`，drop 為 no-op `0x224dd0`）指向配置切片。
  - `try_rewrite_rust_string` 在新字串大於原 `cap` 時，呼叫 `Discord.exe` 本身之 `__rust_alloc`（`0x075653b0`）配置新緩衝並更新 `(cap, ptr, len)`。
- **Phase 3 GPUI / UI 定位點初步掃描**：
  - 已在 `.rdata` 定位 `Developer Options`（`0x162c5717` -> `.text` `0x08ea3491`）、`ContextMenuView`（`0x13340cc7` -> `.text` `0x07ab6f37`）、`ExperimentsPage`（`0x1371ac76` -> `.text` `0x0427bc72`）與 `has_client_mods`（`0x17f61d59` -> `0x0fa6f0c3`、`0x181f9d6a` -> `0x1116ee47`）。

### 2.11 UI 同步、ManaTheme 覆寫與原生設定視窗（2026-12-19，觀察）

- **新增 2 個 UI 同步型 Vencord 等價外掛（累計 14 個內建外掛、38 個單元測試全數通過）**：
  - `experiments`（`../Vencord/src/plugins/experiments/index.tsx`）：於入站 `READY` `d.user.flags` / `public_flags` 寫入 `STAFF`（`1 << 0`），實機在 `local/` 觀察到 `[plugin] [info][experiments] experiments: enabled STAFF flag on READY user` 與 `READY` `[gw-dispatch-rewritten]`，解鎖 Phoenix 原生 `Experiments` / `Developer Options` 分頁。
  - `fakeNitro`（`../Vencord/src/plugins/fakeNitro/index.tsx`）：將送出訊息內的 `<:name:id>` / `<a:name:id>` 轉為 CDN 連結/超連結，並於 `READY` 寫入 `d.user.premium_type = 2` 解鎖用戶端 Nitro 主題。
- **GPUI `ManaTheme` 原生佈景主題 Hook（`mana_set_global` RVA `0x0a1e9c90` + `mana_theme_get_mut` RVA `0x0d5ce177`）**：
  - 於 `PV_MODE=ui-probe` 與 `net-active` 實測取得即時 `cx` 與 `ManaTheme`（`0xc0` bytes、`base_theme` 位移 `+0xb8`），並支援由 `Config::theme.base_theme`（`light` / `dark` / `darker` / `midnight`）即時覆寫 `base_theme`。
  - 修正調色盤解析（`local/notes/theme_disasm.txt` 反組譯 + PhoeCord 唯讀布局參考）：`ManaTheme.colors_ref` 位於 `+0x10`，為 `(tag, ptr)`；tag `0` → `ptr`、tag `1` → `ptr + 0x70`、tag `2` → `ptr + 0x10`，才是 `ManaThemeColors`（`0xbc0` bytes）表位址。先前直接解參考 `theme_ptr + 0x70` 的假設已確認錯誤且已移除。
  - 透過驗證後的 table 位址呼叫 `mana_theme_get_mut(table_ptr, token, len)` 取得 slot，再以 `VirtualQuery` 檢查整個 `0xc0` / `0xbc0` 記憶體範圍可讀寫與 slot 邊界後才逐 slot 寫入 `u32` RGBA；同時保存每個 slot 原始 4 bytes 以便還原。設定（`.theme.css` 讀檔與解析）在 config/UI 儲存時先建成不可變快照，hook 內不做檔案 I/O。實作 `accent_hex`（`text-brand`、`icon-brand`、`control-brand-foreground-new`、`brand-background-hover`、`brand-border-active`）、`colors` map、`css` 與 `css_file`，隔離 `local/` 實測 `base_theme="darker"` + accent + colors + css_file 連續運行 12 秒以上，log 顯示 `[base_theme-applied] [colors=3 tables_painted=3]`，行程存活。
- **新增第 15 個外掛 `customRPC`（`crates/pv-plugins/src/custom_rpc.rs`）**：
  - 依 `../Vencord/src/plugins/customRPC/index.tsx` 於送出 Gateway `op: 3`（`PRESENCE_UPDATE`）自動注入可設定的 Rich Presence（`appID`、`appName`、`details`、`state`、`type`），全 workspace 增至 15 個內建外掛、40 個單元測試全數通過。
- **行程內原生設定管理視窗（`crates/pv-loader/src/ui.rs`、`Ctrl+Shift+V`）**：
  - 於 `net-active` 模式建立獨立 Win32 設定視窗執行緒（清單切換外掛啟閉、檢視描述與來源路徑、修改 `base_theme` 與 `accent_hex` 並即時寫回 `PV_CONFIG` TOML）。
- **新增第 16～18 個 Vencord 等價外掛（累計 18 個內建外掛、45 個單元測試全數通過）**：
  - `showHiddenChannels`（`crates/pv-plugins/src/show_hidden_channels.rs`，依 `../Vencord/src/plugins/showHiddenChannels/index.ts`）：於 `READY` / `GUILD_CREATE` / `CHANNEL_CREATE` / `CHANNEL_UPDATE` 清除 `permission_overwrites[*].deny` 的 `VIEW_CHANNEL` 位元（`1 << 10`）。
  - `noProfileThemes`（`crates/pv-plugins/src/no_profile_themes.rs`，依 `../Vencord/src/plugins/noProfileThemes/index.ts`）：移除 `READY` `users[*]` 與 `USER_PROFILE_UPDATE` 中非本人帳號的 `theme_colors`。
  - `ignoreActivities`（`crates/pv-plugins/src/ignore_activities.rs`，依 `../Vencord/src/plugins/ignoreActivities/index.tsx`）：於送出 Gateway `op: 3` 時依 `ignoredNames` / `whitelistMode` 過濾特定遊戲/活動。
- **直接安裝／解除安裝工具鏈（Phase 4 雛形，`crates/pv-launcher/src/main.rs`）**：
  - 支援 `pv-launcher install <dest> <phoenix-exe>` 與 `pv-launcher uninstall <dest>`：自動複製 `pv-inject.exe`、`pv_loader.dll`、產生預設 `config.toml` 與一鍵啟動腳本 `Launch-PhoenixVencord.cmd`（解除安裝時保留 `config.toml`），已於 `local/test-dist` 實測安裝與移除。
- **新增第 19～24 個 Vencord 等價外掛（累計 24 個內建外掛、51 個單元測試全數通過）**：
  - `iLoveSpam`（`crates/pv-plugins/src/i_love_spam.rs`，依 `../Vencord/src/plugins/iLoveSpam/index.ts`）：清除訊息旗標 `1 << 20`，不摺疊被標記為疑似垃圾訊息的內容。
  - `autoDndWhilePlaying`（`crates/pv-plugins/src/auto_dnd_while_playing.rs`，依 `../Vencord/src/plugins/autoDndWhilePlaying/index.ts`）：當 Gateway `op: 3` 含活動時自動將狀態切換為 `dnd`（可設 `statusToSet`）。
  - `superReactionTweaks`（`crates/pv-plugins/src/super_reaction_tweaks.rs`，依 `../Vencord/src/plugins/superReactionTweaks/index.ts`）：移除 `MESSAGE_CREATE` / `MESSAGE_UPDATE` / `MESSAGE_REACTION_ADD` 的超級表情符號 burst 中繼資料。
  - `hideAttachments`（`crates/pv-plugins/src/hide_attachments.rs`，依 `../Vencord/src/plugins/hideAttachments/index.tsx`）：隱藏接收訊息中的附件清單。
  - `fixImagesQuality`（`crates/pv-plugins/src/fix_images_quality.rs`，依 `../Vencord/src/plugins/fixImagesQuality/index.tsx`）：將 `media.discordapp.net/attachments/...` 重寫為原圖 `cdn.discordapp.com`。
  - `customCommands`（`crates/pv-plugins/src/custom_commands.rs`，依 `../Vencord/src/plugins/customCommands/index.ts`）：在送出訊息前展開自訂指令觸發詞（`tags = "!shrug=..."`）。
- **`ThemeConfig::css_file` 支援（`crates/pv-core/src/config.rs`、`crates/pv-loader/src/lib.rs`）**：
  - 支援直接指定外部 `.theme.css` 檔案路徑，解析 `--token: #RRGGBB[AA];` 並套用至 `ManaThemeColors`。
- **新增第 25～29 個 Vencord 等價外掛（累計 29 個內建外掛、60 個單元測試全數通過）**：
  - `onePingPerDM`（`crates/pv-plugins/src/one_ping_per_dm.rs`，依 `../Vencord/src/plugins/onePingPerDM/index.ts`）：在已開啟未讀 DM 收到後續訊息時抑制重複通知旗標，直到發送/收到 `MESSAGE_ACK`。
  - `noTypingAnimation`（`crates/pv-plugins/src/no_typing_animation.rs`，依 `../Vencord/src/plugins/noTypingAnimation/index.ts`）：過濾接收的 `TYPING_START` 事件以停用輸入動畫。
  - `validReply`（`crates/pv-plugins/src/valid_reply.rs`，依 `../Vencord/src/plugins/validReply/index.ts`）：快取已收到的訊息並自動補齊回覆中遺失的 `referenced_message`。
  - `noOnboardingDelay`（`crates/pv-plugins/src/no_onboarding_delay.rs`，依 `../Vencord/src/plugins/noOnboardingDelay/index.ts`）：移除 `GUILD_CREATE` 中的 `GUILD_ONBOARDING_EVER_ENABLED` 延遲門檻。
  - `alwaysAnimate`（`crates/pv-plugins/src/always_animate.rs`，依 `../Vencord/src/plugins/alwaysAnimate/index.ts`）：於 `READY` `user_settings` 強制啟用 `animate_emoji` 與 `animate_stickers`。
- **Theme 熱套用重繪鉤子（`crates/pv-loader/src/lib.rs`、`crates/pv-loader/src/ui.rs`）**：
  - 掛載 `mana_theme_sync`（`0x0a12f600`），於 `Ctrl+Shift+V` 按下 `Save & Apply` 時設定 `THEME_DIRTY`，於下一次同步呼叫 `mana_get_global`（`0x0a0e75a0`）重新套用 `base_theme`、`accent_hex`、`colors`、`css` 與 `css_file`。
- **User Settings 結構化定位**：
  - 反組譯確認 `0x08ea3206` 為 User Settings 標籤查詢函式（涵蓋 `Account`、`Appearance`、`Developer Options`、`Experiments`、`Phoenix Dev` 等），呼叫端集中於 `0x000a8cff..0x000af46b` 與 `0x0015547c`。

### 2.12 Beta v0.1.0-beta.1（2026-12-19，實際建置與隔離測試）

- **外掛數量與測試**：`crates/pv-plugins/src/lib.rs` 目前註冊 **35** 個內建外掛模組（35 個 `pub mod` / 35 個 `Box::new`），`cargo test --workspace --offline` 共 **63** 個單元測試全部通過（6 + 1 + 3 + 2 + 47 + 4，0 失敗）。先前段落中的 29 個與 60 個為較早里程碑數字。
- **安全隔離強制化**：
  - `pv-inject` 與 `pv-launcher` 都內建 `is_isolated_local_exe`，以 canonical path + `..` 解析後要求路徑位於 `PhoenixVencord\local\` 且不在 `AppData\Local\Discord`；`install_bundle`、CLI `install` / `check-local`、GUI 與注入器啟動前都會強制檢查，否則拒絕執行（含單元測試）。
  - `pv-launcher` 的預設安裝/解除安裝目錄改為啟動器所在資料夾，避免未經同意寫入工作區外。
- **預設設定統一**：`pv_plugins::default_config()` 成為 launcher 產生 `config.toml` 與 loader 找不到設定檔時的同一份預設（`noTrack`、`silentTyping`、`unindent`、`noReplyMention`、`clearURLs`、`sendTimestamps`、`anonymiseFileNames`、`textReplace`）。
- **原生 Win32 啟動器 GUI（`crates/pv-launcher/src/gui.rs`）**：`pv-launcher.exe` 無參數啟動時提供 Browse / Install-Update / Launch / Open Folder / Uninstall 與隔離路徑提示。
- **視窗透明／背景繪製修正（`crates/pv-launcher/src/gui.rs`、`crates/pv-loader/src/ui.rs`）**：兩個 Win32 視窗改為 `WS_CLIPCHILDREN`、自訂 `WM_ERASEBKGND` / `WM_PAINT` / `WM_CTLCOLORSTATIC` 以實心背景筆刷（`CreateSolidBrush`）填滿、`LoadCursorW` 箭頭游標，設定視窗熱鍵開啟時加入 topmost 切換與 `RedrawWindow`。先前 `PrintWindow` 擷取雖正常，但那只證明視窗內容可被要求重繪，不能證明 DWM 實際顯示不透明；使用者回報在更新版本後「現在看起來正常了」。**注意**：`Discord.exe` 主視窗本身沒有被此修正直接改動，透明問題的確切根因仍列為未完全隔離（可能與先前的 Win32 設定/啟動器視窗或顯示合成時序有關）。
- **行程內設定視窗擴充（`crates/pv-loader/src/ui.rs`）**：除了外掛啟閉與 `base_theme` / `accent_hex`，新增每外掛設定文字編輯（`key = value`）與 `.theme.css` 檔案選擇器（`GetOpenFileNameW`）。
- **Beta 封裝位置**：`local/PhoenixVencord-Beta/`（不提交二進位），含 `pv-launcher.exe`、`pv-inject.exe`、`pv_loader.dll`、`config.toml`、`Launch-PhoenixVencord.cmd`、`themes/example.theme.css`、`README-BETA.txt`。
- **實際執行的隔離測試**：
  - 主題設定（`base_theme="darker"`、`accent_hex="#ff3366"`、`text-brand="#22cc88"`、`icon-brand="#abcdef"` via `css_file`）：`local/` 複本存活 12 秒，log 有 `[base_theme-applied] [colors=3 tables_painted=3]`、`mana_theme_sync` 與 `http_send` 紀錄，之後只終止該 local 路徑子行程。
  - 預設設定：存活 6 秒，6 個 observer 安裝完成，`mana_set_global` / `mana_theme_sync` / `http_send` 正常。
  - 封裝後的 `pv-inject.exe` + `pv_loader.dll` + `config.toml`：存活 8 秒。
  - `pv-launcher.exe` GUI：建立視窗後存活 2 秒（之後終止本地啟動器行程）；`check-local` 接受 local 複本（exit 0）、拒絕正式安裝路徑（exit 1）。
- **透明問題的第二個因素：移除 `--start-minimized`（`crates/pv-launcher/src/main.rs`）**：使用者回報按下 Launch 後初始視窗透明、點任務欄圖示重新開啟才正常。隔離複本實測確認 `--start-minimized` 會讓 `Zed::Window` 在前 6 秒保持 `visible=False`；移除後 t=1s 即為 `visible=True`、非 iconic、非 layered（`exstyle=0x240100`）。已從 `install_bundle` 產生的 `Launch-PhoenixVencord.cmd` 範本移除 `--start-minimized`，並加單元測試防止回歸。
- **尚未驗證 / 已知限制**：登入帳號下的完整外掛行為、真實訊息送出改寫與 ClientAccessGate bypass 未驗證；側邊欄圖示與搜尋輸入框待逆向；`.theme.css` 支援 `--token: #hex;` 顏色變數，完整 CSS 版面佈局排後。

### 2.13 嵌入式原生 GPUI 設定全 7 頁、右鍵選單 Hook 與自訂彈窗引擎（2026-12-19，觀察與實機驗證）

- **嵌入式原生 GPUI 設定（7 個分頁全部實作）**：
  - Hook 實機 `DeveloperPage::render`（`RVA 0x0e07_0dcd`）、`settings_section`（`RVA 0x0012_8bb8`）、`settings_title`（`RVA 0x08ea_3206`）與 `settings_sidebar`（`RVA 0x157393`），成功將 Vencord 設定無縫嵌入 Discord Phoenix 原生設定側欄與主頁面。
  - 完成 7 個分頁版面與雙欄卡片網格（`AddonCard`）：`Vencord`（Quick Actions、平面 Settings、Notifications）、`Plugins`（雙欄外掛卡片、開關、展開設定支援布林/整數/選項膠囊）、`Themes`（本地主題掃描、開關切換、QuickCSS 讀寫）、`Updater`、`Cloud`、`Backup & Restore`（JSON 匯入匯出）、`Patch Helper`。
  - 支援頁內點擊即時重繪（`notify_redraw`）、設定持久化（自動回落保存於 `%LOCALAPPDATA%\PhoenixVencord\config.toml`）。
- **原生右鍵選單 Hook（Context Menu Detour）**：
  - 定位 Phoenix 2.0.101652 原生選單開啟函式 `open_context_menu`（`RVA 0x0549_781d` / VA `0x14549781d`），其 caller 傳入之第 5 個引數為 `&mut Vec<MenuItem>`。
  - 掌握 `MenuItem` 二進位結構（大小 `0x218`，tag `2` = Action，closure data 在 `+0x10`，vtable 在 `+0x18`，`SharedString` 標籤在 `+0xb0`，危險紅字樣式在 `+0x206`），以及 `Vec<MenuItem>::grow_one` 擴充輔助函式（`RVA 0x07c5_5c1b`）。
  - 自動偵測選單情境（Message / User / Channel / Server / Attachment），安全複製樣板並寫入外掛自訂項目與 trampoline 點擊回調。
- **自訂原生 Modal / MessageBox 彈窗引擎**：
  - 實作 `crates/pv-core/src/ui.rs` 與 `crates/pv-loader/src/embedded/modal.rs`。
  - 於 GPUI 視窗根節點渲染全螢幕半透明遮罩（scrim）與 Discord 原生深色圓角卡片對話框，支援大標題、格式化文字內文、核取方塊、多樣式操作按鈕（Primary 藍紫、Secondary 灰、Critical 紅），支援 Escape 與遮罩點擊關閉。
  - 提供系統剪貼簿原生複製 `copy_to_clipboard`（Win32 `OpenClipboard`/`SetClipboardData`/`CF_UNICODETEXT`）與跨執行緒 Win32 `MessageBoxW` fallback。
  - `Backup & Restore` 匯入與清除主題設定完整串接原生確認對話框（`show_confirm_dialog`）與提示訊息（`show_message_box`）。
- **原生 UI 驅動外掛擴充（累計 44 個內建外掛）**：
  - `CopyUserURLs`（使用者右鍵選單「Copy User URL」並彈出原生提示）。
  - `ViewRaw`（右鍵選單「View Raw {Type}」，開啟原生 Modal 展示格式化 JSON 並支援一鍵複製）。
  - `ViewIcons`（使用者/伺服器/頻道右鍵選單「View Avatar」、「View Server Icon」、「View Banner」等，並開啟預覽 Modal 與複製連結）。
  - `MessageLogger`（整合訊息與頻道右鍵選單「Clear Message History」與「Clear Message Log」原生確認彈窗）。
- **測試與建置狀態**：
  - `cargo test --workspace --offline`：**103 tests 全部通過（0 failed）**。
  - `cargo build --workspace --release --offline`：成功，已更新至 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（2,303,011 bytes）。
  - 實機 smoke test：`local/phoenix-2.0.101652/Discord.exe` 啟動、渲染與退出皆無異常。

## 3. 公開資料整理

- Discord Phoenix 公告與報導（2026-11 公佈、2026-12-10 開始 Nitro Early Access）：Rust 改寫、GPUI、取代 Electron/React Native、降低 RAM/CPU、不提供瀏覽器版。來源：
  - InfoQ：<https://www.infoq.com/news/2026/11/discord-rust-rewrite-gpui-zed>
  - Discord 官方說明（Trying Phoenix with Nitro Early Access）與 2026-12-14 patch notes（透過報導引用）
  - 各家報導對 Linux 是否包含在 Early Access 說法不一致
- **Vendicated/DiscordPhoenixPatcher**（Vencord 作者）：下載官方 Phoenix 並二進位修補存取閘門與 Experiments；桌面與 Android；**只解鎖，不含外掛**。 <https://github.com/Vendicated/DiscordPhoenixPatcher>
- **Matei02355/Vencord-Phoenix**：Installer 增加 Phoenix 偵測與 `--phoenix` 流程，明確說明 Phoenix 沒有 JS 可 patch，所以不假裝能跑 Vencord 外掛。 <https://github.com/Matei02355/Vencord-Phoenix>
- **Ashcord**（MIT，Rust）：本機代理式外掛，處理 REST 與 Gateway（JSON/ETF、zlib/zstd），已有 NoTrack、SilentTyping、MessageLogger、FakeNitro（emoji）、RelationshipNotifier、GameActivityToggle、Unindent；使用限制於 Discord 網域的本機 CA。 <https://github.com/Tjabooo/ashcord>
- **cinder**（Rust）：同為 Phoenix 的本機代理式 Vencord 風格外掛（message logger、silent typing、typing/device indicators、mutual groups）。 <https://github.com/serdeza01/cinder>
- **Sunbird**：Phoenix 的沙箱式 TypeScript 外掛執行器（QuickJS/WASM runtime、Gateway 事件 registry、HTTP/GPUI hook、Windows APC 注入；EUPL-1.2）。<https://github.com/sunbird-tools/sunbird>
- **PhoeCord**（GPL-3.0-or-later；<https://github.com/Nanda070/phoecord>）：目前公開方案中最接近「完整 Vencord 體驗」的專案，作為**研究參考與行為/測試對照（不直接複製程式碼）**：
  - 依使用者 2026-12-19 決定，本專案採自行從零實作；PhoeCord 的官方二進位/原始碼僅下載到 `local/refs/phoecord-downloads/` 做隔離分析（Windows release v1.3.8 zip 48,350,119 bytes，SHA-256 `29a14d9c8b41570e9736397542c287f7594d1d560a2a52ab7795ed3de06fdb8e` 與官方 `SHA256SUMS` 相符；原始碼 v1.3.8 zip 9,075,070 bytes，SHA-256 `1781f08dba033774991edd9e5ba068a5c77ef35918909f06cf7bb8bb8ebab8b0`）。
  - 架構：`phoecord-core`（Val/ETF/Plugin API）、`phoecord-proxy`（MITM proxy）、`phoecord-transport`（Engine，proxy 與 in-process 兩種 transport）、`phoecord-plugin-runtime`（wasmtime + WIT，可動態載入 WASM 外掛）、`phoecord-plugins`（原生內建外掛）、`phoecord-loader`（cdylib；結構化 locator、retour inline detour、GPUI/UI hooks、access gate hook）、`phoecord-installer` 與 `phoecord-installer-gui`（安裝器）、`phoecord-sigs`（結構化 locator，部分來自 Sunbird，沿用 EUPL-1.2 的 GPL 相容條款）。
  - Phoenix 進入方式：不用 `version.dll` sideload，而是 `phoecord launch --channel phoenix` 以 suspended process + APC 注入 loader；不修改 Discord 安裝目錄；也提供 CA/代理 fallback 與捷徑/autostart。
  - 外掛覆蓋：`PLUGINS.md` 表格有 211 列（含核心模組、原生與額外外掛）；以名稱初步比對 Vencord 現有 78 個外掛目錄，只有 4 個名稱未直接對上（`favEmojiFirst`、`noDeepLinks.web`、`secretRingTone`、`vcDoubleClick`；可能已有對應不同命名，尚未逐一確認）。
  - 已確認在其文件/註解中有 2.0.101652 的實測紀錄（例如 AlwaysAnimate、BetterSettings、BetterGifPicker 等），與本機版本接近；README 記載 2026-12-16 的 live check：2.0.101652 的訊息/使用者/頻道/伺服器選單可運作，`phoecord sigs` 2.0.101652 為 126/126 structural（124）。
  - 最新 release 為 **v1.3.8**（2026-12-18）；已下載到 `local/` 並驗證 SHA-256。`signatures/phoenix.toml` 目前只列 `0.1.0.2208` 與 `0.1.0.2498` 兩個舊 build；新 build 的 hook 主要靠 `phoecord-sigs` 的結構化 locator（`STRUCTURAL`：`http_send`、`http_poll`、`gateway_inflate`、`gateway_send`、`gateway_send_text`、`gateway_frame`、`client_state` 等，見 `crates/phoecord-loader/src/signatures.rs`），因此不是單純依賴舊 AOB 表。
  - 注意：PhoeCord 的體驗/品牌/外掛格式（`plugin.toml`、WASM WIT、內建設定頁）與 Vencord 不完全相同；若重用其程式碼，需保留 GPL-3.0-or-later 與來源標註，並另外實作 Vencord 風格 UX 與安裝器。PhoeCord 的 plugin SDK、WIT 契約為 MIT，衍生自 Vencord 的外掛則為 GPL-3.0。
- **phoenix-themes**（MIT）：D3D11 shader hook 主題方案，可作為主題/渲染層參考。<https://github.com/sh-ayu/phoenix-themes>
- **Workshop**：WASM 外掛架構之用戶端；**project-phoenix / RustCord** 等為獨立原生用戶端，不是官方 Phoenix 的外掛注入。
- 參考基準：本機 `Vencord/`（upstream `Vendicated/Vencord`，v1.15.22，commit `69557744`，GPL-3.0-or-later）。

## 4. Vencord 外掛面 vs. Phoenix：可移植性分類

| 類型 | 例子（Vencord） | Phoenix 上的可行性 | 機制 |
|---|---|---|---|
| A. 網路 / Gateway / REST 行為 | NoTrack、SilentTyping、MessageLogger、RelationshipNotifier、Unindent、FakeNitro（emoji/超連結）、GameActivityToggle（部分） | **高**（第一階段） | 本機 MITM 代理改寫 API 與 Gateway 事件 |
| B. 訊息內容 / 顯示資料轉換 | FakeNitro、BetterGifAltText（部分）、UserMessagesPronouns（需查 API 是否可附帶） | 中（視能否只從網路層改） | 代理改寫 payload |
| C. 純 UI / 版面 / 主題 / CSS | BetterSettings、SpotifyControls、themeAttributes、各類 CSS 外掛、oneko 等 | **低～極低** | 需 GPUI 原生注入/修補或自建 UI/主題層（後期研究） |
| D. 本機系統整合 | NativeTitleBar、tray、VoiceMessages、translate（部分） | 低 | 需原生 Rust 注入或與 Phoenix 二進位互動 |
| E. 依賴 Discord 內部 webpack store | 大多數 plugin 的 `findByProps` | 無 | Phoenix 無 webpack；只能重寫等價行為 |

> 結論：**「完整移植 Vencord」在 Phoenix 上不是單一改動可達成**。本專案以「行為等價的外掛重寫」為路線：先做 A/B 類（代理核心），C/D 類待後續原生層研究。

## 5. 規劃架構（草案）

目前 repo 已有可編譯的原生 PoC（僅供隔離驗證）：

```
PhoenixVencord/
├── Cargo.toml
├── README.md / AGENTS.md
├── crates/
│   ├── pv-inject/      # [現有 PoC] suspended CreateProcessW + APC LoadLibraryW 注入器
│   ├── pv-loader/      # [現有 PoC] in-process DLL：PE 解析、結構化 locator、記憶體 patch/hook
│   └── (規劃) ...
└── local/              # gitignore：Phoenix 複本、測試 profile、擷取的封包/日誌、參考原始碼
```

**最終架構目標（Vencord 等價體驗 + 安裝器）**：

- **Installer / Launcher**：一鍵安裝（偵測 Phoenix 版本/路徑、安裝 loader 與 runtime、建立開始功能表/桌面捷徑、登入時啟動選項、更新與完整解除安裝），使用 Vencord 風格的安裝與設定流程；啟動 Phoenix 時自動注入，不改動 Discord 安裝目錄。
- **Loader + Runtime**：原生 DLL 進入 Phoenix、版本與簽章/結構化 locator（盡量跨版本）、inline detour、UI/GPUI hooks、外掛 runtime（WASM/WIT 或其他可安全執行的方案）、設定儲存與外掛生命週期。
- **Network layer**：in-process 攔截 REST / Gateway 為主，MITM proxy 作為簽章失效時的 fallback（延續 2.4–2.5 的驗證結果）。
- **外掛層**：以 `../Vencord/src/plugins` 為行為基準，維持 plugin id/naming 與設定概念；每個外掛標注 Vencord 來源路徑、行為差異與測試。

- **採用路線（使用者 2026-12-19 決定）：選項 B — 自行從零實作。**
  - PhoeCord / Sunbird 等外部專案**只作研究參考與測試對照（reference / oracle）**，不直接複製其程式碼或把它們的實作搬進本 repo；需要時以公開文件/行為與自己的實驗重新實作，避免任何形式的直接取用。
  - 可下載 PhoeCord 官方 release/原始碼到 `local/refs/` 做靜態分析與隔離測試（見 3 節），但不得將其二進位或程式碼納入 repo/發佈物。
  - 因此下列架構選項保留作背景說明；目前主線為擴充 `pv-*` crates 並逐步建立 `pv-core`/`pv-proxy`/`pv-launcher`。

| 選項 | 做法 | 狀態 |
|---|---|---|
| A. 以 PhoeCord 為基礎 | Fork/重用 PhoeCord | 不採用（依使用者決定） |
| **B. 自行從零實作** | 擴充目前的 `pv-*` crates，只把 PhoeCord/Sunbird 當技術參考與行為對照 | **採用中** |
| C. 純代理層 | 只做 MITM proxy 與網路層外掛 | 僅作 fallback / 過渡 |

- 第一階段優先外掛（候選）：NoTrack、SilentTyping、MessageLogger、Unindent、RelationshipNotifier、FakeNitro（emoji 子集）、GameActivityToggle（活動部分）；每個外掛由我們依 Vencord 行為自行實作。
- 每個外掛都要有：對應 Vencord 來源、行為差異說明、自動化測試（代理層單元測試 + 隔離 Phoenix 複本的動態測試）。
- 安全性：CA 以 X.509 name constraints 侷限於 Discord 網域，只監聽 `127.0.0.1`，私鑰存在 `local/`，不可進 repo；in-process 模式可避免 CA 與額外埠口。

## 6. 分階段計畫（先測試，完整移植最後）

> 原則：**能先驗證的先驗證、能先做的小範圍外掛先做；「幾乎所有插件」的完整移植排在最後。**

- **Phase T — 測試與可行性驗證（現在）**
  1. ~~把安裝目錄複製到 `local/` 並啟動複本行程~~ ✅ 2026-12-19：複本 `--help` 與完整啟動（signed-out 視窗）皆正常；證實複本使用 `%LOCALAPPDATA%\DiscordPhoenix\`，與原安裝的 `%LOCALAPPDATA%\Discord-PhoenixData\` 分離（見 2.3–2.4）。
  2. ~~用 `--help` 觀察 CLI~~ ✅ 已取得完整參數（見 2.3）；待測 `--diag-dump`、`--enable-logging`、`--no-store`、`--secrets file` 的輸出。
  3. ~~環境變數代理測試~~ ✅ `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY` 未觀察到被採用。~~系統代理與自訂 CA 測試~~ ✅ 2026-12-19：Windows Internet Settings 手動代理會被採用；CurrentUser Root 的自訂 CA 被 `rustls-native-certs` 接受，Discord 主要主機無 pinning（見 2.5）。下一步：擷取 Gateway WebSocket（`wss://gateway.discord.gg`）封包，確認編碼（ETF/JSON）與壓縮（zstd-stream 等）。
  4. 擷取 REST 與 Gateway 封包，確認編碼（ETF/JSON）與壓縮（zstd-stream 等）及端點清單。
  5. 檢查 `has_client_mods` 的行為與影響。
  6. ~~原生注入與 access gate locator PoC~~ ✅ 2026-12-19：`pv-inject` + `pv-loader` 在複本上成功注入、定位 reader RVA `0x757ce62`、安裝 hook；probe 與 hook 模式行程皆無 crash（見 2.6）。~~detour 引擎驗證~~ ✅ `rust_alloc` detour 在真實行程中命中 43,117 次且無 crash；`gateway_send_text` detour 已成功安裝但 signed-out 複本無 gateway 流量（見 2.7）。待驗證：真實 gate-blocked 帳號的 bypass 效果、登入狀態下的 gateway/HTTP hook 行為。
- **Phase 1 — 核心與代理式外掛 PoC**
  - 依使用者決定採自行從零實作：建立 `pv-core` / `pv-proxy` / `pv-launcher`，先移植 1–2 個代表性外掛（例如 SilentTyping、MessageLogger）並完成自動化測試；PhoeCord 僅作為行為對照與隔離測試參考。
- **Phase 2 — 擴大網路層外掛移植**
  - 逐個移植/核對 A/B 類外掛（NoTrack、Unindent、RelationshipNotifier、FakeNitro emoji 等），每個都有測試與行為差異說明。
- **Phase 3 — 原生層研究（UI／主題／本機整合）**
  - 已完成基本注入與 memory patch/hook；下一步：以 IDA 資料庫/結構化 locator 研究 GPUI UI hooks、settings 頁面、context menu、主題引擎與訊息渲染，讓 C/D 類外掛能運作。
- **Phase 4 — 完整移植與安裝器（最後）**
  - 在核心與原生層都穩定後，進行「幾乎所有 Vencord 插件」的批次移植、相容性清單、回歸測試，以及 Vencord 風格安裝器（一鍵安裝/更新/解除安裝、捷徑與 autostart）封裝。

## 7. 風險與注意事項

- 用戶端修改違反 Discord 服務條款，使用風險自負；僅供個人研究／自用。
- Phoenix 是閉源；二進位修補每次都需重做，且可能造成當機或帳號風險。
- Vencord 程式碼為 GPL-3.0-or-later；若直接重用或衍生，本專案需採相容授權並保留來源標註。參考其他專案（如 Ashcord，MIT）時不可直接複製未經授權的程式碼。
- 不散佈 Discord 二進位檔、不把使用者 token、帳號 ID、真實路徑或個人資料放進 repo。
