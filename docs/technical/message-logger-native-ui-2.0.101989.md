# Native MessageLogger UI Hooks — Discord Phoenix 2.0.101989

## Goal

Replace the rejected fake-embed + strikethrough workaround (`DELETED_EMBED_COLOR` embed box)
with native GPUI rendering hooks matching upstream Vencord (`../Vencord/src/plugins/messageLogger/`):

- **`deleteStyleText.css`** (`"text"`, default):
  - `--text-default`, `--text-muted`, `--interactive-icon-default`: `#f04747`
  - `--embed-title`, `--text-link`, `--text-strong`: `#be3535`
- **`deleteStyleOverlay.css`** (`"overlay"`):
  - `background-color: hsl(var(--red-430-hsl, 0 85% 61%) / 15%)` (`#f04747` @ 15% alpha)
- **Inline edits** (`index.tsx:299-323`, `messageLogger.css:32-38`):
  - Render previous versions above the message row as muted text ending with ` (edited)`.
- **Collapse deleted** (`index.tsx:632-654`):
  - Replace a deleted row with a compact `"1 deleted message"` bar.

## Target Binary

- Build: Discord Phoenix `2.0.101989` (Windows x64)
- Analysis binary (read-only): `%LOCALAPPDATA%\Discord\phoenix-2.0.101989\Discord-original.exe`

## Observations (Verified on `Discord-original.exe`)

| Hook / Symbol | RVA | `.pdata` Bounds | Entry Prologue (12+ bytes) |
| --- | --- | --- | --- |
| `pending_delete_record` | `0x0c82_ff00` | `0x0c82_ff00..0x0c83_08e6` (`0x9e6`) | `55 41 57 41 56 41 55 41 54 56 57 53` |
| `body_colors_build` | `0x07f7_c7cd` | `0x07f7_c7cd..0x07f8_0921` (`0x4154`) | `55 41 57 41 56 41 55 41 54 56 57 53` |
| `message_row_render` | `0x0df3_1426` | `0x0df3_1426..0x0df4_01bf` (`0xed99`) | `55 41 57 41 56 41 55 41 54 56 57 53` |
| `message_content` | `0x07dc_e4ed` | `0x07dc_e4ed..0x07dd_0fb8` (`0x2acb`) | `55 41 57 41 56 41 55 41 54 56 57 53` |
| `message_header` | `0x07dd_4ebe` | `0x07dd_4ebe..0x07dd_5955` (`0xa97`) | — |
| `message_inner_layout` | `0x07e6_2255` | `0x07e6_2255..` | `55 41 56 56 57 53 48 81 ec 90 00 00 00` |
| `hover_bar_2` | `0x07e6_51b1` | `0x07e6_51b1..0x07e6_547e` (`0x2cd`) | `55 41 57 41 56 41 55 41 54 56 57 53` |
| `Div::mut` (`div_mut`) | `0x0b01_ece0` | thunk `e9 4b bd f9 ff` -> `0x0afb_aa30` | — |
| `Vec<AnyElement>::push` | `0x0ae2_e1a0` | `0x0ae2_e1a0..` | `55 56 57 53 48 83 ec 58` |

### `body_colors.build` (`0x147f7c7cd`)
- `rcx` = message pointer; `message_id` at `[rcx + 0x1f8]` (`u64`).
- `rdx` = body props pointer; `row_colors` buffer at `[rdx + 0x170]`, length `0x48` bytes
  (next field observed at `[rbx + 0x1b8]`, `0x1b8 - 0x170 = 0x48`).
- Stack arguments referenced: `[rbp + 0xb60]`, `[rbp + 0xb68]`, `[rbp + 0xb70]`, `[rbp + 0xb78]`
  (arg5..arg8).
- Primary `u32` RGBA (`0xRRGGBBAA`) color offsets read via `0x14a0a247d` / `0x14a0a9126` /
  `0x147e6fb59`: `0x04, 0x10, 0x1c, 0x20, 0x28, 0x2c, 0x38, 0x3c, 0x40`.
- Paired secondary/accent offsets: `0x0c, 0x18, 0x24, 0x30`.
- Detour saves the `0x48`-byte buffer, tints primary slots to `#f04747` and accent slots to
  `#be3535` (preserving alpha, using `0xFF` when alpha is `0`), calls the original function,
  and restores the original buffer immediately after return.

### `message_row.render` (`0x14df31426`)
- `rcx` = `sret` (`AnyElement`, 32 bytes; copied via `[rbp + 0x4310]` at `0x14df3f488`).
- `rdx` = row pointer saved to `[rbp + 0x4750]`.
- `a6` = `f32` (`movss dword ptr [rsp + 0x28], xmm1` observed at caller `0x14df14926`); detour signature must declare `a6: f32`.
- `rc_ptr = [row_ptr + 0x7e0]`, `message_id = [rc_ptr + 0x1f8]` (`0x14df31701`, `0x14df31a84`).
- Stack arguments referenced: `[rbp + 0x4890..0x48c0]` (arg5..arg11).
- Detour calls the original function, checks `holds_element(sret)`, and wraps the returned
  `AnyElement` only when `overlay` or `collapseDeleted` applies (or `inlineEdits` fallback when `rva_message_inner_layout == 0`).

### `message_content` (`0x147dce4ed..0x147dd0fb8`) & `message_header` (`0x147dd4ebe..0x147dd5955`)
- `body_colors_build` only renders local sub-elements such as `"message-edited-"`; it does **not** render the main message body or timestamp.
- `message_content` (sole caller `msg_body_wrapper` `0x148038b1b`) takes `rcx = msg_data` (`msg_id` at `[rcx + 0x568]`, observed at `0x147dce557`), `rdx = ctx_ptr`, `xmm2 = f32`, `r9d = 0`, and 10 stack args (`[rsp + 0x20]..[rsp + 0x68]`).
- `message_content` reads theme palette `u32` (`0xRRGGBBAA`, verified via `bswap edx` at `0x14cfcd060`) at `[ctx_ptr + 0xd1c]` and `[ctx_ptr + 0xd54]`.
- `message_header` (callers `0x147dd0f50`, `0x147f9eb8c`) reads `msg_id` at `[rcx + 0x568]` and timestamp `"message-time-"` color at `[ctx_ptr + 0xd38]`.
- Detour `message_content_detour` temporarily tints `[ctx_ptr + 0xd1c]`, `[ctx_ptr + 0xd38]`, and `[ctx_ptr + 0xd54]` before calling `orig`, then restores the saved `u32` values immediately after return.

### `message_inner_layout` (`0x147e62255`) & `DivInner` Child Insertion
- Called from `message_content` at `0x147dd0af2` (sole caller, 0 stack args): `rcx = sret_div`, `rdx = args_ptr`.
- `args_ptr` layout (observed at `0x147dd0a8b..0x147dd0ac9`):
  - `+0x00`: `&sret_div`
  - `+0x08`: `msg_data` (`[msg_data + 0x568]` = `msg_id`)
  - `+0x28`: `content` (`*mut Div`)
  - `+0x38`: `header` (`*mut Div` or `0`)
- `Div::child` (`0x14a0055ad`) calls `div_mut` (`0x14b01ece0` -> `0x14afbaa30`) to obtain `DivInner*`, then calls `vec_push_any` (`0x14ae2e1a0(div_inner, slot_ptr)`) to push a 32-byte `AnySlot` into `DivInner + 0xb0` (`ptr=+0xb0`, `len=+0xb8`, `cap=+0xd0`; `len` is only valid when `cap >= 2`, and `+0xb8` is inline element data when `cap < 2`).
- `message_inner_layout_detour` pushes the clickable inline-edit `Div` (using `(已編輯)` label and `KEY_ML_EDIT_HISTORY_BASE` -> `build_history_modal()`) into `DivInner + 0xb0`, then swaps it to `orig_len - 1` so it renders **below `header` (username/avatar) and above `content`**.

### `hover-bar_2` (`0x147e651b1..0x147e6547e`) & Context Menu Target
- Called from `message_content` at `0x147dd0a16` (sole caller): `rcx = sret_div`, `rdx = args_ptr` (`[args_ptr + 0x00]` = hover flag `u8*`, `[args_ptr + 0x28]` = `msg_data` with `msg_id` at `+0x568`).
- `hover_bar_detour` records `LAST_HOVERED_MSG_ID` when hovered (`*flag_ptr == 1`), and for deleted messages clears `DivInner + 0xb8` (`len = 0`, only when `cap >= 2`) and pushes a single `"Clear history"` button (`KEY_ML_HOVER_CLEAR_BASE` -> `ml-remove-history`).
- `context_menu.rs` uses `last_hovered_message_id()` to populate `ContextMenuTarget.id`, strips upstream `buttonsToRemove` (Reply/Forward/Edit/Pin/Reaction/Thread/Mark Unread in EN & zh-TW) on deleted messages, and filters `ml-toggle-style` / `ml-view-history` / `ml-remove-history` by `is_deleted` / `has_edits` / `has_history`.

## Right-click crash (Build #83, 2026-12-22)

### Observation

- Installed-client log (`%LOCALAPPDATA%\PhoenixVencord\pv-loader.log`, Build #79-#81) showed
  `[ctx] menu labels=13 kind=Message injected=3` immediately before
  `[crash-veh]` at `ntdll!LdrpDispatchUserCallTarget` (`0x7ffb0f27c051`);
  `rax` contained ASCII slices of injected MessageLogger labels
  (`0x6948206567617373` = `"ssage Hi"` from `"Clear Message History"`,
  `0x4820646574656c65` = `"eleted H"` from `"Toggle Deleted Highlight"`).
- Isolated `2.0.101989` copy (`local/phoenix-iso-test/Discord.exe`) with
  `MessageLogger` enabled reproduced the crash at `Discord.exe+0x6405314`
  (`0x640530e: call __guard_dispatch_icall_fptr`, before `0x633bf23`
  `open_context_menu`), with `mlui` counters all 0 (rendering hooks not reached).
- User confirmed disabling `MessageLogger` stops the right-click crash.

### Fix (inference based on the above; not a full MenuItem layout proof)

`crates/pv-loader/src/embedded/context_menu.rs` previously appended custom
`MenuItem`s by byte-cloning native item 0 and overwriting the closure fields
(`+0x10`, `+0x18`) and label (`+0xb0`) with a fake vtable / `SharedString`.
This is now disabled with:

```rust
const NATIVE_CONTEXT_MENU_INJECTION_ENABLED: bool = false;
```

`inject_custom_items()` still reads labels, classifies the menu, logs
`[ctx] ... injected=0 (native injection disabled)`, and filters deleted-message
buttons via `remove_deleted_message_buttons()`, but no longer mutates the native
`MenuVec` with custom items. MessageLogger rendering features (deleted colors,
inline edit history, `(已編輯)` -> HistoryModal, hover `Clear history`) remain
enabled. Side effect: MessageLogger's three right-click items (`Clear Message
Log`, `Toggle Deleted Highlight`, `Clear Message History`) and other plugins'
custom context-menu items are temporarily unavailable until a verified native
`MenuItem` constructor path is implemented.

### Verification (Build #83)

- `cargo test -p pv-loader --offline -- --test-threads=1`: **92 passed, 0 failed**.
- `cargo build --release -p pv-loader --offline`: **ok**, `target/release/pv_loader.dll`
  size `4,249,600` bytes, mtime `2026-12-22 22:33:51`, SHA-256
  `FE5AF6218C8F6F18FD43F1BB6A89277AD731A17E41DCD005A5FB10C7173D9409`;
  copied to `local/PhoenixVencord-Beta/pv_loader.dll` and
  `local/iso-bundle/pv_loader.dll`.
- Isolated live test (`local/phoenix-iso-test/Discord.exe`, `2.0.101989`,
  `MessageLogger` enabled in `local/iso-bundle/config.toml`): opened DM and
  right-clicked messages with real foreground mouse input; `local/iso-bundle/pv-loader.log`
  recorded **50 `[ctx]` entries** including `kind=Message labels=11/12`,
  all `injected=0 (native injection disabled)`, context menu rendered normally
  (`local/iso-bundle/window-build83-dm4.png`), **0 `[crash-veh]` / `[crash-panic]`**,
  process remained alive; test processes stopped by path filter under `local/`
  and `local/iso-bundle/mcp-auth-token` removed.

### Unknown / next

- Exact corrupted field inside the native `MenuItem` clone (owned fields other
  than closure/label vs. fake `Rc` vtable layout) is not proven.
- Restore custom right-click items only after locating a safe native
  `MenuItem` construction/clone API (or a GPUI-drawn custom menu).

## Implementation Files

- `crates/pv-loader/src/build.rs`: `BuildProfile` fields for `2.0.101989` (disabled/0 on `2.0.101652`).
- `crates/pv-loader/src/embedded/message_logger_ui.rs`: shared mark/config registry and native detours.
- `crates/pv-loader/src/embedded.rs`: installs `message_logger_ui::install(base)` fail-closed.
- `crates/pv-loader/src/embedded/pages.rs`: syncs `message_logger_ui` config live on toggle/choice changes.
- `crates/pv-loader/src/lib.rs`: passes `_pv_native_ui` flag to `messageLogger` and records deleted/edited marks when `native_ui` is active.
- `crates/pv-plugins/src/message_logger.rs`: drops `MESSAGE_DELETE` cleanly (no fake embed) and leaves edited content clean when `_pv_native_ui` is `true`.

## Limitations / Remaining Unverified Items

- Static disassembly + unit tests + prologue verification on `Discord-original.exe` completed.
- Full live visual verification inside an isolated Phoenix `2.0.101989` client instance (no
  `local/phoenix-iso-test/` copy was present in this workspace) still needs to be run to confirm
  exact GPUI rendering appearance and `row_colors` slot coverage on embeds/links/compact mode.
