# Cozy Layout、Modal 互動與訊息延續群組修復技術分析 (Discord Phoenix 2.0.101989)

本文檔記錄針對 Discord Phoenix `2.0.101989`（PE SHA-256: `3b89b88ef1cfbf7329adba991be24e8e19c0b1e10287311eb857ad854045fdfa`）中 MessageLogger UI、Modal 圖層與訊息刪除清理引發之作者頭像遺失問題的逆向分析與修復方案。

---

## 一、Cozy Inline Edit 排版位置根因分析

### 1. 現場症狀
在 Build #100 實測中，首則訊息的編輯歷史記錄（Inline Edit）依然渲染在使用者名稱與頭像的**上方**，而未按照預期置於使用者名稱/頭像**下方**、訊息本文**上方**。

### 2. 靜態逆向與反編譯分析（IDA Pro 9.4 / Hex-Rays）
在 `local/notes/decompiled_ml_ui.c` 中，深入分析 Cozy 訊息列排版核心函式 `body_colors_build` (`0x147f7c7cd`)：

```c
// 呼叫作者與頭像元件建構函式
v284 = sub_147E6DE7C(v282); // 內部包含 "message-avatar-" (0x15714e0bc)，回傳頭像/作者容器

if ( v489 == -1 && v569[0] != 0 && LOBYTE(v442[3]) != 0 )
{
    // 分支 1：包含 thread spine / 引用回覆 / 特殊 header
    v292 = sub_147E4081F(v491, v290, v291, v285 + 616); // 建立 Header (包含 thread-spine-bar 等)
    v293 = sub_14A0055AD(v431[0], v292);                // 將 Header push 進容器
    v294 = sub_147EBE770(v450, v293);                  // cozy_append_body 呼叫點 1 (返回位址 0x147f7f7d8)
    v295 = sub_14A0055AD(v284, v294);
    v480 = v295;
}
else
{
    // 分支 2：常規訊息排版
    v295 = sub_147EBE770(v450, v284);                  // cozy_append_body 呼叫點 2 (返回位址 0x147f7f8b2)
    v480 = v295;
}
```

#### 關鍵發現（觀察）：
1. **全二進位只有這兩處呼叫 `cozy_append_body` (`0x147ebe770`)**。
2. 先前假設「返回位址 `0x07f7_f8b2` 恆為 continuation message（無 Header）」是**錯誤的**。
   - 一般普通的群組首則訊息，當沒有 thread spine 或引用回覆時，走的是 `else` 分支（返回位址 `0x07f7_f8b2`）。
   - 在 `else` 分支中，傳入 `cozy_append_body` 的第二個參數 `col_div_ptr` 就是由 `sub_147E6DE7C` 所建構的 `v284`（已包含頭像與作者名稱資訊，或作為外層容器）。
3. 在 Build #100 中，程式碼判定：
   ```rust
   if caller_rva == prof.rva_cozy_append_body_hdr_ret {
       true
   } else if caller_rva == 0x07f7_f8b2 {
       false // <-- 致命錯誤：一般首則訊息走此處，直接被判定為無 header！
   }
   ```
   導致一般首則訊息被誤判為 `has_header = false`，計算出 `insert_idx = 0`，接著執行 `slice.rotate_right(1)`，將新插入的 inline edits 旋轉至 index 0（即最開頭，排在作者名稱與頭像之上）。

### 3. 解法設計
1. 不可單純依賴 `caller_rva == 0x07f7_f8b2` 判定為 `false`。
2. 檢查 `col_div_ptr` 內的實際子節點陣列長度與類型，或從 `args_ptr` / `Message` 結構中判斷該訊息是否為該群組的第一則訊息（`is_first_in_group`）。
3. 在 `cozy_append_body` 執行完 `orig(args_ptr, col_div_ptr)` 後，子節點陣列中包含了作者/頭像、輔助元素與內文。精確定位內文（Body Element）的索引位置，將 inline edits 插入至內文正前方，確保無論走哪一個分支，inline edits 恆位於 Header 之下、內文之上。

---

## 二、清除紀錄後新發送訊息缺少使用者頭像根因分析

### 1. 現場症狀
使用者透過右鍵選單點選 `Clear Message History`（`ml-remove-history`）清除被刪除訊息後，接著在同一個頻道發送新訊息時，新訊息丟失了使用者頭像與名稱（變成了 Continuation 延續樣式）。

### 2. 逆向分析與機制對照
在 Discord / Phoenix 中，聊天室列表會對訊息進行分組（Message Grouping）：
- 當相鄰兩則訊息為同一位作者發送、且發送時間在閾值內時，後面的訊息被標記為 **Continuation**，僅顯示時間戳與內文，不顯示頭像和使用者名稱。
- 只有當上一則訊息不是同一位作者、時間相差過長、或為第一則訊息時，才會渲染完整的 Header（頭像 + 名稱）。

#### 目前 PhoenixVencord 的實作缺陷：
1. 在 Gateway 接收層，為防止已被刪除的訊息從畫面中被 Discord 原生代碼抹除，`pv-plugins/src/message_logger.rs` 將 `MESSAGE_DELETE` 完全 **`Verdict::Drop`**。
2. 這導致 Phoenix 原生記憶體中的 `MessageStore` **完全不知道這則訊息被刪除**，原生 store 仍將該訊息完整保存在記憶體中。
3. 當使用者在 UI 上點擊 `Clear Message History` 時，目前代碼僅將該訊息 ID 加入 `cleared_deleted`，並在 `message_row_render_detour` 中把渲染結果替換為 `build_hidden_row`（高度 0 的空白節點）。
4. **結果**：Phoenix 原生 `MessageStore` 依然保留著該訊息！當使用者隨後發送新訊息時，Phoenix 檢查 store 中上一則訊息，發現作者完全相同，因而將新訊息歸類為 Continuation，**不生成頭像與名稱**！

#### 上游 Vencord 的參考實作（`Vencord/src/plugins/messageLogger/index.tsx` 第 156-169 行）：
```ts
function clearMessageHistory(msg: MLMessage) {
    if (msg.deleted) {
        FluxDispatcher.dispatch({
            type: "MESSAGE_DELETE",
            channelId: msg.channel_id,
            id: msg.id,
            mlDeleted: true // 標記為由插件主動發起的刪除
        });
    }
}
```
在 `handleDelete` 處理函式中（第 350-365 行）：
```ts
const shouldIgnore = data.mlDeleted || (msg.flags & EPHEMERAL) === EPHEMERAL;
if (shouldIgnore) {
    cache = cache.remove(id); // 真正從 Discord 的 MessageStore / Cache 中抹除
}
```
當 `mlDeleted: true` 的 `MESSAGE_DELETE` 分發給 Discord 時，MessageLogger 插件放行此事件，Discord 核心 store 將該訊息徹底移除，並自動觸發訊息列表重新計算分組（Re-grouping）。此時下一則新訊息便會正確重新獲得完整的頭像與名稱。

### 3. 解法設計
1. 在 `pv-loader` / `pv-plugins` 中，當執行 `ml-remove-history` 時，不能只是本地隱藏，必須觸發向 Phoenix 的內部 Gateway / Store 分發一個合成的 `MESSAGE_DELETE`（或在 Gateway hook 中解除對該訊息的攔截，讓 Store 完成刪除與群組重新計算）。
2. 在 `message_logger.rs` 中，支援 `ml_deleted: true` 合成事件標記，放行該事件進入 Phoenix 核心訊息處理管線，使 store 正常將其 purge。

---

## 三、Modal 彈窗無法互動與被 Settings 遮擋分析

### 1. 現場症狀
1. `View Edit History` 等所有嵌入式 Modal 彈窗顯示為全螢幕，但卡片上的分頁、按鈕等皆無法點擊互動。
2. 當開啟 Discord Settings（設定介面）時，Modal 會被 Settings 介面完全遮擋。

### 2. 逆向分析與根因

#### A. Settings 遮擋原因
1. 目前 `overlay_host.rs` 掛鉤的是頂層根元件 `mana_root::root::Root` 的 render closure（RVA `0x0894_7000`）。
2. 在 Phoenix 架構中，Settings（設定視窗）是作為獨立的大型 View 或者在特定視窗層次中渲染。當 Settings 開啟時，Settings 元件是在 `mana_root` 的內部子樹中以全螢幕形式呈現，或者 Settings 自身具有更高的 Z-order / Stack 層級。
3. 如果 Modal 只是被包在 `mana_root` 的子節點 stack 中，且位置排在某些視窗元件之下，Settings 展開時便會將其覆蓋。
4. **對策**：
   - 確保在 `mana_root` 的最外層容器中，Modal Layer 永遠是 Stack 的最後一個子元素（Last Child），並設定明確的 `occlude = true` 與最上層佈局。
   - 檢查是否應掛鉤更外層的視窗呈現管線，或確保在 Settings 渲染時將 Modal 提升至最高圖層。

#### B. 按鈕無法互動原因
1. **GPUI Interactivity 與 Hit Testing 機制**：
   - 在 `gpui.rs` 中，`div_box` 建立可互動元素時，呼叫了 `attach_click_listener`。
   - 深入檢查 `gpui.rs`：
     ```rust
     let id_addr = interactivity + prof.interactivity_element_id;
     let vec_addr = interactivity + prof.interactivity_click_listeners;
     ```
     在 Phoenix GPUI 中，如果父層容器（例如 Modal Backdrop 或 Overlay Box）開啟了 `blocks_hits`（`occlude`）或其 `ElementId` 未被事件分發樹識別，GPUI 的事件管線可能將點擊事件判定在 Backdrop 上，而不會穿透/分發給 Card 內部的按鈕。
   - 另一個關鍵：`attach_click_listener` 要求 `element_id` 初始為 `NO_ID`（`0xff`），如果按鈕元素由 GPUI 分配時已經有了預設 ID，或缺少了 GPUI 事件派發所需的 hit-test bounds 登記，回呼蹦床 `on_click_trampoline` 便永遠不會被觸發。
2. **對策**：
   - 檢查 `modal.rs` 中 `KEY_MODAL_ACTION_BASE` 與 `KEY_MODAL_CLOSE` 的註冊狀態，驗證點擊時日誌是否出現 `on_click_trampoline`。
   - 分離 Backdrop（背景點擊關閉）與 Card（卡片內容）的 hit testing，卡片內部按鈕必須明確允許事件響應，且避免外層 stack 阻止事件冒泡。

---

## 四、驗證與實作步驟

1. **Inline Edit 位置修正**：
   - 在 `cozy_append_body_detour` 中，重構 Header 判定邏輯，透過子節點結構或訊息索引確認 Header 與 Body 的邊界，將 inline edits 精確插入至 Header 之後、Body 之前。
2. **Clear History 群組連鎖修復**：
   - 實作向 Phoenix Store 分發合成 `MESSAGE_DELETE`，讓 store 清除該訊息並重新計算 author header。
3. **Modal 互動與層級修復**：
   - 調整 `overlay_host.rs` 與 `modal.rs` 的佈局結構與 hit-testing 配置，修復點擊響應並確保層級高於 Settings。
4. **自動化測試與二進位同步**：
   - 執行單元測試，編譯 release 二進位並同步至 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`。
