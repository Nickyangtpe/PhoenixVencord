# 官方 Discord Phoenix 自動下載與安裝 — 技術報告

> 本報告記錄 PhoenixVencord Launcher 在找不到既有 Phoenix 安裝時，如何依 Discord 官方發佈管道取得 stable Phoenix：抓取官方 manifest、下載 `full.distro`、驗證 SHA-256、解開 `DMTBR001` Brotli／ustar TAR 套件、逐檔對照 `delta_manifest.json`，最後以官方目錄配置安裝到 `%LOCALAPPDATA%\Discord\phoenix-<version>\`。
> 依 `AGENTS.md`「技術研究必須寫成文件」規則整理；原始 dump、工具輸出留在 `local/notes/`。
> 本報告**不含**任何憑證、帳號資料或個人絕對路徑。

最後更新：2026-12-19

## 0. 證據分類與目標識別

- **觀察（Observed）**：由唯讀分析官方端點／本機安裝目錄，或實際執行過的測試得到。
- **推論（Inferred）**：由觀察合理推得，尚未單獨動態驗證。
- **未知（Unknown）**：尚未確認，不可當作事實。

| 項目 | 值 |
|---|---|
| 產品／平台 | Discord Phoenix / stable / win x64 |
| 官方 manifest 端點 | `https://discord.com/api/updates/distributions/phoenix/manifests/latest?channel=stable&platform=win&arch=x64` |
| manifest 回應版本 | `full.host_version = [2, 0, 101989]` |
| 官方套件 URL | `https://stable.dl2.discordapp.net/distro/phoenix/stable/win/x64/2.0.101989/full.distro` |
| 套件大小 | `231,400,509` bytes（`Content-Length`，`Accept-Ranges: bytes`） |
| 套件 SHA-256 | `4872f0c8317f39320c6374387dd04417b77ea5ba38b9755d575bc2268393d9cb` |
| 解壓後 `Discord.exe` 大小 | `569,340,856` bytes |
| 解壓後 `Discord.exe` SHA-256 | `12419BC30B7ED74ED5D02DBBF6DA0A9AE6DF7266C8D2153A9C93F461B2737085` |
| 官方安裝目錄 | `%LOCALAPPDATA%\Discord\phoenix-2.0.101989\`（26 files / 748,417,821 bytes） |
| 官方狀態檔 | `install-state/phoenix.toml` 內 `next = "2.0.101989"` |
| 官方 launcher 設定（本機觀察） | `launcher_settings.toml` 內 `distribution = "app"`（唯讀觀察，代理未修改） |
| 分析來源 | 官方 manifest HTTPS 唯讀請求、`%LOCALAPPDATA%\Discord\` 唯讀檢查、`local/notes/` 樣本 |
| 實作位置 | `crates/pv-launcher/src/phoenix_download.rs`、`crates/pv-launcher/src/gui.rs`、`crates/pv-launcher/src/main.rs` |

> **觀察範圍**：開發與單元測試期間未下載完整套件；2026-12-19 使用者指示「開始測試」後，於隔離目錄 `local/e2e-official-download/`（覆寫 `LOCALAPPDATA`／`APPDATA`／`USERPROFILE`）實際下載官方 `full.distro`（231,400,509 bytes）並完成安裝，結果見 §3.5。正式 `%LOCALAPPDATA%\Discord\` 未被寫入或修改（前後檔案數／總大小／最新 mtime 完全相同）。

---

## 1. 觀察：官方 manifest 與套件包裝格式

### 1.1 manifest（`local/notes/phoenix-manifest-latest.json`）

觀察到的 JSON 結構：

- `modules`: `{}`
- `required_modules`: `[]`
- `full`: `{ "host_version": [2,0,101989], "package_sha256": "<64 hex>", "url": "https://..." }`
- `deltas`: 陣列，每筆含舊版 `host_version`、`package_sha256`、`url`（例如從 `2.0.101652` 到 `2.0.101989`）。本專案只使用 `full`，不處理 delta 套件。
- manifest 內另有 `modules`／`required_modules` 欄位，但目前未使用。

下載器驗證規則（`parse_manifest`）：

1. `full` 必須是 object。
2. `full.host_version` 必須剛好 3 個可轉為 `u32` 的整數，版本字串由整數重新組合，因此版本本身不可能是路徑穿越字串。
3. `full.package_sha256` 必須是 64 個十六進位字元（轉小寫）。
4. `full.url` 必須使用 HTTPS。manifest URL 本身固定為 HTTPS。

### 1.2 `.distro` 是標準 Brotli 串流（`DMTBR001` 為第一個 metadata meta-block）

觀察：

- `.distro` 可直接用標準 Brotli 解碼器解壓，解出的資料是未壓縮的 ustar TAR。
- 官方套件開頭存在 Brotli metadata meta-block，內容為 18 bytes：`44 4d 54 42 52 30 30 31`（ASCII `DMTBR001`）接 `d6 0b` 再接 8 bytes 零。
- 取自 `local/notes/dmtbr_refs_2.0.101989.txt` 與先前樣本觀察到的前 21 bytes 為：
  `6f 1d 00 44 4d 54 42 52 30 30 31 d6 0b 00 00 00 00 00 00 00 00`
  （前 2 bytes 是 Brotli window header，`00` 為 meta-block header，之後是 18-byte metadata payload）。
- 標準 Brotli 解碼器會跳過 metadata meta-block，因此**不需要**自訂容器解密；實作直接使用 `brotli-decompressor 6.4.2` 的 `Decompressor` 串流解壓。
- `local/notes/dmtbr_refs_2.0.101989.txt` 是 2.0.101989 更新器二進位內與 `DMTBR001` 相關的反組譯／字串節錄；只作為格式佐證，未複製其程式碼。

### 1.3 解壓後 TAR 與 `delta_manifest.json`

觀察（`local/notes/full_distro_first.tarheader.bin`、`local/notes/full_distro_delta_manifest.json`）：

- TAR 第一個 member 是 `delta_manifest.json`。
  - 第一個 512-byte header：name `delta_manifest.json`、mode `0000644\0`、size 八進位 `00000006032\0`（= 3,098 bytes）、checksum `0011540\0`、typeflag `\0`（regular file）、magic bytes `ustar  \0`（GNU tar 風格；`header[257..262]` 仍為 `ustar`）。
- `delta_manifest.json`：
  - `manifest_version = 1`。
  - `files` 有 26 筆；full 套件全部是 `{"<path>": {"New": {"Sha256": "<64 hex>"}}}`。
  - 路徑包含 `Discord.exe`、`discord-packaging.json`、`DiscordHook*.dll`、`krisp-*.kef`、`modules/discord_clips-0/discord_clips/...`、`ThirdPartyNotices.html`、`app.ico`、`video-codec-probe.exe` 等（完整清單見 `local/notes/full_distro_delta_manifest.json`）。
- 本機唯讀檢查 `%LOCALAPPDATA%\Discord\download-app\` 的其他官方套件（相同 Brotli／TAR 包裝）觀察到：
  - TAR 成員順序為 `delta_manifest.json` 之後接 `files/<relative path>`。
  - 成員 typeflag 只有 regular file（`0` 或 NUL）；結尾為兩個 512-byte 全零區塊。
  - delta 套件的 manifest 可能含 `Bsdiff`、`Existing` 等操作；full 套件觀察到的都是 `New`。

**觀察（2026-12-19 隔離端到端下載後以標準 Brotli 解碼器逐 header 掃描，原始清單 `local/notes/full_distro_tar_members.txt`）**：

- `full.distro` 解壓後共 27 個 TAR member：第 0 個是 `delta_manifest.json`（3,098 bytes），其後 26 個是 `files/<relative path>`；順序與 `delta_manifest.json` 的 key 排序一致（ASCII/字典序），例如 `files/Discord Helper (Crash Handler).exe`、`files/Discord.exe`、`files/DiscordHook.dll`、…、`files/video-codec-probe.exe`。
- 全部 27 個 member 的 typeflag 都是 ASCII `'0'`（regular file）、mode `0000644`、magic `ustar  \0`；**沒有**目錄 entry、symlink、PAX/GNU longname 或其他型別。
- TAR 結尾為 1024 bytes 全零（兩個 512-byte zero block），之後沒有其他資料。
- 解壓器實際安裝的 26 個檔案與 manifest 26 筆一一對應，無缺少、無多餘；詳見 §3.5。

**推論**：官方 full 套件即為「manifest + 一組 `New` 檔案」的完整快照。下載器對 TAR 仍保留 regular file 與目錄 entry 的支援及嚴格型別白名單（拒絕 symlink/hardlink/device/PAX 等），以因應其他版本可能的封裝差異。

### 1.4 官方安裝目錄與設定（唯讀觀察）

- `%LOCALAPPDATA%\Discord\phoenix-2.0.101989\` 有 26 個檔案，總計 748,417,821 bytes，與 manifest 的 26 筆一致。
- `discord-packaging.json`（1,330 bytes）欄位：
  - `version: 2`
  - `channel: "stable"`
  - `platform: "win"`
  - `runtime_executable: "Discord.exe"`
  - `bundle_id: null`
  - `helpers`: 陣列（crash handler、media engine）
  - `preserved`: 數個 helper DLL 的 SHA-256 對照
- `install-state/phoenix.toml`：`next = "2.0.101989"`。
- `installer.db`（SQLite，唯讀觀察）內有 `host/phoenix/stable/win/x64`、`latest/host/phoenix/stable/win/x64` 等 key；`latest` 內容與官方 manifest 相同，`host` 記錄 `install_state: "Installed"` 與 `distro_manifest`。

**未知**：官方啟動器是否**必須**要有 `installer.db` 的 phoenix 記錄才能啟動手動放好的 `phoenix-<version>` 目錄，尚未在乾淨環境驗證。本下載器目前不寫入 `installer.db`（避免在沒有 SQLite 相依與完整 schema 驗證下破壞官方資料庫），只建立官方目錄配置、`discord-packaging.json` 驗證與 `install-state/phoenix.toml` 的 `next`。若實機乾淨環境發現需要 DB 記錄，下一步應以唯讀測試資料庫確認 schema 後再補上最小更新。

---

## 2. 下載器與安裝器實作（`crates/pv-launcher/src/phoenix_download.rs`）

### 2.1 HTTP 層（WinHTTP FFI，不引入 HTTP crate）

- 直接宣告 `winhttp.dll` FFI：`WinHttpOpen`、`WinHttpConnect`、`WinHttpOpenRequest`、`WinHttpSetOption`、`WinHttpSetTimeouts`、`WinHttpAddRequestHeaders`、`WinHttpSendRequest`、`WinHttpReceiveResponse`、`WinHttpQueryHeaders`、`WinHttpQueryDataAvailable`、`WinHttpReadData`、`WinHttpCloseHandle`。
- 連線順序：`WinHttpOpen`（優先 `WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY`，失敗時退回 `DEFAULT_PROXY`；測試可注入 `NO_PROXY` 打本機 server）。
- 停用 cookies（`WINHTTP_OPTION_DISABLE_FEATURE` + `WINHTTP_DISABLE_COOKIES`）；不讀寫任何帳號資料。
- 重導向政策設為 `WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP`，不允許 HTTPS 降級到 HTTP；測試覆蓋 HTTP 同協定轉址。
- 逾時：resolve/connect 30s、send 60s、receive 120s。
- `Content-Length` 與 `Content-Range` 以字串標頭讀取後解析為 `u64`（避免 32-bit 數值查詢限制）；讀取 body 串流分塊，manifest 限制 256 KiB、套件限制 4 GiB。
- 使用者代理：`PhoenixVencord/0.1`。

安全邊界：不修改全域 WinHTTP／系統代理設定，只建立自己的 session；不帶任何 Cookie／Authorization；下載 URL 只接受 manifest 提供的 HTTPS 套件 URL。

### 2.2 版本解析與安裝流程

```
resolve_phoenix_for_install (CLI install/setup、GUI Install/Install Installed)
├─ 有明確指定 <exe>：驗證 is_allowed_phoenix_exe + 檔案存在 → 直接使用（不觸網）
├─ 未指定：
│   ├─ 既有 %LOCALAPPDATA%\Discord\phoenix-*\Discord.exe → 取最新版重用（不重新下載）
│   ├─ （GUI）隔離 local 複本存在 → 使用
│   └─ 都沒有 → download_and_install_latest(discord_root)
│        ├─ GET 官方 manifest → parse_manifest
│        ├─ download_verified_package
│        │   ├─ download-app/<sha256> 已存在且通過 SHA-256 → 重用快取
│        │   ├─ download-app/<sha256>.part 存在 → Range 續傳（驗證 206 Content-Range 起點）
│        │   ├─ 下載失敗最多重試一次（網路錯誤保留 .part 以便續傳；416／起點不符／寫入錯誤清掉 .part）
│        │   ├─ 下載完成驗證 SHA-256；不符刪除 .part 並從零重試一次
│        │   └─ 通過後 rename 到 download-app/<sha256>
│        ├─ 建立 .pv-staging-<version>-<pid>
│        ├─ extract_package：Brotli 解壓 → TAR → delta_manifest.json 逐檔驗證
│        ├─ validate_install_tree：Discord.exe 有 MZ、discord-packaging.json 欄位檢查
│        ├─ 原子 rename staging → phoenix-<version>
│        └─ ensure_install_state_next：更新 install-state/phoenix.toml next = "<version>"
```

- 若目標 `phoenix-<version>\Discord.exe` 已存在，直接回傳既有安裝（不重下）；若目標目錄存在但缺 `Discord.exe`，回傳錯誤，不覆寫。
- `ensure_install_state_next`：
  - 版本必須是三段純數字；更新前保留 `phoenix.toml.pv-backup`。
  - 保留其他行與 CRLF/LF 換行；多個 `next` 或檔案超過 64 KiB 時 fail-closed；重複執行冪等（回傳 `false` 不重寫）。
  - 在安裝成功後才嘗試更新；失敗只輸出警告，不回滾已安裝目錄。

### 2.3 TAR 解壓與安全驗證

`extract_package` 使用 `brotli_decompressor::Decompressor` 串流讀取，不把整個 TAR 載入記憶體；逐個 512-byte header 驗證：

1. **Header 檢查**：
   - TAR checksum（`header[148..156]` 八進位，計算時該欄位視為空格）必須吻合。
   - `header[257..262] == b"ustar"`（同時接受 POSIX `ustar\0` 與 GNU `ustar  \0`）。
   - 拒絕 base-256 size 欄位；只接受八進位 ASCII。
   - 只接受 regular file（typeflag `0` 或 NUL）與目錄（`5`）；其他型別（symlink、hardlink、device、PAX、GNU longname 等）直接拒絕。
2. **路徑安全**（`safe_relative_path`）：
   - 拒絕空路徑、反斜線、NUL、冒號（drive/ADS）、控制字元、`< > " | ? *`。
   - 拒絕 `.`／`..`／空 component、結尾為 `.` 或空白的 component、Windows 保留裝置名（`CON`、`PRN`、`AUX`、`NUL`、`COM1`–`COM9`、`LPT1`–`LPT9`）。
   - 目錄 entry 先去掉結尾 `/` 再做相同檢查；`files/` 本身為空目錄路徑會被拒絕。
3. **Manifest 驗證**（`parse_delta_manifest`）：
   - `manifest_version` 必須是 `1`；最多 10,000 筆；必要檔案 `Discord.exe`、`discord-packaging.json` 必須存在。
   - 每筆 operation 只能有一個 key 且必須是 `New`，內含 64 hex `Sha256`（delta 的 `Bsdiff`／`Existing` 會被拒絕）。
   - 路徑先做 `safe_relative_path`；大小寫不敏感重複路徑拒絕。
4. **成員對應**：
   - `delta_manifest.json` 必須是 regular file、只能出現一次、必須在 `files/` 成員之前。
   - 其他成員必須以 `files/` 開頭；對應 manifest key 時大小寫不敏感查找，但實際 TAR 路徑必須與 manifest 原字串**大小寫完全一致**。
   - 未列在 manifest 的檔案、重複檔案、manifest 有列但 TAR 缺少的檔案都會被拒絕（錯誤訊息會列出缺漏數與範例）。
5. **大小限制**：
   - 單檔 ≤ 4 GiB、總解壓 ≤ 8 GiB、manifest ≤ 4 MiB。
   - 檔案內容邊解壓邊計算 SHA-256，寫入 `staging` 下 `create_new(true)` 的新檔；每個檔案 SHA-256 必須等於 manifest。
6. **TAR 結尾**：
   - 遇到全零 512-byte block 後，後續只能是零；至少要有第二個結尾零 block（共 ≥ 1024 bytes 零）；結尾零最多 16 MiB，且不可有非零資料。

`validate_install_tree`：`Discord.exe` 必須存在、大小 ≥ 2 且開頭為 `MZ`；`discord-packaging.json` 必須是 JSON object，且：
- `runtime_executable == "Discord.exe"`
- `platform == "win"`
- `channel == "stable"`
- `version == 2`

### 2.4 安裝位置與暫存清理

- 套件快取：`<discord_root>\download-app\<sha256>`（與官方 `download-app` 目錄一致；部分檔為 `<sha256>.part`）。
- 暫存目錄：`<discord_root>\.pv-staging-<version>-<pid>[-n]`；`StagingDir` 的 `Drop` 在失敗時遞迴刪除，成功 `rename` 後呼叫 `dispose()` 避免刪除已搬移的目錄。
- 最終目錄：`<discord_root>\phoenix-<version>\`（Windows 上 `discord_root` 即 `%LOCALAPPDATA%\Discord`）。

### 2.5 CLI 與 GUI 整合

- CLI：
  - `pv-launcher install [exe]`（`setup [exe]` 為相容別名）：`[exe]` 省略時呼叫 `resolve_phoenix_for_install`；找不到既有安裝才下載。安裝／更新 Installed 版到 `%LOCALAPPDATA%\PhoenixVencord`、建立捷徑、設定 Discord 預設 Phoenix 並套用自動注入。
  - `pv-launcher install-portable [dest] [exe]`：開發／隔離用，只把 bundle 複製到 `dest`，不建立捷徑、不改預設發行版。
  - 明確提供 `exe` 時只驗證 `is_allowed_phoenix_exe` 與存在性，**不觸發下載**。
- GUI（`crates/pv-launcher/src/gui.rs`）：
  - GUI 已將原本的 `Install`／`Install / Update` 與 `Install (Installed)` 合併為單一 `Install`，按下後安裝／更新 Installed 版（`%LOCALAPPDATA%\PhoenixVencord`、捷徑、預設 Phoenix、自動注入），改由 worker thread 執行，避免下載期間凍結視窗。
  - worker 透過 `PostMessageW` 發送 `WM_APP_STATUS (0x8001)` 更新狀態列、`WM_APP_DONE (0x8002)` 標示完成並回填 Phoenix 路徑；全域 `WORKER_BUSY` 防止重複啟動。
  - 狀態／結果以 `Mutex` 保護的 slot 傳遞（`OnceLock<Mutex<...>>`）；`WM_APP_DONE` 會重設 `WORKER_BUSY`。
  - 欄位為空時：先找官方既有安裝 → 再找 GUI 的隔離 local 複本 → 都沒有才呼叫 `ensure_or_download_phoenix`。
  - 欄位有明確路徑時：只接受允許的官方路徑或隔離 local 路徑，不自動下載。

---

## 3. 實際執行過的測試與證據

### 3.1 單元／整合測試（合成 fixtures 與本機 `TcpListener`；未在單元測試下載真實套件）

指令：

```powershell
cd PhoenixVencord
cargo test -p pv-launcher --offline
```

結果（2026-12-19 本輪）：**19 passed, 0 failed, 1 ignored**。

覆蓋的測試：

| 測試 | 驗證內容 |
|---|---|
| `extracts_valid_brotli_and_dmtbr_fixtures` | 標準 Brotli 與 leading metadata `DMTBR001` 合成套件皆可解壓；檔案內容正確；樹狀驗證通過 |
| `rejects_malicious_corrupt_or_incomplete_packages` | `tampered_hash`、`traversal`、`symlink`、`unlisted`、`missing`、`bad_checksum`、`missing_tar_end` 全部拒絕，且不會寫出 staging 外檔案 |
| `validates_installed_tree_metadata` | `discord-packaging.json` 的 version/platform/channel/runtime_executable 與 `Discord.exe` MZ 檢查 |
| `fetches_manifest_from_local_server_through_redirect` | WinHTTP 透過本機 HTTP 302 轉址取得 manifest 並解析版本／SHA-256 |
| `resumes_partial_package_download_with_range` | 既有 `.part` 以 `Range: bytes=<n>-` 續傳、驗證 206 `Content-Range`、合併後 SHA-256 正確 |
| `retries_package_download_from_scratch_on_sha_mismatch` | 第一次回應雜湊不符 → 刪除 partial → 第二次無 Range 重下成功 |
| `installs_synthetic_package_atomically_and_writes_install_state` | 下載、快取、解壓、`phoenix-<version>` 安裝、`.pv-staging-*` 不殘留、`install-state/phoenix.toml` 與 `.pv-backup` 寫入；重複呼叫不重新下載 |
| `ensure_or_download_reuses_existing_install_without_network` | 已有 `phoenix-*` 時不下載、不呼叫 progress |
| `install_resolver_reuses_existing_or_explicit_phoenix_without_download`（`main.rs`） | 省略 exe 重用既有安裝；明確 exe 直接回傳；缺失／不允許路徑／缺 LOCALAPPDATA 拒絕 |
| `updates_install_state_next_idempotently_with_backup` | install-state 更新、備份、冪等與非法版本拒絕 |
| `parses_official_manifest_and_validates_fields` | 官方 manifest 欄位解析與錯誤欄位拒絕 |
| `parses_urls_and_content_ranges`、`rejects_unsafe_relative_paths`、`parses_delta_manifest_and_rejects_unsupported_ops` | URL／Content-Range／路徑安全／manifest operation 規則 |

另有 `#[ignore]` 的 `fetches_live_manifest_and_parses`（需網路，只抓小型 manifest）：

```powershell
cargo test -p pv-launcher --offline fetches_live_manifest_and_parses -- --ignored --nocapture
```

本輪實際輸出摘要：

```text
live manifest: version=2.0.101989 sha256=4872f0c8317f39320c6374387dd04417b77ea5ba38b9755d575bc2268393d9cb url=https://stable.dl2.discordapp.net/distro/phoenix/stable/win/x64/2.0.101989/full.distro
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 18 filtered out
```

### 3.2 合成 fixtures（`crates/pv-launcher/tests/fixtures/`）

- 由 `generate_fixtures.py`（Python 3 + brotli 1.2.0，開發用，非執行期相依）產生；完全不包含真實 Discord 二進位或素材。`Discord.exe` 只是 `MZ` 開頭加上一行文字。
- 已提交 fixtures 與 SHA-256：

| 檔案 | 大小 (bytes) | SHA-256 |
|---|---|---|
| `valid_brotli.distro` | 436 | `358f016e44729e068127ccf0934ab3478f2d61000f52a261732dfc8604fab35e` |
| `valid_dmtbr.distro` | 5144 | `8cfc536afcc8474e9537326816ea95f417db2dc7869ed9d6aee8b7b99190bfc6` |
| `tampered_hash.distro` | 432 | `be08b25f033a3f6577f8f319af7dc598c6c93156e53c9aed796c3fd600e20643` |
| `traversal.distro` | 463 | `80c8ad9bb2b3ab416ab4bbc11799a8b6ae7ed8c7b861bc0644fdb062b4857a6f` |
| `symlink.distro` | 463 | `8f9d98782d221bdf6cd86cd1b56f90ba945faf568c0e80d641fd6c076dcac6fa` |
| `unlisted.distro` | 457 | `010a2e6c5f80ce4443004d44a81b468eb321e5aa38f2456282269fe0fb78e294` |
| `missing.distro` | 404 | `27299e0bc4cad3ec34c94995276d6c35345e81f7175017266c4fa740a03cdad2` |
| `bad_checksum.distro` | 440 | `496e8897b9ac5914c6458b810a02e5369872b55f2a511f952e755f5400cad9b6` |
| `missing_tar_end.distro` | 435 | `d1458e00318b55fe1c3786e29790452c3ff375a054df34e653605e60ba8837cb` |

- `valid_dmtbr.distro` 使用合法的 Brotli metadata meta-block 裝入與官方相同的 18-byte `DMTBR001` + `d6 0b` + 8 個零；其 Brotli window header 與官方不同，但驗證了標準解碼器跳過 metadata 的路徑。

### 3.3 重現指令

```powershell
# 1) 檢查官方 manifest（小請求）
curl.exe -s "https://discord.com/api/updates/distributions/phoenix/manifests/latest?channel=stable&platform=win&arch=x64"

# 2) 檢查本機官方安裝（唯讀）
Get-ChildItem "$env:LOCALAPPDATA\Discord\phoenix-*" | Select-Object Name, Length
Get-Content "$env:LOCALAPPDATA\Discord\install-state\phoenix.toml"
Get-Content "$env:LOCALAPPDATA\Discord\launcher_settings.toml"

# 3) 執行下載器單元測試
cargo test -p pv-launcher --offline

# 4) 選擇性：只抓官方小型 manifest 的 live 測試
cargo test -p pv-launcher --offline fetches_live_manifest_and_parses -- --ignored --nocapture

# 5) 重新產生合成 fixtures（需要 Python 3 + brotli）
python crates\pv-launcher\tests\fixtures\generate_fixtures.py
```

### 3.4 本機原始資料位置（`local/` 被 git 忽略）

- `local/notes/phoenix-manifest-latest.json`：官方 manifest 回應原文。
- `local/notes/full_distro_delta_manifest.json`：full 套件的 26 筆 `New` manifest。
- `local/notes/full_distro_first.tarheader.bin`：TAR 第一個 512-byte header（`delta_manifest.json`）。
- `local/notes/full_distro_tar_members.txt`：實際 `full.distro` 解壓後 27 個 TAR member 的順序、大小、typeflag、mode、magic。
- `local/notes/dmtbr_refs_2.0.101989.txt`：2.0.101989 更新器二進位內 `DMTBR001` 相關反組譯／字串節錄。
- `%LOCALAPPDATA%\Discord\download-app\`：官方既有套件快取（唯讀檢查；未修改）。

### 3.5 完整官方 `full.distro` 隔離端到端測試（2026-12-19）

背景：使用者指示「開始測試」後執行；所有輸出限制在 `local/e2e-official-download/`，並以環境變數 `LOCALAPPDATA=<root>\AppData\Local`、`APPDATA=<root>\AppData\Roaming`、`USERPROFILE=<root>\profile` 隔離。使用的執行檔是 `cargo build --workspace --release --offline` 產出的 `pv-launcher.exe`（1,225,728 bytes）、`pv-inject.exe`、`pv_loader.dll` 複本。

實際執行的指令與結果：

1. **空白環境 CLI `install`**（目標 `local/e2e-official-download/dest`，`LOCALAPPDATA` 指向空的 `<root>\AppData\Local`）：
   - 輸出先顯示 `No existing Phoenix install found; downloading official Discord Phoenix...`，抓取官方 manifest 得到 `Official Phoenix latest stable version: 2.0.101989`。
   - 下載進度輸出 `220.7 MiB`（231,400,509 bytes），約 6.1 秒完成；`Verifying official package SHA-256...` → `Verified package SHA-256: 4872f0c8317f39320c6374387dd04417b77ea5ba38b9755d575bc2268393d9cb`。
   - 解壓進度輸出到 `Verified and unpacked 26/26 Phoenix files...`；安裝到 `<root>\AppData\Local\Discord\phoenix-2.0.101989`。
   - Portable bundle 安裝到 `dest`：5 個檔案（`pv-inject.exe`、`pv_loader.dll`、`pv-launcher.exe`、`config.toml`、`Launch-PhoenixVencord.cmd`）；啟動腳本內容包含 `--multi-instance --no-store --secrets file`，**不含** `--start-minimized`，且指向隔離 root 下的 `Discord.exe`。
2. **獨立驗證安裝結果**（Python 重新計算 SHA-256，不依賴下載器自身輸出）：
   - 套件快取 `download-app/4872f0c8...`：大小 `231,400,509`、SHA-256 與 manifest 一致。
   - `phoenix-2.0.101989/Discord.exe`：大小 `569,340,856`、SHA-256 `12419BC30B7ED74ED5D02DBBF6DA0A9AE6DF7266C8D2153A9C93F461B2737085`（與先前唯讀觀察的正式安裝一致）。
   - 安裝樹 26 個檔案逐一比對 `delta_manifest.json` 的 `New.Sha256`：0 個雜湊不符、0 個缺少、0 個多餘；目錄下無 `.pv-staging-*` 殘留。
   - `discord-packaging.json` 欄位：`version=2`、`channel=stable`、`platform=win`、`runtime_executable=Discord.exe`。
   - `install-state/phoenix.toml` 內容為 `next = "2.0.101989"\n`；此空白環境原本沒有該檔，因此沒有產生 `.pv-backup`（先前單元測試已覆蓋既有檔案時的備份行為）。
   - 解壓後 TAR 掃描：27 member（`delta_manifest.json` + 26 `files/...`），全為 typeflag `'0'`、mode `0000644`、magic `ustar  \0`，結尾 1024 bytes 零，無其他資料；原始清單存於 `local/notes/full_distro_tar_members.txt`。
3. **重複執行 CLI `install`（重用既有安裝，不再下載）**：
   - 目標 `dest2`：成功安裝 5 檔案，log 中沒有 `Downloading Phoenix` 或 manifest／下載相關輸出。
4. **`status`／`discover`**：顯示 `Official Phoenix installs (read-only): 1`，版本 `2.0.101989`，指向隔離 root 的 `Discord.exe`，並列出 44 個內建外掛。
5. **Installed 版 `setup`**（在隔離 root 執行，`LOCALAPPDATA`／`APPDATA`／`USERPROFILE` 皆指向 root）：
   - 重用既有 Phoenix（未下載），安裝 PhoenixVencord 到 `<root>\AppData\Local\PhoenixVencord`（6 個檔案，含 `pv-edition.txt` 內容 `installed`）。
   - 輸出 `Discord default Phoenix setting: updated to distribution = "phoenix"`；`<root>\AppData\Local\Discord\launcher_settings.toml` 內容為 `distribution = "phoenix"`（此空白環境原本沒有該檔）。
   - 在隔離 `profile\Desktop` 與 `AppData\Roaming\Microsoft\Windows\Start Menu\Programs` 建立 `PhoenixVencord.lnk`。
6. **正式安裝未被觸碰**：測試前後遞迴統計正式 `%LOCALAPPDATA%\Discord\` 均為 `3415` 個檔案、總大小 `2,157,989,468` bytes、最新 mtime `1797690069.1912344`，完全相同。
7. **未執行**：未啟動下載得到的 `Discord.exe`（`LOCALAPPDATA` 環境變數覆寫不會改動 Windows Known Folder API，直接啟動可能讀寫正式 `%APPDATA%\discord`／`%LOCALAPPDATA%\Discord` 資料），因此「官方啟動器辨識手動安裝目錄」與「`installer.db` 是否需要同步登錄」仍未實測；GUI 完整下載流程也未實際點擊（避免 GUI 指向正式設定目錄）。

原始 log（`local/` 被 git 忽略）：`local/e2e-official-download/cli-install.log`、`cli-reuse.log`、`cli-setup.log`。

---

## 4. 尚未驗證 / 限制（未知）

1. **`installer.db` 未更新**：不確定乾淨機器官方啟動器是否需要 `installer.db` 的 phoenix key；目前只處理官方目錄配置、`discord-packaging.json` 驗證與 `install-state/phoenix.toml`。未在無既有 phoenix 記錄的機器啟動官方啟動器動態驗證（端到端測試已確認下載器產生的目錄配置與官方既有安裝一致）。
2. **官方啟動器辨識／啟動未實測**：隔離環境只用 CLI 驗證下載與安裝樹；因 Windows Known Folder API 不受環境變數覆寫影響，未在隔離環境啟動新的 `Discord.exe`，也未用真實帳號登入驗證。
3. **不支援 delta 套件**：只使用 manifest 的 `full` 套件；`Bsdiff`／`Existing` 操作會被拒絕。
4. **自動代理（PAC/WinHTTP automatic proxy）**：使用 `WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY`，不支援自訂 proxy 認證或手動指定 proxy；無法保證所有網路環境都能下載。
5. **GUI 自動下載路徑的實機點擊測試未執行**：GUI 已編譯通過，底層解析、下載、安裝與 installed 流程已由單元測試與 CLI 端到端測試覆蓋，但未在 GUI 實際點擊單一 `Install`。
6. **`download_to_part` 的 Content-Length 驗證**：伺服器若省略 `Content-Length` 且非 206，僅能以解壓／SHA-256 驗證完整性；現有官方 CDN 觀察有提供 `Content-Length` 與 `Accept-Ranges`。
7. **端到端未涵蓋 Range 續傳與雜湊不符重試的真實 CDN 情境**：這兩條路徑由本機 HTTP server 單元測試覆蓋；端到端下載為一次成功。
