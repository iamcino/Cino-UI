# -*- coding: utf-8 -*-
"""Upgrade check for apps on cino-ui. Stdlib only.

Run it on an app's source folder before bumping the cino-ui dependency:

    python tools/upgrade_check.py path/to/app

It reads the app's .slint and .rs files and lists what the next release
changes under it (see docs/UPGRADING.md). Lines start with ERROR (the app
will not build or will look wrong), WARN (still builds, but misses a fix)
or INFO (an opt-in the app may want). Exit 1 when any ERROR is found,
0 otherwise, 2 when the folder cannot be read.

`--selftest` runs the checks on small built-in samples.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

SKIP = {".git", "target", "node_modules", ".venv", "vendor", "__pycache__"}

# (level, id, pattern, applies to suffix, message)
LINE_RULES = (
    (
        "ERROR",
        "liquid-glass",
        re.compile(
            r"\bTheme\.(famil(y|ies)|glass)(?![\w])[\w-]*|\b(ThemeSwitch|glass-droplet|show-family)\b"
            r"|\b(family|glass-(style|opacity|icon-style))-changed\b"
        ),
        ".slint",
        "Liquid Glass became the Glass material (Material.kind: 1), see docs/UPGRADING.md.",
    ),
    (
        "ERROR",
        "liquid-glass-rust",
        re.compile(r"\b[sg]et_(family|glass_\w+)\s*\(|\bcino_ui::glass\b"),
        ".rs",
        "Liquid Glass became the Glass material (Material.kind: 1), see docs/UPGRADING.md.",
    ),
    (
        "ERROR",
        "ember-renamed",
        re.compile(r"\bMaterial\.ember(-name)?(?![\w-])"),
        ".slint",
        "Ember became Cinder in 0.19: write Material.cinder and Material.cinder-name, the kind is still 6.",
    ),
    (
        "ERROR",
        "flow-map",
        re.compile(r"\bFlow(Map|End|Stream)\b"),
        ".slint",
        "FlowMap became StatRows in 0.19: a row for each end on the left, its streams as parts, see docs/UPGRADING.md.",
    ),
    (
        "ERROR",
        "icons-renamed",
        re.compile(r"(?<![\w-])Icons\.(?=[a-z])"),
        ".slint",
        "The Icons global is called Cino since 0.11 (Fluent icons stay in Fluent): write Cino.<name>, same names.",
    ),
    (
        "ERROR",
        "icons-import",
        re.compile(r"\bimport\s*\{[^}]*(?<![\w-])Icons(?![\w-])[^}]*\}\s*from", re.S),
        ".slint",
        "Import Cino instead of Icons since 0.11.",
    ),
    (
        "ERROR",
        "glass-fill-gradient",
        re.compile(r"GlassSurface\b[^}]*?\bfill\s*:\s*@(linear|radial)-gradient", re.S),
        ".slint",
        "GlassSurface.fill is a colour since 0.11: pass a flat colour, not a gradient.",
    ),
    (
        "WARN",
        "raw-accent-paint",
        re.compile(r"\b(background|fill|color|stroke)\s*:\s*Theme\.accent\s*;"),
        ".slint",
        "Theme.accent painted raw: use Theme.accent-fill for fills and Theme.accent-text for text (WCAG AA for every accent).",
    ),
    (
        "WARN",
        "label3-text",
        re.compile(r"\bcolor\s*:\s*Theme\.label3\b"),
        ".slint",
        "Theme.label3 as text colour is about 4.0:1 in light mode: use Theme.label2.",
    ),
    (
        "INFO",
        "context-menu-esc",
        re.compile(r"\bContextMenu\s*\{(?![^}]*\bdismissed\b)", re.S),
        ".slint",
        "ContextMenu without a dismissed handler: Esc does nothing until the app closes the menu there.",
    ),
)


KIT_INDEX = Path(__file__).resolve().parent.parent / "ui" / "index.slint"


def kit_names() -> set[str]:
    """Every name the kit exports from ui/index.slint."""
    try:
        text = KIT_INDEX.read_text(encoding="utf-8")
    except OSError:
        return set()
    names = set()
    for m in re.finditer(r"export\s*\{([^}]*)\}\s*from", text):
        names.update(n.strip() for n in m.group(1).split(",") if n.strip())
    return names


def _imports(text: str, source: str) -> set[str]:
    """Names a .slint file imports from `source` (aliases give the local name)."""
    out = set()
    for m in re.finditer(r"import\s*\{([^}]*)\}\s*from\s*\"" + re.escape(source) + r"\"", text, re.S):
        for part in m.group(1).split(","):
            part = part.strip()
            if part:
                out.add(part.split(" as ")[-1].strip())
    return out


def _files(root: Path):
    for path in sorted(root.rglob("*")):
        if path.is_file() and path.suffix in (".slint", ".rs") and not (set(path.parts) & SKIP):
            yield path


def _line_of(text: str, index: int) -> int:
    return text.count("\n", 0, index) + 1


def check(root: Path) -> list[str]:
    out: list[str] = []
    slint_text: dict[Path, str] = {}
    rust_text: dict[Path, str] = {}
    for path in _files(root):
        try:
            text = path.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError):
            continue
        (slint_text if path.suffix == ".slint" else rust_text)[path] = text
        for level, rule, pattern, suffix, message in LINE_RULES:
            if path.suffix != suffix:
                continue
            for m in pattern.finditer(text):
                out.append(f"{level} {rule} {path.relative_to(root)}:{_line_of(text, m.start())}: {message}")

    # Slint imports name by name, so a new kit component never clashes on
    # its own. It clashes when one file imports the same name from the kit
    # and from std-widgets, or imports it from the kit and also defines it.
    kit = kit_names()
    for path, text in slint_text.items():
        rel = path.relative_to(root)
        from_kit = _imports(text, "@cino-ui")
        from_std = _imports(text, "std-widgets.slint")
        defined = set(re.findall(r"(?m)^\s*(?:export\s+)?component\s+([A-Za-z][\w-]*)", text))
        for name in sorted(from_kit & from_std):
            out.append(f'ERROR name-clash {rel}: {name} is imported from both "@cino-ui" and std-widgets; rename one with `as`.')
        for name in sorted(from_kit & defined):
            out.append(f'ERROR name-clash {rel}: {name} is imported from "@cino-ui" and also defined here; rename one with `as`.')
        for name in sorted((defined - from_kit) & kit):
            out.append(f"INFO kit-has-it {rel}: the app defines its own {name}; the kit has one too (no clash, the imports are explicit), consider using the kit's.")

    exported = " ".join(
        m.group(1) for t in slint_text.values() for m in re.finditer(r'export\s*\{([^}]*)\}\s*from\s*"@cino-ui"', t)
    )
    exports = set(re.findall(r"[A-Za-z]+", exported))
    rust_all = "\n".join(rust_text.values())
    uses_bootstrap = "bootstrap!" in rust_all
    uses_contrast = uses_bootstrap or "contrast_colors!" in rust_all or "set_contrast_colors" in rust_all
    if uses_bootstrap:
        for name in ("Theme", "Lang", "AppearanceEvents"):
            if name not in exports:
                out.append(f'ERROR bootstrap-export: bootstrap! needs {name} re-exported from "@cino-ui".')
    elif rust_text and slint_text:
        out.append("INFO bootstrap: cino_ui::bootstrap! can replace the app's own Theme / Lang / settings wiring (docs/UPGRADING.md).")
    if rust_text and not uses_contrast:
        out.append("INFO high-contrast: the app does not follow Windows contrast themes or text size yet (Theme.high-contrast, Theme.text-scale).")
    return out


SAMPLES = {
    "ui/app.slint": (
        'import { GlassSurface, ContextMenu, Icons, Icon } from "@cino-ui";\n'
        'export { Theme, Lang } from "@cino-ui";\n'
        "component D { Icon { icon: Icons.home; } }\n"
        "component A { GlassSurface { fill: @linear-gradient(90deg, red 0%, blue 100%); } }\n"
        "component B { Rectangle { background: Theme.accent; } Text { color: Theme.label3; } }\n"
        "component C { ContextMenu { entries: []; } }\n"
        "component E { ProgressBar { glass-droplet: false; } Rectangle { background: Theme.glass-popup; visible: Material.ember; } }\n"
    ),
    "ui/clash.slint": (
        'import { FlowMap } from "@cino-ui";\n'
        'import { ComboBox } from "@cino-ui";\n'
        'import { ComboBox } from "std-widgets.slint";\n'
    ),
    "src/main.rs": "fn main() { let _kit = cino_ui::bootstrap!(ui, \"app\"); theme.set_family(1); }\n",
}

CLEAN = {
    "ui/app.slint": (
        'export { Theme, Lang, ContrastColors, AppearanceEvents } from "@cino-ui";\n'
        "component B { Rectangle { background: Theme.accent-fill; } Text { color: Theme.label2; } }\n"
        "component C { ContextMenu { dismissed => { } } }\n"
        "component D { Icon { icon: Cino.home; } property <int> n: MyIcons.count; }\n"
    ),
    "src/main.rs": "fn main() { let _kit = cino_ui::bootstrap!(ui, \"app\"); }\n",
}


def _write(root: Path, files: dict[str, str]) -> None:
    for name, text in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")


def selftest() -> int:
    import tempfile

    with tempfile.TemporaryDirectory() as tmp:
        bad, good = Path(tmp, "bad"), Path(tmp, "good")
        _write(bad, SAMPLES)
        _write(good, CLEAN)
        found = {line.split()[1] for line in check(bad)}
        want = {"glass-fill-gradient", "raw-accent-paint", "label3-text", "context-menu-esc",
                "bootstrap-export:", "icons-renamed", "icons-import", "name-clash", "liquid-glass", "liquid-glass-rust", "ember-renamed", "flow-map"}
        missing = want - found
        if missing:
            print(f"selftest failed: missing {sorted(missing)} in {sorted(found)}")
            return 1
        clean = [line for line in check(good) if not line.startswith("INFO")]
        if clean:
            print("selftest failed: clean sample reported", clean)
            return 1
    print("selftest passed")
    return 0


def main(argv=None) -> int:
    argv = sys.argv[1:] if argv is None else argv
    if argv == ["--selftest"]:
        return selftest()
    if len(argv) != 1:
        print(__doc__.strip().splitlines()[0])
        print("usage: upgrade_check.py <app folder> | --selftest")
        return 2
    root = Path(argv[0])
    if not root.is_dir():
        print(f"not a folder: {root}")
        return 2
    lines = check(root)
    for line in lines:
        print(line)
    errors = sum(line.startswith("ERROR") for line in lines)
    print(f"upgrade check: {errors} error(s), {len(lines) - errors} other note(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
