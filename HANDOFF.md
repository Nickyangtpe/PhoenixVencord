# HANDOFF.md — PhoenixVencord 交接報告

> 本檔只保留**目前狀態、仍需要的資源、已排除方向與下一步**。歷史紀錄已歸檔至 `local/notes/handoff-archive-2026-12-23.md`（更早紀錄在 `local/notes/handoff-archive-2026-12-21.md`，皆由 git 忽略）。

最後更新：2026-12-23（Build #88，前次已提交 commit `6e251ac`）

## 目前進行中

### Phase 3 — `MessageLogger` 原生右鍵選單修復與原版對齊

- **目前狀態**：**Build #88 已實機截圖驗證通過**（使用者確認視覺效果：「非常好」）。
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
  - **Windows CFG**：`.cargo/config.toml` 已啟用 `-C control-flow-guard=y`，使 `pv_loader.dll` 的 `on_menu_item_click` / `no_op_drop` 通過 `Discord.exe` 的 `__guard_dispatch_icall_fptr` 檢查。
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

1. **對齊原版 Vencord 右鍵項目外觀與驗證點擊**：依原版截圖找出 `Toggle Deleted Highlight`（eye/hide）與 `Clear Message History`（history arrow）對應的原生左側 `Icon` 索引（`item + 0x1f8`），並實測點擊三個項目的實際功能與 `HistoryModal`。
2. **ABI 安全收尾**：修正 `hover_bar_detour`（`cap < 2` 不寫 `+0xb8`）與確認 `open_context_menu_detour` sret 回傳值。
3. **本機安裝版診斷**：若仍有 `mod=unknown addr=0x7ffb0f27c051`（CFG 檢查失敗），依新 Build 的 `regs` / `stk` 紀錄定位呼叫點。
4. **長期項目**：官方 Phoenix 安裝器辨識測試、GUI 一鍵下載安裝、`2.0.101989` blocked 帳號 access-gate 動態驗證。
