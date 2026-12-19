# Synthetic Phoenix package fixtures

Tiny, fully synthetic `.distro` fixtures used by `pv-launcher` downloader and
extractor unit tests. They contain **no** Discord binaries or real assets:
`Discord.exe` is just an MZ header plus a short text string, and the package
contents are three small synthetic files.

Regenerate them with Python 3 + `brotli` (verified with brotli 1.2.0; only a
development helper, not a runtime dependency):

```powershell
python crates/pv-launcher/tests/fixtures/generate_fixtures.py
```

| File | Purpose |
|---|---|
| `valid_brotli.distro` | Valid standard Brotli-compressed ustar TAR with `delta_manifest.json` (`New`/`Sha256`) and `files/...` payloads |
| `valid_dmtbr.distro` | Same TAR inside a Brotli stream whose leading metadata meta-block carries `DMTBR001\xd6\x0b` + zero padding (mirrors the observed official package format) |
| `tampered_hash.distro` | Manifest SHA-256 does not match the payload |
| `traversal.distro` | Extra member with `../` traversal in its path |
| `symlink.distro` | Extra TAR symlink member (rejected) |
| `unlisted.distro` | Extra file not listed in `delta_manifest.json` (rejected) |
| `missing.distro` | Manifest lists a file absent from the TAR |
| `bad_checksum.distro` | TAR header checksum corrupted |
| `missing_tar_end.distro` | Missing the two zero end-of-archive blocks |

The DMTBR001 fixture uses a valid Brotli metadata meta-block with the same
18-byte payload observed in official packages. It is not byte-identical to the
official 21-byte prefix (the official stream uses a different Brotli window
header), but it exercises the standard metadata-skipping path in
`brotli-decompressor`.
