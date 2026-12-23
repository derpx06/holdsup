#!/usr/bin/env python3
"""Plants bugs in a copy of holdsup's core, and lists the ones that its tests don't notice: mutants.py [COUNT] [SEED]

Look at each survivor. Some are harmless, such as a fact that only helps the solver. The others show a test that is missing.
"""

import os
import random
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
COPY = ROOT / ".tools/scratch/mutants"
FILES = ["crates/smt/src/arith.rs", "crates/smt/src/bits.rs", "crates/smt/src/term.rs", "crates/smt/src/range.rs", "crates/engine/src/sym.rs", "crates/engine/src/check.rs", "crates/engine/src/relate.rs"]
SWAPS = [("<=", "<"), (" < ", " <= "), (">=", ">"), (" > ", " >= "), ("&&", "||"), ("||", "&&"), (" == ", " != "), (" != ", " == "), ("and(", "or("),
         ("or(", "and("), ("true", "false"), ("false", "true"), (" + ", " - "), (" - ", " + "), ("pinf", "ninf"), ("ninf", "pinf"),
         ("Verdict::Unknown", "Verdict::Proven"), ("Verdict::Bounded", "Verdict::Proven"), ("is_none", "is_some"), ("is_some", "is_none"), ("any(", "all("), ("all(", "any(")]
TESTS = [["-p", "smt"], ["-p", "engine"]]


def sites(text):
    end = text.find("#[cfg(test)]")
    for i, line in enumerate(text[: end if end > 0 else None].split("\n")):
        code = line.split("//")[0]
        if re.match(r"\s*(use|pub use|#|assert|debug_assert)", code):
            continue
        for a, b in SWAPS:
            for m in re.finditer(r"(?<![\w!])" * a[0].isalpha() + re.escape(a), code):
                yield i, m.start(), a, b


def main():
    count, seed = int((sys.argv + [16])[1]), int((sys.argv + [0, 1])[2]) if len(sys.argv) > 2 else 1
    COPY.mkdir(parents=True, exist_ok=True)
    for name in ["Cargo.toml", "Cargo.lock"]:
        shutil.copy2(ROOT / name, COPY / name)
    shutil.copytree(ROOT / "crates", COPY / "crates", dirs_exist_ok=True)
    (COPY / ".tools").mkdir(exist_ok=True)
    if not (COPY / ".tools/bin").exists():
        (COPY / ".tools/bin").symlink_to(ROOT / ".tools/bin")
    env = os.environ | {"CARGO_BUILD_JOBS": "2"}
    env.pop("CARGO_TARGET_DIR", None)
    run = lambda *a: subprocess.run(["timeout", "240", "cargo", *a], cwd=COPY, env=env, capture_output=True, text=True)
    for t in TESTS:
        if (r := run("test", "--release", *t)).returncode:
            sys.exit("the tests fail without a bug:\n" + r.stdout[-3000:] + r.stderr[-1500:])
    all_sites = [(f, *s) for f in FILES for s in sites((ROOT / f).read_text())]
    seen = {"noticed": 0, "does not compile": 0, "survived": 0}
    for f, i, at, a, b in random.Random(seed).sample(all_sites, count):
        lines = (ROOT / f).read_text().split("\n")
        lines[i] = lines[i][:at] + b + lines[i][at + len(a):]
        (COPY / f).write_text("\n".join(lines))
        if run("build", "--release", "-p", "engine").returncode:
            what = "does not compile"
        else:
            what = "noticed" if any(run("test", "--release", *t).returncode for t in TESTS) else "survived"
        seen[what] += 1
        if what != "does not compile":
            print(f"{what:9} {f}:{i + 1} `{a.strip()}` -> `{b.strip()}`  {lines[i].strip()[:150]}", flush=True)
        shutil.copy2(ROOT / f, COPY / f)
        os.utime(COPY / f)
    print(seen)


main()
