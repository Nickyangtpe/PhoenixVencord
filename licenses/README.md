# Reference-project licenses and attribution

PhoenixVencord is implemented independently in Rust. These files record the
licenses and attribution notices of the upstream and reference projects whose
**behavior, interfaces, or public documentation** were studied. No source
code, binaries, or assets from these projects are bundled in PhoenixVencord
unless explicitly stated below.

| Project | Role in PhoenixVencord | License | License file |
|---|---|---|---|
| [Vencord](https://github.com/Vendicated/Vencord) (v1.15.22, local baseline `../Vencord/`) | Behavioral baseline for plugins, settings UI, and UX | GPL-3.0-or-later | [`Vencord-GPL-3.0-or-later.txt`](Vencord-GPL-3.0-or-later.txt) |
| [PhoeCord](https://github.com/Nanda070/phoecord) (v1.3.8) | Reference/oracle only: locator behavior, settings hook layout comparison, installer UX reference. No code or binary copied. | GPL-3.0-or-later (SDK/WIT MIT; see NOTICE) | [`PhoeCord-GPL-3.0-or-later.txt`](PhoeCord-GPL-3.0-or-later.txt), [`PhoeCord-NOTICE.txt`](PhoeCord-NOTICE.txt) |
| [Sunbird](https://github.com/sunbird-tools/sunbird) | Reference only: AP C injection and plugin runtime architecture comparison. No code copied. | EUPL-1.2 | [`Sunbird-EUPL-1.2.txt`](Sunbird-EUPL-1.2.txt) |
| [Ashcord](https://github.com/Tjabooo/ashcord) | Reference only: proxy-based plugin architecture comparison. No code copied. | MIT | [`Ashcord-MIT.txt`](Ashcord-MIT.txt) |
| [cinder](https://github.com/serdeza01/cinder) | Reference only: Phoenix proxy plugin architecture comparison. No code copied. | Apache-2.0 | [`cinder-Apache-2.0.txt`](cinder-Apache-2.0.txt) |
| [phoenix-themes](https://github.com/sh-ayu/phoenix-themes) | Reference only: D3D11 shader-hook theming approach. No code copied. | MIT | [`phoenix-themes-MIT.txt`](phoenix-themes-MIT.txt) |

## Reference-only projects without a bundled license text

- [Vendicated/DiscordPhoenixPatcher](https://github.com/Vendicated/DiscordPhoenixPatcher):
  studied for its observable access-gate bypass behavior (experiment names,
  slot/reference scanning rules, and evaluator entry patch bytes). At the time
  of review the repository had no `LICENSE` file. No source code or binary was
  copied into PhoenixVencord; `crates/pv-loader/src/access_gate.rs` is an
  independent Rust implementation of the documented behavior. If the upstream
  repository later adds a license, its terms should be re-checked.
- Matei02355/Vencord-Phoenix and other community clients were reviewed only for
  public documentation/installation behavior; no code was used.

## Rust crate dependencies

The official Phoenix downloader/installer (`crates/pv-launcher/src/phoenix_download.rs`)
uses the following crates from crates.io. Their license identifiers were read
from each package's `Cargo.toml` metadata at the versions locked in `Cargo.lock`;
the full license texts ship with the crate sources. `winhttp` and `kernel32` are
Windows OS system libraries invoked through FFI, not bundled third-party code.

| Crate | Version | License |
|---|---|---|
| `brotli-decompressor` | 6.4.2 | BSD-3-Clause/MIT |
| `alloc-no-stdlib` | 3.0.0 | BSD-3-Clause |
| `alloc-stdlib` | 0.3.0 | BSD-3-Clause |
| `sha2` | 0.10.9 | MIT OR Apache-2.0 |
| `digest` | 0.10.7 | MIT OR Apache-2.0 |
| `block-buffer` | 0.10.4 | MIT OR Apache-2.0 |
| `crypto-common` | 0.1.7 | MIT OR Apache-2.0 |
| `generic-array` | 0.14.7 | MIT |
| `typenum` | 1.20.1 | MIT OR Apache-2.0 |
| `cpufeatures` | 0.2.17 | MIT OR Apache-2.0 |
| `cfg-if` | 1.0.5 | MIT OR Apache-2.0 |
| `version_check` | 0.9.5 | MIT/Apache-2.0 |
| `serde_json` | 1.0.149 | MIT OR Apache-2.0 |
| `serde` | 1.0.229 | MIT OR Apache-2.0 |

## Notes

- Upstream Vencord and PhoeCord are GPL-3.0-or-later. If PhoenixVencord later
  incorporates code derived from either project, the derived files must keep
  the GPL-3.0-or-later terms and attribution headers. This folder exists so
  those terms and notices remain available with the repository.
- Third-party notices bundled inside the PhoeCord release download (for
  example PDSTheme, Midnight, fonts, Simple Icons) are not dependencies of
  PhoenixVencord; their texts were inspected only in `local/refs/` and are not
  redistributed here.
- If you add a new reference project, add its license text and a row in the
  table above, or record why no license text is available.
