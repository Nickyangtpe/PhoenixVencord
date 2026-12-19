# 正常開啟 Discord 自動注入（`pv-shim` auto-inject）技術報告

本報告記錄「使用者從桌面／開始功能表一般捷徑直接開啟 Discord，也要自動注入 PhoenixVencord」的設計、對正式安裝的唯讀觀察、實作與測試證據。所有動態測試僅在 `local/` 的隔離 fixture 執行；正式安裝僅唯讀檢查。報告不含個人路徑、憑證或帳號資料。

最後更新：2026-12-19

---

## 1. 需求與限制

- **需求（觀察：使用者指示）**：直接開啟 Discord（不經過 PhoenixVencord 捷徑／`Launch-PhoenixVencord.cmd`）時，只要目前是 Phoenix 發行版，就應自動注入 `pv_loader.dll`。
- **不要常駐背景**：不可用常駐 watcher 行程監視／等待 Discord；注入必須與 Discord 啟動同一個流程（shim 啟動後即結束）。
- **不碰 registry**：不使用 Image File Execution Options（IFEO）、`Run` key 或其他登錄值。
- **可還原／備份**：修改 Discord 檔案前要備份，且可從備份還原；不可把 Discord 弄到無法啟動。
- 其餘安全規則沿用 `AGENTS.md`：代理不得修改、注入、終止或重啟正式安裝；動態測試只用 `local/` 下的複本／fixture。

## 2. 目標程式身分（觀察）

以下為 2026-12-19 對本機正式安裝的**唯讀**觀察（`%LOCALAPPDATA%\Discord\`）：

| 檔案 | 大小 | SHA-256（前 16 hex） | 說明 |
|---|---:|---|---|
| `%LOCALAPPDATA%\Discord\Discord.exe` | 677,304 bytes | `46b25d304e4083d6…` | Rust `updater_launcher`；與 `app-1.0.9275\updater_launcher.exe` 位元組相同（先前的唯讀比對觀察） |
| `%LOCALAPPDATA%\Discord\updater_bootstrap.exe` | 6,420,920 bytes | `c5dcb983a44f6a74…` | 內含 `user-data-path`、`no-gui`、`root-path`、`release-channel`、`distribution`、`https://updates.discord.com/` 等字串 |
| `%LOCALAPPDATA%\Discord\phoenix-2.0.101989\Discord.exe` | 569,340,856 bytes | `12419bc30b7ed74e…` | 官方 stable Phoenix 用戶端 |
| `local/phoenix-2.0.101652/Discord.exe` | — | `5936e95f…` | 本機隔離測試複本 |

正式安裝的相關狀態（唯讀）：

- `launcher_settings.toml`：`distribution = "phoenix"`（代理部署流程會保留 `.pv-backup`）。
- `install-state\app.toml`：`next = "1.0.9275"`；`install-state\phoenix.toml`：`next = "2.0.101989"`；`install-state\handoff.toml` 曾記錄 `phoenix -> app`（`trigger = "settings_switch_back"`，`from_version = "2.0.101652"`）。
- `Discord.exe`（root launcher）嵌入的 `launcher.conf`：`channel = "stable"`、`executable = "Discord.exe"`、`version = "0.1.3"`；匯入 `CreateProcessW`、`WaitForSingleObject`、`GetExitCodeProcess`、`GetCommandLineW`、`MoveFileExW`、`MessageBoxW`、`CreateMutexA` 等。支援的旗標字串包含 `--processStart`、`--processStartAndWait`、`--process-start-args`、`--install`、`--uninstall`、`--download`、`--update`、`--check`、`--checkForUpdate`、`--updateSelf`、`--createShortcut`、`--removeShortcut`、`--releasify`，以及 `launcher_settings.toml`、`launcher.conf`、`install-state`、`updater_bootstrap.exe`。
- `updater_launcher.log` 最後一行顯示 root launcher 會依 `install-state` 選出 `phoenix-2.0.101989`（`selected …\phoenix-2.0.101989 from install-state: no legacy pointer`）。
- `SquirrelSetup.log` 最後幾行顯示官方捷徑／更新流程以 `--processStart Discord.exe --process-start-args --start-inactive` 呼叫 root launcher，再啟動 `app-1.0.9275\Discord.exe --start-inactive`（當時 distribution 為 app 的歷史記錄）。
- 正式安裝的捷徑：
  - 開始功能表 `Discord.lnk` → root `Discord.exe`，無參數。
  - 開始功能表 `Discord Inc\Discord.lnk` 與桌面 `Discord.lnk` → root `Discord.exe`，參數 `--processStart Discord.exe`。
- 原始唯讀 dump 在 `local/notes/launcher_dis_probe*.txt`、`local/notes/launcher_createprocess_func.txt`。

> **推論**：因為所有官方捷徑都指向 root `%LOCALAPPDATA%\Discord\Discord.exe`，把 root `Discord.exe` 換成 `pv-shim.exe`（官方原檔備份為 `Discord.exe.pv-backup`）即可涵蓋一般開啟、桌面／開始功能表捷徑與 `--processStart Discord.exe` 形式，而且不需要常駐行程或 registry。管理／更新旗標仍交給備份的官方 launcher 處理。

## 3. 設計（實作）

### 3.1 檔案與狀態

安裝版（Installed edition，`%LOCALAPPDATA%\PhoenixVencord`）由 `pv-launcher install`／`setup`／GUI 單一 `Install` 部署：

1. 先確保 `launcher_settings.toml` 為 `distribution = "phoenix"`（既有行為，`.pv-backup`）。
2. `pv_shim::install_auto_inject(discord_dir, bundle_dir)`：
   - 檢查 bundle 內的 `pv-shim.exe`、`pv-inject.exe`、`pv_loader.dll` 存在；`pv-shim.exe` 必須含標記 `PHOENIXVENCORD_AUTO_INJECT_SHIM_V1`（`SHIM_MARKER`，`crates/pv-shim/src/main.rs` 以 `black_box` 保留在 PE 中；release 檢查位於檔案 offset 246000）。
   - 若 `<discord_dir>\Discord.exe` 不存在：回傳 `SkippedNoLauncher`（不建立 shim）。
   - 若 root 已是 shim（含標記且 ≤ 8 MiB）：
     - 備份 `Discord.exe.pv-backup` 必須存在、是 `MZ` PE、大小 1..=64 MiB 且雜湊不同於 shim；否則嘗試從最新 `app-*\updater_launcher.exe` 修復備份（見 §3.5）。
     - shim 版本不同時原子替換 root（更新 shim）；寫入狀態。
   - 若 root 是官方 launcher（`MZ`、大小 1..=64 MiB）：
     - 以 SHA-256 驗證複製到 `Discord.exe.pv-backup`（先寫 `.pv-tmp-<pid>` 再 rename）。
     - 原子替換 root 為 `pv-shim.exe`，重新計算 SHA-256 驗證。
     - 寫入 `%LOCALAPPDATA%\PhoenixVencord\auto-inject.json`。
3. 狀態檔 `auto-inject.json`（`scheme: 1`）：`discord_dir`、`backup`、`official_sha256`、`official_size`、`shim_sha256`、`shim_size`。

### 3.2 `pv-shim.exe` 執行流程（`crates/pv-shim`）

`pv-shim` 是 Windows GUI subsystem 執行檔（PE subsystem 2），不是常駐程式。執行時：

1. 以 `current_exe().parent()` 作為 `discord_dir`（root `Discord.exe` 所在目錄）。
2. `plan_launch(discord_dir, args)` 決定 `Inject` 或 `Delegate`：
   - 參數分類（`classify_launcher_args`）：
     - 無參數 → `Normal { client_args: [] }`。
     - `--processStart Discord.exe`（可搭配 `--process-start-args "<args>"`）→ 解析內層參數、過濾 `--start-minimized`／`--start-minimized=...` 後為 `Normal`。`--process-start-args` 以簡單雙引號與反斜線跳脫規則切分（`split_windows_args`）。
     - 管理工作旗標（大小寫不敏感）：`--install`、`--uninstall`、`--download`、`--update`、`--check`、`--checkForUpdate`、`--updateSelf`、`--createShortcut`、`--removeShortcut`、`--releasify`、`--processStartAndWait`，或目標不是 `Discord.exe`、重複 `--processStart`、其他未知參數 → `Delegate`（原參數交給官方備份）。
   - 只有 `Normal`、`launcher_settings.toml` 唯一 `distribution = "phoenix"`、找得到最新官方 `phoenix-*\Discord.exe`（版本以數字逐段比較，例如 `2.0.101989 > 2.0.99999`）、且 bundle 有 `pv-inject.exe` 與 `pv_loader.dll` 時才 `Inject`；否則 `Delegate`。
3. `Inject`：
   - 執行 `<bundle>\pv-inject.exe <phoenix_exe> <bundle>\pv_loader.dll -- --multi-instance --no-store --secrets file [client_args]`，工作目錄為 bundle，環境變數 `PV_MODE=net-active`、`PV_CONFIG=<bundle>\config.toml`、`PV_LOG=<bundle>\pv-loader.log`，`CREATE_NO_WINDOW`，等待注入器結束。
   - 注入成功：shim 結束（不等待 Phoenix、不常駐）。
   - 注入失敗：附加 `%LOCALAPPDATA%\PhoenixVencord\pv-shim.log`；若 `Discord.exe.pv-backup` 存在，改為啟動備份官方 launcher（不等待）作 fallback；備份不存在時，若仍為 Phoenix distribution 且為一般啟動，直接以基礎參數啟動最新 Phoenix（未注入）。
4. `Delegate`：
   - 若備份存在：以 `CreateProcessW`（Rust `Command`）啟動 `Discord.exe.pv-backup` 並原樣傳遞參數，工作目錄 `discord_dir`，`CREATE_NO_WINDOW`，**不等待**（shim 立即結束）。
   - 備份不存在：對一般 Phoenix 啟動退回直接啟動最新 Phoenix；管理命令或非 Phoenix distribution 則回報錯誤（跳出 `MessageBoxW` 顯示復原指引，exit 1）。
   - 已知事實（觀察，先前驗證）：`CreateProcessW` 可以直接執行副檔名為 `.pv-backup` 的 PE（以 temp 內 `cmd.exe.pv-backup` 測試）；`Start-Process`／ShellExecute 則不行，所以 shim 使用 Rust `Command`／`CreateProcessW`。

### 3.3 狀態與 `pv-launcher status`

- `auto_inject_status(bundle_dir)`（`pv-launcher status`／GUI 初始狀態會顯示）：
  - `NotInstalled`：沒有 `auto-inject.json`。
  - `Active`：備份存在且 root 含 shim 標記。
  - `OverwrittenByOfficialUpdate`：備份存在但 root 已不是 shim（例如官方更新覆寫了 root `Discord.exe`）→ 提示重跑 `install`／`setup`／GUI `Install`。
  - `BackupMissing`：狀態存在但備份檔不存在。
  - `StateUnreadable`：狀態檔無法解析。
- `pv-shim.log` 只會附加記錄注入失敗與 fallback 失敗；解除安裝不刪除（與 `pv-loader.log` 相同）。

### 3.4 解除安裝與還原（`uninstall_auto_inject`／`uninstall_bundle`）

`pv-launcher uninstall` 或 GUI `Uninstall`：

1. 先呼叫 `uninstall_auto_inject(bundle_dir)`：
   - 沒有狀態檔 → `NotInstalled`。
   - 狀態可讀、備份存在且雜湊等於狀態記錄的 `official_sha256`：
     - root 仍是 shim 或不存在 → 驗證後把備份還原成 `Discord.exe`，刪除備份與狀態 → `Restored`。
     - root 已被較新的官方版本取代 → **不覆寫** root，只刪除過期備份與狀態 → `LeftOfficialLauncher`。
     - 備份雜湊與記錄不符 → 回報錯誤，uninstall 中止（保留 bundle 檔案，避免把錯誤的備份蓋回 root）。
   - 狀態可讀、備份不存在但 root 仍是 shim → 嘗試從最新 `app-*\updater_launcher.exe` 還原（見 §3.5）；找不到則回報錯誤，**中止解除安裝**並保留 PhoenixVencord 檔案，避免留下無法啟動的 Discord。
   - 狀態不可讀 → 以 bundle 的父目錄推得 sibling `Discord` 目錄：root 仍是 shim 且備份有效時還原；否則中止並保留檔案。
2. 還原成功後才移除 bundle 檔案：`pv-inject.exe`、`pv_loader.dll`、`Launch-PhoenixVencord.cmd`、`pv-launcher.exe`（非執行中自身）、`pv-shim.exe`、`auto-inject.json`、`pv-edition.txt`，以及安裝版建立的桌面／開始功能表捷徑；**保留** `config.toml`、Phoenix 安裝、`launcher_settings.toml` 與 `.pv-backup`。

### 3.5 備份遺失／損壞時的修復（推論＋唯讀觀察的支持）

- 觀察：正式安裝的 root `Discord.exe`（677,304 bytes，`46b25d30…`）與 `app-1.0.9275\updater_launcher.exe` 位元組相同。
- 因此當 `Discord.exe.pv-backup` 缺少或不是有效 PE 時，`recover_official_launcher` 會掃描 `discord_dir\app-*\updater_launcher.exe`，依版本由新到舊挑選第一個是 `MZ` 且不含 shim 標記、大小 ≤ 8 MiB 的檔案作為替代備份／還原來源；`install_auto_inject` 用原子複製＋SHA-256 驗證寫入備份，並重新記錄 `official_sha256`。
- 這是對「官方 root launcher 與 app 目錄內 `updater_launcher.exe` 相同」觀察的依賴；若未來版本兩者不同，此修復最多只會把同為官方（但可能不同版）的 launcher 放回 root，且只在原備份無法使用時發生。屬**推論**，尚待官方更新流程實測。

## 4. 測試證據（實際執行）

### 4.1 單元測試

- `cargo test -p pv-shim --offline`：**10 passed, 0 failed**。覆蓋：參數分類（一般／`--processStart`／管理旗標／非 Discord 目標）、distribution 解析（唯一 phoenix／其他／缺少／重複）、`plan_launch`（正常注入、非 Phoenix 委派、缺 Phoenix 委派、缺 bundle 委派）、injector 參數（順序、base args、過濾 `--start-minimized`）、安裝（備份＋替換＋狀態）、冪等重複安裝、官方更新覆寫後重新安裝、解除安裝還原、解除安裝保留較新官方 launcher、缺少備份時從 `app-*\updater_launcher.exe` 還原、非 PE 守衛、以 `Command` 啟動 `.pv-backup` PE（`cmd.exe.pv-backup` 經 `cmd /c echo` 觀察）、版本數字比較、損壞備份修復與狀態不可讀時解除安裝。
- `cargo test --workspace --offline`：見 `HANDOFF.md` 最新數字（包含 `pv-shim` 10 tests 與 `pv-launcher` 更新後的測試）。
- release `target/release/pv-shim.exe`：326,144 bytes，SHA-256 `8cc1e9aa6a130ccc…`；PE subsystem 2（GUI）、machine `0x8664`；`SHIM_MARKER` 在檔案 offset 246000 唯一出現一次。

### 4.2 隔離端到端測試（`local/e2e-auto-inject/run-auto-inject-e2e.ps1`）

測試在 `local/e2e-auto-inject/fixture/` 建立假的 `AppData\Local\Discord` 與 `AppData\Local\PhoenixVencord`，以 `LOCALAPPDATA` 指向 fixture 執行 `pv-launcher.exe install-portable`（fixture 預先寫入 `pv-edition.txt=installed` 以觸發 auto-inject；`uninstall` 時設定 `PV_SKIP_SHORTCUTS=1` 避免碰到真實桌面／開始功能表捷徑），再把 `pv-inject.exe`／`pv_loader.dll` 換成只記錄呼叫的 `local/tools/fake_helper.exe`（記錄 argv、cwd、`PV_MODE`／`PV_CONFIG`／`PV_LOG`；`PV_FAKE_EXIT` 控制退出碼）。這是因為 `pv-shim` 只檢查注入器存在，實際注入邏輯只在 `local/` 外的真正 `pv-inject.exe`。

實際結果（exit 0，`local/e2e-auto-inject/run.log`）：**ALL AUTO-INJECT E2E CHECKS PASSED**

1. 安裝：root `Discord.exe` 被換成 `pv-shim.exe` 相同 SHA-256；`Discord.exe.pv-backup` 與原官方 fixture 相同；`auto-inject.json` 寫入。
2. A 一般啟動（無參數）：shim exit 0；注入器被呼叫一次；目標是 `phoenix-2.0.200001\Discord.exe`（不是 `phoenix-2.0.99999`，驗證數字版本排序）；參數含 `[--multi-instance][--no-store][--secrets][file]`；`PV_MODE=net-active`、`PV_CONFIG=…\PhoenixVencord\config.toml`、`PV_LOG=…\PhoenixVencord\pv-loader.log`；沒有委派官方備份。
3. B `--processStart Discord.exe --process-start-args "--start-inactive --start-minimized"`：注入一次最新 Phoenix；`--start-inactive` 有傳入，`--start-minimized` 被過濾。
4. C distribution 改為 `app`：委派 `Discord.exe.pv-backup` 一次，參數 `[--processStart][Discord.exe]` 原樣，不使用注入器。
5. D `--update`：委派官方備份並傳 `[--update]`。
6. E 注入器 exit 1：先呼叫注入器，再委派官方備份；`pv-shim.log` 記錄 `injection failed`。
7. H 模擬官方更新覆寫 root 後重新 `install`：新的官方 launcher 成為備份、shim 重新安裝。
8. G `uninstall`：還原較新的官方 launcher、刪除備份與 `auto-inject.json`、移除 `pv-shim.exe`；保留 `config.toml` 與 Phoenix 安裝。
9. F 備份不存在且注入失敗：先試注入器，再直接啟動最新 Phoenix，帶 `[--multi-instance][--no-store][--secrets][file]`。
10. 正式安裝的 root `%LOCALAPPDATA%\Discord\Discord.exe` SHA-256 與大小在測試前後不變（唯讀 hash 比對）。

> 注意：此 E2E 驗證 shim 的決策、參數、環境變數、備份／還原與 fallback；**沒有**對真的 Phoenix 進行注入，也沒有在正式路徑部署 shim。

## 5. 觀察／推論／未知

### 觀察

- 正式 root `Discord.exe` 是官方 updater launcher，官方捷徑皆指向它；`app-*\updater_launcher.exe` 與 root 位元組相同（先前唯讀比對）。
- `pv-shim.exe` release 建置成功，子系統為 GUI（2）、含 shim 標記；`pv-shim` 10 個單元測試與 `local/` 隔離端到端腳本全部通過。
- `pv-launcher` 的 Installed 安裝流程（單元測試 fixture）會備份 root、安裝 shim、在重複執行時回報 `AlreadyActive`，解除安裝會還原；官方更新覆寫 root 後解除安裝不覆寫新官方 launcher。
- Rust `Command`／`CreateProcessW` 能啟動 `.pv-backup` 副檔名的 PE。

### 推論

- 因為官方匯入 `CreateProcessW` 且捷徑指向 root，替換 root `Discord.exe` 應能攔截到所有正常啟動路徑（無參數、`--processStart Discord.exe`、`--process-start-args`），並讓管理命令走官方備份。
- `app-*\updater_launcher.exe` 可作為 root 官方 launcher 遺失備份時的修復來源。
- shim 以 `%LOCALAPPDATA%\Discord` 的 sibling `PhoenixVencord` 作為 bundle 位置，對預設官方安裝布局足夠。

### 未知／待驗證

- **官方更新是否會覆寫 root `Discord.exe` 及其流程**：若官方更新把 root `Discord.exe` 換回官方版本，`auto-inject` 會變成「被官方更新覆寫」狀態（`pv-launcher status` 可偵測），正常開啟將不再注入，需重跑 `install`／`setup`／GUI `Install`。官方更新是否會在未經 shim 管理命令的情況下發生、以及是否會保留／處理 `Discord.exe.pv-backup`，尚未在真實更新中觀察。
- **正式安裝的實際部署與啟動**：依安全規則代理不修改正式安裝、也不啟動正式 Discord；shim 攔截真實官方捷徑、`updater_bootstrap.exe` 與真正的 `pv-inject.exe` 注入組合仍需使用者更新 Installed 版後實際測試。
- **非預設 `LOCALAPPDATA`／重導向 Known Folder**：`pv-shim` 以 `current_exe().parent()` 取得 Discord 目錄，bundle 假設為 sibling `PhoenixVencord`；`is_official_phoenix_exe` 也以路徑結尾 `AppData\Local\Discord\phoenix-*` 判斷。若 Windows 使用者設定檔重導向（例如部分 OneDrive／企業環境）使路徑不含 `AppData\Local\Discord` 字面，shim 將不視為官方 Phoenix 而改為委派備份（fail-safe 但不注入）。尚未在重導向環境驗證。
- **`updater_bootstrap.exe` 直接更新 root 的行為**、以及 root shim 被官方安裝器／`--updateSelf` 處理時的互動，仍屬未知；shim 對這些管理旗標一律委派備份官方 launcher。
- 正式安裝目前已部署的 shim 尚不存在；需使用者以新封裝執行 `pv-launcher.exe install`（或 `setup`／GUI `Install`）才會部署。

## 6. 工具與可重現指令

- release 建置與單元測試（在 `PhoenixVencord/`）：
  ```powershell
  cargo test -p pv-shim --offline
  cargo test --workspace --offline
  cargo build --workspace --release --offline
  ```
- 檢查 shim 標記與 PE 子系統（唯讀）：
  ```powershell
  python -c "b=open('target/release/pv-shim.exe','rb').read(); m=b'PHOENIXVENCORD_AUTO_INJECT_SHIM_V1'; print(len(b), b.find(m), b.count(m))"
  ```
- 隔離端到端（不接觸正式安裝）：
  ```powershell
  powershell -NoProfile -ExecutionPolicy Bypass -File local\e2e-auto-inject\run-auto-inject-e2e.ps1
  ```
  fixture 與 log 位於 `local/e2e-auto-inject/`（`local/` 被 git 忽略）。
- 假 helper 原始碼：`local/tools/fake_helper.rs`（本地編譯 `local/tools/fake_helper.exe`）。
- 原始唯讀 launcher 探測：`local/notes/launcher_dis_probe.txt`、`launcher_dis_probe2.txt`、`launcher_dis_probe3.txt`、`launcher_createprocess_func.txt`。
- 正式安裝狀態唯讀檢查（不寫入）：讀取 `%LOCALAPPDATA%\Discord\` 的 `launcher_settings.toml`、`install-state\*.toml`、`updater_launcher.log`、`SquirrelSetup.log`、捷徑目標與檔案 SHA-256。
