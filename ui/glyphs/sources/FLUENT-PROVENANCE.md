# Pack sources added by the kit (gallery-defects package, 2026-12-08)

Genuine Fluent System Icons geometry, pinned at the same revision as the UDM
pack (so the kit and UDM packs stay one visual language):

- repository: microsoft/fluentui-system-icons
- revision: a3de63245b4fa49c30e20d9838593a105affe774

| kit glyph | Fluent source (at that revision) | sha256 of the SVG | style | hue |
|---|---|---|---|---|
| lists.png | assets/List/SVG/ic_fluent_list_24_filled.svg | da3c2f0b97044befaf2f0f698af0af97ea73652e67a92fe6a3062daf641d45a9 | filled | violet |
| dialogs.png | assets/Chat/SVG/ic_fluent_chat_24_filled.svg | cf3884ce8b0457bf8f8415502bad8bf1b4a5260a2b8c036e5c74c8831af6 | filled | amber |
| shapes.png | assets/Shapes/SVG/ic_fluent_shapes_24_filled.svg | 16964c05ca16ad3f784142c3caf3bcb324735ca7dcb4e1551041be8940a4 | filled | orange |
| theme.png | assets/Dark Theme/SVG/ic_fluent_dark_theme_24_filled.svg | eef00b619fc5e880af2a7f100f0ae8c059b6b7d5cc186db8edec057278 | filled | pink |

Full raw URLs are `https://raw.githubusercontent.com/microsoft/fluentui-system-icons/<revision>/<path>`
(the transport was verified against the UDM manifest pin: the Settings SVG
fetched in the same session hashes exactly to the manifest's udm-sliders
sha256 c19ff922...f23c83).

Filled style keeps genuine Fluent geometry and adds the two-ink glass
gradient (same substitution as the UDM pack: `fill="#212121"` becomes the
`udm-ink` linear gradient). Raster: `docs/pkg/gallery-defects/render-pack.py`
(headless Edge screenshot at 96px with white/black difference-matte recovery
in Pillow, then the shared edge-matte clean rule). Output: 96x96 RGBA PNGs
with zero-RGBA transparent texels, like every entry in this folder.

## Navigation pack added for 0.3.1 (feat/pack-nav-icons, 2026-12-09)

Three asset-backed nav entries at the same pinned revision. Qualified names
(`pack-shield`, `pack-bolt`, `pack-globe`): the stroke utilities `shield`,
`bolt` and `globe` already own the bare names, so the stroke entries stay
untouched and no `IconData` member is duplicated.

| kit glyph | Fluent source (at that revision) | sha256 of the SVG | style | hue |
|---|---|---|---|---|
| pack-shield.png | assets/Shield/SVG/ic_fluent_shield_24_filled.svg | 5fd6245c1c2f26f980b374026e0857bab2efad73b7768285a8a99df191ea53dc | filled | green |
| pack-bolt.png | assets/Flash/SVG/ic_fluent_flash_24_filled.svg | 156770c8a3ee840b7a5a1dd447dee15245d263a39727ba1966b3abe73524de36 | filled | amber |
| pack-globe.png | assets/Globe/SVG/ic_fluent_globe_24_filled.svg | 96336c8708ce83e1b1c14d49fa4ec345cd925d7f76d1602aeadc9a68dc8d0097 | filled | blue |

Ink choice: each gradient uses the two hexes the `icons.slint` `IconPalette`
declares for that hue - green (`#4ade80` dark / `#15803d` light), amber
(`#fbbf24` / `#a16207`), blue (`#60a5fa` / `#2563eb`) - so the nav pack draws
only palette inks, no new hue.

Raster for these three: `docs/pkg/gallery-defects/render-nav-pack.py`
(Playwright driving headless Edge with `omit_background`, true 96px RGBA).
Edge 158 no longer writes a file from `--headless --screenshot` on this box,
so the difference-matte recovery in `render-pack.py` is not used here; the
geometry, two-ink gradient and 96px size are identical to the settings/theme
entries.

License: the Fluent icons are MIT, Microsoft Corporation; the notice sits in
LICENSE-Fluent.txt next to these sources (same file as the UDM pack's).
Browser marks are not involved here (no chrome/firefox equivalents added).

## Settings-action pack added for 0.4.8 (yumi/icons-070, 2026-12-13)

Three asset-backed entries for the UDM 0.7.0 Settings buttons, same pinned
revision a3de63245b4fa49c30e20d9838593a105affe774, ordered target verbatim:
Check for Updates, Open Drop Target, Instruction.

| kit glyph | Fluent source (at that revision) | sha256 of the SVG | style | hue |
|---|---|---|---|---|
| check-updates.png | assets/Arrow Clockwise Dashes/SVG/ic_fluent_arrow_clockwise_dashes_24_filled.svg | c96a815c79d24c9dc9a8211bcf3185000e9ebfee641c4eeb7a78fcbdde48f0f8 | filled | blue |
| drop-target.png | assets/Target/SVG/ic_fluent_target_24_filled.svg | f11f981d3a233120fe51b9e33b9383ce4165c809b072f75ffc18c4d64dbf2e6d | filled | violet |
| instruction.png | assets/Book Information/SVG/ic_fluent_book_information_24_filled.svg | 11292788ac878a4ee13d867ca655e61ac19d49b255f2edf619c02310ac5150f3 | filled | amber |

Concept separation: the dashed circular arrow is the standard
check-for-updates mark and stays distinct from `sync` (paired arrows, retry)
and the stroke `refresh`; the bullseye is the standard target mark, distinct
from `other` (dotted ring) and `all-categories` (tiles in a ring); the book
with an i is the standard guide mark, distinct from `documents` and
`info-filled`.

Ink choice: gradients reuse existing palette pairs only - blue
(`#60a5fa` / `#2563eb`), violet (`#a78bfa` / `#7c3aed`), amber
(`#fbbf24` / `#a16207`) - no new hue. One PNG per icon serves both themes,
like every other pack entry.

Raster: `docs/pkg/icons-070/render-icons-pack.py` (same Playwright + Edge
`omit_background` mechanism as `render-nav-pack.py`, 96px RGBA, zero-RGBA
transparent texels). Source SVGs sit next to this file under their short
names (arrow-clockwise-dashes.svg, target.svg, book-information.svg).
License unchanged: MIT, Microsoft Corporation (LICENSE-Fluent.txt).

## Blocking mark added for Yeager's ad-blocking page (ui/tokens-v2, 2026-12-16)

`pack-block.png` is original kit artwork, not Fluent geometry: a rounded
octagon with a horizontal bar, drawn for Yeager's Ad blocking page and moved
here so other apps can reuse it. Source: `block.svg` in this folder. Ink:
the palette red pair (`#f87171` / `#dc2626`), so it adds no new hue. Raster:
`rsvg-convert -w 96 -h 96 block.svg -o ../pack-block.png` (96x96 RGBA, one
PNG for both themes like the other pack entries). The license is the kit's
own; no third-party notice applies.

## Vector nav pack (ui/tokens-v2, 2026-12-16)

The sidebar and navigation icons now ship as SVG instead of 96px PNGs.
Slint draws an SVG at the size it is shown, so the 18-20px nav icons keep
smooth, anti-aliased edges at every display scale; a 96px PNG shrunk by the
software renderer showed jagged edges. Written by `tools/pack_svg.py` from the
sources in this folder: same Fluent geometry, same two-ink gradient, 96px
intrinsic size. `settings.svg` and `theme.svg` keep the inks of their earlier
PNG renders (`#0891b2` to `#60a5fa`, `#db2777` to `#c084fc`), so they look the
same. `pack-block.svg` is the kit's own artwork (`block.svg`).

Replaced PNGs (removed): pack-shield, pack-bolt, pack-globe, pack-block,
settings, theme. New entries, same pinned revision
a3de63245b4fa49c30e20d9838593a105affe774:

| kit glyph | Fluent source (at that revision) | sha256 of the SVG | style | hue |
|---|---|---|---|---|
| settings.svg | assets/Settings/SVG/ic_fluent_settings_24_filled.svg (source kept as `settings.svg`) | c19ff922990add433c3d5ddc2fb9843b3e4d31c1074ef05295d46c4ec8f23c83 | filled | cyan to blue |
| pack-home.svg | assets/Home/SVG/ic_fluent_home_24_filled.svg | 1f7d28af9fee0a889982a328b3b9949ec71f08c194ca1f4bbae3fbaab25b41a1 | filled | violet |
| pack-network.svg | assets/Router/SVG/ic_fluent_router_24_filled.svg | 1311d249509afb20fdecc8b1b53c8293a26e6514bf7b158e2b4b1bdec6fe5416 | filled | orange |
| pack-license.svg | assets/Document Ribbon/SVG/ic_fluent_document_ribbon_24_filled.svg | 150e7e7921fdc1001b4361c4545b91ec5cc9984a2c42e39c27c9a19897eef32a | filled | blue |
