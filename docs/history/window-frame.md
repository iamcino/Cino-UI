# Native window frame evidence

Historical W1 evidence (0.4.0, Classic corners). Since 0.5.0 `CornerMode::Smooth/Auto` and since 0.7.0 `BackdropMode` change this; see DESIGN section 5.

W1, base 382a8b2. Implementation and gallery source: 3b087c2.

The opt-in `windows::apply_frame_when_ready` API retains
`WS_OVERLAPPEDWINDOW`, reclaims both WM_NCCALCSIZE forms, and returns native
caption, button and resize hit tests. Existing apply_chrome callers keep
their existing input behavior. Theme's 8 DIP radius is passed to FrameConfig
by the gallery; the 4 DIP token selects ROUNDSMALL. Custom radii select
DONOTROUND. GDI region clipping runs independently of DWM hint results.
The window is opaque, without a backdrop or region-window DWM shadow.

State lives in a reference-counted allocation owned by subclass dwRefData,
located through an HWND property for manifest-free comctl32 compatibility.
Every callback holds a strong reference across reentrant Win32 calls.
WM_NCDESTROY removes the property/subclass and releases ownership.

## Verified behavior

Windows 11 build 26300, remote interactive desktop, actual DPI 144 (150%).
The real gallery returned all 14 expected hit tests: caption 2, minimize 8,
maximize 9, close 20, client/exclusion 1, edges 10/11/12/15 and corners
13/14/16/17. Style readback was 0x16cf0000. SC_MAXIMIZE, SC_RESTORE and
SC_MINIMIZE produced the expected IsZoomed/IsIconic states. A visible Snap
Layouts flyout was observed over the maximize button. This is behavior
evidence under UX-NATIVE-01, distinct from screenshots proving appearance.

The message rig and flyout proof are in the task evidence directory:
`C:/projects/zed-w1/frame-messages.json` and `snap-layouts.jpg`.
Win+Arrow, drag-to-edge snapping, mixed-monitor DPI transitions and GPU-host
corner coincidence remain UNVERIFIED. Retained styles alone do not prove
those journeys.

## Corner pixels

Measured on the 0.4.0 shots (since recaptured); numbers reflect the older Cinder palette. Current codebase uses `#202020` for dark `window-bg`. Coordinates below are relative to the top-left window pixel (PNG 8,8). The exterior RGB is (237,237,237) for dark and (243,243,243) for light; samples are the first visible pixel in each of the first 12 rows of the arc (radius 12 physical pixels).

| y | first x | dark RGB | light RGB |
|---|---|---|---|
| 0 | 11 | 45,45,47 | 223,223,227 |
| 1 | 7 | 40,40,43 | 226,226,229 |
| 2 | 6 | 34,34,37 | 236,236,239 |
| 3 | 4 | 39,39,42 | 228,228,231 |
| 4 | 3 | 40,40,43 | 227,227,230 |
| 5 | 3 | 33,33,36 | 240,240,243 |
| 6 | 2 | 36,36,38 | 235,235,238 |
| 7 | 1 | 42,42,44 | 225,225,229 |
| 8 | 1 | 36,36,38 | 234,234,237 |
| 9 | 1 | 34,34,36 | 238,238,241 |
| 10 | 1 | 33,33,35 | 241,241,244 |
| 11 | 0 | 45,45,47 | 223,223,227 |

The outer silhouette is visibly aliased when enlarged. At y=0 the dark red
channel jumps 237 -> 45 in one physical pixel (192 levels); the light red
channel jumps 243 -> 223 (20 levels). Row starts step by up to 4 pixels
between adjacent rows. Slint's inner border has varying samples, but that
does not make GDI region coverage antialiased. No smoothness pass is claimed.
Full 16x16 RGB matrices for all four corners in both themes, plus unscaled
24x24 corner crops, are in `C:/projects/zed-w1/corner-pixels.json` and the
matching theme/corner PNGs.

| Actual monitor DPI | Dark | Light |
|---|---|---|
| 96 / 100% | UNVERIFIED | UNVERIFIED |
| 144 / 150% | measured | measured |
| 192 / 200% | UNVERIFIED | UNVERIFIED |

Windows Display settings explicitly disables scaling in this remote session
(`dpi-blocker.jpg` in the task directory). No renderer scale override or
synthetic WM_DPICHANGED was substituted for actual DPI evidence.

Cheapest mitigation within the required region contract: soften/inset the drawn border by about one physical pixel inside the hard clip, then remeasure the visible border. This can reduce the contrast of the staircase; it cannot make the binary silhouette smooth. True silhouette antialiasing needs an alpha-composited edge or compositor rounding, which changes the always-region contract and requires an owner decision. Resolved in 0.5.0 by `CornerMode::Smooth` / `Auto` (DWM rounding). This proposal is not implemented beyond that resolution.

## Validation and remaining scope

The local compile check, seven minimal-feature tests, 24 all-feature tests
(including real two-HWND resize/reapply), and gallery build passed on
3b087c2. The capture helper wait runs off the UI thread, keeps its console
hidden and checks foreground ownership. Images are visually inspected in
addition to provenance checks. New changelog text passed language/byte gates;
the full historical changelog retains an existing 0.3.2 category-order error.

The entire W1 acceptance is still pending actual 100% and 200% captures.
See the [verification skill](../tooling/window-frame/SKILL.md) for the defect
classes and countermeasures carried in this package.

References: [Microsoft Snap Layouts guidance](https://learn.microsoft.com/windows/apps/desktop/modernize/ui/apply-snap-layout-menu),
[DWM corner preferences](https://learn.microsoft.com/windows/win32/api/dwmapi/ne-dwmapi-dwm_window_corner_preference).
