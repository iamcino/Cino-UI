"""Screenshot provenance shared by OS capture, snapshot capture and freshness CI."""
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import subprocess


ROOT = Path(__file__).resolve().parents[1]
# All inputs that can change a rendered gallery or its capture semantics.
UI_PATHS = ('ui', 'src', 'examples/gallery', 'Cargo.toml', 'Cargo.lock',
            'tools/kit_shots.py', 'tools/os_capture.py', 'tools/shot_metadata.py',
            'tools/win32_helpers.py')


def git(repo, *args):
    result = subprocess.run(['git', '-C', str(repo), *args], capture_output=True)
    if result.returncode:
        raise ValueError(result.stderr.decode('utf-8', errors='replace').strip())
    return result.stdout.decode('utf-8').strip()


def package_version(repo, revision=None):
    text = git(repo, 'show', f'{revision}:Cargo.toml') if revision else (Path(repo) / 'Cargo.toml').read_text(encoding='utf-8')
    package = text.split('[package]', 1)[1].split('\n[', 1)[0]
    match = re.search(r'^version\s*=\s*"([^"]+)"', package, re.M)
    if not match:
        raise ValueError('root package version missing')
    return match[1]


def provenance(commit=None, kit_version=None):
    head = git(ROOT, 'rev-parse', 'HEAD')
    commit = commit or head
    if not re.fullmatch(r'[0-9a-f]{40}', commit):
        raise ValueError('capture commit must be a full SHA')
    # Refuse dirty or obsolete capture inputs, including untracked source files.
    if git(ROOT, 'status', '--porcelain', '--', *UI_PATHS):
        raise ValueError('capture inputs are dirty; commit them before capturing')
    if git(ROOT, 'diff', '--name-only', commit, head, '--', *UI_PATHS):
        raise ValueError('gallery binary/capture source differs from capture commit; rebuild')
    version = package_version(ROOT, commit)
    if kit_version is not None and kit_version != version:
        raise ValueError('gallery binary kit version differs from capture source; rebuild')
    return dict(commit=commit, kit_version=version)


def write_sidecar(out, meta, source):
    out = Path(out)
    body = dict(meta, **source, timestamp=datetime.now(timezone.utc).isoformat(),
                png_sha256=hashlib.sha256(out.read_bytes()).hexdigest())
    # Keep the existing foo.png.json convention, including non-.png output names.
    path = Path(str(out) + '.json')
    path.write_text(json.dumps(body, indent=2, allow_nan=False) + '\n', encoding='utf-8')
    return path


if __name__ == '__main__':
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', required=True)
    parser.add_argument('--commit', required=True)
    parser.add_argument('--kit-version', required=True)
    parser.add_argument('--width', type=int, required=True)
    parser.add_argument('--height', type=int, required=True)
    parser.add_argument('--scale', type=float, required=True)
    args = parser.parse_args()
    source = provenance(args.commit, args.kit_version)
    write_sidecar(args.out, dict(capture='snapshot', radius_dip=8,
                  backdrop_rgb=None, dpi=96 * args.scale, scale=args.scale,
                  margin=0, physical_width=args.width, physical_height=args.height,
                  image_width=args.width, image_height=args.height), source)
