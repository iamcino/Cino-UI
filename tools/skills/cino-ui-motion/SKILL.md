---
name: cino-ui-motion
description: When things move in Cino UI, how fast, and how a material answers a finger. Read before adding or changing an animation.
version: 1
---

# Motion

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
- Slint: an animated property set in `init` starts at once without moving; flip
  it on a 1 ms `Timer` to see the move. The software renderer does not turn or
  scale elements, so do not build a transition on that.
