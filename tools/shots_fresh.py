"""Fail closed on missing, stale or mismatched gallery screenshot provenance.

Default scope is docs/screenshots/*.png. Historical probe subdirectories are
archival evidence, not the current gallery. Use --recursive to include them.
The canonical kit pin is Cargo.toml at --release-commit; consumers may supply
their own five-field KIT-VERSION via --pin.
"""
import argparse
from datetime import datetime
import hashlib
import json
import math
from pathlib import Path
import re
import struct
import sys

from ip_guard import check_shot_ips
from kit_version import parse as parse_pin
from shot_metadata import ROOT, UI_PATHS, git, package_version


def check_app_provenance(png, meta):
    """Additive provenance for real-application shots (Yeager, UDM).

    Gallery sidecars carry no 'app' key and skip this entirely. An app
    shot must record the exact application build it was captured from;
    every field is required and format-checked, same strength as the
    kit commit pin above. The filename convention is <app>-<theme>.png
    and the recorded theme must match it.
    """
    app = meta.get('app')
    if app is None:
        return
    if not isinstance(app, dict):
        raise ValueError('invalid app provenance block')
    stem = png.stem
    if '-' not in stem:
        raise ValueError('app shot filename must be <app>-<theme>.png')
    prefix, theme = stem.rsplit('-', 1)
    if theme not in ('dark', 'light'):
        raise ValueError('app shot filename must end in -dark or -light')
    if app.get('name') != prefix:
        raise ValueError('app name does not match filename')
    if app.get('theme') != theme:
        raise ValueError('app theme does not match filename')
    app_commit = app.get('commit')
    if not isinstance(app_commit, str) or not re.fullmatch(r'[0-9a-f]{40}', app_commit):
        raise ValueError('missing/invalid app commit')
    exe_sha = app.get('exe_sha256')
    if not isinstance(exe_sha, str) or not re.fullmatch(r'[0-9a-f]{64}', exe_sha):
        raise ValueError('missing/invalid app exe_sha256')


def check_shot(repo, png, release, version):
    sidecar = Path(str(png) + '.json')
    if not sidecar.is_file():
        raise ValueError('missing sidecar ' + str(sidecar))
    meta = json.loads(sidecar.read_text(encoding='utf-8'))
    if not isinstance(meta, dict):
        raise ValueError('sidecar must be an object')
    commit = meta.get('commit')
    if not isinstance(commit, str) or not re.fullmatch(r'[0-9a-f]{40}', commit):
        raise ValueError('missing/invalid commit')
    git(repo, 'cat-file', '-e', commit + '^{commit}')
    check_app_provenance(png, meta)
    check_shot_ips(png, meta)
    diff = git(repo, 'diff', '--name-only', commit, release, '--', *UI_PATHS)
    if diff:
        raise ValueError('UI differs from release commit: ' + ', '.join(diff.splitlines()))
    if meta.get('kit_version') != version:
        raise ValueError(f'kit_version {meta.get("kit_version")!r} != pin {version!r}')
    if meta.get('capture') not in ('os', 'os-printwindow'):
        raise ValueError('capture must be os or os-printwindow for release gallery evidence')
    for key in ('radius_dip', 'dpi'):
        value = meta.get(key)
        if type(value) not in (int, float) or not math.isfinite(value) or value <= 0:
            raise ValueError('missing/invalid ' + key)
    rgb = meta.get('backdrop_rgb')
    if not isinstance(rgb, list) or len(rgb) != 3 or any(type(x) is not int or not 0 <= x <= 255 for x in rgb):
        raise ValueError('missing/invalid backdrop_rgb')
    stamp = meta.get('timestamp')
    if not isinstance(stamp, str) or datetime.fromisoformat(stamp).utcoffset() is None:
        raise ValueError('missing/invalid timezone-aware timestamp')
    data = png.read_bytes()
    if len(data) < 24 or data[:8] != b'\x89PNG\r\n\x1a\n' or data[12:16] != b'IHDR':
        raise ValueError('invalid PNG header')
    width, height = struct.unpack('>II', data[16:24])
    if not width or not height or (meta.get('image_width'), meta.get('image_height')) != (width, height):
        raise ValueError('PNG dimensions do not match sidecar')
    if meta.get('png_sha256') != hashlib.sha256(data).hexdigest():
        raise ValueError('PNG hash does not match sidecar')


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', type=Path, default=ROOT)
    parser.add_argument('--shots-dir', type=Path, default=Path('docs/screenshots'))
    parser.add_argument('--release-commit', default='HEAD')
    parser.add_argument('--pin', type=Path)
    parser.add_argument('--recursive', action='store_true')
    args = parser.parse_args(argv)
    try:
        release = git(args.repo, 'rev-parse', '--verify', args.release_commit + '^{commit}')
        version = (parse_pin(args.pin.read_bytes().decode('utf-8'))['kit-version']
                   if args.pin else package_version(args.repo, release))
        directory = args.shots_dir if args.shots_dir.is_absolute() else args.repo / args.shots_dir
        shots = sorted(directory.rglob('*.png') if args.recursive else directory.glob('*.png'))
        if not shots:
            raise ValueError('no PNG screenshots found in ' + str(directory))
        failures = []
        for png in shots:
            try:
                check_shot(args.repo, png, release, version)
            except (ValueError, OSError, KeyError, TypeError) as exc:
                failures.append(f'{png}: {exc}')
        for failure in failures:
            print('FAIL ' + failure, file=sys.stderr)
        if failures:
            return 1
        print(f'PASS shots_fresh {len(shots)} PNGs release={release} kit_version={version}')
        return 0
    except (ValueError, OSError, IndexError, KeyError, TypeError) as exc:
        print('FAIL shots_fresh: ' + str(exc), file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
