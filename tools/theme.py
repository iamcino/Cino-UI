#!/usr/bin/env python3
"""The design system's own tool: takes a material to a finished theme, step by step.

    python tools/theme.py new <id>      # start a theme: an owner's brief to fill in
    python tools/theme.py next [<id>]   # what is the next step, for one theme or all
    python tools/theme.py sync          # write ui/theme-data.slint from themes/*/theme.json
    python tools/theme.py check         # the gate: exit 1 on any fault (CI runs it)
    python tools/theme.py meet <a> <b>  # what happens when two elements or images meet
    python tools/theme.py speed         # paint times against the limits (release build)
    python tools/theme.py --selftest

A theme lives in themes/<id>/: theme.json (all numbers, the one source) and theory.md
(why it looks and moves as it does). Facts about the real thing live apart, in
themes/materials/<material>.md. The flow is told in docs/design-system.en.md.
"""

from __future__ import annotations

import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
STANDINGS = ("leading", "next", "resting", "held", "silent")
MOMENTS = ("press", "on", "off", "linger")
CORNERS = ("card", "well", "key", "small")
COLOURS = ("fill", "on-fill", "ink", "ink2", "words", "sheet", "strong", "middle", "pale", "on-strong")
# Text on what lies under it, and the least contrast (WCAG AA for text).
PAIRS = (("on-fill", "fill"), ("ink", "sheet"), ("ink2", "sheet"), ("words", "sheet"), ("on-strong", "strong"))
CONTRAST = 4.5
FACTS = ("Light", "Force", "Heat", "Chemistry", "Sound", "Age", "Where we leave the real thing", "Sources")
THEORY = ("Story", "Objects", "What it does under a hand", "Light and colour", "Never", "Lessons")
QUESTIONS = ("material", "why", "story", "people", "never")
# A key is drawn anew on each step of a press: at most half of a frame at 60 Hz.
# A large card is drawn once and kept: at most a tenth of a second.
LIMITS = {"key": 8.3, "large card": 100.0}
# Everything a finished theme brings. How to see it: a file, and what it has to say
# ({Kind} is the theme's name in Rust, {id} its folder).
PARTS = {
    "facts": "themes/materials/<material>.md with sources",
    "theory": "themes/<id>/theory.md",
    "painter": "its Kind in src/draw/material.rs",
    "sound": "its voice in src/draw/sound.rs",
    "charts": "its pieces in src/draw/live/live.wgsl",
    "setup": "its Look in src/draw/scene/mod.rs",
    "web": "web/materials/<id>.css",
}


def rust_name(theme_id: str) -> str:
    return "".join(w.capitalize() for w in theme_id.split("-"))


def blend(a: str, b: str, t: float) -> str:
    return "#" + "".join(f"{round(int(a[i:i + 2], 16) * (1 - t) + int(b[i:i + 2], 16) * t):02x}" for i in (1, 3, 5))


def flame_colours(heat: list[str], mode: str) -> dict:
    """The colours a flame gives a theme, from its four steps of heat, dark red to nearly white.
    By night it shines, by day a solid ember lies in the ash."""
    low, red, work, white = heat
    if mode == "dark":
        return {"fill": work, "on-fill": "#170802", "words": blend(work, white, 0.25), "strong": work,
                "middle": blend(red, work, 0.35), "pale": blend(low, red, 0.7), "on-strong": "#170802"}
    return {"fill": red, "on-fill": "#ffffff", "words": red, "strong": red,
            "middle": work, "pale": blend(white, work, 0.4), "on-strong": "#ffffff"}


def luminance(colour: str) -> float:
    parts = [int(colour[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    r, g, b = [v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in parts]
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a: str, b: str) -> float:
    high, low = sorted((luminance(a), luminance(b)), reverse=True)
    return (high + 0.05) / (low + 0.05)


def load(root: pathlib.Path):
    elements = json.loads((root / "system" / "elements.json").read_text(encoding="utf-8"))
    elements.pop("about", None)
    themes = {p.parent.name: json.loads(p.read_text(encoding="utf-8"))
              for p in sorted((root / "themes").glob("*/theme.json"))}
    # A theme with flames shows the first one until the person picks another.
    for theme in themes.values():
        for mode, colours in theme.get("colours", {}).items() if theme.get("flames") else ():
            colours.update(flame_colours(next(iter(theme["flames"].values()))["heat"], mode))
    return elements, themes


def load_relations(root: pathlib.Path) -> dict:
    return json.loads((root / "system" / "relations.json").read_text(encoding="utf-8"))


def feeds(order: list[str], element: str) -> str:
    return order[(order.index(element) + 1) % 5]


def holds(order: list[str], element: str) -> str:
    return order[(order.index(element) + 2) % 5]


def standing(order: list[str], element: str, leader: str) -> str:
    """Where an element stands while `leader` is in charge."""
    return ("leading", "next", "silent", "held", "resting")[(order.index(element) - order.index(leader)) % 5]


def loop(order: list[str], result: str) -> tuple[str, str, str]:
    """The smallest whole: a source feeds the result, the result holds the brake, the brake holds the source."""
    at = order.index(result)
    return order[at - 1], result, order[(at + 2) % 5]


def relation_faults(elements: dict, relations: dict) -> list[str]:
    order = relations.get("order", [])
    if sorted(order) != sorted(elements):
        return ["relations: order must name each of the five elements once"]
    faults = []
    if tuple(relations.get("standings", {})) != STANDINGS:
        faults.append(f"relations: standings must be {', '.join(STANDINGS)}")
    for element in order:
        if set(relations.get("too-much", {}).get(element, {})) != {"source", "result", "brake"}:
            faults.append(f"relations: too-much.{element} needs source, result and brake")
    images = relations.get("images", {})
    for name, image in images.items():
        if name in elements or image.get("element") not in elements or not (image.get("vi") and image.get("is")):
            faults.append(f"relations: image {name} needs an element, vi and is, and a name of its own")
    for meeting in relations.get("meetings", []):
        of = meeting.get("of", [])
        known = [images.get(n, {}).get("element", n) for n in of]
        if len(of) != 2 or any(e not in elements for e in known):
            faults.append(f"relations: a meeting names an unknown side: {of}")
        elif known[1] != holds(order, known[0]) and known[0] != holds(order, known[1]):
            faults.append(f"relations: {of[0]} and {of[1]} do not hold one another")
        if not isinstance(meeting.get("good"), bool) or not meeting.get("ends"):
            faults.append(f"relations: the meeting of {' and '.join(of)} needs good and ends")
    return faults


def image_faults(relations: dict, theme: dict) -> list[str]:
    """A theme says which image of one of its elements it is, or that it is a special material without one."""
    image = theme.get("image", {})
    if "is" not in image or not image.get("why"):
        return ["image needs is (null for a special material) and why"]
    if image["is"] is None:
        return []
    known = relations["images"].get(image.get("is"))
    if known is None:
        return [f"image {image.get('is')} is not in system/relations.json"]
    if known["element"] not in theme.get("elements", []):
        return [f"image {image['is']} is {known['element']}, which is not one of its elements"]
    return []


def meet(relations: dict, a: str, b: str) -> list[str]:
    """What the theory says of two elements, or two images of them, side by side."""
    order, images = relations["order"], relations["images"]
    one, two = (images[n]["element"] if n in images else n for n in (a, b))
    if one == two:
        say = [f"both are {one}: they strengthen each other, unless there is too much"]
    elif two == feeds(order, one):
        say = [f"{one} feeds {two}: {two} grows, {one} is spent"]
    elif one == feeds(order, two):
        say = [f"{two} feeds {one}: {one} grows, {two} is spent"]
    else:
        strong, weak = (one, two) if two == holds(order, one) else (two, one)
        bridge = feeds(order, strong)
        say = [f"{strong} holds {weak}: a brake, and it costs {strong} strength too",
               f"bridge: {bridge}. {strong} feeds {bridge}, {bridge} feeds {weak}"]
    for meeting in relations["meetings"]:
        sides = [{n, images[n]["element"]} if n in images else {n} for n in meeting["of"]]
        if (a in sides[0] and b in sides[1]) or (b in sides[0] and a in sides[1]):
            say.append(f"{'good' if meeting['good'] else 'bad'}: {meeting['of'][0]} and {meeting['of'][1]}, {meeting['ends']}")
    return say


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8") if path.is_file() else ""


def headings(text: str) -> set[str]:
    return set(re.findall(r"^## (.+?)\s*$", text, re.M))


def doc_faults(text: str, wanted: tuple[str, ...], name: str) -> list[str]:
    if not text:
        return [f"{name} is missing"]
    faults = [f'{name} has no "## {h}"' for h in wanted if h not in headings(text)]
    for part in re.split(r"^## ", text, flags=re.M)[1:]:
        title, _, body = part.partition("\n")
        if title.strip() in wanted and len(body.split()) < 6:
            faults.append(f'{name}: "{title.strip()}" is empty')
    return faults


def facts_faults(root: pathlib.Path, theme: dict) -> list[str]:
    name = f"themes/materials/{theme.get('material')}.md"
    text = read(root / name)
    faults = doc_faults(text, FACTS, name)
    if text:
        if "On screen:" not in text:
            faults.append(f'{name}: no fact says "On screen:", what it means for a screen')
        if len(re.findall(r"\]\(https?://", text)) < 3:
            faults.append(f"{name} needs at least three sources with links")
    return faults


def part_there(root: pathlib.Path, theme_id: str, theme: dict, part: str) -> bool:
    kind = rust_name(theme_id)
    if part == "facts":
        return not facts_faults(root, theme)
    if part == "theory":
        return not doc_faults(read(root / "themes" / theme_id / "theory.md"), THEORY, "theory.md")
    if part == "painter":
        return bool(re.search(rf"\bKind::{kind}\b", read(root / "src" / "draw" / "material.rs")))
    if part == "sound":
        return bool(re.search(rf"\b{kind}\b", read(root / "src" / "draw" / "sound.rs")))
    if part == "charts":
        return bool(re.search(rf"\bM == {theme.get('kind')}\b", read(root / "src" / "draw" / "live" / "live.wgsl")))
    if part == "setup":
        look = re.search(r"pub enum Look \{(.*?)\}", read(root / "src" / "draw" / "scene" / "mod.rs"), re.S)
        return bool(look) and bool(re.search(rf"\b{kind}\b", look.group(1)))
    if part == "web":
        return (root / "web" / "materials" / f"{theme_id}.css").is_file()
    raise KeyError(part)


def number_faults(elements: dict, theme: dict) -> list[str]:
    """Faults in the numbers of a theme: elements, times, corners, colours."""
    faults = []
    own = theme.get("elements", [])
    if not own or len(set(own)) != len(own) or any(e not in elements for e in own):
        faults.append(f"elements must be one or more of {', '.join(elements)}, the leading one first")
        return faults
    lends = theme.get("lends", {})
    faults += [f"lends names {e}, which is not one of its elements" for e in lends if e not in own]
    used = {theme.get("sound")}
    if theme.get("sound") not in own:
        faults.append("sound must come from one of its elements")
    for moment in MOMENTS:
        time = theme.get("times", {}).get(moment, {})
        used.add(time.get("from"))
        if time.get("from") not in own:
            faults.append(f"times.{moment} must come from one of its elements")
        elif "ms" in time and not time.get("why"):
            faults.append(f"times.{moment} leaves its element without saying why")
        if time.get("ms", 0) > 1500 or (moment == "press" and time.get("ms", 0) > 120):
            faults.append(f"times.{moment} keeps the person waiting")
    for e in own:
        if e not in used and not lends.get(e):
            faults.append(f"{e} is named but answers nothing: give it a time or the sound, or say in lends which trait one sees")
    for corner in CORNERS:
        if not isinstance(theme.get("corners", {}).get(corner), (int, float)):
            faults.append(f"corners.{corner} is missing")
    for mode in ("light", "dark"):
        colours = theme.get("colours", {}).get(mode, {})
        bad = [c for c in COLOURS if not re.fullmatch(r"#[0-9a-f]{6}", str(colours.get(c)))]
        if bad:
            faults.append(f"colours.{mode} needs {', '.join(bad)} as #rrggbb")
            continue
        looks = {"": colours} | {f" {n}": colours | flame_colours(f["heat"], mode) for n, f in theme.get("flames", {}).items()}
        for look, shown in looks.items():
            for ink, ground in PAIRS:
                ratio = contrast(shown[ink], shown[ground])
                if ratio < CONTRAST:
                    faults.append(f"{mode}{look}: {ink} on {ground} is {ratio:.2f}:1, text needs {CONTRAST}:1")
    return faults


def next_step(root: pathlib.Path, elements: dict, theme_id: str, theme: dict) -> tuple[int, str]:
    """The first of the eight steps that is not done, 0 when all are."""
    brief = theme.get("brief")
    if theme.get("state") != "done" or brief is not None:
        empty = [q for q in QUESTIONS if not (brief or {}).get(q)]
        if empty:
            return 1, f"ask the owner: {', '.join(empty)} (theme.json, brief). Offer a suggestion with each question"
    gaps = theme.get("gaps", {})
    if "facts" not in gaps and (faults := facts_faults(root, theme)):
        return 2, "; ".join(faults)
    if "theory" not in gaps and (faults := doc_faults(read(root / "themes" / theme_id / "theory.md"), THEORY, "theory.md")):
        return 3, "; ".join(faults)
    if theme.get("state") != "done":
        if not theme.get("approved"):
            return 4, 'draw a sample (light, dark, under a hand), show it to the owner, and write their yes in "approved"'
        if faults := number_faults(elements, theme):
            return 5, "; ".join(faults)
        missing = [f"{p} ({PARTS[p]})" for p in PARTS if not part_there(root, theme_id, theme, p)]
        if missing:
            return 6, "build " + ", ".join(missing)
        return 7, 'run "theme.py check" and "theme.py speed", look at it on a real machine, then set state to "done"'
    return 0, "done"


def check(root: pathlib.Path) -> list[str]:
    elements, themes = load(root)
    relations = load_relations(root)
    faults, kinds, owns = relation_faults(elements, relations), {}, {}
    if faults:
        return faults
    for theme_id, theme in themes.items():
        if not re.fullmatch(r"[a-z][a-z0-9-]*", theme_id):
            faults.append(f"{theme_id}: a theme's folder is lower case, a word or words with hyphens")
        if not all(theme.get("name", {}).get(k) for k in ("vi", "en")):
            faults.append(f"{theme_id}: name needs vi and en")
        say = (theme.get("own") or "").strip().lower()
        if say and say in owns:
            faults.append(f"{theme_id}: its own reaction is the same as that of {owns[say]}")
        owns[say] = theme_id
        if theme.get("state") != "done":
            continue
        faults += [f"{theme_id}: {f}" for f in number_faults(elements, theme) + image_faults(relations, theme)]
        painter = read(root / "src" / "draw" / f"{theme_id}.rs")
        for name, flame in theme.get("flames", {}).items():
            row = ", ".join(f"hex(0x{c[1:]})" for c in flame["heat"])
            if row not in painter:
                faults.append(f"{theme_id}: src/draw/{theme_id}.rs burns {name} in other colours than theme.json")
        if not say:
            faults.append(f'{theme_id}: "own" must name one reaction that no other theme has')
        if theme.get("kind") in kinds:
            faults.append(f"{theme_id}: kind {theme['kind']} is taken by {kinds[theme['kind']]}")
        kinds[theme.get("kind")] = theme_id
        gaps = theme.get("gaps", {})
        for part, where in PARTS.items():
            there = part_there(root, theme_id, theme, part)
            if not there and not gaps.get(part):
                faults.append(f"{theme_id}: {part} is missing ({where}); build it, or give the reason in gaps")
            if there and part in gaps:
                faults.append(f"{theme_id}: {part} is there now, take it out of gaps")
        for part in gaps:
            if part not in PARTS:
                faults.append(f"{theme_id}: gaps names {part}, which is not a part")
    if sorted(kinds) != list(range(len(kinds))):
        faults.append("the kinds of finished themes must count from 0 without a hole")
    target = root / "ui" / "theme-data.slint"
    if not faults and read(target) != slint(elements, themes):
        faults.append("ui/theme-data.slint is stale: run python tools/theme.py sync")
    return faults


def done(themes: dict) -> list[dict]:
    return sorted((t for t in themes.values() if t.get("state") == "done"), key=lambda t: t["kind"])


def slint(elements: dict, themes: dict) -> str:
    """ui/theme-data.slint: every number of the finished themes, in the order of Material.kind."""
    def curve(name: str) -> str:
        return "cubic-bezier(" + ", ".join(f"{float(v)}" for v in elements[name]["curve"]) + ")"

    def ms(theme: dict, moment: str) -> int:
        time = theme["times"][moment]
        return time.get("ms", elements[time["from"]]["ms"][moment])

    ready = done(themes)
    out = [
        "// Written by tools/theme.py from system/elements.json and themes/*/theme.json.",
        "// Do not edit it here: change the theme and run `python tools/theme.py sync`.",
        "",
        "export struct ThemeInk {",
        *(f"    {c}: color," for c in COLOURS),
        "}",
        "",
        "export struct ThemeShape {",
        *(f"    {c}: length," for c in CORNERS),
        *(f"    {m}: duration," for m in MOMENTS),
        "}",
        "",
        "export global ThemeData {",
        "    // `Material.kind`, which is bound to it.",
        "    in-out property <int> kind: 0;",
    ]
    for mode in ("light", "dark"):
        out.append(f"    out property <[ThemeInk]> {mode}: [")
        for t in ready:
            row = ", ".join(f"{c}: {t['colours'][mode][c]}" for c in COLOURS)
            out.append(f"        {{ {row} }}, // {t['name']['en']}")
        out.append("    ];")
    # Slint has no lists in lists: one theme may have flames.
    burning = [t for t in ready if t.get("flames")]
    assert len(burning) <= 1, "the data file has room for the flames of one theme"
    for t in burning:
        out.append(f"    // The flames of {t['name']['en']}, in the order of `Material.flame`.")
        for lang in ("vi", "en"):
            out.append(f"    out property <[string]> flames-{lang}: [" + ", ".join(f'"{f[lang]}"' for f in t["flames"].values()) + "];")
        for mode in ("light", "dark"):
            out.append(f"    out property <[ThemeInk]> flames-{mode}: [")
            for name, f in t["flames"].items():
                shown = t["colours"][mode] | flame_colours(f["heat"], mode)
                out.append(f"        {{ {', '.join(f'{c}: {shown[c]}' for c in COLOURS)} }}, // {name}")
            out.append("    ];")
    out.append("    out property <[ThemeShape]> shape: [")
    for t in ready:
        row = [f"{c}: {t['corners'][c]}px" for c in CORNERS] + [f"{m}: {ms(t, m)}ms" for m in MOMENTS]
        out.append(f"        {{ {', '.join(row)} }}, // {t['name']['en']}")
    out.append("    ];")
    out.append("}")
    out.append("")
    out.append("// How each element runs from start to end. Apart from ThemeData, because Slint cannot hand")
    out.append("// an easing to Rust.")
    out.append("export global ElementCurves {")
    out += [f"    out property <easing> {name}: {curve(name)};" for name in elements]
    for moment in ("on", "off"):
        names = [t["times"][moment]["from"] for t in ready]
        last = max(set(names), key=names.count)
        test = "".join(f"ThemeData.kind == {i} ? root.{n} : " for i, n in enumerate(names) if n != last)
        out.append(f"    // The colour {'comes' if moment == 'on' else 'goes'}.")
        out.append(f"    out property <easing> {moment}: {test}root.{last};")
    out.append("}")
    return "\n".join(out) + "\n"


def new(root: pathlib.Path, theme_id: str) -> int:
    if not re.fullmatch(r"[a-z][a-z0-9-]*", theme_id):
        print("a theme's folder is lower case, a word or words with hyphens")
        return 2
    folder = root / "themes" / theme_id
    if folder.exists():
        print(f"themes/{theme_id} is there already")
        return 2
    folder.mkdir(parents=True)
    start = {
        "name": {"vi": "", "en": ""},
        "state": "draft",
        "brief": {q: "" for q in QUESTIONS} | {"guessed": []},
        "material": "",
        "elements": [],
        "own": "",
    }
    (folder / "theme.json").write_text(json.dumps(start, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"themes/{theme_id}/theme.json is there. Next: ask the owner the questions in its brief.")
    return 0


def speed(root: pathlib.Path) -> int:
    run = subprocess.run(
        ["cargo", "test", "--release", "--lib", "--features", "materials", "paint_time", "--", "--ignored", "--nocapture"],
        cwd=root, capture_output=True, text=True, check=False)
    rows = re.findall(r"material (\d+): key ([\d.]+) ms, tile [\d.]+ ms, large card ([\d.]+) ms", run.stdout)
    if not rows:
        print(run.stderr[-2000:])
        return 2
    _, themes = load(root)
    names = [t["name"]["en"] for t in done(themes)]
    slow = 0
    for kind, key, card in rows:
        late = [n for n, v in (("key", key), ("large card", card)) if float(v) > LIMITS[n]]
        slow += bool(late)
        print(f"{names[int(kind)]:<10} key {float(key):6.1f} ms   large card {float(card):6.1f} ms" + (f"   over: {', '.join(late)}" if late else ""))
    print(f"limits: key {LIMITS['key']} ms, large card {LIMITS['large card']} ms")
    return 1 if slow else 0


def selftest() -> int:
    elements, themes = load(ROOT)
    glass = json.loads(json.dumps(themes["glass"]))
    assert not number_faults(elements, glass)

    def broken(change, word):
        copy = json.loads(json.dumps(glass))
        change(copy)
        faults = number_faults(elements, copy)
        assert any(word in f for f in faults), (word, faults)

    broken(lambda t: t["colours"]["light"].update(ink2="#b0b8c8"), "text needs")
    broken(lambda t: t["times"]["on"].pop("why"), "without saying why")
    broken(lambda t: t["times"].update(on={"from": "fire"}), "one of its elements")
    broken(lambda t: t["times"].update(press={"from": "water", "ms": 300, "why": "slow"}), "waiting")
    broken(lambda t: t.update(elements=[]), "one or more")
    broken(lambda t: t.update(elements=["water", "metal", "water"]), "one or more")
    broken(lambda t: t.update(elements=["water", "metal", "fire"]), "fire is named but answers nothing")
    broken(lambda t: t.update(lends={"earth": "weight"}), "lends names earth")
    three = json.loads(json.dumps(glass))
    three.update(elements=["water", "metal", "fire"], lends={"fire": "a glow at the edge"})
    assert not number_faults(elements, three)
    broken(lambda t: t["corners"].pop("key"), "corners.key")
    broken(lambda t: t["colours"]["dark"].pop("sheet"), "sheet")
    relations = load_relations(ROOT)
    order = relations["order"]
    assert not relation_faults(elements, relations)
    assert [holds(order, e) for e in ("wood", "earth", "water", "fire", "metal")] == ["earth", "water", "fire", "metal", "wood"]
    assert loop(order, "wood") == ("water", "wood", "earth")
    for e in order:  # each loop closes, and a brake is bridged by what it feeds
        source, result, brake = loop(order, e)
        assert feeds(order, source) == result and holds(order, result) == brake and holds(order, brake) == source
        assert feeds(order, feeds(order, e)) == holds(order, e)
    # Winter: water leads, wood is next, metal rests, earth is held, fire is silent.
    assert {s: e for e in order for s in [standing(order, e, "water")]} == {
        "leading": "water", "next": "wood", "resting": "metal", "held": "earth", "silent": "fire"}
    assert any("bridge: wood" in line for line in meet(relations, "fire", "water"))
    assert any(line.startswith("bad: sea-gold") for line in meet(relations, "sea-gold", "field-plants"))
    assert not any("sword-steel" in line for line in meet(relations, "sea-gold", "field-plants"))
    wrong = json.loads(json.dumps(relations))
    wrong["meetings"][0]["of"] = ["rain", "field-plants"]
    assert any("do not hold" in f for f in relation_faults(elements, wrong))
    assert not image_faults(relations, glass)
    assert not image_faults(relations, themes["christmas"])  # wool: a special material
    assert image_faults(relations, {"elements": ["wood"]})
    assert image_faults(relations, glass | {"image": {"is": "pine", "why": "x"}})
    draft = {"name": {"vi": "", "en": ""}, "state": "draft", "brief": {}, "material": "none"}
    assert next_step(ROOT, elements, "none", draft)[0] == 1
    draft["brief"] = {q: "x" for q in QUESTIONS}
    assert next_step(ROOT, elements, "none", draft)[0] == 2
    assert doc_faults("## Story\n\n", ("Story",), "t") == ['t: "Story" is empty']
    cinder = json.loads(json.dumps(themes["cinder"]))
    assert not number_faults(elements, cinder)
    cinder["flames"]["blue"]["heat"][1] = "#9ab4f0"
    assert any("light blue" in f for f in number_faults(elements, cinder))
    assert round(contrast("#000000", "#ffffff"), 1) == 21.0
    print("selftest passed")
    return 0


def main(argv: list[str]) -> int:
    if argv == ["--selftest"]:
        return selftest()
    if len(argv) == 2 and argv[0] == "new":
        return new(ROOT, argv[1])
    if argv[:1] == ["next"] and len(argv) <= 2:
        elements, themes = load(ROOT)
        for theme_id in argv[1:] or themes:
            if theme_id not in themes:
                print(f"no theme called {theme_id}")
                return 2
            step, say = next_step(ROOT, elements, theme_id, themes[theme_id])
            gaps = themes[theme_id].get("gaps", {})
            print(f"{theme_id}: " + (f"step {step}, {say}" if step else say) + (f". Still open: {', '.join(gaps)}" if gaps else ""))
        return 0
    if argv == ["sync"]:
        (ROOT / "ui" / "theme-data.slint").write_text(slint(*load(ROOT)), encoding="utf-8", newline="\n")
        print("ui/theme-data.slint written")
        return 0
    if argv == ["check"]:
        faults = check(ROOT)
        print("\n".join(f"FAIL {f}" for f in faults) or "theme pass")
        return 1 if faults else 0
    if len(argv) == 3 and argv[0] == "meet":
        elements, relations = load(ROOT)[0], load_relations(ROOT)
        unknown = [n for n in argv[1:] if n not in elements and n not in relations["images"]]
        if unknown:
            print(f"unknown: {', '.join(unknown)}. Elements: {', '.join(elements)}. Images: {', '.join(relations['images'])}")
            return 2
        print("\n".join(meet(relations, *argv[1:])))
        return 0
    if argv == ["speed"]:
        return speed(ROOT)
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
