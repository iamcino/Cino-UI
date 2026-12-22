# -*- coding: utf-8 -*-
"""Contrast gate for cino-ui theme tokens, both theme families.

Reads theme.slint and evaluates the Theme global with a small evaluator for
the subset of Slint expressions the theme uses (ternaries, comparisons,
arithmetic, max / min / clamp, `.with-alpha()`, array indexing), so tokens
that branch on `family`, `glass-opacity` or `frosted` are measured as Slint
computes them.

  python tools/contrast.py --theme ui/theme.slint
  python tools/contrast.py --selftest

Cinder (family 0) is exact: every surface is solid, so alpha is composited
onto the real surface before the WCAG ratio is taken. Over Mica, the
backdrop is estimated by the solid Cinder base. Liquid Glass (family 1) is
composited layer by layer over five solid reference backdrops (black, dark,
neutral, light, white): backdrop, then window-bg, then the card or sidebar,
then the text. A blurred desktop keeps roughly its average brightness, so a
solid backdrop is a fair estimate; a busy photo can still land lower.

Gates (exit 1 when any misses):
  Cinder, solid and over Mica: label and label2 on the four surfaces and
    label on popups, 4.5:1; the off-switch edge on group, 3:1.
  Liquid Glass, every preset and backdrop: label on group, sidebar and
    popup, 4.5:1. label2 on group, 4.5:1 for Regular and Clear, and for
    Crystal too when `frosted` is on. Page title (label on window-bg, large
    text), 3:1 when `frosted` is on. Reduced transparency: the Cinder pairs.
  Glass separator on group, every preset and backdrop: 1.3:1 (hairline).
  Liquid Glass with `frosted` on: label and label2 straight on the window
    (group headings, page leads), 4.5:1; label on the toast, always.
  Accent and status roles, every curated accent (Cinder, Cinder over Mica,
    reduced transparency, and Liquid Glass when `frosted` is on):
    on-accent on accent-fill and accent-text, success / warning /
    danger-text on group, group-alt and their 10% badge tint, 4.5:1;
    accent-fill on group and on the track, knob-on on the fill, the slider
    dot on its thumb, status inks on the track, focus ring, 3:1. The
    solid pairs (text and knob on the fill, the slider dot) and the badges
    are gated in every glass case, since the wallpaper cannot reach them.
  Sweep: every Oklch hue, chroma and lightness as the accent, Cinder roles
    on-accent / accent-fill / accent-text, so an app's own accent is safe.
  Contrast themes (Windows High Contrast, Aquatic and Desert), both
    families: every text role on every surface 4.5:1, edges, focus ring,
    selection outline and knobs 3:1, and every surface the system window
    colour (no tints or translucency left).
Cinder hairlines (separator, sidebar-sel) and the ungated glass pairs are
printed with `--` for review.

Exit 0 when every gate passes. Exit 1 when one misses. Exit 2 when the
theme cannot be read or a PAIRS name is missing.
"""
from __future__ import annotations

import math
import re
import sys
from pathlib import Path

AA_FLOOR = 4.5
# Large text (page titles) and non-text UI edges (WCAG 1.4.3 / 1.4.11).
LARGE_FLOOR = 3.0
NON_TEXT_FLOOR = 3.0
# Glass hairlines (separator on a card) sit on a moving backdrop, so they
# and the edge of a secondary button (its label already carries the 4.5:1)
# get a floor of their own: low enough to stay a hairline, high enough to
# still split rows on the palest wallpaper.
HAIRLINE_FLOOR = 1.3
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

# Liquid Glass material presets, as AppearanceGroup sets them.
GLASS_PRESETS = (("Regular", 0, 0.45), ("Clear", 1, 0.20), ("Crystal", 2, 0.05))
BACKDROPS = (
    ("black", "#000000"),
    ("dark", "#1e2430"),
    ("neutral", "#7a8699"),
    ("light", "#e8e8e8"),
    ("white", "#ffffff"),
)
# Mica is the desktop wallpaper blurred under a heavy tint; its average is
# close to the Cinder base, which stands in for it here.
MICA = {"dark": "#202020", "light": "#f3f3f3"}


def parse_hex(value: str):
    raw = value[1:]
    if len(raw) == 6:
        rgb = tuple(int(raw[i : i + 2], 16) for i in (0, 2, 4))
        return rgb, 1.0
    if len(raw) == 8:
        rgb = tuple(int(raw[i : i + 2], 16) for i in (0, 2, 4))
        return rgb, int(raw[6:8], 16) / 255.0
    raise ValueError(value)


# --- Slint subset evaluator -------------------------------------------------


class Color:
    """RGBA with 8-bit channels, as Slint stores a colour."""

    __slots__ = ("rgb", "a")

    def __init__(self, rgb, a):
        self.rgb = tuple(int(c) for c in rgb)
        self.a = round(max(0.0, min(1.0, a)) * 255) / 255.0

    def with_alpha(self, a):
        return Color(self.rgb, a)

    def __eq__(self, other):
        return isinstance(other, Color) and self.rgb == other.rgb and abs(self.a - other.a) < 1e-9

    def __repr__(self):
        return "#%02x%02x%02x%02x" % (*self.rgb, round(self.a * 255))


def _srgb_to_linear(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def _linear_to_srgb(c):
    return c * 12.92 if c <= 0.0031308 else 1.055 * c ** (1.0 / 2.4) - 0.055


def to_oklch(color):
    """Slint's `color.to-oklch()` (i-slint-core 1.19 graphics/color.rs)."""
    r, g, b = (_srgb_to_linear(c / 255.0) for c in color.rgb)
    l_ = (0.41222146 * r + 0.53633255 * g + 0.051445995 * b) ** (1.0 / 3.0)
    m_ = (0.2119035 * r + 0.6806995 * g + 0.10739696 * b) ** (1.0 / 3.0)
    s_ = (0.08830246 * r + 0.28171885 * g + 0.6299787 * b) ** (1.0 / 3.0)
    lab_l = 0.21045426 * l_ + 0.7936178 * m_ - 0.004072047 * s_
    lab_a = 1.9779985 * l_ - 2.4285922 * m_ + 0.4505937 * s_
    lab_b = 0.025904037 * l_ + 0.78277177 * m_ - 0.80867577 * s_
    chroma = math.hypot(lab_a, lab_b)
    hue = 0.0 if chroma < 0.00001 else math.degrees(math.atan2(lab_b, lab_a)) % 360.0
    return {"lightness": lab_l, "chroma": chroma, "hue": hue, "alpha": color.a}


def from_oklch(lightness, chroma, hue, alpha=1.0):
    """Slint's `oklch(l, c, h, a)`: per-channel clamp into sRGB, 8-bit."""
    a = chroma * math.cos(math.radians(hue))
    b = chroma * math.sin(math.radians(hue))
    l_ = lightness + 0.39633778 * a + 0.21580376 * b
    m_ = lightness - 0.105561346 * a - 0.06385417 * b
    s_ = lightness - 0.08948418 * a - 1.2914855 * b
    lc, mc, sc = l_ ** 3, m_ ** 3, s_ ** 3
    lin = (
        4.0767417 * lc - 3.3077116 * mc + 0.23096994 * sc,
        -1.268438 * lc + 2.6097574 * mc - 0.34131938 * sc,
        -0.0041960863 * lc - 0.7034186 * mc + 1.7076147 * sc,
    )
    rgb = []
    for c in lin:
        v = _linear_to_srgb(c) if c > 0 else c * 12.92
        rgb.append(round(max(0.0, min(1.0, v)) * 255))
    return Color(rgb, alpha)


class Gradient:
    __slots__ = ("stops",)

    def __init__(self, stops):
        self.stops = stops


_TOKEN_RE = re.compile(
    r"\s*(?:"
    r"(?P<hex>#[0-9a-fA-F]{8}|#[0-9a-fA-F]{6}|#[0-9a-fA-F]{3,4}\b)"
    r"|(?P<num>\d+(?:\.\d*)?|\.\d+)(?P<unit>px|deg|%)?"
    r"|(?P<str>\"(?:\\.|[^\"\\])*\")"
    r"|(?P<at>@[a-z-]+)"
    r"|(?P<id>[A-Za-z_][A-Za-z0-9_-]*)"
    r"|(?P<op>\|\||&&|==|!=|<=|>=|[?:<>+\-*/!(),.\[\]{}])"
    r")"
)


def _tokenize(src):
    out, pos = [], 0
    src = src.strip()
    while pos < len(src):
        m = _TOKEN_RE.match(src, pos)
        if not m or m.end() == pos:
            raise ValueError(f"cannot tokenize at: {src[pos:pos + 30]!r}")
        pos = m.end()
        if m.group("num") is not None:
            out.append(("num", float(m.group("num")), m.group("unit")))
        elif m.group("hex") is not None:
            out.append(("hex", m.group("hex"), None))
        elif m.group("str") is not None:
            out.append(("str", m.group("str")[1:-1], None))
        elif m.group("at") is not None:
            out.append(("at", m.group("at"), None))
        elif m.group("id") is not None:
            out.append(("id", m.group("id"), None))
        else:
            out.append(("op", m.group("op"), None))
    return out


def _hex_color(text):
    raw = text[1:]
    if len(raw) in (3, 4):
        raw = "".join(c * 2 for c in raw)
    rgb, a = parse_hex("#" + raw)
    return Color(rgb, a)


class _Parser:
    """Recursive-descent parser producing nested tuples (a tiny AST)."""

    LEVELS = (("||",), ("&&",), ("==", "!="), ("<", ">", "<=", ">="), ("+", "-"), ("*", "/"))

    def __init__(self, tokens):
        self.t, self.i = tokens, 0

    def peek(self, value=None):
        if self.i >= len(self.t):
            return None
        tok = self.t[self.i]
        if value is None or (tok[0] in ("op", "id") and tok[1] == value):
            return tok
        return None

    def take(self, value=None):
        tok = self.peek(value)
        if tok is None:
            raise ValueError(f"expected {value!r} at token {self.i}")
        self.i += 1
        return tok

    def parse(self):
        node = self.ternary()
        if self.i != len(self.t):
            raise ValueError(f"trailing tokens from {self.i}: {self.t[self.i:self.i + 3]}")
        return node

    def ternary(self):
        cond = self.binary(0)
        if self.peek("?"):
            self.take("?")
            yes = self.ternary()
            self.take(":")
            no = self.ternary()
            return ("?", cond, yes, no)
        return cond

    def binary(self, level):
        if level == len(self.LEVELS):
            return self.unary()
        left = self.binary(level + 1)
        while True:
            tok = self.peek()
            if tok and tok[0] == "op" and tok[1] in self.LEVELS[level]:
                self.i += 1
                left = ("bin", tok[1], left, self.binary(level + 1))
            else:
                return left

    def unary(self):
        if self.peek("!"):
            self.take("!")
            return ("not", self.unary())
        if self.peek("-"):
            self.take("-")
            return ("neg", self.unary())
        return self.postfix(self.primary())

    def postfix(self, node):
        while True:
            if self.peek("."):
                self.take(".")
                name = self.take()[1]
                if self.peek("("):
                    node = ("method", name, node, self.args())
                else:
                    node = ("field", name, node)
            elif self.peek("["):
                self.take("[")
                idx = self.ternary()
                self.take("]")
                node = ("index", node, idx)
            else:
                return node

    def args(self):
        self.take("(")
        out = []
        while not self.peek(")"):
            out.append(self.ternary())
            if self.peek(","):
                self.take(",")
        self.take(")")
        return out

    def primary(self):
        kind, value, unit = self.take()
        if kind == "num":
            return ("lit", value / 100.0 if unit == "%" else value)
        if kind == "hex":
            return ("lit", _hex_color(value))
        if kind == "str":
            return ("lit", value)
        if kind == "at":
            if value != "@linear-gradient":
                raise ValueError(value)
            self.take("(")
            angle = self.ternary()
            stops = []
            while self.peek(","):
                self.take(",")
                # A stop is `<colour> <position>`.
                color = self.postfix(self.primary())
                stops.append((color, self.ternary()))
            self.take(")")
            return ("grad", angle, stops)
        if kind == "op" and value == "(":
            node = self.ternary()
            self.take(")")
            return node
        if kind == "op" and value == "{":
            fields = []
            while not self.peek("}"):
                name = self.take()[1]
                self.take(":")
                fields.append((name, self.ternary()))
                if self.peek(","):
                    self.take(",")
            self.take("}")
            return ("struct", fields)
        if kind == "op" and value == "[":
            items = []
            while not self.peek("]"):
                items.append(self.ternary())
                if self.peek(","):
                    self.take(",")
            self.take("]")
            return ("list", items)
        if kind == "id":
            if value in ("true", "false"):
                return ("lit", value == "true")
            if value == "transparent":
                return ("lit", Color((0, 0, 0), 0.0))
            if self.peek("("):
                return ("call", value, self.args())
            return ("ref", value)
        raise ValueError(f"unexpected token {value!r}")


class ThemeModel:
    """Theme global properties and an evaluator over a set of inputs."""

    _PROP_RE = re.compile(
        r"(?:in-out|in|out|private)?\s*property\s*<([A-Za-z\[\]]+)>\s*([a-z0-9-]+)\s*(?::\s*(.*?))?;",
        re.S,
    )

    def __init__(self, text):
        if isinstance(text, bytes):
            text = text.decode("utf-8")
        text = re.sub(r"//[^\n]*", "", text.replace("\r\n", "\n").replace("\r", "\n"))
        body = re.search(r"export\s+global\s+Theme\s*\{(.*)\}", text, re.S)
        self.props, self.types = {}, {}
        if not body:
            return
        for m in self._PROP_RE.finditer(body.group(1)):
            self.types[m.group(2)] = m.group(1)
            if m.group(3) is not None:
                self.props[m.group(2)] = _Parser(_tokenize(m.group(3))).parse()

    def bind(self, **inputs):
        """A scope with inputs overridden (snake_case names map to kebab-case)."""
        return _Scope(self, {k.replace("_", "-"): v for k, v in inputs.items()})


class _Scope:
    def __init__(self, model, inputs):
        self.model, self.inputs, self.cache = model, inputs, {}

    def __getitem__(self, name):
        if name in self.inputs:
            return self.inputs[name]
        if name not in self.cache:
            if name not in self.model.props:
                raise KeyError(name)
            self.cache[name] = self.ev(self.model.props[name])
        return self.cache[name]

    def ev(self, node):
        kind = node[0]
        if kind == "lit":
            return node[1]
        if kind == "ref":
            return self[node[1]]
        if kind == "?":
            return self.ev(node[2]) if self.ev(node[1]) else self.ev(node[3])
        if kind == "not":
            return not self.ev(node[1])
        if kind == "neg":
            return -self.ev(node[1])
        if kind == "bin":
            op, a = node[1], self.ev(node[2])
            if op == "&&":
                return bool(a) and bool(self.ev(node[3]))
            if op == "||":
                return bool(a) or bool(self.ev(node[3]))
            b = self.ev(node[3])
            return {
                "==": lambda: a == b, "!=": lambda: a != b,
                "<": lambda: a < b, ">": lambda: a > b,
                "<=": lambda: a <= b, ">=": lambda: a >= b,
                "+": lambda: a + b, "-": lambda: a - b,
                "*": lambda: a * b, "/": lambda: a / b,
            }[op]()
        if kind == "call":
            args = [self.ev(a) for a in node[2]]
            if node[1] == "max":
                return max(args)
            if node[1] == "min":
                return min(args)
            if node[1] == "clamp":
                return max(args[1], min(args[2], args[0]))
            if node[1] == "oklch":
                return from_oklch(*args)
            raise ValueError(f"unknown function {node[1]}")
        if kind == "method":
            target = self.ev(node[2])
            args = [self.ev(a) for a in node[3]]
            if node[1] == "with-alpha" and isinstance(target, Color):
                return target.with_alpha(args[0])
            if node[1] == "to-oklch" and isinstance(target, Color):
                return to_oklch(target)
            raise ValueError(f"unknown method {node[1]}")
        if kind == "field":
            target = self.ev(node[2])
            if node[1] == "length":
                return len(target)
            if isinstance(target, dict) and node[1] in target:
                return target[node[1]]
            raise ValueError(f"unknown field {node[1]}")
        if kind == "index":
            return self.ev(node[1])[int(self.ev(node[2]))]
        if kind == "list":
            return [self.ev(a) for a in node[1]]
        if kind == "struct":
            return {name: self.ev(v) for name, v in node[1]}
        if kind == "grad":
            return Gradient([(self.ev(c), self.ev(p)) for c, p in node[2]])
        raise ValueError(f"bad node {kind}")


def dump_tokens(text) -> dict:
    """Cinder colour tokens: name -> {'light': (rgb, alpha), 'dark': ...}."""
    model = ThemeModel(text)
    scopes = {"dark": model.bind(family=0, dark=True), "light": model.bind(family=0, dark=False)}
    out = {}
    for name, typ in model.types.items():
        if typ != "color" or name not in model.props:
            continue
        try:
            out[name] = {mode: (s[name].rgb, s[name].a) for mode, s in scopes.items()}
        except (KeyError, ValueError, TypeError, AttributeError):
            continue
    return out


# --- WCAG maths -------------------------------------------------------------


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
    """The Cinder text pairs on solid surfaces (exact)."""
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


# --- Layered checks (both families) -----------------------------------------


def _over(paint, under_rgb):
    """Composite a colour over an opaque rgb. A gradient (a hairline brush)
    counts as its weakest stop."""
    if isinstance(paint, Gradient):
        return min(
            (_over(c, under_rgb) for c, _ in paint.stops),
            key=lambda rgb: contrast_ratio(rgb, under_rgb),
        )
    return composite(paint.rgb, paint.a, under_rgb)


def surfaces(scope, backdrop_rgb):
    """Opaque rgb of each surface as the user sees it over `backdrop_rgb`."""
    window = _over(scope["window-bg"], backdrop_rgb)
    group = _over(scope["group"], window)
    return {
        "window-bg": window,
        "sidebar-bg": _over(scope["sidebar-bg"], window),
        "group": group,
        "group-alt": _over(scope["group-alt"], group),
        "glass-popup": _over(scope["glass-popup"], window),
        "toast-bg": _over(scope["toast-bg"], window),
    }


def ratio_on(scope, fg, surface_rgb):
    return contrast_ratio(_over(scope[fg], surface_rgb), surface_rgb)


class Report:
    def __init__(self):
        self.lines, self.failed = [], False

    def gate(self, label, ratio, floor):
        ok = ratio + 1e-9 >= floor
        self.failed |= not ok
        self.lines.append(f"{'OK' if ok else 'LOW'} {label} {ratio:.2f} (floor {floor:.1f})")

    def info(self, label, ratio):
        self.lines.append(f"-- {label} {ratio:.2f}")


def check_cinder(model, report):
    for frosted in (False, True):
        for dark in (True, False):
            mode = "dark" if dark else "light"
            scope = model.bind(family=0, dark=dark, frosted=frosted, mica_active=frosted)
            surf = surfaces(scope, parse_hex(MICA[mode])[0])
            tag = f"cinder{' mica' if frosted else ''} {mode}"
            for fg, bg in PAIRS:
                report.gate(f"{tag} {fg} on {bg}", ratio_on(scope, fg, surf[bg]), AA_FLOOR)
            report.gate(f"{tag} label on glass-popup", ratio_on(scope, "label", surf["glass-popup"]), AA_FLOOR)
            report.gate(
                f"{tag} switch-off-border on group",
                ratio_on(scope, "switch-off-border", surf["group"]),
                NON_TEXT_FLOOR,
            )
            for bg in ("window-bg", "group"):
                report.gate(f"{tag} pill-edge on {bg}", ratio_on(scope, "pill-edge", surf[bg]), HAIRLINE_FLOOR)
            report.info(f"{tag} separator on group", ratio_on(scope, "separator", surf["group"]))
            report.info(f"{tag} sidebar-sel on sidebar-bg", ratio_on(scope, "sidebar-sel", surf["sidebar-bg"]))


GLASS_PAIRS = (
    ("label/group", "label", "group"),
    ("label2/group", "label2", "group"),
    ("label/sidebar", "label", "sidebar-bg"),
    ("label/popup", "label", "glass-popup"),
    ("title/window", "label", "window-bg"),
    ("label2/window", "label2", "window-bg"),
    ("label/toast", "label", "toast-bg"),
    ("separator/group", "separator", "group"),
)


# Accent and status roles (WinUI AccentFill / AccentText / TextOnAccent).
# Each entry: (label, floor, fn(scope, surfaces) -> ratio). `solid` roles
# sit on opaque fills, so the backdrop cannot move them; `glass` roles sit on
# the translucent card or window.
BADGE_TINT = 0.10
BADGE_GLASS_ALPHA = 0.90


def _on(scope, fg, under):
    return contrast_ratio(_over(scope[fg], under), under)


def _tinted(scope, ink, surf):
    """Badge text on its own fill (ui/widgets.slint, Badge). On glass the fill
    is the tint mixed into `badge-base` at BADGE_GLASS_ALPHA, and the badge
    may sit on a card or straight on the window: the worse one counts."""
    tint, base = scope[ink], scope["badge-base"]
    if scope["glass"] and not scope["high-contrast"]:
        rgb = [t * BADGE_TINT + b * (1 - BADGE_TINT) for t, b in zip(tint.rgb, base.rgb)]
        fill = Color(rgb, BADGE_GLASS_ALPHA)
        return min(_on(scope, ink, _over(fill, surf[name])) for name in ("group", "window-bg"))
    return _on(scope, ink, _over(tint.with_alpha(BADGE_TINT), surf["group"]))


SOLID_ROLES = (
    ("on-accent on accent-fill", AA_FLOOR, lambda s, S: _on(s, "on-accent", _over(s["accent-fill"], S["group"]))),
    ("knob-on on accent-fill", NON_TEXT_FLOOR, lambda s, S: _on(s, "knob-on", _over(s["accent-fill"], S["group"]))),
    ("accent-fill dot on slider-thumb", NON_TEXT_FLOOR,
     lambda s, S: _on(s, "accent-fill", _over(s["slider-thumb"], S["group"]))),
)
SURFACE_ROLES = (
    ("accent-text on group", AA_FLOOR, lambda s, S: _on(s, "accent-text", S["group"])),
    ("accent-text on group-alt", AA_FLOOR, lambda s, S: _on(s, "accent-text", S["group-alt"])),
    ("accent badge", AA_FLOOR, lambda s, S: _tinted(s, "accent-text", S)),
    ("accent-fill on group", NON_TEXT_FLOOR, lambda s, S: _on(s, "accent-fill", S["group"])),
    ("accent-fill on track", NON_TEXT_FLOOR, lambda s, S: _on(s, "accent-fill", _over(s["control-off"], S["group"]))),
    ("focus-ring on group", NON_TEXT_FLOOR, lambda s, S: _on(s, "focus-ring", S["group"])),
)
STATUS_ROLES = tuple(
    role
    for ink in ("success-text", "warning-text", "danger-text")
    for role in (
        (f"{ink} on group", AA_FLOOR, lambda s, S, ink=ink: _on(s, ink, S["group"])),
        (f"{ink} on group-alt", AA_FLOOR, lambda s, S, ink=ink: _on(s, ink, S["group-alt"])),
        (f"{ink} badge", AA_FLOOR, lambda s, S, ink=ink: _tinted(s, ink, S)),
        (f"{ink} on track", NON_TEXT_FLOOR, lambda s, S, ink=ink: _on(s, ink, _over(s["control-off"], S["group"]))),
    )
)


def _accents(model):
    return model.bind(family=0, dark=True)["accents"]


def check_accent_roles(model, report):
    """Accent and status roles, every curated accent. Cinder (solid and over
    Mica) and reduced transparency are exact; Liquid Glass takes the worst
    of the reference backdrops and gates text on glass when `frosted` is on
    (without it the wallpaper decides, printed with `--`)."""
    accents = _accents(model)
    for dark in (True, False):
        mode = "dark" if dark else "light"
        cases = [
            (f"cinder {mode}", dict(family=0, frosted=False), (("mica", MICA[mode]),), True),
            (f"cinder mica {mode}", dict(family=0, frosted=True, mica_active=True), (("mica", MICA[mode]),), True),
            (f"glass reduced {mode}", dict(family=1, reduced_transparency=True), (("grey", "#808080"),), True),
        ]
        for frosted in (False, True):
            for preset, style, opacity in GLASS_PRESETS:
                cases.append((
                    f"glass{' frosted' if frosted else ''} {mode} {preset}",
                    dict(family=1, frosted=frosted, glass_style=style, glass_opacity=opacity),
                    BACKDROPS,
                    frosted,
                ))
        for tag, inputs, backdrops, gate_surface in cases:
            worst = {}
            for accent in accents:
                scope = model.bind(dark=dark, accent=accent, **inputs)
                for back_name, back_hex in backdrops:
                    surf = surfaces(scope, parse_hex(back_hex)[0])
                    roles = SOLID_ROLES + SURFACE_ROLES + (STATUS_ROLES if accent == accents[0] else ())
                    for label, floor, fn in roles:
                        r = fn(scope, surf)
                        if label not in worst or r < worst[label][0]:
                            worst[label] = (r, floor, accent, back_name)
            for label, floor, fn in SOLID_ROLES + SURFACE_ROLES + STATUS_ROLES:
                r, floor, accent, back = worst[label]
                where = f" worst {accent!r}"[:-2] + (f" on {back}" if len(backdrops) > 1 else "")
                # A badge brings its own nearly solid fill, so it is gated too.
                if label in dict((x[0], 1) for x in SOLID_ROLES) or label.endswith(" badge") or gate_surface:
                    report.gate(f"{tag} {label}{where}", r, floor)
                else:
                    report.info(f"{tag} {label}{where}", r)


def check_accent_sweep(model, report):
    """Any accent an app sets, not only the curated five: sweep Oklch hue,
    chroma and lightness and gate the Cinder roles that hold for every
    colour (text on the fill, the fill on a card, accent text on a card)."""
    sweep = [
        from_oklch(light, chroma, hue)
        for hue in range(0, 360, 10)
        for chroma in (0.04, 0.12, 0.2, 0.3)
        for light in (0.3, 0.6, 0.8, 0.95)
    ]
    for dark in (True, False):
        mode = "dark" if dark else "light"
        worst = {}
        for accent in sweep:
            scope = model.bind(family=0, dark=dark, accent=accent)
            surf = surfaces(scope, parse_hex(MICA[mode])[0])
            for label, floor, fn in (SOLID_ROLES[0], SURFACE_ROLES[0], SURFACE_ROLES[1], SURFACE_ROLES[3]):
                r = fn(scope, surf)
                if label not in worst or r < worst[label][0]:
                    worst[label] = (r, floor, accent)
        for label, (r, floor, accent) in worst.items():
            report.gate(f"sweep cinder {mode} {label} worst {accent!r}"[:-2], r, floor)


def check_glass(model, report):
    for dark in (True, False):
        mode = "dark" if dark else "light"
        scope = model.bind(family=1, dark=dark, reduced_transparency=True)
        surf = surfaces(scope, (128, 128, 128))
        for fg, bg in PAIRS:
            report.gate(f"glass reduced {mode} {fg} on {bg}", ratio_on(scope, fg, surf[bg]), AA_FLOOR)
    for frosted in (False, True):
        for dark in (True, False):
            mode = "dark" if dark else "light"
            for preset, style, opacity in GLASS_PRESETS:
                scope = model.bind(
                    family=1, dark=dark, glass_style=style, glass_opacity=opacity, frosted=frosted
                )
                tag = f"glass{' frosted' if frosted else ''} {mode} {preset}"
                worst = {}
                for back_name, back_hex in BACKDROPS:
                    surf = surfaces(scope, parse_hex(back_hex)[0])
                    for key, fg, bg in GLASS_PAIRS:
                        r = ratio_on(scope, fg, surf[bg])
                        if key not in worst or r < worst[key][0]:
                            worst[key] = (r, back_name)
                for key in ("label/group", "label/sidebar", "label/popup", "label/toast"):
                    r, back = worst[key]
                    report.gate(f"{tag} {key} worst on {back}", r, AA_FLOOR)
                r, back = worst["label2/group"]
                if frosted or style != 2:
                    report.gate(f"{tag} label2/group worst on {back}", r, AA_FLOOR)
                else:
                    report.info(f"{tag} label2/group worst on {back}", r)
                # Text straight on the window: group headings (13px) and page
                # leads. AA for normal text once `frosted` is on.
                for key in ("title/window", "label2/window"):
                    r, back = worst[key]
                    if frosted:
                        report.gate(f"{tag} {key} worst on {back}", r, AA_FLOOR)
                    else:
                        report.info(f"{tag} {key} worst on {back}", r)
                r, back = worst["separator/group"]
                report.gate(f"{tag} separator/group worst on {back}", r, HAIRLINE_FLOOR)


# Windows 11 contrast themes (the Theme default is Aquatic). The OS owns
# these palettes; the gate checks that the kit's mapping puts text on
# `window`, links in `hotlight`, `highlight-text` on `highlight` and edges
# in `window-text`, so every pair is one the theme itself was designed for.
CONTRAST_THEMES = (
    ("aquatic", True, {
        "window": "#202020", "window-text": "#ffffff", "hotlight": "#75e9fc", "gray-text": "#a6a6a6",
        "highlight": "#8ee3f0", "highlight-text": "#263b50", "button-face": "#202020", "button-text": "#ffffff",
    }),
    ("desert", False, {
        "window": "#fffaef", "window-text": "#3d3d3d", "hotlight": "#1c5e75", "gray-text": "#676767",
        "highlight": "#903909", "highlight-text": "#fff5e3", "button-face": "#fffaef", "button-text": "#202020",
    }),
)


def check_high_contrast(model, report):
    for name, dark, palette in CONTRAST_THEMES:
        colors = {k: Color(*parse_hex(v)) for k, v in palette.items()}
        for family in (0, 1):
            scope = model.bind(family=family, dark=dark, high_contrast=True, contrast_colors=colors,
                               frosted=True, mica_active=True)
            surf = surfaces(scope, (128, 128, 128))
            tag = f"contrast {name} {'glass' if family else 'cinder'}"
            for fg, bg in PAIRS + (("label3", "group"), ("label", "glass-popup"), ("label", "toast-bg")):
                report.gate(f"{tag} {fg} on {bg}", ratio_on(scope, fg, surf[bg]), AA_FLOOR)
            for fg in ("accent-text", "success-text", "warning-text", "danger-text"):
                report.gate(f"{tag} {fg} on group", ratio_on(scope, fg, surf["group"]), AA_FLOOR)
            report.gate(f"{tag} pill-edge on window-bg", ratio_on(scope, "pill-edge", surf["window-bg"]), NON_TEXT_FLOOR)
            fill = _over(scope["accent-fill"], surf["group"])
            report.gate(f"{tag} on-accent on accent-fill", ratio_on(scope, "on-accent", fill), AA_FLOOR)
            report.gate(f"{tag} knob-on on accent-fill", ratio_on(scope, "knob-on", fill), NON_TEXT_FLOOR)
            for fg in ("separator", "card-border", "focus-ring", "sel-outline", "control-off-ring", "knob"):
                report.gate(f"{tag} {fg} on group", ratio_on(scope, fg, surf["group"]), NON_TEXT_FLOOR)
            for fg in ("window-bg", "group", "group-alt", "sidebar-bg", "glass-popup", "toast-bg"):
                if surf[fg] != surf["window-bg"]:
                    report.gate(f"{tag} {fg} is the system window colour", 0.0, 1.0)


def run_theme(text):
    code, lines = evaluate(dump_tokens(text))
    if code == 2:
        return 2, lines
    report = Report()
    try:
        model = ThemeModel(text)
        check_cinder(model, report)
        check_glass(model, report)
        check_accent_roles(model, report)
        check_accent_sweep(model, report)
        check_high_contrast(model, report)
    except (KeyError, ValueError, TypeError, AttributeError) as err:
        return 2, lines + [f"config: cannot evaluate theme: {err!r}"]
    failed = code == 1 or report.failed
    lines = lines[:-1] + report.lines + ["contrast fail" if failed else "contrast pass"]
    return (1 if failed else 0), lines


# --- Colour solvers ---------------------------------------------------------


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


_SELFTEST_THEME = """
export global Theme {
    in-out property <int> family: 0;
    in-out property <bool> dark: true;
    in-out property <float> glass-opacity: 0.35;
    out property <bool> glass: family == 1;
    // A comment with a ; inside.
    private property <float> t: clamp(glass-opacity, 0.0, 1.0);
    private property <color> ink: dark ? #ffffff : #000000;
    out property <color> a: glass
        ? #121722.with-alpha(dark ? (0.50 + t * 0.36) : 0.4)
        : (dark ? #2b2b2b : #ffffff);
    out property <color> b: ink.with-alpha(0.09);
    out property <length> r: glass ? 16px : 12px;
    out property <brush> g: @linear-gradient(180deg, #ffffff26 0%, #ffffff12 14%);
}
"""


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
    model = ThemeModel(_SELFTEST_THEME)
    cinder = model.bind(family=0, dark=False)
    glass = model.bind(family=1, dark=True, glass_opacity=0.05)
    checks = (
        ("cinder light a", repr(cinder["a"]), "#ffffffff"),
        # 0.50 + 0.05 * 0.36 = 0.518; Slint quantizes alpha to round(132.09) = 0x84.
        ("glass dark a", repr(glass["a"]), "#12172284"),
        ("ink alpha", repr(cinder["b"]), "#00000017"),
        ("length", cinder["r"], 12.0),
        ("glass length", glass["r"], 16.0),
        ("gradient stops", len(cinder["g"].stops), 2),
    )
    for name, got_v, want_v in checks:
        if got_v != want_v:
            print(f"FAIL E-3 {name} {got_v} want {want_v}")
            return 1
    print("PASS E-3 evaluator branches, ramps, with-alpha, gradients")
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
    code, lines = run_theme(path.read_bytes().decode("utf-8"))
    sink = sys.stderr if code == 2 else sys.stdout
    for line in lines:
        print(line, file=sink)
    return code


if __name__ == "__main__":
    sys.exit(main())
