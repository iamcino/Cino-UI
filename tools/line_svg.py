# -*- coding: utf-8 -*-
"""Write the one-colour line glyphs of the pack icons as SVG.

Liquid Glass draws the pack icons as line art in the `Line` and `Clear` icon
styles. As Slint `Path` elements their thin strokes step visibly on FemtoVG
(the renderer Yeager and UDM use): a path edge gets a coverage ramp of only
1/ceil(scale) pixel. An SVG image is rasterised by resvg at the size it is
shown, with full anti-aliasing on every renderer, and `Image.colorize`
paints it in any theme colour. So every icon in ui/icons.slint with `parts`
gets two SVGs in ui/glyphs/line/, drawn in black for colorize:

  <name>.svg       the outline (stroke parts, and fill parts in `ink`)
  <name>-fill.svg  the duotone backdrop (fill parts in `glass-fill`)

  python tools/line_svg.py            write the files
  python tools/line_svg.py --check    fail if a file is missing or stale (CI)
  python tools/line_svg.py --selftest
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ICONS = ROOT / "ui" / "icons.slint"
OUT = ROOT / "ui" / "glyphs" / "line"
# 1.8 units of the 24-unit grid: 1.35px at 18px, 1.5px at 20px.
STROKE = "1.8"

_ENTRY = re.compile(r"^    out property <IconData> ([\w-]+): \{\n(.*?)^    \};", re.M | re.S)
_PART = re.compile(r'\{\s*(stroke|fill):\s*"([^"]*)"\s*(?:,\s*(stroke|fill):\s*"([^"]*)"\s*)?,\s*ink:\s*([\w.-]+)\s*\}')


def parts_of(text):
    """{name: [(kind, path, ink), ...]} for every entry that has parts."""
    out = {}
    for m in _ENTRY.finditer(text):
        body = m.group(2)
        if "parts:" not in body:
            continue
        found = []
        for p in _PART.finditer(body.split("parts:", 1)[1]):
            ink = p.group(5)
            for kind, path in ((p.group(1), p.group(2)), (p.group(3), p.group(4))):
                if kind and path:
                    found.append((kind, path, ink))
        if found:
            out[m.group(1)] = found
    return out


def _svg(body):
    return ('<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24">\n'
            + body + "</svg>\n")


def render(parts):
    """(line svg, fill svg or None) for one icon."""
    line, fill = [], []
    for kind, path, ink in parts:
        if kind == "stroke":
            line.append(f'  <path d="{path}" fill="none" stroke="#000" stroke-width="{STROKE}" '
                        'stroke-linecap="round" stroke-linejoin="round"/>\n')
        elif ink.endswith("glass-fill"):
            fill.append(f'  <path d="{path}" fill="#000"/>\n')
        else:
            line.append(f'  <path d="{path}" fill="#000"/>\n')
    return _svg("".join(line)), (_svg("".join(fill)) if fill else None)


def wanted(text):
    files = {}
    for name, parts in parts_of(text).items():
        line, fill = render(parts)
        files[f"{name}.svg"] = line
        if fill:
            files[f"{name}-fill.svg"] = fill
    return files


def main(argv):
    if "--selftest" in argv:
        return selftest()
    files = wanted(ICONS.read_text(encoding="utf-8"))
    if "--check" in argv:
        bad = [n for n, body in files.items()
               if not (OUT / n).exists() or (OUT / n).read_text(encoding="utf-8") != body]
        extra = sorted(p.name for p in OUT.glob("*.svg") if p.name not in files) if OUT.exists() else []
        if bad or extra:
            print("line_svg: stale or missing: " + ", ".join(bad + extra) + " (run tools/line_svg.py)")
            return 1
        print(f"line_svg: {len(files)} files match ui/icons.slint")
        return 0
    OUT.mkdir(parents=True, exist_ok=True)
    for p in OUT.glob("*.svg"):
        if p.name not in files:
            p.unlink()
    for name, body in files.items():
        (OUT / name).write_text(body, encoding="utf-8", newline="\n")
    print(f"line_svg: wrote {len(files)} files to {OUT.relative_to(ROOT)}")
    return 0


def selftest():
    sample = '''
    out property <IconData> pack-x: {
        asset: @image-url("glyphs/x.svg"),
        parts: [
            { fill: "M 1 1 Z", ink: IconPalette.glass-fill },
            { stroke: "M 2 2 L 3 3", ink: IconPalette.ink },
            { fill: "M 4 4 Z", ink: IconPalette.ink },
        ],
    };
    out property <IconData> plain: { stroke: "M 5 5" };
'''
    files = wanted(sample)
    assert set(files) == {"pack-x.svg", "pack-x-fill.svg"}, files
    assert 'd="M 2 2 L 3 3"' in files["pack-x.svg"] and 'stroke-width="1.8"' in files["pack-x.svg"]
    assert 'd="M 4 4 Z" fill="#000"' in files["pack-x.svg"]
    assert 'd="M 1 1 Z"' in files["pack-x-fill.svg"] and "M 2 2" not in files["pack-x-fill.svg"]
    real = parts_of(ICONS.read_text(encoding="utf-8"))
    assert "pack-home" in real and "settings" in real, sorted(real)
    print("PASS line_svg selftest")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
