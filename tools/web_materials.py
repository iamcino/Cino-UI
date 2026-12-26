#!/usr/bin/env python3
"""The materials for web pages: web/materials/<id>.css and the pictures in web/materials/art/.

    python tools/web_materials.py            # write web/materials/<id>.css
    python tools/web_materials.py --check    # fail if a file is stale or a picture is missing
    python tools/web_materials.py draw       # draw the pictures anew (Rust, Pillow), then write the CSS
    python tools/web_materials.py --selftest

Colours, corners and flames come from themes/<id>/theme.json, the same source as the
Slint kit. What a material does under a hand is written once, in themes/<id>/web.css, and
copied to the end of its file. The kit itself draws the pieces (src/draw/scene/web_parts.rs), so
run `draw` when a surface changes; the pictures are committed.
"""
from __future__ import annotations

import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import theme as system  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[1]
WEB = ROOT / "web" / "materials"
ART = WEB / "art"
MODES = ("light", "dark")
# Name: part, width, height, corner in theme.json, on. The border-image in material.css cuts
# them at the same places in every theme. A tile is a small sample, for choosing a material.
PIECES = {
    "card": ("card", 860, 320, "card", 0),
    "off": ("key", 108, 54, "key", 0),
    "key": ("key", 108, 54, "key", 1),
    "well": ("well", 300, 46, "key", 0),
    "tile": ("key", 104, 104, "tile", 1),
}
PAINTING_WIDTH = 1700
# Names that <html data-accent> already has, for the flames that come nearest.
ALSO = {"violet": "purple", "red": "pink"}
# Words that say how a thing went. tokens.css has them, and they must be readable on every sheet.
STATUS = {"light": ("#006e00", "#943100", "#b40000"), "dark": ("#5de879", "#ffaa32", "#ff7d6a")}


def mix(colour: str, part: int, other: str = "transparent") -> str:
    return f"color-mix(in srgb, {colour} {part}%, {other})"


def accent(c: dict) -> dict:
    return {
        "accent": c["fill"], "accent-fill": c["fill"], "accent-text": c["words"], "on-accent": c["on-fill"],
        "pill-primary-bg": c["fill"], "sel-outline": "transparent", "focus-ring": c["words"],
    }


def heat(flame: dict, mode: str) -> dict:
    """What a touch on coal goes through. By day the ash around it is white, and dark red would look like dirt."""
    low, red, work, white = flame["heat"]
    hot, cooling = (red, low) if mode == "dark" else (work, system.blend(work, white, 0.45))
    return {"hot": hot, "cooling": cooling, **{f"heat-{i}": c for i, c in enumerate(flame["heat"], 1)}}


def picture(piece: str, theme_id: str, mode: str, flame: str = "") -> str:
    return f'url("art/{piece}-{theme_id}{"-" + flame if flame else ""}-{mode}.webp")'


def tokens(theme_id: str, theme: dict, mode: str) -> dict:
    c = theme["colours"][mode]
    out = {
        "window-bg": c["sheet"], "sidebar-bg": c["sheet"], "group": c["sheet"], "group-alt": mix(c["ink"], 5, c["sheet"]),
        "label": c["ink"], "label2": c["ink2"], "label3": c["ink2"],
        "separator": mix(c["ink2"], 26), "control-off-ring": c["ink2"],
        "sidebar-sel": mix(c["fill"], 14), "sidebar-hover": mix(c["ink"], 7),
        **accent(c), "pill-bg": c["sheet"], "pill-edge": mix(c["ink2"], 26),
        # Words on the painting itself, above the scene.
        "sky": c["ink"], "sky2": c["ink2"],
    }
    if theme.get("flames"):
        out |= heat(next(iter(theme["flames"].values())), mode)
    out |= theme.get("web", {}).get(mode, {})
    out |= {f"piece-{p}": picture(p, theme_id, mode) for p in PIECES if p != "tile"}
    out["painting"] = picture("painting", theme_id, mode)
    return out


def rule(selector: str, values: dict, more: str = "", pad: str = "") -> list[str]:
    lines = [f"{pad}{selector} {{"] + [f"{pad}  --cino-{n}: {v};" for n, v in values.items()]
    return lines + ([f"{pad}  {more}"] if more else []) + [f"{pad}}}"]


def both(selector: str, dark: dict, light: dict) -> list[str]:
    """Dark unless the page or the system says light, as in tokens.css."""
    return [
        *rule(selector, dark, "color-scheme: dark;"),
        *rule(f'{selector}[data-theme="light"]', light, "color-scheme: light;"),
        "@media (prefers-color-scheme: light) {",
        *rule(f"{selector}:not([data-theme])", light, "color-scheme: light;", "  "),
        "}",
    ]


def css(theme_id: str, theme: dict, own: str) -> str:
    # Twice, so that it weighs more than the accents of tokens.css.
    root = f':root[data-cino-material="{theme_id}"]'
    page = f"{root}[data-cino-material]"
    corners = theme["corners"]
    out = [
        f"/* cino-ui web, the material {theme['name']['en']}. Written by tools/web_materials.py from",
        f"   themes/{theme_id}/theme.json and web.css: do not edit it here. Load it after material.css,",
        f'   and turn it on with <html data-cino-material="{theme_id}">. */',
        "",
        "@media not (forced-colors: active) {",
        *rule(page, {"r-control": f"{corners['key']}px", "r-group": f"{corners['card']}px",
                     "r-hero": f"{corners['card']}px", "r-popup": f"{corners['well']}px"}),
        *both(page, tokens(theme_id, theme, "dark"), tokens(theme_id, theme, "light")),
    ]
    for i, (name, flame) in enumerate(theme.get("flames", {}).items()):
        look = {}
        for mode in MODES:
            fire = system.flame_colours(flame["heat"], mode)
            look[mode] = accent(fire) | heat(flame, mode)
            look[mode]["piece-key"] = picture("key", theme_id, mode, name if i else "")
        for word in (name, ALSO.get(name)):
            if word and i:
                out += [f"/* {flame['en']} */", *both(f'{page}[data-accent="{word}"]', look["dark"], look["light"])]
    out += [
        "/* A small sample of it, whatever the page is made of. */",
        *rule(f'.cino-tile[data-cino-set-material="{theme_id}"]', {"tile": picture("tile", theme_id, "dark")}),
        *rule(f':root[data-theme="light"] .cino-tile[data-cino-set-material="{theme_id}"]', {"tile": picture("tile", theme_id, "light")}),
        "@media (prefers-color-scheme: light) {",
        *rule(f':root:not([data-theme]) .cino-tile[data-cino-set-material="{theme_id}"]', {"tile": picture("tile", theme_id, "light")}, pad="  "),
        "}",
        own.strip(), "}", "",
    ]
    return "\n".join(out)


def finished() -> dict:
    themes = system.load(ROOT)[1]
    return {i: t for i, t in themes.items() if t.get("state") == "done"}


def pictures(themes: dict) -> list[str]:
    names = []
    for theme_id, theme in themes.items():
        flames = list(theme.get("flames", {}))[1:]
        for mode in MODES:
            names += [f"{p}-{theme_id}-{mode}" for p in (*PIECES, "painting")]
            names += [f"key-{theme_id}-{f}-{mode}" for f in flames]
    return names


def order(themes: dict) -> list[str]:
    """What src/draw/scene/web_parts.rs has to draw, one line for each picture."""
    lines = []
    for theme_id, theme in themes.items():
        for mode in MODES:
            for piece, (part, width, height, corner, on) in PIECES.items():
                radius = theme["corners"]["key"] * 1.6 if corner == "tile" else theme["corners"][corner]
                shape = f"{part} {width} {height} {min(radius, 18):g} {on}"
                looks = {"": theme["colours"][mode]["fill"]}
                if piece == "key":
                    looks |= {f"-{n}": system.flame_colours(f["heat"], mode)["fill"]
                              for n, f in list(theme.get("flames", {}).items())[1:]}
                lines += [f"{piece}-{theme_id}{n}-{mode} {theme['kind']} {int(mode == 'dark')} {shape} {fill[1:]}"
                          for n, fill in looks.items()]
    return lines


def draw(themes: dict) -> None:
    from concurrent.futures import ThreadPoolExecutor

    from PIL import Image, ImageFilter

    def keep(path: pathlib.Path) -> None:
        name, size = path.stem.rsplit(".", 1)
        size = tuple(map(int, size.split("x")))
        image = Image.frombytes("RGBa", size, path.read_bytes()).convert("RGBA")
        if name == "off-glass-dark":  # at rest it lets more of the page through
            image.putalpha(image.getchannel("A").point(lambda v: round(v * 0.78)))
        image.save(ART / f"{name}.webp", quality=82, method=6)

    def painting(name: str) -> None:  # those of the slides, at the size a page needs
        image = Image.open(ROOT / "web" / "slides" / "art" / f"{name}.webp").convert("RGB")
        image = image.resize((PAINTING_WIDTH, round(image.height * PAINTING_WIDTH / image.width)), Image.LANCZOS)
        quality = 80
        if "cinder" in name:  # its sky is so even that WebP would show its blocks
            soft = image.filter(ImageFilter.GaussianBlur(14))
            edge = round(image.height * 0.42)
            mask = Image.new("L", image.size)
            mask.paste(255, (0, 0, image.width, edge - 120))
            mask.paste(Image.linear_gradient("L").rotate(180).resize((image.width, 240)), (0, edge - 120))
            image, quality = Image.composite(soft, image, mask), 92
        image.save(ART / f"{name}.webp", quality=quality, method=6)

    ART.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        folder = pathlib.Path(tmp)
        lines = order(themes)
        (folder / "order.txt").write_text("\n".join(lines), encoding="utf-8")
        subprocess.run(
            ["cargo", "test", "--release", "--features", "gpu", "--lib", "web_parts", "--", "--ignored"],
            cwd=ROOT, check=True, env={**os.environ, "WEB_PARTS": tmp},
        )
        drawn = sorted(folder.glob("*.rgba"))
        if len(drawn) != len(lines):
            raise SystemExit("the kit did not draw every piece")
        with ThreadPoolExecutor() as pool:
            list(pool.map(keep, drawn))
            list(pool.map(painting, [f"painting-{i}-{mode}" for i in themes for mode in MODES]))
    total = sum(p.stat().st_size for p in ART.glob("*.webp"))
    print(f"{len(list(ART.glob('*.webp')))} pictures, {total // 1024} KB")


def files(themes: dict) -> dict:
    return {f"{i}.css": css(i, t, (ROOT / "themes" / i / "web.css").read_text(encoding="utf-8")) for i, t in themes.items()}


def days(path: str, pair: str) -> list[tuple[str, str]]:
    """The first days of Tết in a file, which stand on the line with TET or the one below it."""
    text = system.read(ROOT / path).split("TET", 1)[1].split("=", 1)[1].split(";", 1)[0]
    found = re.findall(pair, text)
    assert found, path
    return found


def faults(themes: dict) -> list[str]:
    out = [f"web/materials/{n} is stale: run python tools/web_materials.py"
           for n, text in files(themes).items() if system.read(WEB / n) != text]
    wanted, there = set(pictures(themes)), {p.stem for p in ART.glob("*.webp")}
    out += [f"web/materials/art/{n}.webp is missing: run python tools/web_materials.py draw" for n in sorted(wanted - there)]
    out += [f"web/materials/art/{n}.webp is used by nothing" for n in sorted(there - wanted)]
    if days("src/draw/season.rs", r"\((\d+), (\d+)\)") != days("web/season.js", r"(\d+)-(\d+)"):
        out.append("web/season.js and src/draw/season.rs do not agree on the first days of Tết")
    for theme_id, theme in themes.items():
        for name, flame in theme.get("flames", {}).items():  # words on an ember, see themes/cinder/web.css
            if (ratio := system.contrast(flame["heat"][0], flame["heat"][2])) < system.CONTRAST:
                out.append(f"{theme_id}: words on a {name} ember are {ratio:.2f}:1")
        for mode in MODES:
            sheet = theme["colours"][mode]["sheet"]
            for colour in STATUS[mode]:
                if (ratio := system.contrast(colour, sheet)) < system.CONTRAST:
                    out.append(f"{theme_id} {mode}: status text {colour} on {sheet} is {ratio:.2f}:1")
    return out


def selftest() -> None:
    themes = finished()
    assert len(order(themes)) + 2 * len(themes) == len(pictures(themes)) == len(set(pictures(themes)))
    for name, text in files(themes).items():
        theme_id = name.removesuffix(".css")
        assert text.count("{") == text.count("}"), theme_id
        assert f"--cino-label: {themes[theme_id]['colours']['dark']['ink']};" in text
        for name in (n for n in pictures(themes) if n.split("-")[1] == theme_id):
            assert f"art/{name}.webp" in text, name
    coal = files(themes)["cinder.css"]
    assert 'data-accent="violet"' in coal and 'data-accent="purple"' in coal and 'data-accent="orange"' not in coal
    tokens_css = (ROOT / "web" / "tokens.css").read_text(encoding="utf-8")
    assert all(c in tokens_css for row in STATUS.values() for c in row), "STATUS is older than tokens.css"
    print("web_materials selftest: PASS")


def main(args: list[str]) -> int:
    if args == ["--selftest"]:
        selftest()
        return 0
    themes = finished()
    if args == ["draw"]:
        draw(themes)
    elif args == ["--check"]:
        found = faults(themes)
        print("\n".join(found) or "web_materials: PASS")
        return int(bool(found))
    elif args:
        raise SystemExit(__doc__)
    for name, text in files(themes).items():
        (WEB / name).write_text(text, encoding="utf-8", newline="\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
