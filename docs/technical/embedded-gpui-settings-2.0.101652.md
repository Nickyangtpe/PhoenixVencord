# 嵌入原生 GPUI 設定 — 技術報告（Phoenix 2.0.101652）

> 本報告整理自本專案自己的靜態分析（IDA Pro 9.4 資料庫 `local/ida/phoenix-2.0.101652.i64`、`local/tools/scan_refs.py`）與唯讀參考專案的行為/ABI 對照。
> 詳細逐步證據與未整理 dump 見 `local/notes/embedded-ui-2.0.101652.md`、`local/notes/decomp_*.txt`。
> 本報告**不含**任何憑證、帳號資料或個人絕對路徑。

## 0. 證據分類與目標識別

- **觀察（Observed）**：直接由本機二元檔反組譯、反編譯、PE 掃描或實際跑過的測試得到。
- **參考（Reference / [REF]）**：來自唯讀外部專案（PhoeCord 1.3.8 原始碼/行為）的對照事實，**尚未**在本版本上全部動態驗證。外部程式碼只作研究參考，不複製進本專案。
- **推論（Inferred）**：由觀察合理推得，尚未單獨驗證。
- **未知（Unknown）**：尚未確認，不可當作事實。

目標二元檔身分（必須完全符合才套用本報告的 RVA/offset）：

| 項目 | 值 |
|---|---|
| 產品 | Discord Phoenix（`discord-desktop-phoenix`） |
| 版本 / channel / 平台 | `2.0.101652` / stable / win（x64） |
| 主程式 | `Discord.exe` |
| 大小 | 534,979,000 bytes |
| SHA-256 | `5936E95F13AA4112B1115AFC9C2BD158B7D802681145F73D2F823DD202CE93B0` |
| 分析複本 | `local/phoenix-2.0.101652/Discord.exe`（隔離複本，非正式安裝） |
| Image base | `0x140000000`（RVA = VA − base） |
| IDA 資料庫 | `local/ida/phoenix-2.0.101652.i64`（headless 分析完成：1,957,876 functions） |

> 所有 hook 在套用前都必須驗證目標位址/函式 prologue 與此版本相符；不符時 fail-closed，不寫入任何 patch。

---

## 1. 設定側欄（User Settings sidebar）

### 1.1 側欄 render 函式與列表（觀察）

- Render 函式：`sub_14015341E`（RVA `0x0015341e`，位址範圍 `0x14015341e..0x140157a5e`）。
- 初始 prologue：`mov eax,0x1b08; call 0x15288b940; lea rbp,[rsp+0x80]; ...`
- 參數保存（VA）：
  - `mov rdi,r9` @ `0x140153480`
  - `mov [rbp+0x1960],r8` @ `0x140153483`
  - `mov [rbp+0x19a8],rdx` @ `0x14015348a`
  - `mov [rbp+0x1878],rcx` @ `0x140153491`
  - `mov r12,[rbp+0x1af0]` @ `0x140153498`
- 側欄列表 Vec header 在 stack `[rbp+0x1990]`，layout `{ cap @+0x00, ptr @+0x08, len @+0x10 }`，每個項目大小 **`0xa8`**。由 inlined 程式碼 `0x14015717b` 確認 push 語意：
  1. 若 `len == cap` 呼叫成長函式 `0x14034f2f0(&header)`；
  2. `memcpy(list.ptr + len*0xa8, row, 0xa8)`（memcpy `0x152bbf740`）；
  3. `len++`。
- 在 `0x1401572a3`，原 header `[rbp+0x1990..0x19a0]` 被複製到 `[rbp+0x16b0..0x16c0]`；於 `0x140157361..0x140157376` 建立暫存 header `[rbp+0x8b0..0x8c0]`；在 `0x140157393` 呼叫列表方法後，於 `0x1401573f6` 起暫存 header `[rbp+0x8b0]` 被覆寫/丟棄，而原始 `v404`（`[rbp+0x1990]`）保留，最後在 cleanup `0x14015df4f` 透過 `sub_140069FD1(v404)` 釋放（0xa8-byte item Vec，經 `sub_148F5A7AB(a1, align=8, size=168)`）。

### 1.2 列表方法呼叫點與 detour 設計（觀察 + [REF] 對照）

- 呼叫點 VA `0x140157393`，原始 bytes：
  `ff 15 df fa 35 19` = `call qword ptr [rip+0x1935fadf]`
  - CFG slot VA `0x1594b6e78`，內含 qword `0x152bbf390`；該 thunk 為 `jmp rax; int3`。
- 呼叫參數（呼叫前設定）：
  - `rcx = &rbp+0x1590`（sret out）
  - `rdx = v398+aligned+16`
  - `r8 = v399`
  - `r9 = rbp`
  - `r10 = lea [rbp+0x8b0]` @ `0x1401572e8`（暫存列表 header）
  - stack `[rsp+0x20] = r10`（arg5 = list ptr；進入被 hook 函式後在 `[entry_rsp+0x28]`）
  - stack `[rsp+0x28] = r14`（arg6）
  - stack `[rsp+0x30] = r15`（arg7）
  - 實際 method 目標由 `[v400+0x120]` 載入。
- **Hook 設計**：在 `0x140157393` 寫入 6 bytes `E8 rel32 90`（`call rel32` 到 near stub + nop）。
  - Patch 前必須驗證原始 6 bytes 等於 `ff 15 df fa 35 19`、CFG slot `0x1594b6e78` 非零、且 near stub 位址使 `rel32` 落在 int32 範圍；任一不符就不寫入。
  - Near stub（±0x70000000，以 0x10000 為步進、由近而遠上下交替嘗試 `VirtualAlloc(MEM_COMMIT|MEM_RESERVE, PAGE_EXECUTE_READWRITE)`）內容為 14 bytes 絕對跳轉：`FF 25 00 00 00 00 <abs64(list_call_entry)>`。
  - Reference `list_call_entry`（[REF] 行為對照，未在本機實跑）：保存 `rax,rcx,rdx,r8,r9`（5 個 push）→ `sub rsp,0x20` → `mov rcx, [rsp+0x70]`（第 5 個原始參數 list header）→ 呼叫我們的 Rust hook（`rcx = list`）→ `add rsp,0x20` → 反向還原 5 個暫存器 → `mov r11, [rip+slot]; jmp qword ptr [r11]` 經原 CFG slot 分派原方法。`sub rsp,0x20` 維持 16-byte 對齊；stub 不改動方法呼叫的 stack args，讓原方法取到與原本相同的參數（`[entry_rsp+0x28]`）。
- **列表擴充策略（設計）**：延伸原始列表 `[rbp+0x1990]`（持有 drop 所有權的 Vec），並在需要時同步暫存副本 `[rbp+0x8b0]`；避免只改暫存副本造成 dangling rows 或 leak。因為呼叫點位於 render 的 draw arena 中，元素建立必須在該 arena 內完成。
  - 追加內容順序（[REF] 行為對照）：先 wrap/clear 所有 client-built rows，然後在列表**末端**依序 push：
    1. divider（item kind `7`）
    2. heading（item kind `2`，`SharedString` 在 `item+0x08`）
    3. 我們每個分頁的 page row（依 `PhoeCordPage::ALL` 對應順序；我方為 Vencord 7 個分頁）。
  - 所有讀取/驗證（列表結構、row、donor captures、row vtable、wrappers）必須在寫入前完成；任何一步失敗都不寫入、不呼叫 client 函式（fail closed）。
  - **`push` 在 hook 內要自己實作**：2.0.101652 的 render 以 inline 程式碼 push + inline 複製/計數（`push_grows = true`；由 `0x14015717b` inline push 觀察）。當 `len == cap` 時呼叫成長 helper `0x14034f2f0`（透過 `Functions::push(list, item)`；只負責成長或完整 push 的語意仍列 §9 必驗），之後重新讀取 `list.ptr`，把 item 的 `0xa8` bytes 複製到 `list.ptr + len*0xa8` 並 `len++`；`len < cap` 時直接複製並 `len++`。

### 1.3 Page row builder 與 row layout（觀察）

- Row builder：`sub_1402A0592`（RVA `0x002a0592`），輸出 `0xa8` bytes。
- 呼叫點 `0x1401555ff` 的 ABI：
  - `rcx = out`（0xa8-byte row 緩衝）
  - `rdx = *Rust String id`（`{ cap@0, ptr@8, len@16 }`）
  - `r8 = *SharedString title`（24 bytes）
  - `r9d = icon u16`
  - stack `[rsp+0x20] = selected u8`
  - stack `[rsp+0x28] = flag u8`（呼叫端傳 0）
  - stack `[rsp+0x30] = captures ptr`（0x60 bytes）
- Builder 內部：`SharedString::from_str`（`0x14a7ba007`，out=`rbp-0x58`、ptr=`id.ptr@+8`、len=`id.len@+16`）轉換 id；用 `rust_alloc(0x60,8)`（`0x1475653b0`）boxing captures（0x60 bytes）；複製 title SharedString 24 bytes；透過 `0x140007c30` 丟棄/移動 id String。
- Row layout（0xa8 bytes）：

| Offset | 內容 |
|---|---|
| `+0x00` | tag/discriminant `u32`（page row 為 0；其他 row 可為 1） |
| `+0x08` | id `SharedString`（24 B） |
| `+0x20` | title `SharedString`（24 B） |
| `+0x50` | boxed captures ptr（0x60 bytes，`rust_alloc(0x60,8)`） |
| `+0x58` | vtable ptr（client row vtable `0x1530bd410`；我方 page row 改為 wrapper vtable） |
| `+0xa0` | icon `u16` |
| `+0xa2` | selected `u8` |
| `+0xa3` | flag `u8` |

- **我方 page row 建構流程（[REF] 行為對照）**：
  1. 以 donor captures 為來源：`clone_counted` 遞增 3 個 counted Arc 並複製前 `0x38` bytes，再 `clone_weak(to+0x38, from+0x38)`，把副本 `+0x58` 設為 **`CARRIER = 17`**（見 §1.4）。
  2. 準備 static `RustString { capacity: 0, text: id.as_ptr(), len: id.len() }`（builder 會 drop 此 String；`capacity == 0` 時 client 的 deallocator 不解配置）、`SharedString::of(label)`。
  3. 呼叫 `0x2a0592(out=&mut item, id=&mut RustString, label=&mut SharedString, icon, selected_bool, flag=0, captures=copy.ptr)`。Builder 以 `rust_alloc` 把 captures 複製成自己的 box。
  4. 把 `item+0x58` 覆寫成 `&wrapper[page.number]`，再 push 到列表。
- **Page-row vtable**：client row vtable VA `0x1530bd410`（RVA `0x130bd410`）：
  `[0x1400714d0, 0x60, 0x8, 0x1403317e0, 0x140311530, 0x140311530]`
  - 欄位：`drop`、`size=0x60`、`align=8`、`call0`、`call1`、`call2`。
  - `drop 0x1400714d0`：呼叫 `0x141b9b090(rcx+0x40)` 後 tail-jump `0x140073204`。
  - `0x1403317e0`：呼叫 `0x140311530` 後 tail-jump drop。
  - `0x140311530`：click closure，使用 row at `rcx`，對 `rcx+0x38` 呼叫 `0x14a8fe950`。
  - 驗證規則（[REF]）：讀取 vtable 6 個 qword；要求 `drop != 0`、`size == 0x60`、`align == 8`、3 個 call slot 都非零；否則回 `OtherVtable` 且不安裝。
- **Wrapper vtables（[REF] 行為對照）**：每個 wrapper 同為 6-qword `{ drop_in_place, size, align, calls[3] }`，沿用 client 的 `drop`/`size`/`align`。每個 call slot 指向我們的分頁 forwarder：先（`catch_unwind` 包覆）呼叫 `SELECTION.select(page)`（page 0 代表清除），再 tail-call 對應的原 client call slot。Reference 有 `PAGE_COUNT + 1` 個（client row 的 `wrapper[0]` + 8 頁的 `wrapper[1..8]` = 9 個）；我方 7 個 Vencord 分頁需要 8 個（`wrapper[0]` + `wrapper[1..7]`）。
- Logout row vtable VA `0x1530bd440`（RVA `0x130bd440`）：`[0x1400084f0, 0x20, 0x8, 0x140331830, 0x140311d50, 0x140311d50]`（非 page row）。
- Logout-row helper `0x1402a0823`（呼叫點 `0x140157175`）：`out=[rbp+0x8b0]`、id ptr、`r8d=9`、`r9=&SharedString title [rbp+0xfb0]`，stack `[rsp+0x20]=word 0xa2`（icon 162）、`[rsp+0x28]=0`、`[rsp+0x30]=1`、`[rsp+0x38]=rbp`（captures）。
- **分頁 icon 選擇（[REF] 行為對照，不是固定 icon 表）**：以 client row 的 page 編號優先序挑選，第一個 client 列表中有列出的優先 page 為準；否則用 donor row 的 icon。
  - Main `[CARRIER, 17]`、Plugins `[23, 21]`、Themes `[11]`、Backup `[2]`、Experiments `[CARRIER, 17]`、Sessions `[1]`、Implicit `[3]`、Quests `[11]`。
  - 我方 7 個 Vencord 分頁依可對應的上游語意選用適用圖示（若無相符的 client page，優雅退回 donor icon）；不可假設 icon 編號在別的版本不變。
- 靜態/內建側欄 category 字串位址（VA）：`USER_SETTINGS_UTILITY_SECTION` (`0x15309ae23`, `0x155f611b8`, `0x157cb29b8`)、`USER_SETTINGS_EXPERIENCE_SECTION` (`0x15309ad90`, `0x155f61125`, `0x157ca5c38`)、`USER_SETTINGS_USER_SECTION` (`0x15309ad58`, `0x155f610ed`, `0x157c91b08`)。

### 1.4 Captures 與 clone（觀察 + [REF] 行為對照）

- Captures layout（0x60 bytes，oracle 觀察）：
  - counted Arc pointers：`+0x08`、`+0x20`、`+0x28`
  - plain：`+0x10`、`+0x18`、`+0x30`
  - weak handle：`+0x38..+0x57`（32 bytes）
  - page byte：`+0x58`
- `settings_sidebar_clone_weak` **確認在 RVA `0x0a8d8bd0`（VA `0x14a8d8bd0`）**：
  - 反組譯行為：`movsd xmm0,[rdx]; mov rax,[rdx+8]; cmp rax,-1; je copy; lock inc [rax+8]; jle ud2; copy: movlps [rcx],xmm0; movups xmm0,[rdx+0x10]; movups [rcx+0x10],xmm0; mov [rcx+8],rax; mov rax,rcx; ret`。
  - 這是可行的 `(out_weak, weak_src)` ABI：複製 0x20-byte weak handle；若 refcount ptr 不等於 -1 則遞增 `[ptr+8]`，並複製 `[rdx+0x10..0x20]`。
- Reference `clone_counted` 語意（[REF]；本版本 `settings_sidebar_clone_context` 未命中，render 自己 clone）：
  - 對 counted offsets `[0x08,0x20,0x28]` 讀取 Arc ptr，對 count `[ptr]` 執行 `fetch_add(1, Relaxed)`（若舊值 `> isize::MAX as usize` 則 abort）；
  - 複製 `layout.weak`（0x38 bytes）到副本；
  - 對 `to+0x38`/`from+0x38` 呼叫 `clone_weak`；
  - 最後把 copy page byte `+0x58` 設為 `CARRIER`（本版本 17）。
- `looks_like_captures` 驗證（[REF] 行為對照，全部唯讀）：
  - tag u32 at `captures+0 <= 1`；
  - counted pointers `+0x08/+0x20/+0x28` 非零且 `% 8 == 0`；
  - weak handle 的外部 ptr at `captures+0x38+8` = `captures+0x40` 非零且 `% 8 == 0`；
  - page word at `captures+0x58` 的低 byte `< CLIENT_PAGES`（30）；
  - 任一 word 不可讀即視為 false。

### 1.5 選擇狀態與 wrapper vtable（[REF] 行為對照 + 設計）

- 我們的選擇狀態鏡射 reference：
  - `page: AtomicU8`（0 = 未選）
  - `owner: AtomicUsize`（首次繪製該頁面的 settings view；0 表示尚未繪製）
  - `select(Some(page))`：儲存 page number 並清除 owner（store 0）；`select(None)` 把 page 設 0 並清除 owner。
  - `shown(view, client_page)`：先 `current()` 取得 page；若 page == 0 直接回傳 `None`（**不**清除）；否則 `ours = (client_page == CARRIER) && (owner.compare_exchange(0, view) 成功或 owner == view)`；若 `!ours` 呼叫 `select(None)` 並回傳 `None`；否則回傳 `Some(page)`。
  - 點擊我方 rows 設定 selection（PAGE 對應 page number）；點擊 client rows 清除 selection（PAGE=0）。
  - 這表示切離 carrier page 或 settings view 被重建（owner 不同）時，selection 自動失效。
- 側欄 row 的 vtable 會被替換成 wrapper：
  - client rows 使用 `wrapper[0]`（PAGE=0，清除選擇）；我方 page rows 使用 `wrapper[page.number]`。
  - 若 selection 為 `Some`，清除所有 client rows 的 selected byte（`+0xa2`）；我方 page row 的 selected byte 依 `selected == Some(page)` 設定。
- Wrapper vtable 形狀：`{ drop, size=0x60, align=8, call0, call1, call2 }`。
- Forward 函式語意：`(data, window, app, fourth) -> usize`；三個 call slot 都先呼叫 `SELECTION.select(page)`（PAGE=0 清除）再由 wrapper 呼叫原 client call slot（[REF] 使用 `catch_unwind` 包住，避免 unwind 進 client）。
- Reference 會驗證 wrapper vtable：`drop != 0 && size == 0x60 && align == 8 && calls.iter().all(|c| *c != 0)`；並確認同一個 client vtable 只建一次 wrapper 表。
- **重要**：參考專案 `settings_sidebar.rs`/`settings_page.rs` 註明部分機制「Not run on Phoenix」；在本版本 2.0.101652 上尚未做動態驗證（見 §8）。

### 1.6 側欄列表驗證、row 掃描與 donor 規則（[REF] 行為對照）

- `extend` 在修改列表前先驗證列表 header；任一條件不成立視為 `NotAList`：
  - `items`（ptr）可讀、`ptr != 0`、`ptr % 8 == 0`；`len != 0`；`len <= capacity`；`len <= 512`。
- 逐 row 掃描（最多 `len` 項）：
  - 讀 `item` 的 kind u32 at `item+0x00`。
  - kind `0`/`1`：item 本身就是 row，row = item。
  - kind `5`（`OPEN_ROW`）：boxed row，row 指標在 `item+0x50`。
  - 其他 kind：略過。
  - 要求 `row+0x58` 的 vtable 等於 client row vtable `0x1530bd410`，否則略過（避免把 box 或其他 row 當 page row）。
  - 讀 `captures ptr = row+0x50`、page byte = `captures+0x58`（取低 byte/word）、icon = `row+0xa0`（u16）。
- 選 donor：第一個通過 `looks_like_captures` 的 client row；若沒有符合者則回 `NoPageRow`，**不寫入、不呼叫任何 client 函式**。
- 分頁 rows 使用 donor captures 複製與 donor icon fallback（見 §1.3–§1.4）。

---

## 2. `settings_section` render hook

### 2.1 函式與參數（觀察）

- 函式：`sub_140128BB8`（RVA `0x00128bb8`）；反編譯 `local/notes/decomp_settings_section.txt`。
- 簽章：`_OWORD *__fastcall sub_140128BB8(out a1, self a2, a3, a4, a5, a6)`，6 個參數。
- Prologue 前 12 bytes：`55 41 57 41 56 41 55 41 54 56 57 53`（8 個 push），接著 `sub rsp,0x2a8; lea rbp,[rsp+0x80]; ...`
  - arg5 在 `[rbp+0x290]`（`[entry_rsp+0x28]`）= window
  - arg6 在 `[rbp+0x298]`（`[entry_rsp+0x30]`）= `&Context`（第一個 qword 為 app；`cx+8` 為 entity u64）
  - 輸出 56-byte 區域在 `a1`；前 32 bytes 為 `AnyElement [arena, data, vtable, zero]`。
- 唯一呼叫點：`sub_1402926B3`，call VA `0x140292746`；caller prologue `push rbp,rsi,rdi,rbx; sub rsp,0x58; lea rbp,[rsp+0x50]`，設定 `rcx=out(rsi)`、`rdx=[rdi]`、`r8=[rdi+8]`、`r9=[rdi+0x10]`，把 `[rdi+0x18..+0x28]` 複製到 `[rsp+0x20]`（arg5/arg6），呼叫後回傳 `rax=out(rsi)`。
- case `0x11`（page 17 / Developer）呼叫 `sub_14935D160(out)` 產生空元素。

### 2.2 Carrier page 與 page label（觀察）

- Page byte offset：`self + 0x614`（反編譯顯示 `a2+1556`）。
- Page 名稱由 `sub_148EA3206`（settings label switch）決定（觀察到的對應）：
  - `0x10` Phoenix、`0x11` Developer、`0x1A` Nitro、`0x15` Game Overlay、`0x16` Experiments、`0x17` Build Overrides、`0x18` Developer Options、`0x19` Phoenix Dev、`0x02` Data Privacy、`0x07` Family Center、`0x08` Notifications、`0x0C` Accessibility、`0x0E` System。
  - 空頁 case：`1, 3, 0xA, 0xB, 0xF, 0x11, 0x13, 0x1D`。
- **本版本 2.0.101652 使用 CARRIER = 17（0x11 Developer）**：原生是空頁，替換輸出安全。
  - 參考專案 `CARRIER: u8 = 16` 是針對其他 build style，**不要照抄**。
- Header 函式 `sub_147EC4EF4` 只解析頁面名稱結構；`settings_title` `0x8ea3206`、`settings_header` `0x7ec4ef4`。

### 2.3 Hook 設計（觀察 + [REF] 行為對照）

- 在 `0x140128bb8` patch 12 bytes prologue 為絕對跳轉（`48 B8 imm64; FF E0`）到配置的 stub；trampoline = 複製前 12 bytes + `48 B8 imm64(orig+12); FF E0`。
- Patch 前必須驗證原 12 bytes 等於上面 prologue；不符就 fail closed、不配置/不寫入。
- Reference Windows `settings_page.rs` 的 entry stub 流程（[REF] 行為對照）：
  1. 保存 `rsi`, `rdi`（settings_section 呼叫約定中會被覆蓋的 callee-saved）；
  2. `sub rsp,0x48`；
  3. `rsi = rcx`（sret）、`rdi = rdx`（self），存 `[rsp+0x38] = r8`、`[rsp+0x40] = r9`；
  4. 呼叫 `on_section_enter`（目前僅記錄首次進入，不做任何 client 呼叫）；
  5. 還原 `rcx = rsi`、`rdx = rdi`、`r8 = [rsp+0x38]`、`r9 = [rsp+0x40]`；把原本 stack args `[rsp+0x80]`（window）、`[rsp+0x88]`（`&Context`）複製到 shadow space `[rsp+0x20]`、`[rsp+0x28]`；
  6. 呼叫 trampoline（原 12 bytes + 回到 `orig+12`）；
  7. 存回傳 `rax` 到 `[rsp+0x30]`；
  8. `rcx = rsi`（sret）、`rdx = rdi`（self）、`r8 = [rsp+0x80]`（window）、`r9 = [rsp+0x88]`（cx）；
  9. 呼叫 `on_section_post`；
  10. `rax = [rsp+0x30]`；`add rsp,0x48`；`pop rdi; pop rsi; ret`。
- 所有呼叫透過 `mov rax, imm64(target); call rax`（不依賴 ±2GB 相對距離）。
- Post-hook `on_section_post(sret, self_, window, cx)`（[REF] + 設計）：
  - 以 `catch_unwind` 包覆；
  - 讀 `self_+0x614` 作為 client page byte（安全讀取；對齊 word/byte）；
  - 呼叫 `SELECTION.shown(self_, client_page)`；若為 `None` 直接 return（保留 client 元素）；
  - 若為 `Some(page)`：
    - 從 `cx` 的 `cx+8`（entity u64，要求 `entity >> 32 != 0`）記錄目前 view entity，供日後 `app_notify` 重繪（`app = word(cx)`；見 §6）；
    - 在目前 draw arena 內建構我方頁面的 `AnyElement`（32 bytes `[arena, data, vtable, zero]`），覆寫 `sret` 的 32 bytes；
    - 若不只一個子元素，reference `show` 會先以 client `div` 在 `sret` 寫入一個空 div（`replace_with_empty_div`：`div(slot, &Location)` + `into_any(sret, slot)`），再 `append` 子元素；若只有單一 `Child::Ready(page)` 則直接把 32-byte AnyElement 寫到 `sret`；
    - 覆寫前先以 `holds_element` 驗證 `sret` 目前確實持有 element（4 個 word：前三個非零、第四個為 0）；不是 element 就回報錯誤且不建構子元素（避免建了沒被 drop 的 element）；
    - Client 原元素留在 frame arena 未 drop（參考實作同樣不 drop，避免雙重釋放/arena 問題）。

### 2.4 子頁函式

- `sub_140128B13(a1:a2, a2:page_byte, a3:v9)` 是 `settings_section` 內使用的 per-page sub-render；各頁會建構 switch rows；目前尚未定位/解析（見 §9）。

---

## 3. GPUI element builders 與 layout（觀察）

| Helper | RVA | 簽章 / 效果 |
|---|---|---|
| `element_div` | `0x0a717920`（`sub_14A717920`） | `rcx=out DivSlot`、`rdx=&Location { file:*const u8, file_len:usize, line:u32, column:u32 }`。寫入 `a1[0]=arena_tag/0`、`a1[1]=inner`（配置 1264-byte 並複製預設 0x4f0 bytes 狀態）、`a1[2]=a1[4]=a1[6]=0`、`a1[16]=0`。 |
| `element_div_flex` | `0x0a740e90` | 同上系列，flex row；搭配 `element_style`。 |
| `element_div_flex_col` | `0x0a741230` | 同上系列，flex column。 |
| `element_into_any` | `0x0a7413f0` thunk → `0x14a604a30` | `rcx=out AnyElement (32B)`、`rdx=&Div (0x88)`。複製 0x88 到 arena closure temp 0x90，輸出 `{arena_ptr, data_ptr, vtable=&off_15681E5D0, 0}`。若 TLS arena byte 為 0 會 panic（見 §3.1）。 |
| `element_push_child` | `0x0a65bf20` | `rcx=&children`（`DivSlot+0x40`）、`rdx=&AnyElement(32B)`。inline SmallVec 2 entries ×32B 佔 `+0x40..+0x78`；word `+0x80` = inline len（`<3`）或 spilled capacity；spilled: `+0x40`=heap ptr, `+0x48`=len, `+0x80`=cap；grows via `sub_14A6E6390`。 |
| `element_style` | `0x0a72dc70` | `rcx=DivSlot`；回傳 `*(handle[1]+0x410)`（`&mut StyleRefinement`，0x280B）。Assert `*handle != 0 && byte[*handle+0x10]==0`。 |
| `element_style_default/element_layout` | `0x0a978da0` | `rcx=&StyleRefinement`；初始化預設值。 |
| `element_group` | `0x0a72e8c0` | `rcx=DivSlot`；回傳 `handle[1]`（Div inner handle / boxed `Interactivity` ptr）。 |
| `element_text` | `0x0a604820` | `rcx=out AnyElement`、`rdx=&SharedString`；vtable `off_15681E590`；first byte `<0x19`/非 `0xff` 視為 static；static SharedString 安全。 |
| `empty_element` | `0x14935d160` → `0x14a6046a0` | `rcx=out AnyElement`；vtable `off_15681E550`，size `0x38`。 |
| `element_click` | `0x0a6bdd3f`（位於 `0x14a6bd180` 內） | **非**可直接呼叫的 entry（mid-function）。 |
| `element_id` | `0x0a6b7634`（位於 `0x14a6b75d0` 內） | **非**可直接呼叫的 entry（mid-function）。 |
| `element_input_*` | `bar 0x093fe600`、`into_any 0x0a9775a30`、`value 0x0a0e60d0`、`read 0x051dc738`、`new 0x100b12c6` | ABI 尚未完整驗證。 |
| `element_dismiss_build` | `0x000a7202`（fn `0x1400a7202`） | 待確認。 |
| `element_dismiss_register` | `0x0a372e00` | 待確認。 |
| `layer_host_render` | `0x07a9598f` | 待確認。 |
| `rust_alloc` | `0x075653b0` | client allocator（`(size, align)`），用於 click listener、頁面 builder 所需配置。 |

### 3.1 DivSlot / children layout（觀察）

- `element_div` 的 stack slot 以 0x90-byte aligned buffer 容納；觀察到欄位在 `+0x00`（arena tag）、`+0x08`（inner）、`+0x80`（=0）；實際 Div handle 寫入 0x88 或 0x90 bytes 仍列 §9 必驗。
- `CHILDREN = 0x40`；inline 2 entries（每個 32 bytes）佔 `+0x40..+0x78`；word `+0x80` = inline len（`<3`）或 spilled capacity。
- Spilled：`+0x40`=heap ptr、`+0x48`=len、`+0x80`=cap。
- Inner state 在 `handle[1]`（1264 bytes），style 在 `inner+0x410`；children 在 DivSlot `+0x40`（`element_push_child` 以 `div+0x40` 為 children slot 呼叫）。
- TLS arena flag：`element_div` 內 TLS index VA `0x14a727480`；`gs:[0x58] + idx*8` 取得 TLS，byte `[tls+0x2d28]` 為 arena flag。`element_div` 寫 DivSlot 0x88：`[out]=arena_or_0`、`[out+8]=inner(0x4f0)`、`[out+0x80]=0`、`[+0x10,+0x20,+0x30]=0`。
- `element_into_any`（`0x14a604a30`）複製 0x88 後檢查 `[tls+0x2d28]`；為 0 時呼叫 panic `0x152e18a20`。因此 element 建構必須發生在 active draw arena 內。
- `element_style` 驗證：若 `handle[0] != 0 && byte[handle[0]+0x10] == 0` 則 panic；回傳 `*(handle[1]+0x410)`。
- `element_group`：同上 assert，回傳 `handle[1]`。
- `holds_element`（[REF] 行為對照）：讀 `out` 起 4 個 word，要求前三個非零且第四個為 0；否則不是任何可安全覆寫的 `AnyElement`。我方 post-hook 會在覆寫前先做此檢查。

### 3.2 StyleRefinement（size `0x280`; 由 `sub_14A978DA0` 驗證）

| 欄位 | Offset | 備註 |
|---|---|---|
| `FONT_SIZE` | `0x38` | u32 tag `PIXELS=0` + f32（預設 `NO_ABSOLUTE=2`） |
| `STRIKE` | `0x40` | u32 tag（0=on）；unset `NO_STRIKE=2` |
| `STRIKE_THICKNESS` | `0x54` | f32（1.0） |
| `TEXT_COLOR` | `0x88` | `Option<Hsla>`：tag 0=NONE、1=SOME + 4×f32 |
| `GROW` | `0xf0` | `Option<f32>` tag + f32 |
| `SHRINK` | `0xf8` | 同上 |
| `OPACITY` | `0x100` | 同上 |
| `BORDER_WIDTHS` | `[0x110, 0x118, 0x120, 0x128]` | 4 邊，u32 tag `PIXELS` + f32（預設 2） |
| `RADII` | `[0x130, 0x138, 0x140, 0x148]` | 4 角，u32 tag + f32（預設 2） |
| `BACKGROUND` | `0x150` | 區塊長 `0x48`；`kind u32` @ `0x150`（0=solid）；space `u32` @ `0x154`（unset `NO_BACKGROUND=2`；solid 填 0）；Hsla @ `0x158`（4×f32） |
| `PADDING` | `[0x198, 0x1a0, 0x1a8, 0x1b0]` | top/right/bottom/left，u32 tag `PIXELS` + f32；預設 `u32::MAX` |
| `GAPS` | `[0x1b8, 0x1c0]` | 2 軸，u32 tag + f32；預設 `u32::MAX` |
| `INSETS` | `[0x1c8, 0x1d0, 0x1d8, 0x1e0]` | 4 邊 length |
| `WIDTH` / `HEIGHT` | `0x1e8` / `0x1f0` | length |
| `MIN_WIDTH` / `MIN_HEIGHT` / `MAX_HEIGHT` | `0x1f8` / `0x200` / `0x210` | length |
| `MARGIN` | `[0x218, 0x220, 0x228, 0x230]` | 4 邊 length |
| `BORDER_COLOR` | `0x250` | `Option<Hsla>` |
| `OVERFLOW_X` / `OVERFLOW_Y` | `0x270` / `0x271` | u8 enum：0=visible、1=clip、3=scroll；預設 `0xff` |
| `POSITION` | `0x275` | u8 enum：1=absolute；預設 `NO_POSITION=2` |
| `WRAP` | `0x276` | u8 enum（1=wrap）；預設 `0xff` |
| `DISPLAY` | `0x277` | u8 enum（1=flex）；預設 `0xff` |
| `DIRECTION` | `0x278` | u8 enum：Row=0、Column=1、ColumnReverse=3；預設 `0xff` |
| `ALIGN` | `0x279` | u8 enum：Start=0、End=1、FlexStart=2、FlexEnd=3、Center=4、Baseline=5、Stretch=6；預設 `0xff` |
| `JUSTIFY` | `0x27c` | u8 enum：Start=0、End=1、FlexStart=2、FlexEnd=3、Center=4、Stretch=5、SpaceBetween=6、SpaceEvenly=7、SpaceAround=8；預設 `0xff` |
| `CURSOR` | `0x27d` | u8 enum（pointer=5）；預設 `0xff` |

- Length 編碼：u32 tag（`PIXELS=0`、`FRACTION=2`、`AUTO=u32::MAX`）+ f32；unset tag `NO_LENGTH=0xfffffffe`。
- `Option` 編碼：u32 tag（`NONE=0`、`SOME=1`）+ 值。
- `Hsla` 編碼：4×f32 `[h, s, l, a]`，各分量 0.0..=1.0。
- **`Style::write` 採 all-or-nothing（[REF] 行為，已由 `embedded/style.rs` 獨立實作）**：先收集要寫的欄位，檢查每個目標欄位的 unset tag 仍等於其預設未設定值；只要有一個已被設定，就不寫入任何 byte 並回傳 false；全部通過才寫入並回傳 true。
- 2.0.101652 預設 unset 值：padding/gap `u32::MAX`；border widths/radii/font size `NO_ABSOLUTE=2`；strike `2`；background space `2`；length `0xfffffffe`；byte enum `0xff`；position `2`。Solid background 寫 `kind 0 @0x150`、`space 0 @0x154`、Hsla @0x158。

### 3.3 SharedString（觀察）

- Static form（24 bytes）：`{ form: [0x18, 0, 0, 0, 0, 0, 0, 0], text: ptr, len }`。
- Runtime `SharedString::of`（`sub_14a7b9ef4` / `from_str` `0x14a7ba007`）使用 tag 25 + rc box。
- 我們的靜態文字使用 static form（buffer 需 `'static` / leaked），不要盲呼叫 `sub_14a127a50`（複雜 symbol/string resolver）。

---

## 4. Interactivity / Click / ElementId（觀察 + [REF]）

- 觀察 layout：`InteractivityLayout { blocks_hits: 0x4e7, group: 0x3b8, group_hover: 0x3d0 }`（oracle 輸出；舊參考為 `0x4df`，本版本是 `0x4e7`；上線前需以 live 確認）。
- Reference click 事實：
  - `element_group` 回傳 Div inner handle `[1]`（boxed `Interactivity` ptr）。
  - `ElementId` 在 `+0x390`（`0x28` bytes；第一個 byte `0xff` = none，`Name` tag 2 + SharedString at `+8`）。
  - Click listeners Vec 在 `+0x2e8`：`{cap, ptr, len}`，空時為 `[0, 8, 0]`；單一 listener entry `{Rc ptr, vtable}`（16 bytes）由 client allocator 配置（`rust_alloc(16,8)`）。
  - 自有 static `RcBox`：`{ strong: 1<<60, weak: 1, key }` + static vtable `{ drop=0, size=8, align=8, call_once, call_mut, call }`（三個 call slot 都指 `on_click`）。
  - Attach 條件與流程：只有當 element id 仍為 unset（第一個 byte `0xff`）且 listener vec 為空（`[0, 8, 0]`）時才附加；配置 16-byte buffer，寫 `[listener_rc_ptr, &VTABLE]`；把 id 的 `0x28` bytes 清零，寫入 `NAME`（tag 2）與 `SharedString` at `+8`；最後把 list 寫成 `[1, buffer, 1]`。任一步配置失敗或既有 id/listener 就保持原樣回傳 false。
  - `RcBox` 透過 callback 表（每個 key 一個 box，最多 `CALLBACKS = 4096` 個 key）長駐，永不釋放；client 的 Rc 計數永遠不會到 0，因此不會 drop/free 我們的 box。`data` 指向 box 的 key。
  - callback 簽章 `(data, event, window, app)`；`on_click` 讀 `*data` 作為 key，外層 `catch_unwind` 包覆 handler；`ClickEvent`：count at `+0`（有效 `1..=64`）、position `2×f32` at `+8`、modifiers 5 bytes at `+0x11`（`control, alt, shift, platform, function`，每個 byte `<= 1`）；Windows 是 count-first、position 第二。Reference 另有 `ROUTED_KEYS = 1<<40` 的路由表（`key >= 1<<40` 可交給其他 surface）；我方設定頁不需要，可忽略。
- 本版本尚未動態確認 click callback 路徑（見 §9）。

---

## 5. Switch row（觀察）

| Helper | RVA | 簽章 / 效果 |
|---|---|---|
| `switch_new` | `0x14de9be1b` | `(out_row 0x258, id_ptr rdx, id_len r8, checked_bool r9)`；呼叫點 `0x140102c50`: `rdx=lea literal`、`r8d=0x16`、`r9d=r15b`。輸出完整 0x258 row。 |
| `switch_label` | `0x149848c40` | `(out, row, &SharedString a3)`；寫 SharedString 到 `row+0x98`，複製 `0x1e8` prefix 到 `out`。 |
| `switch_desc` | `0x14d47f34d` | `(out, row, &SharedString a3)`；寫 SharedString 到 `row+0xb0`（176 = 22×8），複製 `0x1e8` prefix 到 `out`。 |
| `switch_on_change` | `0x14005ca88` | `(out, row)`；配置 16-byte RcBox `{strong:1, weak:1}`（透過 `0x1475653b0` → `alloc_or_oom 0x140001300`），寫 ptr 到 `row+0x240`、固定 vtable `0x153089838` 到 `row+0x248`，複製 `0x258` 到 `out`。`0x153089838 = [0, 0, 1, 0x140107060, 0x140107060, 0x140107060]`。**此函式被單型化為 zero-sized closure，忽略 r8/r9**，所以我們要自行寫入 static on_change Rc/vtable 到 `+0x240/+0x248`。 |
| `switch_into_any` / `switch_into_div` | `0x1400b0811` | `(out_any, row)`；以 `0x14a717920` 建 Div，複製 row `0x258`，呼叫 `0x14d4da928`，回傳 AnyElement。呼叫點 `0x140102e2a`: `rcx=[rbp+0x850]`、`rdx=[rbp+0x480]`。 |

- `RowLayout`（oracle 2.0.101652）：長度 `0x258`、`labelled` at `+0x1e8`、`on_change` at `+0x240`。
- `on_change` 是 `Option<Rc<dyn Fn(bool, &mut Window, &mut App)>>`（2 words at `+0x240`，先 Rc ptr 再 vtable ptr）；callback `(data, value, window, app)` 讀 `*data` 的 key，bool 取 `value & 0xff != 0`，外層以 `catch_unwind` 呼叫我們的 handler。
- **我方 switch 建構流程（[REF] 行為對照）**：
  1. `switch_new(row, id_ptr, id_len, on_bool)`；
  2. `switch_label(labelled, row, &SharedString)`，再把 `labelled[..0x1e8]` 複製回 `row[..0x1e8]`；
  3. 在 `row+0x240` 寫入 static `RcBox { strong: 1<<60, weak: 1, key }` 的位址，在 `row+0x248` 寫入 static vtable `{drop=0, size=8, align=8, call_once/ mut/ call = on_change}`；
  4. `switch_into_any(out_any, row)` 消耗 row，取得 32-byte `AnyElement`。
  - 每個 key 一個 box（最多 4096 個 key，與 click 共用相同模式）。
- 使用的 `div_new` / `div_flex` / `div_flex_col` / `div_into_any` RVAs：`0x14a717920` / `0x14a740e90` / `0x14a741230` / `0x14a7413f0`；相關 helper `0x14a5b35c0`、`0x14a0570a0`、`0x148f216d1`、`0x14ac258e0`、`0x14a5b3d20`、`0x1400cebc5`；memcpy `0x152bbf740`。
- 注意：`set-devmode` anchor page `0x14e15e763` 在此版本是 data-driven；switch ABI 應以 `system-start-minimized` builder 呼叫點為準。

---

## 6. Frames / notify / redraw（觀察 + [REF]）

- `frame_schedule` RVA `0x09100d30`；`app_notify` RVA `0x0a8f9b60`。
- `Context`（`cx`，`&mut Context`）layout：`CX_APP = 0`（app ptr）、`CX_ENTITY = 8`（entity u64 = `index | (version << 32)`；version = high u32 = `[cx+0xc]`）。
- `frames::entity_of(cx)`（[REF] 行為對照）：讀 `cx+8` 的 u64，要求 `entity >> 32 != 0`（slotmap key 的 version 不為 0）；否則 `None`。
- 頁面 hook 在 `SELECTION.shown` 成功時記錄目前 entity（`cx+8`），之後可用 `app_notify(app, index as u32, version as u32)` 觸發重繪（`app = word(cx)`）。
- Reference `frames` next-frame push 語意（[REF] + oracle）：
  - Oracle 輸出顯示 2.0.101652 的 `frame_schedule` 讀 `Window+0x3830`（`local/notes/phoecord-sigs-2.0.101652.txt`）；參考專案測試用 `0x3558`（0.1.0.2498）與 `0x3070`（0.1.0.2208），因此此 offset 隨版本不同，不能硬套。
  - 結構：Window `callbacks` 欄位存放 RcList 指標；RcList `borrow@+0x10`、`ptr@+0x20`、`len@+0x28`；entry 16 bytes `{data, vtable}`。
  - `Frames::push`：確認 `borrow == 0`；呼叫 `frame_schedule(window, entity)`（client 把 16-byte box `{word, 0}` 與其 vtable 推入）；讀回最後一項，驗證 `data` 第一 word == entity、vtable size == 0x10、align == 8、borrow == 0；把 client drop glue word 存起來，將 vtable 換成我方 `{drop=client_drop, size=0x10, align=8, call_once}`，其 `call_once(data, window, app)` 呼叫 `app_notify(app, entity low, entity high)`。
  - 我方若只需要 click/switch 後重繪，也可直接呼叫 `frames::notify(app, entity)` → `app_notify(app, index, version)`；動態 redraw 路徑尚未在本版本 live 驗證（見 §9）。

---

## 7. 上游 Vencord 設定設計（行為基準，GPL-3.0-or-later）

- `../Vencord/src/plugins/_core/settings.tsx`：透過 `.buildLayout().map` patch 注入 `Vencord Settings` 側欄段落；`buildEntry` 建 panel → category → custom layout；預設插在 `aboveNitro`（對應 `billing_section` 前，fallback index 2）。
- 預設項目（[REF 上游]）：Vencord（panel title `Vencord Settings`）、Plugins、Themes、Updater（`Vencord Updater`）、Cloud（`Vencord Cloud`）、Backup & Restore、Patch Helper，以及 customEntries；`useTitle: () => "Vencord Settings"`。
- Vencord 分頁：Support Project/Donations 卡片、Contributions 卡片、Quick Actions（Notification Log、Edit QuickCSS、Relaunch Discord、Open Settings Folder、View Source Code）與開關（Enable Custom CSS、Block Discord Analytics、Disable Background Optimization、nativeTitleBar、transparent、disableMinSize、winCtrlQ、enableReactDevtools）和平臺/通知區塊。
- Plugins 分頁：重啟/資訊卡片、搜尋/狀態/標籤篩選、favorites 優先且字母排序、每列兩張 `AddonCard`（啟用開關 + 齒輪/資訊按鈕）；`PluginModal` 顯示描述、標籤、作者、設定、favorite、GitHub/website 連結。
- Themes、Updater、Cloud、Backup & Restore、Patch Helper 在上游 `src/components/settings/tabs/` 各有對應 BaseTab 與頁面實作。
- **本專案在 Phoenix 的嵌入規劃（7 個分頁，8 個 wrapper）**：
  1. `Vencord`（主頁：上游 Vencord 分頁的 cards / quick actions / 開關子集）
  2. `Plugins`（35 個內建外掛的清單、搜尋/篩選/排序、啟用開關、設定/資訊）
  3. `Themes`（本地主題清單、啟用/停用、編輯器/CSS 檔案，接 `pv-core`）
  4. `Updater`（Phoenix 尚無等價更新服務時提供資訊頁/適用子集，並標註差異）
  5. `Cloud`（同上，資訊頁/適用子集）
  6. `Backup & Restore`（`sync` tab 對應功能之子集）
  7. `Patch Helper`（上游對應分頁之適用子集）
  - 每個分頁使用我方 wrapper vtable（`wrapper[1..7]`）；側欄位置依實際 Phoenix sidebar 結構調整，目前設計 append 到 client list 末端（reference 行為對照），並在程式碼/報告標註與上游 `aboveNitro` 的差異。
  - 本專案的 `pv-core` / `pv-plugins` 為設定寫回與外掛狀態來源（35 個內建外掛，`host_state()`、`save_config_to_env()`、`mark_theme_dirty()` 等既有 API）。

---

## 8. 目前實作狀態（截至本次更新，2026-12-19）

- **已提交並於 `local/` 複本 live 驗證**：
  - `crates/pv-loader/src/embedded/` 完整實作並接上 `lib.rs`（`net-active` 模式自動安裝，可設 `PV_NO_EMBEDDED_UI=1` 關閉）：
    - `memory.rs`（`VirtualQuery` 安全讀取 helpers）
    - `stub.rs`（`E8 rel32 90` call patch、12B/14B abs jmp、`alloc_near`、`list_call_entry`、`encode_developer_entry`、`encode_title_entry`）
    - `selection.rs`（`CARRIER = 17`、`VencordPage` 7 頁、`Selection`、`RowVtable` 驗證與 8 個 wrapper vtables）
    - `sidebar.rs`（`0x157393` list-call hook、donor/captures 驗證、divider/heading/page rows 追加）
    - `gpui.rs`（element builders、`holds_element`、click attach、`switch_row` / `switch_only`、`on_click_trampoline` / `on_switch_trampoline`、`notify_redraw`）
    - `pages.rs`（7 個 Vencord 分頁，對齊原版基礎布局與雙欄 `AddonCard` 網格，接 `host_state()` / `plugin_chain()` / `save_config_to_env()` / `mark_theme_dirty()`）
    - `section.rs`（`0x128bb8` detour、`0x0e07_0dcd` `DeveloperPage::render`、`0x08ea_3206` `settings_title` 保留左側 `開發人員` 標籤）
    - `style.rs`（`StyleRefinement` writer，all-or-nothing；先於 `div_flex`/`div_flex_col` 套用）
- **實際執行的檢查**（最新提交 `55e2bd1`）：
  - `cargo test --workspace --offline`：exit 0，**80 passed, 0 failed**（pv-core 6 + pv-inject 1 + pv-launcher 3 + pv-loader 19 + pv-plugins 47 + pv-proxy 4）。
  - `cargo build --release -p pv-loader --offline`：exit 0，已更新 `local/PhoenixVencord-Beta/pv_loader.dll`。
  - `local/phoenix-2.0.101652/Discord.exe` 實機驗證：全 7 頁渲染正常、左側 `開發人員` 標籤保留、頁內點擊觸發 `notify_redraw()` 即時重繪，無閃退。
- **尚未實作/驗證**：
  - 設定持久化檔案寫回閉環、`.theme.css` 實檔掃描/QuickCSS 讀寫、JSON Backup & Restore 實作（列為下一階段優先）。
  - 側邊欄位置移動（`aboveNitro`）、`Plugins` 搜尋輸入框（`element_input_*` ABI）與 Modal（UI 精修暫緩）。
- 現有安全機制：只允許 `local/` 複本動態測試、不碰正式安裝、不使用 `--logout`、不讀 `session.json`/`accounts.json`/token；日誌只寫 `%LOCALAPPDATA%\DiscordPhoenix\`；launch 腳本不含 `--start-minimized`。

---

## 9. 上線前未知 / 必驗清單

- `settings_visibility`、`settings_page_changed`、`page_select`、`settings_layer` 的確切 RVA。
- 我們分頁的 sidebar category heading constructor、divider/heading item kind 的其餘欄位與 icon ID（已觀察 kind 7 divider / kind 2 heading、`SharedString` at item+8；其餘待確認）。
- Click-to-select 路徑：`element_click`/`element_id` 都是函式中段，需確認可呼叫的 interactivity accessor/等價路徑；參考 `Clicks::attach` 直接寫 `ELEMENT_ID=0x390` 與 `CLICK_LISTENERS=0x2e8`，必須確認這兩個 accessor offset 在 2.0.101652 的正確存取方式並 live 驗證 callback 路徑。
- `settings_sidebar_push_growth 0x34f2f0` 的精確語意（只 reserve 還是也會更新 len / 失敗回傳 / 呼叫時機；reference 在 `push_grows` 模式只在 `len == cap` 時呼叫）。
- DivSlot 究竟是 0x88 還是 0x90、children 位於 DivSlot handle 還是 inner state 的層級確認（reference 使用 0x90 stack slot、children offset `+0x40`）。
- `StyleRefinement` solid background fill 的 space/kind 編碼（目前 `style.rs` 寫 kind 0 / space 0，需 live 視覺確認；unset 為 2）。
- `InteractivityLayout`：oracle 顯示 `blocks_hits=0x4e7`、`group=0x3b8`、`group_hover=0x3d0`；參考舊版用 `0x4df`。在實作 hit/click 前要對 2.0.101652 live 確認。
- 文字輸入/對話框（modal/input/dismiss/frames）能否用於 Phoenix；若不可用，fallback 到既有獨立 Win32 設定視窗（`Ctrl+Shift+V`）。
- Frames/redraw：`Window` next-frame callbacks offset 在 2.0.101652 oracle 為 `0x3830`（reference 不同版本用 `0x3558`/`0x3070`），需以本版本驗證；`Context` entity layout 與 `app_notify` 行為需 live 確認。
- 2.0.101652 的 `element_input_*`、`dismiss_build/register`、`layer_host_render` ABI 尚未完整驗證。
- 隔離複本是否已登入/是否會自動取得 OS keychain session 的根因（不可讀憑證；避免 `--logout`）。
- `ClientAccessGate` bypass 與 authenticated REST rewrite 的隔離測試需獨立測試帳號/VM；目前未驗證。
- Reference 專案標註部分嵌入機制（click/switch/redraw/sidebar hooks）未在 Phoenix 實際跑過；必須在 `local/` 複本上做 crash-free smoke test 後才能宣稱可用。
