#!/usr/bin/env python3
"""Prints the licence texts of all Rust libraries that are part of the program for a target: licenses.py RUST_TARGET

Most of them ask that their text goes along with every copy.
"""

import json, subprocess, sys
from pathlib import Path

# Windows would write its own encoding, which lacks letters of some names.
sys.stdout.reconfigure(encoding="utf-8", newline="\n")
run = subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", sys.argv[1]], check=True, stdout=subprocess.PIPE)
data = json.loads(run.stdout)
packages = {p["id"]: p for p in data["packages"]}
needs = {n["id"]: [d["pkg"] for d in n["deps"] if any(k["kind"] is None for k in d["dep_kinds"])] for n in data["resolve"]["nodes"]}
found, todo = set(), [i for i, p in packages.items() if p["name"] == "cli"]
while todo:
    i = todo.pop()
    if i not in found:
        found.add(i)
        todo += needs[i]

seen = {}
for p in sorted((packages[i] for i in found), key=lambda p: p["name"]):
    if not p["source"]:
        continue
    folder = Path(p["manifest_path"]).parent
    files = [f for f in sorted(folder.iterdir()) if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "UNLICENSE", "NOTICE", "COPYRIGHT"))]
    if not files:
        sys.exit(f"{p['name']} {p['version']} has no licence text in {folder}. Look for it and decide by hand")
    print(f"{p['name']} {p['version']}, {p['license']}")
    for f in files:
        seen.setdefault(f.read_text(encoding="utf-8").strip(), []).append(f"{p['name']} {f.name}")
for text, names in seen.items():
    print(f"\n{'=' * 80}\n{', '.join(names)}\n{'=' * 80}\n\n{text}")
