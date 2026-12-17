# AGENTS.md

AGENTS.md is the only agent guide for this repo. Claude Code reads this file. House seats working in cino-ui follow it.

## Claude Code

Claude is an Orchestra code agent. This file is the only map. Do not add a second agent guide.

Read first:

1. [CONTRIBUTING.md](CONTRIBUTING.md) - two-way loop and generalization.
2. [README.md](README.md) - what the project is, on both hosts.

- Do not commit `target/`.
- License: PolyForm Noncommercial 1.0.0, Copyright (c) 2026 Cino. Plain terms in [NOTICE.md](NOTICE.md). Do not edit the PolyForm text in [LICENSE](LICENSE).

## Repo

Private on both hosts. Same content. (Note: owner confirmed publicly readable; crate published on crates.io.)

- GitHub origin: `https://github.com/iamcino/Cino-UI.git` (remote `origin`)
- GitLab mirror: `https://gitlab.com/cino-group/cino-ui.git` (remote `gitlab`)
- Default branch: `main`
- Author and committer: the repo-local git identity. Do not override it per command.

Every push goes to both remotes:

```
git push origin HEAD
git push gitlab HEAD
```

Merge to `main` is the owner's decision. Land work on a branch. Do not merge it.

## Map

Slint library under `ui/`. Entry and export list: `ui/index.slint` (`@cino-ui`).

| Path | Role |
|---|---|
| `ui/theme.slint` | `Theme`: inputs `family`, `dark`, `accent`, `glass-style`, `glass-opacity`, `reduced-transparency`, `frosted`; everything else derived |
| `ui/lang.slint` | `Lang.t(vi, en)` |
| `ui/icons.slint` | `Icons`, `Icon`, `IconData` |
| `ui/widgets.slint` | Settings controls |
| `ui/navigation.slint` | `Sidebar`, `Page` |
| `ui/chrome.slint` | Frameless window chrome |
| `ui/dialogs.slint` | `Dialog`, `ListSheet`, `Flyout` |
| `ui/appearance.slint` | Appearance group |
| `ui/logo.slint` | `AccentLogo` |
| `ui/fonts/` | Inter 400/500/600/700 (Latin + Vietnamese subset), SIL OFL 1.1 |
| `src/lib.rs` | `library_paths()` for build.rs |
| `src/color.rs` | `#rrggbb`, `ACCENTS` |
| `src/tray.rs` | Accent tray icon from `tray.bin` |
| `src/window.rs` | Feature `winit` |
| `src/windows.rs` | Feature `windows` |
| `examples/gallery/` | Crate `cino-ui-gallery` |
| `ui/glass.slint` | `GlassSurface` |
| `ui/focus.slint` | `FocusRing`, `InputModality` |
| `ui/motion.slint` | `Motion` |
| `src/glass.rs` | CPU lens renderer (feature `glass-optics`) |
| `src/layout.rs` | Caption-strip height constant (44px) |
| `docs/liquid-glass.md` | Liquid Glass guide (VI) |
| `tools/make_icons.py` | SVG to `.ico` and `tray.bin` |
| `tools/lock_check.py` | Release-bump lock guard: fails when `Cargo.toml` and `Cargo.lock` disagree |
| `docs/screenshots/` | 17 PNGs at top level (13 gallery + 4 real app shots); 59 PNGs including probe subdirectories |

Docs: [README.md](README.md), [CONTRIBUTING.md](CONTRIBUTING.md), [CHANGELOG.md](CHANGELOG.md), LICENSE, NOTICE, [docs/README.md](docs/README.md).

## Build and check

From the repo root:

```
cargo test --lib --no-default-features
cargo check --all-features
cargo build -p cino-ui-gallery
cargo run -p cino-ui-gallery
```

`cargo check --all-features` is the check that turns on `winit` and `windows`. The gallery package is `cino-ui-gallery`, not a Cargo example target named `gallery`.

Do not edit `.slint` or Rust on a docs-only task.

## Release order

Bump through cargo, never by editing the version string alone. Order: bump + lock refresh (`cargo update -p cino-ui`, then `python tools/lock_check.py`, then `python tools/sync_version_strings.py`) -> changelog derivation -> shot retake on the bumped tree -> CI green -> tag -> publish. Tag only after CI is green at the bump commit; the freshness gate then compares against the true release tree by construction.

## Sync and drift

Consumer apps (UDM, Yeager) take a Cargo dependency on the published crates.io crate (current version 0.8.1, exact pins like `=x.y.z`; UDM never vendors, Yeager keeps an optional `[patch.crates-io]` to a tested main commit). Vendored copies with `KIT-VERSION` pinning are the legacy workflow, still governed by the drift rules below.

- Apps never edit the vendored copy silently.
- The drift gate classifies differences against this tree.
- Promote documented extensions upstream, then sync the app back.
- Import surface is `@cino-ui` (`ui/index.slint`).
- `library_paths()` maps that name to `ui/index.slint` for `build.rs`.
- Checked-in generated Rust is regenerated at merge (regen-at-merge), not on every consumer build.
- Consumers follow the cino-ui Slint version at sync time. This tree is built against Slint 1.19.1 with `compat-1-2`. Edition 1.18 is the default.
- Direct `.slint` compilation stays on edition 1.18. Edition 1.19 is explicit: `CompilerConfiguration::with_edition((1, 19))`. The gallery build path (`examples/gallery/build.rs`) sets it. A consumer that wants 1.19 makes the same call. Omitting it keeps 1.18.

## House style

Plain hyphen (`-`) in docs and UI text. Do not use an em dash.

Headings and labels are sentence case ("Save to", not "SAVE TO") with no added letter-spacing, in apps as in the kit.

Vietnamese UI strings go through `Lang.t` with an English pair.

A new component needs a gallery cell. Rust-side logic needs a characterization test. Rules: [CONTRIBUTING.md](CONTRIBUTING.md).

## Checkpoint discipline

Post a checkpoint at the end of each step (`gw post --to garen --kind checkpoint`). Renew the claim with `gw heartbeat` on the task id. A progress post does not renew the lease. If a step is blocked, post a BLOCKER checkpoint with the exact error text. Write the task report as you go so the heartbeat can see the work move.

## Kit window adoption contract

- Import `WindowFrame`, `WindowShell`, `TitleBar` and `ResizeFrame` from `@cino-ui`. Add one `in property <WindowFrame> frame` to each app Window and pass that value to all three surfaces. Keep the existing `maximized: root.maximized` fallback and title callbacks for keyboard actions and non-Windows hosts.
- On Windows after `show()`, call `windows::bind_frame(&ui, FrameConfig { radius: ui.global::<Theme>().get_r_window() as i32, exclusions: vec![/* app interactive caption rectangles */], ..Default::default() }, callback)`. Keep its returned `slint::Timer` alive until the window closes. In the callback set the generated `WindowFrame` fields from the identically named `FrameConfig` and `FrameVisualState` fields (`caption_height`/`button_width`/`radius` become f32 Slint lengths). See `apply_gallery_frame` in the gallery for the complete mapping. Drop/rebind to change configuration; one binding per Window.
- `FrameConfig` owns caption height, button width, button_height, corners, backdrop, minimize/maximize visibility, resizability, and client exclusions in logical pixels. `FrameVisualState` supplies `native`, `active`, `maximized`, `hover_hit`, `pressed_hit`, `smooth` (DWM rounds the corners; map it to `WindowFrame.smooth`); restored means `!maximized`. Pass the same property to standalone `CaptionButton` and `ResizeEdge` instances. Caption HT codes are 8 minimize, 9 maximize/restore, 20 close; they come from `WM_NCHITTEST`. Native mode disables Slint pointer drag/resize/button handling; keyboard callbacks stay app-wired. Do not guess hit zones in Slint.
- Use `Theme.r-window` (8 DIP) or `Theme.r-window-small` (4 DIP) for the config radius; WindowShell consumes the same value from `frame.radius`. Maximized shells have no radius or border. Default `CornerMode::Classic`: GDI clipping is authoritative, no system backdrop or DWM shadow, `BackdropMode::None`. `Smooth`/`Auto` hand the corners (and shadow) to DWM; Liquid Glass adds `BackdropMode::ClearGlass` and needs `Smooth` or `Auto`.
- Missing HWNDs retry while the binding lives. Native installation errors log and leave `frame.native == false`, preserving Slint callbacks. DWM hint failures log and continue through GDI clipping. No helper aborts the app.
- App-side: backend/renderer selection, title text, content, business actions, close/minimize/maximize callbacks, interactive caption exclusions, persistence, and retaining/dropping the binding timer. Call `windows::select_backend()` before constructing the Window. Do not also install an app frame subclass or a second kit binding. Liquid Glass in-app blur needs `renderer-skia` and `SLINT_BACKEND=winit-skia`.
- Caption-strip rule: the titlebar row holds the full app or window name centered plus the caption buttons only. Menu, brand, and other interactive regions sit below the strip, never inside it.
