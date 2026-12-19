# AGENTS.md

Contributor guide for coding agents and humans working in this repository.
This is the only agent guide here; do not add a second one.

Read first:

1. [CONTRIBUTING.md](CONTRIBUTING.md) - how components are generalized and promoted.
2. [README.md](README.md) - what the project is (English: [README.en.md](README.en.md)).

## Project status

cino-ui is a public, shared Slint design system for Windows 11 apps, in
Vietnamese and English: Cinder and Liquid Glass themes (dark/light + accent),
widgets, sidebar navigation, frameless window chrome, dialogs, and an accent
tray icon. The crate is published on crates.io (current version 0.10.1) and
built against Slint 1.19.1 with `compat-1-2`.

- License: PolyForm Noncommercial 1.0.0, Copyright (c) 2026 Cino. Plain terms
  in [NOTICE.md](NOTICE.md). Do not edit the PolyForm text in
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
| `ui/theme.slint` | `Theme`: inputs `family`, `dark`, `accent`, `glass-style`, `glass-opacity`, `reduced-transparency`, `frosted`; everything else derived |
| `ui/lang.slint` | `Lang.t(vi, en)` |
| `ui/icons.slint` | `Icons`, `Icon`, `IconData` |
| `ui/widgets.slint` | Settings controls |
| `ui/navigation.slint` | `Sidebar`, `Page`, `NavigationView`, `Splitter`, `Pane`, `PageHeader`, `Breakpoints` |
| `ui/chrome.slint` | Frameless window chrome |
| `ui/dialogs.slint` | `Dialog`, `ListSheet`, `Flyout` |
| `ui/appearance.slint` | Appearance group |
| `ui/logo.slint` | `AccentLogo` |
| `ui/glass.slint` | `GlassSurface` |
| `ui/smooth.slint` | `SmoothRect` (anti-aliased round shapes on every renderer) |
| `ui/focus.slint` | `FocusRing`, `InputModality` |
| `ui/motion.slint` | `Motion` |
| `ui/fonts/` | Inter 400/500/600/700 (Latin + Vietnamese subset), SIL OFL 1.1 |
| `src/lib.rs` | `library_paths()` for build.rs |
| `src/color.rs` | `#rrggbb`, `ACCENTS` |
| `src/accessibility.rs` | `ContrastPalette`, `contrast_colors!`, text size factor |
| `src/prefs.rs` | Saved Appearance choices, `bootstrap!` |
| `src/tray.rs` | Accent tray icon from `tray.bin` |
| `src/window.rs` | Feature `winit` |
| `src/windows.rs` | Feature `windows` |
| `src/glass.rs` | CPU lens renderer (feature `glass-optics`) |
| `src/layout.rs` | Caption-strip height constant (44px) |
| `examples/gallery/` | Crate `cino-ui-gallery` |
| `docs/liquid-glass.md` | Liquid Glass guide (VI) |
| `docs/screenshots/` | Gallery and real-app screenshots |
| `tools/junk-guard.py` | Refuses tracked generated mass and scratch files |
| `tools/a11y_check.py` | Screen-reader gate: every interactive component declares `accessible-role` and a name; status components a live region |
| `tools/upgrade_check.py` | Lists what an app must change before bumping cino-ui (docs/UPGRADING.md) |
| `tools/lock_check.py` | Release-bump lock guard: fails when `Cargo.toml` and `Cargo.lock` disagree |
| `tools/make_icons.py` | SVG to `.ico` and `tray.bin` |

More docs: [CHANGELOG.md](CHANGELOG.md), [docs/README.md](docs/README.md).

## Build and check

From the repository root (Rust 1.95+, edition 2021):

```
cargo test --lib --no-default-features
cargo check --all-features
cargo build -p cino-ui-gallery
cargo run -p cino-ui-gallery
python tools/junk-guard.py
python tools/test-junk-guard.py
```

`cargo check --all-features` turns on the `winit`, `windows`, renderer, and
`glass-optics` features. The gallery package is `cino-ui-gallery`, not a
Cargo example target named `gallery`. CI additionally runs
`cargo build --workspace` and `cargo test --workspace` on Windows and Linux.

## Conventions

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
  selected states where those exist, plus a README catalog row and a
  CHANGELOG entry. Rust-side logic needs a characterization test.
- Windows-only Rust stays behind `#[cfg(windows)]` and the `windows`
  feature, and must not panic on bad input.
- SemVer as in the CHANGELOG: adding a component or property bumps the last
  number; renaming, removing, or changing meaning bumps the middle number
  while 0.x, with migration notes.

## Consuming the kit

Consumer apps take a Cargo dependency on the published crates.io crate with
exact pins (for example `cino-ui = { version = "=0.9.1" }`). Vendored copies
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
(`cargo update -p cino-ui`, then `python tools/lock_check.py`, then
`python tools/sync_version_strings.py`) -> changelog derivation -> screenshot
retake on the bumped tree -> CI green -> tag -> publish. Tag only after CI
is green at the bump commit.

## Kit window adoption contract

- Import `WindowFrame`, `WindowShell`, `TitleBar` and `ResizeFrame` from `@cino-ui`. Add one `in property <WindowFrame> frame` to each app Window and pass that value to all three surfaces. Keep the existing `maximized: root.maximized` fallback and title callbacks for keyboard actions and non-Windows hosts.
- On Windows after `show()`, call `windows::bind_frame(&ui, FrameConfig { radius: ui.global::<Theme>().get_r_window() as i32, exclusions: vec![/* app interactive caption rectangles */], ..Default::default() }, callback)`. Keep its returned `slint::Timer` alive until the window closes. In the callback set the generated `WindowFrame` fields from the identically named `FrameConfig` and `FrameVisualState` fields (`caption_height`/`button_width`/`radius` become f32 Slint lengths). See `apply_gallery_frame` in the gallery for the complete mapping. Drop/rebind to change configuration; one binding per Window.
- `FrameConfig` owns caption height, button width, button_height, corners, backdrop, minimize/maximize visibility, resizability, and client exclusions in logical pixels. `FrameVisualState` supplies `native`, `active`, `maximized`, `hover_hit`, `pressed_hit`, `smooth` (DWM rounds the corners; map it to `WindowFrame.smooth`); restored means `!maximized`. Pass the same property to standalone `CaptionButton` and `ResizeEdge` instances. Caption HT codes are 8 minimize, 9 maximize/restore, 20 close; they come from `WM_NCHITTEST`. Native mode disables Slint pointer drag/resize/button handling; keyboard callbacks stay app-wired. Do not guess hit zones in Slint.
- Use `Theme.r-window` (8 DIP) or `Theme.r-window-small` (4 DIP) for the config radius; WindowShell consumes the same value from `frame.radius`. Maximized shells have no radius or border. Default `CornerMode::Classic`: GDI clipping is authoritative, no system backdrop or DWM shadow, `BackdropMode::None`. `Smooth`/`Auto` hand the corners (and shadow) to DWM; Liquid Glass adds `BackdropMode::ClearGlass` and needs `Smooth` or `Auto`.
- Missing HWNDs retry while the binding lives. Native installation errors log and leave `frame.native == false`, preserving Slint callbacks. DWM hint failures log and continue through GDI clipping. No helper aborts the app.
- App-side: backend/renderer selection, title text, content, business actions, close/minimize/maximize callbacks, interactive caption exclusions, persistence, and retaining/dropping the binding timer. Call `windows::select_backend()` before constructing the Window. Do not also install an app frame subclass or a second kit binding. Liquid Glass in-app blur needs `renderer-skia` and `SLINT_BACKEND=winit-skia`.
- Caption-strip rule: the titlebar row holds the full app or window name centered plus the caption buttons only. Menu, brand, and other interactive regions sit below the strip, never inside it.
