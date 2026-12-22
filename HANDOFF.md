# HANDOFF.md — PhoenixVencord 交接報告

> 本檔只保留**目前狀態、仍需要的資源、未驗證假設與下一步**。已完成且被取代的歷史已歸檔到
> `local/notes/handoff-archive-2026-12-21.md`（`local/` 不進 git）。每次完成一個小階段就更新
> `## 目前進行中`，並同步修剪 `TODO.md`。

最後更新：2026-12-23

## 目前進行中（MCP UI / 設定整合與嵌入式 AccessKit Beta）

- **Phase 3 — 還原 `MessageLogger` 右鍵項目並修復閃退（2026-12-22 ~ 2026-12-23，Build #86，核心崩潰已修復並通過實機驗證）**：
  - **實機驗證通過（Build #86，2026-12-23）**：
    - 隔離複本 `local/phoenix-iso-test/Discord.exe`（`2.0.101989`）手動實機右鍵訊息成功開啟選單，畫面完整顯示 `Toggle Deleted Highlight`、`View Edit History`、`Clear Message History`。
    - `local/iso-bundle/pv-loader.log` 連續多次 `[ctx] menu labels=12 kind=Message injected=3`，**0 筆 `[crash-veh]` / `[crash-panic]`**。
    - **Build #87 已移除左右 `"A"` 佔位符號（2026-12-23，實機截圖驗證通過）**：
      - 反編譯 `sub_14A9FBAE0`（`local/notes/decompiled_a9fbae0.c`）確認 `item + 0x1f8..+0x200`（`props + 472..480`）為 `Option<Icon>`（`u16` / `u32`），預設值為 `-1`（`0xFFFF` = `None`）；清零成 `0` 會被當成 `Icon(0)`（`'A'` 字形）。
      - 已於 `crates/pv-loader/src/embedded/context_menu.rs` 設定 `*(dest.add(0x1f8) as *mut u64) = u64::MAX;`（並補單元測試斷言），`cargo test -p pv-loader --offline -- --test-threads=1` **93 passed**、`cargo build --release` `4,279,808` bytes 已同步至 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`；實機截圖確認左右 `'A'` 皆已消失且日誌 0 `[crash-veh]`。
    - **待選做對齊原版 Vencord**：為 `Toggle Deleted Highlight`（眼/隱藏）與 `Clear Message History`（歷史箭頭）對應填入原生左側 `Icon` 索引並對齊文字縮排，以及實測點擊三項目的實際功能。
  - **根因與修復摘要（詳見 `docs/technical/message-logger-native-ui-2.0.101989.md`）**：
    - 透過 `.cargo/config.toml` 加入 `-C control-flow-guard=y`（`DllCharacteristics = 0x4160`，`GuardCFFunctionCount = 923`），解決原生 `call __guard_dispatch_icall_fptr` 呼叫 `pv_loader.dll` callback 時的 CFG 違規。
    - 以無 `.i64` headless `idat.exe`（`Discord-original.exe` SHA-256 `12419bc30b7ed74ed5d02dbbf6da0a9ae6df7266c8d2153a9c93f461b2737085`）反編譯 `open_context_menu`、`transform_items_633772a`、`sub_148BCEDAC`（`drop_props`）與 `sub_148D4D1DC`（`render_props`），產出於 `local/notes/decompiled_context_menu_cpp.c`、`local/notes/decompiled_crash_344e.c`、`local/notes/decompiled_render_props.c`。
    - `crates/pv-loader/src/embedded/context_menu.rs` 改用零借用指標的 `write_bytes(dest, 0, item_size)` + 完整 `None` sentinel（`+0x20 = -2i64`、`+0x88 = 2`、`+0xa8 = 0xff`、`+0xe0/+0xf8/+0x110/+0x128/+0x140/+0x158/+0x178 = 0xff`）、`tag = 2`、`slot_kind = 0`、6-slot vtable（`size=16, align=8`）、靜態 `SharedString`（`+0xb0`）與 inline `element_id`（`+0xc8`）。
    - **已驗證**：`cargo test -p pv-loader --offline -- --test-threads=1`（**93 passed, 0 failed**）、`cargo build --release -p pv-loader --offline`（`4,279,808` bytes），已同步 `local/PhoenixVencord-Beta/pv_loader.dll` 與 `local/iso-bundle/pv_loader.dll`。
  - **下一步**：
    1. 依 `local/notes/decompiled_render_props.c` 排查右鍵注入項目左右 `"A"` 佔位符號並優化樣式，實測點擊各項目的實際功能。
    2. 檢查並修正先前 ABI 稽核記錄的 `hover_bar_detour`（`cap < 2` 不寫 `+0xb8`）與 `open_context_menu_detour` sret 回傳值。

- **Phase 3 — Build #81 實機崩潰紀錄分析、ABI 稽核與 18GB 記憶體排查（2026-12-22，進行中）**：
  - **觀察（`pid=4216` 首次完整崩潰紀錄）**：`regs=[rax=0xa45b rcx=0xac875f2a00 rdx=0x207d9dc34b0 rbx=0xac875f2b38 rsp=0xac875f29d8 rbp=0xac875f2ae0]`、`target=0x7df56e010290`、`stk=[+0x0:Discord-original.exe+0x6405314 +0x50:+0x632b612 +0x60:+0x14942ff0 +0x80:+0x6329af1 +0x130:+0x17233300]`。
    - 呼叫鏈：`0x6329a1e`（`discord_desktop_workspace::workspace::Workspace`）→ `0x632b5da`（`call [vtable+0x28]`）→ `0x64052e0`（closure `call` thunk）→ `0x640530e` `call __guard_dispatch_icall_fptr` → 崩潰；**`rax=0xa45b` 為垃圾函式指標**（`[inner_vtable+0x28]` 內容無效），且**未到達** `open_context_menu`（`0x633bf23`，無 `[ctx]` 紀錄），該行程也無任何 `[ml-ui]` 事件紀錄。
  - **觀察（ABI 稽核，`local/notes/abi-audit-frames.txt`；以 `.pdata` 函式邊界 + Capstone 有界反組譯量測堆疊參數槽）**：
    - `message_content` `0x7dce4ed`：**14 個參數**（最高堆疊參數 `rsp0+0x70`）→ 本 loader 宣告 14 個 ✅（有寫 `[rcx]`，即 sret）。
    - `message_row_render` `0xdf31426`：**11 個參數**（`rsp0+0x58`）→ 宣告 11 個 ✅（sret）。
    - `body_colors_build` `0x7f7c7cd`：**8 個參數**（`rsp0+0x40`）→ 宣告 8 個 ✅（sret）。
    - `message_inner_layout` `0x7e62255`：2 個參數 ✅（`rcx=sret Div`、`rdx=args ptr`）。
    - `hover_bar_2` `0x7e651b1`：2 個參數 ✅（`rcx=sret Div`、`rdx=args ptr`；`[rdx]` 指向 `u8 == 1` 旗標、`[rdx+0x28]` 為訊息物件）。
    - `open_context_menu` `0x633bf23`：**`rcx=sret`，函式尾 `mov rax, rsi`（回傳 sret 指標）**；本 loader `open_context_menu_detour` 宣告 `-> ()` 並丟棄回傳值 ❌（待修）。
  - **觀察（`DivInner.children` Vec 佈局，反組譯 `vec_push_any` `0xae2e1a0`）**：元素資料／內聯儲存在 `vec+0x00`（32 bytes `AnyElement`）、`len` 在 `vec+0x08`（**僅 `cap >= 2` 時有效**）、`cap` 在 `vec+0x20`；`cap == 0` 時 push 直接把元素寫在 `vec+0x00..0x20` 並令 `cap = 1`（**不維護 len**）；`cap == 1` 再 push 走 grow 路徑搬上 heap。
    - **推論（崩潰與記憶體損壞根因）**：`hover_bar_detour` 無條件寫 `[div_inner+0xb8] = 0`。若該 hover bar 只有 1 個子元素（`cap == 1` 內聯儲存），`+0xb8` 正是內聯元素資料本體 → 被清零破壞 → 後續 push 把損壞的 `AnyElement` 搬上 heap → 渲染／丟棄時對垃圾 vtable 發 indirect call → 符合 CFG `LdrpDispatchUserCallTarget` 的 `rax=0xa45b` 崩潰。
  - **推論（18GB RAM）**：待驗證。除了上述內聯破壞，`hover_bar_detour` 在 `cap >= 2` 時把 `len` 歸零會遺棄原生子元素；`SharedString::from_owned` 以 `Box::leak` 永久洩漏（每次重建按鈕/文字都漏）；需以記憶體 telemetry 實測定位。
  - **待辦**：修正 `hover_bar_detour` 依 `cap` 判斷（`cap < 2` 不得寫 `+0xb8`）；`open_context_menu_detour` 回傳 sret；`veh_crash_logger` 補 `rsi/rdi/r8..r15` 與 `[rdi]`/`[rdi+8]`／vtable 前 8 qwords；加入週期性記憶體 telemetry（`K32GetProcessMemoryInfo` 的 WorkingSetSize/PrivateUsage + 各 hook 計數）以定位「吃超過 18GB RAM」。

- **Phase 3 — 本機安裝版閃退日誌分析與修復（2026-12-22，Build #80 產物 `4,278,784` bytes）**：
  - **已檢查本機安裝版日誌（唯讀）**：`%LOCALAPPDATA%\PhoenixVencord\pv-loader.log`（原 `Build #79`）共記錄 **5 次 `[crash-veh]`**：
    1. **兩次於 `pv_loader.dll` RVA `0x230a9f`**（`pid=3236`、`pid=11260`，`0xc0000005 op=0 target=0x20000000002`）：
       - **觀察（根因已確認）**：反組譯 `pv_loader.dll` 確認 `0x230a40..0x230c49` 為 `std::str::from_utf8`（`0x230a9f: movzx ebx, byte ptr [rdx + rcx]`）。`crates/pv-loader/src/lib.rs` 中 `try_read_rust_string()`、`try_read_bytes_slice()` 僅檢查 `looks_like_user_ptr(ptr)`（`0x10000..=0x7FFF_FFFF_FFFF`），**未先呼叫 `memory_range_accessible(ptr, len, false)`**，導致非指標數值 `0x20000000002` 通過檢查後在 `from_utf8` 崩潰。
       - **已修復（Build #80）**：`try_read_rust_string()`、`try_read_bytes_slice()`、`observe_http_send()`（`req_ptr + 0x78` / `0xf8`）與 `observe_gateway_inflate()` 已補齊 `memory_range_accessible(..., false)` 檢查。
    2. **四次於 `mod=unknown addr=0x7ffb0f27c051`**（`pid=4624`、`pid=22040`、`pid=12448`、`pid=25604`）：
       - **觀察（關鍵突破，2026-12-22）**：
         - Build #80 成功消除了 `pv_loader.dll+0x230a9f` 閃退，並透過 `mem=[base=0x7ffb0f27c000 alloc=0x7ffb0f010000 size=0x1000 prot=0x20 type=0x1000000]` 與 `K32GetMappedFileNameW` + 跨行程讀取 CFG-enabled `cmd.exe` 的 `ntdll+0x26c040` **確認 `0x7ffb0f27c040..0x7ffb0f27c087` 就是 Windows CFG（`ntdll!LdrpDispatchUserCallTarget`）**：
           - `0x7ffb0f27c040: movabs r11, 0x7df56e010000`（CFG bitmap base）
           - `0x7ffb0f27c04a: mov r10, rax` / `shr r10, 9`
           - `0x7ffb0f27c051: mov r11, qword ptr [r11 + r10*8]`（崩潰點）
         - 意即某處間接呼叫（`call __guard_dispatch_icall_fptr`）傳入了無效的函式指標 `RAX`：`RAX == 0` 時讀取 `[0x7df56e010000]` 崩潰（`pid=12448`）；`RAX` 為垃圾/已釋放/負值指標時讀取越界位址觸發 #GP `target=0xffffffffffffffff`（`pid=4624/22040/25604`）。
         - 因 `LdrpDispatchUserCallTarget` 位於 `ntdll` `.pdata` 之外，Windows `RtlCaptureStackBackTrace` 在 `0x7ffb0f27c051` 處無法往下展開，必須直接讀取 `CONTEXT->Rsp`（`[rsp]` 為間接呼叫者返回位址）與 `CONTEXT->Rax`。
       - **已實作診斷強化（Build #81，產物 `4,282,368` bytes，SHA-256 `4EC5C18BA0EE889B76A16E96A951DFDC381753385EFB2CDBB62F509B95591992`）**：`veh_crash_logger()`（`crates/pv-loader/src/lib.rs`）已新增 `regs=[rax=... rcx=... rdx=... rbx=... rsp=... rbp=...]` 與 `stk=[+0x..:mod+rva ...]` 堆疊掃描（掃描 `[rsp..rsp+0x140]` 中屬於已載入模組的返回位址），可在下一次觸發時直接精準抓出呼叫 `LdrpDispatchUserCallTarget` 的函式與無效 `RAX` 值。
       - **已驗證（Build #81）**：`cargo test -p pv-loader --offline -- --test-threads=1`（92/92 passed）、`cargo build --release -p pv-loader --offline`（`4,282,368` bytes，已同步至 `local/PhoenixVencord-Beta/pv_loader.dll` 與 `local/iso-bundle/pv_loader.dll`）、隔離複本 `local/phoenix-iso-test/Discord.exe` 注入測試通過（0 crash）。
       - **下一步**：更新本機安裝版為 Build #81 後重開觸發一次，查看 `%LOCALAPPDATA%\PhoenixVencord\pv-loader.log` 新紀錄的 `regs=[...]` 與 `stk=[...]`，即可直接鎖定間接呼叫來源並修復。
  - **已驗證（Build #80）**：
    - `cargo test -p pv-loader --offline -- --test-threads=1`：**92 passed, 0 failed**。
    - `cargo build --release -p pv-loader --offline`：**成功**，已同步覆蓋 `local/PhoenixVencord-Beta/pv_loader.dll` 與 `local/iso-bundle/pv_loader.dll`（`4,278,784` bytes）。
    - **隔離複本啟動驗證**（`local/phoenix-iso-test/Discord.exe`，`2.0.101989`）：`pv-inject.exe` 注入 `pid=23520` 成功，14/14 hooks 與 5 個 `message_logger_ui` hooks 安裝成功、0 筆 `[crash-veh]`/`[crash-panic]`，測試後已關閉隔離複本（`iso_remaining=0`）。
  - **下一步**：請使用者更新／重開本機安裝版測試是否仍有閃退；若仍有 `0x7ffb0f27c051`，直接查看 `%LOCALAPPDATA%\PhoenixVencord\pv-loader.log` 新紀錄的 `mem=[...]` 與 `bt=[...]` 即可立即定位。

- **Phase 3 — `MessageLogger` 1:1 原版還原實作與建置（2026-12-22，Build #79 產物 `4,273,664` bytes）**：
  - **已實作 4 項截圖差異修復**：
    1. **右鍵選單目標與過濾 (`crates/pv-loader/src/embedded/context_menu.rs`)**：透過 `last_hovered_message_id()` 填入 `ContextMenuTarget.id`；在已刪除訊息移除 `buttonsToRemove`（EN + 繁體中文：回覆/轉寄/編輯/釘選/表情符號/討論串/標示為未讀）；依 `is_deleted`/`has_edits`/`has_history` 過濾 `ml-toggle-style`/`ml-view-history`/`ml-remove-history`。
    2. **刪除訊息正文與時間戳變紅 (`crates/pv-loader/src/embedded/message_logger_ui.rs`)**：新增 `message_content_detour`（`0x07dc_e4ed`，`[rcx+0x568]` 讀 `msg_id`），在呼叫原函式前暫時染紅 `[ctx+0xd1c]`、`[ctx+0xd38]`（時間戳）、`[ctx+0xd54]` 並於返回後還原。
    3. **行內編輯位置與點擊 `HistoryModal`**：新增 `message_inner_layout_detour`（`0x07e6_2255`），透過 `div_mut` (`0x0b01_ece0`) 與 `vec_push_any` (`0x0ae2_e1a0`) 將可點擊行內編輯列插入 `DivInner + 0xb0` 的 `content` 之前（即使用者名稱/頭像下方、目前內容上方），改用原生樣式 `(已編輯)` 標籤（移除自寫 `(edited HH:MM)`），點擊透過 `KEY_ML_EDIT_HISTORY_BASE` (`5900..5963`) 開啟 `build_history_modal()`。
    4. **已刪除訊息 hover 互動列**：新增 `hover_bar_detour`（`0x07e6_51b1`），在已刪除訊息上清空原有 `DivInner + 0xb8` 按鈕並只保留可點擊的 `Clear history` 按鈕（`KEY_ML_HOVER_CLEAR_BASE` `5964..5999` → `ml-remove-history`）。
  - **技術文件已更新**：`docs/technical/message-logger-native-ui-2.0.101989.md` 已補齊 `message_content`、`message_header`、`message_inner_layout`、`hover_bar_2`、`div_mut`、`vec_push_any` 逆向與實作細節。
    - **已驗證**：
    - `cargo test -p pv-plugins --offline -- message_logger`：**8 passed, 0 failed**。
    - `cargo test -p pv-loader --offline -- --test-threads=1`：**92 passed, 0 failed**。
    - `cargo build --release -p pv-loader --offline`：**成功**，已同步覆蓋 `local/PhoenixVencord-Beta/pv_loader.dll` 與 `local/iso-bundle/pv_loader.dll`（`4,273,664` bytes）。
    - **隔離複本 MCP Live 驗證**（`local/phoenix-iso-test/Discord.exe`，`2.0.101989`）：`pv_debug_status` **14/14 hooks `ok`**（含 `message_content=0x7dce4ed`, `message_inner_layout=0x7e62255`, `hover_bar_2=0x7e651b1`）、`failed=0`、0 筆 `[crash-veh]`/`[crash-panic]`；測試後已關閉隔離複本（`iso_remaining=0`）並移除 `local/iso-bundle/mcp-auth-token`。
  - **下一步**：請使用者於本機實機觸發訊息刪除／編輯／右鍵選單／點擊 `(已編輯)` 確認 4 項 UI 視覺與互動表現，確認無誤後再依規則提交（因含可見 UI 變更）。
- **Phase 3 — 隨機閃退／卡頓診斷與 ABI 安全修復（2026-12-22，Build #78）**：
  - **本機日誌觀察**：無最近 24h Event Viewer / WER / Discord `.dmp`；`discord-desktop.log` 有 2,222 次 `gpui::window` `RefCell already borrowed` 錯誤與 2 次異常結束（`pid=27640` `WM_LBUTTONUP` 5.7s `hang_watch` 停在 `Discord-original.exe+0xa53b279` / `pv_loader.dll+0x14f294`；`pid=28624` 於 `gateway_frame #1` 重啟）。
  - **已實作保護 (`Build #78`)**：
    - `crates/pv-loader/src/lib.rs`：新增 `install_crash_diagnostics()`（panic hook + `AddVectoredExceptionHandler` 記錄 `[crash-panic]` / `[crash-veh]` 到 `PV_LOG`）；`try_rewrite_bytes_in_place`、`try_rewrite_rust_string` 與 `observe_gateway_frame` 加入 `memory_range_accessible(..., true)` 可讀寫檢查。
    - `crates/pv-loader/src/embedded/memory.rs`：新增 `is_writable()`，並於 `body_colors_detour`、`message_row_render_detour`、`open_context_menu_detour` 寫入前檢查。
    - `crates/pv-loader/src/embedded/message_logger_ui.rs`：修正 `message_row_render_detour` 第 6 參數為 `a6: f32`（反組譯 `0x14df14926` 確認呼叫端以 `movss dword ptr [rsp + 0x28], xmm1` 傳遞浮點數）。
  - **已驗證（Build #78）**：`cargo test -p pv-loader --offline -- --test-threads=1`（**92 passed, 0 failed**）、`cargo build --release -p pv-loader --offline`（`4,243,456` bytes），已同步 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`；隔離複本 `local/phoenix-iso-test/Discord.exe` Live 驗證 `pv_debug_status` 11/11 hooks `ok`，0 筆 `[crash-veh]`/`[crash-panic]`，已清理行程（`iso_remaining=0`）。
  - **鎖競爭已降（Build #78 後，未建置）**：`context_menu.rs` `inject_custom_items()` 已改為單次 `host_state().try_lock()`（不阻塞 UI 執行緒）；`pages/mod.rs` 稽核確認 13 處 `host_state().lock()` 皆在點擊/切換 handler 內且 `KEY_ENABLE_CSS` 已先釋放鎖再呼叫 `reload_quickcss()`，子分頁無額外鎖。
- **Phase 3 — `MessageLogger` 實機截圖差異分析（2026-12-22，Build #73 回饋 → Build #75~#78 逆向與修復中）**：
  - 使用者提供 7 張對照截圖（移植版 vs 原版 Vencord）：
    1. **刪除訊息未變紅 & 互動列未隱藏**：原版應為**紅色文字（含左側時間戳）**且 hover 只保留 **Clear history** 按鈕。
    2. **行內編輯位置錯誤 & 多餘的 `(edited HH:MM)`**：目前 `wrap_row_element` 包在整列 `message_row.render` 外面，導致舊版文字跑到**使用者名稱與頭像之上**！原版應在**使用者名稱下方、目前內容上方**，顯示灰色淡化文字並使用**原版已編輯標籤**，且點擊 `(已編輯)` 標籤應開啟 **`Message Edit History`** 分頁彈窗。
    3. **右鍵選單缺少 `MessageLogger` 項目**：已確認根因為 `context_menu.rs` 的 `classify_menu()` 只檢查英文關鍵字，在**繁體中文介面**下全數分類為 `Unknown("generic")`。
  - **已完成的修復與關鍵逆向發現（2026-12-22，觀察，Capstone 有界反組譯 `Discord.exe` `2.0.101989`）**：
    - `crates/pv-loader/src/embedded/context_menu.rs`：`classify_menu()` 支援繁體中文與英文標籤（並將 `User/DM` 指標如 `關閉私人訊息` 置於泛用 `釘選` 之前避免 DM 選單誤判）；新增 `[ctx] menu labels=... kind=... injected=...` 診斷日誌；單元測試 `classifies_zh_tw_menus_correctly` 通過。
    - `crates/pv-loader/src/embedded/message_logger_ui.rs`：為 `body_colors_detour` 增加 `orig=[0x04=...,0x10=...,0x18=...]` 診斷日誌、`PRIMARY_COLOR_OFFSETS` 補入 `0x08`/`0x34`；已反組譯驗證 `0x14cfcd060` 確實使用 `bswap edx` → **確認 `row_colors` 的 `u32` 格式就是 `0xRRGGBBAA`**。
    - **為何 `body_colors_build` 無法讓正文與時間戳變紅（根因已確認，觀察）**：
      - `body_colors_build` (`0x147f7c7cd..0x147f80921`，wrapper `0x147ddb84a`，caller `0x147f88a96`) 僅呼叫 1 次 `0x14d3b219e` (`0x147f7d777`) 並只讀取 `row_colors`（用於 `message-edited-` 等局部元素），**不會渲染訊息正文與時間戳**。
      - **`message_content` (`0x147dce4ed..0x147dd0fb8`，唯一 caller `msg_body_wrapper` `0x148038b1b`)**：
        - Prologue：`55 41 57 41 56 41 55 41 54 56 57 53`（12 bytes，後接 `48 81 ec 28 06 00 00`）。
        - 參數：`rcx` (`rsi`) = `msg_data`（`0x147dce557` 確認 `msg_id` 在 **`[rcx + 0x568]`**）；`rdx` (`r12`) = `ctx_ptr`；`xmm2` = `f32`；`r9d = 0`；stack args 讀至 `[rbp + 0x658]`（即 `[rsp + 0x68]`，共 10 個 stack qword）。
        - 顏色讀取：`[ctx_ptr + 0xd1c]`（`0x147dce6c0` → `0x147dce6ef`）與 `[ctx_ptr + 0x268 + 0xaec]` = **`[ctx_ptr + 0xd54]`**（`0x147dce945` → `0x147dcef0b` → `0x147dcef22`）；另 `0x147dcf00f` 讀 `[ctx_ptr + 0x268 + 0xab4]` = `[ctx_ptr + 0xd1c]`。
      - **`message_header` (`0x147dd4ebe..0x147dd5955`，callers `0x147dd0f50` 與 `0x147f9eb8c`)**：
        - `rcx` (`rbx`) = `msg_data`（`0x147dd4f11` 確認 `msg_id` 在 **`[rcx + 0x568]`**）；`rdx` (`rsi`) = `ctx_ptr`。
        - 時間戳 `message-time-` 顏色直接讀 **`[ctx_ptr + 0xd38]`**（`0x147dd55e4` → `0x14a17ca8c`）。
        - **推論**：`ctx_ptr + 0x268` 為主題色票表，因此 `[ctx_ptr + 0xd1c]` / `[ctx_ptr + 0xd38]` / `[ctx_ptr + 0xd54]` 分別對應正文、時間戳與次要文字顏色；Hook `message_content`（並在其中暫時覆寫這三個 `u32`）或同步 Hook `message_header` 即可讓刪除訊息正文與時間戳變紅。
    - **行內編輯位置與 `Div` 插入機制（觀察）**：
      - `message_content` 在 `0x147dd0af2` 呼叫 **`0x147e62255`**（全程式唯一 caller；prologue `55 41 56 56 57 53 48 81 ec 90 00 00 00`，13 bytes，0 個 stack args）。
      - `0x147e62255(rcx = sret_div, rdx = args_ptr)`：`[rdx + 0x08]` = `msg_data`（`+0x568` 為 `msg_id`）、`[rdx + 0x28]` = `content` (`*mut Div`)、`[rdx + 0x38]` = `header` (`*mut Div` 或 `0`)；內部透過 `0x14a0055ad` 先 push `header` 再 push `content`。
      - `0x14a0055ad` (`Div::child`) 呼叫 `0x14b01ece0` → `0x14afbaa30` 取得 `DivInner*`（`RcBox + 0x10`），再呼叫 **`0x14ae2e1a0(div_inner, slot_ptr: *const AnySlot)`** 將 `AnySlot` (32 bytes) push 進 **`DivInner + 0xb0`** 的 `Vec<AnyElement>`（`ptr=+0xb0`, `len=+0xb8`, `cap=+0xd0`）。
      - **推論**：在 `0x147e62255`（或 `content` `Div`）中，透過 `0x14b01ece0` + `0x14ae2e1a0` 將行內編輯列插入 `content` 最前方（或插在 `header` 與 `content` 之間），即可讓行內編輯出現在**使用者名稱下方、目前內容上方**。
    - **Hover 互動列與右鍵選單目標 ID（觀察，部分待確認）**：
      - **`hover-bar_2` (`0x147e651b1..0x147e6547e`)**：唯一 caller 為 `message_content` `0x147dd0a16`（prologue `55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec b8 01 00 00`，19 bytes）；`[rdx + 0x28]` = `msg_data`（`+0x568` 為 `msg_id`）；建構訊息 hover 互動列並回傳 `rax`。
      - `message_actions` (`0x145f29f58..0x145f2a45d`) 與 `0x14625445e` (`message-actions`) 亦有定位。
      - `open_context_menu` (`0x14633bf23`，callers `0x14600bbd6`, `0x146405329`, `0x14643aaea`)：`rcx` = `sret`, `rdx` = `MenuVec`, `r8` = `closure_data`, `r9` = `vtable`（待確認 `r8` 或 `MenuItem` closure 內如何讀出 `msg_id` / `channel_id`）。
    - **點擊 `(已編輯)` 開啟 `HistoryModal`（觀察，待實作）**：
      - `body_colors_build` 在 `0x147f7d353` 建立 `Div::id("message-edited-...")` (`0x140992b1a`) 與 tooltip/互動 (`0x1412c6842`)；另可同時讓行內編輯列本身可點擊開啟 `build_history_modal()`。
    - 最近一次已建置同步產物為 Build #78（`4,243,456` bytes），後續 `context_menu.rs` `try_lock()`、`PRIMARY_COLOR_OFFSETS` 與上述 4 項修復待實作完成後一併建置測試。
- **Phase 3 — `MessageLogger` 1:1 原版還原（Build #73，2026-12-22）**：
  - `crates/pv-plugins/src/message_logger.rs`：
    - 移除 `ml-remove-history`、`vc-ml-clear-channel`、`clear_all` 的多餘 `MessageBox`，改為原版靜默立即生效；`ml-remove-history` 清除 `editHistory` 與已標記刪除的附件（若整則訊息已刪除則自快取移除）。
    - 發出 `_pv_ml_clear_all`、`_pv_ml_clear_ids`、`_pv_ml_toggle_id` 同步訊號給原生 UI 層。
    - `deleteStyle` 在 `const SettingDef` 中維持空字串預設並註解說明（`setting_choices("deleteStyle")[0]` 與 UI 層皆回退為 `"text"`）。
  - `crates/pv-loader/src/embedded/message_logger_ui.rs`：
    - `MessageMark` 新增 `highlight_hidden` 與 `expanded`；實作 `toggle_deleted_highlight()`、`toggle_deleted_expanded()` 與 `drain_host_ui_signals()`（皆觸發 `notify_redraw()`）。
    - `body_colors_detour` 與 `wrap_row_element` 遵守 `!mark.highlight_hidden` 與 `!mark.expanded`。
    - 行內編輯列改為帶精簡時間戳（`"{content} (edited HH:MM)"`）。
  - `crates/pv-loader/src/embedded/context_menu.rs` 與 `crates/pv-loader/src/embedded/pages/mod.rs`：在 `messageLogger` 右鍵動作與插件設定動作執行後呼叫 `drain_host_ui_signals()`，確保紅字/紅底高亮切換與清除即時反映到畫面。
  - **已驗證**：
    - `cargo test -p pv-plugins --offline -- message_logger`：**8 passed, 0 failed**。
    - `cargo test -p pv-loader --offline -- --test-threads=1`：**91 passed, 0 failed**（含新增 `toggle_highlight_expand_and_drain_signals`）。
    - `cargo build --release -p pv-loader --offline`：**成功**（Build #73），已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll` 與 `local/iso-bundle/pv_loader.dll`（`4,234,752` bytes）。
    - **隔離複本 MCP + 截圖驗證**（`local/phoenix-iso-test/Discord.exe`，`2.0.101989`）：
      - `pv_debug_status` → `status=ok`, `hooks=11/11`, `failed=0`。
      - 日誌確認 `message_logger_ui hooks installed: body_colors_build=0x7f7c7cd, message_row_render=0xdf31426`。
      - `PrintWindow` 截圖 `local/iso-bundle/ml-iso-window.png`（`1296x808`，`254,692` bytes）：視窗正常渲染於「好友」頁，左側 DM 清單可見，無崩潰或破圖。
      - 測試後已關閉隔離複本行程（`iso_processes_remaining=0`）並移除 `local/iso-bundle/mcp-auth-token`（未影響正式 Discord）。
  - **待實機互動確認（尚未觸發真實刪除/編輯）**：需在聊天室收到真實 `MESSAGE_DELETE` / `MESSAGE_UPDATE` 後確認紅字/紅底、時間戳與右鍵 `Toggle Deleted Highlight` / `Clear Message History` 視覺效果；以及後續可再補 `HistoryModal` 點擊入口與 `collapseDeleted` 點擊展開。
- **Phase 3 — `pv-launcher` CLI/GUI 解析邏輯收斂（2026-12-22）**：
  - `crates/pv-launcher/src/gui.rs` 的 `resolve_phoenix_from_field()` 改為直接重用 `crate::resolve_phoenix_for_install()`（保留空白欄位在無 `LOCALAPPDATA` 時回退 `find_local_phoenix()`），消除 CLI 與 GUI 驗證/錯誤訊息/下載解析邏輯重複。
  - 已驗證：`cargo test -p pv-launcher --offline`（**22 passed, 0 failed, 1 ignored**）、`cargo test -p pv-shim --offline`（**21 passed, 0 failed**）、`cargo build --release -p pv-launcher --offline`，已同步覆蓋至 `local/PhoenixVencord-Beta/pv-launcher.exe` 與 `local/PhoenixVencord-Beta/PhoenixVencord.exe`（1,481,216 bytes）。
- **Phase 2 — 結案：`READY_SUPPLEMENTAL` 結構確認（2026-12-22，Build #71）**：
  - `crates/pv-loader/src/embedded/ui_accesskit.rs` 新增 `READY_SUPPLEMENTAL` 診斷與 `insert_guild_name` / `ingest_guild_list_entries` 輔助函式。
  - 在隔離複本 `local/phoenix-iso-test/Discord.exe`（`2.0.101989`）實測確認：
    - `READY`（83 guilds）：不含 `name`/`channels`（`data_mode: "partial"`）。
    - `READY_SUPPLEMENTAL`（83 guilds）：僅含 `["activity_instances", "embedded_activities", "id", "voice_states"]`，亦不含 `name`/`channels`。
    - **結論（觀察）**：在零 REST / 零 token 讀取的純 `UiInteraction` 模式下，guild 名稱只能由可見 `rail-guild` AccessKit 節點或後續 `GUILD_CREATE` / `GUILD_UPDATE` 漸進索引；若需完整 guild/channel 對照應切換至預設的 `ApiRequest` 模式。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**90 passed, 0 failed**）、`cargo build --release -p pv-loader --offline`（Build #71），已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll` 與 `local/iso-bundle/pv_loader.dll`（4,225,024 bytes）。
  - 測試後已關閉隔離複本行程（`iso_processes_remaining=0`）並刪除 `local/iso-bundle/mcp-auth-token`。
- **Phase 2 — 修復 Loopback HTTP 連線重置 + 查明 `READY` guilds 欄位結構（2026-12-22，Build #69）**：
  - **已修復 `WinError 10053/10054`**：`crates/pv-loader/src/embedded/mcp.rs` 的 `serve_loop()` 在 `listener.accept()` 後呼叫 `stream.set_nonblocking(false)`（Windows 上 accepted socket 會繼承 listener 的 non-blocking 狀態，導致讀寫未完成就提前 RST）。
  - **Live 驗證通過**：連續發送 5 次 `POST /mcp` (`pv_debug_status`) 全部穩定回傳 `status=ok hooks=11/11`，無任何連線重置。
  - **查明 `READY` 為何 `indexed=0`（觀察）**：實測 `Discord.exe` `2.0.101989`（client `data_mode: "partial"`）的 `READY` 內有 `guilds_len=83`，但每個 guild 的欄位僅有：
    `["application_command_counts", "channel_settings", "channel_updates", "data_mode", "experiments", "guild_scheduled_events", "id", "joined_at", "large", "lazy", "member_count", "partial_updates", "premium_subscription_count", "stage_instances", "threads", "version"]`
    **不含 `name` 與 `channels`**（因為 Discord Phoenix 使用 partial/cached guild sync，不像舊版 web client 直接在 `READY` 下發完整 guild 物件）。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**90 passed, 0 failed**）、`cargo build --release -p pv-loader --offline`（Build #69），已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll` 與 `local/iso-bundle/pv_loader.dll`（4,222,976 bytes）。
- **Phase 2 — 隔離複本 Live 驗證（`nav::QuickSwitcher` / `list_messages` 路徑，2026-12-22，Build #67）**：
  - 使用 Build #67 `pv_loader.dll` 在隔離複本 `local/phoenix-iso-test/Discord.exe`（`PV_MODE=net-active`，`2.0.101989`）實測：
    - `auth_token_file_exists=True`，所有 11 個 hooks 安裝成功。
    - 呼叫 `get_guild` 成功回傳可見伺服器清單（`embedded_accesskit`）。
    - 呼叫 `list_messages(channel_id="1266389313575452723")` 成功觸發：
      `[ak-nav] matched channel link route id=0xa78ae6b6a3d6d9d2 href="/channels/@me/1266389313575452723" name="Chatgpt (私人訊息)..."`
      `[ak-req] action=0x0 node=0xa78ae6b6a3d6d9d2 data_tag=0xffffffff`
    - **關鍵觀察（新發現）**：
      1. `READY` frame 內 guild 陣列未含名稱/頻道（`[ak] gw READY indexed 0 guilds, 0 channels`），導致 `lookup_guild_name` 為空；需確認 `READY` 實際欄位結構或改由 `READY_SUPPLEMENTAL` / `GUILD_CREATE` 索引。
      2. 雖然 `[ak-req]` 已送出 click 切換到 DM，但之後 `pv_debug_ui_tree` 仍維持 344 個節點（未出現 `chat-composer`），表示該 `action=0x0` 點擊沒有讓無焦點/背景視窗更新出聊天室 DOM，或需進一步透過 `nav::QuickSwitcher` / `nav::JumpToGuild` 驗證切換。
      3. `pv-loader.log` 中 `mcp-settings.json` 與 `server` 偶發 `WinError 10053/10054` 連線重置（單執行緒 `serve_loop` 在 client 未設 `Connection: close` 或連續請求時可留意）。
  - 測試後已關閉隔離複本行程並移除 `local/iso-bundle/mcp-auth-token`（未影響正式 Discord）。
- **Phase 1 — 完整拆分 `embedded/pages/` 子模組（2026-12-22，Build #67）**：
  - 將 `pages/mod.rs`（原 ~5,250 行）完整拆分為：`vencord.rs`、`plugins.rs`、`mcp.rs`、`themes.rs`、`misc.rs`，`mod.rs` 僅保留路由、事件分發與共用色票/helper（降至 2,191 行）。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**90 passed, 0 failed**）、`cargo build --release -p pv-loader --offline`（Build #67），已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll` 與 `local/iso-bundle/pv_loader.dll`（4,221,952 bytes）。
- **Phase 2 — 隔離複本 Live 驗證通過（2026-12-22，Build #63）**：
  - 在隔離複本 `local/phoenix-iso-test/Discord.exe`（`PV_MODE=net-active`，`2.0.101989`）實測：
    1. `GET /health` → `{"port":38421,"running":true,"status":"ok"}`。
    2. `POST /mcp` 無 token → **`HTTP 401 Unauthorized`**（loopback 驗證生效）。
    3. `pv_debug_status`（帶 `<settings_dir>/mcp-auth-token`）→ **`build_profile="2.0.101989"`，`hooks: total=11, ok=11, relocated=0, failed=0`**（`pending_delete_record`、`sidebar_list_call`、`settings_section`、`developer_render`、`settings_title`、`open_context_menu`、`body_colors_build`、`message_row_render`、`accesskit_update`、`accesskit_adapter_new`、`gpui_handle_a11y_action` 全數 `ok`）。
    4. `pv_debug_logs` → `memory_count=5, file_tail_count=5`。
    5. `pv_debug_ui_tree` → `hook_installed=True, total_cached_nodes=779`。
  - 測試後已關閉隔離複本行程並刪除 `local/iso-bundle/mcp-auth-token`（未影響正式 Discord）。
- **Phase 2 — MCP auth token 落檔供本機 client 讀取（2026-12-22，Build #63）**：
  - `crates/pv-loader/src/embedded/mcp.rs`：`start_server()` 在產生 per-run token 後同步寫入 `<settings_dir>/mcp-auth-token`（`#[cfg(not(test))]`，絕不寫入 log / audit）；`stop_server()` 自動移除該檔。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**90 passed, 0 failed**）、`cargo build --release -p pv-loader --offline`（Build #63），已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll` 與 `local/iso-bundle/pv_loader.dll`（4,238,336 bytes）。
- **Phase 1 收尾 + Phase 2 實作 `debug_tools.rs` 完成（2026-12-22，Build #61）**：
  - `embedded/pages/themes.rs` 已拆出（`pages/mod.rs` 再減少 ~220 行）。
  - 新增 `crates/pv-loader/src/embedded/mcp/debug_tools.rs`（唯讀行程內除錯 MCP 工具），並接入 `mcp.rs` 的 `tools/list`（自動排序）與 `tools/call`（221 + 3 = 224 預設啟用工具）：
    - `pv_debug_status`：回傳 `build_profile`、`hook_registry` 彙整與每筆 hook 狀態/重定位、`active_vencord_page`、MCP 狀態。
    - `pv_debug_logs`：回傳記憶體與檔案尾端 N 筆已遮罩 audit events。
    - `pv_debug_ui_tree`：回傳有界且可過濾的行程內 AccessKit 快照節點。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**90 passed, 0 failed**，含新增 `debug_tools::tests::debug_tools_return_structured_snapshots` 與 `tools/list` 數量/名稱驗證）、`cargo build --release -p pv-loader --offline`（Build #61），已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll`（4,236,800 bytes / `2026/12/22 19:24:00`）。
- **Phase 1 — 開始拆分 `embedded/pages/` 子模組（2026-12-22，Build #57）**：
  - 將 `embedded/pages.rs` 轉為目錄模組 `embedded/pages/mod.rs`，並先拆出 `embedded/pages/misc.rs`（`Updater`、`Cloud`、`Patch Helper`、`Backup & Restore` 4 個分頁，`mod.rs` 減少 ~270 行）。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**89 passed, 0 failed**）、`cargo build --release -p pv-loader --offline`（Build #57），已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll`（4,180,480 bytes / `2026/12/22 19:21:58`）。
- **Phase 1 — 統一 `KEY_*` 分段常數完成（2026-12-22，Build #55）**：
  - 新增 `crates/pv-loader/src/embedded/keys.rs`，集中管理所有 `KEY_*` 常數與區間（保留 `modal.rs` 的 `500..=582`），並附單元測試 `key_ranges_do_not_overlap` 防止跨分頁撞號；`pages.rs` 改為 `use super::keys::*;`（減少 86 行）。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**89 passed, 0 failed**）、`cargo build --release -p pv-loader --offline`（Build #55），已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll`（4,179,456 bytes / `2026/12/22 19:20:18`）。
- **Phase 1 基礎設施收斂已完成前兩項（2026-12-22，Build #53）**：
  1. 新增 `crates/pv-loader/src/hook_registry.rs`：集中記錄所有 hook 的 `name`、`configured_rva`、`resolved_rva`、`status`（`ok` / `relocated` / `failed`）與 `detail`，提供 `record_ok` / `record_err` / `snapshot` / `summary_counts` 與 JSON 輸出；已接入全部 8 處 `sigscan::resolve_hook` 呼叫點（`lib.rs`、`sidebar.rs`、`section.rs` ×3、`context_menu.rs`、`message_logger_ui.rs`、`ui_accesskit.rs`）。
  2. 新增 `crates/pv-loader/src/embedded/widgets.rs`：抽出共用自訂 GPUI primitives（`checkbox`、`badge`、`divider`、`equal_grid_2col`、`apply_grid_cell_style`、`text_styled`），並讓 `modal.rs` 與 `pages.rs`（含 2 處 MCP 2 欄等寬 grid）改為共用此層，消除重複繪製程式碼。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**88 passed, 0 failed**，新增 `hook_registry::tests::records_updates_and_summarizes_hooks`）、`cargo build --release -p pv-loader --offline`（Build #53），已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll`（4,179,456 bytes / `2026/12/22 19:17:55`）。
- **修復開啟 QuickCSS 直接死鎖（Freeze）（2026-12-22，Build #50）**：
  - 根因：`crates/pv-loader/src/embedded/pages.rs`（`handle_switch` 的 `KEY_ENABLE_CSS` 分支）在持有 `host_state().lock()` 期間呼叫了 `reload_quickcss()`，而 `lib.rs` 的 `reload_quickcss()` 內部會再次呼叫 `host_state().lock()`，造成同執行緒 `Mutex` 自我死鎖（UI thread 永久凍結）。
  - 修復：先釋放 `host_state()` lock 後再呼叫 `reload_quickcss()`（並在關閉時同步避免重複呼叫）。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**87 passed, 0 failed**）、`cargo build --release -p pv-loader --offline`（Build #50），並已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll`（4,180,992 bytes / `2026/12/22 19:13:46`）。
- **完成外部 AI 評估的 3 項安全／正確性修復（2026-12-22，Build #48）**：
  1. **`dispatch_gpui_composer_send_text` 不再吞錯**：`crates/pv-loader/src/embedded/mcp/ui_backend.rs` 改為檢查 `Result`，失敗時回傳 `ui_composer_dispatch_failed` 而非假裝 `Ok(())`。
  2. **`Scope Allow-List` 改為 fail-closed**：
     - `crates/pv-loader/src/embedded/mcp.rs`（`McpConfig::scope_allows`）：當任一 allow-list 非空時，對應 ID 缺失、空字串或不在清單內一律回傳 `false`。
     - `crates/pv-loader/src/embedded/mcp/exec.rs`（`scope_allows_args`）：依 `tool.target_fields` / `tool.args` 與實際參數判定，該工具宣告或傳入的目標維度皆採 fail-closed 檢查（且 `user_ids` 逐元素驗證，空陣列拒收），同時不誤擋無關維度（如 `get_current_user`）。
  3. **Loopback MCP 加入客戶端身份驗證**：`crates/pv-loader/src/embedded/mcp.rs` 在 `start_server()` 以 `sha256::random_fill`（Windows `BCryptGenRandom`）產生每輪記憶體內 auth token 並註冊到 `redact::register_secret`；`POST /mcp` 以常數時間比對強制驗證 `Authorization: Bearer <token>` 或 `X-PV-MCP-Token`，缺漏或錯誤回傳 `401 Unauthorized`（`GET /health` 維持唯讀無敏感資訊）。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**87 passed, 0 failed**，含新增 `scope_allows_is_fail_closed_when_allowlist_set` 與 `tcp_loopback_mcp_endpoint_responds` 401/200 驗證）、`cargo build --release -p pv-loader --offline`（Build #48），並已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll`（4,180,992 bytes / `2026/12/22 19:12:49`）。
- **已同步 Git (`2cf0eb4`) 並完成整體架構規劃文件（2026-12-22）**：
  - `git push origin main` 已完成（`db9f1b3..2cf0eb4`，14 檔，`+2279/-350`）。
  - 新增 `docs/technical/architecture-plan.md`，定義 4 層目標架構（啟動注入 / `pv-core` 狀態 / 嵌入式 GPUI `widgets` + `pages/` 拆分 / 行程內觀測與 debug MCP），並排定 Phase 1（`widgets.rs`、`hook_registry.rs`、`pages/` 拆分）→ Phase 2（`pv_debug_*` + `QuickSwitcher`/`ComposerSendText` live 驗證）→ Phase 3（插件擴充）。
- **修復警告視窗殘留、側欄圖示閃跳、移除冗長 Hint（2026-12-22，Build #43）**：
  - `crates/pv-loader/src/embedded/selection.rs`、`crates/pv-loader/src/embedded/sidebar.rs`、`crates/pv-loader/src/embedded/modal.rs`：
    - 切換離開 MCP 分頁、或關閉再重開 Discord Settings 落在非 carrier 分頁時，立即關閉暫態 `mcp_enable_risk_warning` modal 並呼叫 `modal::reset_checkbox_state()`；`open_mcp_risk_warning_modal()` 開啟前亦重置 checkbox 狀態，避免警告視窗跨開啟設定殘留重複出現。
    - `sidebar.rs` 新增 `CACHED_ICONS` 與 `pick_and_cache_icon()`，快取每個 `VencordPage` 已取得之最高優先級 icon ID，防止切換選項瞬間 Discord 重建部分側欄項目時圖示亂跳。
  - `crates/pv-loader/src/embedded/pages.rs`：刪除 Vencord 主頁 `Hint: Changes save immediately to PV_CONFIG. Built-in plugins: ... | Theme: ...` 文字與不再使用的變數。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**86 passed, 0 failed**）、`cargo build --release -p pv-loader --offline`（Build #43），並已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll`（4,169,216 bytes / `2026/12/22 19:02:26`）。
- **更新 MCP 風險警告視窗文案（2026-12-22，Build #41）**：
  - `crates/pv-loader/src/embedded/pages.rs`（`open_mcp_risk_warning_modal`）：將標題改為 `"Enable Local MCP Server? (Self-Bot & Ban Risk)"`，內文以 **Self-Bot 違反 ToS、可能導致帳號停權或永久封禁** 為主軸，並補充本機 AI/MCP 客戶端可讀取訊息、頻道與帳號資料的隱私風險與防護建議。
  - 已驗證：`cargo build --release -p pv-loader --offline`（Build #41），並已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll`（4,168,704 bytes / `2026/12/22 18:54:42`）。
- **修復 MCP 工具 2 欄卡片長度與高度對齊（2026-12-22，Build #40）**：
  - `crates/pv-loader/src/embedded/pages.rs`：
    - `UI Interaction (Beta)` 子類別與 `API Requests (Default)` 類別內的 2 欄工具卡片原本只設 `grow = 1.0`（缺少 `shrink = 1.0` 與 `width = Length::Fraction(0.5)`），導致 GPUI/Taffy 以文字內容寬度為 `flex-basis` 計算而出現左右寬度不一、換行高度不一的問題。
    - 已比照 `build_plugin_grid_rows` 幫每張工具卡片與單數尾端 spacer 補上 `width = Some(Length::Fraction(0.5))`、`shrink = Some(1.0)`、`min_width = Some(Length::Px(0.0))`、`height = Some(Length::Px(54.0))`，並幫列容器加上 `min_width = Some(Length::Px(0.0))`，確保左右兩欄嚴格 50/50 等寬、等高對齊。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**86 passed, 0 failed**）、`cargo build --release -p pv-loader --offline`（Build #40）、並已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll`（4,168,704 bytes / `2026/12/22 18:50:36`）。
- **精簡 MCP 介面 + Build label 改為頁尾小字（2026-12-22，Build #38）**：
  - `crates/pv-loader/src/embedded/pages.rs`：
    - Vencord 主頁的 `PhoenixVencord · Build #...` 從獨立 `build_badge` 移到頁面最底部，改為 `11px` 灰色小字 (`build_footer`)。
    - 精簡 MCP 主畫面：移除重複又雜亂的 4 格 KPI 卡片列（`TOKEN`/`PENDING`/`TOOLS`/`REGISTRY`）與多餘 mode badge，將頂部合併成單一緊湊列（狀態徽章 + `Endpoint · Token` 單行摘要 + `Start/Stop Server` 按鈕）。
    - 移除 `Scope Allow-List` 底部多餘的 `Open Tool Catalog (Enable / Disable Tools) ->` 按鈕，並精簡 `Mode`、`Read-Only Mode`、`Require Approval`、`Audit Log` 與 `Tool Permissions` 的冗長說明文字。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**86 passed, 0 failed**）、`cargo build --release -p pv-loader --offline`（Build #38）、並已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll`（4,169,728 bytes / `2026/12/22 18:46:47`）。
- **Tools 分頁與警告視窗改用自訂 GPUI 勾選框 + 2 欄排版 + 修復勾選狀態跳動（2026-12-22，Build #36）**：
  - `AGENTS.md` 新增鐵律 #4：**嵌入式 GPUI 介面不限於 Discord 原生元件**，需要真正的勾選框、多欄排版或自訂控制項時直接以 GPUI primitives 自行繪製。
  - `crates/pv-loader/src/embedded/modal.rs`：警告視窗的 `"Don't show this warning again"` 從 `[x] / [ ]` 文字改為真正的自訂 GPUI `16×16` 勾選框（已勾選填滿 `#5865f2` + `✓`）。
  - `crates/pv-loader/src/embedded/pages.rs`：
    - 新增自訂 GPUI `build_checkbox(b, checked, indeterminate, click)` 元件（支援 `✓` 與部分選取 `–`），全面取代 `Tools` 分頁上所有頂層／子類別／工具的 Discord 原生 `switch_only`。
    - 所有 `Tools` 勾選切換從 `handle_switch`（依賴 Discord 原生 Switch 回傳值）改走 `handle_click` 直接在 `mcp_state().lock()` 內原子翻轉 `disabled_tools`，徹底消除開關動畫與快取狀態導致的「狀態一直跳」問題；工具卡片整列可點擊，且不再重複掛載子元件 click key。
    - `UI Interaction (Beta)` 子類別與 `API Requests (Default)` 類別內的工具清單改為 **2 直欄（multi-column grid）** 排版，每格左側為勾選框、右側為標題（含風險 badge）與小字工具 ID。
  - 已驗證：`cargo test -p pv-loader --offline -- --test-threads=1`（**86 passed, 0 failed**）、`cargo build --release -p pv-loader --offline`（Build #36）、並已同步覆蓋至 `local/PhoenixVencord-Beta/pv_loader.dll`（4,174,336 bytes / `2026/12/22 18:43:46`）。
- **已定位「切換到 Phoenix 要求重新登入」與「開機自啟仍開原版 Discord」兩個根因（2026-12-22，唯讀確認）**：
  1. **重新登入根因**：`crates/pv-shim/src/lib.rs`（`injector_args` / `spawn_direct_uninjected`）與 `crates/pv-launcher/src/main.rs`（`inject_args`）硬編碼傳入 `--no-store --secrets file`，強制 Phoenix 忽略 OS keychain（Windows 認證管理員）與本地 store。`Discord-original.exe`（`2.0.101989`）`0x14b21260` 說明字串明確記載預設使用 OS keychain（`--secrets auto`）。
  2. **開機自啟根因**：唯讀檢查 `HKCU:\Software\Microsoft\Windows\CurrentVersion\Run` 顯示 `Discord` 值指向 `"%LOCALAPPDATA%\Discord\Update.exe" --processStart Discord.exe --process-start-args "--start-inactive"`（`SquirrelSetup.log` 證實 2026-12-22 啟動了 `app-1.0.9275\Discord.exe`）。先前 `pv-shim` 僅 shim `Discord.exe`、`phoenix-*\Discord.exe`、`app-*\updater_launcher.exe`，未涵蓋 `Update.exe`。
  - 修復方向與已完成實作（2026-12-22）：
    - 已移除 `crates/pv-shim/src/lib.rs`（`injector_args`、`spawn_direct_uninjected`）與 `crates/pv-launcher/src/main.rs`（`inject_args`）硬編碼的 `--no-store --secrets file`，讓 Phoenix 回到官方預設 `--secrets auto`（OS keychain）與正常本地 store。
    - 已在 `crates/pv-shim/src/lib.rs` 新增 root `Update.exe`（備份 `Update-original.exe`）純檔案 shim（`ShimRole::Update`、`run_update_shim`、`ensure_child_shim`、`auto-inject.json` 選填 `update` 欄位、`uninstall_auto_inject` 還原、`auto_inject_status` / `self_heal_needed` 偵測），不碰 registry 即可攔截開機自啟的 `Update.exe --processStart Discord.exe --process-start-args "--start-inactive"`。
    - 測試結果：`cargo test -p pv-shim -p pv-launcher --offline`：**`pv-launcher` 22 passed / 0 failed / 1 ignored、`pv-shim` 21 passed / 0 failed**（含新增 `shims_and_restores_root_update_exe`）；`cargo build --release -p pv-shim -p pv-launcher --offline` 成功。

### 正在做什麼
- 已完成使用者要求的 MCP UI 與設定整合更新：
  - **預設模式與標籤調整**（`crates/pv-loader/src/embedded/mcp.rs`、`crates/pv-loader/src/embedded/pages.rs`）：
    - `1. UI Interaction (Recommended)` 改為 **`1. UI Interaction (Beta)`**。
    - `2. API Requests (Risky)` 改為 **`2. API Requests (Default)`**，並將 `McpMode::default()` 與 `McpConfig::default().mode` 改為 `McpMode::ApiRequest`。
  - **開啟 MCP 嵌入式風險提示 MessageBox**（`crates/pv-loader/src/embedded/pages.rs`、`crates/pv-loader/src/embedded/modal.rs`）：
    - 點擊 Start Server 開啟 MCP 時，若 `skip_enable_warning == false`，會先彈出嵌入式 GPUI `ModalDef`（`mcp_enable_risk_warning`）提醒風險，並提供 `"Don't show this warning again"`（不再提示）勾選框；確認後才啟動 MCP server，若勾選則持久化寫入 `mcp-settings.json` 的 `skip_enable_warning`。
    - 修正 `modal.rs` `KEY_MODAL_BACKDROP` 點擊遮罩關閉時一併重設 `MODAL_CHECKBOX_STATE`。
  - **Tools 分頁改為分離 `UI` 與 `API` 兩大種類並預設展開 UI 工具**（`crates/pv-loader/src/embedded/pages.rs`）：
    - 在 `Tools (enabled/total)` 分頁中，拆分為兩個獨立區塊：**`1. UI Interaction Tools (Beta)`**（預設展開 `MCP_UI_GROUP_EXPANDED = true`，含整組與個別開關 `KEY_MCP_UI_GROUP_TOGGLE` / `KEY_MCP_UI_TOOL_TOGGLE_BASE`）與 **`2. API Request Tools (Default)`**（依類別可展開/收合，含 `Enable All / Disable All / Expand All / Collapse All` 工具列、類別開關與個別工具開關）。
    - 調整 `KEY_MCP_TOOL_TOGGLE_BASE = 5000`、`KEY_MCP_UI_TOOL_TOGGLE_BASE = 5500` 避免與 `KEY_PLUGIN_TOGGLE_BASE`/`KEY_PLUGIN_SELECT_BASE` 衝突。
    - 每個工具列皆顯示：`Display Title`（例如 `Send Message`）+ 小字 `tool.name`（例如 `send_message`）+ `UI` / 風險標籤 + 獨立唯一 ID 的開關（`pv_mcp_ui_tl_sw_{name}` / `pv_mcp_tl_sw_{name}` / `pv_mcp_cat_sw_{cat_idx}`），且所有工具直接列出並預設開啟（`disabled_tools` 預設為空），無需手動編輯 `mcp-settings.json`。
    - 在 `Overview & Safety` 的 `Scope Allow-List` 卡片新增 **`Open Tool Catalog (Enable / Disable Tools) ->`** 按鈕，方便直接跳轉至 `Tools` 分頁。
  - **規範強化**（`AGENTS.md`）：已將「自己即時更新 `HANDOFF.md` 與 `TODO.md`」與「開工先對焦 `HANDOFF.md` 與 `TODO.md`」置頂於 `AGENTS.md` 最上方最高優先級鐵律欄位。
  - **追蹤 `RichTextState` 文字插入函式（`0xb2df5c0`）**：
    - `0x5fc36c0` 為 `chat::ComposerNewline` listener（插入 `"\n"` `0x14921fd8`, len=`1`）。
    - 呼叫 `0xb2df5c0(state: &mut RichTextState, text_ptr: *const u8, text_len: usize, emit_cx: &EmitCtx)`，其中 `emit_cx` 為 `{ [0x00]: cx, [0x08]: cloned_handle (via 0xb8f97a0) }`。
    - `0xb2db160(r12: &RichTextState)` 回傳 `(cursor_start: [r12+0x1c0], cursor_end: [r12+0x1c8])`；`[r12+0x38]` 與 `[r12+0x40]` 為 `(text_ptr, text_len)`。
  - **已實作 `RichTextState::replace_range` (`0xb2e1000`) + `chat::ComposerSubmit` 串接（2026-12-22，待 live 驗證）**：
    - `crates/pv-loader/src/embedded/ui_accesskit.rs`：新增 `RVA_RICH_TEXT_REPLACE_RANGE` (`0x0b2e_1000`)、`RVA_ENTITY_MAP_LEASE` (`0x0b8e_d1a0`)、`RICH_TEXT_STATE_TYPE_ID` (`0x3506_f3ce_1040_e63f, 0x960c_a65a_8c99_8c7a`)、`CHAT_PANE_RICH_TEXT_ENTITY_OFFSET` (`0x1aa8`)、`PendingGpuiAction::ComposerSendText(String)` 與 `dispatch_gpui_composer_send_text(content)`。
    - 執行時會先檢查 `cx.entities + 0x48` lease 旗標為 0，透過 `EntityMap::lease` 取得並以 `vtable + 0x18` (`TypeId`) 確認為 `RichTextState` 後才呼叫 `replace_range` 寫入文字，並立刻還原 `lease_flag`；成功注入後才派發 `chat::ComposerSubmit`。
    - `crates/pv-loader/src/embedded/mcp/ui_backend.rs`：`EmbeddedAccessKitDriver::send_chat_message` 改為 `Focus` + `dispatch_gpui_composer_send_text(content)`（移除已知無效的 `SetValue` + `Click`）。
    - `cargo test -p pv-loader --offline -- --test-threads=1`：**86 passed, 0 failed**。
    - 已將最新 release 產物同步複製至 `local/PhoenixVencord-Beta/`（`pv_loader.dll` 4,153,344 bytes / 2026-12-22 18:11:51；`pv-shim.exe` 751,616 bytes / 07:30:22；`pv-launcher.exe` 與 `PhoenixVencord.exe` 1,482,240 bytes / 07:30:24），並已將「每次 release build 後必須立即更新 `local/PhoenixVencord-Beta/`」寫入 `AGENTS.md` 最上方鐵律。
  - **已確認 `0xb2e1000` (`RichTextState::replace_range`) 完整 7 參數 ABI（2026-12-22）**：
    - `rcx`: `&mut RichTextState`
    - `rdx`: `start: usize`（byte offset，clamp 到 `[rcx + 0x40]`）
    - `r8`: `end: usize`（byte offset，clamp 到 `[rcx + 0x40]`）
    - `r9`: `text_ptr: *const u8`
    - `[rsp + 0x20]`: `text_len: usize`
    - `[rsp + 0x28]`: `flag0: u8`（`0`）
    - `[rsp + 0x30]`: `flag1: u8`（`0`）
    - 驗證自 `0xb2df73a..0xb2df751` 呼叫點與 `0xb2e1125` (`mov r8, [rbp+0xf0]`) / `0xb2e114f` (`call 0xb3ea1b0(out, text_ptr, text_len)`) / `0xb2e121d` (`movzx ecx, byte ptr [rbp+0xf8]`)。
    - 另確認 `0xb8ed1a0(&mut cx.entities, slot, gen)` 為 GPUI `EntityMap::lease`；若直接使用需與 `entities` 的借用計數配對歸還，或透過 `cx` 正常派發。
- **最新靜態驗證（2026-12-22）**：
  - 確認 `crates/pv-loader/src/embedded/ui_accesskit.rs` 的 `RVA_ACTION_VT_QUICK_SWITCHER` (`0x1720_f128`)、`RVA_ACTION_VT_JUMP_TO_GUILD` (`0x1720_e4e8`)、`RVA_ACTION_VT_COMPOSER_SUBMIT` (`0x1490_1450`) 皆為正確的 dispatch vtable（`+0x18` 以 hidden sret `rcx` 寫入 16-byte `TypeId`）。
  - 追蹤 `chat::ComposerSubmit` listener (`0x5f66d10`) 完整鏈：`0x5f66d10` → `0x5f15360`（解析 `Entity<ChatPaneView>`）→ `0x5fc5de0` → `jmp 0x617d51a`。
  - 在 `0x617d51a` 內直接確認：`ChatPaneView + 0x1aa8` 為 `EntityId`（`[rsi+0x1aa8]`, `[rsi+0x1aac]`），經 `0xb8ed1a0(&mut cx.entities, slot, gen)` 解析出 `r12 = *mut RichTextState` 後：
    - `0x617d58c..0x617d599`: 取 `r13 = [r12+0x38]`, `rbp = [r12+0x40]`, `rax = 0xb2db160(r12)` 呼叫 `0xa130980(r13, rbp, rax)`；
    - 回傳 `0` 時走 `0x617d638` → `0x5ee9ec4` 送出訊息！
  - 已確認 `Window::dispatch_event` (`0xb95c030`) 的入口：`rcx = window`、`rdx = &PlatformInput`（`[rdx]` 為 enum discriminant）、`r8 = cx`。
  - 另確認 `ui_accesskit.rs` 的 `RVA_ACTION_VT_QUICK_SWITCHER` / `RVA_ACTION_VT_JUMP_TO_GUILD` 原本就是正確的，已同步修正 `HANDOFF.md` 與 `docs/technical/mcp-ui-mode-2.0.101989.md` 的舊敘述。
- **全介面化 MCP 設定、`UI`/`API` 雙主類與子類別、預設關閉敏感工具與 Build #32 建置完成（2026-12-22）**：
  - `crates/pv-loader/src/embedded/mcp.rs`：新增 `default_disabled_tools()`（預設停用 36 個 `sensitive` 與 `destructive` 工具；其餘 221 個工具預設啟用），`load_mcp_config()` 在舊設定缺少 `disabled_tools` 欄位時保留預設值。
  - `crates/pv-loader/src/embedded/mcp/ui_backend.rs`：新增 `ui_tool_subcategory()`（`Profile & Account`、`Guilds & Channels`、`Direct Messages`、`Messages`）。
  - `crates/pv-loader/src/embedded/pages.rs`：
    - `Scope Allow-List` 改為全介面管理（`Users` / `Channels` / `Guilds` 切換分頁、數字 ID 輸入框支援 Ctrl+V、`Add` / `Clear` / 個別 `×` 刪除），不再要求手動編輯 `mcp-settings.json`。
    - `Tools` 分頁重構為 **`UI Interaction (Beta)`** 與 **`API Requests (Default)`** 兩大主類別（各有獨立展開/收合與總開關），每個主類別底下再細分子類別（各有展開/收合與子類別開關）；單一工具列排版改為左側顯示功能名稱（含風險標籤）、右側小字顯示工具 ID 與開關；新增 `Reset Defaults` 按鈕。
    - Vencord 主頁 `sig_banner` 升級為 `build_badge` 顯示 `PhoenixVencord · Build #32 (...)`。
  - 測試與建置結果：
    - `cargo test -p pv-loader --offline -- --test-threads=1`：**86 passed, 0 failed**。
    - `cargo build --release -p pv-loader --offline`：成功（`target/release/pv_loader.dll`，4,148,224 bytes，2026-12-22 17:29:09，`build_count = 32`）。
    - 確認既有 `target/release/pv-shim.exe`（751,616 bytes，07:30:22）與 `target/release/pv-launcher.exe`（1,482,240 bytes，07:30:24）皆已包含先前修復。
- **最新檢查與 Build 狀態（2026-12-22）**：
  - `TODO.md` 已依使用者要求完整寫入：全介面化 MCP 設定（零手動編輯 JSON）、`Tools` 分頁簡潔 UI（`UI` 與 `API` 雙主類、各主類下再細分子類別、每層與每個工具皆可開關、左側功能名稱 + 右側小字 ID）、敏感工具預設關閉／一般工具預設開啟、`PV_BUILD_COUNT`/`PV_BUILD_ID` 在 Vencord 介面顯示確認，以及核對最新 release build 是否包含所有變更。
  - 確認 `crates/pv-loader/build.rs` 已自動產生 `PV_BUILD_COUNT`、`PV_BUILD_ID`、`PV_BUILD_LABEL`，且 `crates/pv-loader/src/embedded/pages.rs` 第 1730–1735 行已將 `concat!("PhoenixVencord · ", env!("PV_BUILD_LABEL"))` 放進 Vencord 主頁 `sig_banner`（待重新確認實際畫面與最新 build 時間戳）。
  - `cargo test -p pv-loader --offline -- --test-threads=1`：**86 passed, 0 failed**（含新增 `default_mode_is_api_request_and_skip_warning_defaults_false`）。
  - `cargo build --release -p pv-loader --offline`：成功。
- **尚未完成 / 待後續處理**：
  - `UiInteraction (Beta)` 模式下的 `nav::QuickSwitcher` 與 `chat-composer` 真實送訊（`POST /messages`）仍待後續隔離實測驗證（詳見下方技術紀錄與 `TODO.md`）。
  - 本次包含 `pages.rs`、`modal.rs` UI 變更，依 `AGENTS.md` 規則待使用者確認後再行 commit & push。

### 既有嵌入式 AccessKit (`UiInteraction` Beta) 研究與進度紀錄
- `crates/pv-loader/src/embedded/ui_accesskit.rs`：
  - 動態掃描 `DispatchTree`（`[window + 0xad0]` 節點陣列、stride `0x80`、`[node + 0x30/0x38]` listeners、entry `0x20` bytes：`+0x00` closure obj、`+0x08` vtable、`+0x10..0x20` `TypeId`）。
  - 已實測命中 `nav::QuickSwitcher`（`0xbf26_ddeb_900b_c320`, `0x0c72_4280_1b5c_f6ee`）位於 **node 16**（`fn_rva = 0xb89a810`）。
  - 已實測命中 `chat::ComposerSubmit`（`0xb49f_a654_50be_7f13`, `0xa867_f8ac_3bfd_0108`）位於 **node 1860 / 1877**（`method_rva = 0x5f66d10`）。
  - Live 實測已確認 `chat-composer` 的 AccessKit `actions=0x2`（僅支援 Focus），`ActionKind::SetValue`（`0x14`）被 GPUI `handle_accessibility_action`（`0xb963fa0`）忽略，導致 `RichTextState`（`ChatPaneView + 0x1aa8`）為空、`ComposerSubmit` 不觸發 `POST /messages`。
  - 後續改用 GPUI `Window::dispatch_event`（`0xb95c030`）或 `RichTextState`（`0x5fc36c0` / `0xb2df5c0`）寫入文字並觸發 `chat::ComposerSubmit`。

### 剛完成的實測與關鍵發現（`Discord.exe` `2.0.101989`，2026-12-22）
- **已實作行程內 Gateway `READY` / `GUILD_CREATE` / `GUILD_UPDATE` / `CHANNEL_CREATE` 被動索引（零 REST、零 token）**：
  - `crates/pv-loader/src/lib.rs` `observe_gateway_frame` → `embedded::ui_accesskit::ingest_gateway_dispatch(ev_name, d_val)`。
  - **Live 實測驗證成功**：`[ak] gw READY indexed 83 guilds, 5441 channels`！
  - `ui_accesskit::lookup_guild_name("1002598198377971722")` **成功反查出伺服器名稱**。
- **已實作方案 2（`ActionKind::ScrollDown` 虛擬化清單捲動 fallback）並修正 `accesskit-0.25.2::Action` enum**：
  - 從 `Discord.exe` `.rdata` `0x17e8c34e` 驗證完整 `Action` discriminant 順序：`Click=0x00, Focus=0x01, Blur=0x02, Collapse=0x03, Expand=0x04, ..., ScrollDown=0x0b, ScrollLeft=0x0c, ScrollRight=0x0d, ScrollUp=0x0e, ScrollIntoView=0x0f, ScrollToPoint=0x10, SetScrollOffset=0x11, SetTextSelection=0x12, SetValue=0x14, ShowContextMenu=0x15`（原本誤將 `ScrollDown` 寫成 `0x11`）。
  - Live 實測結果：捲動 `rail-guild` 節點 **16 次後沒有 crash**，但目標伺服器仍未出現（表示 GPUI 的 `ActionHandler::do_action` 可能把 `ScrollDown` 派發到 `rail` 捲動容器而非單一 `rail-guild` 按鈕，或未在 `rail-guild` 上處理 `ScrollDown`）。
- **已定位方案 1（行程內導覽函式）線索**：
  - `.rdata` `0x171f772a`: `discord_desktop_workspace::nav::workspace_new::<impl Workspace>::select_guild_after::{{closure}}`
  - `.rdata` `0x143ca181`: `rail-guild`（被 `.text` `0x26b2809` 引用）
  - `.rdata` `0x143be612`: `guild-rail`
  - `.rdata` `0x1463a037` / `0x141ba98e`: `quick-switcher`
- **Live 驗證結果（2026-12-22，最新 `3e22311` Release DLL）**：
  - 全部 20 個 hook（含 `sigscan::resolve_hook` 自動定位）於 `local/phoenix-iso-test/Discord.exe` `2.0.101989` **一次性全部安裝成功、零錯誤、零 crash**；MCP 自動啟動於 `127.0.0.1:38421/mcp`，Gateway `READY` 索引 **83 guilds / 5443 channels**。
  - **關鍵驗證：`send_message`（`ui_interaction`）目前只是 `sent: true` 假陽性，尚未真正送出 `POST /messages`**：
    - 實測對 `1266389313575452723` 送出 `pv-verify-010440`：`[ak-nav]` 成功匹配 `/channels/@me/1266389313575452723`、`[ak-cmp] sending via composer id=0x608800f2ea3b1c33`，`send_message` 回傳 `status: "ok", sent: true`。
    - 但檢查 `http_send` 日誌 **無任何 `POST /messages`**，且 `list_messages` 等待 3 秒後仍只有舊訊息，證實 `Focus` → `SetValue` → `Click` 對 `chat-composer` **不會觸發送出**。
    - 原因方向：`handle_accessibility_action` (`0xb963fa0`) fallback 只處理 `Click`/`Focus`/`Blur`，而 `chat-composer` 需透過真正的 GPUI `input`/`Enter` 事件或 `SendMessage` / `composer-send-fg` 對應 action 送出。
  - **關鍵逆向發現：`dispatch_action_on_node` (`0xb96a100`) 與 `DispatchTree::dispatch_path` (`0xcf9e590`) 完整機制**：
    - `0xb96a100`（callers: `0xb8964d9`, `0xb95f446`, `0xb9690bd`）先呼叫 `0xcf9e590` 沿 `[window + 0xa80 + 0x50]`（stride `0x80`，長度 `[window + 0xa80 + 0x58]`，offset `+0` `has_parent: u8`、`+8` `parent_id: usize`）建立從目標節點往上走到根節點的 `dispatch_path`。
    - 接著呼叫 `action_vtable + 0x18` 取 `TypeId`，先查 `cx + 0x3e8`（`global_action_listeners` hash table），再沿 `dispatch_path` 派發至 `window + 0x2f20` 的 node listeners。
    - **已驗證修正（2026-12-22）**：`dispatch_action_on_node` (`0xb96a100`) 呼叫 `[action_vtable + 0x18]` 並傳入 `rcx = &mut TypeId`（sret），實測反組譯證實 `0x1720_f128 + 0x18 = 0x8ac8e80` 寫入 `nav::QuickSwitcher` TypeId（`0xbf26ddeb900bc320, 0x0c7242801b5cf6ee`）、`0x1490_1450 + 0x18 = 0x61318f0` 寫入 `chat::ComposerSubmit` TypeId（`0xb49fa65450be7f13, 0xa867f8ac3bfd0108`），因此 **`0x1720_f128` / `0x1720_e4e8` / `0x1490_1450` 才是正確的 dispatch vtable**（`0x1724_b398` / `0x1724_a758` 的 `+0x18` 是 `name()`，不可傳給 `0xb96a100`）。
    - 同理 `chat::ComposerSubmit` listener (`0x5f66d10`) 比對 `[action_vtable + 0x18]` 後呼叫 `0x5f15360`。
  - 測完已停止 `local/phoenix-iso-test/Discord.exe` 並還原 `local/iso-bundle/mcp-settings.json` 至 `api_request` / `require_approval: true`。
- **自動定位與 Build ID（2026-12-22）**：
  - `crates/pv-loader/build.rs`：每次建置自動遞增 `target/.pv_build_count` 並產生 FNV-1a 短雜湊，透過 `PV_BUILD_COUNT` / `PV_BUILD_ID` / `PV_BUILD_LABEL` 編譯期注入，顯示於 Vencord 分頁（`pages.rs`）。
  - `crates/pv-loader/src/sigscan.rs`：`resolve_hook(base, rva, expected_prologue, fallback_sig)`（先 O(1) 檢查 RVA，不符才掃 `.text` 唯一簽章，fail-closed）。
  - **已推廣至專案內全部 20 個 hook（`Discord.exe` `2.0.101989` 驗證 20/20 唯一精確命中）**：
    - `lib.rs` / `build.rs` (`HookSpec`)：`http_send` (20B), `http_poll` (20B), `gateway_send_text` (28B), `gateway_inflate` (40B), `gateway_frame` (32B), `mana_set_global` (40B), `mana_theme_sync` (48B), `overlay_render` (20B), `rust_alloc` (16B), `pending_delete_record` (48B)。
    - `embedded/message_logger_ui.rs`：`message_row_render` (16B), `body_colors_build` (72B)。
    - `embedded/context_menu.rs`：`open_context_menu` (80B)。
    - `embedded/section.rs`：`settings_section` (48B), `settings_title` (16B), `developer_render` (96B)。
    - `embedded/sidebar.rs`：`list_call` (16B)（並移除未使用的 `read_bytes` import）。
    - `embedded/ui_accesskit.rs`：`accesskit_update` (40B), `accesskit_adapter_new` (40B), `gpui_handle_a11y_action` (48B)。
  - 技術文件已同步至 `docs/technical/mcp-ui-mode-2.0.101989.md`。
- **已完成 `ActionHandler` vtable 與完整派發鏈（`Discord.exe` `2.0.101989`）**：
  - Captured vtable RVA：`0x18a787d0`（`+0x00` drop `0xf04d8d0`、`+0x08` size `0x18`、`+0x10` align `0x08`、`+0x18` `do_action` `0xee9c810`）。
  - Live 驗證 inner callback：`[action_data + 0x20]` vtable RVA `0x17e8a590`，`inner_fn_rva = 0xb8b0cc0`（log: `queuing accessibility action for window ...` at `.rdata` `0x17e82dec`）。
  - `0xb8b0cc0` 呼叫 `0xcf36280` 消費 `ActionRequest`（確認 `data_tag == -1` 為 None、`data_tag == 1` 為 Value，offset `+0x00` / `+0x40` layout 與 `RawActionRequest` 一致）。
  - 消費端 `0xcfe4d80` → `0xcfe4ed4`（log: `handling accessibility action for window ...` at `.rdata` `0x17e8294b`）→ `0xb81fe30`（`gpui/src\window.rs`）→ `0xb885800`。
  - **關鍵發現！GPUI 真正處理 `ActionRequest` 的函式是 `0xb963fa0`**（引用 `Unhandled a11y action: ` at `.rdata` `0x17e88ff0`）：
    - 先在 `[window + 0x2918]` 的 hash table 查該 `NodeId` 註冊的 custom action handler；若有註冊且 `action_byte` 符合就呼叫 `[entry + 0x08]` vtable `+0x20`。
    - 若沒有 custom handler，fallback **只處理 `0`（Click）、`1`（Focus）、`2`（Blur）**，其餘一律走 `0xb96440f` 印出 `Unhandled a11y action:` 直接忽略！
    - **這直接解釋了為什麼對 `rail-guild` 送 `ScrollDown`（`0x0b`）與 `ScrollIntoView`（`0x0f`）沒有反應**：`rail-guild` 按鈕沒有註冊 `ScrollDown` handler，而 GPUI 核心 fallback 只處理 `Click`/`Focus`/`Blur`。
  - **已 live 驗證 `accesskit::Node + 0x70` 為 `actions: u32` bitmask**：
    - `rail-home` / `rail-guild`：`actions = 0x3`（`Click | Focus`，**沒有** `ScrollDown`/`ScrollIntoView` bit）。
    - `user-panel-account`：`actions = 0x1b`（`Click | Focus | Collapse | Expand`）。
    - 已在 `ui_accesskit.rs` 新增 `CachedNode.actions` 與 `supports_action(ActionKind)`，並在 `ui_backend.rs` 僅對真正宣告 `ScrollDown`/`SetScrollOffset` 的節點派發捲動。
- **方案 1 的重大突破（Discord Phoenix 內建 GPUI Action Registry 與派發入口）**：
  - `nav::JumpToGuild`（`.rdata` `0x1721f996` / `0x17253f99`）：Action vtable `0x1724a758`（`name()` = `0x8da69f0`、`type_id` = `f4 59 1b 3f e6 31 70 7a ef 53 d3 e3 26 d2 ec 01`、size = `8`、align = `8`）。
  - `nav::QuickSwitcher`（`.rdata` `0x172217f8` / `0x172546cb`）：Action vtable `0x1724b398`（`name()` = `0x8db5a00`、`type_id` = `20 c3 0b 90 eb dd 26 bf ee f6 5c 1b 80 42 72 0c`、size = `0`、align = `1`）。
  - `Window::dispatch_action` 外層入口已定位：`0xb8b5fd0`（引用 `"dispatching action for window "` at `.rdata` `0x17e82d05`，closure vtable `0x17e808c0` → `0xb8b2ee0` → `0xb896340`）。
  - AccessKit `handle_accessibility_action`：`0xb963fa0`（caller: `0xb893ba3` / `0xb897593`），`rcx = window: &mut Window`、`rdx = &ActionRequest`、`r8 = cx: &mut App`。
  - `0xb885800` 是 `0xb81fe30`（`gpui/src\window.rs`）呼叫的 `handle_accessibility_action` 排程包裝。
  - 其他：`nav::OpenChannelTab`、`quickswitcher::OpenQuickSwitcher`、`quick_switcher::SelectNextResult` / `ClearQuery`。
- **已確認 `rail-guild` / 導覽相關 `.rdata` 線索**：
  - `ConjureRailFolder`、`rail-guild`（`0x143ca181`）、`rail-guild-tab-`（`0x143ca18c`）、`rail-add-menu`。
  - `guild_rail`（`0x143bea69`）、`discord-desktop-guild-rail-view/src\discodo.rs`（`0x143be612`）。
  - `open_guild`（`0x171f761e`）、`open_channel_link_as`（`0x171f76a2`）、`select_guild_after`（`0x171f772a`）。
- **Live 驗證大突破（2026-12-22，`local/phoenix-iso-test/Discord.exe`）**：
  - **三個行程內 hook 全部成功安裝並命中（ZERO crash）**：
    - `ui_accesskit: hooked accesskit_update at RVA 0xf0a01a0`
    - `ui_accesskit: hooked accesskit_adapter_new at RVA 0xda494c9`
    - `ui_accesskit: hooked gpui_handle_a11y_action at RVA 0xb963fa0`
  - **`[ak-gpui]` 成功在 GPUI UI 執行緒直接派發 `Action`！**：
    - `[ak-gpui] #1: dispatch nav::JumpToGuild(1002598198377971722) window=0x... cx=0x...` ✅
  - **查明 `nav::JumpToGuild` 參數語意（`.rdata` `0x1721f996` doc string）**：
    - `` `JUMP_TO_GUILD`: Ctrl/⌘ + 1–9, the Nth rail entry: Home, then Favorites while it shows, then the servers (folders flattened). ``
    - 它是 **rail 索引**（`1..N`），**不是** guild snowflake ID。
  - **Live 驗證進展（2026-12-22，`local/phoenix-iso-test/Discord.exe`）**：
    - `abi_log` 上限自 `128` 調高至 `512`（`src/lib.rs`）後完整看到 `[ak-gpui]` / `[ak-nav]` / `[ak-qs]` 輸出。
    - **`DispatchTree` live 驗證**：`[window + 0xa80 + 0x58]`（`0xad8`）= `nodes.len()`，實測 `tree_len=3817`。
    - **`nav::QuickSwitcher` 在 UI 執行緒成功呼叫（無 crash）**：`[ak-gpui] #1: dispatch nav::QuickSwitcher window=0x... cx=0x... tree_len=3817 node=3816`，但未彈出 modal（可能需使用真正的 root/active `DispatchNodeId`，或查 `nav::QuickSwitcher` listener 註冊點）。
    - **重大發現**：AccessKit 樹中 `role=0x5`（Link）節點的 `placeholder` 欄位（待確認實際 PropertyId，可能是 `url`/`href`）直接包含頻道路由，例如 `"/channels/@me/<channel_id>"`，`actions=0x3`（`Click | Focus`），即使 `author_id` 為空也能直接點擊進入！
    - **端到端 UI 送訊實測成功（2026-12-22，`local/phoenix-iso-test/Discord.exe`）**：
      - `send_message`（`mode: "ui_interaction"`, `require_approval: false`）回傳 **`status: "ok"`、`method: "embedded_accesskit"`、`sent: true`**！
      - 日誌佐證：
        - `[ak-nav] matched channel link route id=0x56195c45e57def5d href="/channels/@me/<channel_id>"`
        - `[ak-cmp] sending via composer id=0xbe4970a7dbf3ce92`
      - 已停止隔離複本行程並還原 `local/iso-bundle/mcp-settings.json`（`mode: "api_request"`, `require_approval: true`, `disabled_tools: []`）。
    - **下一步**：
      1. 確認 `nav::QuickSwitcher` 真正註冊在哪個 `DispatchNodeId` / `cx` table（讓任意 83+ 伺服器也能透過 Quick Switcher 開啟並跳轉到 `guild_id` `1002598198377971722`）。
      2. 確認 `chat-composer` `SetValue` + `Click` 是否真的把文字送出到伺服器（若需要 `Enter` / 送出按鈕，補上送出觸發）。
      3. 將最新 `ActionHandler` / `DispatchTree` / `role=0x5` route 發現補進 `docs/technical/mcp-ui-mode-2.0.101989.md`。
1. **Live 實測驗證成功（2026-12-22，`local/phoenix-iso-test/Discord.exe`）**：
   - `ui_accesskit` 兩個 hook 皆成功安裝並命中（`0` 外部 `IUIAutomation` / `HWND` / `PostMessageW`）：
     - `[ak] adapter_new #1: captured ActionHandler data=... vtable=... focused=0`（成功擷取 `ActionHandler` fat pointer！）
     - `[ak] update #1..#39: nodes=7..437 has_tree=true tree_id=(0x0,0x0)`
   - Live `[ak-prop]` **直接鎖定 `accesskit::Node` (`0x80` bytes) 真實欄位與 `PropertyId`**：
     - `node + 0x00`: `cap: u64`
     - `node + 0x08`: `props_ptr: *const PropertyValue`（每個元素 `0x28` bytes）
     - `node + 0x10`: `props_len: u64`
     - `node + 0x18`: `indices: [u8; 0x57]`（未設定的 slot 全填 `0x57`）
     - `node + 0x7c`: `Role` (`u8`，例如 `0x09` = Button)
     - `node + 0x7d`: `flags` (`u8`)
     - `PropertyId 0x0f`: `Label` / accessible name（`rail-home`、`rail-guild` 皆位於此 slot）
     - `PropertyId 0x11`: `Description` / secondary label（`0xda447be` 證實）
     - `PropertyId 0x13`: `AuthorId`（`AutomationId`，例如 `"rail-home"`、`"rail-guild"`）
     - `PropertyId 0x1c`: `Value`（`0xda45228` 證實）
   - Live MCP 工具實測結果（`mode = "ui_interaction"`，零 REST、零 token）：
     - `get_current_user` → `{"source":"embedded_accesskit","display_label":"管理個人資料和狀態"}` ✅
     - `get_basic_guild` → 成功讀出多個 `visible_guilds`（包含 `未讀訊息`、`提及` 狀態）✅
     - `list_private_channels`（開啟時）→ 成功透過 `ActionHandler::do_action(ActionKind::Click)` 點擊 `rail-home` 並回傳 `ok`（**無 crash！**）✅
     - `disabled_tools = ["list_private_channels"]` → `tools/list` 從 `257` 過濾為 `256`、`tools/call` 回傳 `tool_disabled` ✅
     - `send_message` (`dry_run: true`) → `approval_would_be_required: true, mode: "ui_interaction"` ✅
     - `get_guild_audit_log` → `unsupported_in_ui_mode` ✅
     - `mcp-audit.jsonl` 詳細審計日誌正常記錄 `tool_called`（含 `mode`、`outcome`、`risk`、`duration_ms`、`args`）✅
   - 已停止所有 `local/phoenix-iso-test/Discord.exe` 複本行程並恢復 `local/iso-bundle/mcp-settings.json` `mode: "api_request"`, `disabled_tools: []`。
2. **`WindowsWindow` AccessKit 欄位布局**（`0xf0a01a0` 以 `rcx = *const *mut WindowsWindowInner` 呼叫；`0xf074000` `handle_wm_getobject` 傳入 `rcx = win + 0x10`）：
   - `win + 0x1980`：`RefCell` borrow counter（`0` 未借用、`-1` 可變借用）。
   - `win + 0x1988`：`Option<accesskit_windows::Adapter>`（tag `0xff` 為 None、`0` 為 inactive、`1` 為 initial、`2` 為 active）。
   - `win + 0x19a8`（`r15 + 0x1998`）：`ActivationHandler` fat pointer `(data, vtable)`，`0xf03fa9e` 呼叫 `vtable[5]` (`+0x28`) `request_initial_tree`。
   - `0xf0a01a0` vtable slot 位於 `.rdata` `0x18a4e1e8`，prologue：`55 56 57 53 48 81 ec 28 01 00 00 48 8d ac 24 80 00 00 00 48 c7 85 a0 00`（已加入 `build.rs` `PROFILE_101989.rva_accesskit_update`）。
   - `0xf03f040`（`Adapter::update_if_active`）prologue：`55 41 57 41 56 56 57 53 48 81 ec 58 05 00 00 48 8d ac 24 80 00 00 00 48`。
   - `0xda494c9`（`AdapterInner::new`）只有兩個呼叫點（`0xf03fb61`、`0xf03fd4c`），prologue：`55 41 56 56 57 53 48 81 ec a0 05 00 00 48 8d ac 24 80 00 00 00 48 c7 85`（已加入 `build.rs` `PROFILE_101989.rva_accesskit_adapter_new`）。
2. **`TreeUpdate`（`0x68` bytes，位於 `0xf0a01a0` 的 `rdx`）**：
   - `+0x00`：`Vec<(NodeId, Node)>`（24 bytes：`cap`, `ptr`, `len`；每個元素 stride `0x88` bytes，`0x12130eda` 證實）。
   - `+0x18`：`Option<Tree>`（56 bytes，`0xfffffffffffffffe` 為 `None`）。
   - `+0x50`：`TreeId`（16 bytes，`0` = `TreeId::ROOT`）。
   - `+0x60`：`focus: NodeId`（8 bytes）。
   - 注意：即使 `win + 0x1988 == 0xff`（`Adapter` 尚未啟用），`0xf0a01a0` 仍會收到 live `TreeUpdate`（之後跳到 `0xf0a02c2` drop），所以 hook 在呼叫 original **之前**即可擷取完整更新！
3. **`ActionHandler::do_action` 分派（`AdapterInner`，`0xda494c9` 配置 `0x2d0` bytes）**：
   - `AdapterInner::new(rcx=hwnd, rdx=*mut Tree, r8=action_handler.data, r9=action_handler.vtable, stack+0x20=is_focused: u8) -> *mut AdapterInner`。
   - `AdapterInner + 0x10`：`action_handler.data`（`Arc` 指標，drop 時 `lock dec`）；`+ 0x18`：`action_handler.vtable`。
   - `vtable + 0x10` 為 alignment，`vtable + 0x18` 為 `fn do_action(&mut self, request: ActionRequest)`（經 CFG `0x1aec11a0` 呼叫）。
   - `ActionRequest`（`0x48` bytes，棧上建構）：`+0x00` `ActionData` discriminant（`0xffffffff` None、`1` Value(`String`: `+0x08` ptr, `+0x10` len?)、`2` NumericValue(`f64`)）、`+0x18..+0x38` target tree/node、`+0x38` extra、`+0x40` `u8` `Action` discriminant（`0x00`=`Click`、`0x01`=`Focus`、`0x0f`=`ScrollIntoView`、`0x12`=`ShowContextMenu`?、`0x14`=`SetValue`）。
4. **`accesskit::Node` 與 `PropertyValue` 布局（`0x1212af0b` / `0x11325851` / `0x11d76cbd`）**：
   - `0x12130eda` 證實 `(NodeId, Node)` stride `0x88`：`+0x00` `NodeId` (`u64`)，`+0x08` `Node` (`0x80` bytes)。
   - `0x1212af0b` / `0x61d2220` / `0x113258d9` 證實 `PropertyMap` values 每個元素 stride `0x28` (40) bytes，`PropertyValue` tag 在 `+0x00`：
     - Tag `3`：`String`（`+0x10` ptr, `+0x18` len，`0x11d76984`）
     - Tag `4`：`f64`（`+0x08`，`0x11d76a1f`）
     - Tag `5`：`f32`（`+0x04`，`0x11d76a02`）
     - Tag `6`：`usize`（`+0x08`，`0x11d76acc`）
     - Tag `10` (`0x0a`)：`Box<str>`/string slice variant（`+0x10` ptr, `+0x18` len，`0x11d769a3`）
     - Tag `11` (`0x0b`)：`u8` enum（`+0x01`，`0x11d76a3d`）
   - `0x1212c100`..`0x1212c950` 證實 `PropertyId` 部分值（`0x1c`/`0x20`=`rowindextext`/`0x21`=`colindextext`/`0x22`=`braillelabel`/`0x23`=`brailleroledescription`/`0x53`=...）。
   - `accesskit_windows` `NodeState` 欄位：`+0x28` props ptr、`+0x30` props len、`+0x38` indices (`[u8; 0x57]`)、`+0x98`/`+0x99` flags、`+0x9c` `Role`。
   - `.rdata` 中已知 `AutomationId` 字串存在：`rail-home` (`0x143c9732`), `rail-guild` (`0x143ca181`), `sidebar-channel` (`0x1462527c`), `channel-actions-` (`0x1702d8dd`), `chat-messages-` (`0x14952780`), `message-content-` (`0x1495f3ae`), `chat-composer` (`0x148f7f42`), `user-panel-account` (`0x1a605905`)。

### 已確認的工作區狀態
- `crates/pv-loader/src/build.rs` 已新增 `rva_accesskit_update` (`0x0f0a_01a0`) 與 `rva_accesskit_adapter_new` (`0x0da4_94c9`) 及其 prologue。
- `crates/pv-loader/src/embedded/pages.rs` 為 UI 修改，暫留工作區待使用者確認後再 commit。
- 工作區另有未提交的 `mcp.rs`、`catalog.rs`、`exec.rs`、`exec/tests.rs`（`disabled_tools` 與詳細審計日誌）與 `ui_backend.rs`。

### 核心檔案與資源清單
- `crates/pv-loader/src/embedded/mcp/ui_backend.rs`：待重寫為純行程內嵌入式 UI backend。
- `crates/pv-loader/src/build.rs`：`BuildProfile` RVAs 與 prologue 驗證（`PROFILE_101989`）。
- `crates/pv-loader/src/embedded.rs` + `embedded/gpui.rs`：嵌入式 hook 入口與 GPUI helper。
- `crates/pv-loader/src/embedded/pages.rs`：原生 GPUI `MCP` 分頁（待確認 commit）。
- `crates/pv-loader/src/embedded/mcp.rs` + `mcp/`：`catalog.rs`、`exec.rs`、`exec/tests.rs`。
- `docs/technical/mcp-ui-mode-2.0.101989.md`：技術報告（待補上行程內 AccessKit ABI 逆向結果）。
- `local/phoenix-iso-test/` + `local/iso-bundle/` + `local/tools/launch_iso.ps1`：隔離測試複本（目前無 `phoenix-iso-test` 行程運行）。

## 下一步（依序）
1. 待使用者確認 `crates/pv-loader/src/embedded/pages.rs` 的 GPUI `MCP` 分頁 UI 變更後提交並推送。
2. 若後續需要更完整的 UI 操作能力，可在 `ui_backend.rs` 支援依 `guild_id` / 選單導覽（例如新增獨立的 `ui_select_guild` 或讀取目前開啟頻道）並在隔離複本實測。
