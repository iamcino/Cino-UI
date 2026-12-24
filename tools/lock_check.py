# -*- coding: utf-8 -*-
"""Release-bump lock guard. Stdlib only.

Fails when the workspace Cargo.toml version and the Cargo.lock entry for the
same package disagree. The 0.4.0 bump changed only Cargo.toml (0.3.2 ->
0.4.0) while Cargo.lock still recorded cino-ui 0.3.2, so every `--locked`
cargo invocation failed after the tag moved. The 0.17.0 bump missed the lock
of the phone sample the same way, so the locks of examples/ are read too. This guard runs in CI before
any tag, so that staleness class cannot recur.

Exit 0 on agreement, 1 on any disagreement or unreadable input.
Do not invoke this module from build.rs or from application runtime.
"""
from __future__ import annotations

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TOML_NAME = re.compile(r'(?m)^name\s*=\s*"([^"]+)"')
TOML_VERSION = re.compile(r'(?m)^version\s*=\s*"([^"]+)"')
LOCK_BLOCK = re.compile(
    r'\[\[package\]\]\nname\s*=\s*"([^"]+)"\nversion\s*=\s*"([^"]+)"'
)


def read_manifest_version(repo: Path) -> tuple[str, str]:
    """Return (name, version) from the workspace Cargo.toml [package]."""
    text = (repo / "Cargo.toml").read_text(encoding="utf-8")
    in_package = False
    name = version = None
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("["):
            in_package = stripped == "[package]"
            continue
        if not in_package:
            continue
        if name is None:
            match = TOML_NAME.match(stripped)
            if match:
                name = match.group(1)
                continue
        if version is None:
            match = TOML_VERSION.match(stripped)
            if match:
                version = match.group(1)
                continue
        if name is not None and version is not None:
            break
    if name is None or version is None:
        raise ValueError("Cargo.toml has no [package] name/version")
    return name, version


def read_lock_version(lock: Path, name: str) -> str:
    """Return the version that the lock file records for package `name`."""
    text = lock.read_text(encoding="utf-8")
    for pkg_name, pkg_version in LOCK_BLOCK.findall(text):
        if pkg_name == name:
            return pkg_version
    raise ValueError(f"Cargo.lock has no entry for package {name!r}")


def check(repo: Path) -> list[str]:
    """Return a list of errors; empty means the bump and lock agree."""
    try:
        name, manifest_version = read_manifest_version(repo)
    except (OSError, ValueError) as err:
        return [f"lock-guard manifest: {err}"]
    errors = []
    for lock in [repo / "Cargo.lock", *sorted(repo.glob("examples/*/Cargo.lock"))]:
        place = lock.relative_to(repo).as_posix()
        try:
            lock_version = read_lock_version(lock, name)
        except (OSError, ValueError) as err:
            errors.append(f"lock-guard lockfile {place}: {err}")
            continue
        if manifest_version != lock_version:
            errors.append(
                f"lock-guard stale: Cargo.toml {name} {manifest_version} "
                f"!= {place} {lock_version}; refresh the lock before tagging"
            )
    return errors


def _write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(text.encode("utf-8"))


def _selftest() -> int:
    failed = False

    def fixture(toml_version: str | None, lock_version: str | None) -> Path:
        tmp = Path(tempfile.mkdtemp())
        if toml_version is not None:
            _write(tmp / "Cargo.toml",
                   f'[package]\nname = "cino-ui"\nversion = "{toml_version}"\n')
        if lock_version is not None:
            _write(tmp / "Cargo.lock",
                   f'[[package]]\nname = "cino-ui"\nversion = "{lock_version}"\n')
        return tmp

    if check(fixture("0.4.0", "0.4.0")):
        print("FAIL lock-guard clean")
        failed = True
    else:
        print("PASS lock-guard clean 0.4.0 == 0.4.0")
    errors = check(fixture("0.4.0", "0.3.2"))
    if not errors:
        print("FAIL lock-guard stale accepted")
        failed = True
    else:
        print(f"PASS lock-guard stale rejected: {errors[0]}")
    sample = fixture("0.4.0", "0.4.0")
    _write(sample / "examples/mobile/Cargo.lock",
           '[[package]]\nname = "cino-ui"\nversion = "0.3.2"\n')
    if not check(sample):
        print("FAIL lock-guard stale sample accepted")
        failed = True
    else:
        print("PASS lock-guard stale sample rejected")
    if not check(fixture("0.4.0", None)):
        print("FAIL lock-guard missing lock accepted")
        failed = True
    else:
        print("PASS lock-guard missing lock rejected")
    if not check(fixture(None, "0.4.0")):
        print("FAIL lock-guard missing manifest accepted")
        failed = True
    else:
        print("PASS lock-guard missing manifest rejected")
    if failed:
        print("FAIL lock-guard selftest")
        return 1
    print("PASS lock-guard selftest")
    return 0


def main(argv: list[str]) -> int:
    if "--selftest" in argv:
        return _selftest()
    repo = ROOT
    if "--repo" in argv:
        try:
            repo = Path(argv[argv.index("--repo") + 1])
        except IndexError:
            print("usage: lock_check.py [--repo <dir>] [--selftest]",
                  file=sys.stderr)
            return 2
    errors = check(repo)
    if errors:
        for error in errors:
            print("FAIL " + error, file=sys.stderr)
        return 1
    name, version = read_manifest_version(repo)
    print(f"PASS lock-guard {name} {version} manifest == lock")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
