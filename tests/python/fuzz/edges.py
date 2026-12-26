"""`edges.py SEED COUNT FOLDER` writes one small function for each thing that Python can do with a value, for `holdsup compare`.

The values are the ones that something can't be done with: `None` or NaN alone in a list, numbers just above and below 64 bits.
"""

import random
import sys
from pathlib import Path

HEAD = """\
import bisect
import itertools
import math
from dataclasses import dataclass

COSTS = {1: 5, None: -3, "a": 8, 0.5: 4}
ODD = {1, 3.0, None, "a", (1, None)}


@dataclass
class Item:
    n: int


def first(xs, other=None):
    return next(iter(xs), other)
"""
# `P` and `Q` are lists, `X` and `Y` items for them, `N` is a number, `S` and `T` are texts.
VALUES = """
max(P);;min(P);;max(P, default=Y);;min(P, default=X);;max(P[:1]);;min(P[-1:]);;max((X,));;min((X, Y));;max([X]);;min([X, Y, X]);;max(X, Y);;min(X, Y, X);;max(v for v in P);;min(iter(P));;max(P + [X]);;max({X});;min([(X, Y)]);;max([[X]]);;min([P])
max(P, key=lambda v: v is None);;min(P, key=lambda v: X);;max([X], key=lambda v: v);;min(X, Y, key=lambda v: v);;max(X, X);;max(S);;min(S, default=X);;max(P, Q);;max(map(lambda v: v, P));;max(filter(None, P));;max(reversed(P), default=None);;max(first(P), X)
sorted(P);;sorted([X]);;sorted((X, Y));;sorted(P, reverse=True);;sorted(P, key=lambda v: v is None);;sorted([X], key=lambda v: v);;sorted(P[:1]);;sorted(S);;sorted([S, T]);;sorted([[X], [Y]]);;sorted([(X, Y)])
sum(P);;sum([X]);;sum((X,), Y);;sum(P, X);;sum([], X);;sum(v for v in P);;sum([X, Y]);;sum(P[:1]);;math.prod(P);;math.prod([X]);;math.prod([], start=X)
X in P;;X not in P;;X in (Y,);;X in [Y, X];;X in {Y};;X in {1, None, "a"};;X in ODD;;X in COSTS;;X in S;;X in range(3);;X in range(N);;[X] in [P];;(X, Y) in [(Y, X)];;P in [Q, P];;X in Y;;None in P;;X in {Y: 1}
P.index(X);;P.count(X);;[Y].index(X);;[X, Y].count(X);;[P].index(Q);;[(X, Y)].count((Y, X));;P.index(X) if X in P else -1;;P[P.index(X)]
P == Q;;P != Q;;P == [X];;(X, Y) == (Y, X);;[X] == [Y];;[[X]] == [[Y]];;X == Y;;X != Y;;X is None;;P < Q;;(X,) < (Y,);;(X, Y) < (Y, X);;(X, X) <= (X, Y);;[X] < [Y];;X < Y;;X >= Y;;X < Y < X;;X == Y < X;;P == X;;Item(1) == Item(X);;Item(1) < Item(2);;(X, 1) < (X, 2)
any(P);;all(P);;any([X]);;all((X, Y));;any(v is None for v in P);;all(v < X for v in P);;bool(X);;not X;;X and Y;;X or Y;;(X or Y) and P;;X if Y else P;;not P;;bool(S)
len(P);;len(X);;len((X, Y));;list(P);;list(X);;tuple((X, Y));;list(reversed(P));;list(enumerate(P, N));;list(enumerate(P, X));;list(zip(P, Q));;list(zip(P, X));;[v for v in P];;[v for v in X];;[v < X for v in P];;[w for v in P for w in v];;P + Q;;P + X;;[*P, X];;(X,) + (Y,)
P[N];;P[N:];;P[:N];;P[::N];;P[N::-1];;P[X];;P[X:];;P[:X];;P[::X];;(X, Y)[N];;(X, Y)[X];;[X][0];;[X][-2];;(X, Y)[:1];;S[N];;S[N:];;S[:N];;S[X];;S[X:];;S[::X];;S[N:N];;P[N:][:1]
P * N;;N * P;;[X] * N;;P * X;;S * N;;N * S;;"" * N;;"ab" * N;;S * X;;X * Y;;len(range(N));;len(range(0, N, 2));;len(range(N, 3));;range(N)[0];;len(range(X));;[v for v in range(X)];;len(range(0, 3, X));;[v for v in range(N, N + 2)]
X + Y;;X - Y;;X / Y;;X // Y;;X % Y;;X & Y;;X | Y;;X ^ Y;;X << Y;;1 >> X;;N >> 3;;N << 1;;1 >> N;;X ** 2;;-X;;+X;;~X;;abs(X);;divmod(X, Y);;pow(X, 2);;pow(X, 2, Y);;pow(N, 2, X);;N * N;;N // X;;N % X;;N / 3;;N + 0.5;;N < X;;N == X
round(X);;round(X, 2);;round(N, 2);;int(X);;float(X);;float(N);;str(X);;str(N);;repr(X);;math.floor(X);;math.ceil(X);;math.trunc(X);;math.sqrt(X);;math.fabs(X);;math.isnan(X);;math.isfinite(N);;math.copysign(1.0, X);;math.gcd(X, Y);;math.gcd(N, 6);;math.gcd(X);;math.isqrt(X);;math.isqrt(N)
X.bit_length();;N.bit_length();;isinstance(X, int);;hex(X);;bin(N);;oct(X);;chr(X);;chr(N);;ord(X);;ord(S)
bisect.bisect(P, X);;bisect.bisect_left(P, X);;bisect.bisect([Y], X);;bisect.bisect_left([], X);;bisect.bisect(P, X, 1);;bisect.bisect(P, X, 0, 1);;bisect.bisect([1, 2], 1, N);;bisect.bisect_right([Y], X, 0, 0)
list(itertools.islice(P, N));;list(itertools.islice(P, X));;list(itertools.islice(P, 1, N));;list(itertools.islice(P, X, 2));;[k for k, _ in itertools.groupby(P)];;[k for k, _ in itertools.groupby([X, Y])]
{1: 2, "a": 3}[X];;{1: 2, "a": 3}.get(X, Y);;COSTS[X];;COSTS.get(X);;COSTS.get(X, Y);;{"a": X}.get(S);;{"a": X, "b": Y}["b"];;{X: 1};;len({X, Y})
next(iter(P), X);;next(iter(P));;first(P);;first([], X);;next((v for v in P if v), Y);;list(map(lambda v: v, P));;list(filter(None, P));;list(filter(lambda v: v < X, P));;list(map(max, P, Q));;list(map(lambda v: -v, P))
S.zfill(N);;S.ljust(N);;S.rjust(N, "-");;S.center(N);;S.center(N, "*");;S.zfill(X);;S.ljust(X);;S.ljust(3, X);;S.ljust(N, T);;S.ljust(2, "ab");;"ab".zfill(N);;"-1".zfill(N);;"ab".center(N);;"ab".rjust(N, "")
S.split(",", N);;S.split(sep=",", maxsplit=N);;S.rsplit(",", N);;S.split(None, N);;S.split(X);;S.split(X, 1);;S.split(",", X);;S.split("", N);;S.split(T, 1);;"a,b".split(",", N);;S.split(maxsplit=N);;S.rsplit(",", 1)
S.find(X);;S.find(X, 9);;S.rfind(X, N);;S.index(X, 9);;S.rindex(X, 0, 1);;S.count(X);;S.count(X, 9);;S.count(X, 1, 0);;S.find(T, N);;S.find(T, 0, N);;S.rfind(T, N, N);;S.count(T, N);;S.index(T, N);;S.find("", N);;S.count("", 9);;S.find("a", X);;S.find("", 0, X)
S.startswith(X);;S.startswith(X, 9);;S.endswith(X, 9);;S.startswith(X, 1, 0);;S.startswith((X,), 9);;S.startswith((X, Y));;S.endswith(("a", X), 9);;S.startswith(("a", X));;S.startswith((), 9);;S.startswith("", N);;S.endswith("", N);;S.startswith([X]);;S.startswith(T, N)
S.partition(X);;S.partition(T);;S.rpartition(X);;S.replace(T, "b");;S.replace("a", X);;S.replace(X, "a");;S.strip(X);;S.lstrip(X);;S.removeprefix(X);;S.removesuffix(T);;S.join(P);;",".join(P);;",".join([X]);;",".join((X, Y));;"".join(P[:1]);;",".join(S);;X.join(["a"]);;",".join(X)
S + X;;X + S;;S == X;;S < X;;S in X;;[S, X] == [X, S];;f"{X}";;f"{X:>3}";;f"{X:3d}";;f"{N:,}";;f"{X!r}";;"{}".format(X);;"{:d}".format(X);;format(X);;format(N, "x");;format(X, "5");;X.upper();;X.strip();;S.upper() < X;;int(S);;int(S or X)
"""
# What needs more than an expression.
BODIES = """
a, b = P;return b;;a, *b = P;return b;;*a, b = P;return a;;a, b = X, Y;return b;;(a, b), c = P, X;return a;;a = b = X;return a
xs = list(P);xs.insert(N, X);return xs;;xs = list(P);xs.insert(X, 1);return xs;;xs = list(P);xs.append(X);return max(xs);;xs = list(P);xs.sort();return xs;;xs = [X];xs.sort();return xs;;xs = list(P);xs.pop();return xs;;xs = list(P);a = xs.pop(0);return a
xs = list(P);xs[0] = X;return xs;;xs = list(P);xs[N] = X;return xs;;xs = list(P);xs[-1] += 1;return xs;;xs = list(P);xs += Q;return xs;;xs = list(P);xs.extend(X);return xs;;xs = list(P);xs[X] = 1;return xs;;xs = list(P);xs.reverse();return xs
best = None;for v in P:;    if best is None or v > best:;        best = v;return best;;n = 0;for v in P:;    n += v;return n;;for i, v in enumerate(P, N):;    return i;return 0;;for v in reversed(X):;    return v;return 0;;x = X;x += Y;return x
if X:;    return 1;return 2;;while X < 3:;    return 1;return 2;;assert X, S;return X;;if X == Y or X < Y:;    return X;return Y;;for a, b in P:;    return b;return None;;for v in P:;    if v == X:;        break;else:;    return 1;return 2
"""
ITEMS = ["optional(ints(0, 1))"] * 4 + ["ints(-1, 1)", 'optional(texts(max=1, first="a", last="b"))', 'one_of("a", ",", "")', "floats()", "optional(floats(-1, 1))", "optional(bools())", "tuples(ints(0, 1), optional(ints(0, 1)))", "record(Item, n=ints(0, 1))", "lists(ints(0, 1), max=1)", "ints(0, 70)", "optional(ints())"]
NUMBERS = ["ints(-3, 3)", "ints(2**63 - 2, 2**63 + 1)", "ints(-(2**63) - 2, -(2**63) + 1)", "ints(2**31 - 1, 2**31)", "ints(-(2**64), 2**64)"]
TEXTS = ['texts(max=3, first="+", last="b")', 'texts(max=2, first="a", last="b")', 'one_of("", "a", ",", "a,b")', "texts(max=2)"]


def function(rng, i, templates):
    lines = templates[i % len(templates)]
    item = rng.choice(ITEMS)
    # Mostly things that go together, and then what they hold doesn't.
    other = item if rng.random() < 0.6 else rng.choice(ITEMS)
    domains = {"P": f"lists({item}, max=2)", "Q": f"lists({other}, max=2)", "X": item, "Y": other, "N": rng.choice(NUMBERS), "S": rng.choice(TEXTS), "T": rng.choice(TEXTS)}
    names = [n for n in domains if any(n in words(line) for line in lines)]
    code = "".join(f"    {line}\n" for line in lines)
    for n in names:
        code = "".join(n.lower() if w == n else w for w in words(code))
    low = ", ".join(n.lower() for n in names)
    ranges = ", ".join(f'"{n.lower()}": {domains[n]}' for n in names)
    return f"def f{i}({low}):\n{code}", f'contract(f{i}, inputs={{{ranges}}}, ensures={{"same": lambda result: result == result}}, may_raise=lambda: True)\n'


def words(line):
    out = [""]
    for c in line:
        if (c.isalnum() or c == "_") and (out[-1][-1:].isalnum() or out[-1][-1:] == "_"):
            out[-1] += c
        else:
            out.append(c)
    return out


def main():
    seed, count, folder = int(sys.argv[1]), int(sys.argv[2]), Path(sys.argv[3])
    folder.mkdir(parents=True, exist_ok=True)
    templates = [[f"return {e}"] for line in VALUES.split("\n") if line for e in line.split(";;")]
    templates += [[x for x in body.split(";")] for line in BODIES.split("\n") if line for body in line.split(";;")]
    rng = random.Random(seed)
    rng.shuffle(templates)
    made = [function(rng, i, templates) for i in range(count)]
    name = f"edge_{seed}"
    (folder / f"{name}.py").write_text(HEAD + "".join("\n\n" + f for f, _ in made), encoding="utf-8")
    imports = f"from holdsup import bools, contract, floats, ints, lists, one_of, optional, record, texts, tuples\nfrom {name} import Item, {', '.join(f'f{i}' for i in range(count))}\n"
    (folder / f"{name}_proof.py").write_text(imports + "\n" + "".join(c for _, c in made), encoding="utf-8")


if __name__ == "__main__":
    main()
