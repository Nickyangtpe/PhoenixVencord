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

## Right-click restore and root cause resolution (Build #84, in progress)

### User decision
The temporary disable approach (`NATIVE_CONTEXT_MENU_INJECTION_ENABLED = false`) from
Build #83 is explicitly rejected by the user. The MessageLogger right-click custom items
(`Clear Message Log`, `Toggle Deleted Highlight`, `Clear Message History`) must be
retained, and the right-click crash must be properly fixed with structured planning
recorded in `TODO.md` and `HANDOFF.md`, backed by headless decompilation via `idat.exe`.

### Headless Hex-Rays Decompilation (`idat.exe` on `Discord.exe` 2.0.101989)
To eliminate guesswork, `Discord.exe` (`569,340,856` bytes, SHA-256 `EAA3A786BDE32ACBC0062DCD6EBDF0D5A328BD65F42BE3DE6152ECB546EC0FF3`)
was analyzed via headless `idat.exe` with precise `.pdata` function bounds, producing pseudocode
in `local/notes/decompiled_context_menu_cpp.c`:

1. **`transform_items_633772a` (`0x633772a..0x6337b95`) — Menu transformer & tag dispatch**:
   ```c
   v49 = item[0]; // tag
   v8 = v49 - 2;
   if (v49 < 2)
       v8 = 1;
   if (v8 != 0) {
       if (v8 != 1) {
           // separator / other tags
           goto LABEL_21;
       }
       // SUBMENU BRANCH: tag == 0 or 1
       // Binds off_15495D348 / off_15495D318 (containing submenu_thunk_64052e0)
       ...
   } else {
       // ACTION BRANCH: tag == 2 (MenuItem::Action)
       // Calls unk_153C2D4F0(props, item + 32, 496);
       // Calls sub_1460A8FC5(&closure, item + 8, arg3, arg4);
       ...
   }
   ```
   - **Root Cause of Crash**: In Build #82, when custom items were byte-cloned or injected with non-2 tags, or when the props layout was interpreted as a submenu descriptor, Discord routed the item into the Submenu branch. When the submenu builder or click dispatcher fired `submenu_thunk_64052e0`, it read `a2[1] + 40` expecting an action function pointer. Because `a2[1]` mapped to props memory holding label ASCII bytes (`"ssage Hi"`, `"eleted H"`), `RAX` loaded garbage label text, which immediately failed Windows Control Flow Guard (CFG) at `0x640530e: call __guard_dispatch_icall_fptr` -> `ntdll!LdrpDispatchUserCallTarget`.

2. **`wrap_closure_60a8fc5` (`0x60a8fc5..0x60a9037`) — Action closure wrapper**:
   ```c
   void sub_1460A8FC5(__int64 *out_closure, __int64 *in_item_closure, __int64 a3, __int64 a4) {
       __int64 rcbox = in_item_closure[1];   // item + 0x10: RcBox pointer
       __int64 vtable = in_item_closure[2];  // item + 0x18: vtable pointer
       if (*(_DWORD *)in_item_closure == 1) { // item + 0x08: slot kind
           // allocate wrapper node with native vtable 0x154925350
       } else {
           // allocate wrapper node with native vtable 0x154925320
       }
   }
   ```
   - `item + 0x08`: Slot kind (`u64`, normally 0).
   - `item + 0x10`: `RcBox` pointer holding `[strong: usize, weak: usize, key: u64]`.
   - `item + 0x18`: Pointer to 6-slot Rust trait vtable:
     `[drop_in_place, size, align, call_once, call_mut, call]`.
     - `size` = `16` (`0x10`, size of callback payload in RcBox).
     - `align` = `8`.
     - `call_once`, `call_mut`, `call` = address of `on_menu_item_click`.

3. **Control Flow Guard (CFG) Enforcement on Indirect Calls**:
   - `Discord.exe` has `IMAGE_DLLCHARACTERISTICS_GUARD_CF` (`0x4000`) enabled in PE header.
   - Native closure invocation at `0x14008f0` and `0x13d52b0` calls `[vtable + 0x28]` (slot 5) through `__guard_dispatch_icall_fptr`.
   - In previous builds, `pv_loader.dll` was compiled without CFG (`DllCharacteristics = 0x160`). Any indirect call from `Discord.exe` into `pv_loader.dll`'s `on_menu_item_click` or `no_op_drop` caused CFG violations.
   - Enabling `-C control-flow-guard=y` in `.cargo/config.toml` generates `pv_loader.dll` with `0x4160` and registers 900+ CFG functions in the PE Load Config Directory (`GuardCFFunctionTable`), causing Windows NT loader to mark `on_menu_item_click` as valid CFG call targets automatically.

4. **`drop_props_630a87b` (`0x630a87b..0x630aa3f`) — Deallocation safety rules**:
   - `item + 0xb0` (label) is a `SharedString`:
     `0x3440`: if `byte ptr [rcx] < 0x19` (e.g. static tag `0x18`), it returns immediately without decrementing reference counts or freeing memory.
   - Nested props pointers at `+56`, `+112`, `+168`, `+192`, `+216`, `+240`, `+264`, `+288`, `+312` all check `al < 0x19` or `ptr == 0`, returning immediately if zeroed.
   - Rc/Arc fields at `+408`, `+424`, `+440`, `+456`, `+464` check `if (ptr != nullptr) (*ptr)--;`, safely skipping if null.
   - Therefore, zeroing all bytes in `MenuItemProps` except `label` (`+0xb0`), inline `element_id` (`+0xc8`), and `variant` (`+0x20e`) completely prevents memory corruption or double-free crashes when the menu closes.

### Canonical `MenuItem::Action` Record Layout (544 bytes, `0x220`, Build #87)
```
+0x00: u64      = 2                    (Tag: MenuItem::Action)
+0x08: u64      = 0                    (Slot kind)
+0x10: usize    = *const MenuItemRcBox (Leaked RcBox: strong=1<<60, weak=1, key)
+0x18: usize    = *const [usize; 6]    (6-slot CFG vtable: [noop_drop, 16, 8, click, click, click])
+0x20: i64      = -2                   (props+0: None enum tag; skips sub_148BD7C08)
+0x88: u8       = 2                    (props+104: None)
+0xa8: u8       = 0xff                 (props+136: None; skips unk_1400770F0)
+0xb0: u8       = 0x18                 (SharedString static form tag)
+0xb8: *const u8= label text pointer   (Static UTF-8 bytes)
+0xc0: usize    = label length         (Length in bytes)
+0xc8: [u8; 16] = inline element ID    (byte 0: len, bytes 1..=len: ASCII id)
+0xe0: u8       = 0xff                 (props+192: None::<SharedString>)
+0xf8: u8       = 0xff                 (props+216: None::<SharedString>)
+0x110: u8      = 0xff                 (props+240: None::<SharedString>)
+0x128: u8      = 0xff                 (props+264: None::<SharedString>)
+0x140: u8      = 0xff                 (props+288: None::<SharedString>)
+0x158: u8      = 0xff                 (props+312: None::<SharedString>)
+0x178: u8      = 0xff                 (props+344: None<SubStruct>; skips sub_1401E00FB & +0x1a8 read)
+0x1f8: u64     = 0xffff_ffff_ffff_ffff (props+472..480: None<Icon> for left/right icons; 0 renders 'A')
+0x20e: u8      = 0 or 2               (Variant: 2 for danger, 0 for default)
```
All other bytes are zero-initialized via `std::ptr::write_bytes(dest, 0, item_size)` (zero uncounted borrowed pointers).

### Build #84 live test finding (`0x8d4c100` null-pointer crash when zeroing full `MenuItem`)
- First Build #84 test (`local/iso-bundle/pv-loader.log`, `pid=7280`) showed `[ctx] menu labels=12 kind=Message injected=3` followed immediately by:
  `[crash-veh] ... mod=Discord.exe rva=0x8d4c100 op=1 target=0x0` (`inc qword ptr [r8]`).
- Disassembly of `0x8d4c08a..0x8d4c21e` (called by `0x6329a67` -> `0x8d4bd06`) proved that zeroing the entire `MenuItem` struct destroyed internal `Option` niche/sentinel tags:
  - `cmp byte ptr [r13 + 0x178], 0xff` (`0x8d4c0a5`): `0xff` means `None`; zeroing set it to `0` (`Some`), causing `mov r8, [r13 + 0x1a8]; inc qword ptr [r8]` to dereference null!
  - `0xa0c6add` / `0xa0c6afa` read `props + 0x1e0` (`item + 0x200`) as disabled flag (`0` = enabled).
  - `0x8d4c1de` reads `item + 0x1f0` as an optional `Rc` pointer (skips if null).
- **Updated Synthesis Strategy (Build #85)**:
  - Clone native `vec[0]` as the base template so all internal niche/enum sentinel bytes stay valid.
  - Force `tag = 2` (`+0x00`), `slot_kind = 0` (`+0x08`), `RcBox` (`+0x10`), 6-slot CFG-enabled vtable `[noop_drop, 16, 8, click, click, click]` (`+0x18`).
  - Explicitly set safe `None` / disabled-off sentinels: `item + 0x178 = 0xff`, `item + 0x1a8..0x1b8 = 0`, `item + 0x1f0 = 0`, `item + 0x200 = 0`.
  - Write static `SharedString` (`form = 0x18`) at `+0xb0`, inline element ID at `+0xc8`, and variant byte at `+0x20e`.
- Verified `cargo test -p pv-loader --offline -- --test-threads=1` (**93 passed, 0 failed**) and `cargo build --release -p pv-loader --offline` (`4,279,808` bytes, `DllCharacteristics = 0x4160`, `GuardCFFunctionCount = 923`), synced to `local/PhoenixVencord-Beta/pv_loader.dll` and `local/iso-bundle/pv_loader.dll`.

### Build #85 live test finding & Build #86 complete `None`-sentinel synthesis (`0x344e` double-free crash)
- Build #85 (`local/iso-bundle/pv-loader.log`, `pid=22492`) confirmed `..\IDA\Discord-original.exe` is bit-identical to `local/phoenix-iso-test/Discord.exe` (`569,340,856` bytes, SHA-256 `12419bc30b7ed74ed5d02dbbf6da0a9ae6df7266c8d2153a9c93f461b2737085`).
- Build #85 crashed on right-click at `Discord.exe+0x344e` (`SharedString::drop`, `lock dec qword ptr [rax]` on `0x0`), backtrace:
  `Discord.exe+0x344e <- Discord.exe+0x8bcee11 <- Discord.exe+0x8bc0f3d <- Discord.exe+0x8bd9bcf <- Discord.exe+0x36ce8b <- Discord.exe+0x632a2a3`.
- Headless `idat.exe` decompilation of `Discord-original.exe` (with `ida_auto.plan_and_wait`, saved to `local/notes/decompiled_crash_344e.c` and `local/notes/decompiled_render_props.c`) revealed:
  - Cloning `vec[0]` copied uncounted `SharedString`/`Rc`/`Vec` pointers, causing double-free in `sub_148BCEDAC(props)` (`props = item + 0x20`) when `sub_148BD9BA2` dropped `Vec<MenuItem>`.
  - `sub_148BCEDAC` (`drop_props`) and `sub_148D4D1DC` (`render_props_8d4d1dc`) define every `None` sentinel inside `MenuItem::Action`:
    - `item + 0x20` (`props + 0`): `-2i64` (`0xffff_ffff_ffff_fffe`) -> skips `sub_148BD7C08`
    - `item + 0x88` (`props + 104`): `2u8` -> `None`
    - `item + 0xa8` (`props + 136`): `0xffu8` -> skips `unk_1400770F0`
    - `item + 0xe0`, `0xf8`, `0x110`, `0x128`, `0x140`, `0x158` (`props + 192..312`): `0xffu8` -> `None::<SharedString>`
    - `item + 0x178` (`props + 344`): `0xffu8` -> `None<SubStruct>` (skips `sub_1401E00FB` and `+0x1a8` read)
- **Build #86 Synthesis Strategy**: Zero-initialize the entire `MenuItem` buffer (`write_bytes(dest, 0, item_size)` — zero borrowed pointers), then write `tag = 2`, `slot_kind = 0`, `RcBox`, CFG-enabled 6-slot vtable, all exact `None` sentinels above, static `SharedString` (`+0xb0`), inline `element_id` (`+0xc8`), and `variant` (`+0x20e`).
- Verified `cargo test -p pv-loader --offline -- --test-threads=1` (**93 passed, 0 failed**) and `cargo build --release -p pv-loader --offline` (`4,279,808` bytes), synced to `local/PhoenixVencord-Beta/pv_loader.dll` and `local/iso-bundle/pv_loader.dll`.

### Build #87 icon sentinel fix (`item + 0x1f8..+0x200 = 0xFFFF`)
- In Build #86, injected menu items rendered a placeholder `'A'` glyph on both the left and right edges because `item + 0x1f8..+0x200` (`props + 472..480`) were zeroed to `0`.
- Headless `idat.exe` decompilation of `sub_14A9FBAE0` (`local/notes/decompiled_a9fbae0.c`, called by `sub_148D4D1DC`) showed:
  - `item + 0x1f8` (`u16`, `WORD1(v45)` -> `v17` -> `HIWORD(v85)` -> `v130`), `item + 0x1fa` (`u32`, `HIDWORD(v45)` -> `HIDWORD(v130)`), and `item + 0x1fe` (`u16`, `LOWORD(v46)` -> `v79`) default to `-1` (`0xFFFF` / `0xFFFF_FFFF`).
  - `0` is a valid `Icon` index (rendered as `'A'`), whereas `0xFFFF` means `None`.
- **Fix (Build #87)**: Set `*(dest.add(0x1f8) as *mut u64) = u64::MAX;` (`0xFFFF` for all icon slots in `+0x1f8..+0x200`) and asserted it in `synthesized_menu_action_item_layout_valid`.
- **Verified**: `cargo test -p pv-loader --offline -- --test-threads=1` (**93 passed, 0 failed**), `cargo build --release -p pv-loader --offline` (`4,279,808` bytes), synced to `local/PhoenixVencord-Beta/pv_loader.dll` and `local/iso-bundle/pv_loader.dll`, and confirmed in the isolated client screenshot that both `'A'` glyphs are gone with 0 `[crash-veh]` entries.

### Build #88 native left-side `Icon` mapping (`off_160565890`, 713-entry table)
- Extracted the 713-entry Discord Phoenix `2.0.101989` icon table from `off_160565890` (`RVA 0x20565890` -> `0x1803ddb0`, slice `0x15802fee0`, stride 80 bytes): index `0` is `'A'` (confirming why zeroing `item + 0x1f8` rendered `'A'`).
- Added `icon_index_for_menu_item(&str) -> u16` in `crates/pv-loader/src/embedded/context_menu.rs`:
  - `"ml-toggle-style"` -> `287` (`Eye`)
  - `"ml-view-history"` -> `449` (`PaperClock`)
  - `"ml-remove-history"` -> `138` (`ClockX`)
  - `"vc-ml-clear-channel"` -> `648` (`Trash`)
  - default `_` -> `0xFFFF` (`None`)
- `item + 0x1fa` (`u32`) and `item + 0x1fe` (`u16` right icon) remain `0xFFFF_FFFF` / `0xFFFF` (`None`).
- Verified `cargo test -p pv-loader --offline -- --test-threads=1` (**93 passed, 0 failed**) and `cargo build --release -p pv-loader --offline` (`4,280,320` bytes), synced to `local/PhoenixVencord-Beta/pv_loader.dll` and `local/iso-bundle/pv_loader.dll`.
- Live isolated verification (`local/iso-bundle/pv-loader.log` + user screenshot confirmation): `[ctx] menu labels=12 kind=Message injected=3`, **0 `[crash-veh]`** entries. All three items render native left-side icons (`Eye`, `PaperClock`, red danger `ClockX`) aligned with native Discord menu items (`複製訊息 ID`), with zero right-side placeholders.
- Remaining: verify clicking each of the 3 items triggers the expected action & `HistoryModal`.

### 歷史安裝版崩潰紀錄分析（`%LOCALAPPDATA%\PhoenixVencord\pv-loader.log`，2026-12-23）
- 最新兩次啟動（`pid=13608`, `pid=17812`, Build #88 `4,280,320` bytes）日誌尾端**沒有 `[crash-veh]`**，但在開啟設定前即被重啟/退出；`pid=13608` 存活至 `tick=1525`（`ws=793MB private=252MB mlui=[rows=1136 body=1136]`），且 `[ctx] menu labels=12 kind=Message injected=3` 正常運作。
- 較早的 8 筆 `[crash-veh]`（`pid=4624/22040/12448/25604/4216/9808/28264/23548`）**全部**落在同一條 `ntdll` CFG 檢查指令 `0x7ffb0f27c051`（`code=0xc0000005`）：
  - `stk=[+0x0:Discord-original.exe+0x6405314 +0x50:Discord-original.exe+0x632b612 +0x80:Discord-original.exe+0x6329af1]`
  - 反組譯確認 `0x640530e` (`submenu_thunk_64052e0`) 與 `0x632b60c` (`sub_14632B5DA`) 都是透過 `__guard_dispatch_icall_fptr`（`0x1aec11a0`）間接呼叫 context menu 項目的 `[vtable + 0x28]`（slot 5）。
  - 該批崩潰發生於 Build #85（無 CFG 的 `pv_loader.dll`）與 Build #83（`injected=0`，疑似其他 submenu item 觸發）。
  - `pid=23548` 最後一行剛好是 `[emb] sidebar row clicked: page=Some(Plugins) slot=2`，但呼叫堆疊仍在 `0x6405314 -> 0x632b612 -> 0x6329af1`（context menu）。
- **待釐清**：`pid=17812` 開啟設定閃退時未產生 `[crash-veh]`（也沒有 Windows Event Log `Id=1000`），表示可能是 **CFG fail-fast (`0xc0000409`)、stack overflow、或 unhandled panic/terminate**，或尚未經過 VEH。

### 開啟設定閃退調查（Build #88，2026-12-23 進行中）

**觀察**
- 隔離複本測試（PID `2844`，`local/iso-bundle/pv-loader.log`，Build #88 DLL 已啟用 CFG）：4 個 settings hooks 安裝成功（`sidebar 0x176225`、`settings_section 0x140dcd`、`developer_render 0x77c5729`、`settings_title 0xa0a0d46`），日誌到 `[mem] pid=2844 tick=25 ...`、`gateway_frame #22 t=MESSAGE_DELETE` 後結束；**0 筆 `[emb]`、0 筆 `[crash-veh]`、0 筆 `[crash-panic]`**，Windows Application Event Log 無 `Discord.exe Id=1000`。使用者手動點擊設定確認復現。
- 安裝版日誌中成功的 `[emb] on_list_call` / `[emb] sidebar extended` / `[emb] developer_render entered` 全都早於 Build #86；Build #86–#88 之後沒有成功記錄。
- `git log`：`-C control-flow-guard=y` 於 commit `bfc5876`（Build #86）加入；Build #85→#88 之間唯一影響 settings 路徑的變更即此旗標。
- CFG 行為實驗（`rustc 1.100.0 -C control-flow-guard=y`，`local/tmp/cfgtest`）：從 CFG 插樁程式碼間接呼叫無效位址（`0x12345678`）→ 行程以 `0xC0000409` 結束（`__fastfail`，VEH 不執行）；間接呼叫 `VirtualAlloc(PAGE_EXECUTE_READWRITE)` 頁面成功（RWX 頁面預設為有效 CFG 目標；`VirtualProtect` 的 `0x40000000` 為 `PAGE_TARGETS_NO_UPDATE`，不等於 invalidate）。
- 以 dbghelp（`local/tools/enum_syms.py`，PDB 副本 `local/tmp/pvsym/pv_loader.pdb`）列舉 3650 個符號；`local/tools/check_cfg_membership.py` 檢查 `local/iso-bundle/pv_loader.dll`：`GuardFlags=0x10017500`、`GuardCFFunctionCount=923`（stride 5）；`forward::<PAGE,SLOT>` 27/27 在 CFG table、`on_menu_item_click`（rva `0xc0520`）在 CFG table；`abi_log`（rva `0x93fb0`）不在（僅直接呼叫）；225 個函式引用 CFG dispatch/check slot。
- 既有 `ui_accesskit` detour 以 VirtualAlloc trampoline 執行 `orig(window, req, cx)`，在 Build #88 日誌中 `[ak] update #1..#36` 正常，代表 VirtualAlloc trampoline 本身通過 CFG。

**推論（尚未驗證）**
- 最可能原因：Build #86 啟用 `-C control-flow-guard=y` 後，settings 渲染路徑某個 CFG 插樁間接呼叫的目標不在 process CFG bitmap 中，觸發 `__fastfail(0xC0000409)`；因此 VEH 不執行、200ms `abi_log` flush 來不及、外部也無崩潰事件。
- 待檢查的呼叫目標：settings hooks 內部（`on_section_enter/post`、`on_developer_enter/post`、`on_list_call`、`settings_title_detour`）的間接呼叫，以及 `abi_log`/`format!`/std 路徑的中間接呼叫。`forward::<N,M>` 與 `on_menu_item_click` 已證實在 CFG table。
- 較不可能：單純 access violation（VEH 會同步寫 `[crash-veh]`）；VirtualAlloc stub/trampoline 缺少 CFG 註冊（預設有效且 accesskit 正常）。

**未知 / 下一步**
- `on_section_enter/post`、`on_developer_enter/post`、`on_list_call`、`settings_title_detour` 的符號位址/CFG table 成員身分尚未取得（簡單子字串列舉未命中）。
- 下一步：將 `[emb]` 的 `abi_log` 改為同步寫入+flush，於 settings 入口函式加同步日誌，在隔離複本重現以取得 fastfail 前最後到達點；必要時做無 CFG 對照 build 確認，再以 `SetProcessValidCallTargets` 或改寫呼叫方式保留 context menu 所需 CFG。

### 開啟設定閃退根因定位與修復（Build #89，2026-12-23 完成）

**觀察**
- 外部 watcher 加入 dbghelp `StackWalk64`（`SymSetOptions(SYMOPT_DEFERRED_LOADS|SYMOPT_UNDNAME|SYMOPT_LOAD_LINES)`、`SymInitialize(h_process, null, TRUE)`、`StackWalk64`/`SymFunctionTableAccess64`/`SymGetModuleBase64`，結束時 `SymCleanup`）後，隔離 client（PID `29520`，Build #88 CFG DLL）`Ctrl+,` 取得：
  `[crash-watch] second-chance pid=29520 tid=19676 code=0xc0000409 flags=0x1 addr=ntdll.dll+0x127670 (0x7ffb0f137670) params=[0xa] ... bt=[#0 ntdll.dll+0x127670 RtlRaiseNoncontinuableException+0x2a0 | #1 ntdll.dll+0x14bd4d | #2 ntdll.dll+0x127488 | #3 pv_loader.dll+0xd3011 | ...]`
- 靜態分析 `target/release/pv_loader.dll`（Build #88，`4,280,320` bytes）：
  - `.pdata` 函式 `0x0d1b90..0x0d32fb` 內含字串參照 `[emb] sidebar list rejected...`、`[emb] sidebar client_vt validation failed...`、`[emb] sidebar extended...`，確認為 `sidebar::extend_sidebar_list`（PDB 最近公開符號 `section::install` 只是因為該函式沒有公開符號而誤導）。
  - `0xd3011` 是 `0xd300b: call qword ptr [rip + 0x17560f]` 的下一條指令；`0xd300b` 目標位址 `0xd3011 + 0x17560f = 0x248620`，即 `__guard_dispatch_icall_fptr`。
  - 呼叫前序列（`0xd2fd7..0xd3011`）：
    - `mov ecx, [0x3ff980]`、`lea rax, [0x255698]`（`PROFILE_101652`）、`jne` / `mov rax, [0x3ff978]` 取得 `build::current()` profile；
    - `0xd2fef: mov rax, qword ptr [rax + 0x2f0]` 載入 `BuildProfile.rva_clone_weak`（2.0.101989 為 `0x0b8f97a0`；`0x255988 = PROFILE_101652 + 0x2f0` 的值為 `0x0a8d8bd0`）；
    - `0xd2ff6: add rax, qword ptr [rbp + 0x1550]`（`0xd1bf2` 寫入的 Discord module base）；
    - `lea rcx, [rbp + 0x1228]`（out）、`mov rdx, r15`（donor + `0x38`）→ 呼叫 `clone_weak(out, donor+0x38)`。
  - 追蹤源碼確認此即 `sidebar.rs::clone_captures` 的 `clone_weak` 間接呼叫（`CloneWeakFn` 由 `base + build::current().rva_clone_weak` transmute）。
- `Discord.exe` 2.0.101989（`local/phoenix-iso-test/Discord.exe`，`569,340,856` bytes，SHA-256 `12419bc30b7ed74ed5d02dbbf6da0a9ae6df7266c8d2153a9c93f461b2737085`）Load Config：
  - `GuardFlags=0x10500`、`GuardCFFunctionTable` RVA `0x1adf5abc`、`GuardCFFunctionCount=208308`；stride = `4 + ((GuardFlags >> 28) & 0xF) = 4`。表內 208,304/208,308 項為 16-byte 對齊。
  - `0x0b8f97a0`（`rva_clone_weak`）**不在** `GuardCFFunctionTable` 內（前後最近項 `0xb8ef2e0`、`0xb94feb0`）；`0x209331`（`rva_row_builder`）、`0x25f600`（`rva_grow_list`）、`0x0cfd50a0`（`rva_div`）等多個 pv_loader 以函式指標呼叫的 Discord 內部 RVA 也都不在表內（Discord 本身只用直接呼叫，linker 未列入 GFIDS address-taken table）。
- 對照實驗（`local/tmp/cfgdll`，`rustc 1.100.0`）：以 `-C control-flow-guard=y` 編譯的 host 透過函式指標呼叫**未啟用 CFG** 的 DLL 匯出函式 `plugin_fn(35)` 成功回傳 `result=42`（`exit=0`）。Windows CFG 在一般（非 strict）模式會把未插樁模組視為有效呼叫目標；Build #86 加 CFG 的理由（宣稱 pv_loader 回呼需要 CFG）未經實測，Build #84/#85 崩潰實際是 `MenuItem` layout/refcount 問題。

**修復**
- 刪除 `.cargo/config.toml`（移除 Build #86 `bfc5876` 加入的全域 `-C control-flow-guard=y`）。
- `cargo build --release --offline` 重建全部 workspace；`target/release/pv_loader.dll` 變成 `DllCharacteristics=0x160`、`GuardFlags=0x100`、`GuardCFFunctionCount=0`、`4,270,080` bytes，不再對 Discord 內部函式做 CFG dispatch 檢查。
- 同步 `local/PhoenixVencord-Beta/`（`pv_loader.dll`、`pv_loader.pdb`、`pv-inject.exe`、`pv-launcher.exe`、`PhoenixVencord.exe`、`pv-proxy.exe`）與 `local/iso-bundle/`（`pv_loader.dll`、`pv_loader.pdb`、`pv-inject.exe`）。

**Build #89 隔離實測（PID `29060`，`local/iso-bundle/pv-loader.log`）**
- `local/tools/launch_iso.ps1` 啟動後送 `Ctrl+,`：行程持續存活（`Responding=True`），日誌出現
  `[emb] on_list_call: list=0x... cap=Some(32) ptr=Some(...) len=Some(30)`、
  `[emb] sidebar extended: client_rows=19 donor_icon=659 new_len=Some(40)`；
  截圖 `local/iso-bundle/window-build89-settings.png` 顯示設定視窗正常開啟；無 `[crash-watch]` 例外、無 `[crash-veh]`。
- 右鍵訊息：日誌 `[ctx] menu labels=14 kind=Message injected=3`；截圖 `local/iso-bundle/window-build89-ctx-scroll.png` 顯示三個自訂項目（`Toggle Deleted Highlight`/`View Edit History`/`Clear Message History`）與原生左側圖示；點擊 `Toggle Deleted Highlight` 後選單關閉、訊息列背景樣式切換（`window-build89-click.png`），行程仍存活、無崩潰，證明 Discord 對非 CFG `pv_loader.dll` 回呼的間接呼叫可正常通過。

**結論 / 推論**
- 開啟設定閃退的根因是 Build #86 的 `-C control-flow-guard=y` 讓 pv_loader 內所有 Rust 函式指標呼叫改走 CFG dispatch；第一個被觸發的是開啟設定擴充 sidebar 時的 `clone_captures` → `Discord.exe+0x0b8f97a0`（未列入 Discord GFIDS），因此 `FAST_FAIL_GUARD_ICALL_CHECK_FAILURE`，且在 200ms `abi_log` flush 前排隊的 `[emb]` 日誌全部遺失。
- 移除全域 CFG flag 後，pv_loader 的 Rust 內部與 Discord 目標函式指標呼叫回到一般 `call`（Windows 仍保護 Discord 自身 CFG 檢查）；Discord 呼叫未插樁 pv_loader 回呼也由 loader 預設有效規則通過。若未來要重新開啟 CFG，必須先以 `SetProcessValidCallTargets` 標記所有被 pv_loader 間接呼叫的 Discord 內部 RVA（含 `clone_weak 0x0b8f97a0`、`row_builder 0x209331`、`grow_list 0x25f600`、Builders 等），否則設定路徑會再次 fastfail。
- 仍未驗證：`View Edit History` / `Clear Message History` 的實際功能與 `HistoryModal` 點擊（列於 TODO）。

### Resolution Plan (Completed — Builds #84–#87)
1. [x] Configure `.cargo/config.toml` to enforce `-C control-flow-guard=y` on Windows targets (`DllCharacteristics = 0x4160`, `GuardCFFunctionCount = 923`).
2. [x] In `crates/pv-loader/src/embedded/context_menu.rs`:
   - Re-enable `NATIVE_CONTEXT_MENU_INJECTION_ENABLED = true`.
   - Update `menu_item_vtable()` to `[noop_drop, 16, 8, on_click, on_click, on_click]`.
   - Zero-initialize the `MenuItem` buffer and write all verified `None` sentinels (`+0x20 = -2i64`, `+0x88 = 2`, `+0xa8/+0xe0/+0xf8/+0x110/+0x128/+0x140/+0x158/+0x178 = 0xff`, `+0x1f8..+0x200 = u64::MAX`).
3. [x] Run offline unit tests (`cargo test -p pv-loader --offline -- --test-threads=1`: **93 passed, 0 failed**) and release build (`4,279,808` bytes), synced to `local/PhoenixVencord-Beta/` and `local/iso-bundle/`.
4. [x] Live verification in isolated client (`local/phoenix-iso-test/Discord.exe` `2.0.101989`): `[ctx] menu labels=12 kind=Message injected=3`, 0 `[crash-veh]`, placeholder `'A'` glyphs removed in Build #87.

## Build #92–#94 逆向驗證與修復（2026-12-23）

### 目標與背景
本輪針對以下 live 觀察到的問題進行靜態逆向（`IDA/Discord-original.exe`，`2.0.101989`，`569,340,856` bytes，SHA-256 `12419bc30b7ed74ed5d02dbbf6da0a9ae6df7266c8d2153a9c93f461b2737085`）與程式碼修正：
1. `View Edit History` 全視窗嵌入式 modal 必須開啟設定頁面才會出現。
2. Cozy 模式下 `inline_edits` 仍顯示在訊息下方，且 `(已編輯)` 需獨立可點擊。
3. 刪除訊息右鍵選單仍殘留「轉發」與快速表情／子選單 widget，且非本地動作過濾必須只套用於刪除訊息（與編輯訊息分開）。
4. 刪除訊息文字要求細體、紅字（`#f04747`）／灰字（`#80848e`）。
5. 驗證 Cozy 訊息列呼叫鏈、`MESSAGE_EDITED` 與 `open_context_menu` 呼叫點。

### 觀察（靜態逆向與 live log 證據）

#### 1. `window_chrome_render` (`0x08da_49ed`) 取代 `layer_host_render` (`0x08ad_54a7`)
- **Live log 證據**：`layer_host_render`（`0x08ad_54a7`）在聊天視窗點擊 `ml-view-history` 時未觸發；`[overlay] layer_host_render #1` 僅在開啟 Settings 後才出現。
- **靜態驗證（`IDA/Discord-original.exe`）**：
  - `.pdata` 函式邊界：`0x08da49ed..0x08da55a1`。
  - 64-byte 簽章在 `.text` **唯一命中** `['0x8da49ed']`：
    `55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec a8 04 00 00 48 8d ac 24 80 00 00 00 48 c7 85 20 04 00 00 fe ff ff ff 4c 89 ce 4c 89 c3 49 89 d5 48 89 cf 48 81 c2 d8 02 00 00 4c 8d bd f0 01 00 00`
  - 唯一直接呼叫點：`0x068d4fbd`（位於 `0x068d4f30..0x068d5031`）。
  - 唯一 `ret`：`0x148da5502`（`mov rax, rdi; ... ret`）。
  - 呼叫端緊接著呼叫 `0x143865ae0`（兩條 `movups` 複製 `0x20` bytes），確認 `sret` 回傳契約為 `0x20`-byte `AnyElement`（`rcx = sret`, `rdx = self`, `r8 = window`, `r9 = cx`）。

#### 2. `hover_bar_container_2` (`0x07dd_6d1f`) 按鈕顯示 flag（`local/notes/decompiled_hover_btns.c`）
- 以 headless `idat.exe` + `local/ida/discord-2.0.101989.i64` 反編譯 10 個 helper：
  - `a1 + 49`：快速表情列（`0` 隱藏，Build #92 前漏清）。
  - `a1 + 100` (`0x147E659AA`)：Add Reaction（`== 1` 顯示）。
  - `a1 + 101` (`0x147E65ADD`)：Edit（`== 1` 顯示）。
  - `a1 + 102` (`0x147E65C02`)：Reply（`== 1` 顯示）。
  - `a1 + 105` (`0x147E65D42`)：Forward（`== 1` 顯示）。
  - `a1 + 50`  (`0x147E65E82`)：Create Thread（`== 1` 顯示）。
  - `a1 + 51`  (`0x147E65FA8`)：View Thread（`== 1` 顯示）。
  - `a1 + 129` (`0x147E660CE`)：Mark/Unmark as Official（`== 1` 顯示）。
  - `a1 + 137` (`0x147E7532C`)：Publish/Published（**`!= 2` 顯示**；必須寫入 `2` 才能隱藏，原先誤設 `0`）。
  - `a1 + 52`  (`0x147E662A0`)：Delete（icon `648` Trash，`== 1` 顯示）。
  - `a1 + 53`  (`0x147E663C5`)：More（icon `423`，`== 1` 顯示）。

#### 3. Cozy 訊息列呼叫鏈、`MESSAGE_EDITED` 與 `font_weight` 掃描
- **Live log 證據**：Cozy 模式下 `message_content #`: `0`、`inner_layout #`: `0`，但 `body_colors #`: `35`、`row_render #`: `35`、`hover_bar_container #`: `70`、`rendered inline edit history`: `70`。
- **`body_colors_build` (`0x07f7_c7cd..0x07f8_0921`)**：
  - 唯一直接呼叫點：`0x07ddb8b2`（wrapper `0x07ddb84a` → `0x07f88a96`，上層呼叫點為 `0x0645dc6a` 與轉傳 thunk `0x064bf2af`）；`.rdata` 中無直接 qword 指標引用。
  - 內部於 `0x147f8064b` 呼叫 `hover_bar_wrapper`（`0x07ddb7d8` → `0x07dd6d1f` `hover_bar_container`），並於 `0x147f7f62d` 呼叫 `author-avatar`（`0x147e6de7c`）。
- **`MESSAGE_EDITED`（`0x1571551ca`）**：
  - 唯一 RIP xref 在 `0x07f3633e`（函式 `0x07f35c6d..0x07f36679`）。
  - 呼叫鏈：`0x07f35c6d` ← `0x07f30510` / `0x07f30b96`（`useMessageConversation`）← `0x07f350ce` / `0x064593f5` ← `0x05f9112c`（`0x0656ec40` 無直接 `call rel32`）。
- **`font_weight` 浮點常數掃描**：
  - 在 `body_colors_build`（`0x07f7_c7cd..0x07f8_0921`）與 `0x07f30b96..0x07f33575` 內，皆**未**出現寫死的 `300.0` (`0x43960000`)、`400.0` (`0x43c80000`)、`500.0` (`0x43fa0000`)、`600.0` (`0x44160000`)、`700.0` (`0x442f0000`) 常數。
- **字串交叉參照限制**：
  - `.rdata` 中的 `"message-content"`（`0x15495f3ae`）、`"message-header"`（`0x15490c47e`）、`"selectable-text"`（`0x15478ec61`）、`"message-edited"`（`0x157156ea0`）在 `.text` 皆無單一 `lea reg, [rip + disp32]` xref（推測透過 Rust `ptr+len` 常數表或內聯資料結構存取）。

#### 4. `open_context_menu` (`0x0633_bf23`) 呼叫點與刪除選單實測
- `.text` 共有 3 個直接 `call rel32` 呼叫點：`0x0600bbd6`、`0x06405329`、`0x0643aaea`（後兩者為閉包 trampoline，經 indirect call 解出 `MenuVec` 後轉呼叫 `0x14633bf23`）。
- 刪除訊息過濾後 live 診斷輸出：
  `[ctx] deleted menu pre=19 kept=["#0:t1:", "#1:t4:", "#2:t2:轉發", "#3:t4:", "#4:t2:複製文字", "#5:t1:", "#6:t1:", "#7:t2:複製訊息連結", "#8:t2:分享連結", "#9:t2:語音訊息", "#10:t4:", "#11:t4:", "#12:t2:複製訊息 ID"]`
  - 發現 `context_menu.rs` 原本僅比對 `\u{8f49}\u{5bc4}`（「轉寄」），漏掉 Discord 實際字串 `\u{8f49}\u{767c}`（「轉發」）。
  - `#0:t1:`、`#5:t1:`、`#6:t1:` 為無 `+0xb0` label 的 tag-1 widget（快速表情列／自訂子選單）。

### 已實作修改（Builds #92–#94）
1. `crates/pv-loader/src/build.rs`、`crates/pv-loader/src/embedded/overlay_host.rs`：改 hook `window_chrome_render` (`0x08da_49ed`) 作為全視窗 modal overlay 掛載點。
2. `crates/pv-loader/src/embedded/context_menu.rs`：
   - 非本地按鈕過濾僅套用於 `is_deleted`（編輯過的訊息保留正常右鍵動作）。
   - 補齊 `"\u{8f49}\u{767c}"`（「轉發」）至 `classify_menu` 與 `is_non_local_message_button`。
   - `remove_non_local_message_buttons` 一併移除 `tag == 1` 項目，並收斂首尾與連續的 `tag == 4` separator。
3. `crates/pv-loader/src/embedded/style.rs`、`crates/pv-loader/src/embedded/message_logger_ui.rs`：
   - `HOVER_BAR_HIDE_FLAGS` 補上 `49 -> 0`、修正 `137 -> 2`。
   - 新增 `WEIGHT_LIGHT = 300.0`，於刪除訊息（text/gray 模式）的 `wrap_row_element` 與 `build_inline_edits_column` 套用 `font_weight = Some(style::WEIGHT_LIGHT)`，並讓 `needs_wrap` 涵蓋所有 `mark.deleted`。
   - 將 `inline_edits` 移至 `orig_elem` 上方，並將 `KEY_ML_EDIT_HISTORY_BASE` 點擊區域獨立掛在 `(已編輯)` 標籤 div 上。

### 驗證狀態與未知項目
- **已驗證**：
  - `cargo test -p pv-loader --offline -- --test-threads=1`：`94 passed; 0 failed`。
  - `cargo build --release --offline -p pv-loader -p pv-inject`：成功（僅既有 `switch_row_len` dead_code warning），已同步 `local/PhoenixVencord-Beta/` 與 `local/iso-bundle/`（`pv_loader.dll` `4,309,504` bytes、`pv-inject.exe` `364,032` bytes）。
- **未知／待 live 驗證**：
  - Build #94 中 `window_chrome_render` 在聊天視窗直接點擊 `View Edit History` 是否無需開 Settings 即彈出全視窗 modal。
  - 外層 `Div` 的 `StyleRefinement::FONT_WEIGHT`（`0x30`）是否穿透至 Discord 原生文字子節點（若未穿透需再找原生文字樣式建構點）。
  - Cozy 模式下原生可選取文字元件（「選白」）的精確建構與 `Selectable` 機制。
  - `open_context_menu` 第一次右鍵缺選項與啟動時需手動切換開關（日誌已有 `synced startup config (messageLogger enabled=true)`）。

### 可重現工具與指令
- 有界靜態分析：Python `mmap` + `capstone` 掃描 `IDA/Discord-original.exe`（禁止線性反組譯整段 `.text`）。
- 函式反編譯：`%APPDATA%\Hex-Rays\IDA Pro\idat.exe -A -S<script.py> local/ida/discord-2.0.101989.i64`（結果輸出至 `local/notes/`）。

## Build #95 調色盤修正與 `cozy_append_body` 逆向（2026-12-23）

### 觀察（靜態逆向與程式碼狀態）
1. **刪除文字調色盤（Build #95）**：
   - `crates/pv-loader/src/embedded/message_logger_ui.rs` 將刪除文字顏色自 `#f04747` / `#be3535` 調整為更深且帶灰調的 `#b55656`（`DELETED_TEXT_RGB`）與 `#944343`（`DELETED_ACCENT_RGB`）。
2. **`cozy_append_body` (`0x07ebe770..0x07ebea32`, size `0x2c2`)**：
   - `.pdata` 邊界 `0x07ebe770..0x07ebea32`，64-byte prologue 簽章 `.text` 唯一命中 `['0x7ebe770']`：
     `55 41 57 41 56 41 55 41 54 56 57 53 48 81 ec e8 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 60 fe ...`
   - 呼叫端為 `body_colors_build` (`0x07f7_c7cd`) 內的 `0x147f7f7d3`（Cozy 首則訊息：先透過 `0x147e4081f` 建立 Cozy header、以 `0x14a0055ad` `Div::child` 放入 `[rbp+0x150]` 的 `Div`，再將該 `*mut DivWrapper` 傳入 `rdx`）與 `0x147f7f8ad`（Cozy 群組無頭訊息）。
   - 參數契約：`rcx = *const CozyAppendArgs`（`[rcx + 0x00] = msg_ptr`，來自 `body_colors_build` 的 `r13`），`rdx = *mut DivWrapper`（此時已含 Cozy header 子節點）。
   - 函式內部依序呼叫 `0x14e6f0152`（`[rcx+0x68]`）、`0x147e68c83`、`0x147e698ae`、`0x147e68cfc`（訊息主體）、`0x14e6f0152`（embeds）、`0x148182a0d` / `0x14e6f0152`，回傳 `col_div`。
3. **`open_context_menu` 呼叫端與 `try_lock()` 風險**：
   - 3 個直接呼叫點（`0x14600bbd6`、`0x146405329`、`0x14643aaea`）皆傳入 `rdx = *mut MenuVec` 與 `r8/r9` 閉包（後兩者取自 `[rdx+0x10]` / `[rdx+0x18]`）。
   - `crates/pv-loader/src/embedded/context_menu.rs:458` 與 `crates/pv-loader/src/lib.rs:1438, 1650` 使用 `host_state().try_lock()`，在鎖競爭時分別會 fallback 為 `p.meta().required`（`messageLogger` 為 `false`）、略過 `PendingDelete` 抑制或略過 Gateway 訊息記錄。
4. **`SelectableText` / `InteractiveText` 與 `font_weight`**：
   - `.rdata` 定位 `SelectableText`（`0x157546534`，vtable `0x157e5e228` / `0x157e5e230`，`drop_in_place` `0x14b25d9e0`）與 `InteractiveText`（`0x157547f4d`），但 `.text` 無直接 `lea [rip+disp32]` 引用該 vtable（透過 `ViewElement<SelectableText>` 封裝建構）；`0x147e68cfc` 內無寫死 `+0x30` `font_weight`。

### 推論與下一步
- **推論**：Hook `cozy_append_body` (`0x07ebe770`) 並在呼叫 `orig` **之前**透過 `div_mut(col_div)` + `vec_push_any` 插入 `inline_edits`，可精準將編輯歷史置於 Cozy header 下方、訊息主體上方。
- **待驗證**：消除 `context_menu.rs:458` 與 `lib.rs:1438, 1650` 的 `try_lock()` 靜默降級、解決未先 hover 時的第一次右鍵 `msg_id` 解析、追蹤 `ViewElement<SelectableText>` 建構點與刪除文字細體繼承。

## Implementation Files

- `.cargo/config.toml`（已於 Build #89 移除）: 原本在 Build #86 啟用 `-C control-flow-guard=y`，造成 pv_loader 對 Discord 內部非 GFIDS 函式的間接呼叫 fastfail；已刪除。
- `crates/pv-loader/src/build.rs`: `BuildProfile` fields for `2.0.101989` (disabled/0 on `2.0.101652`).
- `crates/pv-loader/src/embedded/context_menu.rs`: canonical `MenuItem::Action` synthesis, CFG vtable, `None` & `0xFFFF` icon sentinels, and layout unit test.
- `crates/pv-loader/src/embedded/message_logger_ui.rs`: shared mark/config registry and native detours.
- `crates/pv-loader/src/embedded.rs`: installs `message_logger_ui::install(base)` fail-closed.
- `crates/pv-loader/src/embedded/pages/`: syncs `message_logger_ui` config live on toggle/choice changes.
- `crates/pv-loader/src/lib.rs`: passes `_pv_native_ui` flag to `messageLogger` and records deleted/edited marks when `native_ui` is active.
- `crates/pv-plugins/src/message_logger.rs`: drops `MESSAGE_DELETE` cleanly (no fake embed) and leaves edited content clean when `_pv_native_ui` is `true`.

## Limitations / Remaining Unverified Items

- Isolated client right-click menu rendering verified in Builds #86–#89 with **0 crashes** and clean layout (no `'A'` glyphs); settings opening verified in Build #89.
- Optional parity polish: confirm click actions for `View Edit History` and `Clear Message History` and `HistoryModal` interaction (left-side icon mapping done in Build #88).
- Full live visual verification of `row_colors` slot coverage on embeds/links/compact mode and `HistoryModal` click interaction.
