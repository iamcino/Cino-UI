# CLAUDE.md

Claude Code entry for cino-ui. Claude is an Orchestra code agent. The shared source for every house seat is [AGENTS.md](AGENTS.md). Read that file and follow it. This file only adds the Claude Code entry points.

## Read first

1. [AGENTS.md](AGENTS.md) - repo map, commands, sync and drift, merge authority, checkpoints.
2. [CONTRIBUTING.md](CONTRIBUTING.md) - two-way loop and generalization.
3. [README.md](README.md) - what the project is, on both hosts.

## Same facts

- Private GitHub origin `https://github.com/iamcino/Cino-UI.git` and private GitLab mirror `https://gitlab.com/cino-group/cino-ui.git`. Push every commit to `origin` and `gitlab`.
- Default branch `main`. Merges are the owner's decision. Do not merge your own branch.
- Import surface `@cino-ui` is `ui/index.slint`. `library_paths()` in `src/lib.rs` is the build.rs map.
- No Cargo dependency for consumer apps yet (decision D2). Vendor-sync, hash gate, regen-at-merge.
- Slint 1.19.1, `compat-1-2` retained, edition 1.18 by default.
- License: PolyForm Noncommercial 1.0.0, Copyright (c) 2026 Cino. Plain terms in [NOTICE.md](NOTICE.md). Do not edit the PolyForm text in [LICENSE](LICENSE).
- Plain hyphen, not an em dash, in docs and UI text. Vietnamese UI strings go through `Lang.t` with an English pair.
- New component: gallery cell. Rust logic: characterization test.

## Claude Code

- Start from this file, then work from AGENTS.md. Do not keep a second, divergent map here.
- Do not commit `target/`.
- Do not override the repo-local git author.
- On a docs-only task, do not edit `.slint` or Rust sources.
- Checkpoint and heartbeat rules are in AGENTS.md under "Checkpoint discipline".
