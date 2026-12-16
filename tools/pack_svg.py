"""Write a pack icon as a gradient SVG from a pinned Fluent source.

Same pack language as the PNG pipeline (docs/pkg/gallery-defects/): genuine
Fluent filled geometry, the two-ink glass gradient from the icons.slint
IconPalette inks, 96px intrinsic size. The output stays vector, so Slint
draws it at the size it is shown and the edges stay smooth at every scale.

    python3 tools/pack_svg.py ui/glyphs/sources/home.svg violet ui/glyphs/pack-home.svg
"""
import pathlib
import re
import sys

# Dark / light pairs from IconPalette. `settings` and `theme` keep the inks
# of their original PNG renders so the shared glyphs do not change color.
PALETTE = {
    'green': ('#4ade80', '#15803d'),
    'amber': ('#fbbf24', '#a16207'),
    'blue': ('#60a5fa', '#2563eb'),
    'cyan': ('#22d3ee', '#0e7490'),
    'orange': ('#fb923c', '#c2410c'),
    'red': ('#f87171', '#dc2626'),
    'violet': ('#a78bfa', '#7c3aed'),
    'pink': ('#f472b6', '#be185d'),
    'settings': ('#0891b2', '#60a5fa'),
    'theme': ('#db2777', '#c084fc'),
}


def gradient_svg(svg, hue):
    a, b = PALETTE[hue]
    defs = (f'<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">'
            f'<stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient></defs>')
    svg = re.sub(r'(<svg[^>]*>)', r'\1' + defs, svg, count=1)
    svg = svg.replace('width="24" height="24"', 'width="96" height="96"', 1)
    return re.sub(r'fill="(?:#212121|currentColor|black|#000000)"', 'fill="url(#g)"', svg)


def main():
    if len(sys.argv) != 4 or sys.argv[2] not in PALETTE:
        sys.exit(f'usage: pack_svg.py SOURCE.svg HUE OUT.svg  (HUE: {", ".join(PALETTE)})')
    src, hue, out = sys.argv[1:]
    pathlib.Path(out).write_text(gradient_svg(pathlib.Path(src).read_text(encoding='utf-8'), hue), encoding='utf-8')


if __name__ == '__main__':
    main()
