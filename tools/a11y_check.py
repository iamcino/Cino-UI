# -*- coding: utf-8 -*-
"""Screen-reader gate for the kit's components (WCAG 4.1.2 name, role, value).

Every exported component in ui/*.slint that takes keyboard focus (has a
FocusScope) or a click (a TouchArea with `clicked`) must declare an
`accessible-role` and an `accessible-label`, so Narrator reads more than
"button". A component whose name has to come from the app (a bare Switch, a
Slider, a CaptionButton outside TitleBar) says so in a comment that contains
`accessible-label` and the word `app`, and the gate accepts it. Live status
components (Toast, NoticeStrip) must declare `accessible-live-region`.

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

_COMPONENT = re.compile(r"^export component ([A-Za-z]+)", re.M)


def components(text):
    """(name, body) for each exported component, body up to the next one."""
    marks = list(_COMPONENT.finditer(text))
    for i, m in enumerate(marks):
        end = marks[i + 1].start() if i + 1 < len(marks) else len(text)
        yield m.group(1), text[m.start():end]


def interactive(body):
    return "FocusScope" in body or re.search(r"TouchArea\s*\{[^}]*clicked\s*=>", body, re.S) is not None


def problems(name, body):
    out = []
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
    print(f"{'PASS' if ok else 'FAIL'} a11y_check selftest good={g} bad={b}")
    return 0 if ok else 1


def main(argv):
    if "--selftest" in argv:
        return selftest()
    found = check(sorted(UI.glob("*.slint")))
    for line in found:
        print("MISS", line)
    print("a11y fail" if found else "a11y pass")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
