#!/usr/bin/env python3
"""Create the GitHub Release for a version tag from its CHANGELOG section.

Run by the publish workflow after crates.io publish. Idempotent: an existing
release for the tag gets its notes refreshed instead of failing. A tag whose
version has no CHANGELOG section fails closed (exit 2) so a release is never
published with empty or wrong notes.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHANGELOG = ROOT / "CHANGELOG.md"


def extract_section(text: str, version: str) -> str | None:
    """Return the body under '## [version] ...' up to the next '## [' heading."""
    pattern = re.compile(
        r"^## \[" + re.escape(version) + r"\][^\n]*\n(.*?)(?=^## \[|\Z)",
        re.MULTILINE | re.DOTALL,
    )
    match = pattern.search(text)
    if not match:
        return None
    body = match.group(1).strip()
    return body or None


def release_notes(version: str) -> str:
    body = extract_section(CHANGELOG.read_text(encoding="utf-8"), version)
    if body is None:
        print(f"github_release: no CHANGELOG section for {version}", file=sys.stderr)
        raise SystemExit(2)
    return body + "\n"


def gh(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run(["gh", *args], capture_output=True, text=True)


def publish_release(tag: str) -> int:
    version = tag[1:] if tag.startswith("v") else tag
    notes = release_notes(version)
    notes_file = ROOT / ".github-release-notes.md"
    notes_file.write_text(notes, encoding="utf-8")
    try:
        exists = gh("release", "view", tag).returncode == 0
        if exists:
            result = gh("release", "edit", tag, "--notes-file", str(notes_file))
        else:
            result = gh(
                "release", "create", tag,
                "--title", f"cino-ui {version}",
                "--notes-file", str(notes_file),
                "--verify-tag",
            )
        if result.returncode != 0:
            print(result.stdout, result.stderr, file=sys.stderr)
            return result.returncode
        print(f"github_release: {'updated' if exists else 'created'} {tag}")
        return 0
    finally:
        notes_file.unlink(missing_ok=True)


def selftest() -> int:
    sample = (
        "# Changelog\n\n## [Unreleased]\n\n"
        "## [1.2.3] - 2026-01-01\n\n### Added\n\n- Thing.\n\n"
        "## [1.2.2] - 2025-12-01\n\n- Older.\n"
    )
    assert extract_section(sample, "1.2.3") == "### Added\n\n- Thing."
    assert extract_section(sample, "1.2.2") == "- Older."
    # Negative cases: missing version and empty section refuse.
    assert extract_section(sample, "9.9.9") is None
    assert extract_section(sample, "Unreleased") is None
    # Real changelog carries the current release section.
    assert extract_section(CHANGELOG.read_text(encoding="utf-8"), "0.8.0")
    print("github_release selftest PASS")
    return 0


if __name__ == "__main__":
    if "--selftest" in sys.argv:
        raise SystemExit(selftest())
    if len(sys.argv) != 2:
        print("usage: github_release.py <tag> | --selftest", file=sys.stderr)
        raise SystemExit(2)
    raise SystemExit(publish_release(sys.argv[1]))
