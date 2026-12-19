#!/usr/bin/env python3
"""Regenerate the synthetic Phoenix downloader test fixtures.

This is a development-only helper (not used by the shipped Rust binaries).
Requires Python 3 and the `brotli` package (verified with brotli 1.2.0).

The fixtures are tiny synthetic packages: a synthetic `Discord.exe` (just an
MZ header plus a short text payload), `discord-packaging.json`, one module
file, and a `delta_manifest.json` with `New` + `Sha256` entries. They exercise
the standard Brotli decoder and the DMTBR001 metadata meta-block path without
downloading or embedding any real Discord binary.
"""

from __future__ import annotations

import hashlib
import json
import os
import sys

import brotli


class BitWriter:
    """Writes Brotli bits LSB-first for the tiny synthetic metadata stream."""

    def __init__(self) -> None:
        self.bytes = bytearray()
        self.bit_count = 0

    def put(self, n_bits: int, value: int) -> None:
        for i in range(n_bits):
            if self.bit_count % 8 == 0:
                self.bytes.append(0)
            idx = len(self.bytes) - 1
            self.bytes[idx] |= ((value >> i) & 1) << (self.bit_count % 8)
            self.bit_count += 1

    def align(self) -> None:
        self.bit_count = (self.bit_count + 7) & ~7

    def metadata(self, data: bytes) -> None:
        self.put(1, 0)  # ISLAST = 0
        self.put(2, 3)  # MNIBBLES = 3 means this is a metadata meta-block
        self.put(1, 0)  # reserved
        length = len(data)
        skip_bytes = 0 if length == 0 else (1 if length - 1 < (1 << 8) else (2 if length - 1 < (1 << 16) else 3))
        self.put(2, skip_bytes)
        for i in range(skip_bytes):
            self.put(8, ((length - 1) >> (8 * i)) & 0xFF)
        self.align()
        self.bytes.extend(data)

    def uncompressed_block(self, data: bytes) -> None:
        assert 1 <= len(data) <= 65536
        self.put(1, 0)  # ISLAST = 0
        self.put(2, 0)  # MNIBBLES = 4 (uncompressed meta-block)
        self.put(16, len(data) - 1)
        self.put(1, 1)  # ISUNCOMPRESSED = 1
        self.align()
        self.bytes.extend(data)

    def finish(self) -> bytes:
        self.put(1, 1)  # ISLAST = 1
        self.put(1, 1)  # ISLASTEMPTY = 1
        return bytes(self.bytes)


def make_tar(members, omit_end: bool = False, corrupt_checksum_member: str | None = None) -> bytes:
    out = bytearray()
    for name, data, typeflag in members:
        header = bytearray(512)
        name_bytes = name.encode("utf-8")
        assert len(name_bytes) <= 100
        header[0 : len(name_bytes)] = name_bytes
        mode = 0o644 if typeflag == b"0" else 0o755
        header[100:108] = ("%07o\0" % mode).encode()
        header[108:116] = b"0000000\0"
        header[116:124] = b"0000000\0"
        size = 0 if typeflag != b"0" else len(data)
        header[124:136] = ("%011o\0" % size).encode()
        header[136:148] = b"00000000000\0"
        header[148:156] = b"        "
        header[156:157] = typeflag
        if typeflag == b"2":
            header[157 : 157 + len(data)] = data
        header[257:263] = b"ustar\0"
        header[263:265] = b"00"
        checksum = sum(header)
        header[148:156] = ("%06o\0 " % checksum).encode()
        if corrupt_checksum_member == name:
            header[148] = ord("7")
        out += header
        if typeflag == b"0":
            out += data
            out += b"\0" * ((512 - (len(data) % 512)) % 512)
    if not omit_end:
        out += b"\0" * 1024
    return bytes(out)


def write_brotli_fixture(path: str, tar: bytes) -> None:
    with open(path, "wb") as handle:
        handle.write(brotli.compress(tar, quality=5))


def write_dmtbr_fixture(path: str, tar: bytes) -> None:
    metadata = b"DMTBR001\xd6\x0b" + b"\0" * 8
    writer = BitWriter()
    writer.put(1, 0)  # WBITS = 16
    writer.metadata(metadata)
    for i in range(0, len(tar), 65536):
        writer.uncompressed_block(tar[i : i + 65536])
    with open(path, "wb") as handle:
        handle.write(writer.finish())


def manifest_for(files: dict[str, bytes]) -> bytes:
    return json.dumps(
        {
            "manifest_version": 1,
            "files": {
                path: {"New": {"Sha256": hashlib.sha256(data).hexdigest()}}
                for path, data in files.items()
            },
        },
        separators=(",", ":"),
    ).encode()


def main() -> None:
    outdir = os.path.dirname(os.path.abspath(__file__))

    exe_data = b"MZ\x90\x00 synthetic phoenix payload\n"
    pkg_json = json.dumps(
        {
            "channel": "stable",
            "platform": "win",
            "runtime_executable": "Discord.exe",
            "version": 2,
        },
        separators=(",", ":"),
    ).encode()
    readme_data = b"hello from synthetic Phoenix package\n"

    base_files = {
        "Discord.exe": exe_data,
        "discord-packaging.json": pkg_json,
        "modules/demo/readme.txt": readme_data,
    }
    manifest = manifest_for(base_files)
    members = [
        ("delta_manifest.json", manifest, b"0"),
        ("files/Discord.exe", exe_data, b"0"),
        ("files/discord-packaging.json", pkg_json, b"0"),
        ("files/modules/demo/readme.txt", readme_data, b"0"),
    ]
    tar = make_tar(members)
    write_brotli_fixture(os.path.join(outdir, "valid_brotli.distro"), tar)
    write_dmtbr_fixture(os.path.join(outdir, "valid_dmtbr.distro"), tar)

    wrong_manifest = manifest.replace(
        hashlib.sha256(exe_data).hexdigest().encode(),
        hashlib.sha256(b"different").hexdigest().encode(),
        1,
    )
    tampered_tar = make_tar(
        [
            ("delta_manifest.json", wrong_manifest, b"0"),
            ("files/Discord.exe", exe_data, b"0"),
            ("files/discord-packaging.json", pkg_json, b"0"),
            ("files/modules/demo/readme.txt", readme_data, b"0"),
        ]
    )
    write_brotli_fixture(os.path.join(outdir, "tampered_hash.distro"), tampered_tar)
    write_brotli_fixture(
        os.path.join(outdir, "traversal.distro"),
        make_tar(members + [("files/../evil.txt", b"pwn", b"0")]),
    )
    write_brotli_fixture(
        os.path.join(outdir, "symlink.distro"),
        make_tar(members + [("files/link", b"Discord.exe", b"2")]),
    )
    write_brotli_fixture(
        os.path.join(outdir, "unlisted.distro"),
        make_tar(members + [("files/extra.txt", b"extra", b"0")]),
    )
    write_brotli_fixture(
        os.path.join(outdir, "missing.distro"),
        make_tar(members[:-1]),
    )
    write_brotli_fixture(
        os.path.join(outdir, "bad_checksum.distro"),
        make_tar(members, corrupt_checksum_member="files/Discord.exe"),
    )
    write_brotli_fixture(
        os.path.join(outdir, "missing_tar_end.distro"),
        make_tar(members, omit_end=True),
    )

    for name in sorted(os.listdir(outdir)):
        if name.endswith(".distro"):
            path = os.path.join(outdir, name)
            print(name, os.path.getsize(path), hashlib.sha256(open(path, "rb").read()).hexdigest())


if __name__ == "__main__":
    sys.exit(main())
