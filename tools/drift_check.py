# -*- coding: utf-8 -*-
"""3-way drift gate for a vendored cino-ui tree.

Stdlib only. Exit 0 clean, 1 drift, 2 config error. Never treats a broken
comparison as clean.

  python tools/drift_check.py --selftest
  python tools/drift_check.py --mode udm --canonical ROOT --downstream ROOT --manifest FILE
  python tools/drift_check.py --mode yeager --canonical ROOT --downstream ROOT --manifest FILE --allowlist FILE
"""
from __future__ import annotations

import hashlib
import sys
import tempfile
from pathlib import Path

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
}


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


def load_allowlist(path: Path) -> set:
    text = path.read_bytes().decode("utf-8")
    names = set()
    for raw in text.splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        names.add(parse_manifest_name(line).replace("\\", "/"))
    if not names:
        raise ValueError("allowlist has no paths")
    return names


def evaluate(mode, canonical: Path, downstream: Path, manifest_path: Path, allowlist_path: Path | None):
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

    allow = set()
    if mode == "yeager":
        if allowlist_path is None or not allowlist_path.is_file():
            return 2, ["config: yeager mode needs an allowlist file"]
        try:
            allow = load_allowlist(allowlist_path)
        except ValueError as exc:
            return 2, [f"config: {exc}"]

    rows = []
    if mode == "udm":
        keys = list(manifest)
    else:
        keys = list(allow)

    for rel in keys:
        base = manifest.get(rel)
        if mode == "yeager" and base is None:
            return 2, [f"config: allowlist path not in manifest: {rel}"]
        up = sha256_file(canonical / rel)
        down = sha256_file(downstream / rel)
        rows.append((rel, classify(base, up, down)))

    if mode == "udm":
        for rel in _rel_files(downstream):
            name = Path(rel).name
            if name in EXCLUDED_VENDOR_NAMES:
                continue
            if rel in manifest:
                continue
            if not rel.endswith(".slint"):
                rows.append((rel, "UNTRACKED_VENDOR_NONSLINT"))

    failures = []
    warnings = []
    lines = []
    for rel, cls in rows:
        if cls in DRIFT_CLASSES:
            if mode == "yeager" and rel in allow:
                warnings.append((rel, cls))
                lines.append(f"WARN {cls} {rel}")
            else:
                failures.append((rel, cls))
                lines.append(f"DRIFT {cls} {rel}")
        else:
            lines.append(f"OK {cls} {rel}")
    if mode == "yeager":
        lines.append(f"yeager warn-only listing {len(warnings)}")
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
    """GATE-01..11. Returns 0 when every assert holds, 1 otherwise."""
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

        code, lines = evaluate("udm", canonical, vendor, manifest, None)
        check("GATE-01", code == 0 and any("IN_SYNC ui/demo.slint" in ln for ln in lines), (code, lines))
        _write(vendor / "ui" / "demo.slint", body.replace("\n", "\r\n").encode("utf-8"))
        code, lines = evaluate("udm", canonical, vendor, manifest, None)
        check(
            "GATE-01",
            code == 0 and any("IN_SYNC ui/demo.slint" in ln for ln in lines),
            (code, lines),
        )
        _file(vendor / "ui" / "demo.slint", body)

        _file(canonical / "ui" / "demo.slint", "component Demo { width: 1px; }\n")
        code, lines = evaluate("udm", canonical, vendor, manifest, None)
        check(
            "GATE-02",
            code == 1 and any("UPSTREAM_MOVED ui/demo.slint" in ln for ln in lines),
            (code, lines),
        )

        _file(canonical / "ui" / "demo.slint", body)
        _file(vendor / "ui" / "demo.slint", "component Demo { height: 2px; }\n")
        code, lines = evaluate("udm", canonical, vendor, manifest, None)
        check(
            "GATE-03",
            code == 1 and any("DOWNSTREAM_EDITED ui/demo.slint" in ln for ln in lines),
            (code, lines),
        )

        _file(canonical / "ui" / "demo.slint", "component Demo { width: 3px; }\n")
        code, lines = evaluate("udm", canonical, vendor, manifest, None)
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

        allow = root / "allow.txt"
        _file(
            allow,
            "# Follow-up 2026-12-20: reconcile after the 0.2.0 tag.\nui/demo.slint\n",
        )
        _file(canonical / "ui" / "demo.slint", body)
        _file(vendor / "ui" / "demo.slint", "component Demo { height: 2px; }\n")
        code, lines = evaluate("yeager", canonical, vendor, manifest, allow)
        check(
            "GATE-08",
            code == 0 and any("WARN DOWNSTREAM_EDITED ui/demo.slint" in ln for ln in lines),
            (code, lines),
        )

        missing = root / "no-such-manifest.txt"
        code, lines = evaluate("udm", canonical, vendor, missing, None)
        check("GATE-09", code == 2 and any(ln.startswith("config:") for ln in lines), (code, lines))

        _file(canonical / "ui" / "demo.slint", body)
        _file(vendor / "ui" / "demo.slint", body)
        _file(vendor / "notes.txt", "scratch\n")
        _file(vendor / "LICENSE", "MIT License\n")
        _file(vendor / "UDM-INTEGRATION.md", "notes\n")
        _file(vendor / "KIT-VERSION", "kit-version: 0.2.0\n")
        _file(vendor / "upstream-files.sha256", "not the manifest the gate was given\n")
        code, lines = evaluate("udm", canonical, vendor, manifest, None)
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

    if failures:
        print("selftest failed: " + ", ".join(failures))
        return 1
    print("selftest passed 11")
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
    downstream = _arg(argv, "--downstream")
    manifest = _arg(argv, "--manifest")
    allow = _arg(argv, "--allowlist")
    if not mode or not canonical or not downstream or not manifest:
        print(
            "config: need --mode, --canonical, --downstream, and --manifest",
            file=sys.stderr,
        )
        return 2
    code, lines = evaluate(
        mode,
        Path(canonical),
        Path(downstream),
        Path(manifest),
        Path(allow) if allow else None,
    )
    out = sys.stdout if code != 2 else sys.stderr
    for line in lines:
        print(line, file=out)
    return code


if __name__ == "__main__":
    sys.exit(main())
