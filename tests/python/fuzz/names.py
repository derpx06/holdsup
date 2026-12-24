"""`names.py SEED COUNT FOLDER` writes random functions like `generate.py`, but with few names that mean many things.

A name gets values of other types, hides a built-in or something from another file, or belongs to a comprehension, a lambda or
an inner function too. The data is nested: lists of lists, and of named tuples, in dataclasses.
"""

import random
import re
import sys
import warnings
from pathlib import Path

# Python has something to say about `() is None`, for example.
warnings.simplefilter("ignore")

SHAPE = '{"n": 1}'
PAIR = '("a", "")'
POOL = ["x", "y", "a", "b", "i", "n", "k", "sum", "max", "min", "len", "abs", "sorted", "round", "list", "xs", "item", "total", "zip", "any", "int", "range", "tuple", "helper", "K", "Line", "limit"]
HEAD = '''\
import itertools
import math
import operator
from collections import namedtuple
from dataclasses import dataclass
from typing import NamedTuple, Optional
import {conf}
from {other} import base, abs, K, Line, scale, OFFS, RATE, twice as int2
import {other} as o

LIMIT = -(7 // 2) + 3 * len((1, 2))
LOW, = (0,) if False else (1,)
WEIGHTS = (2, 4, 6)
GRID = ((1, 2, 3), (4, 5), (6,), ())
KINDS = {{"a": (1, 2.5), "b": (3,), "": (), "ab": (4, 5, 6)}}
NEXT = {{"a": "b", "b": "ab", "ab": None}}
BY = {{(0, 0): "a", (1, 0): "b", (0, 1): 1.0, (True, 1): None}}
FEES = {{"a": RATE, "b": RATE * 2, "": 0, "ab": -RATE}}
SOME = {{RATE, 1, (RATE, 0)}}
ORIGIN = Line(0, 0)[:1] if False else (0, -1)


@dataclass
class Box:
    rows: list
    line: Line
    tag: str = "a"
    size: Optional[int] = None

    def total(self, sum=0):
        for r in self.rows:
            sum += r
        return sum

    @property
    def big(self):
        return self.total() > self.line.x or self.limit

    @property
    def limit(self):
        return self.size if self.size is not None else self.line.area

    def with_(self, *, size=LIMIT, tag="b"):
        return Box(self.rows + [size], self.line, tag, size)


def helper(a, b=LIMIT, /, c=1, *, d=WEIGHTS):
    x = a if a else b
    for x in d:
        if x > c:
            break
    else:
        x = -c
    return x, a


def early(xs, limit):
    for i, x in enumerate(xs):
        for j in range(i):
            if xs[j] == x:
                return i, j
            if x > limit:
                break
        else:
            continue
        return i
    return None


def shape(n):
    if n > 2:
        return {{"n": n, "k": "a"}}
    if n < 0:
        return {{"n": -n}}
    return {{}} if n else (n,)


def fold(f, xs, start):
    for x in xs:
        start = f(start, x)
    return start


def scaled(xs, step=None):
    # With a step, there is no `change`.
    if step is None:
        change = lambda v: v + 1
    return [change(v) for v in xs if v > 1]


def stepped(x, up):
    if up:
        change = lambda v, by=2: v * by
    else:
        change = lambda v, by=2, *, more=1: v // by + more
    return change(x) + change(x, 3)

'''
OTHER = '''\
from typing import NamedTuple

K = 3
RATE = 2
OFFS = (K, -K, K * 2)


class Line(NamedTuple):
    x: int
    y: int = K

    @property
    def area(self):
        return self.x * self.y

    def add(self, x, *, y=OFFS[1]):
        return Line(self.x + x, self.y - y)


def abs(x):
    """Not Python's own."""
    return x if x > 0 else -x * 2


def base(x, k=K):
    return abs(x) + k


def twice(x):
    return x + x


def scale(xs, by=lambda q: q * K):
    return [by(x) for x in xs]
'''

I, F, B, S, N = "int", "float", "bool", "str", "none"
LI = ("list", I)
LL = ("list", LI)
T2 = ("tuple", I, I)
LT = ("list", T2)
LINE, BOX = "line", "box"
LLINE = ("list", LINE)
OI = "opt"
SHAPE = "shape"
D = ("dict",)
DOM = {
    I: ["ints(-4, 4)", "ints(-20, 20)", "ints()", "ints(0, 3)"], F: ["floats(-4, 4)", "floats()"], B: ["bools()"], S: ['one_of("a", "b", "", "ab")'],
    OI: ["optional(ints(-3, 3))"], LI: ["lists(ints(-3, 3), max=4)", "lists(ints(0, 1), max=3)"], LL: ["lists(lists(ints(-2, 2), max=2), max=3)"],
    T2: ["tuples(ints(-2, 2), ints(-2, 2))"], LT: ["lists(tuples(ints(0, 2), ints(0, 2)), max=3)"], LINE: ["record(Line, x=ints(-3, 3), y=ints(-3, 3))"],
    BOX: ["record(Box, rows=lists(ints(-2, 2), max=3), line=record(Line, x=ints(-3, 3), y=ints(-3, 3)), tag=one_of('a', 'b'), size=optional(ints(-3, 3)))"],
    LLINE: ["lists(record(Line, x=ints(-2, 2), y=ints(0, 2)), max=3)"],
}
TYPES = list(DOM)


class G:
    def __init__(s, r):
        s.r, s.v, s.out, s.own, s.busy = r, {}, [], {}, set()
        s.fns = {}

    def p(s, *a):
        x = s.r.choice(a)
        return x() if callable(x) else x

    def name(s):
        return s.r.choice(getattr(s, 'pool', POOL))

    def fresh(s):
        for _ in range(50):
            n = s.name()
            if n not in s.busy and n not in s.own and n not in s.fns:
                return n
        s.n = getattr(s, "n", 0) + 1
        return f"v{s.n}"

    def has(s, n):  # whether a built-in still means itself
        return n not in s.v and n not in s.busy and n not in s.fns and n not in getattr(s, "lost", ())

    def call(s, f, args):
        return f"{f}({args})" if s.has(f) else None

    def e(s, t, d):
        vs = [n for n, k in s.v.items() if k == t]
        if vs and s.r.random() < (0.45 if d > 0 else 0.85):
            return s.r.choice(vs)
        for _ in range(20):
            x = s.make(t, d - 1)
            if x:
                return x
        return s.leaf(t)

    def leaf(s, t):
        r = s.r
        if t == I: return str(r.randint(-3, 4)) if r.random() < .8 else s.p("LIMIT", "o.K", "WEIGHTS[1]")
        if t == F: return s.p("0.5", "-1.5", "2.0", "0.1", "-0.0", "1e17")
        if t == B: return s.p("True", "False")
        if t == S: return s.p('"a"', '"b"', '""', '"ab"')
        if t == OI: return s.p("None", "1")
        if t == LI: return s.p("[]", "[1, 2]", "[0, 0, 3]")
        if t == LL: return s.p("[]", "[[1], []]", "[[2, 1], [0, 3]]")
        if t == T2: return s.p("(1, 0)", "ORIGIN", "GRID[1]")
        if t == LT: return s.p("[]", "[(1, 2), (0, 3)]", "[(1, 1), (1, 0), (0, 5)]")
        if t == LINE: return s.p("o.Line(1, 2)", "o.Line(-1)")
        if t == BOX: return "Box([1, 2], o.Line(2))"
        if t == LLINE: return s.p("[]", "[o.Line(1), o.Line(0, 4)]")
        return "None"

    def under(s, names, f):
        """f() with these names bound inside."""
        old, oldb = dict(s.v), set(s.busy)
        own = s.own
        s.own = {}
        for n, t in names.items():
            s.v[n] = t
        s.busy |= set(names)
        x = f()
        s.v, s.busy, s.own = old, oldb, own
        return x

    def binder(s, src, t):
        """`target in source` for items of a list type t; returns target text and names."""
        inner = t[1]
        a = s.fresh()
        b = s.fresh()
        if inner in (T2, LINE) and a != b and s.r.random() < .7:
            return f"{a}, {b}", {a: I, b: I}
        return a, {a: inner}

    def comp(s, give, d):
        """`elt for ... in ... if ...` giving type `give`."""
        t = s.p(LI, LI, LL, LT, LLINE)
        src = s.e(t, d)
        tgt, names = s.binder(src, t)
        r = s.r.random()
        if r < .15 and s.has("enumerate"):
            j = s.fresh()
            if j not in names:
                tgt, src, names = f"{j}, {tgt}" if "," not in tgt else f"{j}, ({tgt})", f"enumerate({src})", {**names, j: I}
        elif r < .3 and s.has("zip"):
            j, o2 = s.fresh(), s.e(LI, d)
            if j not in names:
                tgt, src, names = f"({tgt}), {j}" if "," in tgt else f"{tgt}, {j}", f"zip({src}, {o2})", {**names, j: I}

        def rest():
            out = f" if {s.e(B, d)}" if s.r.random() < .4 else ""
            if s.r.random() < .3:
                t2 = s.p(LI, LI, LL)
                src2 = s.e(t2, d)
                tgt2, n2 = s.binder(src2, t2)
                return s.under(n2, lambda: (s.e(give, d), f"{out} for {tgt2} in {src2}" + (f" if {s.e(B, d)}" if s.r.random() < .4 else "")))
            return s.e(give, d), out

        used = lambda x: set(re.findall(r"\w+", x))
        if names.keys() & used(src):
            return None
        elt, tail = s.under(names, rest)
        return f"{elt} for {tgt} in {src}{tail}"

    def lam(s, ts, give, d):
        ns = []
        while len(ns) < len(ts):
            n = s.fresh()
            if n not in ns:
                ns.append(n)
        return f"lambda {', '.join(ns)}: {s.under(dict(zip(ns, ts)), lambda: s.e(give, d))}"

    def cmp(s):
        return s.p("<", "<=", ">", ">=", "==", "!=")

    def loose(s, d):
        """A pair with an integer, whose type also allows something else there. Then only its value tells whether it can be a key."""
        return f"(({s.e(s.p(LI, BOX, T2, S), d)} if {s.e(B, d)} else {s.e(I, d)}), {s.e(I, d)})"

    def both(s, d):
        """A helper with arguments of different types. What it does for some says nothing about the others."""
        plain, step = f"scaled({s.e(LI, d)})", f"scaled({s.e(LI, d)}, {s.e(s.p(I, OI, B), d)})"
        return s.p(plain, step, f"({plain} + {step})", f"({plain} + {step})", f"({step} + {plain})")

    def make(s, t, d):
        if d < 0:
            return s.leaf(t)
        e = lambda t: s.e(t, d)
        g = lambda t=None: s.comp(t, d)
        i = lambda: e(I)
        any_ = lambda: e(s.p(*TYPES))
        if t == I:
            def lst(): return s.p(lambda: e(LI), lambda: e(LI), lambda: f"({s.comp(I, d)})")
            return s.p(
                lambda: f"({i()} {s.p('+', '-', '*')} {i()})", lambda: f"({i()} {s.p('//', '%')} {s.p('2', '3', '-2', i)})", lambda: f"-{i()}",
                lambda: s.call("abs", i()), lambda: f"base({i()})" , lambda: f"base({i()}, k={i()})", lambda: f"o.abs({i()})", lambda: f"int2({i()})",
                lambda: s.call(s.p("max", "min"), f"{i()}, {i()}"), lambda: s.call(s.p("max", "min"), f"{lst()}, default={i()}"),
                lambda: s.call("sum", lst()), lambda: s.call("sum", f"{s.comp(B, d)}"), lambda: s.call("len", e(s.p(LI, LL, LT, LLINE, T2, LINE))),
                lambda: f"{e(LINE)}{s.p('.x', '.y', '.area', '[0]', '[-1]')}", lambda: f"{e(BOX)}{s.p('.total()', '.limit', '.line.y', '.total(sum=' + i() + ')', '.with_().total()', '.with_(size=' + i() + ').limit')}",
                lambda: f"{e(T2)}[{s.p('0', '1', '-1', '-2')}]", lambda: f"{e(LI)}[{s.p('0', '-1', i)}]", lambda: f"{e(LL)}[{s.p('0', '-1', i)}][{s.p('0', '-1', i)}]", lambda: f"{e(LT)}[{s.p('0', '-1')}][{i()}]",
                lambda: f"({i()} if {e(B)} else {i()})", lambda: f"({i()} {s.p('and', 'or')} {i()})", lambda: f"({e(OI)} or {i()})", lambda: f"helper({i()}{s.p('', ', ' + i(), ', c=' + i(), ', d=(' + i() + ', ' + i() + ')')})[{s.p('0', '1')}]",
                lambda: f"({s.lam([I], I, d)})({i()})", lambda: f"({s.lam([I, T2], I, d)})({i()}, {e(T2)})",
                lambda: f"fold({s.lam([I, I], I, d)}, {e(LI)}, {i()})", lambda: f"fold({s.p('operator.add', 'operator.mul', 'operator.sub', 'max' if s.has('max') else 'operator.xor')}, {e(LI)}, {i()})",
                lambda: s.call("round", e(F)), lambda: s.call("int", e(F)), lambda: s.call("int", e(B)), lambda: f"math.floor({e(F)})", lambda: s.call("next", f"({s.comp(I, d)}), {i()}"),
                lambda: f"FEES[{e(S)}]", lambda: f"FEES.get({e(S)}, {i()})", lambda: f"stepped({i()}, {e(B)})", lambda: s.call("sum", s.both(d)), lambda: f"max({s.both(d)}, default=0)" if s.has("max") else None,
                lambda: f"GRID[{i()}][{i()}]", lambda: f"WEIGHTS[{i()} % 3]", lambda: s.call("len", f"KINDS[{e(S)}]"), lambda: s.call("len", f"KINDS.get({e(S)}, {e(LI)})"),
                lambda: s.call("len", f"shape({i()})"), lambda: f"shape({i()})[\"n\"]", lambda: f"{e(LI)}.count({i()})", lambda: f"{e(LI)}.index({i()})",
                lambda: f"({e(B)} + {e(s.p(I, B))})", lambda: s.call("divmod", f"{i()}, {s.p('3', '-3', i)}") and f"divmod({i()}, {s.p('3', '-3', i)})[{s.p('0', '1', e(B))}]",
                lambda: s.fns and (lambda f: f"{f}({', '.join(e(x) for x in s.fns[f])})")(s.r.choice(list(s.fns))),
                lambda: s.fns and (lambda f: f"{f}({', '.join(e(x) for x in s.fns[f])})")(s.r.choice(list(s.fns))),
                lambda: s.call(s.p("max", "min"), f"{e(LLINE)}, key={s.lam([LINE], s.p(I, T2), d)}") and f"{s.p('max', 'min')}({e(LLINE)}, key={s.lam([LINE], s.p(I, T2), d)}).x" if s.has("max") and s.has("min") else None,
            )
        if t == F:
            return s.p(lambda: f"({e(F)} {s.p('+', '-', '*')} {e(s.p(F, I))})", lambda: f"({i()} / {s.p('2', '4', '3', i)})", lambda: f"({e(F)} {s.p('//', '%')} {s.p('0.5', '-3', '2', i)})", lambda: f"({e(F)} if {e(B)} else {i()})",
                       lambda: s.call("float", i()), lambda: s.call("abs", e(F)), lambda: f"KINDS[{e(S)}][{i()}]", lambda: s.call(s.p("max", "min"), f"{e(F)}, {i()}"), lambda: f"-{e(F)}")
        if t == B:
            return s.p(lambda: f"({i()} {s.cmp()} {i()})", lambda: f"({i()} {s.cmp()} {i()} {s.cmp()} {i()})", lambda: f"({i()} {s.cmp()} {i()} {s.p('in', 'not in')} {e(s.p(LI, T2))})", lambda: f"({e(F)} {s.cmp()} {i()})",
                       lambda: f"({e(B)} {s.p('and', 'or')} {e(B)})", lambda: f"(not {e(s.p(B, I, LI, OI, S, LL, T2, BOX))})", lambda: f"({any_()} {s.p('==', '!=')} {any_()})", lambda: (lambda t: f"({e(t)} {s.p('==', '!=')} {e(t)})")(s.p(*TYPES)),
                       lambda: (lambda t: f"({e(t)} {s.cmp()} {e(t)})")(s.p(T2, LINE)), lambda: f"({e(T2)} {s.p('in', 'not in')} {e(LT)})", lambda: f"({e(LINE)} in {e(LLINE)})", lambda: f"({e(T2)} in {e(LLINE)})", lambda: f"({e(LI)} in {e(LL)})",
                       lambda: s.call(s.p("any", "all"), s.comp(s.p(B, I), d)), lambda: f"({e(OI)} is {s.p('', 'not ')}None)", lambda: f"({e(S)} in {s.p('KINDS', 'NEXT', PAIR)})", lambda: f"({e(T2)} in BY)", lambda: f"({s.p(i, lambda: e(T2))} in SOME)", lambda: f"({s.loose(d)} in BY)", lambda: f"{e(BOX)}.big is True",
                       lambda: f"(BY.get({s.loose(d)}, {i()}) {s.p('==', '!=')} {any_()})", lambda: f"({s.loose(d)} {s.p('==', '!=', 'in', 'not in')} ({s.loose(d)}, {e(T2)}))",
                       lambda: s.call("isinstance", f"{any_()}, {s.p('int', 'tuple', '(bool, list)', 'Line', 'Box', 'dict', 'str')}") if all(map(s.has, ("int", "tuple", "list", "Line"))) else None, lambda: f"(shape({i()}) == {s.p('shape(' + i() + ')', '{}', '(0,)', SHAPE)})", lambda: f"(\"k\" in shape({i()}))",
                       lambda: f"(NEXT.get({e(S)}) {s.p('is None', '== ' + e(S))})", lambda: s.call("bool", any_()), lambda: f"(early({e(LI)}, {i()}) == {s.p(e(OI), e(T2))})")
        if t == S:
            return s.p(lambda: s.leaf(S), lambda: f"({e(S)} if {e(B)} else {e(S)})", lambda: f"{e(BOX)}.tag", lambda: f"(NEXT.get({e(S)}) or {e(S)})", lambda: f"({e(S)} {s.p('or', 'and')} {e(S)})", lambda: f"[{e(S)}, {e(S)}][{e(B)}]")
        if t == OI:
            return s.p(lambda: "None", i, lambda: f"({i()} if {e(B)} else None)", lambda: f"{e(BOX)}.size", lambda: f"({i()} or None)", lambda: f"({i()} and None)")
        if t == LI:
            return s.p(lambda: f"[{i()}, {i()}]", lambda: f"[{i()}]", lambda: f"[{s.comp(I, d)}]", lambda: f"[{s.comp(I, d)}]", lambda: f"({e(LI)} + {e(LI)})", lambda: f"{e(LI)}[{s.p('', '1', i)}:{s.p('', '-1', i)}]", lambda: f"{e(LI)}[::{s.p('-1', '2', '-2')}]",
                       lambda: s.call("sorted", e(LI)), lambda: s.call("sorted", f"{e(LI)}, key={s.lam([I], I, d)}{s.p('', ', reverse=True')}"), lambda: s.call("list", e(s.p(T2, LINE))), lambda: f"{e(BOX)}.rows", lambda: f"{e(BOX)}.with_().rows", lambda: f"scale({e(LI)}{s.p('', ', ' + s.lam([I], I, d))})",
                       lambda: f"({e(LI)} if {e(B)} else {e(LI)})", lambda: f"({e(LI)} or {e(LI)})", lambda: f"{e(LL)}[{s.p('0', '-1', i)}]", lambda: s.call("list", f"map({s.lam([I, I], I, d)}, {e(LI)}, {e(LI)})"), lambda: f"({s.p('2', f'{i()} % 4')} * {e(LI)})", lambda: s.call("next", f"({s.comp(LI, d)}), {e(LI)}"))
        if t == LL:
            return s.p(lambda: f"[{e(LI)}, {e(LI)}]", lambda: f"[{s.comp(LI, d)}]", lambda: f"({e(LL)} + [{e(LI)}])", lambda: f"{e(LL)}[::-1]", lambda: s.call("sorted", f"{e(LL)}, key={s.lam([LI], I, d)}"), lambda: f"[[{s.comp(I, d)}]]")
        if t == T2:
            return s.p(lambda: f"({i()}, {i()})", lambda: f"({i()}, {i()})", lambda: f"({e(T2)} if {e(B)} else {e(LINE)})", lambda: f"{e(LT)}[{s.p('0', '-1')}]", lambda: f"({e(T2)}[:1] + ({i()},))", lambda: f"{e(T2)}[::-1]", lambda: s.call("divmod", f"{i()}, {s.p('3', i)}"), lambda: s.call(s.p("max", "min"), f"{e(T2)}, {e(T2)}"), lambda: f"helper({i()}, {i()})")
        if t == LT:
            return s.p(lambda: f"[{e(T2)}, {e(T2)}]", lambda: f"[{s.comp(T2, d)}]", lambda: s.call("list", f"zip({e(LI)}, {e(LI)})"), lambda: s.call("list", f"enumerate({e(LI)}, {i()})"), lambda: s.call("sorted", e(LT)), lambda: s.call("sorted", f"{e(LT)}, key={s.lam([T2], s.p(I, T2), d)}{s.p('', ', reverse=' + e(B))}"), lambda: f"({e(LT)} + {e(LT)})")
        if t == LINE:
            return s.p(lambda: f"o.Line({i()}, {i()})", lambda: f"o.Line({i()})", lambda: f"o.Line(y={i()}, x={i()})", lambda: f"{e(LINE)}.add({i()}{s.p('', ', y=' + i())})", lambda: f"{e(LINE)}._replace(y={i()})", lambda: f"{e(BOX)}.line", lambda: f"{e(LLINE)}[{s.p('0', '-1')}]", lambda: f"({e(LINE)} if {e(B)} else {e(LINE)})")
        if t == BOX:
            return s.p(lambda: f"Box({e(LI)}, {e(LINE)})", lambda: f"Box({e(LI)}, {e(LINE)}, size={e(OI)})", lambda: f"Box(line={e(LINE)}, rows={e(LI)}, tag={e(S)})", lambda: f"{e(BOX)}.with_(size={i()})", lambda: f"({e(BOX)} if {e(B)} else {e(BOX)})")
        if t == LLINE:
            return s.p(lambda: f"[{e(LINE)}, {e(LINE)}]", lambda: f"[{s.comp(LINE, d)}]", lambda: f"({e(LLINE)} + [{e(LINE)}])", lambda: s.call("sorted", f"{e(LLINE)}, key={s.lam([LINE], s.p(I, T2), d)}"), lambda: f"{e(LLINE)}[1:]")

    # statements
    def add(s, dp, x):
        s.out.append("    " * dp + x)

    def bind(s, n, t):
        s.v[n] = t

    def block(s, dp, k, loop, inner=False):
        for _ in range(k):
            s.stmt(dp, loop, inner)
        if s.r.random() < .3 or k == 0:
            s.add(dp, "pass")
        if not s.out or not s.out[-1].startswith("    " * dp) or s.out[-1].rstrip().endswith(":"):
            s.add(dp, "pass")

    def merge(s, a, b):
        # Names keep a type only if they surely have it. Sometimes the generator is careless on purpose.
        s.v = {n: t for n, t in a.items() if b.get(n) == t or s.r.random() < .15}
        for n, t in b.items():
            if n not in a and s.r.random() < .1:
                s.v[n] = t

    def stmt(s, dp, loop, inner):
        r = s.r
        e = lambda t, d=2: s.e(t, d)
        kinds = ["let"] * 9 + ["re"] * 4 + ["aug"] * 3 + ["unpack"] * 3 + ["if"] * 4 * (dp < 4) + ["for"] * 4 * (dp < 3) + ["while"] * (dp < 3) + ["match"] * (dp < 3) + ["own"] * 2 * (dp == 1) + ["def"] * 2 * (dp == 1 and not inner) + ["pick"] * (dp < 3)
        kinds += ["app"] * 5 * bool(s.own) + ["ret"] * (dp > 1) + ["jump"] * 3 * loop
        k = r.choice(kinds)
        if k == "let":
            t = r.choice([I, I, I, F, B, S, OI, LI, LI, LL, T2, LT, LINE, BOX, LLINE])
            n = s.fresh()
            x = e(t)
            if s.guard(n, x, dp): return
            s.add(dp, f"{n} = {x}")
            s.bind(n, t)
        elif k == "re":
            vs = [n for n in s.v if n not in s.busy]
            if vs:
                n = r.choice(vs)
                t = s.v[n]
                x = s.p(lambda: f"{n} or {e(t)}", lambda: f"{e(t)} if {n} else {n}", lambda: e(t), lambda: f"({n}, {n})" if t == I else e(t), lambda: f"[{n}]" if t in (I, LI) else e(t))
                s.add(dp, f"{n} = {x}")
                s.bind(n, T2 if x == f"({n}, {n})" else ("list", t) if x == f"[{n}]" else t)
        elif k == "aug":
            vs = [n for n, t in s.v.items() if n not in s.busy and t in (I, F, T2, B)]
            if vs:
                n = r.choice(vs)
                if s.v[n] == T2:
                    s.add(dp, f"{n} += ({e(I)},)")
                    s.v[n] = "t3"
                else:
                    s.add(dp, f"{n} {s.p('+=', '-=', '*=', '//=', '%=')} {e(s.p(I, I, B, F))}")
                    if s.v[n] != I: del s.v[n]
        elif k == "unpack":
            a, b, c = s.fresh(), s.fresh(), s.fresh()
            if len({a, b, c}) == 3:
                pat, x, ts = r.choice([(f"{a}, {b}", e(T2), {a: I, b: I}), (f"{a}, {b}", f"{e(I)}, {e(LI)}", {a: I, b: LI}), (f"{a}, ({b}, {c})", f"{e(F)}, {e(T2)}", {a: F, b: I, c: I}), (f"({a}, {b}), {c}", f"{e(LINE)}, {e(S)}", {a: I, b: I, c: S}), (f"{a} = {b}", e(I), {a: I, b: I}), (f"{a}, {b}", f"{e(I)}, {e(I)}", {a: I, b: I}), (f"{a}, {b}", e(LI), {a: I, b: I})])
                if s.guard((a, b, c), x, dp): return
                s.add(dp, f"{pat} = {x}")
                s.v.update(ts)
        elif k == "own":
            n = s.fresh()
            x = s.p("[]", f"[{s.leaf(I)}] * 3", f"[{s.comp(I, 1) or '1'}]", f"{e(LI)}[:]")
            if s.guard(n, x, dp): return
            s.add(dp, f"{n} = {x}")
            s.v.pop(n, None)
            s.own[n] = LI
        elif k == "app":
            n = r.choice(list(s.own))
            s.add(dp, s.p(lambda: f"{n}.append({e(I)})", lambda: f"{n}.append({e(I)})", lambda: f"{n} += {e(LI)}", lambda: f"{n}[{s.p('0', '-1', e(I, 0))}] = {e(I)}", lambda: f"{n}[{s.p('0', '-1')}] {s.p('+=', '-=', '*=')} {e(I)}", lambda: f"{n}.sort(key={s.lam([I], I, 1)})", lambda: f"{n}[0], {n}[-1] = {n}[-1], {e(I)}", lambda: f"{n}.append({n}[-1])", lambda: f"{n} += {n}", lambda: f"{n}.extend({n}[1:])", lambda: f"{n}.append(max(({n}[0], {n}[-1])))" if s.has("max") else "pass"))
        elif k == "ret":
            s.add(dp, f"return {s.ans(inner)}")
        elif k == "jump":
            s.add(dp, f"if {e(B, 1)}:")
            s.add(dp + 1, s.p("break", "continue", "break"))
        elif k == "if":
            s.add(dp, f"if {e(s.p(B, B, B, I, OI, LI))}:")
            before = dict(s.v)
            s.block(dp + 1, r.randint(1, 3), loop, inner)
            one, s.v = s.v, dict(before)
            if r.random() < .3:
                s.add(dp, f"elif {e(B)}:")
                s.block(dp + 1, r.randint(1, 2), loop, inner)
                s.merge(one, s.v)
                one, s.v = s.v, dict(before)
            if r.random() < .5:
                s.add(dp, "else:")
                s.block(dp + 1, r.randint(1, 2), loop, inner)
            s.merge(one, s.v)
        elif k in ("for", "while"):
            before = dict(s.v)
            if k == "for":
                t = s.p(LI, LL, LT, LLINE, "r", "r", "e", "z")
                a, b = s.fresh(), s.fresh()
                if a == b: return
                if t == "r":
                    if not s.has("range"): return
                    src, tgt, names = f"range({s.p('3', e(I, 1) + ' % 4', '1, 4', '3, -1, -1')})", a, {a: I}
                elif t == "e":
                    src, tgt, names = f"enumerate({e(LI, 1)})", f"{a}, {b}", {a: I, b: I}
                elif t == "z":
                    if not s.has("zip"): return
                    src, tgt, names = f"zip({e(LI, 1)}, {e(LL, 1)})", f"{a}, {b}", {a: I, b: LI}
                else:
                    src = e(t, 1)
                    tgt, names = s.binder(src, t)
                if s.guard(tuple(names), src, dp): return
                s.add(dp, f"for {tgt} in {src}:")
                s.v.update(names)
            else:
                n = s.fresh()
                s.add(dp, f"{n} = 0")
                s.v[n] = I
                before = dict(s.v)
                s.busy.add(n)
                s.add(dp, f"while {n} < {r.randint(1, 4)}{s.p('', ' and ' + e(B, 1))}:")
                s.add(dp + 1, f"{n} += 1")
            s.block(dp + 1, r.randint(1, 3), True, inner)
            s.merge(before, s.v)
            if k == "while": s.busy.discard(n)
            if r.random() < .3:
                s.add(dp, "else:")
                s.block(dp + 1, 1, loop, inner)
                s.merge(before, s.v)
        elif k == "match":
            t = s.p(I, S, OI)
            s.add(dp, f"match {e(t)}:")
            before = dict(s.v)
            for c in r.sample(["0", "1 | -1", '"a" | ""', "None", "True", "2"], 2):
                s.add(dp + 1, f"case {c}{s.p('', ' if ' + e(B, 1))}:")
                s.block(dp + 2, 1, loop, inner)
                s.v = dict(before)
            if r.random() < .6:
                n = s.fresh()
                old = dict(s.v)
                s.add(dp + 1, f"case {n} if {n} == {e(t, 0)}:")
                s.v[n] = t
                s.block(dp + 2, 1, loop, inner)
                s.v = old
                s.v.pop(n, None)
        elif k == "pick":
            # Which function a name means changes with a condition, or while a loop goes over what the first one gives.
            n = s.fresh()

            def one():
                # What such a function uses from outside may not change later.
                old, s.v = s.v, s.v if r.random() < .1 else {}
                x = s.lam([I], I, 1)
                s.v = old
                return x

            if s.guard(n, "", dp): return
            s.add(dp, f"{n} = {one()}")
            if r.random() < .5:
                x = s.fresh()
                if x == n or s.guard(x, "", dp) or not s.has("map"): return
                s.add(dp, f"for {x} in map({n}, {e(LI)}):")
                s.v[x] = I
            else:
                s.add(dp, f"if {e(B)}:")
            s.add(dp + 1, f"{n} = {one()}")
            s.v.pop(n, None)
            s.fns = {**s.fns, n: [I]}
        elif k == "def":
            n = f"g{len(s.fns)}"
            ts = [s.p(I, I, LI, T2) for _ in range(r.randint(0, 2))]
            ns = []
            s.pool = ['q', 'r', 's', 't', 'u']
            while len(ns) < len(ts):
                a = s.fresh()
                if a not in ns: ns.append(a)
            s.add(dp, f"def {n}({', '.join(ns)}):")
            save = dict(s.v), set(s.busy), s.own, dict(s.fns)
            free = set(s.v)
            s.own = {}
            s.busy |= set(s.v)  # it can't assign to the names around it without making them its own
            s.v.update(zip(ns, ts))
            s.pool = ['q', 'r', 's', 't', 'u']
            s.block(dp + 1, r.randint(0, 2), False, True)
            s.pool = POOL
            s.add(dp + 1, f"return {s.e(I, 2)}")
            s.v, s.busy, s.own, s.fns = save
            s.fns = {**s.fns, n: ts}

    def guard(s, n, x, dp):
        """Python makes a name local to the whole function, so a built-in of that name is gone everywhere. Rarely allowed."""
        ns = (n,) if isinstance(n, str) else n
        w = set(re.findall(r"\w+", "\n".join(s.out) + " " + x))
        for q in ns:
            if q not in s.v and q in w and q not in s.params and q not in getattr(s, "locals_", set()):
                return s.r.random() < .97
        s.locals_ = getattr(s, "locals_", set()) | set(ns)
        s.lost = getattr(s, "lost", set()) | set(ns)
        return False

    def ans(s, inner):
        if inner:
            return s.e(I, 2)
        o = list(s.own)
        vs = [n for n in s.v if n not in s.busy]
        return s.p(lambda: s.e(s.r.choice(TYPES), 2), lambda: s.e(s.r.choice(TYPES), 3), lambda: f"({', '.join(s.r.sample(vs, min(3, len(vs))))},)" if vs else "0", lambda: s.r.choice(o) if o else "()", lambda: f"({s.r.choice(o)}, {s.e(I, 1)})" if o else "None")


def main():
    seed, count, folder = int(sys.argv[1]), int(sys.argv[2]), Path(sys.argv[3])
    folder.mkdir(parents=True, exist_ok=True)
    m, o = f"prog_{seed}", f"other_{seed}"
    # `run.py` puts something in here that gives `RATE` another value.
    (folder / f"conf_{seed}.py").write_text("")
    (folder / f"{o}.py").write_text(OTHER)
    code, proof = [HEAD.format(other=o, conf=f"conf_{seed}")], []
    n = 0
    j = 0
    while n < count:
        j += 1
        r = random.Random(f"{seed}/{j}")
        g = G(r)
        params = {}
        for _ in range(r.randint(1, 4)):
            params[g.name()] = r.choice([I, I, I, LI, LI, *TYPES])
        g.v = dict(params)
        g.params = set(params)
        g.lost = set(params)
        g.block(1, r.randint(1, 5), False)
        g.add(1, f"return {g.ans(False)}")
        src = f"def f{n}({', '.join(params)}):\n" + "\n".join(g.out) + "\n"
        try:
            compile(src, "x", "exec")
        except SyntaxError:
            continue
        code.append("\n" + src)
        proof.append(f"contract(f{n}, inputs={{{', '.join(f'{k!r}: {r.choice(DOM[t])}' for k, t in params.items())}}}, ensures={{'a': lambda result: result == result}}, may_raise=lambda: True)")
        n += 1
    (folder / f"{m}.py").write_text("\n".join(code))
    (folder / f"{m}_proof.py").write_text(f"from holdsup import contract, ints, floats, bools, one_of, lists, tuples, record, optional\nfrom {o} import Line\nfrom {m} import Box, {', '.join(f'f{i}' for i in range(n))}\n" + "\n".join(proof) + "\n")


if __name__ == "__main__":
    main()
