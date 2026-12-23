---
name: cino-ui-gates
description: Maintain fail-closed kit tool CI and vendor drift checks.
version: 3
---

# Kit gate regression discipline

Defect classes fixed by P1-KIT-GATES-CI (2026-12-10):

- Unexecuted selftests: tests existed but neither host ran them. Keep every tool selftest (nine today: drift_check, sync_vendor, kit_version, gate_check, contrast, feature_check, shadow_check, lock_check, deps_update) in the dedicated primary-host GitHub job. Each native failure must terminate its job before a later successful command can mask the exit code.
  Validate failure propagation by breaking a selftest only in a local fixture
  or an isolated GitLab lane; never push an intentional failure to GitHub.
  Owner ruling 2026-12-10 16:29 supersedes P1 dual-host execution: GitLab
  runs only mirror-integrity, comparing both hosts' main refs with ls-remote.
  Keep that pipeline under two minutes, with no toolchain bootstrap, cargo,
  selftests or screenshot gate. Unknown or unequal refs must fail closed.
- Wrong canonical revision: a three-way comparison against an arbitrary
  checkout can misclassify vendor drift. Require an explicit canonical root
  via CINO_UI_ROOT in UDM mode, with no implicit checkout fallback, and
  compare its git HEAD to the downstream KIT-VERSION commit before hashing.
  Missing or invalid configuration and mismatched commits must exit 2. An
  explicit --canonical must agree with CINO_UI_ROOT, never bypass it.
- Unlisted Slint escape: suffix filtering let extra vendor definitions pass.
  Enumerate all vendor files; unlisted Slint and non-Slint files both exit 1,
  apart from the documented envelope files. Keep CLI regression fixtures for
  missing root, mismatched pin, and an extra foo.slint.
- Specimen mistaken for live pin: keep the example pin under tools/testdata,
  with an explicit .specimen suffix and LF checkout attribute. Selftests read
  its raw UTF-8 bytes so newline corruption cannot be normalized away.

Run all kit selftests from the committed tree before pushing. Bind local
failure-injection evidence to the actual host job scripts and identify local
execution separately from hosted pipeline results.

## Screenshot provenance (P7, 2026-12-10)

Defect class: stale screenshots can survive UI changes because PNG bytes
carry no revision or kit pin. Mechanism: geometry-only sidecars and absent
freshness jobs let old captures look like current evidence. Countermeasure:
capture emits commit, root kit version, method, radius DIP, sampled desktop
RGB, window DPI, UTC timestamp and PNG hash; shots_fresh checks every current
gallery PNG against the release revision and pin in a dedicated GitHub job.
Missing sidecars, unknown commits, changed UI inputs, mismatched pins,
malformed metadata and replaced PNG bytes fail with exit 1.

Capture from committed inputs with a binary built from that revision. The
gallery passes its build-time commit/version to the capture helper, which
rejects dirty or changed source inputs. Never backfill provenance for old
images. Regenerate current docs/screenshots/*.png; historical probe folders
remain archives and require an explicit --recursive check. The canonical
version pin is the release Cargo.toml, since the root KIT-VERSION was removed
in P1; consumer checks can pass their actual KIT-VERSION via --pin.

Run python tools/test_shots_fresh.py locally for G1-G3 and malformed/stale
fixtures. Never push deliberate GitHub red. Run the positive freshness gate
on the final committed tree and verify GitHub plus the cheap GitLab integrity
job, recording its hosted duration. Session 0 can build but cannot capture
the user's desktop; probe desktop access in the intended interactive session
before capture. An Active RDP label alone does not prove GetCursorPos/GDI
access. A denied desktop is a blocker, never permission to relabel old PNGs.
A screenshot establishes appearance only: UX-NATIVE-01 records native OS capture and DPI;
UX-FOCUS-01, UX-IME-01 and other behavioral rules remain UNVERIFIED unless
separately exercised.

Capture follow-up (P3): a readable desktop and successful helper exit do not
prove the gallery was painted. A synchronous helper invoked from a UI timer
can leave the event loop blocked during capture, while a console or another
window occupies the captured rectangle. Reject duplicate/blank batches and
inspect the images before committing. The verified fallback is to launch the
normal interactive gallery with its GALLERY_PAGE/LIGHT/EN/DIALOG/SHEET inputs,
keep its event loop running, raise only that gallery above helper consoles,
and run os_capture.py externally with the built source commit and kit version.
Use the software renderer when testing an RDP desktop without reliable GPU
rendering. Record the actual renderer, DPI and source commit; never backfill
sidecars on old images. The built-in synchronous capture path remains a
separate follow-up; do not claim it passed from external-capture evidence.
Pin screenshot JSON to LF in .gitattributes: Windows text writers may emit
CRLF, which otherwise enters blobs as trailing whitespace when JSON has no
text attribute. Normalize line endings without changing provenance values.

## Forbidden features and consumer shadows (P3, 2026-12-10)

Defect class: forbidden dependency capabilities can return through a direct
dependency, an alias, a target/build/dev dependency, feature forwarding, or
a transitive default feature. Mechanism: reviewing only the kit's direct
dependency list misses Cargo feature unification. Countermeasure:
`python tools/feature_check.py` checks Cargo.toml declarations throughout the
workspace tree, then runs `cargo tree --locked --workspace --all-features
--target all -e features --prefix none`. It deliberately rejects even an
inactive forbidden declaration. The dedicated GitHub job checks the resolved
graph; the kit selftest job exercises scratch manifests and a real local
transitive Cargo graph without changing the kit's manifest.
The first real run found gallery -> slint/default -> system-tray. Keep the
gallery's Slint defaults disabled and preserve its allowed backend, renderers,
accessibility and compatibility through an explicit feature list. The live
workspace graph is the regression guard for default-feature leakage.
Commit Cargo's regenerated lockfile with a feature removal and verify with
`--locked` so dependency pruning cannot turn committed-tree evidence dirty.

Extend `tools/forbidden-features.toml` with package names and feature arrays.
Aliases resolve to their package names; optional `alias?/feature` forwarding
is checked too. Add a negative CLI fixture for each new declaration form.
Run `python tools/feature_check.py --selftest` locally (Python 3.11+ and Cargo).
Exit 0 means clean, 1 means forbidden features, 2 means unreadable inputs or
a failed Cargo resolution. Never treat a resolution error as a pass.

Defect class: consumers retain local Slint definitions or silently edit a
vendored release. Mechanism: imports do not prevent parallel definitions,
and a locally regenerated hash manifest can disguise modified vendor files.
Countermeasure: `python tools/shadow_check.py <consumer> --kit <kit-checkout>`
detects component definitions, including private and multiline definitions,
of the six chrome/navigation names in `SHADOW_NAMES`, while ignoring comments,
strings and pure re-exports. Extend that set from `ui/index.slint` exports and
add a CLI fixture; the selftest asserts every guarded name is still exported.

Vendor trees are discovered by KIT-VERSION, upstream-files.sha256, or a
`cino-ui/ui/index.slint` tree. Each tree requires its pin and manifest. Verify
the pin's version and manifest hash, require the complete pinned `ui/` plus
`src/windows.rs` snapshot, and compare each file and manifest entry with git
blobs from the claimed commit. Rehashing local edits cannot make them clean.
Missing files, extra files and mismatched release bytes fail. The canonical
checkout must contain the pinned commit; fetch it before checking old vendors.
Vendor definitions are exempt from shadow matching only because their entire
snapshot is checked. Errors are accumulated alongside other findings.

Text checks normalize Windows checkout CRLF to LF; binary hashes stay raw.
Skip generated/cache directories and `.claude` nested worktrees, which are
separate checkouts. Exit 0 means clean, 1 means shadows/drift, 2 means invalid
configuration or an unavailable pin. Run `python tools/shadow_check.py
--selftest`; CI proves clean=0, every guarded shadow=1, edited vendor=1,
forged manifest/pin=1, extra file=1, and missing pin=2 with temporary git trees.
Real consumer findings are evidence only; removal belongs to a later package.
