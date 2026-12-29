# AGENTS.md

Contributor guide for coding agents and humans working in this repository.
It is about changing the kit. To design an app or a page with the kit, read
[docs/agents.en.md](docs/agents.en.md). Do not add a third guide.

Read first:

1. [CONTRIBUTING.md](CONTRIBUTING.md) - how components are generalized and promoted.
2. [README.md](README.md) - what the project is (English: [README.en.md](README.en.md)).

## Before you touch a theme

A theme is anything that looks or moves like porcelain, glass, paper, ink, wool,
lacquer or coal, in any kit: Slint, web, email, slides.

1. Read [docs/design-system.en.md](docs/design-system.en.md), then the theme's
   `themes/<id>/theory.md` and its `themes/materials/<material>.md`.
2. Run `python tools/theme.py next <id>` for the open step, and do that step.
   Steps 1 and 4 need the owner: do not answer them yourself.
3. Numbers live in `themes/<id>/theme.json` only. Then `theme.py sync`,
   `theme.py check` and, after painting work, `theme.py speed`.
4. Never do what stands under "Never". Write the owner's complaints under "Lessons".

## Project status

cino-ui is a public, shared Slint design system for Windows 11 apps, in
Vietnamese and English: Cinder plus drawn materials such as porcelain, glass, paper and ink (dark/light + accent),
widgets, sidebar navigation, frameless window chrome, dialogs, and an accent
tray icon. The crate is published on crates.io (current version 0.20.7) and
built against Slint 1.19.1 with `compat-1-2`.

- License: PolyForm Shield 1.0.0, Copyright (c) 2026 Cino (up to 0.15.4:
  PolyForm Noncommercial). Plain terms in [NOTICE.md](NOTICE.md) and
  [COMMERCIAL.md](COMMERCIAL.md). Do not edit the PolyForm text in
  [LICENSE](LICENSE).
- Do not commit `target/`, local agent configuration directories, or scratch
  notes; `tools/junk-guard.py` refuses tracked junk and CI runs it.
- Keep changes scoped: do not edit `.slint` or Rust sources on a docs-only
  task.

## Repository

The repository is public on both hosts, with identical content:

- GitHub (primary): `https://github.com/iamcino/Cino-UI.git` (remote `origin`)
- GitLab (mirror): `https://gitlab.com/cino-group/cino-ui.git` (remote `gitlab`)
- Default branch: `main`

Work on a branch from `main` and push it to both remotes:

```
git push origin HEAD
git push gitlab HEAD
```

Merging to `main` is the repository owner's decision. Leave the branch for
the owner to merge; do not merge it yourself.

## Map

Slint library under `ui/`. Entry and export list: `ui/index.slint`
(imported as `@cino-ui`).

| Path | Role |
|---|---|
| `ui/theme.slint` | `Theme`: its inputs are listed in [docs/theming.en.md](docs/theming.en.md); everything else is derived |
| `ui/theme-data.slint` | Written by `tools/theme.py` from `system/` and `themes/`; do not edit |
| `ui/lang.slint` | `Lang.t(vi, en)` |
| `ui/icons.slint` | `Cino`, `Icon`, `IconData` |
| `ui/widgets.slint` | Settings controls |
| `ui/controls.slint` | Phase D controls (0.12): `Checkbox`, `ComboBox`, `SearchBox`, `NumberBox`, `TooltipBubble`, `Expander`, `SelectorBar`, `Breadcrumb`, `CommandBar`, `EmptyState`, `Skeleton`, `Avatar` |
| `ui/layouts.slint` | Layout blocks (0.12): `SidePane`, `WizardSteps`, `ActionBar`, `CompactShell` |
| `ui/steps.slint` | `StepFlow`, `StepItem`, `StepLine`: work in steps with the five standings; web twin `web/steps.css`, `web/steps.js` |
| `ui/table.slint` | `DataTable`, `TableColumn`, `SortOrder` (0.13) |
| `ui/windows.slint` | Large windows, group two: `ThreeColumns`, `SelectionBar`, `PreviewStage`, `PreviewRow`, `CommandPalette`, `KeyCap` |
| `ui/extras.slint` | Small parts gathered from the apps: `MaterialIcon`, `IconKey`, `WordButton`, `SecretField`, `TextArea`, `Countdown`, `ValueLine`, `HotkeyField`, `PageTabs` |
| `ui/glyphs.slint` | `Glyphs`: icons as paths, drawn by `MaterialIcon` in the window's material |
| `ui/festive.slint` | Christmas things: `LightString`, `Snowfall`, `FestiveProp` |
| `ui/mobile.slint` | Phone and tablet parts (0.14.2): `MobileShell`, `NavBar`, `NavRail`, `TopAppBar`, `MobilePage`, `FloatingToolbar`, `ToolbarButton`, `Fab`, `BottomSheet`, `MobileBreakpoints` |
| `ui/mobile-parts.slint` | Phone gestures and small parts (0.14.2): `BackScope`, `SwipeRow`, `Snackbar`, `FilterChips`, `ActionSheet`, `NowBar`, `OtpField`, `DatePicker`, `TimePicker`, `Calendar` |
| `ui/mobile-pages.slint` | Whole-screen phone layouts (0.14.2): `SubPage`, `ListDetail`, `SearchView`, `Onboarding`, `AuthPage`, `CardGrid` |
| `ui/haptics.slint` | `Haptics` global; `src/haptics.rs` plays it on Android (feature `android`) |
| `ui/material.slint`, `ui/material-parts.slint` | The four materials: `Material` global, surfaces, keys, buttons; `KeyPicker`, `MaterialRow`, `TrayPanel`, `UpdateBlock` |
| `ui/setup.slint` | `SetupLayout`, `SetupState`, and the `SetupStage` global between it and the scenes in Rust |
| `ui/chart.slint` | `BandChart`, `TileMap`, `WeekPainter` and the `Charts` global |
| `ui/stats.slint` | `StatRows`: numbers side by side as grooves, abacus rods or two sides |
| `ui/live.slint` | `StateCard`, `RollingNumber`, `SplitBar`, `TickMeter` |
| `ui/navigation.slint` | `Sidebar`, `Page`, `NavigationView`, `Splitter`, `Pane`, `PageHeader`, `Breakpoints` |
| `ui/chrome.slint` | Frameless window chrome |
| `ui/dialogs.slint` | `Dialog`, `ListSheet`, `Flyout` |
| `ui/appearance.slint` | Appearance group |
| `ui/logo.slint` | `AccentLogo` |
| `ui/glass.slint` | `GlassSurface` |
| `ui/smooth.slint` | `SmoothRect` (anti-aliased round shapes on every renderer) |
| `ui/focus.slint` | `FocusRing`, `InputModality` |
| `ui/motion.slint` | `Motion` (durations, `enter`, `rise`), `Curves` (easing; apps import it, never re-export it) |
| `ui/fonts/` | Inter 400/500/600/700 (Latin + Vietnamese subset), SIL OFL 1.1 |
| `src/lib.rs` | `library_paths()` for build.rs |
| `src/color.rs` | `#rrggbb`, `ACCENTS` |
| `src/accessibility.rs` | `ContrastPalette`, `contrast_colors!`, text size factor |
| `src/prefs.rs` | Saved Appearance choices, `bootstrap!` |
| `ui/fluent.slint` | Mono Fluent icons, generated by `tools/fluent_icons.py` from `ui/glyphs/fluent/icons.txt` |
| `ui/fonts/<pack>.slint` | Optional font packs (`@cino-ui-fonts`), built by `tools/font_pack.py` |
| `src/tray.rs` | Accent tray icon from `tray.bin`, light or dark taskbar (`Taskbar`, `render_on`) |
| `src/window.rs` | Feature `winit` |
| `src/windows.rs` | Feature `windows` |
| `src/draw/` | The drawing core: gives pixels or textures and knows no Slint. CI builds it alone (feature `draw-gpu`), so nothing in it may name Slint; what does goes into the files beside it. See `docs/core.en.md` |
| `src/draw/material.rs` | Per-pixel painter of the four materials |
| `src/draw/cinder.rs` | Cinder: coal under ash that takes light in and gives heat back, five flames |
| `src/draw/wool.rs` | Knitted wool, the material of the Christmas theme: stitches, jumper pattern, keys |
| `src/draw/scene/` | The setup scenes. `story.rs` turns a pose into a list of things to draw, `cpu.rs` and `gpu.rs` draw the same list, `director.rs` moves the pose |
| `src/draw/chart.rs` | Shapes of the charts |
| `src/draw/live/` | The charts made of the material: `mod.rs` moves them, `gpu.rs` and `live.wgsl` draw them. The drop of liquid glass: `drop.rs` moves it, `drop.wgsl` bends the finished window under it |
| `src/draw/sound.rs` | Their sounds, computed; plays on Windows |
| `src/material.rs`, `src/sound.rs` | Feature `materials`: hands both to a window, keeps pictures of surfaces at rest, `bind_materials!` |
| `src/gpu.rs` | Opens the card for Slint and shows the core's textures as images |
| `src/chart.rs`, `src/live/` | `bind_charts!`, `bind_drops!`; `board.rs` asks for frames. `ui/drop.slint` is the global of the drop |
| `src/scene/stage.rs` | Runs a setup scene in a window, `bind_setup!` |
| `src/render.rs` | Headless screen renders to PNG + sidecar (feature `render`) |
| `src/layout.rs` | Caption-strip height constant (44px) |
| `examples/gallery/` | Crate `cino-ui-gallery` |
| `examples/mobile/` | Crate `cino-ui-mobile`, its own workspace (cargo-apk needs that): phone and tablet sample, Android `android_main` + desktop preview; `.github/workflows/android.yml` tests it and builds the APK |
| `docs/` | One page per task, each in Vietnamese (`x.md`) and English (`x.en.md`) with the same headings; index in `docs/README.md`. `docs/history/` is an archive |
| `docs/images/` | README and docs pictures, drawn by `tools/docs_images.py` from `examples/gallery/ui/showcase.slint` |
| `docs/screenshots/` | Gallery and real-app screenshots |
| `tools/docs_check.py` | Docs gate: links, component names, `Theme` inputs, matching languages |
| `tools/junk-guard.py` | Refuses tracked generated mass and scratch files |
| `tools/a11y_check.py` | Accessibility gate: every interactive component declares `accessible-role` and a name; status components a live region; what can be dragged also works by key or accessible action; web controls under 24px are spaced to 24px |
| `tools/upgrade_check.py` | Lists what an app must change before bumping cino-ui (docs/UPGRADING.md) |
| `tools/lock_check.py` | Release-bump lock guard: fails when `Cargo.toml` and a `Cargo.lock` (root or `examples/`) disagree |
| `tools/make_icons.py` | SVG to `.ico` and `tray.bin` |
| `tools/web_icons.py` | Kit icons as `currentColor` SVG in `web/icons/` from `ui/fluent.slint`, the line glyphs and the app icon; CI checks them |
| `tools/web_materials.py` | The materials for web pages: `web/materials/<id>.css` from `themes/<id>/theme.json` and `web.css`; `draw` has the kit draw the pictures (`src/scene/web_parts.rs`); CI checks them |
| `tools/web_scenes.py` | Scenes of the materials for web pages, `web/scenes/*.avif`: from `src/scene/web.rs`, `themes/cinder/hearth.svg` and the painting of the slides (Tết); run it when a scene changes |
| `tools/deck.py` | Presentations from one JSON file: `deck_pptx.py` writes PowerPoint, `deck_web.py` the page (`web/slides/deck.css`, `deck.js`), `deck_test.py` is its selftest. Guide: [docs/slides.en.md](docs/slides.en.md) |
| `tools/deck_art.py` | The painting and pieces of the slides, `web/slides/art/*.webp`, drawn by `src/scene/deck.rs`; run it when a scene or a material changes |
| `tools/ci_scope.py` | Decides which CI jobs a change needs; a version bump, docs, web or tools alone build no Rust |
| `tools/line_svg.py` | One-colour line SVGs (`ui/glyphs/line/`) from the `parts` of glass icons; CI checks them |
| `web/` | Plain CSS for web pages: `tokens.css` (from `tools/web_tokens.py`, CI checks it), `fonts.css` + WOFF2 (`tools/web_fonts.py`), `base.css`, `components.css` + `examples/` (0.12), optional `theme.js`, `app.css` + `app.js` (0.13.1), `carousel.js` (0.14.1), `mobile.css` + `mobile.js` (0.14.2), `landing.css` + `landing.js` + `season.js` (landing pages), `scenes/` (from `tools/web_scenes.py`), `materials/` ([docs/web-materials.en.md](docs/web-materials.en.md)) |
| `web/dtcg/` | The materials as design tokens in the DTCG format 2025.10, for Figma and other tools. Written by `tools/dtcg.py`; CI checks it |
| `tools/skills/` | Design lessons, one `cino-ui-<subject>` skill each, offered as a Claude Code plugin by `.claude-plugin/marketplace.json`: list a new skill there; read [cino-ui-design](tools/skills/cino-ui-design/SKILL.md) before drawing or changing a component |
| `web/email/` | Email templates, generated by `tools/web_email.py` from `specs/*.json`. To write one, follow [the cino-ui-email skill](tools/skills/cino-ui-email/SKILL.md) |

More docs: [CHANGELOG.md](CHANGELOG.md), [docs/README.md](docs/README.md).

## Build and check

From the repository root (Rust 1.101+, edition 2021):

```
cargo test --lib --no-default-features
cargo check --all-features
cargo build -p cino-ui-gallery
cargo run -p cino-ui-gallery
python tools/junk-guard.py
python tools/test-junk-guard.py
```

`cargo check --all-features` turns on every feature, `winit`, `windows` and the
renderers included. The gallery package is `cino-ui-gallery`, not a
Cargo example target named `gallery`. CI additionally runs
`cargo build --workspace` and `cargo test --workspace` on Windows and Linux.

## Conventions

- A component used many times keeps `opacity`, `visible`, `drop-shadow-*`, `backdrop-blur` and `animate` of an `in` or built-in property off its root: Slint copies such a component into every use, and the app's code grows with it. Put them on a `Rectangle` around the children, as in `Icon`.
- Plain hyphen (`-`) in docs and UI text. Do not use an em dash.
- Headings and labels are sentence case ("Save to", not "SAVE TO") with no
  added letter-spacing, in apps as in the kit.
- Vietnamese UI strings go through `Lang.t` with an English pair, exposed as
  an `in property` so apps can override them.
- Colors come from `Theme.*` only. A missing color becomes a derived `out`
  token in `ui/theme.slint`; do not add new `Theme` inputs without the
  owner's agreement.
- A new component needs a gallery cell in
  `examples/gallery/ui/gallery.slint` covering its normal, disabled, and
  selected states where those exist, plus a row in `docs/components.md`
  and `docs/components.en.md` and a CHANGELOG entry. Rust-side logic needs a characterization test.
- Windows-only Rust stays behind `#[cfg(windows)]` and the `windows`
  feature, and must not panic on bad input.
- SemVer as in the CHANGELOG: adding a component or property bumps the last
  number; renaming, removing, or changing meaning bumps the middle number
  while 0.x, with migration notes.
- 0.20.x only adds and fixes. Keep an old name working beside the new one and
  mark it deprecated; removals wait for one 0.21.0. See
  [CONTRIBUTING.md](CONTRIBUTING.md).

## Consuming the kit

The kit is open, not a fence. No layout or component is mandatory: an app picks
by its own goal and design vision, or designs something new. New layouts, parts,
materials, motion, sounds and whole new kinds are welcome in the kit once they
are written for reuse ([CONTRIBUTING.md](CONTRIBUTING.md)). Docs say when a
layout fits, never which app must use it.

Consumer apps take a Cargo dependency on the published crates.io crate with
exact pins (for example `cino-ui = "=x.y.z"`). Vendored copies
with `KIT-VERSION` pinning are the legacy workflow: never edit a vendored
copy silently; promote documented extensions upstream here, then sync the
app back.

- Import surface is `@cino-ui` (`ui/index.slint`); `library_paths()` maps
  that name to `ui/index.slint` for a consumer's `build.rs`.
- Direct `.slint` compilation stays on edition 1.18 by default. Edition
  1.19 is explicit: `CompilerConfiguration::with_edition((1, 19))`, as the
  gallery build path (`examples/gallery/build.rs`) does. A consumer that
  wants 1.19 makes the same call; omitting it keeps 1.18.

## Release order

Releases are the owner's call. When one is made, bump through cargo, never
by editing the version string alone. Order: bump + lock refresh
(`cargo update -p cino-ui`, also in `examples/mobile`, then `python tools/lock_check.py`, then
`python tools/sync_version_strings.py`) -> changelog derivation -> screenshot
retake on the bumped tree -> CI green -> tag -> publish. Tag only after CI
is green at the bump commit.

## Kit window adoption contract

- Import `WindowFrame`, `WindowShell`, `TitleBar` and `ResizeFrame` from `@cino-ui`. Add one `in property <WindowFrame> frame` to each app Window and pass that value to all three surfaces. Keep the existing `maximized: root.maximized` fallback and title callbacks for keyboard actions and non-Windows hosts.
- On Windows after `show()`, call `windows::bind_frame(&ui, FrameConfig { radius: ui.global::<Theme>().get_r_window() as i32, clickable: vec![/* one rectangle per control in the title row */], ..Default::default() }, callback)`. Keep its returned `slint::Timer` alive until the window closes. In the callback set the generated `WindowFrame` fields from the identically named `FrameConfig` and `FrameVisualState` fields (`caption_height`/`button_width`/`radius` become f32 Slint lengths). See `apply_gallery_frame` in the gallery for the complete mapping. Drop/rebind to change configuration; one binding per Window.
- `FrameConfig` owns caption height, button width, button_height, corners, backdrop, minimize/maximize visibility, resizability, and `clickable` controls in the title row, in logical pixels (negative left or right <= 0 counts from the right edge; `exclusions` is no longer read). `FrameVisualState` supplies `native`, `active`, `maximized`, `hover_hit`, `pressed_hit`, `smooth` (DWM rounds the corners; map it to `WindowFrame.smooth`); restored means `!maximized`. Pass the same property to standalone `CaptionButton` and `ResizeEdge` instances. Caption HT codes are 8 minimize, 9 maximize/restore, 20 close; they come from `WM_NCHITTEST`. Native mode disables Slint pointer drag/resize/button handling; keyboard callbacks stay app-wired. Do not guess hit zones in Slint.
- Use `Theme.r-window` (8 DIP) or `Theme.r-window-small` (4 DIP) for the config radius; WindowShell consumes the same value from `frame.radius`. Maximized shells have no radius or border. Default `CornerMode::Classic`: GDI clipping is authoritative, no system backdrop or DWM shadow, `BackdropMode::None`. `Smooth`/`Auto` hand the corners (and shadow) to DWM; the Glass material over the desktop adds `BackdropMode::ClearGlass` and needs `Smooth` or `Auto` (docs/glass.md).
- Missing HWNDs retry while the binding lives. Native installation errors log and leave `frame.native == false`, preserving Slint callbacks. DWM hint failures log and continue through GDI clipping. No helper aborts the app.
- App-side: backend/renderer selection, title text, content, business actions, close/minimize/maximize callbacks, `clickable` title-row controls, persistence, and retaining/dropping the binding timer. Call `windows::select_backend()` before constructing the Window. Do not also install an app frame subclass or a second kit binding.
- Caption-strip rule: the titlebar row holds the full app or window name centered plus the caption buttons only. Menu, brand, and other interactive regions sit below the strip, never inside it.
