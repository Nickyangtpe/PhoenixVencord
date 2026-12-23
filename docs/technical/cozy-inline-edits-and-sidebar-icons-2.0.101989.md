# Cozy Inline Edit History Placement & Sidebar Icon Mapping — Discord Phoenix 2.0.101989

## 1. 目標 (Objective)

1. **區分 MCP 與 Logging 分頁側欄圖示**：
   - 目前 `VencordPage::Mcp` 與 `VencordPage::Logging` 的 `icon_priorities` 均為 `&[16, CARRIER]`，導致兩者均匹配到 client page 16（Phoenix）並渲染完全相同的圖示（300, `Fire`）。
   - 逆向分析完整 Settings page 表格與圖示池，為 `MCP` 與 `Logging` 配置不同且具語意之原生圖示優先級。
2. **修復 Cozy 第一則訊息 Inline Edit History 位置**：
   - 在 Cozy 訊息模式下，同一使用者發送的多條訊息會形成一個 group（分組）：
     - 第一則訊息（含頭像、使用者名稱與時間戳 Header）的 inline edit history 必須顯示在 **Header 下方、訊息內文（Body）上方**。
     - 分組後續延續訊息（無 Header）的 inline edit history 則維持在訊息內文上方。
   - Build #99 實測回報：第一則訊息的 edit history 錯誤渲染在使用者名稱上方（Header 上方）。逆向定位其根因並提出精確修復方案。

---

## 2. 目標二進位與環境 (Target Binary)

- **目標程式**：Discord Phoenix `2.0.101989`（Windows x64）
- **分析二進位**：`%LOCALAPPDATA%\Discord\phoenix-2.0.101989\Discord-original.exe`
- **大小與雜湊**：`569,340,856` 位元組，SHA-256 `12419bc30b7ed74ed5d02dbbf6da0a9ae6df7266c8d2153a9c93f461b2737085`

---

## 3. 靜態逆向發現與分析 (Reverse Engineering Findings)

### 3.1 Settings 側欄頁面與圖示映射分析（觀察）

在 Discord Phoenix `2.0.101989` 的側欄渲染迴圈中，反組譯 `0x1401747ef..0x140174801` 發現：
```x86asm
0x1401747ef: movzx eax, byte ptr [rbp + 0x1da3] ; eax = client page ID
0x1401747f6: lea rcx, [rip + 0x13fb73e3]         ; rcx = 0x15412bbe0 (Icon ID Table)
0x1401747fd: mov si, word ptr [rcx + rax*2]      ; si = u16 icon index
```
讀取 `.rdata` 位址 `0x15412bbe0`（RVA `0x1412bbe0`）取得完整的 32 個 client page 對應圖示 ID 表：

| Client Page ID | 頁面名稱（來自 `decomp_settings_label.txt`） | Icon ID (u16) | 圖示名稱（來自 `layouts.menu_icon.names`） | 語意特徵 |
|---|---|---|---|---|
| `0` (`0x00`) | Profiles | 659 (`0x0293`) | `User` | 使用者頭像輪廓 |
| `1` (`0x01`) | Account | 659 (`0x0293`) | `User` | 使用者帳號 |
| `2` (`0x02`) | Data & Privacy | 562 (`0x0232`) | `ShieldLock` | 隱私盾牌鎖 |
| `3` (`0x03`) | Messaging Permissions | 103 (`0x0067`) | `ChatShield` | 對話盾牌 |
| `4` (`0x04`) | Logged In Devices | 377 (`0x0179`) | `Laptop` | 筆電裝置 |
| `5` (`0x05`) | Multi-Factor Authentication | 562 (`0x0232`) | `ShieldLock` | 雙重驗證盾牌 |
| `6` (`0x06`) | Account Standing | 121 (`0x0079`) | `CircleCheck` | 帳號狀態勾選 |
| `7` (`0x07`) | Family Center | 329 (`0x0149`) | `Group` | 家庭中心多人群組 |
| `8` (`0x08`) | Notifications | 47 (`0x002f`) | `Bell` | 通知鈴鐺 |
| `9` (`0x09`) | Clips | 132 (`0x0084`) | `Clips` | 短片錄影 |
| `10` (`0x0a`) | Voice & Video | 404 (`0x0194`) | `Microphone` | 麥克風 |
| `11` (`0x0b`) | Appearance | 437 (`0x01b5`) | `PaintPalette` | 外觀調色盤 |
| `12` (`0x0c`) | Accessibility | 1 (`0x0001`) | `Accessibility` | 無障礙人型 |
| `13` (`0x0d`) | Party Mode | 650 (`0x028a`) | `Trophy` | 獎盃 |
| `14` (`0x0e`) | System | 375 (`0x0177`) | `Keyboard` | 系統／鍵盤設定 |
| `15` (`0x0f`) | Language & Time | 376 (`0x0178`) | `Language` | 語言地球 |
| `16` (`0x10`) | Phoenix | 300 (`0x012c`) | `Fire` | 鳳凰火焰 |
| `17` (`0x11`) | Developer (`CARRIER`) | 7 (`0x0007`) | `AngleBrackets` | 開發者程式碼括號 `<>` |
| `18` (`0x12`) | Activity Privacy | 666 (`0x029a`) | `UserPlatform` | 動態隱私 |
| `19` (`0x13`) | Connected Apps | 382 (`0x017e`) | `Link` | 連線／連結鏈條 |
| `20` (`0x14`) | Registered Games | 318 (`0x013e`) | `GameController` | 遊戲搖桿 |
| `21` (`0x15`) | Game Overlay | 702 (`0x02be`) | `WindowTopOutline` | 懸浮視窗 |
| `22` (`0x16`) | Experiments | 46 (`0x002e`) | `Beaker` | 實驗燒杯 |
| `23` (`0x17`) | Build Overrides | 531 (`0x0213`) | `Refresh` | 重新整理旋轉箭頭 |
| `24` (`0x18`) | Developer Options | 587 (`0x024b`) | `StaffBadge` | 徽章 |
| `25` (`0x19`) | Phoenix Dev | 300 (`0x012c`) | `Fire` | 鳳凰火焰 |
| `26` (`0x1a`) | Nitro | 434 (`0x01b2`) | `NitroWheel` | Nitro 飛輪 |
| `27` (`0x1b`) | Server Boost | 61 (`0x003d`) | `BoostGem` | 增幅寶石 |
| `28` (`0x1c`) | Subscriptions | 617 (`0x0269`) | `Subscription` | 訂閱清單 |
| `29` (`0x1d`) | Gift Inventory | 320 (`0x0140`) | `Gift` | 禮物盒 |
| `30` (`0x1e`) | Billing | 154 (`0x009a`) | `CreditCard` | 信用卡 |

#### 圖示配置推論與方案
- **MCP (Model Context Protocol)**：本質為外部模型與工具串接，優先選用 Client Page 19（`ConnectedApps`，圖示 382 `Link`），次選 Client Page 16 / 17。
- **Logging**：本質為系統日誌與執行監控，優先選用 Client Page 14（`System`，圖示 375 `Keyboard`）與 Client Page 8（`Notifications`，圖示 47 `Bell`）或 Client Page 22（`Experiments`，圖示 46 `Beaker`），次選 Client Page 16 / 17。
- 修正後兩者側欄圖示絕對相異（`Link` vs `Keyboard`/`Bell`），符合使用者回報需求。

---

### 3.2 Cozy 第一則訊息 Inline Edit History 位置根因逆向分析

#### 1. `cozy_append_body` 的直接呼叫點分析
對 `Discord.exe` `.text` 區段掃描 `E8` 相對呼叫，發現全二進位只有 **2 處**直接呼叫 `cozy_append_body`（`0x147ebe770`，RVA `0x07eb_e770`），兩處皆位於 `body_colors_build`（`0x147f7c7cd`）：

```c
// 位於 local/notes/decompiled_ml_ui.c 行 3793-3860:
if ( v489 == -1 && v569[0] != 0 && LOBYTE(v442[3]) != 0 )
{
    // === 分支 1：第一則訊息（有 Header）===
    v431[0] = sub_14A17D0F9(v289);                     // 建立 flex_col Div
    v292 = sub_147E4081F(v491, v290, v291, v285 + 616);// 渲染 Header (username, avatar, timestamp)
    v293 = sub_14A0055AD(v431[0], v292);              // arc_div_push_div: 將 Header 推進 flex_col Div
    
    // 呼叫位址 0x147f7f7d3，返回位址 0x147f7f7d8 (RVA 0x07f7_f7d8)
    v294 = sub_147EBE770(v450, v293);                 // cozy_append_body(args, col_div_with_header)
    v295 = sub_14A0055AD(v284, v294);                 // 將整個訊息欄推進 row
}
else
{
    // === 分支 2：延續分組訊息（無 Header）===
    // 呼叫位址 0x147f7f8ad，返回位址 0x147f7f8b2 (RVA 0x07f7_f8b2)
    v295 = sub_147EBE770(v450, v284);                 // cozy_append_body(args, col_div_no_header)
}
```

#### 2. Build #99 的失敗根因
- Build #99 在 `cozy_append_body_detour` 中判定 header 的程式碼如下：
  ```rust
  let has_header = is_readable(args_ptr + 0x68, 8)
      && std::ptr::read_unaligned((args_ptr + 0x68) as *const usize) != 0;
  let insert_idx = usize::from(has_header);
  ```
- **實測日誌**（`pv-loader-b99.log`）：
  ```text
  [ml-ui] cozy_append_body #1 args=... hdr=false
  [ml-ui] cozy_append_body #2 args=... hdr=false
  ...
  [ml-ui] cozy_append_body #8 args=... hdr=false
  ```
- **反編譯證實**：
  在 `sub_147EBE770` 內部：
  ```x86asm
  0x147ebe799: mov rdx, qword ptr [rcx + 0x68]
  0x147ebe7a8: call 0x14e6f0152 ; push_optional_child(col_div, rdx)
  ```
  `args_ptr + 0x68` 是可選附加子節點（例如引用回覆 / reply quote 或特定 row decorator），**不是訊息的 Header**！對於一般的正常第一則發言，`*(args_ptr + 0x68)` 本身就是 `0`！
- 由於 `has_header` 恆為 `false`：
  `insert_idx` 變為 `0`。
  當 `edits_div` 被推入 `ret`（末端）後，執行 `std::slice::rotate_right(1)`：
  旋轉範圍是 `[0..len]`，直接將 `edits_div` 搬到了 **Index 0**！
  而在第一則訊息中，Index 0 原本是 `Header`（頭像與暱稱）。旋轉至 Index 0 導致 edit history 被插在 Header 前方（即使用者頭像與暱稱之上）！

---

## 4. 修復方案 (Resolution Strategy)

### 4.1 側欄圖示優先級調整 (`crates/pv-loader/src/embedded/selection.rs`)
- 將 `VencordPage::Mcp` 調整為：
  ```rust
  VencordPage::Mcp => &[19, 16, CARRIER],
  ```
  優先選取 Client Page 19（`ConnectedApps`，圖示 382 `Link`）。
- 將 `VencordPage::Logging` 調整為：
  ```rust
  VencordPage::Logging => &[14, 8, 22, 16, CARRIER],
  ```
  優先選取 Client Page 14（`System`，圖示 375 `Keyboard`）與 Client Page 8（`Notifications`，圖示 47 `Bell`）。

### 4.2 第一則訊息 Header 判定與位置校準 (`crates/pv-loader/src/embedded/message_logger_ui.rs`)
有兩種雙重驗證的可靠判定方式：

1. **返回位址判定法（精確零開銷）**：
   `cozy_append_body` 在全二進位只有兩處返回位址：
   - `0x147f7f7d8`（RVA `0x07f7_f7d8`）：分支 1（有 Header）。
   - `0x147f7f8b2`（RVA `0x07f7_f8b2`）：分支 2（無 Header）。
   透過 `RtlCaptureStackBackTrace(1, 1, &mut ret_addr, null)` 取得呼叫端返回位址：
   若 `ret_addr == base + 0x07f7_f7d8`（或透過 profile 設定 `rva_cozy_append_body_hdr_ret`），則 100% 確定為有 Header 的第一則訊息。

2. **進入前 Children 數量判定法（或子結構檢查）**：
   在呼叫 `orig(args_ptr, col_div_ptr)` 之前：
   `col_div_ptr` 在分支 1（有 Header）時，已被 `sub_14A0055AD(v431[0], v292)` 推入了 Header，其進入時的 `children.len` 即為 `1`；而在分支 2 時，其進入時尚未推入 Header。

結合兩者：
當判定為有 Header 時：
- `insert_idx = 1`：旋轉範圍為 `[1..len]`，使 `edits_div` 緊跟在 Header（Index 0）之後、內文（Index 2..）之前。
當判定為無 Header 時：
- `insert_idx = 0`：旋轉範圍為 `[0..len]`，使 `edits_div` 位於內文之前。

---

## 5. 驗證清單 (Verification Checklist)

- [x] 完成 `Discord-original.exe` 完整 Settings 圖示表與 XREFs 分析
- [x] 完成 `body_colors_build` 兩大呼叫點與返回位址 RVA（`0x07f7_f7d8` / `0x07f7_f8b2`）反編譯分析
- [ ] 實作 `selection.rs` 圖示優先級變更
- [ ] 實作 `message_logger_ui.rs` 堆疊返回位址／Header 判定與 `insert_idx` 旋轉修正
- [ ] 執行單元測試 `cargo test --offline` 通過
- [ ] 建置 release 二進位並同步 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`
- [ ] 啟動隔離複本測試驗證：
  - MCP 與 Logging 分頁側欄圖示顯示不同且相應。
  - 發送多條分組訊息並編輯第一則與第二則訊息，驗證第一則訊息 edit history 正確位於頭像/暱稱下方、內文上方，第二則訊息位於內文上方。
