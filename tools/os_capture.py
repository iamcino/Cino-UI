"""Capture a visible gallery window with an 8px margin and JSON sidecar.

Default: PrintWindow(PW_RENDERFULLCONTENT) of the window alone, repeated
until two frames hash the same (settle-until-hash-stable), placed on a black
8px margin, so nothing behind or over the window (console, desktop icons,
taskbar) gets into the picture: capture `os-printwindow`. If PrintWindow
fails, falls back to a BitBlt of the screen region: capture `os`.
"""
import hashlib
import binascii
import ctypes as c
from ctypes import wintypes as w
from pathlib import Path
import struct
import sys
import time
import zlib
from win32_helpers import Parser, api, find_window, user32
from shot_metadata import provenance, write_sidecar


def capture(user, left, top, width, height):
    gdi = c.WinDLL('gdi32', use_last_error=True)
    screen = api(user, 'GetDC', w.HDC, w.HWND)(None)
    dc = bitmap = previous = None
    try:
        dc = api(gdi, 'CreateCompatibleDC', w.HDC, w.HDC)(screen)
        bitmap = api(gdi, 'CreateCompatibleBitmap', w.HBITMAP, w.HDC, c.c_int, c.c_int)(screen, width, height)
        previous = api(gdi, 'SelectObject', w.HGDIOBJ, w.HDC, w.HGDIOBJ)(dc, bitmap)
        if not screen or not dc or not bitmap or not previous:
            raise c.WinError(c.get_last_error())
        if not api(gdi, 'BitBlt', w.BOOL, w.HDC, c.c_int, c.c_int, c.c_int, c.c_int, w.HDC, c.c_int, c.c_int, w.DWORD)(dc, 0, 0, width, height, screen, left, top, 0x00CC0020):
            raise c.WinError(c.get_last_error())
        api(gdi, 'SelectObject', w.HGDIOBJ, w.HDC, w.HGDIOBJ)(dc, previous)
        previous = None
        header = struct.pack('<IiiHHIIiiII', 40, width, -height, 1, 32, 0, 0, 0, 0, 0, 0)
        info = c.create_string_buffer(header + b'\0' * 12)
        pixels = c.create_string_buffer(width * height * 4)
        if api(gdi, 'GetDIBits', c.c_int, w.HDC, w.HBITMAP, w.UINT, w.UINT, c.c_void_p, c.c_void_p, w.UINT)(screen, bitmap, 0, height, pixels, info, 0) != height:
            raise c.WinError(c.get_last_error())
        bgra = pixels.raw
        rows = bytearray()
        for y in range(height):
            rows.append(0)
            row = bgra[y * width * 4:(y + 1) * width * 4]
            rgb = bytearray(width * 3)
            rgb[0::3], rgb[1::3], rgb[2::3] = row[2::4], row[1::4], row[0::4]
            rows.extend(rgb)
        def chunk(kind, data):
            return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', binascii.crc32(kind + data) & 0xffffffff)
        image = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', width, height, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(rows)) + chunk(b'IEND', b'')
        return image, [bgra[2], bgra[1], bgra[0]]
    finally:
        if previous:
            api(gdi, 'SelectObject', w.HGDIOBJ, w.HDC, w.HGDIOBJ)(dc, previous)
        if bitmap:
            api(gdi, 'DeleteObject', w.BOOL, w.HGDIOBJ)(bitmap)
        if dc:
            api(gdi, 'DeleteDC', w.BOOL, w.HDC)(dc)
        if screen:
            api(user, 'ReleaseDC', c.c_int, w.HWND, w.HDC)(None, screen)


def _png(width, height, bgra):
    rows = bytearray()
    for y in range(height):
        rows.append(0)
        row = bgra[y * width * 4:(y + 1) * width * 4]
        rgb = bytearray(width * 3)
        rgb[0::3], rgb[1::3], rgb[2::3] = row[2::4], row[1::4], row[0::4]
        rows.extend(rgb)
    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', binascii.crc32(kind + data) & 0xffffffff)
    return b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', width, height, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(rows)) + chunk(b'IEND', b'')


def print_window(user, hwnd, width, height):
    """BGRA bytes of the window alone (PW_RENDERFULLCONTENT), or None."""
    gdi = c.WinDLL('gdi32', use_last_error=True)
    screen = api(user, 'GetDC', w.HDC, w.HWND)(None)
    dc = bitmap = previous = None
    try:
        dc = api(gdi, 'CreateCompatibleDC', w.HDC, w.HDC)(screen)
        bitmap = api(gdi, 'CreateCompatibleBitmap', w.HBITMAP, w.HDC, c.c_int, c.c_int)(screen, width, height)
        previous = api(gdi, 'SelectObject', w.HGDIOBJ, w.HDC, w.HGDIOBJ)(dc, bitmap)
        if not api(user, 'PrintWindow', w.BOOL, w.HWND, w.HDC, w.UINT)(hwnd, dc, 2):
            return None
        api(gdi, 'SelectObject', w.HGDIOBJ, w.HDC, w.HGDIOBJ)(dc, previous)
        previous = None
        header = struct.pack('<IiiHHIIiiII', 40, width, -height, 1, 32, 0, 0, 0, 0, 0, 0)
        info = c.create_string_buffer(header + b'\0' * 12)
        pixels = c.create_string_buffer(width * height * 4)
        if api(gdi, 'GetDIBits', c.c_int, w.HDC, w.HBITMAP, w.UINT, w.UINT, c.c_void_p, c.c_void_p, w.UINT)(screen, bitmap, 0, height, pixels, info, 0) != height:
            return None
        return pixels.raw
    finally:
        if previous:
            api(gdi, 'SelectObject', w.HGDIOBJ, w.HDC, w.HGDIOBJ)(dc, previous)
        if bitmap:
            api(gdi, 'DeleteObject', w.BOOL, w.HGDIOBJ)(bitmap)
        if dc:
            api(gdi, 'DeleteDC', w.BOOL, w.HDC)(dc)
        if screen:
            api(user, 'ReleaseDC', c.c_int, w.HWND, w.HDC)(None, screen)


def settled_frame(user, hwnd, width, height, tries=12):
    """Repeat PrintWindow until two frames in a row hash the same."""
    last = None
    for _ in range(tries):
        frame = print_window(user, hwnd, width, height)
        if frame is None:
            return None, None
        digest = hashlib.sha256(frame).hexdigest()
        if digest == last:
            return frame, digest
        last = digest
        time.sleep(.150)
    return None, None


def on_margin(frame, width, height, margin=8):
    """The window frame on a black margin, as BGRA bytes."""
    out_w, out_h = width + 2 * margin, height + 2 * margin
    canvas = bytearray(b'\x00\x00\x00\xff' * (out_w * out_h))
    for y in range(height):
        start = ((y + margin) * out_w + margin) * 4
        canvas[start:start + width * 4] = frame[y * width * 4:(y + 1) * width * 4]
    return bytes(canvas), out_w, out_h


def main():
    parser = Parser(description=__doc__)
    parser.add_argument('-Title', required=True)
    parser.add_argument('-Out', required=True)
    parser.add_argument('-LogicalWidth', type=int, default=1280)
    parser.add_argument('-Commit')
    parser.add_argument('-KitVersion')
    args = parser.parse_args()
    source = provenance(args.Commit, args.KitVersion)
    user = user32()
    api(user, 'SetProcessDpiAwarenessContext', w.BOOL, c.c_void_p)(c.c_void_p(-4))
    found = find_window(user, args.Title)
    if not found:
        print(f'window not found: {args.Title}', file=sys.stderr)
        return 2
    api(user, 'SetForegroundWindow', w.BOOL, w.HWND)(found)
    time.sleep(.200)
    rect = w.RECT()
    if not api(user, 'GetWindowRect', w.BOOL, w.HWND, c.POINTER(w.RECT))(found, c.byref(rect)):
        raise c.WinError(c.get_last_error())
    inner_w, inner_h = rect.right - rect.left, rect.bottom - rect.top
    width, height = inner_w + 16, inner_h + 16
    out = Path(args.Out)
    extra = {}
    frame, frame_sha = settled_frame(user, found, inner_w, inner_h)
    if frame is not None:
        canvas, width, height = on_margin(frame, inner_w, inner_h)
        image, backdrop, method = _png(width, height, canvas), [0, 0, 0], 'os-printwindow'
        extra = dict(frame_sha256=frame_sha, printwindow_ok=True)
    else:
        if api(user, 'GetForegroundWindow', w.HWND)() != found:
            raise ValueError('gallery did not become foreground; refusing occluded capture')
        image, backdrop = capture(user, rect.left - 8, rect.top - 8, width, height)
        method = 'os'
    dpi = api(user, 'GetDpiForWindow', w.UINT, w.HWND)(found)
    if not dpi:
        raise ValueError('GetDpiForWindow returned zero')
    # Backdrop is the first pixel of the same captured desktop margin.
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(image)
    meta = dict(margin=8, scale=inner_w / args.LogicalWidth if args.LogicalWidth > 0 else 1.0, physical_width=inner_w, physical_height=inner_h, image_width=width, image_height=height, capture=method)
    meta.update(radius_dip=8, backdrop_rgb=backdrop, dpi=dpi, window_title=args.Title, **extra)
    meta_path = write_sidecar(out, meta, source)
    print(meta_path)
    return 0


if __name__ == '__main__':
    try:
        sys.exit(main())
    except Exception as exc:
        print(str(exc), file=sys.stderr)
        sys.exit(1)
