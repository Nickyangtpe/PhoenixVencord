# ShowHiddenChannels 與 `member_list_resync` 逆向分析（Discord Phoenix `2.0.102170`）

目標版本：Discord Phoenix `2.0.102170`（`local/phoenix-iso-test-102170/Discord-original.exe`）
工具：IDA Pro MCP（`local/notes/mcall.py`）、`pefile`、`capstone`、本機日誌

## 1. 觀察到的現象

- `%LOCALAPPDATA%\Discord\phoenix\logs\discord-desktop.log` 與 `libdiscord.log`（及 `libdiscord.2.log`）出現：
  - `WARN libdiscord::ops::navigation::member_list_resync`: `a member list update names a list no subscribed channel computes`（`list_id`: `2965438672`、`4120044518`、`2664121345`，`shown_list_id`: `"everyone"`）
  - 5 秒後：`WARN` `the shown member list's ranges still lack a SYNC at the bound`（`list_id`: `"everyone"`, `ranges`: `[[0, 99]]`）
- `%LOCALAPPDATA%\PhoenixVencord\config.toml` 中 `showHiddenChannels` 為 `enabled = true`，歷史與最新 loader log 均有 `GUILD_CREATE` / `CHANNEL_UPDATE` `[gw-dispatch-rewritten]`。

## 2. 逆向發現（已確認）

| 函式 / 位址 | RVA | 說明 |
|---|---|---|
| `sub_14C145C90` | `0x0c14_5c90` | 處理 `GUILD_MEMBER_LIST_UPDATE`，若 `list_id` 不符合任一已訂閱頻道算出的清單 ID，則記錄警告並丟棄 |
| `sub_14C4B2690` | `0x0c4b_2690` | 5 秒後檢查顯示清單是否缺乏 `SYNC`，觸發 `resyncing missing member list SYNC` |
| `sub_14C6C99D0` | `0x0c6c_99d0` | resync 觸發流程，透過 `sub_15150C659` / `sub_14CCEBCE0` 取得頻道與 list id |
| `sub_14CDAACC0` | `0x0cda_acc0` | 依頻道與 overwrite 計算 member list 狀態，呼叫 `sub_14CCF60E0`、`sub_14BE9ECE0`、`sub_14CB9A420` |
| `sub_14CB9A420` | `0x0cb9_a420` | 組合權限結果（`sub_14BE9F040`、`sub_14BE9F2F0`）與 list id 雜湊（`sub_14BE9EA00`） |
| `sub_14BF0F190` | `0x0bf0_f190` | 遍歷原始 `permission_overwrites`（每筆 32 bytes：`+8` allow、`+16` deny），檢查 `VIEW_CHANNEL`（`1 << 10`，即 `byte[+9] & 4` / `byte[+17] & 4`），產生 `"allow:{id}"`（`0x157EE661F`）或 `"deny:{id}"`（`0x157EE6617`） |
| `sub_14BE9EA00` → `sub_153159F28` | `0x0be9_ea00` | 將上述項目排序並以 `","` 串接後做 MurmurHash3 32-bit（seed `0`，常數 `0xcc9e2d51` / `0x1b873593` / `0xe6546b64`）；空集合回退 `"everyone"` |
| `sub_14BE9F2F0` | `0x0be9_f2f0` | **頻道權限計算函式**：`(guild_role_info, base_perms, overwrites_ptr, overwrites_len) -> u64`；管理員哨兵值 `0x003F_7FFF_FFFF_FFFF`；32-byte unique sig 已於 `.text` 驗證唯一 |

## 3. 根因與修正

- **根因**：原 `crates/pv-plugins/src/show_hidden_channels.rs` 在 Gateway 層直接清除 `permission_overwrites[*].deny` 的 `VIEW_CHANNEL` bit，並給 `@everyone` 補上 `VIEW_CHANNEL`。這讓 `sub_14BF0F190` / `sub_14BE9EA00` 對受限頻道算出 `"everyone"` 或錯誤雜湊，與伺服器送來的 `GUILD_MEMBER_LIST_UPDATE.id` 不符。
- **修正**（對齊上游 Vencord `src/plugins/showHiddenChannels/index.tsx`）：
  - 新增原生權限 hook `crates/pv-loader/src/embedded/plugin_ui/show_hidden_channels_ui.rs`，hook `sub_14BE9F2F0`（RVA `0x0be9_f2f0`），只在回傳權限遮罩上補 `VIEW_CHANNEL`（`1 << 10`），不修改原始 `permission_overwrites` 切片。
  - 在 `gateway_hooks.rs` 同步 `_pv_native_ui` 至 `host_state.kv["showHiddenChannels"]`，原生 hook 安裝時 `show_hidden_channels.rs` 直接 `Verdict::Pass`。
  - `config.toml` 變更同步（`lib.rs`、`gateway_hooks.rs`、`click_dispatch.rs`、`switch_dispatch.rs`、`win32_input.rs`）透過 `sync_config_from_host` 更新原子旗標，避免 render thread 鎖住 `host_state`。

## 4. 待實機驗證

- 需重啟用戶端確認：
  1. 開啟 `showHiddenChannels` 時，右側成員清單不再因 `member_list_resync` 警告消失。
  2. `pv-loader` log 出現 `show_hidden_channels_ui hook installed` 與 `[shc] granted VIEW_CHANNEL`。
  3. `libdiscord.log` 不再新增 `a member list update names a list no subscribed channel computes`。
- 推論：`sub_14BE9F2F0` 的呼叫者 `sub_14BE9EF80` / `sub_14BDF6D40` / `sub_14CB9A420` 涵蓋頻道可見性檢查，但若仍有其他路徑直接讀取 `permission_overwrites`，需依實機日誌再補 hook。
