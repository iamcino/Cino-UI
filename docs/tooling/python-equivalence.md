# Python gallery helpers - 2026-12-09

Base: ac6162392b791e9ff4cabb3ece35a1864c3f15c0.

The gallery launches Python 3 directly. The helpers use only the Python standard library and Windows APIs. Archived docs/pkg rigs remain unchanged. Existing published changelog entries retain their historical script names; tooling-only changes do not add a product changelog entry.

| Original -> Python | Parameters and defaults | Exit and output contract | Verification |
|---|---|---|---|
| tools/focus_sendkeys.ps1 -> tools/focus_sendkeys.py | Mandatory -Title, -Key, -Count; case-insensitive names and unambiguous prefixes. WScript SendKeys grammar retained through IDispatch. | Missing window: exit 0, activate=False fg=missing. Success: exit 0, activate=True/False fg=title. Runtime/parameter error: exit 1. Foreground recovery, delays, topmost reset and PostMessage Tab fallback retained. | py_compile and planted syntax error PASS. Missing-window PASS. Real throwaway-window SendKeys matched original PowerShell text delivery. |
| tools/os_capture.ps1 -> tools/os_capture.py | Mandatory -Title, -Out; -LogicalWidth defaults to 1280; case-insensitive names and unambiguous prefixes. | Missing window: exit 2. Runtime/parameter error: exit 1. Success: exit 0, prints sidecar path. PNG captures window rectangle plus 8px margin. JSON retains margin, scale, physical_width/height, image_width/height and capture=os. | py_compile and planted syntax error PASS. Missing-window PASS. Throwaway capture inspected and recognizable fixture pixels asserted. |

Shared win32_helpers.py also passes compile and planted syntax checks. PNG compression and JSON property order are serialization details; dimensions, RGB pixels and metadata values are the output contract.

Local-run artifacts from the 2026-12-09 conversion session (host-local paths, not repository paths): evidence package C:/projects/zed-ps1py-b5/cinoui-evidence/verification.json, throwaway.png and throwaway.png.json. Repeatable journey from that local session: C:/projects/zed-ps1py-b5/verify_cinoui.py. No release or signing scripts exist in this repo's live conversion set.

## Python-porting skill amendment - documentation review

Defect class: conversion documentation residue. Mechanism: renaming helpers leaves stale interpreter wording and makes host-local verification paths look repository-relative. Countermeasure: review every README language variant after a conversion, match the interpreter description to the live helper, and explicitly label preserved local-run evidence paths as conversion-session artifacts.
