# 技術文件（Technical reports）

本資料夾保存 PhoenixVencord 已驗證的逆向分析、ABI/offset 對照、實作設計與動態測試紀錄。
敏感或體積較大的原始輸出（反編譯 dump、PE 掃描結果、參考專案節錄）仍放在被 `.gitignore` 忽略的 `local/notes/`，本資料夾只放整理後、可提交的技術報告；不含憑證、帳號資料或個人絕對路徑。

## 報告索引

| 檔案 | 主題 | 對象版本 |
|---|---|---|
| [embedded-gpui-settings-2.0.101652.md](embedded-gpui-settings-2.0.101652.md) | 嵌入原生 GPUI 設定（側欄、頁面替換、element/click/style/switch/frames ABI、reference 行為流程對照）與實作狀態（已實作並於 `local/` 複本實機驗證全 7 頁渲染與點擊重繪） | Phoenix 2.0.101652 stable/win |
| [embedded-gpui-settings-2.0.101989.md](embedded-gpui-settings-2.0.101989.md) | `2.0.101989` 嵌入式 GPUI 設定、右鍵選單、網路/主題 observer 移植與版本分派 (`crates/pv-loader/src/build.rs`)：全 13 個 hook prologue 靜態驗證、關鍵 ABI 差異（sidebar arg4 `r9`、`context_menu` `MenuVecArg::Arg2Rdx`／`0x220`／`0x20e`、`gateway_send_text` `sub rsp, 0x60`、`Interactivity::element_id 0x3c8`、`SwitchRow` +8） | Phoenix 2.0.101989 stable/win |
| [access-gate-bypass.md](access-gate-bypass.md) | No-Nitro／無存取權 access-gate bypass：2.0.101652 legacy reader patch、2.0.101989 experiment-slot／RIP-reference／`.pdata` evaluator 與路由／`ClientAccessGate` mapper（`0x1508c419d` → `mov eax, 2; ret`）逆向分析、靜態位址與實作對照（動態 blocked 帳號待驗證） | Phoenix 2.0.101652、2.0.101989 stable/win |
| [official-phoenix-downloader.md](official-phoenix-downloader.md) | 官方 Phoenix 自動下載與安裝：官方 manifest、`full.distro` SHA-256、`DMTBR001` Brotli／ustar TAR／`delta_manifest.json` 格式、下載續傳與安全解壓器設計、CLI/GUI 整合、合成 fixtures 測試與完整 `full.distro` 隔離端到端證據與未知清單 | Phoenix 2.0.101989 stable/win |
| [auto-inject.md](auto-inject.md) | 正常開啟 Discord 自動注入：官方 root launcher 唯讀觀察、以 `pv-shim.exe` 替換 root `Discord.exe`（備份 `Discord.exe.pv-backup`＋`auto-inject.json`）、參數分類與管理命令委派、fallback、解除安裝還原、官方更新覆寫處理、缺備份時由 `app-*\updater_launcher.exe` 修復、單元測試與 `local/` 隔離端到端證據與未知清單 | Phoenix 2.0.101989（root launcher 0.1.3）、本機 `phoenix-2.0.101652`／`2.0.101989` 複本 |
| [architecture-plan.md](architecture-plan.md) | 整體架構收斂與分階段重構計畫（Phase 1 基礎設施收斂 → Phase 2 核心功能與除錯閉環 → Phase 3 穩定化與插件擴充） | 全版本 |
| [mcp-api-mode-2.0.101989.md](mcp-api-mode-2.0.101989.md) | 行程內 MCP Server（`ApiRequest` 模式）：Loopback JSON-RPC 2.0、per-run token 認證、approval gate、audit log 與 HTTP 預算／重試策略 | Phoenix 2.0.101989 stable/win |
| [mcp-ui-mode-2.0.101989.md](mcp-ui-mode-2.0.101989.md) | 行程內嵌入式 AccessKit UI 模式（`UiInteraction`）：`ActionHandler` vtable、Gateway `READY` 被動索引、虛擬化清單捲動 fallback、`nav::QuickSwitcher`／`ComposerSendText` 實測與反組譯、通用 AI 驅動 UI MCP 工具（`ui_snapshot`／`ui_action`／`ui_wait_change`）與 `pv_debug_*` 工具 | Phoenix 2.0.101989 stable/win |
| [message-logger-native-ui-2.0.101989.md](message-logger-native-ui-2.0.101989.md) | 原生 MessageLogger UI 與右鍵選單修復（Build #84~#94）：刪除染色、行內歷史編輯列、hover 互動條與 byte flag、`window_chrome_render` 全視窗 overlay host、tag-1/separator/轉發過濾、Cozy 呼叫鏈與 `MESSAGE_EDITED` 逆向驗證、headless `idat.exe` 反編譯根因分析、Windows CFG 移除與 canonical `MenuItem::Action` | Phoenix 2.0.101989 stable/win |
| [logging-architecture.md](logging-architecture.md) | 全專案結構化日誌：等級／18 分類模型、`pv_log!`／`pv_plugin_log!`、`[logging]` 設定、Logging 設定頁（第 9 分頁）開關與覆寫、輸出格式與敏感資料遮罩、覆蓋範圍與驗證結果 | Phoenix 2.0.101989 stable/win（`pv-core`/`pv-loader`/`pv-plugins`/`pv-inject`） |
| [cozy-inline-edits-and-sidebar-icons-2.0.101989.md](cozy-inline-edits-and-sidebar-icons-2.0.101989.md) | Cozy Inline Edit History 位置校準與 Settings 側欄圖示映射逆向分析：Settings 32 client pages 完整圖示映射表、MCP/Logging 語意圖示選取、`body_colors_build` 雙呼叫點 RVA（`0x07f7_f7d8` / `0x07f7_f8b2`）與 Header 判定根因分析 | Phoenix 2.0.101989 stable/win |
| [cozy-layout-modal-interaction-and-continuation-fix.md](cozy-layout-modal-interaction-and-continuation-fix.md) | Cozy Layout、Modal 互動與訊息延續群組修復技術分析：`body_colors_build` 首則訊息 else 分支、清除被刪除訊息後 author continuation 遺失與 `MESSAGE_DELETE` Gateway store purge 逆向對照、Modal 命中測試與 Settings 遮擋分析 | Phoenix 2.0.101989 stable/win |
| [deferred-overlay-and-sidebar-2.0.102170.md](deferred-overlay-and-sidebar-2.0.102170.md) | `Deferred` vtable 正確基底 `0x1759_cc68`（更正舊值 `0x1759_cc80`）逆向分析（`request_layout`/`prepaint`/`paint`/`drop` 與 `defer_draw`）、`overlay_host` 包裝與 `Root` `EntityId` 修正、本地自刪 `pending_delete_record` + `sub_14C831880` 觀察、Settings 側欄折疊群組設計 | Phoenix 2.0.102170 stable/win |
| [sidebar-plugins-extra-pages-and-redraw-2.0.102170.md](sidebar-plugins-extra-pages-and-redraw-2.0.102170.md) | Settings 側欄 `Plugins`（單一合併 `MessageLogger` 選項）與 `Vencord`（`Notification Settings` / `View Notification Log`）原生摺疊重構、動態可用性與自動展開/重開收合、`SIDEBAR_ENTITY`（`donor.captures + 0x38`）高光動畫修復（live log 已驗證） | Phoenix 2.0.102170 stable/win |
| [themes-backdrop-and-isolation-2.0.102170.md](themes-backdrop-and-isolation-2.0.102170.md) | 原生主題引擎（`set_base_theme` `0x0b6d_8f60`、`set_nitro_theme` `0x0b6d_8bb0`、`build_custom_theme` `0x0d3b_d606`、Nitro 清除 `+0xa0 = 2`）、FrostedGlass / `dazecoop/liquid-glass` 與原生 `backdrop_blur`（`0x01cd_f8b1`）、零磁碟 `DirectXAtlas` 影片紋理 sink、`Present`/`Present1` 閘門追查、GPU 硬體解碼與 `0x82B7` 自動刷新、`.pvtheme` STORE ZIP、`.pv-isolated` 單實例分離、Plugins 獨立捲動與安全性加固 | Phoenix 2.0.102170 stable/win |
| [zero-copy-d3d11-video-research.md](zero-copy-d3d11-video-research.md) | 零拷貝 D3D11VA 硬體解碼 + `ID3D11VideoProcessorBlt` + `DirectXAtlas` 影片背景管線：Phase 1–4（`staging_tex[2]`、微秒節拍、2x2 降採樣模糊＋融合 LUT）與 Phase 5（快取 GPUI scene 直接重播 `sub_1519F1660`、`0x82B7` wake 風暴修復、4K 30fps CPU 1.40% 實測） | Phoenix 2.0.102170 stable/win |


## 相關本機資源（不進 repo）

- `local/notes/embedded-ui-2.0.101652.md`：逐步觀察紀錄與未知清單（本資料夾報告的來源之一）。
- `local/notes/phoenix-2.0.101652-native.md`：網路 hook、access gate、detour 引擎與隔離測試筆記。
- `local/notes/phoenix-manifest-latest.json`、`full_distro_delta_manifest.json`、`full_distro_first.tarheader.bin`、`full_distro_tar_members.txt`、`dmtbr_refs_2.0.101989.txt`：官方 manifest、full 套件 manifest/TAR header、實際 TAR 27 member 清單與 `DMTBR001` 更新器反組譯節錄。
- `local/e2e-official-download/`：官方下載器隔離端到端測試輸出（含 `cli-install.log`、`cli-reuse.log`、`cli-setup.log`、快取套件與安裝樹）。
- `local/tools/scan_refs.py`：PE mapped 載入、RVA 掃描、Capstone 反組譯工具。
- `local/notes/launcher_dis_probe*.txt`、`launcher_createprocess_func.txt`：正式 root `Discord.exe`／`updater_bootstrap.exe` 的唯讀字串與反組譯探測 dump。
- `local/e2e-auto-inject/`：`pv-shim` 隔離端到端測試腳本、fixture 與執行 log；`local/tools/fake_helper.rs` 為本地記錄用假注入器。
- `local/ida/phoenix-2.0.101652.i64`：IDA Pro 已分析資料庫（image base `0x140000000`）。
- `local/refs/`：唯讀參考（PhoeCord 1.3.8 等），只作行為/ABI 對照，不複製程式碼或二進位。
- 上游行為基準：`../Vencord/`（GPL-3.0-or-later）。
