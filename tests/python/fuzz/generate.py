"""`generate.py SEED COUNT FOLDER` writes random functions, each with a contract, for `holdsup compare`.

The functions are mostly well typed, and now and then they are not, because Python's errors have to match too.
"""

import random
import sys
from pathlib import Path

HEADER = """\
import bisect
import itertools
import math
import operator
from bisect import bisect_right
from collections import namedtuple
from dataclasses import dataclass, field
from enum import Enum, IntEnum, auto, unique
from itertools import groupby, islice
from operator import attrgetter, itemgetter
from typing import NamedTuple, TypedDict

LIMIT = 10
RATE = 0.25
SIZES = (1, 2, 5)
TABLE = ((1, 2.5), (-3, 0.0), (7, 1e3))
COSTS = {1: 5, 2: -3, True: 8, 0.5: 4, 0: 2, -1: 7, 1.0: 6}
MIXED = {"a": 1, None: 2, (1, 2): 3, "d": 4.5}
ODD = {1, 3, 5.0, -1, True, "a"}
FIXED = frozenset([2, 0, (1, 2), None])
WHOLE = {4, -2, 9, 4, 0}
STEPS = [5, -1, 2, True]
ORDER = {"a": 2, "b": 0, "c": 2, "d": -1}
PICKS = {"a": operator.sub, "b": max, "c": divmod}
Duo = namedtuple("Duo", "first second", defaults=[4])


@dataclass(frozen=True)
class Item:
    price: float
    count: int
    note: int | None = field(default=None)

    def worth(self, more=1):
        return self.price * self.count + more


class Tone(Enum):
    LOW = -3
    HALF = 0.5
    NAME = "a"

    def plus(self, n):
        return n


class Level(IntEnum):
    ONE = 1
    NINE = 9


class Rank(Enum):
    FIRST = auto()
    TENTH = 10
    AGAIN = 10
    NEXT = auto()


@unique
class Word(str, Enum):
    SHORT = "a"
    LONG = "abc"


class Count(int, Enum):
    NONE = 0
    TWO = 2
    THREE = auto()


class Spot(NamedTuple):
    x: int
    y: float = 0.5

    @property
    def far(self):
        return self.x * 2 + 1

    def moved(self, by, *, up=0):
        return Spot(self.x + by, self.y + up)


class Row(TypedDict):
    left: int
    right: float


class Rejected(ValueError):
    pass


@dataclass
class Note:
    # Its text can fail as well.
    n: int

    def __str__(self):
        left = self.n % 9
        while left > 0:
            left -= 2
        return "even" if left == 0 else f"odd {self.size}"

    @property
    def size(self):
        return 6 // self.n


def helper(a, b=3, *, c=1):
    if b == 0:
        return a
    if a > b:
        return a - b * c
    return b


def first_or(xs, other):
    for x in xs:
        return x
    return other


def pair(a, b):
    return (b, a) if a > b else (a, b)


def quantify(xs, pred=bool):
    return sum(map(pred, xs))


def first_true(xs, default=None, pred=None):
    return next(filter(pred, xs), default)


def apply(f, *, x=2, then=lambda q: q + 1):
    return then(f(x))


def mapped(xs, f=None):
    return list(map(f, xs))


def ranked(xs, key=None):
    return sorted(xs, key=key)


def adder(n):
    return lambda x: x + n


# The classes below give these names other meanings.
one = 11
two = 12
three = 13
__own = 14
"""
# How many classes each program has. In the second half, most names are hard.
BOXES = 24

DOMAINS = {
    "int": ["ints(-20, 20)", "ints(0, 100)", "ints()", "ints(0)", "ints(-3, 3)", "ints(-(2**60), 2**60)"],
    "float": ["floats()", "floats()", "floats(-10, 10)", "floats(0, 1000.5)"],
    "bool": ["bools()"],
    "opt": ["optional(ints(-5, 5))", "optional(ints())"],
    "str": ['one_of("a", "b", "c")', 'one_of("a", "", "d")'],
    "ints": ["lists(ints(-5, 5), max=4)", "lists(ints(), max=3)", "lists(ints(0, 3), min=1, max=4)"],
    "floats": ["lists(floats(-4, 4), max=3)", "lists(floats(), max=3)"],
    "tuple": ["tuples(ints(-4, 4), floats())", "tuples(ints(), floats(-9, 9))"],
    "item": ["record(Item, price=floats(0, 100), count=ints(0, 9), note=optional(ints(0, 3)))"],
    "spot": ["record(Spot, x=ints(-3, 3), y=floats(-2, 2))"],
    "duo": ["record(Duo, first=ints(-3, 3), second=ints(-3, 3))"],
    "row": ["record(Row, left=ints(-3, 3), right=floats())"],
    "points": ["lists(tuples(ints(-2, 2), ints(0, 2)), max=3)"],
}


KEYS = ['"left"', '"other"']
GETTERS = ["len", "itemgetter(0)", 'attrgetter("x")', 'operator.attrgetter("far")']


class Function:
    def __init__(self, rng):
        self.r = rng
        self.vars = {}
        self.lines = []
        self.n = 0
        self.owned = {}
        self.busy = []
        # Functions inside this one with their number of parameters, methods in variables, and iterators in variables.
        self.inner = {}
        self.methods = {}
        self.iterators = {}
        # Variables that hold a function of one integer, which depends on the input.
        self.values = []

    def pick(self, *options):
        return self.r.choice(options)

    def new(self, kind):
        self.n += 1
        return f"{kind[0]}{self.n}"

    def var(self, kind):
        """A variable of this kind, or a constant."""
        names = [n for n, k in self.vars.items() if k == kind]
        return self.r.choice(names) if names else None

    # Expressions. `d` is how deep they may still get.

    def make(self, kind, d):
        v = self.var(kind)
        if v and self.r.random() < (0.35 if d > 0 else 0.8):
            return v
        return getattr(self, "x_" + kind)(d - 1)

    # Functions, as values for `key`, `map` and `filter`, or called at once

    def body(self, names, kind, d):
        """An expression that uses these parameters."""
        before = dict(self.vars)
        self.vars.update(names)
        # What is worked out inside may not be a statement, so the caller's variables are only read.
        e = self.make(kind, d)
        self.vars = before
        return e

    def param(self, kind):
        # Now and then the name of something that exists already.
        return self.r.choice(list(self.vars)) if self.vars and self.r.random() < 0.05 else self.new(kind)

    def function(self, kind, gives, d):
        """A function of one value of this kind."""
        x = self.param("x")
        out = self.pick(gives, gives, "int", "float")
        options = [f"lambda {x}: {self.body({x: kind}, out, d)}"] * 6
        if kind in ("int", "float"):
            options += ["abs", "helper", "int", "math.floor", "float", "bool", *[n for n, k in self.inner.items() if k == 1]]
            options += [*self.values * 2, "operator.neg", "operator.not_", f"adder({self.r.randint(-2, 2)})", f"({self.pick('abs', 'bool')} if {self.make('bool', 0)} else {self.pick('int', 'operator.neg')})"]
        elif kind in ("ints", "floats"):
            options += ["len", "sum", "max"]
        else:
            options += [f"lambda {x}: {x}[{self.pick(0, 1, -1)}]", f"itemgetter({self.pick(0, 1, -1)})", "operator.itemgetter(1, 0)"]
        return self.r.choice(options)

    def passed(self, d):
        """`map` or `filter` that gives integers, or nearly."""
        xs = self.make("ints", d)
        if self.r.random() < 0.3:
            x, y = self.param("x"), self.new("y")
            two = self.pick("operator.mul", "operator.sub", "max", "divmod", "helper", "math.copysign", "operator.lt", f"lambda {x}, {y}: {self.body({x: 'int', y: 'int'}, 'int', d)}")
            return f"map({two}, {xs}, {self.pick(self.make('ints', d), self.source(d), 'SIZES')})"
        return self.pick(f"map({self.function('int', 'int', d)}, {xs})", f"filter({self.pick('None', self.function('int', 'bool', d))}, {xs})")

    def steps(self, d, hard=False):
        """An iterator of iterators. Asking it for one value too many can raise."""
        if hard or self.r.random() < 0.8:
            # Only what holdsup can read, if the code around it asks for the values one by one.
            out = f"map(lambda q: 6 // q, [1, {self.var('int') or '0'}, 2])"
            for _ in range(self.r.randint(1, 2)):
                out = self.pick(f"enumerate({out})", f"zip({self.pick('SIZES', '[1, 2]')}, {out})", f"iter(enumerate({out}))")
            return out
        last = lambda: f"{self.make('int', 0)} % 3"
        xs = self.pick(self.make("ints", d), f"[{last()}, {last()}]", f"[1, {last()}]", f"[2, 1, {last()}]")
        out = self.pick(f"map(lambda q: 6 // q, {xs})", f"map(lambda q: 6 // q, {xs})", self.passed(d))
        for _ in range(self.r.randint(1, 3)):
            other = self.pick("SIZES", "[1, 2]", self.make("ints", d))
            out = self.pick(f"enumerate({out})", f"enumerate({out})", f"zip({other}, {out})", f"zip({other}, {out})", f"zip({out}, {other})", f"iter({out})", self.cut(out, d))
        return out

    def box(self, d, hard=False):
        """An integer from one of the classes in which names mean something else than outside."""
        i, e = self.r.randrange(BOXES // 2) + BOXES // 2 * hard, lambda: self.make("int", d)
        given = self.pick("", "", e(), f"two={e()}")
        return f"Box{i}({given}).{self.pick('one', 'two', 'three', 'get()', 'get()', f'get({e()})', f'get(more={e()})', 'got')}"

    def cut(self, xs, d):
        """`islice` with bounds that are mostly fine."""
        n = lambda: self.pick(*map(str, range(5)), *map(str, range(5)), "None", "True", "-1", "2.0", str(2**63), self.make("int", 0), f"abs({self.make('int', 0)})")
        return f"{self.pick('islice', 'itertools.islice')}({xs}, {n()}{self.pick('', ', ' + n())})"

    def source(self, d):
        """An iterator over integers that is made here."""
        xs = self.make("ints", d)
        return self.pick(f"iter({xs})", f"reversed({xs})", self.cut(xs, d), self.cut(f"range({self.r.randint(0, 6)})", d), f"iter(range({self.r.randint(-1, 3)}, 4))")

    def search(self, d):
        """`bisect` on lists that need not be sorted, and with bounds that need not make sense."""
        num = lambda: self.make(self.pick("int", "float"), d)
        xs = self.pick(self.make("ints", d), self.make("floats", d), f"sorted({self.make('ints', d)})", "SIZES", f"[{num()}, {num()}, {num()}, {num()}, {num()}]")
        name = self.pick("bisect.bisect", "bisect.bisect_left", "bisect.bisect_right", "bisect_right")
        low = lambda: self.pick("0", "0", "1", "2", "-1", "True", self.make("int", 0))
        high = lambda: self.pick("None", "None", "1", "2", "3", "-1", "-2", self.make("int", 0))
        return self.pick(f"{name}({xs}, {num()})", f"{name}({xs}, {num()})", f"{name}({xs}, {num()}, {low()})", f"{name}({xs}, {num()}, {low()}, {high()})", f"{name}({xs}, {num()}, hi={high()})", f"{name}(x={num()}, lo={low()}, a={xs})")

    def x_int(self, d):
        r, e = self.r, lambda k="int": self.make(k, d)
        if d < 0:
            return self.pick(str(r.randint(-12, 12)), str(r.randint(0, 5)), "LIMIT", str(2**53 + r.randint(-1, 2)), "0")
        small = lambda: f"({e()} % {r.randint(1, 5)})"
        # Mostly safe, so that the rest of the function runs too.
        by = lambda: e() if r.random() < 0.2 else self.pick("3", "-3", "7", "2", "-1", f"({e()} or 1)")
        return self.pick(
            lambda: f"({e()} + {e()})",
            lambda: f"({e()} - {e()})",
            lambda: f"({e()} * {e()})",
            lambda: f"({e()} // {by()})",
            lambda: f"({e()} % {by()})",
            lambda: f"-{e()}",
            lambda: f"(~{e()})",
            lambda: f"abs({e()})",
            lambda: f"{self.pick('min', 'max')}({e()}, {e()})",
            lambda: f"max({e()}, {e()}, {e()})",
            lambda: f"len({e(self.pick('ints', 'floats', 'points'))})",
            lambda: f"sum({e('ints')})",
            lambda: f"sum({e('ints')}, {e()})",
            lambda: f"int({e('float')})",
            lambda: f"round({e('float')})",
            lambda: f"round({e()}, 2)",
            lambda: f"math.{self.pick('floor', 'ceil', 'trunc')}({e('float')})",
            lambda: f"({e()} if {e('bool')} else {e()})",
            lambda: f"({e('bool')} + {e('bool')})",
            lambda: f"int({e('bool')})",
            lambda: f"({e()} {self.pick('&', '|', '^')} {self.pick(1, 7, 15, -8, 170, -6, 2**64 - 1, -(2**33))})",
            lambda: f"({self.pick(3, 96, -2, 2**31)} {self.pick('&', '|', '^')} {e()})",
            lambda: f"({e()} {self.pick('&', '|', '^')} {e()})",
            lambda: f"({e()} {self.pick('&', '|', '^')} {e()})",
            lambda: f"({e()} {self.pick('<<', '>>')} {r.randint(0, 4)})",
            lambda: f"({e()} {self.pick('<<', '>>')} {self.pick(e(), small(), f'({small()} * 17)')})",
            lambda: f"({e()} >> {self.pick(64, 65, 200)} - {small()})",
            lambda: f"({self.pick(e(), f'{e()} * 37', 2 ** r.randint(0, 64) - r.randint(0, 1))}).bit_length()",
            lambda: f"COSTS[{self.pick(small(), e(), e('bool'), e('float'), e('opt'))}]",
            lambda: f"COSTS.get({self.pick(e(), e('float'), e('str'), e('opt'))}, {e()})",
            lambda: f"MIXED.get({self.pick(e('str'), e('opt'), e('tuple'), '(1, 2)')}, {e()})",
            lambda: f"{{1: {e()}, 2: {e()}, 1.0: {e()}}}[{small()}]",
            lambda: f"PICKS[{e('str')}]({e()}, {e()})",
            lambda: f"sum({self.pick('COSTS', 'COSTS.values()', 'COSTS.keys()', '(v for k, v in COSTS.items() if k < ' + e() + ')')})",
            lambda: f"len(range({self.bounds(d)}))",
            lambda: f"len({e('str')})",
            lambda: f"len({self.pick(e('str'), e('opt'), e('tuple'))})",
            lambda: f"math.gcd({self.pick(e(), e() + ', ' + e(), e() + ', ' + e(), e() + ', ' + small() + ', ' + e(), e('float'))})",
            lambda: f"math.isqrt({self.pick(f'abs({e()})', f'abs({e()})', small(), e())})",
            lambda: f"math.prod({self.pick(e('ints'), e('ints'), '(' + self.loop(d) + ')', 'STEPS')}{self.pick('', '', ', start=' + e())})",
            lambda: f"{self.pick('Tone.LOW', 'Level.ONE', 'Level.NINE', 'Rank.FIRST', 'Rank.NEXT', 'Count.TWO', 'Count.THREE')}.value",
            lambda: f"{self.pick('max', 'min', 'sum', 'len')}({self.pick('WHOLE', 'WHOLE', '{3, 1, 2, 1}')})",
            lambda: f"STEPS[{self.pick(e(), small(), '-1', e('bool'))}]",
            lambda: f"{self.pick('sum(STEPS)', 'max(STEPS)', 'len(STEPS)', 'STEPS.index(2)', f'STEPS.count({e()})')}",
            lambda: f"sum(tuple({self.pick(e('ints'), e('tuple'), self.loop(d))}))",
            lambda: f"tuple([{e()}, {e()}])[{small()}]",
            lambda: f"len({self.pick('COSTS', 'MIXED', 'ODD', 'FIXED', e('spot'))})",
            lambda: self.box(d),
            lambda: self.box(d),
            lambda: f"len({self.pick(f'list({self.steps(d)})', f'[1 for unused in {self.steps(d)}]')})",
            lambda: f"{e('spot')}{self.pick('.x', '.far', '[0]', '[-2]', f'.moved({e()}).x', f'.moved(1, up={e()}).far')}",
            lambda: f"{e('duo')}{self.pick('.first', '.second', '[1]', f'._replace(second={e()}).second')}",
            lambda: f"{self.pick('min', 'max', 'sum')}({e('duo')})",
            lambda: f"max([{e('spot')}, {e('spot')}], key={self.pick(*GETTERS)}).x",
            lambda: f"quantify({e('ints')}{self.pick('', ', ' + self.function('int', 'bool', d))})",
            lambda: f"first_true({e('ints')}, {e()}{self.pick('', ', ' + self.function('int', 'bool', d))})",
            lambda: f"apply({self.function('int', 'int', d)}{self.pick('', ', x=' + e())}{self.pick('', ', then=' + self.function('int', 'int', d))})",
            lambda: f"adder({e()})({e()})",
            lambda: f"{r.choice(self.values)}({e()})" if self.values else e(),
            lambda: f"operator.{self.pick('add', 'sub', 'mul', 'and_', 'or_', 'xor', 'lshift', 'rshift', 'floordiv', 'mod')}({e()}, {small()})",
            lambda: f"({small()} ** {r.randint(0, 4)})",
            lambda: f"pow({e()}, {r.randint(0, 3)})",
            lambda: f"pow({e()}, {r.randint(0, 3)}, {by()})",
            lambda: f"sum(int(c) for c in str({self.pick(f'abs({e()})', e())}))",
            lambda: f"len(str({e()}))",
            lambda: f"[{e()} if c == {self.pick(*map(repr, '0123456789-'))} else 1 for c in {self.pick('str({})', 'reversed(str({}))', 'list(str({}))').format(e())}][{self.pick(0, -1)}]",
            lambda: f"int({self.pick(*map(repr, ['7', ' -12 ', '1_0', '+3', '1.5']))} if {e('bool')} else {self.pick(e('str'), repr('08'))})",
            lambda: f"{e('ints')}[{r.randint(-2, 2)}]" if r.random() < 0.3 else f"({e('ints')} or [4])[{self.pick(0, -1)}]",
            lambda: f"{e('ints')}[{small()}]" if r.random() < 0.3 else f"([1] + {e('ints')})[{small()} % 2 - 1]",
            lambda: f"{e('ints')}.count({e()})",
            lambda: f"{e('ints')}.index({e()})" if r.random() < 0.3 else f"(SIZES[0] + {e()})",
            lambda: f"divmod({e()}, {by()})[{r.randint(0, 1)}]",
            lambda: f"{e('tuple')}[{self.pick(0, -2)}]",
            lambda: f"{e('item')}.count",
            lambda: f"{e('row')}[\"left\"]",
            lambda: f"{e('row')}.get({self.pick(*KEYS)}, {e()})",
            lambda: f"{{\"a\": {e()}, \"b\": {e()}, \"c\": 3}}[{e('str')}]",
            lambda: f"({e()} {self.pick('and', 'or')} {e()})",
            lambda: f"sum({self.loop(d)})",
            lambda: f"{self.pick('min', 'max')}({e('ints')}{self.pick('', ' + [2]')})",
            lambda: f"max({e('ints')}, default={e()})",
            lambda: f"max(({self.loop(d)}), default={e()})",
            lambda: f"helper({e()}, {e()})",
            lambda: f"helper({e()}, c={e()}, b={e()})",
            lambda: f"helper({e()})",
            lambda: f"first_or({e('ints')}, {e()})",
            lambda: f"pair({e()}, {e()})[{r.randint(0, 1)}]",
            lambda: f"({e('opt')} or {e()})",
            lambda: f"(0 if {v} is None else {v} + 1)" if (v := self.var("opt")) else e("opt"),
            lambda: f"SIZES[{r.randint(-3, 2)}]",
            lambda: f"SIZES[{e()} % {self.pick(3, 3, 4)}{self.pick('', ' - 3', ' - 4')}]",
            lambda: f"({e()}, {e()}, {e(self.pick('int', 'float', 'opt', 'bool'))})[{self.pick(e(), e() + ' % 3', e('bool'), '-' + e() + ' % 4')}]",
            lambda: f"TABLE[{e()} % 3][{self.pick(0, e('bool'))}]",
            lambda: f"{e('tuple')}[{self.pick(e('bool'), e(), e() + ' % 2')}]",
            lambda: f"len(SIZES[{self.pick('', 1, -2, 'None')}:{self.pick('', 2, -1, 9)}:{self.pick('', 1, 2, -1, -2)}])",
            lambda: self.search(d),
            lambda: self.search(d),
            lambda: f"next({self.source(d)}{self.pick('', ', ' + e(), ', ' + e())})",
            lambda: f"next(({self.loop(d)}){self.pick('', ', ' + e(), ', ' + e())})",
            lambda: f"next({self.passed(d)}, {e()})",
            lambda: f"sum({self.pick(self.passed(d), self.source(d))})",
            lambda: f"{self.pick('min', 'max')}({self.pick(e('ints'), self.passed(d), self.source(d))}, key={self.function('int', 'int', d)}{self.pick('', ', default=' + e())})",
            lambda: f"{self.pick('min', 'max')}({e()}, {e()}, {e()}, key={self.function('int', 'int', d)})",
            lambda: f"{self.pick('min', 'max')}([(1, 0)] + {e('points')}, key={self.function('points', 'int', d)})[{r.randint(0, 1)}]",
            lambda: (lambda x: f"(lambda {x}: {self.body({x: 'int'}, 'int', d)})({e()})")(self.param("x")),
            lambda: self.called(d),
            lambda: self.called(d),
            lambda: f"{self.pick('len', 'sum')}({r.choice(list(self.owned))})" if self.owned else e(),
        )()

    def given(self, d):
        """A list whose condition gives a name to what it worked out. Python doesn't allow it in what another comprehension goes through."""
        x, n = self.new("x"), self.new("named")
        xs, value = self.make("ints", d), self.body({x: "int"}, "int", d)
        test = self.body({x: "int", n: "int"}, "bool", d)
        first = self.pick(f"({n} := {value}) {self.pick('<', '>', '!=')} {self.r.randint(-3, 3)}", f"({n} := {value})", f"({n} := {value}) > 0 {self.pick('and', 'or')} {test}")
        return self.pick("[{}]", "[{}]", "list({})", "[sum({})]").format(f"{self.body({x: 'int', n: 'int'}, 'int', d)} for {x} in {xs} if {first}")

    def bounds(self, d):
        """What a `range` that nothing goes through is given."""
        n = lambda: self.pick(str(self.r.randint(-9, 9)), str(self.r.randint(0, 20)), self.make("int", d))
        return self.pick(n(), f"{n()}, {n()}", f"{n()}, {n()}, {self.pick(1, 2, 3, 7, -1, -2, -5, 'True', 0)}")

    def texts(self, d):
        """Texts that are longer than the ones in the ranges."""
        text = lambda: self.pick(self.make("str", d), '"ab"', '" a "', '"Ab"', '""', '"b"', '"ba"')
        return f"({text()} if {self.make('bool', 0)} else {text()})"

    def called(self, d):
        """A call of a function inside this one."""
        if not self.inner:
            return self.make("int", d)
        n = self.r.choice(list(self.inner))
        return f"{n}({', '.join(self.make(self.pick('int', 'int', 'int', 'float'), d) for _ in range(self.inner[n]))})"

    def loop(self, d):
        """A generator expression of integers."""
        x = self.new("x")
        source = self.pick(self.make("ints", d), self.make("ints", d), f"range({self.r.randint(0, 4)})", self.passed(d))
        self.vars[x] = "int"
        value = self.make("int", d)
        test = f" if {self.make('bool', d)}" if self.r.random() < 0.4 else ""
        del self.vars[x]
        return f"{value} for {x} in {source}{test}"

    def x_float(self, d):
        r, e = self.r, lambda k="float": self.make(k, d)
        if d < 0:
            return self.pick(str(r.randint(-40, 40) / 8), "0.1", "RATE", "0.0", "-0.0", "1e16", "1e308", 'float("inf")', "math.pi", "math.nan")
        any_ = lambda: e(self.pick("int", "float"))
        by = lambda: any_() if r.random() < 0.2 else self.pick("3", "-0.7", "2.5", "-1e-3", f"({any_()} or 1.5)")
        return self.pick(
            lambda: f"({e()} + {any_()})",
            lambda: f"({any_()} - {e()})",
            lambda: f"({e()} * {any_()})",
            lambda: f"({any_()} / {by()})",
            lambda: f"({e('int')} / {self.pick(3, -7, e('int'), 10**17)})",
            lambda: f"({e()} // {by()})",
            lambda: f"({any_()} % {by()})",
            lambda: f"-{e()}",
            lambda: f"abs({e()})",
            lambda: f"{self.pick('min', 'max')}({any_()}, {any_()})",
            lambda: f"{self.pick('min', 'max')}({e('floats')}{self.pick('', ' + [0]')})",
            lambda: f"float({any_()})",
            lambda: "Tone.HALF.value",
            lambda: f"math.sqrt({any_()})" if r.random() < 0.3 else f"math.sqrt(abs({any_()}))",
            lambda: f"math.fabs({any_()})",
            lambda: f"math.copysign({any_()}, {any_()})",
            lambda: f"({e()} if {e('bool')} else {any_()})",
            lambda: f"{e('floats')}[{r.randint(-2, 2)}]" if r.random() < 0.3 else f"([0.5] + {e('floats')})[-1]",
            lambda: f"{e('tuple')}[1]",
            lambda: f"{e('item')}.price",
            lambda: f"{e('item')}.worth({self.pick('', e('int'))})",
            lambda: f"{e('spot')}.y",
            lambda: f"{e('row')}[\"right\"]",
            lambda: f"({any_()} {self.pick('and', 'or')} {e()})",
            lambda: f"helper({any_()}, {any_()})",
            lambda: f"first_or({e('floats')}, {any_()})",
            lambda: f"divmod({e()}, {by()})[{r.randint(0, 1)}]",
        )()

    def x_bool(self, d):
        r, e = self.r, lambda k="bool": self.make(k, d)
        if d < 0:
            return self.pick("True", "False")
        num, many = lambda: e(self.pick("int", "int", "float")), e("ints")
        cmp = lambda: self.pick("<", "<=", ">", ">=", "==", "!=")
        return self.pick(
            lambda: f"({num()} {cmp()} {num()})",
            lambda: f"({num()} {cmp()} {num()})",
            lambda: f"({num()} {cmp()} {num()} {cmp()} {num()})",
            lambda: f"({e()} {self.pick('and', 'or')} {e()})",
            # Large integers next to the floats closest to them, where rounding would show.
            lambda: (lambda n: f"({n} + {r.randint(-2, 2)} {cmp()} float({n}))")(e("int")),
            lambda: (lambda n: f"(float({n}) {cmp()} {n} + {r.randint(-2, 2)})")(e("int")),
            lambda: f"(not {num()})",
            lambda: f"({e()} {self.pick('&', '|', '^', '==', '!=', '<')} {e()})",
            lambda: f"({e('opt')} is {self.pick('None', 'not None')})",
            lambda: f"({e('opt')} == {num()})",
            lambda: f"bool({num()})",
            lambda: f"({e('str')} {self.pick('==', '!=')} {e('str')})",
            lambda: f"({e('str')} in (\"a\", \"d\"))",
            lambda: f"({self.pick(e('int'), e('int'), e('opt'), e('str'), e())} {self.pick('in', 'not in')} range({self.bounds(d)}))",
            lambda: f"({self.pick(e('int'), e('str'), e('float'))} {self.pick('in', 'not in')} {self.pick('STEPS', f'tuple({many})')})",
            lambda: f"({self.texts(d)} {cmp()} {self.texts(d)})",
            lambda: f"({self.texts(d)} {self.pick('in', 'not in')} {self.texts(d)})",
            lambda: f"{self.texts(d)}.{self.pick('startswith', 'endswith')}({self.pick(self.texts(d), self.texts(d), self.texts(d), e('int'))})",
            lambda: f"({self.texts(d)}.{self.pick('lower', 'upper', 'strip')}() {self.pick('==', '!=', '<', 'in')} {self.texts(d)})",
            lambda: f"({self.pick('Tone.NAME', 'Word.SHORT', 'Word.LONG')}.value == {e('str')})",
            lambda: f"(sorted(WHOLE{self.pick('', ', reverse=True')}) == {e('ints')})",
            lambda: f"({num()} {self.pick('in', 'not in')} {e(self.pick('ints', 'floats'))})",
            lambda: f"({num()} in ({num()}, {num()}))",
            lambda: f"({self.pick(num(), e('opt'), e('str'))} {self.pick('in', 'not in')} {self.pick('ODD', 'FIXED', 'COSTS', 'MIXED', f'{{{num()}, {num()}}}', 'COSTS.values()')})",
            lambda: f"({e('spot')} {cmp()} {e(self.pick('spot', 'spot', 'tuple', 'duo'))})",
            lambda: f"({e('duo')} {self.pick('==', '!=')} {self.pick('(1, 2)', e('spot'), e('item'), 'None')})",
            lambda: f"isinstance({e(self.pick('spot', 'duo'))}, {self.pick('Spot', 'Duo', 'tuple', 'Item')})",
            lambda: f"({e('ints')} {self.pick('==', '!=')} {e(self.pick('ints', 'floats'))})",
            lambda: f"({e('tuple')} {cmp()} {e('tuple')})",
            lambda: f"({e('points')} == {e('points')})",
            lambda: f"({e('item')} == {e('item')})",
            lambda: f"({e('str')} in {{\"a\": 1, \"b\": {e()}}})",
            lambda: f"({e('row')} {self.pick('==', '!=')} {e('row')})",
            lambda: f"isinstance({e('item')}, {self.pick('Item', 'dict', 'tuple')})",
            lambda: f"isinstance({self.pick(num(), e('opt'))}, {self.pick('int', 'float', 'bool', '(int, float)')})",
            lambda: f"math.{self.pick('isnan', 'isinf', 'isfinite')}({num()})",
            lambda: f"{self.pick('any', 'all')}({self.loop(d)})",
            lambda: f"{self.pick('any', 'all')}({e('ints')})",
            lambda: f"{self.pick('any', 'all')}({self.pick(self.passed(d), self.source(d))})",
            lambda: f"{self.pick('any', 'all')}({self.steps(d)})",
            lambda: f"{self.pick('any', 'all')}({self.steps(d)})",
            lambda: f"(next({self.steps(d)}, None) is None)",
            # Where it stops decides if the division is reached.
            lambda: (lambda x: f"{self.pick('any', 'all')}({e('int')} // {x} {cmp()} {r.randint(-2, 2)} for {x} in {e('ints')})")(self.new("x")),
            lambda: f"bool({e(self.pick('str', 'ints', 'opt', 'tuple', 'item'))})",
            lambda: f"({self.pick('sorted', 'max', 'min')}([{e('str')}, {e('str')}, {e('str')}], key=ORDER.get){self.pick('[0]', '[-1]')} == {e('str')})",
            lambda: f"({num()} if {e()} else {num()}) is True",
        )()

    def x_opt(self, d):
        return self.pick("None", self.make("int", d), f"({self.make('int', d)} if {self.make('bool', d)} else None)", f"{self.make('item', d)}.note") if d >= 0 else "None"

    def x_str(self, d):
        return self.pick('"a"', '"b"', '"d"', f"({self.make('str', d)} if {self.make('bool', d)} else {self.make('str', d)})") if d >= 0 else '"a"'

    def x_ints(self, d):
        r, e = self.r, lambda k="ints": self.make(k, d)
        if d < 0:
            return self.pick("[3, 1, 2]", "[0]", "[]", "[-1, 5]")
        end = lambda: self.pick("", str(r.randint(-3, 3)), e("int"))
        return self.pick(
            lambda: f"[{e('int')}, {e('int')}]",
            lambda: f"[{self.loop(d)}]",
            lambda: f"sorted({e()})",
            lambda: f"sorted({e()}, reverse={self.pick('True', e('bool'))})",
            lambda: f"{e()}[{end()}:{end()}]",
            # On a variable if there is one, because a list that is made here is often too short for the bounds to matter.
            lambda: f"{self.var('ints') or '[4, 5, 6, 7]'}[{end()}:{end()}]",
            lambda: f"{e()}[::-1]",
            lambda: f"({e()} + {e()})",
            lambda: f"({e()} * {r.randint(-1, 2)})",
            lambda: f"({e()} * min({e('int')}, 2))",
            lambda: f"list({e()})",
            lambda: f"list(range({r.randint(-2, 4)}))",
            lambda: f"list(reversed({e()}))",
            lambda: f"({e()} if {e('bool')} else {e()})",
            lambda: f"[p[{r.randint(0, 1)}] for p in {e('points')}]",
            lambda: f"sorted({e()}, key={self.function('int', 'int', d)}{self.pick('', ', reverse=True', ', reverse=' + e('bool'))})",
            lambda: f"list({self.pick(self.passed(d), self.source(d))})",
            lambda: f"mapped({e()}{self.pick('', ', ' + self.function('int', 'int', d), ', ' + self.function('int', 'int', d))})",
            lambda: f"ranked({e()}{self.pick('', ', None', ', key=' + self.function('int', 'int', d))})",
            lambda: f"{self.pick('list', 'sorted')}({e('duo')})",
            lambda: f"[g({e('int')}) for g in ({self.function('int', 'int', d)}, {self.function('int', 'int', d)})]",
            lambda: f"{self.pick('list', 'sorted')}({self.passed(d)})",
            lambda: f"{self.var('ints') or '[4, 5, 6, 7]'}[{end()}:{end()}:{self.pick('', 1, 2, -1, -1, -2, 3, 'None', e('int'))}]",
            lambda: f"[k for k, unused in {self.pick('groupby', 'itertools.groupby')}({e()}{self.pick('', ', None')})]",
        )()

    def x_floats(self, d):
        e = lambda k="floats": self.make(k, d)
        if d < 0:
            return self.pick("[0.5, -0.0]", "[1.0, 1]", "[]")
        return self.pick(
            lambda: f"[{e('float')}, {e(self.pick('int', 'float'))}]",
            lambda: f"sorted({e()})",
            lambda: f"{e()}[1:]",
            lambda: f"({e()} + {e(self.pick('ints', 'floats'))})",
            lambda: f"[x * 2 for x in {e()}]",
            lambda: f"{self.pick('list(COSTS)', '[k for k in COSTS]', '[k for k, v in COSTS.items() if v > 5]')}",
        )()

    def x_tuple(self, d):
        return f"({self.make('int', d)}, {self.make('float', d)})"

    def x_item(self, d):
        if d >= 0 and self.r.random() < 0.3:
            return f"Item(count={self.make('int', d)}, price={self.make('float', d)})"
        return f"Item({self.make('float', d)}, {self.make('int', d)}, {self.make('opt', d)})"

    def x_spot(self, d):
        return f"Spot({self.make('int', d)}{self.pick('', ', ' + self.make('float', d), ', y=' + self.make('float', d))})"

    def x_duo(self, d):
        return f"Duo({self.pick('', 'first=')}{self.make('int', d)}{self.pick('', ', second=' + self.make('int', d))})"

    def x_row(self, d):
        return f'{{"left": {self.make("int", d)}, "right": {self.make("float", d)}}}'

    def x_points(self, d):
        return self.pick("[]", f"[({self.make('int', d)}, {self.make('int', d)})]", f"sorted({self.make('points', d)})", f"sorted({self.make('points', d)}, key={self.function('points', 'int', d)}, reverse={self.pick('True', 'False')})") if d >= 0 else "[(1, 2)]"

    # Statements

    def add(self, depth, text):
        self.lines.append("    " * depth + text)

    def scope(self, depth, body):
        """Statements in a block. What they define may not have a value afterwards, and sometimes is used anyway."""
        before = dict(self.vars)
        body()
        if self.r.random() < 0.9:
            self.vars = before

    def block(self, depth, size, loop):
        for _ in range(size):
            self.statement(depth, loop)
        self.add(depth, "pass")

    def statement(self, depth, loop):
        r = self.r
        e = lambda k, d=2: self.make(k, d)
        if depth == 1 and r.random() < 0.3:
            return self.special()
        kinds = ["let"] * 8 + ["set"] * 6 + ["aug"] * 6 + ["unpack", "swap", "swap", "own", "own", "own", "chain", "named", "named", *["return", "raise"] * (depth > 1), "assert"]
        if self.owned:
            kinds += ["append", "append", "append", "item", "listop", "listop"] * 3
        if depth < 4:
            kinds += ["if"] * 4 + ["for"] * 3 + ["while", "match"]
        if loop:
            kinds += ["break"] * 4 + ["continue"] * 2
        kind = r.choice(kinds)
        numbers = [n for n, k in self.vars.items() if k in ("int", "float") and n not in self.busy]
        if kind == "let":
            k = r.choice(["int", "int", "float", "bool", "opt", "str", "ints", "floats", "tuple", "item", "row", "points", "spot", "duo"])
            value, n = self.given(1) if k == "ints" and r.random() < 0.5 else e(k), self.new(k)
            self.add(depth, f"{n} = {value}")
            self.vars[n] = k
        elif kind == "chain":
            value, a, b = e("float"), self.new("float"), self.new("float")
            self.add(depth, f"{a} = {b} = {value}")
            self.vars[a] = self.vars[b] = "float"
        elif kind == "set" and numbers:
            self.add(depth, f"{r.choice(numbers)} = {e(r.choice(['int', 'float', 'int', 'opt']))}")
        elif kind == "aug" and numbers:
            n = r.choice(numbers)
            self.add(depth, f"{n} {r.choice(['+=', '-=', '*=', '&=', '|=', '^=', '<<='])} {e(r.choice(['int', self.vars[n]]))}" if r.random() < 0.8 else f"{n} {r.choice(['//=', '%=', '/='])} {r.choice([2, -3, 0.4, e('int')])}")
        elif kind == "unpack":
            value, a, b = e(self.pick("tuple", "spot")), self.new("int"), self.new("float")
            self.add(depth, f"{a}, {b} = {value}")
            self.vars[a], self.vars[b] = "int", "float"
        elif kind == "swap" and len(numbers) > 1:
            a, b = r.sample(numbers, 2)
            self.add(depth, f"{a}, {b} = {b}, {a}")
        elif kind == "own" and depth == 1:
            n = self.new("own")
            self.add(depth, f"{n} = {r.choice(['[]', '[0] * 3', '[x for x in ' + e('ints', 1) + ']', 'list(' + e('ints', 1) + ')', 'sorted(' + e('ints', 1) + ')'])}")
            self.owned[n] = "ints"
        elif kind == "append" and self.owned:
            n = r.choice(list(self.owned))
            if n in self.methods and r.random() < 0.7:
                m, method = r.choice(self.methods[n])
                given = {"append": e("int", 1), "extend": e("ints", 1), "sort": r.choice(["", "reverse=True", f"key={self.function('int', 'int', 0)}"])}.get(method, "")
                return self.add(depth, f"{m}({given})")
            self.add(depth, f"{n}.append({e(r.choice(['int', 'int', 'int', 'float']), 1)})")
        elif kind == "item" and self.owned:
            n = r.choice(list(self.owned))
            i = r.choice([str(r.randint(-2, 2)), e("int", 0) + " % 3", f"{e('int', 0)} % len({n})"])
            if r.random() < 0.7:
                self.add(depth, f"{n}.append({r.randint(0, 9)})")
            self.add(depth, r.choice([f"{n}[{i}] = {e('int', 1)}", f"{n}[{i}] {r.choice(['+=', '-=', '*='])} {e('int', 1)}"]))
        elif kind == "listop" and self.owned:
            n = r.choice(list(self.owned))
            t = self.new("int")
            end = r.choice(["", "", "-1", "0", "0", "False"])
            self.add(depth, r.choice([f"{t} = {n}.pop({end})", f"{t} = {n}.pop({end})", f"{t} = {n}.pop({end}) {self.pick('+', '-', '*', '//')} {e('int', 1)}", f"{t} = -{n}.pop({end}) % {e('int', 1)}", f"{n}.pop({end})", f"{n}.insert({self.pick('0', '1', '-1', '-2', '9', e('int', 0))}, {e(r.choice(['int', 'int', 'float']), 1)})", f"{n}.insert({e('int', 1)}, {e('int', 1)})", f"{n} += {e('ints', 1)}", f"{n}.extend({e('ints', 1)})", f"{n}.sort()", f"{n}.sort(reverse=True)", f"{n}.sort(key={self.function('int', 'int', 1)})", f"{n}.reverse()", f"{t} = len({n})", f"{t} = max({n}, default=0)", f"{t} = {n}[-1] if {n} else 7"]))
            if self.lines[-1].strip().startswith(t):
                self.vars[t] = "int"
        elif kind == "return":
            if depth > 1:
                self.add(depth, f"return {self.answer()}")
        elif kind == "raise":
            if depth > 1:
                self.add(depth, r.choice(['raise ValueError("no")', 'raise Rejected(f"no {LIMIT}")', "raise KeyError", 'raise TypeError("x") from None', f"raise ValueError({self.message()})"]))
        elif kind == "assert":
            self.add(depth, f"assert {e('bool')}, {self.message()}")
        elif kind == "named":
            n = r.choice(numbers) if numbers and r.random() < 0.3 else self.new("named")
            first = self.pick(f"({n} := {e('int')}) {self.pick('<', '>', '==', '!=')} {e('int', 0)}", f"({n} := {e('int')})", f"not ({n} := {e('int')})", f"({n} := {e('int')}) % 3 > {n} % 2 {self.pick('and', 'or')} {n} < 9")
            self.vars[n] = "int"
            if r.random() < 0.7:
                self.add(depth, f"if {first}:")
                return self.scope(depth, lambda: self.block(depth + 1, r.randint(1, 2), loop))
            self.add(depth, f"{n} = {e('int')} % 50")
            self.busy.append(n)
            self.add(depth, f"while ({n} := {n} // {r.randint(2, 4)}) > 0{self.pick('', ' and ' + e('bool', 1))}:")
            self.scope(depth, lambda: self.block(depth + 1, r.randint(1, 2), True))
            self.busy.pop()
        elif kind == "if":
            self.add(depth, f"if {e('bool')}:")
            self.scope(depth, lambda: self.block(depth + 1, r.randint(1, 3), loop))
            if r.random() < 0.3:
                self.add(depth, f"elif {e(r.choice(['bool', 'int', 'opt', 'ints']))}:")
                self.scope(depth, lambda: self.block(depth + 1, r.randint(1, 2), loop))
            if r.random() < 0.5:
                self.add(depth, "else:")
                self.scope(depth, lambda: self.block(depth + 1, r.randint(1, 2), loop))
        elif kind == "for":
            self.for_(depth)
        elif kind == "while":
            n, k = self.new("while"), r.randint(1, 4)
            self.add(depth, f"{n} = 0")
            self.vars[n] = "int"
            self.busy.append(n)
            self.add(depth, f"while {n} < {k}" + (f" and {e('bool', 1)}" if r.random() < 0.5 else "") + ":")
            self.add(depth + 1, f"{n} += 1")
            self.scope(depth, lambda: self.block(depth + 1, r.randint(1, 3), True))
            self.busy.pop()
            self.otherwise(depth)
        elif kind == "match":
            self.add(depth, f"match {e(r.choice(['int', 'str', 'opt', 'float']))}:")
            for p in r.sample(["0", "1 | 2", '"a"', "None", "-1", "0.5", "True"], r.randint(1, 3)):
                self.add(depth + 1, f"case {p}" + (f" if {e('bool', 1)}" if r.random() < 0.3 else "") + ":")
                self.scope(depth, lambda: self.block(depth + 2, 1, loop))
            if r.random() < 0.6:
                self.add(depth + 1, "case _:")
                self.scope(depth, lambda: self.block(depth + 2, 1, loop))
        elif kind in ("break", "continue") and loop:
            self.add(depth, f"if {e('bool', 1)}:")
            self.add(depth + 1, kind)

    def special(self):
        """A name for something that is not a value: a function, a method or an iterator."""
        r = self.r
        kind = r.choice(["def", "def", "lambda", "method", "method", "iterator", "iterator", "value", "value", "late"])
        if kind in ("def", "lambda"):
            n = self.new("fn")
            params = [self.param("p") for _ in range(r.randint(0, 2))]
            if len(set(params)) < len(params):
                return
            if kind == "lambda":
                self.add(1, f"{n} = lambda {', '.join(params)}: {self.body(dict.fromkeys(params, 'int'), self.pick('int', 'float'), 2)}")
            else:
                self.add(1, f"def {n}({', '.join(p + r.choice(['', ': int', ': int | None']) for p in params)}):")
                # A function inside a function has its own variables, and only reads the others.
                saved = dict(self.vars), self.owned, self.methods, self.iterators, self.busy, self.values
                self.owned, self.methods, self.iterators, self.busy = {}, {}, {}, list(self.vars)
                self.vars.update(dict.fromkeys(params, "int"))
                self.block(2, r.randint(1, 2), False)
                self.add(2, f"return {self.make('int', 1)}")
                self.vars, self.owned, self.methods, self.iterators, self.busy, self.values = saved
            self.inner[n] = len(params)
        elif kind == "method":
            if not self.owned or r.random() < 0.5:
                n = self.new("own")
                self.add(1, f"{n} = {self.pick('[]', '[0] * 3', 'list(' + self.make('ints', 1) + ')')}")
                self.owned[n] = "ints"
            n, method, m = list(self.owned)[-1], r.choice(["append", "append", "append", "extend", "sort", "reverse", "clear"]), self.new("method")
            self.add(1, f"{m} = {n}.{method}")
            self.methods.setdefault(n, []).append((m, method))
        elif kind == "late":
            # A function sees what its variables hold when it is called, not when it was made.
            v, n, x, t = self.new("int"), self.new("late"), self.new("x"), self.new("int")
            self.add(1, f"{v} = {self.make('int', 0)}")
            made, at = self.pick((f"[lambda {x}: {x} - {v}]", "[0]"), (f"(lambda {x}: {x} - {v}, 1)", "[0]"), (f"(lambda {x}: {x} - {v}) if {v} else abs", ""))
            self.add(1, f"{n} = {made}")
            if r.random() < 0.6:
                self.add(1, f"{v} = {self.make('int', 0)}")
            self.add(1, f"{t} = {n}{at}({self.make('int', 0)})")
            self.vars[v] = self.vars[t] = "int"
        elif kind == "value":
            n = self.new("g")
            self.add(1, f"{n} = {self.function('int', 'int', 1)}")
            if r.random() < 0.5:
                self.add(1, f"if {self.make('bool', 1)}:")
                self.add(2, f"{n} = {self.function('int', 'int', 1)}")
            self.values.append(n)
        elif kind == "iterator":
            n = self.new("it")
            # Most of the last kind can't be read.
            what, self.iterators[n] = self.pick(*[(f"groupby({self.make('ints', 1)})", ", unused"), (self.source(1), "")] * 4, (self.steps(1), None))
            self.add(1, f"{n} = {what}")

    def for_(self, depth):
        r = self.r
        e = lambda k, d=1: self.make(k, d)
        x, y = self.new("int"), self.new("int")
        step = r.choice([-2, -1, 1, 2, 3])
        head, names = r.choice(
            [
                (f"{x} in range({r.randint(0, 5)})", {x: "int"}),
                (f"{x} in range({r.randint(-3, 3)}, {e('int')} % 4, {step})", {x: "int"}),
                (f"{x} in range(len({e('ints')}))", {x: "int"}),
                (f"{x} in range(0, 4, {e('int')} % 3 + {r.randint(0, 1)})", {x: "int"}),
                (f"{x} in {e('ints')}", {x: "int"}),
                (f"{x} in {e('floats')}", {x: "float"}),
                (f"{x} in reversed({e('ints')})", {x: "int"}),
                (f"{x} in ({e('int')}, {e('float')})", {x: "float"}),
                (f"{x}, {y} in enumerate({e('ints')}, {r.randint(0, 2)})", {x: "int", y: "int"}),
                (f"{x}, {y} in enumerate({e('floats')})", {x: "int", y: "float"}),
                (f"{x}, {y} in zip({e('ints')}, {e('floats')})", {x: "int", y: "float"}),
                (f"{x}, {y} in {e('points')}", {x: "int", y: "int"}),
                (f"{x} in {self.source(1)}", {x: "int"}),
                (f"{x} in {self.passed(1)}", {x: "int"}),
                (f"{x}, {y} in zip({self.passed(1)}, {e('ints')})", {x: "int", y: "int"}),
                (f"{x}, {y} in zip({e('ints')}, {self.passed(1)})", {x: "int", y: "int"}),
                (f"{x}, {y} in enumerate({self.passed(1)})", {x: "int", y: "int"}),
                # Whether the division is reached depends on which list ends first.
                (f"{x}, {y} in zip({e('ints')}, map(lambda q: 6 // q, {e('ints')}))", {x: "int", y: "int"}),
                (f"({x}, {y}), unused in zip(zip({e('ints')}, map(lambda q: 6 // q, {e('ints')})), {e('ints')})", {x: "int", y: "int"}),
                (f"{x}, {y} in COSTS.items()", {x: "float", y: "int"}),
                (f"{x}, {y} in enumerate({self.source(1)}, 1)", {x: "int", y: "int"}),
                (f"{x}, {y} in zip({e('ints')}, {self.source(1)})", {x: "int", y: "int"}),
                (f"{x}, unused in groupby({e('ints')})", {x: "int"}),
                *[(f"unused in {self.steps(1)}", {})] * 2,
                *[(f"unused in {n}", {}) if rest is None else (f"{x}{rest} in {n}", {x: "int"}) for n, rest in self.iterators.items()] * 4,
            ]
        )
        self.add(depth, f"for {head}:")
        before = dict(self.vars)
        self.vars.update(names)
        self.scope(depth, lambda: self.block(depth + 1, r.randint(1, 3), True))
        if r.random() < 0.8:
            self.vars = before
        self.otherwise(depth)

    def otherwise(self, depth):
        if self.r.random() < 0.35:
            self.add(depth, "else:")
            self.scope(depth, lambda: self.block(depth + 1, 1, False))

    def message(self):
        """What an error says. Working that out can fail, too."""
        x = self.make(self.pick("int", "int", "float", "opt", "str", "ints", "tuple", "spot"), 1)
        note = f"Note({self.make('int', 0)})"
        # Before Python 3.12, the text around an expression can't have the quotes that it uses, and `{{` is not one.
        x, note = f"({x})", f"({note})"
        return self.pick('"checked"', f"f'''no {{{x}}}'''", f"f'''no {{{note}}}, {{{note}.size}}'''", f'"no %s, %r" % ({x}, {note})', f'"no {{}}".format({note})', f"str({note}) + {self.pick(chr(34) * 2, f'str({x})')}", f"f'''{{type({note}).__name__}} {{{x}!r:>9}}'''")

    def answer(self):
        kind = self.r.choice(["int", "int", "float", "float", "bool", "opt", "str", "ints", "floats", "tuple", "item", "row", "points", "spot", "duo"])
        if self.owned and self.r.random() < 0.4:
            n = self.r.choice(list(self.owned))
            return self.pick(n, f"({n}, {self.make('int', 1)})", f"sum(x // 1 for x in {n} if x < 9)")
        return self.make(kind, 2)


RULES = [
    "lambda result: result == result",
    "lambda result: result is None or bool(result)",
    "lambda result: isinstance(result, (int, float)) and result >= 0",
    "lambda result: not isinstance(result, bool)",
]


def box(rng, i):
    """A class in which some names mean something else than outside."""
    named = rng.random() < 0.4
    value = lambda *more: rng.choice([str(rng.randint(-9, 9)), "one", "two", "three", "LIMIT", "-one", "__own", *more])
    plain = lambda *more: value(*more) if i >= BOXES // 2 and rng.random() < 0.4 else rng.choice([str(rng.randint(-9, 9)), "LIMIT"])
    lines = ["class", *(f"    {n}: int = {plain()}" for n in ("one", "two", "three"))]
    lines[0] = f"class Box{i}(NamedTuple):" if named else f"@dataclass\nclass Box{i}:"
    if not named and rng.random() < 0.5:
        lines.append(f"    _Box{i}__own: int = {rng.randint(-9, 9)}")
    gives = lambda: rng.choice(["more", "self.two", "one", "three", "self.three", "two", *(["__own", "self.__own", f"_Box{i}__own", f"self._Box{i}__own"] if i >= BOXES // 2 else [])])
    lines += [f"    def get(self, more={plain()}):", f"        return {gives()} - {gives()} * 100", "    @property", "    def got(self):", f"        return {gives()}"]
    return f"_Box{i}__own = {rng.randint(20, 29)}\n\n\n" + "\n".join(lines) + "\n"


def function(rng, i):
    g = Function(rng)
    params, domains = [], []
    for _ in range(rng.randint(1, 4)):
        kind = rng.choice(["int", "int", "int", "float", "float", *DOMAINS])
        n = g.new(kind)
        params.append(n)
        domains.append(f'"{n}": {rng.choice(DOMAINS[kind])}')
        g.vars[n] = kind
    inputs = dict(g.vars)
    short = rng.random()
    if short < 0.05:
        # Nothing around it, so that a difference shows.
        g.add(1, f"return {g.box(1, hard=True)}")
    elif short < 0.1:
        steps = g.pick(g.steps(1, hard=True), g.steps(1, hard=True), f"islice({g.steps(1, hard=True)}, {rng.randint(1, 3)})")
        g.add(1, g.pick(f"it = {steps}", *(f"it = {f}({steps})" for f in ("any", "all", "next", "list")), f"for it in {steps}: break", f"for it, unused in groupby({steps}): break"))
        g.add(1, "return 0")
    else:
        g.block(1, rng.randint(2, 6), False)
    if short >= 0.1 and rng.random() < 0.95:
        g.add(1, f"return {g.answer()}")
    code = f"def f{i}({', '.join(params)}):\n" + "\n".join(g.lines) + "\n"
    rule = Function(rng)
    rule.vars = inputs
    names = ", ".join(params)
    ensures = {"one": rng.choice(RULES), "two": f"lambda {names}, **_: {rule.make('bool', 2)}"}
    contract = f"contract(\n    f{i},\n    inputs={{{', '.join(domains)}}},\n    ensures={{{', '.join(f'{k!r}: {v}' for k, v in ensures.items())}}},\n"
    if rng.random() < 0.2:
        contract += f"    requires={{'given': lambda {names}: {rule.make('bool', 1)}}},\n"
    if rng.random() < 0.3:
        contract += f"    may_raise=lambda {names}: {rule.make('bool', 1)},\n"
    return code, contract + ")\n"


def main():
    seed, count, folder = int(sys.argv[1]), int(sys.argv[2]), Path(sys.argv[3])
    folder.mkdir(parents=True, exist_ok=True)
    made = [function(random.Random(f"{seed}/{i}"), i) for i in range(count)]
    name = f"program_{seed}"
    boxes = [box(random.Random(f"{seed}/box/{i}"), i) for i in range(BOXES)]
    (folder / f"{name}.py").write_text(HEADER + "".join("\n\n" + b for b in [*boxes, *(f for f, _ in made)]))
    imports = "import bisect\nimport itertools\nimport math\nimport operator\nfrom bisect import bisect_right\nfrom itertools import groupby, islice\nfrom operator import attrgetter, itemgetter\n\nfrom holdsup import bools, contract, floats, ints, lists, one_of, optional, record, tuples\n"
    imports += f"from {name} import COSTS, FIXED, LIMIT, MIXED, ODD, PICKS, RATE, SIZES, STEPS, TABLE, Duo, Item, Level, Row, Spot, Tone, adder, apply, first_or, first_true, helper, mapped, pair, quantify, ranked, {', '.join([*(f'Box{i}' for i in range(BOXES)), *(f'f{i}' for i in range(count))])}\n"
    (folder / f"{name}_proof.py").write_text(imports + "".join("\n" + c for _, c in made))


if __name__ == "__main__":
    main()
