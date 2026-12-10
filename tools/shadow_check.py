"""Detect local Slint shadows and verify vendor bytes against their pinned kit.

Python 3.11+, git, stdlib only. Exit 0 clean, 1 findings, 2 configuration error.
"""
from __future__ import annotations

import argparse
import hashlib
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
import tomllib

import drift_check
from feature_check import files
import kit_version

# Sourced from ui/index.slint chrome/navigation exports; selftest prevents stale names.
SHADOW_NAMES = {"TitleBar", "CaptionButton", "ResizeEdge", "WindowShell", "SidebarItem", "Page"}


def code_only(text):
    # Preserve newlines for diagnostics while ignoring comments and string literals.
    token = r'"(?:\\.|[^"\\])*"|/\*.*?\*/|//[^\n]*'
    return re.sub(token, lambda m: "".join("\n" if c == "\n" else " " for c in m[0]), text, flags=re.S)


def git(kit, *args):
    result = subprocess.run(["git", "-C", str(kit), *args], capture_output=True)
    if result.returncode:
        raise ValueError("cannot read pinned kit: " + result.stderr.decode("utf-8", errors="replace").strip())
    return result.stdout


def blob(kit, commit, path):
    return git(kit, "show", f"{commit}:{path}")


def vendor_check(vendor, kit):
    findings = []
    # Git's Windows checkout may expand LF text to CRLF. Compare logical LF
    # content, as drift_check does for the manifest and source text.
    pin = kit_version.parse((vendor / "KIT-VERSION").read_bytes().decode("utf-8").replace("\r\n", "\n"))
    commit = pin["commit"]
    package = tomllib.loads(blob(kit, commit, "Cargo.toml").decode("utf-8"))
    if package["package"]["version"] != pin["kit-version"]:
        findings.append(f"DRIFT {vendor}: kit-version does not match pinned commit {commit}")
    manifest_path = vendor / "upstream-files.sha256"
    manifest_bytes = drift_check.bytes_for_hash(manifest_path)
    if hashlib.sha256(manifest_bytes).hexdigest() != pin["manifest-sha256"]:
        findings.append(f"DRIFT {manifest_path}: manifest differs from KIT-VERSION hash")
    manifest = drift_check.parse_manifest(manifest_bytes)
    # Require the complete release snapshot, not a manifest that omits changed files.
    tree = git(kit, "ls-tree", "-r", "--name-only", commit, "--", "ui", "src/windows.rs").decode("utf-8").splitlines()
    required = {p for p in tree if p.startswith("ui/") or p == "src/windows.rs"}
    for missing in sorted(required - manifest.keys()):
        findings.append(f"DRIFT {vendor / missing}: missing release manifest entry")
    for rel, expected in manifest.items():
        path = PurePosixPath(rel)
        if path.is_absolute() or ".." in path.parts or ":" in rel or "\\" in rel:
            raise ValueError(f"unsafe manifest path: {rel}")
        if rel not in required:
            findings.append(f"DRIFT {vendor / rel}: not part of pinned release snapshot")
            continue
        actual = drift_check.sha256_file(vendor / rel)
        upstream = hashlib.sha256(blob(kit, commit, rel)).hexdigest()
        if expected != upstream or actual != upstream:
            findings.append(f"DRIFT {vendor / rel}: differs from pinned commit {commit} (manifest={expected}, vendor={actual}, kit={upstream})")
    for path in files(vendor):
        rel = path.relative_to(vendor).as_posix()
        if rel not in manifest and rel not in drift_check.EXCLUDED_VENDOR_NAMES:
            findings.append(f"DRIFT {path}: unlisted vendor file")
    return findings


def check(consumer, kit):
    if not consumer.is_dir() or not (kit / "ui/index.slint").is_file():
        raise ValueError("consumer directory or canonical kit root missing")
    paths = list(files(consumer))
    vendors = {p.parent for p in paths if p.name == "KIT-VERSION"}
    # A recognizable vendor tree without its pin must never become an exemption.
    vendors |= {p.parent.parent for p in paths if p.name == "index.slint" and p.parent.name == "ui" and p.parent.parent.name.lower() == "cino-ui"}
    vendors |= {p.parent for p in paths if p.name == "upstream-files.sha256"}
    findings, errors = [], []
    for vendor in sorted(vendors):
        try:
            findings.extend(vendor_check(vendor, kit))
        except (OSError, ValueError, KeyError) as exc:
            errors.append(f"ERROR {vendor}: {exc}")
    pattern = re.compile(r'\bcomponent\s+(' + "|".join(sorted(SHADOW_NAMES)) + r')\b')
    for path in paths:
        if path.suffix != ".slint" or any(path.is_relative_to(vendor) for vendor in vendors):
            continue
        text = code_only(path.read_text(encoding="utf-8"))
        for match in pattern.finditer(text):
            line = text.count("\n", 0, match.start()) + 1
            findings.append(f"SHADOW {path}:{line}: component {match[1]}")
    return findings, errors


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("consumer", nargs="?", type=Path)
    parser.add_argument("--kit", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--selftest", action="store_true")
    args = parser.parse_args(argv)
    if args.selftest:
        import unittest
        suite = unittest.defaultTestLoader.discover(str(Path(__file__).parent), "test_shadow_check.py")
        return 0 if unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful() else 1
    if args.consumer is None:
        parser.error("consumer path required")
    try:
        findings, errors = check(args.consumer.resolve(), args.kit.resolve())
        for message in findings + errors:
            print(message)
        if not findings and not errors:
            print("PASS shadow/vendor gate")
        return 2 if errors else 1 if findings else 0
    except (OSError, ValueError) as exc:
        print(f"ERROR {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
