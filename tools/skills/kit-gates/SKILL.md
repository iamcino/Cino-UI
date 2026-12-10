---
name: kit-gates
description: Maintain fail-closed kit tool CI and vendor drift checks.
version: 1
---

# Kit gate regression discipline

Defect classes fixed by P1-KIT-GATES-CI (2026-12-10):

- Unexecuted selftests: tests existed but neither host ran them. Keep all five
  tool selftests in dedicated GitHub and GitLab jobs. Each native failure must
  terminate its job before a later successful command can mask the exit code.
  Validate failure propagation by breaking a selftest only in a local fixture
  or the GitLab lane; never push an intentional failure to GitHub.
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
