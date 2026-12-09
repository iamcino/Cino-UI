"""Shared, stdlib-only Win32 bindings for gallery tools."""
import ctypes as c
from ctypes import wintypes as w
import argparse
import sys


class Parser(argparse.ArgumentParser):
    """Keep PowerShell's case-insensitive parameter names and error exit."""
    def parse_known_args(self, args=None, namespace=None):
        normalized = []
        for value in (sys.argv[1:] if args is None else args):
            matches = [flag for flag in self._option_string_actions if flag.lower().startswith(value.lower())] if value.startswith('-') else []
            normalized.append(matches[0] if len(matches) == 1 else value)
        return super().parse_known_args(normalized, namespace)

    def error(self, message):
        self.print_usage(sys.stderr)
        self.exit(1, f'{self.prog}: error: {message}\n')


def api(dll, name, restype, *argtypes):
    fn = getattr(dll, name)
    fn.restype, fn.argtypes = restype, argtypes
    return fn


def user32():
    return c.WinDLL('user32', use_last_error=True)


def title(user, hwnd):
    buf = c.create_unicode_buffer(512)
    api(user, 'GetWindowTextW', c.c_int, w.HWND, w.LPWSTR, c.c_int)(hwnd, buf, len(buf))
    return buf.value


def find_window(user, wanted):
    found = None
    visible = api(user, 'IsWindowVisible', w.BOOL, w.HWND)
    callback_type = c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def visit(hwnd, _):
        nonlocal found
        if visible(hwnd) and title(user, hwnd) == wanted:
            found = hwnd
            return False
        return True
    callback = callback_type(visit)
    api(user, 'EnumWindows', w.BOOL, callback_type, w.LPARAM)(callback, 0)
    return found


def send_keys(keys):
    """Call WScript.Shell.SendKeys through IDispatch, preserving its grammar."""
    ole = c.OleDLL('ole32')
    # SysAllocString returns a pointer, not an HRESULT.
    automation = c.WinDLL('oleaut32')
    class GUID(c.Structure):
        _fields_ = [('data', c.c_byte * 16)]
    class VARIANT(c.Structure):
        _fields_ = [('vt', w.WORD), ('reserved', w.WORD * 3), ('value', c.c_void_p), ('padding', c.c_void_p)] if c.sizeof(c.c_void_p) == 8 else [('vt', w.WORD), ('reserved', w.WORD * 3), ('value', c.c_void_p), ('padding', c.c_uint32)]
    class PARAMS(c.Structure):
        _fields_ = [('args', c.POINTER(VARIANT)), ('named', c.c_void_p), ('count', w.UINT), ('named_count', w.UINT)]
    api(ole, 'CoInitialize', c.c_long, c.c_void_p)(None)
    obj = c.c_void_p()
    bstr = None
    try:
        clsid, iid, null_iid = GUID(), GUID(), GUID()
        api(ole, 'CLSIDFromProgID', c.c_long, w.LPCWSTR, c.POINTER(GUID))('WScript.Shell', c.byref(clsid))
        api(ole, 'CLSIDFromString', c.c_long, w.LPCWSTR, c.POINTER(GUID))('{00020400-0000-0000-C000-000000000046}', c.byref(iid))
        api(ole, 'CoCreateInstance', c.c_long, c.POINTER(GUID), c.c_void_p, w.DWORD, c.POINTER(GUID), c.POINTER(c.c_void_p))(c.byref(clsid), None, 1, c.byref(iid), c.byref(obj))
        table = c.cast(obj, c.POINTER(c.POINTER(c.c_void_p))).contents
        def method(index, *types):
            return c.WINFUNCTYPE(c.c_long, c.c_void_p, *types)(table[index])
        name, dispid = w.LPWSTR('SendKeys'), c.c_long()
        method(5, c.POINTER(GUID), c.POINTER(w.LPWSTR), w.UINT, w.DWORD, c.POINTER(c.c_long))(obj, c.byref(null_iid), c.byref(name), 1, 0, c.byref(dispid))
        bstr = api(automation, 'SysAllocString', c.c_void_p, w.LPCWSTR)(keys)
        arg = VARIANT()
        arg.vt, arg.value = 8, bstr
        params = PARAMS(c.pointer(arg), None, 1, 0)
        method(6, c.c_long, c.POINTER(GUID), w.DWORD, w.WORD, c.POINTER(PARAMS), c.c_void_p, c.c_void_p, c.c_void_p)(obj, dispid, c.byref(null_iid), 0, 1, c.byref(params), None, None, None)
    finally:
        if bstr:
            api(automation, 'SysFreeString', None, c.c_void_p)(bstr)
        if obj:
            c.WINFUNCTYPE(w.ULONG, c.c_void_p)(c.cast(obj, c.POINTER(c.POINTER(c.c_void_p))).contents[2])(obj)
        ole.CoUninitialize()
