# Render the icons-070 pack PNGs (check-updates, drop-target, instruction)
# from pinned Fluent sources. Same kit pack language as
# docs/pkg/gallery-defects/render-nav-pack.py: genuine Fluent filled geometry
# at the pinned fluentui-system-icons revision (a3de63245b4fa49c30e20d9838593a105affe774),
# the two-ink glass gradient per hue taken from the icons.slint IconPalette
# inks, 96px RGBA PNG, zero-RGBA transparent texels.
#
# Raster: Playwright driving headless Microsoft Edge with omit_background
# (true RGBA). One PNG per icon serves both themes, exactly like the nav pack:
# the gradient spans the palette's dark and light ink for its hue.
#   python docs/pkg/icons-070/render-icons-pack.py [name ...]
import base64
import pathlib
import re
import sys
import tempfile
from PIL import Image
from playwright.sync_api import sync_playwright

# icons.slint IconPalette dark/light pairs, per icon. Recorded in
# ui/glyphs/sources/FLUENT-PROVENANCE.md.
PALETTE = {
    'pack-blue': ('#60a5fa', '#2563eb'),
    'pack-violet': ('#a78bfa', '#7c3aed'),
    'pack-amber': ('#fbbf24', '#a16207'),
}
# (output name, source svg stem, hue)
JOBS = [
    ('check-updates', 'arrow-clockwise-dashes', 'pack-blue'),
    ('drop-target', 'target', 'pack-violet'),
    ('instruction', 'book-information', 'pack-amber'),
]

ROOT = pathlib.Path(__file__).resolve().parents[3]
SRC = ROOT / 'ui' / 'glyphs' / 'sources'
OUT = ROOT / 'ui' / 'glyphs'


def gradient_svg(svg_text, hue):
    a, b = PALETTE[hue]
    gradient = (f'<defs><linearGradient id="udm-ink" x1="0" y1="0" x2="1" y2="1">'
                f'<stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient></defs>')
    svg = re.sub(r'(<svg[^>]*>)', r'\1' + gradient, svg_text, count=1)
    return re.sub(r'fill="(?:#212121|currentColor|black|#000000)"', 'fill="url(#udm-ink)"', svg)


def clean(img):
    # Zero the fully transparent texels so the PNG matches the folder's
    # zero-RGBA transparency convention exactly.
    img = img.convert('RGBA')
    pix = img.load()
    w, h = img.size
    for y in range(h):
        for x in range(w):
            if pix[x, y][3] == 0:
                pix[x, y] = (0, 0, 0, 0)
    return img


def main():
    only = set(sys.argv[1:])
    with sync_playwright() as p:
        browser = p.chromium.launch(channel='msedge', headless=True)
        page = browser.new_page(viewport={'width': 96, 'height': 96})
        for out_name, src_name, hue in JOBS:
            if only and out_name not in only:
                continue
            svg = gradient_svg((SRC / (src_name + '.svg')).read_text(encoding='utf-8'), hue)
            data = 'data:image/svg+xml;base64,' + base64.b64encode(svg.encode()).decode()
            html = ('<html><body style="margin:0;background:transparent">'
                    f'<img style="width:96px;height:96px;display:block" src="{data}"></body></html>')
            page.set_content(html)
            with tempfile.TemporaryDirectory() as tmp:
                shot = pathlib.Path(tmp) / 'shot.png'
                page.screenshot(path=str(shot), omit_background=True)
                img = clean(Image.open(shot))
            assert img.size == (96, 96) and img.mode == 'RGBA'
            img.save(OUT / (out_name + '.png'))
            print('rendered', out_name)
        browser.close()


if __name__ == '__main__':
    main()
