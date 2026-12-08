# cino-ui Design Documentation

[Tiếng Việt](DESIGN.md) · **English**

> `Cargo.toml`: `cino-ui` `0.2.0` (`v0.2.0`). Slint `1.19.1` (`compat-1-2`). Windows 11 native.

This document explains the design decisions behind `cino-ui`: token model, type scale, icon grid, window chrome rules, motion routing, naming freeze, and integration conventions. Usage lives in [README.en.md](../README.en.md); build and gate commands live in [BUILD.en.md](BUILD.en.md).

## 1. Principles

- **Foundation, not a style law**: `cino-ui` provides tokens, controls, dialogs, and window chrome. Consumer apps build their own screens, copy, and domain logic on top.
- **Two-way loop**: reusable components built in an app (UDM, Yeager, or future apps) are generalized and promoted back into `cino-ui` via `sync_vendor.py --promote`, rather than keeping silent downstream forks.
- **Simplicity and consistency**: two theme inputs only (`dark` and `accent`), default UI strings routed through `Lang.t(vi, en)`, no telemetry, and no ads.

## 2. Token model

`Theme` (`ui/theme.slint`) accepts exactly two inputs:

- `in-out property <bool> dark: true;`
- `in-out property <color> accent: #0a7aff;`

Every other color, radius, font size, and line-height factor is a derived `out property`. When a shared component needs a new color, add a derived `out property` to `ui/theme.slint` rather than adding a third input or hard-coding hex values inside components.

- **Curated accents (`Theme.accents`)**: `#0a7aff`, `#34c759`, `#ff9500`, `#ff375f`, `#af52de` (kept in step with `cino_ui::color::ACCENTS`).
- **Alpha-bearing tokens**: `label2` (`#ebebf5a6` dark / `#3c3c43c7` light), `sidebar-bg` (`#26262899` dark / `#f6f6f8cc` light), and `scrim` (`#00000080`). Changes to these three tokens require contrast verification (`tools/contrast.py`) and two-backend visual checks (`femtovg` and `software`).
- **Focus ring (`focus-ring` and `FocusRing`)**: `focus-ring` is `#ffffff` in dark mode and `#000000` in light mode to clear `3:1` against both accent fills and `window-bg`, `group`, `group-alt`. For lighter curated accents (`#34c759` and `#ff9500`) in dark mode, `FocusRing` adds a 2px `#000000` inner band. Focus rings appear only when `InputModality.keyboard` is active (via Tab) and hide on pointer interaction.

## 3. Type scale

`ui/index.slint` bundles two weights of **Be Vietnam Pro** (`BeVietnamPro-Regular.ttf` and `BeVietnamPro-SemiBold.ttf`, SIL OFL 1.1).

| Token | Value | Notes |
|---|---|---|
| `font` | `"Be Vietnam Pro"` | Set `default-font-family: Theme.font;` on `Window` |
| `fs-title` | `15px` | Dialog and section headings |
| `fs-body` | `13px` | Standard body copy |
| `fs-sub` | `11.5px` | Secondary / caption text (kept at `11.5px`) |
| `lh-title` / `lh-body` / `lh-sub` | `1.21` | Line-height factor derived from `usWinAscent` (`1526 / 1265 = 1.21`) so stacked Vietnamese diacritics stay inside the line box |

## 4. 24-unit icon grid

`ui/icons.slint` standardizes icons on a **24x24** grid with five exports: `Icons`, `Icon`, `IconData`, `IconPart`, and `IconPalette`.

- **Legacy single-color vector (`parts` empty, `uses-asset: false`)**: renders `stroke` (default `stroke-width: 1.4px`, round caps and joins) and optional `fill` tinted by `Icon.color`.
- **Multicolor layered (`parts` non-empty)**: paints each `IconPart` back to front (`fill` then `stroke`) using `IconPalette` inks (derived from `Theme.dark`, ignoring `Icon.color`).
- **PNG glyphs (`uses-asset: true`)**: loads images from `ui/glyphs/` (`image-fit: contain`), fading to `opacity: 0.45` when `enabled: false`. `udm-*` names stay until `0.3.0`.

## 5. Chrome rules

Frameless windows use `WindowShell`, `TitleBar`, `CaptionButton`, `ResizeEdge`, and `ResizeFrame` from `ui/chrome.slint`, paired with Rust helpers in `src/window.rs` (`winit` feature) and `src/windows.rs` (`windows` feature).

- **8px native region**: window corners are cut by a round-rect window region (`CreateRoundRectRgn` + `SetWindowRgn`), radius 8 DIP scaled by the window DPI. `WindowShell` draws the matching 8px arc (`border-radius: root.maximized ? 0px : Theme.r-window`) with `clip: true` so the close button hover state (`CaptionButton`) stays inside the arc. A maximized window gets no region (square against the screen edge, as Windows does). A small subclass rebuilds the region on size and DPI change.
- **Mica off (`DWMSBT_NONE`)**: `cino_ui::windows::apply_chrome` keeps `DWMWCP_ROUND` (so taskbar thumbnails stay properly shaped) and sets `DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_NONE`. A DWM backdrop material (Mica) would paint behind the corner cut, so it stays off. In addition, the default renderer in the `winit` feature set is `femtovg`, whereas `backdrop-blur` is Skia-only.
- **No DWM shadow by design**: a window with a region gets no DWM drop shadow. The 1px shell border (`Theme.separator`) carries the edge instead.
- **Aliased edge**: a GDI region is binary, so the cut edge steps about 1px. DWM rounding is anti-aliased, but DWM rounds nothing on hosts without hardware composition (VMs, basic display adapters), where the region is what rounds the corners.
- **Opaque shell background**: `WindowShell` paints `Theme.window-bg` opaque. Consumers must not rely on a transparent window background for corners; the region does the clipping.
- **GPU hosts**: the region takes precedence over DWM rounding on GPU hosts too, so the window looks the same everywhere. GPU/OpenGL host behavior is unmeasured.
- **Setup**: call `cino_ui::windows::select_backend()` before creating the first component (corner preference at HWND creation), then `apply_chrome_when_ready` after `show()` (and again after tray show). `apply_chrome` keeps working for direct calls after `show()`.
- **Title bar**: `TitleBar` uses `WindowMoveArea` across its full bounds for native dragging (including Snap Layouts), while child `CaptionButton` controls still receive clicks.

## 6. Motion routing

All `animate ... { duration: ...; }` blocks in `ui/` bind to `Motion` (`ui/motion.slint`) rather than hard-coding durations inside widgets:

| Property | Value when `reduced: false` | Value when `reduced: true` |
|---|---|---|
| `Motion.none` | `0ms` | `0ms` |
| `Motion.fast` | `90ms` | `0ms` |
| `Motion.base` | `160ms` | `0ms` |
| `Motion.slow` | `260ms` | `0ms` |

`Motion.reduced` is an `in-out property <bool>` (default `false`). When enabled (for OS reduced-motion preferences or `--freeze` in gallery probes), all animation durations drop to `0ms`. Content-driven timing (countdown ticks, progress values, loading dots) does not route through `Motion`.

## 7. Naming-freeze summary

Full details live in [naming-freeze.md](naming-freeze.md). Key rules for `0.2.0`:

- Library import key: `@cino-ui`.
- Kit globals keep their bare names: `Theme`, `Lang`, `Icons`, `Motion` (never aliased to `CinoTheme`).
- Tokens use canonical kebab-case (`window-bg`, `group`, `group-alt`, `label`, `label2`, and so on).
- Glyph names prefixed with `udm-*` remain until `0.3.0`.
- `KIT-VERSION` is a 5-line UTF-8 LF pin (`kit-version`, `commit`, `manifest-sha256`, `slint`, `edition`).

## 8. Integration convention

- In `build.rs`, map `"cino-ui"` to `ui/index.slint` using `with_library_paths(...)`.
- In the app's root `.slint` file:
  - Import from `"@cino-ui"`; never relative-import `"theme.slint"`, `"lang.slint"`, or `"widgets.slint"` (enforced by gate `G5`).
  - Re-export globals for Rust access: `export { Theme, Lang } from "@cino-ui";` (plus `InputModality` and `Motion` if driven from Rust).
  - Never redeclare `export global Theme` or kit components (enforced by gate `G2`).
  - Set `default-font-family: Theme.font;` on `Window`.
- Direct `.slint` compilation stays on **edition 1.18** by default; **edition 1.19** is an explicit opt-in via `.with_edition((1, 19))`.
