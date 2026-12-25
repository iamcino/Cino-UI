# Setup window

[Tiếng Việt](setup.md) · **English**

The first time people meet your app. `SetupLayout` keeps that meeting on one screen of 760x500: a name, a sentence, a button. Press it and the scene starts to grow, the mark takes its colour with the progress, and the last piece falls in place at the end.

There is no "Next, Next, Finish".

## Connect it

```toml
slint = { version = "1.19.1", default-features = false, features = ["std", "backend-winit", "renderer-femtovg-wgpu", "renderer-software", "accessibility", "compat-1-2"] }
cino-ui = { version = "0.20.0", features = ["windows", "gpu", "renderer-software"] }
```

`gpu` lets the graphics card draw the scene. On a computer without a suitable card the CPU draws the same scene.

```slint
import { SetupLayout, SetupState, Material, Lang } from "@cino-ui";
export { Theme, Lang, Material, SetupStage, SetupState } from "@cino-ui";

export component SetupWindow inherits Window {
    in property <SetupState> state;
    in property <float> progress: -1;
    callback install <=> layout.install;
    callback close <=> layout.close;
    callback drag <=> layout.drag;
    width: 760px;
    height: 500px;
    no-frame: true;
    layout := SetupLayout {
        app: "Cino Notes";
        about: Lang.t("Ghi chú nhanh trên Windows.", "Quick notes on Windows.");
        done-title: Lang.t("Ghi thôi", "Start writing");
        state: root.state;
        progress: root.progress;
        material <=> Material.kind;
    }
}
```

```rust
let ui = SetupWindow::new()?;
cino_ui::bind_materials!(ui.global::<Material>());
// Keep `_stage` as long as the window is open.
let _stage = cino_ui::bind_setup!(ui, SetupStage, cino_ui::scene::mark::Mark::default());
```

`bind_setup!` takes the window's rendering notifier. Slint allows one per window, so the app must not set another.

## Tell it part by part

The app only changes `state`. The words, the scene and the sounds follow.

| `SetupState` | What people see |
|---|---|
| `start` | The app's name, `about`, one box, the Install button |
| `upgrade` | The new version, and that settings are kept |
| `working` | The scene grows with `progress`. Leave it at `-1` when the end is not known |
| `done` | `done-title` and a button that opens the app |
| `failed` | `error` and a Try again button. The scene goes back to the start |
| `remove`, `removing`, `removed` | The question, the scene taken apart, then an empty page |

The word "done" waits until the scene gets there, so the two never disagree. `SetupLayout.shown` says which part is on screen.

## Cinder

`cinder: true` adds Cinder beside the four materials. Its scene is a hearth: coal and a kettle are laid, the coal warms from the middle outwards with the progress, and in the end ash covers it to keep the fire in. The hearth only grows evenly hot, with no flames and no sparks. An app that uses Cinder alone sets `material: 6`.

## The season

`season: true` adds the season in `Material.season` as the last choice.

- Christmas (`material: 4`): the setup becomes a present, the bow opens and Santa delivers the mark piece by piece.
- Tết (`material: 5`): the lacquer is polished away as the work goes on, until New Year's Eve by the pot of rice cakes is there, and fireworks end it.

For an update that brings the season, open with `state: upgrade` and `material: 4` or `5`. The season does the updating, and at the end people pick the theme they like. When the season is over, take `season` away.

## Your own mark

`Mark` is the shape of your logo in a square of 256: its bars, and the line the colour runs along. The last bar is the one that falls in place. The kit makes the bars in porcelain, glass, paper, ink and coal, and in wool or lacquer when the season is on.

```rust
use cino_ui::scene::mark::{Bar, Mark};

let bar = |from, to| Bar { from, to, radius: 26.0, above: -999.0, below: 999.0, tint: [[0.02, 0.20, 0.86], [0.09, 0.30, 1.0]] };
let mark = Mark {
    bars: vec![bar([66.0, 60.0], [66.0, 196.0]), bar([190.0, 60.0], [190.0, 196.0])],
    flow: vec![[66.0, 34.0], [66.0, 196.0], [190.0, 34.0]],
    hat: None,
    ..Mark::default()
};
```

If you have your own drawings, return them from `paint`: three for each material, `Mold` (no colour yet), `Body` and `Tip` (the last piece). `hat` and `snow` place the Christmas hat and snow; `None` leaves them out. The wrapping paper prints this mark by itself.

To let the mark stand elsewhere in each scene, use `adapt`: it gets the `Look` and changes the bars, the line of colour, hat and snow for that scene. With drawings of your own, `paint` gets the `Look` already, so `adapt` only has to change `flow`, `hat` and `snow` to match.

```rust
use cino_ui::scene::{mark::Mark, Look};
use std::sync::Arc;

let mark = Mark {
    adapt: Some(Arc::new(|look, mark| {
        if look == Look::Tet {
            // Above the roof.
            mark.bars.iter_mut().for_each(|b| (b.from[1], b.to[1]) = (b.from[1] - 36.0, b.to[1] - 36.0));
            mark.flow.iter_mut().for_each(|p| p[1] -= 36.0);
        }
    })),
    ..Mark::default()
};
```

A mark inside these areas covers none of the objects of the scene once the work is done. The numbers are x, y in the square of 256.

| `material` | Scene | From | To | Objects outside it |
|---|---|---|---|---|
| 0 | Porcelain | 20, 52 | 196, 220 | cloud, swan, bamboo |
| 1 | Glass | 8, 8 | 248, 248 | none |
| 2 | Paper | 48, 28 | 248, 248 | paper cranes |
| 3 | Ink | 20, 68 | 248, 228 | birds, boat |
| 4 | Christmas | 8, 8 | 248, 200 | sleigh, house |
| 5 | Tết | 8, 8 | 174, 176 | roof, pole, blossom |
| 6 | Cinder | 8, 8 | 248, 176 | kettle |

Tray icons can be made from the same `Mark`, see [Windows](windows.en.md#tray-icon).

## Included

- Vietnamese and English, with a button on the window that switches (`languages`).
- Light and dark, from `Theme.dark`.
- Keyboard and screen readers. In a contrast theme the scene gives way to the colours of Windows.
- `Motion.reduced`: no scene plays, only its result shows.
- Sounds of their own for each material, off with `sounds: false`.
- A scene at rest draws nothing.

For a still picture in docs or tests, call `_stage.still()`.
