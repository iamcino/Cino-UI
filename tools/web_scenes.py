#!/usr/bin/env python3
"""Draw the scenes of the materials for web pages, into web/scenes/*.avif.

    python tools/web_scenes.py                 # all of them
    python tools/web_scenes.py hearth lacquer  # only some: setup, hearth, lacquer

setup    the kit draws them (src/draw/scene/web.rs), the same scenes as in the setup window,
         at rest and with a clear sky
hearth   the fire of Cinder, from themes/cinder/hearth.svg. A Chromium draws it: the one
         named by CHROME, or the first on the path
lacquer  Tết. Its sky is part of the picture, so it is cut from the painting of the
         slides (tools/deck_art.py)

Needs Pillow with AVIF. Run it when a scene changes; the pictures are committed.
"""
import itertools
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / "web" / "scenes"
SIZE = (1520, 1000)
MODES = ("light", "dark")
# Name of the picture, classes of hearth.svg, part of it.
HEARTH = (
    ("cinder-{}", "", None),
    ("cinder-lit-{}", "lit", None),
    ("cinder-ash-{}", "empty", None),
    ("cinder-hearth-{}", "bare", (760, 410, 1400, 950)),
    ("cinder-hearth-lit-{}", "bare lit", (760, 410, 1400, 950)),
)


def keep(picture, name, quality=60):
    out = OUT / f"{name}.avif"
    picture.save(out, quality=quality, speed=2)
    print(f"{out.relative_to(ROOT)}  {out.stat().st_size // 1024} KB")


def setup(tmp):
    subprocess.run(
        ["cargo", "test", "--release", "--features", "gpu", "--lib", "web_scenes", "--", "--ignored"],
        cwd=ROOT, check=True, env={**os.environ, "SCENE_WEB": str(tmp)},
    )
    raw = sorted(tmp.glob("*.rgba"))
    if not raw:
        raise SystemExit("no scene was drawn")
    for path in raw:
        keep(Image.frombytes("RGBa", SIZE, path.read_bytes()).convert("RGBA"), path.stem)


def hearth(tmp):
    names = ("google-chrome", "chromium", "chromium-browser", "chrome", "msedge")
    chrome = os.environ.get("CHROME") or next(filter(None, map(shutil.which, names)), None)
    if not chrome:
        raise SystemExit("no Chromium found: name one in CHROME")
    svg = (ROOT / "themes" / "cinder" / "hearth.svg").read_text(encoding="utf-8")

    def draw(job):
        mode, (name, classes, part) = job
        folder = tmp / name.format(mode)
        folder.mkdir()
        page, shot = folder / "page.html", folder / "shot.png"
        drawing = svg.replace("<svg ", f'<svg class="{mode} {classes}" ', 1)
        page.write_text(f"<!DOCTYPE html><meta charset=utf-8><style>body{{margin:0}}svg{{display:block}}</style>{drawing}", encoding="utf-8")
        subprocess.run(
            [chrome, "--headless", "--no-sandbox", "--hide-scrollbars", "--force-device-scale-factor=1",
             "--default-background-color=00000000", f"--window-size={SIZE[0]},{SIZE[1]}",
             f"--user-data-dir={folder / 'profile'}", f"--screenshot={shot}", page.as_uri()],
            check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        picture = Image.open(shot).convert("RGBA").crop((0, 0, *SIZE))
        keep(picture.crop(part) if part else picture, name.format(mode))

    with ThreadPoolExecutor(4) as pool:
        list(pool.map(draw, itertools.product(MODES, HEARTH)))


def lacquer(_tmp):
    for mode in MODES:
        picture = Image.open(ROOT / "web" / "slides" / "art" / f"painting-tet-{mode}.webp").convert("RGB")
        width, height = picture.size
        picture = picture.crop((0, height - width * 12 // 17, width, height))
        keep(picture.resize((1700, 1200), Image.LANCZOS), f"tet-{mode}", 55)


def main():
    jobs = {"setup": setup, "hearth": hearth, "lacquer": lacquer}
    wanted = sys.argv[1:] or list(jobs)
    if not set(wanted) <= set(jobs):
        raise SystemExit(__doc__)
    OUT.mkdir(exist_ok=True)
    for name in wanted:
        with tempfile.TemporaryDirectory() as tmp:
            jobs[name](pathlib.Path(tmp))


if __name__ == "__main__":
    main()
