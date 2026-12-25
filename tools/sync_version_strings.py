#!/usr/bin/env python3
import re, pathlib
root=pathlib.Path(__file__).resolve().parents[1]
ver=re.search(r'^version = "([^"]+)"',(root/'Cargo.toml').read_text(),re.M).group(1)
for name in ['README.md','README.en.md','AGENTS.md','CONTRIBUTING.md','docs/getting-started.md','docs/getting-started.en.md','docs/DESIGN.md','docs/DESIGN.en.md','docs/materials.md','docs/materials.en.md','docs/charts.md','docs/charts.en.md','docs/setup.md','docs/setup.en.md']:
    p=root/name
    if not p.exists(): continue
    s=p.read_text()
    s=re.sub(r'(current version |phiên bản hiện hành )\d+\.\d+\.\d+',r'\g<1>'+ver,s)
    s=re.sub(r'(cino-ui = \{ version = ")\d+\.\d+\.\d+(")',r'\g<1>'+ver+r'\g<2>',s)
    s=re.sub(r'(`cino-ui` `)\d+\.\d+\.\d+(` \(`v)\d+\.\d+\.\d+(`\))',r'\g<1>'+ver+r'\g<2>'+ver+r'\g<3>',s)
    p.write_text(s)
print(ver)
