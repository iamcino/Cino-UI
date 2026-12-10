"""Exercise real CLI, git release, pin, and vendor fixtures."""
import hashlib
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest

import shadow_check


class ShadowTests(unittest.TestCase):
    def test_names_are_kit_exports(self):
        index = Path(shadow_check.__file__).resolve().parents[1] / "ui/index.slint"
        names = set()
        for group in re.findall(r'export\s*\{([^}]+)\}', index.read_text(encoding="utf-8")):
            names.update(n.strip() for n in group.split(","))
        self.assertLessEqual(shadow_check.SHADOW_NAMES, names)

    def test_cli_fixtures(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            kit = root / "kit"
            (kit / "ui").mkdir(parents=True)
            (kit / "src").mkdir()
            (kit / "Cargo.toml").write_text('[package]\nname="fixture-kit"\nversion="0.1.0"\n', encoding="utf-8")
            (kit / "ui/index.slint").write_text('export { TitleBar } from "chrome.slint";\n', encoding="utf-8")
            (kit / "ui/chrome.slint").write_text('export component TitleBar inherits Rectangle {}\n', encoding="utf-8")
            (kit / "src/windows.rs").write_text('// fixture\n', encoding="utf-8")
            def git(*args):
                result = subprocess.run(["git", "-C", str(kit), *args], capture_output=True)
                self.assertEqual(result.returncode, 0, result.stderr)
                return result.stdout.decode("utf-8").strip()
            git("init")
            git("config", "user.name", "Cino")
            git("config", "user.email", "duongtheson@proton.me")
            git("add", ".")
            git("commit", "-m", "fixture")
            commit = git("rev-parse", "HEAD")
            consumer = root / "consumer"
            vendor = consumer / "vendor/cino-ui"
            vendor.mkdir(parents=True)
            entries = []
            for rel in ("ui/index.slint", "ui/chrome.slint", "src/windows.rs"):
                data = shadow_check.blob(kit, commit, rel)
                dest = vendor / rel
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(data)
                entries.append(f'{hashlib.sha256(data).hexdigest()}  {rel}\n')
            manifest = "".join(entries).encode("utf-8")
            (vendor / "upstream-files.sha256").write_bytes(manifest)
            pin = f'kit-version: 0.1.0\ncommit: {commit}\nmanifest-sha256: {hashlib.sha256(manifest).hexdigest()}\nslint: 1.19.1\nedition: 1.18\n'
            (vendor / "KIT-VERSION").write_bytes(pin.encode("utf-8"))
            source = consumer / "app.slint"
            source.write_text('// component TitleBar {}\n/* component Page {} */\nimport { TitleBar } from "@cino-ui";\nexport { Page } from "@cino-ui";\n', encoding="utf-8")
            def run(expected, marker):
                result = subprocess.run([sys.executable, shadow_check.__file__, str(consumer), "--kit", str(kit)], capture_output=True)
                self.assertEqual(result.returncode, expected, result.stdout + result.stderr)
                self.assertIn(marker.encode(), result.stdout)
                print(f'fixture {marker}: exit {result.returncode}')
            run(0, "PASS")
            (vendor / "KIT-VERSION").write_bytes(pin.replace("\n", "\r\n").encode())
            run(0, "PASS")
            for name in sorted(shadow_check.SHADOW_NAMES):
                source.write_text(f'component\n{name} inherits Rectangle {{}}\n', encoding="utf-8")
                run(1, "SHADOW")
            source.write_text("", encoding="utf-8")
            target = vendor / "ui/chrome.slint"
            original = target.read_bytes()
            target.write_bytes(original + b"// local edit\n")
            run(1, "DRIFT")
            # Rehashing the edited vendor and pin cannot launder the changed bytes.
            forged = manifest.replace(hashlib.sha256(original).hexdigest().encode(), hashlib.sha256(target.read_bytes()).hexdigest().encode())
            (vendor / "upstream-files.sha256").write_bytes(forged)
            (vendor / "KIT-VERSION").write_bytes(pin.replace(hashlib.sha256(manifest).hexdigest(), hashlib.sha256(forged).hexdigest()).encode())
            run(1, "DRIFT")
            target.write_bytes(original)
            (vendor / "upstream-files.sha256").write_bytes(manifest)
            (vendor / "KIT-VERSION").write_bytes(pin.encode())
            extra = vendor / "extra.slint"
            extra.write_text("component TitleBar {}", encoding="utf-8")
            run(1, "unlisted vendor file")
            extra.unlink()
            (vendor / "KIT-VERSION").unlink()
            run(2, "ERROR")


if __name__ == "__main__":
    unittest.main()
