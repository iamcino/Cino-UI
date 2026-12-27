#!/usr/bin/env python3
"""What CI has to run for a change. Stdlib only.

    python tools/ci_scope.py BASE HEAD       # prints rust=, mobile= and audit=, true or false
    python tools/ci_scope.py --selftest

A file that is not known to be harmless counts as code, and so does a change that cannot
be read. A version bump alone changes no code. The cheap checks (guards, docs, tokens)
always run and are not asked about here.
"""
from __future__ import annotations

import re
import subprocess
import sys

# Nothing the Rust build or its tests read.
QUIET = re.compile(r"^(docs|web|themes|system|tools|\.claude-plugin|\.gitlab|\.github)/|\.md$|^(LICENSE|\.git)[^/]*$")
LOCK = re.compile(r"(^|/)Cargo\.(toml|lock)$")
CI = ".github/workflows/ci.yml"
ANDROID = ".github/workflows/android.yml"
VERSION_LINE = re.compile(r'^[+-]version = "[^"]+"$')


def scope(files: dict[str, list[str]]) -> dict[str, bool]:
    """`files` maps each changed path to its added and removed lines."""
    # A new crate version changes its checksum too. Only our own packages have none.
    bump = all(VERSION_LINE.match(line) for path, lines in files.items() if LOCK.search(path) for line in lines)
    code = [p for p in files if not QUIET.search(p) and not (LOCK.search(p) and bump)]
    return {
        "rust": CI in files or any(not p.startswith("examples/mobile/") for p in code),
        "mobile": ANDROID in files or any(not p.startswith("examples/") or p.startswith("examples/mobile/") for p in code),
        "audit": CI in files or any(LOCK.search(p) for p in code),
    }


def changed(base: str, head: str) -> dict[str, list[str]]:
    def git(*args: str) -> str:
        return subprocess.run(["git", *args], check=True, capture_output=True, text=True, encoding="utf-8").stdout

    files: dict[str, list[str]] = {}
    for path in git("diff", "--name-only", "--no-renames", "-z", base, head).split("\0"):
        if path:
            text = git("diff", "--no-renames", "-U0", base, head, "--", path) if LOCK.search(path) else ""
            files[path] = [l for l in text.splitlines() if l[:1] in "+-" and l[:3] not in ("+++", "---")]
    return files


def selftest() -> int:
    ours = ['-version = "0.18.0"', '+version = "0.19.0"']
    crate = ours + ['-checksum = "a"', '+checksum = "b"']
    cases = (
        ("docs, web and slides", {"docs/charts.md": [], "web/app.css": [], "tools/deck.py": [], "README.md": []}, ""),
        ("a bump", {"Cargo.toml": ours, "Cargo.lock": ours, "examples/mobile/Cargo.lock": ours, "CHANGELOG.md": []}, ""),
        ("a bump with code", {"Cargo.toml": ours, "src/lib.rs": []}, "rust mobile"),
        ("a crate update", {"Cargo.lock": crate}, "rust mobile audit"),
        ("a component", {"ui/stats.slint": []}, "rust mobile"),
        ("the gallery", {"examples/gallery/src/main.rs": []}, "rust"),
        ("the mobile sample", {"examples/mobile/src/lib.rs": []}, "mobile"),
        ("a file nobody knows", {"build.rs": []}, "rust mobile"),
        ("CI itself", {CI: []}, "rust audit"),
    )
    wrong = 0
    for name, files, want in cases:
        got = " ".join(k for k, v in scope(files).items() if v)
        if got != want:
            wrong += 1
            print(f"selftest failed: {name}: {got!r}, not {want!r}")
    if not wrong:
        print("selftest passed")
    return int(wrong > 0)


def main(argv: list[str]) -> int:
    if argv == ["--selftest"]:
        return selftest()
    if len(argv) != 2:
        print(__doc__)
        return 2
    try:
        found = scope(changed(*argv))
    except (subprocess.CalledProcessError, OSError) as error:
        print(f"cannot read the change, running everything: {error}", file=sys.stderr)
        found = {"rust": True, "mobile": True, "audit": True}
    for name, needed in found.items():
        print(f"{name}={str(needed).lower()}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
