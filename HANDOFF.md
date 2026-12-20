# HANDOFF.md — PhoenixVencord 交接報告與重要資源

> 本檔是跨對話、跨 agent 的持久交接報告。每次重大進展或工作階段結束時更新；早期發現的工具、資源、分析結果要**當下**寫進來，不要只留在對話中。較長或敏感的細節放 `local/notes/`，這裡保留摘要與路徑。此檔不含憑證或個人路徑。

最後更新：2026-12-20

## 1. 目前狀態

- 目標：從零以 Rust 移植 Vencord（GPL-3.0-or-later，上游在 `../Vencord/`）到 Discord Phoenix（Rust + GPUI）。使用者強調核心是盡量還原 Vencord 的原始設計與 UX，包括把 Vencord 設定**嵌入 Discord 原生設定側欄與頁面**。
- **最新工作（2026-12-20，對齊 `pasted-image-1.png` 與原生 GPUI `Svg` 向量圖標）**：
  - 於 `crates/pv-loader/src/build.rs` 補齊 `2.0.101652`（`0x0a71_7b20` / `0x0a1c_2070` / `0x0a59_fe40`、`size=0x560`、`style_box=0x410`）與 `2.0.101989`（`0x0cfd_52a0` / `0x0b0d_2450` / `0x0b52_6590`、`size=0x5a8`、`style_box=0x448`）的 GPUI `Svg` 建構器 RVA 與欄位偏移。
  - 於 `crates/pv-loader/src/embedded/gpui.rs` 新增 `Builders::icon(path, size, color)` 直接建構 Discord 內建 `icons/*.svg` 向量圖標；於 `pages.rs` 將卡片設定/資訊圖標（`icons/Settings.svg`、`icons/CircleInformation.svg`）、我的最愛（`icons/Star.svg`）、`Manage plugin UI elements` 箭頭（`icons/ChevronSmallRight.svg`）、篩選下拉箭頭（`icons/ChevronSmallDown.svg` / `Up`）與勾選（`icons/CheckmarkSmallBold.svg`）全數改用原生向量圖標。
  - 並微調 `Plugin Management` 亮色內文、卡片 `note_st.height = 36px` 搭配 `truncate_card_desc(92)` 統一兩欄高度、搜尋框與 `Filter by Tags` 標籤。
  - **驗證**：`cargo test --workspace --offline` **153 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已更新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,499,547 bytes）。
- 前一最新工作（2026-12-20，Plugins 分頁字重、卡片排版與細節對齊示範圖）：
  - 依 `pasted-image-1.png` 與 `pasted-image-2.png` 對比，為 `crates/pv-loader/src/embedded/style.rs` 補上 `StyleRefinement` 的 `FONT_WEIGHT`（offset `0x30`，`WEIGHT_MEDIUM=500` / `WEIGHT_SEMIBOLD=600` / `WEIGHT_BOLD=700`）並納入單元測試。
  - 更新 `crates/pv-loader/src/embedded/pages.rs`：
    - 為區塊標題（`Plugin Management`、`Filters`、`Plugins`、`Required Plugins`、`Manage plugin UI elements`）、插件卡片標題與彈窗標題套用粗體／半粗體。
    - 卡片簡介改由 `truncate_card_desc` 穩定截斷至單卡 2 行高度（`36px`），確保兩欄每列高度完全對齊，不再因長簡介撐開單側卡片；`info_btn` 改用 `ⓘ`（無設定）/`⚙`（有設定）。
    - 搜尋框移除右側多餘的 `Ctrl+Shift+V` 文字，右側下拉佔位改回上游的 `Filter by Tags ▾`，`BG_SURFACE` 調深為 `#1a1b1f` 以貼近 Phoenix 深色設定背景。
  - **驗證**：`cargo test --workspace --offline` **153 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已更新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,497,893 bytes）。
- 前一最新工作（2026-12-20，修正 GPUI 設定頁區塊白色閃爍與 `ElementId` 衝突）：
  - 根因排查發現 3 個會導致 GPUI 重繪不穩定與白色閃爍的問題：
    1. **`ElementId` 衝突**：`build_plugin_card` 中 `info_btn` 與 `switch_only` 同時使用 `meta.name` 作為 `ElementId`（每幀 44 處衝突），且 `PluginModal`／`Themes` 內多個按鈕共用 `pv_int_dec`、`pv_int_inc`、`pv_choice_pill`、`pv_plugin_action`、`pv_theme_file`。已於 `crates/pv-loader/src/embedded/gpui.rs` 新增 `unique_click_element_id(key, prefix)`（快取於 `ELEMENT_ID_CACHE`，上限 `MAX_CALLBACKS`），確保每個可點擊控制項具備唯一且穩定的 `ElementId`，並補上單元測試 `unique_click_element_id_avoids_collisions_and_reuses`。
    2. **過度巢狀 `overflow: clip` + `opacity`**：`build_plugin_card` 在捲動容器內對 44 張卡片的 `card_st`、`name_row_st`、`note_st` 全數開啟 `clip = true`（約 132 層 GPU 裁切遮罩），並對必要插件套用 `opacity: 0.6`；已於 `pages.rs` 與 `modal.rs` 移除外層/卡片內冗餘 `clip = true`（僅保留兩個捲動容器 `pv_settings_page_scroll` 與 `pv_plugin_modal_scroll`），並將必要插件改為較暗色底 `BG_CARD_ALT` 與 `TEXT_MUTED` 標題。
    3. **捲動根容器無底色**：`build_page` 的 `root_st` 原本 `background = None`，重繪髒區時可能透出底層空白（白色閃爍）；已補上 `root_st.background = Some(BG_SURFACE)`。
  - **驗證**：`cargo test --workspace --offline` **153 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已刷新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,497,178 bytes）。
- 前一最新工作（2026-12-20，直接翻譯移植上游 Vencord `Plugins` 分頁與浮動 `PluginModal`）：
  - 完整對照 `../Vencord/src/components/settings/tabs/plugins/{index.tsx,styles.css,UIElements.tsx,PluginCard.tsx,PluginModal.tsx,PluginModal.css}` 與 `AddonCard.{tsx,css}` / `Card.{tsx,css}`，在 `crates/pv-loader/src/embedded/pages.rs` 直接翻譯移植：
    - **色票對齊 Discord 暗色主題 CSS 變數**：`BG_CARD` (`#2b2d31`)、`BG_MODAL` (`#313338`)、`BG_INPUT` (`#1e1f22`)、`BORDER_SUBTLE` (`#3f4147`)、`BG_ACCENT` (`#5865f2`)、`BG_WARN` / `BORDER_WARN` (`#f0b232`)、`BG_DANGER` (`#da373c`)、`BG_SUCCESS` (`#23a559`)、`TEXT_PRIMARY` (`#f2f3f5`)、`TEXT_MUTED` (`#949ba4`)。
    - **獨立浮動 `PluginModal`（不再於網格內展開卡片）**：點擊任一卡片的 `24×24` `⚙` / `i` 按鈕即於 `build_page` 覆蓋層顯示 620px 置中彈窗，含標題、`★ Favorite`（持久化於 `host.config` 之 `isFavorite`）、`Source`（開啟 GitHub 對應原始碼）、`×` 關閉、描述與圓角標籤、`Settings` 可捲動列表（`gap: 16px`、`max_height: 420px`）與 `plugin_actions()`。
    - **`Filters` 改為真正的下拉式 `Select`**：左半部 `Show All ▾` 可展開選項清單（`Show All` / `Show Favorites` / `Show Enabled` / `Show Disabled` 並標記 `✓`）；右半部顯示 `Active: X / Y ▾`；插件清單依字母排序且收藏置頂。
    - **統一等高兩欄 `AddonCard` 網格**：卡片固定 `height: 36px` 描述區與 `gap: 16px`，奇數末列補透明佔位保持半寬，必要插件套用 `opacity: 0.6` 且保留原生開關視覺（`handle_switch` 仍鎖定禁止關閉）。
  - **驗證**：`cargo test --workspace --offline` **152 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已刷新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,495,305 bytes）。
- 前一最新工作（2026-12-20，對照上游 Vencord 源碼還原 `Plugins` 分頁介面範例）：
  - 參考檔案：`../Vencord/src/components/settings/tabs/plugins/{index.tsx,styles.css,UIElements.tsx,PluginCard.tsx,PluginModal.css}`、`../Vencord/src/components/{AddonCard.tsx,AddonCard.css,Card.tsx,Card.css}`。
  - **版面與樣式還原**（`crates/pv-loader/src/embedded/pages.rs`）：
    - `ReloadRequiredCard`：預設改為中性卡片（`BG_CARD` + `BORDER_SUBTLE`，不再用綠色底）；若變更了標記 `setting_restart_needed` 的設定，自動切換為 `BG_WARN` / `BORDER_WARN` 警告卡片並顯示 `Restart` 按鈕（`KEY_PLUGIN_RESTART_NOTICE`）。
    - 新增 `UIElementsButton` 卡片（`Manage plugin UI elements` / `Allows you to hide buttons you don't like` + `>` 箭頭，`KEY_PLUGIN_UI_ELEMENTS`）。
    - `Filters` 區塊改為 40px 搜尋框外觀（點擊開啟 Win32 搜尋視窗 `Ctrl+Shift+V`）搭配兩欄篩選列（`Show All / Enabled / Disabled` 與 `Active Plugins X / Y`）。
    - `AddonCard` 兩欄網格（`gap: 16px`、`padding: 12px`）：所有卡片右側固定 `24×24` 的 `⚙`（有設定）或 `i`（無設定）按鈕與開關，描述區 `min_height: 36px` 對齊列高；展開時佔滿全寬並顯示 `Source: <vencord_source>` 標籤、完整設定與 `plugin_actions()`。
    - 新增 `Divider` + `Required Plugins` 獨立區塊，必要插件卡片套用 `opacity: 0.6`、顯示 `Required` 標籤且禁止透過 `handle_switch` 關閉。
  - **驗證**：`cargo test --workspace --offline` **152 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已刷新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,488,513 bytes）。
- 前一最新工作（2026-12-20，修正嵌入式 GPUI 設定介面：滾動條、浮動彈窗、重開設定重設選項、及無效按鈕／開關）：
  - **重開設定側欄高亮殘留修正**（`crates/pv-loader/src/embedded/sidebar.rs`）：掃描 client rows 時記錄目前實際選中的 `selected_client_page`；若 `SELECTION.current()` 非空且 client 目前位於非 `CARRIER (17)` 頁面（如重開設定預設進入 `My Account`），立即呼叫 `SELECTION.select(None)` 避免舊的 Vencord 側欄項目維持高亮。
  - **介面與彈窗無法上下滑動修正**：
    - `crates/pv-loader/src/embedded/style.rs`：修正 `POSITION` 寫入錯誤（原本誤用 `byte_field` 檢查 `NO_ENUM=0xff`，實際預設值為 `NO_POSITION=2`，導致 `inset` 永遠 fail-safe 不寫入），新增 `writes_scroll_and_absolute_inset` 單元測試。
    - `crates/pv-loader/src/embedded/gpui.rs`：新增 `div_scroll_box`（掛載靜態 `ElementId` 但不綁定 click listener，讓 GPUI 跨重繪保存滾動偏移）。
    - `crates/pv-loader/src/embedded/pages.rs`：`build_page` 根容器改用 `div_scroll_box("pv_settings_page_scroll", ...)` 並設定 `height: Fraction(1.0)`、`min_height: Px(0.0)`、`scroll_y: true`、`clip: true`。
    - `crates/pv-loader/src/embedded/modal.rs`：遮罩加上 `inset: Some([Some(0.0); 4])` 真正浮動覆蓋於頁面中央，內文改用 `div_scroll_box("pv_modal_body_scroll", ...)`（`max_height: 360px`）支援捲動。
  - **設定介面與按鈕／開關修正**（`crates/pv-loader/src/embedded/pages.rs`）：
    - `Enable Custom CSS` 開關改接獨立 `KEY_ENABLE_CSS`（實際啟閉 QuickCSS 並重刷主題）；新增 `KEY_DONATE_INFO`、`KEY_OPEN_SOURCE`、`KEY_NOTIF_SETTINGS`、`KEY_UPDATER_BUILD_INFO`、`KEY_CLOUD_INFO`；`KEY_QUICK_LOG` 改為開啟顯示 `host_state().logs` 最近 30 筆的彈窗。
    - `Vencord` 分頁補齊 `<Divider />` 分隔線並移除底部突兀的巨型 `Status` 卡片；`Plugins` 分頁顯示數量統計、兩欄卡片加上 `min_width: 0` / `shrink: 1` / `clip` 防止溢出，展開時改佔滿全寬；`Updater` 與 `Patch Helper` 改為動態顯示 `build::current()` 版本與實際 RVAs（不再寫死 `2.0.101652`）。
  - **驗證**：`cargo test --workspace --offline` **152 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已刷新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,484,513 bytes）。
- 前一最新工作（2026-12-20，將 `message_logger.rs` 升級為 1:1 Vencord 完整範例，含設定介面／分頁 `HistoryModal`／右鍵選單與完整邏輯）：
  - **`pv-core` UI 與設定擴充**：
    - `crates/pv-core/src/plugin.rs` 新增 `PluginAction` 與 `Plugin::setting_choice_labels`、`setting_restart_needed`、`plugin_actions`、`on_plugin_action`；`crates/pv-core/src/chain.rs` 新增 `HostState::run_plugin_action`。
    - `crates/pv-core/src/ui.rs` 新增 `ModalTab` 與 `ModalDef::tabs`（`view_icons.rs`、`view_raw.rs` 同步補上 `tabs: Vec::new()`）。
  - **嵌入式 GPUI 介面升級**：
    - `crates/pv-loader/src/embedded/modal.rs` 實作 `KEY_MODAL_TAB_BASE`（`550..582`）與 `MODAL_ACTIVE_TAB` 分頁切換（預設選取最新啟用分頁，支援 disabled 分頁提示），對應 Vencord `HistoryModal.tsx`。
    - `crates/pv-loader/src/embedded/pages.rs` 支援選項顯示標籤（如 `"Red text"` / `"Red overlay"`）、空字串時高亮預設選項（`choices[0]`）、`(Restart needed for this setting)` 標示，以及 `KEY_PLUGIN_ACTION_BASE`（`4000..4032`）外掛互動按鈕列。
  - **`message_logger.rs` 1:1 對齊**：
    - 11 項設定順序與描述完全對齊 Vencord（`deleteStyle` 標籤 `Red text` / `Red overlay`、`collapseDeleted` / `logDeletedAttachments` 標註重啟需求）。
    - 追蹤 `ch_meta`（`guild_id` / `parent_id`）讓 `ignoreChannels`（含分類 `parent_id`）與 `ignoreGuilds` 在 `MESSAGE_UPDATE` / `MESSAGE_DELETE` / `MESSAGE_DELETE_BULK` 皆有效；支援 `VENBOT_USER_ID` + `SUPPORT_CATEGORY_ID`、`normalize_nonce`、結構化 `editHistory` 陣列、`handle_update_attachments`（保留已刪除附件 `deleted: true`）、以及 `build_history_modal` 分頁歷史彈窗。
    - 內建設定頁按鈕（`View Message Log` / `View Edit History` / `Clear All Logs`）與右鍵選單（`Toggle Deleted Highlight` / `View Edit History` / `Clear Message History` / `Clear Message Log`）。
  - **驗證**：`cargo test --workspace --offline` **151 passed, 0 failed, 1 ignored**（63 pv-plugins）；`cargo build --workspace --release --offline` exit 0；已刷新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,481,476 bytes）。
- 前一最新工作（2026-12-20，對照上游 `../Vencord/src/plugins/` 逐一審計全部 44 個內建外掛並修正邏輯／預設值／選項）：
  - 審計範圍：`crates/pv-plugins/src/` 全部 44 個外掛（其中 `customCommands` 無上游目錄；其餘 43 個均逐一對照 `../Vencord/src/plugins/` 原始碼）。
  - 修正項目（12 個檔案）：
    - `copy_user_urls.rs`：複製格式改為 `<https://discord.com/users/{id}>`（對齊上游尖括號抑制 embed）。
    - `anonymise_file_names.rs`：隨機字元集改為 `0123456789bdfhjkmnpqrstvwxz`。
    - `custom_idle.rs`：`idleTimeout` 預設改為 `10`、`remainInIdle` 預設改為 `true`。
    - `custom_rpc.rs`：`timestampMode` 新增 `"time"`（當日 UTC 00:00 時間戳）。
    - `fake_nitro.rs`：`emojiSize` / `stickerSize` 範圍對齊 `(16, 1024, 16)`。
    - `ignore_activities.rs`：`listMode` 預設改為 `Whitelist`，且 `idsList` 為空時不誤殺活動（新增單元測試 `whitelist_default_keeps_activities_when_filters_empty`）。
    - `message_logger.rs`：`logDeletedAttachments` 預設改為 `true`。
    - `new_guild_settings.rs`：`showAllChannels` 預設改為 `true`。
    - `no_server_emojis.rs`：新增 `shownEmojis`（`onlyUnicode` / `currentServer` / `all`）選項支援。
    - `super_reaction_tweaks.rs`：`superReactionPlayingLimit` 範圍對齊 `(0, 100, 5)`。
    - `view_icons.rs`：補上 `format`（`webp`/`png`/`jpg`）與 `imgSize`（`1024`/`128`/`256`/`512`/`2048`/`4096`）`setting_choices`。
    - `view_raw.rs`：`messageContextMenu` 預設改為 `false`。
  - 說明：`SettingDef` 的字串型預設值受限於 Rust `static` 僅能使用 `String::new()`，實際執行期預設值由 `host.get_str(key, default)` 提供；`view_icons.rs` 目前 `context_menu_items` 介面未傳入 `Host`，URL 格式／大小暫維持預設 `png?size=1024`。
  - 驗證：`cargo test --workspace --offline` **149 passed, 0 failed, 1 ignored**（61 pv-plugins）；`cargo build --workspace --release --offline` exit 0；已刷新 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,395,954 bytes）。
- 前一最新工作（2026-12-20，修正 `2.0.101989` 點選 Vencord 側欄卻顯示「開發者設定」而非 Vencord 頁面）：
  - 根因：`PROFILE_101989.rva_developer_render` 原設為 `None`，但 `2.0.101989` 的 `settings_section`（`0x0014_0dcd`）`case 17` 仍走 `0x140141259` → `0x14a636360`（empty/view），真正的開發者頁面由獨立函式 `0x1477c5729`（RVA `0x077c_5729`）渲染。
  - 定位鏈（從 `.rdata` 字串 `developer-page` / `Developer Mode exposes context menu` 追出）：`0x147944d0f` → caller `0x1477b041b` → `0x1477b0e84` → `0x1477ac808` → `0x1477c59bf` → **`0x1477c5729`**（RVA `0x077c_5729`，len `0x7f9`，prologue `55 41 57 41 56 41 55 41 54 56 57 53`），由 wrapper `0x1477abcc5` 轉呼叫，再由 GPUI view vtable `0x1400f8050`（`.rdata` `0x15411b500`、`0x15411b528`）呼叫；回傳 32-byte `AnyElement`（`0x143865ae0` copy）。
  - 修正：`crates/pv-loader/src/build.rs` 將 `PROFILE_101989.rva_developer_render` 設為 `Some(0x077c_5729)`。
  - 驗證：`cargo test --workspace --offline` **148 passed, 0 failed, 1 ignored**；`cargo build --workspace --release --offline` exit 0；已更新 `local/PhoenixVencord-Beta/pv_loader.dll`（1,575,424 bytes）與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,395,262 bytes）。
- 前一最新工作（2026-12-20，移植嵌入式 GPUI 設定／右鍵選單／網路與主題 observer 至 `2.0.101989`）：
  - **版本分派架構**：新增 `crates/pv-loader/src/build.rs`（`PhoenixBuild`、`BuildProfile`、`PROFILE_101652`、`PROFILE_101989`、`detect_and_latch(base)`），以記憶體中 PE `TimeDateStamp` + `SizeOfImage` 辨識版本並 fail-closed；`embedded/{sidebar,section,gpui,stub,context_menu}.rs` 與 `lib.rs` 改由 `build::current()` 讀取 RVA 與結構偏移。
  - **關鍵 ABI 差異**：
    - `sidebar`：`2.0.101989` `RVA_LIST_CALL=0x176225` 為直接呼叫 wrapper `0x256368`（`E8 3E 01 0E 00 90`），`list_ptr` 在 **arg4 (`r9`)**（`stub.rs` 新增 `encode_list_call_entry_direct`）。
    - `section`：`settings_section=0x140dcd`（`PAGE_BYTE_OFFSET=0x3e8`），`developer_render=None`，`settings_title=0xa0a0d46`（`JT=0x174de79c`、`sidebar_title_caller_rvas=[0x174757, 0x1747ee]`）。
    - `gpui`：`interactivity_element_id=0x3c8`、`switch_row_len=0x260`、`switch_labelled_len=0x1f0`、`switch_on_change_offset=0x248`、`switch_into_div=0x213daa`。
    - `context_menu`：`open_context_menu=0x0633bf23`（`MenuVecArg::Arg2Rdx`）、`vec_menu_grow_one=0x08a33990`、`menu_item_size=0x220`、`menu_offset_variant=0x20e`。
    - `lib.rs`：`gateway_send_text=0x0f1cbf70`（prologue `sub rsp, 0x60`）；HTTP request 偏移（`0x78`/`0x80`/`0xb0`/`0xf8`）與 `ManaTheme` 偏移驗證與 `101652` 相同。
  - **靜態與自動化驗證**：13/13 `2.0.101989` RVA prologue 位元組驗證 `ok=True`；`cargo test --workspace --offline` = **148 passed, 0 failed, 1 ignored**（exit 0，0 warnings）；`cargo build --workspace --release --offline` exit 0；`local/e2e-auto-inject/run-auto-inject-e2e.ps1` = `ALL AUTO-INJECT E2E CHECKS PASSED`。
  - **封裝與文件**：更新 `local/PhoenixVencord-Beta/`（`pv_loader.dll` 1,575,424 bytes）與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（3,395,262 bytes）；新增技術報告 `docs/technical/embedded-gpui-settings-2.0.101989.md` 與索引。
  - **未驗證**：尚未於活體 `2.0.101989` 程序動態實測點擊設定頁／右鍵選單／主題切換，待使用者重裝 Beta 後驗證。
- 前一最新工作（2026-12-20，GUI 單一 `Install` 合併與發布檔移出 repo 根目錄）：
  - **需求**：使用者要求不要把發布檔案放到 repo 根目錄，並把 GUI 的 `Install` 與 `Install (Installed)` 合併。
  - **GUI 合併**：`crates/pv-launcher/src/gui.rs` 移除 `Install (Installed)` 按鈕與舊 `Install / Update`／Portable 分支，只保留單一 `Install`；安裝資料夾欄位改為唯讀 `%LOCALAPPDATA%\PhoenixVencord`；按下 `Install` 以背景 worker 呼叫 `install_installed_edition`（複製／更新二進位、寫入 `pv-edition.txt=installed`、建立捷徑、設定 Discord 預設 Phoenix、部署 `pv-shim` 自動注入）。Launch／Open folder／Uninstall 均以 Installed 目錄為準。
  - **CLI 對齊**：`pv-launcher install [exe]` 與 `setup [exe]` 同為安裝 Installed 版（`setup` 保留為別名）；`install-portable [dest] [exe]` 保留為開發／隔離用，只複製 bundle 不建捷徑／不改預設。使用說明同步更新。`pv-shim` 狀態字串改為提示重跑 `Install or setup`。
  - **測試隔離**：`uninstall_bundle` 抽出 `uninstall_bundle_with_shortcuts`，單元測試傳空 shortcuts；`shortcut_paths()` 支援 `PV_SKIP_SHORTCUTS=1` 供隔離 e2e 使用，修正測試受真實桌面捷徑影響的 flake（也避免測試誤刪真實捷徑）。
  - **根目錄清理**：移除根目錄的 `pv-inject.exe`、`pv-launcher.exe`、`pv-proxy.exe`、`pv-shim.exe`、`config.toml`、`Launch-PhoenixVencord.cmd`、`pv-loader.log` 與空 `PhoenixVencord-Beta/`。根目錄 `pv_loader.dll` 因目前被正式 `%LOCALAPPDATA%\Discord\phoenix-2.0.101989\Discord.exe` 行程載入中而無法刪除；依安全規則未終止正式行程，待使用者關閉 Discord 後可手動移除。發布檔只保留在 gitignore 的 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`。
  - **release 二進位**：`pv-launcher.exe` 1,319,936 bytes `f63d0298ab89bb9da5adfa6f2b08f4ecbebfadf94631153b4903cb9b03565059`；`pv-shim.exe` 326,144 bytes `8cc1e9aa6a130ccc096f1a2ecadfeffe1ff4d47c3a710836e5883556c4552d41`；`pv-inject.exe` 174,080 bytes `6d375748ab996d109cfd68499f6f3fa09743929da2c249ad97da7fe8fd8d1b92`；`pv_loader.dll` 1,571,328 bytes `fcb416acc8a603de7f4c938b559d66341768ceb8b946aadc58e8ccfae8dc7bb4`；`pv-proxy.exe` 2,777,600 bytes `1cd07f040b4fe3956154a3bd9c8f6badcf881ed41d6b691e16c01f695daa7893`。
  - **封裝**：`local/PhoenixVencord-Beta/` 更新五個 release 二進位與 `README-BETA.txt`；重建 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`：**2,724,923 bytes**，SHA-256 `e977ed81a093a4b443d5bd5a41b7b7ae95f96b2f8cb9410628972bcedf720334`；解壓檢查 8 個項目。
  - **實際執行檢查**：`cargo test --workspace --offline` = **138 passed, 0 failed, 1 ignored**（9 pv-core + 2 pv-inject + 21 pv-launcher + 32 pv-loader + 60 pv-plugins + 4 pv-proxy + 10 pv-shim；exit 0）；`cargo build --workspace --release --offline` exit 0；`local/e2e-auto-inject/run-auto-inject-e2e.ps1` exit 0（`ALL AUTO-INJECT E2E CHECKS PASSED`）。
  - **未驗證**：GUI 單一 Install 的實際點擊流程仍未手動測試；正式 Installed 版仍需使用者以新封裝執行 `pv-launcher.exe install`（或 `setup`／GUI `Install`）才會部署新版 `pv_loader.dll`、`pv-launcher.exe` 與 shim；官方更新對 root 的行為仍未知。
- 前一最新工作（2026-12-19，正常開啟 Discord 自動注入 `pv-shim`）：
  - **需求**：使用者要求直接正常開啟 Discord（不經 PhoenixVencord 捷徑）也要在 Phoenix 發行版自動注入；不可常駐背景、不可碰 registry，允許 Patch 但要有備份／還原。
  - **設計與檔案**：新增 `crates/pv-shim`（`Cargo.toml`、`src/lib.rs`、`src/main.rs`；Windows GUI subsystem `pv-shim.exe`，標記 `PHOENIXVENCORD_AUTO_INJECT_SHIM_V1`）。`pv_shim::install_auto_inject(discord_dir, bundle_dir)` 將 `%LOCALAPPDATA%\Discord\Discord.exe`（官方 root updater launcher，唯讀觀察 677,304 bytes、SHA-256 `46b25d304e4083d6…`，與 `app-1.0.9275\updater_launcher.exe` 相同）以 SHA-256 驗證複製為 `Discord.exe.pv-backup`，原子替換 root 為 `pv-shim.exe`，寫入 `auto-inject.json`（scheme 1、`discord_dir`、官方／shim SHA-256 與大小）；重複執行冪等；官方更新覆寫 root 後可重新備份並安裝 shim。
  - **Shim 行為**：`classify_launcher_args` 只把無參數或 `--processStart Discord.exe [--process-start-args ...]`（內層參數以 `split_windows_args` 解析、過濾 `--start-minimized`／`--start-minimized=...`）視為一般啟動；管理旗標（`--install`、`--uninstall`、`--download`、`--update`、`--check`、`--checkForUpdate`、`--updateSelf`、`--createShortcut`、`--removeShortcut`、`--releasify`、`--processStartAndWait`）、其他目標、未知參數、非唯一 `distribution = "phoenix"`、找不到 Phoenix 或 bundle 都委派備份官方 launcher。一般啟動以 `<bundle>\pv-inject.exe <phoenix_exe> <bundle>\pv_loader.dll -- --multi-instance --no-store --secrets file [client_args]` 注入最新官方 `phoenix-*\Discord.exe`（數字版本比較），環境變數 `PV_MODE=net-active`、`PV_CONFIG=<bundle>\config.toml`、`PV_LOG=<bundle>\pv-loader.log`，`CREATE_NO_WINDOW`；注入成功 shim 結束不常駐。委派以 `Command`／`CreateProcessW` 啟動 `.pv-backup` PE 並原樣傳參、不等待。注入失敗附加 `pv-shim.log`，fallback 官方備份；備份缺失時一般 Phoenix 啟動直接啟動最新 Phoenix（未注入）。`pv-shim.exe` 為 PE subsystem 2（GUI）、machine `0x8664`，`SHIM_MARKER` 在 release 檔案 offset 246000 唯一出現一次。
  - **還原與修復**：`uninstall_auto_inject(bundle_dir)` 在 root 仍是 shim 或不存在時，驗證備份 SHA-256 等於狀態記錄後還原官方 `Discord.exe` 並刪除備份、狀態；若 root 已被較新官方更新取代，保留新官方 root 只清過期備份／狀態；備份雜湊不符或無法還原時回報錯誤並中止解除安裝（`uninstall_bundle` 先呼叫它，失敗時保留 bundle 檔案）。缺備份時嘗試由最新 `app-*\updater_launcher.exe`（觀察與官方 root launcher 相同）修復；狀態不可讀時以 sibling `Discord` 目錄推得位置，備份有效才還原。`auto_inject_status` 回傳 `NotInstalled`／`Active`／`OverwrittenByOfficialUpdate`／`BackupMissing`／`StateUnreadable`。
  - **Launcher／GUI 整合**：`install_bundle` 複製 `pv-shim.exe`（共 6 檔）；`install_installed_edition` 在 `ensure_default_phoenix` 後呼叫 `install_auto_inject`，`InstalledOutcome.auto_inject` 記錄結果；CLI `install`／`install-portable` 對 Installed dest 套用、`status`／`discover` 與 GUI 初始狀態顯示 `Auto-inject (normal Discord.exe launch): …`；GUI `Install (Installed)` 顯示 auto-inject 結果、`Install / Update` 對 Installed dest 套用、`Uninstall` 訊息註明官方 launcher 還原；`uninstall_bundle` 移除 `pv-shim.exe`、`auto-inject.json` 並保留 `config.toml`／Phoenix／Discord 設定。`discover_phoenix_under` 改為數字逐段版本比較（新增測試 `2.0.99999` 與 `2.0.101652` 排序）。
  - **技術報告**：新增 `docs/technical/auto-inject.md`（需求限制、正式安裝 root launcher／`updater_bootstrap.exe`／`phoenix-2.0.101989` 身分與 SHA-256、官方捷徑形式、`updater_launcher.log`／`SquirrelSetup.log` 唯讀觀察、shim 設計、參數政策、狀態／還原／修復、觀察／推論／未知、工具與重現指令），更新 `docs/technical/README.md` 索引。
  - **實際執行檢查**：`cargo test -p pv-shim --offline` = 10 passed；`cargo test --workspace --offline` = **138 passed, 0 failed, 1 ignored**（9 pv-core + 2 pv-inject + 21 pv-launcher + 32 pv-loader + 60 pv-plugins + 4 pv-proxy + 10 pv-shim；exit 0）；`cargo build --workspace --release --offline` exit 0。`local/e2e-auto-inject/run-auto-inject-e2e.ps1` exit 0（`ALL AUTO-INJECT E2E CHECKS PASSED`）：A 一般啟動注入最新 Phoenix（`phoenix-2.0.200001` 優先於 `phoenix-2.0.99999`）＋base args＋`PV_MODE`／`PV_CONFIG`／`PV_LOG`；B `--processStart Discord.exe --process-start-args "--start-inactive --start-minimized"` 轉送 `--start-inactive` 並過濾 `--start-minimized`；C distribution `app` 委派備份原參數；D `--update` 委派；E 注入器 exit 1 → 先注入器再備份＋`pv-shim.log`；H 官方更新覆寫後重裝；G 解除安裝還原較新官方 launcher；F 缺備份＋注入失敗 → 直接啟動最新 Phoenix；正式 root `Discord.exe` hash 前後不變。
  - **release 二進位**：`pv-shim.exe` 326,144 bytes `b576d2a7190701b7c00c631cf987f682f04263fdb70b4b2f12ef74ba82118ddc`、`pv-launcher.exe` 1,331,200 bytes `8916a468263688824925cc2404a478ba9d0861f820855ca11d8d1947b5c5db8d`、`pv-inject.exe` 174,080 bytes `6d375748ab996d109cfd68499f6f3fa09743929da2c249ad97da7fe8fd8d1b92`、`pv_loader.dll` 1,571,328 bytes `fcb416acc8a603de7f4c938b559d66341768ceb8b946aadc58e8ccfae8dc7bb4`、`pv-proxy.exe` 2,777,600 bytes `1cd07f040b4fe3956154a3bd9c8f6badcf881ed41d6b691e16c01f695daa7893`。
  - **封裝**：`local/PhoenixVencord-Beta/` 更新五個 release 二進位與 `README-BETA.txt`（移除舊 `pv-loader.log` 與舊 `Launch-PhoenixVencord.cmd`；保留 `config.toml`、`themes/example.theme.css`）；重建 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`：**2,729,148 bytes**，SHA-256 `9790ad2c79e3aa32d9d0400d494cb0c0dff26a03103ff7ba68f4fed5111a3c9d`；解壓檢查 8 個項目 SHA-256 與 `target/release`／本地檔一致。
  - **安全邊界與未驗證**：代理未修改正式安裝、未部署 shim、未注入／啟動正式 Discord；正式安裝 `%LOCALAPPDATA%\Discord\Discord.exe` 仍為官方原檔。既有 Installed 版需使用者以新封裝重跑 `pv-launcher.exe setup` 或 GUI `Install (Installed)` 才會部署新 `pv_loader.dll`（含 mapper patch）、`pv-shim.exe` 與自動注入。官方更新是否覆寫 root／清除備份、重導向 `%LOCALAPPDATA%` 路徑、以及真實正常開啟注入仍屬未知／待使用者實測。
- 前一最新工作（2026-12-19，修復 Installed 版重啟仍見 No Access、重啟啟動路徑與 Known Folder 捷徑）：
  - **問題**：使用者回報關閉後重新開啟 Installed 版（`%LOCALAPPDATA%\PhoenixVencord`，官方 Phoenix 2.0.101989）仍顯示 `No Access`／`This account does not have access to Phoenix. Switch back to keep using Discord.`。唯讀檢查正式安裝 `pv-loader.log` 確認 DLL 有載入、`mode=net-active`，且兩個 experiment evaluator 都已修補為 `B0 01 C3`，因此 evaluator patch 不足以繞過此閘門。
  - **根因（靜態觀察）**：route handler `0x1467db80a..0x1467dcd17` 在 `0x1467dbb83: call 0x146752590`，`cmp al, 2`／`setne al`／`sete dl`，`0x1467dbe72: test al, al`、`0x1467dbe74: je 0x1467dc266`（normal page）。`0x146752590` 讀取 `router+0xe8` 的 `ClientAccessGate` 元件位元組（不存在為 `0xff`），於 `0x146752658: call 0x1508c419d` 呼叫 leaf mapper：原始 15 bytes `80 f9 ff 0f b6 c9 b8 02 00 00 00 0f 45 c1 c3`（`cmp cl,0xff; movzx ecx,cl; mov eax,2; cmovne eax,ecx; ret`）。元件存在且位元組為 0/1 時 mapper 原樣回傳，route handler 因而進入 gate 分支（`0x1467dc05a` 呼叫頁面狀態 getter `0x14a2b0411`），顯示帳號無存取權文案。簽章在 2.0.101989 `.text` 唯一命中 `0x1508c419d`（RVA `0x108c419d`），唯一 caller `0x146752658`；2.0.101652 也有唯一同簽章 `0x14eefa091`（但 legacy 路徑會先返回，不使用）。`0x146752590` 共 7 個 caller（`0x146754e1e/e2d`、`0x14675545b`、`0x1467dbb83`、`0x1468c83fe`、`0x1468d0af1`、`0x14698455a`），全部只以 `al == 2` 判斷是否跳過 gate 分支／telemetry／gate 動作。
  - **實作**：`crates/pv-loader/src/access_gate.rs` 新增 `GATE_MAPPER_PATTERN`、`RETURN_NO_GATE = [0xB8, 0x02, 0x00, 0x00, 0x00, 0xC3]`、`locate_gate_mapper()`（`.text` signature 掃描，缺少或重複皆 fail-closed）、`apply_gate_mapper_bypass()`（先驗可讀與 15 bytes 完整相符，再寫入 6-byte `mov eax, 2; ret`，不覆寫 leaf 尾端）。`lib.rs::install_gate_bypass()` 在非 legacy 路徑先嘗試 evaluator 再嘗試 mapper，以 mapper 成功為新版成功條件（evaluator 失敗僅記錄警告；mapper 失敗整體 fail-closed）。新增 2 個合成 PE 測試：mapper patch 與缺少／重複時 fail-closed。
  - **重啟啟動路徑**：`crates/pv-launcher/src/main.rs` 產生之 `Launch-PhoenixVencord.cmd` 不再寫死安裝當下的 Phoenix 路徑，而是設定 `PV_MODE=net-active`、`PV_CONFIG`、`PV_LOG`、`PV_PHOENIX` 後呼叫 `"%~dp0pv-launcher.exe" launch %*`；`pv-launcher launch` 每次重新探索 `%LOCALAPPDATA%\Discord\phoenix-*` 取最新版本（找不到才用 `PV_PHOENIX`），再以 `pv-inject.exe ... -- --multi-instance --no-store --secrets file` 注入並傳遞額外參數。新增 `resolve_launch_phoenix_in()`、`launch_in_process()` 與單元測試 `launch_prefers_newest_official_and_falls_back_to_env_hint`。`shortcut_paths()` 改用 `SHGetKnownFolderPath` 取得 `FOLDERID_Desktop`／`FOLDERID_Programs`（失敗退回 `%USERPROFILE%\Desktop`、`%APPDATA%\Microsoft\Windows\Start Menu\Programs`，並去重）。
  - **技術報告與文件**：`docs/technical/access-gate-bypass.md` 新增 §3.6（路由決策鏈、mapper 觀察、7 caller 表、producer 線索與未知），更新 §4 實作表、§5 測試與未知、§6 工具與重現、§7 結論；更新 `README.md`（access-gate、Launcher 重啟、更新 Installed 版、測試數、未知）；原始靜態輸出在 `local/notes/gate_mapper_patch_static_check.txt`、`gate_state_returns_callers.txt`、`gate_page_entry_xrefs.txt`、`gate_router_146784860.txt`。
  - **實際執行檢查**：`cargo test --workspace --offline` = **127 passed, 0 failed, 1 ignored**（9 pv-core + 2 pv-inject + 20 pv-launcher + 32 pv-loader + 60 pv-plugins + 4 pv-proxy；1 ignored 為 live manifest 測試，exit 0）；`cargo test -p pv-loader access_gate --offline` = 6 passed；`cargo build --workspace --release --offline` exit 0。release 二進位 SHA-256：`pv_loader.dll` 1,571,328 bytes `fcb416acc8a603de...`、`pv-launcher.exe` 1,243,648 bytes `bc8661ba52a7b1c8...`、`pv-inject.exe` 174,080 bytes `6d375748ab996d10...`、`pv-proxy.exe` 2,777,600 bytes `1cd07f040b4fe395...`。
  - **封裝**：`local/PhoenixVencord-Beta/` 更新上述四個 release 二進位與 `README-BETA.txt`（保留 `config.toml`、`themes/example.theme.css`；排除 `pv-loader.log` 與舊 `Launch-PhoenixVencord.cmd`）；重建 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`：**2,541,189 bytes**，SHA-256 `7a156f4d6bcb49b5207143351ebe0d470afc45655de7ab142748c2542bc9ad6b`（打包前確認四個二進位與 `target/release` SHA-256 一致）。
  - **安全邊界與限制**：代理只唯讀檢查正式安裝與 log，未修改、未注入、未重啟正式 Phoenix；正式安裝的 `pv_loader.dll` 仍是舊版（無 mapper patch），需要使用者以新封裝重新執行 `pv-launcher.exe setup` 或 GUI `Install (Installed)` 更新，並以 PhoenixVencord 桌面／開始功能表捷徑或 `Launch-PhoenixVencord.cmd` 重啟（直接開官方 `Discord.exe` 不經注入）。正式安裝目前也未見 Desktop／Start Menu 捷徑（可能安裝前於本次捷徑改動或遺失），重跑 `setup` 應重建。**尚未在真實 blocked 帳號動態驗證** mapper patch 更新後的效果（需隔離 Windows 帳戶／VM 或使用者重啟測試）。
- 前一波工作（2026-12-19，官方 Phoenix 自動下載與安裝、隔離端到端測試、文件與 Beta 套件同步）：
  - **官方 Phoenix 自動下載器**：新增 `crates/pv-launcher/src/phoenix_download.rs`（約 1,700 行含測試）。未指定 `<exe>` 且找不到既有 Phoenix 時，`pv-launcher install`／`setup` 與 GUI 的 `Install`／`Install (Installed)` 會抓取官方 manifest、下載並以 SHA-256 驗證官方 `full.distro`、以 `brotli-decompressor` 解壓（標準 Brotli 串流，開頭 `DMTBR001` metadata meta-block 由標準解碼器跳過）、解析 ustar TAR 的 `delta_manifest.json` + `files/...`，逐檔驗證 `New.Sha256` 後原子安裝到 `%LOCALAPPDATA%\Discord\phoenix-<version>\`，並更新 `install-state/phoenix.toml` 的 `next`（先寫 `.pv-backup`）。
  - **下載與快取細節**：採 WinHTTP FFI（停用 cookies、不修改全域代理、禁止 HTTPS→HTTP 降級）；快取於 `<discord_root>\download-app\<sha256>`，`.part` 支援 HTTP Range 續傳，網路錯誤保留 partial 以便續傳、416／起點不符／雜湊不符則清除重試（最多重試一次）。解壓器限制單檔 4 GiB／總量 8 GiB／10,000 檔，拒絕路徑穿越、反斜線、ADS/冒號、控制字元、Windows 保留裝置名、symlink/hardlink/device 等非 regular file/目錄 typeflag、未列入 manifest／大小寫不符／重複或缺少檔案，並驗證 TAR header checksum、`ustar` magic、兩個結尾零 block 與 `Discord.exe` 的 `MZ`、`discord-packaging.json` 的 `version=2`/`channel=stable`/`platform=win`/`runtime_executable=Discord.exe`。
  - **解析器與 GUI**：`resolve_phoenix_for_install_in` 抽出可測試邏輯；明確 `<exe>` 只驗證不下載，省略時重用既有 `%LOCALAPPDATA%\Discord\phoenix-*`（GUI 另會用隔離 `local/` 複本），都沒有才下載。GUI 下載與安裝改在背景執行緒執行，以 `PostMessageW` 發送 `WM_APP_STATUS (0x8001)`／`WM_APP_DONE (0x8002)`，以 `Mutex` slot 傳遞狀態與結果，`WORKER_BUSY` 防重入。
  - **依賴**：`crates/pv-launcher/Cargo.toml` 新增 `serde_json = "1"`、`sha2 = "0.10"`、`brotli-decompressor = "6.4.2"`；`Cargo.lock` 離線更新；`licenses/README.md` 補上 Rust crate 授權表。
  - **合成 fixtures 與測試**：`crates/pv-launcher/tests/fixtures/` 新增 9 個小型合成 `.distro`（`generate_fixtures.py`、`README.md`；不含任何 Discord 二進位）與 SHA-256 清單；涵蓋標準 Brotli／DMTBR001 解壓、7 種惡意或損壞套件拒絕、manifest 解析、本機 HTTP 302 轉址、Range 續傳、SHA 不符重試、原子安裝＋install-state＋快取重用、既有安裝不下載與 resolver 路徑政策。另保留 `#[ignore]` 的 live manifest 測試（只抓小型 manifest，本輪實跑輸出 `version=2.0.101989`、`sha256=4872f0c8...`）。
  - **技術報告**：新增 `docs/technical/official-phoenix-downloader.md`，記錄官方 manifest／套件格式觀察、`DMTBR001` 與 TAR header 證據、安裝器設計、測試證據與未知清單；同步更新 `docs/technical/README.md`、`README.md`、`TODO.md`。
  - **隔離端到端測試結果**：在 `local/e2e-official-download/`（覆寫 `LOCALAPPDATA`／`APPDATA`／`USERPROFILE`）以 release 建置執行完整官方下載安裝：231,400,509 bytes 約 6.1 秒下載完成、SHA-256 `4872f0c8...` 驗證、解壓 26/26、獨立重算 26 檔 SHA-256 全吻合（0 缺少／0 多餘）、安裝樹 748,417,821 bytes、`Discord.exe` SHA-256 `12419BC3...`、`install-state/phoenix.toml` = `next = "2.0.101989"`、無 staging 殘留、TAR 27 member 全 regular file／mode `0000644`／magic `ustar  \0`／結尾 1024 bytes 零（`local/notes/full_distro_tar_members.txt`）；重複 `install` 不下載；`status` 探索到 1 個隔離安裝；`setup` 安裝 Installed 版 6 檔案＋`pv-edition.txt=installed`＋隔離捷徑＋`distribution = "phoenix"`；正式安裝前後 3415 files／2,157,989,468 bytes／最新 mtime 完全不變。詳見 `docs/technical/official-phoenix-downloader.md` §3.5。
  - **封裝與文件同步**：`local/PhoenixVencord-Beta/` 已更新最新 `pv-launcher.exe`（1,225,728 bytes，與 `target/release/pv-launcher.exe` 同 SHA-256 `a5d117fc9e0d9c51...`；`pv-inject.exe`／`pv_loader.dll`／`pv-proxy.exe` 也與 release 一致）與 `README-BETA.txt`；重建 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（2,532,730 bytes，SHA-256 `f902d250fc4fb0b37bdde46533b6b61aa112133a72ab47f1ed64ad14498bf8d9`），排除 `pv-loader.log` 與含本機測試複本路徑的舊 `Launch-PhoenixVencord.cmd`（由 Install/Update 自動產生）。`README.md`、`TODO.md`、`HANDOFF.md`、`docs/technical/README.md`、`docs/technical/official-phoenix-downloader.md` 均已同步到最新狀態與雜湊。
  - **安全邊界**：單元測試與開發期間未下載 231 MB 套件；2026-12-19 使用者指示「開始測試」後，僅在 `local/e2e-official-download/`（覆寫 `LOCALAPPDATA`／`APPDATA`／`USERPROFILE`）執行完整官方下載安裝，未寫入正式 `%LOCALAPPDATA%\Discord\`（前後 3415 files／2,157,989,468 bytes／最新 mtime 不變）、未動 `installer.db`、未注入或終止任何正式行程、未啟動隔離下載的 `Discord.exe`。
  - **本輪實際執行檢查**：`cargo test --workspace --offline` = **124 passed, 0 failed, 1 ignored**（9 pv-core + 2 pv-inject + 19 pv-launcher + 30 pv-loader + 60 pv-plugins + 4 pv-proxy）；`cargo build --workspace --release --offline` 成功（exit 0）；`cargo test -p pv-launcher --offline` = 19 passed（1 ignored）；live manifest 測試實跑 1 passed；**隔離端到端**（`local/e2e-official-download/`）：空白環境 `install` 下載 231,400,509 bytes（約 6.1 秒）、SHA-256 `4872f0c8...` 驗證、解壓 26/26、獨立重算 26 檔 SHA-256 全吻合／0 缺少／0 多餘、安裝樹 748,417,821 bytes、`Discord.exe` SHA-256 `12419BC3...`、`install-state/phoenix.toml` = `next = "2.0.101989"`、TAR 27 member 全 typeflag `'0'`／mode `0000644`／magic `ustar  \0`／結尾 1024 bytes 零（清單 `local/notes/full_distro_tar_members.txt`）、重複 `install` 不下載、`status` 探索到 1 個隔離安裝、`setup` 安裝 Installed 版 6 檔案＋`pv-edition.txt=installed`＋隔離捷徑＋`distribution = "phoenix"`；正式安裝前後不變；Beta 套件以最新 release 重建（2,532,730 bytes，SHA-256 `f902d250...`），打包前確認四個二進位與 `target/release` 一致。
- 前一波工作（2026-12-19，接續 `31bb394`）：
  - **跨版本 access-gate bypass**：新增 `crates/pv-loader/src/access_gate.rs`（9 個 Phoenix app-access experiment 名稱、非可執行 section 8-byte 對齊 `{ptr,len,0}` slot 掃描、前置 slice 候選 `-2*width`/`-4*width`、一層指標表、x64 RIP-relative reference 掃描、`.pdata` + `primaryX64` chained unwind + tiny-leaf `0xcc` fallback、`B0 01 C3` evaluator patch），整合進 `PV_MODE=net-active` 與 legacy 模式；2.0.101652 維持 `ClientAccessGate` reader `RVA 0x757ce62` → `B0 02 C3`。失敗只寫 log、fail-closed 不 panic。
  - **Launcher 分移動版（Portable）與安裝版（Installed）**：`crates/pv-launcher/src/main.rs` 新增 `Edition`、`pv-edition.txt`、`setup`、`set-default`、`install-portable`；Portable 在所在資料夾運作，Installed 裝到 `%LOCALAPPDATA%\PhoenixVencord`、建立桌面／開始功能表捷徑並呼叫 `ensure_default_phoenix`。GUI 同步更新並新增 `Install (Installed)`。
  - **使用既有 Phoenix 安裝**：`pv-launcher`（`is_allowed_phoenix_exe`）與 `pv-inject` 允許 `%LOCALAPPDATA%\Discord\phoenix-*\Discord.exe` 原路徑，不重新下載、不改 Phoenix 本體；保留 `is_isolated_local_exe` 與 `..` escape 拒絕測試。
  - **預設 Phoenix**：`ensure_default_phoenix(discord_dir)` 將 `launcher_settings.toml` 的 `distribution` 改為 `"phoenix"`，保留其他行、先寫 `.pv-backup`、重複設定 fail-closed、冪等。只在 temp fixture 測試，未修改正式安裝設定。
  - **解除安裝**：`uninstall_bundle` 只移除 PhoenixVencord 檔案（`pv-inject.exe`、`pv_loader.dll`、`Launch-PhoenixVencord.cmd`、非執行中 `pv-launcher.exe`、`pv-edition.txt`、安裝版捷徑），保留 `config.toml`、Phoenix 與 Discord 設定／`.pv-backup`。
  - **參考授權與文件**：新增 `licenses/`（Vencord、PhoeCord + NOTICE、Sunbird、Ashcord、cinder、phoenix-themes 的授權全文與 `licenses/README.md`，註明 DiscordPhoenixPatcher 查無 LICENSE、僅行為參考）；完整重整 `README.md` 並加入「引用內容總表（主要引用了什麼）」；更新 `TODO.md`。
  - **前一波實際執行檢查**：`cargo test --workspace --offline` = **110 passed, 0 failed**（9 pv-core + 2 pv-inject + 5 pv-launcher + 30 pv-loader + 60 pv-plugins + 4 pv-proxy）；`cargo build --workspace --release --offline` 成功；`local/PhoenixVencord-Beta-v0.1.0-beta.2.zip` 重建為 **2,328,498 bytes**（不含測試 log）。本輪未對正式安裝做任何寫入或動態注入。
- 已提交並推送（`origin/main`，由新到舊）：
  - `5076b04` fix(launcher): merge GUI Install actions and move release artifacts out of repo root
  - `ece5161` feat(shim): auto-inject on normal Discord launch via backed-up root launcher shim
  - `ce7bbc9` fix(access-gate): patch ClientAccessGate mapper and relaunch newest Phoenix
  - `98c57fb` docs: record isolated end-to-end official Phoenix download test
  - `fd5078c` feat(launcher): auto-download and install official Phoenix when none is present
  - `523ec0d` docs(agents): record available IDA Pro and x64dbg tools
  - `5aa105b` AGENTS：要求交接報告與重要資源記錄
  - `e0e4c10` 產生之啟動腳本移除 `--start-minimized`
  - `78f93ba` 修正 Win32 launcher/settings 視窗背景繪製問題（使用者確認正常）
  - `5128c3c` Beta v0.1.0-beta.1：安全 ManaTheme 色表、`local/` 隔離檢查、launcher GUI、35 個外掛、63 個測試
  - `ca382ac`、`6dff1c9`、`3f8bfc9`：2.0.101652 嵌入 GPUI 設定研究筆記、TODO/HANDOFF、技術報告 `docs/technical/` 與 `embedded/style.rs` writer
  - `eb957c8` Beta v0.1.0-beta.2 基準
  - `15ef873` hook 實機 `DeveloperPage::render` (`0x0e07_0dcd`) 並修正 `div_flex` / `switch_into_any` ABI 閃退
  - `383ce02` hook `settings_title` (`0x08ea_3206`，14B indirect jump 保留 `rax`)、新增 `encode_developer_entry` 傳入真實 `r9` (`&mut Context`)
  - `0063161` 修正 `style::write` 套用順序（先於 `div_flex`/`div_flex_col`），卡片背景/圓角/padding/gap/邊框全數生效
  - `45ef9a3` 修正 `on_click_trampoline`（移除誤把滑鼠座標 `Point<Pixels>` 當成 `click_count` 的判斷），對齊 `Vencord` / `Backup & Restore` 卡片配色，更新 `AGENTS.md`（授權自行同步 git）
  - `4cdce38` 新增 `encode_title_entry` 傳入 caller return addr 保留左側原本 `開發人員` 標籤；完善全 7 頁結構
  - `3e84737` **依使用者提供的原版 Vencord 截圖 1:1 對齊視覺版面**：移除重複的大標題與副標、薰衣草粉 `Support the Project` 橫幅、平面 `Settings` 開關區 + `Notifications`、`Plugins` 雙欄卡片網格 + 綠底 `Plugin Management`、`Themes` 的 `Find Themes` / `External Resources` / `Local Themes` 操作列、`Cloud` 的 `Backend URL` 輸入框 + 綠/紅按鈕、`Backup & Restore` 的綠底 `Warning` 卡片 + 雙藍按鈕
  - `7d8f226` 新增 `Builders::switch_only`，將 `Plugins` 卡片升級為原版 `AddonCard` 單列標題布局（左名稱、右 `[Settings] [Toggle]`、下方說明）並移除根容器背景色以融入 Discord 原生背景
  - `2c5ba15` 全 repo Markdown 文件同步整理至 `55e2bd1`，優先順序切換為架構與功能優先
  - 功能閉環實作（`pv-core` + `pv-loader`）：
    - `Config::from_json` / `to_json_pretty`（`pv-core`）
    - `config_file_path()`（未設 `PV_CONFIG` 時回落 `%LOCALAPPDATA%\PhoenixVencord\config.toml`）、`themes_dir()` / `list_local_themes()`、`ensure_quickcss_file()` / `reload_quickcss()`、`open_path_in_shell()`、`export_settings_json()` / `import_settings_json()`
    - 修正 `pages.rs` 切換主題預設 / 清除主題時漏呼叫 `refresh_theme_overlay_from_host()` 的 bug
    - 嵌入式 `Vencord` / `Themes` / `Backup & Restore` 按鈕已接上真實檔案系統與 JSON 匯出/匯入動作（`866f795`）
  - 全量 41 個外掛對照上游 `../Vencord/src/plugins/` 稽核與修復 + 執行期接線修正：
    - `crates/pv-loader/src/embedded/pages.rs`：修正設定讀寫誤用 `meta.name` / `"NoTrack"` 問題，改為統一使用 `meta.id` / `"noTrack"`，確保嵌入式 GPUI 切換即時對應 `Chain`
    - `crates/pv-proxy/src/main.rs`：補上 `run_rest_response` 接線，讓 `FixImagesQuality`、`SpotifyCrack`、`FakeProfileThemes`、`NoProfileThemes`、`ShowHiddenChannels`、`ValidReply`、`SuperReactionTweaks` 等 REST 回應改寫生效
    - 修正 20+ 個外掛與原版 Vencord 的行為/設定差異（含 `FixImagesQuality` 保留 `?ex=&is=&hm=` 簽章與預設值 `false`、`NoReplyMention` 快取 `message_id -> author_id`、`OnePingPerDM` 比對 `self_id`、`MessageLogger` `MESSAGE_DELETE_BULK`/ephemeral 過濾、`RelationshipNotifier` 忽略主動刪除與補齊群組 DM、`SilentMessageToggle` `autoDisable` 狀態、以及 `FakeNitro` / `AutoDndWhilePlaying` / `GameActivityToggle` / `SpotifyCrack` / `SendTimestamps` / `TextReplace` / `ValidReply` 等）
  - 新增第 36～41 個外掛、Win32 設定文字修復與跨版本簽章掃描基礎：
    - `crates/pv-plugins/src/{custom_idle,new_guild_settings,force_owner_crown,pause_invites_forever,spotify_crack,streamer_mode_on_stream}.rs`（累計 **41 個內建外掛**）
    - `crates/pv-loader/src/sigscan.rs` + `detour::resolve_hook_target`：支援 IDA 風格 wildcard `.text` 唯一簽章掃描 fallback（0 或多筆皆 fail-closed）
    - `crates/pv-loader/src/ui.rs`：`WM_CTLCOLORSTATIC` 補上 `SetTextColor(0x001E_1F22)` 與 `SetBkColor(BG_COLOR_REF)`（`screen-settings-check2.png` 透明效果已確認來自使用者系統插件）
  - **外掛深度等價值升級 + 嵌入式非布林設定渲染**：
    - `crates/pv-core/src/plugin.rs`：新增 `Host::get_i64`、`Plugin::setting_choices`、`Plugin::setting_range`。
    - 升級 `clearURLs`、`customCommands`、`textReplace`、`customRPC`、`fakeNitro`、`noReplyMention`、`onePingPerDM`、`anonymiseFileNames`、`autoDndWhilePlaying`、`noBlockedMessages`、`noProfileThemes` + `fakeProfileThemes`、`messageLogger`、`newGuildSettings`、`ignoreActivities`、`superReactionTweaks`、`customIdle`、`relationshipNotifier`。
    - `crates/pv-loader/src/embedded/pages.rs`：展開的外掛卡片支援 `SettingValue::Integer` 與 `SettingValue::String`（選擇膠囊 / `Edit` 按鈕）。
  - **原生 UI 修改突破：右鍵選單 Hook 與自訂 Modal/MessageBox 引擎（本輪）**：
    - **右鍵選單（Context Menu Hook）**：
      - 逆向定位 Phoenix 2.0.101652 原生選單開啟函式 `open_context_menu`（`RVA 0x0549_781d`，VA `0x14549781d`，prologue `55 56 57 53 48 81 ec c8 00 00 00 48 8d ac 24 80 00 00 00`），該函式在第 5 個參數（caller `[rsp + 0x20]`，callee 入口 `[rsp + 0x28]`）傳入 `&mut Vec<MenuItem>`。
      - 查明 `MenuItem` 二進位結構（大小 `0x218`，536 位元組）：tag 位於 `+0x00`（`2` = `Action`），closure data 位於 `+0x10`，closure vtable 位於 `+0x18`（`0x153142d60`），標籤 `SharedString` 位於 `+0xb0`（form + ptr + len），危險樣式 variant 位於 `+0x206`。
      - 查明 `Vec<MenuItem>::grow_one` 擴充輔助函式 `RVA 0x07c5_5c1b`（VA `0x147c55c1b`）。
      - 實作 `crates/pv-loader/src/embedded/context_menu.rs`：Detour 攔截 `open_context_menu`，安全讀取現有選單項目標籤自動識別選單情境（`Message`、`User`、`Channel`、`Guild`、`Attachment`），以首個項目為樣板動態 clone 結構並寫入自訂閉包與標籤，點擊時透過靜態 trampoline vtable 派發至 Rust 回調。
    - **自訂 Modal 與 MessageBox 引擎**：
      - 實作 `crates/pv-core/src/ui.rs`：定義 `ModalDef`、`ModalAction`（Primary/Secondary/Critical）、`ModalResult` 與全域 Modal Stack（`open_modal`、`show_message_box`、`show_confirm_dialog`、`close_modal`、`dismiss_top_modal`），並新增 Windows 原生 `copy_to_clipboard`（`OpenClipboard`/`SetClipboardData`/`CF_UNICODETEXT`）。
      - 實作 `crates/pv-loader/src/embedded/modal.rs`：於 GPUI 視窗根層級渲染完整原生 Modal 覆蓋層（全螢幕半透明 scrim 遮罩、Discord 深色圓角卡片、大標題、內文、可選核取方塊、多樣式操作按鈕列），支援點擊遮罩或 Escape 自動關閉，並提供 Win32 `MessageBoxW` fallback。
      - 頁面與點擊整合：`embedded/pages.rs` 之 `handle_click` 優先派發 Modal 遮罩與按鈕點擊，並在 `build_page` 頂層疊加 `build_modal_layer`；`Backup & Restore` 匯入與清除設定完整串接原生確認對話框（`show_confirm_dialog`）與提示訊息（`show_message_box`）。
    - **新增原生 UI 外掛與外掛右鍵選單整合（累計 44 個內建外掛）**：
      - `crates/pv-plugins/src/copy_user_urls.rs`（`CopyUserURLs`）：在上游對應 `../Vencord/src/plugins/copyUserURLs/index.tsx`，於使用者右鍵選單注入「Copy User URL」，點擊複製至剪貼簿並彈出原生提示。
      - `crates/pv-plugins/src/view_raw.rs`（`ViewRaw`）：在上游對應 `../Vencord/src/plugins/viewRaw/index.tsx`，於訊息/使用者/頻道/伺服器右鍵選單注入「View Raw {Type}」，點擊開啟原生 GPUI Modal 展示格式化 JSON 資料並支援一鍵複製。
      - `crates/pv-plugins/src/view_icons.rs`（`ViewIcons`）：在上游對應 `../Vencord/src/plugins/viewIcons/index.tsx`，於使用者/伺服器/頻道右鍵選單注入「View Avatar/Banner/Icon」，點擊開啟原生預覽 Modal 並支援一鍵複製。
      - `crates/pv-plugins/src/message_logger.rs`（`MessageLogger`）：整合訊息與頻道右鍵選單「Clear Message History」與「Clear Message Log」原生確認彈窗。
  - 更早：網路 hook、主題 `mana_theme_sync` reload、`pv-proxy`、`pv-core`、`pv-plugins` 等
- 已驗證（實際跑過）：
  - **本輪（2026-12-20，GUI Install 合併與發布檔移出根目錄）**：
    - `cargo test --workspace --offline`：**138 passed, 0 failed, 1 ignored**（exit 0；9 pv-core + 2 pv-inject + 21 pv-launcher + 32 pv-loader + 60 pv-plugins + 4 pv-proxy + 10 pv-shim）
    - `cargo build --workspace --release --offline`：exit 0；`pv-launcher.exe` 1,319,936 bytes `f63d0298ab89bb9d…`、`pv-shim.exe` 326,144 bytes `8cc1e9aa6a130ccc…`（標記 offset 246000、唯一一次）
    - `local/e2e-auto-inject/run-auto-inject-e2e.ps1`：exit 0，`ALL AUTO-INJECT E2E CHECKS PASSED`（正式 root hash 前後不變）
    - 根目錄 release 檔已移除，唯 `pv_loader.dll` 仍被正式 Discord 行程載入鎖定未刪除；未終止或修改任何正式行程。
  - 前一波（2026-12-19，最新，正常開啟自動注入 `pv-shim`）：
    - `cargo test -p pv-shim --offline`：10 passed, 0 failed（exit 0）
    - `cargo test --workspace --offline`：**138 passed, 0 failed, 1 ignored**（exit 0；9 pv-core + 2 pv-inject + 21 pv-launcher + 32 pv-loader + 60 pv-plugins + 4 pv-proxy + 10 pv-shim）
    - `cargo build --workspace --release --offline`：exit 0；`pv-shim.exe` PE subsystem 2、含 `PHOENIXVENCORD_AUTO_INJECT_SHIM_V1` 一次（offset 246000）
    - `local/e2e-auto-inject/run-auto-inject-e2e.ps1`：exit 0，`ALL AUTO-INJECT E2E CHECKS PASSED`（輸出 `local/e2e-auto-inject/run.log`；正式 root hash 前後不變）
    - 未在正式安裝部署 shim、未啟動正式 Discord；既有 Installed 版需重跑 `setup`／`Install (Installed)`。
  - 前一波（2026-12-19，重啟仍 No Access 修正）：
    - `cargo test --workspace --offline`：**127 passed, 0 failed, 1 ignored**（exit 0；9 pv-core + 2 pv-inject + 20 pv-launcher + 32 pv-loader + 60 pv-plugins + 4 pv-proxy）
    - `cargo test -p pv-loader access_gate --offline`：6 passed（含新增 `patches_unique_gate_mapper_to_return_no_gate`、`fails_closed_on_missing_or_ambiguous_gate_mapper`）
    - `cargo build --workspace --release --offline`：exit 0
    - 2.0.101989 唯讀靜態掃描：mapper 簽章唯一命中 `0x1508c419d`、唯一 caller `0x146752658`；`0x146752590` 7 個 caller 全部只判斷 `al == 2`（`local/notes/gate_mapper_patch_static_check.txt`、`local/notes/gate_state_returns_callers.txt`）
    - 未動正式安裝、未動正式 `pv_loader.dll`／捷徑；使用者需以新封裝重跑 `setup`／`Install (Installed)` 後，從 PhoenixVencord 捷徑重啟驗證
  - 前一波（2026-12-19，官方 Phoenix 自動下載器）：
    - `cargo test --workspace --offline`：**124 passed, 0 failed, 1 ignored**（9 pv-core + 2 pv-inject + 19 pv-launcher + 30 pv-loader + 60 pv-plugins + 4 pv-proxy）
    - `cargo build --workspace --release --offline`：exit 0
    - `cargo test -p pv-launcher --offline`：19 passed, 0 failed, 1 ignored（合成 fixtures + 本機 WinHTTP／`TcpListener` 測試）
    - `cargo test -p pv-launcher --offline fetches_live_manifest_and_parses -- --ignored --nocapture`：1 passed（只抓官方小型 manifest：`version=2.0.101989 sha256=4872f0c8317f39320c6374387dd04417b77ea5ba38b9755d575bc2268393d9cb`）
    - 隔離端到端（CLI，`local/e2e-official-download/`）：完整官方 `full.distro` 231,400,509 bytes 下載／SHA-256 驗證／解壓 26/26／安裝 `phoenix-2.0.101989`；獨立核對 26 檔案 748,417,821 bytes、0 雜湊不符／0 缺少／0 多餘、無 staging 殘留；TAR 27 member 全 regular file（`local/notes/full_distro_tar_members.txt`）；重複 `install` 不下載；`setup` 安裝 Installed 版、建立捷徑、`distribution = "phoenix"`；正式安裝前後不變。
    - 本輪未修改正式安裝、未更新 `installer.db`、未啟動新下載的 `Discord.exe`、未在 GUI 點擊完整下載流程；Beta 套件已用最新 release 建置重建（`local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`，2,532,730 bytes，SHA-256 `f902d250...`）。
  - 前一波（2026-12-19）：
    - `cargo test --workspace --offline`：exit 0，合計 **110 tests passed**（9 pv-core + 2 pv-inject + 5 pv-launcher + 30 pv-loader + 60 pv-plugins + 4 pv-proxy，0 failed）
    - `cargo build --workspace --release --offline`：exit 0；已更新 `local/PhoenixVencord-Beta/{pv_loader.dll,pv-launcher.exe,pv-inject.exe,pv-proxy.exe}` 與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip`（歷史封裝當時 2,328,498 bytes；最新封裝見上一節，2,532,730 bytes）
    - `pv-launcher.exe status`（唯讀）：Edition=Portable、探索到正式 Phoenix `2.0.101989`、`distribution = "app"`（僅唯讀、未修改）、Built-in plugins 44
  - 先前輪次（保留歷史證據）：
  - 實機 smoke test（`local/phoenix-2.0.101652/Discord.exe`，PID `30100`）：實機無 crash，啟動後結束行程，未觸碰生產環境或憑證。
  - **嵌入式 GPUI 設定 1:1 視覺對齊實機驗證（`local/phoenix-2.0.101652/Discord.exe`，只用 `local/` 複本，PID `16480`）**：
    - `exact-1-vencord.png`、`exact-2-plugins.png`、`exact-3-themes.png`、`exact-5-cloud.png`、`exact-6-backup.png` 全部渲染正常、無閃退
    - 左側 `開發人員` 標籤保持不變，右上標題列顯示當前分頁名稱；`Plugins` 雙欄網格對齊整齊
    - **AddonCard 布局實機驗證（PID `12136`）**：`local/beta-test/addoncard-plugins.png` 確認 `NoTrack` / `SilentTyping` / `Unindent` / `MessageLogger` / `NoReplyMention` / `ClearURLs` / `SendTimestamps` / `AnonymiseFileNames` 雙欄緊湊對齊，無閃退
    - 測試後皆已結束 `local/` 複本行程，未觸碰任何原安裝行程或憑證
  - 以 `local/PhoenixVencord-Beta/Launch-PhoenixVencord.cmd` 啟動 `local/` 複本：2 秒時 `Zed::Window` 可見、observers installed
  - 獨立 Win32 設定視窗 `PhoenixVencordSettingsWnd` 可見且載入 35 外掛 UI；模擬 `Ctrl+Shift+V` 可顯示（`settings_visible_after=True`），截圖 `local/beta-test/screen-settings-check2.png`
  - Beta zip：`local/PhoenixVencord-Beta-v0.1.0-beta.1.zip`（約 771 KB）
- 進行中／阻塞：
  - **技術報告已同步更新**：`docs/technical/README.md` 與 `docs/technical/embedded-gpui-settings-2.0.101652.md`（整理 2.0.101652 嵌入 GPUI 設定的 RVA/ABI/layout、StyleRefinement 欄位編碼、click/switch/frames 行為、側欄 list hook/stub、`settings_section` entry/trampoline/show 驗證、上游 Vencord 設計基準、目前實作狀態與必驗清單）。本輪補入第二次唯讀參考閱讀的細節：`push_grows=true`、row kind 掃描（0/1/5）、donor/captures 驗證、wrapper vtable 驗證與 8 表需求、icon 優先序、click attach layout、switch on_change 自寫 Rc/vtable、entity/notify 與 next-frame push；均標為觀察或 [REF] 未 live 驗證。逐步證據仍在 `local/notes/embedded-ui-2.0.101652.md`（§8 為本次補充）。
  - 嵌入式原生 GPUI 設定（`crates/pv-loader/src/embedded/`）：**核心模組已實作並於 `local/` 複本完成全 7 頁渲染與點擊重繪實機驗證**（目前 `pv_loader` 內 30 個測試全過）。後續優先順序已依使用者指示調整為：**先完成架構與功能閉環（設定檔持久化、Themes `.theme.css` 實檔掃描與 QuickCSS、Backup & Restore JSON 匯出/匯入、外掛深度與簽章韌性），UI 細節精修排後。**
    - `crates/pv-loader/src/embedded/memory.rs`（`VirtualQuery` 安全讀取 helpers）
    - `crates/pv-loader/src/embedded/stub.rs`（`E8 rel32 90` call patch、12B/14B abs jmp、`alloc_near`、`list_call_entry`、`settings_section` entry stub）
    - `crates/pv-loader/src/embedded/selection.rs`（`CARRIER = 17`、`VencordPage` 7 頁、`Selection`、`RowVtable` 驗證與 8 個 wrapper vtables）
    - `crates/pv-loader/src/embedded/sidebar.rs`（`0x157393` list-call hook、donor/captures 驗證、`clone_captures` + `clone_weak`、divider/heading/page rows 追加）
    - `crates/pv-loader/src/embedded/gpui.rs`（element builders、`holds_element`、click attach、switch row `on_change` 自寫 Rc/vtable、`notify_redraw`）
    - `crates/pv-loader/src/embedded/pages.rs`（7 個 Vencord 分頁：Vencord / Plugins / Themes / Updater / Cloud / Backup & Restore / Patch Helper，接 `host_state()` / `plugin_chain()` / `save_config_to_env()` / `mark_theme_dirty()`）
    - `crates/pv-loader/src/embedded/section.rs`（`0x128bb8` detour/trampoline/post-hook，`holds_element` 驗證後覆寫 `AnyElement`）
    - `crates/pv-loader/src/embedded.rs` 與 `crates/pv-loader/src/lib.rs`：`net-active` 模式自動呼叫 `embedded::install(base)`（可設 `PV_NO_EMBEDDED_UI=1` 關閉；任一 bytes/prologue 不符 fail-closed）
  - **Access-gate bypass**：2.0.101652 的 `ClientAccessGate` reader（RVA `0x757ce62`，`B0 02 C3`）、2.0.101989 的 experiment-slot evaluator patch（`access_gate.rs`，`B0 01 C3`）與本輪新增的 `ClientAccessGate` mapper patch（`0x1508c419d` → `B8 02 00 00 00 C3`，RVA `0x108c419d`）均已實作並通過合成 PE 單元測試；使用者回報 2.0.101989 重啟仍見 No Access 後，mapper patch 靜態定位與整合已完成，但**更新後在真實 blocked 帳號的動態效果尚未驗證**（需隔離測試帳號／VM 或使用者以新封裝更新 Installed 版後重啟）。元件位元組 producer（`0x146899668`、`G1=0x160667a91`／`G2=0x160667a90` setter、`PhoenixSetting`、rollout 資料區）與帳號 auth／網路回應的完整關係仍屬未知，mapper patch 直接繞過消費端決策。
  - 本地複本可能共用 OS keychain session；避免讀取憑證與 `--logout`。
  - Win32 設定視窗靜態標籤繪製問題待檢查（截圖 `local/beta-test/screen-settings-check2.png`）。

## 2. 關鍵資源與可重現指令

### 2.1 IDA Pro 9.4 與已完成的分析（早期重要資源，勿忘）

- IDA Pro 9.4 安裝於 `%APPDATA%\Hex-Rays\IDA Pro\`，內有 `idat.exe`（headless）、`ida.exe`、Hex-Rays、Python 3.11、MCP plugin。
  - **`idat.exe` 不在 PATH**；在 `C:\Program Files` 搜尋不到。請直接呼叫 `%APPDATA%\Hex-Rays\IDA Pro\idat.exe`。
  - Headless 用法：`idat.exe -A -S<script.py> <input.exe>`（`analyze.log` 已證明可成功執行）。
- 已建好的 IDA 資料庫：`local/ida/phoenix-2.0.101652.i64`（約 6.37 GB）。
  - `local/ida/analyze.log` 顯示分析完成：`ANALYSIS_DONE 2142.7 s, functions: 1957876`，已成功 `save_database`。
  - binary image base `0x140000000`；RVA = VA - `0x140000000`。
- 既有腳本（`local/ida/`）：
  - `analyze.py`：對 `local/phoenix-2.0.101652/Discord.exe` 全自動分析並儲存 `.i64`。
  - `inspect_hooks.py`：反編譯 `http_send`、`http_poll`、`gateway_send_text`、`gateway_inflate`、`gateway_send`、access gate reader，輸出 `hooks_decompile.txt`。
  - `inspect_abi.py`：反編譯呼叫端 ABI（輸出目標 `abi_details.txt`；目前目錄未見此檔，執行時注意）。
  - `init.py`、`test.py`：連線/測試用；`small.exe(.id0/.id1/...)` 為小型測試資料庫。
  - 其餘日誌：`inspect_hooks.log`、`inspect_abi.log`、`analyze.log`、`hooks_decompile.txt`。
- 其他靜態／動態分析工具：
  - **x64dbg（使用者確認可用，2026-12-19）**：`%USERPROFILE%\Downloads\snapshot_2026-05-27_12-11\release\x64\x64dbg.exe`（`x96dbg.exe` 位於 `%USERPROFILE%\Downloads\snapshot_2026-05-27_12-11\release\x96dbg.exe`），x64dbg MCP Server 插件在 `%USERPROFILE%\Downloads\x64dbg-MCP-Server-v1.9.zip`。僅可用於 `local/` 隔離複本或自有測試檔；絕不可 attach／debug 正式或執行中的 Discord／Phoenix，也不可記錄憑證。
  - IDA Pro MCP：`%APPDATA%\Hex-Rays\IDA Pro\plugins\mcp-plugin.py`，可用 `local/tools/ida_mcp_raw.py` 以 JSON-RPC 呼叫。
  - `local/tools/scan_refs.py`：mapped PE 載入、byte/string 搜尋、RIP-relative xref、`.pdata` function bounds、Capstone disassembly。
  - 系統 `python`（`%LOCALAPPDATA%\Programs\Python\Python310\python.exe`）已安裝 `pefile`、`capstone`、`numpy`（已用 `python -c "import ..."` 驗證）。
  - `rg` 可用。PowerShell 顯示中文時可能 mojibake；讀 UTF-8 檔可用 Python `io.open(..., encoding='utf-8')`。

### 2.2 測試對象與隔離路徑

- 分析／測試複本：`local/phoenix-2.0.101652/Discord.exe`
  - Phoenix 2.0.101652, stable/win，534,979,000 bytes
  - SHA-256 `5936E95F13AA4112B1115AFC9C2BD158B7D802681145F73D2F823DD202CE93B0`
- 官方下載器端到端隔離根目錄：`local/e2e-official-download/`（內有 `AppData\Local\Discord\phoenix-2.0.101989`、`download-app\4872f0c8...`、`install-state\phoenix.toml`、`dest`／`dest2`、Installed 版 `AppData\Local\PhoenixVencord` 與 `cli-install.log`／`cli-reuse.log`／`cli-setup.log`）；執行時覆寫 `LOCALAPPDATA`／`APPDATA`／`USERPROFILE`，不指向正式安裝。
- 動態測試必須只用 `local/` 複本，日誌須在 `%LOCALAPPDATA%\DiscordPhoenix\`（不是 `Discord-PhoenixData`）。不可碰正式安裝、不可 `--logout`、不可記錄 token/Authorization/Cookie。
- 啟動腳本不要加 `--start-minimized`（會造成初始視窗隱藏/透明）。
- 測試前留意 shell 可能殘留 `PV_NO_UI` 環境變數（必要時 `Remove-Item Env:PV_NO_UI`）。

### 2.3 Oracle / 參考資料（只讀，不複製程式碼）

- 本專案技術報告（可提交）：`docs/technical/embedded-gpui-settings-2.0.101652.md`、`docs/technical/access-gate-bypass.md`、`docs/technical/official-phoenix-downloader.md`（索引 `docs/technical/README.md`）。
- 官方 Phoenix 下載器原始資料（`local/notes/`）：`phoenix-manifest-latest.json`（manifest 原文）、`full_distro_delta_manifest.json`（26 筆 `New` manifest）、`full_distro_first.tarheader.bin`（TAR 第一 header）、`full_distro_tar_members.txt`（實際 `full.distro` 27 個 TAR member 順序／大小／typeflag／mode／magic）、`dmtbr_refs_2.0.101989.txt`（更新器 `DMTBR001` 相關反組譯節錄）；合成 fixtures 在 `crates/pv-launcher/tests/fixtures/`；端到端隔離輸出在 `local/e2e-official-download/`。
- 參考專案授權與引用說明：`licenses/README.md`（含 Vencord、PhoeCord、Sunbird、Ashcord、cinder、phoenix-themes 授權全文；DiscordPhoenixPatcher 查無 LICENSE）。
- 跨版本 access-gate 研究筆記與工具：`local/tools/exp_slots_debug.py`、`local/tools/dis_gate.py`、`local/tools/scan_refs.py`、`local/notes/exp_evals_2.0.101989.txt`、`local/notes/exp_ptr_refs_2.0.101989.txt`、`local/notes/gate_funcs_2.0.101989.txt`、`local/notes/gate_page_2.0.101989.txt`、`local/notes/dis_gate_callers.txt`、`local/notes/dis_1508e838f.txt`；mapper／路由分析：`local/notes/gate_mapper_patch_static_check.txt`、`local/notes/gate_state_returns_callers.txt`、`local/notes/gate_page_entry_xrefs.txt`、`local/notes/gate_router_146784860.txt`、`local/notes/gate_mapper_side_effects.txt`、`local/notes/gate_fn_146752590_146754e5c.txt`、`local/notes/gate_route_branch_2.0.101989.txt`、`local/notes/gate_dispatch_2.0.101989.txt`。
- DiscordPhoenixPatcher（<https://github.com/Vendicated/DiscordPhoenixPatcher>，查無 LICENSE）官方參考檔案曾以唯讀方式取得（`host.ts`/`pe.ts`/`references.ts`），僅供行為規則比對；本 repo 的 `crates/pv-loader/src/access_gate.rs` 為獨立 Rust 重寫。
- PhoeCord v1.3.8 下載與原始碼：`local/refs/phoecord-downloads/`
  - 可執行檔 `local/refs/phoecord-downloads/bin/phoecord.exe`（只作唯讀 oracle；釋放檔 SHA-256 已驗證，見 `local/notes/phoenix-2.0.101652-native.md`）。
  - 原始碼（參考用）：`local/refs/phoecord-downloads/src/phoecord-1.3.8/crates/...`
    - 設定側欄 hook 參考：`phoecord-loader/src/hooks/settings_sidebar.rs`
    - 設定頁面替換參考：`phoecord-loader/src/hooks/settings_page.rs`
    - 元素繪製／樣式／點擊：`phoecord-loader/src/hooks/{element,section_draw,style,click}.rs`
    - locator：`phoecord-sigs/src/locate/settings.rs`、`phoecord-sigs/src/table.rs`、`table/settings.rs`
- Oracle 輸出（已存檔）：
  - `local/notes/phoecord-sigs-2.0.101652.txt`（structural locators、layout、signature-table 名稱與 RVA）
  - `local/notes/phoecord-check-2.0.101652.txt`（typed locators；settings_page 因舊 switch-row AOB 未匹配而 missed）
- 我們的即時研究筆記（部分內容較舊，仍可查）：
  - `local/notes/phoenix-2.0.101652-native.md`
  - `local/notes/theme_disasm.txt`
- 上游 Vencord（行為與設計基準）：
  - `../Vencord/src/plugins/_core/settings.tsx`：Vencord Settings 側欄段落、panel/category/custom layout、預設位置 aboveNitro、各分頁定義。
  - `../Vencord/src/components/settings/tabs/`：Vencord、Plugins、Themes、Updater、Sync 分頁 UI 原型。
- 注意：PhoeCord/Sunbird/Ashcord 僅可作為研究與行為對照，**不可**複製其程式碼或二進位到本 repo/發佈檔。

## 3. 關鍵技術發現（已驗證的靜態事實）

### 3.1 2.0.101652 核心 RVA（`.text`）

| 名稱 | RVA |
|---|---|
| `http_send` | `0x0e982640` |
| `http_poll`（vtable / fn） | `0x17d1c5d0` / `0x0e9a1940` |
| `rust_alloc` / `rust_dealloc` | `0x075653b0` / `0x07565410` |
| `gateway_inflate` / `gateway_frame` | `0x0e8881c0` / `0x0e8b2020` |
| `gateway_send` / `gateway_send_text` | `0x0e8abc30` / `0x0e8bbb20` |
| `client_state` | `0x0e870df0` |
| `bytes_static_vtable` | `0x181fb770` |
| `frame_schedule` | `0x09100d30` |
| `app_notify` | `0x0a8f9b60` |
| `overlay_render` | `0x079ae4c1` |
| `mana_theme` set_global / global / sync / get_mut | `0x0a1e9c90` / `0x0a1f68b0` / `0x0a12f600` / `0x0d5ce177` |
| access gate reader `ClientAccessGate` | `0x757ce62`（prologue `55 56 57 53 48 83 ec 68 ...`；patch `B0 02 C3`） |
| `desktop_access_gate_blocked` 字串 | RVA `0x13ad3248` |

Layouts：HTTP request size `0x168`（body `+0x78`、url `+0xb0`、method `+0xf8`）；HTTP response `Streamed { status: 0x1c0 }`；`client_state` state arg 1、guild_versions `+0x88`；`ManaThemeLayout { theme_ref: 0, colors_ref: 0x10, pre_filter: 0x20, arc_theme_colors: 0x70, arc_colors_data: 0x10, base_theme: 0xb8, gradient_tag: 0xa0, gradient_none: 2 }`。

### 3.2 設定嵌入（GPUI UI）結構定位 2.0.101652

完整 ABI/layout/prologue 證據與未知清單見 `local/notes/embedded-ui-2.0.101652.md`；以下為摘要。

- 結構化 locator 全部 found：`settings label`、`settings visibility`、`settings section`、`settings sidebar rows`、`settings sidebar group`、`settings title`、`settings page changed`、`settings layer`。
- `settings page byte = 0x614`；`settings captures = none (arguments)`（Windows 以 arguments 傳遞）。
- `sidebar captures = Captures { len: 0x60, weak: 0x38, page: 0x58, counted: [0x08, 0x20, 0x28], inlined: true, push_grows: true }`。
- `sidebar list call`：VA `0x140157393`（RVA `0x157393`），在 render `0x14015341e` 內（inlined dyn call，最後 push 之後）。其餘 indirect calls：`0x140157214`、`0x140157280`、`0x140157393`、`0x140157509`、`0x1401575db`、`0x14015772c`、`0x140157885`。
- `SwitchRow { len: 0x258, labelled: 0x1e8, on_change: 0x240 }`。
- Signature-table 名稱（部分 RVA，完整清單見 `phoecord-sigs-2.0.101652.txt`）：
  - `element_div 0x0a717920`、`element_into_any 0x0a7413f0`、`element_push_child 0x0a65bf20`、`element_style 0x0a72dc70`、`element_text 0x0a604820`、`element_group 0x0a72e8c0`、`element_style_default/element_layout 0x0a978da0`、`element_click 0x0a6bdd3f`、`element_id 0x0a6b7634`
  - `element_input_bar 0x093fe600`、`element_input_into_any 0x09775a30`、`element_input_value 0x0a0e60d0`、`element_input_read 0x051dc738`、`element_input_new 0x100b12c6`
  - `dismiss_build 0x000a7202`、`dismiss_register 0x0a372e00`、`frame_schedule 0x09100d30`、`app_notify 0x0a8f9b60`
  - `layer_host_render 0x07a9598f`、`settings_header 0x07ec4ef4`、`settings_title 0x08ea3206`
  - `settings_sidebar_push 0x0034f2f0`、`settings_sidebar_row 0x002a0592`、`settings_sidebar_row_vtable 0x130bd410`、`settings_sidebar_clone_weak 0x0a8d8bd0`
  - `settings_sidebar_clone_context` missed（render 自己 clone）；`settings_sidebar_list` missed（render 自己做 dyn call）
- 這些 structural locator 的 RVA 目前 oracle `sigs` 只印名稱/狀態，**尚未全部抽出確切函式 RVA**；需用 IDA DB（`local/ida/phoenix-2.0.101652.i64`，可用 `idat -A -S` 或 `idalib`/Python）或自有 scanner 依結構事實取得。
- 已從 IDA DB 驗證（詳見 `local/notes/embedded-ui-2.0.101652.md`）：
  - `settings_section` = `sub_140128BB8`（RVA `0x128bb8`，6 個 fastcall 參數，`rcx=out`、`rdx=self`，`self+0x614` 為 page byte，case 0x11/Developer 輸出空元素）。
  - Carrier 頁面：**用 page 17（0x11 Developer）**，原生為空頁，替換輸出安全。
  - `settings_sidebar_list`：render `0x14015341e` 內 `0x140157393` 為 `call qword ptr [rip+0x1935fadf]`，CFG slot VA `0x1594b6e78` -> `jmp rax` thunk；列表 Vec header 在 `[rbp+0x1990]`，item size `0xa8`（cap/ptr/len 假設需於 hook 實作驗證）。
  - 側欄 row builder `sub_1402A0592`（RVA `0x2a0592`，item `0xa8`，captures 0x60 layout `{counted 0x08/0x20/0x28, plain 0x10/0x18/0x30, weak 0x38..0x57, page 0x58}`），page-row vtable VA `0x1530bd410`（RVA `0x130bd410`）；row icon `+0xa0`、selected byte `+0xa2`。`settings_sidebar_clone_weak 0xa8d8bd0` **verified valid**.
  - Switch builders verified on 2.0.101652: `switch_new 0x14de9be1b`, `switch_label 0x149848c40`, `switch_desc 0x14d47f34d`, `switch_on_change 0x14005ca88`, `switch_into_any/div 0x1400b0811`; `RowLayout { len 0x258, labelled 0x1e8, on_change 0x240 }`; `switch_on_change` is monomorphized for a zero-sized closure (ignores r8/r9) so write our own static Rc/vtable at `+0x240/+0x248`.
  - Style field encodings confirmed from reference `style.rs` (lengths/padding/background/border/radii/opacity/text_color/font_size/enum offsets; `write()` all-or-nothing) — see `local/notes/embedded-ui-2.0.101652.md` §3.2.
  - Element builders：`element_div 0xa717920`（out `0x88` 或 `0x90` bytes，待確認）、`element_into_any 0xa7413f0 -> 0x14a604a30`、`element_push_child 0xa65bf20`、`element_style 0xa72dc70`、`element_text 0xa604820`、`element_group 0xa72e8c0`、`empty_element 0x14935d160`、`shared_string static 0x14a127a50` / `from_str 0x14a7ba007`。
  - 未定：`element_click/id` 真正入口與 interactivity accessor、switch/input/dismiss/frames ABI、`sub_14034F2F0` push ABI、settings_visibility/group/page_changed/layer 確切 RVA。
  - 本輪技術報告補充（[REF] 行為對照、尚未實作/未 live 驗證）：
    - 側欄 list hook：原呼叫 `0x157393` 驗證 bytes `FF 15 DF FA 35 19` + CFG slot `0x1594b6e78`；near stub 14B `FF 25 00000000 <abs64>`，entry 保存 5 暫存器、`sub rsp,0x20`、`rcx=[rsp+0x70]`、還原後經 slot 分派。`push_grows=true`：push 前驗證列表/rows/donor；替 client row 換 `wrapper[0]`、選擇時清 `+0xa2`；依序 push divider(7)、heading(2, SharedString@+8)、我方 page rows（clone donor captures、page byte=17、vtable=`wrapper[page]`）。
    - Row/donor 規則：item kind 0/1 直接 row、5 為 boxed (`+0x50`)、其他略過；要求 `row+0x58 == 0x1530bd410`；`looks_like_captures` 驗證 tag<=1、counted ptr `+8/+0x20/+0x28` 非零且對齊 8、weak external `+0x40` 非零且對齊、page byte `<30`；無 donor => NoPageRow 不寫入。
    - Wrapper vtable：沿用 client drop/size(0x60)/align(8)，3 call slot 先 `SELECTION.select(page)`（0=清除）再 tail-call client；reference 9 表、我方 7 分頁需 8 表（0 + 1..7）。Selection 另含 owner view：`shown(view, page)` 只在 `client_page==17` 且 owner CAS 0→view 或 owner==view 時有效，離開 carrier/view 重建即清除。
    - `settings_section` entry stub 流程：push rsi/rdi、sub rsp,0x48、保存 r8/r9、呼叫 enter、還原四參數並把原 stack args `[rsp+0x80]/[rsp+0x88]` 複製到 shadow `[rsp+0x20]/[rsp+0x28]`、call trampoline、存 rax、呼叫 post(sret,self,window,cx)、還原 rax 回傳；post 以 `holds_element`（4 words，前三非零、第四 0）檢查後覆寫 32B AnyElement 或先於 sret 建空 div 再 append；client 原元素留在 frame arena。
    - Click：`ELEMENT_ID=0x390` (0x28B；unset first byte `0xff`，tag 2 + SharedString@+8)、`CLICK_LISTENERS=0x2e8`（empty `[0,8,0]`、entry 16B `{Rc ptr,vtable}` 經 `rust_alloc(16,8)`）；自有 static `RcBox{strong:1<<60,weak:1,key}`（每 key 一個，上限 4096）+ vtable `{drop=0,size=8,align=8,call_once/mut/call=on_click}`；只於 id 未設且 list 空時附加，callback 讀 key、catch_unwind、ClickEvent count@+0 (1..64)、modifiers@+0x11、Windows position@+8。
    - Switch：`switch_new`→`switch_label`（SharedString@row+0x98、複製 0x1e8 prefix）→回寫 prefix→自寫 `row+0x240` Rc pointer 與 `row+0x248` static vtable→`switch_into_any`；`on_change(data,value,window,app)` key=`*data`, `on = value&0xff !=0`。`switch_on_change 0x14005ca88` 是 zero-sized closure 單型化，不能拿來寫自訂回呼。
    - Frames：`cx` app@+0、entity u64@+8（version high32 !=0）；`entity_of`/`notify` 走 `app_notify(app, index, version)` (`0x0a8f9b60`)；reference next-frame push 以 `frame_schedule` 推 16B box 再換 vtable；2.0.101652 oracle 的 Window callbacks offset 為 `0x3830`（reference 測試用 0x3558/0x3070，需 live 驗證）。

### 3.3 2.0.101989 正式安裝唯讀觀察與 access-gate 靜態分析

- 正式安裝路徑（唯讀分析，代理未寫入／注入／啟動）：`%LOCALAPPDATA%\Discord\phoenix-2.0.101989\Discord.exe`。
  - `launcher_settings.toml` 觀察為 `distribution = "app"`。
  - `install-state/app.toml`：`next = "1.0.9275"`；`install-state/phoenix.toml`：`next = "2.0.101989"`；`install-state/handoff.toml`：`from="phoenix"`、`to="app"`、`trigger="settings_switch_back"`、`from_version="2.0.101652"`、`settings_written=1`。
  - 安裝器 `ensure_default_phoenix` 只改 `launcher_settings.toml` 並保留 `.pv-backup`，不刪除 install-state；未在正式安裝上執行。
- 2.0.101989 PE 主要 section（觀察）：`.text 0x1000+0x1410b6f6`、`.rdata 0x1410d000+0xc43866c`、`.data 0x20546000+0x12c538`、`.pdata 0x20673000+0x16e73f8`、`.eh_fram`、`.fptable`、`.tls`、`_RDATA`、`.rsrc`、`.reloc`。
- 2.0.101989 沒有 `desktop_access_gate_blocked` 字串；改用 experiment 評估：
  - 出現的 app-access experiment：`2026-11-phoenix-app-access`（strings `0x1597bccf0`, `0x157e93047`；raw slots `0x157e93e60`, `0x1597c0a30`；final slots `0x157e93e60`, `0x1597c0a20`, `0x1597c0a30`）、`2026-12-phoenix-app-access-desktop`（strings `0x1597c0940`, `0x157e931c4`；raw slots `0x157e94018`, `0x1597c0978`；final slots `0x157e94018`, `0x1597c0968`, `0x1597c0978`）；`2026-12-phoenix-app-access` 不存在。
  - 官方規則掃描到的 slot-ref evaluator：`0x15085bd71`（`0x15085bd71..0x15085bf57`）、`0x1508c426c`（`0x1508c426c..0x1508c442a`）；`access_gate.rs` 會將兩者入口寫入 `B0 01 C3`。
  - 直接引用 experiment 字串但不引用 slot 的函式：`0x1508a2391`、`0x1508c4162`、`0x1508c46a1`；依官方規則不列入 patch（是否仍需處理為未知）。
  - 相關 call graph：`0x1508c4162 -> 0x15085d30f -> 0x1508c426c`；`0x1508c41ac` 依 `[rcx+0x3870]==2`／`[rcx+0xbbe0]==-1`／`[rcx+0xd45]!=0` 回傳 `al=2`，否則呼叫 `0x1508c426c`；`0x15085bd71` 呼叫 `0x1508c41ac` 後評估 rollout/access experiments（回傳 `dil` 0..5/0xff）。
  - Gate page `0x1467e76f0..0x1467e78292` 依 `dl`/`dil` 顯示 "This account does not have access to Phoenix..." 等訊息。
- 尚未動態驗證：blocked／非 Nitro 帳號下的 bypass 實際效果（需隔離 Windows 帳戶或 VM）。`access_gate.rs` 的合成 PE 單元測試已通過（slot/pointer table、chained unwind、fail-closed、patch）。

### 3.4 上游 Vencord 設定設計（行為基準）

- `src/plugins/_core/settings.tsx`：透過 `.buildLayout().map` patch 注入 `Vencord Settings` 側欄段落；`buildEntry` 建 panel -> category -> custom layout；預設位置 `aboveNitro`（插在 `billing_section` 前，fallback index 2）。
- 預設項目：Vencord（panel title `Vencord Settings`）、Plugins、Themes、Updater（`Vencord Updater`）、Cloud（`Vencord Cloud`）、Backup & Restore、Patch Helper，及 customEntries。
- Vencord 分頁：Support Project/Donations 卡片、Contributions 卡片、Quick Actions（Notification Log、Edit QuickCSS、Relaunch Discord、Open Settings Folder、View Source Code）與開關（Enable Custom CSS、Block Discord Analytics、Disable Background Optimization、nativeTitleBar、transparent、disableMinSize、winCtrlQ、enableReactDevtools）和平臺/通知區塊。
- Plugins 分頁：重啟/資訊卡片、搜尋/狀態/標籤篩選、favorites 優先且字母排序、每列兩張 `AddonCard`（啟用開關 + 齒輪/資訊按鈕）；`PluginModal` 顯示描述、標籤、作者、設定、favorite、GitHub/website 連結。
- 其他分頁（Themes、Updater、Cloud、Backup & Restore、Patch Helper）在上游皆有對應 UI。

## 4. 已試過但失敗／不可行（避免重複）

- PhoeCord typed locator `settings_page` 在 2.0.101652 missed：舊版 switch-row AOB 不匹配；但 structural settings locators 都找到了，應走結構/IDA 路線而非等 signature table。
- PhoeCord `sigs` 印 structural locator 只給 found/missed，不給 RVA；需自行從 IDA DB/scanner 取。
- IDA 不在 PATH、`C:\Program Files` 無 IDA；位置在 `%APPDATA%\Hex-Rays\IDA Pro\idat.exe`。
- 全自動分析 534 MB binary 很慢（約 36 分鐘、1,957,876 functions），但 `.i64` 已建好，直接用 DB 查詢，不要重新全自動分析。
- 算術式 `--start-minimized` 會讓初始視窗隱藏/透明，已從啟動腳本移除。
- 不能用舊 `local/notes/phoenix-2.0.101652-native.md` 的「Wait for IDA database」當現狀：DB 已完成。
- 動態驗證 access gate bypass/net hook 在 signed-out 複本沒有流量（0 hits）；別把「hook 安裝成功、process 存活」誤報為 bypass 成功。

## 5. 目前進度與下一步

1. **已完成：架構、功能閉環與跨版本安裝／Access-gate**：
   - 設定持久化自動回落 `%LOCALAPPDATA%\PhoenixVencord\config.toml`。
   - Themes 本地實檔掃描（`.theme.css`）、QuickCSS 即時讀寫與熱套用。
   - Backup & Restore JSON 匯出/匯入實作，並接上原生 Confirm 與 Alert 彈窗。
   - 外掛稽核與兩輪深度升級，擴充至 **44 個內建外掛**。
   - 原生右鍵選單 Hook（`0x0549_781d`）與自訂 GPUI Modal 覆蓋層實作完畢。
   - **跨版本 access-gate bypass**：2.0.101652 legacy patch + 2.0.101989 experiment-slot evaluator patch（`access_gate.rs`，`net-active` 整合）。
   - **Launcher 雙版本**：Portable 與 Installed（`pv-edition.txt`、`setup`、捷徑、`set-default`）；使用既有 `%LOCALAPPDATA%\Discord\phoenix-*\Discord.exe`、不重新下載；解除安裝只移除 PhoenixVencord 檔案並保留 Phoenix/`config.toml`。
   - **參考授權**：`licenses/` 與 README「引用內容總表」完成；Beta 套件與 `local/PhoenixVencord-Beta-v0.1.0-beta.2.zip` 已用最新 release 建置重建完成（2,532,730 bytes，SHA-256 `f902d250...`；含最新官方下載器 `pv-launcher.exe`，已排除測試 log 與舊本機路徑 Launch cmd）。
   - **官方 Phoenix 自動下載安裝**：`phoenix_download.rs` 實作官方 manifest → `full.distro` → SHA-256 → `DMTBR001` Brotli/ustar TAR → `delta_manifest.json` 驗證 → 原子安裝到 `%LOCALAPPDATA%\Discord\phoenix-<version>` → `install-state/phoenix.toml`；CLI 與 GUI 已整合；技術報告 `docs/technical/official-phoenix-downloader.md`；已在 `local/e2e-official-download/` 完成隔離端到端測試。
   - **文件同步**：`README.md`、`TODO.md`、`HANDOFF.md`、`docs/technical/README.md`、`docs/technical/official-phoenix-downloader.md` 已更新到最新測試結果與封裝資訊。
2. **下一步工作清單**：
   - 已完成隔離端到端官方 `full.distro` 下載安裝（CLI；231 MB，26/26 驗證、重用安裝、Installed `setup`）；下一步在能隔離 Windows Known Folder（例如獨立 Windows 帳戶／VM）的環境驗證官方啟動器辨識手動安裝目錄與是否需要更新 `installer.db`，以及 GUI 完整下載安裝點擊流程。
   - 在隔離 Windows 帳戶／VM 以 blocked／非 Nitro 帳號動態驗證 2.0.101989 access-gate bypass。
   - 為 2.0.101989 移植嵌入式 GPUI 設定、右鍵選單與網路 hook 的跨版本定位器（目前完整動態基準仍為 2.0.101652）。
   - 繼續針對其餘上游外掛擴充右鍵選單功能（例如身分組、連結等 context menu hooks）。
   - 逆向搜尋輸入框（`element_input_*` ABI）與下拉標籤篩選。

## 6. 觀察／推論／未知分類

- **觀察（已實測/讀到）**：上述 RVA 表、IDA 分析完成日誌、settings structural locator found 與 layouts、**124 tests pass + 1 ignored**（本輪最新；前一波 110）、release build pass、live manifest 實抓輸出（`2.0.101989`／`4872f0c8...`）、隔離端到端完整下載安裝（231,400,509 bytes、26/26 檔案 748,417,821 bytes、0 bad／0 extra、TAR 27 member 全 regular file、重用既有安裝不下載、Installed `setup`、正式安裝前後不變）、Beta 套件以最新 release 重建（2,532,730 bytes、SHA-256 `f902d250...`，四個二進位與 `target/release` 一致）、官方 `%LOCALAPPDATA%\Discord\` 唯讀布局（`phoenix-2.0.101989` 26 files／748,417,821 bytes、`install-state/phoenix.toml`、`launcher_settings.toml`、`discord-packaging.json`、`installer.db` key 存在）、`pv-launcher status` 唯讀結果、local smoke run（先前輪次；含嵌入式 GPUI 全 7 頁渲染、點擊重繪、原生選單與 Modal 驗證）、Win32 視窗與快捷鍵測試、`idat.exe` 存在位置、2.0.101989 靜態 experiment/evaluator 掃描結果。
- **推論**：原生右鍵選單以 `MenuItem` ABI 模板複製與自訂 closure trampoline，能以最小代價安全動態擴充任何 Discord 原生選單。2.0.101989 patch 兩個 slot-ref evaluator 入口應使 app-access 實驗回傳 `Some(true)`（依官方規則推論，尚未以 blocked 帳號實測）。
- **未知/待驗證**：`Plugins` 文字輸入框（`element_input_*` ABI）、`settings_visibility`/`page_changed` RVA、2.0.101989 access gate bypass 的動態效果、2.0.101989 其他原生 hook 的 RVA、本機複本登入狀態差異的根因；官方啟動器是否辨識手動安裝的 `phoenix-<version>` 目錄、乾淨機器是否需要更新 `installer.db` 的 phoenix 記錄、GUI 完整下載安裝實機點擊流程。
