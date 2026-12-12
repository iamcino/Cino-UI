# Render probe + screenshot evidence for the icons-070 pack entries.
# Composes check-updates / drop-target / instruction at the exact UDM
# Settings-button icon size (14px, UDM ActionButton) over dark and light
# button strips, captured with headless Edge (Playwright), and writes a
# pixel table proving each PNG is 96px RGBA, has transparent corners and
# carries its declared hue. Evidence is written next to this script.
#   python docs/pkg/icons-070/icons-070-probe.py
import base64
import hashlib
import pathlib
from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[3]
GLYPHS = ROOT / 'ui' / 'glyphs'
OUT = pathlib.Path(__file__).resolve().parent / 'evidence'
OUT.mkdir(exist_ok=True)

ITEMS = [
    ('check-updates', 'Check for Updates', (0x60, 0xa5, 0xfa)),
    ('drop-target', 'Open Drop Target', (0xa7, 0x8b, 0xfa)),
    ('instruction', 'Instruction', (0xfb, 0xbf, 0x24)),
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
    sha = hashlib.sha256((GLYPHS / (name + '.png')).read_bytes()).hexdigest()
    return rgba.mode, len(opaque), corners, (ar, ag, ab), sha


def main():
    rows = {}
    lines = []
    for name, label, want in ITEMS:
        mode, n, corners, avg, sha = pixel_row(name)
        rows[name] = base64.b64encode((GLYPHS / (name + '.png')).read_bytes()).decode()
        d = sum((avg[i] - want[i]) ** 2 for i in range(3)) ** 0.5
        assert d < 110, (name, avg, want, d)
        lines.append(f'{name}: size=96x96 mode={mode} opaque_px={n} '
                     f'corner_alpha={corners} avg_rgb={avg} dist_to_hue={d:.1f} sha256={sha}')
    (OUT / 'icons-070-pixels.txt').write_text(
        '# icons-070 pack pixel evidence (96px RGBA, transparent corners, palette hue)\n'
        + '\n'.join(lines) + '\n', encoding='utf-8')

    # Strip composition: 14px icons on UDM control-sized chips (36px tall),
    # dark strip first, light strip second.
    def strip(bg, chip, fg):
        cells = ''.join(
            f'<div style="display:flex;align-items:center;gap:8px;background:{chip};'
            f'color:{fg};font:12px Segoe UI;border-radius:6px;padding:0 14px;height:36px">'
            f'<img style="width:14px;height:14px" src="data:image/png;base64,{rows[n]}">'
            f'<span>{lbl}</span></div>'
            for n, lbl, _ in ITEMS)
        return (f'<div style="display:flex;gap:12px;align-items:center;'
                f'background:{bg};padding:16px 20px">{cells}</div>')

    html = ('<html><body style="margin:0;width:720px">'
            + strip('#18181b', '#26262a', '#f5f5f7')
            + strip('#f5f5f7', '#ffffff', '#1d1d1f')
            + '</body></html>')
    with sync_playwright() as p:
        b = p.chromium.launch(channel='msedge', headless=True)
        pg = b.new_page(viewport={'width': 720, 'height': 200})
        pg.set_content(html)
        pg.screenshot(path=str(OUT / 'icons-070-14px-dark-light.png'))
        b.close()
    print(OUT / 'icons-070-14px-dark-light.png')
    print(OUT / 'icons-070-pixels.txt')


if __name__ == '__main__':
    main()
