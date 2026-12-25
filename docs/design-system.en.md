# The system that makes themes

[Tiếng Việt](design-system.md) · **English**

A real material goes in, a finished theme comes out. The system brings no theme of its own: porcelain, glass, paper, ink and the others are what it has made, and they live in `themes/`.

The owner says what they want and decides. The system suggests, looks things up, builds and checks.

## Three layers

| Layer | The question it answers | Where |
|---|---|---|
| Element | What does it behave like: heavy, hot, flowing, grown or sharp? | `system/elements.json` |
| Material | What does the real thing do with light, force, heat and sound? | `themes/materials/` |
| Theme | Which story does it tell, with which objects, and what is forbidden? | `themes/<id>/` |

Where layers disagree, physics wins over an element. Speed, lightness and ease of use win over everything.

## Five elements

| Element | Nature | Motion |
|---|---|---|
| Earth | heavy, hard, still | a short stop, no rebound |
| Fire | hot, giving its own light | heats fast, cools slowly |
| Water | flowing, clear | runs out from the touch, fast and then slower |
| Wood | light, with a grain, bending | gives way and comes back |
| Metal | bright, sharp at the edge, mirroring | answers at once, then rings |

A theme borrows from one or two, by how its material **behaves** and not by what it was made from. Glass is like water and metal. Coal is like earth and fire. An element brings times and curves of motion. A theme that departs from them has to say why.

An element is only the start. Each theme also needs one reaction that no other theme has.

## Eight steps

```bash
python tools/theme.py new cinder
python tools/theme.py next cinder
```

`next` looks at the files and names the step that is open. Steps 1 and 4 belong to the owner.

1. **Ask the owner.** Which material, why they like it, the story, who will use it, what they never want to see. Offer a suggestion with each question. Fill in what they leave open and name it in `guessed`.
2. **Find the facts.** Write `themes/materials/<material>.md`: each fact has a source and an "On screen:" that says what it changes on a screen. Say where you leave the real thing on purpose.
3. **Write the theory.** `themes/<id>/theory.md`: story, objects, reactions, colour, what is forbidden.
4. **Make a sample and get a yes.** Draw it light, dark and under a hand. Until the owner agrees, nothing goes into the kit. Then write their yes in `approved`.
5. **Fill in the numbers.** Colours, corners and times in `theme.json`. It is the only source; `theme.py sync` writes `ui/theme-data.slint` from it.
6. **Build the whole set.** Painter, sound, charts, setup, web. For the web, write the reaction in `themes/<id>/web.css`, then run `tools/web_materials.py draw`.
7. **Pass the gate, look at a real machine.** Then set `state` to `done`.
8. **Keep the lesson.** Each complaint of the owner becomes a line under "Lessons" or "Never". A lesson that holds for every theme goes to `tools/skills`.

## The gate

`theme.py check` runs in CI and fails when

- text does not reach 4.5:1 in light or in dark
- a time keeps people waiting, or leaves its element without a reason
- two themes share their own reaction, or a theme has none
- a part is missing and `gaps` gives no reason
- facts have no sources, or a theory lacks a section

`theme.py speed` measures painting. A key has to be done in 8.3 ms, half a frame at 60 Hz, because it is drawn anew at each step of a press. A large card is drawn once and kept, within 100 ms. This is not run in CI, where machines are fast one day and slow the next.

No machine can say whether a theme is beautiful. That is why step 4 belongs to the owner.

## Changing a finished theme

Read its `theory.md` and the file of its material first. Change the numbers in `theme.json`, run `theme.py sync` and then `theme.py check`. If you want something that stands under "Never", ask the owner.
