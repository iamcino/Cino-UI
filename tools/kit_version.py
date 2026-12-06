# -*- coding: utf-8 -*-
"""Parse a KIT-VERSION pin. Stdlib only.

Merge and CI checks call this. Do not invoke it from build.rs or from
application runtime.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

KEYS = ("kit-version", "commit", "manifest-sha256", "slint", "edition")
SEMVER = re.compile(r"\d+\.\d+\.\d+")
COMMIT = re.compile(r"[0-9a-f]{40}")
SHA256 = re.compile(r"[0-9a-f]{64}")
EDITION = re.compile(r"1\.1[89]")


def parse(text: str) -> dict:
    """Return the five fields or raise ValueError."""
    if text.startswith("\ufeff") or "\r" in text:
        raise ValueError("KIT-VERSION must be UTF-8 LF with no BOM")
    if not text.endswith("\n"):
        raise ValueError("KIT-VERSION must end in a newline")
    lines = text.split("\n")
    # split leaves a trailing empty after the final newline
    if lines[-1] != "":
        raise ValueError("KIT-VERSION must end in a newline")
    body = lines[:-1]
    if len(body) != len(KEYS):
        raise ValueError(f"KIT-VERSION needs {len(KEYS)} lines, got {len(body)}")
    out = {}
    for key, line in zip(KEYS, body):
        prefix = key + ": "
        if not line.startswith(prefix):
            raise ValueError(f"expected {key}")
        out[key] = line[len(prefix):]
    if not SEMVER.fullmatch(out["kit-version"]):
        raise ValueError("kit-version")
    if not COMMIT.fullmatch(out["commit"]):
        raise ValueError("commit")
    if not SHA256.fullmatch(out["manifest-sha256"]):
        raise ValueError("manifest-sha256")
    if not SEMVER.fullmatch(out["slint"]):
        raise ValueError("slint")
    if not EDITION.fullmatch(out["edition"]):
        raise ValueError("edition")
    return out


def _selftest() -> int:
    root = Path(__file__).resolve().parents[1]
    specimen = parse((root / "KIT-VERSION").read_text(encoding="utf-8"))
    assert specimen["kit-version"] == "0.2.0"
    assert specimen["slint"] == "1.19.1"
    assert specimen["edition"] == "1.18"
    assert specimen["commit"] == "9450ef545e078be3c9504a0a22f7e11f4536d2b4"
    bad = [
        "kit-version: 0.2\n",
        "commit: abc\nkit-version: 0.2.0\n",
        (root / "KIT-VERSION").read_text(encoding="utf-8").replace("1.18", "1.17"),
        (root / "KIT-VERSION").read_text(encoding="utf-8") + "extra: 1\n",
        (root / "KIT-VERSION").read_text(encoding="utf-8").replace("\n", "\r\n"),
    ]
    for sample in bad:
        try:
            parse(sample)
        except ValueError:
            continue
        print("FAIL accepted bad pin")
        return 1
    print("PASS kit-version selftest")
    return 0


def main(argv: list[str]) -> int:
    if "--selftest" in argv:
        return _selftest()
    if len(argv) == 2:
        print(parse(Path(argv[1]).read_text(encoding="utf-8")))
        return 0
    print("usage: kit_version.py --selftest | kit_version.py <file>", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
