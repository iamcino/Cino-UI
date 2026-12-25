# The drawing core

[Tiếng Việt](core.md) · **English**

All that makes the look of the kit is in `cino_ui::draw`: materials, scenes, charts, the drop of glass, sounds. It takes numbers and gives pictures, and does not know which toolkit shows them. The components and the `bind_*!` macros are the layer for Slint on top of it.

An app with Slint has no need of this page. It is for taking the materials to another toolkit. The API of the core may still change between 0.x versions.

## Use it without Slint

```toml
cino-ui = { version = "0.20", default-features = false, features = ["draw-gpu"] }
```

`draw` draws on the CPU only and brings no crate along. `draw-gpu` adds wgpu.

## Draw a surface on the CPU

```rust
use cino_ui::draw::{material::{surface, Kind, Part, Surface, PAD}, Pixels};

let key = Surface {
    kind: Kind::Glass, part: Part::Key,
    width: 90.0, height: 36.0, radius: 12.0,
    dark: false, accent: [0, 90, 200],
    on: 0.0, press: 0.0, glow: 0.0, touch: (45.0, 18.0),
    seed: 1,
};
let picture: Pixels = surface(&key, 1.5);
// picture.width, picture.height, picture.data
```

- `on`, `press` and `glow` go from 0 to 1 and `touch` is where the finger is. The shell moves these numbers in time, the core draws each step.
- The picture is `PAD` wider than the surface on each side, for the shadow.
- The colours of `Pixels` are not multiplied by their cover (straight alpha), rows of RGBA from the top.
- If the toolkit has a picture type of its own, implement `Sheet` for it: the core then writes right into it, without a copy.
- Keep the pictures of surfaces at rest. The core does not keep them for you.

## Draw on the graphics card

```rust
use cino_ui::draw::{gpu::Card, scene::{cpu::Pictures, gpu::Gpu, mark::Mark, story::Pose, Look}};

let mark = Mark::default();
let pictures = Pictures::paint(Look::Paper, false, 1.0, &mark);
let mut gpu = Gpu::on(Card { device, queue });
if gpu.ready() == Some(true) {
    let pose = Pose::finished(Look::Paper, false);
    let texture = gpu.draw([760, 500], &pose, &pictures, &mark, None);
}
```

- `device` and `queue` belong to wgpu 30, are opened by the shell, and must be of the card the window uses.
- `ready()` gives `None` while the shaders are being built. Meanwhile `scene::cpu::Cpu` can draw the same scene.
- The texture is RGBA8 with colours multiplied by their cover (premultiplied).

## What is in the core

| Module | What it gives |
|---|---|
| `material` | Keys, cards, wells, grounds and rules of the seven materials |
| `scene` | The setup scenes; `director` turns states into movement, `mark` draws the logo and tray icons |
| `chart` | Shapes of bands and tiles, and which one is under the pointer |
| `live` | Charts made of the material and the drop of glass, on the card (`live::gpu::Painter`) |
| `sound` | The sounds as numbers or WAV |
| `season` | Which season it is today |

## What the shell has to do

The window, layout, text, input, keyboard, screen reader, the pace of frames and the movement of keys. For Slint these are in `ui/`, `src/material.rs`, `src/live/` and `src/scene/stage.rs`; reading those files is the quickest way to write another shell.
