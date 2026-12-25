# Glass

[Tiếng Việt](glass.md) · **English**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/glass-dark-en.webp">
  <img src="images/glass-light-en.webp" alt="An app in glass, the desktop showing through its window">
</picture>

Glass is a [material](materials.en.md) of the kit: `Material.kind: 1`. The bent and parted light at its edges needs nothing more. This page is about letting the desktop show through the window, and letting people choose how much.

## How glass behaves

- **The edge bends light.** The middle of a sheet is flat and bends nothing, so words stay straight. On the round shoulder red is bent least and blue most, which leaves a thin streak of colour on the side away from the lamp.
- **The shadow has light in it.** What passes through the glass lands in its own shadow.
- **Keys are thick, cards are thin.** A key is a piece of crystal, a card a thin sheet with a quieter edge. Do not lay a card in a card: for content with a card of its own, such as `DataTable`, use `GroupBox { framed: false; }`.
- **It lights up from the touch.** With the feature `gpu` the chosen place also rises as [a drop of glass](materials.en.md#the-drop-of-glass).

## Let the desktop show through

It needs Windows 11, window corners set to `CornerMode::Auto` or `Smooth`, and the feature `materials`. Give the window its ground:

```slint
export { Theme, Material } from "@cino-ui";

WindowShell {
    ground: true;
    // content
}
```

Then tell the kit once the window really is transparent. The function `apply_backdrop` in [Windows](windows.en.md#frosted-background-and-mica) does it. The part for glass:

```rust
let glass = material.get_glass() && !should_reduce_transparency();
let mode = if glass { BackdropMode::ClearGlass } else { BackdropMode::None };
let applied = set_window_backdrop(ui.window(), mode, theme.get_dark()).is_ok();
material.set_see_through(glass && applied);
```

Call it again when the person changes the material and when the system changes. Never set `see-through` before Windows has accepted the call: the text would lie on nothing.

## How clear

`Material.clarity` goes from 0 to 1. At 0 the glass is solid, 0.5 is what the kit ships, 1 is the clearest. `AppearanceGroup` shows a "Glass clarity" slider by itself while the desktop shows through, and `bootstrap!` keeps the choice.

The thinner the ground, the denser the cards, so text on a card keeps at least 4.5:1 over any wallpaper at every step. `tools/contrast.py` checks this over black, dark, grey, light and white. Text placed straight on the ground should be headings only.

| Token | What it is |
|---|---|
| `Material.clear` | Glass is showing the desktop now |
| `Material.ground-cover`, `Material.card-cover` | How much the ground and a card cover, 0 to 1 |
| `Material.veil` | The colour of that cover |
| `Material.pane`, `Material.pane-edge` | The ground of the sidebar and the line beside it |

## Limits

- `BackdropMode::ClearGlass` uses an unpublished Windows function, which an update may change. Try it again over light and dark wallpapers.
- With transparency effects off in Windows, or in high contrast, glass is a solid ground.
- An app with its own `MaterialGround` in `WindowShell` must not turn on `ground: true`, or the veil is laid twice. Make the `background` of `WindowShell` transparent while `Material.clear` is on.
- `Page.fade-edges` with a solid colour shows as a band on clear glass. Turn it off while `Material.clear` is on.
- A list that opens over the whole window and has a ground of its own: hide the page below, or it shows through the glass.
- The blur of the desktop is made by Windows. The kit does not blur what is inside the app.
