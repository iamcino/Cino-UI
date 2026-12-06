# -*- coding: utf-8 -*-
"""Tier-1 contrast gate for cino-ui theme tokens.

Reads theme.slint, checks label and label2 on the four surfaces in both
modes, and refuses to pass when a PAIRS name is missing from the dump.

  python tools/contrast.py --theme ui/theme.slint
  python tools/contrast.py --selftest

Exit 0 when every pair is at or above the AA floor. Exit 1 when a pair
misses. Exit 2 when the theme dump does not contain a PAIRS name.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

AA_FLOOR = 4.5
# House floor for disabled text. WCAG treats disabled text as exempt.
DISABLED_TEXT_FLOOR = 3.0

PAIRS = (
    ("label", "window-bg"),
    ("label", "sidebar-bg"),
    ("label", "group"),
    ("label", "group-alt"),
    ("label2", "window-bg"),
    ("label2", "sidebar-bg"),
    ("label2", "group"),
    ("label2", "group-alt"),
)

_COLOR_RE = re.compile(
    r"out property <color> ([a-z0-9-]+):\s*(?:dark\s*\?\s*(#[0-9a-fA-F]{6,8})\s*:\s*(#[0-9a-fA-F]{6,8})|(#[0-9a-fA-F]{6,8}))\s*;"
)


def parse_hex(value: str):
    raw = value[1:]
    if len(raw) == 6:
        rgb = tuple(int(raw[i : i + 2], 16) for i in (0, 2, 4))
        return rgb, 1.0
    if len(raw) == 8:
        rgb = tuple(int(raw[i : i + 2], 16) for i in (0, 2, 4))
        return rgb, int(raw[6:8], 16) / 255.0
    raise ValueError(value)


def dump_tokens(text: str) -> dict:
    """Map token name to {'light': (rgb, alpha), 'dark': (rgb, alpha)}."""
    if isinstance(text, bytes):
        text = text.decode("utf-8")
    text = text.replace("\r\n", "\n").replace("\r", "\n")
    out = {}
    for match in _COLOR_RE.finditer(text):
        name = match.group(1)
        if match.group(4):
            color = parse_hex(match.group(4))
            out[name] = {"light": color, "dark": color}
        else:
            out[name] = {
                "dark": parse_hex(match.group(2)),
                "light": parse_hex(match.group(3)),
            }
    return out


def _lin(channel: float) -> float:
    c = channel / 255.0
    if c <= 0.04045:
        return c / 12.92
    return ((c + 0.055) / 1.055) ** 2.4


def luminance(rgb) -> float:
    r, g, b = rgb
    return 0.2126 * _lin(r) + 0.7152 * _lin(g) + 0.0722 * _lin(b)


def contrast_ratio(a, b) -> float:
    la, lb = luminance(a), luminance(b)
    lighter, darker = max(la, lb), min(la, lb)
    return (lighter + 0.05) / (darker + 0.05)


def composite(fg, fg_a, bg):
    return tuple(round(fg[i] * fg_a + bg[i] * (1.0 - fg_a)) for i in range(3))


def effective_background(tokens, name, mode):
    rgb, alpha = tokens[name][mode]
    if alpha >= 1.0 or name == "window-bg":
        return rgb
    win, _ = tokens["window-bg"][mode]
    return composite(rgb, alpha, win)


def effective_foreground(tokens, name, mode, background):
    rgb, alpha = tokens[name][mode]
    if alpha >= 1.0:
        return rgb
    return composite(rgb, alpha, background)


def missing_pair_names(tokens) -> list:
    needed = []
    for fg, bg in PAIRS:
        if fg not in needed and fg not in tokens:
            needed.append(fg)
        if bg not in needed and bg not in tokens:
            needed.append(bg)
    if "window-bg" not in tokens and "window-bg" not in needed:
        needed.append("window-bg")
    return needed


def evaluate(tokens):
    missing = missing_pair_names(tokens)
    if missing:
        return 2, [f"config: missing {name}" for name in missing]
    lines = [
        f"disabled-text floor {DISABLED_TEXT_FLOOR:.1f} WCAG-exempt",
        f"aa floor {AA_FLOOR:.1f}",
    ]
    worst = None
    failed = False
    for mode in ("light", "dark"):
        for fg_name, bg_name in PAIRS:
            background = effective_background(tokens, bg_name, mode)
            foreground = effective_foreground(tokens, fg_name, mode, background)
            ratio = contrast_ratio(foreground, background)
            flag = "OK" if ratio + 1e-9 >= AA_FLOOR else "LOW"
            if flag == "LOW":
                failed = True
            lines.append(f"{flag} {mode} {fg_name} on {bg_name} {ratio:.2f}")
            if fg_name == "label2" and mode == "light":
                if worst is None or ratio < worst[0]:
                    worst = (ratio, bg_name)
    if worst is not None:
        lines.append(f"worst light label2 {worst[0]:.2f} on {worst[1]}")
    if failed:
        lines.append("contrast fail")
        return 1, lines
    lines.append("contrast pass")
    return 0, lines


def _hsl_to_rgb(hue: float, sat: float, light: float):
    hue = hue % 360.0
    c = (1.0 - abs(2.0 * light - 1.0)) * sat
    hp = hue / 60.0
    x = c * (1.0 - abs(hp % 2.0 - 1.0))
    if hp < 1:
        r, g, b = c, x, 0.0
    elif hp < 2:
        r, g, b = x, c, 0.0
    elif hp < 3:
        r, g, b = 0.0, c, x
    elif hp < 4:
        r, g, b = 0.0, x, c
    elif hp < 5:
        r, g, b = x, 0.0, c
    else:
        r, g, b = c, 0.0, x
    m = light - c / 2.0
    return tuple(max(0, min(255, round((channel + m) * 255.0))) for channel in (r, g, b))


def _ratio_against(rgb, background) -> float:
    return contrast_ratio(rgb, background)


def solve_light(hue: float, sat: float, background_hex: str, target: float):
    """Darken (lightness downward) until the contrast floor holds.

    Returns the lightest RGB that still meets `target` on a light background.
    """
    background, _ = parse_hex(background_hex if background_hex.startswith("#") else "#" + background_hex)
    best = None
    light = 1.0
    while light >= 0.0:
        rgb = _hsl_to_rgb(hue, sat, light)
        if _ratio_against(rgb, background) + 1e-9 >= target:
            best = rgb
            break
        light -= 0.0005
    return best


def solve_dark(hue: float, sat: float, background_hex: str, target: float):
    """Lighten (lightness upward) until the contrast floor holds.

    Returns the darkest RGB that still meets `target` on a dark background.
    """
    background, _ = parse_hex(background_hex if background_hex.startswith("#") else "#" + background_hex)
    best = None
    light = 0.0
    while light <= 1.0:
        rgb = _hsl_to_rgb(hue, sat, light)
        if _ratio_against(rgb, background) + 1e-9 >= target:
            best = rgb
            break
        light += 0.0005
    return best


def selftest() -> int:
    got = solve_light(213, 0.17, "FFFFFF", 5.0)
    want = (0x5F, 0x70, 0x86)
    ok = got is not None and all(abs(got[i] - want[i]) <= 1 for i in range(3))
    print(f"{'PASS' if ok else 'FAIL'} E-1 solve_light {got} target {want}")
    if not ok:
        return 1
    # Direction split: the dark solver must move the other way, so the same
    # call against black is not the light-solver color.
    dark = solve_dark(213, 0.17, "000000", 5.0)
    if dark is None or dark == got:
        print(f"FAIL E-1 solve_dark {dark}")
        return 1
    print(f"PASS E-1 solve_dark {dark}")
    empty = dump_tokens("export global Theme {\n}\n")
    code, lines = evaluate(empty)
    if code != 2 or not any(ln.startswith("config: missing") for ln in lines):
        print(f"FAIL E-2 {code} {lines}")
        return 1
    print("PASS E-2 missing names exit 2")
    print("selftest passed")
    return 0


def main(argv=None) -> int:
    argv = list(sys.argv[1:] if argv is None else argv)
    if "--selftest" in argv:
        return selftest()
    theme = None
    if "--theme" in argv:
        theme = argv[argv.index("--theme") + 1]
    if not theme:
        print("config: need --theme", file=sys.stderr)
        return 2
    path = Path(theme)
    if not path.is_file():
        print(f"config: theme missing: {path}", file=sys.stderr)
        return 2
    tokens = dump_tokens(path.read_bytes())
    code, lines = evaluate(tokens)
    sink = sys.stderr if code == 2 else sys.stdout
    for line in lines:
        print(line, file=sink)
    return code


if __name__ == "__main__":
    sys.exit(main())
