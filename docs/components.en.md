# Components

[Tiếng Việt](components.md) · **English**

Every name on this page is imported from `@cino-ui`:

```slint
import { GroupBox, ToggleRow, PillButton } from "@cino-ui";
```

This page says what each component is for. The full list of properties is at the top of each component in the [`ui/`](../ui) folder. To see them, run the gallery: `cargo run -p cino-ui-gallery`.

**Quick picks**

| You need | Use |
|---|---|
| The app's main frame | `NavigationView`, or `MobileShell` on a phone |
| A settings page | `Page`, `GroupBox`, `ToggleRow`, `AppearanceGroup` |
| On or off, at once | `Switch`, `ToggleRow` |
| A choice confirmed later | `Checkbox` |
| One of 2 to 4 short choices | `Segmented` |
| One of many choices | `ComboBox`, or `RadioRow` when each needs a description |
| To ask before something that cannot be undone | `Dialog`; for a small thing `PillButton` with `confirm` |
| A small set-and-forget window | `ModeCard` or `StateCard`, `MaterialRow`, `TrayPanel` |
| An installer window | `SetupLayout` |
| To say a job is done, with no answer needed | `Toast`, or `Snackbar` on a phone |
| To show an error where it happened | `NoticeStrip` |
| A list with nothing in it | `EmptyState` |
| Loading | `Skeleton`, `ProgressBar`, `RingProgress` |

## Navigation and pages

`ui/navigation.slint`. Gallery: **Layouts**.

| Name | What it does |
|---|---|
| `Sidebar` | Full-height navigation sidebar, coloured by the material in use (`Material.pane`); fills the window height, entries stack from the top |
| `SidebarBrand` | App name and mark at the top of the sidebar |
| `SidebarSection` | Small group label between sidebar entries |
| `SidebarItem` | Single sidebar entry; `dot` shows a status dot; `indicator` adds a short accent bar on the selected entry (for a Settings page rail); `compact` shows the icon only (the 48px rail), `selected-icon` is the Filled twin while selected; `badge` shows a count at the end of the row; `has-focus` tells whether it holds focus |
| `Page` | Self-scrolling content page; `title` sets a page heading for windows without a unified title row, `description` sets a lead sentence, the column is capped at `content-max` and centered; `fade-edges` lets the content fade out where there is more to scroll; `reveal(y, height)` scrolls to a part, also while that part unfolds |
| `NavigationView` | Navigation frame that follows the window width: a 220px labelled pane from 1008px, a 48px icon rail from 641px, a menu button below that; `footer-items` pinned to the bottom; `pane-width` to paint the caption strip. See [layouts.en.md](layouts.en.md) |
| `NavItem` | One entry: `text`, `icon`, `selected-icon` (the Filled twin while selected), `dot`, `section` |
| `NavPaneMode` | Enum: `auto`, `expanded`, `compact`, `minimal` |
| `Breakpoints` | Global with the Fluent breakpoints (641px, 1008px), `size-class(w)`, and `columns(...)` / `cell-width(...)` for card grids |
| `Splitter` | Draggable pane divider kept within `minimum`/`maximum`; arrow keys, Home/End |
| `Pane` | One pane (list, detail) with a header row and a back arrow in narrow windows |
| `PageHeader` | Fixed page header: title, breadcrumb (`parent`), description, right-aligned actions; `inset: false` drops its padding inside a padded column |

## Controls and settings rows

`ui/widgets.slint`. Gallery: **Controls**, **Lists**.

| Name | What it does |
|---|---|
| `Switch` | Sliding toggle switch |
| `Slider` | Value slider over `minimum` to `maximum` with `step` and a `changed` callback |
| `GroupBox` | Rounded settings card |
| `RowSeparator` | Hairline divider between rows |
| `ListRow` | One row of a flat list (downloads, files, history): no card per row, a hairline between rows, a soft fill on hover or selection, and a short accent bar inside the selected row's left edge |
| `Row` | Title, subtitle, and trailing slot. A wide control moves below its label when room is short, for example with large Windows text |
| `ToggleRow` | Row with a `Switch` |
| `Segmented` | Pick one of a few choices side by side; `icons` puts an icon before each label |
| `PillButton` | Pill button; `primary` uses accent fill, supports `loading`; `progress` fills it in place, `confirm` asks again on the button before it calls `clicked` |
| `RadioRow` | Vertical single-choice row; `logo` replaces the name with a logo, `icon` puts a square icon before the name |
| `Swatch` | Accent color chip |
| `TextField` | Single-line text input; `label` is the screen-reader name (defaults to `placeholder`) |
| `ValueRow` | Clickable value row |
| `LinkRow` | Link row with icon, title, and subtitle |
| `PowerButton` | Large round power button, glows with accent when active |
| `ScrollBar` | Thin scrollbar for `Flickable` |
| `Badge` | Small pill label; `tone` picks a status token color; `icon` puts a 12px icon before the text |
| `BadgeTone` | Badge tone enum: `accent`, `success`, `warning`, `danger`, `neutral` |
| `StatTile` | Figure tile: one large value and a label. `idle` dims it until there is a value; `icon`, `note`, `value-color`; `dense` for a small tile. When room is short the sparkline goes first, then the number gets smaller |
| `SummaryCard` | Clickable summary card: icon, title, detail, status badge, chevron |
| `LinkText` | Accent-colored link text |
| `ProgressBar` | Determinate or indeterminate progress bar; `bar-height` sets the thickness; under 12px it is flat, to be seen clearly |
| `ProgressState` | State enum: `normal`, `paused`, `error`, `indeterminate`, `success` |
| `RingProgress` | Progress ring: `value` 0 to 1, `center-text` in the middle (percent by default), `size`, `stroke-width`, `color` |
| `BarDatum` | One bar: `label`, `value` (0 to 1), `highlight` |
| `MiniBarChart` | Small bar chart from `bars: [BarDatum]`; `highlight` bars use the accent. `title` names the chart for screen readers (default "Bar chart"), `value-texts` gives the spoken value per bar (percent by default) |

## Input and display

`ui/controls.slint`. Gallery: **Inputs**.

| Name | What it does |
|---|---|
| `Checkbox` | Box with a label; `indeterminate` shows a dash (partly on), the next press makes it a tick; Space toggles |
| `ComboBox` | Drop-down list from `model: [string]`; closed, Up/Down change it at once; Alt+Down, F4, Enter, Space open the list; `current-index: -1` shows the `placeholder`; `label` is the spoken name |
| `SearchBox` | Search field with a magnifier and a clear button; Esc clears; `edited` runs on every key for live filtering |
| `NumberBox` | Number field with step buttons. Up/Down move by `step`, Page Up/Down by ten steps. Bad text restores the last value, out of range is clamped. `unit`, `decimals`. Bind both ways: `value <=> root.x` |
| `TooltipBubble` | The kit's tooltip look, placed inside Slint's built-in `Tooltip` element |
| `Expander` | Card whose header folds its content in and out |
| `SelectorBar` | Tabs along the top of a page (layout 4); Left/Right switch at once, Home/End; scrolls sideways when narrow and keeps the current tab in view; the mark glides to the new tab |
| `Breadcrumb` | "Projects › Cino UI › Settings"; earlier entries call `clicked(i)`, the last is the current page |
| `CommandBar`, `CommandButton`, `CommandSeparator` | Command row above the content (layout 5); `show-label: false` shows the icon only, the name as a tooltip; `checked` for toggles |
| `EmptyState` | Empty state (rule 10): an icon, one sentence, one primary button |
| `Skeleton` | Grey loading block that pulses unless the system asks for reduced motion |
| `Avatar` | Round picture, or `initials` on the accent |

## Data table

`ui/table.slint`. Gallery: **Lists**. The app sorts its own data; the table only says which column was clicked.

| Name | What it does |
|---|---|
| `DataTable`, `TableColumn`, `SortOrder` | Text table under a header; columns fixed or sharing the rest, `end` right-aligns; a header click calls `sort-requested` so the app sorts; Up/Down, Page Up/Down, Home/End pick a row, Enter or a double click calls `row-activated`; `empty-text` when empty. `selectable` adds a box to every row: press or draw down the rows, Space, Esc; the app keeps `marks` and answers `mark-requested(first, last, on)`. `weights` and `weight-column` put a fine bar under a number |

## Large windows

`ui/windows.slint`. Gallery: **Large windows**. How they fit a task: [Layouts](layouts.en.md#12-large-windows-by-task).

| Name | What it does |
|---|---|
| `ThreeColumns`, `ColumnPlace`, `ColumnItem` | Places, the things in one place, and the open thing as a sheet that the chosen row is a tab of; the page is the children. Up/Down move, Left/Right change the column; under `fold-width` the places become a line over the list |
| `SelectionBar` | Rises over the foot of its parent when `count` is above 0, counts, and says what the selection adds up to (`amount`, `amount-unit`); its buttons are the children |
| `PreviewStage`, `PreviewSpot`, `PreviewRow` | A real sample as the children, and settings under it; the outline glides to the part that the row under the pointer changes. Bind `at` of all of them together. In the sample, `parent` is the whole stage: measure with `sample-width` |
| `CommandPalette`, `CommandItem` | One line to type in; the chosen row goes down with the Enter key. `typed` asks the app for new `items`, `accepted(i)` runs one, `dismissed` on Esc in an empty line; details as the children |
| `KeyCap` | A key on the screen that goes down with the real one (`down`) |

## Small parts

`ui/extras.slint`, `ui/glyphs.slint`. Gallery: **Small parts**. The apps drew these first.

| Name | What it does |
|---|---|
| `MaterialIcon`, `Glyphs`, `Glyph` | 58 icons, drawn the way the material makes them, not recoloured; `heat` and `press` let a control warm and push them |
| `IconKey` | A key with an icon: quiet, rises under the pointer, stays while `on`; `count` for a number at its corner, `danger` for what cannot be undone. `label` is also the tooltip |
| `WordButton` | An action as one word, for rows with several actions; `primary`, `danger`, `flush` |
| `ValueLine` | A name, a value and what can be done with it in words: show, copy, edit in place. `secret` hides the value; the app copies on `copy` |
| `SecretField` | Password field with an eye; hides again by itself after `hides-after` |
| `TextArea` | Several lines of text in a groove; scrolls, Ctrl+Enter calls `accepted` |
| `HotkeyField`, `Hotkey` | Takes a key combination by pressing it; Backspace clears; `error` for a clash the app found; `modifiers-alone` for two modifiers without a key |
| `Countdown` | The time left, burnt down in the material: beads, a line of light, folds, a stroke, bulbs. Put the number beside it |
| `PageTabs`, `PageTabItem` | The places of a window without a sidebar, each with an icon and a count |

## Christmas things

`ui/festive.slint`. Gallery: **Small parts**. For the wool theme, see [the season](materials.en.md#the-season).

| Name | What it does |
|---|---|
| `LightString` | Bulbs on a wire, brighter near `pointer`; `share` lights a part of them, as progress |
| `Snowfall` | Snow that falls once and comes to rest; once more when `falls` grows |
| `FestiveProp`, `FestiveThing` | A tree, a snowman, presents in four papers, a cane, a hat, cut out of felt; `scale` |

## Dialogs and notices

`ui/dialogs.slint`. Gallery: **Dialogs**. All of them stay inside the app window; none opens a new one.

| Name | What it does |
|---|---|
| `Dialog` | In-window modal dialog; last button is primary (change with `primary-index`), Esc answers `cancel-index`, Tab stays inside, closing gives the focus back to the control that opened it (`return-focus`) |
| `ListSheet` | Sheet for editing a list of strings |
| `Flyout` | Floating notice inside the window. The app opens and closes it from Rust |
| `DialogFrame` | Three-zone frame: header, body, footer |
| `DialogHeader` | Dialog title and subtitle |
| `DialogBody` | Scrolling dialog body with height cap |
| `DialogFooter` | Stretching hint on the left, buttons on the right |
| `NoticeKind` | Notice enum: `info`, `success`, `warning`, `danger` |
| `NoticeStrip` | Token-colored notice strip |
| `CountdownPill` | Presentational countdown; `expired` fires once at 0 |
| `PathPicker` | Path field with tooltip and recents list |
| `ContextEntry` | Menu row struct: `key`, `label`, `enabled` |
| `ContextMenu` | In-window context menu; Up/Down wrap, Esc calls `dismissed()`; one light glides to the row under the pointer. Optional lists in the order of `entries`: `icons`, `notes` (a second line), `danger` |
| `Toast` | Short floating notice that hides itself after `duration` (default 3 seconds) |

## Layout blocks

`ui/layouts.slint`. Gallery: **Layouts**. [Layouts](layouts.en.md) shows how they fit together.

| Name | What it does |
|---|---|
| `SidePane` | Property pane on the right (layout 5): beside the content from `dock-from` (1008px), floating over it with a shadow when narrower; Esc or the close button call `closed`; scrolls on its own |
| `WizardSteps` | Step name, "Step 2 of 4" and a segmented bar under a wizard's title (layout 6). For work that runs, `progress` is how much of the current step is done and `note` stands in place of "Step 2 of 4" |
| `StepFlow`, `StepItem` | Things that follow one another, such as an update or an installation. Every step has one standing: done (a tick and the result), the one to do now (the only filled mark), next, locked (with the reason), not yet. `current`, `progress` (0 to 1), `note`, `fault`: a fault stays at its step and what was done is kept. Under 640px, as on a phone, the list stands upright by itself |
| `StepLine` | The line of `StepFlow`, made of the material, for use on its own |
| `ActionBar` | Fixed bottom bar: a note on the left, buttons on the right (Back, Cancel, then the primary) |
| `CompactShell` | Compact utility or tray popover, about 320x480 (layout 7): header with name and settings button, scrolling body, status line |

## Materials

`ui/material.slint`, `ui/material-parts.slint`. Gallery: **Materials**. Needs the `materials` feature, see [Materials and sounds](materials.en.md).

| Name | What it does |
|---|---|
| `Material` | Global: which material (`kind`), its text colours, corners and times, and the sounds |
| `MaterialGround` | The ground of a window; `see-through` for real glass, `foot` and `foot-stage` for the scene at its foot |
| `MaterialSurface`, `MaterialPart` | One surface, sized by the app: `card`, `well` (sunk), `key`, `scene` (the scene of the material; lower than 100px it is one line of trim) or `frame` (only the shadow around a panel) |
| `MaterialRule` | The line between rows: a groove, a lit edge, a fold, a brush stroke |
| `MaterialKey`, `KeyFace` | A key that stays on, or does something with `checkable: false`; text or `icon`. `KeyFace` is only its drawing, for a key of your own; with `bare: true` nothing is there while it is off |
| `SwitchFace` | Only the drawing of a switch: the colour runs through the groove, the knob slides over it |
| `MaterialField` | The groove of a text field, lit while `active` |
| `MaterialSheet` | A sheet that floats over the window: menu, dialog, bar |
| `MaterialTick` | Only the drawing of a check box; `mixed` for partly on |
| `MaterialBar` | How far something is: colour in a groove, `part` from 0 to 1. Under 12px it is flat, `Material.mark` on `Material.groove` |
| `MaterialButton` | Button, `primary` for the main one; `progress` fills it in place and shows the percent |
| `MaterialSwitch` | On or off, at once |
| `DropArea` | A picture with a [drop of glass](materials.en.md#the-drop-of-glass) that follows the pointer and a ring on each click; `size` is its diameter |
| `DropLayer` | Where the drop of glass shows; last in a window without `WindowShell` |
| `DropSpot`, `Drops`, `DropPlace` | The place a drop rises from in a control of your own; the global connected by `bind_drops!` |
| `KeyPicker`, `KeyChoice` | Two or three keys, one of them down; arrow keys, Home/End; `legend-size` about 14px when the keys carry whole words |
| `KeyCaps` | A shortcut drawn as its keys, to look at |
| `ModeCard` | The top of a small window: the mode in large words and its `KeyPicker`; `note` says what stands in the way, `scene: false` leaves out the trim |
| `MaterialRow`, `MaterialOption` | Row with icon, name and value; `glyph` takes an icon of `Glyphs` that warms with the pointer; `expandable` opens it in place onto its options, Esc shuts it |
| `TrayPanel` | Panel beside the tray icon: state, modes, and rows put inside; `dismissed` on Esc |
| `UpdateButton` | One button that updates at once: `version`, `state`, `progress`. It keeps its width from the press to the end; `update` downloads and installs, `reopen` opens the app again. Show it only while a version waits |
| `UpdateBlock`, `UpdateState` | A new version: what, how large, what is new, progress in the button, reopen, or why it failed. `failed-title` and `can-retry: false` are for a failure that is not the download |
| `MaterialPicker`, `MaterialChoice` | Choose the material by the app's mark in each. With many choices `columns` puts them in rows |
| `SetupLayout`, `SetupState`, `SetupStage` | A setup on one screen (760x500): install, update, failure, removal, with a scene that grows with the progress. Connected by `bind_setup!`, see [Setup window](setup.en.md) |

## Numbers and state

`ui/live.slint`. Gallery: **Motion**.

| Name | What it does |
|---|---|
| `StateCard` | The top of a small window: the state in large words that slide when they change, a line of detail, and a control put inside |
| `RollingNumber` | Whole number up to 7 digits; only the digits that change roll. `unit` is lighter |
| `SplitBar`, `SplitPart` | One bar cut into parts, each with name and value; `total` is the whole |
| `TickMeter` | Gauge of ticks, the last lit one taller, with its number |

## Charts

`ui/chart.slint`. Gallery: **Charts**. Connected by `bind_charts!`, see [Charts](charts.en.md).

| Name | What it does |
|---|---|
| `BandChart`, `Band` | Bands on top of each other over time; `current` is the one pointed at, to share with a list, `clicked(i)` for a click |
| `StatRows`, `StatRow`, `StatDetail`, `StatStyle` | A few numbers side by side and what each is made of, in real pieces of the material. `kind` picks grooves, an abacus or two sides; a row with `details` opens on a click, `selected(i)`. In `ui/stats.slint`, nothing to connect in Rust |
| `TileMap`, `Tile` | Tiles as large as their value, for choosing what to take or drop; `toggled(i)` |
| `WeekPainter` | Seven days of 24 hours painted by dragging; `hours` holds one brush per cell, `now` marks the hour it is |
| `Charts` | Global: the three tones of the material (`strong`, `middle`, `pale`) and `tone(i, n)` for the swatch beside a row |
| `ChartFrame` | What a chart hands to the painter; the app only exports it |

## Phones and tablets

`ui/mobile.slint`, `ui/mobile-parts.slint`, `ui/mobile-pages.slint`. Gallery: **Mobile**. A running app: [`examples/mobile`](../examples/mobile/README.md). Set `Theme.touch: true` so every target is large enough for a finger.

| Name | What it does |
|---|---|
| `MobileShell`, `MobileBreakpoints` | Frame of a phone and tablet app: tab bar under 600px, rail from 600px, open rail from 840px; takes the safe area, swipes between tabs; `content-top`, `content-bottom` for pages |
| `NavBar`, `NavDestination` | Bottom tab bar, 3-5 items: docked or a floating capsule (`floating`) that shrinks on scroll (`minimized`), a separate search button (`show-search`), a dot or count on the icon (`badge`), arrow keys |
| `NavRail` | Side rail: collapsed 96px or open 220px (menu button), optional `Fab` |
| `TopAppBar` | 64px title bar: back button, title, action buttons; the large title folds with `collapse` |
| `MobilePage` | Scrolling page under a `TopAppBar` with a large title; reports `scrolled-down`; pull to refresh (`refreshable`), buttons in the title bar (`actions`) |
| `FloatingToolbar`, `ToolbarButton` | Floating capsule toolbar (standard or `vibrant`), 48px round icon buttons |
| `Fab` | 56px floating action button; with `text` it is extended |
| `BottomSheet` | Sheet from the bottom with a grabber: drag down, tap the scrim or press Esc to close |
| `BackScope` | Android's Back (and Esc): the open layer closes first, then the app's own `back`, then the app exits |
| `SubPage`, `ListDetail` | A page that slides in from the right (back button, swipe right, Back); list + detail: one page on phones, two panes from 600px |
| `SearchView` | Full-screen search: history, filter chips, results |
| `Onboarding`, `AuthPage`, `OtpField` | First-run pages with dots; a sign-in page; a one-time code of 4-6 digits that takes a pasted code |
| `NowBar` | A small bar over the tab bar for what is running (a download, playback), with progress and one button |
| `CardGrid` | Cards or photos in 2-4 columns by width, long press to select |
| `SwipeRow`, `Snackbar` | A row with swipe actions on both sides, long press and selection; a short message with Undo |
| `FilterChips`, `ActionSheet` | A row of filter chips; a sheet of commands from the bottom |
| `DatePicker`, `TimePicker`, `Calendar` | A month (weeks from Monday, arrow keys, `minimum`/`maximum`); hours and minutes, 24-hour |
| `Haptics` | Light touch feedback on swipes and long presses; wire it to `cino_ui::haptics::play` (feature `android`) |
| `PageAction`, `SwipeAction`, `FilterChip`, `SheetEntry`, `CalendarDate`, `OnboardingPage`, `GridCard` | The data you pass to `MobilePage`, `SwipeRow`, `FilterChips`, `ActionSheet`, the date pickers, `Onboarding` and `CardGrid` |

## Appearance, logo and surfaces

`ui/appearance.slint`, `ui/logo.slint`, `ui/glass.slint`, `ui/smooth.slint`. Gallery: **Appearance**, **Icons**.

| Name | What it does |
|---|---|
| `AccentPicker` | Row of accent swatches; starts with "Auto" when the system's accent is known |
| `AppearanceGroup` | Appearance group: how clear the glass is (while it shows the desktop), frosted background (`show-frosted`), colour mode, accent, language (each with "Auto" when the app hands the kit the system's value; `bootstrap!` does so on Windows) |
| `AccentLogo` | Logo in the accent colour on a tile that follows the theme; `follow-theme: false` keeps the graphite tile |
| `IconTile` | A coloured square with a white icon or one or two letters: `icon`, `letters`, `tone`, `size`. Choose a deep `tone` so that white can be read on it |
| `ClassicKey`, `ClassicKnob`, `ClassicSwitch`, `ClassicArrows` | The pieces of Classic, for a control of your own. See [Classic](theming.en.md#classic) |
| `GlassSurface` | The shared card surface: made of the material in use, or a solid card in Cinder. `GroupBox`, `StatTile` and `SummaryCard` are built on it |
| `SmoothRect` | Circle, pill or rounded rectangle with a smooth edge on every renderer. Has `fill`, `stroke`, `radius`, a shadow (`shadow-*`) and a gradient edge (`rim-stops`). Keep it out of the rows of a long list, because each one creates many child elements |
| `AppearanceEvents` | Global between `AppearanceGroup` and Rust: the Auto choices, the system's values, and a call when something changes. `bootstrap!` uses it. See [Getting started](getting-started.en.md) |

## Icons

`ui/icons.slint`, `ui/fluent.slint`. Gallery: **Icons**. [Theming](theming.en.md#icons) says which set to use.

| Name | What it does |
|---|---|
| `Icon` | Draws one icon: `icon`, `color`, sized by `width` and `height` |
| `Fluent` | One-colour icons for navigation, buttons and controls, each in a regular and a `-filled` form |
| `Cino` | Many-colour icons for category tiles and file kinds, and browser logos |
| `IconData`, `IconPart`, `IconPalette` | The data and inks for an app's own icons |

## Window frame

`ui/chrome.slint`. For frameless windows, see [Windows](windows.en.md).

| Name | What it does |
|---|---|
| `WindowFrame` | Shared per-window native frame state (`active`, `maximized`, `hover-hit`, `pressed-hit`, `smooth`, caption/button geometry) |
| `CaptionButton` | Minimize, maximize, or close button |
| `TitleBar` | Draggable title bar via `WindowMoveArea`; `title-parent` shows a sub-page title as "General › License"; `icon` puts the 16px app icon before a left-aligned title (Windows 11 look) |
| `AppLayout` | Window layout: a full-width caption strip on top, content below; `sidebar-width` paints the sidebar colour up to the top edge (paint only, the strip still drags); `title-alignment`, `title-inset`, `icon` go to `TitleBar` |
| `WindowShell` | Rounded 8px bordered window body |
| `ResizeEdge` | Single frameless resize edge |
| `ResizeFrame` | All eight resize edges |

## Foundation

`ui/theme.slint`, `ui/lang.slint`, `ui/motion.slint`, `ui/focus.slint`. The globals every component shares.

| Name | What it does |
|---|---|
| `Theme` | Every colour, type size and spacing, and the inputs that change them. See [Theming](theming.en.md) |
| `Lang` | `Lang.t(vi, en)` returns the text for the chosen language; `Lang.english` switches it |
| `Motion` | Animation times: `fast` 90ms, `base` 160ms, `enter` 200ms, `slow` 260ms, and the slide distance `rise` 8px. `reduced: true` sets them all to 0; `bootstrap!` turns it on when "Animation effects" is off in Windows |
| `InputModality` | Tracks keyboard vs pointer input; Tab enables focus rings |
| `FocusRing` | Focus ring shown only during keyboard navigation; `returns-focus` + `note()` + `restore` let an app's own control take the focus back when a dialog closes (`FocusReturn`) |
| `Curves` | Easing curves: `decelerate` to appear, `standard` to move, `accelerate` to leave. Only `import` it, never re-export it |
| `ContrastColors` | The eight system colours `Theme.contrast-colors` holds for high contrast |
| `FocusReturn` | Gives focus back to whatever opened a dialog or sheet when it closes. The kit's overlays already use it; set `last` to 0 before opening to give no focus back |
