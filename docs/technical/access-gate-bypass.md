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

### 3.5 Gate 顯示頁（觀察）

- 新版 gate page function：`0x1467e76f0..0x1467e78292`（0xba2 bytes；完整 disassembly 見 `local/notes/gate_2.0.101989_page.txt`）。
- 函式開頭保存 `dl`（頁面狀態）與 32 bytes 參數；後續依狀態建構文字與 UI。另有 `0x146784860` 檢查 `[rcx+0x4c8]` 後跳到 `0x1467e76f0` 的頁面 routing。
- 顯示字串包含 "This account does not have access to Phoenix..." 等（不在此重貼完整 UI 文案）。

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
| 整合入口 | `lib.rs::install_gate_bypass(image, mode)`：先試 legacy `locate_access_gate`；失敗才走 experiment 路徑 |
| `probe` 行為 | 只定位 evaluator 並寫 log，不寫 patch |
| `net-active` 行為 | 先安裝 gate bypass，失敗只記錄 `access-gate bypass failed (fail-closed)`，不 panic；再安裝網路 observers 與嵌入 UI |
| 安全性 | 最少需 1 個 experiment 與 1 個 evaluator，否則回傳錯誤；拒絕 `0x00`／`0xCC` 入口；patch 前檢查可讀取；已等於 `B0 01 C3` 時跳過 |
| 額外改進 | `.rdata` 字串搜尋改為首 byte 跳躍式比對（`find_all_offsets`），避免 205 MB `.rdata` 逐 byte 比較 |

`Image`（`lib.rs`）在 PE parse 時擴充記錄：所有 section 的 `executable` 旗標、`.pdata` function table（`pdata_functions: Vec<(begin,end,unwind)>`）、`read_rva()` 與 raw bytes 存取；`log_sections()` 將 `.text/.rdata/.pdata` RVA/大小寫入 `PV_LOG`。

---

## 5. 驗證證據

### 5.1 實際跑過的測試（Observed）

- `cargo test --workspace --offline`：**110 passed, 0 failed**（2026-12-19，本報告當時；後來加入官方下載器測試後為 **124 passed, 0 failed, 1 ignored**，見 `official-phoenix-downloader.md`）。
  - `pv-loader`：30 passed，其中 `access_gate.rs` 4 個單元測試：
    1. `locates_experiment_evaluator_and_follows_pointer_table`：合成 mapped PE 中定位 experiment slot、指標表間接層與 `.text` evaluator `0x1100`。
    2. `follows_x64_chained_unwind_to_primary_function`：`.pdata` `UNW_FLAG_CHAININFO` 追蹤到 primary `0x1080`。
    3. `fails_closed_when_no_experiment_is_present`：無 experiment 時回傳錯誤。
    4. `patches_evaluator_to_return_true`：驗證入口寫入 `B0 01 C3`。
  - 其他單元測試覆蓋 detour patch、absolute jump stub、near allocator、access gate 相關 legacy 函式等。
- `cargo build --workspace --release --offline`：成功。
- 2.0.101989 靜態掃描（唯讀）得到上述 slot／evaluator 結果，並以 `local/tools/exp_slots_debug.py`、`local/tools/dis_gate.py` 交叉檢查。
- 2.0.101652 legacy reader patch 曾在 `local/phoenix-2.0.101652/` 隔離複本 smoke test；但本機帳號當時已有存取權，`hook hits = 0`，因此沒有觸發 gate 路徑的實證。

### 5.2 尚未驗證（Unknown / 待辦）

- **blocked／非 Nitro 帳號的動態效果尚未驗證**：需要隔離 Windows 帳戶或 VM，且不得動用正式帳號／憑證。目前不能宣稱「已繞過」。
- 2.0.101989 直接引用 experiment 字串的函式（`0x1508a2391`、`0x1508c4162`、`0x1508c46a1`）是否仍需額外 patch：未知。
- 2.0.101989 的 `ClientAccessGate` 對等狀態 producer／reader 尚未完整隔離；目前只依官方 experiment-evaluator 規則。
- patch 後的長期穩定性（UI 進入後其他路徑是否再檢查狀態）未知。
- 新版原生 GPUI 設定、右鍵選單與網路 hook RVA 尚未移植到 2.0.101989。

---

## 6. 唯讀分析工具與資源（local，不進 repo）

- `local/tools/exp_slots_debug.py`：掃描 experiment 名稱、slice slot、前置候選、指標表與 RIP-relative reference。
- `local/tools/dis_gate.py`：對 2.0.101989 唯讀 PE 做 Capstone 反組譯／函式範圍查詢。
- `local/tools/scan_refs.py`、`local/tools/scan_refs*.py`：PE/RVA 掃描工具。
- `local/notes/exp_evals_2.0.101989.txt`、`exp_ptr_refs_2.0.101989.txt`、`exp_refscan_2.0.101989.txt`：experiment／slot／reference 原始輸出。
- `local/notes/gate_funcs_2.0.101989.txt`、`gate_2.0.101989_page.txt`、`gate_page_2.0.101989.txt`、`dis_gate_callers.txt`、`fn_1508a2391.txt`、`fn_1508c3e40.txt`、`fn_1508c426c.txt`：Capstone 反組譯片段。
- 參考專案授權與來源：`licenses/README.md`（Vendicated/DiscordPhoenixPatcher 查無 LICENSE，僅行為參考；PhoeCord/Sunbird 等見該檔）。

重現（唯讀，需先自備合法取得的隔離二元檔）：

```powershell
python local\tools\exp_slots_debug.py <path-to-Discord.exe>
python local\tools\dis_gate.py <path-to-Discord.exe>
cargo test -p pv-loader access_gate --offline
```

---

## 7. 結論

- 2.0.101652 的 legacy `ClientAccessGate` reader patch（RVA `0x757ce62` → `B0 02 C3`）已保留並整合。
- 2.0.101989 的跨版本 experiment-slot／RIP-reference／`.pdata` evaluator patch（`B0 01 C3`）已以 Rust 獨立實作，對 2.0.101989 靜態定位到 `0x15085bd71` 與 `0x1508c426c`，並通過合成 PE 單元測試。
- 真正「無 Nitro 進入 Phoenix」仍需在隔離 blocked 帳號／VM 做動態驗證；在那之前只能標示為「靜態與單元測試通過，動態效果未驗證」。
