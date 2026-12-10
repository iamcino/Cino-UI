# -*- coding: utf-8 -*-
"""Drift gate for a cino-ui consumer.

`udm` mode is the 3-way hash gate for a vendored tree. `yeager` mode is the
blocking consumption gate: a downstream copy of a kit file must either be
byte-identical to canonical or a pure `@cino-ui` re-export adapter; any local
shadow definition of a kit global/component is drift. There is no allowlist
and no warn-only path - both modes exit 1 on drift.

Stdlib only. Exit 0 clean, 1 drift, 2 config error. Never treats a broken
comparison as clean.

  python tools/drift_check.py --selftest
  CINO_UI_ROOT=ROOT python tools/drift_check.py --mode udm --downstream ROOT --manifest FILE
  python tools/drift_check.py --mode yeager --canonical ROOT --downstream ROOT --manifest FILE
"""
from __future__ import annotations

import hashlib
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

import kit_version

# Envelope files that sit beside the hashed ui snapshot. The two names in
# delta C-3 are required. LICENSE is the copied upstream license (not one of
# the 13 manifest entries). KIT-VERSION is the vendor pin (naming freeze):
# it names the synced commit and is not a kit source file. Counting either
# as junk would make a reconciled tree exit 1. notes.txt and any other
# non-slint intruder still fail.
EXCLUDED_VENDOR_NAMES = {
    "upstream-files.sha256",
    "UDM-INTEGRATION.md",
    "LICENSE",
    "KIT-VERSION",
}
DRIFT_CLASSES = {
    "UPSTREAM_MOVED",
    "DOWNSTREAM_EDITED",
    "BOTH_CHANGED",
    "BOTH_MISSING",
    "UNTRACKED_VENDOR_NONSLINT",
    "UNTRACKED_VENDOR_SLINT",
}
# Kit globals and components an app must consume, never redeclare locally in
# its shadow copy. A downstream .slint that exports one of these by definition
# is a shadow, not an adapter, and is drift in `yeager` mode.
KIT_SHADOW_NAMES = frozenset(
    {
        "Theme",
        "Lang",
        "Icons",
        "Motion",
        "Switch",
        "GroupBox",
        "RowSeparator",
        "Row",
        "ToggleRow",
        "Segmented",
        "PillButton",
        "RadioRow",
        "Swatch",
        "TextField",
        "ValueRow",
        "LinkRow",
        "PowerButton",
        "ScrollBar",
        "Badge",
        "LinkText",
        "ProgressBar",
        "Sidebar",
        "SidebarBrand",
        "SidebarItem",
        "Page",
        "Dialog",
        "ListSheet",
        "Flyout",
    }
)
_SHADOW_RE_CACHE = {}


def classify(base, upstream, downstream):
    """Return the 3-way class.

    base, upstream, and downstream are sha256 hex strings, or None when that
    side has no file. The both-missing guard is first (delta C-1): two missing
    sides are not IN_SYNC, even though None == None.
    """
    if upstream is None and downstream is None:
        return "BOTH_MISSING"
    if base is None:
        return "UNTRACKED_BASELINE"
    if upstream == downstream == base:
        return "IN_SYNC"
    if downstream == base and upstream != base:
        return "UPSTREAM_MOVED"
    if upstream == base and downstream != base:
        return "DOWNSTREAM_EDITED"
    return "BOTH_CHANGED"


def parse_manifest_name(name: str) -> str:
    """Strip ends, then drop a single leading '*' (binary notation, delta C-2)."""
    name = name.strip()
    if name.startswith("*"):
        name = name[1:]
    return name


def parse_manifest(text: str) -> dict:
    """Parse upstream-files.sha256. Raises ValueError on a bad line."""
    if isinstance(text, bytes):
        text = text.decode("utf-8")
    out = {}
    for lineno, raw in enumerate(text.splitlines(), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split(None, 1)
        if len(parts) != 2:
            raise ValueError(f"manifest line {lineno}: expected hash and path")
        digest, name = parts
        digest = digest.strip().lower()
        if len(digest) != 64 or any(c not in "0123456789abcdef" for c in digest):
            raise ValueError(f"manifest line {lineno}: hash is not 64 hex chars")
        key = parse_manifest_name(name)
        if not key:
            raise ValueError(f"manifest line {lineno}: empty path")
        out[key.replace("\\", "/")] = digest
    if not out:
        raise ValueError("manifest has no entries")
    return out


def bytes_for_hash(path: Path):
    """Raw bytes, with working-tree CRLF folded to LF for UTF-8 text.

    Manifest hashes are the LF git blobs. A Windows checkout with autocrlf
    stores those same blobs as CRLF on disk. Binary files (NUL, fonts, images)
    are hashed unchanged.
    """
    data = path.read_bytes()
    if b"\0" in data:
        return data
    if path.suffix.lower() in {".ttf", ".otf", ".png", ".ico", ".bin"}:
        return data
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError:
        return data
    return text.replace("\r\n", "\n").replace("\r", "\n").encode("utf-8")


def sha256_file(path: Path):
    if not path.is_file():
        return None
    return hashlib.sha256(bytes_for_hash(path)).hexdigest()


def _rel_files(root: Path):
    files = []
    for path in root.rglob("*"):
        if not path.is_file():
            continue
        if any(part.startswith(".git") for part in path.relative_to(root).parts):
            continue
        rel = path.relative_to(root).as_posix()
        files.append(rel)
    return files


def _shadow_pattern(name):
    rx = _SHADOW_RE_CACHE.get(name)
    if rx is None:
        rx = re.compile(rf"\bexport\s+(?:global|component)\s+{re.escape(name)}\b")
        _SHADOW_RE_CACHE[name] = rx
    return rx


def _is_adapter(text: str) -> bool:
    """True when a downstream shadow file is a pure @cino-ui re-export.

    It must import from the kit and must not export a kit global or component
    itself. App-local exports (e.g. Yeager's BrandMark) are allowed.
    """
    if "@cino-ui" not in text:
        return False
    return not any(_shadow_pattern(name).search(text) for name in KIT_SHADOW_NAMES)


def _shadow_definitions(root: Path):
    """Relative (.slint path, name) pairs that redeclare a kit symbol."""
    hits = []
    if not root.is_dir():
        return hits
    for path in root.rglob("*.slint"):
        rel_parts = path.relative_to(root).parts
        if any(part.startswith(".git") for part in rel_parts):
            continue
        try:
            text = path.read_bytes().decode("utf-8", "replace")
        except OSError:
            continue
        for name in KIT_SHADOW_NAMES:
            if _shadow_pattern(name).search(text):
                hits.append((path.relative_to(root).as_posix(), name))
    return hits


def _evaluate_yeager(canonical: Path, downstream: Path, manifest: dict):
    """Blocking consumption gate: adapters are fine, shadows are drift."""
    rows = []
    for rel in manifest:
        up = sha256_file(canonical / rel)
        down_path = downstream / rel
        down = sha256_file(down_path)
        if down is None:
            rows.append((rel, "CONSUMED"))
            continue
        if up is not None and down == up:
            rows.append((rel, "IN_SYNC"))
            continue
        try:
            text = down_path.read_bytes().decode("utf-8", "replace")
        except OSError:
            rows.append((rel, "UNREADABLE"))
            continue
        rows.append((rel, "ADAPTER" if _is_adapter(text) else "SHADOW_DRIFT"))
    for rel, name in _shadow_definitions(downstream):
        rows.append((rel, f"SHADOW_DEFINITION {name}"))

    failures = set()
    lines = []
    for rel, cls in rows:
        if cls in ("ADAPTER", "CONSUMED", "IN_SYNC"):
            lines.append(f"OK {cls} {rel}")
        else:
            failures.add(rel)
            lines.append(f"DRIFT {cls} {rel}")
    if failures:
        lines.append(f"drift {len(failures)}")
        return 1, lines
    lines.append("clean")
    return 0, lines


def evaluate(mode, canonical: Path, downstream: Path, manifest_path: Path):
    """Return (exit_code, lines). Exit 2 is a config error and lines explain it."""
    if mode not in ("udm", "yeager"):
        return 2, ["config: mode must be udm or yeager"]
    if not canonical.is_dir():
        return 2, [f"config: canonical root missing: {canonical}"]
    if not downstream.is_dir():
        return 2, [f"config: downstream root missing: {downstream}"]
    if not manifest_path.is_file():
        return 2, [f"config: manifest missing: {manifest_path}"]
    try:
        manifest = parse_manifest(manifest_path.read_bytes())
    except ValueError as exc:
        return 2, [f"config: {exc}"]

    if mode == "yeager":
        return _evaluate_yeager(canonical, downstream, manifest)

    try:
        pin = kit_version.parse((downstream / "KIT-VERSION").read_bytes().decode("utf-8"))
        result = subprocess.run(
            ["git", "-C", str(canonical), "rev-parse", "HEAD"],
            capture_output=True, timeout=30,
        )
        if result.returncode:
            return 2, ["config: canonical git HEAD unavailable"]
        head = result.stdout.decode("utf-8").strip()
        if head != pin["commit"]:
            return 2, [f"config: canonical HEAD {head} differs from KIT-VERSION commit {pin['commit']}"]
    except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
        return 2, [f"config: {exc}"]

    rows = []
    for rel in manifest:
        base = manifest.get(rel)
        up = sha256_file(canonical / rel)
        down = sha256_file(downstream / rel)
        rows.append((rel, classify(base, up, down)))

    for rel in _rel_files(downstream):
        name = Path(rel).name
        if name in EXCLUDED_VENDOR_NAMES:
            continue
        if rel in manifest:
            continue
        cls = "UNTRACKED_VENDOR_SLINT" if Path(rel).suffix.lower() == ".slint" else "UNTRACKED_VENDOR_NONSLINT"
        rows.append((rel, cls))

    failures = []
    lines = []
    for rel, cls in rows:
        if cls in DRIFT_CLASSES:
            failures.append((rel, cls))
            lines.append(f"DRIFT {cls} {rel}")
        else:
            lines.append(f"OK {cls} {rel}")
    if failures:
        lines.append(f"drift {len(failures)}")
        return 1, lines
    lines.append("clean")
    return 0, lines


def _write(path: Path, data: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def _file(path: Path, text: str) -> None:
    _write(path, text.encode("utf-8"))


def _digest(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def selftest() -> int:
    """Hash, pin, and CLI regressions. Returns 0 when every assert holds."""
    failures = []

    def check(gate, cond, detail):
        if cond:
            print(f"PASS {gate}")
        else:
            failures.append(gate)
            print(f"FAIL {gate} {detail}")

    # GATE-05 is a pure classify assert so the both-missing guard cannot hide
    # behind a fixture that still has a file.
    check(
        "GATE-05",
        classify("abc", None, None) == "BOTH_MISSING"
        and classify(None, None, None) == "BOTH_MISSING"
        and classify("abc", None, None) != "IN_SYNC",
        classify("abc", None, None),
    )

    # GATE-10: a single leading star is binary notation, not part of the key.
    check(
        "GATE-10",
        parse_manifest_name("*foo.slint") == "foo.slint"
        and parse_manifest_name("  *foo.slint") == "foo.slint"
        and parse_manifest_name("**foo.slint") == "*foo.slint",
        parse_manifest_name("**foo.slint"),
    )

    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        canonical = root / "canon"
        vendor = root / "vendor"
        body = "component Demo {}\n"
        digest = _digest(body)
        manifest = root / "upstream-files.sha256"
        _file(manifest, f"{digest}  ui/demo.slint\n")
        _file(canonical / "ui" / "demo.slint", body)
        _file(vendor / "ui" / "demo.slint", body)

        # Construct the canonical revision and vendor pin, never depend on
        # the developer's checkout or global git identity.
        def git(*args):
            return subprocess.run(
                ["git", "-C", str(canonical), *args],
                input=b"", check=True, capture_output=True,
            ).stdout.decode("utf-8").strip()

        git("init")
        tree = git("mktree")
        # A fixture commit object needs no config or per-command identity override.
        commit_bytes = (
            f"tree {tree}\nauthor Cino <duongtheson@proton.me> 0 +0000\n"
            "committer Cino <duongtheson@proton.me> 0 +0000\n\nfixture\n"
        ).encode("utf-8")
        head = subprocess.run(
            ["git", "-C", str(canonical), "hash-object", "-t", "commit", "-w", "--stdin"],
            input=commit_bytes, check=True, capture_output=True,
        ).stdout.decode("utf-8").strip()
        git("update-ref", "HEAD", head)
        pin = (
            f"kit-version: 0.2.0\ncommit: {head}\nmanifest-sha256: {'0' * 64}\n"
            "slint: 1.19.1\nedition: 1.18\n"
        )
        _file(vendor / "KIT-VERSION", pin)

        code, lines = evaluate("udm", canonical, vendor, manifest)
        check("GATE-01", code == 0 and any("IN_SYNC ui/demo.slint" in ln for ln in lines), (code, lines))
        _write(vendor / "ui" / "demo.slint", body.replace("\n", "\r\n").encode("utf-8"))
        code, lines = evaluate("udm", canonical, vendor, manifest)
        check(
            "GATE-01",
            code == 0 and any("IN_SYNC ui/demo.slint" in ln for ln in lines),
            (code, lines),
        )
        _file(vendor / "ui" / "demo.slint", body)

        _file(canonical / "ui" / "demo.slint", "component Demo { width: 1px; }\n")
        code, lines = evaluate("udm", canonical, vendor, manifest)
        check(
            "GATE-02",
            code == 1 and any("UPSTREAM_MOVED ui/demo.slint" in ln for ln in lines),
            (code, lines),
        )

        _file(canonical / "ui" / "demo.slint", body)
        _file(vendor / "ui" / "demo.slint", "component Demo { height: 2px; }\n")
        code, lines = evaluate("udm", canonical, vendor, manifest)
        check(
            "GATE-03",
            code == 1 and any("DOWNSTREAM_EDITED ui/demo.slint" in ln for ln in lines),
            (code, lines),
        )

        _file(canonical / "ui" / "demo.slint", "component Demo { width: 3px; }\n")
        code, lines = evaluate("udm", canonical, vendor, manifest)
        check(
            "GATE-04",
            code == 1 and any("BOTH_CHANGED ui/demo.slint" in ln for ln in lines),
            (code, lines),
        )

        spaced = root / "spaced.txt"
        _file(spaced, f"  {digest}   ui/demo.slint  \n")
        parsed = parse_manifest(spaced.read_text(encoding="utf-8"))
        check("GATE-06", parsed.get("ui/demo.slint") == digest, parsed)

        star_line = root / "star.txt"
        _file(star_line, f"{digest} *foo.slint\n")
        parsed = parse_manifest(star_line.read_text(encoding="utf-8"))
        check("GATE-07", "foo.slint" in parsed and "*foo.slint" not in parsed, parsed)

        # GATE-08: yeager mode is blocking and allowlist-free. A pure @cino-ui
        # re-export adapter is clean; a local shadow definition of a kit symbol
        # is drift. There is no warn-only outcome.
        shadow = "export global Theme {}\n"
        _file(canonical / "ui" / "demo.slint", shadow)
        _file(vendor / "ui" / "demo.slint", 'export { Theme } from "@cino-ui";\n')
        code, lines = evaluate("yeager", canonical, vendor, manifest)
        check(
            "GATE-08",
            code == 0 and any("OK ADAPTER ui/demo.slint" in ln for ln in lines),
            (code, lines),
        )
        _file(vendor / "ui" / "demo.slint", "export global Lang {}\n")
        code, lines = evaluate("yeager", canonical, vendor, manifest)
        check(
            "GATE-08B",
            code == 1
            and any("DRIFT SHADOW_DEFINITION Lang ui/demo.slint" in ln for ln in lines),
            (code, lines),
        )

        missing = root / "no-such-manifest.txt"
        code, lines = evaluate("udm", canonical, vendor, missing)
        check("GATE-09", code == 2 and any(ln.startswith("config:") for ln in lines), (code, lines))

        _file(canonical / "ui" / "demo.slint", body)
        _file(vendor / "ui" / "demo.slint", body)
        _file(vendor / "notes.txt", "scratch\n")
        _file(vendor / "LICENSE", "MIT License\n")
        _file(vendor / "UDM-INTEGRATION.md", "notes\n")
        _file(vendor / "upstream-files.sha256", "not the manifest the gate was given\n")
        code, lines = evaluate("udm", canonical, vendor, manifest)
        joined = "\n".join(lines)
        check(
            "GATE-11",
            code == 1
            and "UNTRACKED_VENDOR_NONSLINT notes.txt" in joined
            and "LICENSE" not in joined
            and "UDM-INTEGRATION.md" not in joined
            and "KIT-VERSION" not in joined,
            (code, lines),
        )

        (vendor / "notes.txt").unlink()
        _file(vendor / "foo.slint", "component Extra {}\n")
        code, lines = evaluate("udm", canonical, vendor, manifest)
        check("GATE-13", code == 1 and "DRIFT UNTRACKED_VENDOR_SLINT foo.slint" in lines, (code, lines))
        (vendor / "foo.slint").unlink()
        _file(vendor / "KIT-VERSION", pin.replace(head, "f" * 40))
        code, lines = evaluate("udm", canonical, vendor, manifest)
        check("GATE-14", code == 2 and any("differs from KIT-VERSION" in ln for ln in lines), (code, lines))
        _file(vendor / "KIT-VERSION", pin)
        (vendor / "KIT-VERSION").unlink()
        code, lines = evaluate("udm", canonical, vendor, manifest)
        check("GATE-15", code == 2, (code, lines))

        _file(vendor / "KIT-VERSION", pin)
        env = dict(os.environ)
        env.pop("CINO_UI_ROOT", None)
        command = [sys.executable, str(Path(__file__).resolve()), "--mode", "udm",
                   "--downstream", str(vendor), "--manifest", str(manifest)]
        result = subprocess.run(command, env=env, capture_output=True)
        check("GATE-16", result.returncode == 2 and b"CINO_UI_ROOT" in result.stderr, result.stderr)
        result = subprocess.run(command + ["--canonical", str(canonical)], env=env, capture_output=True)
        check("GATE-16B", result.returncode == 2 and b"CINO_UI_ROOT" in result.stderr, result.stderr)
        env["CINO_UI_ROOT"] = str(canonical)
        result = subprocess.run(command, env=env, capture_output=True)
        check("GATE-17", result.returncode == 0, result.stderr)
        result = subprocess.run(command + ["--canonical", str(vendor)], env=env, capture_output=True)
        check("GATE-17B", result.returncode == 2 and b"conflicts" in result.stderr, result.stderr)
        _file(vendor / "foo.slint", "component Extra {}\n")
        result = subprocess.run(command, env=env, capture_output=True)
        check("GATE-18", result.returncode == 1 and b"UNTRACKED_VENDOR_SLINT foo.slint" in result.stdout, result.stdout)
        (vendor / "foo.slint").unlink()
        _file(vendor / "KIT-VERSION", pin.replace(head, "f" * 40))
        result = subprocess.run(command, env=env, capture_output=True)
        check("GATE-19", result.returncode == 2 and b"differs from KIT-VERSION" in result.stderr, result.stderr)

    if failures:
        print("selftest failed: " + ", ".join(failures))
        return 1
    print("selftest passed")
    return 0


def _arg(argv, name):
    if name not in argv:
        return None
    i = argv.index(name)
    if i + 1 >= len(argv):
        return None
    return argv[i + 1]


def main(argv=None) -> int:
    argv = list(sys.argv[1:] if argv is None else argv)
    if "--selftest" in argv:
        return selftest()
    mode = _arg(argv, "--mode")
    canonical = _arg(argv, "--canonical")
    if mode == "udm":
        root = os.environ.get("CINO_UI_ROOT")
        if not root or not root.strip():
            print("config: CINO_UI_ROOT is required in udm mode", file=sys.stderr)
            return 2
        if canonical and Path(canonical).resolve() != Path(root).resolve():
            print("config: --canonical conflicts with CINO_UI_ROOT", file=sys.stderr)
            return 2
        canonical = root
    downstream = _arg(argv, "--downstream")
    manifest = _arg(argv, "--manifest")
    if not mode or not canonical or not downstream or not manifest:
        print(
            "config: need --mode, --downstream, --manifest, and CINO_UI_ROOT (udm) or --canonical (yeager)",
            file=sys.stderr,
        )
        return 2
    code, lines = evaluate(
        mode,
        Path(canonical),
        Path(downstream),
        Path(manifest),
    )
    out = sys.stdout if code != 2 else sys.stderr
    for line in lines:
        print(line, file=out)
    return code


if __name__ == "__main__":
    sys.exit(main())
