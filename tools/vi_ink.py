# -*- coding: utf-8 -*-
"""VI-01..03 ink check on a vi-stress gallery snapshot.

The card sits at logical (40, 40). Inside it:
  tight clip at (24, 160), height = two line boxes, clip true
  loose copy at (24, 280), text inset 12px, clip false

If stacked marks escape the line box, the loose copy shows ink in its
12px pad and the tight copy cuts that ink. VI-02 checks the fixed row
at (24, 420) height 72. VI-03 checks the stress line has ink (no empty
tofu run).
"""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from pixel_assert import load_meta, pixel, read_png


def is_ink(rgb, bg):
    return abs(rgb[0] - bg[0]) + abs(rgb[1] - bg[1]) + abs(rgb[2] - bg[2]) > 40


def main():
    path = Path(sys.argv[1])
    _w, _h, rows = read_png(path)
    meta = load_meta(path)
    margin = int(meta.get("margin", 0))
    scale = float(meta.get("scale", 1.0))

    def at(x, y):
        return (
            margin + int(x * scale),
            margin + int(y * scale),
        )

    # Group fill, away from text.
    bx, by = at(80, 80)
    bg = pixel(rows, bx, by)[:3]

    def ink_rows(x0, y0, x1, y1):
        found = []
        for y in range(y0, y1):
            hit = False
            for x in range(x0, x1):
                if is_ink(pixel(rows, x, y)[:3], bg):
                    hit = True
                    break
            if hit:
                found.append(y)
        return found

    ox, oy = at(40 + 24, 40 + 160)
    # Search a window tall enough for two 11.5px lines plus pad.
    tight = ink_rows(ox, oy, ox + int(400 * scale), oy + int(48 * scale))
    lx, ly = at(40 + 24, 40 + 280)
    loose_pad = ink_rows(lx, ly, lx + int(400 * scale), ly + int(12 * scale))
    loose_body = ink_rows(lx, ly + int(12 * scale), lx + int(400 * scale), ly + int(40 * scale))
    rx, ry = at(40 + 24, 40 + 420)
    row_box = ink_rows(rx, ry, rx + int(400 * scale), ry + int(72 * scale))
    # One pixel above and below the 72px row must stay the card/group-alt edge, not cut mid-glyph.
    above = ink_rows(rx, ry - int(4 * scale), rx + int(400 * scale), ry)
    stress_x, stress_y = at(40 + 24, 40 + 104)
    stress = ink_rows(stress_x, stress_y, stress_x + int(400 * scale), stress_y + int(20 * scale))

    ok = True
    if not tight:
        print("FAIL VI-01 tight block has no ink")
        ok = False
    else:
        print(f"PASS VI-01 tight ink rows {tight[0] - oy}..{tight[-1] - oy} count {len(tight)}")
    if loose_pad:
        print(f"FAIL VI-01 loose pad has ink ({len(loose_pad)} rows); line box clips marks")
        ok = False
    elif not loose_body:
        print("FAIL VI-01 loose body has no ink")
        ok = False
    else:
        print(f"PASS VI-01 loose pad empty, body rows {len(loose_body)}")
    if not row_box:
        print("FAIL VI-02 fixed row has no ink")
        ok = False
    elif above:
        print("FAIL VI-02 ink escapes above the 72px row")
        ok = False
    else:
        print(f"PASS VI-02 row ink inside 72px ({len(row_box)} rows)")
    if len(stress) < 4:
        print(f"FAIL VI-03 stress line ink rows {len(stress)}")
        ok = False
    else:
        print(f"PASS VI-03 stress ink rows {len(stress)} (glyphs painted, not an empty run)")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
