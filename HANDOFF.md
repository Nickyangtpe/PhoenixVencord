# HANDOFF.md — PhoenixVencord 交接報告

> 本檔只保留**目前狀態、仍需要的資源、已排除方向與下一步**。歷史紀錄已歸檔至 `local/notes/handoff-archive-2026-12-23.md`（更早紀錄在 `local/notes/handoff-archive-2026-12-21.md`，皆由 git 忽略）。

最後更新：2026-12-23 08:35（Build #89 已修復並隔離驗證「開啟設定即閃退」：移除 Build #86 加入的 `-C control-flow-guard=y`；已提交並推送 commit `c1746c4`（`pv-loader` 93 tests、`pv-inject` 2 tests 全數通過））

## 目前進行中

### Phase 3 — 開啟設定閃退診斷與修復（Build #89，2026-12-23 已修復）

- **目前狀態：Build #89 已修復並通過隔離實測**。
  - **根因（已證實）**：Build #86 (`bfc5876`) 加入全域 `-C control-flow-guard=y`，使 `pv_loader` 內所有函式指標呼叫改走 `__guard_dispatch_icall_fptr`。開啟設定擴充 sidebar 時，`sidebar::extend_sidebar_list`（`.pdata` `0x0d1b90..0x0d32fb`）內聯 `clone_captures` 於 `pv_loader.dll+0xd300b` 間接呼叫 `clone_weak`；目標 `Discord.exe+0x0b8f97a0`（`PROFILE_101989.rva_clone_weak`，`BuildProfile+0x2f0`）不在 `Discord.exe` 的 `GuardCFFunctionTable`（`GuardFlags=0x10500`, RVA `0x1adf5abc`, count `208308`, 4-byte stride）內，立即觸發 `FAST_FAIL_GUARD_ICALL_CHECK_FAILURE`（`0xC0000409`，`params=[0xa]`）。
  - 外部 watcher（`StackWalk64` + `SymInitialize` 已完成，`dbghelp init ok=1 err=0`）記錄：`second-chance pid=29520 code=0xc0000409 flags=0x1 params=[0xa] ... bt=[#0 ntdll+0x127670 | #1 ntdll+0x14bd4d | #2 ntdll+0x127488 | #3 pv_loader.dll+0xd3011 | ...]`；`0xd3011` 即 `__guard_dispatch_icall_fptr` 呼叫的下一條指令，`rcx=&out`、`rdx=donor+0x38`。
  - 因為 fastfail 發生在 200ms `abi_log` flush 前，`[emb] on_list_call` 等排隊日誌全部遺失；VEH 也不會執行，所以沒有 `[crash-veh]`/`[crash-panic]`。
  - 對照實驗（`local/tmp/cfgdll`）：CFG 插樁 host 透過函式指標呼叫**未啟用 CFG** 的 DLL 匯出函式成功（`result=42`）；Windows 一般 CFG 模式會把非 CFG 模組視為有效呼叫目標。Build #84/#85 崩潰實際是 `MenuItem` layout/refcount 問題，與回呼 CFG 無關。
- **修復內容**：
  - 刪除 `.cargo/config.toml`（移除 `-C control-flow-guard=y`；Build #86 回歸來源）。
  - `cargo build --release --offline` 重建；`pv_loader.dll` 變為 `DllCharacteristics=0x160`、`GuardFlags=0x100`、`GuardCFFunctionCount=0`、`4,270,080` bytes。
  - 已同步 `local/PhoenixVencord-Beta/`（`pv_loader.dll`、`pv_loader.pdb`、`pv-inject.exe` `342,016` bytes、`pv-launcher.exe`/`PhoenixVencord.exe` `1,483,776` bytes、`pv-proxy.exe` `2,897,408` bytes）與 `local/iso-bundle/`（`pv_loader.dll`、`pv_loader.pdb`、`pv-inject.exe`）。
- **Build #89 隔離驗證（PID `29060`，`local/iso-bundle/pv-loader.log`）**：
  - `local/tools/launch_iso.ps1` + `Ctrl+,`：行程持續存活 `Responding=True`；日誌出現 `[emb] on_list_call: ... cap=Some(32) ... len=Some(30)` 與 `[emb] sidebar extended: client_rows=19 donor_icon=659 new_len=Some(40)`；截圖 `local/iso-bundle/window-build89-settings.png` 顯示設定視窗正常開啟；無 `[crash-watch]` 例外、無 `[crash-veh]`。
  - 右鍵訊息：`[ctx] menu labels=14 kind=Message injected=3`；截圖 `local/iso-bundle/window-build89-ctx-scroll.png` 顯示三個自訂項目（`Toggle Deleted Highlight`/`View Edit History`/`Clear Message History`）與原生左側圖示；點擊 `Toggle Deleted Highlight` 後選單關閉、訊息列樣式切換（`window-build89-click.png`），行程仍存活、無崩潰，證明 Discord 對非 CFG `pv_loader.dll` 回呼的間接呼叫正常通過。
- **下一步**：
  1. 實測 `View Edit History`、`Clear Message History` 功能與 `HistoryModal` 互動。
  2. 補上 `[emb]` 同步 append+flush 日誌（輔助未來診斷，非目前阻塞）。
  3. 詳細技術紀錄見 `docs/technical/message-logger-native-ui-2.0.101989.md`（Build #89 章節）。
- **已完成 — 外部 crash handler（`pv-inject` crash watcher）**：
  - `pv-inject.exe --crash-watch <pid> [log]`：`DebugActiveProcess` + `DebugSetProcessKillOnExit(FALSE)`，所有例外回 `DBG_EXCEPTION_NOT_HANDLED`（保留 in-process VEH）；記錄 first-chance 致命例外、second-chance 例外（代碼/flags/位址/params/RAX..R15/RIP/RSP/raw stack + dbghelp `StackWalk64` unwind backtrace）、`EXIT_PROCESS` exit code；`PV_CRASH_DUMP=1` 可存 MiniDump。
  - 注入成功 ResumeThread 後自動 detached 啟動 watcher（`PV_NO_CRASH_WATCH=1` 停用），日誌寫入 `PV_LOG`（未設定時寫 `pv-inject.exe` 同目錄 `pv-crash.log`）。`bad_delay.exe` 實測 first-chance `0xC0000005`、second-chance `0xC0000409`、minidump 49,313 bytes、exit `0xC0000409`；隔離 Discord 成功捕捉真實 fastfail 並以 `StackWalk64` 定位呼叫端。
  - 已知限制：watcher 在 `ResumeThread` 後才 attach，若目標在 attach 前瞬間死亡會 `attach failed`；`ntdll` 位址解析以模組 SizeOfImage + slack 近似；`SymInitialize(h_process, null, TRUE)` 對目標行程符號解析依 dbghelp 搜尋路徑（隔離 bundle 已放 `pv_loader.pdb`）。

### Phase 3 — `MessageLogger` 原生右鍵選單修復與原版對齊

- **最新問題回報（2026-12-23，安裝版 `%LOCALAPPDATA%\PhoenixVencord\pv-loader.log`）**：
  - 使用者回報安裝版嘗試開啟設定時閃退；檢查 `%LOCALAPPDATA%\PhoenixVencord\pv_loader.dll` 確為 Build #88（`4,280,320` bytes）。
  - `pid=13608` 正常運作至 `tick=1525`（`ws=793MB private=252MB`, `[ctx] menu labels=12 kind=Message injected=3`）；`pid=17812` 止於 `tick=18`（`ws=800MB private=263MB`），**尾端沒有 `[crash-veh]`**，Windows Application Event Log 也沒有 `Discord.exe` `Id=1000` 紀錄。
  - 舊日誌的 8 筆 `[crash-veh]`（`pid=4624..23548`，皆在 `0x7ffb0f27c051`）堆疊全都在 `Discord-original.exe+0x6405314 -> +0x632b612 -> +0x6329af1`（context menu 的 `__guard_dispatch_icall_fptr` `0x1aec11a0` 呼叫 `[vtable+0x28]`），發生在啟用 `-C control-flow-guard=y` 之前；Build #88 開設定無 `[crash-veh]`，需在隔離複本實際點擊開啟設定重現（或確認是否為 `__fastfail`/`0xc0000409`）。
- **目前狀態**：**Build #88 圖示已實機截圖驗證通過**（commit `bf29cfb`）。
  - 隔離複本 `local/phoenix-iso-test/Discord.exe`（`2.0.101989`）右鍵訊息穩定顯示與原生 `複製訊息 ID` 對齊的三個項目（左側原生圖示、右側無佔位符號、無崩潰）：
    - `ml-toggle-style` -> `287`（`Eye`）
    - `ml-view-history` -> `449`（`PaperClock`）
    - `ml-remove-history` -> `138`（`ClockX`，紅色 danger 樣式）
    - `vc-ml-clear-channel` -> `648`（`Trash`）
    - 其他 -> `0xFFFF`（`None`）；右側圖示 `item + 0x1fe` 維持 `0xFFFF`。
  - `local/iso-bundle/pv-loader.log` 連續記錄 `[ctx] menu labels=12 kind=Message injected=3`，**0 筆 `[crash-veh]`**。
  - 離線測試：`cargo test -p pv-loader --offline -- --test-threads=1`（**93 passed, 0 failed**）。
  - Release 建置：`target/release/pv_loader.dll`（`4,280,320` bytes，`DllCharacteristics = 0x4160`，`GuardCFFunctionCount = 923`），已同步 `local/PhoenixVencord-Beta/pv_loader.dll` 與 `local/iso-bundle/pv_loader.dll`。
- **已驗證的關鍵技術結論**（詳見 `docs/technical/message-logger-native-ui-2.0.101989.md`）：
  - **目標身分**：`..\IDA\Discord-original.exe` 與 `local/phoenix-iso-test/Discord.exe` 為同一檔案（`569,340,856` bytes，SHA-256 `12419bc30b7ed74ed5d02dbbf6da0a9ae6df7266c8d2153a9c93f461b2737085`）。
  - **Windows CFG（Build #89 修正）**：Build #86–#88 曾於 `.cargo/config.toml` 啟用 `-C control-flow-guard=y`，但造成 pv_loader 對 Discord 內部非 GFIDS 函式的間接呼叫 fastfail；Build #89 已移除該檔。實測非 CFG 的 `pv_loader.dll` 回呼（`on_menu_item_click`）仍可被 Discord 正常間接呼叫，右鍵三個項目顯示與點擊皆正常。
  - **Canonical `MenuItem::Action`（`0x220 = 544` bytes，零借用指標）**：
    - `write_bytes(dest, 0, item_size)` 清零起始緩衝。
    - `+0x00`: `tag = 2`（Action）、`+0x08`: `slot_kind = 0`、`+0x10`: leaked `MenuItemRcBox`、`+0x18`: 6-slot CFG vtable `[noop_drop, 16, 8, on_click, on_click, on_click]`。
    - `None` sentinels（由 `sub_148BCEDAC` / `sub_148D4D1DC` / `sub_14A9FBAE0` 反編譯證實）：`+0x20 = -2i64`、`+0x88 = 2`、`+0xa8 = 0xff`、`+0xe0/+0xf8/+0x110/+0x128/+0x140/+0x158/+0x178 = 0xff`、`+0x1f8..+0x200 = u64::MAX`（`0xFFFF` = `None<Icon>`，清零成 `0` 會渲染 `'A'` 字形）。
    - `+0xb0`: 靜態 `SharedString`（`form = 0x18`）；`+0xc8`: inline `element_id`（`[len, bytes...]`）；`+0x20e`: `variant`（`2` = danger、`0` = default）。
- **已排除的方向（避免重複踩坑）**：
  - **Build #83 停用 `NATIVE_CONTEXT_MENU_INJECTION_ENABLED`**：使用者明確否決（要求保留三個右鍵項目）。
  - **Build #84 全清零 `MenuItem` 不填 `None` sentinel**：`item + 0x178` 變 `0`（`Some`），崩潰於 `Discord.exe+0x8d4c100`（`inc qword ptr [r8]`，`target=0x0`）。
  - **Build #85 克隆 `vec[0]` 作為基底**：未增加 refcount 複製 `SharedString`/`Rc`/`Vec` 指標，釋放時於 `Discord.exe+0x344e`（`SharedString::drop`，`item + 0xe0`）double-free。

### 已完成的基礎與其他模組（摘要）

- **Phase 1（基礎設施收斂，Build #67）**：`embedded/widgets.rs`、`hook_registry.rs`、`embedded/keys.rs`、`embedded/pages/` 拆分完成。
- **Phase 2（MCP API/UI 閉環，Build #71）**：Loopback JSON-RPC 2.0、per-run token 認證（`mcp-auth-token`）、`pv_debug_status` / `pv_debug_logs` / `pv_debug_ui_tree`、Gateway `READY` 被動索引與 AccessKit UI backend；詳見 `docs/technical/mcp-api-mode-2.0.101989.md` 與 `docs/technical/mcp-ui-mode-2.0.101989.md`。
- **Build #80~#81 ABI 稽核待處理項目**：
  - `pv_loader.dll+0x230a9f`（`from_utf8` 未檢查可讀性）已於 Build #80 修復。
  - `hover_bar_detour` 在 `cap < 2` 時不可寫 `[div_inner+0xb8]`（內聯 `AnyElement` 資料）。
  - `open_context_menu_detour` sret 回傳值需與原生 `mov rax, rsi` 契約對齊。

## 重要資源與工具

- **技術文件索引**：`docs/technical/README.md`（9 份技術報告）。
- **IDA Pro 9.4（無 `.i64` 直跑）**：`%APPDATA%\Hex-Rays\IDA Pro\idat.exe -A -a -c -o<tmp.i64> -S<script.py> ..\IDA\Discord-original.exe`（腳本內需呼叫 `ida_auto.plan_and_wait(ea_start, ea_end)`，完成後刪除 `local/tmp/*.i64`）。
- **近期反編譯輸出（`local/notes/`，git 忽略）**：
  - `decompiled_context_menu_cpp.c`（`open_context_menu`、`transform_items_633772a`、`submenu_thunk_64052e0`、`wrap_closure_60a8fc5`、`drop_item_62f983c`、`drop_props_630a87b`）
  - `decompiled_crash_344e.c`（`sub_148BCEDAC`、`sub_148BC0EF5`、`sub_148BD9BA2`、`sub_146329E6C`、`sub_148D4BD06`）
  - `decompiled_render_props.c`（`sub_148D4D1DC`）
  - `decompiled_a9fbae0.c`（`sub_14A9FBAE0`）
  - `handoff-archive-2026-12-23.md`（完整歷史交接封存）
- **隔離測試環境**：`local/tools/launch_iso.ps1`、`local/phoenix-iso-test/Discord.exe`、`local/iso-bundle/pv_loader.dll`、`local/iso-bundle/pv-loader.log`。
- **Release 同步目錄**：`local/PhoenixVencord-Beta/pv_loader.dll`。
- **上游行為基準**：`../Vencord/`（GPL-3.0-or-later）。

## 下一步（依序）

1. **完成 MessageLogger 右鍵三個項目的點擊功能驗證**：`Toggle Deleted Highlight` 已於 Build #89 隔離實測點擊成功（選單關閉、樣式切換、不崩潰）；接續實測 `View Edit History`、`Clear Message History` 與 `HistoryModal`。
2. **對齊原版 Vencord 右鍵項目外觀與驗證點擊**：依原版截圖找出 `Toggle Deleted Highlight`（eye/hide）與 `Clear Message History`（history arrow）對應的原生左側 `Icon` 索引（`item + 0x1f8`），並實測點擊三個項目的實際功能與 `HistoryModal`。
3. **ABI 安全收尾**：修正 `hover_bar_detour`（`cap < 2` 不寫 `+0xb8`）與確認 `open_context_menu_detour` sret 回傳值。
4. **本機安裝版診斷**：若仍有 `mod=unknown addr=0x7ffb0f27c051`（CFG 檢查失敗），依新 Build 的 `regs` / `stk` 紀錄定位呼叫點。
5. **長期項目**：官方 Phoenix 安裝器辨識測試、GUI 一鍵下載安裝、`2.0.101989` blocked 帳號 access-gate 動態驗證。
