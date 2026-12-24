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
- **已套用修正（2026-12-25）**：在 `2.0.101989` 主程式靜態檢查 `0x1759_7c58..0x1759_7ca8` 確認具有完全相同的 `+0x18` 偏移（`-0x18: 0x0b14_7b40 drop_in_place`, `-0x10: 0x60`, `-0x08: 0x8`, `+0x00: 0x0b4f_fdc0 as_any`, `+0x08: 0x0b4f_fde0 request_layout`）。已將 `PROFILE_101989.rva_deferred_vt` 同步修正為 `0x1759_7c58`。

## 4.4 `defer_draw` 優先權排序驗證（`2.0.102170`，觀察）

- Draw loop 位於 `0x0b94_2c67..0x0b94_2e5c`：
  - 呼叫 `0x0cf3_e720(out_vec, start, end)` 產生未排序的索引陣列 `[start..end)`。
  - 若元素數 `>= 2`，跳至 `0x0b94_4b63`：
    - `< 0x15` (21) 個元素：insertion sort 呼叫 `0x0cf0_1440`。
    - `>= 0x15` 個元素：呼叫 `0x0bb8_704a0`（實際位址 `0x0b87_04a0`）。
- 反編譯 `sub_14CF01440`（`0x0cf0_1440`）確認比較鍵：
  - `*(u64*)(base + 0x840 * idx + 0x40)` 升序排列（`2112 == 0x840`, `+64 == +0x40`）。
  - 數值愈大愈晚繪製（壓在愈上層），因此 `wrap_deferred_priority(base, modal_overlay, 1_000_000)` 確實能將彈窗排在所有低於 `1_000_000` 的延遲層之後繪製。
- **待實機視覺確認 → 已確認解決（2026-12-25）**：使用者回報「彈窗問題已解決」。

## 5. 本地客戶端自刪（`pending_delete_record` + `sub_14C831880`）逆向發現（`2.0.102170`）

- Live log（`pid=30064`, `2026-12-24T16:46:16.847Z`）觀察：
  - `[ml] pending_delete_record hit #1 action_ptr=0x74321fea40 tag=0xffffffffffffffff`
  - `[ml] suppressed optimistic PendingDelete::record #1 (own message)`
  - `MESSAGE_DELETE msg_id=1585700141984383037 channel_id=1266389313575452723 cached=true native_ui=true` → `[gw-dropped->op11]`
  - `[ml-ui] wrapped deleted row msg_id=1585700141984383037 style=text collapse=false (#1..#10)`（`tick=801` 時 `del_rows=43 del_colors=43`）
- **`idat.exe` 偽 C++ 確認（`local/notes/ida_re_102170_batch1.c` / `batch2.c` / `batch3.c` / `ida_re_102170_delete_ui.txt`）**：
  - `pending_delete_record`（`0x0c83_1c40..0x0c83_2626`）只有 **2 個真正的直接呼叫端**：`0x06ce_c4a4`（`sub_146CEB9D0`）與 `0x0a3a_41ff`（`sub_14A3A1510`）。
  - 兩個呼叫端都會在 `sub_14C831C40` 之後緊接著呼叫 `sub_14C831930(client, ret_val, msg_ref)`。
  - `sub_14C831930` 開頭檢查 `if (a2 != 1) return 0;`：因此 `encode_pending_delete_detour`（`crates/pv-loader/src/lib.rs:1763`）在 suppressed 分支呼叫 `drop_action_fn` 並回傳 **`eax = 0` 是正確的**。
  - `sub_14C832E00`（唯一被 `pending_delete_record` 呼叫）是 `"libdiscord.pending_message_actions"` store 的持久化/日誌寫入函式。
- **關鍵新發現：找到真正刪除 UI / 本地 store 的 REST 成功回呼 `sub_14C831880`（`0x0c83_1880`）（觀察）**：
  - 在 `sub_146CEB9D0`（`local/notes/ida_re_102170_batch2.c:630-669`）執行完 HTTP 請求 `sub_14A3456EF` 後：
    - 若回傳成功（`*(_QWORD *)v129 == -1`），會直接呼叫 **`sub_14C831880(client, channel_id, message_id)`**（`0x0c83_1880`），完全不理會先前 `pending_delete_record` 是否被抑制！
  - `sub_14C831880(client, channel_id, message_id)` 實際依序呼叫 4 個函式（已由 Capstone 反組譯確認）：
    1. `0x0c1a_b1b0`（派發客戶端刪除事件）
    2. **`0x0c62_e750`（`sub_14C62E750(client, channel_id, message_id)`）**：鎖住 `[client + 0x8b28]`，從 `[client + 0x8b30]` store map 移除該訊息，並配置 `0xa8` bytes 事件（tag `0x1c`, `channel_id`, `message_id`）交給 `0x0c61_d0b0`
    3. `0x0c67_eb40(client, {9, channel_id}, 0)`（通知頻道狀態更新）
    4. `0x0c65_0dd0(client, {0x800000000000000e})`（觸發 UI 列表重繪）
  - **`.text` 分塊掃描 `sub_14C831880`（`0x0c83_1880`）呼叫端（共 5 處）**：
    - `0x05ff_22a9`、`0x06ce_cdf8`（`sub_146CEB9D0`）、`0x0806_d0f1`、`0x0a34_59fd`、`0x0a3a_4945`（`sub_14A3A1510`）。
  - **Prologue 與跨版本特徵（觀察）**：
    - `2.0.102170` `sub_14C831880`（`0x0c83_1880`）前 32 bytes：
      `56 57 53 48 81 ec f0 00 00 00 4c 89 c7 48 89 d3 48 89 ce 48 89 54 24 30 4c 89 44 24 38 c6 44 24`
    - `2.0.101989` 掃描前 24 bytes **唯一命中 1 處**（file offset `0x0c82_ef40`）。
  - **`sub_14C62E750`（`0x0c62_e750`）呼叫端（共 11 處）**：
    - `0x05fe_fa14`、`0x05ff_1c4c`、`0x05ff_fa14`、`0x06ce_c0d4`、`0x0a3a_3db2`、`0x0c51_96ca`、`0x0c51_998b`、`0x0c51_9bd1`、`0x0c51_9d4b`、`0x0c51_a083`、`0x0c83_18e0`（`sub_14C831880`）。
  - **`sub_14C831570`（`0x0c83_1570`）呼叫鏈（觀察）**：
    - 被 `pending_delete_record` 於 `0x0c83_22fb` 呼叫；非 `tag == 2` 時於 `0x0c83_162f` 呼叫 `sub_14C7B2A30`（`MESSAGE_UPDATE`）或於 `0x0c83_169e` 呼叫 `sub_14C1BAD40` 並接 `sub_14C67EB40(client, {9, channel_id}, 0)`。
- **結論與驗證（推論 -> 待實機 hook 驗證）**：
  - 使用者的判斷完全正確：抑制 `pending_delete_record` 加上丟棄 Gateway `MESSAGE_DELETE` 之後，本地 UI 訊息仍被移除的關鍵原因正是 **REST 刪除成功後直接呼叫 `sub_14C831880`（進而呼叫 `sub_14C62E750` 移除 store 並派發 `0x1c` 刪除事件與 UI 重繪）**。
  - **已實作 `local_delete_apply` detour（2026-12-25，待實機驗證）**：
    - `crates/pv-loader/src/build.rs`：新增 `rva_local_delete_apply`、`local_delete_apply_prologue`（19 bytes）、`local_delete_apply_sig`（32 bytes），填入 `PROFILE_102170 = 0x0c83_1880` 與 `PROFILE_101989 = 0x0c82_fb40`。
    - `crates/pv-loader/src/lib.rs`：新增 `should_suppress_local_delete` / `encode_local_delete_apply_detour` / `install_local_delete_apply_hook`；當 `messageLogger` 啟用且 `logDeletes && !ignoreSelf` 時，直接呼叫 `message_logger_ui::mark_deleted(message_id)` 並 `ret` 跳過整個 `sub_14C831880`，保留本地 UI 訊息並立即標紅。
    - 備註：已確認 `0x0c82_ef40` 是 `2.0.101989` 的 **file offset**，轉換成 RVA 後為 **`0x0c82_fb40`**。
  - **注意（`idat.exe` 狀態）**：`local/ida/discord-2.0.102170.i64` 在 `re_102170_del_ui3.log` 出現 `Database initialization failed with error 4`（與先前 `101989.i64` 相同症狀，待檢查是否為 `.i64` 寫入後重新開啟問題或需 `-c` 重建）。

## 6. Settings 側欄折疊群組（`sidebar.rs` / `selection.rs`）

- 使用者需求更新（2026-12-25）：
  1. 使用 **Discord 原生樹狀折疊介面元素**（左側垂直導線 + 縮排子項，如「通知 → 概要 / 音效 / 徽章 / 電子郵件 / 進階」）。
  2. **`Vencord` 與 `Plugins` 單獨保留、不折疊**；其餘項目按分類折疊。
  3. **`MCP` 與 `Logging` 放進「其他（Other）」類別**。
- **`2.0.102170` `list_call_fn` 逆向觀察（`0x17299a..0x1768e9`，`idat.exe` 結果在 `local/notes/ida_re_102170_batch1.c` / `batch4.txt` / `batch5.txt` / `batch6.c`）**：
  - 檔案來源字串確認：`external/+desktop_crates+ld_desktop_src/misc/incubator/libdiscord/desktop/discord-desktop-user-settings/src\nav\settings\user\host\sidebar.rs`（`off_15412AFE0`）。
  - 推入 `ListItem`（stride `0xa8`）的 5 處位置：`0x17451f`（kind `7` divider）、`0x175400`（動態 kind `eax`：`0`/`1`/`2`）、`0x1758b1`（kind `5` `KIND_OPEN_ROW`）、`0x175978`（kind `4`）、`0x175f3d`（kind `7` divider）。
  - `sub_14025623B`（呼叫點 `0x1754eb`）透過 trait object `[vtable + 0x110]`（272）建立 `0xa8` bytes `ListItem` 子元素；`sub_140256368`（呼叫點 `0x176225`）透過 `[vtable + 0x118]`（280）包裝整份側欄列表。
  - `0x17552e..0x1755f6` 是 `gpui::Div` 建構鏈：`sub_14CFD6E10`（`div()`）、`sub_14DD05710`/`sub_14CFFF490`/`sub_14CFFF830`（設定 `DivInner` 樣式旗標 `629/631/632`）、`sub_14DCDDA70`（`child`）、`sub_14CF40570`（`child`）、`sub_14D2817FD`（`child`），接著在 `0x175978` 推入 `kind = 4`（群組容器/摺疊列）。
  - `KIND_OPEN_ROW = 5`（`0x1758b1`）的實際佈局（`0x17569e..0x1758fb`）：
    - `+0x00`: `u32 = 5`
    - `+0x08..+0x20`: `[rbp+0x1440..0x1458]`（父群組欄位）
    - `+0x20..+0x38`: `[rbp+0x1a98..0x1ab0]`（子項/標籤字串，來自 `0x216b09`）
    - `+0x38..+0x50`: `[rbp+0x1cd0..0x1ce8]`（來自 `0x25623b`）
    - `+0x50`: 指向 heap 上 `0xa8` bytes boxed `ListItem`（父列本體）
  - **關鍵發現**：`kind = 4` 與 `kind = 5` **已經是在 `list_call_fn`（`sidebar.rs`）內直接組合好原生 `Div`（垂直導線/縮排）並推入 `ListItem` Vec 的**，而不是在後面由單一 renderer 統一畫出來。
  - **下一步**：反組譯 `0x175632..0x175732` 與 `0x175480` 前方的樣式呼叫，確認原生垂直導線與展開/收合箭頭是在 `kind = 4` 還是 `kind = 5` 裡掛進 `Div` 的，並找出 `sub_1401754EB` 中 `[vtable + 0x110]` / `[vtable + 0x118]` 的實作函式，以決定用原生 `KIND_OPEN_ROW = 5` 還是複製同樣的 `Div` 樹狀導線來實作「`Vencord`、`Plugins` 獨立 + 原生可折疊分類群組（含 `Other`: `MCP`、`Logging`）」。
