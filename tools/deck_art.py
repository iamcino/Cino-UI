#!/usr/bin/env python3
"""Draw the pictures of the presentation kit, into web/slides/art/*.webp.

    python tools/deck_art.py

The kit draws them (src/draw/scene/deck.rs): one painting for each material, with open
sky over the land for words, and a key, a card and two bars. Needs Pillow. Run it
when a scene or a surface changes; the pictures are committed.
"""
import io
import itertools
import os
import pathlib
import subprocess
import sys
import tempfile

from PIL import Image, ImageChops, ImageDraw, ImageStat

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / "web" / "slides" / "art"
NAMES = ["porcelain", "glass", "paper", "ink", "christmas", "tet", "cinder"]
SHEET = {(1, 0): "#fafbffe0", (1, 1): "#181d3ce0", (3, 0): "#f8f8f6c8", (3, 1): "#1b1b23c8"}
WIDTH = 2660
# Clouds and birds that would sit behind the words, in pixels of the scene.
CLEAR = {0: (320, 0, 500, 88), 2: (425, 0, 615, 80), 3: (360, 36, 460, 118)}


def one_hue(picture):
    """The same light and dark in a single hue that WebP can hold. Coal and ash are nearly
    grey, and the steps of its colour would turn them into green and brown patches."""
    light = picture.convert("L")
    low, high = light.getextrema()
    mean = [m - ImageStat.Stat(light).mean[0] for m in ImageStat.Stat(picture.convert("RGB")).mean]
    ramp = Image.linear_gradient("L").resize((64, 64)).point(lambda v: low + v * (high - low) // 255)

    def tinted(grey, tint):
        return Image.merge("RGB", [grey.point(lambda v, t=t: v + t) for t in tint])

    def holds(tint):  # from the darkest to the lightest it comes back in one hue
        file = io.BytesIO()
        tinted(ramp, tint).save(file, "WEBP", quality=80)
        r, g, b = Image.open(file).convert("RGB").split()
        spans = [ImageChops.subtract(x, g, 1, 128).getextrema() for x in (r, b)]
        return all(most - least <= 1 for least, most in spans)

    near = itertools.product(*[range(round(m) - 3, round(m) + 4) for m in mean])
    by_miss = sorted(near, key=lambda t: sum((a - b) ** 2 for a, b in zip(t, mean)))
    return tinted(light, next(t for t in by_miss if holds(t))).convert("RGBA")


def painting(k, raw):
    """The scene at the foot of its ground, and more sky above it."""
    back, scene = raw["ground"].convert("RGBA"), raw["scene"]
    if k == 6:
        back = one_hue(back)
        # The hills of charcoal are a surface, with room for a shadow around it
        scene = scene.crop((96, 96, scene.width - 96, scene.height - 96))
    if k in CLEAR:
        scene.paste((0, 0, 0, 0), tuple(v * 4 for v in CLEAR[k]))
    if k == 1:  # the ribbon comes out of the sky, not out of a line
        rise = Image.linear_gradient("L").resize((scene.width, 400))
        alpha = scene.getchannel("A")
        alpha.paste(ImageChops.multiply(alpha.crop((0, 0, scene.width, 400)), rise), (0, 0))
        scene.putalpha(alpha)
    top = back.height - scene.height
    back.alpha_composite(scene, (0, top))
    if k == 5:  # its sky is lacquer and part of the scene: carry it on upwards
        sky = scene.crop((0, 0, scene.width, top // 2))
        back.paste(sky, (0, 0))
        back.paste(sky.transpose(Image.Transpose.FLIP_TOP_BOTTOM), (0, top - sky.height))
    return back.convert("RGB").resize((WIDTH, round(back.height * WIDTH / back.width)), Image.LANCZOS)


def card(k, dark, im):
    """Glass is frosted under words, and ink gets a sheet of its own paper."""
    if (k, dark) not in SHEET:
        return im
    under = Image.new("RGBA", im.size)
    box = (49, 49, im.width - 50, im.height - 50)
    ImageDraw.Draw(under).rounded_rectangle(box, 36 if k == 1 else 4, fill=SHEET[k, dark])
    return Image.alpha_composite(under, im)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    raw = {}
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(
            ["cargo", "test", "--release", "--features", "gpu", "--lib", "deck_art", "--", "--ignored"],
            cwd=ROOT, check=True, env={**os.environ, "DECK_ART": tmp},
        )
        for path in pathlib.Path(tmp).glob("*.rgba"):
            name, which, size = path.stem.split("-")
            size = tuple(map(int, size.split("x")))
            picture = Image.frombytes("RGBa", size, path.read_bytes()).convert("RGBA")
            raw.setdefault((int(which[0]), int(which[1])), {})[name] = picture
            path.unlink()
    if len(raw) != 14:
        raise SystemExit("the kit did not draw every material")
    for (k, dark), parts in sorted(raw.items()):
        done = {n: parts[n] for n in ("key", "bar", "off")}
        done["card"] = card(k, dark, parts["card"])
        done["painting"] = painting(k, parts)
        for name, picture in done.items():
            out = OUT / f"{name}-{NAMES[k]}-{'dark' if dark else 'light'}.webp"
            picture.save(out, quality=80, method=6)
    print(f"{len(list(OUT.glob('*.webp')))} pictures, {sum(p.stat().st_size for p in OUT.glob('*.webp')) // 1024} KB")


if __name__ == "__main__":
    sys.exit(main())
