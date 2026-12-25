# Materials and sounds

[Tiếng Việt](materials.md) · **English**

Four themes for small windows, each made like a real thing: **porcelain**, **glass**, **paper** and **ink**. Surfaces are computed on the computer for the size, screen scale and colour they are shown at, so there are no picture files and they are sharp at any scale. The nineteen sounds are computed too.

They stand beside Cinder and do not change it. An app that does not turn on the `materials` feature carries nothing of the painter.

## Switch it on

```toml
cino-ui = { version = "0.20.0", features = ["windows", "renderer-femtovg-wgpu", "materials"] }
```

Export the global from the app's main `.slint`:

```slint
export { Theme, Lang, Material } from "@cino-ui";
```

Connect it right after the window is made, and choose the material (0 porcelain, 1 glass, 2 paper, 3 ink, 4 Christmas, 5 Tết, 6 Cinder):

```rust
let ui = MainWindow::new()?;
cino_ui::bind_materials!(ui.global::<Material>());
ui.global::<Material>().set_kind(0);
```

Without the call, and in a Windows contrast theme, the same parts draw flat shapes from `Theme`.

If your release profile uses `opt-level = "z"`, give the painter speed in the workspace root. The three `i-slint` crates draw the window where no GPU does: in EasyKey a frame of a page change went from 9 to 11 ms down to 3 to 4 ms, and the exe grew by 1.2 MB (8%).

```toml
[profile.release.package.cino-ui]
opt-level = 3

[profile.release.package.i-slint-core]
opt-level = 3

[profile.release.package.i-slint-renderer-software]
opt-level = 3

[profile.release.package.i-slint-backend-winit]
opt-level = 3
```

## A small window

```slint
import { MaterialGround, MaterialSurface, ModeCard, MaterialRow, MaterialOption, Fluent } from "@cino-ui";

MaterialGround {
    VerticalLayout {
        padding: 16px;
        spacing: 14px;
        ModeCard {
            label: "Typing mode";
            choices: [{ key: "V", name: "Vietnamese" }, { key: "E", name: "English" }];
        }
        MaterialSurface {
            height: rows.preferred-height;
            rows := VerticalLayout {
                height: self.preferred-height;
                MaterialRow {
                    text: "Input method";
                    value: "Telex";
                    icon: Fluent.edit;
                    expandable: true;
                    MaterialOption { text: "Telex"; checked: true; }
                    MaterialOption { text: "VNI"; }
                }
                MaterialRow { text: "Shortcuts"; value: "24 items"; icon: Fluent.flash; rule: false; }
            }
        }
    }
}
```

Every part is listed in [Components](components.en.md#materials).

## Cinder

`Material.kind: 6` is coal banked under ash: black coal by night, white ash by day. It belongs to no season; an app offers it beside the four when it fits. Coal takes light in, so there are no lit rims, no gloss and no reflections; form comes only from darker and lighter faces and a soft shadow. All bright colour is heat: a card warms evenly around the pointer and cools slowly, a chosen key glows right through. The sounds are a stove: a draught, wood that splits, water on the coals.

The accent is a true colour of fire: `Material.flame` from 0 to 4 is orange (coal), red (strontium), green (copper), blue (burning gas) and violet (potassium). `Material.flame-names` are the names to show, `Material.flame-fill(i)` the colour for a swatch. With `Material.theme-accent` on, the flame nearest to `Theme.accent` burns. The app saves the choice of `flame` itself. For a surface of your own that warms under the hand, set `warms: true` on `MaterialSurface` or `GlassSurface`; leave it off when something that takes clicks lies below. In the [setup window](setup.en.md) Cinder is a hearth that is laid, lit and banked with ash.

## The controls follow too

Once `bind_materials!` is called, the ordinary controls are made of the material as well: buttons, fields, `Slider`, `Checkbox`, `RadioRow`, `ComboBox`, menus, tooltips, dialogs, tables. Nothing has to be changed in the app. For drawing of your own use `Material.sheet` (a floating sheet), `Material.hover` and `Material.chosen` (a row under the pointer, a chosen row), `Material.quiet` (a small quiet plate), `Material.mark` on `Material.groove` (a flat bar), and `MaterialIcon` for icons.

## The drop of glass

In the Glass material the chosen place rises as a drop of liquid glass when it is touched: it swells out of its tray, runs to the new place, grows longer with its speed and sinks back into the key. What lies under it, words and icons included, is really bent at the shoulder of the drop by Snell's law, blue more than red; the middle stays as it is, so it can be read. `Segmented`, `SelectorBar`, `Switch`, `MaterialSwitch`, `Slider` and the buttons use it by themselves. Drag the drop along a `Segmented` and the place where you let go is chosen.

Export one more global, turn on the feature `gpu`, and connect it once:

```slint
export { Material, Drops } from "@cino-ui";
```

```rust
let _drops = cino_ui::bind_drops!(ui, Drops);
```

A window has only one rendering notifier. One that already has [charts](charts.en.md) shares it:

```rust
let charts = cino_ui::bind_charts!(ui, Charts);
cino_ui::bind_drops!(ui, Drops, charts);
```

`DropArea` is a picture with a drop that follows the pointer and a ring that runs from each click, for an illustration or a scene. Do not lay it over numbers people have to read.

```slint
DropArea {
    height: 220px;
    clicked => { root.open(); }
    Image { width: 100%; height: 100%; source: @image-url("scene.webp"); }
}
```

For a control of your own put a `DropSpot` where the key is, call `rise()` on press and `leave()` on release, and multiply the `opacity` of the key by `rest` so that it makes room for the drop.

`WindowShell` has the place where the drop shows. A window without it puts `DropLayer { }` last, over everything; without that place the controls stay as they were. The drop bends a picture of the window that is renewed while it runs, and is there only while something is touched. Do not use `DropSpot` inside a `PopupWindow`: places there count from the popup. Without a graphics card, with reduced motion or with reduced transparency, the controls stay as they were.

## The season

A season stands beside the four materials as a fifth choice and replaces none of them. `Material.season` is the season on offer (4 or 5), `Material.season-name` the name to show.

`Material.kind: 4` is Christmas, a material of its own: knitted wool. Cards and keys are knitted stitch by stitch, the colour of a chosen key runs from stitch to stitch, lines are running stitches, the foot of a window has firs and a reindeer as on a Christmas jumper, and the sounds are bells.

`Material.kind: 5` is Tết, the lunar new year: polished lacquer. The dark ground is black lacquer with gold dust, the light one eggshell ground flat. Touching a key polishes it: each coat shows as a ring, down to gold leaf or cinnabar. The cut edge shows the coats, and the sounds are a lacquered box, a zither and the drum of the festival.

`cino_ui::season::on` says which season a day belongs to, from the computer's own date and without a network: Christmas from 1 December to 6 January, Tết from two weeks before its first day to a week after, with dates up to 2040. Remember the material people had before, and go back to it when the season ends.

```rust
let season = cino_ui::season::on(2027, 2, 6);
if let Some(kind) = season {
    ui.global::<Material>().set_season(kind as i32);
}
```

Christmas needs its things, not only its wool: `LightString`, `Snowfall` and `FestiveProp` (a tree, a snowman, presents, a cane, a hat). Give them a meaning where you can: a present for every finished file, lights as progress.

## The scene at the foot of a window

`foot` of `MaterialGround` brings the scene of the setup to the foot of a window: the swan on the waves of porcelain, the ribbon of glass, folded paper hills, a landscape in ink, the jumper pattern of Christmas, the house and the pot of rice cakes of Tết, the bed of coal of Cinder. It stands still and is drawn once. Keep that height free and put no text on it.

```slint
MaterialGround {
    foot: 104px;
}
```

`foot-stage` lets the scene tell a state of the app: `2` is all of it (the default), `1` half of it, `0` the bare material. When the number changes the scene goes over in 0.36 seconds, at once with `Motion.reduced`. Each stage is drawn when it is first seen and then kept. The scene is only a reminder: the state still needs its words.

`ModeCard` and `TrayPanel` carry a line of trim from the same craft: waves that come in from one end, a line of spectrum, a folded strip, a brush stroke, a row of wool, a thread of gold. Where a window has a `foot`, give `ModeCard` `scene: false`: one scene is enough.

## Setup

The large scene of each material is in `SetupLayout`. See [Setup window](setup.en.md).

## Colour

Text on a material uses `Material.ink`, `Material.ink2` (quiet), `Material.words` (accent) and `Material.on-fill` (on a key that is on). They reach 4.5:1 on the drawn surfaces in light and dark, and a test in the gallery keeps it so.

A key that is on has the material's own colour: cobalt, blue glass, vermilion, black ink. `Material.theme-accent: true` uses the app's accent instead. That pair is not measured for every accent.

## Real glass

Glass can let the desktop show through the window, and people can choose how clear it is. [Glass](glass.en.md) says how to turn it on. Otherwise glass is a plain sheet and the text stays readable.

## Sounds

| When | How | At first |
|---|---|---|
| A notice, an error, long work that is done | `Material.notify(cue)`, off with `notice-sounds: false` | on |
| A touch, a change of mode | the parts do it, on with `touch-sounds: true` | off |

The numbers of the cues are in the order of `cino_ui::sound::Cue`. From Rust: `cino_ui::sound::play(Kind::Paper, Cue::Notify)`. It plays on Windows with the `windows` feature, as a system sound; on other systems `play` returns `false`, and `sound::wav` gives the same sound as a WAV file for the app to play.

## What it costs

- Surfaces are kept after the first drawing, 24 MB at most, the oldest go first. `cino_ui::material::forget()` empties the store when the window closes.
- A window at rest draws nothing. While a key changes, only that key is drawn again.
- Give a logo (`art`, the pictures of `MaterialPicker`) at the pixel size it is shown at. The software renderer does not smooth a picture it shrinks.
- Do not animate the width or height of a surface: each step is a new picture.
