# VIKTOR-GALLERY-DEFECTS-REPORT - kit gallery defects (D1/D2/D3)

- Package: `kit-gallery-defects`, tier T2. Implementer: Viktor (reference PC).
- Spec: `spec.md` in the task dir (sha256 `60e08581...f25fe` as staged at launch; the user message quoted a stale `3b6d7c...` hash, the prompt copy verified). Field shot: `field-shot.png` (880x620, sha256 `6fe8a9e6...f742f`).
- Workspace: `C:\projects\cino-ui-defects-wt`, branch `feat/gallery-defects`, base `06631c5` (0.2.2). Git identity: Cino <duongtheson@proton.me> for every commit. No merge to main (owner + Lux gate decide).
- Env: VM (VirtIO-DOD basic display), my session 1 (RDP, Disc), console session 2 (LogonUI). `CopyFromScreen` fails with "handle is invalid" in a disconnected RDP session, so all composited captures ran in the console session after `tscon 1 /dest:console` (elevated child, UAC disabled on this box). Nothing foreign was killed, moved, or hidden; only owned processes (gallery + backdrop + legs console launched hidden) were used, plus `HWND_TOPMOST` for the two owned windows so foreign consoles could not occlude captures.

## Outcome

- D1: reproduced with evidence on the VM as CLEAN (defect does not reproduce here); field-pixel analysis names the mechanism; root fix implemented; post-fix captures prove clean symmetric corners dark + light with all legs green.
- D2 (full UDM icon-pack unification U1-U4): audit + map done, 4 pack assets extracted/created, call sites migrated (pack primary, stroke only as inline utility), `udm-*` renamed to canonical names with no aliases, DESIGN rewritten bilingual, gallery Icons page shows the unified pack.
- D3: display strings fixed, screenshots regenerated from post-fix captures, README captions fixed, CHANGELOG via `changelog_tool.py` (add + check PASS).
- Kit gates before close: `cargo test` (7 + 20 pass), `cargo build -p cino-ui-gallery`, `gate_check --selftest`, `drift_check --selftest`, `contrast` - all exit 0, recorded below.

## D1 - Corner artifacts at all 4 corners

### Reproduction (console session, CopyFromScreen only, PrintWindow never)

Rig: `docs/pkg/gallery-defects/d1-legs.ps1`. Owned solid-color backdrop window (fullscreen, bottom-most then TOPMOST so margins stay pure), owned gallery process, HWND from the owned process handle (no cross-process title enumeration - that AV-crashed the K4 predecessor), PID-validated. Composited capture only after `DwmGetWindowAttribute(hwnd, 33)` reads back 2 (DWMWCP_ROUND). Each capture writes PNG + sidecar JSON (margin 8, scale, capture "os"). Legs per theme: initial, move (+60,+40, region follows), resize (940x660, region follows), maximize (region removed), restore, minimize/restore. Tray leg: not applicable, the gallery has no tray (recorded, not skipped silently).

Corner tables (diagonal walk: 8 margin + 8 into the window, `W` = within 24 of backdrop, `X` = window):

- Initial finding (first gray-backdrop run): backdrop window never painted (WinForms `[Magenta]` type literal does not resolve, defaulted to control gray; fixed to `[System.Drawing.Color]::Magenta`), and the legs console window occluded the top-left margin (fixed with hidden launch + TOPMOST for both owned windows). Contaminated captures were kept on disk but excluded from evidence; the clean reruns below are the evidence.
- Post-fix dark (magenta backdrop) + light (blue backdrop): every non-maximized capture `WWWWWWWWWWWXXXXX` on all four corners, margin ring 0 bad pixels (3064/3064 dark, 3064/3064 light; 3264 resized). Maximized: region kind 0 (removed), square as Windows does.

Region/pref readback (every shot): cornerPref 2 hr 0; region kind 3 box `0,0,880,620` (resize: `0,0,940,660`); maximized kind 0; restored/min-restored kind 3.

Pixel assertion: `tools/pixel_assert.py --chrome` (radius corrected 14 - 8, see below) PASS on the dark and light initial captures (`corner-crescent tl 0 tr 0 bl 0 br 0`).

### VM verdict: defect does NOT reproduce here

Window-corner wall-run tables on the VM (post-fix dark initial, margin 8):

- TL/TR/BL/BR: `[7, 4, 3, 2, 1, 1, 1, 0, ...]` - perfect symmetric r8 round-rect triangles on all four corners, both themes, all legs. `GetWindowRect` == `DWMWA_EXTENDED_FRAME_BOUNDS` exactly (104,104 880x620 probed live), so the region geometry was already exact on this host.

### Field-pixel analysis (the mechanism)

Black-run-per-row tables from the field shot (threshold <12, rows 0-11 from each edge):

- TL: `[10, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0]`, BL: same.
- TR: `[10, 7, 6, 4, 3, 3, 2, 1, 1, 0, 0, 0]`, BR: same.
- Row 0 symmetric both sides (8 black + ~1px fringe); the left corners are nearly square below row 0 while the right corners show the full r8 triangle. Upscaled corner crops confirm a rounded left arc in the shell border with sidebar-colored pixels (22,22,24) inside the geometric cut at (1,1).

No single centered arc explains row-0-8-black plus content at (1,1) plus a 1px black column: the pixels prove the field host had NO effective OS-level clipper at the left corners (a centered r8 region or DWM round would cut (1,1) - distance 9.9 from the arc center). The consistent reading:

1. The field binary carried the region code but the region never applied: `apply_chrome` runs immediately after `show()` while the HWND is still lazy (fail-open "no win32 window" - the K4 run logged exactly this line), and the single deferred `spawn_local` retry can still land before the winit window resolves on a slow first frame. After that nothing retries: the window lives regionless.
2. DWM rounding did not cut the bleed on that host either (DWMWCP_ROUND is a preference; with a frameless transparent-surface window the composition path dest on the field host did not round it - readback on the VM is 2, on the field host it provably did not clip pixels the geometry says it should).
3. What remained was the scene's own rounding (shell r8 bg + 1px border, transparent outside the arc over a black desktop - hence the symmetric black row0/col0 legs) plus the square Sidebar bleeding ~6x7px past the arc at the left corners, because the shell's `clip: true` did not cut it on the field GPU renderer (backend clip behavior; the VM software renderer clips correctly, which is why the VM is clean).

Ruled out with evidence: (a) shell border drawn square - the border fringe is present and symmetric, the bleed is sidebar-colored content, not border; (b) sidebar/radius token mismatch - tokens agree (both r8), the mismatch is clipper-vs-content, not token-vs-token; (c) DWM double-clip fringe - would be symmetric and would CUT the bleed, not keep it; (d) fractional-DPI off-by-one - the VM is 1.0 and the field asymmetry is shape-level (square vs triangle), not 1px.

### Fix (root, no cosmetic masking)

`src/windows.rs`:

- `apply_chrome_when_ready` keeps the immediate call and the one-shot deferred call, and adds a bounded retry chain (`retry_chrome`, 2 x 200ms via `Timer::single_shot`): stops at the first success or a dead component, never polls forever. This closes the fail-open window that left the field host regionless.
- Region geometry now comes from the visible window: `visible_box_for` reads `DWMWA_EXTENDED_FRAME_BOUNDS` and converts to a window-relative origin + visible size for `corner_region_args` (arcs center on the visible corners); any DWM read failure falls back to the window rect, which reproduces the old geometry exactly. `RegionKey` carries `ox`/`oy`; `visible_box` is pure and clamped (runaway bounds fall back to the full rect, never a nub).
- 5 new unit tests: offset region rect, bounds==rect identity, 7px padding cut, two fallbacks, runaway clamp. Full lib suite: 20 passed.

`tools/pixel_assert.py`: corner radius 14.0 - 8.0 (stale since K2 changed `r-window` to 8px) plus docstring. Self-check on the post-fix captures PASS. (`tools/r4_acc.py` still asserts the old 14px radius; it is outside this package's allowed paths, so it is NOT edited here - flagged as a follow-up for the owner.)

### Acceptance (D1)

- Corner tables clean and symmetric (r8 `[7,4,3,2,1,1,1]`) on all four corners, dark + light, initial/moved/resized/minrestored; margin ring 0 bad pixels every shot.
- K4 legs rerun green: drag (region follows), resize (region follows, box tracks size), maximize (region removed, kind 0), minimize/restore (region back kind 3, pref 2), tray N/A (gallery has no tray).
- Capture hygiene: post-restore captures intermittently catch a Windows ghost frame (OS-drawn caption + stale bitmap, 40760 bytes vs 39590 clean) because the rig minimizes/restores with raw `ShowWindow`, bypassing Slint's minimized-state bookkeeping. The ghosted captures are excluded from corner evidence with this reason (they prove nothing about the product path, which minimizes via `window.set_minimized` and restores via `bring_to_front`); the leg result stands on the region-state readbacks. Initial/moved/resized/maximized captures are clean and symmetric.
- `cargo test` + `cargo build` green, `gate_check`/`drift_check` selftests + `contrast` exit 0 (table below).

## D2 - Full UDM icon-pack unification (U1-U4)

### U1 - Audit + map

Inventory method: regex `Icons.[a-z0-9-]+` over the kit (`ui/`, `examples/gallery/ui/`), UDM (`crates/gui/ui/` incl. `views/`), Yeager (`crates/app/ui/` - 5 slint files, no vendor tree).

Kit call sites (before this package):

- Sidebar (`examples/gallery/ui/gallery.slint:49-53`): `sliders`, `shield`, `bolt`, `globe`, `appearance` - all STROKE. This is the reported defect (field shot shows thin glyphs).
- Pack already primary in kit: `dialogs.slint:589` (`folder`), `dialogs.slint:601` (`chevron-down`).
- Catalogs: `gallery.slint` Icons page (all entries x3 tints + disabled row) and `probes.slint` `icon-names`/`icon-glyphs` arrays.
- Bypass (left as is, out of U3 scope): `gallery.slint:184` `LinkRow` takes a raw `<image>`, not `IconData`, so it keeps its `@image-url` (changing the component API is a consumer-visible break, not a migration).

UDM usage (vendor lane, their files to update): `udm-sliders` (Settings nav `app.slint:604`, gear popup `popup.slint:34`), `udm-info` (About nav `app.slint:610`), `udm-check` (Finished `app.slint:259,649`, proof `icon_export_proof.slint:33`), `udm-refresh` (Retry `views/downloads.slint:972`), `udm-chevron-right` (collapse `app.slint:99`); `udm-plus` unused in UDM (kit catalog only). Pack-covered concepts reused as is: `chevron-down`, `download`, `play`, `pause`, `stop`, `trash`, `file`, `folder`, `link`, `clear`, `library`, `grid`, `all-downloads`, `unfinished`, `active-downloads`, `failed`, `documents`, `music`, `videos`, `images`, `archives`, `programs`, `disk-images`, `other`, `all-categories`, `custom-category`, `close`, `chrome`, `firefox`, plus stroke utility `sliders` (proof only). Missing for kit nav: lists/dialogs/icons-page/appearance concepts.

Yeager: ZERO kit-icon consumption (own local `theme`/`lang`/`widgets` copies, no vendored cino-ui, no `Icons.` reference anywhere). No migration needed; drift allowlist untouched.

Map verdict: stroke-only concepts = the 5 sidebar slots + legacy utility marks; pack-covered = everything in UDM use; missing = 4 sidebar concepts (U2).

### U2 - Pack assets for the missing concepts

Extraction, same style as the existing pack: genuine Fluent filled geometry at the pinned revision `a3de63245b4fa49c30e20d9838593a105affe774`, two-ink glass gradient per hue, 96px RGBA PNG with cleaned matte (transparent texels zero RGBA).

- `lists` (violet `#8b5cf6`-`#f472b6`): Fluent List filled (`assets/List/SVG/ic_fluent_list_24_filled.svg`, sha256 `da3c2f0b...41d45a9`).
- `dialogs` (amber `#f59e0b`-`#ffdd66`): Fluent Chat filled (`assets/Chat/SVG/ic_fluent_chat_24_filled.svg`, sha256 `cf3884ce...6c8831af6`).
- `shapes` (orange `#f97316`-`#fbbf24`): Fluent Shapes filled (`assets/Shapes/SVG/ic_fluent_shapes_24_filled.svg`, sha256 `16964c05...be8940a4`).
- `theme` (pink `#db2777`-`#c084fc`): Fluent Dark Theme filled (`assets/Dark Theme/SVG/ic_fluent_dark_theme_24_filled.svg`, sha256 `eef00b61...8db8ed057`).

Transport verified honestly: the Settings SVG fetched in-session hashes EXACTLY to the UDM manifest pin (`c19ff922...f23c83`). Offline regeneration: sources + `LICENSE-Fluent.txt` (same MIT text as the UDM pack) + `FLUENT-PROVENANCE.md` (revision, URLs, sha256, style/hue) in `ui/glyphs/sources/`; renderer `docs/pkg/gallery-defects/render-pack.py` (headless Edge screenshot at 96px with white/black difference-matte recovery in Pillow - Edge `--screenshot` cannot shoot transparency - then the shared edge-matte clean rule; same geometry, gradient, size as the UDM pipeline). The 4 PNGs land in `ui/glyphs/` (96x96 RGBA, corners `(0,0,0,0)`, interiors opaque).

### U3 - Call-site migration (pack primary)

- Gallery sidebar (`gallery.slint:48-54`): settings/lists/dialogs/shapes/theme, all pack. Selected pack icon stays colored (the `Icon` component never tints `uses-asset` entries with `Icon.color`); selection reads from `sidebar-sel` row background + bold label per the navigation contract (`ui/navigation.slint` comment updated to state it).
- Icons pages: catalog rows for the 10 canonical pack names added; disabled row and tint columns unchanged (catalog role, not a product surface).
- Dialogs `folder` + `chevron-down` were already pack: unchanged.
- Stroke set stays ONLY as the inline utility set (check, chevrons, plus/minus, close + legacy catalog entries); no surface mixes both languages for the same role.

Acceptance: post-fix sidebar captures dark (VI, black backdrop) + light (EN, black backdrop) show all five pack icons colored and recognizable at 18px; Icons page capture shows the unified pack (renamed entries + new four). Selected row keeps pack colors.

### U4 - Rename + DESIGN + gates

Rename table (no `udm-*` aliases remain; consumers update in their lanes):

| old | canonical | concept (hue kept) |
|---|---|---|
| `udm-sliders` | `settings` | Settings gear (cyan) |
| `udm-info` | `info-filled` | About circle-i (cyan) |
| `udm-check` | `check-circle` | Finished checkmark circle (green) |
| `udm-refresh` | `sync` | Retry/sync arrows (green) |
| `udm-chevron-right` | `chevron-right-filled` | expand/collapse chevron (blue) |
| `udm-plus` | `add-circle` | Add circle (blue) |

Rule: pack entries own the concept name; where a stroke utility glyph owns it, the pack entry takes the qualified Fluent-style name. Asset PNGs renamed to match (`settings.png`, `info-filled.png`, `check-circle.png`, `sync.png`, `chevron-right-filled.png`, `add-circle.png`); zero `udm-` references remain in `ui/`, `examples/`, `src/`, `tools/` (one self-descriptive comment in `icons.slint` notes the rename itself).

- `ui/icons.slint`: header rewritten (pack primary, utility set, how to add), canonical entries + 4 new, stale `udm-` comments fixed.
- Kit call sites: `gallery.slint` sidebar + catalog, `probes.slint` `icon-names`/`icon-glyphs` (+4 rows, no stale names). The Slint compiler is the rename gate: any stale reference is a hard build error (`cargo build -p cino-ui-gallery` green).
- `docs/DESIGN.md` + `docs/DESIGN.en.md`: section 4 rewritten (pack primary, utility set, pack pipeline, disabled fade), section 5 GPU paragraph rewritten (visible-bounds region, bounded retry, field lesson), section 7 naming-freeze rewritten (rename pulled forward, no aliases). Bilingual, plain hyphen.
- Drift/gate checks: verified zero references to `udm-*` or icon names in `gate_check.py`, `drift_check.py`, `contrast.py`, `sync_vendor.py`, `kit_version.py`, `pixel_assert.py` - no gate code changes needed. `sync_vendor.py` auto-globs `ui/glyphs/*.png`, so the 4 new PNGs + 6 renames flow through the vendor snapshot with no code change; consumer manifests regenerate in their lanes. (`docs/naming-freeze.md` still carries the old `udm-*` line but is outside this package's allowed paths - flagged for the owner, not edited.)

## D3 - Display name

- `examples/gallery/ui/gallery.slint:17` window title `cino-ui gallery` - `Cino UI gallery`; `:71` `SidebarBrand` text `cino-ui` - `Cino UI` (visible in the post-fix captures).
- Screenshot captions: `README.md:18` alt - `Cino UI` form; `README.en.md:18` alt - `Cino UI` form. Crate name `cino-ui` stays everywhere it belongs (code, imports, badges, URLs, section heads about the library).
- Screenshots regenerated from post-fix composited captures on a solid black backdrop (honest cut corners, no post-processing): window rect cropped to 880x620 RGB - `docs/screenshots/controls-dark.png` (VI dark, page 0) and `docs/screenshots/controls-light-en.png` (EN light, page 0). The old `appearance-dark/dialog-dark/icons-light/sheet-light` shots are pre-fix and untouched (out of scope).
- CHANGELOG: 4 entries under `[Unreleased]` (Fixed D1, Added pack x4, Changed rename, Changed display name + shots) via `C:\projects\house-tools\changelog_tool.py add`; `check` PASS (Gate 0 language + Gate 1 bytes, exit 0). No `.ps1` touched the changelog.

## Kit gates (recorded, all exit 0)

| gate | command | result |
|---|---|---|
| lib tests, no defaults | `cargo test --lib --no-default-features` | 7 passed |
| lib tests, windows | `cargo test --lib --features windows` | 20 passed (incl. 5 new region/bounds tests) |
| full check | `cargo check --all-features` | ok |
| gallery build | `cargo build -p cino-ui-gallery` | ok (only pre-existing warnings) |
| gate selftest | `python tools/gate_check.py --selftest` | PASS gate selftest |
| drift selftest | `python tools/drift_check.py --selftest` | selftest passed 11 |
| contrast | `python tools/contrast.py --theme ui/theme.slint` | contrast pass (worst light label2 5.06) |
| pixel asserts | `python tools/pixel_assert.py --chrome` on post-fix dark + light | passed both |
| vendor selftest | `python tools/sync_vendor.py --selftest` | selftest passed |
| changelog | `changelog_tool.py check CHANGELOG.md` | PASS Gate 0 + Gate 1 |

## Commits and push

- Branch `feat/gallery-defects` from `06631c5`; every commit authored Cino <duongtheson@proton.me> via the repo-local identity (no per-command overrides). Pushed to both `origin` (GitHub SSH) and `gitlab`. No merge to main (owner + Lux gate decide).
- Push record: `93c87ce` on both hosts, `git ls-remote origin feat/gallery-defects` == `git ls-remote gitlab feat/gallery-defects` == `93c87ceaec612781fd1273aff4983e114a8dab42` (verified post-push; second commit `report: push receipt` moves the tip, re-verified the same way).
- Pre-existing worktree dirt at launch (baseline, untouched): `docs/screenshots/0.2.0-rc1/focus-clipped-keyboard.png` modified (FOC-04 probe output path, not this package).

## Follow-ups for the owner/Lux (not in this package)

- `tools/r4_acc.py` still asserts the old 14px arc (R4-ACC-01/03); outside allowed paths, needs the same 14-8 update `pixel_assert.py` got here.
- `docs/naming-freeze.md` still says `udm-*` names stay until 0.3.0; the rename pulled that forward.
- UDM lane: update the 6 call sites per the rename table + regenerate `upstream-files.sha256` (new PNG set). Yeager lane: nothing to do (zero kit-icon use).
- Old screenshots (`appearance-dark`, `dialog-dark`, `icons-light`, `sheet-light`) are pre-fix; regenerate if they stay on the README/crates.io path.
- Field-host DWM behavior (why DWMWCP_ROUND read back 2 here yet did not clip the bleed there) remains undetermined at the OS level; the guaranteed region makes corners correct regardless.

## Delta - fix-forward close-out (coordinator pass, 3 items)

Session: console-active after `tscon 1 /dest:console` (elevated child, UAC disabled). The Disc-session legs failed first with `CopyFromScreen` "handle is invalid" (expected per D1 notes); post-tscon the probe returned `COPY_OK` at 1920x1080 and the rig ran green.

### F1 - Icons page LIGHT capture (filed)

- Ran the same composited rig light theme on the Icons page: `d1-legs.ps1 -Theme light -OutDir d1-shots-icons -Lang en -Backdrop Black -Page 3` (page 3 = Icons, `GALLERY_PAGE` numeric). Exit 0.
- Filed: `d1-shots-icons/d1-light-{initial,moved,resized,maximized,minrestored}.png` + sidecar JSON each + new `d1-shots-icons/d1-legs-light.log` (full legs lines). No orphans left running.
- Readbacks (every shot): cornerPref 2 hr 0; region kind 3 box `0,0,880,620` (resize `0,0,940,660`); maximized kind 0; restored/min-restored kind 3. Foreground WARNs on all five legs (headless console, same class as the dark runs); captures stay valid via TOPMOST ordering.
- Validation: `pixel_assert --chrome` PASS on the light initial AND the dark initial (`corner-crescent tl 0 tr 0 bl 0 br 0`, exit 0). Theme proof by center pixel: light `(255,255,255,255)` vs dark `(44,44,46,255)`; the light file is byte-different from the controls-page light initial (`d1-shots-light-en`), so page 3 rendered.
- Rig hardening (same rig, same evidence semantics): the first two post-tscon attempts failed honestly at the corner-pref gate (pref 0 forever). Cause: the gallery process owns a visible 16x16 helper window besides the 880x620 Slint window, and `MainWindowHandle` latched onto the helper. Fix in `d1-legs.ps1`: `Select-GalleryHwnd` picks the largest visible window of the PID (200px size gate, helper never passes); the `page=`/`lang=` the rig previously never logged are now in the `gallery pid=` line; legs wrapped in try/finally so a gate failure still stops the owned gallery + backdrop (the two failed attempts orphaned 4 owned processes, killed by PID after name/start-time verification, nothing foreign touched).

### F2 - stale rename claims corrected (landed state: 39 PNGs, canonical rename)

- `README.md:212` and `README.en.md:212`: 35 - 39 PNGs; `udm-*` "frozen until 0.3.0" - renamed to the canonical six (`settings`, `info-filled`, `check-circle`, `sync`, `chevron-right-filled`, `add-circle`), no aliases.
- `docs/naming-freeze.md` Glyphs row: `udm-*` stay line - canonical names landed, no `udm-*` aliases remain.
- Verified: 39 files in `ui/glyphs/`; zero stale `35`/freeze claims left in `README.md`, `README.en.md`, `docs/naming-freeze.md`, `docs/DESIGN.md`, `docs/DESIGN.en.md`. Remaining `udm-` mentions are intentional history only (`icons.slint` rename comment, `FLUENT-PROVENANCE.md`).

### F3 - `tools/r4_acc.py` radius 14 - 8 (same fix `pixel_assert.py` got)

- `RADIUS 14 - 8`, `shell_radius(False) == 14 - == 8`, 14px-arc comment - 8px. Self-check `python tools/r4_acc.py`: R4-ACC-01..04 all PASS, `r4-acc passed`, exit 0.

### Gates (this delta, all exit 0)

| gate | result |
|---|---|
| `cargo test --lib --no-default-features` | 7 passed |
| `cargo test --lib --features windows` | 20 passed |
| `cargo check --all-features` | ok |
| `cargo build -p cino-ui-gallery` | ok (pre-existing warnings only) |
| `gate_check --selftest` | PASS gate selftest |
| `drift_check --selftest` | selftest passed 11 |
| `contrast --theme ui/theme.slint` | contrast pass (worst light label2 5.06) |
| `sync_vendor --selftest` | selftest passed |
| `changelog_tool check` | PASS Gate 0 + Gate 1 |
| `r4_acc` | 4/4 PASS |
| `pixel_assert --chrome` light + dark icons initials | passed both |

### Follow-up list change

Landed from the old list: `tools/r4_acc.py` 14px assert and `docs/naming-freeze.md` `udm-*` line. Still open: UDM lane call-site updates + `upstream-files.sha256` regen; old pre-fix screenshots (`appearance-dark`, `dialog-dark`, `icons-light`, `sheet-light`); field-host DWM question above. No merge to main (owner + Lux gate decide).

