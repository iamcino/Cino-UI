"""The web page of tools/deck.py: one file with everything in it."""

from __future__ import annotations

import base64
import html
import io

import deck

TYPES = {".png": "image/png", ".jpg": "image/jpeg", ".jpeg": "image/jpeg", ".webp": "image/webp", ".gif": "image/gif", ".svg": "image/svg+xml", ".avif": "image/avif"}


def uri(blob, kind):
    return f"data:{kind};base64,{base64.b64encode(blob).decode()}"


def piece(name, k, dark):
    path = deck.HOME / "art" / f"{name}-{deck.MATERIALS[k]}-{'dark' if dark else 'light'}.webp"
    return uri(path.read_bytes(), "image/webp")


def bar(name, k, dark, ink):
    """Without the shadow around it, as in the PowerPoint file."""
    from PIL import Image
    p = deck.art(name, k, dark).convert("RGBA")
    p = p.crop((53, 53, p.width - 53, p.height - 53))
    whole = Image.new("RGBA", p.size, "#" + ink["fill" if name == "bar" else "sheet"])
    whole.alpha_composite(p)
    out = io.BytesIO()
    whole.convert("RGB").save(out, "WEBP", quality=88)
    return uri(out.getvalue(), "image/webp")


def style(box, n, more=""):
    x, y, w, h = (round(v, 2) for v in box)
    return f'style="left:{x:g}px;top:{y:g}px;width:{w:g}px;height:{h:g}px;--n:{n}{more}"'


def thing(t, first):
    e, at = html.escape, style(t["box"], t["n"])
    if t["is"] == "card":
        return f'<div class="thing card" {at}></div>'
    if t["is"] == "key":
        return f'<div class="thing key" {at}>{e(t["text"])}</div>'
    if t["is"] == "picture":
        kind = TYPES.get(t["src"].suffix.lower())
        if not kind:
            raise deck.Wrong(f"{t['src'].name}: a picture is {', '.join(TYPES)}")
        return f'<img class="thing shot" {at} src="{uri(t["src"].read_bytes(), kind)}" alt="{e(t["alt"])}">'
    if t["is"] == "table":
        def row(r, cells):
            tag = lambda c: "th" if r == 0 or c == 0 else "td"
            scope = lambda c: ' scope="col"' if r == 0 else ' scope="row"' if c == 0 else ""
            side = lambda c: ' class="right"' if t["right"][c] else ""
            inner = "".join(f"<{tag(c)}{scope(c)}{side(c)}>{e(v)}</{tag(c)}>" for c, v in enumerate(cells))
            return f'<tr{" class=mark" if r == t["mark"] and r else ""}>{inner}</tr>'
        cols = "".join(f'<col style="width:{w:.1f}px">' for w in t["cols"])
        body = "".join(row(r, cells) for r, cells in enumerate(t["rows"]) if r)
        return f'<table class="thing" {at}><colgroup>{cols}</colgroup><thead>{row(0, t["rows"][0])}</thead><tbody>{body}</tbody></table>'
    if t["is"] == "chart":
        return chart(t, at)
    classes = " ".join(["thing", "words", t["anchor"], t["align"]] + (["bold"] if t["bold"] else []))
    more = f';font-size:{t["size"]}px;line-height:{t["leading"]};color:var(--{t["color"]})'
    tag = ("h1" if first else "h2") if t["role"] == "title" else "p"
    return f'<{tag} class="{classes}" {style(t["box"], t["n"], more)}>{e(t["text"])}</{tag}>'


def chart(t, at):
    e, (_, _, w, h) = html.escape, t["box"]
    said = f'{t["unit"]}: ' + ", ".join(f"{a} {b}" for a, b in zip(t["labels"], t["shown"]))
    head = f'<figure class="thing chart {t["type"]}" {at} role="img" aria-label="{e(said)}">'
    top = max(t["values"])
    if t["type"] == "line":
        step, tall = w / len(t["values"]), h - 62
        dots = [(step * (i + .5), 30 + tall * (1 - v / top)) for i, v in enumerate(t["values"])]
        points = " ".join(f"{x:.1f},{y:.1f}" for x, y in dots)
        marks = "".join(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="5.5"/><text class="value" x="{x:.1f}" y="{y + (28 if low else -14):.1f}">{e(v)}</text><text x="{x:.1f}" y="{h - 6:.1f}">{e(label)}</text>'
                        for (x, y), v, label, low in zip(dots, t["shown"], t["labels"], t["low"]))
        return f'{head}<svg viewBox="0 0 {w:g} {h:g}"><polyline pathLength="1" points="{points}"/>{marks}</svg></figure>'
    out = []
    for i, (v, shown, label) in enumerate(zip(t["values"], t["shown"], t["labels"])):
        on = ' class="mark"' if not t["mark"] or i in t["mark"] else ""
        if t["type"] == "columns":
            out.append(f'<div{on}><b>{e(shown)}</b><i style="--size:{(h - 56) * v / top:.1f}px;--i:{i}"></i><span>{e(label)}</span></div>')
        else:
            out.append(f'<div{on}><span>{e(label)}</span><div><i style="--size:{82 * v / top:.1f}%;--i:{i}"></i><b>{e(shown)}</b></div></div>')
    return head + "".join(out) + "</figure>"


def camera(cam):
    """The place of a slide: as a transform to move to, and as a still picture for paper."""
    left, top, w, _ = cam
    return f"--wide:{960 / w:.2f}px;--left:{-left * 960 / w:.2f}px;--top:{-top * 985.263 / w:.2f}px;--camera:translate({-left * 960 / w:.2f}px,{-top * 985.263 / w:.2f}px) scale({1 / w:.4f})"


def build(slides, scenes, cams, k, dark, info):
    ink, e = deck.colours(k, dark), html.escape
    names = "".join(f"--{n}:#{v};" for n, v in ink.items())
    art = f'--painting:url({piece("painting", k, dark)});--card:url({piece("card", k, dark)});--key:url({piece("key", k, dark)});'
    art += f'--bar:url({bar("bar", k, dark, ink)});--off:url({bar("off", k, dark, ink)});--round:{4 if k in (2, 3) else 14}px;'
    faces = "".join(f'@font-face{{font-family:"Be Vietnam Pro";font-weight:{w};src:url({uri((deck.ROOT / "web/fonts" / f"be-vietnam-pro-{n}.woff2").read_bytes(), "font/woff2")}) format("woff2")}}'
                    for w, n in ((400, "regular"), (600, "semibold")))
    pages = []
    for i, (s, scene, cam) in enumerate(zip(slides, scenes, cams)):
        # The title is read first, whatever comes in first.
        inner = "".join(thing(t, i == 0) for t in sorted(scene, key=lambda t: t.get("role") != "title"))
        notes = f'<div class="notes">{e(s["notes"])}</div>' if "notes" in s else ""
        pages.append(f'<section class="slide" style="{camera(cam)}"><div class="painting"></div>{inner}{notes}</section>')
    css, js = ((deck.HOME / f"deck.{x}").read_text(encoding="utf-8") for x in ("css", "js"))
    return f"""<!DOCTYPE html>
<html lang="{info['lang']}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{e(info['title'])}</title>
<meta name="author" content="{e(info['author'])}">
<style>
:root{{{names}{art}}}
{faces}
{css}</style>
</head>
<body>
<main id="stage"><div class="painting"></div>
{chr(10).join(pages)}
</main>
<aside id="speaker"><time>0:00</time><p></p><div class="then"></div></aside>
<nav id="tools"></nav>
<script>
{js}</script>
</body>
</html>
""".encode("utf-8")
