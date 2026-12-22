<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="web/brand/cino-logo-dark.svg">
  <img src="web/brand/cino-logo-light.svg" width="72" alt="Cino">
</picture>

# cino-ui

Shared Slint design system for Cino's Windows 11 apps, in Vietnamese and English.

[Tiếng Việt](README.md) · **English**

[![Version](https://img.shields.io/crates/v/cino-ui)](https://crates.io/crates/cino-ui)
[![Slint](https://img.shields.io/badge/Slint-1.19.1-0a7aff)](https://slint.dev)
[![License: PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-lightgrey)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows%2011-0078D4)

[GitHub](https://github.com/iamcino/Cino-UI) · [GitLab](https://gitlab.com/cino-group/cino-ui) · [What's new](CHANGELOG.md) · [Issues](https://github.com/iamcino/Cino-UI/issues)

<img src="docs/screenshots/yeager-dark.png" width="520" alt="Yeager - network app built on cino-ui, dark mode">
<br>
<img src="docs/screenshots/udm-dark.png" width="520" alt="UDM - download manager built on cino-ui, dark mode">
<br>
<img src="docs/screenshots/yeager-light.png" width="520" alt="Yeager - network app built on cino-ui, light mode">
<br>
<img src="docs/screenshots/udm-light.png" width="520" alt="UDM - download manager built on cino-ui, light mode">

Real products built on cino-ui: Yeager and UDM, dark and light. The kit gallery shots stay under `docs/screenshots/` for the component docs pages.

One shared Cinder / Liquid Glass layout in 0.9.0 - the Appearance page dark and light, and Crystal light:

<img src="docs/screenshots/layout-parity/appearance-dark.png" width="520" alt="Gallery Appearance - shared layout, dark mode">
<br>
<img src="docs/screenshots/layout-parity/appearance-light.png" width="520" alt="Gallery Appearance - shared layout, light mode">
<br>
<img src="docs/screenshots/layout-parity/crystal-light.png" width="520" alt="Gallery Crystal - Liquid Glass, light mode">

Layout-parity shots rendered on Linux with `GALLERY_SNAPSHOT` over a synthetic wallpaper (see the [provenance note](docs/screenshots/layout-parity/README.md)); the full current gallery lives in [docs/screenshots/](docs/screenshots/).

</div>

---

## What cino-ui is

`cino-ui` is a shared Slint component library and companion Rust crate extracted from Cino's Windows 11 applications (UDM and Yeager) to provide consistent surfaces, tokens, typography, dialogs, and frameless window chrome.

It is built as a **foundation, not a style law**: apps compose their own screens and workflows on top of these primitives rather than forcing identical layouts. All default UI strings go through `Lang.t(vi, en)` with Vietnamese and English pairs. Native Windows 11 only, with no telemetry and no ads.

## Getting started

`cino-ui` is published on crates.io (current version 0.15.2). Consumer apps declare a Cargo dependency on the crate instead of vendoring source. UDM uses an exact registry pin (`=x.y.z`) and never vendors; Yeager uses a similar registry pin and keeps an optional `[patch.crates-io]` to a tested main commit when needed. Current integration:

1. Add `cino-ui` to `[dependencies]` in the app's `Cargo.toml` (with the Windows-side features it needs).
2. In the app's `build.rs`, map `@cino-ui` to the crate's `ui/index.slint` via `cino_ui::library_paths()` and `slint_build::CompilerConfiguration::with_library_paths`.
3. In the app's `.slint` files, import from `@cino-ui` and re-export the globals so Rust can access them.
4. In `main.rs`, call `let _kit = cino_ui::bootstrap!(ui, "app-name");` right after creating the window. It loads the saved Appearance choices (theme, dark/light, accent, glass, frosted, language), follows the Windows accessibility settings (less transparency, high contrast, text size), follows Windows' colour mode, language and accent while the user leaves them on "Auto" (the default on the first start) and saves every change the user makes in `AppearanceGroup` to `%APPDATA%\app-name\appearance.ini`. The root `.slint` needs `export { Theme, Lang, AppearanceEvents } from "@cino-ui";`. The window frame and the Mica/glass backdrop stay with the app (`windows::bind_frame`, `windows::set_window_backdrop`).

The smallest app is in [`examples/starter`](examples/starter): copy the folder to start a new app. Before bumping cino-ui, read [docs/UPGRADING.en.md](docs/UPGRADING.en.md) and run `python tools/upgrade_check.py <app folder>`.

The older vendor-sync model (copy the canonical tree alongside `KIT-VERSION` and `upstream-files.sha256`) remains as the legacy workflow for vendored copies; new apps should use crates.io.

Real example from `examples/gallery/build.rs` (`cino_ui::library_paths()` returns the `"cino-ui" -> ui/index.slint` map):

```rust
fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(cino_ui::library_paths())
        .with_edition((1, 19));
    slint_build::compile_with_config("ui/gallery.slint", config)
        .expect("Slint UI failed to compile");
}
```

For a legacy vendored copy (an app that does not take a direct Cargo dependency on `cino-ui`), pass the `HashMap` pointing at the vendored copy directly (standalone snippet outside the gallery - UNTESTED):

```rust
// UNTESTED: minimal vendor-path example, not compiled standalone
use std::collections::HashMap;
use std::path::PathBuf;

let vendor = PathBuf::from("vendor/cino-ui");
let config = slint_build::CompilerConfiguration::new()
    .with_library_paths(HashMap::from([(
        "cino-ui".into(),
        vendor.join("ui/index.slint"),
    )]));
slint_build::compile_with_config("ui/app.slint", config).expect("slint");
```

Note on Slint editions: direct `.slint` compilation defaults to **edition 1.18** (as pinned in `KIT-VERSION`). Edition **1.19** is an explicit opt-in via `.with_edition((1, 19))`, validated on `examples/gallery`.

In the app's root `.slint` file (from `examples/gallery/ui/gallery.slint`):

```slint
import { Theme, Lang, Switch, Sidebar, Page } from "@cino-ui";
export { Theme, Lang, InputModality, Motion } from "@cino-ui";
```

Set `default-font-family: Theme.font;` on `Window` so the UI uses **Inter** (four weights 400/500/600/700, subset to Latin and Vietnamese). For another font, import a pack from `@cino-ui-fonts` (Be Vietnam Pro, IBM Plex Sans, Noto Sans, Lexend, Geist) and set `Theme.font`; see [DESIGN.en.md section 3](docs/DESIGN.en.md).

### `KIT-VERSION` pin and two-way sync (`sync_vendor.py`)

The consumer's `KIT-VERSION` has five UTF-8 (LF) lines: `kit-version`, `commit`, `manifest-sha256`, `slint`, and `edition`. The kit keeps only a test specimen at `tools/testdata/KIT-VERSION.specimen`; it is not a live version pin.

`tools/sync_vendor.py` copies one direction at a time and exits `1` without writing if it detects conflicting edits:

- Sync upstream updates to a vendored copy:

```bash
python tools/sync_vendor.py --to vendor --canonical <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

- Promote generalized changes from a vendored copy back upstream:

```bash
python tools/sync_vendor.py --promote --canonical <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

- Restore exact bytes from a git tag:

```bash
python tools/sync_vendor.py --tag v0.2.0 --repo <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

Add `--dry-run` to preview copies without modifying files.

## Theme and tokens

`Theme` (`ui/theme.slint`) takes **thirteen inputs**: `family` (`int`, an index into `Theme.families`, default `0` = **Cinder**), `dark` (`bool`, default `true`), `accent` (`color`, default `#0a7aff`); four that only affect Liquid Glass: `glass-opacity` (`float`, 0 to 1, default 0.45), `glass-style` (`int`, 0 = Regular, 1 = Clear, 2 = Crystal; Vietnamese Thường/Trong/Pha lê), `glass-icon-style` (`int`, 0 = Line, 1 = Clear, 2 = Color, default 1; see [Icons](#icons)), and `reduced-transparency` (`bool`, follows the Windows transparency effects setting); and two for the Frosted option shared by both themes: `frosted` (`bool`, off by default) and `mica-active` (`bool`, set by the app once Mica is applied); three accessibility inputs, `high-contrast`, `contrast-colors`, `text-scale` (below); and `font` (`string`, the font family, default `"Inter"`). Everything else is derived from these. There are two themes: **Cinder** (Windows 11 neutral surfaces, charcoal in dark mode) and **Liquid Glass** (translucent surfaces with backdrop-blur and Fresnel rim). `AppearanceGroup` has a "Theme" row for picking it (`show-family: false` hides it, `family-changed(int)` lets the app save). Five curated accents (`Theme.accents`, matching `cino_ui::color::ACCENTS`) are `#0a7aff`, `#34c759`, `#ff9500`, `#ff375f`, and `#af52de`. See [docs/liquid-glass.md](docs/liquid-glass.md).

**High contrast and text size.** Three accessibility inputs follow the Windows settings: `high-contrast` (`bool`) with `contrast-colors` (the `ContrastColors` struct: the eight system colours `window`, `window-text`, `hotlight`, `gray-text`, `highlight`, `highlight-text`, `button-face`, `button-text`), and `text-scale` (`float`, 1.0 to 2.25, Accessibility > Text size). With `high-contrast` on the kit paints only with the system palette, as WinUI does: every surface is `window`, text and edges `window-text`, the primary button and the on switch `highlight` under `highlight-text`, links `hotlight`, hover and selection a `highlight` outline, icons one colour, and no shadows, gradients or translucency (Liquid Glass included). `text-scale` multiplies every `fs-*` token; one-line controls grow by `Theme.line-grow` so text is never clipped. On Windows read both, and again on `WM_SETTINGCHANGE`:

```rust
let theme = ui.global::<Theme>();
match cino_ui::windows::contrast_palette() {
    Some(p) => {
        theme.set_contrast_colors(cino_ui::contrast_colors!(ContrastColors, p));
        theme.set_high_contrast(true);
    }
    None => theme.set_high_contrast(false),
}
theme.set_text_scale(cino_ui::windows::text_scale_factor());
```

The `ContrastColors` struct is generated in Rust once the app re-exports `Theme`. `cino_ui::bootstrap!` (Getting started) does all of the above and follows a change as soon as Windows announces it. `tools/contrast.py` checks the Aquatic (dark) and Desert (light) palettes for both themes.

| Group | Token | Dark (`dark: true`) | Light (`dark: false`) |
|---|---|---|---|
| Text | `label` | `#ffffff` | `#1b1b1b` |
| Secondary text | `label2` | `#ffffffc5` | `#0000009e` |
| Tertiary ink (chevrons, minor glyphs; never text) | `label3` | `#ffffff8b` | `#00000080` |
| Accent fill (primary button, on switch, slider, progress) | `accent-fill` | `#4caeff` | `#004ed0` |
| Accent text (links, accent badges, deltas) | `accent-text` | `#64c5ff` | `#0047c9` |
| Text and knob on the accent fill | `on-accent` / `knob-on` | `#000000` | `#ffffff` |
| Slider thumb (with an `accent-fill` dot) | `slider-thumb` | `#454545` | `#ffffff` |
| Window surface | `window-bg` | `#202020` | `#f3f3f3` |
| Sidebar surface | `sidebar-bg` | `#1c1c1c` | `#f9f9f9` |
| Group card | `group` | `#2b2b2b` | `#ffffff` |
| Alternate group | `group-alt` | `#323232` | `#f5f5f5` |
| Hairline | `separator` | `#ffffff17` | `#00000017` |
| Off switch track / ring | `control-off` / `control-off-ring` | `#3d3d3d` / `#8e8e93` | `#e5e5e5` / `#8e8e93` |
| Sidebar selection | `sidebar-sel` | `#ffffff1a` | `#0000000d` |
| Sidebar hover | `sidebar-hover` | `#ffffff0f` | `#00000008` |
| Scrim / shadow | `scrim` / `shadow` | `#00000080` / `#00000040` | `#00000080` / `#00000040` |
| Status (fills) | `success` / `danger` / `warning` | `#34c759` / `#ff3b30` / `#ff9500` | `#34c759` / `#ff3b30` / `#ff9500` |
| Status (text, badges, progress) | `success-text` / `danger-text` / `warning-text` | `#5de879` / `#ff7d6a` / `#ffaa32` | `#006e00` / `#b40000` / `#943100` |
| Close button | `close-hover` / `close-pressed` | `#c42b1c` / `#c83c31` | `#c42b1c` / `#c83c31` |
| Radii | `r-window` / `r-group` / `r-hero` / `r-popup` / `r-control` / `r-window-small` | `8px` / `12px` / `14px` / `12px` / `8px` / `4px` | same as dark |
| Spacing (4px grid) | `sp-1` / `sp-2` / `sp-3` / `sp-4` / `sp-6` / `sp-8` | `4` / `8` / `12` / `16` / `24` / `32px` | same as dark |
| Content column max | `content-max` | `760px` | `760px` |
| Type scale (Fluent 2 ramp, times `text-scale`) | `fs-title-large` / `fs-display` / `fs-subtitle` / `fs-page` / `fs-title` / `fs-body` / `fs-heading` / `fs-sub` / `fs-caption` | `40` / `28` / `20` / `20` / `18` / `14` / `14` / `12` / `12px` | same as dark |
| Line height & font | `lh-title` / `lh-body` / `lh-sub` / `font` | `1.25` / `1.3` / `1.36` / `"Inter"` (an input, can change) | same as dark |
| Focus ring | `focus-ring` | `#ffffff` | `#000000` |

Liquid Glass radii: `r-group` 16px, `r-hero` 18px, `r-control` 10px, `r-popup` 16px (r-window stays 8px). Color tokens above apply to Cinder; Liquid Glass values are translucent and depend on `glass-opacity`; see [docs/liquid-glass.md](docs/liquid-glass.md).

Both themes share **one layout**: the sidebar is a flat full-height pane that runs up to the top edge, the selected entry is a rectangle with `r-control` corners, and sidebar icons sit in a 22px slot so labels line up in both themes. Switching theme changes surfaces and colour, not structure.

Tokens for data display and the sidebar edge (all derived; apps set nothing):

| Token | Used for | Cinder | Liquid Glass |
|---|---|---|---|
| `sidebar-edge` | 1px line on the sidebar's right edge | `transparent` | `separator` |
| `chart-track` | `MiniBarChart` column track | `control-off` | `#ffffff10` dark / `#0f172a0e` light |
| `chart-bar` | `MiniBarChart` plain (not highlighted) bar | Cinder ink at alpha 0.133 dark / 0.11 light | `#ffffff22` dark / `#0f172a1c` light |
| `bead-highlight` / `bead-rim` | Highlight and rim of the glass bead on `ProgressBar` and `RingProgress` | `#ffffffd8` / `#ffffffcc` dark, `#fffffff2` light | same as Cinder |

The Liquid Glass `separator` reaches at least **1.3:1** on cards for every glass style and backdrop; `tools/contrast.py` gates it.

The lowest `label2` contrast ratio on light surfaces is **6.03:1** on `window-bg`. `label3` (light **4.0:1**) is for chevrons and minor glyphs only, never text; all secondary text uses `label2`.

**Derived accent (the WinUI way).** The user's accent (`accent`) shows as is only on the swatches. Controls use derived colours that keep the hue and chroma (Oklch) and move only the lightness into the WCAG AA band. Light mode: a deeper `accent-fill` (Oklch lightness at most 0.47) under white text; dark mode: a lighter `accent-fill` (at least 0.76) under black text, as Windows 11 draws it. `accent-text` uses 0.45 / 0.83; `success-text`, `warning-text` and `danger-text` follow the same rule. This holds for any accent, an app's own included. `tools/contrast.py` gates the five curated accents in every theme and sweeps every Oklch hue.

**Liquid Glass and the frosted background.** With `frosted` on, every text role (primary, secondary, accent, status, badges, text straight on the window) reaches 4.5:1 over any wallpaper at all three glass styles, and every control edge 3:1. With it off, primary and secondary text on cards still pass (secondary at Crystal aside); accent text and text straight on the window depend on the wallpaper. The primary button, the on switch and the text on them are solid, so they pass in every case.

## Component catalog

`ui/index.slint` exports all **80** symbols, grouped by module and gallery page:

### Foundation globals (`theme.slint`, `lang.slint`, `motion.slint`, `focus.slint`)

| Name | File | Purpose | Gallery page |
|---|---|---|---|
| `Theme` | `ui/theme.slint` | Global holding the theme inputs (family, dark, accent, glass) and all derived tokens | All pages |
| `Lang` | `ui/lang.slint` | Global `Lang.t(vi, en)` language selector | Appearance |
| `Motion` | `ui/motion.slint` | Animation durations (`none` 0ms, `fast` 90ms, `base` 160ms, `slow` 260ms); `reduced` zeroes them | Probe (`--freeze`) |
| `InputModality` | `ui/focus.slint` | Tracks keyboard vs pointer input; Tab enables focus rings | Probe `focus` |
| `FocusRing` | `ui/focus.slint` | Focus ring shown only during keyboard navigation; `returns-focus` + `note()` + `restore` let an app's own control take the focus back when a dialog closes (`FocusReturn`) | Probe `focus` |

### Widgets (`ui/widgets.slint`)

| Name | Purpose | Gallery page |
|---|---|---|
| `Switch` | Sliding toggle switch | Controls |
| `ThemeSwitch` | Light/Dark switch with sun and moon icons; `light-label`/`dark-label` default to "Sáng"/"Tối" or "Light"/"Dark" by `Lang`; screen readers hear "Dark mode" with the current value | Appearance (Liquid Glass) |
| `Slider` | Value slider over `minimum`–`maximum` with `step` and a `changed` callback | Appearance (Liquid Glass) |
| `GroupBox` | Rounded settings card | Controls |
| `RowSeparator` | Hairline divider between rows | Controls |
| `ListRow` | One row of a flat list (downloads, files, history): no card per row, a hairline between rows, a soft fill on hover or selection, and a short accent bar inside the selected row's left edge | Lists |
| `Row` | Title, subtitle, and trailing slot | Controls |
| `ToggleRow` | Row with a `Switch` | Controls |
| `Segmented` | Horizontal segmented selector; `icons` puts an icon before each label | Controls |
| `PillButton` | Pill button; `primary` uses accent fill, supports `loading` | Controls |
| `RadioRow` | Vertical single-choice row; `logo` replaces the name with a logo, `icon` puts a square icon before the name | Lists |
| `Swatch` | Accent color chip | Appearance |
| `TextField` | Single-line text input; `label` is the screen-reader name (defaults to `placeholder`) | Lists |
| `ValueRow` | Clickable value row | Controls |
| `LinkRow` | Link row with icon, title, and subtitle | Controls |
| `PowerButton` | Large round power button, glows with accent when active | Controls |
| `ScrollBar` | Thin scrollbar for `Flickable` | Lists / Page |
| `Badge` | Small pill label; `tone` picks a status token color; `icon` puts a 12px icon before the text | Controls |
| `BadgeTone` | Badge tone enum: `accent`, `success`, `warning`, `danger`, `neutral` | Controls |
| `StatTile` | Figure tile: one large value and a label; `idle` dims it until a value exists. Inherits `GlassSurface`, so its edge and shadow match group cards in both themes; `icon`, `note`, `value-color`, and `dense` for a small tile | Controls |
| `SummaryCard` | Clickable summary card: icon, title, detail, status badge, chevron | Controls |
| `LinkText` | Accent-colored link text | Controls |
| `ProgressBar` | Determinate or indeterminate progress bar; `glass-droplet` (on by default in Liquid Glass) puts a glass bead at the tip; `bar-height` sets the thickness | Probe `components` |
| `ProgressState` | State enum: `normal`, `paused`, `error`, `indeterminate`, `success` | Probe `components` |
| `RingProgress` | Progress ring: `value` 0 to 1, `center-text` in the middle (percent by default), `size`, `stroke-width`, `color`; `glass-droplet` as on `ProgressBar` | Controls |
| `BarDatum` | One bar: `label`, `value` (0 to 1), `highlight` | Controls |
| `MiniBarChart` | Small bar chart from `bars: [BarDatum]`; `highlight` bars use the accent. `title` names the chart for screen readers (default "Bar chart"), `value-texts` gives the spoken value per bar (percent by default) | Controls |

### Input and display (`ui/controls.slint`, 0.12)

| Name | Purpose | Gallery page |
|---|---|---|
| `Checkbox` | Box with a label; `indeterminate` shows a dash (partly on), the next press makes it a tick; Space toggles | Inputs |
| `ComboBox` | Drop-down list from `model: [string]`; closed, Up/Down change it at once; Alt+Down, F4, Enter, Space open the list; `current-index: -1` shows the `placeholder`; `label` is the spoken name | Inputs |
| `SearchBox` | Search field with a magnifier and a clear button; Esc clears; `edited` runs on every key for live filtering | Inputs |
| `NumberBox` | Number field with step buttons; Up/Down by `step`, Page Up/Down by ten steps; bad text restores the last value, out of range clamps; `unit`, `decimals` | Inputs |
| `TooltipBubble` | The kit's tooltip look, placed inside Slint's built-in `Tooltip` element | Inputs |
| `Expander` | Card whose header folds its content in and out | Inputs |
| `SelectorBar` | Tabs along the top of a page (layout 4); Left/Right switch at once, Home/End; scrolls sideways when narrow and keeps the current tab in view | Layouts |
| `Breadcrumb` | "Projects › Cino UI › Settings"; earlier entries call `clicked(i)`, the last is the current page | Inputs |
| `CommandBar`, `CommandButton`, `CommandSeparator` | Command row above the content (layout 5); `show-label: false` shows the icon only, the name as a tooltip; `checked` for toggles | Inputs, Layouts |
| `EmptyState` | Empty state (rule 10): an icon, one sentence, one primary button | Inputs |
| `Skeleton` | Grey loading block that pulses unless the system asks for reduced motion | Inputs |
| `Avatar` | Round picture, or `initials` on the accent | Inputs |

### Data table (`ui/table.slint`, 0.13)

| Name | Purpose | Gallery page |
|---|---|---|
| `DataTable`, `TableColumn`, `SortOrder` | Text table under a header; columns fixed or sharing the rest, `end` right-aligns; a header click calls `sort-requested` so the app sorts; Up/Down, Page Up/Down, Home/End pick a row, Enter or a double click calls `row-activated`; `empty-text` when empty | Lists |

### Layout blocks (`ui/layouts.slint`, 0.12)

| Name | Purpose | Gallery page |
|---|---|---|
| `SidePane` | Property pane on the right (layout 5): beside the content from `dock-from` (1008px), floating over it with a shadow when narrower; Esc or the close button call `closed`; scrolls on its own | Layouts |
| `WizardSteps` | Step name, "Step 2 of 4" and a segmented bar under a wizard's title (layout 6) | Layouts |
| `ActionBar` | Fixed bottom bar: a note on the left, buttons on the right (Back, Cancel, then the primary) | Layouts |
| `CompactShell` | Compact utility or tray popover, about 320x480 (layout 7): header with name and settings button, scrolling body, status line | Layouts |

### Mobile (`ui/mobile.slint`, `mobile-parts.slint`, `mobile-pages.slint`, 0.14.2)

| Name | Purpose | Gallery page |
|---|---|---|
| `MobileShell`, `MobileBreakpoints` | Frame of a phone and tablet app: tab bar under 600px, rail from 600px, open rail from 840px; takes the safe area, swipes between tabs; `content-top`, `content-bottom` for pages | Mobile |
| `NavBar`, `NavDestination` | Bottom tab bar, 3-5 items: docked or a floating capsule (`floating`) that shrinks on scroll (`minimized`), a separate search button (`show-search`), a dot or count on the icon (`badge`), arrow keys | Mobile |
| `NavRail` | Side rail: collapsed 96px or open 220px (menu button), optional `Fab` | Mobile |
| `TopAppBar` | 64px title bar: back button, title, action buttons; the large title folds with `collapse` | Mobile |
| `MobilePage` | Scrolling page under a `TopAppBar` with a large title; reports `scrolled-down`; pull to refresh (`refreshable`), buttons in the title bar (`actions`) | Mobile |
| `FloatingToolbar`, `ToolbarButton` | Floating capsule toolbar (standard or `vibrant`), 48px round icon buttons | Mobile |
| `Fab` | 56px floating action button; with `text` it is extended | Mobile |
| `BottomSheet` | Sheet from the bottom with a grabber: drag down, tap the scrim or press Esc to close | Mobile |
| `BackScope` | Android's Back (and Esc): the open layer closes first, then the app's own `back`, then the app exits | Sample app |
| `SubPage`, `ListDetail` | A page that slides in from the right (back button, swipe right, Back); list + detail: one page on phones, two panes from 600px | Mobile |
| `SearchView` | Full-screen search: history, filter chips, results | Mobile |
| `Onboarding`, `AuthPage`, `OtpField` | First-run pages with dots; a sign-in page; a one-time code of 4-6 digits that takes a pasted code | Mobile |
| `NowBar` | A small bar over the tab bar for what is running (a download, playback), with progress and one button | Mobile |
| `CardGrid` | Cards or photos in 2-4 columns by width, long press to select | Mobile |
| `SwipeRow`, `Snackbar` | A row with swipe actions on both sides, long press and selection; a short message with Undo | Mobile |
| `FilterChips`, `ActionSheet` | A row of filter chips; a sheet of commands from the bottom | Mobile |
| `DatePicker`, `TimePicker`, `Calendar` | A month (weeks from Monday, arrow keys, `minimum`/`maximum`); hours and minutes, 24-hour | Mobile |
| `Haptics` | Light touch feedback on swipes and long presses; wire it to `cino_ui::haptics::play` (feature `android`) | Sample app |

### Dialogs and popups (`ui/dialogs.slint`)

| Name | Purpose | Gallery page |
|---|---|---|
| `Dialog` | In-window modal dialog; last button is primary (change with `primary-index`), Esc answers `cancel-index`, Tab stays inside, closing gives the focus back to the control that opened it (`return-focus`) | Dialogs |
| `ListSheet` | Sheet for editing a list of strings | Lists / Dialogs |
| `Flyout` | In-window floating notice (Rust glue not yet in crate) | Dialogs |
| `DialogFrame` | Three-zone frame: header, body, footer | Probe `components` |
| `DialogHeader` | Dialog title and subtitle | Probe `components` |
| `DialogBody` | Scrolling dialog body with height cap | Probe `components` |
| `DialogFooter` | Stretching hint on the left, buttons on the right | Probe `components` |
| `NoticeKind` | Notice enum: `info`, `success`, `warning`, `danger` | Probe `components` |
| `NoticeStrip` | Token-colored notice strip | Probe `components` |
| `CountdownPill` | Presentational countdown; `expired` fires once at 0 | Probe `components` |
| `PathPicker` | Path field with tooltip and recents list | Probe `components` |
| `ContextEntry` | Menu row struct: `key`, `label`, `enabled` | Probe `components` |
| `ContextMenu` | In-window context menu; Up/Down wrap, Esc calls `dismissed()` | Probe `components` |
| `Toast` | Short floating notice that hides itself after `duration` (default 3 seconds) | Dialogs |

### Window chrome (`ui/chrome.slint`)

| Name | Purpose | Gallery page |
|---|---|---|
| `WindowFrame` | Shared per-window native frame state (`active`, `maximized`, `hover-hit`, `pressed-hit`, `smooth`, caption/button geometry) | All pages / `bind_frame` |
| `CaptionButton` | Minimize, maximize, or close button | Probe `chrome` |
| `TitleBar` | Draggable title bar via `WindowMoveArea`; `title-parent` shows a sub-page title as "General › License"; `icon` puts the 16px app icon before a left-aligned title (Windows 11 look) | All pages, Dialogs / Probe `chrome` |
| `AppLayout` | Window layout: a full-width caption strip on top, content below; `sidebar-width` paints the sidebar colour up to the top edge (paint only, the strip still drags); `title-alignment`, `title-inset`, `icon` go to `TitleBar` | All pages |
| `WindowShell` | Rounded 8px bordered window body | All pages / Probe `chrome` |
| `ResizeEdge` | Single frameless resize edge | Probe `chrome` |
| `ResizeFrame` | All eight resize edges | All pages / Probe `chrome` |

### Navigation, appearance, and logo (`ui/navigation.slint`, `ui/appearance.slint`, `ui/logo.slint`)

| Name | File | Purpose | Gallery page |
|---|---|---|---|
| `Sidebar` | `ui/navigation.slint` | Full-height navigation sidebar, same layout in both themes (Liquid Glass uses a translucent glass fill and adds the `sidebar-edge` line); fills the window height, entries stack from the top | All pages |
| `SidebarBrand` | `ui/navigation.slint` | App name and mark at the top of the sidebar | All pages |
| `SidebarSection` | `ui/navigation.slint` | Small group label between sidebar entries | All pages |
| `SidebarItem` | `ui/navigation.slint` | Single sidebar entry; `dot` shows a status dot; `indicator` adds a short accent bar on the selected entry (for a Settings page rail); `compact` shows the icon only (the 48px rail), `selected-icon` is the Filled twin while selected; `badge` shows a count at the end of the row; `has-focus` tells whether it holds focus | All pages, Lists |
| `Page` | `ui/navigation.slint` | Self-scrolling content page; `title` sets a page heading for windows without a unified title row, `description` sets a lead sentence, the column is capped at `content-max` and centered | All pages |
| `NavigationView` | `ui/navigation.slint` | Navigation frame that follows the window width: a 220px labelled pane from 1008px, a 48px icon rail from 641px, a menu button below that; `footer-items` pinned to the bottom; `pane-width` to paint the caption strip. See [docs/layouts.en.md](docs/layouts.en.md) | Layouts |
| `NavItem` | `ui/navigation.slint` | One entry: `text`, `icon`, `selected-icon` (the Filled twin while selected), `dot`, `section` | Layouts |
| `NavPaneMode` | `ui/navigation.slint` | Enum: `auto`, `expanded`, `compact`, `minimal` | Layouts |
| `Breakpoints` | `ui/navigation.slint` | Global with the Fluent breakpoints (641px, 1008px), `size-class(w)`, and `columns(...)` / `cell-width(...)` for card grids | Layouts |
| `Splitter` | `ui/navigation.slint` | Draggable pane divider kept within `minimum`/`maximum`; arrow keys, Home/End | Layouts |
| `Pane` | `ui/navigation.slint` | One pane (list, detail) with a header row and a back arrow in narrow windows | Layouts |
| `PageHeader` | `ui/navigation.slint` | Fixed page header: title, breadcrumb (`parent`), description, right-aligned actions; `inset: false` drops its padding inside a padded column | Layouts |
| `AccentPicker` | `ui/appearance.slint` | Row of accent swatches; starts with "Auto" when the system's accent is known | Appearance |
| `AppearanceGroup` | `ui/appearance.slint` | Appearance group: theme, glass style, icon style and opacity (Liquid Glass), frosted background (`show-frosted`), colour mode, accent, language (each with "Auto" when the app hands the kit the system's value; `bootstrap!` does so on Windows) | Appearance |
| `AccentLogo` | `ui/logo.slint` | Logo drawn from an SVG path with an accent ombre on a tile that follows the theme: graphite in Cinder dark, light in light mode (the ombre tip turns to dark ink, `tip-light`), the glass tile in Liquid Glass, one colour in high contrast; `follow-theme: false` keeps the old graphite look | Gallery sidebar, Icons |
| `GlassSurface` | `ui/glass.slint` | Shared card surface: in Liquid Glass it blurs the backdrop and adds a specular rim and, on light glass, an ambient ring; in Cinder it is a solid card. `GroupBox`, `StatTile` and `SummaryCard` are built on it | Controls |
| `SmoothRect` | `ui/smooth.slint` | Circle, pill or rounded rectangle with a smooth edge on every renderer: the edge is drawn with gradient stops instead of a path, so FemtoVG at 125-200% no longer steps. `fill`, `stroke`/`stroke-width` (solid colours), `rim-stops`/`rim-width` (gradient border given as `RimGradient` colour stops, drawn smooth; the older `rim` brush still works but is drawn as an ordinary border), `radius`, `shadow-*`. The kit's controls, cards and dialogs use it | Controls |

## Icons

`ui/icons.slint` provides a **24-unit grid** icon system with five exports: `Cino`, `Icon`, `IconData`, `IconPart`, and `IconPalette`.

**One-colour interface icons (from 0.11): the `Fluent` global** (`ui/fluent.slint`). 58 icons from [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons) (Microsoft, MIT licence, `ui/glyphs/fluent/LICENSE`), each in Regular (`Fluent.home`) and Filled (`Fluent.home-filled`), drawn as one path on a 20-unit grid in `Icon.color`. So they follow the theme, the accent and high contrast, and get no glass tile in Liquid Glass. Use them for navigation, buttons and controls, with the Filled twin for the selected entry (`NavItem.selected-icon`, `SidebarItem.selected-icon`). The kit's own controls use them (the chevrons in `ValueRow` and `LinkRow`, the close marks in `ListSheet` and `NoticeStrip`, `PathPicker`, the `NavigationView` menu and back buttons). The list is `ui/glyphs/fluent/icons.txt`; `tools/fluent_icons.py --package <unpacked @fluentui/svg-icons>` regenerates the file, and `--list <app list> --out <file>` writes a file with only the icons an app uses. The `Icons` colour pack below stays, for category tiles.

**Two sets of their own inside `Cino`:** downloads, categories and file kinds (`all-downloads`, `active-downloads`, `unfinished`, `failed`, `all-categories`, `custom-category`, `documents`, `music`, `videos`, `images`, `archives`, `programs`, `disk-images`, `other`), made for UDM and usable by any file or download app or browser extension; and browser logos (`chrome`, `firefox`). The browser logos are Google's and Mozilla's trademarks: use them only to say that an app or extension works with that browser, next to the browser's name, at their own colours and shape (no recolour, stretch or edits), never as the app's own icon, per the brand guidelines of Google (Chrome) and Mozilla (Firefox).

- **Single-color vector icons (legacy)**: use `stroke` and optional `fill` in `IconData` (`parts` empty, `uses-asset: false`), rendered as `Path` with `1.4px` round-cap strokes tinted by `Icon.color`.
- **Multicolor layered icons (`IconPart`)**: populate `parts` with `{ stroke, fill, ink }` layers using `IconPalette` inks (derived from `Theme.dark`). `IconPalette.slate` is a neutral blue-grey for utility or generic glyphs; keep `violet` for the brand mark and the few icons that need it, so a page full of icons does not all lean purple.
- **Image glyphs (`uses-asset: true`)**: load images from `ui/glyphs/` (40 PNGs at 96x96 and the 9 SVG glyphs `icons.slint` uses; `widgets.slint` uses 2 more, and `ui/glyphs/sources/` keeps 15 source SVGs). The navigation and sidebar icons (`pack-*`, `settings`, `theme`) are SVG: Slint draws an SVG at the size it is shown, so edges stay smooth at every scale, while a 96px PNG shrunk to 18px by the software renderer shows jagged edges. The `udm-*` names are renamed to the canonical names (`settings`, `info-filled`, `check-circle`, `sync`, `chevron-right-filled`, `add-circle`) with no aliases, per [docs/naming-freeze.md](docs/naming-freeze.md).

In Liquid Glass, `Theme.glass-icon-style` picks how layered icons and image glyphs are drawn (Cinder is unchanged):

- `0` **Line**: line icons with no tile.
- `1` **Clear** (default): icons sit on a frosted glass tile, with `IconPart` layers embossed on it.
- `2` **Color**: icons use the full-colour image glyphs on a glass tile.

`AppearanceGroup` has an "Icon style" row for it; save the choice from `glass-icon-style-changed(int)`.

To add a glyph: draw it on a 24x24 grid (or export a crisp PNG into `ui/glyphs/`), add an `out property <IconData>` on `Cino`, and wire it into the Icons page in `examples/gallery/ui/gallery.slint` (and `probes.slint` if probed).

## Gallery

Launch the interactive gallery with 5 pages (**Controls**, **Lists**, **Dialogs**, **Icons**, **Appearance**):

```bash
cargo run -p cino-ui-gallery
```

The gallery binary (`examples/gallery/src/main.rs`) also exposes probe capture and self-test flags:

- Probe pages (`--page`): `chrome`, `contrast`, `vi-stress`, `focus`, `components`, `icons`.
- Capture a static `1280x800` screenshot with animations frozen (`--freeze`):

```bash
cargo run -p cino-ui-gallery -- --page chrome --theme dark --lang en --size 1280x800 --freeze --out shot.png
```

- Full interactive gallery mode: `cargo run -p cino-ui-gallery -- --gallery [--page controls|lists|dialogs|icons|appearance|sheet|dialog]`. Enable Liquid Glass: `GALLERY_GLASS=1`, `GALLERY_GLASS_STYLE=clear`, `SLINT_BACKEND=winit-skia`. See [docs/liquid-glass.md](docs/liquid-glass.md) section 5.
- Pass `--snapshot` to get a renderer snapshot (not for release images); on Windows `--out` uses OS capture by default.
- Pass `--close-hover`, `--pointer` for hover-pointer state images.
- Run built-in CLI self-tests: `--selftest dlg` or `--selftest focus`.
- Environment variables: `GALLERY_GLASS` (enable glass), `GALLERY_GLASS_STYLE` (regular/clear/crystal or 0/1/2), `GALLERY_GLASS_OPACITY` (0..1), `GALLERY_LIGHT` (light mode), `GALLERY_EN` (English), `GALLERY_ACCENT` (accent color), `GALLERY_PAGE` (number 0..4), `GALLERY_DIALOG`, `GALLERY_SHEET`.

## FAQ

**How is `cino-ui` distributed?**
The crate is published on crates.io (current version 0.15.2), and the consumer apps UDM and Yeager both declare a Cargo dependency there: UDM pins exactly `=x.y.z` and never vendors, Yeager pins similarly with an optional `[patch.crates-io]` to a tested main commit. `build.rs` maps `@cino-ui` to the crate's `ui/index.slint` via `cino_ui::library_paths()`. Vendor-sync with `KIT-VERSION` is the legacy workflow for vendored copies.

**How do the window frame and tray work?**
The kit owns the window frame based on Yeager (no native Windows-drawn caption or border): `src/windows.rs` retains `WS_OVERLAPPEDWINDOW` and reclaims `WM_NCCALCSIZE` so the whole window is client area, while `WindowShell`, `TitleBar`, and `CaptionButton` paint the opaque `Theme.window-bg` with an 8px arc (`Theme.r-window`, or `Theme.r-window-small` 4px). Corners are clipped by a native window region (`CreateRoundRectRgn` + `SetWindowRgn`, 8 DIP scaled by DPI) with real `WM_NCHITTEST` hit-testing (caption drag, minimize, maximize, close, resize edges/corners, and `exclusions`), so **Snap** and **Snap Layouts** over the maximize button stay native. `CornerMode::Auto` hands corners to DWM on Windows 11 with a real GPU (smooth corners, with shadow). `FrameConfig.backdrop` defaults to `None`; Liquid Glass uses `ClearGlass` with `Smooth` or `Auto`. Switch backdrop at runtime with `set_window_backdrop`. The custom tray stays as before (`cino_ui::tray::TrayArt` recoloring `tray.bin` with the accent, `windows::tray_icon_size`, `windows::set_menu_theme`).

**Which renderer draws the UI, `femtovg`, `skia` or `software`?**
The consuming app chooses: the `winit` feature pulls no renderer, and the app enables one of the kit's three passthrough features: `renderer-femtovg`, `renderer-software`, or `renderer-skia`. In-app blur (`backdrop-blur`) works only with Skia (`SLINT_BACKEND=winit-skia`); with femtovg the DWM ClearGlass backdrop shows through and blurs while cards keep their glass tint but do not blur Slint content behind them. The spike measured the `femtovg` gallery at 12.52 MB with the software build 5.3% lighter. The corner cut is an OS-level window region, so it is identical under both renderers (confirmed on a real desktop host: dark and light legs 15/15 with 4/4 corner tables). This repo's gallery runs both `renderer-femtovg` and `renderer-skia` to showcase full glass effects.

**When should an app opt into Slint edition 1.19?**
Direct `.slint` compilation defaults to edition 1.18. Add `.with_edition((1, 19))` in `build.rs` only if the app explicitly opts in alongside the gallery.

**Which release profile shrinks binaries?**
Use the `[profile.release]` block in the repo-root `Cargo.toml` (`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `strip = true`): the gallery measures 20.17 MB (A) down to 9.80 MB exe (C, a 51% cut). Full A/B/C/D numbers and trade-offs (longer builds, `opt-z` speed-for-size, `panic` stays unwinding) live in [section 9 of the design doc](docs/DESIGN.en.md).

## For developers

Kit window frame integration on Windows (`src/windows.rs`):

- Call `windows::apply_frame_when_ready(&ui, FrameConfig { radius: ui.global::<Theme>().get_r_window() as i32, ..Default::default() })` after `show()`, or use `windows::bind_frame(&ui, config, ...)` to feed `WindowFrame` (`active`, `maximized`, `hover-hit`, `pressed-hit`, `smooth`).
- Match `TitleBar.show-maximize`, `minimize`/`maximize` flags, `WindowShell.radius` (8 DIP from `Theme.r-window` or 4 DIP from `Theme.r-window-small`), and list interactive title-bar rectangles in `FrameConfig.exclusions` (logical pixels).
- Liquid Glass: `corners: CornerMode::Auto`, `backdrop: BackdropMode::ClearGlass` (use `None` when `should_reduce_transparency()`), set `Theme.reduced-transparency` following the same function; switch theme at runtime with `set_window_backdrop`.
- Accessibility: set `Theme.high-contrast` and `Theme.contrast-colors` from `contrast_palette()` and `Theme.text-scale` from `text_scale_factor()` (see High contrast and text size in [Theme and tokens](#theme-and-tokens)).

Quick checks from the repository root:

```bash
cargo test --lib --no-default-features
cargo check --all-features # includes renderer-skia and glass-optics; Skia builds slowly, needs C++ toolchain
cargo build -p cino-ui-gallery
cargo test --workspace
```

Python verification gates (stdlib only):

- Merge and CI gates G1-G5: `python tools/gate_check.py --selftest`
- Three-way drift check (`udm` and `yeager` modes): `python tools/drift_check.py --selftest`
- Token contrast gate (`label`, `label2`): `python tools/contrast.py --theme ui/theme.slint`
- `KIT-VERSION` format check: `python tools/kit_version.py --selftest`

Further reading:

- [Build and verification guide](docs/BUILD.en.md)
- [Design documentation](docs/DESIGN.en.md)
- [Documentation index](docs/README.md)
- [Contributing](CONTRIBUTING.md)

## License and credits

Copyright (c) 2026 Cino.

`cino-ui` is licensed under the [PolyForm Noncommercial License 1.0.0](LICENSE) (effective `0.2.0`; the `0.1.0` baseline tag keeps its historical MIT text). Plain-language terms and governing law are in [NOTICE.md](NOTICE.md).

- **Inter** font in `ui/fonts/`: [SIL Open Font License 1.1](ui/fonts/OFL.txt). The optional packs in `ui/fonts/<name>/` are SIL OFL 1.1 too, each with its own `OFL.txt`.
- **Fluent UI System Icons** (`ui/fluent.slint`): Microsoft's MIT licence, [ui/glyphs/fluent/LICENSE](ui/glyphs/fluent/LICENSE).
- Built on [Slint](https://slint.dev) `1.19.1` (`compat-1-2`).

