#!/usr/bin/env python3
"""The kit's numbers as design tokens, in the format of the Design Tokens Community Group.

    python tools/dtcg.py            # write web/dtcg/
    python tools/dtcg.py --check    # fail if a file is stale, missing or left over
    python tools/dtcg.py --selftest

For tools that do not read CSS or Slint: Figma, Style Dictionary, Terrazzo and others that
know the format of 2025.10 (https://www.designtokens.org/tr/2025.10/). Nothing is decided
here: sizes come from ui/theme.slint, times from ui/motion.slint, and the materials from
themes/*/theme.json with system/elements.json.

A material holds the colours of light and of dark under `palette`. The mode then points
`color` at one of them, so eleven looks need two modes and not twenty-two files.
"""

from __future__ import annotations

import json
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import contrast  # noqa: E402
import theme as system  # noqa: E402
import web_tokens  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / "web" / "dtcg"
SITE = "https://www.designtokens.org/schemas/2025.10"
MODES = ("light", "dark")
MEANS = {
    "fill": "Accent as a surface: the key that is on, the main button",
    "on-fill": "Text and icons on fill",
    "ink": "Text",
    "ink2": "Text of the second rank",
    "words": "Accent as text",
    "sheet": "The surface text lies on",
    "strong": "Charts: the part that matters",
    "middle": "Charts: the part between",
    "pale": "Charts: the part in the background",
    "on-strong": "Text on strong",
}
MOMENTS = {
    "press": "A finger goes down",
    "on": "Something turns on or is chosen",
    "off": "Something turns off",
    "linger": "What is left of a touch fades",
}
SIZES = {"space": "sp-", "radius": "r-", "font-size": "fs-", "width": "content-"}


def number(value) -> float | int:
    """12.0 as 12, and no noise after the third digit."""
    value = round(float(value), 3)
    return int(value) if value.is_integer() else value


def color(value: str) -> dict:
    parts = [round(int(value[i:i + 2], 16) / 255, 4) for i in (1, 3, 5)]
    return {"$value": {"colorSpace": "srgb", "components": parts, "hex": value.lower()}}


def px(value: float) -> dict:
    return {"$value": {"value": number(value), "unit": "px"}}


def ms(value: float) -> dict:
    return {"$value": {"value": value, "unit": "ms"}}


def base(theme_slint: str, motion_slint: str) -> dict:
    """What every material shares."""
    sizes = web_tokens.scope(contrast.ThemeModel(theme_slint), False)
    out: dict = {}
    for group, prefix in SIZES.items():
        out[group] = {"$type": "dimension"} | {
            n.removeprefix(prefix): px(sizes[n]) for n in web_tokens.LENGTHS if n.startswith(prefix)}
    out["line-height"] = {"$type": "number"} | {
        n.removeprefix("lh-"): {"$value": number(sizes[n])} for n in web_tokens.FLOATS}
    out["font-family"] = {"$type": "fontFamily", "text": {
        "$value": ["Inter", "Segoe UI Variable Text", "Segoe UI", "system-ui", "sans-serif"]}}
    times = re.findall(r"out property <duration> (\w+): reduced \? 0ms : (\d+)ms;", motion_slint)
    out["duration"] = {"$type": "duration", "$description": "All 0 when the person asks for less motion"} | {
        n: ms(int(v)) for n, v in times}
    curves = re.findall(r"out property <easing> (\w+): cubic-bezier\(([^)]*)\);", motion_slint)
    out["curve"] = {"$type": "cubicBezier"} | {
        n: {"$value": [number(v) for v in c.split(",")]} for n, c in curves}
    return out


def material(theme: dict, elements: dict, flame: dict | None = None) -> dict:
    name = theme["name"]["en"] + (f", {flame['en']}" if flame else "")
    out: dict = {"$description": f"{name}. {theme['own']}", "palette": {"$type": "color"}}
    for mode in MODES:
        colours = theme["colours"][mode] | (system.flame_colours(flame["heat"], mode) if flame else {})
        out["palette"][mode] = {c: color(colours[c]) for c in system.COLOURS}
    out["corner"] = {"$type": "dimension"} | {c: px(theme["corners"][c]) for c in system.CORNERS}
    touch = out["touch"] = {"$description": "How the material answers a hand; all 0 with less motion"}
    for moment, says in MOMENTS.items():
        time = theme["times"][moment]
        element = elements[time["from"]]
        touch[moment] = {
            "$description": says,
            "duration": {"$type": "duration"} | ms(time.get("ms", element["ms"][moment])),
            "curve": {"$type": "cubicBezier", "$value": [number(v) for v in element["curve"]]},
        }
    return out


def mode_tokens(mode: str) -> dict:
    return {"color": {"$type": "color"} | {
        c: {"$value": f"{{palette.{mode}.{c}}}", "$description": says} for c, says in MEANS.items()}}


def files(root: pathlib.Path) -> dict[str, str]:
    elements, themes = system.load(root)
    out = {"base.tokens.json": base((root / "ui/theme.slint").read_text(encoding="utf-8"),
                                    (root / "ui/motion.slint").read_text(encoding="utf-8"))}
    looks = {}
    for theme_id, theme in sorted(themes.items(), key=lambda t: t[1]["kind"]):
        if theme.get("state") != "done":
            continue
        # The first flame is the one the theme comes with; the others are looks of their own.
        for i, flame in enumerate(theme.get("flames") or [None]):
            looks[f"{theme_id}-{flame}" if i else theme_id] = material(
                theme, elements, theme["flames"][flame] if flame else None)
    out |= {f"material/{n}.tokens.json": v for n, v in looks.items()}
    out |= {f"mode/{m}.tokens.json": mode_tokens(m) for m in MODES}
    tokens = {name: {"$schema": f"{SITE}/format.json"} | body for name, body in out.items()}
    tokens["cino-ui.resolver.json"] = {
        "$schema": f"{SITE}/resolver.json",
        "name": "Cino UI",
        "version": "2025.10",
        "description": "Written by tools/dtcg.py: do not edit. Choose a material and a mode",
        "sets": {"base": {"sources": [{"$ref": "base.tokens.json"}]}},
        "modifiers": {
            "material": {"default": next(iter(looks)), "contexts": {
                n: [{"$ref": f"material/{n}.tokens.json"}] for n in looks}},
            "mode": {"default": "light", "contexts": {
                m: [{"$ref": f"mode/{m}.tokens.json"}] for m in MODES}},
        },
        "resolutionOrder": [
            {"$ref": "#/sets/base"}, {"$ref": "#/modifiers/material"}, {"$ref": "#/modifiers/mode"}],
    }
    return {name: text(body) + "\n" for name, body in tokens.items()}


def text(node, pad: str = "") -> str:
    """JSON with one token a line, so that a diff shows which tokens changed."""
    line = json.dumps(node, ensure_ascii=False)
    if not isinstance(node, (dict, list)) or "$value" in node or (pad and len(line) < 100 and "$type" not in node):
        return line
    inner = pad + "  "
    if isinstance(node, dict):
        rows = [f"{inner}{json.dumps(k)}: {text(v, inner)}" for k, v in node.items()]
        return "{\n" + ",\n".join(rows) + f"\n{pad}}}"
    return "[\n" + ",\n".join(inner + text(v, inner) for v in node) + f"\n{pad}]"


def faults(out: pathlib.Path, want: dict[str, str]) -> list[str]:
    have = {p.relative_to(out).as_posix() for p in out.rglob("*.json")}
    stale = [n for n, body in want.items() if n not in have or (out / n).read_text(encoding="utf-8") != body]
    return [f"{n} is stale or missing" for n in stale] + [f"{n} is left over" for n in sorted(have - set(want))]


def paths(node: dict, at: str = "") -> list[str]:
    if "$value" in node:
        return [at]
    return [p for n, v in node.items() if isinstance(v, dict) for p in paths(v, f"{at}.{n}")]


def resolve(want: dict[str, str], look: str, mode: str) -> dict:
    """The colours of one look, with the pointers of the mode followed, as a tool would do it."""
    palette = json.loads(want[f"material/{look}.tokens.json"])["palette"]
    out = {}
    for name, token in json.loads(want[f"mode/{mode}.tokens.json"])["color"].items():
        if not name.startswith("$"):
            _, m, c = token["$value"].strip("{}").split(".")
            out[name] = palette[m][c]["$value"]["hex"]
    return out


def selftest() -> int:
    import tempfile

    want = files(ROOT)
    themes = system.load(ROOT)[1]
    for mode in MODES:
        assert resolve(want, "porcelain", mode) == {
            c: v.lower() for c, v in themes["porcelain"]["colours"][mode].items()}, mode
    # Terrazzo refuses a token that only some of the materials have.
    assert len({tuple(paths(json.loads(v))) for n, v in want.items() if n.startswith("material/")}) == 1
    assert resolve(want, "cinder-blue", "dark") != resolve(want, "cinder", "dark")
    resolver = json.loads(want["cino-ui.resolver.json"])
    for modifier in resolver["modifiers"].values():
        assert modifier["default"] in modifier["contexts"]
        assert all(s["$ref"] in want for c in modifier["contexts"].values() for s in c)
    shared = json.loads(want["base.tokens.json"])
    for group in (*SIZES, "line-height", "duration", "curve"):
        assert any(not n.startswith("$") for n in shared[group]), f"{group} is empty"
    for name, body in want.items():
        names = re.findall(r'"([^"$][^"]*)": \{', body)
        assert not [n for n in names if set(n) & set("{}.")], f"{name}: a name no token may have"
    with tempfile.TemporaryDirectory() as tmp:
        out = pathlib.Path(tmp)
        write(out, want)
        assert faults(out, want) == []
        (out / "base.tokens.json").write_text("{}", encoding="utf-8")
        (out / "old.tokens.json").write_text("{}", encoding="utf-8")
        assert len(faults(out, want)) == 2
    print("dtcg selftest PASS")
    return 0


def write(out: pathlib.Path, want: dict[str, str]) -> None:
    for name, body in want.items():
        path = out / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(body, encoding="utf-8", newline="\n")


def main(argv: list[str]) -> int:
    if "--selftest" in argv:
        return selftest()
    want = files(ROOT)
    if "--check" in argv:
        found = faults(OUT, want)
        for line in found:
            print(f"dtcg: {line}; run python tools/dtcg.py", file=sys.stderr)
        if not found:
            print("dtcg: web/dtcg matches the themes")
        return 1 if found else 0
    write(OUT, want)
    print(f"dtcg: wrote {len(want)} files in {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
