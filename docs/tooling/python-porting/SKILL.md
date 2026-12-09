---
name: python-porting
description: Preserve native Windows tool behavior when porting to Python.
version: 1
---

# Windows Python tooling

- Defect class: ctypes return ABI mismatch. Mechanism: OleDLL applies HRESULT handling to SysAllocString's pointer result, causing overflow on 64-bit Windows. Countermeasure: bind allocation/free APIs through WinDLL with explicit pointer types; reserve OleDLL for HRESULT methods. Verify real SendKeys delivery to a throwaway window before accepting a port.
- Capture verification checks recognizable fixture pixels, not PNG existence alone. A successful desktop copy can contain an occluding window. Establish the fixture's foreground state before capturing, then inspect the returned image.
- Preserve observed behavior with an original-versus-port throwaway journey. WScript SendKeys may drop the first text character on a freshly activated Tk entry on this host; both implementations show the same result. Gallery callers use Tab and Shift+Tab.
