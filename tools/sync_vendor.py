# -*- coding: utf-8 -*-
"""Copy cino-ui between the canonical tree and a vendor tree.

One direction at a time. A direction that would clobber the other side's
edits exits 1 and writes nothing. --promote is vendor to canonical and
refuses BOTH_CHANGED (delta D-1). --tag restores exact git bytes.

  python tools/sync_vendor.py --selftest
"""
from __future__ import annotations

import hashlib
import os
import subprocess
import sys
import tempfile
from pathlib import Path

import drift_check

BASE_SNAPSHOT = [
    "ui/appearance.slint",
    "ui/chrome.slint",
    "ui/dialogs.slint",
    "ui/icons.slint",
    "ui/index.slint",
    "ui/lang.slint",
    "ui/focus.slint",
    "ui/logo.slint",
    "ui/motion.slint",
    "ui/navigation.slint",
    "ui/theme.slint",
    "ui/widgets.slint",
    "ui/fonts/Inter-Regular.ttf",
    "ui/fonts/Inter-Medium.ttf",
    "ui/fonts/Inter-SemiBold.ttf",
    "ui/fonts/Inter-Bold.ttf",
    "ui/fonts/OFL.txt",
    "src/windows.rs",
]


def snapshot_paths(canonical: Path) -> list:
    paths = list(BASE_SNAPSHOT)
    glyphs = canonical / "ui" / "glyphs"
    if glyphs.is_dir():
        for path in sorted(glyphs.glob("*.png")):
            paths.append(path.relative_to(canonical).as_posix())
    return paths


def file_hash(path: Path):
    if not path.is_file():
        return None
    return hashlib.sha256(drift_check.bytes_for_hash(path)).hexdigest()


def raw_hash(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def load_manifest(path: Path) -> dict:
    return drift_check.parse_manifest(path.read_bytes())


def render_manifest(entries: dict) -> str:
    lines = [f"{entries[key]}  {key}" for key in entries]
    return "\n".join(lines) + "\n"


def generate_manifest(canonical: Path) -> dict:
    entries = {}
    for rel in snapshot_paths(canonical):
        digest = file_hash(canonical / rel)
        if digest is None:
            raise ValueError(f"canonical snapshot missing: {rel}")
        entries[rel] = digest
    return entries


def plan_direction(direction, canonical: Path, downstream: Path, manifest: dict):
    """Return (copies, conflicts). copies are (rel, src, dst)."""
    copies = []
    conflicts = []
    for rel in snapshot_paths(canonical):
        base = manifest.get(rel)
        up = file_hash(canonical / rel)
        down = file_hash(downstream / rel)
        if base is None:
            if down is None or down != up:
                if down is not None and down != up:
                    conflicts.append((rel, "UNTRACKED_BASELINE"))
                else:
                    src = canonical / rel
                    dst = downstream / rel
                    copies.append((rel, src, dst, "NEW"))
            continue
        cls = drift_check.classify(base, up, down)
        if cls == "IN_SYNC":
            continue
        if direction == "vendor":
            if cls == "UPSTREAM_MOVED":
                copies.append((rel, canonical / rel, downstream / rel, cls))
            else:
                conflicts.append((rel, cls))
        elif direction == "canonical":
            if cls == "DOWNSTREAM_EDITED":
                copies.append((rel, downstream / rel, canonical / rel, cls))
            else:
                conflicts.append((rel, cls))
        else:
            raise ValueError(direction)
    return copies, conflicts


def apply_copies(copies, dry_run: bool):
    if dry_run:
        return
    for _rel, src, dst, _cls in copies:
        data = src.read_bytes()
        dst.parent.mkdir(parents=True, exist_ok=True)
        dst.write_bytes(data)


def restore_tag(repo: Path, rev: str, downstream: Path, manifest: dict):
    restored = []
    for rel in manifest:
        proc = subprocess.run(
            ["git", "-C", str(repo), "show", f"{rev}:{rel}"],
            capture_output=True,
        )
        if proc.returncode != 0:
            err = proc.stderr.decode("utf-8", "replace").strip()
            raise ValueError(f"tag restore failed for {rel}: {err}")
        target = downstream / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(proc.stdout)
        restored.append(rel)
    return restored


def _arg(argv, name):
    if name not in argv:
        return None
    i = argv.index(name)
    if i + 1 >= len(argv):
        return None
    return argv[i + 1]


def run(argv) -> int:
    if "--selftest" in argv:
        return selftest()
    directions = []
    if "--to" in argv:
        directions.append(_arg(argv, "--to"))
    if "--promote" in argv:
        directions.append("canonical")
    if "--tag" in argv:
        directions.append("tag")
    if "--write-manifest" in argv:
        directions.append("manifest")
    if len(directions) != 1:
        print("config: pass exactly one of --to, --promote, --tag, --write-manifest", file=sys.stderr)
        return 2
    canonical = _arg(argv, "--canonical")
    downstream = _arg(argv, "--downstream")
    manifest_path = _arg(argv, "--manifest")
    dry = "--dry-run" in argv
    if directions[0] == "manifest":
        if not canonical or not manifest_path:
            print("config: --write-manifest needs --canonical and --manifest", file=sys.stderr)
            return 2
        try:
            entries = generate_manifest(Path(canonical))
        except ValueError as exc:
            print(f"config: {exc}", file=sys.stderr)
            return 2
        text = render_manifest(entries)
        if not dry:
            Path(manifest_path).write_bytes(text.encode("utf-8"))
        print(f"manifest {len(entries)} entries")
        return 0
    if directions[0] == "tag":
        repo = _arg(argv, "--repo")
        rev = _arg(argv, "--tag")
        if not repo or not rev or not downstream or not manifest_path:
            print("config: --tag needs --repo, --downstream, and --manifest", file=sys.stderr)
            return 2
        try:
            manifest = load_manifest(Path(manifest_path))
            restored = restore_tag(Path(repo), rev, Path(downstream), manifest)
        except ValueError as exc:
            print(f"config: {exc}", file=sys.stderr)
            return 2
        for rel in restored:
            print(f"RESTORE {rel}")
        print(f"restored {len(restored)}")
        return 0
    if directions[0] not in ("vendor", "canonical"):
        print("config: --to must be vendor or canonical", file=sys.stderr)
        return 2
    if not canonical or not downstream or not manifest_path:
        print("config: need --canonical, --downstream, and --manifest", file=sys.stderr)
        return 2
    try:
        manifest = load_manifest(Path(manifest_path))
    except ValueError as exc:
        print(f"config: {exc}", file=sys.stderr)
        return 2
    copies, conflicts = plan_direction(directions[0], Path(canonical), Path(downstream), manifest)
    for rel, cls in conflicts:
        print(f"REFUSE {cls} {rel}")
    if conflicts:
        print("refused on drift")
        return 1
    for rel, _src, _dst, cls in copies:
        print(f"{'DRY' if dry else 'COPY'} {cls} {rel}")
    apply_copies(copies, dry)
    print(f"{'dry-run' if dry else 'copied'} {len(copies)}")
    return 0


def _write(path: Path, data: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def _text(path: Path, text: str) -> None:
    _write(path, text.encode("utf-8"))


def selftest() -> int:
    failures = []

    def check(gate, cond, detail):
        if cond:
            print(f"PASS {gate}")
        else:
            failures.append(gate)
            print(f"FAIL {gate} {detail}")

    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        canonical = root / "canon"
        vendor = root / "vendor"
        manifest_path = vendor / "upstream-files.sha256"
        body = "component Demo {}\n"
        moved = "component Demo { width: 1px; }\n"
        downstream = "component Demo { height: 2px; }\n"
        rel = "ui/demo.slint"
        # A one-file snapshot: point the tool at trees whose extra base
        # files are absent by using a private manifest and a canonical
        # tree that only has demo.slint. generate_manifest requires the
        # base snapshot, so the copy tests call plan_direction with a
        # hand-built manifest and a canonical tree that also contains the
        # base files as copies of `body` when a test needs generate.
        _text(canonical / rel, body)
        _text(vendor / rel, body)
        digest = hashlib.sha256(body.encode("utf-8")).hexdigest()
        manifest = {rel: digest}

        # The real snapshot walker also requires BASE_SNAPSHOT files when
        # we call plan_direction, because snapshot_paths lists them. Seed
        # both trees with those files at `body` so they stay IN_SYNC, and
        # put them in the manifest. demo.slint is an extra path only if we
        # add it to snapshot. Tests below use ui/theme.slint as the subject
        # so it is already in BASE_SNAPSHOT.
        for item in BASE_SNAPSHOT:
            _text(canonical / item, body)
            _text(vendor / item, body)
        manifest = {item: digest for item in BASE_SNAPSHOT}
        _text(manifest_path, render_manifest(manifest))

        subject = "ui/theme.slint"
        _text(canonical / subject, moved)
        copies, conflicts = plan_direction("vendor", canonical, vendor, manifest)
        copied_names = [rel for rel, *_rest in copies]
        check("SYNC-01", conflicts == [] and subject in copied_names, (copies, conflicts))
        apply_copies(copies, False)
        check("SYNC-01", (vendor / subject).read_bytes() == moved.encode("utf-8"), "bytes")

        # Reset to a clean base, then a downstream-only edit for promote.
        _text(canonical / subject, body)
        _text(vendor / subject, downstream)
        copies, conflicts = plan_direction("canonical", canonical, vendor, manifest)
        check(
            "SYNC-02",
            conflicts == [] and any(rel == subject for rel, *_rest in copies),
            (copies, conflicts),
        )
        apply_copies(copies, False)
        check("SYNC-02", (canonical / subject).read_bytes() == downstream.encode("utf-8"), "promoted")

        code = run(["--to", "vendor", "--promote", "--canonical", str(canonical), "--downstream", str(vendor), "--manifest", str(manifest_path)])
        check("SYNC-03", code == 2, code)

        _text(canonical / subject, body)
        _text(vendor / subject, downstream)
        code = run(["--to", "vendor", "--canonical", str(canonical), "--downstream", str(vendor), "--manifest", str(manifest_path), "--dry-run"])
        check("SYNC-04", code == 1 and (vendor / subject).read_bytes() == downstream.encode("utf-8"), code)

        _text(canonical / subject, moved)
        code = run(["--write-manifest", "--canonical", str(canonical), "--manifest", str(manifest_path)])
        written = load_manifest(manifest_path)
        check(
            "SYNC-05",
            code == 0 and written.get(subject) == hashlib.sha256(moved.encode("utf-8")).hexdigest(),
            written.get(subject),
        )

        # Vendoring, then a further canonical edit, then promote must refuse.
        _text(vendor / subject, moved)
        manifest = generate_manifest(canonical)
        _text(manifest_path, render_manifest(manifest))
        further = "component Demo { width: 9px; }\n"
        _text(canonical / subject, further)
        before = (canonical / subject).read_bytes()
        code = run(["--promote", "--canonical", str(canonical), "--downstream", str(vendor), "--manifest", str(manifest_path)])
        check(
            "SYNC-06",
            code == 1 and (canonical / subject).read_bytes() == before and (vendor / subject).read_bytes() == moved.encode("utf-8"),
            code,
        )

        # --tag restores exact bytes, including a CR that a text checkout might touch.
        both_manifest = dict(manifest)
        both_manifest[subject] = digest
        _text(canonical / subject, "left\n")
        _text(vendor / subject, "right\n")
        canon_before = (canonical / subject).read_bytes()
        vendor_before = (vendor / subject).read_bytes()
        copies, conflicts = plan_direction("canonical", canonical, vendor, both_manifest)
        refused = any(cls == "BOTH_CHANGED" and rel == subject for rel, cls in conflicts)
        apply_copies(copies, False)
        check(
            "SYNC-06",
            refused and copies == [] and (canonical / subject).read_bytes() == canon_before and (vendor / subject).read_bytes() == vendor_before,
            (copies, conflicts),
        )

        repo = root / "repo"
        repo.mkdir()
        env = os.environ.copy()
        env["GIT_AUTHOR_NAME"] = "Cino"
        env["GIT_AUTHOR_EMAIL"] = "duongtheson@proton.me"
        env["GIT_COMMITTER_NAME"] = "Cino"
        env["GIT_COMMITTER_EMAIL"] = "duongtheson@proton.me"
        subprocess.run(["git", "-C", str(repo), "init", "-b", "main"], check=True, capture_output=True, env=env)
        blob = b"exact-bytes\r\nkeep\n"
        _write(repo / ".gitattributes", b"* -text\n")
        _write(repo / subject, blob)
        subprocess.run(["git", "-C", str(repo), "add", ".gitattributes", subject], check=True, capture_output=True, env=env)
        subprocess.run(
            ["git", "-C", str(repo), "commit", "-m", "tag fixture"],
            check=True,
            capture_output=True,
            env=env,
        )
        subprocess.run(["git", "-C", str(repo), "tag", "fixture-tag"], check=True, capture_output=True, env=env)
        _text(vendor / subject, "mutated\n")
        tag_manifest = {subject: raw_hash(blob)}
        # restore_tag uses git show, which returns the blob, not the hash-normalized text.
        # The manifest for tag mode is the path list. Put the real blob hash so the
        # file we restore is the subject. Other snapshot files are not in this map.
        tag_manifest_path = root / "tag-manifest.txt"
        _text(tag_manifest_path, render_manifest(tag_manifest))
        code = run(["--tag", "fixture-tag", "--repo", str(repo), "--downstream", str(vendor), "--manifest", str(tag_manifest_path)])
        check("SYNC-TAG", code == 0 and (vendor / subject).read_bytes() == blob, (vendor / subject).read_bytes())

    if failures:
        print("selftest failed: " + ", ".join(failures))
        return 1
    print("selftest passed")
    return 0


def main(argv=None) -> int:
    return run(list(sys.argv[1:] if argv is None else argv))


if __name__ == "__main__":
    sys.exit(main())
