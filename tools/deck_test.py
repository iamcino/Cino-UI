"""Checks of tools/deck.py: `python tools/deck.py --selftest`. Needs Pillow and python-pptx."""

from __future__ import annotations

import io
import json
import re
import struct
import zipfile
from html.parser import HTMLParser

from lxml import etree
from PIL import Image
from pptx import Presentation
from pptx.oxml.ns import qn

import deck
import deck_pptx
import deck_web

SAMPLE = deck.HOME / "specs" / "sample.json"
# What the sample does not show.
MORE = [
    {"kind": "section", "title": "Phần hai", "sub": "Số liệu"},
    {"kind": "chart", "title": "Đường", "chart": {"type": "line", "unit": "Lượt", "labels": ["T2", "T3", "T4"], "values": [1200, 800.5, 1500]}},
    {"kind": "chart", "title": "Thanh", "chart": {"type": "bars", "unit": "MB", "labels": ["A & B", "C"], "values": [4, 9]}},
    {"kind": "picture", "title": "Hình <b>", "text": "Chữ", "src": "shot.png", "alt": 'Cửa sổ "lệnh"'},
    {"kind": "cards", "title": "Hai", "cards": [{"title": "Một"}, {"title": "Hai", "key": "H", "text": "Chữ"}]},
    {"kind": "end", "title": "Hết"},
]


def job(talk, lang, k, dark, folder):
    slides = deck.read(talk, lang, folder)
    return (slides, [deck.things(s, lang) for s in slides], deck.cameras(slides, k), k, dark,
            {"title": "T & T", "author": "A", "lang": lang})


def colours_match():
    """The slides wear the colours of the windows."""
    source = (deck.ROOT / "ui" / "material.slint").read_text(encoding="utf-8")
    for dark, name in enumerate(("light", "night")):
        block = source.split(f"<[MaterialInk]> {name}: [")[1].split("];")[0]
        rows = [" ".join(re.findall(r"#([0-9a-f]{6})", line)) for line in block.strip().splitlines()]
        assert rows == [i[dark] for i in deck.INKS], f"INKS and {name} in ui/material.slint differ"
    block = source.split("<color> sheet:")[1].split(";")[0]
    sheets = {int(k): (light, dark) for k, dark, light in re.findall(r"kind == (\d) \? \(Theme\.dark \? #(\w+) : #(\w+)\)", block)}
    dark, light = re.search(r"\n\s+: \(Theme\.dark \? #(\w+) : #(\w+)\)", block).groups()
    sheets[4] = (light, dark)
    assert [sheets[k] for k in range(7)] == deck.SHEET, "SHEET and Material.sheet differ"


def luminance(rgb):
    r, g, b = ((v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4) for v in (c / 255 for c in rgb))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def words_can_be_read(talk):
    """Contrast of the words against the part of the painting that is really behind them."""
    for k in range(7):
        for dark in (0, 1):
            painting = deck.art("painting", k, dark).convert("RGB")
            slides, scenes, cams, *_ = job(talk, "vi", k, dark, deck.HOME)
            ink = deck.colours(k, dark)
            for s, scene, (left, top, w, h) in zip(slides, scenes, cams):
                crop = (left * painting.width, top * painting.height, (left + w) * painting.width, (top + h) * painting.height)
                page = painting.crop(tuple(map(round, crop))).resize((240, 135), Image.BOX)
                for t in scene:
                    if t["is"] != "text" or not t["color"].startswith("sky"):
                        continue
                    x, y, room, tall = t["box"]
                    count = deck.lines(t["text"], t["size"], t["bold"], room * 0.98)
                    used = count * t["size"] * t["leading"]
                    y = y + tall - used if t["anchor"] == "bottom" else y
                    wide = room if count > 1 else deck.width(t["text"], t["size"], t["bold"])
                    behind = page.crop((int(x / 4), int(y / 4), int((x + wide) / 4), max(int((y + used) / 4), int(y / 4) + 1)))
                    own = luminance(bytes.fromhex(ink[t["color"]]))
                    seen = sorted((max(own, b) + 0.05) / (min(own, b) + 0.05) for b in map(luminance, behind.getdata()))
                    # One in fifty may be a star or a snowflake.
                    worst, need = seen[len(seen) // 50], 3 if t["size"] >= 24 else 4.5
                    assert worst >= need, f"{deck.MATERIALS[k]} {'dark' if dark else 'light'}, slide {s['at']}, {t['role']}: contrast {worst:.2f}"


def errors_name_the_slide():
    good = {"kind": "words", "title": "Một câu"}
    chart = {"type": "columns", "unit": "MB", "labels": ["A", "B"], "values": [1, 2]}
    for bad, says in [
        ({"kind": "poem", "title": "x"}, "kind must be"),
        ({"kind": "words"}, "needs title"),
        ({**good, "colour": "red"}, "has no colour"),
        ({**good, "title": {"en": "One"}}, "no 'vi' text"),
        ({**good, "title": "rất dài " * 40}, "too long"),
        ({**good, "title": "d" * 60}, "more room for one word"),
        ({"kind": "chart", "title": "x", "chart": {**chart, "labels": ["A"]}}, "a label for each"),
        ({"kind": "chart", "title": "x", "chart": {**chart, "values": [1, -2]}}, "from zero up"),
        ({"kind": "chart", "title": "x", "chart": {**chart, "values": [1, float("nan")]}}, "from zero up"),
        ({"kind": "chart", "title": "x", "chart": {**chart, "mark": 3}}, "counted from 1"),
        ({"kind": "table", "title": "x", "rows": [["a", "b"], ["c"]]}, "same number in every row"),
        ({"kind": "table", "title": "x", "rows": [["a", "b"], ["c " * 60, "d"]]}, "too wide"),
        ({"kind": "cards", "title": "x", "cards": [{"title": "a"}]}, "two to four"),
        ({"kind": "picture", "title": "x", "src": "none.png", "alt": "y"}, "no picture"),
    ]:
        try:
            for s in deck.read({"slides": [good, bad]}, "vi", deck.HOME):
                deck.things(s, "vi")
        except deck.Wrong as err:
            assert str(err).startswith("slide 2: ") and says in str(err), f"{err} (looked for: {says})"
        else:
            raise AssertionError(f"accepted: {bad}")


def powerpoint(made, blob):
    slides, scenes, cams, k, dark, info = made
    show = Presentation(io.BytesIO(blob))
    assert len(show.slides) == len(slides)
    for s, scene, page in zip(slides, scenes, show.slides):
        assert page.shapes.title.text_frame.text == s["title"]
        said = "\n".join(sh.text_frame.text for sh in page.shapes if sh.has_text_frame)
        for t in scene:
            if t["is"] == "text":
                assert t["text"] in said, t["text"]
            if t["is"] == "chart":
                drawn = next(sh.chart for sh in page.shapes if sh.has_chart)
                assert list(drawn.plots[0].series[0].values) == t["values"]
                assert list(drawn.plots[0].categories) == t["labels"]
                if t["type"] == "line":
                    # One label that is left out hides its number.
                    assert len(drawn._chartSpace.findall(".//" + qn("c:dLbl"))) == len(t["values"])
            if t["is"] == "table":
                table = next(sh.table for sh in page.shapes if sh.has_table)
                assert [[c.text for c in r.cells] for r in table.rows] == t["rows"]
        assert not [h for h in page.placeholders if not h.text_frame.text], "an empty placeholder was left on a slide"
        assert ("notes" in s) == page.has_notes_slide
        first = page.shapes[0]
        assert first.name == "!!painting" and abs(1 - first.crop_left - first.crop_right - cams[s["at"] - 1][2]) < 1e-4
    with zipfile.ZipFile(io.BytesIO(blob)) as z:
        fonts = [n for n in z.namelist() if n.endswith(".fntdata")]
        assert len(fonts) == 2
        for name in fonts:
            font(z.read(name))
        root = etree.fromstring(z.read("ppt/presentation.xml"))
        order = [etree.QName(e).localname for e in root]
        assert order.index("embeddedFontLst") == order.index("notesSz") + 1
        assert sum("morph" in z.read(n).decode() for n in z.namelist() if re.fullmatch(r"ppt/slides/slide\d+\.xml", n)) == len(slides)


def font(blob):
    """Read an embedded font the way its format is written down."""
    whole, size, version, flags = struct.unpack("<4I", blob[:16])
    assert whole == len(blob) and version == 0x00020001 and flags == 0
    assert struct.unpack("<H", blob[34:36])[0] == 0x504C
    at, names = 80, []
    for _ in range(5):
        length = struct.unpack("<H", blob[at + 2:at + 4])[0]
        names.append(blob[at + 4:at + 4 + length].decode("utf-16-le"))
        at += 4 + length
    assert at + size == whole and blob[at:at + 4] == b"\0\1\0\0"
    assert names[0] in (deck_pptx.TITLE_FACE, deck_pptx.TEXT_FACE) and names[1] == "Regular", names


class Page(HTMLParser):
    def __init__(self):
        super().__init__()
        self.words, self.links, self.alts, self.count = [], [], [], 0

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        self.count += a.get("class") == "slide"
        self.links += [a[n] for n in ("src", "href") if n in a]
        self.alts += [a["alt"]] if "alt" in a else []

    def handle_data(self, data):
        self.words.append(data)


def web(made, blob):
    slides, scenes = made[0], made[1]
    text = blob.decode("utf-8")
    page = Page()
    page.feed(text)
    assert page.count == len(slides)
    for scene in scenes:
        for t in scene:
            if t["is"] == "text":
                assert t["text"] in page.words, t["text"]
            if t["is"] == "picture":
                assert t["alt"] in page.alts
    # One file that asks the network for nothing.
    assert all(link.startswith("data:") for link in page.links)
    assert not re.findall(r"url\((?!data:)", text)


def run():
    import pathlib
    import tempfile
    talk = json.loads(SAMPLE.read_text(encoding="utf-8"))
    colours_match()
    errors_name_the_slide()
    assert deck.number(1234.5, 1, "vi") == "1.234,5" and deck.number(1234.5, 1, "en") == "1,234.5"
    words_can_be_read(talk)
    with tempfile.TemporaryDirectory() as tmp:
        folder = pathlib.Path(tmp)
        Image.new("RGB", (320, 200), "#336699").save(folder / "shot.png")
        for what, lang, k, dark in ((talk, "vi", 4, 0), (talk, "en", 5, 1), ({"slides": MORE}, "vi", 0, 1), ({"slides": MORE}, "vi", 3, 0)):
            made = job(what, lang, k, dark, folder)
            powerpoint(made, deck_pptx.build(*made))
            web(made, deck_web.build(*made))
    print("deck selftest passed")
    return 0
