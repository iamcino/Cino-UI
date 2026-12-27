---
name: cino-ui-logo
description: Drawing a logo, app icon or tray icon, in one or in all four materials. Read before drawing one or changing an icon at run time.
version: 4
---

# Logos and icons

Paths in this file are those of the kit: https://github.com/iamcino/Cino-UI. An app that
has the crate finds `src/`, `ui/` and `tools/` in it too; read the rest there.

1. **One idea**, still there in a single colour. The best idea comes from what
   the app does: a letter whose tip is the accent it types.
2. **Another material is another way of making it**, not another colour:
   porcelain is glazed bars, glass two bars whose colours add up, paper one
   folded strip, ink brush strokes.
3. **Ink is written, not drawn:** the brush lands at a slant, presses, lifts,
   and the tail of one stroke points at the head of the next, so the mark holds
   together even where it is cut.
4. **A cut must not take it apart.** The gap is about a fortieth of the mark. If
   someone asks whether it is falling apart, it is too wide.
5. **Letters side by side have one height and one weight.** The second steps
   back by colour, and still carries the material by its shape.
6. **Every size is drawn by itself.** Up to 32px no tile; at 16px flat, on the
   pixel grid, one mark of the material and no more. Give two letters air: at
   the same width as one they look squeezed.
7. **Check it against others** before it is final: compare the outline with a
   large set of logos, look at direct competitors by eye, and search the
   trademark registers of the countries you sell in. A picture check is not a
   legal one.

## Behind the logo

What stands behind a mark belongs to its material: swans and waves behind porcelain,
a stream of cut crystals behind glass, folded hills behind paper, washed mountains behind ink. One shape
behind all of them, such as a disc, makes four themes look like one.

## Seasons

A season is a guest: a fifth choice beside the four materials.

- It has its own scene, voice and icon, and it leaves by itself. Afterwards the
  person has the material they had before, not the default one.
- The dates come from the computer's calendar. No network, no message.
- The mark stays the same mark and meets one object of the season. The object goes
  where it would really be: a Santa hat **above**, a square Tet rice cake (bánh
  chưng) **beneath**, the full mid-autumn moon **behind**. Not everything is a hat.
- Pick the object by the feeling of the feast, and keep the character of the mark.
  A blossom pinned on a strong letter makes it dainty.
- Every form of the mark gets it: one letter, two letters, on and off.
  Large sizes may have a second touch, such as snow on the edges.
- In the tray, only that one thing, flat, drawn for 16px. The state (which mode,
  on or off) must read as fast as on any other day.
- Exe, installer, desktop and taskbar icons never dress up.
- Reduced motion and high contrast win over any season.

## Which icon may change on Windows

| Place | Follows the theme? |
|---|---|
| Tray, window, title bar | Yes, at once |
| Exe, installer | No. Changing a signed exe breaks its signature |
| Desktop, Start | Chosen in setup; a shortcut can point at another icon in the exe |
| Pinned taskbar icon | No. It is Windows' own shortcut, leave it alone |

An `.ico` needs 16, 20, 24, 32, 40, 48, 64, 96, 128 and 256px. Tray colours need
3:1 or more on a light and on a dark taskbar. `tools/make_icons.py` makes both.
