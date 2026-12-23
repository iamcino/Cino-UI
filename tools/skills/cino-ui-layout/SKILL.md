---
name: cino-ui-layout
description: What a window, tray panel, update notice, setup or landing page shows and in which order. Read before arranging a new screen or app.
version: 1
---

# Arranging a screen

Frames, breakpoints and code are in `docs/layouts.en.md`. This page is about
choosing.

## Which frame

| The app is | Frame |
|---|---|
| Set once and forgotten (input method, connection helper) | One small window, no sidebar: `ModeCard` or `StateCard`, then one card of rows. Plus a panel by the tray icon |
| Opened to work in (downloads, files) | `NavigationView`, list, detail |
| Settings with many groups | Sidebar and settings page |
| Being installed | `SetupLayout`, one screen |

Two apps should not look like the same app with another name. Give each its own
object at the top; share the parts under it.

## The small window

1. Caption: logo, name, settings gear, minimise, close.
2. One card that says the state in large words and holds the control that
   changes it. Nothing else is that large.
3. One card of rows, each an icon, a name and the current value. The value is
   visible without opening anything. A short choice opens in place
   (`MaterialRow` with `expandable`), a long list gets its own page.
4. No example of something people already know, and no tutorial.

## The panel by the tray icon

- Left click opens it beside the icon, it closes on Esc and when it loses focus.
- State first, then the choices, then what is new, then "Open the window".
- When something stands in the way, one line says what and why (`note`).

## A new version

- The tray icon gets one small mark, once. No popup, no sound, never over a
  full screen, never while the person is typing.
- The panel says the version, the size and what is new. "Later" hides the mark
  until a newer version.
- Progress is in the button that started it. Afterwards: reopen now, or at the
  next start. A failure says that the version in use keeps working.

## Setup

- One screen, the good choice already made, so one click installs.
- One option next to the button. No advertising, nothing bundled, no telemetry.
- The app's mark builds itself as the work goes on. When it is done, say where
  to find the app. When it fails, say what holds it and that nothing changed.
- An upgrade says that the settings are kept.

## Landing pages (`web/landing.css`)

- One tone per app through `--cino-tone-h` and `--cino-tone-c`.
- The real window is the hero. Let people try it with made-up data.
- Say what the app does and does not do, side by side. Explain hard words where
  they stand.
