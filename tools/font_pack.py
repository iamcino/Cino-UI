#!/usr/bin/env python3
"""Build an optional font pack for cino-ui: four static weights (400, 500,
600, 700) cut to the same Latin + Vietnamese character set as the bundled
Inter, plus a small .slint file that embeds them.

    python tools/font_pack.py --family "IBM Plex Sans" --slug ibm-plex-sans \\
        --global IbmPlexSans --source IBMPlexSans[wdth,wght].ttf --license OFL.txt
    python tools/font_pack.py --family "Be Vietnam Pro" --slug be-vietnam-pro \\
        --global BeVietnamPro --source Regular.ttf Medium.ttf SemiBold.ttf Bold.ttf \\
        --license OFL.txt
    python tools/font_pack.py --measure ui/fonts/ibm-plex-sans/*-Regular.ttf
    python tools/font_pack.py --selftest

One variable source is pinned at each weight (and at width 100 when it has
a width axis); four static sources are used as they are. Needs fontTools.
An app embeds a pack only when one of its .slint files imports the pack's
file, e.g. `import { IbmPlexSans } from "@cino-ui-fonts/ibm-plex-sans.slint";`.
"""

import argparse
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FONTS = ROOT / "ui" / "fonts"
WEIGHTS = ((400, "Regular"), (500, "Medium"), (600, "SemiBold"), (700, "Bold"))
SLUG = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")
GLOBAL = re.compile(r"^[A-Z][A-Za-z0-9]*$")
# Stacked Vietnamese capitals: the tallest letters a UI string can hold.
STACKED = "ẪỖẲẴẮẰỄỆỀẾỂỔỒỐỘỠ"


def file_stem(family):
    return family.replace(" ", "")


def set_names(font, family, weight, label):
    name = font["name"]
    keep = {0, 3, 5, 7, 8, 9, 11, 12, 13, 14}
    name.names = [r for r in name.names if r.nameID in keep]
    ribbi = weight in (400, 700)
    sub = "Bold" if weight == 700 else "Regular"
    fam1 = family if ribbi else f"{family} {label}"
    full = f"{family} {label}"
    ps = f"{file_stem(family)}-{label}"
    values = {1: fam1, 2: sub, 4: full, 6: ps}
    if not ribbi:
        values[16] = family
        values[17] = label
    for nid, text in values.items():
        name.setName(text, nid, 3, 1, 0x409)
        name.setName(text, nid, 1, 0, 0)
    font["OS/2"].usWeightClass = weight
    bold = weight >= 700
    font["OS/2"].fsSelection = (font["OS/2"].fsSelection & ~0b1100001) | (0b100000 if bold else 0b1000000)
    font["head"].macStyle = 1 if bold else 0


def build(family, slug, glob, sources, license_file, reference):
    from fontTools.ttLib import TTFont
    from fontTools import subset
    from fontTools.varLib import instancer

    if not SLUG.match(slug) or not GLOBAL.match(glob):
        raise ValueError("bad slug or global name")
    unicodes = sorted(TTFont(reference).getBestCmap())
    out_dir = FONTS / slug
    out_dir.mkdir(parents=True, exist_ok=True)
    files = []
    for i, (weight, label) in enumerate(WEIGHTS):
        if len(sources) == 1:
            font = TTFont(sources[0])
            if "fvar" in font:
                axes = {a.axisTag for a in font["fvar"].axes}
                pin = {"wght": weight}
                if "wdth" in axes:
                    pin["wdth"] = 100
                for tag in axes - set(pin):
                    pin[tag] = None
                font = instancer.instantiateVariableFont(font, pin)
        else:
            font = TTFont(sources[i])
        set_names(font, family, weight, label)
        opts = subset.Options()
        opts.layout_features = ["*"]
        opts.name_IDs = ["*"]
        opts.name_languages = ["*"]
        opts.notdef_outline = True
        # Slint rasterises outlines itself; TrueType hinting only adds size.
        opts.hinting = False
        opts.drop_tables += ["STAT", "DSIG"]
        sub = subset.Subsetter(opts)
        sub.populate(unicodes=unicodes)
        sub.subset(font)
        path = out_dir / f"{file_stem(family)}-{label}.ttf"
        font.save(path)
        files.append(path.name)
    shutil.copyfile(license_file, out_dir / "OFL.txt")
    m = measure(out_dir / files[0])
    (FONTS / f"{slug}.slint").write_text(slint_file(family, slug, glob, files, m), encoding="utf-8")
    return files, m


def measure(path):
    """x-height and how far stacked capitals rise above the font's ascender,
    both as a fraction of the em."""
    from fontTools.ttLib import TTFont
    from fontTools.pens.boundsPen import BoundsPen

    font = TTFont(path)
    upm = font["head"].unitsPerEm
    gs = font.getGlyphSet()
    cmap = font.getBestCmap()

    def top(ch):
        pen = BoundsPen(gs)
        gs[cmap[ord(ch)]].draw(pen)
        return pen.bounds[3] if pen.bounds else 0

    xh = top("x") / upm
    asc = font["hhea"].ascent / upm
    peak = max(top(c) for c in STACKED if ord(c) in cmap) / upm
    return {"x-height": round(xh, 4), "overshoot": round(peak - asc, 4)}


def slint_file(family, slug, glob, files, m):
    imports = "\n".join(f'import "{slug}/{f}";' for f in files)
    return f"""// Optional font pack: {family} (SIL OFL 1.1, see {slug}/OFL.txt), four
// weights cut to Latin + Vietnamese by tools/font_pack.py. Importing this
// file embeds the fonts in the app; nothing else does.
//
//     import {{ {glob} }} from "@cino-ui-fonts/{slug}.slint";
//     init => {{ Theme.font = {glob}.family; }}   // or from Rust
//
// Measured: x-height {m['x-height']:.3f} em, stacked capitals rise
// {m['overshoot']:+.3f} em above the ascender. Theme applies its size and
// line-height correction for this family.

{imports}

export global {glob} {{
    out property <string> family: "{family}";
}}
"""


def selftest():
    assert file_stem("Be Vietnam Pro") == "BeVietnamPro"
    text = slint_file("Geist", "geist", "Geist", ["Geist-Regular.ttf"], {"x-height": 0.53, "overshoot": 0.05})
    assert 'import "geist/Geist-Regular.ttf";' in text
    assert 'out property <string> family: "Geist";' in text
    assert "+0.050 em" in text
    assert SLUG.match("ibm-plex-sans") and not SLUG.match("IBM")
    assert GLOBAL.match("IbmPlexSans") and not GLOBAL.match("ibm")
    # Every pack in ui/fonts has its four weights, its licence and a .slint file.
    for slint in FONTS.glob("*.slint"):
        slug = slint.stem
        text = slint.read_text(encoding="utf-8")
        for f in re.findall(r'import "([^"]+)";', text):
            assert (FONTS / f).is_file(), f"{slint.name}: missing {f}"
        assert (FONTS / slug / "OFL.txt").is_file(), f"{slug}: missing OFL.txt"
        assert len(re.findall(r'import "', text)) == 4, f"{slug}: expected four weights"
    print("font_pack selftest pass")


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--family")
    ap.add_argument("--slug")
    ap.add_argument("--global", dest="glob")
    ap.add_argument("--source", nargs="+")
    ap.add_argument("--license")
    ap.add_argument("--reference", default=str(FONTS / "Inter-Regular.ttf"))
    ap.add_argument("--measure", nargs="+")
    ap.add_argument("--selftest", action="store_true")
    a = ap.parse_args(argv)
    if a.selftest:
        selftest()
        return 0
    if a.measure:
        for p in a.measure:
            print(p, measure(p))
        return 0
    if not (a.family and a.slug and a.glob and a.source and a.license):
        ap.error("--family, --slug, --global, --source and --license are required")
    if len(a.source) not in (1, 4):
        ap.error("give one variable font or four static ones (400, 500, 600, 700)")
    files, m = build(a.family, a.slug, a.glob, a.source, a.license, a.reference)
    print(f"{a.slug}: {', '.join(files)}; {m}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
