"""Send real keys while holding the gallery probe in the foreground."""
import ctypes as c
from ctypes import wintypes as w
import sys
import time
from win32_helpers import Parser, api, find_window, send_keys, title, user32


def main():
    parser = Parser(description=__doc__)
    parser.add_argument('-Title', required=True)
    parser.add_argument('-Key', required=True)
    parser.add_argument('-Count', required=True, type=int)
    args = parser.parse_args()
    user = user32()
    found = find_window(user, args.Title)
    if not found:
        print('activate=False fg=missing')
        return 0
    foreground = api(user, 'GetForegroundWindow', w.HWND)
    position = api(user, 'SetWindowPos', w.BOOL, w.HWND, w.HWND, c.c_int, c.c_int, c.c_int, c.c_int, w.UINT)
    key_event = api(user, 'keybd_event', None, w.BYTE, w.BYTE, w.DWORD, c.c_size_t)
    attach = api(user, 'AttachThreadInput', w.BOOL, w.DWORD, w.DWORD, w.BOOL)
    def front():
        pid = w.DWORD()
        fg_thread = api(user, 'GetWindowThreadProcessId', w.DWORD, w.HWND, c.POINTER(w.DWORD))(foreground(), c.byref(pid))
        my_thread = api(c.WinDLL('kernel32'), 'GetCurrentThreadId', w.DWORD)()
        key_event(0x12, 0, 0, 0)
        key_event(0x12, 0, 2, 0)
        attach(my_thread, fg_thread, True)
        try:
            api(user, 'ShowWindow', w.BOOL, w.HWND, c.c_int)(found, 5)
            api(user, 'BringWindowToTop', w.BOOL, w.HWND)(found)
            position(found, -1, 0, 0, 0, 0, 3)
            api(user, 'SetForegroundWindow', w.BOOL, w.HWND)(found)
        finally:
            attach(my_thread, fg_thread, False)
    front()
    try:
        time.sleep(.120)
        # PowerShell's 1..Count also iterates downwards for Count < 1.
        iterations = abs(args.Count - 1) + 1
        if title(user, foreground()) == args.Title:
            for _ in range(iterations):
                if title(user, foreground()) != args.Title:
                    front()
                    time.sleep(.040)
                send_keys(args.Key)
                time.sleep(.160)
        else:
            post = api(user, 'PostMessageW', w.BOOL, w.HWND, w.UINT, w.WPARAM, w.LPARAM)
            for _ in range(iterations):
                if args.Key.startswith('+'):
                    post(found, 0x100, 0x10, 0)
                post(found, 0x100, 0x09, 0)
                post(found, 0x101, 0x09, 0)
                if args.Key.startswith('+'):
                    post(found, 0x101, 0x10, 0)
                time.sleep(.120)
    finally:
        position(found, -2, 0, 0, 0, 0, 3)
    fg_title = title(user, foreground())
    print(f'activate={fg_title == args.Title} fg={fg_title}')
    return 0


if __name__ == '__main__':
    try:
        sys.exit(main())
    except Exception as exc:
        import traceback
        traceback.print_exc()
        sys.exit(1)
