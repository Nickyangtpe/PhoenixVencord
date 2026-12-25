# Settings 側欄 Plugins 額外頁面原生摺疊與高光動畫重繪分析（Phoenix 2.0.102170）

> 對象建置：Phoenix `2.0.102170` stable/win（`crates/pv-loader/src/build.rs` `PROFILE_102170`）。本報告記錄 Plugins 額外頁面原生摺疊重構實作、單元與 workspace 測試結果、release 建置與同步產物，以及側欄高光動畫重繪（`notify_redraw` / `rva_app_notify`）的靜態證據與仍待驗證項目。

## 1. 使用者需求（verbatim，2026-12-25）

- 提示詞 #46（節錄相關段落）：

  > 設定選項左邊高光動畫看起來很卡 然後我發現例如我打開MessageLogger / Edit History時我點選項或是其他選項沒有回到首頁 並且我希望它這種額外頁面能是摺疊的 例如開了甚麼功能有額外頁面就摺疊在plugins 但是他要時時更新如果關閉或開啟要能自己把折疊選項刪除並要避免如果使用者剛好打開那個頁面要關閉避免已經被移除還停留在頁面 並且 Favorite Source也要用icon 不要使用符號而是icon Source要是github圖標 ...

- 提示詞 #52（節錄）：

  > 根本沒差別
  >
  > > 3. 外掛額外頁面動態摺疊到 Plugins 底下（即時更新與防呆）...
  >
  > 根本不是我要的那樣 我樣它直接放在Plugins下而不是又給新的類別
  >
  > 我要的是原生摺疊跟原本一樣而不是加新東西

- 提示詞 #54：

  > 回報進度和寫入技術文檔

- 提示詞 #55：

  > 繼續

需求結論：

1. 外掛額外頁面（`Message Log`、`Edit History`）直接出現在 `Plugins` 列正下方，使用與 `Appearance` / `Other` 相同的原生子列區塊（`kind = 4` 導線 + 滑塊 + 純文字子列），**不再**新增帶 `Chevron` 的獨立標題列或新類別。
2. 外掛停用時，其額外頁面須即時從側欄移除；若使用者正停留在被移除的子頁面，須退回 `Plugins` 首頁（Grid）。
3. 額外頁面可展開／收合，且狀態跟 `Plugins` 列連動。
4. 側欄左邊高光導軌動畫必須在 `WM_TIMER` 幀泵驅動下流暢前進，不能只在滑鼠移動時才更新。

## 2. 已實作的原生摺疊重構（觀察，2026-12-25）

### 2.1 `crates/pv-loader/src/embedded/sidebar.rs`

- 移除自製群組實作 `build_plugin_extra_group_item`、逐群組 `PLUGIN_EXTRA_*` 狀態與 `WEIGHT_SEMIBOLD` 匯入。
- 新增單一 `PLUGINS_EXTRA_EXPANDED: AtomicBool`（預設收合 `false`）及 `PLUGINS_EXTRA_ANIM: Mutex<AnimState>`、`PLUGINS_EXTRA_RAIL_ANIM: Mutex<RailThumbState>`。
- 新增輔助函式：`plugins_extra_expanded()`、`toggle_plugins_extra()`、`collapse_plugins_extra()`、`expand_plugins_extra()`、`reset_plugins_extra_state()`。
  - `expand_plugins_extra()` 會先收合其他分類並將 `PLUGINS_EXTRA_EXPANDED` 設為 `true`。
  - `collapse_all_categories()` 亦會清除 `PLUGINS_EXTRA_EXPANDED`。
  - `SidebarCategory::toggle()` 展開其他分類時亦會收合 Plugins 額外區塊。
- 將子列建構器泛化為 `build_sidebar_children_item(base, entries, thumb_top_opt, h_prog, o_prog)`，接收 `SidebarChildEntry` 切片：
  - `category_children(cat_pages, active_ours)`：產生頁面子列，`click_key = KEY_TAB_BASE + page.number()`。
  - `plugin_extra_children(extra_pages, active_ours, active_subview)`：產生外掛額外子列，`click_key = KEY_PLUGIN_EXTRA_SUBVIEW_BASE + page.subview`。
  - 保留原生排版常數：`margin_left = 17`、`padding = [4, 0, 12, 0]`、`gap = 17`、`2px` 導軌 `#3f4147`、`2px × 20px` 滑塊 `#f2f3f5`、`20px` 列高、`ROW_GAP = 16`、`text_size = 16`、`WEIGHT_MEDIUM`。
- `extend_sidebar_list` 在 `extra_pages.is_empty()` 時呼叫 `reset_plugins_extra_state()`；於 `page == VencordPage::Plugins && !extra_pages.is_empty()` 時直接渲染單一 `kind = 4` 原生子列區塊。
- 動畫常數維持：高度 `200ms` cubic ease-in-out、透明度 `150ms`（展開延遲 `80ms`、收合 `120ms`），總長 `230ms` / `200ms`；導軌彈簧 `k = 300.0`、`c = 20.0`、門檻 `0.1`、子步長 `0.004s`、`row_step = 36.0`（`ROW_H 20.0 + ROW_GAP 16.0`）。

### 2.2 `crates/pv-loader/src/embedded/pages/mod.rs`

- 新增純函式／輔助函式：`enabled_plugin_extra_groups()`（透過 `select_enabled_extra_groups`）、`enabled_plugin_extra_pages()`（透過 `flatten_plugin_extra_pages`）、`plugin_extra_subview_available()`、`evict_unavailable_subview()`（供 `ensure_plugins_subview_available()` 使用）。
- 移除 `KEY_PLUGIN_EXTRA_GROUP_TOGGLE_BASE`（6750）點擊處理分支。
- 將 `KEY_ML_VIEW_TAB_LOG`、`KEY_ML_VIEW_TAB_HISTORY`、`KEY_ML_LOG_OPEN_HIST_BASE`、`KEY_PLUGIN_ACTION_BASE`（`view_log` / `view_latest_history`）、`KEY_PLUGIN_EXTRA_SUBVIEW_BASE` 的展開呼叫統一改為 `super::sidebar::expand_plugins_extra()`。
- 保留 `6760` handler 順序：`SELECTION.select(Some(Plugins))` → 寫入 `PLUGINS_SUBVIEW` → `expand_plugins_extra()` → `try_switch_to_carrier_from_click()` → `notify_redraw()`（因 `Selection::select` 會呼叫 `reset_view_state()` 清零 `PLUGINS_SUBVIEW`）。

### 2.3 `crates/pv-loader/src/embedded/keys.rs` 與 `selection.rs`

- `keys.rs`：移除 `KEY_PLUGIN_EXTRA_GROUP_TOGGLE_BASE = 6750` 與對應測試範圍；保留 `KEY_PLUGIN_EXTRA_SUBVIEW_BASE = 6760`。
- `selection.rs`：`forward` 內先執行 `SELECTION.select(page)`，再依目標執行：
  - `Some(Plugins)` → `collapse_all_categories()` + `toggle_plugins_extra()`
  - 分類子頁面（`Appearance` / `Other`）→ `collapse_plugins_extra()`
  - 其他／`None` → `collapse_all_categories()`

## 3. 驗證與建置結果（實際執行）

### 3.1 `cargo test --workspace -- --test-threads=1`

- `pv-core`: `19 passed; 0 failed`
- `pv-inject`: `2 passed; 0 failed`
- `pv-launcher`: `22 passed; 0 failed; 1 ignored`（需要網路存取 discord.com）
- `pv-loader`: `103 passed; 0 failed`（含新增的 5 個 sidebar 測試與 4 個 pages 測試）
  - `sidebar`: `category_children_use_page_tab_keys_and_selection`、`plugin_extra_children_follow_declaration_order_and_subview_selection`、`mixed_page_and_plugin_subview_child_keys_do_not_collide`、`plugins_extra_state_toggles_and_resets_to_collapsed`、`looks_like_captures_validates_fields` / `pick_icon_follows_priority_then_fallback`
  - `pages`: `enabled_extra_groups_filter_by_plugin_config_and_required_flag`、`flatten_plugin_extra_pages_preserves_order_and_skips_grid_sentinel`、`message_logger_extra_pages_are_registered_in_order`、`evict_unavailable_subview_falls_back_to_grid_only_when_needed`
- `pv-plugins`: `66 passed; 0 failed`
- `pv-proxy`: `4 passed; 0 failed`
- `pv-shim`: `21 passed; 0 failed`
- 合計：**237 passed; 0 failed; 1 ignored**。

### 3.2 Release 建置與產物同步

執行 `cargo build --release -p pv-loader -p pv-inject -p pv-launcher -p pv-shim`（耗時 `10.66s`），並同步至 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`：

| 檔案 | 大小（bytes） | 修改時間 |
|---|---|---|
| `pv_loader.dll` | `4,760,064` | `2026-12-25 16:09:56` |
| `pv-inject.exe` | `748,544` | `2026-12-25 16:09:48` |
| `pv-launcher.exe` / `PhoenixVencord.exe` | `1,518,080` | `2026-12-25 16:09:49` |
| `pv-shim.exe` | `751,616` | `2026-12-22 07:30:22` |

## 4. 側欄高光動畫重繪（`notify_redraw`）靜態調查

### 4.1 觀察到的事實

- `crates/pv-loader/src/embedded/gpui.rs`：
  - `record_redraw_context(base, cx)` 讀 `cx + 0`（`app`）與 `cx + 8`（`entity`），寫入 `LAST_APP` / `LAST_ENTITY`。由 `section.rs` 的 `on_developer_post` / `on_section_post` 呼叫。
  - `record_root_app_entity(base, cx, entity_id)` 由 `overlay_host.rs` 的 `layer_host_render_detour` 呼叫，從 `*(a1 + 8)` 指標解參考取得 `Entity<Root>` 的 `EntityId`。
  - `%LOCALAPPDATA%\PhoenixVencord\pv-loader.log` 實測紀錄顯示：
    - `root_render` 確實成功取得 `entity_id=0x1800000001 (idx=1 ver=24)` 與有效 `app`。
    - `developer_post` 亦在切換頁面時觸發（`Vencord` / `Mcp` / `Plugins`）。
    - 因預設 log 等級非 `Trace`，日誌中未出現 `notify_redraw last/root` 紀錄。
- `crates/pv-loader/src/build.rs`（`2.0.102170`）：
  - `rva_app_notify = 0x0b92_9330`（`local/notes/dis_102170_app_notify.txt`，邊界 `0xb929330..0xb929959`）。
  - `rva_clone_weak = 0x0b8f_97a0`（確認為標準 `WeakEntity::clone`：`movsd xmm0, [rdx]; lock inc [rax+8]; copy 0x10 bytes`）。
- 反組譯 `0x0b92_9330`（`App::notify`）：
  - 接收 `(rcx = app, edx = entity_idx, r8d = entity_ver)`，查詢 `[app + 0x580]` 雜湊表、呼叫 `0x14b8dc490`（`mark_entity_dirty` 類）、建立/更新通知佇列 `[app + 0x120..0x138]`，並遍歷觀察者呼叫 `0x14b99e6d0` 與 `0x14b920e30`。
- `crates/pv-loader/src/embedded/pages/mod.rs`：
  - `search_wnd_proc` 在 `WM_TIMER` (`ANIM_TIMER_ID = 0x5056_414E`, `8ms`) 收到 `take_anim_frame_request() == true` 時呼叫 `notify_redraw()`。
  - `start_anim_timer_on_ui_thread()` 透過 `GetActiveWindow()` / `GetForegroundWindow()` 安裝 subclass 與 `SetTimer`。
- `crates/pv-loader/src/embedded/sidebar.rs`：
  - `on_list_call` hook 在 `2.0.102170` 掛於 `0x176225`（`call 0x140256368`），`sub_14017299A`（`0x14017299a..0x1401768e9`）為側欄 render 函式，但 `encode_list_call_entry_direct` 僅傳入 `list_ptr`（`r9`），未直接取得側欄自身的 `&mut Context`。
- 參考 `local/refs/phoecord-downloads/src/phoecord-1.3.8/crates/phoecord-loader/src/hooks/frames.rs`：
  - 上游 GPUI 動畫機制透過 `frame_schedule(window, word)`（`2.0.101989` 簽章找到 `0x0ac0_22a0`，callbacks 偏移 `+0x3ab8`）將 `Box<dyn FnOnce(&mut Window, &mut App)>` 放入視窗的 `next_frame` callbacks 並喚醒平台，而不是依賴 Win32 `WM_TIMER` 輪詢。

### 4.2 推論與未知（尚未 live 驗證）

- **推論**：
  1. `WM_TIMER` + `notify_redraw()` 目前同時通知右側 `DeveloperPage`（`LAST_ENTITY`）與 `Root`（`ROOT_ENTITY`），但未必直接把側欄自身的 Settings view entity 標記 dirty，或 `WM_TIMER` 與 GPUI `present` / `vsync` 不同步導致體感卡頓。
  2. 改用 GPUI 原生 `frame_schedule`（在 `window`'s next-frame list 註冊回呼）可讓每幀對齊視窗合成週期，且需搭配正確的目標 entity（例如從 `sub_14017299A` / Settings view 取得側欄 entity）。
- **未知／待驗證**：
  1. 在隔離 `local/` 複本開啟 `Trace` log，確認 `WM_TIMER` 是否確實每秒多次觸發 `notify_redraw`、以及 `ROOT_ENTITY` / `LAST_ENTITY` 通知後 `on_list_call` 是否隨之重跑。
  2. 確認 `2.0.102170` 的 `frame_schedule` 精確 RVA（`0x0ac0_22a0` 在 `Discord-original.exe` 已有相符的 `mov r14, [rsi + 0x3ab8]` + `Vec::push` 結構，但尚未在 `build.rs` 驗證/接線）與側欄 entity 的取得方式。
  3. 實機確認 Plugins 下原生摺疊區塊外觀、展開/收合動畫、`Message Log` / `Edit History` 切換、停用 `messageLogger` 後自動移除並退回 Grid。

## 5. 後續更新（2026-12-25）

- **側欄高光動畫根因已修復並 live 驗證**：
  - `crates/pv-loader/src/embedded/sidebar.rs` 從 `donor.captures + CAP_WEAK_OFFSET (0x38)` 記錄側欄自身 `EntityId`（`gpui::record_sidebar_entity`），`notify_redraw()` 優先呼叫 `app_notify`（`0x0b92_9330`）標記側欄 view dirty。
  - `%LOCALAPPDATA%\PhoenixVencord\pv-loader.log`（`2026-12-25 16:27:14`）確認：
    - `[emb] sidebar entity recorded: entity=0x49f00000001 (idx=1 ver=1183)`
    - `[emb] anim_timer tick #1..#5, #60, #120 -> notify_redraw`
- **`Plugins` 原生摺疊單一合併選項**：`MessageLogger` 合併為單一側欄選項（`label: "MessageLogger"`，`id: "vencord_plugin_ml"`，`subview: 1`），內部透過頁籤切換 `Message Log` / `Edit History`（`canonical_plugin_extra_subview(2) -> 1` 維持高光；`AGENTS.md` rule 6）。
- **`Vencord` 原生摺疊子區塊**：新增 `VENCORD_EXTRA_PAGES`（`Notification Settings` subview `1`、`View Notification Log` subview `2`）與 `KEY_VENCORD_SUBVIEW_BASE = 6800`（range `6800..=6816`）。
- **關閉重開自動收合與停用/重啟自動展開**：
  - `record_sidebar_entity()` 在 `SIDEBAR_ENTITY` 變化時回傳 `true`，`sidebar.rs` 呼叫 `reset_all_sidebar_collapse_states()` 收合所有群組並歸零動畫狀態。
  - 新增 `PLUGINS_EXTRA_HAD_PAGES`，當額外頁面從空變為非空且當下位於 `VencordPage::Plugins` 時自動呼叫 `expand_plugins_extra()`。
- **補齊 `build.rs` 剩餘 hook signature**：新增 `message_content_sig`、`message_inner_layout_sig`、`hover_bar_2_sig`、`hover_bar_container_sig`（`2.0.102170` `.text` 唯一匹配）並於 `message_logger_ui.rs` 接上 `sigscan::resolve_hook`。

## 6. 下一步

1. 在隔離 `local/` 複本確認：（a）關閉再重開設定時所有摺疊皆已闔上；（b）在 `Plugins` 頁面上關閉/重開 `messageLogger` 會移除並自動展開出現 `MessageLogger` 選項；（c）`Vencord` 摺疊子區塊（`Notification Settings` / `View Notification Log`）運作正常。
2. 進入 Phase 3（`hover_bar_detour` `cap < 2` 防護、`open_context_menu_detour` sret 契約驗證等）。
