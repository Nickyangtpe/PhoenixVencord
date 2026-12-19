# No-Nitro / 無存取權 Access-gate Bypass — 技術報告

> 本報告記錄 PhoenixVencord 對 Discord Phoenix「No Access」存取閘門（無 Nitro／無 Phoenix app access 帳號）的逆向分析、定位規則與修補設計。
> 依 `AGENTS.md`「技術研究必須寫成文件」規則整理；原始 dump、掃描輸出與工具留在 `local/notes/`、`local/tools/`。
> 本報告**不含**任何憑證、帳號資料或個人絕對路徑。

最後更新：2026-12-19

## 0. 證據分類與目標識別

- **觀察（Observed）**：由本機二元檔唯讀 PE/Capstone 掃描、反組譯或實際跑過的測試得到。
- **推論（Inferred）**：由觀察合理推得，尚未單獨動態驗證。
- **參考（Reference）**：來自公開參考專案的行為規則對照；本專案以 Rust 獨立實作，未複製其程式碼。
- **未知（Unknown）**：尚未確認，不可當作事實。

| 項目 | Phoenix 2.0.101652（legacy 基準） | Phoenix 2.0.101989（新版目標） |
|---|---|---|
| 產品／平台 | Discord Phoenix / stable / win x64 | Discord Phoenix / stable / win x64 |
| 主程式 | `Discord.exe` | `Discord.exe` |
| 大小 | 534,979,000 bytes | 569,340,856 bytes |
| SHA-256 | `5936E95F13AA4112B1115AFC9C2BD158B7D802681145F73D2F823DD202CE93B0` | `12419BC30B7ED74ED5D02DBBF6DA0A9AE6DF7266C8D2153A9C93F461B2737085` |
| Image base | `0x140000000` | `0x140000000` |
| 分析來源 | `local/phoenix-2.0.101652/Discord.exe`（隔離複本）與 `local/ida/phoenix-2.0.101652.i64` | `%LOCALAPPDATA%\Discord\phoenix-2.0.101989\Discord.exe` 唯讀分析（代理未寫入／注入／啟動） |
| 主要 section | 略（見 `embedded-gpui-settings-2.0.101652.md`） | `.text 0x1000+0x1410b6f6`、`.rdata 0x1410d000+0xc43866c`、`.data 0x20546000+0x12c538`、`.pdata 0x20673000+0x16e73f8` |

> 所有 patch 都必須先驗證目標位址可讀、入口 bytes 合理且位於 `.text` 的可修補函式內；任何一步失敗都 fail-closed，不寫入 patch。

---

## 1. 問題背景

Phoenix 對「沒有 Phoenix app access」的帳號顯示存取閘門頁面（例如 "This account does not have access to Phoenix..."），舊版以 `desktop_access_gate_blocked` 字串與 `ClientAccessGate` 狀態為核心；新版 2.0.101989 已移除該字串錨點，改用 experiment 定義（app-access experiments）評估是否允許進入。

Vencord 等外掛體驗需要先繞過這層 client-side access gate，讓沒有 Nitro／沒有 Early Access 的帳號也能進入 Phoenix 本體。本專案目標是：

- 2.0.101652：保留已動態驗證過的 legacy reader patch。
- 新版（2.0.101989 起）：不依賴固定 RVA，改用結構化掃描 experiment definition、RIP-relative reference 與 `.pdata` unwind，定位 evaluator 函式並令其回傳「允許」。
- 兩種路徑皆整合在 `PV_MODE=net-active` 與 legacy 模式；patch 失敗只寫 log，不 panic、不合理覆寫。

---

## 2. Phoenix 2.0.101652（legacy 路徑，觀察）

- `.rdata` 存在錨點字串 `desktop_access_gate_blocked`。
- 以字串交叉參考定位 gate page function：RVA `0x757f59f..0x757f673`（VA 以 base `0x140000000` 換算）。
- 由 page function 的 `cmp al, 2` 呼叫形狀定位唯一 `ClientAccessGate` reader：**RVA `0x757ce62`**，prologue `55 56 57 53 48 83 ec 68`。
- 修補方式：
  - `patch` / `net-active`：reader 入口寫入 `B0 02 C3`（`mov al, 2; ret`，回傳「沒有閘門」狀態）。
  - `hook`：入口寫入 14-byte 絕對跳轉至 `pv_access_gate_hook`，hook 回傳 `2` 並累計命中次數。
  - `probe`：只定位、不寫入。
- 實作位置：`crates/pv-loader/src/lib.rs` 的 `locate_access_gate()`、`install_gate_bypass()`；`pv-loader` 單元測試覆蓋 detour/patch bytes。

**限制**：此路徑依賴 2.0.101652 專屬字串與 RVA，對 2.0.101989 無效（找不到錨點）。

---

## 3. Phoenix 2.0.101989（新版 experiment 路徑）

### 3.1 觀察：舊錨點消失，改由 experiment 評估

- `desktop_access_gate_blocked` 字串不存在於 2.0.101989。
- 存在多個 Phoenix app-access experiment 定義；2.0.101989 實際出現：
  - `2026-11-phoenix-app-access`：
    - 字串位於 `0x157e93047`、`0x1597bccf0`（`.rdata` 內 VA）。
    - raw definition slot：`0x157e93e60`、`0x1597c0a30`。
    - 經前置 slice 候選擴充後的最終 slot 集合包含：`0x157e93e60`、`0x1597c0a20`、`0x1597c0a30`。
  - `2026-12-phoenix-app-access-desktop`：
    - 字串位於 `0x157e931c4`、`0x1597c0940`。
    - raw definition slot：`0x157e94018`、`0x1597c0978`。
    - 最終 slot 集合包含：`0x157e94018`、`0x1597c0968`、`0x1597c0978`。
  - `2026-12-phoenix-app-access` 在此版本不存在。
- 相關 rollout 實驗字串亦存在（例如 `2026-11-phoenix-rollout`、`2026-12-phoenix-rollout-desktop`），但不在本 bypass 的 9 個 app-access 名稱清單中。

### 3.2 官方 patcher 行為規則（參考，Rust 獨立重寫）

`crates/pv-loader/src/access_gate.rs` 依 Vendicated/DiscordPhoenixPatcher 的**可觀察行為**重寫（該 repo 查無 LICENSE，僅作行為參考；見 `licenses/README.md`）：

1. 檢查 9 個 Phoenix app-access experiment 名稱：
   - `2026-11-phoenix-app-access`
   - `2026-12-phoenix-app-access`
   - `2026-12-phoenix-app-access-desktop`
   - `2027-01-phoenix-app-access`
   - `2027-01-phoenix-app-access-desktop`
   - `2027-02-phoenix-app-access`
   - `2027-02-phoenix-app-access-desktop`
   - `2027-03-phoenix-app-access`
   - `2027-03-phoenix-app-access-desktop`
2. 在 `.rdata` 搜尋存在的 experiment 名稱字串（可能有多個副本）。
3. 掃描所有**非可執行**資料 section（8-byte 對齊），尋找 `{ptr, len, 0}` 的 slice 結構：`ptr` 指向名稱字串、`len == 名稱長度`、第三欄位為 0（Rust `&str`/slice 形狀）→ 視為 raw definition slot。
4. 往前擴充 slice 候選：以 16 bytes（`2 * width`、`width = 8`）為步進，最多兩步（`-16`、`-32`），條件為 `{ptr, len, 0}` 且 `0 < len <= 256`、`ptr` 指向 `.rdata` 起點至影像資料尾端之間的 inline data → 加入 slot 集合；不符合即停止。
5. 追蹤一層指標表：掃描資料 section 的 8-byte 對齊 qword，若值等於任一已找到的 definition slot，把該 qword 所在位址也加入 slot 集合。
6. 掃描 `.text` 的 x64 RIP-relative 指令：
   - 前一 byte 為 REX prefix `0x48` 或 `0x4C`；
   - opcode 為 `0x8B`（mov）或 `0x8D`（lea）；
   - ModRM `& 0xC7 == 0x05`；
   - `target = instruction_va + 7 + disp32`；若 `target` 屬於 slot 集合即記為 reference。
7. 用 `.pdata` 的 `RUNTIME_FUNCTION`（12 bytes：`begin,end,unwind`）二分搜尋 reference 所屬函式：
   - 先檢查 `reference_end <= entry.end`；
   - 若 `unwind != 0`，解析 x64 unwind info：`version/flags = info[0]`，`(info[0] >> 3) == 4` 表示 `UNW_FLAG_CHAININFO`；
   - chained entry 位於 `unwind + 4 + ((info[2] + 1) & !1) * 2`，讀出 12 bytes 新的 `{begin,end,unwind}` 並重複，直到非 chained（以 `HashSet` 偵測循環）；
   - 若 `.pdata` 查無邊界，套用 tiny-leaf fallback：從 reference 前後各最多 64 bytes 內尋找 `0xCC` padding 邊界，前後都必須落在 `0xCC` 才算有效。
8. 驗證函式 `begin` 位於 `.text`、`end <= text_end`、`begin + 3 <= end`，且 reference 不超出函式結尾。
9. 對每個唯一 evaluator 入口寫入 **`B0 01 C3`**（`mov al, 1; ret`，回傳 Rust `Option<bool>::Some(true)` 的低位元組結果）。

### 3.3 2.0.101989 靜態掃描結果（觀察）

依上述規則掃描得到 2 個唯一 slot-ref evaluator 函式：

| Evaluator 入口 RVA | 函式範圍 | 備註 |
|---|---|---|
| `0x15085bd71` | `0x15085bd71..0x15085bf57` | 被 `.pdata` 確認為函式邊界 |
| `0x1508c426c` | `0x1508c426c..0x1508c442a` | 被 `.pdata` 確認為函式邊界 |

`apply_experiment_bypass()` 會將這兩個入口寫入 `B0 01 C3`。

其他直接引用 experiment 名稱字串、但**未經 slot reference 命中**的函式（依官方規則不列入 patch）：

- `0x1508a2391`（`0x1508a2391..0x1508a335f`）
- `0x1508c4162`（`0x1508c4162..0x1508c419d`）
- `0x1508c46a1`（`0x1508c46a1..0x1508c48bb`）

### 3.4 相關 call graph（觀察／推論）

- `0x1508c4162`：
  - 以 `rdx = 0x1597c08d8` 呼叫 `0x15085d30f`，若回傳 `al == 2` 直接返回；
  - 否則以 `rdx = 0x1597bccf0`（`2026-11-phoenix-app-access`）、`r8d = 0x1a`（長度 26）呼叫 `0x14c871cb0`。
- `0x15085d30f`：呼叫 `0x14c845b20` 取得物件後，`call 0x1508c426c`，回傳其 `al`。
- `0x1508c41ac`：
  - 預設 `al = 2`；
  - 若 `[rcx+0x3870] == 2`、或 `[rcx+0xbbe0] == -1`、或 `[rcx+0xd45] != 0` 則直接返回 `2`；
  - 否則呼叫 `0x1508c426c`，將 `al == 1` 轉為 `sete al`。
- `0x1508c426c`：檢查同一組狀態欄位；讀取 `[rdi+0x2020] == 1`、`[rdi+0xc426]` 選擇 experiment 定義位址（`0x1597c0968`/`0x1597c0a20`、`0x1597c09e0`/`0x1597c0a98`），呼叫 `0x150865f51`、`0x150865eea` 評估，最後組合成 `al` 0..2。
- `0x1508c46a1`：呼叫 `0x15085d2a5` 檢查 `0x1597c0b08`，失敗路徑再以 `2026-11-phoenix-app-access` 呼叫 `0x14c871270`，之後呼叫 `0x15085e571`、`0x15085fa17` 等。
- **推論**：patch `0x1508c426c` 與 `0x15085bd71` 入口讓它們直接回傳 `Some(true)`，可避開 experiment 評估；但此結論尚未在 blocked／非 Nitro 帳號動態驗證。直接字串引用函式是否需要額外處理仍屬未知。
- **後續更正（2026-12-19）**：使用者回報 Installed 版（2.0.101989）關閉再開啟後仍見「No Access」，且 `%LOCALAPPDATA%\PhoenixVencord\pv-loader.log` 顯示兩個 evaluator 都已成功修補為 `B0 01 C3`、`mode=net-active`。因此「只補 evaluator 即可」在實際 blocked 帳號不成立；真正控制路由頁面的 `ClientAccessGate` 元件位元組另有生產／對應路徑，見 §3.6。

### 3.5 Gate 顯示頁（觀察）

- 新版 gate page function：`0x1467e76f0..0x1467e78292`（0xba2 bytes；完整 disassembly 見 `local/notes/gate_2.0.101989_page.txt`）。
- 函式開頭保存 `dl`（頁面狀態）與 32 bytes 參數；後續依狀態建構文字與 UI。
- 另有 `0x146784860..0x1467848a1`：以 `rcx+0x4c8` 與 gate route key `0x155082600`（`[0x14678486f+0xe8fdd91]`）呼叫 `0x14dc99ab0`；若鍵不存在則以 `rdx=0x1467e76f0`（gate page builder）tail-jump `0x14682802d`。唯一 `E8` caller 是 `0x1469a7b34`（`local/notes/gate_page_entry_xrefs.txt`、`gate_router_146784860.txt`）。推論：這是 gate route 的註冊／存在性檢查，不是繞過 `0x146752590` 的另一條 gate 顯示決策；未單獨動態驗證。
- 顯示字串包含 "This account does not have access to Phoenix..." 等（不在此重貼完整 UI 文案）。

### 3.6 2026-12-19 追加：重啟仍見 No Access 的路由與元件位元組分析

#### 觀察：實際載入日誌與使用者回報

- 使用者回報：關閉後重新開啟 Installed 版（`%LOCALAPPDATA%\PhoenixVencord`、官方 Phoenix `2.0.101989`）仍顯示 `No Access`／`This account does not have access to Phoenix. Switch back to keep using Discord.`。
- 唯讀檢查正式安裝的 `pv-loader.log`（不記錄帳號資料）：兩次 attach（不同 PID）皆為 `mode=net-active`、legacy anchor 不存在、experiment evaluators `0x1085bd71`、`0x108c426c` 已 patch 成 `B0 01 C3`；因此 DLL 確實有載入，但閘門仍出現。
- 唯讀檢查正式安裝的 `Launch-PhoenixVencord.cmd`（舊版）直接呼叫 `pv-inject.exe "%LOCALAPPDATA%\Discord\phoenix-2.0.101989\Discord.exe" "%~dp0pv_loader.dll" -- --multi-instance --no-store --secrets file %*`；當時桌面與開始功能表捷徑皆不存在（代理未修改正式安裝）。
- 分析對象：`%LOCALAPPDATA%\Discord\phoenix-2.0.101989\Discord.exe`（SHA-256 `12419BC3...`，與 §0 一致），唯讀 mapped PE + Capstone 有界反組譯。

#### 觀察：路由決策鏈

- 路由 key `0x155082600`；lookup `0x146828e63`；route handler `0x1467db80a..0x1467dcd17`。
- `0x1467dbb83: call 0x146752590`，接著：
  - `0x1467dbb89: cmp al, 2`
  - `0x1467dbb8b: setne al`
  - `0x1467dbb8e: sete dl`
  - `0x1467dbe72: test al, al`
  - `0x1467dbe74: je 0x1467dc266`（normal page builder）
- 因此 `0x146752590` 回傳值只要不等於 `2`，`al` 就會是 `1`，route handler 不會跳到 `0x1467dc266`，而進入 gate 分支；gate 分支內 `0x1467dc05a: call 0x14a2b0411` 讀取頁面狀態。
- 頁面狀態 getter `0x14a2b0411..0x14a2b0457`（bytes 開頭 `53 48 83 ec 20 8a 1d ...`）只有兩個 caller：observer `0x146754e5c` 與 route gate builder `0x1467dc05a`（以 `.text` 的 `E8 rel32` 掃描確認）。
- 訊息對應（先前觀察，與本次使用者畫面一致）：狀態 `dl == 2` 顯示 `This client is only available for select users. Log out to use another account.`（Log Out + Switch Back）；`dl != 2` 顯示 `This account does not have access to Phoenix. Switch back to keep using Discord.`（僅 Switch Back）。使用者看到後者，代表 getter 回傳不是 2，且 gate 分支確實被進入。

#### 觀察：`0x146752590`（元件位元組 → 路由狀態）

- 函式範圍 `0x146752590..0x146752676`，prologue `55 56 57 53 48 83 ec 68 ...`（`local/notes/gate_fn_146752590_146754e5c.txt`）。
- `0x14675263b: call 0x1469a05b6`、`0x146752647: call 0x1469a0bfd` 從 `router+0xe8` 取得 `ClientAccessGate` 元件資料；若 `rax == 0` 則 `mov cl, 0xff`（`0x146752652..0x146752656`），否則 `mov cl, byte ptr [rax]`。
- `0x146752658: call 0x1508c419d` 將該位元組映射；回傳值存入 `ebx` 後於 `0x146752669: mov eax, ebx` 回傳。
- Mapper `0x1508c419d..0x1508c41ab` 原始 15 bytes：`80 f9 ff 0f b6 c9 b8 02 00 00 00 0f 45 c1 c3`，即 `cmp cl, 0xff; movzx ecx, cl; mov eax, 2; cmovne eax, ecx; ret`。
  - 只有 `0x1508c419d` 這一個 leaf 符合此 15-byte 簽章（2.0.101989 全 `.text` `bytes.find` 唯一命中）。
  - 全 `.text` `E8 rel32` 掃描的唯一 caller 是 `0x146752658`。
  - `.pdata` 查無獨立函式邊界（leaf，緊鄰下一個函式 `0x1508c41ac`）；不可覆寫超過 leaf 範圍。
  - 語意：`cl == 0xff`（元件不存在）→ 回傳 `2`；否則原樣回傳元件位元組（`0`/`1` 等）。`2` 在 route handler 代表「不進 gate、走 normal page」。元件存在但值為 `0` 或 `1` 時仍會被送入 gate 分支；這正是 evaluator 已回傳 `Some(true)` 卻仍顯示 No Access 的來源（推論：元件位元組由其他 rollout／帳號 grant 輸入決定，見下）。
- 2.0.101652 也可找到一個相同 15-byte 簽章（`0x14eefa091`，唯一命中）；但 legacy anchor 路徑先成功並在 reader `0x757ce62` 寫入 `B0 02 C3` 後直接 return，不會使用 mapper patch。2.0.101989 沒有 legacy anchor，才進入 experiment + mapper 路徑。

#### 觀察：`0x146752590` 的 7 個 caller 與回傳 2 的效果

以 `.text` `E8 rel32` 掃描得到 7 個 call site（完整片段見 `local/notes/gate_state_returns_callers.txt`）：

| Caller | 所屬函式 | 回傳 `al == 2` 時 |
|---|---|---|
| `0x146754e1e`、`0x146754e2d` | observer `0x146754d8b..0x146754f82` | `cmp al,2; je` 直接返回；不呼叫 `0x14a2b0411`／`0x1508c4156`，不送 `access_gate_shown` 類事件 |
| `0x14675545b` | `0x1467553b8..0x146755487` | `cmp al,2; je 0x146755472`，跳過 `0x14b70cb60` |
| `0x1467dbb83` | route handler `0x1467db80a..0x1467dcd17` | `setne al` 得 0 → `je 0x1467dc266` normal page |
| `0x1468c83fe` | `0x1468c83d0..0x1468c8424` | `cmp al,2; je` 跳過 `0x14b70cb60` |
| `0x1468d0af1` | `0x1468d0a70..0x1468d0b3e` | `cmp al,2; je` 跳過 `0x14b929330` |
| `0x14698455a` | `0x146984510..0x146984590` | `cmp al,2; je` 跳過 `0x14b70cb60` |

- 觀察：所有 caller 都只比較 `al` 是否等於 `2`（或 `test al,1`）；沒有任何 caller 在等於 `2` 時需要元件原始值。
- 推論：讓 mapper 永遠回傳 `2` 等價於所有消費者都看到「無閘門」，且不會破壞 normal route；被跳過的 `0x14b70cb60`／`0x14b929330` 為 gate 相關處置（細節語意未逐一隔離，列未知）。

#### 觀察／推論：元件位元組的生產端線索（未完全隔離）

- `0x1468087b3`（`Model<ClientAccessGate>` insert helper）唯一 caller 是 `0x14689973e`，位於 `0x146899668..0x146899a69`；`0x146899668` 應是 `ClientAccessGate` entity/model 建立流程（推論）。
- `0x1469a05b6` 唯一 caller 為 `0x14675263b`；`0x1469a0bfd` 唯一 caller 為 `0x146752647`（即僅由 `0x146752590` 讀取）。
- `PhoenixSetting` 資料區 `0x1574fcc00`：`"PhoenixSetting"`（`0x1574fcc08`，長度 14）、`"2026-12-phoenix-rollout-desktop"`（`0x1574fcc18`）、`"2026-11-phoenix-switch-entrypoint"`（`0x1574fcc8c`）；slice 結構位於 `0x1574fcc48`、`0x1574fccb0`、`0x1574fccf0`。此資料區唯一的 RIP-relative 引用集中在 `0x14a2e0128`（`0x14a2e014e/016b/01af/01e5`）。
- 全域 `G1 = 0x160667a91`、`G2 = 0x160667a90`；setter `set_G1 = 0x14a2e02b9`、`set_G2 = 0x14a2e00fd`（舊筆記 `gate_state_globals_2.0.101989.txt` 標頭把 G2 誤寫為 `0x160667a8a`，以 `0x160667a90` 為準）。
- rollout 字串區 `0x1597c0900` 附近有 31 個 RIP-relative 引用；`"2026-12-phoenix-rollout-desktop"`（`0x1597c09aa`）、`"2026-11-phoenix-rollout"`（`0x1597c0a63`）與 app-access 字串同區，但不在 9 個 `EXPERIMENTS` 清單中。
- 未知：G1/G2 的執行期值、從帳號 auth/網路回應到 `set_G1`/`set_G2` 的完整路徑，以及 `0x146899668` 產生元件位元組是否直接讀取 G1/G2／PhoenixSetting；本次不宣稱已釐清，只以 mapper 消費端修補繞過。

---

## 4. 實作對照（`crates/pv-loader/src/access_gate.rs` + `lib.rs`）

| 項目 | 實作 |
|---|---|
| 實驗清單 | `pub(crate) const EXPERIMENTS: [&str; 9]` |
| 回傳 true patch | `RETURN_TRUE = [0xB0, 0x01, 0xC3]` |
| 找 experiment slot | `experiment_slots(image, experiment) -> Result<HashSet<u64>, String>` |
| 找 RIP-relative reference | `locate_experiment_evaluators(image) -> Result<ExperimentGate, String>` |
| `.pdata` 函式查找／chain unwind | `find_function_for_reference()`、`primary_x64()` |
| tiny-leaf fallback | `tiny_leaf_stub_start()`（前後最多 64 bytes，需 `0xCC` 邊界） |
| 找 evaluator 並修補 | `apply_experiment_bypass(image) -> Result<ExperimentGate, String>` |
| Gate mapper 簽章 | `GATE_MAPPER_PATTERN`（15 bytes，`80 f9 ff 0f b6 c9 b8 02 00 00 00 0f 45 c1 c3`） |
| Gate mapper 修補 | `RETURN_NO_GATE = [0xB8, 0x02, 0x00, 0x00, 0x00, 0xC3]`（`mov eax, 2; ret`） |
| 找 mapper | `locate_gate_mapper(image) -> Result<u32, String>`：`.text` 全段 signature 掃描（首 byte 跳躍），0 或多於 1 個命中皆回傳錯誤 |
| 寫 mapper patch | `apply_gate_mapper_bypass(image) -> Result<u32, String>`：先檢查目標可讀、15 bytes 與簽章完全一致，再寫入 6-byte patch；不覆寫 leaf 尾端剩餘 9 bytes |
| 整合入口 | `lib.rs::install_gate_bypass(image, mode)`：先試 legacy `locate_access_gate`；成功即修補 legacy reader 並返回。失敗才走 experiment + mapper 路徑 |
| 新版成功條件 | evaluator patch 與 mapper patch 都會嘗試；mapper 成功即整體視為成功（evaluator 失敗只記錄警告）；mapper 失敗時回傳錯誤（fail-closed）。`probe` 只記錄 evaluator 與 mapper 候選位址，不寫 patch |
| `net-active` 行為 | 先安裝 gate bypass，失敗寫 `access-gate bypass failed (fail-closed)`，不 panic；再安裝網路 observers 與嵌入 UI |
| 安全性（experiment） | 最少需 1 個 experiment 與 1 個 evaluator，否則回傳錯誤；拒絕 `0x00`／`0xCC` 入口；patch 前檢查可讀取；已等於 `B0 01 C3` 時跳過 |
| 安全性（mapper） | 簽章必須唯一存在於 `.text`；位址不可讀或 bytes 與簽章不符即拒絕；已修補後再次載入（若 bytes 已改變）不再符合簽章，會 fail-closed 而不重複覆寫 |
| 額外改進 | `.rdata` 字串搜尋改為首 byte 跳躍式比對（`find_all_offsets`），避免 205 MB `.rdata` 逐 byte 比較 |

**Launcher 重啟路徑（2026-12-19 更新）**：

- `Launch-PhoenixVencord.cmd` 不再把安裝當下的 Phoenix 絕對路徑寫死給 `pv-inject.exe`；改為設定 `PV_MODE=net-active`、`PV_CONFIG`、`PV_LOG`、`PV_PHOENIX`（安裝時路徑作後備提示）後執行 `"%~dp0pv-launcher.exe" launch %*`。
- `pv-launcher launch` 每次啟動都重新探索 `%LOCALAPPDATA%\Discord\phoenix-*` 並選擇最新版本（`discover_phoenix_under` 排序後取最後一個），找不到才用 `PV_PHOENIX`；隨後以 `pv-inject.exe <Discord.exe> <pv_loader.dll> -- --multi-instance --no-store --secrets file ...` 注入，並設定 `PV_MODE=net-active`、`PV_CONFIG`、`PV_LOG`。因此 Phoenix 更新到新 `phoenix-<version>` 後，舊捷徑仍會啟動最新版並載入最新 `pv_loader.dll`。
- `shortcut_paths()` 改用 `SHGetKnownFolderPath` 取得 `FOLDERID_Desktop` 與 `FOLDERID_Programs`（`shell32`／`ole32` FFI），失敗才退回 `%USERPROFILE%\Desktop`、`%APPDATA%\Microsoft\Windows\Start Menu\Programs`；桌面被 OneDrive 重導向時仍可建立捷徑。
- 注意（推論／限制）：直接執行官方 `%LOCALAPPDATA%\Discord\phoenix-*\Discord.exe` 或官方啟動器不會經過 `pv-inject.exe`，因此不會載入 `pv_loader.dll` 與 gate patch；重啟 Phoenix 必須使用 PhoenixVencord 捷徑／`Launch-PhoenixVencord.cmd`／Launcher 的 Launch 按鈕。代理不修改官方 Phoenix 檔案或系統啟動項目。
- 既有 Installed 版需以新封裝重新執行 `pv-launcher.exe install`（或 `setup`／GUI `Install`）（會覆寫 `%LOCALAPPDATA%\PhoenixVencord` 內二進位與重新產生 `.cmd`）；代理依安全規則不直接更新正式安裝。

`Image`（`lib.rs`）在 PE parse 時擴充記錄：所有 section 的 `executable` 旗標、`.pdata` function table（`pdata_functions: Vec<(begin,end,unwind)>`）、`read_rva()` 與 raw bytes 存取；`log_sections()` 將 `.text/.rdata/.pdata` RVA/大小寫入 `PV_LOG`。

---

## 5. 驗證證據

### 5.1 實際跑過的測試（Observed）

- `cargo test --workspace --offline`：**127 passed, 0 failed, 1 ignored**（2026-12-19，加入 mapper patch 與 launch 測試後；9 pv-core + 2 pv-inject + 20 pv-launcher + 32 pv-loader + 60 pv-plugins + 4 pv-proxy；1 ignored 為 live manifest 測試）。
  - `pv-loader`：32 passed，其中 `access_gate.rs` 6 個單元測試：
    1. `locates_experiment_evaluator_and_follows_pointer_table`：合成 mapped PE 中定位 experiment slot、指標表間接層與 `.text` evaluator `0x1100`。
    2. `follows_x64_chained_unwind_to_primary_function`：`.pdata` `UNW_FLAG_CHAININFO` 追蹤到 primary `0x1080`。
    3. `fails_closed_when_no_experiment_is_present`：無 experiment 時回傳錯誤。
    4. `patches_evaluator_to_return_true`：驗證入口寫入 `B0 01 C3`。
    5. `patches_unique_gate_mapper_to_return_no_gate`：合成 PE 放入唯一 15-byte mapper 簽章，驗證定位到 `0x1180`、寫入 `B8 02 00 00 00 C3`，且 leaf 尾端 9 bytes 不被改動。
    6. `fails_closed_on_missing_or_ambiguous_gate_mapper`：簽章不存在或重複出現時回傳錯誤，拒絕修補。
  - `pv-launcher`：20 passed, 1 ignored；新增 `launch_prefers_newest_official_and_falls_back_to_env_hint`（驗證 `pv-launcher launch` 優先選最新官方 `phoenix-*`、找不到時使用 `PV_PHOENIX` 後備、拒絕非 Phoenix 路徑），並更新 `Launch-PhoenixVencord.cmd` 產生內容測試（呼叫 `pv-launcher.exe launch`、仍帶 `PV_MODE=net-active`、無 `--start-minimized`）。
  - 其他單元測試覆蓋 detour patch、absolute jump stub、near allocator、legacy access gate、下載器 fixtures 與 HTTP Range 續傳等。
- `cargo build --workspace --release --offline`：成功（exit 0）。
- 2.0.101989 靜態掃描（唯讀、有界）：
  - 15-byte mapper 簽章全 `.text` 唯一命中 `0x1508c419d`；唯一 `E8 rel32` caller `0x146752658`（`local/notes/gate_mapper_patch_static_check.txt`）。
  - `0x146752590` 的 7 個 callers 與回傳 `al==2` 分支（`local/notes/gate_state_returns_callers.txt`）。
  - 2.0.101652 同簽章唯一命中 `0x14eefa091`（但該版本走 legacy reader patch 後提前返回）。
  - 以 `local/tools/scan_refs.py` 與 `local/tools/exp_slots_debug.py`、`local/tools/dis_gate.py` 交叉檢查。
- 2.0.101652 legacy reader patch 曾在 `local/phoenix-2.0.101652/` 隔離複本 smoke test；但本機帳號當時已有存取權，`hook hits = 0`，因此沒有觸發 gate 路徑的實證。
- **尚未重新啟動正式安裝驗證**：代理只唯讀檢查正式安裝與 log，沒有注入、啟動或修改正式 Phoenix；新版 mapper patch 的實際阻擋帳號效果仍需使用者以新封裝更新 Installed 版後重啟驗證（或隔離 blocked 帳號／VM）。

### 5.2 尚未驗證（Unknown / 待辦）

- **blocked／非 Nitro 帳號的動態效果尚未由代理驗證**：使用者回報的「patcher 已載入但重啟仍 No Access」已由 mapper 靜態分析定位並加入修補；但更新後是否在真實 blocked 帳號正常進入 Phoenix 仍待使用者重啟測試或隔離 Windows 帳戶／VM 驗證。目前不能宣稱「已動態繞過」。
- 元件位元組 producer（`0x146899668`、G1/G2、`PhoenixSetting`、rollout 資料區）與帳號 auth/網路回應之間的完整關係未知；mapper patch 只確保所有消費者看到「無閘門」。
- 2.0.101989 直接引用 experiment 字串的函式（`0x1508a2391`、`0x1508c4162`、`0x1508c46a1`）是否仍需額外 patch：未知；mapper patch 後進入 gate 的決策已被繞過，但其他功能是否受影響未驗證。
- 被 mapper 回傳 2 跳過的 `0x14b70cb60`、`0x14b929330` 的完整語意未知（推論為 gate 相關處置／telemetry）。
- patch 後的長期穩定性（UI 進入後其他路徑是否再檢查狀態）未知。
- 新版原生 GPUI 設定、右鍵選單與網路 hook RVA 尚未移植到 2.0.101989（目前這些 hook 在 2.0.101989 因 prologue 不符而 fail-closed 跳過）。

---

## 6. 唯讀分析工具與資源（local，不進 repo）

- `local/tools/exp_slots_debug.py`：掃描 experiment 名稱、slice slot、前置候選、指標表與 RIP-relative reference。
- `local/tools/dis_gate.py`：對 2.0.101989 唯讀 PE 做 Capstone 反組譯／函式範圍查詢。
- `local/tools/scan_refs.py`、`local/tools/scan_refs*.py`：PE/RVA 掃描工具（`PEImage`：mapped PE、`bytes.find`、`func_bounds`、有界 `func_disasm`）。
- `local/notes/exp_evals_2.0.101989.txt`、`exp_ptr_refs_2.0.101989.txt`、`exp_refscan_2.0.101989.txt`：experiment／slot／reference 原始輸出。
- `local/notes/gate_funcs_2.0.101989.txt`、`gate_2.0.101989_page.txt`、`gate_page_2.0.101989.txt`、`dis_gate_callers.txt`、`fn_1508a2391.txt`、`fn_1508c3e40.txt`、`fn_1508c426c.txt`：Capstone 反組譯片段。
- `local/notes/gate_route_branch_2.0.101989.txt`、`gate_dispatch_2.0.101989.txt`、`gate_fn_146752590_146754e5c.txt`、`route_gate_decision_and_typename_users.txt`：route handler、`0x146752590`、observer 與 gate builder 片段（部分為早期 UTF-16LE dump）。
- `local/notes/gate_mapper_patch_static_check.txt`、`gate_state_returns_callers.txt`、`gate_page_entry_xrefs.txt`、`gate_router_146784860.txt`、`gate_mapper_side_effects.txt`、`client_access_*.txt`、`ca_experiment_checks.txt`、`phoenix_setting_data_and_fb.txt`：2026-12-19 mapper 與 producer 靜態分析輸出（UTF-8）。
- 參考專案授權與來源：`licenses/README.md`（Vendicated/DiscordPhoenixPatcher 查無 LICENSE，僅行為參考；PhoeCord/Sunbird 等見該檔）。

重現（唯讀，需先自備合法取得的隔離二元檔；只做有界掃描，勿對整個 `.text` 線性反組譯）：

```powershell
python local\tools\exp_slots_debug.py <path-to-Discord.exe>
python local\tools\dis_gate.py <path-to-Discord.exe>
cargo test -p pv-loader access_gate --offline
cargo test -p pv-launcher launch_prefers_newest_official --offline
```

快速重現 mapper 簽章掃描（取代整段反組譯；輸出唯一命中）：

```python
import sys
sys.path.insert(0, 'local/tools')
from scan_refs import PEImage
img = PEImage(r'<path-to-Discord.exe>')
ts = img.sec('.text'); traw, trsz = ts[3], ts[4]; base = img.base + ts[1]
pat = bytes.fromhex('80 f9 ff 0f b6 c9 b8 02 00 00 00 0f 45 c1 c3')
pos, hits = traw, []
while True:
    i = img.m.find(pat, pos, traw + trsz)
    if i < 0: break
    hits.append(hex(base + i - traw)); pos = i + 1
print(hits)
```

---

## 7. 結論

- 2.0.101652 的 legacy `ClientAccessGate` reader patch（RVA `0x757ce62` → `B0 02 C3`）已保留並整合。
- 2.0.101989 的跨版本 experiment-slot／RIP-reference／`.pdata` evaluator patch（`B0 01 C3`）已以 Rust 獨立實作，對 2.0.101989 靜態定位到 `0x15085bd71` 與 `0x1508c426c`；但實際 blocked 帳號重啟仍會因 `ClientAccessGate` 元件位元組（0/1）進入 gate 頁。
- 新增 mapper patch：以唯一 15-byte 簽章定位 `0x1508c419d`，改寫為 `B8 02 00 00 00 C3`（`mov eax, 2; ret`），使 `0x146752590` 的所有 7 個 caller（route handler、observer 等）都看到「無閘門」；route handler 因此走 `0x1467dc266` normal page。mapper patch 為新版成功必要條件，失敗時 fail-closed 回報錯誤。
- Launcher 重啟路徑改為每次透過 `pv-launcher launch` 重新探索最新官方 Phoenix 後注入；捷徑改用 Windows Known Folder API。既有 Installed 版需以新封裝重新 `install`／`setup`／GUI `Install` 更新，重啟時使用 PhoenixVencord 捷徑（直接開官方 Phoenix 不經注入）。
- 真正「無 Nitro 進入 Phoenix」的動態驗證仍需在隔離 blocked 帳號／VM 或由使用者更新後重啟驗證；在那之前只能標示為「靜態分析、單元測試與 release build 通過，更新後動態效果待驗證」。
