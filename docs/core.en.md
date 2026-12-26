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

## Draw a whole window in one picture

`window::Painter` draws the ground, cards, keys, rules and other pictures into one texture. The shell lays that texture under its text. This is the way to go for a new shell.

```rust
use cino_ui::draw::{gpu::Card, material::{Kind, Part, Surface}};
use cino_ui::draw::window::{Ground, Item, Painter, What, Window};

let mut painter = Painter::on(Card { device, queue });
let card = Surface {
    kind: Kind::Glass, part: Part::Card,
    width: 400.0, height: 130.0, radius: 18.0,
    dark: false, accent: [0, 90, 200],
    on: 0.0, press: 0.0, glow: 0.0, touch: (0.0, 0.0),
    seed: 1,
};
let key = Surface { part: Part::Key, width: 116.0, height: 88.0, radius: 14.0, seed: 2, ..card };
let items = [
    Item { at: [20.0, 60.0], alpha: 1.0, what: What::Surface(card) },
    Item { at: [36.0, 80.0], alpha: 1.0, what: What::Surface(key) },
];
if painter.ready(Kind::Glass) == Some(true) {
    let texture = painter.draw(&Window {
        kind: Kind::Glass, dark: false,
        width: 440.0, height: 528.0, scale: 1.5,
        ground: Ground::Clear(0.5), items: &items,
    });
}
```

- `items` go from the lowest to the one on top. Each piece of glass bends what was drawn before it: a card bends the scene at the foot of the window, a key bends the card.
- Glass and Paper are worked out on the card. The other materials are drawn by the CPU and kept by the painter; the call is the same for all seven.
- `What::Picture` takes a texture of `scene::gpu`, `live::gpu` or the app, with colours multiplied by their cover. `Part::Scene` gives the scene at the foot of the window.
- `Ground::Clear` lets the desktop show through Glass, and needs a see-through window. The desktop shows straight, not bent, because Windows does not give its picture to an app.
- Call `draw` only when something changed. The texture is the same one until the size changes.
- Call `ready` ahead of a change of material, so the shaders are built in time. Without a card, draw each surface with `material::surface`.
- A field is a `Part::Well`. In ink it is one stroke of the brush at its foot, with no box; take `on` from 0 to 1 when the field gets the focus and a wetter stroke runs over it from the left.

## What is in the core

| Module | What it gives |
|---|---|
| `material` | Keys, cards, wells, grounds and rules of the seven materials |
| `scene` | The setup scenes; `director` turns states into movement, `mark` draws the logo and tray icons |
| `window` | A whole window in one texture, glass bends what lies behind it |
| `chart` | Shapes of bands and tiles, and which one is under the pointer |
| `live` | Charts made of the material and the drop of glass, on the card (`live::gpu::Painter`) |
| `sound` | The sounds as numbers or WAV |
| `season` | Which season it is today |

## What the shell has to do

The window, layout, text, input, keyboard, screen reader, the pace of frames and the movement of keys. For Slint these are in `ui/`, `src/material.rs`, `src/live/` and `src/scene/stage.rs`; reading those files is the quickest way to write another shell.
