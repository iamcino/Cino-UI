# The system that makes themes

[Tiếng Việt](design-system.md) · **English**

A real material goes in, a finished theme comes out. The system brings no theme of its own: porcelain, glass, paper, ink and the others are what it has made, and they live in `themes/`.

The owner says what they want and decides. The system suggests, looks things up, builds and checks.

## Three layers

| Layer | The question it answers | Where |
|---|---|---|
| Element | What does it behave like: heavy, hot, flowing, grown or sharp? | `system/elements.json`, `system/relations.json` |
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

A theme has one leading element, named first, and may borrow from several others. Each has to give one trait that can be seen: a time, the sound, or a line in `lends`. Choose by how the material **behaves** and not by what it was made from. Glass is like water and metal. Coal is like earth and fire. An element brings times and curves of motion. A theme that departs from them has to say why.

An element is only the start. Each theme also needs one reaction that no other theme has.

## When two things meet

The five elements are a language of images for design here. They are not science and not for telling fortunes. The rules are in `system/relations.json`. To ask them:

```bash
python tools/theme.py meet water fire
```

Go through three levels. A later one may change what an earlier one said:

1. **Element.** Each element feeds the next and holds the one after that: wood, fire, earth, metal, water. The one that feeds is spent, and the one that holds pays for it too.
2. **Image.** What happens when these two real things meet? Steel of a sword works a plant into things of use, gold from the sea bed only makes it wither, though both are metal. The names come from the traditional nayin. A theme writes its own in `image`. A special material such as wool is not forced into one: write `null` and the reason, and put its own rules in `themes/materials/`, as for wool with water, fire and hot water.
3. **Amount.** Too much turns the roles round: water feeds a plant, but a flood carries it away. Every effect has a ceiling.

### A loop of three

The smallest whole is three things and not two. Water feeds the seedling, earth holds the water, roots hold the earth. A task on a screen has three parts as well: what feeds it, the result, and the brake.

To hold is to brake, not to delete. A Stop button keeps what is already done.

### Five standings

One thing leads at a time. The other four find their place by themselves:

| Standing | Meaning | On a screen |
|---|---|---|
| Leading | in charge now | what to do now, the only filled button |
| Next | about to have its turn | the step that follows, ready |
| Resting | has just finished | the step that is done, with a tick |
| Held | kept back | locked for now, with a lock and the reason |
| Silent | gone quiet | not to be used now, faded |

### The bridge

Two that hold each other back can stand side by side when a third stands between: water feeds the tree, the tree feeds the fire. Two opposite states need a step between them too, such as Running, Stopping, Stopped.

### Yin and yang

Light mode and dark mode are two sides of one thing, by day and by night. Change the lamp, do not invert the colours. Neither side is ever gone: a dark ground is not pure black, and a light one keeps its shadows.

Sources: [Wuxing](https://iep.utm.edu/wuxing/) and [Yinyang](https://iep.utm.edu/yinyang/) in the Internet Encyclopedia of Philosophy. The images follow folk books, which do not always agree. What it means for a screen is Cino UI's own.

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
- an element is named and gives nothing, or `image` belongs to none of the theme's elements
- the rules in `relations.json` contradict themselves
- a part is missing and `gaps` gives no reason
- facts have no sources, or a theory lacks a section

`theme.py speed` measures painting. A key has to be done in 8.3 ms, half a frame at 60 Hz, because it is drawn anew at each step of a press. A large card is drawn once and kept, within 100 ms. This is not run in CI, where machines are fast one day and slow the next.

No machine can say whether a theme is beautiful. That is why step 4 belongs to the owner.

## Changing a finished theme

Read its `theory.md` and the file of its material first. Change the numbers in `theme.json`, run `theme.py sync` and then `theme.py check`. If you want something that stands under "Never", ask the owner.
