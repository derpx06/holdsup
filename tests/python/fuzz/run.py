"""`run.py [PAIRS] [SEED]` compares random Python functions with holdsup's model of them, until PAIRS inputs have been run.

A difference is a bug in holdsup. Its program is kept, and the exit code is 1.
Without SEED, every run makes other programs. The same ones again would find nothing new. No seed is better than another: Python hashes it.
"""

import json
import os
import random
import re
import shutil
import subprocess
import sys
import tempfile
import time
import warnings
from collections import Counter
from pathlib import Path

# Such as `1 is None`, which the programs are full of.
warnings.simplefilter("ignore", SyntaxWarning)
HERE = Path(__file__).resolve().parent
# What the generators are meant to make, as it looks in the functions, with `;;` in between. A generator that lost one of these finds nothing wrong with it either.
KINDS = {
    "generate.py": r"""^if ;;^elif ;;^else:;;^for .* in range\(;;^for .* in enumerate;;^for .* in zip;;^for .* in reversed;;^for .*groupby;;^for .* in COSTS\.items;;^while
^break$;;^continue$;;^return ;;^raise \w+\(;;^raise KeyError$;;from None$;;^assert .*, ;;^match ;;^case _:;;^case .* if ;;^case 1 \| ;;^case "a";;^case None;;^case 0\.5;;^pass$
^def \w+\(;;^\w+ = lambda;;^\w+ = \w+\.append$;;^\w+\.append\(;;^\w+\.extend\(;;^\w+\.sort\(;;^\w+\.sort\(key;;^\w+\.reverse\(;;^\w+\[.*\] = ;;^\w+\[.*\] \+= 
^\w+ \+= ;;^\w+ //= ;;^\w+ <<= ;;^\w+ &= ;;^\w+ = \w+ = ;;^\w+, \w+ = \w+, \w+$;;^\w+ = (it)?er\(;;^if .*\(\w+ := ;;^while \(\w+ := ;;^if not \(\w+ :=
 // ;; % ;; / ;; \*\* ;; << ;; >> ;; & ;; \| ;; \^ ;;\(~;;\babs\(;;\bdivmod\(;;\bround\(.*, 2\);;\bround\(;;\bint\(;;\bfloat\(;;\bbool\(;;\bpow\(.*, .*, ;;\.bit_length;;\bmin\(;;\bmax\(
\bsum\(;;\blen\(;;\bany\(;;\ball\(;;\bsorted\(;;\bsorted\(.*reverse=;;\bsorted\(.*key=;;\bmap\(;;\bfilter\(;;\bnext\(;;\biter\(;;\bzip\(;;\benumerate\(;;\breversed\(;;\blist\(range;;default=
\bislice\(;;\bitertools\.groupby\(;;\bbisect\.bisect_left\(;;\bbisect_right\(;;operator\.\w+;;itemgetter\(;;attrgetter\(;;math\.floor;;math\.sqrt;;math\.copysign;;math\.isnan;;math\.nan;;float\("inf"\);;-0\.0;;1e308
\bin str\(;;\breversed\(str\(;;\blen\(str\(;;\bint\(';;key=ORDER\.get;;\{\w.*\}\[;;COSTS\[;;MIXED\.get\(;;PICKS\[;; in ODD;; in FIXED;;\.values\(\);;\.keys\(\)
 is None;; is not None;; in \(;; not in ;; == ;; != ;; and ;; or ;;\(not ;; if .* else ;; for .* if ;;isinstance\(;;\[::-1\];;\[.*:.*:-2\];;\.count\(;;\.index\(;;\(lambda \w+: .*\)\(
\bItem\(;;\bItem\(count=;;\.worth\(;;\.price;;\.note;;\bSpot\(;;\.moved\(;;\.far;;\bDuo\(;;\._replace\(;;\{"left": ;;\["right"\];;\.get\("other";;\bBox\d+\(;;\.got
\bhelper\(.*c=;;\bfirst_or\(;;\bpair\(;;\bquantify\(;;\bfirst_true\(;;\bapply\(;;\bmapped\(;;\branked\(;;\badder\(
\bNote\(.*\)\)\.size;;f'''no \{\(Note;;"no %s, %r" % ;;\.format\(\(Note;;\bstr\(\(Note;;!r:>9
 in range\(;;\blen\(range\(.*, .*, ;;\blen\(range\(;;math\.gcd\(.*, ;;math\.isqrt;;math\.prod;;, start=;;Tone\.HALF\.value;;Level\.NINE\.value;;Tone\.NAME;;STEPS\[;; in STEPS;;\btuple\(\[;;sum\(tuple\(;; if \(\w+ := .*\]
\.startswith\(;;\.endswith\(;;\.lower\(;;\.upper\(;;\.strip\(;;^\w+ = \w+\.pop\(\);;^\w+ = \w+\.pop\(0\);;^\w+\.pop\(;;^\w+\.insert\(;;^\w+ = -?\w+\.pop\(.*\) [-+*/%]
Rank\.NEXT\.value;;Count\.THREE\.value;;Word\.LONG\.value;;(max|min|sum|len)\(WHOLE\);;sorted\(WHOLE""",
    "texts.py": r"""\[::-1\];;\[-?\d*:-?\d*\];;\[\w*:\w*:3\];;\.casefold\(;;\.swapcase\(;;\.capitalize\(;;\.title\(;;\.strip\(\);;\.strip\(";;\.rstrip\(;;\.replace\(;;\.removeprefix\(;;\.removesuffix\(;;\.zfill\(;;\.ljust\(;;\.rjust\(;;\.center\(.*, "
\.join\(;;\.join\(reversed\(;;\.join\(sorted\(;;\bstr\(;;\brepr\(;;\bchr\(;;\bord\(;;\bhex\(;;\bbin\(;;\bformat\(.*, ';;f"\{.*:05d\};;f"\{.*:\*\^6\};;f"\{.*:,\};;f"\{.*:=\+6\};;!r:>4;;!s\};;\.format\(;;\.partition\(;;\.rpartition\(;;\.split\(\);;\.split\(";;\.split\(.*, 1\);;\.rsplit\(;;maxsplit=
\.find\(;;\.rfind\(;;\.index\(.*, ;;\.count\(.*, ;;\bint\(;; in LETTERS;;SIZES\[;;SIZES\.get\(;;LETTERS\[;;WORDS\[;; < ;; <= ;; not in ;;\.startswith\(\(;;\.endswith\(.*, ;;\.isdigit\(;;\.isdecimal\(;;\.isalnum\(;;\.isspace\(;;\.isupper\(;;\.isascii\(;;\bmin\(;;\bmax\(;; \* 
\\ud83d;;\\u00df;;\\U0001f600;;\\u0663;;\\u2003;;^for \w+ in .*\.split\(\):;;^for \w+ in reversed;;^for .* in enumerate;;^\w+, \*\w+ = ;;^\w+, \*\w+, \w+ = ;;^\w+ \+= ;;\bshorten\(;;\bfirst_of\(""",
    "names.py": r"""\bo\.Line\(;;\bo\.Line\(y=;;\.area;;\.add\(;;\bBox\(;;\.with_\(;;\.total\(;;\.big;;\bbase\(.*k=;;\bint2\(;;\bo\.abs\(;;\bscale\(;;\bfold\(;;\bshape\(;;\bearly\(;;GRID\[;;KINDS\[;;NEXT\.get;;\bin BY\b;;\(\((\[|Box).* if .* else .*\), .*\) in BY\b;;BY\.get\(\(\(.* if ;;FEES\[;;FEES\.get\(;; in SOME\b;;^\w+ = lambda;;^for \w+ in map\(\w+, ;;\bstepped\(;;\bscaled\(;;\(scaled\(.* \+ scaled\(
^case \w+ if ;;^case "a" \| "";;^(sum|max|min|len|abs|sorted|list|int|range|zip) = ;;lambda (sum|max|min|len|abs|sorted|list|int|range|zip)\b;; for .* for .* in ;;^def g\d\(;;^\w+\[0\], \w+\[-1\] = ;;\[\[
^\w+, \(\w+, \w+\) = ;;^\w+ \+= \w+$;;^if ;;^elif ;;^else:;;^for ;;^while ;;^break$;;^continue$;;^return ;;^match ;;^case None;;^def ;;^\w+\.append\(;;^\w+\[.*\] = ;;^\w+ \+= ;;\bmap\(lambda;;\bzip\(;;\benumerate\(;;\bnext\(\(;;\bdivmod\(;;\bany\(;;\bisinstance\(;;key=lambda;;, reverse=;;\._replace\(;;\.rows;;\.line;;\.size;; in \[;;\[::-1\];; \* \[;;operator\.xor|operator\.mul""",
    "edges.py": r"""\bmax\(p\);;\bmin\(\(x, y\)\);;\bmax\(x, y\);;default=;;\bsorted\(\[x\]\);;\bsum\(;;\bmath\.prod\(;; in \{y\};; in ODD;;\.index\(x\);;\.count\(x\);; == ;; < ;; <= ;;\bany\(;;\ball\(;;\benumerate\(p, n\);;\bzip\(;;\[n:\];;\[x\] \* n;;s \* n;;\brange\(n\)
\bround\(;;\bmath\.gcd\(;;\bint\(x\);;\bord\(x\);;\bbisect\.bisect\(;;\bitertools\.islice\(p, n\);;\bgroupby\(;;COSTS\[x\];;\.zfill\(n\);;\.ljust\(n;;\.center\(n;;\.split\(",", n\);;\.find\(x, 9\);;\.count\(x, 9\);;\.startswith\(x, 9\);;\.endswith\(\("a", x\), 9\)
\.join\(p\);;f"\{x:>3\}";;^a, b = p$;;\.insert\(n, x\);;\.sort\(\)$;;^for v in p:$;;^x \+= y$""",
}
HOLDSUP = os.environ.get("HOLDSUP", str(HERE.parents[2] / "target/release/holdsup"))


def generate(seed, here, missing):
    """Writes the programs of a seed, and gives the kinds of code that are still missing."""
    for generator in KINDS:
        new = here / "new"
        subprocess.run([sys.executable, str(HERE / generator), str(seed), "400" if generator == "edges.py" else "200", str(new)], check=True)
        files = {f.name: f.read_text() for f in new.iterdir()}
        for f, text in files.items():
            # A file that Python can't read would count as hundreds of functions that are refused.
            compile(text, str(here / f), "exec")
        # Only the functions themselves: what comes before them is always the same.
        made = "\n".join(text.partition("\ndef f0(")[2] for f, text in files.items() if not f.endswith("_proof.py"))
        missing = {(g, k) for g, k in missing if g != generator or not re.search(re.sub(r"^\^", "^ +", k), made, re.M)}
        for f in files:
            (new / f).rename(here / f)
    return missing


def compare(here, *files):
    done = subprocess.run([HOLDSUP, "compare", "--json", *files], cwd=here, capture_output=True, text=True)
    try:
        return json.loads(done.stdout)
    except ValueError:
        sys.exit(f"in {here}: {done.stderr}")


def replaced(seed, here):
    """What goes unnoticed if a file that holdsup can't read gives `RATE` another value: a proof has to name everything that it counts on."""
    text = f"import other_{seed}\nother_{seed}.RATE = 5\n"
    (here / f"conf_{seed}.py").write_text(f"exec(bytes.fromhex('{text.encode().hex()}'), {{}})\n")
    found = compare(here, f"prog_{seed}_proof.py")["differences"]
    unnoticed = [{"replaced": "RATE", **d} for d in found if "error" not in d]
    if not unnoticed and not any("is something else" in d["error"] for d in found):
        sys.exit(f"seed {seed}, in {here}: no contract names `RATE`, so this says nothing")
    return unnoticed


def main():
    want = int(sys.argv[1]) if len(sys.argv) > 1 else 100_000
    first = seed = int(sys.argv[2]) if len(sys.argv) > 2 else random.randrange(2**40)
    print(f"from seed {seed}, with Python {sys.version.split()[0]}", flush=True)
    folder = Path(tempfile.mkdtemp(prefix="holdsup-fuzz-"))
    # Wherever this runs, what is above has no part in it.
    (folder / "pyproject.toml").touch()
    start = time.time()
    total = Counter()
    bad = 0
    missing = {(g, k) for g, kinds in KINDS.items() for k in re.split(";;|\n", kinds)}
    # If every function fails at its first input, the inputs would never be enough.
    while total["compared"] < want and bad < 200:
        here = folder / str(seed)
        missing = generate(seed, here, missing)
        out = compare(here)
        out["differences"] = out["differences"] or replaced(seed, here)
        for k in ("contracts", "refused", "compared"):
            total[k] += out[k]
        first_of = {str(d.get("contract")): d for d in reversed(out["differences"])}
        for d in first_of.values():
            print(json.dumps(d))
        bad += len(out["differences"])
        if out["differences"]:
            print(f"^ seed {seed}, in {here}")
        else:
            shutil.rmtree(here)
        seed += 1
    print(f"seeds {first} to {seed - 1}: {total['contracts']} functions ({total['refused']} refused), {total['compared']} inputs compared, {bad} differences, {time.time() - start:.0f}s")
    if not bad:
        shutil.rmtree(folder)
    # Some are rare.
    for more in range(seed, seed + 30):
        if missing:
            with tempfile.TemporaryDirectory(prefix="holdsup-fuzz-") as d:
                missing = generate(more, Path(d), missing)
    if missing:
        sys.exit(f"the generators never made any of these, so nothing was found out about them: {sorted(missing)}")
    if total["refused"] > total["contracts"] * 0.4:
        sys.exit("holdsup could not read more than 4 of 10 functions, so this says too little")
    sys.exit(bad > 0)


main()
