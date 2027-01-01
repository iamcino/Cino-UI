# Getting started with cino-ui

[Tiếng Việt](getting-started.md) · **English**

This page takes you from an empty folder to a running app, then explains the choices you will meet. To go faster, copy [`examples/starter`](../examples/starter) and change it.

## What you need

- Rust 1.101 or later.
- Slint 1.19.1. The kit is built and tested with this version, so the app uses the same one.
- On Linux: the `libfontconfig1-dev` package (Debian, Ubuntu).

## 1. Declare it in `Cargo.toml`

```toml
[dependencies]
slint = { version = "1.19.1", default-features = false, features = ["std", "backend-default", "renderer-femtovg-wgpu", "renderer-software", "accessibility", "compat-1-2"] }
cino-ui = { version = "0.20.8", features = ["windows", "renderer-femtovg-wgpu"] }

[build-dependencies]
slint-build = "1.19.1"
cino-ui = { version = "0.20.8", default-features = false }
```

`cino-ui` appears twice: once for the app, once for `build.rs`, which needs to find the `.slint` files. Both must be the same version. An app you ship should pin it exactly (`"=x.y.z"`), so every build draws the same interface.

The kit's features:

| Feature | Turn it on when |
|---|---|
| `runtime` | Always on by default. Colours, `bootstrap!`, accessibility, the tray icon |
| `winit` | You drag, resize or minimise a frameless window from Rust |
| `windows` | The app runs on Windows. Window frame, Mica, glass, reading system settings. Brings `winit` |
| `renderer-femtovg-wgpu`, `renderer-femtovg`, `renderer-skia`, `renderer-software` | Picks how it draws, see [Pick a renderer](#pick-a-renderer) |
| `android` | You want light touch feedback on Android |
| `render` | You draw screens to PNG files without a display |
| `materials` | You use porcelain, glass, paper and ink, or their sounds. See [Materials and sounds](materials.en.md) |
| `gpu` | The graphics card draws the scenes of the [setup window](setup.en.md) and the [charts](charts.en.md). Brings `materials` and `renderer-femtovg-wgpu`. The old name `gl` still works |

The `windows` feature does nothing on other systems, so one line is enough.

## 2. Point to the kit in `build.rs`

```rust
fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(cino_ui::library_paths());
    slint_build::compile_with_config("ui/app.slint", config).expect("Slint UI failed to compile");
}
```

`library_paths()` tells Slint where `@cino-ui` and `@cino-ui-fonts` are.

## 3. Write the interface in `ui/app.slint`

```slint
import { Theme, Lang, Page, GroupBox, ToggleRow, AppearanceGroup } from "@cino-ui";
export { Theme, Lang, AppearanceEvents } from "@cino-ui";

export component AppWindow inherits Window {
    preferred-width: 720px;
    preferred-height: 560px;
    background: Theme.window-bg;
    default-font-family: Theme.font;

    Page {
        title: Lang.t("Cài đặt", "Settings");
        GroupBox {
            title: Lang.t("Thông báo", "Notifications");
            ToggleRow { title: Lang.t("Bật thông báo", "Turn on notifications"); }
        }
        AppearanceGroup { }
    }
}
```

Three things to remember:

- **The `export` line** hands `Theme`, `Lang` and `AppearanceEvents` to Rust. With one missing, `bootstrap!` does not compile.
- **`default-font-family: Theme.font`** makes text use the kit's font.
- **`Lang.t(vi, en)`** for every text a person sees.

Do not declare `Theme`, `Lang` or a component with a kit name again in the app.

## 4. Wire it in `src/main.rs`

```rust
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    // Keep `_kit` alive while the window runs.
    let _kit = cino_ui::bootstrap!(ui, "my-app");
    ui.run()
}
```

`"my-app"` names the folder the settings go to: plain letters, digits, `.`, `_` and `-` only.

What `bootstrap!` does:

| Job | Details |
|---|---|
| Loads the saved choices | `%APPDATA%\my-app\appearance.ini` on Windows, `~/.config/my-app/` elsewhere |
| Saves what the user changes | Every row in `AppearanceGroup` |
| "Auto" | Colour mode, language and accent follow Windows. This is the default on the first start |
| Accessibility | Less transparency, high contrast and text size, as set in Windows |

On Windows the kit listens for the system's change messages, so the app follows almost at once and is not woken to look while it sits in the tray.

`bootstrap!` leaves the window frame, Mica and glass alone. They are in [Windows](windows.en.md).

## When the app changes something outside Slint

A tray icon, the window backdrop and strings in Rust do not follow the interface by themselves. Read the values once after `bootstrap!`, then listen for system changes:

```rust
ui.global::<AppearanceEvents>().on_os_changed({
    let ui = ui.as_weak();
    move || {
        let Some(ui) = ui.upgrade() else { return };
        let dark = ui.global::<Theme>().get_dark();
        // Redraw the tray icon, change the backdrop...
    }
});
```

`os-changed` runs only when the system changes. For a change the user makes in the app, use the callbacks of `AppearanceGroup`, such as `dark-changed`. Do not set `on_changed` or `on_accent_picked` of `AppearanceEvents` again: `bootstrap!` uses those two to save.

## When the app has its own settings store

You do not need `bootstrap!`. Do four things yourself:

1. At start, set `Theme.*`, `Lang.english` and the three values `AppearanceEvents.auto-dark`, `auto-language`, `auto-accent` from your saved settings.
2. Call `cino_ui::set_os_look!(ui.global::<AppearanceEvents>(), cino_ui::prefs::os_look())`, then `invoke_apply_auto()`.
3. Keep the timer that `cino_ui::prefs::watch_look` returns. In its callback, call `set_os_look!`, then `invoke_follow_os()`. Do the same with `watch_os` for accessibility.
4. Wire the callbacks of `AppearanceGroup`, `auto-changed` included, to save.

If you use the `prefs::Appearance` struct, note that `..Default::default()` leaves all three Auto choices off. Fill them from the saved values. On a first start use `Appearance::first_run()`.

## Pick a renderer

| Renderer | Good | Less good |
|---|---|---|
| `renderer-femtovg-wgpu` | Uses the GPU through Direct3D 12 on Windows, Metal on macOS, Vulkan on Linux. The one to take | Does not blur what is behind a glass card. About 3.5 MB more in the exe than OpenGL |
| `renderer-femtovg` | Small, uses the GPU through OpenGL | Windows stay empty on some computers (Radeon 780M). No `gpu` |
| `renderer-skia` | Every glass effect inside the app. Run with `SLINT_BACKEND=winit-skia` | Larger exe, slow build, needs a C++ toolchain |
| `renderer-software` | Needs no GPU | Uses the CPU when scrolling and animating |

Turn on the same renderer in both `slint` and `cino-ui`. If in doubt, turn on `renderer-femtovg-wgpu` together with `renderer-software` and call `windows::select_backend()`: a graphics card that starts is used, otherwise the CPU draws.

## Slint edition

Slint compiles `.slint` files as edition 1.18 by default, and the kit works with it. The starter app and the gallery use edition 1.19 by adding `.with_edition((1, 19))` in `build.rs`. A new app should turn it on from the start.

## Large windows on Windows

Slint builds components on the stack, and the main thread on Windows has only 1 MB. An app with many pages can overflow it as it opens, in debug builds above all. Add this to `build.rs`:

```rust
if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/STACK:8388608");
    } else {
        println!("cargo:rustc-link-arg-bins=-Wl,--stack,8388608");
    }
}
```

## A smaller exe

Put this block in the `Cargo.toml` at the workspace root. For the gallery it takes the file from 20.17 MB to 9.80 MB:

```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
strip = true
```

In return, builds take longer and a crash loses its function names. Keep one copy without `strip` for each release. All measurements are in [Design](DESIGN.en.md#release-size).

## Tests and screenshots

- **Screen images:** turn on the `render` feature, call `cino_ui::render::init()` before creating the window, then `cino_ui::render::render(...)`. It works on a Linux CI runner without a display.
- **Tests that read pixels:** set `Motion.reduced` to `true`, or wait about 300 ms, so you do not catch a page while it appears.
- **Tests by spoken name:** use `i-slint-backend-testing`. There are examples in `examples/starter/src/main.rs`.

## Common problems

| What you see | Why |
|---|---|
| `@cino-ui` is not found | `build.rs` lacks `with_library_paths(cino_ui::library_paths())` |
| `bootstrap!` says `Theme`, `Lang` or `AppearanceEvents` is missing | The root `.slint` file does not `export` all three |
| Settings are not saved or do not follow Windows | `_kit` was dropped early. Name the variable `_kit`, not `_` |
| `NumberBox` ignores a number the app sets | Bind both ways: `value <=> root.x`. A one-way binding ends at the first edit |
| Slint warns about the type `easing` | The app re-exports `Curves`. Only `import` it |
| The app closes as soon as it opens on Windows | The stack overflowed, see [Large windows on Windows](#large-windows-on-windows) |

## Read next

- [Layouts](layouts.en.md): pick a frame for the main screen.
- [Components](components.en.md): find the part you need.
- [Upgrading](UPGRADING.en.md): read it before each change of kit version.
