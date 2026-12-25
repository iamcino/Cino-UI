#!/usr/bin/env python3
"""Turn one JSON file into a talk: a PowerPoint file and a web page.

    python tools/deck.py talk.json --out DIR
    python tools/deck.py talk.json --out DIR --material paper --dark
    python tools/deck.py --selftest

The whole talk is one painting of a material, and every slide is a place in it.
The PowerPoint file moves there with Morph, the page with CSS. Words, tables and
charts stay editable; the colours are a PowerPoint theme and the fonts travel with
the file. The page is one file that needs no network and prints to PDF.

What a talk may say, slide by slide, is in docs/slides.en.md. Text that does not
fit is an error that names the slide, never a smaller letter. Needs Pillow, and
python-pptx for the PowerPoint file.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import sys
import unicodedata

ROOT = pathlib.Path(__file__).resolve().parents[1]
HOME = ROOT / "web" / "slides"
FONTS = ROOT / "ui" / "fonts" / "be-vietnam-pro"
W, H = 960, 540
SKY = 280  # open sky over the scene, as in src/draw/scene/deck.rs
LANGS = ("vi", "en")

MATERIALS = ["porcelain", "glass", "paper", "ink", "christmas", "tet", "cinder"]
NAMES = ["Porcelain", "Glass", "Paper", "Ink", "Christmas", "Tết", "Cinder"]
ROLES = ("fill", "on-fill", "ink", "ink2", "words")
# The colours of themes/*/theme.json, light then dark; the selftest compares them.
INKS = [
    ["1650b8 ffffff 101a2b 4c5a70 1650b8", "2f62c4 ffffff eff3fa a9b4c6 86b2ff"],
    ["0a58d8 ffffff 0e1626 2b3547 0a50c4", "55adff 04101f f4f7fd dbe2ee 9fd0ff"],
    ["b23a22 fffaf0 2a1c10 665039 a5341d", "f09a55 2a1003 f6ead6 c4b097 ffb878"],
    ["15161a ffffff 121317 53545a 121317", "eeeff2 0c0d10 f0f0f2 a9a9b0 f0f0f2"],
    ["b3221a ffffff 14302a 45605a a3201a", "b8281f ffffff f6f3ea b7ccc3 ffa294"],
    ["a5190f fff1d8 2b0f08 6a4130 9a1a0e", "e2a745 2c0d04 ffeccb d9b78d f2bd62"],
    ["b8380a ffffff 231c18 61564e b8380a", "f0802a 170802 f1ebe5 bfb4ab f49648"],
]
SHEET = [("fbfcfe", "19213b"), ("fafbff", "181d3c"), ("fbf4e8", "371e10"), ("f8f8f6", "1b1b23"),
         ("fcfaf5", "19312b"), ("fbf1df", "3a130c"), ("fcfaf7", "1e1a19")]
# In units of the scene, 760 wide: where the land begins, and the closing look at
# the one who lives there (left, top, zoom).
LAND = [195, 300, 190, 205, 245, 312, 290]
END = [(304, 249, 1.7), (130, 171, 1.3), (80, 40, 1.5), (0, 96, 1.2), (127, 100, 1.2), (170, 150, 1.3), (100, 150, 1.3)]
# How far the camera may wander sideways without a mountain or a swan behind the words.
ROAM = [(197, 197), (0, 20), (0, 20), (0, 20), (0, 197), (0, 197), (0, 197)]


class Wrong(ValueError):
    """The talk cannot be drawn as it is written."""


# --- the talk ----------------------------------------------------------------

KINDS = {
    "cover": ({"title"}, {"sub"}),
    "section": ({"title"}, {"sub"}),
    "words": ({"title"}, {"sub"}),
    "cards": ({"title", "cards"}, {"sub"}),
    "chart": ({"title", "chart"}, {"text"}),
    "number": ({"value", "title"}, {"text"}),
    "table": ({"title", "rows"}, {"mark"}),
    "picture": ({"title", "src", "alt"}, {"text"}),
    "end": ({"title"}, {"sub"}),
}
CHARTS = ("columns", "bars", "line")


def tell(at, what):
    raise Wrong(f"slide {at}: {what}" if at else what)


def text_of(value, lang, at, name):
    """A plain string, or one for each language."""
    if isinstance(value, dict):
        if lang not in value:
            tell(at, f"{name} has no '{lang}' text")
        value = value[lang]
    if isinstance(value, bool) or not isinstance(value, (str, int, float)) or value == "":
        tell(at, f"{name} must be text")
    return unicodedata.normalize("NFC", str(value))


def read(talk, lang, folder):
    """Check a talk and give its slides in one language."""
    if not isinstance(talk, dict) or not isinstance(talk.get("slides"), list) or not talk["slides"]:
        raise Wrong("a talk is an object with a list of 'slides'")
    extra = set(talk) - {"$schema", "title", "author", "material", "dark", "slides"}
    if extra:
        raise Wrong(f"unknown field: {', '.join(sorted(extra))}")
    out = []
    for at, s in enumerate(talk["slides"], 1):
        kind = s.get("kind") if isinstance(s, dict) else None
        if kind not in KINDS:
            tell(at, f"kind must be one of {', '.join(KINDS)}")
        need, may = KINDS[kind]
        fields = set(s) - {"kind", "notes"}
        if need - fields:
            tell(at, f"a {kind} slide needs {', '.join(sorted(need - fields))}")
        if fields - need - may:
            tell(at, f"a {kind} slide has no {', '.join(sorted(fields - need - may))}")
        new = {"kind": kind, "at": at}
        for name in ("title", "sub", "text", "value", "alt", "notes"):
            if name in s:
                new[name] = text_of(s[name], lang, at, name)
        # A short last word, or a unit, does not stand on a line of its own.
        head, _, last = new["title"].rpartition(" ")
        if head and len(last) <= 5:
            new["title"] = f"{head}\u00a0{last}"
        if kind == "cards":
            if not isinstance(s["cards"], list) or not 2 <= len(s["cards"]) <= 4:
                tell(at, "cards takes two to four")
            new["cards"] = []
            for n, c in enumerate(s["cards"], 1):
                if not isinstance(c, dict) or set(c) - {"key", "title", "text"} or "title" not in c:
                    tell(at, "a card has a title, and may have a key and a text")
                card = {"key": text_of(c.get("key", str(n)), lang, at, "key"), "title": text_of(c["title"], lang, at, "title")}
                card["text"] = text_of(c["text"], lang, at, "text") if "text" in c else ""
                if len(card["key"]) > 2:
                    tell(at, "a key holds one or two letters")
                new["cards"].append(card)
        if kind == "chart":
            new["chart"] = chart_of(s["chart"], lang, at)
        if kind == "table":
            rows = s["rows"]
            if not isinstance(rows, list) or not 2 <= len(rows) <= 8 or not all(isinstance(r, list) for r in rows):
                tell(at, "a table has two to eight rows, the first one names the columns")
            if not 2 <= len(rows[0]) <= 5 or any(len(r) != len(rows[0]) for r in rows):
                tell(at, "a table has two to five columns, the same number in every row")
            new["rows"] = [[text_of(c, lang, at, "cell") for c in r] for r in rows]
            new["mark"] = s.get("mark")
            if new["mark"] is not None and (type(new["mark"]) is not int or not 1 <= new["mark"] < len(rows)):
                tell(at, "mark is the number of a row, counted from 1 under the column names")
        if kind == "picture":
            src = text_of(s["src"], lang, at, "src")
            new["src"] = (folder / src).resolve()
            if not new["src"].is_file():
                tell(at, f"no picture at {src}")
        out.append(new)
    return out


def chart_of(c, lang, at):
    if not isinstance(c, dict) or c.get("type") not in CHARTS:
        tell(at, f"a chart has a type: {', '.join(CHARTS)}")
    if set(c) - {"type", "unit", "labels", "values", "mark", "decimals"} or not {"unit", "labels", "values"} <= set(c):
        tell(at, "a chart has type, unit, labels and values, and may have mark and decimals")
    values, labels = c["values"], c["labels"]
    if not isinstance(values, list) or not 2 <= len(values) <= 12 or not isinstance(labels, list) or len(labels) != len(values):
        tell(at, "a chart has two to twelve values and a label for each")
    if any(isinstance(v, bool) or not isinstance(v, (int, float)) or not 0 <= v < 1e12 for v in values) or not max(values) > 0:
        tell(at, "values are numbers from zero up, and one is above zero")
    mark = c.get("mark", [])
    mark = [mark] if type(mark) is int else mark
    if not isinstance(mark, list) or any(type(m) is not int or not 1 <= m <= len(values) for m in mark):
        tell(at, "mark is the number of a value, counted from 1")
    # Nothing is rounded away unless the talk asks for it.
    decimals = c.get("decimals", max(len(f"{v:.3f}".rstrip("0").partition(".")[2]) for v in values))
    if type(decimals) is not int or not 0 <= decimals <= 3:
        tell(at, "decimals is 0 to 3")
    return {"type": c["type"], "unit": text_of(c["unit"], lang, at, "unit"), "labels": [text_of(v, lang, at, "label") for v in labels],
            "values": values, "mark": [m - 1 for m in mark], "decimals": decimals}


def number(v, decimals, lang):
    s = f"{v:,.{decimals}f}"
    return s.translate(str.maketrans(",.", ".,")) if lang == "vi" else s


# --- measuring words ---------------------------------------------------------

_faces = {}


def width(text, size, bold):
    from PIL import ImageFont
    key = "SemiBold" if bold else "Regular"
    if key not in _faces:
        _faces[key] = ImageFont.truetype(str(FONTS / f"BeVietnamPro-{key}.ttf"), 100)
    return _faces[key].getlength(text) * size / 100


def lines(text, size, bold, room):
    """How many lines the words take, or 99 when one word is wider than the box."""
    n = 0
    for part in text.split("\n"):
        line, n = "", n + 1
        for word in part.split(" "):
            if width(word, size, bold) > room:
                return 99
            longer = f"{line} {word}" if line else word
            if width(longer, size, bold) > room:
                line, n = word, n + 1
            else:
                line = longer
    return n


# --- a slide as a list of things on it ---------------------------------------
# Both files are drawn from this list, so they cannot disagree. A thing is a dict
# with `is`, a box in slide pixels (960 by 540, one pixel is one point) and `n`,
# its turn to come in.

TIGHT, LOOSE = 1.15, 1.35


def words(role, box, text, size, color, bold=False, align="left", anchor="top", at=0, n=0, room=None):
    leading = TIGHT if bold else LOOSE
    fit = int(box[3] / (size * leading) + 0.05) or 1
    # Two in a hundred stay free: PowerPoint breaks lines a little earlier.
    took = lines(text, size, bold, (room or box[2]) * 0.98)
    if took > fit:
        tell(at, f"{role} is too long: “{text}” needs {'more room for one word' if took == 99 else f'{took} lines'}, {fit} fit{'s' if fit == 1 else ''}")
    return {"is": "text", "role": role, "box": box, "text": text, "size": size, "color": color, "bold": bold,
            "align": align, "anchor": anchor, "leading": leading, "n": n}


HEAD = (56, 40, 848, 42)
SIDE = (56, 96, 344, 130)
SIDE_TEXT = (56, 246, 330, 160)


def side(s):
    out = [words("title", SIDE, s["title"], 36, "sky", True, anchor="bottom", at=s["at"])]
    if "text" in s:
        out.append(words("text", SIDE_TEXT, s["text"], 18, "sky2", at=s["at"], n=1))
    return out


def things(s, lang):
    at, kind = s["at"], s["kind"]
    if kind in ("cover", "section", "end", "words"):
        size, box, under = {
            "cover": (54, (56, 46, 600, 126), (56, 188, 560, 56)),
            "words": (44, (56, 120, 760, 204), (56, 340, 640, 56)),
        }.get(kind, (44, (56, 54, 760, 104), (56, 174, 640, 56)))
        out = [words("title", box, s["title"], size, "sky", True, anchor="bottom" if kind == "words" else "top", at=at)]
        if "sub" in s:
            out.append(words("sub", under, s["sub"], 20, "sky2", at=at, n=1))
        return out
    if kind == "number":
        out = [words("value", (56, 84, 848, 140), s["value"], 120, "skywords", True, anchor="bottom", at=at),
               words("title", (56, 236, 760, 76), s["title"], 32, "sky", True, at=at, n=1)]
        if "text" in s:
            out.append(words("text", (56, 322, 640, 76), s["text"], 18, "sky2", at=at, n=2))
        return out
    if kind == "picture":
        from PIL import Image
        with Image.open(s["src"]) as im:
            w, h = im.size
        k = min(484 / w, 380 / h)
        w, h = w * k, h * k
        return side(s) + [{"is": "picture", "box": (420 + (484 - w) / 2, 80 + (380 - h) / 2, w, h), "src": s["src"], "alt": s["alt"], "n": 2}]
    if kind == "chart" and "text" in s:
        c = s["chart"]
        return side(s) + [{"is": "card", "box": (430, 100, 474, 330), "n": 0},
                          words("unit", (460, 122, 414, 24), c["unit"], 16, "ink2", at=at, n=1),
                          plot((450, 156, 434, 262), c, lang, at)]
    out = [words("title", HEAD, s["title"], 32, "sky", True, at=at)]
    if kind == "chart":
        c = s["chart"]
        return out + [{"is": "card", "box": (56, 110, 848, 376), "n": 0},
                      words("unit", (86, 132, 780, 24), c["unit"], 16, "ink2", at=at, n=1),
                      plot((76, 162, 808, 312), c, lang, at)]
    if kind == "table":
        return out + [{"is": "card", "box": (56, 106, 848, 40 + 44 * len(s["rows"])), "n": 0}, grid((82, 126, 796), s, at)]
    top = 124
    if "sub" in s:
        out.append(words("sub", (56, 90, 848, 26), s["sub"], 18, "sky2", at=at, n=1))
        top = 156
    count, gap = len(s["cards"]), 22
    w = (848 - gap * (count - 1)) / count
    # Every card is as tall as the one with the most to say.
    room = w - 48
    long = max((lines(c["text"], 16, False, room * 0.98) if c["text"] else 0) for c in s["cards"])
    heads = max(lines(c["title"], 22, True, room * 0.98) for c in s["cards"])
    if long > 5 or heads > 2:
        tell(at, "the words of a card do not fit: two lines for its title, five for its text")
    tall = 24 + 56 + 20 + heads * 26 + (8 + long * 22 if long else 0) + 24
    for i, c in enumerate(s["cards"]):
        x, n = 56 + i * (w + gap), i * 2
        out += [{"is": "card", "box": (x, top, w, tall), "n": n},
                {"is": "key", "box": (x + 24, top + 24, 56, 56), "text": c["key"], "n": n + 1},
                words("card", (x + 24, top + 100, room, heads * 26), c["title"], 22, "ink", True, at=at, n=n + 1)]
        if c["text"]:
            out.append(words("card", (x + 24, top + 108 + heads * 26, room, long * 22), c["text"], 16, "ink2", at=at, n=n + 1))
    return out


def plot(box, c, lang, at):
    w = box[2] if c["type"] == "bars" else box[2] / len(c["values"])
    for label in c["labels"]:
        if width(label, 16, False) > (w * 0.3 if c["type"] == "bars" else w - 4):
            tell(at, f"label “{label}” is too long for {len(c['values'])} values")
    # On a line a number goes to the side the line does not come from.
    v, low = c["values"], []
    for i, one in enumerate(v):
        beside = v[max(i - 1, 0):i] + v[i + 1:i + 2]
        low.append(c["type"] == "line" and sum(beside) / len(beside) > one > 0.15 * max(v))
    return {"is": "chart", "box": box, "n": 1, "low": low, "shown": [number(v, c["decimals"], lang) for v in c["values"]], **c}


def looks_numeric(cell):
    kept = [ch for ch in cell if ch.isdigit()]
    return bool(kept) and len(kept) * 2 >= len(cell.replace(" ", ""))


def grid(box, s, at):
    """Columns as wide as their words ask for, figures to the right."""
    x, y, room = box
    rows, count = s["rows"], len(s["rows"][0])
    need = [max(width(r[c], 17, True) for r in rows) + 28 for c in range(count)]
    if sum(need) > room:
        tell(at, "the table is too wide: shorten its cells")
    free = (room - sum(need)) / count
    right = [c > 0 and all(looks_numeric(r[c]) for r in rows[1:]) for c in range(count)]
    return {"is": "table", "box": (x, y, room, 44 * len(rows)), "rows": rows, "cols": [w + free for w in need], "right": right, "mark": s["mark"], "n": 1}


# --- the camera --------------------------------------------------------------

def view(x, top, zoom):
    """The part of the painting on a slide: left, top, width, height, 0 to 1."""
    w, h, tall = 760 / zoom, 760 / zoom * H / W, 500 + SKY
    return min(max(x, 0), 760 - w) / 760, min(max(top + SKY, 0), tall - h) / tall, w / 760, h / tall


def cameras(slides, k):
    """The land stays under the words, and no two slides in a row look from one place."""
    out, share = [], {"words": .80, "number": .80, "cards": .82, "chart": .88, "table": .90, "picture": .84}
    for i, s in enumerate(slides):
        if s["kind"] in ("cover", "section"):
            out.append(view(0 if i % 2 == 0 else 60, 50, 1 if s["kind"] == "cover" else 1.08))
        elif s["kind"] == "end":
            out.append(view(*END[k]))
        else:
            zoom = (1.35, 1.5, 1.25)[i % 3]
            low, high = ROAM[k]
            x = (low, high, (low + high) / 2)[i % 3]
            out.append(view(x, LAND[k] - share[s["kind"]] * 760 / zoom * H / W, zoom))
    return out


def colours(k, dark):
    own = dict(zip(ROLES, INKS[k][dark].split()))
    # The sky of Tết is red lacquer by day too, so words on it are always the light ones.
    sky = dict(zip(ROLES, INKS[k][1 if k == 5 else dark].split()))
    # By day that sky glows orange lower down, and quiet words need more light.
    quiet = "f7e2bc" if k == 5 and not dark else sky["ink2"]
    return {**own, "sky": sky["ink"], "sky2": quiet, "skywords": sky["words"], "sheet": SHEET[k][dark]}


def art(name, k, dark):
    from PIL import Image
    path = HOME / "art" / f"{name}-{MATERIALS[k]}-{'dark' if dark else 'light'}.webp"
    return Image.open(path)


def main(argv):
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("talk", nargs="?", type=pathlib.Path)
    p.add_argument("--out", type=pathlib.Path)
    p.add_argument("--lang", choices=LANGS, default="vi")
    p.add_argument("--material", choices=MATERIALS)
    p.add_argument("--dark", action="store_true", default=None)
    p.add_argument("--only", choices=("pptx", "web"))
    p.add_argument("--selftest", action="store_true")
    a = p.parse_args(argv)
    if a.selftest:
        import deck_test
        return deck_test.run()
    if not a.talk or not a.out:
        p.error("give a talk and --out")
    try:
        talk = json.loads(a.talk.read_text(encoding="utf-8"))
        slides = read(talk, a.lang, a.talk.resolve().parent)
        material = a.material or talk.get("material", "porcelain")
        material = {"ember": "cinder"}.get(material, material)  # its name up to 0.18
        if material not in MATERIALS:
            raise Wrong(f"material must be one of {', '.join(MATERIALS)}")
        k, dark = MATERIALS.index(material), int(bool(talk.get("dark") if a.dark is None else a.dark))
        title = text_of(talk.get("title", slides[0].get("title", a.talk.stem)), a.lang, 0, "title")
        scenes = [things(s, a.lang) for s in slides]
    except (Wrong, json.JSONDecodeError, OSError) as err:
        print(f"deck: {err}", file=sys.stderr)
        return 1
    info = {"title": title, "author": text_of(talk.get("author", "Cino UI"), a.lang, 0, "author"), "lang": a.lang}
    a.out.mkdir(parents=True, exist_ok=True)
    job = (slides, scenes, cameras(slides, k), k, dark, info)
    for kind in ("pptx", "web"):
        if a.only in (None, kind):
            name = f"{a.talk.stem}.{'pptx' if kind == 'pptx' else 'html'}"
            data = __import__(f"deck_{kind}").build(*job)
            (a.out / name).write_bytes(data)
            print(f"{a.out / name}  {len(data) // 1024} KB")
    return 0


if __name__ == "__main__":
    sys.modules.setdefault("deck", sys.modules[__name__])
    sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
    sys.exit(main(sys.argv[1:]))
