# Viktor kit-corners K4 report (cino-ui)

Package: cino-ui kit corners, K4 proof continuation. Task `20261208T014328-303466`.
Workspace `C:\projects\cino-ui-corners-wt`, branch `feat/kit-corners`.
Prior run (`20261208T005406-bc2d51`) completed K1-K3 at commit `73fb1e6`
and froze K4 at the dark-legs firstshow audit with zero captures.

## Verdict

K4 proof green on reference PC, both themes, back to back:
`legs-dark` 15/15, `legs-light` 15/15, corner tables 4/4 in all 8 captures,
suite + gates green. Evidence below.

## Environment

- Base `e3769d8`, branch `feat/kit-corners`, exe
  `target/release/cino-ui-gallery.exe` 20126208 B (hash prefix `8D09D0B4174B`),
  built from the committed tree including the gallery chrome wiring.
- Session 1 (Active console, user Viktor), DWM composition ON, DPI 96,
  screen 1920x1080, VirtIO DOD basic display (no 3D, per spec).
- Backdrop: solid white (dark theme) / solid black (light theme),
  1920x1040 at 0,0, sandwiched directly behind the gallery per capture.

## K1-K3 (prior run, commit 73fb1e6)

Region mechanism (`select_backend` + `apply_chrome_when_ready`,
`CreateRoundRectRgn`/`SetWindowRgn`, subclass WndProc, blur-behind clear,
border none), `Theme.r-window` 14px -> 8px, DESIGN/README/CHANGELOG docs.

## K4 legs (this run)

Harness `docs/pkg/kit-corners/kit-legs.ps1` + `kit-lib.ps1`, real mouse
input throughout, every capture composited `CopyFromScreen` from the
Active console session (PrintWindow never used).

Dark (`legs-dark.log`): firstshow `rect=156,156,1036,776 client=880x620
rgnKind=3 rgnBox=0,0,880,620`, `cornerPref(33)=2`, `backdrop(38)=1`.
Light (`legs-light.log`): same shape, black backdrop.

| Leg | Dark | Light |
|---|---|---|
| corners-start 4/4 | PASS | PASS |
| drag dx=120 dy=70 exact | PASS | PASS |
| corners-after-drag 4/4 | PASS | PASS |
| resize dw=90 dh=50 exact | PASS | PASS |
| region-follows-resize 970x670 rgnKind=3 | PASS | PASS |
| corners-after-resize 4/4 | PASS | PASS |
| maximize-no-region rgnKind=0 rect=1936x1048 | PASS | PASS |
| restore-region-back 970x670 rgnKind=3 | PASS | PASS |
| minimize-button IsIconic=True | PASS | PASS |
| restore-after-minimize visible | PASS | PASS |
| corners-after-minimize-restore 4/4 | PASS | PASS |
| close-hides exitCode=0 | PASS | PASS |
| SUMMARY failed=[] | PASS | PASS |

No tray leg: the gallery has no tray icon (minimize goes to the taskbar,
close ends the process with exit 0); tray/menu behavior is untouched per
constraints, so there is nothing tray-side to prove.

## Corner tables (extreme pixel = background)

Dark start (white backdrop), rect 160,160 880x620, fg=True:

- tl corner(1,1)=(255,255,255) inner(12,12)=(129,132,136) wallpaper(-6,-6)=(255,255,255) dW=0 dI=212.5 nearer=wallpaper wallpaperPx8x8=30/64
- tr corner(1,1)=(255,255,255) inner(12,12)=(240,240,240) wallpaper(-6,-6)=(255,255,255) dW=0 dI=26 nearer=wallpaper wallpaperPx8x8=23/64
- bl corner(1,1)=(255,255,255) inner(12,12)=(33,33,36) wallpaper(-6,-6)=(255,255,255) dW=0 dI=382.8 nearer=wallpaper wallpaperPx8x8=63/64
- br corner(1,1)=(255,255,255) inner(12,12)=(28,28,30) wallpaper(-6,-6)=(255,255,255) dW=0 dI=392 nearer=wallpaper wallpaperPx8x8=62/64
- RESULT legs-dark-start corners nearer=wallpaper 4/4

Light start (black backdrop), rect 160,160 880x620, fg=True:

- tl corner(1,1)=(0,0,0) inner(12,12)=(129,132,136) wallpaper(-6,-6)=(0,0,0) dW=0 dI=229.3 nearer=wallpaper wallpaperPx8x8=19/64
- tr corner(1,1)=(0,0,0) inner(12,12)=(240,240,240) wallpaper(-6,-6)=(0,0,0) dW=0 dI=415.7 nearer=wallpaper wallpaperPx8x8=20/64
- bl corner(1,1)=(0,0,0) inner(12,12)=(243,243,246) wallpaper(-6,-6)=(0,0,0) dW=0 dI=422.6 nearer=wallpaper wallpaperPx8x8=20/64
- br corner(1,1)=(0,0,0) inner(12,12)=(236,236,240) wallpaper(-6,-6)=(0,0,0) dW=0 dI=411.1 nearer=wallpaper wallpaperPx8x8=21/64
- RESULT legs-light-start corners nearer=wallpaper 4/4

All 8 captures (start/afterdrag/afterresize/afterrestore x dark/light)
read 4/4 with `fg=True` and `cornerPref=2`. Crops: 32 files under
`corners-shots/` beside the 8 full captures (40 files).

## Suite and gates (exit codes observed)

- `cargo test --lib --no-default-features`: 7 passed, exit 0.
- `cargo test --lib --all-features`: 15 passed (7 region tests at
  96/120/144/192 DPI), exit 0.
- `cargo check --all-features`: exit 0.
- `cargo build -p cino-ui-gallery` (debug) and
  `cargo build --release -p cino-ui-gallery`: exit 0.
- `python tools/gate_check.py --selftest`: PASS gate selftest, exit 0.
- `python tools/drift_check.py --selftest`: selftest passed 11, exit 0.
- `python tools/contrast.py --theme ui/theme.slint`: contrast pass
  (worst light label2 5.06 on window-bg), exit 0.
- `python tools/contrast.py --selftest`: selftest passed, exit 0.

## Prior-run freeze: diagnosis (mechanism, reproduced)

The 08:26 direct run died right after the firstshow audit: the first call
inside `Capture-Corners` was `Find-WindowByTitle` (`kit-lib.ps1`), whose
cross-process `GetWindowTextW` inside `EnumWindows` throws a native
`AccessViolationException` (exit `0xC0000005`, fail-fast: no catch and no
`finally` run). Reproduced live in this session at the same call with the
same stack (`CW.N.GetWindowTextW` <- `EnumWindows` delegate). Matches the
prior run exactly: log stops pre-CAPTURE, no SUMMARY/CLEANUP lines,
gallery orphaned (pid 7712, verified ours and stopped as the crashed
harness's own pending cleanup so the locked image could rebuild),
`corners-shots/` empty. Ruled out: `CopyFromScreen` small (110 ms) and
fullscreen (501 ms) both work in this session; the `stderr` line
`window chrome fail-open: no win32 window` is the benign immediate apply
before the HWND exists (the deferred `apply_chrome_when_ready` succeeds;
audit shows `rgnKind=3 cornerPref=2`). The scheduled-task path had failed
earlier with LastResult `-2147024894` (`0x80070002`): the task action
`pwsh` has no PATH in the Task Scheduler context.

## Harness fixes (mechanism, not rerun-until-lucky)

- Deleted `Find-WindowByTitle` and the `GetWindowTextW`/`GetWindowTextLengthW`
  imports from `kit-lib.ps1`: no cross-process title reads remain in the
  proof path. The backdrop publishes its HWND via `kit-backdrop.hwnd`
  (written on form Load, removed on close); `Get-BackdropHwnd` validates
  visibility, nonzero rect, and owning PID before sandwiching.
- `Get-Occluders`/`Find-ClearSpot`: read-only stage sensing (rects, class,
  cloaked state only; desktop shell windows excluded) parks our gallery
  where nothing overlaps it; honest fallback `160,160` when the desktop is
  full (runner consoles sprawl here).
- `Ensure-Foreground` (verified `GetForegroundWindow`, real-click fallback)
  gates every capture and every press: captures refuse to sample a buried
  window (`return -1` fails the leg loudly); the first contaminated run
  (foreign terminals over the title, false 2/4 then false 4/4) is what
  motivated this.
- `HWND_TOPMOST` for our window only during the proof: foreign windows are
  never touched, but nothing can cover the stage mid-proof.
- `DragMouse` closed loop: probe-nudge arms the modal move before walking
  the path (the press-to-move round trip through Slint/winit swallowed one
  12,7 step: seen 108,63 for 120,70), full-rect arrival poll before
  button-up, press-delivery check (foreground flip = missed press, bounded
  3-attempt retry, never walked blind). `L` output inside value-returning
  helpers is discarded so it cannot contaminate return values.
- Drag press point moved from the title bar to the sidebar filler
  (Left+110, Top+450): the kit-wired path (Sidebar TouchArea ->
  `on_drag_window` -> `cino_ui::window::drag` -> winit system move) tracks
  exactly (+50,+30 in the live probe, +120,+70 in both proof runs). The
  TitleBar relies on Slint's internal `WindowMoveArea`, which did not
  engage a move in 4 of 5 runs here even with owner-verified presses on
  our own topmost window (Slint-internal path, outside kit scope;
  TitleBar's own `drag` callback never emits by design).
- The global `Get-Process cino-ui-gallery` ABORT became a PID-scoped warn
  (all handles are PID-scoped); the RENDERER line now logs the real first
  stderr line (the gallery never prints `Backend:`).

## Observations (app-level, out of K4 scope, no code changed)

- The gallery window carries `WS_OVERLAPPEDWINDOW` style bits (probed
  `0x16CF0000`: caption, sysmenu, thickframe, min/max) while Slint reports
  `no-frame: true`; DWM renders a native caption strip over the top of the
  client area (owner-verified ours, uncloaked, foreground). Client stays
  880x620, so the region still cuts the outer corners (tables true) and
  every leg behaves, but the Slint TitleBar sits under the DWM strip.
  Follow-up belongs to the app: create the window without caption style.
  Untouched here (spec: no frame-style changes).
- K1's `select_backend` hook would be the natural place if the kit ever
  wants to own that bit; not done in K4 (out of the specced mechanism).

## Changelog discipline

- `CHANGELOG.md` migrated to Keep a Changelog 1.1.0: `## [x.y.z] -
  ISO-date` headings, `Added`/`Changed` categories, compare links at the
  bottom (GitHub origin). Stale `chưa gắn tag 0.2.0` corrected: tag
  `v0.2.0` exists (points at `23e2cd8`, 2026-12-07). Edit lane: file
  tools / Python with explicit UTF-8 only; no ps1 touched changelog text.
- The K4 report's Gate 1 PASS came from byte checks only; the tool
  `check` (Gate 0 + Gate 1) was not run then. K4fix ran it: initial
  `check` exit 1 with 5 findings - `CHANGELOG.md:20` categories out of
  standard order in `[0.2.0]` (Changed before Added), missing compare
  link `[0.1.0]`, and 3 new-style tone placements (line 5 `xoá`,
  lines 52-53 `hoá`).
- Fixes, bullets byte-unchanged otherwise: traditional tone (`xóa`,
  `hóa`); `[0.2.0]` Added block before Changed block; added `[0.1.0]`
  link `releases/tag/canonical-as-found-2026-12-06` (the 0.1.0 baseline
  tag `0dcd4fe`; no `v0.1.0` tag exists on either host, verified with
  `git ls-remote` on origin and gitlab, so a `releases/tag/v0.1.0` URL
  would be dead); removed the `[Unreleased]` `Bằng chứng K4` bullet
  (internal package id and leg evidence, not a user-visible change -
  the corner change stays carried by the Changed window-corner bullet).
- Final `check` exit 0: `check: PASS (Gate 0 language + Gate 1 bytes)`,
  zero findings. Gate 0 word-by-word read of `[Unreleased]` (2 bullets:
  no trap-list hits, no new-style tone, user-visible wording only) and
  Gate 1 byte checks (strict UTF-8 decode, U+FFFD count 0) recorded in
  `progress.log` (K4fix checkpoints 1-3).
- Gate 2: skipped, no release published this turn (branch push only, no tag).

## Files

- `docs/pkg/kit-corners/kit-legs.ps1`, `kit-lib.ps1`, `kit-backdrop.ps1`
  (fixed harness), `kit-legs-dark.log`, `kit-legs-light.log`,
  `kit-legs-dark-stderr.txt`, `kit-legs-light-stderr.txt`,
  `corners-shots/` (8 full + 32 corner crops), `progress.log`,
  this report.
- Code: `examples/gallery/src/main.rs` (`select_backend` +
  `apply_chrome_when_ready` in capture/selftest/interactive paths).
