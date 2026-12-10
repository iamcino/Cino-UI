# Window frame verification discipline

Defect class: a shared cache skipped clipping a second HWND, and a rejected
DWM attribute prevented the required GDI corner region from being applied.
Mechanism: thread-local geometry stood in for window ownership, while an
optional compositor hint gated the mandatory clip.
Countermeasure: subclass dwRefData owns each window's region cache and frame
configuration. Keep a strong reference across reentrant Win32 calls, release
the subclass reference at WM_NCDESTROY, and apply the GDI region regardless of
DWM HRESULTs. Failed region operations clear the cache for a later retry.

Native frame checks use UX-NATIVE-01 and UX-COLOR-01. Return real HT* codes,
retain WS_OVERLAPPEDWINDOW, and handle both WM_NCCALCSIZE forms. Interactive
caption content needs explicit client exclusions. Match TitleBar's optional
button slots and Theme's radius in the native configuration. The 4 DIP small
variant requests ROUNDSMALL; custom radii request DONOTROUND.

Capture the real GalleryWindow in both themes. Record logical size, physical
size, actual GetDpiForWindow and screenshot pixel samples separately. Renderer
scaling alone is not evidence of monitor DPI. Region coverage is binary; do
not describe a region corner as smooth without arc samples. Missing DPI,
GPU-host, focus, accessibility or Snap flyout observations are UNVERIFIED.
