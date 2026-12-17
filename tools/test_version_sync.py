import pathlib, re, unittest
root=pathlib.Path(__file__).resolve().parents[1]
def claims(text):
    return re.findall(r'(?:current version |phiên bản hiện hành |cino-ui = \{ version = ")(\d+\.\d+\.\d+)',text)
class T(unittest.TestCase):
    def test_all_claims_equal_cargo(self):
        ver=re.search(r'^version = "([^"]+)"',(root/'Cargo.toml').read_text(),re.M).group(1)
        for n in ['README.md','AGENTS.md','CONTRIBUTING.md','docs/DESIGN.md','docs/liquid-glass.md']:
            for c in claims((root/n).read_text()): self.assertEqual(c,ver,n)
    def test_stale_fails(self):
        self.assertNotEqual(claims('current version 0.0.1')[0],'0.7.1')
    def test_opacity(self): self.assertIn('glass-opacity: 0.45',(root/'ui/theme.slint').read_text())
if __name__=='__main__': unittest.main()
