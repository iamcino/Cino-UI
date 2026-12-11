# cino-ui Design Documentation

[Tiếng Việt](DESIGN.md) · **English**

> `Cargo.toml`: `cino-ui` `0.4.0` (`v0.4.0`). Slint `1.19.1` (`compat-1-2`). Windows 11 native.

This document explains the design decisions behind `cino-ui`: token model, type scale, icon grid, window chrome rules, motion routing, naming freeze, and integration conventions. Usage lives in [README.en.md](../README.en.md); build and gate commands live in [BUILD.en.md](BUILD.en.md).

## 1. Principles

- **Foundation, not a style law**: `cino-ui` provides tokens, controls, dialogs, and window chrome. Consumer apps build their own screens, copy, and domain logic on top.
- **Two-way loop**: reusable components built in an app (UDM, Yeager, or future apps) are generalized and promoted back into `cino-ui` via `sync_vendor.py --promote`, rather than keeping silent downstream forks.
- **Simplicity and consistency**: two theme inputs only (`dark` and `accent`), default UI strings routed through `Lang.t(vi, en)`, no telemetry, and no ads.

## 2. Token model

### Compact native surfaces - proposed contract

Design proposal pending kit-owner review, citing `ui_ux_discipline` v1: UX-CONTRAST-01, UX-FOCUS-01, UX-TARGET-01, UX-NUM-01, UX-STATE-01, UX-SPACE-01 and UX-ICON-01. These are acceptance criteria, not a claim that new tokens are implemented.

| Role | Token or proposed metric | Acceptance |
|---|---|---|
| Primary/secondary text | `label` / `label2` on `window-bg`, `group`, `group-alt`, composited `sidebar-bg` | >=4.5:1 on rendered screenshots in each theme/state, including disabled text under the house rule |
| Primary-button text | `on-accent` on actual accent fill | >=4.5:1 for every allowed accent; derive a readable foreground/fill pair where white fails |
| Meaningful icon / essential control edge | Semantic ink on adjacent surface | >=3:1; decorative separators do not substitute for control edges |
| Keyboard focus | Existing `focus-ring` and `FocusRing` bands | >=3:1 against inner fill and outside surface, visible and unobscured |
| Minimum hit region | Proposed derived `hit-target-min = 28px` | >=28x28 logical px (DIP), measured as hit bounds, not artwork |
| Target gap | Proposed derived `target-gap-min = 8px` | >=8 DIP clear between separate hit rectangles; move excess actions to overflow |
| Spacing scale | Proposed derived `space-unit = 4px`, `space-group = 8px` | Use 4/8 multiples, section gaps larger than within-group gaps |

Keep exactly two `Theme` inputs (`dark`, `accent`). Necessary foreground/edge variants remain derived outputs; proposed metric names above await review and are not current exports. Composite alpha tokens onto the actual surface before measuring. Record RGB, coordinates, theme, state, DPI and ratio from lossless screenshots. Token calculations supplement the shot. `tools/contrast.py` currently checks only selected pairs and permits 3:1 disabled text; its green result alone does not prove this 4.5:1 text contract.

Reuse keyboard-modality routing and `FocusRing`; reserve the ring envelope inside the viewport and outside clipping ancestors. Tab/Shift+Tab follows visual order; overlays never cover focus; dialogs return focus to their opener. Capture every control type, including green/orange accent focus cases, and operate the real entry point.

The 28-DIP floor chooses the conservative end of the research's 24-28 desktop range to prevent crowded popup/tray misclicks while keeping mouse-first UI compact. A 16/24-unit icon may sit inside the larger hit region. Win32 converts DIP at the current monitor DPI; screenshot pixel counts are divided by scale and live edge clicks verify invisible hit bounds.

Use tabular digits for speed, size, remaining time and counters. Verify equal advances in the bundled font/render path; if unavailable, a verified numeric fallback requires kit-owner review. Reserve stable numeric columns and replay 111/888 and maximum-width values. This is a typography requirement, not a newly exported tabular API.

Normal/hover/pressed/selected/disabled states use semantic tokens, remain distinguishable in both themes and keep identical layout bounds. Preserve the ordered colored pack and genuine standard assets; documented inline utility marks do not replace pack icons. At minimum supported size/text scale, labels wrap or disclose full values, never silently clip. Collections wrap or use operable +n; excess secondary actions use overflow and each actionable surface retains one primary action. Verify both languages and long filenames/paths.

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

## 4. 24-unit icon grid, pack primary

`ui/icons.slint` standardizes icons on a **24x24** grid with five exports: `Icons`, `Icon`, `IconData`, `IconPart`, and `IconPalette`.

- **Color pack (`uses-asset: true`)**: the primary language. 96px PNGs in `ui/glyphs/`, extracted from genuine Fluent geometry at the pinned revision (sources and sha256 in `ui/glyphs/sources/FLUENT-PROVENANCE.md`) with the two-ink glass gradient per hue; `Icon` paints them as is, `Icon.color` never tints. A selected pack icon keeps its colors; selection reads from the row background and bold label, never from recoloring the art. Kit surfaces (sidebar, toolbar-class controls, dialogs where pack fits) consume pack entries.
- **Stroke vectors (`parts` empty, `uses-asset: false`)**: only the inline utility set remains - small inline marks (check, chevrons, plus/minus, close) rendering `stroke` (default `stroke-width: 1.4px`, round caps and joins) and optional `fill` tinted by `Icon.color`. No surface mixes both languages for the same role.
- **Multicolor layered (`parts` non-empty)**: paints each `IconPart` back to front (`fill` then `stroke`) using `IconPalette` inks (derived from `Theme.dark`, ignoring `Icon.color`).
- **Adding a pack icon**: pin the Fluent source (revision + sha256), render the 96px PNG through the pack pipeline, register the asset entry, add a gallery cell. Pack icons fade to `opacity: 0.45` when `enabled: false`, like the older assets.

## 5. Chrome rules

Frameless windows use `WindowShell`, `TitleBar`, `CaptionButton`, `ResizeEdge`, and `ResizeFrame` from `ui/chrome.slint`, paired with Rust helpers in `src/window.rs` (`winit` feature) and `src/windows.rs` (`windows` feature).

- **8px native region**: window corners are cut by a round-rect window region (`CreateRoundRectRgn` + `SetWindowRgn`), radius 8 DIP scaled by the window DPI. `WindowShell` draws the matching 8px arc (`border-radius: root.maximized ? 0px : Theme.r-window`) with `clip: true` so the close button hover state (`CaptionButton`) stays inside the arc. A maximized window gets no region (square against the screen edge, as Windows does). A small subclass rebuilds the region on size and DPI change.
- **Mica off (`DWMSBT_NONE`)**: `cino_ui::windows::apply_chrome` keeps `DWMWCP_ROUND` (so taskbar thumbnails stay properly shaped) and sets `DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_NONE`. A DWM backdrop material (Mica) would paint behind the corner cut, so it stays off. `backdrop-blur` remains Skia-only.
- **Renderer is the consumer's choice**: the `winit` feature pulls no renderer. The app picks one of the kit's two passthrough features: `renderer-femtovg` (`slint/renderer-femtovg`) or `renderer-software` (`slint/renderer-software`). The spike measured the `femtovg` gallery at 12.52 MB with the software build 5.3% lighter (variants A/B in section 9: 20.17 MB vs 19.10 MB on this tree). This repo's gallery keeps `femtovg` rendering by enabling the kit's `renderer-femtovg` feature.
- **Corner chrome is renderer-independent**: the corner cut is an OS-level window region (`CreateRoundRectRgn` + `SetWindowRgn`), identical under `femtovg` and `software`. Confirmed on a real desktop host (Viktor-PC, DWM composition on, basic display with no 3D): dark and light legs both 15/15 with 4/4 corner tables on all 8 captures.
- **No DWM shadow by design**: a window with a region gets no DWM drop shadow. The 1px shell border (`Theme.separator`) carries the edge instead.
- **Aliased edge**: a GDI region is binary, so the cut edge steps about 1px. DWM rounding is anti-aliased, but DWM rounds nothing on hosts without hardware composition (VMs, basic display adapters), where the region is what rounds the corners.
- **Opaque shell background**: `WindowShell` paints `Theme.window-bg` opaque. Consumers must not rely on a transparent window background for corners; the region does the clipping.
- **GPU hosts**: the region is built from the visible bounds (`DWMWA_EXTENDED_FRAME_BOUNDS`, falling back to `GetWindowRect` when DWM has no data), so the arc always matches the visible corners even when DWM pads `GetWindowRect` with invisible borders. `apply_chrome_when_ready` retries on a bounded schedule after the first frame so a slow HWND never leaves the window regionless. A missing region plus no DWM rounding (seen on the field host) leaves only the scene's own rounding with the sidebar bleeding past the arc - exactly defect D1, fixed at the root.
- **Kit-defined window program (0.4.0, based on Yeager)**: no native Windows-drawn frame. `windows::apply_frame_when_ready` / `windows::apply_window_frame` retains `WS_OVERLAPPEDWINDOW`, reclaims both `WM_NCCALCSIZE` forms so the full window is client area, and returns real native `WM_NCHITTEST` codes (caption `2`, minimize `8`, maximize `9`, close `20`, client/exclusion `1`, edges `10`/`11`/`12`/`15`, corners `13`/`14`/`16`/`17`). This keeps **Snap** and **Snap Layouts** over the maximize button native. `FrameConfig` accepts `radius` (`8` DIP from `Theme.r-window`, `4` DIP from `Theme.r-window-small`, or custom), `caption_height`, `button_width`, `minimize`/`maximize`/`resizable` flags, and `exclusions` (logical pixels) for interactive title-bar regions.
- **`WindowFrame` state and `bind_frame`**: `windows::bind_frame` installs the native frame and feeds `FrameVisualState` (`native`, `active`, `maximized`, `hover_hit`, `pressed_hit`) into Slint's `WindowFrame`, keeping caption hover, unfocused title color, and corner radius driven by one source of truth.
- **Custom tray kept**: `cino_ui::tray::TrayArt` parses `tray.bin` and recolors the rim and logo in the accent; `windows::tray_icon_size()` and `windows::set_menu_theme()` handle DPI sizing and dark/light tray menu theming.
- **Setup**: call `cino_ui::windows::select_backend()` before creating the first component, then `apply_frame_when_ready` or `bind_frame` after `show()` (keep the returned timer alive for the window lifetime). Existing callers can continue using `apply_chrome_when_ready` or `apply_chrome` after `show()`.
- **Title bar**: when `WindowFrame.native` is false, `TitleBar` uses `WindowMoveArea`; when `WindowFrame.native` is true, `WM_NCHITTEST` handles native dragging and caption buttons.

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
- The `udm-*` rename to canonical names arrived early from `0.3.0`, with no aliases kept: `settings`, `info-filled`, `check-circle`, `sync`, `chevron-right-filled`, `add-circle`, plus `lists`, `dialogs`, `shapes`, `theme`. Apps update on their own lanes.
- `KIT-VERSION` is a 5-line UTF-8 LF pin (`kit-version`, `commit`, `manifest-sha256`, `slint`, `edition`).

## 8. Integration convention

- In `build.rs`, map `"cino-ui"` to `ui/index.slint` using `with_library_paths(...)`.
- In the app's root `.slint` file:
  - Import from `"@cino-ui"`; never relative-import `"theme.slint"`, `"lang.slint"`, or `"widgets.slint"` (enforced by gate `G5`).
  - Re-export globals for Rust access: `export { Theme, Lang } from "@cino-ui";` (plus `InputModality` and `Motion` if driven from Rust).
  - Never redeclare `export global Theme` or kit components (enforced by gate `G2`).
  - Set `default-font-family: Theme.font;` on `Window`.
- Direct `.slint` compilation stays on **edition 1.18** by default; **edition 1.19** is an explicit opt-in via `.with_edition((1, 19))`.

## 9. Recommended release profile (smaller binaries)

The workspace-root `Cargo.toml` keeps a size-first release profile, measured 2026-12-09 on the gallery:

```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
strip = true
```

Profiles only take effect at a workspace root, so this block binds the gallery build here and is the recommendation for consumer apps (UDM / Yeager / EasyKey-settings): copy it into the app workspace root. `panic = "abort"` is deliberately not set: that is a semantic choice for each app (no unwinding, `catch_unwind` stops working, a poisoned `Mutex` kills the process instead of staying recoverable).

| Variant | exe | vs A | build | run/render |
|---|---|---|---|---|
| A baseline (as-is) | 20.17 MB | - | 227 s | PASS dark+light |
| B software renderer | 19.10 MB | -5.3% | 164 s | PASS dark+light |
| C size profile, femtovg | 9.80 MB | -51.4% | 190 s | PASS dark+light |
| D B+C combined | 9.28 MB | -54.0% | 202 s | PASS dark+light |

Trade-offs:

- Build time grows: `lto = true` and `codegen-units = 1` lengthen linking on bigger trees (single cold runs here: C 190 s vs A 227 s; larger app trees pay more).
- `opt-level = "z"` trades speed for size in code that is rarely hot in a settings window.
- Keeping `panic` unwinding means no semantic change. Keep an unstripped copy at release time, or crash backtraces lose symbols.
- Do not take B for size alone (about 1 MB saved). Take B only for robustness (no OpenGL driver dependency) or when hitting GPU driver issues; all rasterization moves to the CPU, so scrolling and animation cost CPU time and battery.
