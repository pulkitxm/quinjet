#!/usr/bin/env python3
from __future__ import annotations

import argparse
import base64
import hashlib
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PLATFORMS = {
    "quinjet-macos-aarch64": "macosx_11_0_arm64",
    "quinjet-macos-x86_64": "macosx_10_12_x86_64",
    "quinjet-linux-x86_64": "manylinux_2_17_x86_64.manylinux2014_x86_64.musllinux_1_1_x86_64",
    "quinjet-linux-aarch64": "manylinux_2_17_aarch64.manylinux2014_aarch64.musllinux_1_1_aarch64",
    "quinjet-windows-x86_64.exe": "win_amd64",
}
TIMESTAMP = (2020, 1, 1, 0, 0, 0)


def digest(data: bytes) -> str:
    encoded = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=")
    return "sha256=" + encoded.decode()


def metadata(version: str) -> str:
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    return (
        "Metadata-Version: 2.1\n"
        "Name: quinjet\n"
        f"Version: {version}\n"
        "Summary: A fast, live, keyboard-first Git source-control interface for the terminal\n"
        "Home-page: https://quinjet.pulkit.page\n"
        "Author: Pulkit\n"
        "License: MIT\n"
        "Project-URL: Source, https://github.com/pulkitxm/quinjet\n"
        "Project-URL: Documentation, https://github.com/pulkitxm/quinjet#readme\n"
        "Project-URL: Issues, https://github.com/pulkitxm/quinjet/issues\n"
        "Keywords: git,tui,terminal,source-control,diff\n"
        "Classifier: Environment :: Console\n"
        "Classifier: License :: OSI Approved :: MIT License\n"
        "Classifier: Programming Language :: Rust\n"
        "Classifier: Topic :: Software Development :: Version Control :: Git\n"
        "Requires-Python: >=3.8\n"
        "Description-Content-Type: text/markdown\n"
        "\n"
        f"{readme}"
    )


def build(version: str, binary: Path, tag: str, out: Path) -> Path:
    suffix = ".exe" if binary.name.endswith(".exe") else ""
    data = binary.read_bytes()
    info = f"quinjet-{version}.dist-info"
    scripts = f"quinjet-{version}.data/scripts"
    entries = [
        (f"{scripts}/quinjet{suffix}", data, 0o755),
        (f"{scripts}/q{suffix}", data, 0o755),
        (f"{info}/METADATA", metadata(version).encode(), 0o644),
        (
            f"{info}/WHEEL",
            (
                "Wheel-Version: 1.0\n"
                "Generator: quinjet build_wheels\n"
                "Root-Is-Purelib: false\n"
                f"Tag: py3-none-{tag}\n"
            ).encode(),
            0o644,
        ),
        (f"{info}/licenses/LICENSE", (ROOT / "LICENSE").read_bytes(), 0o644),
    ]
    record = "".join(f"{path},{digest(body)},{len(body)}\n" for path, body, _ in entries)
    record += f"{info}/RECORD,,\n"
    entries.append((f"{info}/RECORD", record.encode(), 0o644))
    wheel = out / f"quinjet-{version}-py3-none-{tag}.whl"
    with zipfile.ZipFile(wheel, "w", zipfile.ZIP_DEFLATED) as archive:
        for path, body, mode in entries:
            item = zipfile.ZipInfo(path, date_time=TIMESTAMP)
            item.compress_type = zipfile.ZIP_DEFLATED
            item.external_attr = (0o100000 | mode) << 16
            archive.writestr(item, body)
    return wheel


def main() -> int:
    parser = argparse.ArgumentParser(description="Wrap Quinjet release binaries in PyPI wheels.")
    parser.add_argument("version")
    parser.add_argument("binaries", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    version = args.version.removeprefix("v")
    args.out.mkdir(parents=True, exist_ok=True)
    for asset, tag in PLATFORMS.items():
        binary = args.binaries / asset
        if not binary.is_file():
            print(f"build_wheels: no {asset} in {args.binaries}", file=sys.stderr)
            return 1
        print(build(version, binary, tag, args.out))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
