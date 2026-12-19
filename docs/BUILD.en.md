# Build and verification guide

[Tiếng Việt](BUILD.md) · **English**

This guide covers building `cino-ui`, running the gallery, running every verification gate with expected exit codes, and walking through vendor sync. Architecture details live in [DESIGN.en.md](DESIGN.en.md).

## Prerequisites

- **Rust**: `>= 1.95` (from `Cargo.toml`: `edition = "2021"`, `rust-version = "1.95"`).
- **Slint**: `1.19.1` with feature `compat-1-2`. Features: `runtime` (default), `winit` (pulls no renderer), `renderer-femtovg`, `renderer-skia`, `renderer-software`, `windows` (pulls `winit` and `windows-sys` `0.101` on Windows targets), `glass-optics`.
- **Python 3**: standard library only for all gate and sync scripts (`gate_check.py`, `drift_check.py`, `sync_vendor.py`, `contrast.py`, `kit_version.py`).
- **Icon generation (`tools/make_icons.py`, optional)**: requires `Pillow`, `numpy`, and `rsvg-convert` (`librsvg2-bin` on Linux or `mingw-w64-x86_64-librsvg` on MSYS2).
- **OS window capture (`tools/os_capture.py`, optional)**: Windows 11 with Python 3 (standard library only).

## Building the library and gallery

From the repository root:

```bash
cargo test --lib --no-default-features
cargo check --all-features
cargo build -p cino-ui-gallery
```

- `cargo test --lib --no-default-features`: runs Rust unit tests without `runtime` / Slint.
- `cargo check --all-features`: checks compilation with `winit`, `windows`, `renderer-skia`, and `glass-optics` (Skia builds slowly, needs C++ toolchain).
- `cargo build -p cino-ui-gallery`: builds the gallery package (`cino-ui-gallery`, not `--example`). `examples/gallery/build.rs` opts into `.with_edition((1, 19))`.

Run the interactive gallery:

```bash
cargo run -p cino-ui-gallery
```

Capture a probe page via CLI (default `1280x800`, writes PNG and `.png.json` metadata):

```bash
cargo run -p cino-ui-gallery -- --page chrome --theme dark --lang en --size 1280x800 --freeze --out shot.png
```

- `--page`: `chrome`, `contrast`, `vi-stress`, `focus`, `components`, or `icons`.
- `--theme`: `dark` or `light`.
- `--lang`: `vi` or `en`.
- `--accent`: hex color `#rrggbb` (default `#0a7aff`).
- `--freeze`: sets `Motion.reduced = true` to freeze animations.
- `--snapshot` gets the renderer image (not for release shots); on Windows `--out` uses OS capture by default. Also supported: `--gallery`, `--close-hover`, `--pointer`.
- Run built-in dialog and tab-order self-tests:

```bash
cargo run -p cino-ui-gallery -- --selftest dlg
cargo run -p cino-ui-gallery -- --selftest focus
```

## Gates and exit codes

All gate scripts live in `tools/` and use Python stdlib only. Nothing invokes them from `build.rs` or application runtime.

### 1. Merge and CI gates G1-G5 (`tools/gate_check.py`)

| Gate | Function | Check |
|---|---|---|
| `G1` | `gate_g1(vendor, manifest_path)` | Verifies SHA-256 digests in `upstream-files.sha256` match the vendor tree with no missing or extra files outside `SKIP_VENDOR` |
| `G2` | `gate_g2(ui_root)` | Ensures app UI does not redeclare (`export global` / `export component`) kit globals (`Theme`, `Lang`, `Cino`, `Fluent`, `Motion`) or the 24 checked components |
| `G3` | `gate_g3(pin)` | Validates the 5-line UTF-8 LF `KIT-VERSION` pin |
| `G4` | `gate_g4(root, stamp)` | Compares FNV-1a 64-bit tree digest (with CRLF folded to LF) against `stamp` |
| `G5` | `gate_g5(build_rs, ui_root)` | Ensures `build.rs` calls `library_paths`, avoids `1.17`/`1.16` editions, and app `.slint` files do not relative-import `theme.slint`, `lang.slint`, or `widgets.slint` |

Run the self-test:

```bash
python tools/gate_check.py --selftest
```

- Exit `0`: all checks pass (`PASS gate selftest`).
- Exit `1`: one or more checks fail (`FAIL gate selftest`).

### 2. Drift check (`tools/drift_check.py`)

Both modes are blocking: any drift exits `1`. There is no allowlist and no warn-only path.

- `udm` mode is the 3-way hash gate for a vendored tree. It compares `base` from `upstream-files.sha256`, `canonical`, and `downstream`, and classifies each file as `IN_SYNC`, `UPSTREAM_MOVED`, `DOWNSTREAM_EDITED`, `BOTH_CHANGED`, `BOTH_MISSING`, `UNTRACKED_BASELINE`, or `UNTRACKED_VENDOR_NONSLINT`.

```bash
python tools/drift_check.py --mode udm --canonical <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

- `yeager` mode enforces the consumption contract. A downstream copy of a kit file must be byte-identical to canonical (`IN_SYNC`) or a pure `@cino-ui` re-export (`ADAPTER`); a file the app does not copy is `CONSUMED`. A local `export global`/`export component` of a kit symbol anywhere in the downstream tree is `SHADOW_DEFINITION` drift.

```bash
python tools/drift_check.py --mode yeager --canonical <canon-root> --downstream <app-root> --manifest <kit-manifest>
```

- Run the 12-case self-test (`GATE-01`..`GATE-11`, `GATE-08B`):

```bash
python tools/drift_check.py --selftest
```

Exit codes: `0` clean, `1` drift detected, `2` configuration or missing-file error.

### 3. Contrast gate (`tools/contrast.py`)

Parses `ui/theme.slint`, evaluates the `Theme` tokens the way Slint does (the `family`, `dark`, `glass-opacity` and `frosted` branches, `with-alpha`), and checks WCAG contrast for both themes. CI runs it on the real theme on every PR.

```bash
python tools/contrast.py --theme ui/theme.slint
python tools/contrast.py --selftest
```

- Cinder, solid and over Mica: `label` and `label2` on the four surfaces (`window-bg`, `sidebar-bg`, `group`, `group-alt`) and `label` on `glass-popup` reach `4.5`; the off-switch edge (`switch-off-border`) on `group` reaches `3.0`. Mica is estimated by the Cinder base colour.
- Liquid Glass, each style (Regular, Clear, Crystal) over five reference backdrops (black, dark, neutral, light, white): `label` on `group`, `sidebar-bg` and `glass-popup` reaches `4.5`; `label2` on `group` reaches `4.5` (Crystal only with `frosted` on); title text on `window-bg` reaches `3.0` with `frosted` on. Reduced transparency reuses the Cinder pairs. The real backdrop is a blurred wallpaper, so these are estimates.
- Lines starting with `--` (hairlines, the sidebar selection, ungated glass pairs) are for review only.

Exit codes: `0` every gate passes (`contrast pass`), `1` a pair is below its floor (`contrast fail`), `2` missing required token names, an unreadable theme or invalid CLI arguments.

### 4. `KIT-VERSION` validator (`tools/kit_version.py`)

Validates the 5-line pin (`kit-version`, `commit`, `manifest-sha256`, `slint`, `edition`):

```bash
python tools/kit_version.py --selftest
python tools/kit_version.py tools/testdata/KIT-VERSION.specimen
```

Exit codes: `0` valid, `1` selftest failure, `2` usage error.

## Vendor-sync walkthrough (`sync_vendor.py`)

`tools/sync_vendor.py` operates in one direction at a time and refuses to overwrite conflicting edits (exit `1`, prints `REFUSE ...`, writes nothing).

1. **Generate manifest from canonical tree**:

```bash
python tools/sync_vendor.py --write-manifest --canonical <canon-root> --manifest <vendor-root>/upstream-files.sha256
```

2. **Sync upstream to vendor (`--to vendor`)**:

```bash
python tools/sync_vendor.py --to vendor --canonical <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

3. **Promote downstream edits upstream (`--promote`)**: copies `DOWNSTREAM_EDITED` files only; refuses `BOTH_CHANGED` and `UPSTREAM_MOVED`:

```bash
python tools/sync_vendor.py --promote --canonical <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

4. **Restore exact git tag bytes (`--tag`)**:

```bash
python tools/sync_vendor.py --tag v0.2.0 --repo <canon-root> --downstream <vendor-root> --manifest <vendor-root>/upstream-files.sha256
```

5. **Run sync self-test**:

```bash
python tools/sync_vendor.py --selftest
```

Exit codes: `0` success, `1` refused on drift/conflict or selftest failure, `2` missing arguments or config error.

## Release checklist summary

1. Run `cargo test --lib --no-default-features` and `cargo check --all-features` cleanly.
2. Build and run `cargo run -p cino-ui-gallery`; verify interactive pages and probes (`chrome`, `contrast`, `vi-stress`, `focus`, `components`, `icons`).
3. Run all Python gates and contrast checks:
   - `python tools/contrast.py --theme ui/theme.slint` (exit `0`; currently broken — see BUILD.md)
   - `python tools/contrast.py --selftest` (exit `0`)
   - `python tools/gate_check.py --selftest` (exit `0`)
   - `python tools/drift_check.py --selftest` (exit `0`)
   - `python tools/sync_vendor.py --selftest` (exit `0`)
   - `python tools/kit_version.py --selftest` (exit `0`)
   - `python tools/junk-guard.py --selftest` (exit `0`)
   - `python tools/feature_check.py --selftest` (exit `0`)
   - `python tools/lock_check.py --selftest` (exit `0`)
4. Update `KIT-VERSION` in the consumer app (matching `Cargo.toml` version, `slint`, `edition`, target `commit`, and `manifest-sha256`) alongside `CHANGELOG.md`, `README.md`, and `README.en.md`. The library's `tools/testdata/KIT-VERSION.specimen` is only a selftest fixture.
5. Push the branch to both remotes (`origin` and `gitlab`) for owner review, merge, and tagging. See [Release order](../AGENTS.md#release-order).
