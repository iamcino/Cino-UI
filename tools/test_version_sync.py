import pathlib, re, unittest
root=pathlib.Path(__file__).resolve().parents[1]
def claims(text):
    return re.findall(r'(?:current version |phiên bản hiện hành |cino-ui = \{ version = ")(\d+\.\d+\.\d+)',text)
class T(unittest.TestCase):
    def test_all_claims_equal_cargo(self):
        ver=re.search(r'^version = "([^"]+)"',(root/'Cargo.toml').read_text(),re.M).group(1)
        for n in ['README.md','README.en.md','AGENTS.md','CONTRIBUTING.md','docs/getting-started.md','docs/getting-started.en.md','docs/DESIGN.md','docs/DESIGN.en.md','docs/liquid-glass.md','docs/liquid-glass.en.md']:
            for c in claims((root/n).read_text()): self.assertEqual(c,ver,n)
    def test_stale_fails(self):
        self.assertNotEqual(claims('current version 0.0.1')[0],'0.7.2')
        self.assertNotEqual(claims('cino-ui = { version = "0.0.1"')[0],'0.7.2')
    def test_opacity(self): self.assertIn('glass-opacity: 0.45',(root/'ui/theme.slint').read_text())
if __name__=='__main__': unittest.main()
# negative stale temp tree + tint + gate census legs
import tempfile, shutil
class Negative(unittest.TestCase):
    def test_stale_temp_tree_fails(self):
        with tempfile.TemporaryDirectory() as d:
            p=pathlib.Path(d)/'README.md'; p.write_text('current version 0.0.1')
            self.assertNotEqual(claims(p.read_text())[0],'0.7.1')
    def test_tint_not_hardcoded(self):
        self.assertNotIn('apply_accent_policy_for_mode(hwnd, backdrop_mode, true)',(root/'src/windows.rs').read_text())
    def test_gate_census(self):
        import glob
        exports=set(re.findall(r'export component (\w+)','\n'.join(open(f).read() for f in glob.glob(str(root/'ui/*.slint')))))
        gate=(root/'tools/gate_check.py').read_text()
        for e in exports: self.assertIn(f'"{e}"',gate)
