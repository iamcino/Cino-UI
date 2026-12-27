---
name: cino-ui-layout
description: What a window, tray panel, update notice, setup or landing page shows and in which order. Read before arranging a new screen or app.
version: 3
---

# Arranging a screen

Paths in this file are those of the kit: https://github.com/iamcino/Cino-UI. An app that
has the crate finds `src/`, `ui/` and `tools/` in it too; read the rest there.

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
object at the top; share the parts under it. The table is where to start, not
where to end: an app may choose another frame or draw its own.

## Composition

- One focal point, on a third rather than in the middle, unless the window holds
  one object only.
- Reading goes along the top, then down the left edge. The state stands at the
  start of that path, the action at its end.
- One left edge. Titles, rows and buttons that miss it by 1 or 2px look broken.
- White space is spent around the most important thing, not shared out equally.
- Text of any length: a sentence wraps and its card grows, a name may be cut.
  Look at it at 150% text.

## The small window

1. Caption: logo, name, settings gear, minimise, close.
2. One card that says the state in large words and holds the control that
   changes it. Nothing else is that large.
3. One card of rows, each an icon, a name and the current value. The value is
   visible without opening anything. A short choice opens in place
   (`MaterialRow` with `expandable`), a long list gets its own page.
4. No example of something people already know, and no tutorial.

## A large window

Take the shape from the task:

| The task | A shape that fits |
|---|---|
| Watch something run | One large chart or flow, the numbers on it, the list under it |
| Find and act on many things | Table, with a bar of actions that floats up when rows are chosen |
| Read one thing among many | List and detail; three columns when there are folders too |
| Make something | The work in the middle, inspector on the right, nothing on the left that is not used all day |
| Decide many small things | One at a time, large, with what is left to do in sight |
| See where space or time goes | Treemap, or a week to paint on |
| Settings | Groups with a live preview, or sheets whose edges show the current value |
| Know the command already | Command window: type, see, press Enter |

- **Nested lists** open in place. Lines mark the level, and a deep level keeps
  its name readable by indenting less, not by cutting the name.
- **Work in a queue:** the item at work is large, the next ones peek out behind
  it. When it is done it is ticked and the next takes its place.
- **Many steps at work:** one live line says what happens now, the ones to come
  are dimmer, and the finished ones shrink to a tick.
- **A slider with named steps** says the name of the step above it and what it
  means below. A value bubble shows only while the hand is on it.

## First run

- One question per screen, large words for the choices.
- A field is easier to fill in when the real app fills in beside it.
- A list of things to set up has one active button. The others are quiet.
- Ask for a permission at the step that needs it, and show the result there.

## Phone, tablet and web app

- The same object and the same words, but not the desktop shrunk: one task per
  screen, the action in reach of the thumb, detail as a sheet over the list.
- The choice that was a sidebar becomes a bar at the bottom, up to five places.
- On the web the first view works before any script or picture has arrived.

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
  next start. A failure says that the version in use keeps working, and shows
  "Try again" only when that can help (`failed-title`, `can-retry`).
- An update may be a present: in a season, its scene does the installing, and
  the person's own theme comes back afterwards (see "Seasons" in `cino-ui-logo`).

## Setup

- One screen, the good choice already made, so one click installs.
- The scene fills the window, edge to edge, and is made of the chosen material.
  Each theme has its own scene; none is the scene of another in other colours.
- One option next to the button. No advertising, nothing bundled, no telemetry.
- The app's mark builds itself as the work goes on. When it is done, say where
  to find the app. When it fails, say what holds it and that nothing changed.
- An upgrade says that the settings are kept.

## Landing pages (`web/landing.css`)

- One tone per app through `--cino-tone-h` and `--cino-tone-c`.
- The real window is the hero. Let people try it with made-up data.
- Say what the app does and does not do, side by side. Explain hard words where
  they stand.
- One picture holds from the hero to the end while the scenes change around it.

## Studied

What was taken is the principle, not the drawing. With thanks to the makers:
[nested tree](https://visualexplorer.app/p/when-designing-a-nested-tree-view-like-the-lunagra-09b7f1) (River Marchand),
[upload queue](https://visualexplorer.app/p/polishing-abb96d) (Akash),
[download that becomes Open](https://visualexplorer.app/p/one-word-c046ea) (Sean Galt),
[named steps](https://visualexplorer.app/p/effort-slider-interaction-claudeai-07ead4) (60fps),
[a field beside the real app](https://visualexplorer.app/p/building-our-onboarding-a-field-is-easier-to-fill--e7eb4a),
[one active step](https://visualexplorer.app/p/onboarding-steps-629cf0),
[live status line](https://visualexplorer.app/p/gradients-and-subtle-dots-visualizing-progress-add-252911).
