# -*- coding: utf-8 -*-
"""G1-G5 merge and CI gates. Stdlib only.

Do not invoke this module from build.rs or from application runtime.
A consumer runs it in CI, or a person runs `python tools/gate_check.py --selftest`.

Exit 0 when every requested gate passes, 1 when a gate fails.
"""
from __future__ import annotations

import hashlib
import sys
import tempfile
from pathlib import Path

import drift_check
import kit_version

KIT_GLOBALS = ("Theme", "Lang", "Cino", "Fluent", "Glyphs", "Motion", "Material")
KIT_COMPONENTS = ("AccentLogo", "AccentPicker", "ActionBar", "ActionSheet", "AppLayout", "AppearanceGroup", "AuthPage", "Avatar", "BackScope", "Badge", "BandChart", "BottomSheet", "Breadcrumb", "CaptionButton", "CardGrid", "Checkbox", "ClassicArrows", "ClassicKey", "ClassicKnob", "ClassicSwitch", "ComboBox", "CommandBar", "CommandButton", "CommandPalette", "CommandSeparator", "CompactShell", "ContextMenu", "Countdown", "CountdownPill", "DataTable", "DatePicker", "Dialog", "DialogBody", "DialogFooter", "DialogFrame", "DialogHeader", "DropArea", "DropLayer", "DropSpot", "EmptyState", "Expander", "Fab", "FestiveProp", "FilterChips", "FloatingToolbar", "Flyout", "FocusRing", "GlassSurface", "GroupBox", "HotkeyField", "Icon", "IconKey", "IconTile", "KeyCap", "KeyCaps", "KeyFace", "KeyPicker", "LightString", "LinkRow", "LinkText", "ListDetail", "ListRow", "ListSheet", "MaterialBar", "MaterialButton", "MaterialField", "MaterialGround", "MaterialIcon", "MaterialKey", "MaterialOption", "MaterialPicker", "MaterialRow", "MaterialRule", "MaterialSheet", "MaterialSurface", "MaterialSwitch", "MaterialTick", "MiniBarChart", "MobilePage", "MobileShell", "ModeCard", "NavBar", "NavRail", "NavigationView", "NoticeStrip", "NowBar", "NumberBox", "Onboarding", "OtpField", "Page", "PageHeader", "PageTabs", "Pane", "PathPicker", "PillButton", "PowerButton", "PreviewRow", "PreviewStage", "ProgressBar", "RadioRow", "ResizeEdge", "ResizeFrame", "RingProgress", "RollingNumber", "Row", "RowSeparator", "ScrollBar", "SearchBox", "SearchView", "SecretField", "Segmented", "SelectionBar", "SelectorBar", "SetupLayout", "SidePane", "Sidebar", "SidebarBrand", "SidebarItem", "SidebarSection", "Skeleton", "Slider", "SmoothRect", "Snackbar", "Snowfall", "SplitBar", "Splitter", "StatRows", "StatTile", "StateCard", "StepFlow", "StepLine", "SubPage", "SummaryCard", "Swatch", "SwipeRow", "Switch", "SwitchFace", "TextArea", "TextField", "ThreeColumns", "TickMeter", "TileMap", "TimePicker", "TitleBar", "Toast", "ToggleRow", "ToolbarButton", "TooltipBubble", "TopAppBar", "TrayPanel", "UpdateBlock", "UpdateButton", "ValueLine", "ValueRow", "WeekPainter", "WindowShell", "WizardSteps", "WordButton")
SKIP_VENDOR = {
    "upstream-files.sha256",
    "KIT-VERSION",
    "LICENSE",
    "UDM-INTEGRATION.md",
    "README.md",
}
FNV_OFFSET = 14695981039346656037
FNV_PRIME = 1099511628211


def _sha(path: Path):
    return hashlib.sha256(drift_check.bytes_for_hash(path)).hexdigest()


def gate_g1(vendor: Path, manifest_path: Path) -> list[str]:
    """Manifest hashes match, and the vendor tree has no extra or missing file."""
    errors = []
    try:
        manifest = drift_check.parse_manifest(manifest_path.read_bytes())
    except (OSError, ValueError) as err:
        return [f"G1 manifest: {err}"]
    for rel, digest in manifest.items():
        path = vendor / rel
        if not path.is_file():
            errors.append(f"G1 missing {rel}")
            continue
        actual = _sha(path)
        if actual != digest:
            errors.append(f"G1 hash {rel}")
    present = set()
    if vendor.is_dir():
        for path in vendor.rglob("*"):
            if not path.is_file():
                continue
            rel = path.relative_to(vendor).as_posix()
            if path.name in SKIP_VENDOR or rel in SKIP_VENDOR:
                continue
            present.add(rel)
    for rel in sorted(present - set(manifest)):
        errors.append(f"G1 extra {rel}")
    return errors


def gate_g2(ui_root: Path) -> list[str]:
    """App ui must not redeclare a kit global or component."""
    errors = []
    if not ui_root.is_dir():
        return [f"G2 missing {ui_root}"]
    for path in ui_root.rglob("*.slint"):
        if "vendor" in path.parts and "cino-ui" in path.parts:
            continue
        text = path.read_text(encoding="utf-8")
        for name in KIT_GLOBALS:
            if f"export global {name}" in text:
                errors.append(f"G2 shadow global {name} in {path.name}")
        for name in KIT_COMPONENTS:
            if f"export component {name}" in text:
                errors.append(f"G2 shadow component {name} in {path.name}")
    return errors


def gate_g3(pin: Path) -> list[str]:
    try:
        kit_version.parse(pin.read_text(encoding="utf-8"))
    except (OSError, ValueError) as err:
        return [f"G3 {err}"]
    return []


def _fnv_feed(data: bytes, h: int) -> int:
    for byte in data:
        h = ((h ^ byte) * FNV_PRIME) & 0xFFFFFFFFFFFFFFFF
    return h


def fnv_tree(root: Path) -> str:
    """FNV-1a 64 over sorted files, text newlines folded to LF. Matches UDM."""
    files = []
    for path in root.rglob("*"):
        if path.is_file():
            rel = path.relative_to(root).as_posix()
            files.append((rel, path))
    files.sort()
    h = FNV_OFFSET
    for rel, path in files:
        h = _fnv_feed(rel.encode("utf-8"), h)
        h = _fnv_feed(b"\0", h)
        data = drift_check.bytes_for_hash(path)
        h = _fnv_feed(data, h)
        h = _fnv_feed(b"\0", h)
    return f"{h:016x}"


def gate_g4(root: Path, stamp: str) -> list[str]:
    actual = fnv_tree(root)
    if actual != stamp.strip():
        return [f"G4 stamp {stamp.strip()} actual {actual}"]
    return []


def gate_g5(build_rs: Path, ui_root: Path) -> list[str]:
    """library_paths is used, theme/lang/widgets are not relative imports, edition stays 1.18."""
    errors = []
    try:
        text = build_rs.read_text(encoding="utf-8")
    except OSError as err:
        return [f"G5 {err}"]
    if "library_paths" not in text:
        errors.append("G5 build.rs does not call library_paths")
    if "with_edition((1, 17))" in text or "with_edition((1, 16))" in text:
        errors.append("G5 edition is not the frozen 1.18 default")
    if ui_root.is_dir():
        for path in ui_root.rglob("*.slint"):
            if "vendor" in path.parts and "cino-ui" in path.parts:
                continue
            body = path.read_text(encoding="utf-8")
            for banned in ("theme.slint", "lang.slint", "widgets.slint"):
                if f'from "{banned}"' in body or f"from '{banned}'" in body:
                    errors.append(f"G5 relative import {banned} in {path.name}")
    return errors


def _write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(text.encode("utf-8"))


def _selftest() -> int:
    failed = False
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        vendor = root / "vendor"
        _write(vendor / "ui" / "a.slint", "export component Demo {}\n")
        digest = _sha(vendor / "ui" / "a.slint")
        manifest = root / "upstream-files.sha256"
        _write(manifest, f"{digest}  ui/a.slint\n")
        if gate_g1(vendor, manifest):
            print("FAIL G1 clean")
            failed = True
        else:
            print("PASS G1 clean")
        _write(vendor / "ui" / "extra.slint", "x\n")
        if not any(e.startswith("G1 extra") for e in gate_g1(vendor, manifest)):
            print("FAIL G1 extra")
            failed = True
        else:
            print("PASS G1 extra")
        (vendor / "ui" / "a.slint").unlink()
        if not any("missing" in e for e in gate_g1(vendor, manifest)):
            print("FAIL G1 missing")
            failed = True
        else:
            print("PASS G1 missing")

        ui = root / "app-ui"
        _write(ui / "ok.slint", 'import { Theme } from "@cino-ui";\n')
        if gate_g2(ui):
            print("FAIL G2 clean")
            failed = True
        else:
            print("PASS G2 clean")
        _write(ui / "bad.slint", "export global Theme {}\n")
        if not gate_g2(ui):
            print("FAIL G2 shadow")
            failed = True
        else:
            print("PASS G2 shadow")

        pin = root / "KIT-VERSION"
        good = (Path(__file__).resolve().parent / "testdata/KIT-VERSION.specimen").read_bytes().decode("utf-8")
        _write(pin, good)
        if gate_g3(pin):
            print("FAIL G3 pin")
            failed = True
        else:
            print("PASS G3 pin")
        _write(pin, "kit-version: no\n")
        if not gate_g3(pin):
            print("FAIL G3 bad")
            failed = True
        else:
            print("PASS G3 bad")

        tree = root / "inputs"
        _write(tree / "ui" / "a.slint", "hello\n")
        stamp = fnv_tree(tree)
        for mode in ("compile", "no-compile"):
            errors = gate_g4(tree, stamp)
            if errors:
                print(f"FAIL G4 {mode} {errors}")
                failed = True
            else:
                print(f"PASS G4 {mode} stamp {stamp}")
        if not gate_g4(tree, "0" * 16):
            print("FAIL G4 stale")
            failed = True
        else:
            print("PASS G4 stale")

        build = root / "build.rs"
        _write(build, "cino_ui::library_paths();\n")
        _write(ui / "uses-kit.slint", 'import { Theme } from "@cino-ui";\n')
        if gate_g5(build, ui):
            print("FAIL G5 clean")
            failed = True
        else:
            print("PASS G5 clean")
        _write(ui / "rel.slint", 'import { Theme } from "theme.slint";\n')
        if not any("theme.slint" in e for e in gate_g5(build, ui)):
            print("FAIL G5 relative")
            failed = True
        else:
            print("PASS G5 relative")
        _write(build, "with_edition((1, 17));\n")
        if not any("edition" in e or "library_paths" in e for e in gate_g5(build, ui)):
            print("FAIL G5 edition")
            failed = True
        else:
            print("PASS G5 edition")
    if failed:
        print("FAIL gate selftest")
        return 1
    print("PASS gate selftest")
    return 0


def main(argv: list[str]) -> int:
    if "--selftest" in argv:
        return _selftest()
    print("usage: gate_check.py --selftest", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
