"""CLI negative fixtures and resolved-edge regression coverage."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import feature_check


class FeatureTests(unittest.TestCase):
    def test_manifest_negatives(self):
        cases = [
            '[dependencies]\nslint={version="1",features=["system-tray"]}',
            '[target.\'cfg(windows)\'.build-dependencies]\ns={package="slint",version="1",features=["system-tray"]}',
            '[dependencies]\ns={package="slint",version="1",optional=true}\n[features]\nbad=["s?/system-tray"]',
            '[workspace.dependencies]\ns={package="slint",version="1"}\n[dependencies]\ns={workspace=true}\n[features]\nbad=["s/system-tray"]',
        ]
        for body in cases:
            with self.subTest(body=body), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                (root / "Cargo.toml").write_text('[package]\nname="scratch"\nversion="0.1.0"\n' + body, encoding="utf-8")
                result = subprocess.run([sys.executable, str(Path(feature_check.__file__)), "--root", tmp], capture_output=True)
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertIn(b"FORBIDDEN", result.stdout)

    def test_transitive_feature_cli(self):
        # A real, network-free Cargo graph: the root enables bridge/default,
        # which enables slint/system-tray through a transitive feature edge.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name, body in {
                "app": '[dependencies]\nbridge={path="../bridge"}',
                "bridge": '[dependencies]\nslint={path="../slint"}\n[features]\ndefault=["slint/system-tray"]',
                "slint": '[features]\nsystem-tray=[]',
            }.items():
                folder = root / name
                (folder / "src").mkdir(parents=True)
                (folder / "src/lib.rs").write_text("", encoding="utf-8")
                (folder / "Cargo.toml").write_text(f'[package]\nname="{name}"\nversion="0.1.0"\n' + body, encoding="utf-8")
            # Keep the bridge outside the scanned root, like a registry dependency.
            app = root / "app"
            lock = subprocess.run(["cargo", "generate-lockfile", "--manifest-path", str(app / "Cargo.toml"), "--offline"], capture_output=True)
            self.assertEqual(lock.returncode, 0, lock.stderr)
            self.assertEqual(feature_check.manifest_findings(app, {"slint": ["system-tray"]}), [])
            result = subprocess.run([sys.executable, str(Path(feature_check.__file__)), "--root", str(app)], capture_output=True)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn(b"cargo tree: slint/system-tray", result.stdout)
            (root / "bridge/Cargo.toml").write_text('[package]\nname="bridge"\nversion="0.1.0"\n[dependencies]\nslint={path="../slint"}', encoding="utf-8")
            result = subprocess.run([sys.executable, str(Path(feature_check.__file__)), "--root", str(app)], capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)

    def test_graph_failure_is_error(self):
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, "Cargo.toml").write_text('[package]\nname="broken"\nversion="0.1.0"', encoding="utf-8")
            result = subprocess.run([sys.executable, str(Path(feature_check.__file__)), "--root", tmp], capture_output=True)
            self.assertEqual(result.returncode, 2)


if __name__ == "__main__":
    unittest.main()
