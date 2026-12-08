# -*- coding: utf-8 -*-
"""Pixel asserts for the frameless chrome corners.

  python tools/pixel_assert.py --chrome shot.png --hover shot.png --contrast shot.png

Corner triangles of a snapshot must be transparent. An OS capture compares
those triangles with the desktop margin. Close-hover red must stay inside
the 8px arc (r-window; was 14px before the K2 token change). label2 swatches
on the four surfaces must composite to a ratio >= 5.0.
"""
from __future__ import annotations

import argparse
import json
import struct
import sys
import zlib
from pathlib import Path


def read_png(path: Path):
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit(f"not a png: {path}")
    pos = 8
    width = height = None
    idat = b""
    while pos < len(data):
        length = struct.unpack(">I", data[pos : pos + 4])[0]
        kind = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if kind == b"IHDR":
            width, height = struct.unpack(">II", chunk[:8])
        elif kind == b"IDAT":
            idat += chunk
        elif kind == b"IEND":
            break
    raw = zlib.decompress(idat)
    stride = width * 4
    rows = []
    i = 0
    for _ in range(height):
        filt = raw[i]
        i += 1
        row = bytearray(raw[i : i + stride])
        i += stride
        if filt != 0:
            raise SystemExit(f"unsupported png filter {filt} in {path}")
        rows.append(row)
    return width, height, rows


def pixel(rows, x, y):
    row = rows[y]
    i = x * 4
    return row[i], row[i + 1], row[i + 2], row[i + 3]


def load_meta(path: Path):
    meta_path = Path(str(path) + ".json")
    if not meta_path.is_file():
        meta_path = path.with_suffix(".png.json")
    if meta_path.is_file():
        return json.loads(meta_path.read_text(encoding="utf-8-sig"))
    return {"margin": 0, "scale": 1.0, "capture": "snapshot"}


def lin(channel):
    c = channel / 255.0
    if c <= 0.04045:
        return c / 12.92
    return ((c + 0.055) / 1.055) ** 2.4


def luminance(rgb):
    r, g, b = rgb
    return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)


def ratio(a, b):
    hi, lo = max(luminance(a), luminance(b)), min(luminance(a), luminance(b))
    return (hi + 0.05) / (lo + 0.05)


def outside_arc(x, y, width, radius):
    cx = width - radius
    cy = radius
    dx = x - cx
    dy = y - cy
    return dx * dx + dy * dy > radius * radius


def check_corners(path: Path, failures):
    width, height, rows = read_png(path)
    meta = load_meta(path)
    margin = int(meta.get("margin", 0))
    scale = float(meta.get("scale", 1.0))
    radius = 8.0 * scale
    # Window content starts after the OS margin.
    samples = [
        (margin + 1, margin + 1, "tl"),
        (width - margin - 2, margin + 1, "tr"),
        (margin + 1, height - margin - 2, "bl"),
        (width - margin - 2, height - margin - 2, "br"),
    ]
    ok = True
    detail = []
    for x, y, name in samples:
        r, g, b, a = pixel(rows, x, y)
        if meta.get("capture") == "os" and margin:
            # Desktop pixel just outside the window, same corner.
            if name == "tl":
                ox, oy = 1, 1
            elif name == "tr":
                ox, oy = width - 2, 1
            elif name == "bl":
                ox, oy = 1, height - 2
            else:
                ox, oy = width - 2, height - 2
            pr, pg, pb, pa = pixel(rows, ox, oy)
            dist = abs(r - pr) + abs(g - pg) + abs(b - pb)
            detail.append(f"{name} {dist}")
            if dist > 24:
                ok = False
        else:
            detail.append(f"{name} a={a}")
            if a > 12:
                ok = False
    # The top-right sample must sit outside the arc.
    tr_x = width - margin - 2
    tr_y = margin + 1
    if not outside_arc(tr_x - margin, tr_y - margin, width - 2 * margin, radius):
        ok = False
        detail.append("tr-not-outside-arc")
    print(("PASS" if ok else "FAIL") + " corner-crescent " + " ".join(detail))
    if not ok:
        failures.append("corner-crescent")


def close_red(r, g, b):
    return r > 180 and g < 80 and b < 80


def check_hover(path: Path, failures):
    width, height, rows = read_png(path)
    meta = load_meta(path)
    margin = int(meta.get("margin", 0))
    scale = float(meta.get("scale", 1.0))
    radius = 8.0 * scale
    inner_w = width - 2 * margin
    # Pixel in the corner triangle, outside the arc.
    ox = int(inner_w - 2)
    oy = 1
    r, g, b, a = pixel(rows, margin + ox, margin + oy)
    outside_ok = not close_red(r, g, b)
    # Pixel inside the arc and inside the 46px close button.
    ix = int(inner_w - 24 * scale)
    iy = int(16 * scale)
    ir, ig, ib, ia = pixel(rows, margin + ix, margin + iy)
    inside_ok = close_red(ir, ig, ib)
    ok = outside_ok and inside_ok and outside_arc(ox, oy, inner_w, radius)
    print(
        ("PASS" if ok else "FAIL")
        + f" close-hover outside={r,g,b,a} inside={ir,ig,ib,ia}"
    )
    if not ok:
        failures.append("close-hover")


def check_contrast(path: Path, failures):
    width, height, rows = read_png(path)
    meta = load_meta(path)
    margin = int(meta.get("margin", 0))
    scale = float(meta.get("scale", 1.0))
    # Cells at logical (40,40) size 280x140, swatch inset 16 size 48.
    cells = [
        (40, 40, "window"),
        (360, 40, "sidebar"),
        (40, 220, "group"),
        (360, 220, "group-alt"),
    ]
    worst = 99.0
    worst_name = ""
    ok = True
    parts = []
    for x, y, name in cells:
        sx = margin + int((x + 16 + 24) * scale)
        sy = margin + int((y + 16 + 24) * scale)
        bx = margin + int((x + 200) * scale)
        by = margin + int((y + 80) * scale)
        if sx >= width or sy >= height or bx >= width or by >= height:
            ok = False
            parts.append(f"{name} oob")
            continue
        sw = pixel(rows, sx, sy)[:3]
        bg = pixel(rows, bx, by)[:3]
        value = ratio(sw, bg)
        parts.append(f"{name} {value:.2f}")
        if value < worst:
            worst = value
            worst_name = name
        if value < 5.0:
            ok = False
    print(("PASS" if ok else "FAIL") + f" label2 worst {worst:.2f} {worst_name} " + " ".join(parts))
    if not ok:
        failures.append("label2")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--chrome")
    parser.add_argument("--hover")
    parser.add_argument("--contrast")
    args = parser.parse_args()
    failures = []
    if args.chrome:
        check_corners(Path(args.chrome), failures)
    if args.hover:
        check_hover(Path(args.hover), failures)
    if args.contrast:
        check_contrast(Path(args.contrast), failures)
    if failures:
        print("failed: " + ", ".join(failures))
        return 1
    print("pixel-assert passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
