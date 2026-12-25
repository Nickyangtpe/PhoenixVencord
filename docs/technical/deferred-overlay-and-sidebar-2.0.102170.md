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
- **待實機確認 → 已確認解決（2026-12-25）**：使用者回報「訊息刪除也沒問題」。
  - **已知次要殘留（低優先級，暫緩，見 `pasted-image-3.png`）**：當某日期底下的訊息已全部清空時，畫面仍可能殘留該日期分隔線（例如 `十二月 25, 2026`）。目前不影響主要刪除紀錄功能，先記為待辦稍後處理。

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
  - **`idat.exe` 重建與偽 C++ 精確契約確認（2026-12-25，`local/notes/ida_re_102170_del_and_sidebar.c`）**：
    - 移除損壞的 `local/ida/discord-2.0.102170.i64` 後，以 `idat.exe -A -a -c -o...` 重建成功（`3,435,651,871` bytes），不再出現 error code 4。
    - `sub_14C831880(client, channel_id, message_id)`（`0x14c831880..0x14c831927`）精確偽 C++：
      1. `sub_14C1AB1B0(client, &ev1{tag=1, channel_id, +0x18=11}, 1, &channel_id, &message_id, &off_157F45E00)`
      2. `sub_14C62E750(client, channel_id, message_id)`
      3. `sub_14C67EB40(client, &ev9{tag=9, channel_id}, 0)`
      4. `return sub_14C650DD0(client, &{0x800000000000000e})`
    - `sub_14C62E750(client, channel_id, message_id)`（`0x14c62e750..0x14c62e888`）精確偽 C++：
      - 鎖住 `*(client) + 35624`（`+0x8b28`），從 `*(client) + 35632`（`+0x8b30`）以 `sub_14EFD9730` 移除訊息；若移除成功（`v8 != nullptr`），配置 `168` bytes 事件（`tag = 28 = 0x1c`, `+8 = channel_id`, `+16 = message_id`）交給 `sub_14C61D0B0(client, &event)`。
    - `sub_14806CDDB`（`caller_806d0f1`）與 `sub_14A3456EF`（`caller_a3459fd`）在 `v30 == -1`（沒有編輯/替代 payload，即純刪除成功）時皆呼叫 `sub_14C831880(client, channel_id, message_id)`；而 `sub_145FF1959`（`caller_5ff22a9`）與 `sub_146CEB9D0` 在 HTTP 請求成功且 `v80 == -1` / `v129 == -1` 時直接呼叫 `sub_14C831880`。
  - **已實作 `local_delete_apply` detour（2026-12-25，commit `0097ae4`，待實機驗證）**：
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
- **`idat.exe` 偽 C++ 確認 `ListItem` drop 與 `kind = 4` 契約（2026-12-25，`local/notes/ida_re_102170_listitem_drop.c`、`ida_re_102170_del_and_sidebar.c`）**：
  - `sub_1401F6527`（`0x1401f6527..0x1401f6666`）對 `kind = *(_DWORD *)a1` 的 drop 分派：
    - `kind = 2` / `3`（`case 0/1`）：drop `+0x08` 處 `SharedString`。
    - **`kind = 4`（`case 2`）：呼叫 `sub_1401EF876(a1 + 8)` drop 32-byte `AnyElement`（`+0x08..+0x27`）。**
    - `kind = 5`（`case 3`, `KIND_OPEN_ROW`）：drop `+0x38` `SharedString`、`+0x08`、`+0x50`（boxed `ListItem`）、`+0x20`。
    - `kind = 0` / `1` / `7`（`case 4`）：drop `+0x08`、`+0x20`、`+0x70`、`+0x38`、`+0x50`。
  - `0x14017594c..0x140175978` 確認 `kind = 4` 的記憶體佈局：`+0x00 = 4u32`、`+0x08..+0x27 = into_any(Div)`（`AnySlot`, 32 bytes）。
  - `0x1413_8d78` vs `0x1413_8da8` 區分確認：`PROFILE_102170.rva_row_vtable = 0x1413_8d78`（`size = 0x60, align = 0x8`）才是外層 `ListItem` 的 row vtable；`0x1413_8da8` 是 `size = 0x20` 的內層閉包 vtable。
  - 確認 `2.0.102170` 內建 SVG 圖示資源存在：`icons/ChevronSmallDown.svg`、`icons/ChevronSmallRight.svg`、`icons/PaintPalette.svg`、`icons/MoreHorizontal.svg`。
- **已實作第一版原生 `kind = 4` 可折疊分類側欄（2026-12-25，待實機視覺驗證）**：
  - `crates/pv-loader/src/embedded/keys.rs`：新增 `KEY_SIDEBAR_CAT_BASE = 231`（`+ 0..=1`）。
  - `crates/pv-loader/src/embedded/pages/mod.rs`：點擊分類標題切換 `SidebarCategory::toggle()` 並呼叫 `notify_redraw()`。
  - `crates/pv-loader/src/embedded/sidebar.rs`：
    - `Vencord` 與 `Plugins` 保持獨立不折疊（`build_page_row`）。
    - `Appearance`（`Themes`）與 `Other`（`MCP`, `Logging`, `Updater`, `Cloud`, `Backup & Restore`, `Patch Helper`）使用 **原生 `kind = 4`（`AnyElement` / `Builders::div_box`）** 分類標題列，搭配 Discord 內建 SVG 圖示與 `ChevronSmallDown`/`ChevronSmallRight`（不使用假 Unicode 箭頭）。
    - 展開時（或目前選取頁屬於該分類時）子項先使用原生 `build_page_row` 確保從任意原生設定頁點擊皆可安全切換至 `CARRIER = 17`；待進一步實機驗證後再視需求加上左側垂直導線縮排容器（`KIND_OPEN_ROW = 5`）。
- **實機視覺對照修正方向（2026-12-25，`pasted-image-1.png` vs `pasted-image-2.png`）**：
  - 使用者回饋第一版外觀與原生仍不同：
    - **目前版本（`pasted-image-1.png`）**：分類標題右側多了 `Chevron` 箭頭，子項仍帶有圖示且無左側垂直導線與縮排，看起來像平級項目。
    - **Discord 原生樣式（`pasted-image-2.png`，「帳號」群組）**：
      1. **父列（分類標題）**：與一般原生側欄列相同（圖示 + 標籤 + 選取/懸停圓角深灰底），**右側無箭頭/chevron**。
      2. **子列（展開後項目）**：
         - **純文字（無圖示）**。
         - **向右縮排**對齊父列文字起點。
         - **左側垂直導線（約 `2px` 寬）**：未選取子列區段為暗灰色，**目前選取子列區段為亮白色**，文字同步高亮為白色。
  - **下一步實作方案 → 已實作第二版（2026-12-25，待實機視覺驗證）**：
    - `crates/pv-loader/src/embedded/gpui.rs`：在 `on_click_trampoline` 期間透過 `thread_local!` `CLICK_CTX` 提供 `current_click_ctx() -> Option<(event, window, app)>`。
    - `crates/pv-loader/src/embedded/selection.rs`：新增 `invoke_client_row_click(captures_ptr, event, window, app)`，呼叫 `CLIENT_CALLS[0]` 切換至 `CARRIER = 17`。
    - `crates/pv-loader/src/embedded/pages/mod.rs`：點擊 `KEY_TAB_BASE + page` 時呼叫 `sidebar::try_switch_to_carrier_from_click()`。
    - `crates/pv-loader/src/embedded/sidebar.rs`：
      - 快取一份擁有獨立 Arc refcount 的 `CARRIER_CAPTURES`（僅在 `donor.captures` 指標改變時重新 clone，避免每幀增加 refcount）。
      - 父列（`Appearance`, `Other`）：**移除右側 `Chevron`**，維持原生列外觀（圖示 + 標籤 + 選取時圓角深灰底 `#313338`、`radius=8`、`height=34`）。
      - 子列（`build_category_child_item`）：`kind = 4`（`AnyElement`）、**純文字（無圖示）**、向左對齊父列文字起點（`padding_left=18, gap=16`）、**左側 `2px` 連續垂直導線（`#3f4147`）**，目前選取子列內嵌居中 `2px × 22px` **亮白指示條（`#f2f3f5`, `radius=1`）**並將文字高亮為 `#f2f3f5`。
- **第二版實機回報與進一步原生逆向（2026-12-25，尚未寫入程式碼）**：
  - 使用者明確要求「**我要的完全原生而不是你自己模仿製做**」（第二版未 commit 的 `kind = 4` 仿製 `div_box` 仍留於 working tree：`gpui.rs`、`keys.rs`、`pages/mod.rs`、`selection.rs`、`sidebar.rs`）。
  - 為此針對 `2.0.102170` 完整反編譯並反組譯原生群組建構鏈（`local/notes/ida_re_102170_17299A_full.c`、`ida_re_102170_open_row.c`、`ida_re_102170_native_rail.c`、`ida_re_102170_subnav_detail.c`、`ida_re_102170_listitem_render.c`），已確認以下精確契約（**觀察**）：
    1. **`KIND_OPEN_ROW = 5`（`0xa8` bytes，於 `sub_14017299A` lines `1855..1940` 建構）**：
       - `+0x00`: `u32 = 5`
       - `+0x08`: 24B `Vec`（由 `sub_1400042F0` drop）
       - `+0x20`: 24B `Vec<AnyElement>`（由 `sub_140004660` drop）
       - `+0x38`: 24B `SharedString`（由 `sub_14BA538C0` drop）
       - `+0x50`: `Box<ListItem>`（**必須以 Discord 原生 allocator `sub_1469901C0(168, 8)` 配置**，因為 `sub_1401E21F4` 會以 `sub_146990220(ptr, 168, 8)` 釋放）
       - `+0x68` / `+0x88`: 由 `sub_14E56FD8C` → `sub_14DEC700A` 與 `sub_140216B09` 填入的展開狀態/子容器資料。
    2. **導線與子列建構器 `sub_14964DFCD`（`0x14964dfcd..0x14964ef64`）→ `sub_14E73FEDD` → `sub_14E78FB1B`**：
       - 透過 `sub_14A0F778A()` 檢查是否有 override vtable（stock binary 為 `null`，走原生預設樣式）。
       - **Density 查表常數（`sub_14AE6DCD0(&off_1572F1818)` 回傳 `0..3`，乘上 `sub_14D3B64C0(&off_1572EBF78)` scale）**：
         - `0x1572f8f2c`: `(2.0, 4.0, 6.0, 10.0)` → `+0x198`（`padding_top` via `sub_14A5C6EC0`）
         - `0x1572f8f38`: `(10.0, 12.0, 14.0, 12.0)` → `+0x1a8`（`padding_bottom` via `sub_14B1E9C70`）
         - `0x1572f8f44`: `(12.0, 16.0, 20.0, ...)` → `+0x1b8/+0x1c0`（`gap` via `sub_14B1E3FF0`）
         - `0x1572f904c`: `(15.0, 17.0, 19.0, 6.0)` → `+0x230`（`margin_left` via `sub_14B1E9AC0`）
       - **導線軌道（`"{}-thumb"` / `"{}-thumb-height"`）**：
         - 外層軌道：`min_w = 0`（`+0x1f8` via `sub_14B525140`）、`w` / `h`（`+0x1e8` / `+0x1f0` via `sub_14B1E99A0` / `sub_14B1E9750`）、`radii = full`（`+0x130..0x148` via `sub_14B1EA530`）、bg token `[rax + 0xb0]`（`sub_14B525FA0`）。
         - 內層滑塊（active thumb）：`position: absolute`（`+0x275 = 1` via `sub_14CFFF700`）、`inset_left = 0`（`+0x1e0 = 0` via `sub_14CFFF5C0`）、`inset_top`（`+0x1c8` via `sub_14B1E9EE0`）、`w` / `h`、圓角 `0x1541154b0`（`sub_14B524AD0`）、bg token `[rax + 0x6ac]`（`sub_14B525FA0`）。
       - **子列容器（`"{}-rows"`）**：`flex_grow = 1.0, flex_shrink = 1.0, flex_basis = auto`（`sub_14B807340`）、`min_w = 0`（`sub_14B5229A0`）、`flex`（`+0x277 = 1` via `sub_14B8072D0`）、`flex_col`（`+0x278 = 1` via `sub_14B522B90`），再由 `sub_14E73FEDD` → `sub_14E78FB1B` 逐一建構純文字子列。
       - **關鍵顏色與字型 token**：未選取文字取 `[v13 + 2768]`、選取文字取 `[v11 + 1708]`；子列字型大小 `18`（`sub_14B5272E0`）、顏色寫入 `+0x88`（`sub_14B5271E0`）。
    3. **已實作原生替換（2026-12-25，待實機視覺對照 `pasted-image-2.png`）**：
       - 已移除 `crates/pv-loader/src/embedded/sidebar.rs` 中未 commit 的 `kind = 4` 仿製 `build_category_header_item` / `build_category_child_item`。
       - 父列（`Appearance`, `Other`）改為 `build_category_row`：呼叫 `rva_row_builder` 搭配 `category_toggle_wrapper_vtable`（`selection.rs`），完全使用 Discord 原生列建構器與外觀（無右側 chevron）。
       - 子列群組改為 `build_category_children_item`：單一 `kind = 4` 容器對齊 `sub_14964DFCD` + `sub_14E73FEDD` + `sub_14E78FB1B` 結構（`margin_left = 17`、`padding = [4, 0, 12, 0]`、`gap = 17`；左側 `2px` 導線軌道 + absolute `2px × 20px` 亮白滑塊；右側 `{}-rows` 欄 `gap = 16` 放置 `20px` 純文字子列，`text_size = 14`, `WEIGHT_MEDIUM`）。
       - **點擊閃退與高光根因修復（2026-12-25）**：
         - **閃退根因（`0xC0000005` @ `0x14b927de3`）**：反組譯 `row_vtable` (`0x154138d78`) 確認 `calls[0]` (`0x140250f90`) 是 `FnOnce::call_once`（呼叫 `0x140242e50` 後 `jmp 0x14007a380` 釋放 captures），而 **`calls[1]` (`0x140242e50`) 才是 `FnMut::call_mut(captures_ptr, window, app)`**。原本 `invoke_client_row_click` 誤用 `CLIENT_CALLS[0]` 且把 `(event, window, app)` 當作 `(window, app)` 傳入，導致 `sub_140242E50` 把 `event` 當成 `window`（`sub_14B927DA0(event + 0x58, ...)`）讀取無效記憶體閃退，且釋放 `CARRIER_CAPTURES`。已改為呼叫 `CLIENT_CALLS[1](captures_ptr, window, app, 0)`。
         - **高光與展開行為修正**：`forward_cat_toggle` 展開類別時若目前頁面不屬於該類別，同步選取該類別第一頁並切換至 `CARRIER = 17`；`extend_sidebar_list` 改用 `cat.is_expanded()`（不再因 `contains_active` 強制鎖死展開，允許收合）；`build_category_row` 已將 `selected = contains_active` 傳入原生 `rva_row_builder`。
       - **原生雙通道展開／收合動畫與 Backup 放回 Other（2026-12-25）**：
         - **逆向原生動畫參數（`sub_14017299A` + `0x15412af28` / `0x15412af88`）**：
           - 透過 `sub_14ACF52F0` 兩組 `Transition` 參數結構確認 Discord 原生同時對外層裁切容器驅動兩條獨立動畫：
             1. **高度（`0x15412af28`）**：`200ms`（`0x0bebc200` ns = `200_000_000` ns）、`ease_in_out`（tag `3`），由 `0.0` 插值至完整高度並搭配 `overflow: clip`。
             2. **透明度（`0x15412af88`）**：`150ms`（`0x08f0d180` ns = `150_000_000` ns）、`80ms` delay（`0x04c4b400` ns = `80_000_000` ns）、`ease_in_out`（tag `3`），透過 `sub_14A44D502` / `sub_14B5251B0` 寫入 `StyleRefinement +0x100/+0x104`（`OPACITY`）。
           - 已在 `build_category_children_item` 改為雙層結構（外層 `clip + height + opacity` 包裹完整尺寸內層 `inner`），以 `ease_in_out_cubic`（`200ms` 高度 + `80ms` 延遲 `150ms` 淡入／`120ms` 淡出）精確還原 Discord 原生平滑展開與收合動態。
         - **分組調整**：`Backup & Restore` 放回 `Other`（`Logging`, `Cloud`, `Backup & Restore`, `Patch Helper`）；獨立頂層列為 `Vencord`、`Plugins`、`MCP`、`Updater`。
       - **左側導線滑塊（`"{}-thumb"` / `"{}-thumb-height"`）彈簧動畫逆向（2026-12-25，`local/notes/ida_re_102170_anim_and_rail.c`）**：
         - 反編譯 `sub_14964DFCD`、`sub_14B3D7480`（`mana_gpui::components::motion::animate::Slot`）與 `sub_14B3D5610`，確認左側導線白色滑塊並非固定瞬移，而是透過 `sub_14B1B87A0` 以 `xmmword_1572F0190` 彈簧參數（`stiffness = 300.0`, `damping = 20.0`, `precision = 0.1`）驅動 `inset_top` 垂直滑動。
         - 已在 `sidebar.rs` 新增 `rail_thumb_top_and_step`（半隱式歐拉積分 `k=300, c=20, threshold=0.1`）平移動畫，切換類別內子列時導線亮白滑塊會依原生彈簧曲線平滑滑動。
       - **Plugins 介面完整嵌入式重構與動畫（2026-12-25，`plugins.rs` / `pages/mod.rs` / `keys.rs`）**：
         - 移除 `plugins.rs` 中 `SettingValue::String` 的 `KEY_QUICK_WIN32_UI` 外部視窗依賴，改為完整嵌入式 GPUI inline 文字輸入框（點擊對焦游標、支援鍵盤輸入 / Backspace / `Ctrl+V` 貼上 / `×` 清除按鈕，並同步更新 `MessageLogger` 狀態與設定檔）。
         - 啟用右欄「Filter by Tags」互動下拉選單（`All` / `Has Settings` / `Required` / `Optional` / `Modified`），並為兩個篩選下拉選單加上 `140ms` ease-out 高度/透明度展開收合動畫。
         - 強化 `build_plugin_modal_layer`：新增 `160ms` ease-out 開啟漸顯與上滑進場動畫、頂部獨立 `Enabled`/`Disabled`/`Required` 切換按鈕、底部 `Reset to Defaults` 與 `Close` 按鈕列。
       - 驗證：`cargo test -p pv-loader -- --test-threads=1` 95 passed / 0 failed；`cargo build --release -p pv-loader -p pv-inject` 成功並同步至 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`（`pv_loader.dll` `4,565,504` bytes、`pv-inject.exe` `723,968` bytes）。
- **Plugins 額外頁面原生摺疊與高光動畫重繪（2026-12-25 現況與分析，尚未實作）**：
  - 詳見新增技術報告 [`sidebar-plugins-extra-pages-and-redraw-2.0.102170.md`](sidebar-plugins-extra-pages-and-redraw-2.0.102170.md)。
  - 現行工作樹仍保留被否決的 `build_plugin_extra_group_item` 與 `PLUGIN_EXTRA_*` 群組狀態，需改為單一 `Plugins` 子區塊並泛化 `build_category_children_item` 接受混合子列（頁面列 `KEY_TAB_BASE + page.number()`、額外頁列 `KEY_PLUGIN_EXTRA_SUBVIEW_BASE + page.subview`）；`KEY_PLUGIN_EXTRA_GROUP_TOGGLE_BASE = 6750` 可移除。
  - 高光動畫卡頓根因（推論，尚未 live 驗證）：`WM_TIMER` 呼叫 `notify_redraw()` 時 `LAST_ENTITY` 為右側 Settings 頁面 entity；側欄 entity 未被通知，可能只在滑鼠事件時才推進側欄動畫。需檢查 `sub_14015341E` / `0x157393` 附近 context 傳遞與 `rva_clone_weak`（102170：`0x0b8f_97a0`），或評估通知 Root／`window_refresh` 候選路徑。
  - 本輪未修改 Rust、未跑測試／建置／同步二進位。
