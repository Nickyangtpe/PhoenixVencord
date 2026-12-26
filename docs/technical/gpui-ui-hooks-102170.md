# Discord Phoenix `2.0.102170` UI-Only 插件原生 GPUI Hook 靜態定位報告

日期：2026-12-26  
目標版本：Discord Phoenix `2.0.102170`（`PE TimeDateStamp=0xcd130163`, `SizeOfImage=0x21f0d000`, SHA-256 `603a3b6a4b431b7249705f63b1ecaad4e4c4655caa3a886cdf420afd86270a10`）  
分析工具：IDA Pro 9.4 `idat.exe` + Hex-Rays（複本 `local/ida/discord-2.0.102170.work.i64`，原始輸出位於 `local/notes/gpui_ui_hooks*.txt` / `.c`）  
對應插件：`forceOwnerCrown`、`noServerEmojis` (`currentServer`)、`hideAttachments`、`silentTyping`、`silentMessageToggle`

## 1. 觀察結果（已確認之 VA / RVA 與行為）

### 1.1 `forceOwnerCrown`（成員列表皇冠圖示與 tooltip）
- `sub_1524E9A7C`（RVA `0x124e9a7c`，end `0x1524e9b1c`）：依 `a2 != 0` 回傳 `"Server Owner"`（`GUILD_OWNER`）或 `"Group Owner"`（`GROUP_OWNER`）本地化字串。
  - 呼叫端：`0x14ddf1360`（RVA `0xddf1360`，3,449 行）、`0x14ddf6ea1`（RVA `0xddf6ea1`，3,530 行）、`0x1524ad420`（RVA `0x124ad420`）、`0x1524b317d`（RVA `0x124b317d`）。
  - 在 `sub_14DDF1360` 與 `sub_14DDF6EA1` 中，分別當 `v317 != 0 && v22`（`sub_14DDF1360` L1384，`Dst[48] == 0xFF`）與 `v322 != 0 && v22`（`sub_14DDF6EA1` L1388）時才呼叫 `sub_1524E9A7C` 建立 owner tooltip（先前草稿誤標為 `v314`/`v319`，`p16`/`p17` 已證實 `v314`/`v319` 為 `a3`）。
  - `sub_14DDF0FEA`（caller `sub_14DDFD779`，其唯一 caller 為 `sub_14DE0B1CA` `0x14de0b3a3`）與 `sub_14DDF10CC` / `sub_14DDF11AE` 皆為薄包裝，直接把 `a2`（`MemberRowProps`）轉交給 `sub_14DDF1360` / `sub_14DDF6EA1`。
  - **已確認 `a2`（`MemberRowProps`）關鍵欄位 offset（已由 `force_owner_crown_ui.rs` 隔離實機 `[foc]` trace 確認，`sub_14DDF1360` 與 `sub_14DDF6EA1` 完全一致）**：
    - `a2 + 0x00`：`u64` `Option` discriminant（`1` = `Some(guild_id)`；傳給 `sub_1524E9A7C` 第 2 參數，非 0 為 `Server Owner`、0 為 `Group Owner`）。
    - `a2 + 0x08`：`u64` `guild_id` snowflake（傳給 `sub_1524E9A7C` 第 3 參數）。
    - `a2 + 0x240`（`576`）：inline SSO 顯示名稱／使用者名稱字串（傳給 `sub_152512700(..., "mbmember-{}-{}member", 2, v268)`）。
    - `a2 + 0x270`（`624`）與 `a2 + 0x278`（`632`）：`u64` 成員 `user_id` snowflake（來自成員物件 `v7 + 16`）。
    - `a2 + 0x29E`（`670`）：`u8` bool `is_owner`（`v317` / `v322`）。
  - **Prologue bytes（皆為標準 x64 Rust prologue，適合 `install_wrapper_detour`）**：
    - `sub_14DDF1360`（`0xddf1360`）：`5541574156415541545657534881ec18090000488dac2480`
    - `sub_14DDF6EA1`（`0xddf6ea1`）：`5541574156415541545657534881ec08090000488dac2480`
    - `sub_14E88A2B8`（`0xe88a2b8`）：`5541574156415541545657534881ec28030000488dac2480`
    - `sub_14FBD2028`（`0xfbd2028`）：`5541574156415541545657534881ecd8030000488dac2480`
    - `sub_14656FA20`（`0x656fa20`）：`5541574156415541545657534881ec18010000488dac2480`
    - `sub_14C5A3DC0`（`0xc5a3dc0`）：`554157415641545657534881ec40030000488dac24800000`
    - `sub_1460FA300`（`0x60fa300`）：`5541574156415541545657534881ec580c0000488dac2480`
- `sub_14E0362A9`（RVA `0xe0362a9`，end `0x14e0367a9`）：參考 `perm-owner-` 與 `GUILD_OWNER`，呼叫端為 `sub_1493FF6CB`（RVA `0x93ff6cb`）。
- `sub_14DE0E114`（RVA `0xde0e114`，end `0x14de0ea47`）：參考 `discord-desktop-channel-members/src/mana_member_list.rs` Location 表。

### 1.2 `noServerEmojis`（`currentServer` 自動完成過濾）
- `sub_14E88A2B8`（RVA `0xe88a2b8`，end `0x14e88a641`，`crates/expressions/src/autocomplete.rs`）：由 `sub_14E8ABC5B`（RVA `0xe8abc5b`）呼叫。接收索引集合（`a2`），逐項從 `v10 + 8` 指標陣列取出 `v17`（`emoji` 項目），組裝成 304-byte（`0x130`）自動完成項目推入輸出 `Vec`（`a1`）。
- 已確認 `v17`（`p16`）欄位：
  - `v17 + 16`：以 `sub_14F7AD850`（`Display`）格式化為顯示字串（名稱／shortcode）。
  - `v17 + 32`：`u64`（`v18`，複製到 `Src[1]`，推論為 emoji ID／snowflake）。
  - `v17 + 132`：`u32`（`v19`，`LODWORD(Src[36]) = v19 != 0`、`HIDWORD(Src[36]) = v19`）。
- `p22` / `p23` 補充：
  - `sub_14E8ABC5B`（RVA `0xe8abc5b`）為 `sub_14E88A2B8` 唯一 xref 呼叫端（`0x14e8abd0b`），將 `a2[0..6]`（含 `a2[6]`）複製到 `v8` 並以輸出 `Vec` 呼叫 `sub_14E88A2B8(&v11, &v8)`。
  - `sub_14E8A97DB`（RVA `0xe8a97db`）透過 `sub_14F7AD850`（`Display`）格式化 `*a4 + 16`，再呼叫 `sub_14F791CC1` 計算最高分（屬於字串模糊比對 predicate，非 `guild_id` 過濾）。
- `p24` / `p25` 關鍵突破：
  - `sub_14E8ABC5B` 的唯一 caller 為 **`sub_14FBD2028`**（RVA `0xfbd2028`，`from 0x14fbd23e4`；上層 4 個 caller：`0x14e8a232b`、`0x14fbd52e3`、`0x14fbd7b63`、`0x14fbd9cfc`）。
  - `sub_14FBD2028(out, a2, channel_id, a4, a5, limit, opts)`：
    - L88 呼叫 `sub_14FBD0DAF(...)` 產生 `v64`（基礎／unicode 結果）。
    - L92–97 透過 `sub_14CC57050(a2 + 1886, &channel_id)` 取得目前頻道所屬 `guild_id`（`*(v11 + 8)`），再於 `a2[6077..6081]` hashbrown 表查詢該 guild（stride `968` bytes）。
    - L155–178 取出該 guild emoji 清單（`*(entry - 224) + 16`），經 `sub_14E4888B2`、`sub_14E8A645F`、`sub_14BD31680`、`sub_14E8920F0` 篩選後交給 `sub_14E8ABC5B` → `sub_14E88A2B8` 填入 `v60`。
  - `sub_14BA689F0` 確認將 `v17 + 32` 交給 `sub_14D3AF580` / `sub_14BAA5550` 格式化輸出（`p24`）。
- 相關索引映射 helper：`sub_147B4184C`（RVA `0x7b4184c`）、`sub_14FBC243B`（RVA `0xfbc243b`）。

### 1.3 `hideAttachments`（每則訊息附件隱藏／切換）
- `sub_14656FA20`（RVA `0x656fa20`，end `0x14656fafc`，`row_attachments/hooks.rs`）：簽章 `(a1, a2, a3, a4, a5, a6, a7, a8)`，先呼叫 `sub_14FD69E1D()` 取旗標 `v12`，再透過 `sub_147F1F0C2(v14, a1, a2, a5, v12, a4, a6, a7, a8)`（RVA `0x7f1f0c2`）→ `sub_147F1DBC7`（RVA `0x7f1dbc7`）組裝附件列元素並交給 `sub_147FDFEC9(*(a1 + 488), v14)`。
- vtable/ref 項目位於 `0x15496cd90`、`0x15ae50770`（`0x15496cd80` 區段由 `sub_146448475` 註冊）。
- `p22` `sub_147F1DBC7(Dst, a2, a3, a4, a5, a6, a7, a8)`（RVA `0x7f1dbc7`）已確認關鍵結構欄位：
  - `a6` 為訊息物件：`*(u8*)(a6 + 108)` 與 `BYTE12(v44)` 共同控制是否空附件；`*(a6 + 48)`（ptr）與 `*(a6 + 56)`（len）為 stride `208` bytes 之陣列（交給 `sub_1481905B4`）；另傳入 `sub_14F292280(Dsta, a6, *a4)` 與 `sub_14E7590A5(&v43, a6)`。
  - `a2`：`*(a2 + 168)`（ptr）、`*(a2 + 176)`（len），stride `560` bytes。
  - `a3`：`a3[0]`（ptr，stride `728` bytes）、`a3[1]`（len）、`a3[2]`、`a3[3]`。
  - `a4`：`_BYTE*` 旗標（`*a4 != 0`）。

### 1.4 `silentTyping`（輸入中請求與聊天列按鈕）
- `"/channels/{}/typing"`（`.rdata` VA `0x157f2e188`）唯一 xref 位於 `sub_14C5A3DC0`（RVA `0xc5a3dc0`，697 行），`p25` 確認為 async `Future::poll` 狀態機（`switch (*(u8*)(a1 + 32))`，內部含 `HWINEVENTHOOK`），僅有 data xref（`0x157f14650`、`0x15ae8ce3c`），失敗時記錄 `"typing failed"`。
- 目前 `pv-plugins/src/silent_typing.rs` 已在網路層攔截 `POST /channels/*/typing` 回傳 204；若要加上聊天列切換按鈕，需從 `composer_buttons` / `composer_slots` 切入。

### 1.5 `composer_buttons` / `composer_slots` / `silentMessageToggle`
- `sub_1460FA300`（RVA `0x60fa300`，end `0x1460fa6e5`，`discord-desktop-chat/src/chat/composer_buttons.rs`）：建立 `"Send Message"`（`SEND_MESSAGE`）按鈕，由 `sub_146448475`（RVA `0x6448475`，模組註冊函式，亦含 `discord-desktop-chat/src/nav/pins.rs` 註冊與 `0x15496cd80`）以 `sub_14625C028(a1, sub_1460FA300, 5)` 註冊（非 layout/slot builder）。
- `sub_1461FABC0`（RVA `0x61fabc0`，`discord-desktop-chat/src/chat/composer_slots.rs`）：`p22` 確認為 async `Future::poll` 狀態機（`a1 + 296` / `a1 + 288` / `a1 + 280` 狀態 byte）。
- `sub_1424E0006`（RVA `0x24e0006`，`discord-desktop-chat-editor-view/src/composer_slots.rs`）：`p23` 確認當 `a6 < 0 && sub_147B76618(a4, a5, a7) != 0` 時將 `-a6` 格式化為負數字串後交給 `sub_151F67D6E`；`sub_1460FA300` 的直接程式碼 xref 位於 `sub_146448475`（`0x146448792`）。
- `sub_150FE6310`（RVA `0x10fe6310`）：讀取 `"suppress_notifications"` 與 `"target_user_id"` 欄位（`silentMessageToggle` 已在網路層設定 `flags |= 4096`）。

## 2. 推論
- `hideAttachments` 最乾淨的實作路徑是比照 `message_logger_ui`：在 hover bar 既有 hook 新增切換按鈕，並在 `sub_14656FA20` / `sub_147F1DBC7` 依訊息 ID 略過或折疊附件渲染。
- `noServerEmojis` 的 `currentServer` 過濾可在 `sub_14E88A2B8` 輸出迴圈前依 `emoji` 來源 `guild_id` 與當前頻道 `guild_id` 比對過濾，避免像 `onlyUnicode` 一樣直接清空 Gateway payload。
- `forceOwnerCrown` 的 `isOwner` 旗標應在 `sub_14DDF1360` / `sub_14DDF6EA1` 進入 `sub_1524E9A7C` 前的條件分支（`v314` / `v269` 來源）進一步追蹤，確認是由哪個結構欄位帶入。

## 3. 未知／待驗證
- `sub_14E88A2B8` 內 `v17`（emoji 項目）的 `guild_id` offset 與目前頻道 `guild_id` 取得方式尚未確認（`p22` `sub_14E8A97DB` 已排除，為字串模糊比對）。
- `sub_147F1DBC7` 中 `a6`（訊息物件）確切 `msg_id` offset 尚未確認（目前僅確認 `+48/+56` stride-208 附件陣列與 `+108` 旗標）。
- `composer_buttons`（`sub_1460FA300` / `sub_146448475`）中可安全插入自訂聊天列圖示（`silentTyping`、`silentMessageToggle`）的 `Div`/children slot offset 尚未實測驗證。
- 除 `forceOwnerCrown`（已實機掛載於 `force_owner_crown_ui.rs`）外，其餘候選 RVA 尚未在隔離複本 `local/phoenix-iso-test-102170/Discord.exe` 上掛載 detour 實機驗證。

## 4. 可重現腳本
- `local/ida/find_gpui_ui_hooks.py` → `local/notes/gpui_ui_hooks_xrefs_102170.txt`
- `local/ida/decompile_gpui_ui_hooks.py` → `local/notes/gpui_ui_hooks_102170.c`
- `local/ida/find_gpui_ui_hooks_p2.py`..`p6.py` → `local/notes/gpui_ui_hooks_p2..p6_102170.txt`
- `local/ida/trace_gpui_offsets_p10.py`..`p25.py` → `local/notes/gpui_offsets_p10..p25_102170.txt`
