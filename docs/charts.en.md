# Charts

[Tiếng Việt](charts.md) · **English**

Charts that are the interface, not a picture beside it: point at them, click them, paint on them. With a [material](materials.en.md) they are made of it and answer to touch the way it does.

## Switch it on

```toml
cino-ui = { version = "0.19.0", features = ["windows", "gl", "renderer-software"] }
```

Export the global and the structs from the app's main `.slint`:

```slint
export { Material, Charts, ChartFrame, Band, Tile } from "@cino-ui";
```

Connect them once and keep what comes back for as long as the window:

```rust
let ui = MainWindow::new()?;
cino_ui::bind_materials!(ui.global::<Material>());
let _charts = cino_ui::bind_charts!(ui, Charts);
```

`bind_charts!` takes the window's rendering notifier. Slint allows one per window, so the app must not set another, and `bind_setup!` belongs in a window of its own.

## What the graphics card does

With the `gl` feature and FemtoVG the card draws the charts. How the colour arrives depends on the material:

| Material | A tile is chosen, an hour is painted |
|---|---|
| Porcelain | cobalt floods out under the glaze |
| Glass | a ripple runs to the edge, the tint behind it |
| Paper | stamped at once, the corner folds over |
| Ink | spreads along the fibres, slower and slower |
| Christmas | runs from stitch to stitch |
| Tết | polished open in rings, down to the gold leaf |

It starts where the finger is; from the keyboard, in the middle. With reduced motion the end is there at once. Nothing is drawn while nothing changes.

Without `gl`, with the software renderer or in a Windows contrast theme the charts are flat, with the same words, keys and results.

## Bands and their list

```slint
import { BandChart, Charts, SmoothRect } from "@cino-ui";

chart := BandChart {
    label: "Speed of each file";
    most: 100;
    series: [
        { label: "ubuntu.iso", text: "42 MB/s", values: [12, 30, 41, 42] },
        { label: "photos.zip", text: "13 MB/s", values: [0, 6, 12, 13] },
    ];
}
for f[i] in chart.series: HorizontalLayout {
    SmoothRect { width: 12px; height: 12px; fill: Charts.tone(i, chart.series.length); }
    Text { text: f.label + ", " + f.text; font-weight: chart.current == i ? 600 : 400; }
}
```

Give `values` the same length in every band. When a new value comes in at the end and the oldest leaves, the chart glides on by one step.

## A few numbers side by side

`StatRows` is built from the keys and grooves of the material, so it looks the same on the graphics card and the CPU and needs no `bind_charts!`. The same `rows`, shown another way by `kind`:

- `StatStyle.groove`: a groove for each row, each part as long as its number, which stands on it. For comparing rows.
- `StatStyle.abacus`: beads on a rod, a round amount each, the whole rod is `most`. For what is used out of a whole. The kit picks 1, 2 or 5 with zeros so that beads stay large enough; read it back from `bead`.
- `StatStyle.sides`: two numbers that face each other, such as in and out, before and after.

```slint
import { StatRows, StatStyle } from "@cino-ui";

disks := StatRows {
    kind: StatStyle.abacus;
    total: "640 GB";
    title: "used on three drives";
    names: ["Films", "Game", "Photos"];
    note: "Each bead is " + disks.bead + " GB";
    most: 512;
    rows: [
        { label: "Drive D", text: "340 GB", note: "of 500", parts: [140, 120, 80], texts: ["140 GB", "120 GB", "80 GB"] },
    ];
}
```

`most` is the number a full row stands for. Up to three parts in a row; put the rest together. When a number changes, set that one row in the model, so the parts run to their new place. Only a row with `details` can be clicked.

## Which one for what

- `BandChart`: parts that make one total over time, such as the speed of each file.
- `StatRows`: comparing a few numbers and what each is made of. Up to about eight rows.
- `TileMap`: choosing by size, such as what to delete. Give the small ones a list as well when there are more than twenty.
- `WeekPainter`: a schedule by the hour. Two to four brushes, the last one leaves an hour empty.

Every chart needs its numbers in words beside it. `label` names it for screen readers, and each part reads its own label and text.
