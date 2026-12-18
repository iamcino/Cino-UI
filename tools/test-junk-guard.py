#!/usr/bin/env python3
"""Tests for tools/junk-guard.py, including the negative cases.

Run: python tools/test-junk-guard.py
"""

import importlib.util
import pathlib
import unittest

_spec = importlib.util.spec_from_file_location(
    "junk_guard", pathlib.Path(__file__).with_name("junk-guard.py")
)
junk_guard = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(junk_guard)

reason = junk_guard.junk_reason


class Refused(unittest.TestCase):
    def test_agent_dirs_anywhere(self):
        for path in [
            ".agents/settings.json",
            ".claude/settings.json",
            "docs/.agents/notes.md",
            "examples/gallery/.claude/local.json",
            ".AGENTS/x.md",
            "ui/.Claude/y.md",
        ]:
            self.assertIsNotNone(reason(path), path)

    def test_agent_notes_anywhere(self):
        for path in [
            "note_for_agent.md",
            "note_for_agent2.txt",
            "docs/note_for_agent.md",
            "ui/NOTE_FOR_AGENT.txt",
            "note_for_agent/inner.md",
        ]:
            self.assertIsNotNone(reason(path), path)

    def test_root_scratch_notes_case_insensitive(self):
        for path in [
            "foo-spec.md",
            "FOO-SPEC.MD",
            "kit-census.md",
            "release-notes.md",
            "idea-Scratch.md",
            "x-tmp.md",
            "X-TMP.MD",
        ]:
            self.assertIsNotNone(reason(path), path)

    def test_existing_patterns_still_refused(self):
        for path in ["build.log", "dist/app.js", "review-artifacts/shot.png"]:
            self.assertIsNotNone(reason(path), path)


class Allowed(unittest.TestCase):
    def test_normal_files(self):
        for path in [
            "AGENTS.md",
            "README.md",
            "CHANGELOG.md",
            "CONTRIBUTING.md",
            "Cargo.toml",
            "ui/theme.slint",
            "src/lib.rs",
            "tools/junk-guard.py",
            "tools/test-junk-guard.py",
            ".github/workflows/ci.yml",
        ]:
            self.assertIsNone(reason(path), path)

    def test_scratch_names_below_root_are_docs(self):
        for path in [
            "docs/release-notes.md",
            "docs/design-spec.md",
            "docs/pkg/kit-census.md",
        ]:
            self.assertIsNone(reason(path), path)

    def test_near_miss_names(self):
        for path in [
            "agents.md",
            "claude.md",
            "docs/agents/guide.md",
            "notes.md",
            "spec.md",
        ]:
            self.assertIsNone(reason(path), path)


if __name__ == "__main__":
    unittest.main()
