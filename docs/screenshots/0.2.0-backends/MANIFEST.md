# Gallery two-backend set

Historical record for 0.2.0; not kept in step with current code. The PNG files left the tree in 0.11.2 to keep checkouts small; get them from tag `v0.11.1` or earlier (`git checkout v0.11.1 -- docs/screenshots/0.2.0-backends`).

Contrast probe, software renderer and femtovg, dark and light, scale 1 and 1.5. Captured from the gallery CLI after the scrim cell was added at (680, 40). These eight files are not part of the 28-shot rc1 matrix.

```
cargo run -q -p cino-ui-gallery --offline --locked -- --page contrast --theme <dark|light> --lang en --size 1280x800 --freeze --out <file>
```

`SLINT_BACKEND` is `software` or `femtovg`. `SLINT_SCALE_FACTOR` is `1` or `1.5`. Scale 1 writes 1280x800. Scale 1.5 writes 1920x1200. The scale travels through `cargo run`: it is a build-time constant in the Slint runtime (`SLINT_SCALE_FACTOR` while that crate is compiled) and the same variable is also the runtime override. A 1.5 capture needs the variable set for that build; a later scale-1 capture needs a rebuild with `SLINT_SCALE_FACTOR=1`. Each PNG has a `.png.json` sidecar: margin 0, capture `snapshot`, and the scale plus pixel size.

## Files

Software and femtovg are byte-identical in each pair. One SHA-256 covers both files.

| Pair | Size | SHA-256 |
| --- | --- | --- |
| `contrast-software-dark-100.png`, `contrast-femtovg-dark-100.png` | 1280x800 | `d24d1cf51727123407be41e6ce4a260403182dc9ca4a6985886d39d3878aca5d` |
| `contrast-software-dark-150.png`, `contrast-femtovg-dark-150.png` | 1920x1200 | `818209cb5842168c19460c393b06c1d09280fe592e7034ff6f592228bc4894fa` |
| `contrast-software-light-100.png`, `contrast-femtovg-light-100.png` | 1280x800 | `c1c102bdfbae3eb559a05b5f70e5c71aa5afa1e67e7681c5092ed190e761104d` |
| `contrast-software-light-150.png`, `contrast-femtovg-light-150.png` | 1920x1200 | `3f12ba4847dc12a05b2efdf8037b81d72903e3f2efafbf0f58ec6024c7c8253d` |

## Sample points

Logical pixels, then multiplied by the scale. Each sample is the 5x5 mode.

| Token | Logical x,y | What is under the pixel |
| --- | --- | --- |
| `label2` | 80, 80 | Center of the 48px swatch in the window cell at (40, 40). Swatch is `Theme.label2` on `Theme.window-bg`. |
| `sidebar-bg` | 560, 140 | Fill of the sidebar cell at (360, 40), clear of the swatch and the label. Cell background is `Theme.sidebar-bg` over the page. |
| `scrim` | 720, 80 | Center of the 48px swatch in the scrim cell at (680, 40). Swatch is `Theme.scrim` on `Theme.window-bg`. |

## Tolerance

Acceptance bound: max channel delta 2 between software and femtovg, per token, per theme, per scale. The bound is the 8-bit source-over rounding of these tokens onto `window-bg` (measured straight-blend miss is 2, 1, and 1). Both sets are inside it. Measured max channel delta is 0 in every cell, and the file hashes match.

Sampled mode (same on both backends):

| Token | Theme | Scale | x,y | RGB |
| --- | --- | --- | --- | --- |
| `label2` | dark | 100 | 80, 80 | 161, 161, 169 |
| `label2` | dark | 150 | 120, 120 | 161, 161, 169 |
| `label2` | light | 100 | 80, 80 | 97, 97, 104 |
| `label2` | light | 150 | 120, 120 | 97, 97, 104 |
| `sidebar-bg` | dark | 100 | 560, 140 | 33, 33, 36 |
| `sidebar-bg` | dark | 150 | 840, 210 | 33, 33, 36 |
| `sidebar-bg` | light | 100 | 560, 140 | 243, 243, 246 |
| `sidebar-bg` | light | 150 | 840, 210 | 243, 243, 246 |
| `scrim` | dark | 100 | 720, 80 | 13, 13, 14 |
| `scrim` | dark | 150 | 1080, 120 | 13, 13, 14 |
| `scrim` | light | 100 | 720, 80 | 117, 117, 119 |
| `scrim` | light | 150 | 1080, 120 | 117, 117, 119 |

Straight source-over of the token onto `#1c1c1e` / `#ececf0`, rounded, versus that sample: `label2` misses by 2, `sidebar-bg` by 1, `scrim` by 1. Tokens: `label2` `#ebebf5a6` / `#3c3c43c7`, `sidebar-bg` `#26262899` / `#f6f6f8cc`, `scrim` `#00000080`.
