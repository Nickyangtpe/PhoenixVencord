# Discord Phoenix `2.0.101989` Embedded GPUI Settings & Observer Hooks — 技術研究報告

> **狀態**：靜態逆向與位元組／結構驗證完成，版本分派 (`crates/pv-loader/src/build.rs`) 已實作並通過 `cargo test --workspace --offline`（148 passed, 0 failed, 1 ignored）與 `cargo build --workspace --release --offline`。`2.0.101989` 實機動態注入（未觸碰正式安裝）待使用者重裝 Beta 後實測驗證。
>
> **參考基線**：[`docs/technical/embedded-gpui-settings-2.0.101652.md`](embedded-gpui-settings-2.0.101652.md)

---

## 1. 目標二進位身分（觀察）

| 欄位 | `2.0.101652`（既有基線） | `2.0.101989`（本次移植目標） |
|---|---|---|
| 分析路徑 | `local/e2e-official-download/AppData/Local/Discord/phoenix-2.0.101652/Discord.exe` | `local/e2e-official-download/AppData/Local/Discord/phoenix-2.0.101989/Discord.exe` |
| 檔案大小 | `534,979,000` bytes | `569,340,856` bytes |
| PE `TimeDateStamp` | `0x72ee2e38` | `0x061fbae0` |
| PE `SizeOfImage` | `0x1fe42000` | `0x21f07000` |
| PE `CheckSum` | `0x1fe3e97c` | `0x21f03a89` |
| `.text` VA + VirtualSize | `0x1000 + 0x13080176` | `0x1000 + 0x1410b6f6` |
| `.text` SHA-256 | `eb5f861969574f68ba4ddb841acca795f4bd1c50275992423df14d37b1ccef67` | `8e0570f727eabd26f42583ad9d4b5808d6d171ea5ecc0907ebd4d20c55b8908b` |

- `crates/pv-loader/src/build.rs` 透過 `detect_and_latch(base)` 讀取記憶體中 PE header 的 `TimeDateStamp` 與 `SizeOfImage` 選擇 `BuildProfile`，不符即 fail-closed 拒絕套用任何 RVA/layout。

---

## 2. 靜態逆向發現與 ABI 差異（觀察）

使用工具：`local/tools/peek.py`（bounded `capstone` 反組譯）、`local/tools/scan_refs.py`（`PEImage` + chunked NumPy / `bytes.find` 掃描），以及 `local/notes/flat989_compact.txt`。

### 2.1 Observer / 網路 / 主題 Hooks（`crates/pv-loader/src/lib.rs`）

| 項目 | `2.0.101652` RVA | `2.0.101989` RVA | 差異說明 |
|---|---|---|---|
| `http_send` | `0x0e982640` | `0x102ff1e0` | 12B prologue 相同（`PROLOGUE_PUSH_ALL`） |
| `http_poll` | `0x0e9a1940` | `0x102ea720` | 12B prologue 相同（`PROLOGUE_PUSH_ALL`） |
| `gateway_send_text` | `0x0e8bbb20` | `0x0f1cbf70` | `2.0.101989` prologue 為 `sub rsp, 0x60; lea rbp, [rsp+0x60]`（`101652` 為 `0x70`） |
| `gateway_inflate` | `0x0e8881c0` | `0x0f199d50` | 19B prologue 相同 |
| `gateway_frame` | `0x0e8b2020` | `0x0f1c2e40` | 12B prologue 相同 |
| `mana_set_global` | `0x0a1e9c90` | `0x0b116fd0` | 18B prologue 相同 |
| `mana_theme_sync` | `0x0a12f600` | `0x0b72d7c0` | 12B prologue 相同 |
| `overlay_render` | `0x079ae4c1` | `0x089e7b76` | 13B prologue 相同 |
| `rust_alloc` | `0x075653b0` | `0x069901c0` | 12B prologue 相同 |
| `RVA_BYTES_STATIC_VTABLE` | `0x181fb770` | `0x19a68878` | Static `Bytes` vtable |
| `RVA_MANA_THEME_GET_MUT` | `0x0d5ce177` | `0x0d3bdeff` | `ManaThemeColors` slot lookup |
| `RVA_MANA_GET_GLOBAL` | `0x0a0e75a0` | `0x0b129680` | `ManaTheme::global(cx)` |

- **HTTP Request 結構偏移（觀察，反組譯 `0x1502ff1e0` 與 `0x1502ffc35`）**：
  - `body_disc` 位於 `[req + 0x78]`（`0x1502ff2a3`：`mov rax, qword ptr [rdx + 0x78]`）
  - `body_bytes` 位於 `req + 0x80`（`0x1502ffe16`：`movups xmm0, xmmword ptr [r9 + 0x80]`）
  - `url` (`String`) 位於 `req + 0xb0`（`0x1502ffc4a`：`lea r9, [rsi + 0xb0]`）
  - `method` 位於 `req + 0xf8`（`0x1502ffc3f`：`movups xmm0, xmmword ptr [rsi + 0xf8]`）
  - 結論：與 `2.0.101652` 完全相同。
- **`ManaTheme` / `ManaThemeColors` 結構偏移**：`0xc0` / `0xbc0` / `0x10` / `0xb8` / `0x70` / `0x10` 與 `2.0.101652` 相同。

### 2.2 Embedded Sidebar / Section / Title（`embedded/sidebar.rs`, `embedded/section.rs`, `embedded/stub.rs`）

- **Sidebar (`embedded/sidebar.rs`)**：
  - `RVA_LIST_CALL`: `0x00176225`，原始位元組 `E8 3E 01 0E 00 90`（`call 0x140256368; nop`）。
  - 關鍵 ABI 差異：`2.0.101652` 透過 CFG slot 間接呼叫，`list_ptr` 為 arg5（`[rsp+0x70]`）；`2.0.101989` 直接呼叫 wrapper `0x140256368`，`list_ptr` 為 **arg4 (`r9`)**。`stub.rs` 新增 `encode_list_call_entry_direct`（從 `[rsp+0x20]` 讀取儲存的 `r9` 傳入 `on_list_call` 並直接跳轉 `target_rva`）。
  - `RVA_GROW_LIST`: `0x0025f600`；`RVA_ROW_BUILDER`: `0x00209331`；`RVA_ROW_VTABLE`: `0x14133d68`；`RVA_CLONE_WEAK`: `0x0b8f97a0`。Row stride (`0xa8`) 與 captures (`0x60`) 不變。
- **Settings Section & Title (`embedded/section.rs`)**：
  - `RVA_SETTINGS_SECTION`: `0x00140dcd`（12B prologue 相同），`PAGE_BYTE_OFFSET = 0x3e8`（`101652` 為 `0x614`）。
  - `RVA_DEVELOPER_RENDER`: **`Some(0x077c_5729)`**（**2026-12-20 修正**：`2.0.101989` 的 `settings_section` `case 17` 仍走獨立 empty/view 路徑 `0x140141259`，真正的開發者頁面由獨立函式 `0x1477c5729`（len `0x7f9`，prologue `55 41 57 41 56 41 55 41 54 56 57 53`）渲染。定位鏈：`developer-page` / `Developer Mode exposes context menu` → `0x147944d0f` → `0x1477b041b` → `0x1477b0e84` → `0x1477ac808` → `0x1477c59bf` → `0x1477c5729`，由 wrapper `0x1477abcc5` 轉呼叫，再由 GPUI view vtable `0x1400f8050`（`.rdata` `0x15411b500` / `0x15411b528`）呼叫；回傳 32-byte `AnyElement`）。
  - `RVA_SETTINGS_TITLE`: `0x0a0a0d46`（14B prologue 相同），`RVA_SETTINGS_TITLE_JT = 0x174de79c`；sidebar 標題呼叫點返回位址為 `[0x00174757, 0x001747ee]`。

### 2.3 GPUI Builders / Switch / Style（`embedded/gpui.rs`, `embedded/style.rs`）

- `style.rs`：`StyleRefinement` 大小 `0x280` 與所有欄位偏移於 `2.0.101989` 維持不變。
- `gpui.rs`：
  - Builders RVAs：`rust_alloc = 0x069901c0`, `div = 0x0cfd50a0`, `div_flex = 0x0cffd720`, `div_flex_col = 0x0cffdac0`, `into_any = 0x0cffdc80`, `push_child = 0x0cf394b0`, `element_style = 0x0cfe9580`, `element_group = 0x0cfea780`, `element_text = 0x0ce9dfe0`, `app_notify = 0x0b929330`。
  - Switch RVAs 與大小：`switch_new = 0x0f52a588`, `switch_label = 0x0ab42510`, `switch_desc = 0x0f5083ea`, `switch_into_div = 0x00213daa`；`SWITCH_ROW_LEN = 0x260`（`+8`）、`SWITCH_LABELLED_LEN = 0x1f0`（`+8`）、`SWITCH_ON_CHANGE_OFFSET = 0x248`（`+8`）。
  - `Interactivity`：`INTERACTIVITY_CLICK_LISTENERS = 0x2e8`（相同）、`INTERACTIVITY_ELEMENT_ID = 0x3c8`（`101652` 為 `0x390`）。

### 2.4 Context Menu（`embedded/context_menu.rs`）

- 反組譯 `0x14633bf23`（`open_context_menu`）、`0x140a22f50`、`0x140a02bb5`、`0x14a0c6b23` 觀察結果：
  - `RVA_OPEN_CONTEXT_MENU = 0x0633bf23`，19B prologue：`55 56 48 83 ec 68 48 8d 6c 24 60 48 c7 45 00 fe ff ff ff`。
  - `*mut MenuVec` 參數位置：`MenuVecArg::Arg2Rdx`（`0x14633bf44: mov rcx, qword ptr [rdx]; imul r8, qword ptr [rdx+0x10], 0x220; mov r9, qword ptr [rdx+8]`），與 `2.0.101652` 的 arg5 stack（`[rsp+0x28]`）不同。
  - `RVA_VEC_MENU_GROW_ONE = 0x08a33990`。
  - `MENU_ITEM_SIZE = 0x220`（`544` bytes，比 `101652` 的 `0x218` 多 8 bytes）。
  - `MenuItem` 欄位偏移：`OFFSET_TAG = 0x00`、`OFFSET_CLOSURE_DATA = 0x10`、`OFFSET_VTABLE = 0x18`、`OFFSET_LABEL = 0xb0`（皆與 `101652` 相同）；`OFFSET_VARIANT = 0x20e`（`0x1e` + `0x1f0`，比 `101652` 的 `0x206` 多 8 bytes，與 `MENU_ITEM_SIZE` +8 相符）。

---

## 3. 推論與未知／待驗證項目

- **推論**：所有 hook 皆通過 `2.0.101989` 靜態位元組與反組譯檢查，且 `cargo test` 與 `cargo build --release` 均已編譯通過，預期注入 `2.0.101989` 後可正常掛載 sidebar、Vencord 設定頁、右鍵選單與主題/網路 hooks。
- **未知／待驗證**：尚未在活體 `2.0.101989` 程序中實測點擊各個 Vencord 設定頁、右鍵選單項目與主題熱切換，需待使用者重裝刷新後的 `local/PhoenixVencord-Beta/` 並開啟 Discord Phoenix `2.0.101989` 後回報實測結果。

---

## 4. 驗證紀錄與可重現指令

1. 靜態 prologue 位元組驗證（13/13 `ok=True`）：
   - `python local\tools\peek.py local\e2e-official-download\AppData\Local\Discord\phoenix-2.0.101989\Discord.exe dis ...`
   - Inline Python 讀取 `PEImage` 比對 `build.rs` 中 `PROFILE_101989` 全數 13 個 RVA 的機器碼。
2. 建置與單元測試：
   - `cargo test --workspace --offline` → **148 passed, 0 failed, 1 ignored**（新增 `build::tests::profiles_have_distinct_identities_and_valid_layouts`）。
   - `cargo build --workspace --release --offline` → `EXIT=0`。
3. Auto-inject E2E：
   - `powershell -ExecutionPolicy Bypass -File local\e2e-auto-inject\run-auto-inject-e2e.ps1` → `ALL AUTO-INJECT E2E CHECKS PASSED`。
