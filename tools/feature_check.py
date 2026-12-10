"""Reject forbidden dependency features in manifests and resolved Cargo edges.

Python 3.11+. Exit 0 clean, 1 forbidden feature, 2 configuration/tool failure.
"""
from __future__ import annotations

import argparse
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib

SKIP = {".git", ".claude", "target", "node_modules", ".venv", "__pycache__"}


def files(root):
    for directory, dirs, names in os.walk(root, followlinks=False):
        dirs[:] = sorted(d for d in dirs if d not in SKIP)
        for name in sorted(names):
            yield Path(directory) / name


def dependency_tables(doc):
    for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
        yield doc.get(kind, {})
    for target in doc.get("target", {}).values():
        yield from dependency_tables(target)


def manifest_findings(root, forbidden):
    manifests = [p for p in files(root) if p.name == "Cargo.toml"]
    if not (root / "Cargo.toml").is_file():
        raise ValueError("root Cargo.toml missing")
    workspace = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8")).get("workspace", {}).get("dependencies", {})
    findings = []
    for path in manifests:
        doc = tomllib.loads(path.read_text(encoding="utf-8"))
        tables = list(dependency_tables(doc)) + [doc.get("workspace", {}).get("dependencies", {})]
        aliases = {}
        for table in tables:
            for alias, dep in table.items():
                dep = dep if isinstance(dep, dict) else {}
                inherited = workspace.get(alias, {}) if dep.get("workspace") else {}
                inherited = inherited if isinstance(inherited, dict) else {}
                package = dep.get("package", inherited.get("package", alias))
                aliases[alias] = package
                for feature in dep.get("features", []):
                    if feature in forbidden.get(package, []):
                        findings.append(f"{path}: {alias} ({package}) feature {feature}")
        for feature, edges in doc.get("features", {}).items():
            for edge in edges:
                if "/" in edge:
                    alias, enabled = edge.split("/", 1)
                    package = aliases.get(alias.rstrip("?"), alias.rstrip("?"))
                    if enabled in forbidden.get(package, []):
                        findings.append(f"{path}: feature {feature} enables {package}/{enabled}")
    return findings


def tree_findings(output, forbidden):
    return [f"cargo tree: {package}/{feature}" for package, feature in
            re.findall(r'\b([\w-]+) feature "([^"\n]+)"', output)
            if feature in forbidden.get(package, [])]


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--selftest", action="store_true")
    args = parser.parse_args(argv)
    if args.selftest:
        import unittest
        suite = unittest.defaultTestLoader.discover(str(Path(__file__).parent), "test_feature_check.py")
        return 0 if unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful() else 1
    try:
        forbidden = tomllib.loads(Path(__file__).with_name("forbidden-features.toml").read_text(encoding="utf-8"))["forbidden"]
        if not forbidden or any(not isinstance(v, list) or not v or any(not isinstance(f, str) or not f for f in v) for v in forbidden.values()):
            raise ValueError("forbidden list must contain nonempty feature arrays")
        findings = manifest_findings(args.root, forbidden)
        if not findings:
            result = subprocess.run(["cargo", "tree", "--manifest-path", str(args.root.resolve() / "Cargo.toml"),
                                     "--locked", "--workspace", "--all-features", "--target", "all", "-e", "features", "--prefix", "none"],
                                    capture_output=True)
            if result.returncode:
                raise ValueError("cargo tree failed: " + result.stderr.decode("utf-8", errors="replace"))
            output = result.stdout.decode("utf-8")
            if not output.strip():
                raise ValueError("cargo tree returned no feature graph")
            findings += tree_findings(output, forbidden)
        for finding in sorted(set(findings)):
            print("FORBIDDEN " + finding)
        if not findings:
            print("PASS forbidden-feature gate (manifests + all-feature/all-target workspace graph)")
        return 1 if findings else 0
    except (OSError, ValueError, KeyError) as exc:
        print(f"ERROR {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
