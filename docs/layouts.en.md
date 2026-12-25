# App layouts

[Tiếng Việt](layouts.md) · **English**

The kit has a navigation frame that follows the window width (`NavigationView`) and a few building blocks (`Splitter`, `Pane`, `PageHeader`, `Breakpoints`, `SelectorBar`, `CommandBar`, `SidePane`, `WizardSteps`, `ActionBar`, `CompactShell`). The layouts below are built from them. None is mandatory: an app picks by its own goal and design vision, or designs a new one and [adds it to the kit](../CONTRIBUTING.md). The gallery runs them on its **Layouts** page, and the starter app (`examples/starter`) uses layout 1.

## Breakpoints

| Window width | Class | Navigation pane (`pane-mode: auto`) |
|---|---|---|
| Below 641px | small (`Breakpoints.size-class(w) == 0`) | A top row with the menu button and the page name; the button opens the pane over the content |
| 641px to 1007px | medium (`1`) | A 48px icon rail; the menu button opens the full pane over the content |
| From 1008px | large (`2`) | A 220px pane with labels; the menu button folds it to the rail (`collapsed`) |

Esc, a click outside or picking an entry closes the overlaid pane. In the rail, each entry's label is still its screen reader name.

## Twelve layouts

### 1. Sidebar and settings page

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/settings-dark-en.webp">
  <img src="images/settings-light-en.webp" alt="A settings page with a sidebar">
</picture>

For settings and small utilities. Settings sits at the bottom (`footer-items`).

```slint
nav := NavigationView {
    brand: "App name";
    title: root.page-title;           // shown next to the menu button in narrow windows
    selected <=> root.page;
    items: [{ text: "Overview", icon: Fluent.home, section: "App" }];
    footer-items: [{ text: "Settings", icon: Fluent.settings }];
    if root.page == 0: Page { ... }
    if root.page == 1: Page { title: "Settings"; AppearanceGroup { } }
}
```

`selected` counts `items` first, then `footer-items`, so Settings above is 1. In a frameless window set `AppLayout.sidebar-width: nav.pane-width` so the pane colour runs up to the top edge.

### 2. Dashboard

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/overview-dark-en.webp">
  <img src="images/overview-light-en.webp" alt="An overview page">
</picture>

A fixed header, a card grid that picks its column count, and a content column up to `Theme.content-wide` (1200px).

```slint
VerticalLayout {
    PageHeader { title: "Overview"; column-max: Theme.content-wide; PillButton { text: "Export"; } }
    grid := Rectangle {
        property <int> cols: Breakpoints.columns(self.width, 220px, Theme.sp-3, 4);
        property <length> cell: Breakpoints.cell-width(self.width, self.cols, Theme.sp-3);
        for t[i] in tiles: StatTile {
            x: mod(i, grid.cols) * (grid.cell + Theme.sp-3);
            y: floor(i / grid.cols) * (96px + Theme.sp-3);
            width: grid.cell;
            height: 96px;
            value: t.value;
            label: t.label;
        }
    }
}
```

### 3. Three panes: list and detail

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/notes-dark-en.webp">
  <img src="images/notes-light-en.webp" alt="A list of notes and the selected one">
</picture>

Mail, a download manager, notes. `Splitter` keeps the list inside its limits; store `position` in the app's settings to keep the user's size.

```slint
property <bool> wide: Breakpoints.size-class(self.width) == 2;
HorizontalLayout {
    if root.wide || !root.show-detail: Pane {
        width: root.wide ? split.position : parent.width;
        raised: true;
        title: "Inbox";
        // the list
    }
    if root.wide: split := Splitter { position: 320px; minimum: 280px; maximum: 360px; }
    if root.wide || root.show-detail: Pane {
        show-back: !root.wide;
        back => { root.show-detail = false; }
        // the detail
    }
}
```

In a narrow window one pane shows at a time; the detail pane has a back arrow (`show-back`).

### 4. Top tabs

Settings with a few equal groups, a viewer with several modes. At least 480px wide; narrower, the tab row scrolls sideways.

Web: `cino-selector-bar` or `cino-segmented` in `web/app.css`.

```slint
VerticalLayout {
    SelectorBar {
        label: "Settings sections";
        items: ["General", "Network", "Advanced"];
        current <=> root.tab;
    }
    if root.tab == 0: Page { ... }
    if root.tab == 1: Page { ... }
}
```

### 5. Content and property pane

Editors, file managers. Command bar on top, content in the middle, a 280-320px property pane on the right. From 1008px the pane sits beside the content; narrower, it floats over it and Esc or its close button closes it.

Web: `cino-split` + `cino-side-pane` in `web/app.css`, same 1008px switch; example `web/examples/split.html`.

```slint
area := Rectangle {
    VerticalLayout {
        x: 0px;
        width: parent.width - pane.docked-width;
        CommandBar {
            CommandButton { icon: Fluent.add; text: "Add"; }
            CommandButton { icon: Fluent.edit; text: "Properties"; checked: root.pane-open; clicked => { root.pane-open = !root.pane-open; } }
        }
        // content
    }
    pane := SidePane {
        area-width: parent.width;
        x: parent.width - self.width;
        height: parent.height;
        title: "Properties";
        open <=> root.pane-open;
        // property fields
    }
}
```

### 6. Wizard

First-run setup, imports. A step bar under the title, one centred card, a bottom button bar. At least 480px wide.

```slint
VerticalLayout {
    WizardSteps { steps: ["Pick a folder", "Pick files", "Confirm"]; current: root.step; }
    // the step's card, centred, at most content-max wide
    ActionBar {
        PillButton { text: "Back"; enabled: root.step > 0; }
        PillButton { text: "Cancel"; }
        PillButton { text: "Next"; primary: true; }
    }
}
```

### 7. Compact utility

A small fixed-size window or a popover from the tray icon, one column, about 320x480.

Web: `cino-compact` in `web/app.css`, example `web/examples/compact.html` (376x454, `cino-dense`).

```slint
CompactShell {
    title: "App name";
    status: "Updated at 16:58";
    settings => { ... }
    SearchBox { }
    ToggleRow { title: "Network boost"; }
}
```

Empty states use `EmptyState`, loading uses `Skeleton` (rule 10).

### 8. Task list

Navigation, a breadcrumb and actions in the header, a search field, the list.

```slint
VerticalLayout {
    PageHeader {
        parent: "Projects";            // "Projects › Cino UI"; clicking "Projects" calls parent-clicked
        title: "Cino UI";
        parent-clicked => { root.page = 0; }
        TextField { width: 180px; placeholder: "Search"; }
        PillButton { text: "Add task"; primary: true; }
    }
    Page { top-inset: Theme.sp-2; column-max: Theme.content-wide; ... }
}
```

### 9. Phone and tablet

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/phones-dark-en.webp">
  <img src="images/phones-light-en.webp" alt="Three phone screens">
</picture>

A Slint app on Android or a small touch screen, after Material 3 Expressive and iOS 26. `MobileShell` follows the width: under 600px a bottom tab bar (`NavBar`), 600-839px a collapsed rail (`NavRail`, 96px), from 840px an open rail (220px, labels beside the icons). Turn on `Theme.touch` for 44px controls and pass the window's safe area (`safe-area-insets`).

- The floating tab bar (a capsule, turned on by `floating: true`) shrinks to the current tab while the page scrolls down (`minimized` bound to `MobilePage.scrolled-down`); a round search button stands apart (`show-search`). The docked bar (the default) spans the width.
- `MobilePage` has a 34px large title that folds into the `TopAppBar` as the page scrolls.
- Contextual actions (an item picked) use a `FloatingToolbar` in place of the `Fab`; adding uses the `Fab` or a `BottomSheet`.
- Swipe left or right on the content to change tabs (`swipe-tabs`).
- Wrap the app in `BackScope` so Android's Back closes the top layer first (sheet, sub-page, search), then returns to the first tab, then exits.
- Opening an item: a `SubPage` slides in on phones; from 600px use `ListDetail` so the list and the detail sit side by side.
- On-screen keyboard: bind `keyboard: root.virtual-keyboard-size.height` on `MobileShell`, `BottomSheet`, `SearchView` and `AuthPage`.
- Deleting with a `SwipeRow` comes with a `Snackbar` that has Undo, and with the same command in an `ActionSheet` on long press, since not everyone can swipe. Turn `swipe-tabs` off on pages with swipe rows.

Web: `web/mobile.css` + `web/mobile.js`, example `web/examples/mobile.html` (installable, with a manifest). Android sample app: `examples/mobile`.

```slint
shell := MobileShell {
    destinations: [{ text: "Home", icon: Fluent.home, selected-icon: Fluent.home-filled }, ...];
    current <=> root.tab;
    inset-top: root.safe-area-insets.top;
    inset-bottom: root.safe-area-insets.bottom;
    minimized: root.scrolled-down;
    if root.tab == 0: MobilePage {
        title: "Home";
        top-inset: shell.content-top;
        bottom-space: shell.content-bottom;
        changed scrolled-down => { root.scrolled-down = self.scrolled-down; }
        GroupBox { ... }
    }
}
```

### 10. Small window and tray panel

For an app that is set once and forgotten. One card says the state in large words and holds the control that changes it; one card of rows shows every current value. No sidebar. The tray icon opens a `TrayPanel` with the same choices. Code: [Materials and sounds](materials.en.md#a-small-window).

### 11. Setup

One screen of 760x500 and one button. The scene grows with the progress and the app's mark takes its colour. Install, update, failure and removal are all there. Guide: [Setup window](setup.en.md).

```slint
SetupLayout {
    app: "App name";
    about: "What the app does, in one sentence.";
    state: root.setup-state;
    progress: root.setup-progress;
    install => { ... }
}
```

### 12. Large windows by task

Four windows for work, each with an idea of its own. The gallery runs them on **Large windows**.

| The task | Part | Its idea |
|---|---|---|
| One thing among many, in several places | `ThreeColumns` | The chosen row and the open page are one piece: the row is the page's tab |
| Act on many things at once | `DataTable` with `selectable`, `SelectionBar` | Draw down the rows to choose; a bar rises and says what the choice adds up to |
| Settings that change how things look | `PreviewStage`, `PreviewRow` | The sample is the real thing, and an outline shows what the row under the pointer changes |
| Know the command already | `CommandPalette` | The chosen row is the Enter key: it goes down with yours |

The stage and its rows share one number, `at`:

```slint
PreviewStage {
    at <=> root.at;
    height: 280px;
    spots: [{ x: 12px, y: 12px, width: 240px, height: 40px }];
    Text { x: 22px; y: 20px; text: "Preview"; font-size: root.size * 1px; }
}
PreviewRow {
    index: 0;
    title: "Text size";
    at <=> root.at;
    Slider { width: 240px; minimum: 12; maximum: 18; step: 1; value <=> root.size; }
}
```

A window without a sidebar can hold its few places in `PageTabs`.

## Ten layout rules

1. **4px grid.** Every gap comes from `sp-1` to `sp-8`. Gaps between groups are larger than gaps inside a group.
2. **Fluent breakpoints.** Below 641px is small, from 641px medium, from 1008px large. Frames follow the window width; apps read `Breakpoints` instead of computing widths.
3. **Bounded pane widths.** Sidebar 220px (rail 48px), list 280-360px, detail from 400px, right-hand pane 280-320px. `Splitter` keeps to those limits.
4. **Line length.** Forms and prose up to `content-max` (760px). Lists and tables up to `content-wide` (1200px). Only images and charts run full width.
5. **One page header pattern.** Page title, a one-line description, actions right-aligned on the title row (`PageHeader`). At most one accent-coloured primary button per screen.
6. **Actions where they belong.** Page-wide actions in the header. Row actions at the end of the row or in the context menu. Confirmation in the bottom button bar, Cancel left of the primary button.
7. **One left edge.** Titles, groups and content start at the same edge. Numbers and units right-aligned in tables.
8. **Only the content scrolls.** The title bar, navigation, page header and bottom bar stay put; each pane scrolls on its own. That is why `PageHeader` sits outside `Page`.
9. **Density.** Standard: 32px buttons, 36px list items, 40px bars. Compact (`Theme.compact: true`): 28px buttons, 32px list items, 36px bars, never below the 28px hit-target floor. One density per window, set once at start. On the web, `cino-dense` gives the same sizes.
10. **Empty, loading and error states.** An empty list has an icon, a sentence and a button. Loading longer than half a second shows a skeleton, not a spinner. Errors use a `NoticeStrip` right above the affected area.

## Windows 11 title bar

`AppLayout` and `TitleBar` take `title-alignment: left`, `icon` (the 16px app icon before the title) and `title-inset`. The title is centred by default. The title row holds text only, so the whole strip keeps dragging the window: put the back button, search field and commands in the `PageHeader` right below.
