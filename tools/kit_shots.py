"""Capture the interactive Windows gallery or validate its published matrix."""
import argparse
import hashlib
import ipaddress
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time

from PIL import Image, ImageChops, ImageOps
import ip_guard
from shot_metadata import ROOT, git, package_version, provenance, write_sidecar

ROWS = {"controls-cinder-dark-vi.png": (0, "cinder", "0.45"),
        **{f"appearance-{s}-light-en.png": (4, s, op) for s, op in
           [("regular", "0.45"), ("clear", "0.20"), ("crystal", "0.05")]}}
PAD = (216, 229, 248)
SIZE = (880, 620)
ACCENT = "#0a7aff"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def backdrop():
    image = Image.new("RGB", (1200, 900), PAD)
    image.paste((153, 192, 245), (0, 0, 460, 900))
    image.paste((239, 181, 192), (780, 0, 1200, 900))
    return image


def state(name):
    page, style, opacity = ROWS[name]
    return dict(page=page, style=style, opacity=float(opacity) if page else None,
                dark=not page, locale="en" if page else "vi", accent=ACCENT,
                backend="winit-skia", reduced_transparency=False)


def metadata(name):
    return dict(source="gallery", matrix=1, effective=state(name), scale=1, dpi=96,
                physical_width=880, physical_height=620, image_width=896, image_height=636,
                radius_dip=8, margin=8, capture="os-printwindow", backdrop_rgb=list(PAD),
                backdrop_sha256=digest(backdrop().tobytes()))


def scan(path, image, meta):
    # Sparse mode catches isolated addresses missed by page segmentation.
    if exe := shutil.which("tesseract"):
        passes = [subprocess.run([exe, str(path), "stdout", "--psm", mode],
                                 check=True, capture_output=True, timeout=30
                                 ).stdout.decode("utf8") for mode in ("3", "11")]
    elif os.getenv("TESSDATA_PREFIX"):
        import tesserocr
        passes = []
        with tesserocr.PyTessBaseAPI(path=os.environ["TESSDATA_PREFIX"], lang="eng") as api:
            for mode in (3, 11):
                api.SetPageSegMode(mode)
                api.SetImage(image)
                passes.append(api.GetUTF8Text())
    else:
        raise ValueError("fresh OCR required")
    text = "\n".join(passes)
    ip_guard.check_shot_ips(path, dict(meta, ocr_text=text))
    for source in (json.dumps(meta), text):
        for token in re.findall(r"[a-fA-F0-9:.]+", source):
            try:
                ipaddress.ip_address(token.strip("."))
            except ValueError:
                continue
            raise ValueError("address literal")
    require(all(t.strip() for t in passes), "empty OCR")
    return text.lower()


def pixels(path, meta):
    with Image.open(path) as im:
        require(im.format == "PNG" and im.size == (896, 636), "geometry")
        require(im.convert("RGBA").getchannel("A").getextrema() == (255, 255), "alpha")
        image = im.convert("RGB")
    body = image.crop((8, 8, 888, 628))
    gray = body.convert("L")
    require(sum(bool(n) for n in gray.histogram()) > 40, "blank frame")
    light = ROWS[path.name][0] == 4
    require((sum(gray.histogram()[128:]) > 880*620/2) == light,
            "wrong theme")
    text = scan(path, image, meta)
    require("cino" in text and ("appearance" in text if light else
            "powerbutton" in text and "danh sach" in text), "gallery heading or sidebar")
    require(any(b > 200 and b - r > 100 and g > 75 for _, (r, g, b) in
                body.getcolors(880 * 620)), "missing blue accent")
    if light:
        # Sample unobstructed title-strip areas above the panel. A successful
        # Win32 call can still return a solid black underlay on virtual GPUs.
        left, middle, right = [body.getpixel((x, 51)) for x in (260, 420, 740)]
        require(left[2] > left[0] + 8 and right[0] > right[2] + 8
                and middle[0] > left[0] + 5, "native backdrop absent")
        require(str(round(100 * state(path.name)["opacity"])) + "%" in text.replace(" ", ""),
                "wrong glass style")
    return body


def check(directory, release, version):
    from shots_fresh import check_shot
    files = {p.name for p in directory.iterdir() if p.suffix.lower() in (".png", ".json")}
    require(files == set(ROWS) | {n + ".json" for n in ROWS}, "gallery inventory")
    frames = set()
    binaries = set()
    for name in ROWS:
        path = directory / name
        meta = json.loads((directory / (name + ".json")).read_bytes())
        require("app" not in meta and metadata(name).items() <= meta.items(), "row binding")
        require(re.fullmatch("[0-9a-f]{64}", meta["exe_sha256"]), "executable hash")
        binaries.add(meta["exe_sha256"])
        git(ROOT, "merge-base", "--is-ancestor", meta["commit"], release)
        check_shot(ROOT, path, release, version)
        frames.add(digest(pixels(path, meta).tobytes()))
    require(len(binaries) == 1 and len(frames) == 4, "mixed builds or duplicate frames")


def print_window(hwnd):
    import ctypes
    import win32gui as gui
    import win32ui
    dc = gui.GetWindowDC(hwnd)
    src = win32ui.CreateDCFromHandle(dc)
    mem = src.CreateCompatibleDC()
    bmp = win32ui.CreateBitmap()
    try:
        bmp.CreateCompatibleBitmap(src, *SIZE)
        old = mem.SelectObject(bmp)
        require(ctypes.windll.user32.PrintWindow(hwnd, mem.GetSafeHdc(), 2), "PrintWindow")
        mem.SelectObject(old)
        return Image.frombytes("RGB", SIZE, bmp.GetBitmapBits(True), "raw", "BGRX")
    finally:
        mem.DeleteDC()
        src.DeleteDC()
        gui.ReleaseDC(hwnd, dc)
        gui.DeleteObject(bmp.GetHandle())


def stable(hwnd):
    deadline = time.monotonic() + 10
    previous = print_window(hwnd)
    count = 0
    while time.monotonic() < deadline:
        time.sleep(.2)
        current = print_window(hwnd)
        r, g, b = ImageChops.difference(previous, current).split()
        hist = ImageChops.lighter(ImageChops.lighter(r, g), b).histogram()
        count = count + 1 if sum(hist[3:]) < 880*620*.001 else 0
        if count == 3:
            return current
        previous = current
    raise ValueError("unstable window")


def capture_one(exe, name, directory, source):
    import ctypes
    import win32gui as gui
    import win32process
    from PIL import ImageGrab
    user = ctypes.windll.user32
    env = {k: v for k, v in os.environ.items()
           if not k.upper().startswith(("GALLERY_", "SLINT_"))}
    page, style, opacity = ROWS[name]
    env.update(SLINT_BACKEND="winit-skia", SLINT_DEBUG_PERFORMANCE="refresh_lazy,console",
               GALLERY_PAGE=str(page), GALLERY_TEXT_SCALE="1", GALLERY_ACCENT=ACCENT,
               GALLERY_DIAGNOSTICS="1")
    if page:
        env.update(GALLERY_LIGHT="1", GALLERY_EN="1", GALLERY_GLASS="1",
                   GALLERY_GLASS_STYLE=style, GALLERY_GLASS_OPACITY=opacity)
    with tempfile.TemporaryFile() as log:
        proc = subprocess.Popen([exe], env=env, stdout=log, stderr=log)
        try:
            for _ in range(200):
                matches = []
                def visit(hwnd, unused):
                    if (gui.IsWindowVisible(hwnd) and gui.GetWindowText(hwnd) == "Cino UI gallery"
                            and win32process.GetWindowThreadProcessId(hwnd)[1] == proc.pid):
                        matches.append(hwnd)
                    return True
                gui.EnumWindows(visit, None)
                if matches or proc.poll() is not None:
                    break
                gui.PumpWaitingMessages()
                time.sleep(.1)
            require(len(matches) == 1, "expected one gallery window")
            hwnd, = matches
            gui.SetWindowPos(hwnd, -1, 360, 200, *SIZE, 0)
            user.SetForegroundWindow(hwnd)
            time.sleep(3)
            rect = gui.GetWindowRect(hwnd)
            require(rect == (360, 200, 1240, 820) and user.GetDpiForWindow(hwnd) == 96,
                    f"window geometry {rect}")
            body = stable(hwnd)
            require(all(gui.WindowFromPoint((x, y)) == hwnd for x in (390, 750, 1200)
                        for y in (230, 500, 790)), "gallery obscured")
            # Compare in memory only. Desktop pixels never enter the output.
            reference = ImageGrab.grab(bbox=rect, include_layered_windows=True)
            delta = ImageChops.difference(body, reference).convert("L")
            error = sum(delta.histogram()[13:]) / (880*620)
            print(name, "desktop mismatch", round(error, 5), flush=True)
            require(error < .01, "PrintWindow did not reproduce desktop composition")
        finally:
            if proc.poll() is None:
                proc.terminate()
            proc.wait(timeout=10)
            log.seek(0)
            report = log.read().decode("utf8", "replace")
            print([line for line in report.splitlines() if "KIT_" in line or "Backend:" in line])
    index = ("regular", "clear", "crystal").index(style) if page else 0
    expected = (f"KIT_STATE {page} {str(bool(page)).lower()} {str(not page).lower()} "
                f"{index} {opacity} {int(bool(page))} false {ACCENT}")
    require("Error:" not in report, "gallery renderer error")
    require(expected in report and "Skia renderer" in report, "renderer or state mismatch")
    require(not page or "KIT_BACKDROP true" in report, "native backdrop failed")
    path = directory / name
    ImageOps.expand(body, 8, PAD).save(path)
    meta = metadata(name)
    meta.update(exe_sha256=digest(exe.read_bytes()), os_build=sys.getwindowsversion().build)
    pixels(path, meta)
    write_sidecar(path, meta, source)


def capture(exe, directory):
    import ctypes
    import tkinter as tk
    from PIL import ImageTk
    user = ctypes.windll.user32
    user.SetProcessDPIAware()
    require(user.GetDpiForSystem() == 96 and sys.getwindowsversion().build >= 22000,
            "Windows 11 at 96 DPI required")
    source = provenance()
    require(source["commit"].encode() in exe.read_bytes(), "rebuild at HEAD")
    directory.mkdir(exist_ok=True)
    require(not any(directory.iterdir()), "use an empty staging directory")
    root = tk.Tk()
    root.overrideredirect(True)
    root.attributes("-topmost", True)
    root.geometry("1200x900+200+60")
    photo = ImageTk.PhotoImage(backdrop())
    tk.Label(root, image=photo, borderwidth=0, highlightthickness=0).pack()
    root.update()
    import win32api
    pointer = win32api.GetCursorPos()
    try:
        win32api.SetCursorPos((250, 100))
        with tempfile.TemporaryDirectory(dir=directory) as temp:
            for name in ROWS:
                root.update()
                capture_one(exe, name, Path(temp), source)
            check(Path(temp), source["commit"], source["kit_version"])
            for path in Path(temp).iterdir():
                path.rename(directory / path.name)
    finally:
        root.destroy()
        win32api.SetCursorPos(pointer)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["capture", "check"])
    parser.add_argument("directory", type=Path)
    parser.add_argument("--exe", type=Path, default=ROOT / "target/debug/cino-ui-gallery.exe")
    args = parser.parse_args()
    if args.mode == "capture":
        capture(args.exe.resolve(), args.directory)
    else:
        check(args.directory, "HEAD", package_version(ROOT, "HEAD"))
    print("PASS", args.mode, len(ROWS))
