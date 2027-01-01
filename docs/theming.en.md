# Theming

[Tiếng Việt](theming.md) · **English**

Every colour, type size and spacing lives in the `Theme` global. An app sets a few inputs and `Theme` works out the rest. People change those inputs through `AppearanceGroup`, and `bootstrap!` saves them for you.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/settings-dark-en.webp">
  <img src="images/settings-light-en.webp" alt="The appearance choices in a settings page">
</picture>

## Inputs

| Input | Type | Default | Effect |
|---|---|---|---|
| `dark` | on/off | `true` | Dark mode |
| `accent` | colour | `#0a7aff` | Accent colour |
| `font` | text | `"Inter"` | Font family |
| `classic` | on/off | `false` | The Classic look, without a material. See [Classic](#classic) |
| `compact` | on/off | `false` | Compact density: 28px buttons |
| `touch` | on/off | `false` | Density for fingers: 44px buttons. Wins over `compact` |
| `frosted` | on/off | `false` | Frosted background: Mica of Windows 11 |
| `high-contrast` | on/off | `false` | High contrast |
| `contrast-colors` | struct | the Aquatic palette | The eight system colours used in high contrast |
| `text-scale` | 1.0 to 2.25 | `1.0` | The Windows text size |
| `reduced-transparency` | on/off | `false` | No glass and no see-through backgrounds |
| `mica-active` | on/off | `false` | Set by the app once Mica is applied |

The system decides the last five. `bootstrap!` sets the first four of them; the app sets `mica-active`, see [Windows](windows.en.md#frosted-background-and-mica).

Set the density once, as the app opens. A window should have one density.

## Colours

In your own components, always take colours from `Theme` and never write a hex value. The app is then right in light, dark and high contrast.

| Group | Token | Dark | Light |
|---|---|---|---|
| Text | `label` | `#ffffff` | `#1b1b1b` |
| Secondary text | `label2` | `#ffffffc5` | `#0000009e` |
| Tertiary ink (chevrons, minor glyphs; never text) | `label3` | `#ffffff8b` | `#00000080` |
| Accent fill (primary button, on switch, slider, progress) | `accent-fill` | `#4caeff` | `#004ed0` |
| Accent text (links, accent badges, deltas) | `accent-text` | `#64c5ff` | `#0047c9` |
| Text and knob on the accent fill | `on-accent` / `knob-on` | `#000000` | `#ffffff` |
| Slider thumb (with an `accent-fill` dot) | `slider-thumb` | `#454545` | `#ffffff` |
| Window surface | `window-bg` | `#202020` | `#f3f3f3` |
| Sidebar surface | `sidebar-bg` | `#1c1c1c` | `#f9f9f9` |
| Group card | `group` | `#2b2b2b` | `#ffffff` |
| Alternate group | `group-alt` | `#323232` | `#f5f5f5` |
| Hairline | `separator` | `#ffffff17` | `#00000017` |
| Off switch track / ring | `control-off` / `control-off-ring` | `#3d3d3d` / `#8e8e93` | `#e5e5e5` / `#8e8e93` |
| Sidebar selection | `sidebar-sel` | `#ffffff1a` | `#0000000d` |
| Sidebar hover | `sidebar-hover` | `#ffffff0f` | `#00000008` |
| Scrim / shadow | `scrim` / `shadow` | `#00000080` / `#00000040` | `#00000080` / `#00000040` |
| Status (fills) | `success` / `danger` / `warning` | `#34c759` / `#ff3b30` / `#ff9500` | `#34c759` / `#ff3b30` / `#ff9500` |
| Status (text, badges, progress) | `success-text` / `danger-text` / `warning-text` | `#5de879` / `#ff7d6a` / `#ffaa32` | `#006e00` / `#b40000` / `#943100` |
| Close button | `close-hover` / `close-pressed` | `#c42b1c` / `#c83c31` | `#c42b1c` / `#c83c31` |
| Focus ring | `focus-ring` | `#ffffff` | `#000000` |

The table shows Cinder with the default accent. An app that uses a material takes its colours from `Material`, see [Materials](materials.en.md).

Three easy mistakes:

- **Do not paint with `Theme.accent`.** Use `accent-fill` for surfaces, `accent-text` for text, and `on-accent` for text on the accent. The kit adjusts the lightness so text is readable with any accent.
- **`label3` is not for text.** It is only strong enough for chevrons and minor icons. Secondary text uses `label2`.
- **Status colours come in two forms.** `success`, `warning` and `danger` are for surfaces; add `-text` for text.

The kit has six accents in `Theme.accents`: `#0a7aff`, `#34c759`, `#ff9500`, `#ff375f`, `#af52de`, `#85ced1`. In Rust they are `cino_ui::color::ACCENTS`.

## Classic

Classic is a clean look that wears no material: white or charcoal sheets, keys raised a little with a light top edge, one accent, deep under white words or light under dark ones, 28px buttons and 13px text. One line turns it on:

```rust
ui.global::<Theme>().set_classic(true);
```

Every component changes by itself and the materials rest: `Material.drawn` is `false`, no scene and no drop of glass is painted. Turn it off and the app has its material back, so Classic can stand beside the materials where people choose a look. It is off by default.

- **Accent:** `Theme.accents` turns into five deep colours `#1a66e0`, `#1a7741`, `#b54a08`, `#c62a62`, `#8044cf` and aqua `#85ced1`. Aqua is the main colour of Classic: until the user picks one, set `Theme.accent` to `Theme.accent-first`. An app with another colour gets it darkened until white words can be read on it.
- **A light accent** such as aqua or yellow keeps its colour and carries dark words (`Theme.accent-bright` is `true`). Edges, switches and bars on white take a deeper shade of it, `Theme.accent-track`. A surface that needs white words takes `Theme.accent-deep`.
- **Bars and dots** without words on them take `Theme.accent-mark`, lighter than `accent-fill` in the dark.
- **Density:** always as dense as `compact`, unless `touch` is on.
- **Components of your own:** draw a button with `ClassicKey`, and a coloured square for a category or a service with `IconTile`. `Theme.crafted` tells whether the raised finish is drawn; a Windows contrast theme turns it off.
- **An update waits:** put `UpdateButton` where the main window always shows it. A press downloads and installs at once; it opens no web page.

The web version is `web/classic.css`, turned on with `<html data-look="classic">`.

## Sizes, spacing and corners

| Group | Token | Value |
|---|---|---|
| Spacing | `sp-1`, `sp-2`, `sp-3`, `sp-4`, `sp-6`, `sp-8` | 4, 8, 12, 16, 24, 32px |
| Height of buttons and fields | `h-control` | 32px, compact 28px, touch 44px |
| Height of list items | `h-item` | 36px, compact 32px, touch 48px |
| Height of tab rows and command bars | `h-bar` | 40px, compact 36px, touch 52px |
| Width of a text column | `content-max` | 760px |
| Width of lists and tables | `content-wide` | 1200px |
| Corners | `r-control`, `r-group`, `r-popup`, `r-hero` | 8, 12, 12, 14px |
| Window corners | `r-window`, `r-window-small` | 8, 4px |

Your own controls should be `Theme.h-control + Theme.line-grow` tall. `line-grow` leaves room when a person enlarges the text.

## Type

| Token | Size | Used for |
|---|---|---|
| `fs-title-large` | 40px | Welcome screens, very large figures |
| `fs-display` | 28px | Large figures, status headings |
| `fs-page`, `fs-subtitle` | 20px | Page titles, large section headings |
| `fs-title` | 18px | Window and dialog titles |
| `fs-body` | 14px | Body text |
| `fs-heading` | 14px | Group headings, weight 600 |
| `fs-sub`, `fs-caption` | 12px | Subtitles, labels. Nothing is smaller than this |

For text that wraps, set `line-height-factor` to `lh-title`, `lh-body` or `lh-sub`, so Vietnamese tone marks do not collide.

### Change the font

Inter comes with the kit. Any other font has to be imported, and an app embeds only what it imports:

| Pack | Import | Size | Suits |
|---|---|---|---|
| Be Vietnam Pro | `import { BeVietnamPro } from "@cino-ui-fonts/be-vietnam-pro.slint";` | 300 KB | Headings and branding, designed in Vietnam |
| IBM Plex Sans | `import { IbmPlexSans } from "@cino-ui-fonts/ibm-plex-sans.slint";` | 364 KB | Technical tools, clear I l 1 |
| Noto Sans | `import { NotoSans } from "@cino-ui-fonts/noto-sans.slint";` | 316 KB | Neutral, tone marks stay inside the line |
| Lexend | `import { Lexend } from "@cino-ui-fonts/lexend.slint";` | 224 KB | Accessibility: wide, easy-reading letters |
| Geist | `import { Geist } from "@cino-ui-fonts/geist.slint";` | 236 KB | The modern developer-tool look |
| Segoe UI Variable | no import | 0 KB | Set `Theme.font = "Segoe UI Variable Text"` to match Windows 11 system apps |

```slint
import { BeVietnamPro } from "@cino-ui-fonts/be-vietnam-pro.slint";
```

Then set `Theme.font = BeVietnamPro.family`. To let people choose, list the fonts in `AppearanceGroup.fonts`.

## Icons

| Set | Used for |
|---|---|
| `Fluent` | Navigation, buttons, controls. One colour, follows the theme and accent |
| `Cino` | Category tiles and file kinds. Many colours, never recoloured |

`Fluent` has 61 icons, each in a regular and a filled form: `Fluent.home`, `Fluent.home-filled`. The selected entry uses the filled form. The list is in [`icons.txt`](../ui/glyphs/fluent/icons.txt).

If one is missing, make a file for your app from the `@fluentui/svg-icons` package:

```bash
python tools/fluent_icons.py --package <package folder> --list <app list> --out <file.slint>
```

`Cino.chrome` and `Cino.firefox` are trademarks of Google and Mozilla. Use them only next to the browser's name, to say the app works with that browser. Do not recolour or stretch them, or use them as an app icon.

## High contrast and text size

Windows has contrast themes for people who find screens hard to read. With one on, the kit paints only with the system's eight colours and drops shadows, gradients and see-through surfaces. The Windows text size multiplies every size in the kit, and controls grow so text is not cut off.

`bootstrap!` handles both. To wire them yourself, read them like this in the callback of `cino_ui::prefs::watch_os`:

```rust
let theme = ui.global::<Theme>();
match cino_ui::windows::contrast_palette() {
    Some(p) => {
        theme.set_contrast_colors(cino_ui::contrast_colors!(ContrastColors, p));
        theme.set_high_contrast(true);
    }
    None => theme.set_high_contrast(false),
}
theme.set_text_scale(cino_ui::windows::text_scale_factor());
ui.global::<Motion>().set_reduced(!cino_ui::windows::is_animation_enabled());
```

## What the kit guarantees about contrast

`tools/contrast.py` reads `ui/theme.slint` directly and runs in CI. It fails when:

- primary or secondary text in Cinder is under 4.5:1;
- text on the accent is under 4.5:1, for the six built-in accents and for every other hue;
- the edge of a control is under 3:1;
- the same floors in Classic are missed, white words on the light end of an accent button included, for its six accents and for every other hue.

With glass that shows the desktop, text on a card reaches 4.5:1 over any wallpaper at every step of `Material.clarity`, see [Glass](glass.en.md).
