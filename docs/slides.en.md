# Presentations

[Tiếng Việt](slides.md) · **English**

One JSON file becomes two things: a PowerPoint file you can edit, and a web page that presents in the browser. The whole talk is one painting in a material of the kit, every slide is a place in it, and changing slides moves the camera to the next place.

## Make a talk

```json
{
  "title": "Báo cáo tháng 12",
  "author": "Cino",
  "material": "paper",
  "slides": [
    { "kind": "cover", "title": "Tháng 12 nhẹ hơn", "sub": "Báo cáo cho cả đội" },
    { "kind": "chart", "title": "App mẫu nhẹ đi 7,5 MB",
      "text": "Slint không còn chép lại component ở mỗi chỗ dùng.",
      "chart": { "type": "columns", "unit": "MB", "labels": ["Trước", "Sau"], "values": [34.1, 26.6], "mark": 2 },
      "notes": "Đo trên cùng một máy." },
    { "kind": "end", "title": "Hỏi gì cũng được" }
  ]
}
```

```
pip install pillow python-pptx
python tools/deck.py talk.json --out out
python tools/deck.py talk.json --out out --material ink --dark --lang en
```

The tool lives in the repository, not in your app: get the repository at a tag and run it. A sample with the main ideas: [`web/slides/specs/sample.json`](../web/slides/specs/sample.json).

- `material`: `porcelain`, `glass`, `paper`, `ink`, `christmas`, `tet`, `cinder`. `"dark": true` is the dark one. `--material` and `--dark` on the command line win over the file.
- Any text can be in two languages: `{ "vi": "…", "en": "…" }`, chosen with `--lang`.
- `--only pptx` or `--only web` when you need one of them.

## Kinds of slides

| `kind` | Needs | May have | Use it for |
|---|---|---|---|
| `cover` | `title` | `sub` | The beginning |
| `section` | `title` | `sub` | A new part |
| `words` | `title` | `sub` | One sentence to remember |
| `cards` | `title`, `cards` (2 to 4) | `sub` | A few equal points, or steps |
| `chart` | `title`, `chart` | `text` | Figures; with `text` the words stand left and the chart right |
| `number` | `value`, `title` | `text` | One number that says it all |
| `table` | `title`, `rows` (2 to 8 rows, 2 to 5 columns) | `mark` | Comparing; the first row names the columns |
| `picture` | `title`, `src`, `alt` | `text` | A screenshot, a photo |
| `end` | `title` | `sub` | The last sentence, and where to find you |

- Every slide takes `notes`: what the speaker says.
- A card has a `title`, and may have a `text` and a `key` (one or two letters on the key, its number if left out).
- A chart has a `type` (`columns`, `bars`, `line`), a `unit`, `labels` and `values`. `mark` fills one or several bars with the material and lets the others step back. `decimals` is the number of decimals; left out, your numbers stay as you wrote them.
- Text longer than its place is an error that names the slide and the lines that fit. The tool never makes the letters smaller: use fewer words, or two slides.

## The PowerPoint file

- Words, tables, charts and notes are PowerPoint's own: click and edit, and the chart has its sheet of numbers inside.
- The colours are the theme of the file, and each kind of slide is a layout. A new slide made from those layouts looks right.
- Slides change with Morph (PowerPoint 2019 and later, Microsoft 365). Older versions fade.
- Be Vietnam Pro is embedded in the file. A program that does not read embedded fonts, such as an older LibreOffice, shows another font: install the ones in `ui/fonts/be-vietnam-pro`.

## The web page

A single `.html` file that opens without a network and sends nothing anywhere.

| Key | Does |
|---|---|
| `→`, space, swipe left | Next slide |
| `←`, swipe right | Previous slide |
| `Home`, `End` | First slide, last slide |
| `F` | Full screen |
| `S` | The speaker's window: this slide, the notes, a clock, the title of the next slide. Either window moves both |

- To PDF: print the page (`Ctrl+P`) and choose "Save as PDF". One slide on each page, with all its pictures.
- For people who ask for less motion the slide simply appears and the camera stays still.

## Write a good talk

1. One idea on a slide, and the title says it: "The sample app lost 7.5 MB", not "Size".
2. Read only the titles from first to last. They must tell a story.
3. What needs more words goes into `notes`, not on the slide.
4. Every number has a source; write it in `notes`.
5. One material for the whole talk, chosen for the listeners and the room. A bright room wants the light one.

## Draw the pictures again

The painting, card, key and bars are drawn by the kit ([`src/draw/scene/deck.rs`](../src/draw/scene/deck.rs)) and kept in `web/slides/art`. When a scene or a material changes, run `python tools/deck_art.py`, then `python tools/deck.py --selftest`: it compares the colours with `ui/material.slint` and measures the contrast of the words on the painting.
