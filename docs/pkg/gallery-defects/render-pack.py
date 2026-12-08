# Render the kit icon-pack PNGs from pinned Fluent sources.
# Pipeline (same extraction style as the UDM pack entries): genuine Fluent
# filled geometry at the pinned fluentui-system-icons revision, two-ink glass
# gradient per hue, 96px RGBA PNG with cleaned matte.
# UDM used Playwright+Edge; this kit pipeline uses headless Edge --screenshot
# (which cannot shoot transparency) plus white/black difference-matte recovery
# in Pillow, then the same edge-matte rule. Geometry, gradient and size match.
# Needs: Pillow, headless Microsoft Edge. No network at render time: the
# sources live in ui/glyphs/sources/ with provenance in FLUENT-PROVENANCE.md.
#   python docs/pkg/gallery-defects/render-pack.py
import base64
import pathlib
import re
import subprocess
import tempfile
from PIL import Image

PALETTE = {
    'violet': ('#8b5cf6', '#f472b6'),
    'amber': ('#f59e0b', '#ffdd66'),
    'orange': ('#f97316', '#fbbf24'),
    'pink': ('#db2777', '#c084fc'),
}
JOBS = [('lists', 'violet'), ('dialogs', 'amber'), ('shapes', 'orange'), ('theme', 'pink')]
EDGE = r'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe'

ROOT = pathlib.Path(__file__).resolve().parents[3]
SRC = ROOT / 'ui' / 'glyphs' / 'sources'
OUT = ROOT / 'ui' / 'glyphs'


def gradient_svg(svg_text, hue):
    a, b = PALETTE[hue]
    gradient = (f'<defs><linearGradient id="udm-ink" x1="0" y1="0" x2="1" y2="1">'
                f'<stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient></defs>')
    svg = re.sub(r'(<svg[^>]*>)', r'\1' + gradient, svg_text, count=1)
    return re.sub(r'fill="(?:#212121|currentColor|black|#000000)"', 'fill="url(#udm-ink)"', svg)


def shot(svg_text, hue, bg, size=96):
    svg = gradient_svg(svg_text, hue)
    html = (f'<html><head><meta charset="utf-8"></head><body style="margin:0;width:{size}px;'
            f'height:{size}px;background:{bg}"><img style="width:{size}px;height:{size}px;'
            'display:block" src="data:image/svg+xml;base64,' + base64.b64encode(svg.encode()).decode() + '"></body></html>')
    with tempfile.TemporaryDirectory() as tmp:
        page = pathlib.Path(tmp) / 'icon.html'
        page.write_text(html, encoding='utf-8')
        out = pathlib.Path(tmp) / 'shot.png'
        subprocess.run([EDGE, '--headless', '--disable-gpu', '--hide-scrollbars',
                        f'--screenshot={out}', f'--window-size={size},{size}',
                        f'file:///{page.as_posix()}'],
                       check=True, capture_output=True, timeout=60)
        return Image.open(out).convert('RGB')


def dematte(white, black):
    w, h = white.size
    out = Image.new('RGBA', (w, h))
    wp, bp, op = white.load(), black.load(), out.load()
    for y in range(h):
        for x in range(w):
            wr, wg, wb = wp[x, y]
            br, bg_, bb = bp[x, y]
            lift = max(wr - br, wg - bg_, wb - bb)
            a = 255 - lift
            if a <= 0:
                op[x, y] = (0, 0, 0, 0)
            elif a >= 255:
                op[x, y] = (br, bg_, bb, 255)
            else:
                op[x, y] = (min(255, br * 255 // a), min(255, bg_ * 255 // a), min(255, bb * 255 // a), a)
    return out


def clean(img):
    # Same matte rule as the UDM pipeline: transparent texels to zero RGBA,
    # neutralize partial outer light mattes without touching opaque content.
    img = img.convert('RGBA')
    pix = img.load()
    w, h = img.size
    for y in range(h):
        for x in range(w):
            r, g, b, a = pix[x, y]
            if a == 0:
                pix[x, y] = (0, 0, 0, 0)
            elif a < 255 and (r + g + b) // 3 > 220:
                if x == 0 or y == 0 or x + 1 == w or y + 1 == h or any(
                        pix[nx, ny][3] == 0 for nx, ny in
                        [(max(0, x - 1), y), (min(w - 1, x + 1), y), (x, max(0, y - 1)), (x, min(h - 1, y + 1))]):
                    factor = 220 / ((r + g + b) / 3)
                    pix[x, y] = (int(r * factor), int(g * factor), int(b * factor), a)
    return img


def main():
    for name, hue in JOBS:
        svg = (SRC / (name + '.svg')).read_text(encoding='utf-8')
        img = clean(dematte(shot(svg, hue, 'white'), shot(svg, hue, 'black')))
        assert img.size == (96, 96) and img.mode == 'RGBA'
        img.save(OUT / (name + '.png'))
        print('rendered', name)


if __name__ == '__main__':
    main()
