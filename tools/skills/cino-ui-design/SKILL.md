---
name: cino-ui-design
description: Craft rules for any screen, component or illustration in the Cino UI look. Read before drawing, redoing or reviewing one, also when only asked to "make it prettier".
version: 4
---

# Design in the Cino UI look

Paths in this file are those of the kit: https://github.com/iamcino/Cino-UI. An app that
has the crate finds `src/`, `ui/` and `tools/` in it too; read the rest there.

Distilled from about 950 published designs and filmed interactions, a study of
real materials, and the attempts that were turned down. The aim: easy to understand, explicit,
impressive, and light.

## Think first

1. What did the person open this for, and what must they see first? Leave out
   what everybody knows, and a label that repeats what the picture says.
2. Which real thing stands for the app: a key, a shield, a file made of parts?
   Put it in the middle and show the state on it, with the state in words beside.
3. Told to "make it prettier", find the root first: wrong idea, wrong
   material, wrong proportion, or only unfinished. Do not add shadows and
   gradients to a wrong idea.
4. Take principles from many samples. Never copy the arrangement of one.
5. When the direction is open, show a few options that really differ, with the
   one you would pick. An option that was turned down does not come back.

## Rules

- **Colour:** grounds are near neutral. The accent covers under a tenth of the
  window and marks one thing. State is never told by colour alone.
- **Type:** titles 600, big numbers 500, body 400 to 500, labels in grey. No 700.
  Units and decimals are lighter than the number.
- **Layers:** ground, page, card, parted by a 1px hairline and a very small
  shadow, not by colour. Inner radius = outer radius minus the padding.
- **Density on a desktop:** rows 40 to 46px, text 13 to 14px, one card with many
  rows in place of many big tiles. Keys and buttons are smaller than you think.
- **Buttons:** at most one solid button per view. A button keeps its size while
  it works and when it is done (`progress`). Before something is destroyed it
  asks again in place (`confirm`), and a dialog is for what cannot be undone.
- **Menus:** one light glides to the row under the pointer. The command that
  destroys is last. A second line only where the name is not enough.
- **Data:** a number always stands beside its shape (`SplitBar`, `TickMeter`).
- **Icons:** one drawing in three states: line, two tones, filled. As tall as
  the capital letters beside it look.
- **Blocks and illustrations:** light from the upper left, three tones of face,
  a light rim, a soft contact shadow, one block in the accent.
- **Choices that follow the system** are called "Auto", with nothing after it.

## What makes a screen worth remembering

- **One object, one action.** A scene may fill the whole window when it holds one
  object, one line of large type and one button in a corner. A small object on an
  empty grey ground looks unfinished.
- **Depth by overlap:** the large mark covers a part of the large type, or stands
  behind it. Two layers do more than ten shadows.
- **Show the thing where it lives:** the panel at its tray, the key on its
  keyboard, the notice over the work it interrupts.
- **The place answers.** The step that was done turns to "done" where it stands;
  the bar at 100% gives way to "Open" in the same card. No new page to say so.
- **Light only where the work is.** Fade the rest a little; do not frame the
  important thing with a louder border.
- **Real instruments** beat decorated widgets: ticks, a dial, a channel strip, as
  long as the number is there and the keyboard works.

## Tell a story

A screen that does something has a beginning, a middle and an end. A shield, or
a file made of its parts, is the character; what happens to it is the state.

1. **Who is it about?** One thing the person already understands from the app.
2. **What changes?** The real work, in the order it really happens. The way the
   material is made is a ready plot: painted, glazed, fired.
3. **How does it end?** With one clear moment, one sound, and the next thing to do.
4. The story fits inside the time the work takes. It never makes a person wait,
   and somebody who does not watch misses nothing they need.
5. Failure is part of the story: the scene goes back the way it came, and says
   what is still safe.
6. Tables, settings and anything opened ten times a day need no plot. There the
   story is only that the thing answers.

## An idea is used once

A strong idea belongs to one screen. The same trick on every layout, or the same
shape behind every theme, stops being an idea and becomes a template. Before you
send a set, lay the pieces side by side and cover the text: if two could be
swapped without anyone noticing, one of them has to find its own idea.

The kit's layouts and parts are a menu, not a rule. An app picks by its goal and
its own vision, may draw something new, and may bring it back to the kit.

## Faults seen again and again

Every card with the same weight. Four gradients at once. Drawn people as filler.
A dashboard that could belong to any product. A picture that says less than the
number beside it.

## Look at it before you send it

Look at the picture, not only at the code.

1. Take the colour away. Are the material and the state still there?
2. Is every glint and shadow from the same lamp?
3. Is anything cut off, off centre, overlapping, or read as another letter?
   Specks near Vietnamese text read as marks: keep stars, snow and dust that stay
   at rest out of the text area. A layer added for contrast goes behind the mark,
   never over it.
4. Contrast is measured on the drawn picture, light and dark: 4.5:1 or more for
   text, 3:1 for edges that matter. For glass, over pure white and pure black.
5. Look at the smallest real size and zoomed in. For motion, at the frames in
   between.
6. Put it beside three good samples at the same size. Heavier, emptier or
   flatter means do it again.
7. What would the strictest person say first? Fix that before they say it.

Say which part is a mock-up and which part ran on a real machine. After a
remark, look for the principle behind it, not only the spot that was pointed at.
