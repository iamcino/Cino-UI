# Upgrading cino-ui

[Tiếng Việt](UPGRADING.md) · **English**

Every release with a breaking change has a section here: what an app has to change, should change, and can turn on. Before bumping, run:

```bash
python tools/upgrade_check.py <app folder>
```

It reads the app's `.slint` and `.rs` files and prints ERROR (must fix), WARN (should fix) and INFO (optional). It exits 1 while an ERROR is left.

## 0.19.0 to 0.20.0

An app on OpenGL has to change its renderer. The rest usually stays as it is.

- Change `renderer-femtovg` to `renderer-femtovg-wgpu` in both `slint` and `cino-ui`, and keep `renderer-software`. The feature `gl` is now called `gpu`; the old name still works and brings the new renderer. Do not turn on both kinds of FemtoVG, the exe would carry the two.
- A Windows app calls `windows::select_backend()` before its first window. An app that calls `slint::BackendSelector` itself passes `windows::graphics()` to `require_wgpu_30`, and picks the renderer `software` on `None`. See [Windows](windows.en.md).
- An app with the drop of glass (`bind_drops!`) whose window does not use `WindowShell` puts `DropLayer { }` last in the window.
- An app that draws with `scene::gpu::Gpu` or a `BorrowedOpenGLTexture` of its own moves to wgpu: `Gpu::new` takes the `GraphicsAPI`, `Gpu::draw` returns an `Image`.
- An app with a `match` that lists every `scene::Look`, usually in `Mark.paint`, adds an arm for `Look::Cinder`. With no picture of its own yet, use that of `Look::Porcelain`.
- `SetupLayout` with `material: 6` now shows the hearth instead of porcelain.
- `scene::mark::Mark` has one more field, `adapt`. A `Mark` that lists every field ends with `..Mark::default()`.

## 0.18.0 to 0.19.0

The old Liquid Glass is now part of the Glass material, so there is one glass theme. Apps on Cinder or on the materials have next to nothing to change.

Must change:

- `Theme.family`, `Theme.families`, `Theme.glass` and every `Theme.glass-*` are gone. Use `Material.kind: 1` for glass and `Material.glass` to ask whether it is glass. Remove the calls to `set_family(...)` in Rust.
- `Theme.glass-popup` is now `Theme.popup-bg`. `Theme.glass-track-bg` is now `Theme.control-off`.
- `AppearanceGroup` lost `show-family`, `family-changed`, `glass-style-changed`, `glass-icon-style-changed` and `glass-opacity-changed`. The new clarity slider reports through `clarity-changed`.
- `ThemeSwitch`, the property `glass-droplet`, `GlassSurface.blur` and `StatTile.blur` are gone.
- `Material.ember` becomes `Material.cinder`, `Material.ember-name` becomes `Material.cinder-name`, `Kind::Ember` becomes `Kind::Cinder` (the old name in Rust still works, with a warning). The number is still 6, so a saved choice stays.
- `FlowMap`, `FlowEnd` and `FlowStream` give way to `StatRows`: each end on the left becomes a row, its streams become `parts`. See [Charts](charts.en.md). In Rust, `cino_ui::chart::flow` is gone too.
- The feature `glass-optics` and the module `cino_ui::glass` are gone.
- `prefs::Appearance`: `family`, `glass_style`, `glass_opacity` and `glass_icon_style` give way to `material` and `clarity`. People who had chosen Liquid Glass open the app in Glass. An app without materials opens in Cinder.

Should look at:

- The ground of the sidebar follows the material in use.
- `MobileTabBar` and the other bars on phones are docked by default. Set `floating: true` for the capsule.
- `AppLayout.sidebar-width: 220px` should become `Theme.side-pane`, because `Sidebar` now grows with the Windows text size (up to 300px). At 100% it is still 220px.
- An app that builds `OsSettings { ... }` itself adds `reduced_motion`. With a reduced motion choice of its own: `bootstrap!` sets `Motion.reduced` only when Windows changes, so apply the app's choice after `bootstrap!`.
- A `Row` with a wide control puts it below its label when there is no room beside it.
- A card in a card, such as `DataTable` in `GroupBox`: set `framed: false` on the `GroupBox`.

Can turn on: `WindowShell { ground: true; }` and the desktop through the glass, see [Glass](glass.en.md).

## 0.17.0 to 0.18.0

- A small break: `material::Kind` and `Look` have a new variant `Ember`. A `match` without a `_` arm needs one more.
- Apps that call `bind_materials!`: ordinary controls (buttons, fields, `Slider`, `Checkbox`, `ComboBox`, menus, dialogs, `DataTable`) are now drawn in the chosen material. Open each screen and look, above all where the app puts a ground of its own behind a control. Apps without a material see no change.
- Apps that drew charcoal themselves under a number of their own: Ember in the kit is `Material.kind: 6`. Convert the value saved for the person, too.

## 0.15.0 to 0.15.3

No code changes, only the version number. What changes by itself:

- **Auto follows Windows faster:** the kit listens for Windows' own notices instead of asking every second. The app does nothing.
- **`NumberBox` takes a value the app sets after the user has edited it.** Binding both ways, `value <=> root.x`, is enough. If the app recreated the field to force an update, that can go.
- 0.15.1 adds email templates in `web/email`; Slint apps are not affected.

## 0.14.x to 0.15.0

- `AppearanceGroup` gains "Auto" for colour mode, language and accent. An app that uses `bootstrap!` on Windows changes nothing: an older file keeps its choices, and only a machine without a file starts on Auto.
- An app that uses `bootstrap!` and changes something outside Slint with the colour mode, language or accent (tray art, window backdrop, Rust strings): read the value after `bootstrap!`, because Auto may have changed it, and connect `ui.global::<AppearanceEvents>().on_os_changed(...)`.
- An app that saves its own settings: also save `AppearanceEvents.auto-dark`, `auto-language` and `auto-accent` (connect `AppearanceGroup.auto-changed`). At start, set those three, call `cino_ui::set_os_look!(ui.global::<AppearanceEvents>(), cino_ui::prefs::os_look())`, then `invoke_apply_auto()`. Keep the timer from `cino_ui::prefs::watch_look` to follow changes, and call `set_os_look!` and `invoke_follow_os()` in it. Without this the rows stay as they were.
- An app with its own switch for `Theme.dark`, `Theme.accent` or `Lang.english`: set the matching `AppearanceEvents.auto-...` to `false` when the user moves it.
- Small break: `prefs::Appearance` has three new fields, `auto_dark`, `auto_language` and `auto_accent`. Code that builds it with a struct literal needs them or `..Default::default()` (all three off). `Appearance::load` returns `Appearance::first_run()` when there is no file.

## 0.13.x to 0.14.0

- A compact density: `Theme.compact: true` takes 4px off every fixed height (28px buttons, 32px list items, 36px bars). It is off by default, so nothing changes unless the app turns it on.
- New tokens `Theme.h-control`, `Theme.h-item`, `Theme.h-bar`: an app's own components should use them (plus `Theme.line-grow`) instead of literal 32px, 36px, 40px, so they follow the density.
- `AppearanceGroup { show-density: true; }` adds a "Compact density" row; `bootstrap!` saves the choice (`compact = true|false` in the appearance file).
- Small break: `prefs::Appearance` has a new `compact` field. Code that builds it with a struct literal needs `compact` or `..Default::default()`.

## 0.12.x to 0.13.0

No code change, only the version number. What changes on its own:

- **Pages animate in:** every `Page` fades and rises 8px over 200 ms when it is created. A page that should just be there sets `entrance: false`. Screenshots and tests should set `Motion.reduced = true`, or wait about 300 ms, so they do not catch a page halfway in.
- **Motion curves:** the kit's animations use the new `Curves` global. An app's own controls can use `easing: Curves.decelerate;` (or `standard`, `accelerate`) by importing `Curves` from `@cino-ui`. Do not re-export `Curves` from the app's root `.slint` file: Slint cannot hand an `easing` to Rust and prints a warning.

Opt-ins:

- **Data table:** `DataTable` in place of a multi-column list the app built itself.
- **Pictures for web pages:** turn on the `render` feature and use `cino_ui::render` to draw the screens to light/dark x vi/en PNGs on a Linux CI runner, with the names the web kit's `cino-themed` expects.

Weight notes:

- **SmoothRect in long lists:** each `SmoothRect` with `rim-stops` builds about 20 to 30 child elements. Do not put one in every row of a list with hundreds of rows. Use a `Rectangle` with `border-radius` for row backgrounds, as `DataTable` does.
- **Stack on Windows:** Slint builds components on the stack. A window with many pages and controls can pass the main thread's default 1 MB stack on Windows, debug builds first. Add to the app's `build.rs`:

  ```rust
  if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
      if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
          println!("cargo:rustc-link-arg-bins=/STACK:8388608");
      } else {
          println!("cargo:rustc-link-arg-bins=-Wl,--stack,8388608");
      }
  }
  ```

## 0.12.0 to 0.12.1

No breaking change; only the version number changes. Glass icons in the Line and Clear styles get smoother and clearer by themselves. An app's own icons with `parts` can add `line` (and `line-fill`), a black one-colour SVG, to be drawn like the kit's; see `tools/line_svg.py`.

## 0.11.x to 0.12.0

No breaking change; only the version number changes. `@cino-ui` gains the names `Checkbox`, `ComboBox`, `SearchBox`, `NumberBox`, `TooltipBubble`, `Expander`, `SelectorBar`, `Breadcrumb`, `CommandBar`, `CommandButton`, `CommandSeparator`, `EmptyState`, `Skeleton`, `Avatar`, `SidePane`, `WizardSteps`, `ActionBar`, `CompactShell`. Imports are by name, so an app's own components are untouched unless the app imports the same name from two places (say `ComboBox` from `std-widgets.slint`): rename one with `as`. Gate G2 in `tools/gate_check.py` also fails if the app itself does `export component` with one of the new names. Optional:

- **Replace hand-made controls:** an app's own checkbox, drop-down, search field, number field, top tabs or empty state can move to the kit's, which bring keyboard support, spoken names and high contrast.
- **New layouts:** see layouts 4 to 7 in docs/layouts.en.md.
- **Web pages:** `web/components.css` and `web/examples/` for landing pages.

## 0.11.1 to 0.11.2

No breaking change: only the version number changes. You can turn on:

- **Windows 11 style update dot on the tray icon:** replace `frame.render_on(&look, bar)` with `frame.render_badged(&look, bar, cino_ui::tray::Badge::Dot { fill: cino_ui::tray::DOT_BLUE })`. An app that paints its own dot (a local `paint_update_dot`) drops it for the kit's. The old green arrow stays the `render_on` default.
- **A name for text fields:** `TextField { label: Lang.t("...", "..."); }` instead of the screen reader reading the `placeholder`.
- **Focus back when a dialog closes:** automatic with `PillButton`, `ValueRow`, `LinkRow`, `LinkText`. An app that calls `take-focus()` itself after closing a `Dialog` can drop that, or set `return-focus: false` to keep its own.

## 0.10 to 0.11

### Must change

- **`GlassSurface.fill` is a `color`**, no longer a `brush`. Flat colours keep working; a gradient has to become one colour.
- **The `Icons` global is renamed `Cino`** (the kit's own icons are `Cino`, the Fluent icons are `Fluent`). Icon names stay the same: `Icons.home` becomes `Cino.home`, and `import { Icons }` becomes `import { Cino }`. The name `Icons` is gone. `tools/upgrade_check.py` reports an ERROR at each use.
- **The fill and border of `GlassSurface`, `StatTile`, `Dialog`, `ListSheet`, `DialogFrame`, `ContextMenu`, `Toast`, `NoticeStrip`, `CountdownPill` are painted by an inner `SmoothRect`.** An app that sets `background` or `border-*` on these components gets its own layer on top: remove those properties.

### Should change

- **Type sizes follow Fluent 2:** `fs-display` 26 to 28px, `fs-page` 22 to 20px, `fs-heading` 13 to 14px, `fs-sub` 12.5 to 12px. No code change, but check anything laid out against a fixed text height.
- **`Theme.font` is now an input.** Apps that set `default-font-family: Theme.font;` change nothing.
- **Accent:** do not paint `Theme.accent` raw. Use `Theme.accent-fill` for fills and `Theme.accent-text` for text; both reach WCAG AA for any accent. Text on an accent fill takes `Theme.on-accent` (black in dark mode).
- **`Theme.label3` is not for text** (4.0:1 in light mode): use `Theme.label2`.
- **Navigation and button icons:** move from `Cino.*` (colour art, called `Icons` before 0.11) to `Fluent.*` (one colour) and set the `-filled` twin as `selected-icon`. The colour art still suits category tiles.
- **Screen-reader names:** a `Switch` or `Slider` the app places in its own row needs `accessible-label`; `ToggleRow` takes its title by itself. `PowerButton.label`, `RingProgress.label`, `Swatch.name` and `AccentPicker.names` have defaults but should name the app's content.
- **`ContextMenu.dismissed()`:** close the menu there so Esc works.

### Can turn on

- **Font packs** (`@cino-ui-fonts`): import a pack and set `Theme.font`, or list fonts in `AppearanceGroup.fonts` for the user to choose. See DESIGN.en.md section 3.
- **`cino_ui::bootstrap!`** replaces the app's own Rust wiring of `Theme`, `Lang` and the saved Appearance choices. Re-export `Theme`, `Lang`, `AppearanceEvents` from `@cino-ui`, then `let _kit = cino_ui::bootstrap!(ui, "app-name");`. Example: `examples/starter`.
- **Windows high contrast and text size** (`Theme.high-contrast`, `Theme.contrast-colors`, `Theme.text-scale`): `bootstrap!` follows them. Without it, read `cino_ui::windows::contrast_palette()` and `text_scale_factor()`.
- **`Dialog.primary-index` and `cancel-index`:** the defaults keep today's behaviour (last button primary, Esc answers the first). Set `primary-index: 0` for the Fluent order.
- **`NavigationView`** replaces a hand-built `Sidebar` + `SidebarItem`: the pane folds to an icon rail, then a menu button, as the window narrows. See [layouts.en.md](layouts.en.md). The old `Sidebar` keeps working.
- **Logo and tray icon that follow the theme:** `AccentLogo` changes its tile and ombre tip with the theme (set `follow-theme: false` to keep the old graphite look). Tray icon: replace `frame.render(&look)` with `frame.render_on(&look, Taskbar::from_light(cino_ui::windows::taskbar_prefers_light()))` and redraw when Windows changes colour (WM_SETTINGCHANGE "ImmersiveColorSet").
- **`PageHeader`** above a `Page` keeps the title and actions in place while the page scrolls.
