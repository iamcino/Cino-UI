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

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / "docs" / "images"
SCENES = ("overview", "notes", "settings", "glass", "phones")
PHONES = ("phone-home", "phone-library", "phone-schedule")


def run(*args, cwd=ROOT):
    subprocess.run([str(a) for a in args], cwd=cwd, check=True, stdout=subprocess.DEVNULL)


def main():
    gallery = ("cargo", "run", "-q", "-p", "cino-ui-gallery", "--")
    mobile = ("cargo", "run", "-q", "--features", "render", "--")
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        run("cargo", "build", "-q", "-p", "cino-ui-gallery")
        for screen in PHONES:
            run(*mobile, "--render", tmp, screen, cwd=ROOT / "examples" / "mobile")
        with concurrent.futures.ThreadPoolExecutor(3) as pool:
            jobs = [pool.submit(run, *gallery, "--showcase", tmp, "--phones", tmp, "--only", s) for s in SCENES]
            for job in jobs:
                job.result()
        OUT.mkdir(parents=True, exist_ok=True)
        for scene in SCENES:
            for png in sorted(tmp.glob(f"{scene}-*.png")):
                Image.open(png).convert("RGB").save(OUT / f"{png.stem}.webp", quality=90, method=6)
                print(f"docs/images/{png.stem}.webp")
    return 0


if __name__ == "__main__":
    sys.exit(main())
