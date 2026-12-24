---
name: window-frame-verification
description: Verify native HWND lifetime, hit testing, clipping and real gallery evidence.
---

# Window frame verification discipline

Minimize click defect class (12/12/2026): a correct HTMINBUTTON and working
Slint minimize API do not prove that a custom caption click minimizes.
Mechanism: only HTMAXBUTTON had kit-owned press/release tracking after the
kit replaced the non-client area and disabled Slint pointer callbacks.
Countermeasure: track the pressed caption hit code for minimize and maximize,
capture the pointer, require release on the same hit code, and post the native
system command. Clear before releasing capture and on cancellation or lost
capture. Keep close on its existing route. A real HWND regression must fail
before the fix, prove IsIconic after minimize, restore, and cover release
outside, crossing to another button, no press, cancel mode and capture loss.
Keep the existing IsZoomed toggle regression (UX-NATIVE-01, UX-STATE-01).
Discriminate API, SC_MINIMIZE and caption input before changing window::minimize;
a passing API rules out replacing it with an app-specific workaround.
For physical input, prove the executor and target share the active input
desktop, foreground == HWND, WindowFromPoint == HWND and WM_NCHITTEST == 8.
An Active console alone does not prove that an update prompt permits focus;
retain the foreground assertion and mark blocked physical evidence UNVERIFIED.

Maximize click defect class (11/12/2026): returning HTMAXBUTTON for a custom
caption rectangle does not prove DefWindowProc will activate that button.
Mechanism: the kit replaces the non-client area and disables Slint pointer
callbacks, leaving no custom press/release path. Countermeasure: native kit
tracking captures a maximize press, re-hit-tests the release, cancels on lost
capture/cancel mode, then posts SC_MAXIMIZE or SC_RESTORE through the existing
window procedure. Keep HTMAXBUTTON and pass native hover/leave to
DwmDefWindowProc for the shell. A real HWND regression must demonstrate
IsZoomed toggling twice and must fail against the previous kit. Verify client
release after capture, release outside, lost capture, cancellation, and no
press. A numeric hit-test test alone cannot sign off UX-NATIVE-01. Snap flyout
appearance requires a visible Windows 11 shell observation; mark it UNVERIFIED
when only message routing has been tested (UX-STATE-01).

Capture work-area defect class (11/12/2026): a foreground gallery can extend
under the taskbar on a small desktop, so a valid PNG/sidecar can still show
occluded bottom rows. Mechanism: requested capture size exceeded the monitor's
work area. Countermeasure: read SPI_GETWORKAREA before capture, fit the entire
window and margin, and inspect every PNG for taskbar overlap. Use an owned
plain backdrop behind the gallery to keep unrelated desktop content out of
the margin. Foreground ownership alone does not establish unobstructed pixels.

Binding defect class (10/12/2026): Slint caption/resize surfaces can keep
independent maximized state and client hover while Windows handles their
non-client messages. Mechanism: native frame configuration is installed once
without feeding HWND state back into the rendered chrome. Countermeasure:
one per-window WindowFrame value maps FrameConfig plus FrameVisualState to
every chrome surface; retain bind_frame's timer, derive hover HT codes through
the installed WM_NCHITTEST route, and disable Slint pointer handling in native
mode. Test restored/maximized, active/inactive and pressed/released projection;
Bind WindowMoveArea.enabled to !frame.native too: native `clickable` areas
must never fall back to a second Slint drag handler; children remain interactive.
exercise the real gallery and retain native hit-test evidence (UX-NATIVE-01,
UX-STATE-01). Screenshots cannot prove Snap flyouts or resize behavior.
For active/inactive title text, switch between semantic Theme.label and
Theme.label2; do not multiply label alpha by an arbitrary inactive opacity.
That compounds the secondary-label alpha and can violate UX-CONTRAST-01.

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
caption content needs an explicit `FrameConfig.clickable` rectangle per control. Match TitleBar's optional
button slots and Theme's radius in the native configuration. The 4 DIP small
variant requests ROUNDSMALL; custom radii request DONOTROUND.

Capture the real GalleryWindow in both themes. Record logical size, physical
size, actual GetDpiForWindow and screenshot pixel samples separately. Renderer
scaling alone is not evidence of monitor DPI. Region coverage is binary; do
not describe a region corner as smooth without arc samples. Missing DPI,
GPU-host, focus, accessibility or Snap flyout observations are UNVERIFIED.

Loader defect class (10/12/2026): statically importing GetWindowSubclass
prevents a manifest-free test/consumer executable from starting because the
comctl32 v5 named export is absent (0xc0000139). Python's v6 activation context
can hide this when probing exports. Use an HWND property to locate the same
dwRefData allocation, remove it during WM_NCDESTROY, and exercise a real pair
of HWNDs in the manifest-free Rust test harness. Compile success alone cannot
verify loader compatibility. Evidence: W1 build.log and imports.txt.

Capture defect class (10/12/2026): a console-subsystem Python helper can
occlude the gallery, producing a valid PNG and provenance for the wrong
surface. Spawn OS capture with CREATE_NO_WINDOW; fail closed unless the
gallery is the foreground HWND immediately before capture. Inspect captured
images before accepting provenance. The interactive rig uses pythonw and
CREATE_NO_WINDOW for its gallery launches. A hidden desktop cannot prove
visible pixels even when its HWND carries WS_VISIBLE.
Scheduled launches may lack foreground permission. Activate through winit's
normal focus_window route before the helper checks foreground ownership.
The fail-closed check is retained; do not remove it to make a capture pass.
Activation must return to the event loop before waiting on the synchronous
capture helper, or the foreground HWND can be correct while the desktop still
shows its previous contents. Use a separate earlier activation timer and
inspect the resulting pixels; foreground ownership alone is insufficient.
Keep the helper wait off the UI thread, using invoke_from_event_loop for
completion, so WM_PAINT and compositor redraw remain live during capture.
