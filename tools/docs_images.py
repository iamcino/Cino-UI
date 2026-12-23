"""Draw the pictures used by the README and docs, into docs/images/*.webp.

    python tools/docs_images.py

Builds the gallery and the phone sample, draws them without a screen
(cino_ui::render) and saves WebP. Needs Pillow. Run it when the look of the
kit changes; the pictures are committed.
"""
import concurrent.futures
import pathlib
import subprocess
import sys
import tempfile

from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / "docs" / "images"
SCENES = ("overview", "notes", "settings", "glass", "small", "phones")
SETUPS = ("porcelain", "glass", "paper", "ink")
PHONES = ("phone-home", "phone-library", "phone-schedule")


def run(*args, cwd=ROOT):
    subprocess.run([str(a) for a in args], cwd=cwd, check=True, stdout=subprocess.DEVNULL)


def rounded(png, radius=18):
    """The window with round corners, as Windows shows it."""
    window = Image.open(png).convert("RGBA")
    mask = Image.new("L", [side * 4 for side in window.size])
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, mask.width - 1, mask.height - 1), radius * 4, fill=255)
    window.putalpha(mask.resize(window.size, Image.LANCZOS))
    return window


def four(tmp, variant, gap=24):
    """The four materials in one picture, two by two."""
    windows = [rounded(tmp / f"setup-{look}-{variant}.png") for look in SETUPS]
    wide, high = windows[0].size
    sheet = Image.new("RGBA", (wide * 2 + gap, high * 2 + gap))
    for i, window in enumerate(windows):
        sheet.paste(window, (i % 2 * (wide + gap), i // 2 * (high + gap)))
    return sheet.resize((sheet.width * 2 // 3, sheet.height * 2 // 3), Image.LANCZOS)


def main():
    gallery = ("cargo", "run", "-q", "-p", "cino-ui-gallery", "--")
    mobile = ("cargo", "run", "-q", "--features", "render", "--")
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        run("cargo", "build", "-q", "-p", "cino-ui-gallery")
        for screen in PHONES:
            run(*mobile, "--render", tmp, screen, cwd=ROOT / "examples" / "mobile")
        with concurrent.futures.ThreadPoolExecutor(3) as pool:
            jobs = [pool.submit(run, *gallery, "--showcase", tmp, "--phones", tmp, "--only", s) for s in ("setup", *(f"setup-{look}" for look in SETUPS), *SCENES)]
            for job in jobs:
                job.result()
        OUT.mkdir(parents=True, exist_ok=True)
        for scene in SCENES:
            for png in sorted(tmp.glob(f"{scene}-*.png")):
                Image.open(png).convert("RGB").save(OUT / f"{png.stem}.webp", quality=90, method=6)
                print(f"docs/images/{png.stem}.webp")
        for variant in ("dark-en", "dark-vi", "light-en", "light-vi"):
            rounded(tmp / f"setup-{variant}.png").save(OUT / f"setup-{variant}.webp", quality=90, method=6)
            four(tmp, variant).save(OUT / f"materials-{variant}.webp", quality=88, method=6)
            print(f"docs/images/setup-{variant}.webp, materials-{variant}.webp")
    return 0


if __name__ == "__main__":
    sys.exit(main())
