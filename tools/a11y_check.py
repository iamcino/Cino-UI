# -*- coding: utf-8 -*-
"""Accessibility gate for the kit's components (WCAG 2.2: 4.1.2, 2.5.7, 2.5.8).

Every exported component in ui/*.slint that takes keyboard focus (has a
FocusScope) or a click (a TouchArea with `clicked`) must declare an
`accessible-role` and an `accessible-label`, so Narrator reads more than
"button". A component whose name has to come from the app (a bare Switch, a
Slider, a CaptionButton outside TitleBar) says so in a comment that contains
`accessible-label` and the word `app`, and the gate accepts it. Live status
components (Toast, NoticeStrip) must declare `accessible-live-region`.

What can be dragged (a pressed `moved`, a SwipeGestureHandler) must also work
without dragging: by a key or an accessible action. DRAG_ELSEWHERE names the
few that have their other way in another place, with that place.

On the web, controls drawn smaller than 24px must be spaced so that each one
keeps a 24px circle of its own. SMALL_TARGETS lists them.

  python tools/a11y_check.py
  python tools/a11y_check.py --selftest
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
UI = ROOT / "ui"
# Pure painting or layout helpers: no focus, no meaning of their own.
EXEMPT = {"FocusRing", "ResizeEdge", "ResizeFrame", "WindowShell", "AppLayout", "Flyout", "SmoothRect",
          # Passes Back on and takes no input of its own.
          "BackScope"}
LIVE = {"Toast", "NoticeStrip", "Snackbar"}
DRAG_ELSEWHERE = {
    "ScrollBar": "the list beside it scrolls by wheel and keys",
    "MobilePage": "its comment asks the app for a refresh action",
    "MobileShell": "the tabs of the bar or rail do what a swipe does",
}
# (file, small control, the row that spaces it)
SMALL_TARGETS = [
    ("app.css", ".cino-swatch", ".cino-swatches"),
    ("app.css", ".cino-dense .cino-swatch", ".cino-dense .cino-swatches"),
]
TARGET = 24.0

_COMPONENT = re.compile(r"^export component ([A-Za-z]+)", re.M)


def components(text):
    """(name, body) for each exported component, body up to the next one."""
    marks = list(_COMPONENT.finditer(text))
    for i, m in enumerate(marks):
        end = marks[i + 1].start() if i + 1 < len(marks) else len(text)
        yield m.group(1), text[m.start():end]


def interactive(body):
    return "FocusScope" in body or re.search(r"TouchArea\s*\{[^}]*clicked\s*=>", body, re.S) is not None


def draggable(body):
    code = re.sub(r"//[^\n]*", "", body)
    return "SwipeGestureHandler" in code or re.search(r"moved\s*=>\s*\{[^}]*\bpressed\b", code) is not None


def problems(name, body):
    out = []
    if (draggable(body) and name not in DRAG_ELSEWHERE
            and "key-pressed" not in body and "accessible-action-" not in body):
        out.append(f"{name}: can be dragged, but no key and no accessible action does the same")
    if name in EXEMPT or not interactive(body):
        return out
    if "accessible-role:" not in body:
        out.append(f"{name}: interactive but no accessible-role")
    label_from_app = any(
        "accessible-label" in line and re.search(r"\bapp\b", line)
        for line in re.findall(r"//[^\n]*", body)
    )
    if "accessible-label:" not in body and not label_from_app:
        out.append(f"{name}: no accessible-label (or a comment saying the app sets it)")
    if name in LIVE and "accessible-live-region:" not in body:
        out.append(f"{name}: status message without accessible-live-region")
    return out


def px(css, selector, prop):
    """The px value the last rule for exactly this selector gives, or None."""
    css = re.sub(r"/\*.*?\*/", "", css, flags=re.S)
    found = None
    for m in re.finditer(r"(?:^|[}\n])\s*" + re.escape(selector) + r"\s*\{([^}]*)\}", css):
        for v in re.finditer(r"(?:^|[;\s])" + prop + r":\s*([\d.]+)px", m.group(1)):
            found = float(v.group(1))
    return found


def small_targets(css, control, row):
    size, gap = px(css, control, "width"), px(css, row, "gap")
    if size is None or gap is None:
        return [f"{control}: no width or no gap in px found, bring SMALL_TARGETS up to date"]
    if size < TARGET and size + gap < TARGET:
        return [f"{control}: {size:g}px and {gap:g}px between them, under {TARGET:g}px from centre to centre"]
    return []


def check(paths):
    found = []
    for path in paths:
        text = path.read_text(encoding="utf-8")
        for name, body in components(text):
            found += [f"{path.name}: {p}" for p in problems(name, body)]
    return found


def selftest():
    good = (
        "export component A {\n accessible-role: button;\n accessible-label: root.t;\n"
        " fs := FocusScope { }\n}\n"
        "export component B {\n // accessible-label comes from the app.\n"
        " accessible-role: slider;\n fs := FocusScope { }\n}\n"
        "export component C {\n Rectangle { }\n}\n"
    )
    bad = (
        "export component D {\n TouchArea { clicked => { } }\n}\n"
        "export component Toast {\n accessible-role: text;\n accessible-label: root.t;\n"
        " fs := FocusScope { }\n}\n"
    )
    g = [p for n, b in components(good) for p in problems(n, b)]
    b = [p for n, b in components(bad) for p in problems(n, b)]
    ok = g == [] and len(b) == 3
    drag = "export component E {\n t := TouchArea { moved => { if (self.pressed) { } } }\n%s}\n"
    alone = [p for n, x in components(drag % "") for p in problems(n, x)]
    keyed = [p for n, x in components(drag % " accessible-action-increment => { }\n") for p in problems(n, x)]
    css = ".row { gap: 9px; }\n.dot { width: 16px; }\n/* .row { gap: 8px; } */\n.row { gap: %dpx; }\n"
    near, far = (small_targets(css % n, ".dot", ".row") for n in (7, 8))
    ok = ok and len(alone) == 1 and keyed == [] and len(near) == 1 and far == [] \
        and len(small_targets("", ".dot", ".row")) == 1
    print(f"{'PASS' if ok else 'FAIL'} a11y_check selftest good={g} bad={b} drag={alone} near={near}")
    return 0 if ok else 1


def main(argv):
    if "--selftest" in argv:
        return selftest()
    found = check(sorted(UI.glob("*.slint")))
    for file, control, row in SMALL_TARGETS:
        found += [f"{file}: {p}" for p in small_targets((ROOT / "web" / file).read_text(encoding="utf-8"), control, row)]
    for line in found:
        print("MISS", line)
    print("a11y fail" if found else "a11y pass")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
