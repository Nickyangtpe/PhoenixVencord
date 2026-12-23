# TODO.md — PhoenixVencord Backlog

> Keep only **unfinished** and newly discovered items. Completed items are deleted (history lives in git commits and `local/notes/handoff-archive-2026-12-23.md`).

## User Requirements (Must Stay Here Until Verified Complete)
- [ ] **Deleted messages**:
  - [x] Shift deleted text color to darker muted red with subtle gray (`#b55656` primary / `#944343` accent) instead of bright `#f04747`, NOT red background. (Build #95 built & synced; awaiting live visual check.)
  - [ ] When deleted highlight is toggled off (`Toggle Deleted Highlight`), render gray text (`#80848e`).
  - [ ] Must NOT crash when rendering or hovering deleted messages.
  - [ ] Clicking `Clear Message History` must remove/hide the deleted message row (not just its context menu item).
  - [ ] Filter out non-local actions on deleted message hover action bar and include a `Clear message` button.
- [ ] **Edited messages**:
  - [ ] Display inline edit history **below the username/avatar and above the message body** (Cozy mode).
  - [ ] Inline edit history must be **interactive / clickable** (opens edit history view).
  - [ ] `(edited)` label must match Discord's original size/native element.
- [ ] **View Edit History**:
  - [ ] Clicking `View Edit History` in message context menu must open a visible dialog even when Settings is closed (fix `has_redraw_context()` always returning true after Settings was opened once).
- [ ] **Context menus**:
  - [ ] Channel, DM, and voice channel right-click menus must include `Clear Message Log` **only** when logged records exist.
  - [ ] Both deleted and edited message right-click menus must filter out non-local actions (Reply, Emoji/Reaction, Forward, Edit, Delete, Pin, Thread, Mark Unread, Report, Publish, etc.).
  - [ ] Retain native left-side menu icons (`ml-toggle-style=287`, `ml-view-history=449`, `ml-remove-history=138`, `vc-ml-clear-channel=648`).
- [ ] **Startup reliability**:
  - [ ] MessageLogger must work immediately on Discord launch when enabled in `config.toml`, without needing to toggle it off and on again.
- [ ] **Crash reporter dialog**:
  - [ ] Out-of-process crash warning window showing full report with 3 explicit options: **Restart**, **Copy**, **OK**, styled like Discord's native crash window.
- [ ] **Code language policy**:
  - [ ] All source code in `crates/` must be English-only (ASCII-safe; Markdown docs excluded). Runtime non-ASCII matchers (e.g. zh-TW Discord UI labels) must use `\u{...}` escapes.
- [ ] **Documentation & workflow**:
  - [ ] Write a new lessons-learned markdown document in `docs/` summarizing Phoenix reverse engineering, GPUI ABI, debugging, and crash lessons, and link it from `AGENTS.md`.
- [ ] **Refactor (only after MessageLogger fixes are verified)**:
  - [ ] Extract reusable UI modification and interaction helpers into a shared module for plugins.
- [ ] **Completion gate**:
  - [ ] Do not stop or declare done until every requirement above is implemented, tested, built, synced, and verified.

## Phase 3 — Active Technical Work (Build #99~#101)
- [ ] **Cozy Layout 首則訊息 Inline Edit 排版修復**：修正 `cozy_append_body_detour` 對 `0x07f7_f8b2`（分支 2 常規訊息）的 Header 誤判，定位 Header 與 Body 邊界，確保 inline edits 嚴格置於使用者名稱/頭像下方、內文上方。
- [ ] **Clear Message History 重新分組（Re-grouping）修復**：向 Phoenix 訊息核心管線分發合成 `MESSAGE_DELETE`（或清除 store 快取），使刪除紀錄被清除後，隨後發送的新訊息能正常獲得使用者頭像與名稱。
- [ ] **Modal 彈窗互動與 Settings 遮擋修復**：
  - [ ] 修復 Modal 按鈕點擊事件分發與 hit testing（分離 Backdrop 與 Card 區域，避免事件被吞）。
  - [ ] 確保 Modal Layer 掛載於全視窗絕對最頂層，開啟 Settings 時不被遮擋。
- [x] **MCP / Logging 分頁圖示區分**：逆向 `0x15412bbe0` 完整 32 client pages 圖示表，`VencordPage::Mcp` 優先選 Client Page 19（`ConnectedApps`，圖示 382 `Link`），`VencordPage::Logging` 優先選 Client Page 14（`System`，圖示 375 `Keyboard`）與 8（`Notifications`，圖示 47 `Bell`）。（已實作並通過測試）
- [x] Hook `cozy_append_body` (`0x07ebe770`, `[rcx+0x00] = msg_ptr`, `rdx = *mut DivWrapper`) before `orig(args, col_div)` so `inline_edits` renders below the Cozy header (`0x147e4081f`) and above the message body (`0x147e68cfc`).
- [x] Fix `context_menu.rs:458`, `lib.rs:1438`, and `lib.rs:1650` `try_lock()` silent fallbacks (use `lock()` + `message_logger_ui::is_enabled()` fallback).
- [ ] **Detailed Project-Wide Logging** (implemented, unit-tested 180 passed; live verification pending):
  - [x] `pv-core::logging`: `LogLevel` (Off/Error/Warn/Info/Debug/Trace), 18 `LogCategory` variants, `LoggingConfig` (`enabled`, `level`, `categories`, `plugins`, `log_payloads`), atomic filters, `pv_log!`/`pv_plugin_log!`, single-line UTC formatter, file sink, TOML `[logging]` in `config.toml`, tests.
  - [x] Instrument `pv-core` (`chain.rs`, `ui.rs`), `pv-loader` (lifecycle/worker/config/REST/Gateway/hook/UI/settings/sidebar/section/selection/gpui/MCP/context-menu/modal/overlay-host/MessageLogger UI/theme/memory/access-gate), `pv-plugins` (`message_logger.rs`, `view_raw.rs`), `pv-inject` (`main.rs`, `crash_dialog.rs`).
  - [x] Settings page 9th tab `Logging`: master switch, redacted payload previews switch, global level prev/next, reset/open folder/show paths, 18 category cycle buttons, per-plugin cycle buttons; persists to `[logging]` and applies immediately.
  - [x] `docs/technical/logging-architecture.md` written and linked from `docs/technical/README.md`.
  - [x] Release build + sync binaries to `local/PhoenixVencord-Beta/`, `local/iso-bundle/` (`pv_loader.dll` 4,486,144 bytes, `pv-inject.exe` 723,968 bytes; `%LOCALAPPDATA%\PhoenixVencord\` copy skipped because an existing process locks the old binaries).
  - [x] Live-verify structured log lines in `PV_LOG` (default info run: 46 structured lines, 17/17 hooks ok; override debug/trace run: gateway TRACE/rest DEBUG present, `memory = off` suppressed, 0 token markers with payload previews on; `enabled = false` run: 0 structured lines after early-apply fix), and fixed two live-found defects (category `off` sentinel collision; `[logging]` applied too late in DllMain).
  - [ ] Live click-check the Logging settings tab with a mouse/UI (MCP `api_request` mode has no UI click tool); verify persisted `[logging]` after clicking switches/category buttons.

- [x] Fix Build #97 `0xC000041D` / `0xC0000005` crash at `0x0ac9_d104`: `cozy_append_body_detour` pushed `AnySlot` (`AnyElement`, `[+0x00]=rc_ptr`) into `DivInner + 0xb0` via `vec_push_any`, which expects a `0x20`-byte `DivChild` enum (`[+0x00]=u32 tag`, where Tag `1` = `AnyElement` 24B `[w0, w1, w2]` at `+0x08..+0x20`, per `0x0a00_54d0` / `0x0ac9_ef0d`). Fixed in Build #98 by wrapping `edits_slot` in `AnySlot([1, w0, w1, w2])`.
- [ ] Live-verify Build #98: `overlay_host` (`Root` `0x0894_7000`) full-window centered `View Edit History` modal without Settings, `cozy_append_body` inline edit placement after `set_edit_history`, `#b55656`/`#944343` deleted text, startup activation, and channel/DM/voice `Clear Message Log` `sample_labels`.
- [ ] Resolve target `msg_id` on first right-click even before `hover_bar_container` fires (if live test still shows `hovered=0` on first right-click).
- [ ] Trace `ViewElement<SelectableText>` (`0x157546534`, vtable `0x157e5e250` -> `0x14b25da40` -> `0x14b457490`) / `InteractiveText` (`0x157547f4d`) construction to make inline edit history text selectable/copyable (`"被編輯文字可選白"`).
- [ ] Verify/fix deleted message thin font weight inheritance (`WEIGHT_LIGHT = 300.0`) on Discord native text nodes.
- [ ] Add Cozy hover bar `Clear history` button safely.

## Phase 3 — ABI Safety & Long-Term
- [ ] Fix `hover_bar_detour` to guard `cap < 2` before writing `[div_inner + 0xb8]`.
- [ ] Verify `open_context_menu_detour` sret return contract matches native `mov rax, rsi`.
- [ ] Optional: synchronous append+flush for `[emb]` logs in `abi_log`.
- [ ] Optional: verify `nav::QuickSwitcher` and `dispatch_gpui_composer_send_text` with a focused window.
- [ ] Verify official Phoenix installer recognizes existing `phoenix-<version>` directory (isolated clean env).
- [ ] GUI one-click download/install flow (CLI end-to-end is done).
- [ ] Clean up leftover repo `pv_loader.dll` after user closes Discord normally.
- [ ] Dynamic test of `2.0.101989` access-gate bypass on a blocked account (isolated Windows account/VM).
- [ ] Observe official root `Discord.exe` / `Discord.exe.pv-backup` updater behavior.
