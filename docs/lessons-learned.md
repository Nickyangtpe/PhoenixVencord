# Lessons Learned — Discord Phoenix Reverse Engineering & Modding

This document captures hard-won lessons from building and debugging PhoenixVencord on Discord Phoenix `2.0.101989` (Rust + GPUI). Keep entries factual, tied to real bugs/builds, and update whenever a major root cause is solved.

## 1. Use `idat.exe` + Hex-Rays Pseudocode Early, Reuse `.i64`
- Do **not** guess struct layouts, enum `None` sentinels, or vtable slots from raw disassembly alone.
- Keep `local/ida/discord-2.0.101989.i64` on disk and **omit `-c`** on subsequent `idat.exe` runs so IDA opens the existing database quickly instead of re-analyzing the 569 MB binary.
- Always call `ida_auto.plan_and_wait(ea_start, ea_end)` inside headless scripts before `ida_hexrays.decompile(ea)`, and write output to `local/notes/*.c`.

## 2. Never Mutate Opaque Return Values Without Verifying Layout
- **Failure (Build #90)**: `hover_bar_container_detour` (`0x07dd_6d1f`) treated `orig(a1, a2, a3)`'s return value as a bare `Div*` and called `div_mut`. It corrupted `rax` and crashed at `Discord-original.exe+0xac9d104` (`0xc0000005` / `0xc000041d`) right after `MESSAGE_DELETE`.
- **Rule**: When a UI builder takes a state struct with boolean flags (like `hover_bar_container_2`'s `a1 + 50/51/52/53/100/101/102/105/129/137`), save/zero/restore those **input flags** before/after `orig(...)` instead of mutating an unverified return value.

## 3. Compact Mode vs. Cozy Mode Code Paths
- **Failure (Build #90)**: `message_inner_layout` (`0x07e6_2255`) and `hover_bar_2` (`0x07e6_51b1`) contain strings like `message-compact-contents` / `message-compact-header`. They **never execute** in default Cozy mode.
- **Symptom**: `LAST_HOVERED_MSG_ID` stayed `0` (`hovered=0`, `target_id=None`) and inline edit history stayed at `0` renders.
- **Fix**: Always add lightweight hit counters (`hit <= 5`) on newly hooked UI functions and verify they actually fire in the target display mode. The real Cozy hover bar builder is `hover_bar_container_2` (`0x07dd_6d1f`, `msg_id` at `a1 + 0x58`).

## 4. `row_colors` Layout Must Be Dumped From Live Memory
- **Failure (Build #90–#91)**: Adding `MIN_TEXT_ALPHA = 0x80` correctly stopped tinting low-alpha background slots (`0x04=0xf8a30014`, `0x10=0x5865f229`), but deleted text stopped turning red because `0x00=0xefeff1ff` (the actual main body text color) was missing from `PRIMARY_COLOR_OFFSETS`.
- **Rule**: When tinting color palettes, dump all slots in the struct once (`0x00..0x48`) on a live run. Alpha `>= 0x80` reliably distinguishes foreground text from translucent mention/reply background tints (`0x0d`, `0x14`, `0x1a`, `0x1f`, `0x29`).

## 5. Never Gate Startup Hooks or Handlers Behind Opening Settings
- **Failure (Build #91)**:
  1. `embedded::pages::ensure_handlers_registered()` was only called inside `pages::build_page` (when Settings was opened).
  2. `message_logger_ui::sync_config_from_host()` was only called when a Gateway dispatch arrived or a toggle was flipped in Settings.
- **Rule**: Eagerly register UI click/switch handlers and sync plugin configs from `config.toml` during `early_install` right after `embedded::install(base)`.

## 6. `has_redraw_context()` Does Not Mean a Modal Layer Is Mounted
- **Failure (Build #91)**: `View Edit History` logged `handled=true`, yet nothing popped up. `modal::build_modal_layer` is only mounted inside the Settings page (`pages/mod.rs:1995`), while `gpui::has_redraw_context()` stays `true` forever after Settings is opened once.
- **Rule**: If a fallback dialog is needed outside Settings, either mount a global modal layer in the root window or trigger the Win32 fallback directly when the Settings modal layer is not active.

## 7. Windows Control Flow Guard (CFG) & Out-of-Process Crash Watching
- **Failure (Build #86–#88)**: Enabling `-C control-flow-guard=y` globally in `.cargo/config.toml` instrumented indirect calls from `pv_loader.dll` into Discord internal functions that are not in Discord's `GuardCFFunctionTable` (e.g. `rva_clone_weak`), causing immediate `FAST_FAIL_GUARD_ICALL_CHECK_FAILURE` (`0xC0000409`) before `abi_log` could flush and without running VEH.
- **Rule**: Keep `pv_loader` without global `-C control-flow-guard=y` (non-CFG DLLs are still valid indirect call targets for Discord's callbacks in standard CFG mode). Use the out-of-process crash watcher (`pv-inject --crash-watch <pid> [log]`) with `dbghelp` `StackWalk64` to capture fastfails and second-chance crashes reliably.

## 8. Canonical `MenuItem::Action` Synthesis (`0x220` bytes on `2.0.101989`)
- **Failure (Build #84)**: Zero-filling a `MenuItem` without `None` sentinels made `item + 0x178` look like `Some(...)` and crashed at `Discord.exe+0x8d4c100`.
- **Failure (Build #85)**: Cloning `vec[0]` copied uncounted `SharedString`/`Rc`/`Vec` pointers and double-freed in `SharedString::drop` (`Discord.exe+0x344e`).
- **Rule**: Zero the buffer, then write every verified `None` sentinel (`+0x20=-2i64`, `+0x88=2`, `+0xa8=0xff`, `+0xe0/+0xf8/+0x110/+0x128/+0x140/+0x158/+0x178=0xff`, `+0x1f8..+0x200=u64::MAX`), use `0xFFFF` for no icon, and leak the `RcBox<CustomActionClosure>` with `STRONG_FOREVER`.

## 9. `DivInner.children` Small-Vec Hazard
- Element storage starts at `div_inner + 0xb0`; `len` at `+0xb8` is **only** valid when `cap` (`+0xd0`) is `>= 2`.
- When `cap < 2`, the single child is stored inline at `+0xb0..+0xd0` — writing `+0xb8` corrupts element data and crashes later during dispatch.
- Always pass `div_inner` (not `div_inner + 0xb0`) to `vec_push_any`.

## 10. Source Code Language Policy
- Keep all source files under `crates/` in English (ASCII-safe).
- When matching localized runtime UI strings (e.g. zh-TW Discord menu labels), use Unicode escapes (`\u{...}`) with concise English comments.

## 11. Build & Verify Loop Discipline
- Check `%LOCALAPPDATA%\PhoenixVencord\pv-loader.log` directly for live crash/menu/UI evidence (do not touch running production Discord processes).
- Run targeted offline tests (`pv-loader --test-threads=1`, `pv-inject`, `pv-plugins`), build `--release --offline`, and sync both `local/PhoenixVencord-Beta/` and `local/iso-bundle/` after every build.

## 12. Phoenix `2.0.102170`: `Deferred` Vtable & `overlay_host`
- **Failure**: Global modals mounted as plain siblings inside `overlay_host.rs` (`layer_host_render_detour`) were painted **behind** Settings and native popovers because Settings uses GPUI `Deferred::prepaint` -> `defer_draw` (`0x0b94_1280`).
- **Trap**: An earlier `Drawable<Deferred>` wrapper pointed at `0x1759_cc80` instead of the real vtable `0x1759_cc68` (`size = 0x60, align = 8`).
- **Rule**: Verify vtable base pointers and `AnySlot` layout (`+0x00` getter, `+0x08` drop, `+0x10..` methods) in Hex-Rays before allocating fake element slots. Keep `layer_host_render_detour` reading `Root`'s `EntityId` from `**(a1 + 8)` (`cx` is `&mut App`, not `&mut Context`).
- Reference: `docs/technical/deferred-overlay-and-sidebar-2.0.102170.md`.

## 13. Phoenix `2.0.102170`: Local Self-Delete (`pending_delete_record` + `sub_14C831880`)
- **Finding**: Suppressing `pending_delete_record` (`0x0c83_1c40..0x0c83_2626`) plus dropping Gateway `MESSAGE_DELETE` still removed self-deleted messages from the UI.
- **Root Cause**: The two callers of `pending_delete_record` (`sub_146CEB9D0` and `sub_14A3A1510`) call **`sub_14C831880(client, channel_id, message_id)`** (`0x0c83_1880`) directly after REST delete succeeds, bypassing `pending_delete_record` and dispatching the store removal (`0x1c`) and UI redraw.
- **Rule**: Do not assume a single "pending action" store hook gates the whole local delete flow; trace all callers in Hex-Rays through REST completion callbacks.
- Reference: `docs/technical/deferred-overlay-and-sidebar-2.0.102170.md`.

## 14. Sidebar Highlight/Rail Animation Needs the Sidebar's Own `EntityId`
- **Failure**: `WM_TIMER` (`8ms`) called `notify_redraw()`, which only notified `LAST_ENTITY` (`DeveloperPage`) and `ROOT_ENTITY` (`Root`). The Settings sidebar highlight/rail animation still looked choppy because the sidebar view entity itself was never marked dirty.
- **Fix**: Capture the sidebar `WeakEntity` `EntityId` from `donor.captures + CAP_WEAK_OFFSET (0x38)` inside `sidebar::on_list_call` and pass it to `gpui::record_sidebar_entity(base, sidebar_entity)` so `notify_redraw()` calls `app_notify` (`0x0b92_9330`) on the sidebar view directly.
- **Bonus**: When Settings closes and reopens, `SIDEBAR_ENTITY` changes (`prev != entity`), which gives an exact signal to reset collapsible sidebar state on reopen.
- Reference: `docs/technical/sidebar-plugins-extra-pages-and-redraw-2.0.102170.md`.
