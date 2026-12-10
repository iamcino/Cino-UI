---
name: kit-gates
description: Maintain fail-closed kit tool CI and vendor drift checks.
version: 2
---

# Kit gate regression discipline

Defect classes fixed by P1-KIT-GATES-CI (2026-12-10):

- Unexecuted selftests: tests existed but neither host ran them. Keep all five
  tool selftests in the dedicated primary-host GitHub job. Each native failure must
  terminate its job before a later successful command can mask the exit code.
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

Run all five selftests from the committed tree before pushing. Bind local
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
