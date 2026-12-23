#!/usr/bin/env python3
"""Write ui/illustrations.slint: small block scenes in isometric view.

A scene is a list of rounded blocks and marks. Each block is cut into its
top, its two sides and the rounded corner between them, and every cut gets a
role, not a colour: the Slint side paints the roles from `Tone`, so a scene
takes the hue of the app and works in light and dark.

How to draw one more scene: write a function that returns blocks from back to
front, add it to SCENES, run this file, then look at it in the gallery.
Rules: plain blocks for the setting, one accent block for what the screen is
about, and a mark on that block only when the shape does not say it.

Needs fonttools. `--check` compares without writing.
"""
import math
import pathlib
import re
import sys

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.svgLib.path import parse_path
from fontTools.ttLib import TTFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "ui" / "illustrations.slint"
C30 = math.cos(math.radians(30))
CX, CY = 120.0, 100.0  # where the point 0, 0, 0 lands in the 240 x 200 frame
FONT = TTFont(ROOT / "ui" / "fonts" / "Inter-Bold.ttf")
FLUENT = (ROOT / "ui" / "fluent.slint").read_text(encoding="utf-8")


def iso(x, y, z=0.0):
    return CX + (x - y) * C30, CY + (x + y) * 0.5 - z


def poly(points):
    return "M" + "L".join(f"{x:.1f} {y:.1f}" for x, y in points) + "Z"


def rounded(w, d, r, steps=8):
    """Outline of a rounded rectangle around 0, 0 as (x, y, normal angle)."""
    out = []
    for cx, cy, start in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
        for i in range(steps + 1):
            a = start + 90 * i / steps
            out.append((cx * (w / 2 - r) + r * math.cos(math.radians(a)),
                        cy * (d / 2 - r) + r * math.sin(math.radians(a)), a))
    return out


def turned(outline):
    """The same outline turned an eighth, its foot towards the viewer."""
    k = math.sqrt(0.5)
    return [(k * (x + y), k * (y - x), (a - 45) % 360) for x, y, a in outline]


def shield(size, steps=14):
    """A shield, its point towards the viewer."""
    k = size / 2
    top = [(k * 0.84 * t, -k * (0.80 + 0.16 * (1 - abs(t)) ** 1.6)) for t in (-1 + 2 * i / steps for i in range(steps + 1))]
    side = [(k * 0.84 * (1 - (i / steps) ** 2.3), k * (-0.80 + 1.86 * (i / steps))) for i in range(1, steps + 1)]
    pts = top + side + [(-x, y) for x, y in reversed(side[:-1])]
    out = []
    for i, (x, y) in enumerate(pts):
        (ax, ay), (bx, by) = pts[i - 1], pts[(i + 1) % len(pts)]
        out.append((x, y, math.degrees(math.atan2(-(bx - ax), by - ay)) % 360))
    return turned(out)


class Scene:
    def __init__(self):
        self.parts = []
        self.piece = 0

    def add(self, role, commands):
        self.parts.append((commands, role, self.piece))

    def block(self, x, y, z, outline, h, kind="plain", hole=None):
        """`outline` around x, y; the block stands on z and is h tall."""
        base = {"plain": 0, "accent": 10}[kind]
        top = [iso(x + a, y + b, z + h) for a, b, _ in outline]
        # Side bands: normals from -45 to 135 degrees face the viewer.
        n = len(outline)
        facing = [((outline[i][2] + 45) % 360) for i in range(n)]
        start = min((i for i in range(n) if facing[i] <= 180), key=lambda i: facing[i])
        order = [(start + i) % n for i in range(n)]
        seen = [i for i in order if facing[i] <= 180.01]
        low = {i: (top[i][0], top[i][1] + h) for i in seen}
        whole = [top[i] for i in seen] + [low[i] for i in reversed(seen)]
        self.add(base + 1, poly(whole))
        for band, (lo, hi) in enumerate(((0, 45), (45, 135), (135, 180))):
            run = [i for i in seen if lo <= facing[i] <= hi]
            if run:
                first, last = seen.index(run[0]), seen.index(run[-1])
                run = seen[max(0, first - 1):last + 1] if band else run
                self.add(base + (2, 3, 1)[band], poly([top[i] for i in run] + [low[i] for i in reversed(run)]))
        if hole:
            self.add(base, poly(top) + poly([iso(x + a, y + b, z + h) for a, b, _ in reversed(hole)]))
            return
        # The edge of the top catches the light: a rim, and the top inside it.
        self.add(base + 4, poly(top))
        size = max(abs(v) for a, b, _ in outline for v in (a, b))
        inner = 1 - 0.9 / size
        self.add(base, poly([iso(x + a * inner, y + b * inner, z + h) for a, b, _ in outline]))

    def shadow(self, x, y, z, outline, grow=0.0, soft=7.0):
        """A soft shadow on height z: thin layers, each a little larger."""
        size = max(abs(v) for a, b, _ in outline for v in (a, b))
        for i in range(12):
            k = 1 + grow + (i - 5.5) * soft / 5.5 / size
            self.add(20, poly([iso(x + a * k + 3, y + b * k + 3, z) for a, b, _ in outline]))

    def _mark(self, x, y, z, draw, box, scale, role, facing=False):
        cx, cy = (box[0] + box[2]) / 2, (box[1] + box[3]) / 2
        sx, sy = scale
        ox, oy = iso(x, y, z)
        a, b, c, d = C30 * sx, 0.5 * sx, -C30 * sy, 0.5 * sy
        if facing:  # turned an eighth, so that its foot points at the viewer
            a, b, c, d = 1.2247 * sx, 0.0, 0.0, 0.7071 * sy
        pen = SVGPathPen(None, ntos=lambda v: f"{v:.2f}".rstrip("0").rstrip("."))
        draw(TransformPen(pen, (a, b, c, d, ox - a * cx - c * cy, oy - b * cx - d * cy)))
        self.add(role, pen.getCommands())

    def letter(self, x, y, z, char, size, role):
        glyphs = FONT.getGlyphSet()
        glyph = glyphs[FONT.getBestCmap()[ord(char)]]
        pen = BoundsPen(glyphs)
        glyph.draw(pen)
        # Accented letters are built from parts: draw them out first.
        flat = DecomposingRecordingPen(glyphs)
        glyph.draw(flat)
        em = FONT["head"].unitsPerEm
        # Letters stand on one line, so the middle is that of a small x.
        box = (pen.bounds[0], 0, pen.bounds[2], em * 0.56)
        self._mark(x, y, z, flat.replay, box, (size / em, -size / em), role, True)

    def icon(self, x, y, z, name, size, role):
        path = re.search(rf'<IconData> {name}: {{ glyph: "([^"]+)"', FLUENT).group(1)
        self._mark(x, y, z, lambda pen: parse_path(path, pen), (0, 0, 20, 20), (size / 20, size / 20), role, True)

    def next(self):
        self.piece += 1


def keys():
    s = Scene()
    s.shadow(0, 0, -14, rounded(138, 98, 20), 0.06)
    s.block(0, 0, -14, rounded(138, 98, 20), 12)
    cap = rounded(36, 36, 9)
    letters = (("ă", "â", "đ"), ("ê", "ơ", "ư"))
    for row in range(2):
        for col in range(3):
            x, y = (col - 1) * 42, (row - 0.5) * 42
            if letters[row][col] == "ơ":
                continue
            s.block(x, y, -2, cap, 13)
            s.letter(x, y, 11, letters[row][col], 21, 21)
    s.next()
    # The key in use stands above the others.
    s.shadow(0, 21, -2, cap)
    s.next()
    s.block(0, 21, 26, cap, 13, "accent")
    s.letter(0, 21, 39, "ơ", 22, 22)
    return s


def download():
    s = Scene()
    s.shadow(0, 0, -22, rounded(120, 120, 22), 0.06)
    s.block(0, 0, -22, rounded(120, 120, 22), 10)
    cell = rounded(38, 38, 7)
    for level in range(2):
        s.next()
        for gx in (-1, 0, 1):
            for gy in (-1, 0, 1):
                if gx + gy + level > 1 or (gx, gy) == (0, 0) and level:
                    continue
                s.block(gx * 38, gy * 38, -12 + level * 20, cell, 20)
    s.next()
    # The part on its way down.
    s.block(0, 0, 46, cell, 20, "accent")
    s.icon(0, 0, 66, "download-filled", 25, 22)
    return s


def protect():
    s = Scene()
    s.shadow(0, 0, -24, rounded(128, 128, 24), 0.06)
    s.block(0, 0, -24, rounded(128, 128, 24), 9)
    s.next()
    s.shadow(0, 0, -15, rounded(104, 104, 20))
    s.block(0, 0, -2, rounded(104, 104, 20), 8)
    s.next()
    s.shadow(4, 0, 6, shield(82))
    s.block(0, 0, 28, shield(82), 13, "accent")
    s.icon(-3, -3, 41, "checkmark-filled", 40, 22)
    return s


def empty():
    s = Scene()
    s.shadow(0, 0, -30, rounded(108, 92, 12), 0.06)
    # An open box: the inside first, then the near walls and the edge.
    w, d, z = 47, 39, 16
    s.add(3, poly([iso(-w, -d, z), iso(w, -d, z), iso(w, d, z), iso(-w, d, z)]))
    s.add(5, poly([iso(-w, -d, z), iso(w, -d, z), iso(w, -d, z - 38), iso(-w, -d, z - 38)]))
    s.add(2, poly([iso(-w, -d, z), iso(-w, d, z), iso(-w, d, z - 38), iso(-w, -d, z - 38)]))
    s.block(0, 0, -30, rounded(108, 92, 12), 46, hole=rounded(94, 78, 6))
    s.next()
    s.block(0, 0, 40, rounded(34, 34, 9), 15, "accent")
    s.icon(0, 0, 55, "add-filled", 20, 22)
    return s


def done():
    s = Scene()
    s.shadow(0, 0, -26, rounded(120, 120, 22), 0.06)
    s.block(0, 0, -26, rounded(120, 120, 22), 10)
    s.next()
    s.block(0, 0, -16, rounded(92, 92, 46, 16), 9)
    s.next()
    s.block(0, 0, -7, rounded(72, 72, 36, 16), 20, "accent")
    s.icon(0, 0, 13, "checkmark-filled", 44, 22)
    return s


def vault():
    s = Scene()
    s.shadow(0, 0, -14, rounded(142, 92, 20), 0.06)
    s.block(0, 0, -14, rounded(142, 92, 20), 12)
    # Hidden letters: a row of dots behind the lock.
    for i in range(5):
        s.block((i - 2) * 24, -24, -2, rounded(15, 15, 7.5), 7)
    s.next()
    s.shadow(0, 14, -2, rounded(52, 44, 12))
    s.next()
    s.block(0, 14, 16, rounded(52, 44, 12), 18, "accent")
    s.icon(0, 14, 34, "lock-filled", 28, 22)
    return s


SCENES = [
    ("IllustrationKeys", keys, "Typing: a set of Vietnamese keys, one of them in use."),
    ("IllustrationDownload", download, "Downloading: a file put together from its parts."),
    ("IllustrationProtect", protect, "Protection: a shield above the thing it covers."),
    ("IllustrationEmpty", empty, "Nothing here yet: an open box and the first thing to put in it."),
    ("IllustrationDone", done, "Finished."),
    ("IllustrationVault", vault, "Kept safe: hidden letters behind a lock."),
]

HEAD = """// Block scenes for empty, first-start and finished pages.
//
// Written by tools/illustrations.py: change a scene there, not here.
// A scene has one accent block, for what the page is about; the rest is
// plain. Colours come from `Tone`, so a scene follows the accent and dark
// mode. The parts settle into place once and then stay still. An app only
// carries the scenes it imports.

import { Theme } from "theme.slint";
import { Motion, Curves } from "motion.slint";
import { Tone } from "stage.slint";

struct BlockPart {
    commands: string,
    // 0 to 4 plain (top, left, right, corner, rim), 10 to 14 accent, 20 shadow,
    // 21 a mark on plain, 22 a mark on accent.
    role: int,
    piece: int,
}

component BlockScene {
    in property <[BlockPart]> parts;
    in property <string> label;
    // Off: the accent block loses its colour and settles down.
    in property <bool> active: true;
    private property <float> rest: root.active ? 0 : 1;
    animate rest { duration: Motion.slow * 1.6; easing: Curves.decelerate; }
    preferred-width: 240px;
    preferred-height: 200px;
    accessible-role: image;
    accessible-label: root.label;
    private property <bool> settled;
    init => { root.settled = true; }
    private property <bool> dark: Theme.dark;
    private property <bool> hc: Theme.high-contrast;
    private property <length> unit: min(root.width / 240, root.height / 200);
    pure function paint(role: int) -> brush {
        if (root.hc) {
            return role == 20 ? transparent : role == 21 ? Theme.label : role == 22 ? Theme.on-accent
                : role >= 10 ? Theme.accent-fill : Theme.window-bg;
        }
        if (role == 0) { return root.dark ? @linear-gradient(160deg, Tone.shade(0.50, 0.014) 0%, Tone.shade(0.41, 0.014) 100%) : @linear-gradient(160deg, #ffffff 0%, Tone.shade(0.955, 0.010) 100%); }
        if (role == 1) { return root.dark ? Tone.shade(0.345, 0.014) : Tone.shade(0.905, 0.018); }
        if (role == 2) { return root.dark ? Tone.shade(0.265, 0.012) : Tone.shade(0.825, 0.030); }
        if (role == 3) { return @linear-gradient(90deg, root.dark ? Tone.shade(0.345, 0.014) : Tone.shade(0.905, 0.018) 0%, root.dark ? Tone.shade(0.265, 0.012) : Tone.shade(0.825, 0.030) 100%); }
        if (role == 4) { return root.dark ? Tone.shade(0.62, 0.014) : #ffffff; }
        if (role == 5) { return root.dark ? Tone.shade(0.22, 0.012) : Tone.shade(0.87, 0.024); }
        if (role == 10) { return @linear-gradient(160deg, Tone.flood.mix(#ffffff, 0.84) 0%, Tone.flood 100%); }
        if (role == 11) { return Tone.flood.mix(#000000, 0.84); }
        if (role == 12) { return Tone.flood.mix(#000000, 0.66); }
        if (role == 13) { return @linear-gradient(90deg, Tone.flood.mix(#000000, 0.84) 0%, Tone.flood.mix(#000000, 0.66) 100%); }
        if (role == 14) { return Tone.flood.mix(#ffffff, 0.55); }
        if (role == 20) { return root.dark ? #00000014 : Tone.shade(0.40, 0.07).with-alpha(0.022); }
        return role == 21 ? Tone.shade(root.dark ? 0.80 : 0.55, 0.02) : Tone.on-flood;
    }
    for part in root.parts: Path {
        x: (root.width - self.width) / 2;
        y: (root.height - self.height) / 2 + (root.settled ? 0px : -14 * part.piece * root.unit)
            + (part.role != 20 && part.role >= 10 && part.role != 21 ? 21 * root.rest * root.unit : 0px);
        width: 240 * root.unit;
        height: 200 * root.unit;
        viewbox-width: 240;
        viewbox-height: 200;
        commands: part.commands;
        fill: root.paint(root.active || part.role == 20 || part.role < 10 ? part.role : part.role == 22 ? 21 : part.role - 10);
        stroke: Theme.label;
        stroke-width: root.hc && part.role < 20 ? 1px : 0px;
        opacity: root.settled || part.piece == 0 ? 1 : 0;
        animate y { duration: root.settled && root.rest == 0 ? Motion.slow * 2 : 0ms; easing: Curves.decelerate; }
        animate opacity { duration: Motion.slow; easing: Curves.standard; }
    }
}
"""


def main():
    text = HEAD
    for name, make, note in SCENES:
        rows = "".join(f'        {{ commands: "{c}", role: {r}, piece: {p} }},\n' for c, r, p in make().parts)
        text += f"\n// {note}\nexport component {name} inherits BlockScene {{\n    parts: [\n{rows}    ];\n}}\n"
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            sys.exit("ui/illustrations.slint is out of date: run tools/illustrations.py")
        print("illustrations ok")
        return
    OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"{len(SCENES)} scenes, {len(text) // 1024} KB")


main()
