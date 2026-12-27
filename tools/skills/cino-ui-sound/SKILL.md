---
name: cino-ui-sound
description: Which events in Cino UI make a sound, what each sound means, and how the material gives it a voice. Read before adding or changing a sound.
version: 3
---

# Sound

Paths in this file are those of the kit: https://github.com/iamcino/Cino-UI. An app that
has the crate finds `src/`, `ui/` and `tools/` in it too; read the rest there.

Code: `src/draw/sound.rs`. Nineteen cues in four materials, computed when first
played. No audio files.

## Meaning is shared, the voice is the material's

The shape of a sound says what happened, after the tones of Vietnamese:

| Shape | Tone | Says |
|---|---|---|
| Rises | sắc | on, done, a notice |
| Falls | huyền | off, closed |
| Drops and stops | nặng | error |
| Dips, then rises | hỏi | look at this |

The voice comes from the material: struck glaze, ringing glass, crackling
paper, a brush and a drop of water. Someone who learned the shape in one
material understands the other three.

## When

- On by default: a notice, an error, a warning, long work that has finished
  (`Material.notify`).
- The person's choice, off by default: touch and mode sounds (`Material.touched`).
- Never: typing letters, hovering, scrolling, opening a window, a new version.
- A sound never stands alone. The same thing is on the screen in words.

## Sound and picture are one event

- The sound starts on the frame where the thing touches, not when it sets off.
- Things that build up rise in pitch together: each layer of a scene one note
  higher, and the last part, the one that says "done", closes the phrase.
- Everything is clear with the sound off, and nothing on the screen waits for it.
- A season has its own voice (sleigh bells, a festival drum, a lion drum). A
  material's sounds under a season's picture feel borrowed.
- Setup may sound, once, because the person just pressed the button. It has a
  mute button in sight.

## Making one

- 40 to 660 ms, starts and ends at zero, peak at most a quarter of full scale.
- Loudness is measured over 60 ms with an ear-weighted filter, so the four
  materials sound equally loud. Low paper sounds need more pitch, not more level.
- Things that repeat (press, step) have variants, or they sound like a machine.
- It plays as a system sound, so the system's volume slider and mute apply.

After a change run `cargo test --lib --features materials sound`, then listen:
the tests know level and length, not whether it is pleasant.
