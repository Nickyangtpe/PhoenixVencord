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
- `p26` / `p27` / `p28` / `p29` **重要修正（排除誤認）**：
  - `sub_14FBD2028` 尾端 L200–384 確認回傳值 `a1` 為標準 Rust `Vec`（`(cap, ptr, len)`，元素 stride `304` / `0x130` bytes，`Src[18].i8[10]` 即 offset `0x12A` 為類型 tag）。
  - 但 `p28` / `p29` 驗證 `.rdata` 字串與 callers 後**證實 `sub_14FBD2028` 為 `@mention` 自動完成，並非 emoji 自動完成**：
    - `unk_159599F27` (8) = `"everyone"`
    - `unk_159599F2F` (4) = `"here"`
    - `sub_14FBD52E3` `case 0` 以 `(sub_14CCEBCF0(a2, a3) & 0x20000) != 0`（`MENTION_EVERYONE` 權限）決定 `a7 + 0x2B`（`43`）。
    - `sub_14FBD9CFC` 依 `a4`（`6`/`8`/`9`）切換 `opts[0]` 與 `opts[43]`（`2 - v8`）。
    - `sub_14E8A232B`、`sub_14FBD52E3`、`sub_14FBD7B63` 亦引用 `"@game:"` / `"@time:"`；同 `.rdata` 鄰近處出現 `"top guild emoji"`（`0x15959970e`），真正的 emoji 自動完成應在 `sub_14FBD52E3` 其他 `switch` 分支或鄰近函式。
  - `sub_14E8ABC5B` 僅負責預先配置 stride `304` 的 `Vec` 並將 `a2[0..6]` 轉交給 `sub_14E88A2B8`。
- **`p30`–`p35` 突破（已定位真正的 `noServerEmojis` 過濾函式 `sub_14E89B36D`）**：
  - `sub_14FBD52E3` `case 2` → `sub_14FBD41CB` → `sub_14FBD8851`（741 行，emoji 自動完成）。
  - `sub_14FBDA24A` 確認 emoji 類別名稱表：`TOP_GUILD_EMOJI` / `FAVORITES` / `RECENT` / `SEARCH_RESULTS` / `PREMIUM_UPSELL`（呼叫 `sub_14FBCA0E1` 取得 `.rdata` `"top guild emoji"` 等字串）。
  - `sub_14E886C05(ctx, store, channel_id, intention)` 組裝 emoji 查詢上下文（48 bytes）：
    - `ctx + 0x00`：`u8` `has_channel_guild`
    - `ctx + 0x08`：`u64` `channel_guild_id`
    - `ctx + 0x10`：`store*`
    - `ctx + 0x18` (`24`)：`u8` `is_guild_channel`（`channel_type` bitmask `2112549`）
    - `ctx + 0x19` (`25`)：`u8` `USE_EXTERNAL_EMOJIS`（`(perms & 0x40000) != 0`）
    - `ctx + 0x1A` (`26`) / `0x1B` (`27`)：`u8` `sub_14CCAC590(store, 1/0)`
    - `ctx + 0x1C` (`28`)：`u8` `intention`（`3` in `sub_14FBD41CB`）
  - **`sub_14E89B36D(ctx, emoji_guild_id, roles_ptr, roles_len, emoji_ptr) -> u8`**（RVA `0xe89b36d`，prologue `5541574156415541545657534881ece8000000488dac2480`，共 7 個 xref 呼叫點，含 `sub_14FBD8851` `0x14fbd8b7d` 與包裝函式 `sub_14E886466` / `sub_14E8864B8` / `sub_14E89B339`）：
    - 回傳 `0xFF`（`255`）表示允許使用；回傳其他值（如 `0`、`2`、`3`）表示不可用／跳過。
    - 內部計算 `v36 = ctx.has_channel_guild & (emoji_guild_id == ctx.channel_guild_id)`。
  - **`noServerEmojis`（`p30`–`p35` 靜態定位 + 原型已實作）**：`crates/pv-loader/src/embedded/no_server_emojis_ui.rs` 掛載 `sub_14E89B36D`（RVA `0x0e89_b36d`）。
- **`p36`–`p46` 補充（`row_attachments` 結構與 `sub_14E89B36D` 回傳值語意修正）**：
  - `sub_147EC3830`（`row_attachments\tiles.rs`，vtable `0x157153eb0`）L0154–0159 格式化 `"attachment:{id}"`，證實 `a2+0x00` 為 `Option::Some` tag、`a2+0x08` 為 **`attachment_id`**（非 `message_id`），`a2+0x100` 為資源 tag（`-1` 時回傳空元件）。
  - `row_attachments\attachments.rs` panic 位置表（`0x157159f10`、`0x157159f28`、`0x15715d208`、`0x15715d220`、`0x15715d238`）指向兩個子元件 render closure：`sub_147EB2150`（419 行，含 `"hover"` state，包裝 `sub_147ED51F0` / drop `sub_147DE8A70` / vtable `0x157155308`）與 `sub_147EC9710`（594 行，含 `a5 > 22.0` 尺寸判斷，包裝 `sub_147ED8EA0` / drop `sub_147DEB2A0` / vtable `0x15716bdf8`），皆不直接持有 `message_id`。因此 `hideAttachments` 若要走 UI-only detour，最簡潔做法是掛載 `sub_147EC3830` 並搭配 `attachment_id -> message_id` 對照表。
  - **`sub_14E89B36D` caller 回傳值檢查（`p41`–`p46`）**：
    - `sub_14E899B8D`（由 `sub_14E898BC5` 呼叫）以 `((v20 - 2) & 0xFD) == 0` 判斷允許（即 `2` 或 `4`；`0`、`1`、`0xFF` 為跳過）。
    - `sub_1500066F0`（由 `sub_14ECA7310` 呼叫 3 次）只在 `v20 == 2`（設 `*v19 = 1; return 0`）或 `v20 == 1`（`return 0`）時拒絕，其餘回傳 `1`。
    - `sub_14ECF58A0`（caller of `sub_14E8864B8`）對 `v7 != 0xFF && v7 != 2` 視為受限/停用（`v7 == 1` 另行額外處理）。
    - 3 個薄包裝 `sub_14E886466`（caller `0x151fa64e5`）、`sub_14E8864B8`（callers `0x14ecf58a0`、`0x14fbb981c`）、`sub_14E89B339`（caller `0x14c188cc0`）皆呼叫 `sub_14E89B6B2` 後轉呼叫 `sub_14E89B36D`。
    - **待驗證**：實機開啟 `#rules | 測試用` 表情選取器與 `ui_set_draft(":smile")` 時 `sub_14E89B36D` 0 次命中；需在含自訂表情的頻道/狀態進一步驗證實際觸發條件。
- 相關索引映射 helper：`sub_147B4184C`（RVA `0x7b4184c`）、`sub_14FBC243B`（RVA `0xfbc243b`）。

### 1.3 `hideAttachments`（每則訊息附件隱藏／切換）
- `sub_14656FA20`（RVA `0x656fa20`，end `0x14656fafc`，`row_attachments/hooks.rs`）：簽章 `(a1, a2, a3, a4, a5, a6, a7, a8)`，先呼叫 `sub_14FD69E1D()` 取旗標 `v12`，再透過 `sub_147F1F0C2(v14, a1, a2, a5, v12, a4, a6, a7, a8)`（RVA `0x7f1f0c2`）→ `sub_147F1DBC7`（RVA `0x7f1dbc7`）組裝附件列元素並交給 `sub_147FDFEC9(*(a1 + 488), v14)`。
- vtable/ref 項目位於 `0x15496cd90`、`0x15ae50770`（`0x15496cd80` 區段由 `sub_146448475` 註冊）。
- `p22` `sub_147F1DBC7(Dst, a2, a3, a4, a5, a6, a7, a8)`（RVA `0x7f1dbc7`）已確認關鍵結構欄位：
  - `a6` 為訊息物件：`*(u8*)(a6 + 108)` 與 `BYTE12(v44)` 共同控制是否空附件；`*(a6 + 48)`（ptr）與 `*(a6 + 56)`（len）為 stride `208` bytes 之陣列（交給 `sub_1481905B4`）；另傳入 `sub_14F292280(Dsta, a6, *a4)` 與 `sub_14E7590A5(&v43, a6)`。
  - `a2`：`*(a2 + 168)`（ptr）、`*(a2 + 176)`（len），stride `560` bytes。
  - `a3`：`a3[0]`（ptr，stride `728` bytes）、`a3[1]`（len）、`a3[2]`、`a3[3]`。
  - `a4`：`_BYTE*` 旗標（`*a4 != 0`）。
- `p26` / `p27` / `p28` **重要修正（排除誤認）**：
  - `sub_14E7590A5` 僅由 `sub_147F1DBC7`（`0x147f1ddef`）呼叫；`sub_14F292280` 由 `sub_1464EF070` 與 `sub_147F1DBC7` 呼叫。
  - `sub_14F291FD0` 與 `sub_14E784CC8` 皆讀取 `a2 + 96`（`u32` 狀態：`1`/`2`）、`a2 + 100`（`u32` `prepared`）、`a2 + 104`（`u32` `total`）、`a2 + 108`（`u8` failed 旗標）、`a2 + 109`（`u8` 進度旗標，當 `== 1` 時對 `+48/+56` stride-208 陣列加總 `+184` 並呼叫 `sub_151F833D0` 除以 `100`）。
  - `p28` 讀出 `sub_14E784CC8` `.rdata` 字串，**證實 `a2` 為上傳區（upload area）狀態結構，而非已送出訊息的附件隱藏結構**：
    - `0x15882f68b` / `0x15882f698`：`"Upload Failed"` / `"UPLOAD_AREA_UPLOAD_FAILED_TITLE"`
    - `0x15882f61f` / `0x15882f62c`：`"Processing..."` / `"ATTACHMENT_PROCESSING"`
    - `0x15882f663` / `0x15882f66b`：`"prepared"` / `"total"`
- **`p30`–`p34` 補充（已送出訊息之附件 tile render 函式）**：
  - `row_attachments\tiles.rs` 內的 `"attachment:"`（`0x157159e37`）被 `sub_147EC3830`（RVA `0x7ec3830`，prologue `5541574156415541545657534881ecb8020000488dac2480`，vtable `0x157153eb0`）與 `sub_147FE1DDB` 引用；`sub_147EC3830` 由 `sub_147ED8420`（vtable `0x157153ea8`）轉呼。
  - 當 `*(a2 + 256) == -1 || (v9 & 1) == 0` 時，`sub_147EC3830` 呼叫 `sub_14A636360(a1)` 回傳空 GPUI 元件。
- **`row_attachments` `FatPtr` 回傳 ABI 與即時重繪（2026-12-26 實機驗證通過）**：
  - `sub_14656FA20`（`row_attachments_a`，RVA `0x656fa20`）、`sub_14656F9D0`（`row_attachments_b`，RVA `0x656f9d0`）與 `sub_14656DDF0`（`row_embeds_render`，RVA `0x656ddf0`）均以 `sub_147FDFEC9` / `sub_152F0CEF5` 回傳 16-byte `(data, vtable)` fat pointer（RAX=`data`、RDX=`vtable`；空值為 `RAX=0, RDX=off_15714C430`，對應 `rva_attachments_empty_vtable = 0x1714_c430`）。Rust 側必須使用 `extern "Rust" fn(...) -> FatPtr` 保留 RDX，否則呼叫端 `sub_1464592BD` 寫入損壞的 `a2[13]` vtable 指標，導致 `sub_145EF9A0C` 觸發 `0xC0000005` / `0xC0000409`。
  - 切換 `vc_hide_media` 後，僅通知 `ChatPaneView` 實體不足以刷新虛擬化訊息列快取；需由 `cx + 0x28`（`EntityMap`，`slots_ptr` 於 `+0x08`、`slots_len` 於 `+0x10`、每筆 24 bytes、`tag == 0` 時 `gen` 位於 `+4`）對活躍實體呼叫 `app_notify`（RVA `0x0b92_9330`）。隔離實機於 `#4` 驗證無需捲動即可即時隱藏（`h=320.0 -> 26.0`）與還原（`h=26.0 -> 320.0`）。

### 1.4 `silentTyping`（輸入中請求與聊天列按鈕）
- `"/channels/{}/typing"`（`.rdata` VA `0x157f2e188`）唯一 xref 位於 `sub_14C5A3DC0`（RVA `0xc5a3dc0`，697 行），`p25` 確認為 async `Future::poll` 狀態機（`switch (*(u8*)(a1 + 32))`，內部含 `HWINEVENTHOOK`），僅有 data xref（`0x157f14650`、`0x15ae8ce3c`），失敗時記錄 `"typing failed"`。
- 目前 `pv-plugins/src/silent_typing.rs` 已在網路層攔截 `POST /channels/*/typing` 回傳 204；若要加上聊天列切換按鈕，需從 `composer_buttons` / `composer_slots` 切入。

### 1.5 `composer_buttons` / `composer_slots` / `silentMessageToggle`
- `sub_1460FA300`（RVA `0x60fa300`，end `0x1460fa6e5`，`discord-desktop-chat/src/chat/composer_buttons.rs`，19-byte prologue `55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec 48 03 00 00`）：建立 slot 5（`SEND_MESSAGE`）元件。簽章為 `_QWORD *__fastcall sub_1460FA300(_QWORD *sret, a2, a3, a4, a5)`：
  - 當 `*(_BYTE *)(a3 + 47) == 0` 時寫入 `*sret = 0` 並直接回傳 `sret`；否則建立 32-byte `AnyElement`（`sub_14B5241E0(sret, v15)`）並回傳 `sret`。
  - 呼叫端迴圈 `sub_146182557` 逐一呼叫各 composer slot 註冊函式，並僅將 `*sret != 0` 的 32-byte `AnyElement` push 進 composer button `Vec<AnyElement>`。
  - 因此可透過 detour `sub_1460FA300`（`BuildProfile::composer_send_slot` + `embedded/composer_buttons_ui.rs`），在 `silentTyping` 或 `silentMessageToggle` 啟用時，以水平 `div_box` 包裝 `[icon_only_button(silentTyping), icon_only_button(silentMessageToggle), (若 *orig != 0 則附上原 Send 按鈕)]` 回寫 `sret`。
- `.rdata` 內建 SVG 路徑確認：`icons/Keyboard.svg`（`silentTyping`）、`icons/BellSlash.svg`（`silentMessageToggle`）、`icons/ChatEye.svg`、`icons/EyeSlash.svg`。
- `sub_1461FABC0`（RVA `0x61fabc0`，`discord-desktop-chat/src/chat/composer_slots.rs`）：`p22` 確認為 async `Future::poll` 狀態機（`a1 + 296` / `a1 + 288` / `a1 + 280` 狀態 byte）。
- `sub_1424E0006`（RVA `0x24e0006`，`discord-desktop-chat-editor-view/src/composer_slots.rs`）：`p23` 確認當 `a6 < 0 && sub_147B76618(a4, a5, a7) != 0` 時將 `-a6` 格式化為負數字串後交給 `sub_151F67D6E`；`sub_1460FA300` 的直接程式碼 xref 位於 `sub_146448475`（`0x146448792`）。
- `sub_150FE6310`（RVA `0x10fe6310`）：讀取 `"suppress_notifications"` 與 `"target_user_id"` 欄位（`silentMessageToggle` 已在網路層依 `host.get_bool("enabled", true)` 設定 `flags |= 4096`）。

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
- `local/ida/trace_gpui_offsets_p10.py`..`p35.py` → `local/notes/gpui_offsets_p10..p35_102170.txt`
