# Themes、FrostedGlass 原生背景、`.pvtheme` 主題包與 `.pv-isolated` 單實例隔離（2.0.102170）

本報告整理自 `HANDOFF.md` 與既有實測／靜態分析紀錄，涵蓋 Discord Phoenix `2.0.102170` 上外觀主題引擎（`ManaTheme` / `set_base_theme`）、FrostedGlass 原生背景圖渲染、`.pvtheme` 自訂主題包格式、`.pv-isolated` 單實例分離，以及 Plugins 頁面獨立捲動列表設計。

> 目標版本：Discord Phoenix `2.0.102170` stable/win（SHA-256 `603a3b6a4b431b7249705f63b1ecaad4e4c4655caa3a886cdf420afd86270a10`）
> 不含憑證、帳號 ID 或個人絕對路徑。

---

## 1. 原生主題切換與 `ManaThemeColors` 覆寫

### 觀察（靜態 IDA + 動態驗證）
- 只改寫 `ManaTheme + 0xb8` 不會重建 `ManaThemeColors` 調色盤。
- 經 IDA 反編譯 `sub_14B6D8F60` 確認 **`mana_gpui::set_base_theme(code: u8, cx: usize)`** 位於 RVA **`0x0b6d_8f60`**（已寫入 `crates/pv-loader/src/build.rs` 之 `PROFILE_102170.rva_mana_set_base_theme`）：
  - 會呼叫 `sub_14D3BB942(code)` 讀取靜態調色盤表 **`0x160568638`**（stride `3112` bytes）
  - 再呼叫 `sub_14B5688D0(cx, 0, pal)` 同步替換靜態調色盤並觸發 `mana_set_global` / `mana_theme_sync` 與全視窗重繪。
- 靜態表 `entry + 3108` 與背景色 `+0xc0` 對應：
  - `0` = dark（`#393a41ff`）
  - `1` = light（`#ffffffff`）
  - `2` = midnight（`#0a0a0cff`）
  - `3` = darker（`#242429ff`）
- `mana_get_global`（RVA **`0x0b6d_8f80`**）會優先回傳 `mana_gpui::theme_mix::Scopes`（呼叫 `0x0b11_b1d0`，元素大小 `0x180`）的頂層項目，僅在 stack 為空時回退 `cx.globals[ManaTheme]`。
- Nitro 主題偵測：透過 `LiveThemeColors::is_nitro_gradient()`（`table_bg_c0.is_some() && grad_tag != 2`）；`observe_mana_theme_sync` 以 `(base_theme, grad_tag, table_bg_c0)` 指紋偵測 Discord 原生主題／系統深淺色變更並觸發 `bump_palette_epoch()` + `notify_redraw()`。

### 實作設計
- `crates/pv-loader/src/theme_overlay.rs`：
  - 以 `ReentryGuard`（`IN_SET_BASE_THEME`）保護 `call_set_base_theme` / `call_mana_theme_sync` 避免重入遞迴。
  - `ManaTheme.colors_ref` 解碼：`tag 0` 為直指 `ManaThemeColors`、`tag 1` 為 `Arc`（資料於 `+0x70`）、`tag 2` 為 `Arc`（資料於 `+0x10`）。
  - 覆寫優先序（由低至高）：`.theme.css` / `.pvtheme` → QuickCSS（`quickCss.css` 即時讀取）→ `apply_frosted_glass_surfaces`（有 `--background-image` 時）或 `apply_tint_surfaces`（無背景圖但有 Studio/染色變數時）→ `config.theme.colors` → `config.theme.accent_hex`。
  - `KEY_CLEAR_THEME` 完整清除 `base_theme`、`accent_hex`、`colors`、`css_file`、`css`、`backdrop`、`THEME_HEX_INPUT` 與 `THEME_STUDIO_DRAFT`；`apply_theme_now` 與 `observe_mana_theme_sync` 在 `overlay.palette` 為空時透過 `restore_all_saved_tables()` 先還原所有已寫入的靜態／`Arc` `ManaThemeColors` 槽位再執行 `set_base_theme`，避免殘留先前主題的調色盤顏色。
- `crates/pv-core/src/config.rs`：
  - `parse_css_color_value` / `parse_css_color_vars_for_theme` 支援 `#RGB`/`#RGBA`/`#RRGGBB`/`#RRGGBBAA`、`rgb()`/`rgba()`、`hsl()`/`hsla()`、CSS 命名色、BetterDiscord 裸 RGB 三元組、`var(--x, fallback)` 遞迴解析、`@media (prefers-color-scheme: ...)`、`:root`、`.theme-dark/.theme-light/.theme-darker/.theme-midnight`、`[data-theme="..."]` 與 `.visual-refresh`/`.app-mount`。
  - `BackdropConfig` + `parse_css_backdrop_config`：支援 FrostedGlass / Translucence / ClearVision / BasicBackground 等背景圖與透明度變數別名（含 `linear-gradient(...), url(...)` 與 `--background-image-brightness`）。
  - `TintSurfaceConfig` + `parse_css_tint_surface_config`：支援無背景圖情況下的 Studio 染色與不透明使用者面板設定。

### 實測與已知未解決
- **已驗證（觀察）**：基礎主題 `dark`/`light`/`midnight`/`darker` 切換、紅色強調色套用與清除、BetterDiscord 真實主題（`ClearVision-v7-BetterDiscord.theme.css`、`DiscordRecolor.theme.css`、`BasicBackground`、`FrostedGlass`）皆成功套用至 `ManaThemeColors`（單元測試：`pv-core` 27 passed，`pv-loader` 129 passed）。
- **未知 / 待解決**：
  - 左下角使用者面板（`PanelView` / `BriefBassoon117`）在部分主題下仍會透出後方背景／DM 列，代表其底色並非僅由 `panel-bg` / `background-secondary-alt` 控制。
  - 曾嘗試 hook `0x0895_fe20`，IDA 反編譯確認其為 `AnyView` 轉發 thunk（`sub_14895FE20`，呼叫 `*(v17 + 32)`），`orig` slot 3 為 `0`，已移除該暫時 hook；後續需定位實際回傳 `AnyElement` 的繪製函式。

---

## 2. 原生 GPUI 背景圖與視窗外框掛點

### 觀察（2.0.102170）
- **`window_chrome_render`（RVA `0x08da_49ed`）**：`ChromeView` 實測僅涵蓋頂部標題列（`y=0..31`）範圍或視窗內容層；將外層 `padding`/`roundness` 移至此處可避免原生 Win32 標題列按鈕（`— □ ×`）飄浮在圓角內框外。
- **`window_root`（RVA `0x0661_bf7f`，`sub_14661BF7F`）**：涵蓋整個視窗（`1280×900`），prologue 15 bytes：`55 41 57 41 56 56 57 53 48 81 ec 38 02 00 00`。
- `crates/pv-loader/src/embedded/gpui.rs` 新增 `ImagePathSource`、`intern_arc_path` 與 `Builders::img_from_path`，使用 `ImageSource::Resource(Resource::Path(Arc<Path>))`（tag `1`）與 `ObjectFit::Cover`（offset `+0x538 = 2`）。
- `crates/pv-loader/src/backdrop.rs`：透過動態載入 `urlmon.dll`（`URLDownloadToFileW`）與 `gdiplus.dll`（縮放、3-pass box-blur、亮度調整、PNG/BMP 快取）處理背景圖，零額外 crate 依賴；並於偵測到影片副檔名時委派給 `video_backdrop.rs`。
- `crates/pv-loader/src/video_backdrop.rs`：透過動態載入 Windows Media Foundation（`mfplat.dll` / `mfreadwrite.dll` `IMFSourceReader`）將 MP4/WEBM/MOV/MKV 解碼為 BGRA 影格，支援 `--pv-video-loop`（repeat/pingpong/once）、`--pv-video-speed`、`--pv-video-paused`、`--pv-video-mirror`、`--pv-video-grayscale` 與 `--pv-video-vignette`。

### 實測問題與對齊方向（觀察）
- 在 `apply_frosted_glass_surfaces` 中，`app-frame-background`、`background-base-lowest`、`background-base-lower`、`background-base-low` 呈多層巢狀結構；若外層 alpha 過高會產生乘法疊加變黑（例如 `0.8 × 0.8 = 96%` 不透明黑）。
- 因此外框容器須保持透明或極低 alpha，僅由內層面板提供通透毛玻璃著色。

---

## 3. 自訂主題包格式（`.pvtheme` / `.pvtheme.zip`）

- 實作於 `crates/pv-core/src/themepack.rs`（零外部依賴）：
  - 標準 **STORE（method 0，未壓縮）** ZIP 讀寫，含 IEEE 802.3 CRC-32 驗證與 `..` / 絕對路徑遍歷防護。
  - 內部結構：`manifest.json`（`ThemePackManifest`）、`theme.css`、`assets/*`。
  - 解壓快取路徑：`cache/themepacks/pack_<hash>/`。
  - `rewrite_css_asset_urls` 自動將相對路徑 `url("assets/...")` 改寫為 `file:///` URI。
  - 提供 `scaffold_theme_workspace()` 與 `pack_theme_workspace()` 支援 GUI 工作區編輯與一鍵打包。
- 外觀側欄（`SidebarCategory::Appearance`）目前收斂為 3 個獨立選項：
  1. `主題`（`VencordPage::Themes = 3`，已合併 Color Customizer）
  2. `自訂主題`（`VencordPage::ThemeStudio = 11`，16 項滑桿、4 組風格範本、3 組色盤、`580×340` 模擬預覽，左上角使用 `icons/Clyde.svg`）
  3. `QuickCSS`（`VencordPage::ThemeQuickCss = 12`，僅保留 QuickCSS 開關、`quickCss.css` 路徑顯示與本機 `.theme.css`／`.pvtheme` 檔案清單及線上主題說明；編輯／重新載入按鈕已移除）

---

## 4. `.pv-isolated` 隔離副本單實例分離

- 實作於 `crates/pv-loader/src/isolated_singleton.rs`：
  - 僅在偵測到執行目錄存在 `.pv-isolated` 標記且路徑不屬於 `%LOCALAPPDATA%\Discord\` 時啟用。
  - 安裝早期 PE IAT hooks：`CreateMutexW`、`OpenMutexW`、`CreateMutexExW`、`CreateEventW`、`OpenEventW`、`CreateNamedPipeW`、`CreateFileW`、`WaitNamedPipeW`、`FindWindowExW`、`FindWindowW`、`CreateWindowExW`。
  - 將 Discord 單實例鎖、named pipe 與 `Chrome_MessageWindow` 名稱附加 `pv_iso_<fnv1a_32(dir)>` 後綴。
- 靜態反編譯（`local/notes/decomp_0x149ecaaea.c`）：`sub_149ECAAEA` 的 `app.lock` / `app.updating` 位於資料目錄；隔離副本使用 `%LOCALAPPDATA%\DiscordPhoenix`，與官方 `%LOCALAPPDATA%\Discord-PhoenixData` 分離。
- 動態驗證：log 顯示 `tag=pv_iso_41d33487 patched=7`；第二個隔離實例啟動後正常交接並以 `exit_code=0x00000000` 退出，原隔離實例持續運行。

---

## 5. Plugins 頁面獨立捲動列表與展開一致性

- `crates/pv-loader/src/embedded/pages/plugins.rs`：
  - 收合時僅顯示前 2 列 optional 插件，並於展開按鈕上方做平滑漸層溶出。
  - 展開並超過 `SB_LIST_HEIGHT (460.0)` 時進入獨立 `clip` viewport，使用 `inset.top = -ratio * est_max_scroll` 與右側 `SB_HIT_W (24.0)` 可拖拽 Blurple 捲軸。
  - 為避免收合與展開切換時卡片寬度跳動，收合與動畫期間預留相同右側留白 `sb_gutter = SB_HIT_W + 8.0 + 4.0`。
  - 收合第 2 列改為直接複用 `build_plugin_card_inner(..., 1.0)` 搭配半透明 veil 與 `opacity`，確保設定齒輪／資訊圖示、開關大小與顏色及間距與展開後 100% 像素對齊，並移除原本造成雙重疊影（近視感）的 4 層偏移文字。
  - `win32_input.rs` 透過 `LAST_OBSERVED_COLLAPSE_BOTTOM` 與 `PENDING_OUTER_SCROLL_PX`（TTL `250ms`）在快速滾輪時精準停在剛好看得到「收合插件列表」按鈕的位置，再把多餘滾輪轉入內部列表。

---

## 6. 歷史交接歸檔檢查摘要（`local/notes/handoff-archive-*.md`）

- `handoff-archive-2026-12-21.md` / `2026-12-23.md` 之核心逆向結果均已涵蓋於 `embedded-gpui-settings-2.0.101652.md`、`embedded-gpui-settings-2.0.101989.md`、`auto-inject.md`、`message-logger-native-ui-2.0.101989.md`、`cozy-inline-edits-and-sidebar-icons-2.0.101989.md` 與 `cozy-layout-modal-interaction-and-continuation-fix.md`。
- `handoff-archive-2026-12-25.md` 之 `Deferred` vtable、`SIDEBAR_ENTITY`、UI 模組化拆分與效能優化已涵蓋於 `deferred-overlay-and-sidebar-2.0.102170.md`、`sidebar-plugins-extra-pages-and-redraw-2.0.102170.md` 與 `docs/lessons-learned.md`。
- **尚待移植項目備忘（觀察，來自 `handoff-archive-2026-12-25.md`）**：`crates/pv-loader/src/embedded/ui_accesskit.rs` 中 `RVA_GPUI_HANDLE_A11Y_ACTION`、`RVA_GPUI_DISPATCH_ACTION`、`RVA_RICH_TEXT_REPLACE_RANGE`、`RVA_ENTITY_MAP_LEASE` 及 `RVA_ACTION_VT_*` 等常數仍硬編碼為 `2.0.101989` 位址，尚未遷入 `BuildProfile` 供 `2.0.102170` 驗證。

---

## 7. 強制 Nitro 基礎主題、Apple Liquid Glass 與調色盤自訂（2.0.102170）

### 逆向發現（觀察，IDA MCP `Discord-original.exe` 2.0.102170）
- **`rva_mana_set_nitro_theme`（`0x0b6d_8bb0`，`sub_14B6D8BB0`）**：`fn(preset_table_ptr: usize, cx: usize)`，透過 `sub_14B56C730`（`rva_mana_set_theme` 類函式）直接設定 Nitro `ManaTheme`（`grad_tag = 1`）。
- **`rva_nitro_presets_table`（`0x1804_36d8`）**：靜態 24 組 Nitro 官方預設表（`id = 0..23`，每筆 stride `104` bytes；含 `c0`/`c1`、名稱與深淺基底旗標；注意 `id=17..22` 與表內 index 非單調對應，`NITRO_PRESETS` 已完整映射 `table_index`）。
- **`rva_mana_build_custom_theme`（`0x0d3b_d606`，`sub_14D3BD606`）**：依 `#[repr(C)]` 參數（雙色 RGBA、漸層角度 `angle_deg`、濃度 `intensity`、深淺基底 `dark`）呼叫 `sub_14D3BD5DE` 建構自訂 Nitro `ManaTheme`（`grad_tag = 2`），再傳入 `sub_14B6D8BB0` 套用。

### 實作架構
- **強制 Nitro 主題**：
  - `pv-core/src/config.rs`：`ThemeConfig` 新增 `nitro_preset: Option<u32>` 與 `nitro_custom: Option<NitroCustomThemeConfig>`（re-export 於 `pv_core::NitroCustomThemeConfig`）。
  - `pv-loader/src/theme_overlay.rs`：`NitroOverlayTarget`（`Preset(u32)` / `Custom`）、`call_set_nitro_theme` 與 `nitro_needs_apply`，並在 `KEY_CLEAR_THEME` 及切換回普通 `base_theme` 時同步清除 `nitro_preset` / `nitro_custom`。
- **Apple Liquid Glass（高效能單次繪製架構）**：
  - 避免每幀全畫面多層即時模糊或位移濾鏡；改用 `backdrop.rs` 快取模糊背景圖（`--background-image-blur: 16px`）搭配 `overlay_host.rs`（`window_chrome_render_detour`）極輕量 `1.5px` 高光結晶邊框（specular rim）與頂部鏡面高光帶（sheen highlight），以及 `theme_overlay.rs` (`LIQUID_GLASS_ACTIVE`) 單層透明玻璃表面 token（`--pv-liquid-glass: 1`）。
  - Studio 新增第 9 組預設 `Apple Liquid Glass` 與獨立高光邊框切換鈕（`KEY_STUDIO_LIQUID_GLASS_TOGGLE`）。
- **調色盤自訂色彩（`render_compact_color_palette`）**：
  - 取代 Studio 原本佔版面的大色塊；提供目標膠囊切換（`--accent-color`、`--tint-colour`、`--pv-user-panel-bg` 含「自動跟隨主題」重設，以及自訂 Nitro 雙色）、24 階色相條（`hsv_to_rgba`）與 8×5 彩度/明度＋灰階調色格矩陣（`palette_cell_rgba`）。
- **QuickCSS 縮圖預覽與清除覆寫一致化**：
  - `backdrop.rs::ensure_cached_preview_image` 使用 `urlmon.dll` 下載快取遠端 `http/https` 主題背景圖並以 `preview_ready_epoch` 觸發 `cached_theme_preview_meta` 重新整理；無背景圖主題（如 `DiscordRecolor`）在 `render_discord_mini_preview` 渲染實色表面而非半透明黑底。

---

## 8. 影片背景解碼與閃爍／記憶體洩漏／閃退修復（2.0.102170）

### 觀察（對照 Windows SDK `10.0.26100.0` 與實機日誌）
- `crates/pv-loader/src/video_backdrop.rs` 原呼叫 `IMFSample::ConvertToContiguousBuffer` 誤用 vtable slot **43**（實為 `RemoveBufferByIndex`）；已修正為正確的 slot **41**。
- 修正後實測播放 `1920x1080` MP4（`[video] first frame gen=2 seq=1 size=768x432`）時出現介面閃爍、高磁碟 I/O、記憶體持續攀升並閃退：
  - `private` 記憶體由 `549MB` → `808MB` → `1067MB`，最終 `exit_code=0x00000065`。
- **確認根因**：
  1. `video_backdrop.rs` 每 `~80ms` 將新的未壓縮 `768x432` BMP（`vf_{gen_id}_{seq}.bmp`，約 `1.33 MB`）寫入磁碟、刪除舊檔並呼叫 `notify_redraw()`。
  2. `gpui::intern_arc_path` 為每個新路徑配置洩漏的 `ArcInner<str>`（超過 64 筆不再快取但仍持續配置）。
  3. 每個唯一路徑迫使 GPUI 非同步重新載入／上傳圖片至 `ImageCache`，造成畫面閃爍與記憶體無界膨脹。
- **GPUI `ImageSource` 與繪製鏈（`Discord-original.exe` 2.0.102170）**：
  - `sub_14971F060`（`ImageSource` drop）：tag `0`/`2` = `SharedString`、tag `1` = `Arc<Path>`、tag `3` = `Arc<Image>`（`344` bytes / align `8`，`sub_14CFC9F30` → `sub_14CEB55D0` 含 `SharedString` at `+0x28`）、tag `>= 4` = `Arc<dyn Fn>`（`sub_14B36A9B0`，即 `ImageSource::Custom`）。
  - 相關原始碼路徑字串：`vendor/gpui/src\elements\image_cache.rs`（`0x15898dd08`）、`vendor/gpui/src\elements\img.rs`（`0x157e88028`、`0x157f7c548`）。
  - `Img` 繪製鏈：`0x14d2ee590` → `0x14d2b28d1` → `0x14d2b35a5` → `0x14b9cd1f0` → `0x14ce912c0`。

### 已實作修復
- `crates/pv-loader/src/embedded/gpui.rs`：`intern_arc_path` 加上硬上限 `MAX_INTERNED_PATHS = 64`，滿額拒絕再配置並記錄警告，杜絕無界洩漏。
- `crates/pv-loader/src/video_backdrop.rs`：
  - 解碼尺寸上限收斂至 `640x360`（`MAX_FRAME_W` / `MAX_FRAME_H`），改用可重用緩衝區 `downscale_bgra_into` / `apply_video_effects_into` 消除每幀 >1MB 堆配置。
  - Ping-pong 反向緩衝區上限受 `PINGPONG_MAX_BYTES = 24 MiB` 約束。
  - 新增 `LIVE_TEXTURE_SINK`（目前 `false`）：在記憶體內 GPUI texture sink 接入前，僅於載入時寫出單一靜態海報 `poster_{gen_id}.bmp` 並結束 worker，徹底消除每幀寫碟、閃爍、`ImageCache` 膨脹與閃退。
  - 暫存 `vf_*.bmp` / `poster_*.bmp` 僅於 worker 啟動與 `stop()` 時透過 `cleanup_video_frames()` 清理。
- `crates/pv-loader/src/embedded/overlay_host.rs`：`window_root_detour` 在 `active_config().is_some()` 且尚未取得首幀路徑時先墊入 `#0b0c10ff` 底層，避免透出白色底色。

### 零磁碟、零洩漏記憶體內 `DirectXAtlas` 即時影片紋理 Sink（`video_atlas_sink.rs`，2026-12-28）
- **逆向確認（觀察，IDA MCP `Discord-original.exe` 2.0.102170）**：
  - `DirectXAtlasTexture::upload`（`sub_152E4D4B0`，RVA `0x12e4_d4b0`）：prologue `41 57 41 56 56 57 53 48 81 ec b0 00 00 00`；直接呼叫 `sub_151A22430` 或 `ID3D11DeviceContext::UpdateSubresource`（vtable `+0x180` / `384`，`*(a1 + 632)`）原地更新 atlas tile 的 D3D11 紋理區域。回傳 `0` 代表成功。
  - `DirectXAtlas::free_tile`（`sub_152E70520`，RVA `0x12e7_0520`）：prologue `55 56 57 53 48 81 ec 38 01 00 00 48 8d ac 24 80 00 00 00`；將 entry 首 `u64` 標為 `-1` 並釋放 tile。
  - `DirectXRenderer::draw`（`sub_1519F6820`，RVA `0x119f_6820`）：prologue `55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 58 03 00 00`；在 D3D11 渲染執行緒上執行。
  - `DirectXAtlas` 鎖與結構 layout（`storage` = vtable wrapper `a1 + 16`）：mutex byte 在 `storage - 8`（慢速解鎖函式 `sub_15403B102`，RVA `0x1403_b102`）；bucket 陣列 stride `48` bytes（`+0x00` / `+0x30` / `+0x60`）；entry stride `128` bytes（`<< 7`），`*(entry + 88)` = `ID3D11Texture2D*`，`*(entry + 96)` = SRV（`sub_152E73670` 回傳），`*(entry + 112)` = bytes-per-pixel (`u8`)。
  - `PlatformAtlas` vtable（`0x158a6c620`）：`+0x28` `sub_152E73960`、`+0x30` `sub_152E73AB0`（remove/evict）、`+0x38` `sub_152E73810`、`+0x40` `sub_152E73570`、`+0x48` `sub_152E73670`（紋理查詢）、`+0x50` `sub_152E73AA0`、`+0x58` `sub_152E73740`。
- **實作架構（`crates/pv-loader/src/video_atlas_sink.rs`）**：
  1. 每個影片僅寫出**單一張** `poster_{gen_id}.bmp` 並先呼叫 `arm_poster()` 計算 64 點 FNV-1a RGB 指紋（同時支援 BGRA 與 RGBA 通道順序）。
  2. Hook `atlas_upload_detour` 在上傳完成且尺寸／指紋吻合時，綁定該 `(storage, tex_id, kind, bounds, swap_rb)` tile。
  3. Hook `atlas_free_tile_detour` 在 GPUI 釋放／回收該 tile 時立即解除綁定。
  4. Observer hook `renderer_draw_observer` 在 D3D11 渲染執行緒以非阻塞 `try_lock` 鎖住 `storage - 8`、驗證 `is_tile_slot_live`（`tag != u64::MAX && d3d_tex != 0 && bpp == 4`），再呼叫原始 `upload` trampoline 原地覆寫同一塊 GPU 紋理區域。
  5. `overlay_host.rs` 於啟動時呼叫 `video_atlas_sink::install(base)`；僅當 3 個 hook 全部通過 prologue 驗證並安裝成功後，才呼叫 `video_backdrop::set_live_texture_sink(true)` 恢復連續解碼與 `submit_frame()`（共用單一 staging buffer，目標 ~20 fps，隨 `speed_pct` 動態調整 `24..=200ms`）。
- **驗證狀態**：
  - 實機首次測試（`%LOCALAPPDATA%\PhoenixVencord\pv-loader.log`）：
    - `[video-sink] installed live in-memory atlas sink (upload=0x12e4d4b0 free=0x12e70520 draw=0x119f6820)`
    - `[video] poster ready gen=2 seq=1 size=640x360 live_sink=true`（磁碟僅保留單一 `poster_2.bmp`，`921,654` bytes）
    - `[video-sink] bound atlas tile gen=2 storage=0x1fd80de1cf0 tex_id=3 kind=1 bounds=[0, 0, 640, 360] swap_rb=false`
    - 運行 46 秒後以 `exit_code=0x00000065`（Rust panic exit code `101`，無 Windows 異常）退出。
  - **跨執行緒 `notify_redraw()` 修復（2026-12-28）**：
    - 根因：`video_worker` 在背景執行緒每 `~50ms` 直接呼叫 `gpui::notify_redraw()`（直接跨執行緒呼叫非 `Sync` 的 `app_notify`），造成 GPUI `RefCell` 競態並以 Rust panic `0x00000065` 退出。
    - 修復：在 `embedded/gpui.rs` 新增 `register_ui_redraw_poster` / `request_redraw_from_worker`，由 `embedded/pages/win32_input.rs` 透過合併式 `AtomicBool`（`UI_REDRAW_POSTED`）發送 `PostMessageW(hwnd, WM_PV_VIDEO_REDRAW = 0x8056, 0, 0)`，統一在 UI 執行緒的 `search_wnd_proc` 呼叫 `notify_redraw()`；`video_atlas_sink.rs` 同步新增首幀上傳診斷日誌 `[video-sink] first live frame uploaded`。
  - **半透明物件隨影片即時刷新＋效能優化（2026-12-28）**：
    - 實測最新 log 已確認零閃退並成功印出 `[video-sink] bound atlas tile` 與 `[video-sink] first live frame uploaded gen=1 tex_id=0 kind=1 bounds=[0, 0, 640, 360]`。
    - 根因：`window_root_detour` 未記錄自身的 `WROOT_APP`/`WROOT_ENTITY`，且 `WM_PV_VIDEO_REDRAW` 未觸發 `InvalidateRect(hwnd, null, 0)`，因此半透明面板／卡片沒有隨影片影格重新合成。
    - 修復與優化：
      1. `embedded/gpui.rs` 與 `overlay_host.rs`：新增 `record_wroot_app_entity` 並在 `notify_redraw()` 一併標記 `window_root` 視圖為 dirty，讓所有半透明物件跟著影片影格刷新。
      2. `embedded/pages/win32_input.rs`：`WM_PV_VIDEO_REDRAW` 呼叫 `notify_redraw()` + `InvalidateRect(hwnd, null, 0)`，並在視窗最小化（`IsIconic`）時跳過無效重繪與投遞，節省 CPU/GPU。
      3. `video_atlas_sink.rs` / `video_backdrop.rs`：新增 `submit_frame_swap()` 以 O(1) `std::mem::swap` 取代每幀 `921 KB` `memcpy`；`renderer_draw_observer` 加上 `TILE_BOUND` fast-path 原子閘門；僅在已綁定 tile 時才投遞 `WM_PV_VIDEO_REDRAW`；目標更新節奏微調至約 24 fps（`42ms`）。
      4. 診斷日誌改為首幀與每 300 幀印出一次 `[video-sink] uploaded frame #N`。
  - 單元測試：`cargo test --offline --manifest-path PhoenixVencord/Cargo.toml -p pv-core -p pv-loader -- --test-threads=1 -q` → `pv-core`: **27 passed**、`pv-loader`: **137 passed**。
  - Release 產物已同步覆蓋：`pv_loader.dll`（`6,912,512` bytes）、`PhoenixVencord-Setup.exe`（`20,761,088` bytes）。待使用者再次實機驗證。

---

## 9. GPUI 事件／繪製機制、自訂 Nitro 漸層與 Liquid Glass 光學調整（2026-12-28）

### 逆向發現（觀察，IDA MCP `Discord-original.exe` 2.0.102170，base `0x140000000`）
- **GPUI 主視窗 `WndProc` 與閒置幀渲染條件（`gpui_platform_windows`）**：
  - `sub_14F095000`（`gpui_real_wndproc`）：
    - `WM_PAINT`（`case 15`）呼叫 `sub_14F073AE0`，檢查 `*( *(a1 + 6680) + 160 ) != 0 || v50[24] == 0` 後呼叫 `sub_14F071FF0(a1, hwnd, 0)`；若無 dirty view 且 `force_render == 0`，GPUI 會跳過重繪並直接 `ValidateRect`。
    - 內部喚醒訊息 **`0x82B7`**（十進位 `33463`，`0x14f095bc5`）呼叫 `sub_14F071FF0(v375 + 2, hwnd, 1)`，以 `force_render = 1` 強制執行 `request_frame_callback` 並繪製新影格。
  - `sub_14F071FF0`（`events/discord_idle_frames.rs`）：`*( *(a1 + 6680) + 160 )` 為 frame-callback 重入保護旗標（進入時設為 `1`，結束時清為 `0`）；當 `a3 != 0` 或 `*(a1 + 6727) != 0` 時設定 `force_render = 1` 觸發重繪。
  - `sub_14B929330`（`rva_app_notify`）：僅將 `Effect::Notify` 推入 `App.pending_effects`（`app + 0x120`..`0x138`），**不會**主動呼叫 `flush_effects` 或投遞 `0x82B7`。因此背景執行緒透過 `WM_PV_VIDEO_REDRAW (0x8056)` 僅呼叫 `notify_redraw()` + `InvalidateRect()` 時，若無滑鼠移動等事件觸發 `on_input` 沖刷 `pending_effects`，畫面不會自動更新。
  - **修復** (`embedded/pages/win32_input.rs`)：於 `WM_PV_VIDEO_REDRAW` 與 `last_hwnd()` fallback 在 `2.0.102170` 額外 `PostMessageW(hwnd, 0x82B7, 0, 0)`，驅動 GPUI 在無滑鼠互動時持續合成影片新影格。
- **`window_root_render`（`0x0661_bf7f`）ABI 修正**：
  - `window_root_render` 在 `rdx` 傳入的指標並非 `&mut gpui::App`（`[rdx + 0x580]` 非 Hashbrown control table）。若誤存入 `WROOT_APP` 並傳給 `rva_app_notify`（`0x0b92_9330`），會於 `+0xb9293d4`（`movdqu xmm2, [rax+r8]`）發生 `0xC0000005` 存取違規。
  - **修復** (`embedded/gpui.rs`、`embedded/overlay_host.rs`)：停用 `record_wroot_app_entity`，並在 `is_valid_app_notify_target(app)` 驗證 `app + 0x580`（8-byte 對齊可讀指標）與 `app + 0x588`（非零且為 `2^k - 1` 的 Hashbrown bucket mask）。
- **`window_chrome_render`（`0x08da_49ed`）幾何範圍**：
  - 在 `2.0.102170` 中，`window_chrome_render` 僅繪製頂部標題列細條（`- [] X`），並非下方主工作區。於此掛載圓角外框／高光環會導致標題列出現異常膠囊橫條。已停用 `window_chrome_render_detour` 的外框包裝，並將光學邊緣層移至 `window_root_detour`（`0x0661_bf7f`）。
- **Nitro 漸層清除與預設表 `angle_deg` 欄位**：
  - `set_base_theme_impl`（`0x0b56_88d0`）於 `0x0b56_8b67` 檢查 `ManaTheme.grad_tag`（`theme_ptr + 0xa0`）；若不等於 `2`（None），會保留舊 Nitro 漸層。切換回基礎主題或清除覆寫前必須先將 `*(theme_ptr + 0xa0) = 2`。
  - IDA 記憶體讀取 `rva_nitro_presets_table`（`0x1804_36d8 + 80`）確認 `angle_deg` 為 `f32` 度數（如 `180.0`、`148.71`、`38.08`、`154.19`）。

### 其餘已實作架構與修復
- **影片 FPS / 畫質擴充與自動媒體偵測**：支援最高 `240fps` / `2160p (4K)`，超過 `60fps` 或 `1080p` 時彈出 10 語系確認對話框；預設為 `720p`（`quality = 3`）/ `30fps`；「影片播放與特效」支援向量箭頭收合且預設收起（`SECTION_VIDEO_VFX_OPEN = false`），FPS 上限與解碼畫質置於收合區外；`VideoSourceInfo` 自動辨識圖片（停用 FPS）或影片（依來源寬高與 FPS 停用過高選項）。
- **全 `2.0.102170` Hook `fallback_sig` 補齊**：`build.rs` 與 `video_atlas_sink.rs` 補齊最後 11 個 hook 的 `fallback_sig`，均於 `Discord-original.exe` `.text` 驗證唯一匹配（`count == 1`）。
- **Liquid Glass（參考 `archisvaze/liquid-glass`）**：`theme_overlay.rs` 與 `overlay_host.rs` 採用純白基底染色（`0xffff_ffff`）、極低濃度透明薄紗（`rgba(255,255,255,0.06)`）、多階內嵌鏡面輝光邊框與頂部方向性高光邊緣，並移除自訂主題預覽卡下方重複的 4 個動作按鈕。
- **自訂 Nitro 漸層角度**：`themes.rs::render_discord_mini_preview()` 改為 `8×6` 方向性 2D 漸層格點呈現真實角度；`click_dispatch.rs` 在 `nitro_custom` 已啟用時調整角度、深淺或濃度立即原地套用。
- **Plugins 頁面捲動邊界鎖定**（`win32_input.rs`）：`WM_MOUSEWHEEL` 在 `PLUGINS_SHOW_SCROLLBAR` 啟用且列表尚未捲到底（`cur_ratio < 0.9995`）時攔截向下外層捲動（`return 0`），直到拉至最底或收合列表才放行外層頁面繼續往下捲。
- **安全性強化**：`themepack.rs` 加入 `checked_add` 與 `MAX_ZIP_ENTRIES = 512` / `MAX_ZIP_TOTAL_BYTES = 128 MiB`；`backdrop.rs` 強制 `http://`/`https://` scheme 白名單；`video_backdrop.rs` 修正 `downscale_bgra_into` 溢位／除以零與 4K ping-pong 上限防護。

---

## 10. 渲染管線自動刷新追查、原生 `backdrop_blur`、`dazecoop/liquid-glass` 與 GPU 硬體解碼（2026-12-28）

### 實機日誌與觀察（`%LOCALAPPDATA%\PhoenixVencord\pv-loader.log`）
- 最新實測顯示影片解碼、tile 綁定、影格上傳與 `DirectXRenderer::draw` observer 均持續觸發且無 `tile freed/invalidated` 紀錄：
  - `[video] started gen=1 hw_decode=true size=1920x1080 target<=1280x720 fps=24.00`
  - `[wroot] wrap path=...\poster_1.bmp hit=1 ok_w=true flush=true`
  - `[video-sink] bound atlas tile gen=1 storage=0x220678d5770 tex_id=0 kind=1 bounds=[0, 0, 1280, 720] swap_rb=false`
  - `[video-sink] uploaded frame #1 (draws=2)` → `#120 (draws=154)` → `#240 (draws=308)` → `#360 (draws=486)` → `#480 (draws=657)`
  - `[video-ui] WM_PV_VIDEO_REDRAW #300`
- 儘管管線數據正常遞增，使用者實測畫面仍未隨影片自動更新（需人工互動重繪）。

### 逆向發現（觀察，IDA MCP `Discord-original.exe` 2.0.102170，base `0x140000000`）
- **`DirectXAtlasTexture::upload`（`sub_152E4D4B0`）與 `sub_151A22430`**：
  - `sub_152E4D4B0` 的 xrefs 為 `sub_152E6F910`、`sub_152E707C0`。
  - `sub_151A22430`（595 行）：當 `*(BYTE*)(storage + 336 + 280) == 1` 時，以 `256×256` 分塊寫入 mapped staging texture（`v32 + 112`）、unmap（`v32 + 120`），透過 `CopySubresourceRegion`（`v32 + 368`）直接複製進 `*(entry + 88)` 並回傳 `1`。因此上傳路徑**不會**默默丟棄影片像素。
- **`DirectXRenderer::draw` 呼叫端與 `Present` / `Present1` 閘門**（`local/notes/dx_renderer_draw_102170.c:3291-3373`）：
  - 呼叫端 `sub_1519F1660` 僅在 `*(BYTE*)(v5 + 5652) == 1`、`*(BYTE*)(v5 + 2840) == 0`、`*(BYTE*)(v5 + 3424) == 0`、`*(DWORD*)(v5 + 4560) != 2` 時進入繪製。
  - `DirectXRenderer::draw` 內部呼叫 `sub_151A00BA0`（1793 行）填入 `v373`；**僅當 `v373[0].m128i_i8[0] == 2`** 時才會執行 `Present`（`sub_14D004280`，無 dirty rect 時）或 `Present1`（`sub_1521853E5`，使用 `v299`/`v300` dirty-rect 清單），否則跳至 `LABEL_437` / `LABEL_506`（skip Present）。
  - `sub_151A00BA0` 的 `LABEL_237`（line 1789）會設定 `*v190 = 0; v176[1] = 1`（early/error path 略過 Present）。
  - `0x82B7` 喚醒處理函式 `sub_14F071FF0(..., a3 = 1)` 會設定 `*(BYTE*)(a1 + 6727) = 1` 並驗證 `hWnd`。
- **原生 GPUI `render-effects` / `backdrop_blur` 介面**：
  - `Div::backdrop_blur(self, f32)` 位於 `0x141cdf8b1`（RVA `0x01cd_f8b1`）。
  - `StyleRefinement::render_effects_mut(&mut self)` 位於 `0x14ae92b60`（RVA `0x0ae9_2b60`），回傳指向 `StyleRefinement + 0x70` 之 `0x238`-byte `RenderEffects` 結構指標（`+120` 為啟用旗標 `a2 > 0.0`、`+124` 為 `f32` 模糊半徑）。

### 已實作變更
- **外框白邊修復（`embedded/overlay_host.rs`）**：將 `bg_wrap` 移至 `frame_st` / `inner` 外層作為貼齊視窗邊緣的 `0px` padding、`0px` radius 最外層背景，消除外圍未繪製的白色 OS 邊框。
- **影片 GPU 硬體解碼與刷新診斷**：
  - `video_backdrop.rs`：開啟 `MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS`（失敗或拒絕 `RGB32` 時自動 fallback 軟體解碼，記錄 `hw_decode=<bool>`）；目前僅 Media Foundation 解碼使用 HW transform，`RGB32` readback、縮放與特效仍在 CPU。
  - `embedded/pages/win32_input.rs`：`WM_PV_VIDEO_REDRAW` 在 `2.0.102170` 上同時呼叫 `InvalidateRect(hwnd, null, 0)` 與 `PostMessageW(hwnd, WM_GPUI_FORCE_RENDER_102170 / 0x82B7, 0, 0)`。
  - `video_atlas_sink.rs`：新增 `DRAW_OBSERVER_HITS` 計數器，每 120 幀輸出 `draws=<n>`。
- **切換 CSS 主題閃退修復與異常退出捕獲**：
  - `backdrop.rs`（第 91、281 行）：背景執行緒原直接呼叫 `gpui::notify_redraw()` 引發 GPUI `RefCell` panic（`exit_code=0x00000065`），已改為執行緒安全的 `gpui::request_redraw_from_worker()`。
  - `crates/pv-inject/src/crash_watch.rs`：新增 `is_abnormal_exit_code()`，將 `0x65`、`0x66` 及非 `0xC000_013A`（Ctrl+C）／`0xFFFF_FFFF`（強制 kill）之 `>= 0x8000_0000` NTSTATUS 退出碼納入 crash report 與 minidump 流程。
- **Liquid Glass 直接翻譯（`liquid_glass.rs`）**：直接翻譯 `https://github.com/dazecoop/liquid-glass`（`src/glass.js`、`src/liquid-glass.css`）；目前 `theme_overlay.rs` 僅套用 `LiquidGlassThemeTokens::dark()`，其餘光學函式尚未串接至原生渲染管線。

### 驗證結果與未知／待辦
- **單元測試與產物**：`pv-loader` `143 passed; 0 failed`、`pv-inject` `2 passed; 0 failed`；Release 產物已同步覆蓋 `local/PhoenixVencord-Beta/` 與 `local/PhoenixVencord-Setup.exe`。
- **已結案（詳見第 11–13 節）**：DirectComposition / `Present1` / `0x82B7` 自動刷新、影片與音訊同步/防卡頓優化、`BackdropBlurred` 與 `leyline::ElStyle` 逆向辨識、Studio v2 全物件客製化與 `0x00000065` 異常退出捕獲均已完成實作並紀錄於下方章節。

---

## 11. DirectComposition / `0x82B7` 刷新定案與音畫同步／防卡頓架構（2026-12-29–12-30）

### 實機診斷與逆向確認（觀察，`2.0.102170`）
- **DirectComposition 模式確認**：實機日誌（`pid=17560`）測得 `up_us=2728`（`DirectXAtlasTexture::upload` 約 2.7ms）、`f4560=0`、`f5176=0x0`、`f5336=0`、`sc=0x0`、`presented=0`。對照 `local/notes/dx_renderer_draw_102170.c:3324-3328`，`*(rcx + 5176) != -1 && *(rcx + 5336) != 2` 代表處於 DirectComposition 模式，會跳過 legacy `Present` 並走 `LABEL_428`。
- **`damage tracker` 閃退／卡頓根因**：
  - `dx_renderer_draw_102170.c:430-447`：`*(self + 2024) = 1` 是全螢幕重繪旗標，當 `*(self + 5456) != 0` 時會呼叫 `sub_14B92A510(self + 2440)` 拆掉並重建整份 damage tracker，每幀觸發會拖垮 UI/GPU。
  - 改為在原地 upload 成功後僅設 `*(rcx + 2742) = 1`（丟棄過期 `Present1` dirty rects，不摧毀 damage tracker）。
- **`WM_GPUI_FORCE_RENDER_102170` (`0x82B7`) 重入 panic 與輸入優先節流**：
  - 在 `search_wnd_proc` 內同步直呼 `orig_fn(hwnd, 0x82B7, 0, 0)` 曾耗時 `60.7ms` 並引發 GPUI `RefCell` 重入 panic（`exit_code=0x00000065`）。
  - `win32_input.rs` 改為 `post_ui_redraw_from_worker()` 非同步 `PostMessageW(hwnd, 0x82B7, 0, 0)`，搭配：
    - `LAST_USER_INPUT_MS`（點擊、滾輪、鍵盤、拖曳 `WM_MOUSEMOVE` 左鍵按下後 `40ms` 內暫停背景影片投遞 `0x82B7`）。
    - `LAST_FORCE_RENDER_DURATION_MS` 自適應間隔：`max(33, last_dur_ms * 2).min(250)` ms，且距上次繪製完成至少 `16ms`。
- **重開影片無法播放（verbatim prefix 與 `#` 檔名截斷）**：
  - `video_backdrop.rs::is_video_extension()` 先剝除 `file:////?/` / `//?/` / `\\?\`，且僅對 `http://` / `https://` URL 切 `?` / `#`，保留本機路徑中的 `#`（如 `pack_*` 內含 `#` 的 `.mp4`）；`backdrop.rs::strip_file_uri()` 改用完整 UTF-8 percent-decode。

### 音畫同步、防爆音與低 CPU 最佳化（`video_backdrop.rs` / `video_audio.rs`）
- **影片解碼與 CPU 最佳化（`video_backdrop.rs`）**：
  - 解碼執行緒設為 `THREAD_PRIORITY_BELOW_NORMAL`，讓渡排程給 UI 主執行緒與音訊執行緒。
  - 透過 `sync_origin: Option<(Instant, i64)>` 將影片 PTS 依 `speed_pct` 鎖定即時時鐘，當 `fps_limit < source_fps` 或 `speed_pct > 100` 時最多跳過 4 幀解碼與特效運算，避免畫面與聲音漸漸脫節。
  - 新增 `Copy` 型別 `VideoEffectConfig`、原地 `apply_video_effects_inplace`（`mirror`/`grayscale`/`brightness`/`tint`/預計算 1D Q12 `vig_x`/`vig_y` 單趟處理）、`box_blur_h`/`box_blur_v` 定點倒數乘法 + row-major L1 滑動陣列，以及視窗最小化暫停解碼。
- **音訊防卡頓、防爆音與變速同步（`video_audio.rs`）**：
  - 執行緒設為 `THREAD_PRIORITY_ABOVE_NORMAL`，環形緩衝區擴為 16 格（約 640ms），並以 8ms 淡入避免波形突變。
  - 將 Windows Core Audio `probe_other_audio_sessions()`（COM 列舉）移至獨立背景執行緒 `pv-audio-probe`（每 ~750ms 更新快取原子旗標），消除 `waveOut` 餵資料迴圈內的 UI/COM 阻塞。
  - 暫停／靜音／自動切換時改用 `waveOutPause` / `waveOutRestart` 取代 `waveOutReset`（僅於 >3.0s 嚴重漂移或 loop reset 時才 reset），消除 UI 切換導致的爆音雜音。
  - 新增 `resample_pcm_i16_into()` 線性重採樣 16-bit PCM，結合 `AUDIO_SPEED_PCT` 與 `av_drift`（`±5%` 微調）讓聲音真正跟上影片播放速度與時間軸。

---

## 12. `leyline::ElStyle`（`0x0ae9_2b60`）與 `BackdropBlurred`（`0x0b11_2430`）逆向紀錄（`2.0.102170`）

### 逆向發現（觀察，IDA Pro 9.4 `Discord-original.exe` 2.0.102170，base `0x140000000`）
- **`sub_14AE92B60`（RVA `0x0ae9_2b60`）型別辨識與崩潰根因**：
  - 反編譯 `sub_14AE92B60` / `sub_14B000540` / `sub_141CDF8B1` / `sub_14AB2B880` 確認：`0x0ae9_2b60` 是 **`leyline::ElStyle::render_effects_mut`**（`+0x68` 為 `Option<Arc<gpui::StyleRefinement>>`、`+0x70` 為 `Option<Arc<RenderEffects>>`，由 `sub_14A9B7A00` 懶配置 `0x238`-byte 結構），**不是** `gpui::StyleRefinement::render_effects_mut`。
  - 若將 `element_style`（`0x0cfe_b2f0`）回傳的原始 `gpui::StyleRefinement*` 傳給 `sub_14AE92B60`，會將其他欄位誤判為 `Arc<RenderEffects>`，進而在 `sub_14A71AC10` -> `sub_14AB2B880`（`0x14ab2bf0a`）讀取 `*(rdi + 0x18)` 時觸發 `0xC000041D` / `0xC0000005` 崩潰。
  - `sub_141CDF8B1(leyline_el, radius_f32)` -> `sub_14B01ECE0` -> `sub_14AFBAA30` -> `sub_14AE92B60`；`sub_14AE2D9E0(out, src)` 為 `leyline::ElStyle` -> `RenderEffects` 轉換器。
- **`BackdropBlurred::into_any`（`sub_14B112430`，RVA `0x0b11_2430`）**：
  - Prologue：`55 56 53 48 81 ec d0 00 00 00 48 8d ac 24 80 00`。
  - 參數：`(sret: *mut AnyElement, input: *const BackdropBlurred64)`，其中 `BackdropBlurred64`（`#[repr(C, align(16))]`，64 bytes）佈局為：`+0x00..0x20` child `AnyElement`、`+0x20..0x30` `corner_radii: [f32; 4]`、`+0x30` `blur_radius: f32`、`+0x34` `scale_x: f32`、`+0x38` `scale_y: f32`、`+0x3c` `pad: u32`。
  - `BackdropBlurred::prepaint`（`sub_14B348C00` -> `sub_14B794A00`）於 `blur_radius > 0.0` 時呼叫 `sub_14B8BED20` 發出原生 GPU 圓角背景模糊 draw 指令，再呼叫 `sub_14CFB7B30` 繪製子元件。
  - `BackdropBlurred` drop（`sub_14A4D79D0`）確認 `vtable = 0x15759d1a8`（size `0x78`, align `0x8`），`a1[7]`（`+0x38`）為 child `AnyElement`。
- **目前狀態**：依使用者要求已移除 Liquid Glass 覆層與自動嵌套 `BackdropBlurred` 包覆（避免多層模糊拖垮 GPU），上述 ABI 與 RVA 保留作為未來實作單層原生 GPU 模糊的基準。

---

## 13. Studio v2 全物件客製化與內部異常退出（`0x00000065`）捕獲（2026-12-29–12-30）

- **Studio v2 專案與全物件客製化**：
  - `pv-core/src/config.rs` & `theme_overlay.rs`：新增 `PanelObjectOverride`、`STUDIO_OBJECT_SLUGS`（`servers`, `channels`, `chat`, `members`, `user-panel`, `messages`, `composer`, `header`）、`has_global_tint` 與 `pv-obj-{slug}-{bg,alpha,border,border-alpha}` CSS 變數解析與覆寫。
  - `embedded/keys.rs` 分配 `7600..=7799` 作為 Studio v2 專用滑桿軌道與關閉確認彈窗鍵值；`custom-workspace` 支援專案來源（Original / Css / Installed）、`.pv-studio-draft.json` 自動儲存、`STUDIO_DIRTY` 關閉確認彈窗與 `75ms`/`85ms` 防抖套用。
- **內部錯誤／`0x00000065` 異常退出診斷捕獲**：
  - `crates/pv-loader/src/crash_diag.rs`：
    - `install_stderr_capture()`：當 `STD_ERROR_HANDLE` 無效（GUI 行程）時建立匿名 Pipe 導向 `pv-stderr-cap` 背景執行緒，保留最近 32 行 `[discord-stderr]` 至 `STDERR_RING` 並寫入 `pv-loader.log`。
    - `install_iat_exit_hooks()`：掃描 `Discord.exe` PE32+ Import Table 掛鉤 `KERNEL32.dll` 的 `ExitProcess`、`TerminateProcess`（僅限自身行程）與 `RaiseFailFastException`，在非正常退出碼（含 `0x00000065`）結束前擷取 24 層 `module+RVA` 呼叫堆疊（`[crash-exit]` / `[crash-terminate]` / `[crash-failfast]`）與 `stderr` 摘要。
    - `veh_crash_logger` 擴充涵蓋 `0xC000_0374`、`0xC000_0602`、`0x4000_0015`、`0xC000_0008`、`0xC000_0096`。
  - `crates/pv-inject/src/crash_watch.rs`：新增 `OUTPUT_DEBUG_STRING_EVENT`（`[crash-watch] dbg:`，保留 8 筆）與 `is_abnormal_exit_code()`（涵蓋 `0x65`、`0x66` 及非 `0xC000_013A` / `0xFFFF_FFFF` 的 `>= 0x8000_0000` NTSTATUS），於異常退出時從 `pv-loader.log` 擷取診斷段落顯示於當機回報視窗。

---

## 14. Studio v3 全物件統一客製化、多專案管理與影片零額外拷貝優化（2026-12-30）

- **Mana Theme Token 逆向與 14 物件 4 通道覆寫**：
  - 透過 `idat.exe` + Hex-Rays 反編譯 `Discord-original.exe` (`2.0.102170`) 之 `mana_theme_get_mut`（`0x14D3C883F`..`0x14D3D3085`，筆記 `local/notes/mana_theme_re_102170.c`）並提取 token 清單（`local/notes/mana_*_102170.txt`）。
  - `pv-core/src/config.rs` 與 `pv-loader/src/theme_overlay.rs` 將 `STUDIO_OBJECT_COUNT` 擴展至 14 個獨立 UI 物件（`servers`, `channels`, `chat`, `members`, `user-panel`, `messages`, `composer`, `header`, `modals`, `buttons`, `reactions`, `scrollbar`, `voice`, `text`），並支援 `bg`、`border`、`accent`、`text` 4 通道色票與透明度覆寫及 `is_empty()` 判斷。
- **統一視覺編輯器與滑桿重設計**：
  - `embedded/keys.rs` 擴充 `theme_studio_v2` 鍵值範圍至 `7600..=7999`；`STUDIO_OBJECT_TARGET = 255` 代表「全域外框與背景」，`0..14` 對應各別物件，將原「各區塊與物件樣式」合併進統一的「視覺化版面與外觀編輯」卡片。
  - `embedded/pages/themes.rs` 重設計 `studio_slider_track`（可拖曳軌道 + 14px 圓形滑塊頭 `knob`）與 `studio_reset_icon_btn`（`icons/Undo.svg` 單項數值還原按鈕）；`win32_input.rs` 支援 4 組物件透明度滑桿拖曳。
- **多專案生命週期與 QuickCSS 連動**：
  - `embedded/pages/mod.rs`、`themes.rs`、`click_dispatch.rs`、`win32_input.rs`：專案存放於 `themes/studio-projects/<id>/`（含 `.pv-project.json` 與 `.active-project` 指標），預設命名為 `未命名的專案1`（依語系 i18n），支援新增、切換、行內重新命名（`WM_CHAR` / `Enter`）、刪除、匯出 `.pvtheme` 與關閉確認；於 QuickCSS 頁面啟用或啟用非 `pvtheme` 本機主題時自動呼叫 `studio_close_on_external_css()` 儲存並關閉專案。
  - 不可編輯專案處理：`studio_project_editability()` 驗證安全專案 ID（不含 `/`、`\\`、`:`、`..`、前後空白）、目錄存在與 `source` 可解析；`studio_list_projects()` 亦納入 metadata 損壞的專案目錄並綁定實際目錄名稱。專案列表以警示樣式與 `icons/Warning.svg` 標示不可編輯專案；點擊時不改動目前作用中的可編輯專案，改設定 `STUDIO_NON_EDITABLE_PROJECT` 顯示唯讀卡片（名稱、原因、`source`、返回與刪除按鈕），同時 `require_studio_project()` 在唯讀檢視開啟期間阻擋編輯操作。啟動時若 `.active-project` 指向非可編輯專案，會移除失效指標並以唯讀不可編輯檢視呈現，不靜默切換至其他專案。相關鍵值為 `KEY_STUDIO_PROJECT_NON_EDITABLE_BACK=7872`、`KEY_STUDIO_PROJECT_NON_EDITABLE_DELETE=7873`。
- **影片播放零畫質減損效能優化**：
  - `crates/pv-loader/src/video_atlas_sink.rs`：在解碼執行緒執行 64-bit 就地 `bgra_to_rgba_inplace()`（依 `TILE_SWAP_RB` 與 `is_rgba` 追蹤），消除 `swap_buf` 額外記憶體配置與 D3D11 render thread 像素轉換負荷。
  - `crates/pv-loader/src/video_backdrop.rs`：使用 64-bit opaque alpha pass，並在未啟用特效或非 PingPong 模式時立即釋放 `blur_tmp` / `bloom_tmp` / `pingpong_buf` 緩衝區。

---

## 15. 已打包 `.pvtheme` 唯讀檢視與 QuickCSS 精簡（2026-12-30）

- **已打包 `.pvtheme` 不可直接編輯**：
  - 根因：`click_dispatch.rs::is_studio_css_file()` 以檔名硬編碼 `my-custom-theme.pvtheme` / `custom-workspace` 判定 Studio 模式；Studio 起始頁「已安裝的主題」點擊 `.pvtheme` 直接呼叫 `create_studio_project(Installed)` 解包成可編輯專案。
  - `embedded/pages/mod.rs`：新增 `StudioProjectEditBlock::PackagedTheme` 與 `studio_show_non_editable_pack()`（`source: "pvtheme"`、`deletable: false`、`unpack_pack: Some(path)`）；`StudioNonEditableProject` 新增 `deletable` 與 `unpack_pack`。
  - `embedded/pages/click_dispatch.rs`：套用 `.pvtheme`（本機卡片、匯入、Studio 起始頁已安裝清單）一律走 `apply_packaged_theme_readonly()`：設定 `css_file`、關閉可編輯專案、套用後切到 `ThemeStudio` 顯示唯讀卡片；`create_studio_project(Installed)` 遇到 `.pvtheme` 僅提示並轉唯讀。`is_studio_css_file()` 只認路徑含 `/studio-projects/`。
  - 解包：新增 `unpack_pack_into_new_project()`，先由 `studio_project_set_source()` 建立新專案目錄再 `unpack_theme_pack()` 至該目錄；失敗時清除專案來源。唯讀卡片顯示「解包 .pvtheme 至工作區編輯」按鈕（`KEY_STUDIO_PROJECT_NON_EDITABLE_UNPACK=7874`），不顯示刪除按鈕；`KEY_THEME_PACK_UNPACK` 共用此流程。
- **QuickCSS 精簡與獨立**：
  - `themes.rs` 移除 `quickcss_actions`（編輯 QuickCSS／重新載入 QuickCSS 按鈕），`quickcss_card` 只留開關與 `quickCss.css` 路徑顯示；`vencord.rs` Quick Actions 同步移除編輯 QuickCSS 按鈕；`click_dispatch.rs` 移除 `KEY_EDIT_QUICKCSS` / `KEY_RELOAD_QUICKCSS` handler；`modal.rs` 移除 `PerfWarnKind::QuickCssReload`。
  - `lib.rs` 新增 `load_quickcss_text()` / `quickcss_css_text()`：QuickCSS 啟用（`config.theme.css.is_some()`）時 `theme_overlay.rs`（`extract_backdrop_config` / `extract_tint_surface_config` / `build_theme_overlay`）直接即時讀取 `quickCss.css`，檔案不可讀才退回設定快取；`host_state()` 初始化時也會同步更新快取。
  - 本機 `.theme.css`／`.pvtheme` 卡片不再依賴 QuickCSS 開關即可點擊（移除 `theme_file_grid_card` 的 `quickcss_on` 參數與 `KEY_THEME_FILE_BASE` 的 `!quickcss_on` 阻擋）；`set_quickcss_enabled` 不改 `css_file`、`activate_local_theme_by_idx` 不改 `theme.css`，兩者獨立共存。
  - `switch_dispatch.rs::KEY_ENABLE_CSS` 開啟 QuickCSS 時補呼叫 `studio_close_on_external_css()`，與 `click_dispatch.rs` 一致。
  - 測試：`cargo test -p pv-core --lib` 28 passed；`cargo test -p pv-loader --lib -- --test-threads=1` 147 passed（含 `only_studio_projects_are_treated_as_studio_css` 與 `quickcss_css_text` 即時讀檔斷言）。

---

## 16. 頁面滾動後滑桿誤觸與拖曳偏移修復（2027-01-01）

### 根因
1. **滾動後點擊其他位置誤觸滑桿（AccessKit 節點過期／未過濾）**：
   - `ui_accesskit.rs` 的 `AccessKitState::root_node` 原為 `u64` 並以 `s.root_node != 0` 判斷是否進行存活節點走訪；但 Discord Phoenix 的根視窗 AccessKit 節點 ID 為 `0x0`，導致 `cached_nodes()` 永遠退回傾倒整張 map（實測 Theme Studio 累積 `3,125+` 個節點，含大量已離開視窗／重複的 `R`/`G`/`B` 與滑桿標籤）。
   - `ingest_tree_update()` 原對 `TREE_UPDATE_TREE_NONE` 且 `vec_len > 4` 的更新施加 `100ms` 節流丟棄；由於直接 scene 重播（`0x805A`）在閒置播放影片時已繞過 GPUI render 與 AccessKit 更新，該節流只會丟掉滾動／拖曳期間的最後一批 bounds 更新。
2. **滑桿拖曳不精準／快速或長距離拖曳偏移**：
   - `win32_input.rs` 原以舊版硬編碼估計 track 左右緣（`studio_stepper_row` 誤用 `lx0 + 205.0`，實際 label `192` + gap `8` + dec `24` + gap `8` = `232.0`；右緣誤用 `vc - 62.0` / RGB `vc - 54.0`，實際 `63.0` / `56.0`），且 `slider_knob_half_for_kind()` 對 kind `1 | 4 | 5` 誤用 `7.0`（實際拖曳時 `studio_slider_track` 的 `knob_sz = 18.0`，半徑為 `9.0`）。
   - `search_wnd_proc` 處理 `WM_LBUTTONUP` 時未先以放開當下的 client `x` 同步呼叫 `apply_slider_drag_x(x)`，快速單步拖曳可能遺漏最終落點。

### 已實作修復
- `crates/pv-loader/src/embedded/ui_accesskit.rs`：
  - 將 `AccessKitState::root_node` 改為 `Option<u64>`，正確支援 `0x0` 根節點。
  - 抽出 `collect_live_nodes()`，並於 `ingest_tree_update()` 在 `s.nodes.len() > 4096` 時進行可達性剪枝（保留 `root_node` 即使為 `0x0`）。
  - 移除 `ingest_tree_update()` 的 `100ms` 節流丟棄邏輯。
  - 新增單元測試 `cached_nodes_supports_zero_root_node_id_and_excludes_stale_nodes`。
- `crates/pv-loader/src/embedded/pages/win32_input.rs`：
  - `slider_knob_half_for_kind()` 對 kind `1 | 4 | 5` 改為 `9.0`。
  - 新增 `settings_viewport_y_range()`，依 `PhoenixVencord ... Build #` footer 動態界定可視區並排除裁切／離屏標籤。
  - 抽出 `resolve_track_bounds_from_label()`，統一 `find_track_bounds_for_target()` 與 `hit_test_slider_track_mode()` 使用與 `themes.rs` 一致的精確幾何常數（kind `1`: `lx0+232`..`vc-63`；kind `4`: `lx0+205`..`vc-63`；kind `2|3`: `lx0+56`..`vc-56`；kind `5`: `lx1+8`..`vb.x0-8`）。
  - `WM_LBUTTONUP` 結束拖曳前先呼叫 `apply_slider_drag_x(x)`。
  - 新增單元測試 `slider_drag_fraction_accounts_for_knob_half_and_clamps_overshoot`、`resolve_track_bounds_from_label_matches_studio_and_rgb_layouts`。

### 驗證結果
- 單元測試：`cargo test -p pv-core -p pv-loader -- --test-threads=1` → **`pv-core` 28 passed、`pv-loader` 151 passed**（0 failed）。
- 隔離客戶端實測（`PV_NO_ACTIVATE=1`、`PV_MODE=net-active`，`pid=8948` / `hwnd=48499268`，MCP port `38421`）：
  - Theme Studio 快照節點數由 `3,125+` 降至 `~881–883`，重複的離屏 `R`/`G`/`B` 節點消失。
  - 全域 `BLUR`（範圍 `0..30px`，`track=[600, 1077]`、`usable=[609, 1068]`）：
    - 慢速拖曳：`0% -> 0px`、`25% -> 8px`（預期 7.5）、`50% -> 15px`、`75% -> 22px`（預期 22.5）、`100% -> 30px`。
    - 快速單步拖曳 + overshoot：`0->100% -> 30px`、`100->0% -> 0px`、`0->50% -> 15px`、`50->25% -> 8px`、`25->75% -> 22px`、右越界 `1250 -> 30px`、左越界 `350 -> 0px`（7/7 精確命中）。
  - 9 個非滑桿座標逐點點擊檢查（含 `(520,120)`、`(700,120)`、`(360,450)`、`(1150,450)`、`(650,860)`、`(410,364)`、`(550,364)`、`(1085,364)` [此時 BLUR=30 已滿]、`(1130,364)`）皆回傳 `diffs=[]`。（註：早先批次測試 `2->4->8->10px` 變化係因該批點位含 `BLUR` 右側 `+` 按鈕 `(1085, 364)`）。
- MCP `ui_scroll` 備註：`crates/pv-loader/src/embedded/mcp/ui_tools.rs` 目前以視窗 client 座標 `(x, y)` 投遞 `WM_MOUSEWHEEL`，尚未提供 `node_id` 參數驗證滾動目標元素。
