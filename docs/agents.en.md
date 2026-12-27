# Designing with Cino UI: a guide for agents

[Tiếng Việt](agents.md) · **English**

For an AI agent, or a person, who makes an interface with this kit. The first half is how to think. The second half says what to do in each case. To change the kit itself, read [AGENTS.md](../AGENTS.md).

The goal of every screen: easy to understand, explicit, impressive, and light.

## Part 1. How to think

### Start from the person, not from the parts

Before you open the component list, answer these four in one sentence each. Write them down: they decide everything after.

1. Who opens this, and what has just happened to them?
2. What must they see first?
3. What do they do here, and how often: once, daily, a hundred times a day?
4. What are they afraid of? Losing a file, paying twice, showing a password.

If you cannot answer, read the app: its README, its texts, its bug reports. Ask the person you work for only what the app cannot tell you.

### Find the thing

Every app is about something real: a road for the data, a landscape of speed, a town where the passwords live. Look for it in this order.

1. What does the app move, guard or make?
2. Which object from the real world does the same work?
3. Can the state be shown on that object? On and off, busy and done, safe and in danger.

One object, one idea. If the picture does not tell the state, it is decoration: leave it out. If the idea needs a caption to be understood, look for another one.

### An idea or a habit

A first idea is often a habit: a sidebar, four tiles, a round picture behind the title, a gradient. Test it.

| Ask | If the answer is yes |
|---|---|
| Would this screen fit any other app after changing the name? | It is a template. Go back to the thing |
| Is the same trick already on another screen of this set? | Give this one its own idea |
| Did it come from one sample you just saw? | Take the principle, drop the arrangement |
| Is it there because the space was empty? | Remove it. Empty space around the main thing is work done |

### Choose the material by its behaviour

A theme is not a set of colours. Each material has a surface, an edge, a shadow, a way to take a touch and a sound. Changing the material changes all of them, and the icon and the logo are drawn again.

| Material | It is | A touch | Good for |
|---|---|---|---|
| Porcelain | hard, glazed, cobalt under the glaze | goes down short, no bounce | calm, daily tools |
| Glass | clear, bright at the edge | lights up from the finger | a window over other work |
| Paper | rough, folded, printed in vermilion | the shadow closes, the colour is there at once | reading and writing |
| Ink | wet, drawn with a brush | spreads from the finger | quiet, few elements |
| Cinder | coal under ash | warms evenly under the hand and cools slowly | speed, power, long work |
| Christmas, Tết | wool; lacquer | from stitch to stitch; polished layer by layer | their season only |

The person who uses the app has the last word: offer the materials, do not lock one.

### Tell a story, but do not make anyone wait

Something that takes time has a beginning, a middle and an end. Follow the real work in its real order, end with one clear moment, and say the next step. A table opened ten times a day needs no plot; there the story is only that it answers.

### Words are part of the design

- Say what it does for the person, not how it is built. Cut each text once more after you think it is short.
- A button says what will happen. An error says what happened, what is still safe, and what to do.
- Do not explain what everybody knows, and do not write on the screen what the picture already says.
- Every text exists in Vietnamese and English, each written by itself, not translated word for word: `Lang.t("Đã lưu", "Saved")`.

### Read a remark for its cause

People describe what they feel, not what is wrong. Look for the cause before you change anything.

| They say | First look at | Not at |
|---|---|---|
| "Make it prettier" | the idea, the proportions, what is missing | more shadow and gradient |
| "It looks generic" | whether the app's own thing is on the screen | another accent colour |
| "It is busy" | how many things ask to be first; what moves at rest | smaller text |
| "It feels empty" | whether the main thing is too small | filling the space |
| "It looks like the other one" | the idea behind both | colours and corners |
| "The theme is bland" | which real things of that theme are missing | stronger colour |
| "It does not feel right" | the time from touch to answer, and where the answer starts | a longer animation |

Fix the cause everywhere it appears, not only where it was pointed at. Keep what was approved. A direction that was turned down does not come back under another name.

### Look, and be strict

Code that compiles is not a design that works. Draw the picture, open it and look: light and dark, each material you offer, smallest window, 150% text, both languages, and the frames in the middle of a movement. Then name the first thing the strictest person would say, and fix that. Say plainly what you only drew and what ran on a real computer.

## Part 2. What to do in each case

### Before any case

1. Read the version of `cino-ui` in the app's `Cargo.toml`. Read the docs of that version, not of `main`.
2. Use parts from [Components](components.en.md) before drawing one. Names, properties and callbacks are there; do not guess them.
3. Colours come from `Material` and `Theme`, times from `Motion`, icons from `Glyphs` or `Fluent`. A written-out colour breaks light, dark or contrast mode.

### A new app

1. Do Part 1 and write the answers into the app's design notes.
2. Copy [`examples/starter`](../examples/starter), then follow [Getting started](getting-started.en.md).
3. Pick a shape for the main window by the task. It is a menu: none is mandatory, and you may draw your own.

| The task | Start from |
|---|---|
| Set once, then forget | small window: `ModeCard` or `StateCard`, `MaterialRow`, `TrayPanel` |
| One thing among many, with places | `ThreeColumns` |
| Many things, act on several at once | `DataTable` with `selectable`, and `SelectionBar` |
| Watch something run | `BandChart`, the list below |
| Compare a few numbers and what each is made of | `StatRows` |
| Know the command already | `CommandPalette` |
| Settings that change how it looks | `PreviewStage` with `PreviewRow` |
| Few places, no sidebar | `PageTabs` |

4. Put the app's own thing at the top, drawn for this app. Share the parts below it.
5. Offer light, dark and Auto, the materials, and both languages from the first version.

```slint
import { MaterialGround, ThreeColumns, ValueLine, Glyphs, Lang } from "@cino-ui";

MaterialGround {
    columns := ThreeColumns {
        x: 20px;
        y: 60px;
        width: parent.width - 40px;
        height: parent.height - 80px;
        places: [{ label: Lang.t("Cá nhân", "Personal"), count: "64", icon: Glyphs.person }];
        items: [{ title: "GitHub", detail: "cino" }];
        VerticalLayout {
            padding: 28px;
            alignment: start;
            ValueLine { label: Lang.t("Tên đăng nhập", "Username"); value: columns.items[columns.current].detail; }
        }
    }
}
```

### A screen in an app that exists

1. Open the app and look at the screens beside the new one. Use the same edge, row height, words and place for the main button.
2. Ask first whether it needs to be a screen. A row that opens in place, a side pane or a line of text is often enough.
3. One solid button at most. What cannot be undone asks again in place.
4. Draw the empty state, the error, the slow case and the very long name. They are most of the work.

### An old interface to redo

1. List what people do there today and what already works. Nothing on that list may get lost.
2. Name the root fault in one sentence. If it is only unfinished, polish it and stop.
3. Show two or three directions that really differ, with your pick. Pictures first, code after a yes.
4. Move the kit version in its own step: run `python tools/upgrade_check.py path/to/app` and read [Upgrading](UPGRADING.en.md).
5. Compare before and after at the same size.

### A look per theme

1. Connect `bind_materials!`, see [Materials and sounds](materials.en.md). The controls then follow the material by themselves.
2. What you draw yourself must follow too. Use `MaterialSurface`, `KeyFace`, `MaterialIcon`; write a branch on `Material.kind` only where the shape itself differs.
3. The reaction starts at the point that was touched, only the touched thing answers, and with the keyboard it starts in the middle.
4. Lay all themes side by side with the text covered. Two that could be swapped are one theme too few.

### A season

1. A season is one more choice beside the materials, never forced. Afterwards the person's own choice returns. Dates come from `cino_ui::season::on`.
2. It needs its things, not only its colours: `FestiveProp`, `LightString`, `Snowfall` for Christmas. Give each a meaning where you can: a present for every finished file, lights as progress.
3. Its things stay away from text and come to rest. Snow falls once.

### A setup or an update

Use `SetupLayout`, see [Setup window](setup.en.md). One screen, the good choice already made, the scene made of the chosen material and driven by the real progress. When it fails, say what holds it and that nothing was changed.

### A web page or a web app

1. Read [the web guide](../web/README.md). Take `tokens.css`, `base.css` and the layer for the job: `components.css` for pages, `app.css` for app screens, `mobile.css` for phones.
2. Start from the nearest file in `web/examples/` and change the words.
3. A web app can wear all seven materials, see [Materials on the web](web-materials.en.md). There is no sound on the web. The page works before any script has arrived.

### A landing page

1. One app, one page, one tone. The real window is the hero; let people try it with made-up data and say that it is made up.
2. Say what the app does and does not do. Numbers only if they were measured.
3. Take only the blocks of `landing.css` that have something to show.

### An email

Follow the [email skill](../tools/skills/cino-ui-email/SKILL.md): pick a template, fill the fields, let `tools/web_email.py` check it. Never write the HTML by hand, and never invent a price, a date or a review.

### A presentation

1. Write the titles first, each a sentence that says something. Read in a row they must tell a story; until they do, build nothing.
2. Write the talk into a JSON file and let [`tools/deck.py`](slides.en.md) make the PowerPoint file and the page. When it says that text is too long, use fewer words; do not look for a way to shrink them.
3. Figures come from a real source, named in `notes`. No figures, no chart.
4. Open every slide and look before you send it, and say which program you looked with.

### A phone or a tablet

Not the desktop made smaller: one task per screen, the action within reach of the thumb, detail as a sheet. Parts: `MobileShell`, `NavBar`, `BottomSheet`, see [layout 9](layouts.en.md#9-phone-and-tablet).

### Something the kit does not have

Draw it in the app. Keep the rules of the material and of motion, give it a name for screen readers and a way to use it by keyboard. When a second app could use it, bring it back: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Before you hand it over

- [ ] The first look goes to what matters most, and the state is said in words.
- [ ] No text, icon or shadow is cut, off centre or on top of another.
- [ ] Light and dark, every material on offer, both languages, smallest window, 150% text.
- [ ] Tab reaches everything, the focus can be seen, Esc closes, a screen reader hears a name for each control.
- [ ] Text has 4.5:1 on the drawn picture. State is never told by colour alone.
- [ ] At rest nothing moves. Reduced motion goes to the end state.
- [ ] Empty, error, slow and very long content were drawn and looked at.
- [ ] Nothing invented: no made-up number, review or promise.
- [ ] You say what was drawn, what ran, and what was not tried.

## Read next

In Claude Code, one line brings all the skills below to your own project:

```
/plugin install cino-ui --marketplace iamcino/Cino-UI
```

| For | Read |
|---|---|
| Craft rules for any screen | [cino-ui-design](../tools/skills/cino-ui-design/SKILL.md) |
| Which shape for which task | [cino-ui-layout](../tools/skills/cino-ui-layout/SKILL.md) |
| How each material is made and reacts | [cino-ui-material](../tools/skills/cino-ui-material/SKILL.md) |
| Movement and sound | [cino-ui-motion](../tools/skills/cino-ui-motion/SKILL.md), [cino-ui-sound](../tools/skills/cino-ui-sound/SKILL.md) |
| Logo, app icon, tray icon | [cino-ui-logo](../tools/skills/cino-ui-logo/SKILL.md) |
