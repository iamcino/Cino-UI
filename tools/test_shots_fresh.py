"""Local negative fixtures: exercise the actual freshness CLI, never hosted red."""
import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import zlib

from shot_metadata import provenance, write_sidecar


CLI = Path(__file__).with_name('shots_fresh.py')


class FreshnessCLI(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.repo = Path(self.temp.name)
        self.git('init', '-q')
        self.git('config', 'user.name', 'Cino')
        self.git('config', 'user.email', 'duongtheson@proton.me')
        (self.repo / 'ui').mkdir()
        (self.repo / 'ui/theme.slint').write_text('// original\n')
        (self.repo / 'Cargo.toml').write_text('[package]\nname = "fixture"\nversion = "0.3.2"\n')
        self.commit('base')
        self.base = self.git('rev-parse', 'HEAD')
        self.shots = self.repo / 'docs/screenshots'
        self.shots.mkdir(parents=True)
        self.png = self.shots / 'gallery.png'
        def chunk(kind, data):
            return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))
        self.png.write_bytes(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', 1, 1, 8, 2, 0, 0, 0))
                             + chunk(b'IDAT', zlib.compress(b'\0\0\0\0')) + chunk(b'IEND', b''))
        self.sidecar = write_sidecar(self.png, dict(capture='os', radius_dip=8,
            backdrop_rgb=[12, 34, 56], dpi=96, image_width=1, image_height=1),
            dict(commit=self.base, kit_version='0.3.2'))

    def git(self, *args):
        result = subprocess.run(['git', '-C', str(self.repo), *args], capture_output=True, check=True)
        return result.stdout.decode('utf-8').strip()

    def commit(self, message):
        self.git('add', '-A')
        self.git('commit', '-qm', message)

    def run_gate(self, expected, *args, contains=''):
        result = subprocess.run([sys.executable, str(CLI), '--repo', str(self.repo), *args], capture_output=True, text=True)
        self.assertEqual(result.returncode, expected, result.stdout + result.stderr)
        self.assertIn(contains, result.stdout + result.stderr)

    def edit_meta(self, **changes):
        meta = json.loads(self.sidecar.read_text())
        meta.update(changes)
        self.sidecar.write_text(json.dumps(meta))

    def test_fresh_and_docs_only_commit(self):
        self.run_gate(0)
        (self.repo / 'README.md').write_text('docs only\n')
        self.commit('docs only')
        self.run_gate(0)

    def test_g1_missing_sidecar(self):
        self.sidecar.unlink()
        self.run_gate(1, contains='missing sidecar')

    def test_g2_changed_ui(self):
        (self.repo / 'ui/theme.slint').write_text('// changed\n')
        self.commit('UI changed')
        self.run_gate(1, contains='UI differs')

    def test_printwindow_capture_accepted(self):
        self.edit_meta(capture='os-printwindow')
        self.run_gate(0)

    def test_g3_version_mismatch(self):
        self.edit_meta(kit_version='0.0.0')
        self.run_gate(1, contains='!= pin')

    def test_explicit_pin(self):
        pin = self.repo / 'KIT-VERSION'
        pin.write_bytes(f'kit-version: 9.9.9\ncommit: {self.base}\nmanifest-sha256: {"0" * 64}\nslint: 1.19.1\nedition: 1.18\n'.encode())
        self.run_gate(1, '--pin', str(pin), contains='!= pin')

    def test_changed_png(self):
        self.png.write_bytes(self.png.read_bytes() + b'changed')
        self.run_gate(1, contains='PNG hash')

    def test_bad_metadata(self):
        for change in (dict(commit='0' * 40), dict(capture='snapshot'), dict(dpi=0),
                       dict(radius_dip=None), dict(backdrop_rgb=[-1, 0, 0]),
                       dict(timestamp='2026-01-01T00:00:00'), dict(image_width=2)):
            with self.subTest(change=change):
                original = self.sidecar.read_bytes()
                self.edit_meta(**change)
                self.run_gate(1)
                self.sidecar.write_bytes(original)

    def test_malformed_and_empty(self):
        self.sidecar.write_text('{')
        self.run_gate(1)
        self.png.unlink()
        self.run_gate(1, contains='no PNG')

    def test_unknown_release(self):
        self.run_gate(1, '--release-commit', 'nonexistent')

    def test_historical_scope_is_explicit(self):
        historical = self.shots / 'archive'
        historical.mkdir()
        (historical / 'old.png').write_bytes(self.png.read_bytes())
        self.run_gate(0)
        self.run_gate(1, '--recursive', contains='missing sidecar')

    def test_app_shot_provenance_accepted(self):
        app_png = self.shots / 'yeager-dark.png'
        app_png.write_bytes(self.png.read_bytes())
        meta = json.loads(self.sidecar.read_text())
        meta['app'] = {'name': 'yeager', 'theme': 'dark',
                       'commit': 'e' * 40, 'exe_sha256': 'f' * 64}
        meta['ocr_text'] = 'Network IPv4 203.0.113.7'
        (self.shots / 'yeager-dark.png.json').write_text(json.dumps(meta))
        self.run_gate(0)

    def test_app_shot_public_ip_rejected(self):
        app_png = self.shots / 'yeager-dark.png'
        app_png.write_bytes(self.png.read_bytes())
        meta = json.loads(self.sidecar.read_text())
        meta['app'] = {'name': 'yeager', 'theme': 'dark',
                       'commit': 'e' * 40, 'exe_sha256': 'f' * 64}
        meta['ocr_text'] = 'Network IPv4 8.8.8.8'
        (self.shots / 'yeager-dark.png.json').write_text(json.dumps(meta))
        self.run_gate(1, contains='public IP')

    def test_app_shot_provenance_rejected(self):
        bad_metas = [
            {'name': 'udm', 'theme': 'dark',
             'commit': 'e' * 40, 'exe_sha256': 'f' * 64},
            {'name': 'yeager', 'theme': 'light',
             'commit': 'e' * 40, 'exe_sha256': 'f' * 64},
            {'name': 'yeager', 'theme': 'dark',
             'commit': 'short', 'exe_sha256': 'f' * 64},
            {'name': 'yeager', 'theme': 'dark',
             'commit': 'e' * 40, 'exe_sha256': 'short'},
            'not-a-dict',
        ]
        for bad in bad_metas:
            with self.subTest(bad=bad):
                app_png = self.shots / 'yeager-dark.png'
                app_png.write_bytes(self.png.read_bytes())
                meta = json.loads(self.sidecar.read_text())
                meta['app'] = bad
                (self.shots / 'yeager-dark.png.json').write_text(json.dumps(meta))
                self.run_gate(1)

    def test_capture_rejects_dirty_or_obsolete_binary(self):
        with patch('shot_metadata.ROOT', self.repo):
            self.assertEqual(provenance(self.base, '0.3.2')['commit'], self.base)
            with self.assertRaisesRegex(ValueError, 'kit version'):
                provenance(self.base, '9.9.9')
            source = self.repo / 'ui/theme.slint'
            source.write_text('// dirty\n')
            with self.assertRaisesRegex(ValueError, 'dirty'):
                provenance(self.base, '0.3.2')
            self.commit('changed capture inputs')
            with self.assertRaisesRegex(ValueError, 'differs'):
                provenance(self.base, '0.3.2')


if __name__ == '__main__':
    unittest.main(verbosity=2)
