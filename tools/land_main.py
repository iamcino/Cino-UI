#!/usr/bin/env python3
"""Push main to every host, author guard first.

For each host the range it is missing goes through
tools/assert_main_authors.py --strict-identity before the push. A host
without a main yet is judged from the anchor, as a first push is in CI.

Usage: land_main.py [--dry-run]
Remotes come from the environment, so no address is written here:
CINO_UI_GITHUB_REMOTE (default origin), CINO_UI_GITLAB_REMOTE and
CINO_UI_GITEA_REMOTE, each a remote name or a URL. A host that is not set
is named and skipped.

Exit codes: 0 done, 1 the guard or a push refused, 2 usage or git error.
"""
import os
import subprocess
import sys

GUARD = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                     "assert_main_authors.py")
HOSTS = (
    ("GitHub", "CINO_UI_GITHUB_REMOTE", "origin"),
    ("GitLab", "CINO_UI_GITLAB_REMOTE", None),
    ("Gitea", "CINO_UI_GITEA_REMOTE", None),
)


def git(*args):
    proc = subprocess.run(["git", *args], capture_output=True)
    return (proc.returncode,
            proc.stdout.decode("utf-8", errors="replace").strip(),
            proc.stderr.decode("utf-8", errors="replace").strip())


def land(name, remote, head, dry):
    code, out, err = git("ls-remote", remote, "refs/heads/main")
    if code != 0:
        print(f"{name}: cannot read main: {err}", file=sys.stderr)
        return 2
    tip = out.split()[0] if out else ""
    if tip == head:
        print(f"{name}: already at {head[:7]}")
        return 0
    guard = subprocess.run([sys.executable, GUARD, "--strict-identity",
                            f"{tip}..{head}" if tip else head])
    if guard.returncode != 0:
        print(f"{name}: author guard stopped the push", file=sys.stderr)
        return guard.returncode
    if dry:
        print(f"{name}: would push {tip[:7] or 'nothing'} to {head[:7]}")
        return 0
    code, _, err = git("push", remote, f"{head}:refs/heads/main")
    if code != 0:
        print(f"{name}: push refused: {err}", file=sys.stderr)
        return 1
    print(f"{name}: main is {head[:7]}")
    return 0


def main(argv):
    if argv[1:] not in ([], ["--dry-run"]):
        print("usage: land_main.py [--dry-run]", file=sys.stderr)
        return 2
    code, head, err = git("rev-parse", "HEAD")
    if code != 0:
        print(err, file=sys.stderr)
        return 2
    for name, variable, default in HOSTS:
        remote = os.environ.get(variable) or default
        if not remote:
            print(f"{name}: skipped, {variable} is not set")
            continue
        code = land(name, remote, head, len(argv) == 2)
        if code != 0:
            return code
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
