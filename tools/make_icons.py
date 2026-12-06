#!/usr/bin/env python3
"""Render an app's icons from its vector logo (Yeager's tools/make_icons.py,
made generic for cino-ui).

The SVG is rendered once at 1024 px (rsvg-convert, from librsvg) and every
size is reduced from that master directly, so each one is as sharp as the art
allows.

Writes into --out:
  <name>.ico   multi-size app / taskbar icon (16..256, every size native)
  <name>.png   256 px window icon / preview
  tray.bin     the tray icon at each small size + a rim mask + a logo mask,
               read by cino_ui::tray::TrayArt (the app lights the rim and
               repaints the logo in the UI accent while it is on)

The logo mask comes from the SVG path with id --logo-id (default "logo-path").
Without it the tray still lights the rim, but Recolor must be None.

Usage (from the app's repo root):
  python3 path/to/slint-ui/tools/make_icons.py --svg assets/logo/app.svg \
      --out assets/icons --name app
Needs: Pillow, numpy, rsvg-convert (apt install librsvg2-bin / MSYS2
mingw-w64-x86_64-librsvg).
"""
import argparse
import os
import re
import struct
import subprocess
import tempfile

import numpy as np
from PIL import Image, ImageFilter

# 16 px at 100% DPI up to 40 at 250%, plus 48/64 for larger setups.
TRAY_SIZES = [16, 20, 24, 32, 40, 48, 64]
ICO_SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]


def odd(n):
    # Pillow's rank filters crash on size 1, so never go below 3.
    return max(3, 2 * int(n) + 1)


def rasterize(svg_text, size):
    with tempfile.TemporaryDirectory() as tmp:
        src, out = os.path.join(tmp, "in.svg"), os.path.join(tmp, "out.png")
        with open(src, "w", encoding="utf-8") as f:
            f.write(svg_text)
        subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), src, "-o", out], check=True)
        return Image.open(out).convert("RGBA")


def logo_only(svg_text, path_id):
    """The SVG with just the logo path, in plain white: its alpha is the mask."""
    m = re.search(r'<path[^>]*\bid="%s"[^>]*>' % re.escape(path_id), svg_text)
    if not m:
        return None
    d = re.search(r'\bd="([^"]+)"', m.group(0)).group(1)
    view = re.search(r'viewBox="([^"]+)"', svg_text)
    view = view.group(1) if view else "0 0 512 512"
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view}"><path fill="#fff" d="{d}"/></svg>'


def rim(master, size):
    """Where the tray paints the accent while on: a bright line along the
    tile's edge with a soft glow falling inward, at least ~1.3 px wide at
    16 px so it survives the reduction. Rendered at 4x, returned at `size`."""
    ss = size * 4
    tile = np.array(master.resize((ss, ss), Image.LANCZOS).getchannel("A")).astype(np.float32)
    width = max(1.5, size / 14) * 4
    pad = int(width) + 2  # so the sides touching the canvas erode like corners
    padded = Image.fromarray(np.pad(tile, pad).astype(np.uint8)).filter(ImageFilter.MinFilter(odd(width)))
    eroded = np.array(padded).astype(np.float32)[pad:-pad, pad:-pad]
    line = np.clip(tile - eroded, 0, 255)
    glow = np.array(Image.fromarray(line.astype(np.uint8)).filter(ImageFilter.GaussianBlur(width * 1.2)))
    mask = np.maximum(line, np.minimum(glow.astype(np.float32), tile) * 0.7)
    return Image.fromarray(mask.round().astype(np.uint8), "L").resize((size, size), Image.LANCZOS)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--svg", required=True, help="the logo SVG")
    ap.add_argument("--out", required=True, help="output folder")
    ap.add_argument("--name", default="app", help="base name of the .ico/.png")
    ap.add_argument("--logo-id", default="logo-path", help="id of the SVG path recoloured in the tray")
    args = ap.parse_args()

    os.makedirs(args.out, exist_ok=True)
    with open(args.svg, encoding="utf-8") as f:
        svg = f.read()
    master = rasterize(svg, 1024)
    master.save(os.path.join(args.out, f"{args.name}-1024.png"), optimize=True)
    only = logo_only(svg, args.logo_id)
    logo = rasterize(only, 1024).getchannel("A") if only else None
    if logo is None:
        print(f'no <path id="{args.logo_id}"> in the SVG: tray.bin gets an empty logo mask')

    # Pass every render via append_images; with `sizes` alone Pillow would
    # just downscale the 256 px image for each entry.
    images = [master.resize((s, s), Image.LANCZOS) for s in ICO_SIZES]
    images[-1].save(os.path.join(args.out, f"{args.name}.ico"), format="ICO",
                    sizes=[(s, s) for s in ICO_SIZES], append_images=images[:-1])
    images[-1].save(os.path.join(args.out, f"{args.name}.png"))

    with open(os.path.join(args.out, "tray.bin"), "wb") as f:
        f.write(struct.pack("<I", len(TRAY_SIZES)))
        for s in TRAY_SIZES:
            f.write(struct.pack("<I", s))
            f.write(master.resize((s, s), Image.LANCZOS).tobytes())
            f.write(rim(master, s).tobytes())
            f.write((logo.resize((s, s), Image.LANCZOS) if logo else Image.new("L", (s, s))).tobytes())
    print("wrote", f"{args.name}.ico, {args.name}.png, {args.name}-1024.png, tray.bin to", args.out)


if __name__ == "__main__":
    main()
