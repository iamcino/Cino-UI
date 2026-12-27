"""Keep the docs in step with the source.

    python tools/docs_check.py
    python tools/docs_check.py --selftest

Fails when, in README*, CONTRIBUTING, AGENTS or docs/*.md:

- a relative link or picture points to nothing, or an anchor to no heading;
- docs/components(.en).md misses an export of ui/index.slint, or names one
  that does not exist;
- docs/theming(.en).md misses an input of `Theme`;
- a page and its English twin have different heading levels or code blocks;
- a page has an em dash;
- .claude-plugin/marketplace.json and the folders of tools/skills differ.

docs/history, docs/pkg and docs/tooling are archives and are not checked.
"""
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
FENCE = re.compile(r"^(```|~~~).*?^\1[ \t]*$", re.M | re.S)
LINK = re.compile(r"\]\(([^)\s]+)\)|(?:src|srcset|href)=\"([^\"\s]+)\"")
HEADING = re.compile(r"^(#{1,6}) +(.+?) *$", re.M)
# About the kit's own CI, of no use in another project.
KIT_ONLY = {"cino-ui-gates"}


def pages(root):
    names = ["README.md", "README.en.md", "CONTRIBUTING.md", "AGENTS.md"]
    return [p for p in (root / n for n in names) if p.exists()] + sorted((root / "docs").glob("*.md"))


def prose(text):
    return FENCE.sub("", text)


def anchor(title):
    """GitHub's heading id: lower case, letters, digits, `-` and `_` only."""
    title = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", title).replace("`", "")
    return "".join(c for c in title.lower().replace(" ", "-") if c.isalnum() or c in "-_")


def anchors(text):
    seen, out = {}, set()
    for _, title in HEADING.findall(prose(text)):
        name = anchor(title)
        count = seen.get(name, 0)
        seen[name] = count + 1
        out.add(f"{name}-{count}" if count else name)
    return out


def check_links(path, root):
    errors = []
    for match in LINK.finditer(prose(path.read_text(encoding="utf-8"))):
        link = match.group(1) or match.group(2)
        if re.match(r"[a-z]+:", link):
            continue
        name, _, frag = link.partition("#")
        target = (path.parent / name).resolve() if name else path
        if not target.exists():
            errors.append(f"{path.relative_to(root)}: {link} points to nothing")
        elif frag and target.suffix == ".md" and frag not in anchors(target.read_text(encoding="utf-8")):
            errors.append(f"{path.relative_to(root)}: {link} has no such heading")
    return errors


def exports(index):
    names = set()
    for group in re.findall(r"^export \{([^}]*)\}", index, re.M):
        for item in filter(None, (x.strip() for x in group.split(","))):
            names.add(item.split(" as ")[-1].strip())
    return names


def listed(page):
    """Names in the first cell of each table row, as `Name`."""
    names = set()
    for row in re.findall(r"^\| (`[A-Z][^|]*) \|", prose(page), re.M):
        names.update(re.findall(r"`([A-Z]\w*)`", row))
    return names


def check_components(name, page, index):
    have, want = listed(page), exports(index)
    return [f"{name}: `{n}` is exported but not listed" for n in sorted(want - have)] + [
        f"{name}: `{n}` is not an export of ui/index.slint" for n in sorted(have - want)
    ]


def check_inputs(name, page, theme):
    body = theme[theme.index("export global Theme"):]
    inputs = re.findall(r"^    in(?:-out)? property <[^>]+> ([\w-]+)", body, re.M)
    return [f"{name}: Theme input `{i}` is not listed" for i in inputs if f"| `{i}` |" not in page]


def shape(text):
    return [len(h) for h, _ in HEADING.findall(prose(text))], len(FENCE.findall(text))


def check_twins(path, root):
    twin = path.with_name(path.stem + ".en.md")
    if path.name.endswith(".en.md") or not twin.exists():
        return []
    same = shape(path.read_text(encoding="utf-8")) == shape(twin.read_text(encoding="utf-8"))
    return [] if same else [f"{path.relative_to(root)}: headings or code blocks differ from {twin.name}"]


def check_skills(root):
    """The plugin offers every skill under the name its folder has."""
    market = root / ".claude-plugin/marketplace.json"
    if not market.exists():
        return []
    plugin = json.loads(market.read_text(encoding="utf-8"))["plugins"][0]
    listed = {pathlib.PurePosixPath(p).name for p in plugin["skills"]}
    folders = {p.parent.name: p.read_text(encoding="utf-8") for p in (root / plugin["source"]).glob("*/SKILL.md")}
    return [f"marketplace.json: skill {n} is not listed" for n in sorted(set(folders) - KIT_ONLY - listed)] + [
        f"marketplace.json: {n} is no skill to offer" for n in sorted(listed - (set(folders) - KIT_ONLY))] + [
        f"{n}: the name in SKILL.md is another" for n, t in sorted(folders.items()) if f"\nname: {n}\n" not in t]


def run(root):
    index = (root / "ui/index.slint").read_text(encoding="utf-8")
    theme = (root / "ui/theme.slint").read_text(encoding="utf-8")
    errors = check_skills(root)
    for path in pages(root):
        text = path.read_text(encoding="utf-8")
        errors += check_links(path, root) + check_twins(path, root)
        if "\u2014" in text:
            errors.append(f"{path.relative_to(root)}: em dash, use a plain hyphen")
        if path.name in ("components.md", "components.en.md"):
            errors += check_components(path.name, text, index)
        if path.name in ("theming.md", "theming.en.md"):
            errors += check_inputs(path.name, text, theme)
    return errors


def selftest():
    import tempfile

    index = "export { Alpha, B as Beta } from \"x.slint\";\n"
    theme = "export global Theme {\n    in-out property <bool> dark: true;\n    out property <int> x: 1;\n}\n"
    good = "# T\n\n## Một `hai`\n\n[a](#một-hai)\n\n| Name | Use |\n|---|---|\n| `Alpha`, `Beta` | x |\n| `dark` | x |\n"
    market = '{"plugins": [{"source": "./s", "skills": ["./a"]}]}'
    cases = {
        "clean": ({}, 0),
        "dead link": ({"docs/components.md": good + "[x](none.md)\n"}, 1),
        "dead anchor": ({"docs/components.md": good + "[x](#none)\n"}, 1),
        "missing export": ({"docs/components.md": good.replace(", `Beta`", "")}, 1),
        "unknown name": ({"docs/components.md": good.replace("`Beta`", "`Beta`, `Gone`")}, 1),
        "missing input": ({"docs/theming.md": good.replace("`dark`", "`light`")}, 1),
        "twins differ": ({"docs/theming.en.md": good + "## More\n"}, 1),
        "em dash": ({"README.md": "a \u2014 b\n"}, 1),
        "skills in step": ({".claude-plugin/marketplace.json": market, "s/a/SKILL.md": "---\nname: a\n"}, 0),
        "skill left out": ({".claude-plugin/marketplace.json": market, "s/a/SKILL.md": "---\nname: a\n",
                            "s/b/SKILL.md": "---\nname: c\n"}, 2),
        "skill gone": ({".claude-plugin/marketplace.json": market}, 1),
        "link in code": ({"README.md": "```\n[x](none.md)\n```\n"}, 0),
    }
    failed = 0
    for label, (change, want) in cases.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            files = {"ui/index.slint": index, "ui/theme.slint": theme, "README.md": "x\n"}
            files |= {f"docs/{n}{e}.md": good for n in ("components", "theming") for e in ("", ".en")}
            for name, text in (files | change).items():
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                (root / name).write_text(text, encoding="utf-8")
            got = run(root)
        if len(got) != want:
            failed += 1
            print(f"FAIL {label}: {got}")
    print("FAIL docs_check selftest" if failed else "PASS docs_check selftest")
    return 1 if failed else 0


if __name__ == "__main__":
    if "--selftest" in sys.argv:
        sys.exit(selftest())
    problems = run(ROOT)
    print("\n".join(problems) or "docs pass")
    sys.exit(1 if problems else 0)
