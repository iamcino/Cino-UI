"""The PowerPoint file of tools/deck.py. Needs python-pptx, Pillow and lxml."""

from __future__ import annotations

import io
import struct

from lxml import etree
from PIL import Image
from pptx import Presentation
from pptx.chart.data import CategoryChartData
from pptx.enum.chart import XL_CHART_TYPE, XL_LABEL_POSITION, XL_MARKER_STYLE, XL_TICK_MARK
from pptx.enum.shapes import MSO_SHAPE
from pptx.enum.text import MSO_ANCHOR, PP_ALIGN
from pptx.opc.constants import RELATIONSHIP_TYPE as RT
from pptx.opc.package import Part
from pptx.opc.packuri import PackURI
from pptx.oxml.ns import qn
from pptx.util import Emu, Pt

import deck

A = "http://schemas.openxmlformats.org/drawingml/2006/main"
P = "http://schemas.openxmlformats.org/presentationml/2006/main"
R = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
# The colours of the talk are the colours of the PowerPoint theme.
SCHEME = {"ink": "tx1", "sky": "tx2", "fill": "accent1", "words": "accent2", "ink2": "accent3",
          "on-fill": "accent4", "sky2": "accent5", "skywords": "accent6"}
TITLE_FACE, TEXT_FACE = "Be Vietnam Pro SemiBold", "Be Vietnam Pro"
# Which layout of the default file each frame is made from, and its name in PowerPoint.
FRAMES = {"cover": (0, "Bìa", "Cover"), "section": (2, "Mở phần", "Section"), "words": (4, "Một câu", "One sentence"),
          "cards": (1, "Các thẻ", "Cards"), "side": (3, "Chữ và hình", "Words and picture"), "number": (7, "Một con số", "One number"),
          "plain": (5, "Tiêu đề", "Title"), "end": (8, "Kết", "End")}
MORPH = f"""<mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:p="{P}" xmlns:p14="http://schemas.microsoft.com/office/powerpoint/2010/main"><mc:Choice xmlns:p159="http://schemas.microsoft.com/office/powerpoint/2015/09/main" Requires="p159"><p:transition spd="slow" p14:dur="1600"><p159:morph option="byObject"/></p:transition></mc:Choice><mc:Fallback><p:transition spd="slow"><p:fade/></p:transition></mc:Fallback></mc:AlternateContent>"""


def px(v):
    return Emu(round(v * 12700))


def xml(s):
    return etree.fromstring(s)


def ink(color, inside=""):
    return f'<a:solidFill xmlns:a="{A}"><a:schemeClr val="{SCHEME[color]}">{inside}</a:schemeClr></a:solidFill>'


def frame_of(s):
    if s["kind"] in ("chart", "table", "picture"):
        return "side" if s["kind"] == "picture" or "text" in s else "plain"
    return s["kind"]


def data(picture, kind="PNG", **how):
    out = io.BytesIO()
    picture.save(out, kind, **how)
    out.seek(0)
    return out


def eot(ttf):
    """A font as PowerPoint embeds it: the plain file behind an Embedded OpenType header."""
    tables = {}
    for i in range(struct.unpack(">H", ttf[4:6])[0]):
        tag, _, start, _ = struct.unpack(">4sIII", ttf[12 + i * 16:28 + i * 16])
        tables[tag] = start
    os2, head = tables[b"OS/2"], tables[b"head"]
    weight, _, rights = struct.unpack(">HHH", ttf[os2 + 4:os2 + 10])
    if rights & 0x0F:
        raise deck.Wrong("the font may not be embedded")
    # Family, style, version and full name, as Windows reads them from the file.
    at, own = tables[b"name"], {}
    count, store = struct.unpack(">HH", ttf[at + 2:at + 6])
    for i in range(count):
        platform, _, lang, which, size, start = struct.unpack(">6H", ttf[at + 6 + i * 12:at + 18 + i * 12])
        if platform == 3 and lang == 0x409:
            own[which] = ttf[at + store + start:at + store + start + size].decode("utf-16-be")
    names = b""
    for which in (1, 2, 5, 4, None):
        name = own.get(which, "").encode("utf-16-le")
        names += struct.pack("<HH", 0, len(name)) + name
    body = struct.pack("<III", len(ttf), 0x00020001, 0) + ttf[os2 + 32:os2 + 42] + struct.pack("<BBIHH", 1, 0, weight, 0, 0x504C)
    body += struct.pack("<4I", *struct.unpack(">4I", ttf[os2 + 42:os2 + 58])) + struct.pack("<2I", *struct.unpack(">2I", ttf[os2 + 78:os2 + 86]))
    body += struct.pack("<I", struct.unpack(">I", ttf[head + 8:head + 12])[0]) + bytes(16) + names + ttf
    return struct.pack("<I", len(body) + 4) + body


class Deck:
    def __init__(self, k, dark, info):
        self.k, self.dark, self.info = k, dark, info
        self.ink = deck.colours(k, dark)
        self.painting = data(deck.art("painting", k, dark).convert("RGB"), "JPEG", quality=86, subsampling=0)
        self.pieces = {}
        self.prs = Presentation()
        self.prs.slide_width, self.prs.slide_height = px(deck.W), px(deck.H)
        self.theme()
        self.fonts()

    # --- what all slides share ---

    def theme(self):
        master, c = self.prs.slide_master, self.ink
        part = master.part.part_related_by(RT.THEME)
        t = xml(part.blob)
        name = f"Cino UI {deck.NAMES[self.k]}"
        t.set("name", name)
        scheme = t.find(f".//{{{A}}}clrScheme")
        scheme.set("name", name)
        colours = {"accent1": c["fill"], "accent2": c["words"], "accent3": c["ink2"], "accent4": c["on-fill"],
                   "accent5": c["sky2"], "accent6": c["skywords"], "hlink": c["words"], "folHlink": c["ink2"]}
        if self.dark:
            colours |= {"dk1": c["sheet"], "lt1": c["ink"], "dk2": c["sheet"], "lt2": c["sky"]}
            table = master._element.find(qn("p:clrMap"))
            for key, value in {"bg1": "dk1", "tx1": "lt1", "bg2": "dk2", "tx2": "lt2"}.items():
                table.set(key, value)
        else:
            colours |= {"dk1": c["ink"], "lt1": c["sheet"], "dk2": c["sky"], "lt2": c["sheet"]}
        for slot in scheme:
            slot[:] = [xml(f'<a:srgbClr xmlns:a="{A}" val="{colours[etree.QName(slot).localname].upper()}"/>')]
        fonts = t.find(f".//{{{A}}}fontScheme")
        fonts.set("name", TEXT_FACE)
        for tag, face in (("majorFont", TITLE_FACE), ("minorFont", TEXT_FACE)):
            f = fonts.find(f"{{{A}}}{tag}")
            f.find(f"{{{A}}}latin").set("typeface", face)
            for script in f.findall(f"{{{A}}}font"):
                f.remove(script)
        part._blob = etree.tostring(t, xml_declaration=True, encoding="UTF-8", standalone=True)
        # The ground of a new slide is the open sky of the painting.
        sky = Image.open(io.BytesIO(self.painting.getvalue()))
        sky = data(sky.crop((0, 0, sky.width, round(sky.width * 9 / 16) // 2)).resize((960, 270)), "JPEG", quality=85)
        rid = master.part.relate_to(self.prs.part.package.get_or_add_image_part(sky), RT.IMAGE)
        page = master._element.find(qn("p:cSld"))
        for old in page.findall(qn("p:bg")):
            page.remove(old)
        page.insert(0, xml(f'<p:bg xmlns:p="{P}" xmlns:a="{A}" xmlns:r="{R}"><p:bgPr><a:blipFill dpi="0" rotWithShape="1"><a:blip r:embed="{rid}"/><a:srcRect/><a:stretch><a:fillRect/></a:stretch></a:blipFill><a:effectLst/></p:bgPr></p:bg>'))
        for holder in list(master.placeholders):
            kind = str(holder.placeholder_format.type)
            if "TITLE" in kind:
                self.hold(holder, {"box": deck.HEAD, "size": 32, "color": "sky", "bold": True, "anchor": "top", "leading": deck.TIGHT})
            elif "BODY" in kind:
                self.hold(holder, {"box": (56, 150, 848, 320), "size": 18, "color": "sky", "bold": False, "anchor": "top", "leading": deck.LOOSE})
            else:
                holder._element.getparent().remove(holder._element)
        self.spare = list(self.prs.slide_layouts)
        self.frames = {}

    def fonts(self):
        part = self.prs.part
        entries = ""
        for i, (face, weight) in enumerate(((TEXT_FACE, "Regular"), (TITLE_FACE, "SemiBold")), 1):
            blob = eot((deck.FONTS / f"BeVietnamPro-{weight}.ttf").read_bytes())
            font = Part(PackURI(f"/ppt/fonts/font{i}.fntdata"), "application/x-fontdata", part.package, blob)
            rid = part.relate_to(font, f"{R}/font")
            entries += f'<p:embeddedFont><p:font typeface="{face}"/><p:regular r:id="{rid}"/></p:embeddedFont>'
        root = part._element
        root.find(qn("p:notesSz")).addnext(xml(f'<p:embeddedFontLst xmlns:p="{P}" xmlns:r="{R}">{entries}</p:embeddedFontLst>'))

    def hold(self, holder, t):
        """Give a placeholder its place and its letters, so a slide needs none of its own."""
        holder.left, holder.top, holder.width, holder.height = map(px, t["box"])
        body = holder._element.txBody
        frame = body.find(qn("a:bodyPr"))
        frame[:] = []
        for key, value in {"lIns": "0", "tIns": "0", "rIns": "0", "bIns": "0", "wrap": "square", "anchor": "b" if t["anchor"] == "bottom" else "t"}.items():
            frame.set(key, value)
        etree.SubElement(frame, qn("a:normAutofit"))
        face = "mj" if t["bold"] else "mn"
        body.find(qn("a:lstStyle"))[:] = [xml(
            f'<a:lvl{i}pPr xmlns:a="{A}" marL="0" indent="0" algn="l"><a:lnSpc><a:spcPts val="{round(t["size"] * t["leading"] * 100)}"/></a:lnSpc><a:spcBef><a:spcPts val="0"/></a:spcBef><a:buNone/>'
            f'<a:defRPr sz="{t["size"] * 100}" b="0">{ink(t["color"])}<a:latin typeface="+{face}-lt"/><a:ea typeface="+{face}-ea"/><a:cs typeface="+{face}-cs"/></a:defRPr></a:lvl{i}pPr>') for i in range(1, 6)]

    def frame(self, name, scene):
        index, *names = FRAMES[name]
        lay = self.spare[index]
        lay._element.find(qn("p:cSld")).set("name", names[self.info["lang"] == "en"])
        lay._element.attrib.pop("type", None)
        title = next(t for t in scene if t.get("role") == "title")
        second = next((t for t in scene if t.get("role") in ("sub", "text")), None)
        for holder in list(lay.placeholders):
            kind = str(holder.placeholder_format.type)
            if "TITLE" in kind and "SUB" not in kind:
                self.hold(holder, title)
            elif second and any(w in kind for w in ("SUBTITLE", "BODY", "OBJECT")):
                self.hold(holder, second)
                second = None
            else:
                holder._element.getparent().remove(holder._element)
        self.frames[name] = lay

    # --- one slide ---

    def slide(self, s, scene, camera):
        page = self.prs.slides.add_slide(self.frames[frame_of(s)])
        page.shapes.title.text_frame.text = s["title"]
        rest = [h for h in page.placeholders if h.placeholder_format.idx != 0]
        for t in scene:
            if t.get("role") in ("sub", "text"):
                if rest:
                    rest.pop(0).text_frame.text = t["text"]
                else:
                    self.words(page, t)
        for h in rest:
            h._element.getparent().remove(h._element)
        paint = page.shapes.add_picture(self.painting, 0, 0, px(deck.W), px(deck.H))
        paint.name = "!!painting"  # the two signs tell Morph that it is the same thing on every slide
        self.quiet(paint)
        left, top, w, h = camera
        paint.crop_left, paint.crop_top, paint.crop_right, paint.crop_bottom = left, top, 1 - left - w, 1 - top - h
        tree = page.shapes._spTree
        tree.remove(paint._element)
        tree.insert(2, paint._element)
        for t in scene:
            if t["is"] == "text" and t["role"] in ("title", "sub", "text"):
                continue
            getattr(self, {"text": "words"}.get(t["is"], t["is"]))(page, t)
        for run in page._element.iter(qn("a:r")):
            run.get_or_add_rPr().set("lang", "vi-VN" if self.info["lang"] == "vi" else "en-US")
        page._element.append(xml(MORPH))
        if "notes" in s:
            page.notes_slide.notes_text_frame.text = s["notes"]

    def quiet(self, shape):
        """Not read out: it says nothing that the words do not."""
        shape._element.nvPicPr.cNvPr.append(xml(f'<a:extLst xmlns:a="{A}"><a:ext uri="{{C183D7F6-B498-43B3-948B-1728B52AA6E4}}"><adec:decorative xmlns:adec="http://schemas.microsoft.com/office/drawing/2017/decorative" val="1"/></a:ext></a:extLst>'))

    def words(self, page, t, box=None):
        b = page.shapes.add_textbox(*map(px, box or t["box"]))
        b.name = {"value": "Value", "unit": "Unit", "key": "Key"}.get(t["role"], "Text")
        f = b.text_frame
        f.word_wrap = True
        f.margin_left = f.margin_right = f.margin_top = f.margin_bottom = 0
        f.vertical_anchor = {"top": MSO_ANCHOR.TOP, "middle": MSO_ANCHOR.MIDDLE, "bottom": MSO_ANCHOR.BOTTOM}[t["anchor"]]
        p = f.paragraphs[0]
        p.alignment = PP_ALIGN.CENTER if t["align"] == "center" else PP_ALIGN.LEFT
        p.line_spacing = Pt(t["size"] * t["leading"])
        self.run(p, t["text"], t["size"], t["color"], t["bold"])

    def run(self, p, text, size, color, bold):
        for i, line in enumerate(text.split("\n")):
            if i:
                p.add_line_break()
            r = p.add_run()
            r.text = line
            r.font.size = Pt(size)
            r.font.name = "+mj-lt" if bold else "+mn-lt"
            r._r.get_or_add_rPr().insert(0, xml(ink(color)))

    def piece(self, page, name, box, picture):
        x, y, w, h = box
        # The picture carries 24 pixels around it for the shadow.
        p = page.shapes.add_picture(picture, px(x - 24), px(y - 24), px(w + 48), px(h + 48))
        p.name = name
        self.quiet(p)

    def card(self, page, t):
        w, h = round(t["box"][2] * 2), round(t["box"][3] * 2)
        if (w, h) not in self.pieces:
            whole, out, c = deck.art("card", self.k, self.dark).convert("RGBA"), Image.new("RGBA", (w + 96, h + 96)), 128
            across = [(0, c, 0, c), (c, whole.width - c, c, w + 96 - c), (whole.width - c, whole.width, w + 96 - c, w + 96)]
            down = [(0, c, 0, c), (c, whole.height - c, c, h + 96 - c), (whole.height - c, whole.height, h + 96 - c, h + 96)]
            for x0, x1, to_x, end_x in across:
                for y0, y1, to_y, end_y in down:
                    out.paste(whole.crop((x0, y0, x1, y1)).resize((end_x - to_x, end_y - to_y), Image.LANCZOS), (to_x, to_y))
            self.pieces[w, h] = data(out)
        self.piece(page, "Card", t["box"], self.pieces[w, h])

    def key(self, page, t):
        x, y, w, h = t["box"]
        k = w / 104
        p = page.shapes.add_picture(self.keep("key"), px(x - 24 * k), px(y - 24 * k), px(w + 48 * k), px(h + 48 * k))
        p.name = "Key"
        self.quiet(p)
        self.words(page, {"role": "key", "box": t["box"], "text": t["text"], "size": 24, "color": "on-fill", "bold": True, "align": "center", "anchor": "middle", "leading": deck.TIGHT})

    def keep(self, name):
        if name not in self.pieces:
            self.pieces[name] = data(deck.art(name, self.k, self.dark).convert("RGBA"))
        return self.pieces[name]

    def picture(self, page, t):
        p = page.shapes.add_picture(str(t["src"]), *map(px, t["box"]))
        p.name = "Picture"
        p._element.nvPicPr.cNvPr.set("descr", t["alt"])
        p.auto_shape_type = MSO_SHAPE.ROUNDED_RECTANGLE
        round_ = 50000 * (4 if self.k in (2, 3) else 14) / min(t["box"][2:])
        p._element.spPr.find(qn("a:prstGeom")).find(qn("a:avLst")).append(xml(f'<a:gd xmlns:a="{A}" name="adj" fmla="val {round(round_)}"/>'))

    def table(self, page, t):
        rows, mark = t["rows"], t["mark"]
        shape = page.shapes.add_table(len(rows), len(rows[0]), *map(px, t["box"]))
        shape.name = "Table"
        table = shape.table
        props = table._tbl.tblPr
        props.set("bandRow", "0")
        props.find(qn("a:tableStyleId")).text = "{2D5ABB26-0587-4C30-8999-92F81FD0307C}"  # no style, no grid
        for c, w in enumerate(t["cols"]):
            table.columns[c].width = px(w)
        faint = '<a:lumMod val="55000"/>' if self.dark else '<a:lumMod val="40000"/><a:lumOff val="60000"/>'
        for r, row in enumerate(rows):
            table.rows[r].height = px(44)
            for c, value in enumerate(row):
                cell, on = table.cell(r, c), r == mark
                cell.vertical_anchor = MSO_ANCHOR.MIDDLE
                cell.margin_left, cell.margin_right, cell.margin_top, cell.margin_bottom = px(12), px(12), px(4), px(4)
                p = cell.text_frame.paragraphs[0]
                p.alignment = PP_ALIGN.RIGHT if t["right"][c] else PP_ALIGN.LEFT
                self.run(p, value, 17 if r else 14, "on-fill" if on else "ink" if r else "ink2", on or bool(r) and c == 0)
                look = cell._tc.get_or_add_tcPr()
                if r < len(rows) - 1 and not on and r + 1 != mark:
                    look.append(xml(f'<a:lnB xmlns:a="{A}" w="6350">{ink("ink2", faint)}</a:lnB>'))
                if on:
                    look.append(xml(ink("fill")))

    def chart(self, page, t):
        # The two marks keep the decimal sign of the language on every computer.
        code = ("[$-42A]" if self.info["lang"] == "vi" else "[$-409]") + "#,##0" + ("." + "0" * t["decimals"] if t["decimals"] else "")
        d = CategoryChartData(number_format=code)
        d.categories = t["labels"]
        d.add_series(t["unit"], t["values"])
        kind = {"columns": XL_CHART_TYPE.COLUMN_CLUSTERED, "bars": XL_CHART_TYPE.BAR_CLUSTERED, "line": XL_CHART_TYPE.LINE_MARKERS}[t["type"]]
        shape = page.shapes.add_chart(kind, *map(px, t["box"]), d)
        shape.name = "Chart"
        shape._element.nvGraphicFramePr.cNvPr.set("descr", f'{t["unit"]}: ' + ", ".join(f"{a} {b}" for a, b in zip(t["labels"], t["shown"])))
        c = shape.chart
        c.has_legend = c.has_title = False
        c.font.size, c.font.name = Pt(16), "+mn-lt"
        c.font._rPr.insert(0, xml(ink("ink2")))
        value, names = c.value_axis, c.category_axis
        value.visible = value.has_major_gridlines = names.has_major_gridlines = False
        value.minimum_scale = 0
        names.format.line.fill.background()
        names.major_tick_mark = XL_TICK_MARK.NONE
        names.reverse_order = t["type"] == "bars"
        plot = c.plots[0]
        plot.has_data_labels = True
        labels = plot.data_labels
        labels.position = XL_LABEL_POSITION.ABOVE if t["type"] == "line" else XL_LABEL_POSITION.OUTSIDE_END
        labels.font.size = Pt(18)
        labels.font._rPr.insert(0, xml(ink("ink")))
        labels.number_format, labels.number_format_is_linked = code, False
        series = plot.series[0]
        if t["type"] == "line":
            series.smooth = False
            series.format.line.width = Pt(4)
            line = series._element.find(qn("c:spPr")).find(qn("a:ln"))
            line.set("cap", "rnd")
            line.insert(0, xml(ink("words")))
            series.marker.style, series.marker.size = XL_MARKER_STYLE.CIRCLE, 11
            series.marker.format.fill.background()
            look = series._element.find(qn("c:marker")).find(qn("c:spPr"))
            look[:] = [xml(ink("words"))]
            for i, low in enumerate(t["low"]):
                # A label with its own side forgets the look of the others, so each has it all.
                own = series.points[i].data_label
                own.position = XL_LABEL_POSITION.BELOW if low else XL_LABEL_POSITION.ABOVE
                own.font.size = Pt(18)
                own.font._rPr.insert(0, xml(ink("ink")))
                own._dLbl.find(qn("c:idx")).addnext(xml(f'<c:numFmt xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" formatCode="{code}" sourceLinked="0"/>'))
            return
        plot.gap_width = 45
        half = '<a:alpha val="50000"/>'
        for i in range(len(t["values"])):
            on = not t["mark"] or i in t["mark"]
            rid = c.part.relate_to(page.part.package.get_or_add_image_part(self.bar(on, t["type"] == "bars")), RT.IMAGE)
            series.points[i].format.fill.solid()
            point = series._element.findall(qn("c:dPt"))[-1]
            look = point.find(qn("c:spPr"))
            look[:] = [xml(f'<a:blipFill xmlns:a="{A}" xmlns:r="{R}"><a:blip r:embed="{rid}"/><a:stretch><a:fillRect/></a:stretch></a:blipFill>'),
                       xml(f'<a:ln xmlns:a="{A}" w="9525">{ink("fill" if on else "ink2", half)}</a:ln>')]
            look.addprevious(xml('<c:pictureOptions xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:pictureFormat val="stretch"/></c:pictureOptions>'))
            for old in point.findall(qn("c:invertIfNegative")):
                point.remove(old)
            point.find(qn("c:idx")).addnext(xml('<c:invertIfNegative xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" val="0"/>'))

    def bar(self, on, flat):
        """A bar of the material without the shadow around it: a chart fills its bars edge to edge."""
        if ("bar", on, flat) not in self.pieces:
            picture = deck.art("bar" if on else "off", self.k, self.dark).convert("RGBA")
            picture = picture.crop((53, 53, picture.width - 53, picture.height - 53))
            whole = Image.new("RGBA", picture.size, "#" + self.ink["fill" if on else "sheet"])
            whole.alpha_composite(picture)
            if flat:
                whole = whole.transpose(Image.Transpose.ROTATE_270)
            self.pieces["bar", on, flat] = data(whole.convert("RGB"), "JPEG", quality=90)
        return self.pieces["bar", on, flat]

    def finish(self):
        used = [lay._element for lay in self.frames.values()]
        for lay in list(self.prs.slide_layouts):
            if lay._element not in used:
                self.prs.slide_layouts.remove(lay)
        about = self.prs.core_properties
        about.title, about.author, about.language = self.info["title"], self.info["author"], self.info["lang"]
        out = io.BytesIO()
        self.prs.save(out)
        return out.getvalue()


def build(slides, scenes, cams, k, dark, info):
    d = Deck(k, dark, info)
    # A layout is made from a slide with a second text, if there is one, so the text has its place.
    full = {}
    for s, scene in zip(slides, scenes):
        name = frame_of(s)
        if name not in full or any(t.get("role") in ("sub", "text") for t in scene):
            full[name] = scene
    for name, scene in full.items():
        d.frame(name, scene)
    for s, scene, cam in zip(slides, scenes, cams):
        d.slide(s, scene, cam)
    return d.finish()
