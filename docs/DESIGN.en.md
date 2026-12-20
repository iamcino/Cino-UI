# cino-ui Design Documentation

[Tiếng Việt](DESIGN.md) · **English**

> `Cargo.toml`: `cino-ui` `0.11.3` (`v0.11.3`). Slint `1.19.1` (`compat-1-2`). Windows 11 native.

This document explains the design decisions behind `cino-ui`: token model, type scale, icon grid, window chrome rules, motion routing, naming freeze, and integration conventions. Usage lives in [README.en.md](../README.en.md); build and gate commands live in [BUILD.en.md](BUILD.en.md).

## 1. Principles

- **Foundation, not a style law**: `cino-ui` provides tokens, controls, dialogs, and window chrome. Consumer apps build their own screens, copy, and domain logic on top.
- **Two-way loop**: reusable components built in an app (UDM, Yeager, or future apps) are generalized and promoted back into `cino-ui` via `sync_vendor.py --promote`, rather than keeping silent downstream forks.
- **Simplicity and consistency**: a small set of theme inputs (`family`, `dark`, `accent` and the glass inputs), default UI strings routed through `Lang.t(vi, en)`, no telemetry, and no ads.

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

Keep exactly two `Theme` inputs (`dark`, `accent`). Necessary foreground/edge variants remain derived outputs; proposed metric names above await review and are not current exports. Composite alpha tokens onto the actual surface before measuring. Record RGB, coordinates, theme, state, DPI and ratio from lossless screenshots. Token calculations supplement the shot. `tools/contrast.py` currently checks only selected pairs and permits 3:1 disabled text; its green result alone does not prove this 4.5:1 text contract. A small set of theme inputs (`family`, `dark`, `accent`, and the glass inputs): family (default 0 = Cinder), dark, accent, glass-opacity, glass-style, reduced-transparency, frosted. Every other color, radius, font size, and line-height factor is a derived `out property`. When a shared component needs a new color, add a derived `out property` to `ui/theme.slint` rather than adding a third input or hard-coding hex values inside components. Do not add inputs without owner sign-off.

Reuse keyboard-modality routing and `FocusRing`; reserve the ring envelope inside the viewport and outside clipping ancestors. Tab/Shift+Tab follows visual order; overlays never cover focus; dialogs return focus to their opener. Capture every control type, including green/orange accent focus cases, and operate the real entry point.

The 28-DIP floor chooses the conservative end of the research's 24-28 desktop range to prevent crowded popup/tray misclicks while keeping mouse-first UI compact. A 16/24-unit icon may sit inside the larger hit region. Win32 converts DIP at the current monitor DPI; screenshot pixel counts are divided by scale and live edge clicks verify invisible hit bounds.

Use tabular digits for speed, size, remaining time and counters. Verify equal advances in the bundled font/render path; if unavailable, a verified numeric fallback requires kit-owner review. Reserve stable numeric columns and replay 111/888 and maximum-width values. This is a typography requirement, not a newly exported tabular API.

Normal/hover/pressed/selected/disabled states use semantic tokens, remain distinguishable in both themes and keep identical layout bounds. Preserve the ordered colored pack and genuine standard assets; documented inline utility marks do not replace pack icons. At minimum supported size/text scale, labels wrap or disclose full values, never silently clip. Collections wrap or use operable +n; excess secondary actions use overflow and each actionable surface retains one primary action. Verify both languages and long filenames/paths.

`Theme` (`ui/theme.slint`) accepts these inputs:

- `in-out property <int> family: 0;` (index into `Theme.families`, default `0` = Cinder)
- `in-out property <bool> dark: true;`
- `in-out property <color> accent: #0a7aff;`
- `in-out property <float> glass-opacity: 0.45;` (Liquid Glass, 0 to 1)
- `in-out property <int> glass-style: 0;` (Regular/Clear/Crystal)
- `in-out property <bool> reduced-transparency: false;`
- `in-out property <bool> frosted: false;`
- `in-out property <bool> high-contrast: false;` and `in-out property <ContrastColors> contrast-colors;` (Windows contrast themes)
- `in-out property <float> text-scale: 1.0;` (Windows text size, 1.0 to 2.25)

Every other color, radius, font size, and line-height factor is a derived `out property`. When a shared component needs a new color, add a derived `out property` to `ui/theme.slint` rather than adding a third input or hard-coding hex values inside components. Do not add inputs without owner sign-off.

- **Curated accents (`Theme.accents`)**: `#0a7aff`, `#34c759`, `#ff9500`, `#ff375f`, `#af52de` (kept in step with `cino_ui::color::ACCENTS`).
- **Alpha-bearing tokens**: `label2`, `label3`, `separator`, `sidebar-sel`, `sidebar-hover`, `scrim` and `shadow` carry alpha in Cinder; every Liquid Glass surface has alpha. Changes to these tokens require contrast verification and captures on both femtovg and Skia.
- **Focus ring (`focus-ring` and `FocusRing`)**: `focus-ring` is `#ffffff` in dark mode and `#000000` in light mode to clear `3:1` against both accent fills and `window-bg`, `group`, `group-alt`. For lighter curated accents (`#34c759` and `#ff9500`) in dark mode, `FocusRing` adds a 2px `#000000` inner band. Focus rings appear only when `InputModality.keyboard` is active (via Tab) and hide on pointer interaction.

### Theme families

Two core themes (`Theme.family`): **Cinder** (`0`, default) uses opaque Windows 11-style surfaces; **Liquid Glass** (`1`) uses translucent surfaces with `backdrop-blur`, Fresnel rim (`glass-border`), and larger corner radii. Three glass presets (`glass-style`): Regular, Clear, Crystal (names follow `Lang`; Vietnamese Thường, Trong, Pha lê). Adjust opacity via `glass-opacity` (default 0.45; picking a preset resets it to `glass-style-opacity`: 0.45, 0.20, 0.05). When `reduced-transparency` is on, blur is removed and solid backgrounds are used. `frosted` makes glass less transparent. `glass-popup` provides a minimum opaque floor for popups so text is readable. See [liquid-glass.md](liquid-glass.md).

## 3. Type scale

`ui/index.slint` bundles four weights of **Inter** (`Inter-Regular.ttf` 400, `Inter-Medium.ttf` 500, `Inter-SemiBold.ttf` 600, `Inter-Bold.ttf` 700; SIL OFL 1.1), subset to Latin and Vietnamese (about 89 KB per file). Inter has tabular figures and stays crisp at small sizes on Windows; stacked Vietnamese diacritics stay inside the line box.

| Token | Value | Fluent 2 step | Used for |
|---|---|---|---|
| `font` | `"Inter"` (input) | | Interface font family; set `default-font-family: Theme.font;` on the `Window` |
| `fs-title-large` | `40px` | Title Large | Welcome screens, very large figures |
| `fs-display` | `28px` (was 26) | Title | Large figures (`StatTile`), primary status headings |
| `fs-subtitle` | `20px` | Subtitle | Large section headings |
| `fs-page` | `20px` (was 22) | Subtitle | Page titles |
| `fs-title` | `18px` | Body Large | Title bar titles, dialog titles |
| `fs-body` | `14px` | Body | Body text, row titles |
| `fs-heading` | `14px` (was 13) | Body Strong (600) | Group headings (`GroupBox`) |
| `fs-sub` | `12px` (was 12.5) | Caption | Row subtitles, descriptions |
| `fs-caption` | `12px` | Caption | Labels (`Badge`), captions. Nothing below 12px |
| `lh-title` / `lh-body` / `lh-sub` | `1.25` / `1.3` / `1.36` | | Inter's line box is (1984 + 494) / 2048 = 1.21em; `lh-sub` is taller so wrapped subtitles keep their tone marks. Be Vietnam Pro adds `0.08` |

Every size is multiplied by `text-scale` (the Windows text size) and by the family's correction, so 14px of any family looks as large as Inter's 14px (lowercase height against Inter's 0.546 em): IBM Plex Sans 1.05, Lexend 1.04, Be Vietnam Pro and Geist 1.03, Noto Sans 1.02; Inter, Segoe UI Variable and unknown families stay as they are.

**Optional font packs** (from 0.11). Five packs in `ui/fonts`, each four weights cut to Latin and Vietnamese like Inter. An app embeds only the packs it imports, so an unused pack adds nothing to the exe:

| Pack | Import | Size | Suits |
|---|---|---|---|
| Be Vietnam Pro | `import { BeVietnamPro } from "@cino-ui-fonts/be-vietnam-pro.slint";` | 300 KB | Headings and branding, designed in Vietnam |
| IBM Plex Sans | `import { IbmPlexSans } from "@cino-ui-fonts/ibm-plex-sans.slint";` | 364 KB | Technical tools, clear I l 1 |
| Noto Sans | `import { NotoSans } from "@cino-ui-fonts/noto-sans.slint";` | 316 KB | Neutral, tone marks stay inside the line |
| Lexend | `import { Lexend } from "@cino-ui-fonts/lexend.slint";` | 224 KB | Accessibility: wide, easy-reading letters |
| Geist | `import { Geist } from "@cino-ui-fonts/geist.slint";` | 236 KB | The modern developer-tool look |
| Segoe UI Variable | no import | 0 KB | Set `Theme.font = "Segoe UI Variable Text"` to match Windows 11 system apps |

Then set `Theme.font = BeVietnamPro.family;` (or from Rust). `AppearanceGroup.fonts: ["Inter", BeVietnamPro.family]` adds a Font choice for the user, each name shown in its own font; `bootstrap!` saves the choice. `tools/font_pack.py` rebuilds a pack from the Google Fonts source files.

Weights: 400 for body, 500 for values, 600 for headings and buttons, 700 for page titles. Spacing follows a 4px grid (`sp-1` 4 to `sp-8` 32); `Page` caps its column at `content-max` 760px and centers it in wider windows.

## 4. 24-unit icon grid, pack primary

`ui/icons.slint` standardizes icons on a **24x24** grid with five exports: `Cino`, `Icon`, `IconData`, `IconPart`, and `IconPalette`.

- **One-colour interface icons (`Fluent`, from 0.11)**: navigation, buttons and controls use the `Fluent` global (Fluent UI System Icons, MIT): one filled path on a 20-unit grid, tinted by `Icon.color`, Regular and `-filled`. A selected entry switches to its Filled twin instead of recolouring art. The colour pack below is now for category tiles (download groups, file kinds).

- **Color pack (`uses-asset: true`)**: the primary language. 96px PNGs in `ui/glyphs/`, extracted from genuine Fluent geometry at the pinned revision (sources and sha256 in `ui/glyphs/sources/FLUENT-PROVENANCE.md`) with the two-ink glass gradient per hue; `Icon` paints them as is, `Icon.color` never tints. A selected pack icon keeps its colors; selection reads from the row background and bold label, never from recoloring the art. Kit surfaces (sidebar, toolbar-class controls, dialogs where pack fits) consume pack entries.
- **Stroke vectors (`parts` empty, `uses-asset: false`)**: only the inline utility set remains - small inline marks (check, chevrons, plus/minus, close) rendering `stroke` (default `stroke-width: 1.4px`, round caps and joins) and optional `fill` tinted by `Icon.color`. No surface mixes both languages for the same role.
- **Multicolor layered (`parts` non-empty)**: paints each `IconPart` back to front (`fill` then `stroke`) using `IconPalette` inks (derived from `Theme.dark`, ignoring `Icon.color`).
- **Adding a pack icon**: pin the Fluent source (revision + sha256), render the 96px PNG through the pack pipeline, register the asset entry, add a gallery cell. Pack icons fade to `opacity: 0.45` when `enabled: false`, like the older assets.

## 5. Chrome rules

Frameless windows use `WindowShell`, `TitleBar`, `CaptionButton`, `ResizeEdge`, and `ResizeFrame` from `ui/chrome.slint`, paired with Rust helpers in `src/window.rs` (`winit` feature) and `src/windows.rs` (`windows` feature).

- **8px native region**: window corners are cut by a round-rect window region (`CreateRoundRectRgn` + `SetWindowRgn`), radius 8 DIP scaled by the window DPI. `WindowShell` draws the matching 8px arc (`border-radius: root.maximized ? 0px : Theme.r-window`) with `clip: true` so the close button hover state (`CaptionButton`) stays inside the arc. A maximized window gets no region (square against the screen edge, as Windows does). A small subclass rebuilds the region on size and DPI change.
- **Mica off (`DWMSBT_NONE`)**: `cino_ui::windows::apply_chrome` keeps `DWMWCP_ROUND` (so taskbar thumbnails stay properly shaped) and sets `DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_NONE`. A DWM backdrop material (Mica) would paint behind the corner cut, so it stays off. `backdrop-blur` remains Skia-only.
- **Renderer is the consumer's choice**: the `winit` feature pulls no renderer. The app picks one of the kit's two passthrough features: `renderer-femtovg` (`slint/renderer-femtovg`) or `renderer-software` (`slint/renderer-software`). The spike measured the `femtovg` gallery at 12.52 MB with the software build 5.3% lighter (variants A/B in section 9: 20.17 MB vs 19.10 MB on this tree). This repo's gallery keeps `femtovg` rendering by enabling the kit's `renderer-femtovg` feature.
- **Corner chrome is renderer-independent**: the corner cut is an OS-level window region (`CreateRoundRectRgn` + `SetWindowRgn`), identical under `femtovg` and `software`. Confirmed on a real desktop host (reference PC, DWM composition on, basic display with no 3D): dark and light legs both 15/15 with 4/4 corner tables on all 8 captures.
- **Corner mode (`FrameConfig.corners`, a `CornerMode`)**: `Classic` (default) keeps the region contract below. `Smooth` installs no region and lets DWM round the corners (`DWMWCP_ROUND`): anti-aliased edges, plus the Windows 11 system shadow and border; on hosts without a hardware GPU (VMs, basic display drivers) or on Windows 10 the corners stay square. `Auto` decides once per window when the frame is applied: `Smooth` when DWM accepts the corner attribute (Windows 11 only) and the primary display adapter is a PCI device from a real vendor (not Microsoft `1414`, VMware `15AD`, VirtualBox `80EE`, Parallels `1AB8`, QEMU `1234`, virtio `1AF4`, or an indirect display such as RDP); otherwise `Classic`. Apps that want smooth corners should use `Auto`.
- **No DWM shadow by design** (default, with the region): a window with a region gets no DWM drop shadow. The 1px shell border (`Theme.separator`) carries the edge instead.
- **Aliased edge**: a GDI region is binary, so the cut edge steps about 1px. DWM rounding is anti-aliased, but DWM rounds nothing on hosts without hardware composition (VMs, basic display adapters), where the region is what rounds the corners.
- **Opaque shell background**: `WindowShell` paints `Theme.window-bg` opaque. Consumers must not rely on a transparent window background for corners; the region does the clipping.
- **GPU hosts**: the region is built from the visible bounds (`DWMWA_EXTENDED_FRAME_BOUNDS`, falling back to `GetWindowRect` when DWM has no data), so the arc always matches the visible corners even when DWM pads `GetWindowRect` with invisible borders. `apply_chrome_when_ready` retries on a bounded schedule after the first frame so a slow HWND never leaves the window regionless. A missing region plus no DWM rounding (seen on the field host) leaves only the scene's own rounding with the sidebar bleeding past the arc - exactly defect D1, fixed at the root.
- **Kit-defined window program (0.4.0, based on Yeager)**: no native Windows-drawn frame. `windows::apply_frame_when_ready` / `windows::apply_window_frame` retains `WS_OVERLAPPEDWINDOW`, reclaims both `WM_NCCALCSIZE` forms so the full window is client area, and returns real native `WM_NCHITTEST` codes (caption `2`, minimize `8`, maximize `9`, close `20`, client/exclusion `1`, edges `10`/`11`/`12`/`15`, corners `13`/`14`/`16`/`17`). This keeps **Snap** and **Snap Layouts** over the maximize button native. `FrameConfig` accepts `radius` (`8` DIP from `Theme.r-window`, `4` DIP from `Theme.r-window-small`, or custom), `caption_height`, `button_width`, `minimize`/`maximize`/`resizable` flags, and `exclusions` (logical pixels) for interactive title-bar regions.
- **`WindowFrame` state and `bind_frame`**: `windows::bind_frame` installs the native frame and feeds `FrameVisualState` (`native`, `active`, `maximized`, `hover_hit`, `pressed_hit`, `smooth`) into Slint's `WindowFrame`, keeping caption hover, unfocused title color, and corner radius driven by one source of truth.
- **Custom tray kept**: `cino_ui::tray::TrayArt` parses `tray.bin` and recolors the rim and logo in the accent; `Frame::render_on(look, Taskbar::Light)` swaps in a light tile and a dark ombre tip on a light taskbar (read with `windows::taskbar_prefers_light()`, which can differ from the app mode); `windows::tray_icon_size()` and `windows::set_menu_theme()` handle DPI sizing and dark/light tray menu theming.
- **Setup**: call `cino_ui::windows::select_backend()` before creating the first component, then `apply_frame_when_ready` or `bind_frame` after `show()` (keep the returned timer alive for the window lifetime). Existing callers can continue using `apply_chrome_when_ready` or `apply_chrome` after `show()`.
- **Title bar**: when `WindowFrame.native` is false, `TitleBar` uses `WindowMoveArea`; when `WindowFrame.native` is true, `WM_NCHITTEST` handles native dragging and caption buttons.
- **Caption strip**: the titlebar row holds the full app/window name centered plus the caption buttons only; menu, brand, and other interactive regions sit below the strip, never inside it.
- **App icon in the title row (from 0.11)**: `TitleBar.icon` puts the 16px app icon before a left-aligned title, as in Windows 11. The row still holds only text and the icon; the back button, search field and commands go in a `PageHeader` below the strip. Layouts and the ten rules: [layouts.en.md](layouts.en.md).
- **Unified title row (opt-in, current macOS style)**: `TitleBar` takes `title-alignment: left`, `title-inset`, `title-size` and `title-weight` so the page title sits left above the content column, and `WindowFrame.button-height` gives 36px caption buttons in a 52px row. The sidebar may run to the top edge, but the part inside the caption strip is drag surface only: every clickable entry starts below `caption-height`. Caption buttons stay standard Windows (minimize, maximize with Snap Layouts, close in `#c42b1c`), on the right. `FrameConfig.button_height` (default `0` = full `caption_height`) matches it natively: below the buttons the strip still drags (`2`), so a miss under the close glyph never closes the window.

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
- Kit globals keep their bare names: `Theme`, `Lang`, `Cino`, `Fluent`, `Motion` (never aliased to `CinoTheme`).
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
