# 技術文件（Technical reports）

本資料夾保存 PhoenixVencord 已驗證的逆向分析、ABI/offset 對照、實作設計與動態測試紀錄。
敏感或體積較大的原始輸出（反編譯 dump、PE 掃描結果、參考專案節錄）仍放在被 `.gitignore` 忽略的 `local/notes/`，本資料夾只放整理後、可提交的技術報告；不含憑證、帳號資料或個人絕對路徑。

## 報告索引

| 檔案 | 主題 | 對象版本 |
|---|---|---|
| [embedded-gpui-settings-2.0.101652.md](embedded-gpui-settings-2.0.101652.md) | 嵌入原生 GPUI 設定（側欄、頁面替換、element/click/style/switch/frames ABI、reference 行為流程對照）與實作狀態（已實作並於 `local/` 複本實機驗證全 7 頁渲染與點擊重繪） | Phoenix 2.0.101652 stable/win |
| [access-gate-bypass.md](access-gate-bypass.md) | No-Nitro／無存取權 access-gate bypass：2.0.101652 legacy reader patch、2.0.101989 experiment-slot／RIP-reference／`.pdata` evaluator 與路由／`ClientAccessGate` mapper（`0x1508c419d` → `mov eax, 2; ret`）逆向分析、靜態位址與實作對照（動態 blocked 帳號待驗證） | Phoenix 2.0.101652、2.0.101989 stable/win |
| [official-phoenix-downloader.md](official-phoenix-downloader.md) | 官方 Phoenix 自動下載與安裝：官方 manifest、`full.distro` SHA-256、`DMTBR001` Brotli／ustar TAR／`delta_manifest.json` 格式、下載續傳與安全解壓器設計、CLI/GUI 整合、合成 fixtures 測試與完整 `full.distro` 隔離端到端證據與未知清單 | Phoenix 2.0.101989 stable/win |

## 相關本機資源（不進 repo）

- `local/notes/embedded-ui-2.0.101652.md`：逐步觀察紀錄與未知清單（本資料夾報告的來源之一）。
- `local/notes/phoenix-2.0.101652-native.md`：網路 hook、access gate、detour 引擎與隔離測試筆記。
- `local/notes/phoenix-manifest-latest.json`、`full_distro_delta_manifest.json`、`full_distro_first.tarheader.bin`、`full_distro_tar_members.txt`、`dmtbr_refs_2.0.101989.txt`：官方 manifest、full 套件 manifest/TAR header、實際 TAR 27 member 清單與 `DMTBR001` 更新器反組譯節錄。
- `local/e2e-official-download/`：官方下載器隔離端到端測試輸出（含 `cli-install.log`、`cli-reuse.log`、`cli-setup.log`、快取套件與安裝樹）。
- `local/tools/scan_refs.py`：PE mapped 載入、RVA 掃描、Capstone 反組譯工具。
- `local/ida/phoenix-2.0.101652.i64`：IDA Pro 已分析資料庫（image base `0x140000000`）。
- `local/refs/`：唯讀參考（PhoeCord 1.3.8 等），只作行為/ABI 對照，不複製程式碼或二進位。
- 上游行為基準：`../Vencord/`（GPL-3.0-or-later）。
