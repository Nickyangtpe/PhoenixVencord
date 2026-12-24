# Deferred Wrapper、Settings 遮擋與 Sidebar 折疊群組研究（Phoenix 2.0.102170）

> 目標版本：Discord Phoenix `2.0.102170`（stable/win x64），主程式 `%LOCALAPPDATA%\Discord\phoenix-2.0.102170\Discord-original.exe`
> SHA-256：`603a3b6a4b431b7249705f63b1ecaad4e4c4655caa3a886cdf420afd86270a10`
> 證據等級：以 `觀察`（靜態反組譯 / live `pv-loader.log` / 使用者截圖）、`推論`、`未知/待驗證` 區分。

## 1. 使用者回報症狀（觀察）

1. 在 `2.0.102170` 開啟 `Settings -> Vencord -> View Notification Log`（`alert_1` / `alert_2`）：
   - **開啟 Settings 時（截圖 1）**：彈窗完全被 Settings 頁面遮住。
   - **關閉 Settings 後（截圖 2）**：`Notification Log` 彈窗正常顯示於主聊天視窗中央，且可點擊 `OK` 關閉。
2. Live log（`%LOCALAPPDATA%\PhoenixVencord\pv-loader.log`，`pid=4816`）顯示：
   - 啟動前 3 幀即捕獲 `Root` redraw context：
     `[overlay] root_render #1 app=0x1f6b4abb790 ... entity_id=0x1800000001 (idx=1 ver=24)`
   - 開啟彈窗時：`has_redraw_ctx=true overlay_installed=true root_hits=1490`
   - `mounted global modal layer (#2..#10)` 仍使用 sibling `div_box` 掛載（舊版 `pv_loader.dll` `4,520,448` bytes，尚未套用 `wrap_deferred_priority`）。

## 2. 為何 Settings 遮擋了 Modal（觀察 + 推論）

- **觀察**：`overlay_host.rs` hook 了 `layer_host_render`（`Root` render closure），將原本的 `orig_elem` 與 `modal_overlay` 作為同層 sibling 放進一個全螢幕 `div_box` flex column。
- **推論**：Settings 頁面（或 Discord 內建的 overlay / dialog 層）在 `prepaint` 階段呼叫 GPUI 的 `Deferred::prepaint` → `defer_draw`（`0x0b94_1280`），因此它的實際繪製（paint）被延後到整個普通 element tree（包含我們的 `modal_overlay`）**之後**才執行，導致即使 `modal_overlay` 是 `orig_elem` 的後面 sibling 且使用 `position: absolute; inset: 0`，依然會被 Settings 蓋住。

## 3. `gpui::elements::deferred::Deferred` 逆向分析（`2.0.102170`，觀察）

使用 Capstone 對 `Discord-original.exe` 已知函式邊界做有界反組譯（未做全區段線性掃描）：

### 3.1 Vtable 家族（`0x1759_cc00..0x1759_ccc0`）

| Vtable RVA | `fn0` (`into_any`) | `drop` | `size` | `align` |
|---|---|---|---|---|
| `0x1759_cc00` | `0x0b4f_fd00` | `0x0b14_7af0` | `0xe0` | `0x8` |
| `0x1759_cc40` | `0x0b4f_fd50` | `0x0b14_7b40` | `0x60` | `0x8` |
| **`0x1759_cc80`** | **`0x0b4f_fdc0`** | **`0x0b14_7c10`** | **`0xc0`** | **`0x8`** |
| `0x1759_ccc0` | `0x0b4f_fe10` | `0x0b14_7ca0` | `0xa8` | `0x8` |

`0x1759_cc80` 的完整槽位：
- `+0x00`: `0x0b4f_fdc0` → `lea rax, [rcx + 0x38]; lea rdx, [rip + 0xc962b95]; ret`（回傳內部 `Deferred` 指標）
- `+0x08`: `0x0b4f_fde0` → `jmp 0x0b33_6d90`（`request_layout`）
- `+0x10`: `0x0b4f_fe00` → `jmp 0x0b33_7160`（`prepaint`）
- `+0x18`: `0x0b4f_fdf0` → `jmp 0x0b33_6fc0`（`paint`）
- `+0x20`: `0x0b4f_fdd0` → `jmp 0x0b33_6890`（`layout_as_root`）
- `+0x28`: `0x0b14_7c10`（`drop`）
- `+0x30`: `0xc0`（size）
- `+0x38`: `0x8`（align）

### 3.2 `Deferred` 物件與 `AnySlot` 契約（觀察）

- **Panic 字串**（`0x175a_6b80`，由 `0x0b33_7351` 引用，長度 `0x22`）：
  `b"gpui::elements::deferred::Deferred"`
- **`AnyElement::request_layout`（`0x0cff_98a0`）**：
  - 檢查 `[rcx]`（`arena_ref`）不可為 `0`。
  - 檢查 `*(u8*)([rcx] + 0x10)`（`active` flag）不可為 `0`。
  - 讀取 `data = [rcx + 0x08]`、`vtable = [rcx + 0x10]`，呼叫 `[vtable + 0x20]`。
- **`Deferred::request_layout`（`0x0b33_6d90`）**：
  - 複製 `[self + 0x00..0x38]`（`DrawableState` enum，初始 tag `[self] == 0`）。
  - `add rcx, 0x38; call 0x0cff_98a0`（對 child `AnyElement` 執行 `request_layout`）。
  - 若成功，將 state tag 設為 `1`。
- **`Deferred::prepaint`（`0x0b33_7160`）**：
  - 檢查 `byte [self]`：若為 `0`，跳到 `0x0b33_7351` 觸發 panic（`"gpui::elements::deferred::Deferred"`）。
  - 否則 `lea rcx, [r14 + 0x38]; call 0x0cff_9900`。
- **`0x0cff_9900` → `defer_draw`（`0x0b94_1280`）**：
  - 從 `[rcx + 0x00]` 取 child `arena_ref`（並清零）。
  - 從 `[rcx + 0x08..0x20]` 取 `data_ptr` / `vtable_ptr` / `meta`。
  - 從 `[rcx + 0x20]`（即 `self + 0x58`）讀取 `priority: u64`，作為第 5 參數傳給 `defer_draw`（`0x0b94_1280`）。
- **`Deferred::drop`（`0x0b14_7c10` → `0x0b16_8b20`）**：
  - `0x0b16_8b20` 在 state `0` 時會讀 `[rcx + 0x08]` 並寫 `byte [rax + 0x38] = 0`，接著對 `[rcx + 0x68]` 做 refcount `dec`。
  - `0x0b14_7c10` 在 tag `1/2/3` 時會對 `[rcx + 0x98]` 做 `lock dec`。

### 3.3 實作方案（`crates/pv-loader/src/embedded/overlay_host.rs`）

- 已新增 `FAKE_DEFERRED_ARENA`（`strong = 1 << 60`, `weak = 1`, `active = 1`）與 `DEFERRED_DROP_SCRATCH`（`[u8; 0x80]`）。
- `wrap_deferred_priority(base, child, 1_000_000)` 配置 `0xc0` bytes（`alloc_zeroed`，確保初始 state tag `[ptr] == 0`），填入：
  - `+0x08`: `DEFERRED_DROP_SCRATCH` 指標（避免 state `0` drop null-deref）。
  - `+0x38`: child `AnySlot`。
  - `+0x58`: `priority = 1_000_000`。
  - `+0x68`、`+0x98`: `FAKE_DEFERRED_ARENA` 指標（避免對 Discord arena 做無效 `dec`）。
  - 回傳 `AnySlot([FAKE_DEFERRED_ARENA, ptr, base + rva_deferred_vt, 0])`。
- 產物已建置並同步到 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`：
  - `pv_loader.dll`: `4,529,152` bytes
  - `pv-inject.exe`: `723,968` bytes

## 4. `wrap_deferred_priority` 實機崩潰根因確認與修正（觀察）

### 4.1 崩潰紀錄（`pv_loader.dll` `4,529,152` bytes，`pid=34788`, `tid=34948`）
- 例外：`first-chance 0xC0000005`（read `target=0x309`）→ `second-chance 0xC000041D`
- 崩潰位址：`Discord-original.exe+0xcf9bcb4`（`mov rax, [rbp+0x5c8]` 得到 `0x80`；`cmp byte [rax+0x289], 2` 讀 `0x309` AV）
- 呼叫堆疊：
  `#0 0xcf9bcb4` → `#1 0xb88987f` → `#2 0xb844436` → `#3 0xb84113a` → `#4 0xcf95a76` → `#5 0xb336dff` → `#6 0xb3368d0` → `#7 0xcf3a182`

### 4.2 真正根因：`rva_deferred_vt` 偏移錯 `+0x18`（已確認）
透過比對 `Div::into_any`（`0x0cff_f9f0 -> 0x0ce9_ff60`）回傳的真實 vtable `0x17f8_0980`，確認 Discord Phoenix `2.0.102170` 的 `ElementObject` vtable 佈局是標準 Rust trait object（前 3 槽為 `drop_in_place` / `size` / `align`）：

| 偏移 | 槽位 | `Div` (`0x17f8_0980`) | **正確 `Drawable<Deferred>` (`0x1759_cc68`)** | 舊錯誤值 (`0x1759_cc80`) |
|---|---|---|---|---|
| `+0x00` | `drop_in_place` | `0x0cea_ce90` | **`0x0b14_7b40`** | `0x0b4f_fdc0` (`as_any`!) |
| `+0x08` | `size` | `0x110` | **`0x60`** | `0x0b4f_fde0` |
| `+0x10` | `align` | `0x8` | **`0x8`** | `0x0b4f_fe00` |
| `+0x18` | `as_any` | `0x0cff_9e40` | **`0x0b4f_fdc0`** | `0x0b4f_fdf0` |
| `+0x20` | `request_layout` | `0x0cff_9e60 -> 0x0cf9_58b0` | **`0x0b4f_fde0 -> 0x0b33_6d90`** | `0x0b4f_fdd0 -> 0x0b33_6890` (`layout_as_root`!) |
| `+0x28` | `prepaint` | `0x0cff_9ed0 -> 0x0cf9_6350` | **`0x0b4f_fe00 -> 0x0b33_7160`** | `0x0b14_7c10` |
| `+0x30` | `paint` | `0x0cff_9e70` | **`0x0b4f_fdf0 -> 0x0b33_6fc0`** | `0xc0` |
| `+0x38` | `layout_as_root` | `0x0cff_9e50` | **`0x0b4f_fdd0 -> 0x0b33_6890`** | `0x8` |

- `0x0cff_98a0`（`deferred.rs:50:45`）呼叫 `[vtable + 0x20]`，因為舊值偏移了 `+0x18`，實際跳進了 4 參數的 `layout_as_root`（`0x0b33_6890`），它重排 `rdx=r8`、`r8=r9` 後呼叫 `0x0b33_6d90`，導致 `Div::request_layout` 第 6 參數 `[rbp+0x5c8]` 拿到垃圾值 `0x80` 而 AV。
- 修正後 `0x1759_cc68` 的真實 `size = 0x60`、`align = 0x8`，且 `drop_in_place`（`0x0b14_7b40`）非常乾淨：
  - `+0x00..+0x38`: `DrawableState`（全 0，`tag = 0`，`Arc = null`）。
  - `+0x38..+0x58`: 內部 child `AnyElement`（`0x0cff_9900` 於 `prepaint` 搬走並將 `+0x38` 清零）。
  - `+0x58..+0x60`: `priority: u64`（`defer_draw` `0x0b94_1280` 存於 entry `+0x40`）。
  - **不再需要 `DEFERRED_DROP_SCRATCH` 或 `0xc0` 假結構。**

### 4.3 已套用與建置（2026-12-25）
- `crates/pv-loader/src/build.rs`：`PROFILE_102170.rva_deferred_vt` 修正為 `0x1759_cc68`。
- `crates/pv-loader/src/embedded/overlay_host.rs`：重新啟用 `wrap_deferred_priority(base, modal_overlay, 1_000_000)`，改用 `size = 0x60, align = 8`，移除 `DEFERRED_DROP_SCRATCH`。
- 180 tests passed；release 同步至 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`：`pv_loader.dll` `4,521,984` bytes、`pv-inject.exe` `723,968` bytes。
- **待實機驗證**：確認開啟彈窗時是否不再閃退且正常壓過 Settings 頁面；同時核對 `2.0.101989` 的 `0x1759_7c70` 是否也有同樣的 `+0x18` 偏移。

## 5. 本地客戶端自刪（`pending_delete_record`）觀察（`pv-loader.log`）

- Live log（`pid=4816`）觀察：
  - `[ml] pending_delete_record hit #2 action_ptr=0x33103fe6f0 tag=0xffffffffffffffff`
  - `[ml] suppressed optimistic PendingDelete::record #1 (own message)`
  - `MESSAGE_DELETE msg_id=1585679499088101417 channel_id=... cached=true native_ui=true` → `[gw-dropped->op11]`
  - `[ml-ui] wrapped deleted row msg_id=1585679499088101417 style=text collapse=false (#1..#10)`
- 確認 `pending_delete_record` 攔截與 `wrapped deleted row` 在該筆訊息 (`1585679499088101417`) **有**成功執行；另在 `message_logger_ui.rs` 補上 `mark_deleted` 時清除 `cleared_deleted` 集合與 `hiding cleared deleted row` 日誌。
- **待驗證**：`encode_pending_delete_detour` 回傳 `eax=0` vs 原生 `eax=1` 是否造成呼叫端走刪除分支。

## 6. Settings 側欄折疊群組（`sidebar.rs` / `selection.rs`）

- 使用者需求更新（2026-12-25）：
  1. 使用 **Discord 原生樹狀折疊介面元素**（左側垂直導線 + 縮排子項，如「通知 → 概要 / 音效 / 徽章 / 電子郵件 / 進階」）。
  2. **`Vencord` 與 `Plugins` 單獨保留、不折疊**；其餘項目按分類折疊。
  3. **`MCP` 與 `Logging` 放進「其他（Other）」類別**。
- **`2.0.102170` `list_call_fn` 逆向觀察（`0x17299a..0x1768e9`）**：
  - 推入 `ListItem`（stride `0xa8`）的 5 處位置：`0x17451f`（kind `7` divider）、`0x175400`（動態 kind `eax`：`0`/`1`/`2`）、`0x1758b1`（kind `5` `KIND_OPEN_ROW`）、`0x175978`（kind `4`）、`0x175f3d`（kind `7` divider）。
  - `KIND_OPEN_ROW = 5` 的實際佈局（`0x17569e..0x1758fb`）：
    - `+0x00`: `u32 = 5`
    - `+0x08..+0x20`: `[rbp+0x1440..0x1458]`（父群組欄位）
    - `+0x20..+0x38`: `[rbp+0x1a98..0x1ab0]`（子項/標籤字串，來自 `0x216b09`）
    - `+0x38..+0x50`: `[rbp+0x1cd0..0x1ce8]`（來自 `0x25623b`）
    - `+0x50`: 指向 heap 上 `0xa8` bytes boxed `ListItem`（父列本體）
  - **待辦**：在 `2.0.102170` 確認 `ListItem` 渲染端（讀 `kind == 4` 與 `kind == 5` 的 `match`）如何繪製縮排、左側垂直導線與展開狀態，再實作「`Vencord`、`Plugins` 獨立 + 原生可折疊分類群組（含 `Other`: `MCP`、`Logging`）」。
