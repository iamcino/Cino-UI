<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="web/brand/cino-logo-dark.svg">
  <img src="web/brand/cino-logo-light.svg" width="72" alt="Cino">
</picture>

# cino-ui

A Slint interface kit for Rust apps: Windows, Android and the web, in Vietnamese and English.

[Tiếng Việt](README.md) · **English**

[![Version](https://img.shields.io/crates/v/cino-ui)](https://crates.io/crates/cino-ui)
[![Slint](https://img.shields.io/badge/Slint-1.19.1-0a7aff)](https://slint.dev)
[![License: PolyForm Shield 1.0.0](https://img.shields.io/badge/license-PolyForm%20Shield%201.0.0-lightgrey)](LICENSE)

[Getting started](docs/getting-started.en.md) · [Components](docs/components.en.md) · [What's new](CHANGELOG.md) · [Report a bug](https://github.com/iamcino/Cino-UI/issues)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/overview-dark-en.webp">
  <img src="docs/images/overview-light-en.webp" alt="An app built from cino-ui">
</picture>

</div>

---

## What is in the kit

- **Two themes, one layout.** Cinder has solid Windows 11 style surfaces, Liquid Glass has translucent ones. Both come in light and dark with an accent colour of your choice.
- **Enough components for a whole app.** Buttons, fields, lists, tables, dialogs, navigation, window frames, and a set of their own for phones.
- **Ready-made layouts.** Eleven layouts, most of which follow the window width.
- **One call to wire an app.** `bootstrap!` loads and saves the Appearance choices, and follows the colour mode, language, accent and accessibility settings of Windows.
- **Accessibility built in.** Keyboard, screen readers, high contrast and large text. CI checks contrast and spoken names.
- **Two languages.** Every built-in text has a Vietnamese and an English form.
- **No telemetry, no ads.**

The kit is a foundation, not a mould. An app builds its own screens from the parts.

<table>
<tr>
<td><img src="docs/images/glass-dark-en.webp" alt="The same app in Liquid Glass, dark"></td>
<td><img src="docs/images/notes-light-en.webp" alt="A notes app, light"></td>
</tr>
<tr>
<td><img src="docs/images/settings-dark-en.webp" alt="A settings page with a violet accent"></td>
<td><img src="docs/images/phones-light-en.webp" alt="Three phone screens"></td>
</tr>
</table>

The pictures are drawn straight from the kit, with sample data. Two real apps run on cino-ui: [Yeager](docs/screenshots/yeager-dark.png) and [UDM](docs/screenshots/udm-light.png).

## Quick start

The fastest way is to copy the [`examples/starter`](examples/starter) folder. To add the kit to an app you already have, four places change:

**`Cargo.toml`** (current version 0.15.4)

```toml
[dependencies]
slint = { version = "1.19.1", default-features = false, features = ["std", "backend-default", "renderer-femtovg", "accessibility", "compat-1-2"] }
cino-ui = { version = "0.15.4", features = ["windows", "renderer-femtovg"] }

[build-dependencies]
slint-build = "1.19.1"
cino-ui = { version = "0.15.4", default-features = false }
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

`cargo run` now shows a settings page that switches theme, colours and language, and remembers the choices. Each step is explained in [Getting started](docs/getting-started.en.md).

## Documentation

| You want to | Read |
|---|---|
| Build a first app, pick a renderer, make the exe smaller | [Getting started](docs/getting-started.en.md) |
| Find a component and see what it does | [Components](docs/components.en.md) |
| Change colours, fonts, icons, density | [Theming](docs/theming.en.md) |
| Pick a layout for a screen | [Layouts](docs/layouts.en.md) |
| Frameless windows, Mica, glass, the tray icon | [Windows](docs/windows.en.md) |
| Use the glass theme | [Liquid Glass](docs/liquid-glass.en.md) |
| Build an Android app | [Android sample](examples/mobile/README.md) |
| Build a website or web app with the same look | [Web](web/README.md) |
| Write email with the same look | [Email templates](web/email/README.md) |
| Move to a new version | [Upgrading](docs/UPGRADING.en.md) |
| Know why it is designed this way | [Design](docs/DESIGN.en.md) |
| Build, check and contribute | [Building](docs/BUILD.en.md), [Contributing](CONTRIBUTING.md) |

## See it run

```bash
cargo run -p cino-ui-gallery
```

The gallery has eight pages with nearly every component, in light, dark, Vietnamese and English. Screenshots are in [docs/screenshots](docs/screenshots/).

## Platforms

| Platform | State |
|---|---|
| Windows 11 | The main platform. Has its own window frame, Mica, glass and tray icon |
| Android 8 and later | Components and a sample app; CI builds the APK. Not tried on a real phone yet |
| Web | Plain CSS and JavaScript in `web/`, with the same colours and type sizes |
| Linux | CI builds and tests it on every change. No window frame or tray part |

Needs Rust 1.95 or later and Slint 1.19.1.

## Licence

Copyright (c) 2026 Cino. The source is public under [PolyForm Shield 1.0.0](LICENSE): use it freely, in apps you sell too, but not to make something that competes with Cino UI or with Cino's own apps. [COMMERCIAL.md](COMMERCIAL.md) lists what is allowed and what needs a question first. Versions up to 0.15.4 stay under PolyForm Noncommercial; see [NOTICE.md](NOTICE.md).

- Inter and the optional font packs: [SIL Open Font License 1.1](ui/fonts/OFL.txt).
- Microsoft's Fluent UI System Icons: [MIT licence](ui/glyphs/fluent/LICENSE).
- Built on [Slint](https://slint.dev).

The source is on [GitHub](https://github.com/iamcino/Cino-UI), with a mirror on [GitLab](https://gitlab.com/cino-group/cino-ui).
