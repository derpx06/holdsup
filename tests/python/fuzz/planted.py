"""`planted.py [SEED] [FIRST] [LAST]` puts mistakes into copies of the translator, one at a time, and checks that `texts.py` or `edges.py` finds each of them.

`FIRST` and `LAST` are the numbers of the mistakes to try, and 0 is none.
It takes some minutes, so it doesn't run by itself. Run it after changing one of these, `_texts.py` or `_prelude.py`. The exit code is 1 if one goes unnoticed.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
HOLDSUP = os.environ.get("HOLDSUP", str(HERE.parents[2] / "target/release/holdsup"))
PLANTED = [
    # What `isspace`, `strip` and `split` take for a space, and what `int` does.
    ("_texts.py", "(8192, 8202)", "(8192, 8201)"),
    ("_texts.py", "SPACE = ((9, 13), (28, 32)", "SPACE = ((9, 13), (32, 32)"),
    ("_texts.py", "SPACE_AROUND_NUMBERS = ((9, 13), (32, 32))", "SPACE_AROUND_NUMBERS = ((9, 13), (28, 32))"),
    ("_texts.py", "one_of(state, ((1, 1), (3, 3))), nothing", "one_of(state, ((3, 3),)), nothing"),
    # Letters that aren't ASCII, and digits that start a word.
    ("_texts.py", "number(127), at(xs, i)", "number(255), at(xs, i)"),
    ("_texts.py", "at(xs, sub(i, ONE)), UPPER + LOWER)", "at(xs, sub(i, ONE)), UPPER + LOWER + DIGIT)"),
    ("_lower.py", "if name in _texts.EVERY:", "if name == 'isdigit': return self.texts('every', x, by=_texts.DIGIT + _texts.UPPER)\n                if name in _texts.EVERY:"),
    # Places.
    ("_texts.py", 'put("out", add(out, ONE)), put("i", add(i, size(ys)))', 'put("out", add(out, ONE)), put("i", add(i, ONE))'),
    ("_texts.py", "answer(lt(size(xs), size(ys)))]", "answer(le(size(xs), size(ys)))]"),
    ("_texts.py", 'let("place", "int", number(-1)), *each(end,', 'let("place", "int", number(-1)), *each(size(xs),'),
    ("_lower.py", 'gone = op("int.lt", b.e, a.e)', "gone = NO"),
    ("_lower.py", "integer(0).e, e.e), (INT,)))", "e.e, e.e), (INT,)))"),
    ("_lower.py", 'before = Val(choose(op("int.lt", i.e, size), i.e, size), (INT,))', "before = Val(i.e, (INT,))"),
    ("_lower.py", 'missing = [nothing, nothing, x] if name == "rpartition"', 'missing = [x, nothing, nothing] if name == "rpartition"'),
    ("_lower.py", 'return self.texts("words", x) if limit', 'return self.texts("split", x, integer(200), by=" ") if limit'),
    # What is filled up.
    ("_lower.py", 'op("int.mul", odd(left.e), odd(width.e))', "integer(0).e"),
    ("_lower.py", "(signed.e, self.joined([cut", "(NO, self.joined([cut"),
    ("_lower.py", 'integer(width - len(s)), ">", fill)', 'integer(width), ">", fill)'),
    ("_texts.py", "op(\"int.floormod\", sub(size(xs), i), number(3))", "op(\"int.floormod\", i, number(3))"),
    ("_texts.py", "add(number(87), d)", "add(number(55), d)"),
]
# These are for `edges.py`: one comparison too many, numbers of more than 64 bits, and what is behind the end.
AT_EDGES = [
    ("_prelude.py", "for i in range(1, len(xs)):\n        if xs[i] > best:", "for i in range(len(xs)):\n        if xs[i] > best:"),
    ("_lower.py", "fits = YES if small(n) else", "fits = YES if n else"),
    ("_lower.py", "if not small(i):", "if not i:"),
    ("_lower.py", 'op("int.lt", i.e, integer(HUGE).e)), i)', "YES), i)"),
    ("_lower.py", 'lambda y: test(y) if y.t[0][0] != "str" else', 'lambda y: test(y) if x and y.t[0][0] != "str" else'),
    ("_lower.py", 'if y.t[0][0] != "str":\n                return test(y)\n            if not x:', 'if x and y.t[0][0] != "str":\n                return test(y)\n            if not x:'),
    ("_prelude.py", "if _same(x, v):\n            n += 1", "if x <= v and v <= x:\n            n += 1"),
]
ALL = [("texts.py", "200", "_texts.py", "", ""), *(("texts.py", "200", *p) for p in PLANTED), *(("edges.py", "400", *p) for p in AT_EDGES)]


def main():
    seed = int(sys.argv[1]) if len(sys.argv) > 1 else 1
    first, last = int(sys.argv[2]) if len(sys.argv) > 2 else 0, int(sys.argv[3]) if len(sys.argv) > 3 else len(ALL) - 1
    unnoticed = 0
    with tempfile.TemporaryDirectory(prefix="holdsup-planted-") as d:
        for i, (generator, count, file, old, new) in [*enumerate(ALL)][first : last + 1]:
            home, found, compared = Path(d) / f"home{i}", 0, 0
            source = home / "frontends/python/holdsup"
            shutil.copytree(HERE.parents[2] / "frontends/python/holdsup", source, ignore=shutil.ignore_patterns("__pycache__"))
            text = (source / file).read_text()
            if old and text.count(old) != 1:
                sys.exit(f"`{old}` is not there once any more, so this mistake can't be made")
            (source / file).write_text(text.replace(old, new) if old else text)
            for s in range(seed, seed + 6):
                here = Path(d) / f"{generator}{s}"
                if not here.exists():
                    here.mkdir()
                    (here / "pyproject.toml").touch()
                    subprocess.run([sys.executable, "-W", "ignore", str(HERE / generator), str(s), count, str(here)], check=True)
                done = subprocess.run([HOLDSUP, "compare", "--json"], cwd=here, capture_output=True, text=True, env={**os.environ, "HOLDSUP_HOME": str(home)})
                out = json.loads(done.stdout)
                found, compared = found + len(out["differences"]), compared + out["compared"]
                if found:
                    break
            fine = bool(found) == bool(old)
            unnoticed += not fine
            print(f"{'ok ' if fine else 'BAD'} {found} differences in {compared} inputs: {' '.join(new.split()) or 'no mistake'}", flush=True)
            shutil.rmtree(home)
    sys.exit(unnoticed > 0)


if __name__ == "__main__":
    main()
