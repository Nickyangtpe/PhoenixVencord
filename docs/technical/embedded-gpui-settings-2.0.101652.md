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

### 1.2 列表方法呼叫點與 detour 設計（觀察 + 設計）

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
  - Near stub（±0x70000000，以 0x10000 為步進、上下交替嘗試 `VirtualAlloc`）先存 `rax, rcx, rdx, r8, r9`、`sub rsp,0x20`，呼叫我們的 Rust hook（list ptr 在 `[rsp+0x70]`），還原暫存器，最後經原 CFG slot 分派：
    `mov r11,[0x1594b6e78]; jmp [r11]`（或用絕對位址 stub `FF 25 00 00 00 00 <abs64>`）。
  - Reference 掃描方式：在 ±0x70000000 內每 0x10000 嘗試配置，失敗就切換方向/位址。
- **列表擴充策略（設計）**：延伸原始列表 `[rbp+0x1990]`（持有 drop 所有權的 Vec），並在需要時同步暫存副本 `[rbp+0x8b0]`；
  避免只改暫存副本造成 dangling rows 或 leak。因為呼叫點位於 render 的 draw arena 中，元素建立必須在該 arena 內完成。
  - 追加內容順序（參考實作）：先 wrap/clear 所有 client-built rows，然後在列表**末端**依序 push：
    1. divider（item kind `7`）
    2. heading（item kind `2`，`SharedString` 在 `item+0x08`）
    3. 我們每個分頁的 page row。
  - **`push` 在 hook 內要自己實作**：若 `len == cap` 呼叫成長 helper `0x14034f2f0(list)`，然後 `memcpy(ptr + len*0xa8, item, 0xa8)`、`len++`。成長 helper 的確切回傳/配置語意仍列為上線前必驗（見 §8）。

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
| `+0x00` | tag/discriminant `u32`（page row 為 0） |
| `+0x08` | id `SharedString`（24 B） |
| `+0x20` | title `SharedString`（24 B） |
| `+0x50` | boxed captures ptr（0x60 bytes，`rust_alloc(0x60,8)`） |
| `+0x58` | vtable ptr |
| `+0xa0` | icon `u16` |
| `+0xa2` | selected `u8` |
| `+0xa3` | flag `u8` |

- Page-row vtable VA `0x1530bd410`（RVA `0x130bd410`）：
  `[0x1400714d0, 0x60, 0x8, 0x1403317e0, 0x140311530, 0x140311530]`
  - 欄位：`drop`、`size=0x60`、`align=8`、`call0`、`call1`、`call2`。
  - `drop 0x1400714d0`：呼叫 `0x141b9b090(rcx+0x40)` 後 tail-jump `0x140073204`。
  - `0x1403317e0`：呼叫 `0x140311530` 後 tail-jump drop。
  - `0x140311530`：click closure，使用 row at `rcx`，對 `rcx+0x38` 呼叫 `0x14a8fe950`。
- Logout row vtable VA `0x1530bd440`：`[0x1400084f0, 0x20, 0x8, 0x140331830, 0x140311d50, 0x140311d50]`。
- Logout-row helper `0x1402a0823`（呼叫點 `0x140157175`）：`out=[rbp+0x8b0]`、id ptr、`r8d=9`、`r9=&SharedString title [rbp+0xfb0]`，stack `[rsp+0x20]=word 0xa2`（icon 162）、`[rsp+0x28]=0`、`[rsp+0x30]=1`、`[rsp+0x38]=rbp`（captures）。
- 靜態/內建側欄 category 字串位址（VA）：`USER_SETTINGS_UTILITY_SECTION` (`0x15309ae23`, `0x155f611b8`, `0x157cb29b8`)、`USER_SETTINGS_EXPERIENCE_SECTION` (`0x15309ad90`, `0x155f61125`, `0x157ca5c38`)、`USER_SETTINGS_USER_SECTION` (`0x15309ad58`, `0x155f610ed`, `0x157c91b08`)。

### 1.4 Captures 與 clone（觀察）

- Captures layout（0x60 bytes，oracle 觀察）：
  - counted Arc pointers：`+0x08`、`+0x20`、`+0x28`
  - plain：`+0x10`、`+0x18`、`+0x30`
  - weak handle：`+0x38..+0x57`（32 bytes）
  - page byte：`+0x58`
- `settings_sidebar_clone_weak` **確認在 RVA `0x0a8d8bd0`（VA `0x14a8d8bd0`）**：
  - 反組譯行為：`movsd xmm0,[rdx]; mov rax,[rdx+8]; cmp rax,-1; je copy; lock inc [rax+8]; jle ud2; copy: movlps [rcx],xmm0; movups xmm0,[rdx+0x10]; movups [rcx+0x10],xmm0; mov [rcx+8],rax; mov rax,rcx; ret`。
  - 這是可行的 `(out_weak, weak_src)` ABI：複製 0x20-byte weak handle；若 refcount ptr 不等於 -1 則遞增 `[ptr+8]`，並複製 `[rdx+0x10..0x20]`。
- Reference `clone_counted` 語意（[REF]）：對 counted offsets `[0x08,0x20,0x28]` 讀取 Arc ptr，對 count `[ptr]` 執行 `fetch_add(1)`；複製 `layout.weak`（0x38 bytes）；再對 `to+0x38`/`from+0x38` 呼叫 `clone_weak`；最後把 page byte 設為 CARRIER。
- 本版本 `settings_sidebar_clone_context` 未命中（可能 render 自行 clone）。

### 1.5 選擇狀態與 wrapper vtable（[REF] + 設計）

- 我們的選擇狀態應鏡射 reference：
  - `page: AtomicU8`（0 = 未選）
  - `owner: AtomicUsize`（首次繪製該頁面的 settings view；0 表示尚未繪製）
  - `select(Some(page))`：儲存 page number 並清除 owner。
  - `shown(view, client_page)`：若 `page == 0` 直接回傳 `None`（不可清除）；只有當 `client_page == CARRIER` 且 owner CAS（0→view）或 owner 已等於 view 時才視為啟用；其餘情況呼叫 `select(None)` 並回傳 `None`。
  - 點擊我們的分頁 rows 設定 selection；點擊 client 的 rows 清除 selection。
- 側欄 row 的 vtable 會被替換成 wrapper：
  - Client rows 使用 `wrapper[0]`（PAGE=0，清除選擇）；我們自己的 page rows 使用 `wrapper[page.number]`。
  - 若 selection 為 `Some`，清除所有 client rows 的 selected byte（`+0xa2`）。
  - Wrapper vtable 形狀：`{ drop, size=0x60, align=8, call0, call1, call2 }`（9 個或依分頁數配置的靜態表）。
  - Forward 函式語意：`(data, window, app, fourth) -> usize`；三個 call slot 都先 `SELECTION.select(page)`（PAGE=0 清除），再 tail-call 儲存的 client call function。
  - Reference 會驗證 wrapper vtable：`drop != 0 && size == 0x60 && align == 8 && calls.iter().all(|c| *c != 0)`。
- **重要**：參考專案 `settings_sidebar.rs`/`settings_page.rs` 註明部分機制「Not run on Phoenix」；在本版本 2.0.101652 上尚未做動態驗證（見 §8）。

### 1.6 側欄列表驗證與 donor 規則（[REF] 行為對照）

- 列舉原始列表前先驗證（不可先寫入）：
  - `cap == 0 || ptr == 0 || ptr % 8 != 0 || len == 0 || len > cap || len > 512` 視為 NotAList。
  - 逐 row 檢查 kind `u32` at `item+0x00`：
    - kind `0`/`1` 直接視為 row；
    - kind `5` 為 boxed row：follow ptr at `item+0x50`。
  - 再檢查 row 的 vtable at `row+0x58` 是否等於 client row vtable `0x1530bd410`，captures ptr 在 `row+0x50`，page byte `captures+0x58 < 30`（CLIENT_PAGES），icon `u16` 在 `row+0xa0`。
  - `looks_like_captures`：tag u32 at `captures+0 <= 1`；counted pointers `+0x08/+0x20/+0x28` 非零且 `% 8 == 0`；weak handle 的 ptr at `captures+0x38+8` 非零且 `% 8 == 0`。
- 選 donor：第一個 captures 通過 `looks_like_captures` 的 client row；若沒有符合者則不擴充（fail-safe）。
- 分頁 icons 取自 client row 中符合 icon 優先清單者，否則用 donor icon。
- 建構 page row：clone donor captures（並把 copy 的 page byte `+0x58` 設為 **`CARRIER = 17`**），呼叫 row builder `0x2a0592` 後把 `item+0x58` 覆寫成 `&wrapper[page]`，再 push。

---

## 2. `settings_section` render hook

### 2.1 函式與參數（觀察）

- 函式：`sub_140128BB8`（RVA `0x00128bb8`）；反編譯 `local/notes/decomp_settings_section.txt`。
- 簽章：`_OWORD *__fastcall sub_140128BB8(out a1, self a2, a3, a4, a5, a6)`，6 個參數。
- Prologue 前 12 bytes：`55 41 57 41 56 41 55 41 54 56 57 53`（8 個 push），接著 `sub rsp,0x2a8; lea rbp,[rsp+0x80]; ...`
  - arg5 在 `[rbp+0x290]`（`[entry_rsp+0x28]`）= window
  - arg6 在 `[rbp+0x298]`（`[entry_rsp+0x30]`）= `&Context`（第一個 qword 為 app）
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

### 2.3 Hook 設計（觀察 + 設計）

- 在 `0x140128bb8` patch 12 bytes prologue 為絕對跳轉（`48 B8 imm64; FF E0`）到配置的 stub；trampoline = 複製前 12 bytes + `48 B8 imm64(orig+12); FF E0`。
- Reference Windows `settings_page.rs` 的 entry stub 流程：
  1. 保存 `rsi`, `rdi`（`settings_section` 呼叫約定中會被覆蓋的 callee-saved）；
  2. `sub rsp,0x48`；
  3. `rsi = rcx`、`rdi = rdx`，存 `[rsp+0x38] = r8`、`[rsp+0x40] = r9`；
  4. 呼叫 `on_section_enter`；
  5. 還原 `rcx, rdx, r8, r9`；把原本 stack args `[rsp+0x80]`、`[rsp+0x88]` 複製到 shadow space `[rsp+0x20]`、`[rsp+0x28]`；
  6. 呼叫 trampoline（原 12 bytes + 回到 `orig+12`）；
  7. 存回傳 `rax` 到 `[rsp+0x30]`；
  8. `rcx = rsi`（sret）、`rdx = rdi`（self）、`r8 = [rsp+0x80]`（window）、`r9 = [rsp+0x88]`（cx）；
  9. 呼叫 `on_section_post`；
  10. `rax = [rsp+0x30]`；`add rsp,0x48`；`pop rdi; pop rsi; ret`。
- 所有呼叫透過 `mov rax, imm64(target); call rax`（不依賴 ±2GB 相對距離）。
- Post-hook `on_section_post(sret, self_, window, cx)`：
  - `catch_unwind` 包覆；
  - 讀 `self_+0x614` 作為 client page byte；
  - `SELECTION.shown(self_, client_page)`；若為 `None` 直接 return（保留 client 元素）；
  - 若為 `Some(page)`：從 `cx` 記錄 entity（`index @ cx+8`、`version @ cx+0xc`；要求 version != 0），在目前 draw arena 內建構我方頁面的 `AnyElement`（32 bytes `[arena, data, vtable, zero]`），覆寫 `sret` 的 32 bytes。
  - Client 原元素留在 frame arena 未 drop（參考實作同樣不 drop，避免雙重釋放/arena 問題）。

### 2.4 子頁函式

- `sub_140128B13(a1:a2, a2:page_byte, a3:v9)` 是 `settings_section` 內使用的 per-page sub-render；各頁會建構 switch rows；目前尚未定位/解析（見 §8）。

---

## 3. GPUI element builders 與 layout（觀察）

| Helper | RVA | 簽章 / 效果 |
|---|---|---|
| `element_div` | `0x0a717920`（`sub_14A717920`） | `rcx=out DivSlot`、`rdx=&Location { file:*const u8, file_len:usize, line:u32, column:u32 }`。寫入 `a1[0]=arena_tag/0`、`a1[1]=inner`（配置 1264-byte 並複製預設 0x4f0 bytes 狀態）、`a1[2]=a1[4]=a1[6]=0`、`a1[16]=0`。 |
| `element_into_any` | `0x0a7413f0` thunk → `0x14a604a30` | `rcx=out AnyElement (32B)`、`rdx=&Div (0x88)`。複製 0x88 到 arena closure temp 0x90，輸出 `{arena_ptr, data_ptr, vtable=&off_15681E5D0, 0}`。 |
| `element_push_child` | `0x0a65bf20` | `rcx=&children`（DivSlot+0x40）、`rdx=&AnyElement(32B)`。inline SmallVec 2 entries ×32B 佔 `+0x40..+0x78`；word `+0x80` = inline len（`<3`）或 spilled capacity；spilled: `+0x40`=heap ptr, `+0x48`=len, `+0x80`=cap；grows via `sub_14A6E6390`。 |
| `element_style` | `0x0a72dc70` | `rcx=DivSlot`；回傳 `*(handle[1]+0x410)`（`&mut StyleRefinement`，0x280B）。Assert `*handle != 0 && byte[*handle+0x10]==0`。 |
| `element_style_default/element_layout` | `0x0a978da0` | `rcx=&StyleRefinement`；初始化預設值。 |
| `element_group` | `0x0a72e8c0` | `rcx=DivSlot`；回傳 `handle[1]`（Div inner handle / boxed Interactivity ptr）。 |
| `element_text` | `0x0a604820` | `rcx=out AnyElement`、`rdx=&SharedString`；vtable `off_15681E590`；first byte `<0x19`/非 `0xff` 視為 static；static SharedString 安全。 |
| `empty_element` | `0x14935d160` → `0x14a6046a0` | `rcx=out AnyElement`；vtable `off_15681E550`，size `0x38`。 |
| `element_click` | `0x0a6bdd3f`（位於 `0x14a6bd180` 內） | **非**可直接呼叫的 entry。 |
| `element_id` | `0x0a6b7634`（位於 `0x14a6b75d0` 內） | **非**可直接呼叫的 entry。 |
| `element_input_*` | `bar 0x093fe600`、`into_any 0x0a9775a30`、`value 0x0a0e60d0`、`read 0x051dc738`、`new 0x100b12c6` | ABI 尚未完整驗證。 |
| `element_dismiss_build` | `0x000a7202`（fn `0x1400a7202`） | 待確認。 |
| `element_dismiss_register` | `0x0a372e00` | 待確認。 |
| `layer_host_render` | `0x07a9598f` | 待確認。 |

### 3.1 DivSlot / children layout（觀察）

- `element_div` 實際輸出 handle 0x88 bytes（參考 DivSlot 0x90；採觀察到的 0x88）。
- `CHILDREN = 0x40`；inline 2 entries（每個 32 bytes）佔 `+0x40..+0x78`；word `+0x80` = inline len（`<3`）或 spilled capacity。
- Spilled：`+0x40`=heap ptr、`+0x48`=len、`+0x80`=cap。
- Inner state 在 `handle[1]`（1264 bytes），style 在 `inner+0x410`；children 在 `inner+0x40`（待與 DivSlot 層確認，見 §8）。
- TLS arena flag：`element_div` 內 TLS index VA `0x14a727480`；`gs:[0x58] + idx*8` 取得 TLS，byte `[tls+0x2d28]` 為 arena flag。`element_div` 寫 DivSlot 0x88：`[out]=arena_or_0`、`[out+8]=inner(0x4f0)`、`[out+0x80]=0`、`[+0x10,+0x20,+0x30]=0`。
- `element_into_any`（`0x14a604a30`）複製 0x88 後檢查 `[tls+0x2d28]`；為 0 時呼叫 panic `0x152e18a20`。因此 element 建構必須發生在 active draw arena 內。
- `element_style` 驗證：若 `handle[0] != 0 && byte[handle[0]+0x10] == 0` 則 panic；回傳 `*(handle[1]+0x410)`。
- `element_group`：同上 assert，回傳 `handle[1]`。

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
| `BACKGROUND` | `0x150` | 區塊長 `0x48`；`kind u32` @ `0x150`（0=solid）；space `u32` @ `0x154`（unset `NO_BACKGROUND=2`）；Hsla @ `0x158`（4×f32） |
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
- **`Style::write` 採 all-or-nothing（[REF] 行為，本機依欄位表獨立實作）**：先收集要寫的欄位，檢查每個目標欄位的 unset tag 仍等於其預設未設定值；只要有一個已被設定，就不寫入任何 byte 並回傳 false；全部通過才寫入並回傳 true。

### 3.3 SharedString（觀察）

- Static form（24 bytes）：`{ form: [0x18, 0, 0, 0, 0, 0, 0, 0], text: ptr, len }`。
- Runtime `SharedString::of`（`sub_14a7b9ef4` / `from_str` `0x14a7ba007`）使用 tag 25 + rc box。
- 我們的靜態文字使用 static form（buffer 需 `'static` / leaked），不要盲呼叫 `sub_14a127a50`（複雜 symbol/string resolver）。

---

## 4. Interactivity / Click / ElementId（觀察 + [REF]）

- 觀察 layout：`InteractivityLayout { blocks_hits: 0x4e7, group: 0x3b8, group_hover: 0x3d0 }`（舊參考為 `0x4df`，本版本是 `0x4e7`）。
- Reference click 事實：
  - `element_group` 回傳 Div inner handle `[1]`（boxed `Interactivity` ptr）。
  - `ElementId` 在 `+0x390`（`0x28` bytes；第一個 byte `0xff` = none，`Name` tag 2 + SharedString at `+8`）。
  - Click listeners Vec 在 `+0x2e8`：`{cap, ptr, len}`，空時為 `[0, 8, 0]`；單一 listener entry `{Rc ptr, vtable}`（16 bytes）由 client allocator 配置。
  - 自有 static `RcBox`：`{ strong: 1<<60, weak: 1, key }` + static vtable `{ drop=0, size=8, align=8, call_once, call_mut, call }`。
  - callback 簽章 `(data, event, window, app)`；`ClickEvent`：count at `+0`（有效 `1..=64`）、position `2×f32` at `+8`、modifiers 5 bytes at `+0x11`（ctrl, alt, shift, platform, function，byte <=1）。
  - 附加 click 的條件：element id 仍為 unset（`0xff`）且 listener vec 為空（`[0,8,0]`）。
  - listener 配置使用 `rust_alloc`（`0x75653b0`），`data = rc+16` 指向 key。
- 本版本尚未動態確認 click callback 路徑（見 §8）。

---

## 5. Switch row（觀察）

| Helper | RVA | 簽章 / 效果 |
|---|---|---|
| `switch_new` | `0x14de9be1b` | `(out_row 0x258, id_ptr rdx, id_len r8, checked_bool r9)`；呼叫點 `0x140102c50`: `rdx=lea literal`、`r8d=0x16`、`r9d=r15b`。 |
| `switch_label` | `0x149848c40` | `(out, row, &SharedString a3)`；寫 SharedString 到 `row+0x98`，複製 `0x1e8` prefix 到 `out`。 |
| `switch_desc` | `0x14d47f34d` | `(out, row, &SharedString a3)`；寫 SharedString 到 `row+0xb0`（176 = 22×8），複製 `0x1e8` prefix。 |
| `switch_on_change` | `0x14005ca88` | `(out, row)`；配置 16-byte RcBox `{strong:1, weak:1}`（透過 `0x1475653b0` → `alloc_or_oom 0x140001300`），寫 ptr 到 `row+0x240`、固定 vtable `0x153089838` 到 `row+0x248`，複製 `0x258` 到 `out`。`0x153089838 = [0, 0, 1, 0x140107060, 0x140107060, 0x140107060]`。**此函式被單型化為 zero-sized closure，忽略 r8/r9**；所以我們要自行寫入 static on_change Rc/vtable 到 `+0x240/+0x248`。 |
| `switch_into_any` / `switch_into_div` | `0x1400b0811` | `(out_any, row)`；以 `0x14a717920` 建 Div，複製 row `0x258`，呼叫 `0x14d4da928`，回傳 AnyElement。呼叫點 `0x140102e2a`: `rcx=[rbp+0x850]`、`rdx=[rbp+0x480]`。 |

- `RowLayout`（oracle 2.0.101652）：長度 `0x258`、`labelled` at `+0x1e8`、`on_change` at `+0x240`。
- `on_change` 是 `Option<Rc<dyn Fn(bool, &mut Window, &mut App)>>`（2 words at `+0x240`）；callback `(data, value, window, app)` 讀 `*data` 的 key，bool 取 `value & 0xff`。
- `0x140107060` 是 client on_change call target（`switch_on_change` vtable 的 call slot），但 func_bounds 非獨立函式（thunk/inner entry），不可直接呼叫。
- 使用的 `div_new` / `div_flex` / `div_flex_col` / `div_into_any` RVAs：`0x14a717920` / `0x14a740e90` / `0x14a741230` / `0x14a7413f0`；相關 helper `0x14a5b35c0`、`0x14a0570a0`、`0x148f216d1`、`0x14ac258e0`、`0x14a5b3d20`、`0x1400cebc5`；memcpy `0x152bbf740`。
- 注意：`set-devmode` anchor page `0x14e15e763` 在此版本是 data-driven；switch ABI 應以 `system-start-minimized` builder 呼叫點為準。

---

## 6. Frames / notify / redraw（觀察 + [REF]）

- `frame_schedule` RVA `0x09100d30`；`app_notify` RVA `0x0a8f9b60`。
- `Context`（`cx`，`&mut Context`）layout：`CX_APP = 0`（app ptr）、`CX_ENTITY = 8`（entity u64 = `index | (version << 32)`；version = high u32 = `[cx+0xc]`）。
- 頁面 hook 記錄目前 entity（`cx+8` / `cx+0xc`，要求 version != 0），之後可用 `app_notify(app, index as u32, version as u32)` 觸發重繪。
- Reference `frames` next-frame push 語意（[REF]）：
  - Window callbacks list ptr 在 `Window+0x3830`；RcBox `borrow@+0x10`、`ptr@+0x20`、`len@+0x28`；entry 16 bytes `{data, vtable}`。
  - `frame_schedule(window, word)` push 16-byte box `{word, u32}`，把 vtable 換成自有 `{drop copied from client vtable, size=0x10, align=8, call_once}`；`call_once(data, window, app)` 呼叫 `app_notify(app, id low, id high)`。
- 直接 notify 路徑 `frames::notify(app, entity)` 已具備；動態 redraw 行為仍待 live 驗證。

---

## 7. 上游 Vencord 設定設計（行為基準，GPL-3.0-or-later）

- `../Vencord/src/plugins/_core/settings.tsx`：透過 `.buildLayout().map` patch 注入 `Vencord Settings` 側欄段落；`buildEntry` 建 panel → category → custom layout；預設插在 `aboveNitro`（`billing_section` 前，fallback index 2）。
- 預設項目：Vencord（panel title `Vencord Settings`）、Plugins、Themes、Updater（`Vencord Updater`）、Cloud（`Vencord Cloud`）、Backup & Restore、Patch Helper，以及 customEntries。
- Vencord 分頁：Support Project/Donations 卡片、Contributions 卡片、Quick Actions（Notification Log、Edit QuickCSS、Relaunch Discord、Open Settings Folder、View Source Code）與開關（Enable Custom CSS、Block Discord Analytics、Disable Background Optimization、nativeTitleBar、transparent、disableMinSize、winCtrlQ、enableReactDevtools）與平臺/通知區塊。
- Plugins 分頁：重啟/資訊卡片、搜尋/狀態/標籤篩選、favorites 優先且字母排序、每列兩張 `AddonCard`（啟用開關 + 齒輪/資訊按鈕）；`PluginModal` 顯示描述、標籤、作者、設定、favorite、GitHub/website 連結。
- 其他分頁（Themes、Updater、Cloud、Backup & Restore、Patch Helper）在上游皆有對應 UI。
- 本專案在 Phoenix 的適用子集須依實際可用能力調整（例如 Updater/Cloud 尚無 Phoenix 等價機制時以資訊頁呈現），差異會標註在程式碼與 README。

---

## 8. 目前實作狀態（截至本次更新）

- 已建立 `crates/pv-loader/src/embedded/style.rs`（StyleRefinement 欄位 writer + 4 個單元測試），並已修正初版編譯錯誤；`cargo test -p pv-loader --offline` 實際結果：**6 passed, 0 failed**（含 style 的 4 個測試與 detour 的 2 個測試）。
  - 修正點：`pixels_field` 改為依欄位區分 unset tag（padding/gap = `u32::MAX`；border widths / radii / font size = `NO_ABSOLUTE = 2`），移除 dead code / 非法 cast，測試改為比較 `Hsla::rgb` 實際分量。
- 已新增 `crates/pv-loader/src/embedded.rs` 模組外殼（`pub mod style;`），並在 `lib.rs` 宣告 `mod embedded;`；其餘 hook 實作尚未加入。
- `crates/pv-loader/src/embedded.rs`（hook 安裝、stub 編碼、selection、頁面 builder、click/switch 串接）尚未建立；只完成了 style writer 子模組。
- 尚未在任何 Phoenix 行程上動態驗證嵌入設定（sidebar rows、頁面替換、點擊、switch、redraw）。
- 預定模組結構：
  - `crates/pv-loader/src/embedded.rs`（或 `embedded/mod.rs`）：安裝與 hook、stub bytes builders、VirtualAlloc near allocator、side bar list hook、wrapper vtables、settings_section detour/trampoline/post-hook、頁面 builder（Vencord welcome / Plugins / Themes / info pages）、click/switch handler（接 `pv-core`/`pv-plugins` 設定，`host_state()`、`save_config_to_env()`、redraw）。
  - `crates/pv-loader/src/embedded/style.rs`：StyleRefinement writer。
  - 單元測試覆蓋：call patch 編碼 `[E8 rel32 90]`、abs jmp `48 B8 imm64 FF E0`、stub bytes、selection 語意、captures 驗證、style writer。
- 現有安全機制：only `local/` copy 動態測試、不碰正式安裝、不使用 `--logout`、不讀 `session.json`/`accounts.json`/token；日誌只寫 `%LOCALAPPDATA%\DiscordPhoenix\`；launch 腳本不含 `--start-minimized`。

---

## 9. 上線前未知 / 必驗清單

- `settings_visibility`、`settings_page_changed`、`page_select`、`settings_layer` 的確切 RVA。
- 我們分頁的 sidebar category heading constructor、divider/heading item kind（已觀察 kind 7 divider / kind 2 heading，但其餘欄位與 icon ID 待確認）。
- Click-to-select 路徑：`element_click`/`element_id` 都是函式中段，需確認可呼叫的等價路徑或直接以觀察到的 interactivity layout 配置 listener；live callback 未驗證。
- `settings_sidebar_push_growth 0x34f2f0` 的精確語意（只 reserve 還是也會更新 len / 失敗行為）。
- DivSlot 究竟是 0x88 還是 0x90、children 位於 DivSlot handle 還是 inner state 的層級確認。
- `StyleRefinement` background solid fill 的 space/kind 編碼（目前依 style.rs 實作，需對照 live 視覺確認）。
- 文字輸入/對話框（modal/input/dismiss/frames）可否用於 Phoenix；不可用時 fallback 到既有獨立 Win32 設定視窗（`Ctrl+Shift+V`）。
- 隔離複本是否已登入/是否會自動取得 OS keychain session 的根因（不可讀憑證；避免 `--logout`）。
- Reference 專案標註部分嵌入機制未在 Phoenix 實際跑過；必須在 `local/` 複本上做 crash-free smoke test 後才能宣稱可用。
