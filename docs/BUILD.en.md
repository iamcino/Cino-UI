# Build and check

[Tiếng Việt](BUILD.md) · **English**

For people who change the kit. If you only use it in an app, see [Getting started](getting-started.en.md).

## What you need

- **Rust 1.101** or newer.
- **Python 3.** The checks use only the standard library.
- **Linux:** `libfontconfig1-dev`.
- **Optional:** `Pillow` for `docs_images.py`; `Pillow`, `numpy` and `rsvg-convert` for `make_icons.py`; a C++ toolchain to build Skia.

## Build and test

```bash
cargo build --workspace
cargo test --workspace
cargo check --all-features
```

The phone sample is outside the workspace, so run it separately in `examples/mobile`. Building the APK is in [its README](../examples/mobile/README.md).

On a machine with little memory, add `-j1` when you build the gallery.

## Gallery

```bash
cargo run -p cino-ui-gallery
```

These environment variables set how it opens:

| Variable | Value | Effect |
|---|---|---|
| `GALLERY_PAGE` | `0` to `7` | First page: Controls, Lists, Dialogs, Icons, Appearance, Layouts, Inputs, Mobile |
| `GALLERY_LIGHT` | set to turn on | Light mode |
| `GALLERY_EN` | set to turn on | English |
| `GALLERY_ACCENT` | `#rrggbb` | Accent colour |
| `GALLERY_FONT` | font name | Font |
| `GALLERY_COMPACT` | `1` | Compact density |
| `GALLERY_TOUCH` | `1` | Touch density |
| `GALLERY_FROSTED` | set to turn on | Frosted background |
| `GALLERY_HC` | `dark`, `light` | High contrast |
| `GALLERY_TEXT_SCALE` | `1.0` to `2.25` | Text size |
| `GALLERY_DIALOG`, `GALLERY_SHEET` | set to turn on | Open the dialog or the list sheet |
| `GALLERY_SNAPSHOT` | a `.png` file | Save a picture and quit; `GALLERY_SIZE=1100x760` sets the size |

Blur inside the app needs Skia: also set `SLINT_BACKEND=winit-skia`.

### Render to pictures

No display needed; works on Linux:

```bash
cargo run -p cino-ui-gallery -- --render shots --pages controls,inputs --size 1100x760 --scale 2
```

Each page gives four pictures: light, dark, Vietnamese, English. Add `--compact` or `--touch` to change the density, `--text 2.25` for the text size, `--material 0` to `6` to dress every page in that material. An app can do the same with the `render` feature.

The pictures in the README and docs come from one command. Run it again when the look of the kit changes:

```bash
python tools/docs_images.py
```

### Capture on Windows

```bash
cargo run -p cino-ui-gallery -- --page chrome --theme dark --lang en --freeze --out shot.png
```

`--page` takes `chrome`, `contrast`, `vi-stress`, `focus`, `components` or `icons`. Add `--gallery` to capture the gallery instead of a test page. The rules for keeping pictures are in [Screenshot provenance](screenshot-provenance.md) (Vietnamese).

Check the dialogs and the Tab order:

```bash
cargo run -p cino-ui-gallery -- --selftest dlg
cargo run -p cino-ui-gallery -- --selftest focus
```

## The checks

CI runs all of them on every pull request. Exit code 0 means pass.

| Command | What it checks |
|---|---|
| `python tools/contrast.py --theme ui/theme.slint` | Contrast of the real theme |
| `python tools/a11y_check.py` | Every interactive component has a role and a name for screen readers, what can be dragged has another way, small web targets are far enough apart |
| `python tools/docs_check.py` | Links, component names and `Theme` inputs in the docs match the source; both languages have the same structure; the plugin offers every skill |
| `python tools/web_tokens.py --check` | `web/tokens.css` matches the theme |
| `python tools/dtcg.py --check` | The tokens in `web/dtcg/` match the materials |
| `python tools/web_icons.py --check` | Web icons match the kit |
| `python tools/line_svg.py --check` | Line icons match the parts of the glass icons |
| `python tools/web_email.py --check` | Email templates match the theme and specs |
| `python tools/deck.py --selftest` | Talks: colours match the materials, words can be read on the painting, PPTX and web hold everything |
| `python tools/feature_check.py` | No forbidden feature is pulled in |
| `python tools/lock_check.py` | `Cargo.toml` and every `Cargo.lock` have the same version |
| `python tools/junk-guard.py` | No generated or scratch files |
| `python tools/leak-guard.py` | No secrets, private addresses or personal paths |

Most tools have `--selftest` to check themselves.

To stop leaks before a push, install the hook once per clone:

```bash
python tools/install-pre-push-hook.py
```

## Release

1. Change the version in `Cargo.toml`, build so `Cargo.lock` follows, run `cargo update -p cino-ui` in `examples/mobile`, then run `python tools/sync_version_strings.py` to update the number in the docs.
2. Turn the Unreleased section of `CHANGELOG.md` into the new version. If apps have to change anything, add it to [Upgrading](UPGRADING.en.md).
3. Open a pull request. The owner merges it and pushes the tag `vX.Y.Z`.
4. The tag runs `publish.yml`: it puts the crate on crates.io and makes the GitHub release.

## Vendored copies (the old way)

Apps should take the kit from crates.io. These tools remain only for an app that still keeps a copy of the kit in its own repository.

| Command | What it does |
|---|---|
| `sync_vendor.py --to vendor` | Copies the kit into the app; refuses if the app changed its copy |
| `sync_vendor.py --promote` | Brings the changes made in the app back to the kit |
| `sync_vendor.py --write-manifest` | Writes the hash list of the kit |
| `drift_check.py --mode udm` | Compares the copy with the kit by its hash list |
| `drift_check.py --mode yeager` | Checks that the app does not redeclare kit names |
| `gate_check.py` | Five gates, G1 to G5: hashes, redeclared names, the `KIT-VERSION` file, the tree stamp, `build.rs` |
| `kit_version.py` | Checks the five-line `KIT-VERSION` pin |

The sync and compare commands need `--canonical <kit> --downstream <copy> --manifest <upstream-files.sha256>`.
