# Windows

[Tiếng Việt](windows.md) · **English**

This page is for apps that use the kit's own window frame on Windows 11: a custom title bar, rounded corners, Mica, glass and the tray icon. An app with an ordinary system window does not need it. It takes the `windows` feature.

The gallery is a full running example: `apply_gallery_frame` and `apply_gallery_backdrop` in [`examples/gallery/src/main.rs`](../examples/gallery/src/main.rs).

## What the frame does

The kit draws the whole frame, while Windows still knows where the title bar, buttons and edges are. So dragging, resizing and Snap Layouts on the maximise button work as in an ordinary window.

## Wire it up

**1. Choose the backend** before you create the first window:

```rust
#[cfg(windows)]
cino_ui::windows::select_backend();
```

With `renderer-femtovg-wgpu` it starts the graphics card through Direct3D 12 before there is a window. Without a card, with a driver that does not start, or with an old Intel driver that draws windows squeezed, the CPU draws, so the app needs `renderer-software` too. An app with its own `slint::BackendSelector` passes the result of `windows::graphics()` to `require_wgpu_30`, and picks the renderer `software` on `None`.

In an app still on OpenGL (`renderer-femtovg`) it picks the CPU on built-in Radeon 740M, 760M and 780M graphics, because OpenGL windows stay empty there; with a `BackendSelector` of your own ask `windows::safe_renderer()`.

**An app that rests in the tray** can give the card back while no window is open. `select_backend()` keeps it, so the next window opens at once, but the driver takes about 90 MB of memory all the time. `windows::graphics_when_shown()` starts it with the window instead:

```rust
// Before any window, and before other threads start.
unsafe { std::env::set_var("SLINT_DESTROY_WINDOW_ON_HIDE", "1") };
slint::BackendSelector::new()
    .backend_name("winit".into())
    .require_wgpu_30(cino_ui::windows::graphics_when_shown())
    .select()?;

// After the window is hidden:
cino_ui::material::forget();
```

Ask `windows::safe_renderer()` first. If it names a renderer, the card of this PC draws wrong: use `.renderer_name(name.into())` in place of `require_wgpu_30`.

Create the window's component (`MyWindow::new()`) the first time it is opened, not when the app starts: Slint makes the native window of every component that exists as soon as the event loop runs, hidden ones too, and that starts the card.

| Private memory, Radeon RX 7600 XT / 780M | In the tray, no window created yet | Window open | Closed again |
|---|---|---|---|
| Card kept | 103 / 105 MB | 237 / 303 MB | 237 / 303 MB |
| Card given back | 13 / 13 MB | 229 / 285 MB | 31 to 160 / 215 to 251 MB |
| CPU | 13 / 13 MB | 45 / 49 MB | 26 / 27 MB |

So the gain is certain until the first window opens; how much comes back after it is up to the driver (measured 2.5 seconds after closing). An app that must stay small all day draws on the CPU. Opening a window again takes 0.5 to 0.9 seconds instead of 30 ms. The CPU does not take over by itself here: if showing the window or running the event loop returns an error, start the app again with `SLINT_BACKEND=winit-software`. An app with a frame needs `bind_frame` from 0.20.0, which puts the frame on each new window.

**2. In `.slint`,** give the window a `frame` property and pass it to `WindowShell`, `AppLayout` (or `TitleBar`) and `ResizeFrame`:

```slint
import { WindowFrame, WindowShell, AppLayout, ResizeFrame } from "@cino-ui";
export { WindowFrame } from "@cino-ui";
```

Add `in property <WindowFrame> frame;` and `no-frame: true;` to the `Window`. Wire the title bar's minimise, maximise and close callbacks, because the keyboard and other systems use them.

**3. After `show()`,** bind the frame and keep the returned timer until the window closes:

```rust
#[cfg(windows)]
fn bind_window(ui: &AppWindow) -> slint::Timer {
    use cino_ui::windows::{bind_frame, CornerMode, FrameConfig};
    let config = FrameConfig {
        radius: ui.global::<Theme>().get_r_window() as i32,
        corners: CornerMode::Auto,
        ..Default::default()
    };
    bind_frame(ui, config, |ui, config, state| {
        ui.set_frame(WindowFrame {
            native: state.native,
            active: state.active,
            maximized: state.maximized,
            resizable: config.resizable,
            minimize: config.minimize,
            maximize: config.maximize,
            radius: config.radius as f32,
            caption_height: config.caption_height as f32,
            button_width: config.button_width as f32,
            button_height: config.button_height as f32,
            hover_hit: state.hover_hit,
            pressed_hit: state.pressed_hit,
            smooth: state.smooth,
        });
    })
}
```

Bind each window once. To change the configuration, drop the old timer and bind again.

## Rules for the title bar

- The title row holds only the app or page name, the 16px app icon and the window buttons. Menus, search and commands go below it, in a `PageHeader`.
- If something clickable has to be in that row, list each control in `FrameConfig.clickable`, in logical pixels: left, top, right, bottom. A negative left, or a right of 0 or less, counts from the window's right edge, so it holds when the window is resized: `[-190, 10, -150, 42]`. Otherwise a click there drags the window. The old `exclusions` has no effect.
- `AppLayout.sidebar-width` paints the sidebar colour up to the top edge, but the part inside the title row is only for dragging.
- The radius in `FrameConfig` and in `Theme` must match, as in the example.

## Window corners

| `CornerMode` | Result |
|---|---|
| `Classic` (default) | The kit cuts the corners. Round on every machine, but the edge is slightly jagged and there is no shadow |
| `Smooth` | Windows rounds them: a smooth edge and a shadow. Square on Windows 10 and virtual machines |
| `Auto` (recommended) | `Smooth` on Windows 11 with a real graphics card, otherwise `Classic` |

Glass and Mica need `Smooth` or `Auto`.

## Window backdrop

| `BackdropMode` | Used for |
|---|---|
| `None` (default) | Cinder, a solid background |
| `ClearGlass` | The Glass material, see [Glass](glass.en.md) |
| `CrystalAcrylic` | The same with a light tint |
| `Mica`, `Acrylic`, `Tabbed` | The materials built into Windows 11 |

`ClearGlass` and `CrystalAcrylic` use a Windows function that is not documented, so a Windows update may change them. Test on light and dark wallpapers.

### Frosted background and Mica

In Cinder, the "Frosted background" choice lets the wallpaper colour show through Mica. The kit only makes the background see-through once the app says Mica is applied, so a window never ends up with no background. This function handles Mica and [glass](glass.en.md):

```rust
#[cfg(windows)]
fn apply_backdrop(ui: &AppWindow) {
    use cino_ui::windows::{set_window_backdrop, should_reduce_transparency, BackdropMode};
    let theme = ui.global::<Theme>();
    let reduce = should_reduce_transparency();
    let material = ui.global::<Material>();
    let glass = material.get_glass() && !reduce;
    let want_mica = !material.get_drawn() && theme.get_frosted() && !reduce
        && ui.get_frame().native && ui.get_frame().smooth;
    let mode = if glass {
        BackdropMode::ClearGlass
    } else if want_mica {
        BackdropMode::Mica
    } else {
        BackdropMode::None
    };
    let applied = set_window_backdrop(ui.window(), mode, theme.get_dark()).is_ok();
    theme.set_mica_active(want_mica && applied);
    material.set_see_through(glass && applied);
}
```

Call it when the user changes the theme, the frosted choice or the colour mode, and when the system changes (`on_os_changed`). Show the row in settings with `AppearanceGroup { show-frosted: true; mica-available: root.frame.native && root.frame.smooth; }`.

## Tray icon

`cino_ui::tray` paints the tray icon in the accent and for a light or dark taskbar. The taskbar can be light while the app is dark, so read it separately:

```rust
use cino_ui::tray::{Taskbar, TrayArt};

let art = TrayArt::parse(TRAY_BIN).expect("tray.bin");
let frame = art.pick(cino_ui::windows::tray_icon_size());  // the size for this DPI
let bar = Taskbar::from_light(cino_ui::windows::taskbar_prefers_light());
let rgba = frame.render_on(&look, bar);
```

- `tray.bin` is made from the app's SVG by `tools/make_icons.py`.
- For the Windows 11 style update dot, use `render_badged` with `Badge::Dot { fill: DOT_BLUE }`.
- Redraw when `on_os_changed` runs or the user changes the accent. The kit does not watch the taskbar on its own, so an app that wants to follow it closely redraws on `WM_SETTINGCHANGE`.
- An app that changes with the material draws its icon from the `Mark` of the [setup](setup.en.md#your-own-mark) and needs no `tray.bin`:

```rust
use cino_ui::scene::{mark::icon, Look};

let side = cino_ui::windows::tray_icon_size();
let dark_bar = !cino_ui::windows::taskbar_prefers_light();
// `lit` is the app switched on; off is the material before it has any colour.
let mut rgba = icon(&mark, Look::from_index(kind), dark_bar, lit, side);
cino_ui::tray::paint_update_dot(&mut rgba, side, cino_ui::tray::DOT_BLUE);  // when an update is out
```

  Below 48px it is flat bars in the colours of the material, with enough contrast on a light and a dark taskbar. From 48px on it is the mark in the material itself, or your own picture from `Mark.paint`.
- `cino_ui::windows::set_menu_theme(dark)` turns the tray menu dark or light.

## When something fails

No function here stops the app. If binding the frame fails, the kit writes a log line, `frame.native` stays `false`, and the title bar falls back to Slint's own dragging.
