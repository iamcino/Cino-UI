---
name: cino-ui-motion
description: When things move in Cino UI, how fast, and how a material answers a finger. Read before adding or changing an animation.
version: 4
---

# Motion

Paths in this file are those of the kit: https://github.com/iamcino/Cino-UI. An app that
has the crate finds `src/`, `ui/` and `tools/` in it too; read the rest there.

1. **Only what changed moves.** At rest nothing loops.
2. **The more often, the less.** Something done by key dozens of times a day
   hardly moves. A window that opens once a week may.
3. **Short:** most between 90 and 260 ms, slowing down at the end. Never slow at
   the start: it feels like a delay. Times come from `Motion`, curves from `Curves`.
4. **From where it came:** a menu grows from its button, a row opens in place,
   a mark glides from the old choice to the new one (`SelectorBar`, `TrayPanel`,
   `ContextMenu`). Do not fade one out and another in when one thing moved.
5. **Same footprint:** a button that works, asks or is done keeps its size and place.
6. **Numbers roll** (`RollingNumber`), only the digits that changed. Words slide by 8px.
7. **Start from near:** a popup starts at nine tenths of its size or 8px away,
   never from nothing.
8. **Reduced motion** shows the end state at once. Progress still moves: it is
   content.

9. **The receipt of success is one thing landing:** the last part of a mark, a
   tick on the file, a stamp. One, on contact with its sound. No shower of confetti.
10. **One mark stays while the scene changes.** The eye keeps hold of it, and two
    screens become one story.
11. **Different work moves differently.** Reading, writing and waiting should not
    share one spinner.

## A longer scene (setup, update)

- It follows the real progress. It waits when the work waits, and it can be
  finished early without a jump.
- Layers arrive one after another, far to near, and the sound follows the same beat.
- What a thing is made of decides how it arrives: glaze flows, glass slides, paper
  unfolds, ink spreads from a drop. Ink does not fly in, and a brush stroke starts
  where the brush touched down.
- Two to three seconds at most after the work is done.
- Sliding a finished picture into place is not a scene. The picture should come to
  be: the brush draws, the wash fills, the hill folds up, the mountain soaks in.

### A cheap way to make a picture come to be

Give each layer a second, gray picture of the same size: an **arrival map**, which
says when every point is reached. One number from 0 to 1 then reveals the layer.

- Porcelain: the map follows the brush, stroke by stroke. Lines use the first half of the
  range and the colour wash the second.
- Ink: the map follows the brush and the grain of the paper. The front is dark and
  wet, and pales behind.
- Paper: no map. The ground is one sheet of triangles in real 3D that folds up;
  each face takes its tone from the angle to the lamp.
- Glass: no map. One long sheet flows through the window in a single gesture. A
  few loose shards beside it look like litter; many look like noise.
- A mark of glass bends what moves behind it, so draw it last, over the scene.
- People and animals: polygons with joints, drawn fresh for each frame. A finished
  picture that slides looks like a sticker.

A few layers, one number each, nothing drawn while nothing moves.

### In the kit (`src/draw/scene/`)

- A scene is a pure function of a pose (how far the work, the end, the removal).
  Any moment can be drawn alone, so it can be tested and photographed.
- `story.rs` lists what to draw; the graphics card (`gpu`) and the CPU draw the same
  list. The CPU is the fallback, so it must keep up: 10 to 35 ms a frame at
  760x500 on four cores.
- Words follow the scene, not the program: "done" shows when the last piece lands,
  and their colour changes when the picture behind them does.
- Paint pictures on a thread, the largest thing first. Until a small picture is
  there, show its colour, never an empty white disc.

## By material

| Material | Press | On | Off |
|---|---|---|---|
| Porcelain | 60 ms down, no bounce | colour under the glaze, 190 ms | 170 ms |
| Glass | lights up under the finger, 90 ms | light spreads, 300 ms | 220 ms |
| Paper | shadow closes, 110 ms | printed at once on contact | 240 ms |
| Ink | 60 ms | front moves as the root of time, 430 ms, then dries for 1.3 s | 400 ms |

They are in the `Material` global (`press-time`, `on-time`, `off-time`, `wet-time`).

## Check

- Look at the frames in between, not only the two ends.
- Press again before the first move has ended. It must go on from where it is.
- Measure a frame in a release build: under 8 ms for a key that changes.
- Cut parts that move one by one from separate drawings. When two overlap in one
  picture, half of the neighbour comes along.
- Slint: an animated property set in `init` starts at once without moving; flip
  it on a 1 ms `Timer` to see the move. The software renderer does not turn or
  scale elements, so do not build a transition on that.

Studied, with thanks: [one mark, changing scenes](https://visualexplorer.app/p/time-to-clock-in-677a43),
[ticks that grow under the hand](https://visualexplorer.app/p/if-you-see-a-volume-slider-designed-so-good-the-re-ebe094) (Sean Galt),
[light on the side it moved to](https://visualexplorer.app/p/arguably-my-coolest-and-hottest-interaction-yet-8fd482) (Mayank Kinger),
[light that follows typing](https://visualexplorer.app/p/for-everyone-who-suddenly-has-a-lot-to-write-about-34d7bd) (Anirudh Pareek).
