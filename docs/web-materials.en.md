# Materials on the web

[Tiếng Việt](web-materials.md)

The seven materials of the kit for web apps: `porcelain`, `glass`, `paper`, `ink`, `christmas`, `tet`, `cinder`. A page keeps the classes of `app.css` and `components.css` and adds one attribute.

```html
<html lang="vi" data-cino-material="porcelain">
<head>
  <link rel="stylesheet" href="cino-ui/tokens.css">
  <link rel="stylesheet" href="cino-ui/base.css">
  <link rel="stylesheet" href="cino-ui/app.css">
  <link rel="stylesheet" href="cino-ui/materials/material.css">
  <link rel="stylesheet" href="cino-ui/materials/porcelain.css">
  <script src="cino-ui/materials/material.js" defer></script>
</head>
<body class="cino-app">
  <div class="cino-painting"></div>
```

See it at once: [`web/examples/budget.html`](../web/examples/budget.html) is a whole app, [`web/examples/materials.html`](../web/examples/materials.html) shows the everyday controls.

## What there is

| File | What it does |
|---|---|
| `material.css` | Puts the pieces on buttons, cards, fields and switches |
| `<id>.css` | Colours, corners and reaction of one material. Load those that people may choose |
| `material.js` | The answer to a touch, the drop of glass, the warmth of coal, remembering the choice. The page works without it |
| `holders.js` | `<cino-holder>`, an amount as things in a jar or a bag. Optional |

A browser downloads the pictures of the material in use only: 12 to 88 KB for buttons and cards, and 17 to 111 KB more if the page has the scene behind it.

## Parts of your own

| Class | For |
|---|---|
| `cino-piece-card` | A sheet with words on it |
| `cino-piece-off` | An ordinary button |
| `cino-piece-key` | The main button, or what is chosen |
| `cino-piece-well` | A groove around one `<input>` |
| `cino-floating` | A piece that lies over other words: glass turns solid |
| `cino-painting` | The scene, an empty `<div>` first in `<body>`. Move `--cino-look` from -5 to 5 and the eye moves along |
| `cino-on-painting` | Words straight on the sky of the scene, high up |

Words below that sky belong on a card. The shadow of a piece reaches 23 px beyond its edge, so do not clip it closely.

## Choosing a material

```html
<button class="cino-tile" type="button" data-cino-set-material="glass"><span>Kính</span></button>
```

`material.js` changes the material, sets `aria-pressed` and remembers it. From a script: `CinoMaterial.set("ink")`, `CinoMaterial.get()`, `CinoMaterial.onChange(fn)`. Light and dark stay with `theme.js`. Put all of it behind one button, as `budget.html` does.

The accent follows the material. Only Cinder has five flames, through `data-accent`: orange when it is left out, `red`, `green`, `blue`, `violet`.

## Reactions

Each material answers in its own way, as told in `themes/<id>/theory.md`: glaze floods, light runs out, a corner of paper folds, ink soaks, stitches change colour, lacquer is polished, coal warms and cools.

- **The drop of glass** follows tabs and `cino-segmented` by itself. In a large tab, put `data-cino-glide-to` on its words. `data-cino-glide="off"` keeps it away. A number pad with `data-cino-drop` lets it rise over the key that is held.
- The drop really bends the picture in Chrome and Edge. Other browsers show its rim.
- Nothing runs while the page is at rest, and nothing moves when the system asks for less motion.

## Holders

```html
<button type="button">
  <cino-holder value="0.4"></cino-holder>
  <b>Ăn uống</b> 1.835.000 đ
</button>
<script src="cino-ui/materials/holders.js" defer></script>
```

`value` goes from 0 to 1. Change it and things fall in or jump out. `selected` marks the one being looked at, and coal glows. `--cino-holder-scale` sets the size, 1 is 120 x 188 px.

Each material has its own things: a jar of rice, a jar of sweets, a bag of coffee, a bottle of ink, a box of biscuits, a lucky money envelope, a coal stove. A picture is never the number, so always write it beside. Good for budgets, storage and saving up; not for numbers that must be compared exactly, where a chart or a table is better.

## On a phone

`mobile.css` needs `web/materials/mobile.css` after the file of the material: the bottom bar, the rail, the floating button, the sheet and the buttons on the bars become pieces of the material in use. Sample: [`web/examples/mobile.html`](../web/examples/mobile.html).

## In email

`python tools/web_email.py --material porcelain --out <folder>` makes all 19 templates in one material, light and dark. See [`web/email/README.md`](../web/email/README.md).

## On a landing page

`landing.css` takes the same attribute: the grounds get the colour of the material. Let the download button be of the same material as the page: `cino-piece-key` beside `cino-lp-cta` is all it takes. `season.js` lays Christmas and Tết over any material while they last. See [`web/examples/landing-cinder.html`](../web/examples/landing-cinder.html) and [the web guide](../web/README.md).

## How far it is tried

This version was looked at in Chromium, at desktop size and at 390 px. Safari, Firefox and real phones are untried.

## Add or change a material

Numbers live in `themes/<id>/theme.json`, the reaction on the web in `themes/<id>/web.css`. `python tools/web_materials.py` writes the CSS, and with `draw` the kit draws the pictures anew. CI fails when a file is stale or a picture is missing.
