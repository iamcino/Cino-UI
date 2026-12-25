# Design

[Tiếng Việt](DESIGN.md) · **English**

> `Cargo.toml`: `cino-ui` `0.18.0` (`v0.18.0`). Slint `1.19.1` (`compat-1-2`).

This page explains why the kit is the way it is, for people who change the kit or write components on top of it. How to use it is in [Theming](theming.en.md), [Components](components.en.md) and [Windows](windows.en.md).

## Principles

1. **The kit does the base, the app does the screens.** The kit has colours, controls, dialogs, layouts and the window frame. Screens, words and logic belong to the app.
2. **Few inputs.** An app sets a few values in `Theme`, and every other colour and size is worked out. Changing the theme therefore never leaves one spot behind.
3. **Usable by everyone.** Keyboard, screen reader, high contrast and large text are part of each component, not options.
4. **Two equal languages.** Default text goes through `Lang.t(vi, en)`, and an app can override it.
5. **Improved by real apps.** A component made in one app that others can use moves into the kit.
6. **No tracking, no ads.**

## Colour

- **For a new colour,** add an `out property` in `ui/theme.slint`, worked out from the existing inputs. Never write a hex value in a component. A new input needs the owner's agreement.
- **Text reaches 4.5:1,** secondary text included. Meaningful icons, control edges and the focus ring reach 3:1. `tools/contrast.py` checks the main pairs on the real theme.
- **People pick the accent,** so white text cannot be assumed to be readable. `accent-fill` and `accent-text` adjust the lightness of the accent, and `on-accent` picks a text colour to suit it.
- **Tokens with alpha** (`label2`, `label3`, `separator`, `sidebar-sel`, `sidebar-hover`, `scrim`, `shadow`, and every glass surface) have to be measured after blending onto the real background.
- **States never change size.** Hover, press, selection and disabled only change colour, so the layout does not jump.

### Focus ring

The focus ring is white in dark mode and black in light mode, so it reaches 3:1 on the accent and on ordinary surfaces. It shows only when a person moves by keyboard and hides when they use the mouse. Do not let a parent element clip it.

### Two themes, one layout

Cinder has solid surfaces in the style of Windows 11. The materials are real things, drawn: porcelain, glass, paper, ink. All share positions and spacing, so people can switch without looking for things again. The corners follow the material. See [Materials](materials.en.md) and [Glass](glass.en.md).

## Hit targets and density

- **The smallest hit target is 28px,** measured on the area that takes the click, not on the icon. Compact density stops exactly there.
- **Touch density is 44px,** following Apple's advice; list items are 48px, following Material.
- **Spacing follows a 4px grid.** Gaps between groups are larger than gaps inside a group.
- **One window, one density.**

## Type

| Token | Size | Fluent 2 step |
|---|---|---|
| `fs-title-large` | 40px | Title Large |
| `fs-display` | 28px | Title |
| `fs-page`, `fs-subtitle` | 20px | Subtitle |
| `fs-title` | 18px | Body Large |
| `fs-body` | 14px | Body |
| `fs-heading` | 14px, weight 600 | Body Strong |
| `fs-sub`, `fs-caption` | 12px | Caption |

- **Inter is the default font** because its digits have equal widths, it stays crisp at small sizes on Windows, and stacked Vietnamese tone marks fit inside the line. Its four weights, 400, 500, 600 and 700, are cut down to Latin and Vietnamese, about 89 KB a file.
- **Nothing is smaller than 12px.**
- **Line height** is 1.25 for titles, 1.3 for body and 1.36 for secondary text, because Inter's own line box is already 1.21em. Be Vietnam Pro adds 0.08.
- **Other fonts are scaled** so their 14px looks as large as Inter's: IBM Plex Sans 1.05, Lexend 1.04, Be Vietnam Pro and Geist 1.03, Noto Sans 1.02.
- **Weights:** 400 for body, 500 for values, 600 for titles, group headings and buttons. The kit itself no longer uses 700.
- **Numbers that keep changing,** such as speed, size and time, need a fixed-width, right-aligned column so they do not shake.
- **Long text** wraps or can be read in full some other way. It is never cut off silently.

## Icons

- **`Fluent`** has one-colour icons for navigation, buttons and controls, tinted by `Icon.color`. The selected entry switches to the filled form instead of being recoloured.
- **`Cino`** has many-colour icons for category tiles and file kinds. Their colours are fixed; selection shows in the row background and bold text.
- Never use both sets for the same role on one screen.
- A disabled icon fades to 45%.

The sources and hashes of the Fluent icons are in [`FLUENT-PROVENANCE.md`](../ui/glyphs/sources/FLUENT-PROVENANCE.md).

## Motion

Every duration comes from `Motion`; components never write a number. That is how `Motion.reduced` can stop all of it at once.

| Token | Duration | Used for |
|---|---|---|
| `Motion.fast` | 90ms | Hover, press |
| `Motion.base` | 160ms | State changes, selection |
| `Motion.enter` | 200ms | Pages and popups appearing, sliding up `Motion.rise` 8px |
| `Motion.slow` | 260ms | Switch and slider thumbs, sub-pages sliding in |

Curves: `Curves.decelerate` to appear, `Curves.standard` to move, `Curves.accelerate` to leave. Countdowns and loading dots are content, so they do not use `Motion`.

Only what changed moves, and it moves from where it was: a mark glides to the new choice, a row opens in place, digits roll. A material answers a finger in its own way; those times are in the `Material` global. The rules, with the reasons, are in the [cino-ui-motion skill](../tools/skills/cino-ui-motion/SKILL.md).

## Window frame

- **The kit draws the frame but answers Windows like a real one.** It tells Windows which point is the title, a button or an edge, so dragging, resizing and Snap Layouts work naturally.
- **Corners are rounded in two ways.** Windows gives a smooth edge and a shadow, but not on virtual machines or Windows 10. Cutting the window region is round everywhere, but slightly jagged and without a shadow. `CornerMode::Auto` chooses.
- **The kit is never see-through until the backdrop is applied.** Mica only shows once the app sets `mica-active`, so a window never ends up with no background.
- **The title row is for dragging.** Everything clickable sits below it. The close button uses the standard Windows red, `#c42b1c`.
- **No renderer is pulled in.** The app picks FemtoVG, Skia or software and pays only for its choice. Only Skia can blur what is inside the app.

## Names

- The library key is `@cino-ui`. Globals keep short names: `Theme`, `Lang`, `Motion`, `Fluent`, `Cino`.
- Tokens are written in `kebab-case`: `window-bg`, `label2`.
- A release that only adds raises the last number. A rename, removal or change of meaning raises the middle one and gets an entry in [Upgrading](UPGRADING.en.md).

## Release size

The recommended profile, placed in the workspace root `Cargo.toml`:

```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
strip = true
```

Measured on the gallery on 2026-12-09:

| Build | exe size | Build time |
|---|---|---|
| Default | 20.17 MB | 227 s |
| Software renderer | 19.10 MB | 164 s |
| Profile above, FemtoVG | 9.80 MB | 190 s |
| Profile above, software | 9.28 MB | 202 s |

- Large apps take longer to build because of `lto` and `codegen-units = 1`.
- Keep a copy that is not stripped when you release, so crash reports can be read.
- The kit does not set `panic = "abort"`, because it changes how the app handles errors. Each app decides.
- Choose the software renderer to avoid depending on a graphics driver, not to save size: it uses more CPU and battery when scrolling.
