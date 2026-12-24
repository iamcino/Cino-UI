# Liquid Glass

[Tiếng Việt](liquid-glass.md) · **English**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/glass-dark-en.webp">
  <img src="images/glass-light-en.webp" alt="An app in Liquid Glass">
</picture>

This guide covers enabling and using **Liquid Glass** (`Theme.family == 1`) in `cino-ui`.

`Cinder` remains at index `0` (default) and does not change existing applications' appearance.

## 1. `Cargo.toml` Configuration (FemtoVG vs Skia)

On Windows 11, the desktop blur behind the window (`BackdropMode::ClearGlass`) is provided by **Windows DWM** and works on **both `renderer-femtovg` and `renderer-skia`**:

| Renderer | `.exe` Size | Desktop Blur (DWM `ClearGlass`) | In-App Blur (`backdrop-blur`) | Use When |
|---|---|---|---|---|
| `renderer-femtovg` | Lighter (Yeager / UDM default) | Yes - see-through & smooth drag | No (Slint ignores `backdrop-blur`; cards keep glass tint, 135° Fresnel rim, sheen & readable floor) | Binary size matters most |
| `renderer-skia` | Significantly heavier | Yes | Yes, `GroupBox` and `Dialog` blur the Slint elements behind them | Gallery or apps needing full internal blur |

If your app already uses `renderer-femtovg` (like Yeager, UDM), you do **not need** to enable `renderer-skia`. For full `backdrop-blur`, add `renderer-skia` and run with `SLINT_BACKEND=winit-skia`:

```toml
[dependencies]
slint = { version = "1.19.1", default-features = false, features = [
    "std",
    "backend-default",
    "renderer-femtovg",
    "renderer-skia",
    "renderer-software",
    "accessibility",
    "compat-1-2",
] }
cino-ui = { version = "0.16.1", features = ["windows", "renderer-femtovg", "renderer-skia"] }
```

> The CPU optical module `cino_ui::glass` (for lens showcase scenes) is behind the opt-in `glass-optics` feature and won't bloat your binary if unused.

When running with Skia:

```powershell
$env:SLINT_BACKEND = "winit-skia"
cargo run -p cino-ui-gallery
```

## 2. Enable in Slint (`Theme` & `AppearanceGroup`)

`Theme` provides two entries in `Theme.families`: `["Cinder", "Liquid Glass"]`:

- `Theme.family`: `0` = `Cinder`, `1` = `Liquid Glass`.
- `Theme.glass`: derived attribute (`family == 1`), enables glass surfaces, 135° Fresnel reflection rims (`Theme.glass-border`), light-surface touch shadow rims (`Theme.glass-ambient-ring`), larger glass corners, a translucent sidebar with a `Theme.sidebar-edge` line on its right edge, and **transparent lens knob effect when pressing/dragging** on `Switch` and `Slider`.
- `Theme.glass-style`: three Apple-standard material presets (`Theme.glass-styles`, named through `Lang`: "Regular", "Clear", "Crystal" / Vietnamese "Thường", "Trong", "Pha lê"):
  - `0` (`Regular`): thicker blur (`8px` / `14px`), default opacity `0.45`, text stays readable on complex backgrounds.
  - `1` (`Clear`): medium blur (`5px` / `10px`), default opacity `0.20`, balanced clarity for desktop/images.
  - `2` (`Crystal`): minimal blur (`2px` / `6px`), default opacity `0.05`, sharp bright edges like crystal.
- `Theme.glass-opacity`: glass transparency factor (`0.0` = maximum transparency, `1.0` = heavy frost), can be adjusted manually after selecting a preset. Initial value is `0.45` (the Regular preset); when the user selects a style in AppearanceGroup, it changes to that preset's value (0.45 for Regular, 0.20 for Clear, 0.05 for Crystal), also readable as the `Theme.glass-style-opacity` token.
- `Theme.glass-icon-style`: how icons are drawn on glass (`Theme.glass-icon-styles`, named through `Lang`: "Line", "Clear", "Color" / Vietnamese "Nét", "Trong", "Màu"). `0` line icons with no tile, `1` (default) icons on a frosted glass tile, `2` colour glyphs on a glass tile. Cinder is unaffected.
- `Theme.reduced-transparency`: set via `cino_ui::windows::should_reduce_transparency()`; when on, blur is removed and solid backgrounds with sufficient contrast are used.

`AppearanceGroup` includes **Theme**, **Glass Style**, **Icon Style** and a **Glass Opacity** slider (only visible when `Liquid Glass` is selected). When the app hands the kit the system's mode (`bootstrap!` does so on Windows), the Colour mode row offers Auto, Light and Dark. Otherwise, in Liquid Glass the Dark mode row uses `ThemeSwitch` (a sun/moon switch) instead of `Switch`:

```slint
import { Theme, AppearanceGroup } from "@cino-ui";
export { Theme } from "@cino-ui";

AppearanceGroup {
    family-changed(i) => { root.set-family(i); }
    glass-style-changed(i) => { root.set-glass-style(i); }
    glass-icon-style-changed(i) => { root.set-glass-icon-style(i); }
    glass-opacity-changed(v) => { root.set-glass-opacity(v); }
    dark-changed(on) => { root.set-dark(on); }
    accent-picked(c) => { root.set-accent(c); }
    language-changed(en) => { root.set-language(en); }
}
```

### Using `GlassSurface` for custom cards

For glass cards outside `GroupBox`, use the `GlassSurface` component:

```slint
import { GlassSurface } from "@cino-ui";

GlassSurface {
    blur: Theme.glass-blur; /* use Theme.glass-blur-heavy for popups/overlays */
    elevated: true;         /* for larger shadows */
    // content inside
}
```

`GroupBox`, `StatTile` and `SummaryCard` are all built on `GlassSurface`, so a card nested in a card keeps its rim and, on light glass, its ambient ring. `GlassSurface` takes `fill` (default `Theme.group`), `radius`, `blur` and `elevated`; in Cinder it is an ordinary solid card.

### One layout shared with Cinder

Liquid Glass and Cinder use the same layout, so switching theme never moves things around:

- **Sidebar**: a flat full-height pane painted up to the window's top edge (through `AppLayout.sidebar-width`). Liquid Glass uses the translucent `Theme.sidebar-bg` (the desktop blur comes from DWM) and adds the 1px `Theme.sidebar-edge` line; Cinder keeps that line transparent. The sidebar has no in-app `backdrop-blur`, so it looks the same on Skia and FemtoVG.
- **Selected sidebar entry**: a rectangle with `Theme.r-control` corners in both themes. Liquid Glass adds the glass sheen (`glass-pill-sheen`) and a 1px inner rim.
- **Sidebar icons** sit in a fixed 22px slot, so labels line up whether the icon is a 22px glass tile or an 18px line icon.
- Buttons, `Segmented` and `Badge` stay pill-shaped in Liquid Glass: that is the glass look and does not move anything.

### Data display

`MiniBarChart`, `RingProgress` and the glass bead on `ProgressBar` take their colours from tokens, with no hard-coded values: `Theme.chart-track` (column track), `Theme.chart-bar` (plain bars; `highlight` bars use the accent), `Theme.bead-highlight` and `Theme.bead-rim` (the bead's highlight and rim). Set `glass-droplet: false` to drop the bead.

Screen readers read `MiniBarChart` as a list: `title` names the chart and each bar reads its label and value. Pass `value-texts` to read real figures instead of percentages:

```slint
MiniBarChart {
    title: Lang.t("Lưu lượng 7 ngày", "Traffic, last 7 days");
    bars: root.week-bars;            // [BarDatum]
    value-texts: root.week-labels;   // e.g. ["1.2 GB", "800 MB", ...]
}
```

## 3. Transparent Window Frame on Windows 11 (`src/windows.rs`)

To get a truly transparent window showing the desktop behind without Acrylic's gray overlay, configure `FrameConfig` with `CornerMode::Auto` (or `Smooth`) and `BackdropMode::ClearGlass`:

```rust
#[cfg(windows)]
fn apply_frame(ui: &MainWindow, start_glass: bool) -> slint::Timer {
    let reduce = cino_ui::windows::should_reduce_transparency();
    ui.global::<Theme>().set_reduced_transparency(reduce);
    let backdrop = if start_glass && !reduce {
        cino_ui::windows::BackdropMode::ClearGlass
    } else {
        cino_ui::windows::BackdropMode::None
    };

    let config = cino_ui::windows::FrameConfig {
        radius: ui.global::<Theme>().get_r_window() as i32,
        corners: cino_ui::windows::CornerMode::Auto,
        backdrop,
        ..Default::default()
    };

    cino_ui::windows::bind_frame(ui, config, |ui, config, state| {
        ui.set_frame(WindowFrame {
            native: state.native,
            active: state.active,
            maximized: state.maximized,
            resizable: config.resizable,
            minimize: config.minimize,
            maximize: config.maximize,
            radius: config.radius as f32,
            caption_height: config.caption_height as f32,
            button_width: config.button_width as f32,
            button_height: config.button_height as f32,
            hover_hit: state.hover_hit,
            pressed_hit: state.pressed_hit,
            smooth: state.smooth,
        });
    })
}
```

### Switch `Cinder` ↔ `Liquid Glass` at runtime

Call `cino_ui::windows::set_window_backdrop` in the `on_set_family` callback. This function uses `DwmExtendFrameIntoClientArea` + `SetWindowCompositionAttribute` (without calling `disable_blur_behind`), so switching back and forth multiple times never leaves a black background:

```rust
let w = ui.as_weak();
ui.on_set_family(move |idx| {
    if let Some(ui) = w.upgrade() {
        #[cfg(windows)]
        {
            let dark = ui.global::<Theme>().get_dark();
            let mode = if idx == 1 && !cino_ui::windows::should_reduce_transparency() {
                cino_ui::windows::BackdropMode::ClearGlass
            } else {
                cino_ui::windows::BackdropMode::None
            };
            let _ = cino_ui::windows::set_window_backdrop(ui.window(), mode, dark);
        }
    }
});
```

Available `BackdropMode` values:

| Mode | Description |
|---|---|
| `BackdropMode::None` | Solid background for `Cinder`. |
| `BackdropMode::ClearGlass` | `ACCENT_ENABLE_BLURBEHIND` - clear see-through, no gray overlay, smooth drag (recommended for Liquid Glass). |
| `BackdropMode::CrystalAcrylic` | `ACCENT_ENABLE_ACRYLICBLURBEHIND` with customizable low-alpha tint. |
| `BackdropMode::Acrylic` / `Mica` / `Tabbed` | Standard Windows 11 DWM materials (`DWMWA_SYSTEMBACKDROP_TYPE`). |

> **Optimization tip**: When using `ClearGlass`, you do not need to re-call `set_window_backdrop` when switching Light/Dark (just call `set_menu_theme(on)`) to avoid an extra DWM flash. With `CrystalAcrylic` you must re-call because the tint color depends on dark/light.

### Limitations

- `ClearGlass` relies on a non-public Windows API (`SetWindowCompositionAttribute`); stability may change with Windows updates. Test on both light and dark backgrounds.
- Text legibility through glass depends on the desktop wallpaper: light text on light backgrounds will be hard to read; consider fallbacks like `frosted` or `reduced-transparency`. So the page title never vanishes, the glass window keeps a minimum opacity of 0.32 in every glass style (cards stay as clear as the preset). With `frosted` on, the title reaches 3:1 on any backdrop.
- With `renderer-femtovg` (Yeager, UDM), Slint ignores `backdrop-blur`: cards and the sidebar keep their glass tint, and rims and separators keep enough contrast (`tools/contrast.py` checks them over black, dark, grey, light and white backdrops); only the in-app blur is missing.
- Cinder remains the default (`Theme.family == 0`); Liquid Glass is only applied when the user actively selects it.

### Frosted option (`Theme.frosted`)

`Theme.frosted` (default `false`) is a shared toggle for both themes. Apps store it like `dark` or `family`:

- **Liquid Glass**: window and card glass becomes more opaque at all styles, keeping text readable over bright or cluttered wallpapers. No Rust changes needed.
- **Cinder**: window background and sidebar become translucent so Mica (desktop wallpaper color) shows through; cards use WinUI card colors on Mica. Popups and dialogs remain opaque.

Cinder is only translucent when `Theme.mica-active` is also `true`. Apps should set `mica-active` after `set_window_backdrop(window, BackdropMode::Mica, dark)` returns `Ok` on a frame that DWM rounds (`WindowFrame.smooth`, meaning Windows 11 with `CornerMode::Smooth` or `Auto`). On Windows 10, when corners are `Classic`, or when `reduced-transparency` is on, Cinder keeps a solid background even if `frosted` is enabled.

`AppearanceGroup` shows a "Frosted Background" row when `show-frosted: true`. In Cinder this row only activates when `mica-available: true`:

```slint
AppearanceGroup {
    show-frosted: true;
    mica-available: root.frame.native && root.frame.smooth;
    frosted-changed(on) => { root.set-frosted(on); }
    // ... other callbacks as above
}
```

```rust
#[cfg(windows)]
fn apply_backdrop(ui: &MainWindow) {
    use cino_ui::windows::{set_window_backdrop, should_reduce_transparency, BackdropMode};
    let theme = ui.global::<Theme>();
    let reduce = should_reduce_transparency();
    let want_mica = theme.get_family() == 0 && theme.get_frosted() && !reduce
        && ui.get_frame().native && ui.get_frame().smooth;
    let mode = if theme.get_family() == 1 && !reduce {
        BackdropMode::ClearGlass
    } else if want_mica {
        BackdropMode::Mica
    } else {
        BackdropMode::None
    };
    let applied = set_window_backdrop(ui.window(), mode, theme.get_dark()).is_ok();
    theme.set_mica_active(want_mica && applied);
}
```

Call this function in `on_set_family`, `on_set_frosted`, and in `on_set_dark` when `mica-active` is on (Mica chooses its light or dark tone when applied). The gallery does this correctly (`apply_gallery_backdrop` in `examples/gallery/src/main.rs`).

## 4. Physical Lens Optics (`cino_ui::glass`)

This module exists only with the `glass-optics` feature. Builds physical refraction optics effects directly into `slint::Image`:

- **Superellipse SDF ($n = 3.25$)** for continuous Apple-style corner rounding + **glass drop blending (`smin`)** when merging multiple lenses in the same group via `Backdrop::composite_group`.
- **Snell's law refraction** through the squircle face $h(x) = (1 - (1 - x)^4)^{1/4}$.
- **Normalized 9-wavelength dispersion** (white stays neutral, no color cast).
- **Refractive contact shadow rings** + **Schlick Fresnel reflections** + **background-tinted glare** instead of plain white washout.
- Full support for three materials via `GlassMaterial::{Regular, Clear, Crystal}`:

```rust
use cino_ui::glass::{render_showcase_scene_styled, GlassMaterial};

let img = render_showcase_scene_styled(640, 240, true, GlassMaterial::Crystal);
ui.set_glass_showcase(img);
```

## 5. Quick Gallery Preview

```powershell
$env:SLINT_BACKEND = "winit-skia"
$env:GALLERY_GLASS = "1"
$env:GALLERY_GLASS_STYLE = "clear"   # regular | clear | crystal
$env:GALLERY_PAGE = "4"
cargo run --release -p cino-ui-gallery
```
