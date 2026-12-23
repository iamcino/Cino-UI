---
name: cino-ui-material
description: How porcelain, glass, paper and ink are drawn, touched and used. Read before using the Material parts, changing src/material.rs or adding a material.
version: 1
---

# Materials

A theme is a material, not a colour. Each one is worked out from how the real
thing treats light and a finger. Code: `src/material.rs` (painter),
`ui/material.slint` (surfaces, keys), `ui/material-parts.slint` (whole parts).
How to switch it on: `docs/materials.en.md`.

## Ask before drawing any material

| Question | It decides |
|---|---|
| Smooth or rough? | A sharp reflection, a blurred one, or none |
| Does light pass, spread inside, or get swallowed? | How clear it is, how soft the dark side |
| What is the edge like? | Where a material is recognised first |
| Where is the colour? | On top, under a glaze, inside, or soaked in |
| What shadow? | Soft, sharp, tinted, with light coming through |
| Hard or soft? | A press sinks, lights up or spreads |
| What parts two rows? | A groove, a lit edge, a fold, a brush stroke |
| And in the dark? | Another light source, not inverted colours |

One lamp for everything, at the upper left.

## The four

- **Porcelain** is hard under a clear glaze. A small sharp window at the upper
  left, a pale rim, blue where the glaze pools. The colour is under the glaze
  and stops before the edge. A press is short and dead, 60 ms.
- **Glass** has an empty face; the light is in the edge and in the shadow. It
  must really be see-through: never paint a view behind it. No glass on glass.
  Lit from the touch outwards. Windows can blur the desktop, not bend it, so do
  not draw refraction. Solid when transparency is off.
- **Paper** has no gloss at all. It is seen by its shadow and its cut edge.
  Fibres are long, thin and few: even straight streaks read as wood. The chosen
  key is a vermilion stamp, printed at once. In the dark it is a lantern.
- **Ink** has no boxes. A key that is off is a dry brush ring, one that is on is
  a blot with white letters. It spreads from the touch as the root of time, about
  430 ms. In the dark it is the face of an ink stick.

## Using it

- Text colours come from `Material.ink`, `ink2`, `words`, `on-fill`. They are
  measured on the drawn surfaces; `Theme.label` is not.
- `see-through: true` on a ground only when the window really is transparent and
  `should_reduce_transparency()` is false.
- Give neighbours different `seed`s, or the same grain shows twice.
- Pictures are kept by size and colour. Do not animate the width of a surface;
  animate its position, or clip it.
- In a contrast theme every part is flat and uses the system's colours. Keep it so.

## Changing the painter

Lengths are logical pixels, scale is an input, grain keeps its size. After a
change run `text_reads_on_every_surface` in the gallery and look at 100%, 150%
and 200%, light and dark.
