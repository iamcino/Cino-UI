# Render probe + screenshot evidence for the navigation pack entries.
# Composes pack-shield / pack-bolt / pack-globe over a dark and a light
# sidebar strip, captures it with headless Edge (Playwright), and writes a
# pixel table proving each PNG is 96px RGBA, has transparent corners and
# carries its declared hue. Evidence is written next to this script.
#   python docs/pkg/gallery-defects/nav-pack-probe.py
import base64
import pathlib
from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[3]
GLYPHS = ROOT / 'ui' / 'glyphs'
OUT = pathlib.Path(__file__).resolve().parent / 'evidence'
OUT.mkdir(exist_ok=True)

ITEMS = [
    ('pack-shield', 'Engine', (0x4a, 0xde, 0x80)),
    ('pack-bolt', 'TCP', (0xfb, 0xbf, 0x24)),
    ('pack-globe', 'DNS', (0x60, 0xa5, 0xfa)),
]


def pixel_row(name):
    im = Image.open(GLYPHS / (name + '.png'))
    assert im.size == (96, 96), (name, im.size)
    rgba = im.convert('RGBA')
    px = rgba.load()
    opaque = [(px[x, y][0], px[x, y][1], px[x, y][2])
              for y in range(96) for x in range(96) if px[x, y][3] > 200]
    assert opaque, name + ' has no opaque pixels'
    ar = sum(c[0] for c in opaque) // len(opaque)
    ag = sum(c[1] for c in opaque) // len(opaque)
    ab = sum(c[2] for c in opaque) // len(opaque)
    corners = [px[0, 0][3], px[95, 0][3], px[0, 95][3], px[95, 95][3]]
    assert corners == [0, 0, 0, 0], (name, corners)
    return rgba.mode, len(opaque), corners, (ar, ag, ab)


def main():
    rows = {}
    lines = []
    for name, label, want in ITEMS:
        mode, n, corners, avg = pixel_row(name)
        rows[name] = base64.b64encode((GLYPHS / (name + '.png')).read_bytes()).decode()
        d = sum((avg[i] - want[i]) ** 2 for i in range(3)) ** 0.5
        assert d < 110, (name, avg, want, d)
        lines.append(f'{name}: size=96x96 mode={mode} opaque_px={n} '
                     f'corner_alpha={corners} avg_rgb={avg} dist_to_hue={d:.1f}')
    (OUT / 'nav-pack-pixels.txt').write_text(
        '# Navigation pack pixel evidence (96px RGBA, transparent corners)\n'
        + '\n'.join(lines) + '\n', encoding='utf-8')

    def strip(bg, fg):
        cells = ''.join(
            f'<div style="display:flex;flex-direction:column;align-items:center;'
            f'width:180px"><img style="width:96px;height:96px" '
            f'src="data:image/png;base64,{rows[n]}">'
            f'<div style="color:{fg};font:14px Segoe UI;margin-top:6px">{lbl}</div>'
            f'<div style="color:{fg};font:11px Segoe UI;opacity:.7">{n}</div></div>'
            for n, lbl, _ in ITEMS)
        return (f'<div style="display:flex;gap:24px;align-items:center;'
                f'background:{bg};padding:24px 28px">{cells}</div>')

    html = ('<html><body style="margin:0;width:660px">'
            + strip('#1d1d1f', '#f5f5f7')
            + strip('#f5f5f7', '#1d1d1f')
            + '</body></html>')
    with sync_playwright() as p:
        b = p.chromium.launch(channel='msedge', headless=True)
        pg = b.new_page(viewport={'width': 660, 'height': 300})
        pg.set_content(html)
        pg.screenshot(path=str(OUT / 'nav-pack-dark-light.png'))
        b.close()
    print((OUT / 'nav-pack-dark-light.png'))
    print((OUT / 'nav-pack-pixels.txt'))


if __name__ == '__main__':
    main()
