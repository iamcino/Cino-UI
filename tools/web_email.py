#!/usr/bin/env python3
"""Write web/email/: email templates in the kit's look.

    python tools/web_email.py                     # write web/email/
    python tools/web_email.py --check             # fail if web/email/ is stale
    python tools/web_email.py --selftest
    python tools/web_email.py --spec my.json --out DIR    # one mail of your own
    python tools/web_email.py --design DIR        # pages to look at or import into Figma

Options for --spec, --out and --design: `--values FILE` fills the {{names}}
from JSON ({"vi": {...}, "en": {...}}), `--accent purple` changes the colour,
`--material porcelain` (or glass, paper, ink, christmas, tet, cinder) makes the
mail of that material, with its scene at the foot. `--art` cuts those scenes.
--design shows sample.json, or the name in brackets, where no value is given.

A mail is a short JSON file of blocks: see web/email/README.md and the ones in
web/email/specs/. This tool turns it into HTML and plain text, and says what is
wrong with it by block number.

Mail programs do not share the web's CSS: Gmail drops flex and grid, and
classic Outlook lays a mail out with Word. So a mail is tables with inline
styles and literal colours, and the colours come from ui/theme.slint through
the same evaluator as web/tokens.css. Dark colours sit in <style> blocks of
their own: a program that does not know them drops that block only.
"""

from __future__ import annotations

import base64
import html
import json
import pathlib
import re
import shutil
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import contrast  # noqa: E402
import web_tokens  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / "web" / "email"
SPECS = OUT / "specs"
LANGS = ("vi", "en")
FONT = "'Segoe UI', -apple-system, BlinkMacSystemFont, Roboto, Helvetica, Arial, sans-serif"
WIDTH = 600
SCENE = (600, 188)  # shown; the file is twice that
MAX_BYTES = 60_000
MAX_BLOCKS = 14
MAX_SUBJECT = 60
LABEL = {"vi": "[QC] ", "en": "[AD] "}

# Text colours and the surfaces they are drawn on, checked at 4.5:1.
PAIRS = [
    ("text", "card"), ("text2", "card"), ("link", "card"), ("text", "alt"), ("text2", "alt"),
    ("link", "alt"), ("text2", "bg"), ("link", "bg"), ("text", "bg"), ("on-btn", "btn"),
]


# --- colours ---------------------------------------------------------------

def _hex(rgb) -> str:
    return "#%02x%02x%02x" % tuple(round(v) for v in rgb)


def palette(dark: bool, accent: str) -> dict:
    """Opaque colours: mail programs handle alpha differently. `accent` is one of the
    accents of the kit, or the name of a material."""
    if accent in MATERIALS:
        return material_palette(dark, accent)
    s = web_tokens.scope(contrast.ThemeModel(web_tokens.THEME.read_text(encoding="utf-8")),
                         dark, web_tokens.ACCENTS[accent])
    card = s["group"].rgb

    def over(name, under=card):
        return _hex(contrast.composite(s[name].rgb, s[name].a, under))

    return {
        "bg": over("window-bg"), "card": over("group"), "alt": over("group-alt"),
        "text": over("label"), "text2": over("label2"), "line": over("separator"),
        "link": over("accent-text"), "btn": over("accent-fill"), "on-btn": over("on-accent"),
    }


def materials() -> dict[str, dict]:
    """The finished themes, by name: themes/<id>/theme.json."""
    found = {p.parent.name: json.loads(p.read_text(encoding="utf-8")) for p in sorted((ROOT / "themes").glob("*/theme.json"))}
    return {k: t for k, t in found.items() if t.get("state") == "done"}


MATERIALS = materials()


def mix(a: str, b: str, k: float) -> str:
    """`k` of the way from one colour to the other."""
    return _hex([x + (y - x) * k for x, y in zip(contrast.parse_hex(a)[0], contrast.parse_hex(b)[0])])


def material_palette(dark: bool, name: str) -> dict:
    theme = MATERIALS[name]
    c = theme["colours"]["dark" if dark else "light"]
    if "fill" not in c:  # coal has the colour of its flame: embers by day, a flame by night
        ember, flame = theme["flames"]["orange"]["heat"][1:3]
        c = {**c, "fill": flame if dark else ember, "on-fill": "#1f0b03" if dark else "#ffffff", "words": flame if dark else ember}
    sheet, ink = c["sheet"], c["ink"]
    return {
        "bg": mix(sheet, "#000000", 0.34) if dark else mix(sheet, mix(ink, c["fill"], 0.3), 0.065),
        "card": sheet, "alt": mix(sheet, ink, 0.055 if dark else 0.04), "text": ink, "text2": c["ink2"],
        "line": mix(sheet, ink, 0.17), "link": c["words"], "btn": c["fill"], "on-btn": c["on-fill"],
        "edge": EDGES[name](c["fill"], c["on-fill"]),
    }


# The edge of a button, which is where a material shows first: glaze that gathers at the
# foot, a lit rim, the cut side of card, a stitch, a line of gold. Ink and coal have none.
EDGES = {
    "porcelain": lambda fill, on: mix(fill, "#04102e", 0.45), "glass": lambda fill, on: mix(fill, "#ffffff", 0.55),
    "paper": lambda fill, on: mix(fill, "#2a1003", 0.42), "ink": lambda fill, on: fill,
    "christmas": lambda fill, on: mix(fill, on, 0.62), "tet": lambda fill, on: "#e2a745" if on.startswith("#f") else "#8f180d",
    "cinder": lambda fill, on: fill,
}
# How that edge is drawn on the cell and on the link inside it. No program needs it to
# show the button: Outlook draws the plain cell.
BUTTONS = {
    "porcelain": ("border-bottom:3px solid {edge};", ""), "glass": ("border:1px solid {edge};", ""),
    "paper": ("border-bottom:2px solid {edge};", ""), "ink": ("", ""),
    "christmas": ("padding:4px;", "border:1px dashed {edge};border-radius:7px;"),
    "tet": ("padding:3px;", "border:1px solid {edge};border-radius:4px;"), "cinder": ("", ""),
}


# --- specs -----------------------------------------------------------------

# Block type: (what it is for, required keys, optional keys). A key's kind is
# text, url, bool, a tuple of allowed words, or a list of such dicts.
PRODUCT = {"name": "text", "price": "text", "image": "url"}
BLOCKS = {
    "eyebrow": ("A small line above the title", {"text": "text"}, {}),
    "title": ("The one heading of the mail", {"text": "text"}, {}),
    "heading": ("A heading further down", {"text": "text"}, {}),
    "text": ("A paragraph", {"text": "text"}, {}),
    "note": ("Small print: terms, help, a promise", {"text": "text"}, {}),
    "button": ("The main action, one at most", {"label": "text", "url": "url"}, {}),
    "link": ("A second, quieter action", {"label": "text", "url": "url"}, {}),
    "image": ("A wide picture, 1104x620", {"src": "url", "alt": "text"}, {}),
    "list": ("Two to four points", {"items": [{"title": "text", "text": "text"}]}, {"numbered": "bool"}),
    "facts": ("Labels and values: price, date, code", {"rows": [{"label": "text", "value": "text"}]}, {}),
    "stats": ("Two or three big numbers", {"items": [{"value": "text", "label": "text"}]}, {}),
    "story": ("A linked headline with one line of text", {"title": "text", "text": "text", "url": "url"}, {}),
    "products": ("Products: rows with a price, or a grid of two a row", {"items": [PRODUCT]}, {"layout": ("rows", "grid")}),
    "choices": ("One answer per row, two to six", {"options": [{"label": "text", "url": "url"}]}, {}),
    "score": ("0 to 10. The number is added to the end of url", {"url": "url"}, {}),
    "signature": ("Who wrote a letter", {"name": "text", "role": "text"}, {}),
}
OPTIONAL_IN_LIST = {"products": {"url": "url"}}
COUNTS = {"list": (1, 5), "facts": (1, 8), "stats": (2, 3), "products": (1, 8), "choices": (2, 6)}
TOP = {"use": "text", "group": "text", "advertising": "bool", "subject": "text", "preheader": "text"}
ACTIONS = {"button", "link", "story", "choices", "score", "products"}
URL = re.compile(r"^(https://[^\s\"<>]+|\{\{[a-z][a-z0-9_]*\}\}[\w./?=&%-]*)$")


def pick(value, lang: str) -> str:
    return value[lang] if isinstance(value, dict) else value


def spec_problems(spec: dict) -> list[str]:
    """What is wrong with a spec, one line each, by the path of the value."""
    bad: list[str] = []

    def value(where, v, kind):
        if kind == "bool":
            if not isinstance(v, bool):
                bad.append(f"{where}: must be true or false")
        elif isinstance(kind, tuple):
            if v not in kind:
                bad.append(f"{where}: must be one of {', '.join(kind)}")
        elif kind == "url":
            if not isinstance(v, str) or not URL.match(v):
                bad.append(f'{where}: must be an https:// address or a field such as "{{{{cta_url}}}}"')
        else:
            if isinstance(v, dict) and set(v) != set(LANGS):
                bad.append(f'{where}: needs both "vi" and "en"')
                return
            texts = list(v.values()) if isinstance(v, dict) else [v]
            if not all(isinstance(x, str) and x.strip() for x in texts):
                bad.append(f'{where}: must be text, or {{"vi": text, "en": text}}')
                return
            if any(re.search(r"[\u2013\u2014]", x) for x in texts):
                bad.append(f"{where}: use a comma or a full stop, not a long dash")
            if any(re.search(r"<\w", x) for x in texts):
                bad.append(f"{where}: plain text only, no HTML")
            if any(re.search(r"!\s*!", x) for x in texts):
                bad.append(f"{where}: one exclamation mark at most")
            if isinstance(v, dict) and names_in(v["vi"]) != names_in(v["en"]):
                bad.append(f"{where}: vi and en use different fields")

    def keys(where, d, need, may):
        if not isinstance(d, dict):
            bad.append(f"{where}: must be an object")
            return False
        for k in need:
            if k not in d:
                bad.append(f'{where}: "{k}" is missing')
        for k in d:
            if k not in need and k not in may:
                bad.append(f'{where}: unknown "{k}", use {", ".join([*need, *may])}')
        return True

    if not keys("spec", spec, {**TOP, "blocks": 0}, {"$schema": 0, "opt_out": "bool"}):
        return bad
    for k, kind in {**TOP, "opt_out": "bool"}.items():
        if k in spec:
            value(k, spec[k], kind)
    blocks = spec.get("blocks")
    if not isinstance(blocks, list) or not blocks:
        return bad + ["blocks: must be a list of blocks"]
    for i, b in enumerate(blocks):
        where = f"blocks[{i}]"
        kind = b.get("type") if isinstance(b, dict) else None
        if kind not in BLOCKS:
            bad.append(f"{where}: type must be one of {', '.join(BLOCKS)}")
            continue
        where += f" ({kind})"
        _, need, may = BLOCKS[kind]
        keys(where, {k: v for k, v in b.items() if k != "type"}, need, may)
        for k, want in {**need, **may}.items():
            if k not in b:
                continue
            if not isinstance(want, list):
                value(f"{where}.{k}", b[k], want)
                continue
            low, high = COUNTS[kind]
            if not isinstance(b[k], list) or not low <= len(b[k]) <= high:
                bad.append(f"{where}.{k}: needs {low} to {high} entries")
                continue
            extra = OPTIONAL_IN_LIST.get(kind, {})
            for n, entry in enumerate(b[k]):
                if keys(f"{where}.{k}[{n}]", entry, want[0], extra):
                    for name, sub in {**want[0], **extra}.items():
                        if name in entry:
                            value(f"{where}.{k}[{n}].{name}", entry[name], sub)
        if kind == "products" and b.get("layout") == "grid" and isinstance(b.get("items"), list) and len(b["items"]) % 2:
            bad.append(f"{where}.items: a grid needs an even number")
    kinds = [b.get("type") for b in blocks if isinstance(b, dict)]
    if kinds.count("title") != 1:
        bad.append("blocks: needs exactly one title")
    if kinds.count("button") > 1:
        bad.append("blocks: one button at most, make the others a link")
    if not ACTIONS & set(kinds):
        bad.append("blocks: nothing to act on, add a button, link, choices or score")
    if len(blocks) > MAX_BLOCKS:
        bad.append(f"blocks: {len(blocks)} blocks, {MAX_BLOCKS} at most. Send less, or link to a page")
    if spec.get("advertising") is True and spec.get("opt_out") is False:
        bad.append("opt_out: advertising mail always has one")
    if not bad:
        for lang in LANGS:
            line = pick(spec["subject"], lang)
            if line.lstrip().startswith("["):
                bad.append("subject: leave the [QC] or [AD] label out, advertising adds it")
                break
            if len(re.sub(r"\{\{\w+\}\}", "", line)) > MAX_SUBJECT:
                bad.append(f"subject: over {MAX_SUBJECT} characters in {lang}")
    return bad


def spec_schema() -> dict:
    """JSON Schema of a spec, for editors and for tools that write one."""
    text = {"anyOf": [{"type": "string"}, {"type": "object", "properties": {k: {"type": "string"} for k in LANGS},
                                           "required": list(LANGS), "additionalProperties": False}]}

    def one(kind):
        if kind == "bool":
            return {"type": "boolean"}
        if kind == "url":
            return {"type": "string", "pattern": URL.pattern}
        return {"enum": list(kind)} if isinstance(kind, tuple) else {"$ref": "#/$defs/text"}

    def obj(need, may, kind=None):
        props = {"type": {"const": kind}} if kind else {}
        for k, want in {**need, **may}.items():
            if isinstance(want, list):
                low, high = COUNTS[kind]
                props[k] = {"type": "array", "minItems": low, "maxItems": high, "items": obj(want[0], OPTIONAL_IN_LIST.get(kind, {}))}
            else:
                props[k] = one(want)
        return {"type": "object", "properties": props, "required": [*(["type"] if kind else []), *need], "additionalProperties": False}

    return {
        "$schema": "https://json-schema.org/draft/2020-12/schema", "title": "Cino UI email", "type": "object",
        "properties": {"$schema": {"type": "string"}, **{k: one(v) for k, v in TOP.items()}, "opt_out": {"type": "boolean"},
                       "blocks": {"type": "array", "minItems": 1, "maxItems": MAX_BLOCKS, "items": {"oneOf": [
                           {"description": why, **obj(need, may, kind)} for kind, (why, need, may) in BLOCKS.items()]}}},
        "required": [*TOP, "blocks"], "additionalProperties": False, "$defs": {"text": text},
    }


def load_specs() -> dict[str, dict]:
    """The kit's own templates, by group and then by name."""
    order = ["joining", "news", "offers", "after", "surveys"]
    specs = {f.stem: json.loads(f.read_text(encoding="utf-8")) for f in SPECS.glob("*.json")}
    return dict(sorted(specs.items(), key=lambda kv: (order.index(kv[1]["group"]), kv[0])))


# --- parts -----------------------------------------------------------------

class Mail:
    """Collects one mail as HTML rows and as plain text."""

    def __init__(self, lang: str, colors: dict, material: str | None = None):
        self.lang, self.c = lang, colors
        corners = MATERIALS[material]["corners"] if material else {"card": 12, "well": 12, "key": 8, "small": 8}
        self.big, self.well = corners["card"], corners["well"]
        # A stroke of ink ends a little differently on every side.
        self.key = "13px 9px 14px 8px" if material == "ink" else f"{corners['key']}px"
        self.edge, self.inner = (x.format(**colors) for x in BUTTONS[material]) if material else ("", "")
        self.rows: list[str] = []
        self.text: list[str] = []
        self.last = self.block = ""

    def draw(self, blocks: list[dict]) -> None:
        for block in blocks:
            self.block = block["type"]
            args = {k: self.local(v) for k, v in block.items() if k != "type"}
            getattr(self, "b_" + block["type"])(**args)
            self.last = block["type"]

    def local(self, v):
        """The value in this mail's language, all the way down."""
        if isinstance(v, dict) and set(v) == set(LANGS):
            return v[self.lang]
        if isinstance(v, dict):
            return {k: self.local(x) for k, x in v.items()}
        return [self.local(x) for x in v] if isinstance(v, list) else v

    def t(self, vi: str, en: str) -> str:
        return vi if self.lang == "vi" else en

    def row(self, inner: str, top: int = 0, bottom: int = 0) -> None:
        self.rows.append(f'<tr><td class="e-pad" data-figma-name="{self.block.capitalize()}" style="padding:{top}px 24px {bottom}px 24px;">\n{inner}\n</td></tr>')

    def style(self, size: int, color: str, line: float = 1.5, weight: int = 400) -> str:
        return (f"margin:0;font-family:{FONT};font-size:{size}px;line-height:{round(size * line)}px;"
                f"font-weight:{weight};color:{self.c[color]};")

    def link(self, label: str, url: str, extra: str = "") -> str:
        return (f'<a class="e-link" href="{url}" style="color:{self.c["link"]};'
                f'text-decoration:underline;{extra}">{html.escape(label)}</a>')

    def b_eyebrow(self, text: str) -> None:
        self.row(f'<p class="e-text2" style="{self.style(14, "text2", weight=600)}">{html.escape(text)}</p>', 24)
        self.text.append(text)

    def b_title(self, text: str) -> None:
        self.row(f'<h1 class="e-text" style="{self.style(28, "text", 1.25, 700)}">{html.escape(text)}</h1>', 4 if self.last == "eyebrow" else 24)
        self.text += [text, "=" * min(len(text), 60)]

    def b_heading(self, text: str) -> None:
        self.row(f'<h2 class="e-text" style="{self.style(20, "text", 1.3, 600)}">{html.escape(text)}</h2>', 32)
        self.text += ["", text, "-" * min(len(text), 60)]

    def b_text(self, text: str) -> None:
        top = {"title": 12, "heading": 8}.get(self.last, 16)
        self.row(f'<p class="e-text" style="{self.style(16, "text")}">{html.escape(text)}</p>', top)
        self.text += ["", text]

    def b_note(self, text: str) -> None:
        top = {"note": 8, "button": 24}.get(self.last, 16)
        self.row(f'<p class="e-text2" style="{self.style(14, "text2")}">{html.escape(text)}</p>', top)
        self.text += ["", text]

    def b_signature(self, name: str, role: str) -> None:
        self.row(f'<p class="e-text" style="{self.style(16, "text", weight=600)}">{html.escape(name)}</p>\n'
                 f'<p class="e-text2" style="{self.style(14, "text2")}">{html.escape(role)}</p>', 16)
        self.text += ["", name, role]

    def b_button(self, label: str, url: str) -> None:
        c = self.c
        self.text += ["", f"{label}: {url}"]
        self.row(
            '<table role="presentation" class="e-full" cellpadding="0" cellspacing="0" border="0"><tr>'
            f'<td class="e-btn" data-figma-name="Button" align="center" bgcolor="{c["btn"]}" style="background-color:{c["btn"]};'
            f'border-radius:{self.key};{self.edge}mso-padding-alt:12px 24px;"><a class="e-btn-a" href="{url}" '
            f'style="display:block;{self.inner}padding:12px 24px;font-family:{FONT};font-size:16px;line-height:24px;'
            f'font-weight:600;color:{c["on-btn"]};text-decoration:none;">{html.escape(label)}</a></td></tr></table>', 24)

    def b_link(self, label: str, url: str) -> None:
        self.row(f'<p style="{self.style(16, "text")}">' + self.link(label, url, "display:inline-block;padding:10px 0;") + "</p>", 4)
        self.text += ["", f"{label}: {url}"]

    def b_image(self, src: str, alt: str) -> None:
        w = WIDTH - 48
        self.row(f'<img class="e-img e-alt" data-figma-name="Picture" src="{src}" width="{w}" height="310" alt="{html.escape(alt)}" '
                 f'style="display:block;width:100%;max-width:{w}px;height:auto;border:0;border-radius:{self.well}px;'
                 f'background-color:{self.c["alt"]};font-family:{FONT};font-size:14px;line-height:21px;color:{self.c["text2"]};">', 24)

    def b_list(self, items: list[dict], numbered: bool = False) -> None:
        for i, item in enumerate(items, 1):
            mark, head, body = f"{i}. " if numbered else "", item["title"], item["text"]
            self.row(f'<h3 class="e-text" style="{self.style(16, "text", weight=600)}">{mark}{html.escape(head)}</h3>\n'
                     f'<p class="e-text2" style="{self.style(16, "text2")}">{html.escape(body)}</p>', 20 if i == 1 else 16)
            self.text += ["", f"{mark or '- '}{head}", f"  {body}"]

    def b_facts(self, rows: list[dict]) -> None:
        """A small data table: a real one, with row headers for screen readers."""
        c, out = self.c, []
        self.text.append("")
        for i, item in enumerate(rows):
            k, v = item["label"], item["value"]
            line = "" if i == 0 else f'border-top:1px solid {c["line"]};'
            out.append(
                f'<tr><th class="e-text2 e-line" scope="row" align="left" valign="top" width="36%" style="{line}padding:12px 8px 12px 16px;'
                f'{self.style(14, "text2")}text-align:left;">{html.escape(k)}</th>'
                f'<td class="e-text e-line" valign="top" style="{line}padding:12px 16px 12px 8px;{self.style(16, "text", weight=600)}">{html.escape(v)}</td></tr>')
            self.text.append(f"{k}: {v}")
        self.row(f'<table class="e-alt" data-figma-name="Details" width="100%" cellpadding="0" cellspacing="0" border="0" bgcolor="{c["alt"]}" '
                 f'style="width:100%;border-collapse:separate;background-color:{c["alt"]};border-radius:{self.well}px;">\n' + "\n".join(out) + "\n</table>", 24)

    def b_score(self, url: str) -> None:
        """0 to 10. The squares wrap by themselves, so no phone has to scroll."""
        c, cells = self.c, []
        self.text.append("")
        for n in range(11):
            name = self.t(f"Chấm {n} trên 10", f"Rate {n} out of 10")
            cells.append(
                f'<!--[if mso]><td width="44" height="44" align="center" bgcolor="{c["alt"]}"><![endif]-->'
                f'<a class="e-cell e-text e-line" data-figma-name="Score {n}" href="{url}{n}" aria-label="{name}" style="display:inline-block;width:42px;margin:0 6px 6px 0;'
                f'border:1px solid {c["line"]};border-radius:{min(self.well, 8)}px;background-color:{c["alt"]};text-align:center;text-decoration:none;'
                f'font-family:{FONT};font-size:16px;line-height:42px;font-weight:600;color:{c["text"]};">{n}</a>'
                '<!--[if mso]></td><td width="5"></td><![endif]-->')
            self.text.append(f"{n}: {url}{n}")
        self.row('<!--[if mso]><table role="presentation" cellpadding="0" cellspacing="0" border="0"><tr><![endif]-->'
                 '<div data-figma-name="Numbers 0-10" style="font-size:0;line-height:0;">' + "".join(cells) + "</div>"
                 "<!--[if mso]></tr></table><![endif]-->", 24)

    def b_choices(self, options: list[dict]) -> None:
        """One full-width row per answer: the words carry the meaning, not a colour or a face."""
        c = self.c
        self.text.append("")
        for i, option in enumerate(options):
            label, url = option["label"], option["url"]
            self.text.append(f"{label}: {url}")
            self.row(
                '<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="width:100%;border-collapse:separate;"><tr>'
                f'<td class="e-alt e-line" data-figma-name="Choice" bgcolor="{c["alt"]}" style="background-color:{c["alt"]};border:1px solid {c["line"]};border-radius:{min(self.well, 8)}px;'
                f'mso-padding-alt:11px 16px;"><a class="e-text" href="{url}" style="display:block;padding:11px 16px;font-family:{FONT};'
                f'font-size:16px;line-height:24px;font-weight:600;color:{c["text"]};text-decoration:none;">{html.escape(label)}</a></td></tr></table>',
                24 if i == 0 else 8)

    def thumb(self, src: str, size: int) -> str:
        """The name stands next to the picture, so the picture itself stays silent."""
        return (f'<img class="e-alt" data-figma-name="Product picture" src="{src}" width="{size}" height="{size}" alt="" style="display:block;'
                f'width:100%;max-width:{size}px;height:auto;border:0;border-radius:8px;background-color:{self.c["alt"]};">')

    def b_products(self, items: list[dict], layout: str = "rows") -> None:
        def name(p, extra=""):
            label = self.link(p["name"], p["url"], f"display:inline-block;padding:10px 0;{extra}") if "url" in p else html.escape(p["name"])
            return f'<p class="e-text" style="{self.style(16, "text", weight=600)}">{label}</p>'

        def price(p):
            return f'<p class="e-text2" style="{self.style(16, "text2")}">{html.escape(p["price"])}</p>'

        if layout == "grid":  # two a row, on phones too: names and prices stay easy to compare
            for n in range(0, len(items), 2):
                cells = "".join(
                    f'<td data-figma-name="Product" width="50%" valign="top" style="padding:{pad};">{self.thumb(p["image"], 268)}<div style="height:4px;line-height:4px;font-size:0;">&nbsp;</div>{name(p)}{price(p)}</td>'
                    for p, pad in zip(items[n:n + 2], ("0 8px 0 0", "0 0 0 8px")))
                self.row('<table role="presentation" data-figma-name="Products" width="100%" cellpadding="0" cellspacing="0" border="0" '
                         f'style="width:100%;table-layout:fixed;"><tr>{cells}</tr></table>', 24)
        else:
            for n, p in enumerate(items):
                line = "" if n == len(items) - 1 else f'border-bottom:1px solid {self.c["line"]};'
                self.row('<table role="presentation" data-figma-name="Product" width="100%" cellpadding="0" cellspacing="0" border="0" style="width:100%;border-collapse:separate;"><tr>'
                         f'<td class="e-line" width="80" valign="middle" style="{line}padding:12px 16px 12px 0;">{self.thumb(p["image"], 64)}</td>'
                         f'<td class="e-line" valign="middle" style="{line}padding:12px 0;">{name(p)}{price(p)}</td></tr></table>', 12 if n == 0 else 0)
        for p in items:
            self.text += ["", f'{p["name"]}: {p["price"]}'] + ([p["url"]] if "url" in p else [])

    def b_stats(self, items: list[dict]) -> None:
        c, wide = self.c, 100 // len(items)
        cells = "".join(
            f'<td class="e-stack" valign="top" width="{wide}%" style="padding:16px 4px 16px 16px;"><p class="e-text" style="{self.style(20, "text", 1.3, 700)}">{html.escape(x["value"])}</p>'
            f'<p class="e-text2" style="{self.style(14, "text2")}">{html.escape(x["label"])}</p></td>' for x in items)
        self.row(f'<table role="presentation" class="e-alt" data-figma-name="Stats" width="100%" cellpadding="0" cellspacing="0" border="0" bgcolor="{c["alt"]}" '
                 f'style="width:100%;table-layout:fixed;border-collapse:separate;background-color:{c["alt"]};border-radius:{self.well}px;"><tr>{cells}</tr></table>', 24)
        self.text += [""] + [f'{x["label"]}: {x["value"]}' for x in items]

    def b_story(self, title: str, text: str, url: str) -> None:
        self.row(f'<h3 class="e-text" style="{self.style(16, "text", weight=600)}">'
                 + self.link(title, url, "display:inline-block;padding:10px 0;") + "</h3>\n"
                 f'<p class="e-text2" style="{self.style(16, "text2")}">{html.escape(text)}</p>', 12)
        self.text += ["", title, text, url]


def footer(m: Mail, opt_out: bool = True) -> tuple[str, str]:
    """Why you got this, who sent it, how to stop it, in that order: Decree
    91/2020 (articles 19 and 20) wants the sender right before the opt-out.
    A mail to someone who is not on the list has nothing to opt out of."""
    t, p = m.t, m.style(14, "text2")
    why = t("Bạn nhận thư này vì {{reason}}.", "You get this email because {{reason}}.")
    sender = ["{{sender_name}}", "{{sender_address}}",
              t("Điện thoại: ", "Phone: ") + "{{sender_phone}}", "Email: {{sender_email}}", "Web: {{sender_site}}"]
    right = t("Bạn có thể từ chối mọi email quảng cáo của {{sender_name}} bất cứ lúc nào: bấm một liên kết dưới đây, trả lời thư này, hoặc gọi số ở trên.",
              "You can refuse all advertising email from {{sender_name}} at any time: use a link below, reply to this email, or call the number above.")
    stop, less = t("Hủy nhận tất cả", "Unsubscribe from all"), t("Chọn loại thư hoặc nhận ít hơn", "Choose topics or get fewer")
    tap = "display:inline-block;padding:12px 16px 12px 0;"
    choice = (f'<p class="e-text2" style="{p}padding-top:12px;">{right}</p>\n'
              f'<p class="e-text2" style="{p}">' + m.link(stop, "{{unsubscribe_url}}", tap) + " " + m.link(less, "{{preferences_url}}", tap) + "</p>\n") if opt_out else ""
    rows = (f'<tr><td class="e-pad" data-figma-name="Footer" style="padding:24px 24px 32px 24px;">\n'
            f'<p class="e-text2" style="{p}">{why}</p>\n'
            f'<p class="e-text2" style="{p}padding-top:12px;">' + "<br>".join(sender) + "</p>\n" + choice + "</td></tr>")
    text = ["", "--", why, "", *sender]
    if opt_out:
        text += ["", right, f"{stop}: {{{{unsubscribe_url}}}}", f"{less}: {{{{preferences_url}}}}"]
    return rows, "\n".join(text)


# --- pages -----------------------------------------------------------------

def subject(spec: dict, lang: str) -> str:
    return (LABEL[lang] if spec["advertising"] else "") + pick(spec["subject"], lang)


def dark_rules(d: dict, prefix: str = "") -> str:
    rules = [
        (".e-bg", f"background-color:{d['bg']}"), (".e-card", f"background-color:{d['card']}"), (".e-alt", f"background-color:{d['alt']}"),
        (".e-cell", f"background-color:{d['alt']}"), (".e-text", f"color:{d['text']}"), (".e-text2", f"color:{d['text2']}"),
        (".e-line", f"border-color:{d['line']}"), (".e-link", f"color:{d['link']}"),
        (".e-btn", f"background-color:{d['btn']}"), (".e-btn-a", f"color:{d['on-btn']}"),
    ]
    if "edge" in d:
        rules.append((".e-btn, .e-btn-a", f"border-color:{d['edge']}"))
    return "\n".join(f"  {prefix}{sel} {{ {decl} !important; }}" for sels, decl in rules for sel in sels.split(", "))


SPACE = '<tr><td height="32" style="height:32px;font-size:0;line-height:0;">&nbsp;</td></tr>'


def scene(corner: int) -> str:
    """The scene of the material closes the card. It is a picture beside the message, so
    it stays silent for screen readers, and nothing is lost where pictures are blocked."""
    def one(mode, style):
        return (f'<img class="e-logo-{mode} e-scene" data-figma-name="Scene" src="{{{{scene_{mode}_url}}}}" width="{SCENE[0]}" height="{SCENE[1]}" alt="" '
                f'style="{style}width:100%;max-width:{SCENE[0]}px;border:0;border-radius:0 0 {corner}px {corner}px;')

    return (f'<tr><td data-figma-name="Scene" style="padding:28px 0 0 0;font-size:0;line-height:0;">{one("light", "display:block;")}height:auto;">\n'
            f'<!--[if !mso]><!-->{one("dark", "display:none;")}height:auto;max-height:0;"><!--<![endif]--></td></tr>')


def render(spec: dict, lang: str, accent: str = "blue") -> tuple[str, str]:
    c, d = palette(False, accent), palette(True, accent)
    material = accent if accent in MATERIALS else None
    m = Mail(lang, c, material)
    m.draw(spec["blocks"])
    foot, foot_text = footer(m, spec.get("opt_out", True))
    subj, preheader = subject(spec, lang), pick(spec["preheader"], lang)
    logo = "display:block;border:0;width:32px;height:32px;"
    page = f"""<!DOCTYPE html>
<html lang="{lang}" dir="ltr" xmlns="http://www.w3.org/1999/xhtml" xmlns:o="urn:schemas-microsoft-com:office:office">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="x-apple-disable-message-reformatting">
<meta name="format-detection" content="telephone=no, date=no, address=no, email=no, url=no">
<meta name="color-scheme" content="light dark">
<meta name="supported-color-schemes" content="light dark">
<title>{subj}</title>
<!--[if mso]><xml><o:OfficeDocumentSettings><o:PixelsPerInch>96</o:PixelsPerInch></o:OfficeDocumentSettings></xml><![endif]-->
<style>
  body {{ margin: 0; padding: 0; width: 100%; }}
  @media screen and (max-width: 480px) {{
    .e-pad {{ padding-left: 20px !important; padding-right: 20px !important; }}
    .e-full {{ width: 100% !important; }}
    .e-stack {{ display: block !important; width: auto !important; padding: 10px 16px !important; }}
  }}
</style>
<style>
  :root {{ color-scheme: light dark; supported-color-schemes: light dark; }}
  @media (prefers-color-scheme: dark) {{
{dark_rules(d)}
  .e-logo-light {{ display: none !important; }}
  .e-logo-dark {{ display: block !important; max-height: none !important; }}
  }}
</style>
<style>
{dark_rules(d, "[data-ogsc] ")}
</style>
</head>
<body class="e-bg" data-figma-name="Email" style="margin:0;padding:0;background-color:{c['bg']};-webkit-text-size-adjust:100%;">
<div style="display:none;max-height:0;overflow:hidden;mso-hide:all;">{preheader}{'&#8199;&#847; ' * 60}</div>
<div role="article" aria-roledescription="email" aria-label="{html.escape(subj)}" lang="{lang}">
<table role="presentation" class="e-bg" data-figma-name="Background" width="100%" cellpadding="0" cellspacing="0" border="0" bgcolor="{c['bg']}" style="width:100%;background-color:{c['bg']};"><tr><td align="center" style="padding:16px 8px;">
<!--[if mso]><table role="presentation" width="{WIDTH}" cellpadding="0" cellspacing="0" border="0"><tr><td><![endif]-->
<table role="presentation" data-figma-name="Content" width="100%" cellpadding="0" cellspacing="0" border="0" style="width:100%;max-width:{WIDTH}px;text-align:left;">
<tr><td class="e-pad" data-figma-name="Header" style="padding:8px 24px 16px 24px;">
<table role="presentation" cellpadding="0" cellspacing="0" border="0"><tr>
<td width="32" style="padding-right:10px;"><img class="e-logo-light" data-figma-name="Logo" src="{{{{logo_light_url}}}}" width="32" height="32" alt="" style="{logo}">
<!--[if !mso]><!--><img class="e-logo-dark" data-figma-name="Logo" src="{{{{logo_dark_url}}}}" width="32" height="32" alt="" style="{logo.replace('display:block', 'display:none')}max-height:0;"><!--<![endif]--></td>
<td class="e-text" style="{m.style(16, 'text', weight=600)}">{{{{brand}}}}</td>
</tr></table>
</td></tr>
<tr><td>
<table role="presentation" class="e-card" data-figma-name="Card" width="100%" cellpadding="0" cellspacing="0" border="0" bgcolor="{c['card']}" style="width:100%;border-collapse:separate;background-color:{c['card']};border-radius:{m.big}px;">
{chr(10).join(m.rows)}
{scene(m.big) if material else SPACE}
</table>
</td></tr>
{foot}
</table>
<!--[if mso]></td></tr></table><![endif]-->
</td></tr></table>
</div>
</body>
</html>
"""
    return page, "\n".join(m.text).strip() + "\n" + foot_text + "\n"


def design_page(page: str, accent: str) -> str:
    """A mail as a page to look at or to import into Figma: `<html data-theme>`
    picks the theme, not the system, and the colours are there as variables.
    The Figma plugin matches them to the literal colours by value."""
    def tokens(colors):
        return " ".join(f"--email-{k}: {v};" for k, v in colors.items())

    c, d = palette(False, accent), palette(True, accent)
    dark = ':root[data-theme="dark"]'
    styles = f"""<style>
  :root, :root[data-theme="light"] {{ color-scheme: light; {tokens(c)} }}
  {dark} {{ color-scheme: dark; {tokens(d)} }}
{dark_rules(d, dark + " ")}
  {dark} .e-logo-light {{ display: none !important; }}
  {dark} .e-logo-dark {{ display: block !important; max-height: none !important; }}
</style>
</head>"""
    page = re.sub(r"<style>\n  :root.*?</style>\n<style>.*?</style>\n</head>", lambda _: styles, page, count=1, flags=re.S)
    return page.replace("<html ", '<html data-theme="light" ', 1)


def names_in(*parts: str) -> list[str]:
    return sorted({n for p in parts for n in re.findall(r"\{\{(\w+)\}\}", p)})


def build(accent: str = "blue") -> dict[str, str]:
    files, index = {}, {}
    for name, spec in load_specs().items():
        wrong = spec_problems(spec)
        if wrong:
            raise SystemExit("\n".join(f"specs/{name}.json: {w}" for w in wrong))
        index[name] = {"use": spec["use"], "group": spec["group"], "advertising": spec["advertising"]}
        for lang in LANGS:
            page, text = render(spec, lang, accent)
            files[f"{lang}/{name}.html"], files[f"{lang}/{name}.txt"] = page, text
            index[name][lang] = {"subject": subject(spec, lang), "preheader": pick(spec["preheader"], lang)}
        index[name]["fields"] = names_in(page, text)
    files["templates.json"] = json.dumps(index, ensure_ascii=False, indent=2) + "\n"
    files["spec.schema.json"] = json.dumps(spec_schema(), ensure_ascii=False, indent=2) + "\n"
    return files


def inline(value: str) -> str:
    """A picture next to the templates as a data: address, so a page is one file."""
    path = OUT / value
    if value.endswith((".png", ".jpg")) and not value.startswith("http") and path.is_file():
        return f"data:image/{'png' if value.endswith('.png') else 'jpeg'};base64," + base64.b64encode(path.read_bytes()).decode()
    return value


def stand_in(name: str, picture: bool) -> str:
    """What a page to look at shows for a field nobody has filled yet."""
    if picture:
        return "sample/picture.png"
    return "https://example.com/" if name.endswith("_url") else f"[{name.replace('_', ' ')}]"


def design_pages(specs: dict[str, dict], values: dict, accent: str) -> dict[str, str]:
    files = {}
    for name, spec in specs.items():
        for lang in LANGS:
            page = design_page(render(spec, lang, accent)[0], accent)
            pictures = names_in(*re.findall(r'src="([^"]*)"', page))
            given = {n: stand_in(n, n in pictures) for n in names_in(page)} | values[lang]
            if accent in MATERIALS:
                given |= {f"scene_{mode}_url": f"art/{accent}-{mode}.jpg" for mode in ("light", "dark")}
            page = fill(page, {k: inline(v) for k, v in given.items()}, True)
            files[f"{lang}/{name}.html"] = page
            files[f"{lang}/{name}.dark.html"] = page.replace('data-theme="light"', 'data-theme="dark"', 1)
    return files


def fill(text: str, values: dict, escape: bool) -> str:
    missing = [n for n in names_in(text) if n not in values]
    if missing:
        raise SystemExit(f"web_email: no value for {', '.join(missing)}")
    return re.sub(r"\{\{(\w+)\}\}", lambda m: html.escape(values[m[1]]) if escape else values[m[1]], text)


# --- checks ----------------------------------------------------------------

BANNED = {
    r"var\(": "CSS variable", r"display:\s*(flex|grid)": "flex or grid", r"<(script|form|input|link|iframe|video|svg)\b": "tag mail programs drop",
    r"@import|@font-face": "remote CSS", r"rgba?\(": "alpha colour", r"\u2014|\u2013": "long dash", r"position:\s*(absolute|fixed)": "positioning",
}


def problems(files: dict[str, str], specs: dict[str, dict]) -> list[str]:
    bad = []
    for path, text in files.items():
        for pattern, what in BANNED.items():
            if re.search(pattern, text):
                bad.append(f"{path}: {what}")
        if not path.endswith(".html"):
            continue
        if len(text.encode("utf-8")) > MAX_BYTES:
            bad.append(f"{path}: over {MAX_BYTES} bytes")
        for tag in re.findall(r"<img\b[^>]*>", text):
            if not all(f" {a}=" in tag for a in ("alt", "width", "height")):
                bad.append(f"{path}: img without alt, width or height")
        if text.count("<h1") != 1:
            bad.append(f"{path}: needs one h1")
        if text.count('class="e-btn"') > 1:
            bad.append(f"{path}: more than one main button")
        marks = ["{{reason}}", "{{sender_address}}", "{{sender_phone}}"]
        if specs[pathlib.PurePosixPath(path).stem].get("opt_out", True):
            marks.append('href="{{unsubscribe_url}}"')
        order = [text.rfind(k) for k in marks]
        if -1 in order or order != sorted(order):
            bad.append(f"{path}: reason, sender and opt-out missing or out of order")
        plain = files[path[:-5] + ".txt"]
        for url in set(re.findall(r'href="([^"]+)"', text)):
            if url not in plain:
                bad.append(f"{path}: {url} is not in the plain text")
    for name in specs:
        vi, en = (names_in(files[f"{lang}/{name}.html"]) for lang in LANGS)
        if vi != en:
            bad.append(f"{name}: languages use different fields")
    return bad


def contrast_problems(accent: str) -> list[str]:
    bad = []
    for dark in (False, True):
        p = palette(dark, accent)
        for fg, bg in PAIRS:
            ratio = contrast.contrast_ratio(contrast.parse_hex(p[fg])[0], contrast.parse_hex(p[bg])[0])
            if ratio < 4.5:
                bad.append(f"{accent} {'dark' if dark else 'light'}: {fg} on {bg} {ratio:.2f}")
    return bad


# Where the scene is cut from the painting of the slides, 2660 wide: its lowest row, and
# how many rows from the top fade into the card.
CUTS = {"porcelain": (2730, 150), "glass": (2730, 300), "paper": (2730, 260), "ink": (2730, 260), "christmas": (2730, 260), "tet": (2730, 330)}


def draw_art() -> None:
    """web/email/art: the scenes, twice the size they are shown at. JPEG, since not every
    mail program knows WebP."""
    from PIL import Image

    size = (SCENE[0] * 2, SCENE[1] * 2)
    (OUT / "art").mkdir(exist_ok=True)
    for name in MATERIALS:
        for mode in ("light", "dark"):
            if name == "cinder":  # the hearth, which the paintings of the slides leave out
                drawn = Image.open(ROOT / "web" / "scenes" / f"cinder-lit-{mode}.avif").convert("RGBA")
                hearth = Image.new("RGBA", drawn.size, palette(mode == "dark", name)["card"])
                hearth = Image.alpha_composite(hearth, drawn).convert("RGB")
                # Room for the whole kettle: the bare drifts on the left run a little longer.
                bare, more, low, fade = 280, 300, 1000, 0
                whole = Image.new("RGB", (hearth.width + more, hearth.height))
                whole.paste(hearth.crop((0, 0, bare, hearth.height)).resize((bare + more, hearth.height), Image.BICUBIC), (0, 0))
                whole.paste(hearth.crop((bare, 0, hearth.width, hearth.height)), (bare + more, 0))
            else:
                whole, (low, fade) = Image.open(ROOT / "web" / "slides" / "art" / f"painting-{name}-{mode}.webp"), CUTS[name]
            whole = whole.convert("RGB")
            rows = round(whole.width * SCENE[1] / SCENE[0])
            cut = whole.crop((0, low - rows, whole.width, low)).resize(size, Image.LANCZOS)
            sheet = Image.new("RGB", size, palette(mode == "dark", name)["card"])
            mask = Image.new("L", size, 255)
            rise = round(fade * size[1] / rows)
            # Eased at both ends, so that no line shows where the picture begins.
            for y in range(rise):
                k = y / rise
                mask.paste(round(255 * k * k * (3 - 2 * k)), (0, y, size[0], y + 1))
            out = OUT / "art" / f"{name}-{mode}.jpg"
            Image.composite(cut, sheet, mask).save(out, quality=84, progressive=True, optimize=True)
            print(f"{out.relative_to(ROOT)}  {out.stat().st_size // 1024} KB")


def selftest() -> int:
    specs, files = load_specs(), build()
    assert not problems(files, specs), problems(files, specs)
    for accent in web_tokens.ACCENTS:
        assert not contrast_problems(accent), contrast_problems(accent)
    for name in MATERIALS:
        assert not contrast_problems(name), contrast_problems(name)
        dressed = build(name)
        assert not problems(dressed, specs), problems(dressed, specs)
        assert all("{{scene_dark_url}}" in t for p, t in dressed.items() if p.endswith(".html")), name
        assert all((OUT / "art" / f"{name}-{mode}.jpg").is_file() for mode in ("light", "dark")), f"{name}: run --art"
    assert "scene_" not in "".join(files.values())
    # The checks do catch what they are for.
    broken = dict(files)
    broken["vi/offer.html"] = files["vi/offer.html"].replace("{{unsubscribe_url}}", "#").replace(' alt=""', "", 1) + "display:flex"
    found = " ".join(problems(broken, specs))
    assert "opt-out" in found and "without alt" in found and "flex" in found, found
    bad = json.loads(json.dumps(specs["offer"]))
    bad["opt_out"] = False
    bad["blocks"][1] = {"type": "banner"}
    bad["blocks"][2] = {"type": "text", "text": {"vi": "a {{x}}", "en": "<b>b</b>"}}
    bad["blocks"] += [{"type": "button", "label": "Go", "url": "http://a"}, {"type": "choices", "options": []}]
    found = "\n".join(spec_problems(bad))
    for part in ("blocks[1]: type must be", "different fields", "no HTML", "exactly one title", "one button", "https://", "2 to 6", "always has one"):
        assert part in found, (part, found)
    sample = json.loads((OUT / "sample.json").read_text(encoding="utf-8"))
    need = set(names_in(*files.values()))
    for lang in LANGS:
        assert need == set(sample[lang]), (lang, need ^ set(sample[lang]))
    pages = design_pages(specs, sample, "blue")
    assert len(pages) == 4 * len(specs)
    for path, page in pages.items():
        assert "{{" not in page and "prefers-color-scheme" not in page and "--email-btn" in page, path
        assert not re.search(r'src="(?!data:)', page), path
    open_field = {**specs["confirm"], "subject": "x", "blocks": [{"type": "title", "text": "{{new_name}}"}, {"type": "image", "src": "{{new_image}}", "alt": "x"}]}
    page = design_pages({"x": open_field}, sample, "blue")["vi/x.html"]
    assert "[new name]" in page and not re.search(r'src="(?!data:)', page)
    assert fill("{{a}}", {"a": "<b>"}, True) == "&lt;b&gt;"
    print("web_email selftest PASS")
    return 0


def main(argv=None) -> int:
    argv = sys.argv[1:] if argv is None else argv
    if "--selftest" in argv:
        return selftest()

    def option(flag, default=None):
        return argv[argv.index(flag) + 1] if flag in argv else default

    if "--art" in argv:
        draw_art()
        return 0
    accent = option("--accent", "blue")
    if "--material" in argv:
        accent = option("--material")
        if accent not in MATERIALS:
            print(f"web_email: material is one of {', '.join(MATERIALS)}", file=sys.stderr)
            return 2
        if "--out" not in argv and "--design" not in argv and "--check" not in argv:
            print("web_email: --material needs --out DIR or --design DIR", file=sys.stderr)
            return 2
    elif accent not in web_tokens.ACCENTS:
        print(f"web_email: accent is one of {', '.join(web_tokens.ACCENTS)}", file=sys.stderr)
        return 2
    files = build(accent)
    if "--check" in argv:
        stale = [p for p, text in files.items() if not (OUT / p).exists() or (OUT / p).read_text(encoding="utf-8") != text]
        if stale:
            print(f"web_email: stale: {', '.join(stale)}; run python tools/web_email.py", file=sys.stderr)
            return 1
        print("web_email: web/email matches ui/theme.slint")
        return 0
    values = json.loads(pathlib.Path(option("--values")).read_text(encoding="utf-8")) if "--values" in argv else None
    specs = load_specs()
    if "--spec" in argv:
        path = pathlib.Path(option("--spec"))
        try:
            spec = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, ValueError) as error:
            print(f"web_email: {path}: {error}", file=sys.stderr)
            return 1
        wrong = spec_problems(spec)
        if wrong:
            print("\n".join(f"{path.name}: {w}" for w in wrong), file=sys.stderr)
            return 1
        specs, files = {path.stem: spec}, {}
        for lang in LANGS:
            files[f"{lang}/{path.stem}.html"], files[f"{lang}/{path.stem}.txt"] = render(spec, lang, accent)
        wrong = problems(files, specs)
        if wrong:
            print("\n".join(wrong), file=sys.stderr)
            return 1
        if "--out" not in argv and "--design" not in argv:
            print(f"web_email: {path.name} is fine. Add --out DIR for the mail, --design DIR to look at it")
            return 0
    jobs = []
    if "--design" in argv:
        sample = json.loads((OUT / "sample.json").read_text(encoding="utf-8"))
        jobs.append((option("--design"), design_pages(specs, {lang: {**sample[lang], **(values or {}).get(lang, {})} for lang in LANGS}, accent)))
    if "--design" not in argv or "--out" in argv:
        if values:
            files = {p: fill(t, values[p[:2]], p.endswith(".html")) for p, t in files.items() if p[:3] in ("vi/", "en/")}
        jobs.append((option("--out", OUT), files))
    for folder, pages in jobs:
        for path, text in pages.items():
            target = pathlib.Path(folder) / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8", newline="\n")
        if accent in MATERIALS and folder == option("--out"):
            for mode in ("light", "dark"):
                shutil.copy(OUT / "art" / f"{accent}-{mode}.jpg", pathlib.Path(folder) / f"scene-{mode}.jpg")
        print(f"web_email: wrote {len(pages)} files to {folder}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
