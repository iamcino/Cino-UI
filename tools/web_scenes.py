#!/usr/bin/env python3
"""Draw the scenes of the materials for web pages, into web/scenes/*.avif.

    python tools/web_scenes.py

The kit draws them (src/scene/web.rs), the same scenes as in the setup window,
at rest and with a clear sky. Needs Pillow with AVIF. Run it when a scene
changes; the pictures are committed.
"""
import os
import pathlib
import subprocess
import tempfile

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / "web" / "scenes"
SIZE = (1520, 1000)


def main():
    OUT.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(
            ["cargo", "test", "--release", "--features", "gl", "--lib", "web_scenes", "--", "--ignored"],
            cwd=ROOT, check=True, env={**os.environ, "SCENE_WEB": tmp},
        )
        raw = sorted(pathlib.Path(tmp).glob("*.rgba"))
        if not raw:
            raise SystemExit("no scene was drawn")
        for path in raw:
            picture = Image.frombytes("RGBa", SIZE, path.read_bytes()).convert("RGBA")
            out = OUT / f"{path.stem}.avif"
            picture.save(out, quality=60, speed=2)
            print(f"{out.relative_to(ROOT)}  {out.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
