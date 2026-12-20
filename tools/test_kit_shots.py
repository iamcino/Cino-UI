"""Negative fixtures only. No generated image is eligible for publication."""
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from PIL import Image, ImageDraw, ImageFont

import kit_shots as kit
from shot_metadata import write_sidecar
from shots_fresh import check_shot


class Rejections(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.path = self.root / next(iter(kit.ROWS))
        self.image = Image.new("RGB", (896, 636), "#202020")
        self.meta = kit.metadata(self.path.name)
        self.head = kit.git(kit.ROOT, "rev-parse", "HEAD")
        self.version = kit.package_version(kit.ROOT, self.head)

    def test_blank(self):
        self.image.save(self.path)
        with self.assertRaisesRegex(ValueError, "blank"):
            kit.pixels(self.path, self.meta)

    def test_wrong_theme(self):
        light = Image.linear_gradient("L").resize(self.image.size).point(lambda x: 150 + x // 3)
        light.save(self.path)
        with self.assertRaisesRegex(ValueError, "theme"):
            kit.pixels(self.path, self.meta)

    def test_stale_and_hash(self):
        self.image.save(self.path)
        write_sidecar(self.path, self.meta, dict(commit=self.head, kit_version=self.version))
        with self.assertRaisesRegex(ValueError, "kit_version"):
            check_shot(kit.ROOT, self.path, self.head, "0.0.0")
        self.path.write_bytes(self.path.read_bytes() + b"changed")
        with self.assertRaisesRegex(ValueError, "hash"):
            check_shot(kit.ROOT, self.path, self.head, self.version)

    def test_public_ip_pixels(self):
        draw = ImageDraw.Draw(self.image)
        draw.rectangle((200, 200, 800, 340), fill="white")
        font = ImageFont.truetype("arial.ttf" if os.name == "nt" else "DejaVuSans.ttf", 72)
        draw.text((220, 210), "8.8.8.8", font=font, fill="black")
        self.image.save(self.path)
        with self.assertRaisesRegex(ValueError, "IP|address"):
            kit.scan(self.path, self.image, self.meta)

    def test_no_ocr(self):
        with patch.dict(os.environ, {}, clear=True), patch.object(kit.shutil, "which", return_value=None):
            with self.assertRaisesRegex(ValueError, "OCR"):
                kit.scan(self.path, self.image, self.meta)

    def test_missing_row(self):
        with self.assertRaisesRegex(ValueError, "inventory"):
            kit.check(self.root, self.head, self.version)


if __name__ == "__main__":
    unittest.main()
