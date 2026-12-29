<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="web/brand/cino-logo-dark.svg">
  <img src="web/brand/cino-logo-light.svg" width="72" alt="Cino">
</picture>

# cino-ui

**Every app has a story to tell.** This kit does the rest: components, motion, sound.<br>
Written in Slint for Rust apps on Windows and Android, with CSS in the same colours for the web.

[Tiếng Việt](README.md) · **English**

[![Version](https://img.shields.io/crates/v/cino-ui)](https://crates.io/crates/cino-ui)
[![Slint](https://img.shields.io/badge/Slint-1.19.1-0a7aff)](https://slint.dev)
[![License: PolyForm Shield 1.0.0](https://img.shields.io/badge/license-PolyForm%20Shield%201.0.0-lightgrey)](LICENSE)

[Getting started](docs/getting-started.en.md) · [Components](docs/components.en.md) · [What is new](CHANGELOG.md) · [Report a bug](https://github.com/iamcino/Cino-UI/issues)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/setup-dark-en.webp">
  <img src="docs/images/setup-light-en.webp" alt="The Christmas setup: the mark is complete and Santa has stopped below it">
</picture>

This is a setup window. The mark takes its colour with the progress, and the last piece falls in place at the end.

</div>

---

## Four materials, two seasons

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/materials-dark-en.webp">
  <img src="docs/images/materials-light-en.webp" alt="The setup in four materials: porcelain, glass, paper, ink">
</picture>

**Porcelain** paints swans, bamboo and waves after a jar of Chu Dau. **Glass** bends one sheet of crystal. **Paper** folds hills and lets cranes go. **Ink** soaks into a landscape. **Christmas** knits and **Tết** polishes lacquer: each is a fifth choice in its season, put away when it ends.

Every picture and sound is computed on the machine. No image files, no audio files. [Materials and sound](docs/materials.en.md) · [Setup window](docs/setup.en.md)

## Small apps, beside the tray

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/small-dark-en.webp">
  <img src="docs/images/small-light-en.webp" alt="A small app and its tray panel, in the Christmas theme">
</picture>

## Large apps, with everything

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/overview-dark-en.webp">
  <img src="docs/images/overview-light-en.webp" alt="A backup app built from the kit">
</picture>

<table>
<tr>
<td><img src="docs/images/glass-dark-en.webp" alt="The same app in glass, with the desktop showing through, dark"></td>
<td><img src="docs/images/notes-light-en.webp" alt="A notes app, light"></td>
</tr>
<tr>
<td><img src="docs/images/settings-dark-en.webp" alt="A settings page with a violet accent"></td>
<td><img src="docs/images/phones-light-en.webp" alt="Three phone screens"></td>
</tr>
</table>

Drawn straight from the kit, with sample data. Real apps that run on it: [Yeager](docs/screenshots/yeager-dark.png) and [UDM](docs/screenshots/udm-light.png).

## Taken care of

| | |
|---|---|
| **One call to connect** | `bootstrap!` saves the choices and follows the colours, language and accessibility of Windows |
| **For everyone** | Keyboard, screen reader, high contrast, large text. CI checks every change |
| **Two languages** | Every built-in text comes in Vietnamese and English |
| **Light** | Drawn by the graphics card, or by the CPU where there is none |
| **Private** | No telemetry, no ads |

No layout is mandatory. An app picks, adds and tells its own story.

## Quick start

Copy the [`examples/starter`](examples/starter) folder and change it. Or add the kit to your app, in four places:

**`Cargo.toml`** (current version 0.20.7)

```toml
[dependencies]
slint = { version = "1.19.1", default-features = false, features = ["std", "backend-default", "renderer-femtovg-wgpu", "renderer-software", "accessibility", "compat-1-2"] }
cino-ui = { version = "0.20.7", features = ["windows", "renderer-femtovg-wgpu"] }

[build-dependencies]
slint-build = "1.19.1"
cino-ui = { version = "0.20.7", default-features = false }
```

**`build.rs`**

```rust
fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(cino_ui::library_paths());
    slint_build::compile_with_config("ui/app.slint", config).expect("Slint UI failed to compile");
}
```

**`ui/app.slint`**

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

**`src/main.rs`**

```rust
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    // Keep `_kit` alive while the window runs.
    let _kit = cino_ui::bootstrap!(ui, "my-app");
    ui.run()
}
```

Run `cargo run`: a settings page that changes theme, colour and language, and remembers. Step by step in [Getting started](docs/getting-started.en.md).

See every component:

```bash
cargo run -p cino-ui-gallery
```

## Documentation

| You want to | Read |
|---|---|
| Make a first app | [Getting started](docs/getting-started.en.md) |
| Find a component | [Components](docs/components.en.md) |
| Pick a layout | [Layouts](docs/layouts.en.md) |
| Use porcelain, glass, paper, ink and sound | [Materials](docs/materials.en.md) |
| Use charts to click and paint on | [Charts](docs/charts.en.md) |
| Let an agent design with the kit | [Guide for agents](docs/agents.en.md) |
| Make a setup | [Setup window](docs/setup.en.md) |
| Change colours, fonts, density | [Theming](docs/theming.en.md) |
| Use the window frame, Mica, the tray icon | [Windows](docs/windows.en.md) |
| Use glass that shows the desktop | [Glass](docs/glass.en.md) |
| Make an Android app | [Sample app](examples/mobile/README.md) |
| Make a talk, PowerPoint and web | [Presentations](docs/slides.en.md) |
| Make web pages, landing pages, email | [Web](web/README.md), [Materials on the web](docs/web-materials.en.md), [Email](web/email/README.md) |
| Move to a new version | [Upgrading](docs/UPGRADING.en.md) |
| See why the kit is this way | [Design](docs/DESIGN.en.md), [design skills](tools/skills/README.md) |
| Build, change, contribute | [Build](docs/BUILD.en.md), [Contributing](CONTRIBUTING.md) |

## Platforms

| | |
|---|---|
| **Windows 11** | The main one: window frame, Mica, glass, tray icon |
| **Android 8+** | Components and a sample app, CI builds the APK. Not tried on a real phone yet |
| **Web** | Plain CSS and JavaScript in `web/` |
| **Linux** | CI builds and tests every change. No window frame or tray |

Needs Rust 1.101 or later and Slint 1.19.1.

## Licence

Copyright (c) 2026 Cino. The source is public under [PolyForm Shield 1.0.0](LICENSE): use it freely, in apps you sell too, but not to make something that competes with Cino UI or with Cino's own apps. [COMMERCIAL.md](COMMERCIAL.md) lists what is allowed and what needs a question first. Versions up to 0.15.4 stay under PolyForm Noncommercial; see [NOTICE.md](NOTICE.md).

- Inter and the optional font packs: [SIL Open Font License 1.1](ui/fonts/OFL.txt).
- Microsoft's Fluent UI System Icons: [MIT licence](ui/glyphs/fluent/LICENSE).
- Built on [Slint](https://slint.dev).

The source is on [GitHub](https://github.com/iamcino/Cino-UI), with a mirror on [GitLab](https://gitlab.com/cino-group/cino-ui).
