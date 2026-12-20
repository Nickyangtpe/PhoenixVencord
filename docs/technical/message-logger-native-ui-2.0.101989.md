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

| Hook / Symbol | RVA | `.pdata` Bounds | Entry Prologue (12 bytes) |
| --- | --- | --- | --- |
| `pending_delete_record` | `0x0c82_ff00` | `0x0c82_ff00..0x0c83_08e6` (`0x9e6`) | `55 41 57 41 56 41 55 41 54 56 57 53` |
| `body_colors_build` | `0x07f7_c7cd` | `0x07f7_c7cd..0x07f8_0921` (`0x4154`) | `55 41 57 41 56 41 55 41 54 56 57 53` |
| `message_row_render` | `0x0df3_1426` | `0x0df3_1426..0x0df4_01bf` (`0xed99`) | `55 41 57 41 56 41 55 41 54 56 57 53` |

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
- `rc_ptr = [row_ptr + 0x7e0]`, `message_id = [rc_ptr + 0x1f8]` (`0x14df31701`, `0x14df31a84`).
- Stack arguments referenced: `[rbp + 0x4890..0x48c0]` (arg5..arg11).
- Detour calls the original function, checks `holds_element(sret)`, and wraps the returned
  `AnyElement` only when `overlay`, `collapseDeleted`, or `inlineEdits` with non-empty history
  applies.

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
