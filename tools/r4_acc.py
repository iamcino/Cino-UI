# -*- coding: utf-8 -*-
"""R4-ACC-01..04 for the frameless chrome geometry.

The zones live in ui/chrome.slint. These cases check that geometry and the
source markers the shell, title bar, and resize frame must keep.

  python tools/r4_acc.py
"""
from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CHROME = ROOT / "ui" / "chrome.slint"
GALLERY = ROOT / "examples" / "gallery" / "ui" / "gallery.slint"
CORNER = 8
EDGE = 5
RADIUS = 14
CLOSE_W = 46
CLOSE_H = 44


def zones(width, height, border_width, maximized):
    """Shell-inner resize zones. border-width is subtracted on every side."""
    inset = 0 if maximized else border_width
    return {
        "top": (inset + CORNER, inset, width - 2 * inset - 2 * CORNER, EDGE),
        "bottom": (inset + CORNER, height - inset - EDGE, width - 2 * inset - 2 * CORNER, EDGE),
        "left": (inset, inset + CORNER, EDGE, height - 2 * inset - 2 * CORNER),
        "right": (width - inset - EDGE, inset + CORNER, EDGE, height - 2 * inset - 2 * CORNER),
        "tl": (inset, inset, CORNER, CORNER),
        "tr": (width - inset - CORNER, inset, CORNER, CORNER),
        "bl": (inset, height - inset - CORNER, CORNER, CORNER),
        "br": (width - inset - CORNER, height - inset - CORNER, CORNER, CORNER),
    }


def overlaps(a, b):
    ax, ay, aw, ah = a
    bx, by, bw, bh = b
    return ax < bx + bw and bx < ax + aw and ay < by + bh and by < ay + ah


def outside_top_right_arc(x, y, width, radius):
    """True when (x, y) sits in the top-right corner square and outside the arc."""
    cx = width - radius
    cy = radius
    if x < cx or y > cy:
        return False
    dx = x - cx
    dy = y - cy
    return dx * dx + dy * dy > radius * radius


def shell_radius(maximized):
    return 0 if maximized else RADIUS


def shell_border(maximized):
    return 0 if maximized else 1


def main():
    chrome = CHROME.read_text(encoding="utf-8")
    gallery = GALLERY.read_text(encoding="utf-8")
    failures = []

    def check(name, cond, detail):
        if cond:
            print(f"PASS {name}")
        else:
            failures.append(name)
            print(f"FAIL {name} {detail}")

    # R4-ACC-01: the close hover occupies the top-right arc, so the shell
    # must clip. The outer pixel of that button is outside the 14px arc.
    width = 880
    outer = outside_top_right_arc(width - 1, 0, width, RADIUS)
    inner = outside_top_right_arc(width - RADIUS, RADIUS, width, RADIUS)
    check(
        "R4-ACC-01",
        outer
        and not inner
        and "clip: true" in chrome
        and "Theme.r-window" in chrome
        and "root.maximized ? 0px : Theme.r-window" in chrome,
        (outer, inner),
    )

    # R4-ACC-02: the 8x8 top-right zone overlaps the close button, and the
    # frame is stacked above the shell that holds TitleBar and Sidebar.
    tr = zones(width, 620, 1, False)["tr"]
    close = (width - CLOSE_W, 0, CLOSE_W, CLOSE_H)
    check(
        "R4-ACC-02",
        tr[2] == 8
        and tr[3] == 8
        and overlaps(tr, close)
        and "z: 1" in chrome
        and "WindowMoveArea" in chrome
        and "property <length> corner: 8px" in chrome,
        tr,
    )

    # R4-ACC-03: maximized resets radius and border-width to 0.
    check(
        "R4-ACC-03",
        shell_radius(False) == 14
        and shell_radius(True) == 0
        and shell_border(False) == 1
        and shell_border(True) == 0
        and "root.maximized ? 0px : 1px" in chrome
        and "maximized: root.maximized" in gallery,
        (shell_radius(True), shell_border(True)),
    )

    # R4-ACC-04: at border-width 1px every corner zone is an 8x8 inside the
    # window, and every edge is inset by that same border-width.
    w, h, bw = 880, 620, 1
    z = zones(w, h, bw, False)
    corners_ok = True
    for name in ("tl", "tr", "bl", "br"):
        x, y, zw, zh = z[name]
        if not (zw == 8 and zh == 8 and x >= 0 and y >= 0 and x + zw <= w and y + zh <= h):
            corners_ok = False
    edges_ok = (
        z["top"][0] == bw + CORNER
        and z["top"][1] == bw
        and z["bottom"][1] == h - bw - EDGE
        and z["left"][0] == bw
        and z["right"][0] == w - bw - EDGE
    )
    check(
        "R4-ACC-04",
        corners_ok
        and edges_ok
        and "root.inset + root.corner" in chrome
        and "root.width - root.inset - root.corner" in chrome
        and "root.maximized ? 0px : root.border-width" in chrome,
        {k: z[k] for k in ("tl", "tr", "bl", "br", "top", "right")},
    )

    if failures:
        print("failed: " + ", ".join(failures))
        return 1
    print("r4-acc passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
