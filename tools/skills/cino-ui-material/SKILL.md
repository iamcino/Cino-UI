---
name: cino-ui-material
description: How porcelain, glass, paper and ink are drawn, touched and used. Read before using the Material parts, changing src/draw/material.rs or adding a material.
version: 5
---

# Materials

Paths in this file are those of the kit: https://github.com/iamcino/Cino-UI. An app that
has the crate finds `src/`, `ui/` and `tools/` in it too; read the rest there.

A theme is a material, not a colour. Each one is worked out from how the real
thing treats light and a finger. Code: `src/draw/material.rs` (painter),
`ui/material.slint` (surfaces, keys), `ui/material-parts.slint` (whole parts).
How to switch it on: `docs/materials.en.md`.

To make or change a theme, follow `docs/design-system.en.md`. The facts about a
material are in `themes/materials/`, the choices of a theme in `themes/<id>/theory.md`,
its numbers in `themes/<id>/theme.json`. This file keeps what holds for all of them.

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
  Lit from the touch outwards. Only the round shoulder bends light and parts its
  colours; the middle is flat. Keys are thick, cards are thin. Solid when
  transparency is off.
- **Paper** has no gloss at all. It is seen by its shadow and its cut edge.
  Fibres are long, thin and few: even straight streaks read as wood. The chosen
  key is a vermilion stamp, printed at once. In the dark it is a lantern.
- **Ink** has no boxes. A key that is off is a dry brush ring, one that is on is
  a blot with white letters. It spreads from the touch as the root of time, about
  430 ms. In the dark it is the face of an ink stick.
- **Wool** (the Christmas theme, `src/draw/wool.rs`) is counted in stitches: every edge,
  pattern and spread of colour goes by whole stitches, never through one. A key is
  a patch sewn on with white thread, a line is a running stitch. A season is a
  material of its own, never one of the four in other colours.
- **Lacquer** (the Tết theme, `src/draw/lacquer.rs`) is coats over coats, ground flat. A
  touch does not press it, it polishes it: brown, black, cinnabar and gold come out
  in rings with a rough edge. The cut edge shows the coats as hairlines. Gold leaf
  lies in squares and may be torn, but not under a word. Light is an eggshell
  mosaic with faint cracks, dark is black lacquer with a little gold dust.

## One world

A small window and the setup of one app are made of the same scene. The window has it
once, at rest, at its foot (`MaterialGround.foot`), where no words are; a card or a
panel gets one line of trim from the same craft. A dark ground keeps the hue of its
material, navy glaze or lantern brown, never plain grey.

## The craft behind each one

A scene, a pattern or an illustration takes its shapes from people who worked in
that material for centuries. Learn how the thing is made, then draw that; do not
paste a motif on top.

- **Porcelain: blue-and-white (Thanh Hoa, Chu Dau).** Cobalt is painted on the raw body,
  then glazed and fired. Outline first, then a wash that stops short of the line
  and leaves a thin white margin; the cobalt pools darker in places. The
  kit follows the swan jar of Chu Dau: birds, bamboo, rollers with curled foam,
  clouds. A jar has one picture with air around it, and quiet bands above and
  below; an ornament repeated from edge to edge is wallpaper. A rim may be busy at
  one end and run out in two plain rings at the other.
- **Glass: Bohemian cut crystal.** Clear glass, sometimes under a layer of colour
  that is cut away. Bevels, diamonds, fans and stars. A flat pane with a pattern on
  it looks like a card; use small solids in the round. They turn, each facet bends
  red, green and blue a little differently. Four are enough, clear of the mark.
  The face of a sheet keeps to two neighbouring colours; the whole rainbow belongs
  to the cut edge. Spread over the face it tires the eye.
- **Paper: origami.** One square, no cuts, no glue. A crane goes square base,
  bird base, neck and tail, head, wings. Every face is flat, has one tone, and
  the crease stays visible. Mountains and trees stand up like a pop-up card.
- **Ink: ink-wash landscape and calligraphy.** Ink has tones from wet black to
  almost nothing, and the paper left empty is planned first: it is the mist and
  the water. Rock is built from texture strokes, far things are paler, and the
  weight sits in one corner. No red seal beside a logo: it reads as a second mark.

Sources: [blue-and-white porcelain](https://www.worldhistory.org/Ming_Porcelain/),
[Bohemian glass](https://en.wikipedia.org/wiki/Bohemian_glass),
[folding a crane](https://origami.me/crane/),
[brush techniques](https://oriental-art.github.io/oriental-art/articles/painting/02_brush_techniques.html).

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

## Data made of the material

Charts (`src/draw/live/`, `ui/chart.slint`) are drawn on the graphics card: one small
program per material and chart, so a window compiles only what it shows.

- Three tones carry a chart: strong for what is chosen or marked, middle, pale.
  Words on the middle tone need 4.5:1 in the drawn picture, not in the token.
- What the picture is about lies on top. Dim the rest in its own pale tone, never
  in grey.
- Colour starts at the touch and follows the material's law (ink by the root of
  time, paper at once). From the keyboard it starts in the middle.
- In wool, sizes are whole stitches: leave one stitch of ground between pieces and
  give a thin line at least one, or it falls apart.
- FemtoVG and Skia multiply a borrowed texture by its cover themselves. Hand over
  straight colour, or soft edges and shadows turn grey.
- There is always a flat version with the same words and keys.
