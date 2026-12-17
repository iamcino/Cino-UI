#!/usr/bin/env python3
import re, pathlib
root=pathlib.Path(__file__).resolve().parents[1]
ver=re.search(r'^version = "([^"]+)"',(root/'Cargo.toml').read_text(),re.M).group(1)
for name in ['README.md','AGENTS.md','CONTRIBUTING.md','docs/DESIGN.md','docs/liquid-glass.md']:
    p=root/name
    if not p.exists(): continue
    s=p.read_text()
    s=re.sub(r'(current version |phiên bản hiện hành )\d+\.\d+\.\d+',r'\g<1>'+ver,s)
    s=re.sub(r'(cino-ui = \{ version = ")\d+\.\d+\.\d+(")',r'\g<1>'+ver+r'\g<2>',s)
    p.write_text(s)
print(ver)
