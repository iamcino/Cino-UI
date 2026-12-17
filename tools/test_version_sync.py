import pathlib, re, unittest
root=pathlib.Path(__file__).resolve().parents[1]
class T(unittest.TestCase):
    def test_docs_match_cargo(self):
        ver=re.search(r'^version = "([^"]+)"',(root/'Cargo.toml').read_text(),re.M).group(1)
        for n in ['README.md','AGENTS.md','CONTRIBUTING.md']:
            self.assertNotIn('current version 0.7.0',(root/n).read_text())
            self.assertIn(ver,(root/n).read_text())
    def test_opacity_default(self):
        self.assertIn('glass-opacity: 0.45',(root/'ui/theme.slint').read_text())
if __name__=='__main__': unittest.main()
