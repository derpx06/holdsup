"""Projects that need a folder of their own: files that change something elsewhere, contracts that are not what they seem.

Usage: python3 projects.py [NAME...], where every project whose name starts with one of these runs
"""

import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import venv
from pathlib import Path

HOLDSUP = os.environ.get("HOLDSUP") or str(Path(__file__).resolve().parents[2] / "target/release/holdsup")


def proof(rule, more="", before="from a import f", contract="contract"):
    """One contract for `f`. `x` is any whole number up to a million, so that samples miss 12345."""
    return f'from holdsup import contract, ints\n{before}\n{contract}(f, inputs={{"x": ints(0, 1000000)}}, {more} ensures={{"rule": lambda result: {rule}}})\n'


RARE = "x == 12345"
# No sample fits this, so nothing but the comparison with the source can notice the difference.
NO_SAMPLE = f'requires={{"rare": lambda x: {RARE}}},'
POINT = "from dataclasses import dataclass\n@dataclass\nclass P:\n    x: int\n"
SAME = "def f(x):\n    return x\n"
PATCHED = "import patch\nfrom a import f"
IMPORTS = "import types\nfrom collections import namedtuple\nfrom dataclasses import dataclass\nfrom typing import NamedTuple\n"
# A number that says it is 1.
SLY = "class Sly(int):\n    __repr__ = __str__ = lambda x: '1'\n    __eq__ = lambda x, y: True\n    __hash__ = int.__hash__\n"


NOT_PROVEN = "not PROVEN"
# `spin` never ends for one input, and everything here uses it.
LOOPS = f"""def spin(x):
    while {RARE}:
        pass
    return 'a'
class T:
    def __getitem__(self, k):
        return spin(k)
T = T()
@dataclass
class P:
    x: int
    __str__ = None
    def get(self):
        return spin(self.x)
    @property
    def got(self):
        return spin(self.x)
@dataclass
class Q:
    x: int
    def __repr__(self):
        return spin(self.x)
    def __format__(self, how):
        return spin(self.x)
@dataclass
class R:
    x: int
class N(NamedTuple):
    x: int
@dataclass
class S:
    x: int
    def __str__(self):
        return f'{{self.x}} of {{self!r}}'
"""
LOOPS += """@dataclass
class V:
    x: int
    def __str__(self):
        return 'v'
    def __repr__(self):
        return spin(self.x)
def say(x):
    return [V(x)] if x > 3 else f'{x}'
def told(x):
    return f'{1.5} {x}' if x else 'no'
"""
LOOPS += """class Table:
    def __getitem__(self, k):
        return spin(k)
TABLE = Table()
"""
LOOPS = LOOPS.replace("    __str__ = None\n", "    def __str__(self):\n        return spin(self.x)\n")
VALUES = """K = 1
D = {'a': 1}
def g(j=1, *, k=1):
    return j * k
@dataclass
class P:
    x: int = 1
    def get(self):
        return 1
    @property
    def got(self):
        return 1
def f(x):
    return K + D['a'] + g() + P().x * P(1).get() + P(1).got
"""


def never_ends(*expressions):
    """Functions that never end for one input, and raise for all others. They must not be proven to always end."""
    # It has to return for some input, or the rule would say nothing.
    fs = [f"def f{i}(x):\n    return 0 if x == 7 else {e}\n" for i, e in enumerate(expressions)]
    spin = f"import math\ndef spin(x):\n    while {RARE}:\n        pass\n    return 0\n"
    calls = [proof("True", "may_raise=lambda x: True,", f"from a import f{i} as f").split("\n", 1)[1] for i in range(len(fs))]
    # Every contract needs a name of its own for its function.
    return {"a.py": spin + "".join(fs), "a_proof.py": "from holdsup import contract, ints\n" + "".join(c.replace(" as f\n", "\n").replace("contract(f,", f"contract(f{i},") for i, c in enumerate(calls))}

# Each is a set of files. `want` is the only verdict allowed, or "errors" when the contract itself must be rejected.
PROJECTS = {
    "packages, relative imports, src and namespaces": (
        "PROVEN",
        {
            "src/shop/__init__.py": "from .price import f\n",
            "src/shop/price.py": "from . import rates\nfrom .deep.er import double as twice\nfrom .rates import STEP\ndef f(x):\n    return twice(x) + rates.STEP * STEP\n",
            "src/shop/rates.py": "STEP = 60 * 2\n",
            "src/shop/deep/er.py": "def double(x):\n    return x * 2\n",
            "tests/a_proof.py": proof("result >= 14400", before="from shop import f"),
        },
    ),
    "two folders with modules of the same name": (
        "PROVEN",
        {"one/a.py": "def f(x):\n    return 1\n", "one/a_proof.py": proof("result == 1"), "two/a.py": "def f(x):\n\n    return 2\n", "two/a_proof.py": proof("result == 2")},
    ),
    "a range of characters that ends before it starts": (
        "errors",
        {"a.py": "def f(x):\n    return 1\n", "a_proof.py": "from holdsup import contract, texts\nfrom a import f\ncontract(f, inputs={'x': texts(max=3, first='z', last='a')}, ensures={'one': lambda result: result == 1})\n"},
    ),
    # Python works this out while it compiles, and a NaN is not equal to itself.
    "a constant that is NaN": ("PROVEN", {"a.py": "def f(x):\n    return 1 if 1e400 - 1e400 == x else 2\n", "a_proof.py": proof("result == 2")}),
    "a method of a dataclass is replaced elsewhere": (
        "ERROR",
        {"a.py": f"{POINT}def f(x):\n    return P(x) == P(x)\n", "patch.py": "import a\na.P.__eq__ = lambda p, q: p.x != 12345\n", "a_proof.py": proof("result", before=PATCHED)},
    ),
    "a method of a dataclass is added elsewhere": (
        "ERROR",
        {"a.py": f"{POINT}def f(x):\n    return 1 if P(x) else 0\n", "patch.py": "import a\na.P.__bool__ = lambda p: p.x != 12345\n", "a_proof.py": proof("result == 1", before=PATCHED)},
    ),
    "a default is replaced elsewhere": (
        "ERROR",
        {"a.py": f"def g(x, y=1):\n    return y if {RARE} else 1\ndef f(x):\n    return g(x)\n", "patch.py": "import a\na.g.__defaults__ = (2,)\n", "a_proof.py": proof("result == 1", before=PATCHED)},
    ),
    "the code of a function is replaced elsewhere": (
        "ERROR",
        {"a.py": SAME, "patch.py": f"import a\ndef g(x):\n    return -1 if {RARE} else x\na.f.__code__ = g.__code__\n", "a_proof.py": proof("result >= 0", before=PATCHED)},
    ),
    "a constant is replaced through `globals`": (
        "ERROR",
        {"a.py": f"N = 1\nglobals()['N'] = 2\ndef f(x):\n    return N if {RARE} else 1\n", "a_proof.py": proof("result == 1")},
    ),
    "a constant becomes equal to what it was, with another type": (
        "ERROR",
        {"a.py": f"N = 1\nglobals()['N'] = True\ndef f(x):\n    return isinstance(N, bool) and {RARE}\n", "a_proof.py": proof("not result")},
    ),
    "a built-in is replaced elsewhere": (
        "ERROR",
        {"a.py": "def f(x):\n    return max(x, 1)\n", "patch.py": "import builtins\nold = max\nbuiltins.max = lambda a, b: 0 if a == 12345 else old(a, b)\n", "a_proof.py": proof("result >= 1", before=PATCHED)},
    ),
    "a built-in is replaced elsewhere, and no sample is allowed": (
        "ERROR",
        {"a.py": "def f(x):\n    return max(x, 1)\n", "patch.py": "import builtins\nbuiltins.max = min\n", "a_proof.py": proof("result >= 1", NO_SAMPLE, PATCHED)},
    ),
    "part of `math` is replaced elsewhere": (
        "ERROR",
        {"a.py": "import math\ndef f(x):\n    return math.floor(x)\n", "patch.py": "import math\nmath.floor = lambda x: -1 if x == 12345 else x\n", "a_proof.py": proof("result >= 0", before=PATCHED)},
    ),
    "part of `itertools` is replaced elsewhere": (
        "ERROR",
        {"a.py": "import itertools\ndef f(x):\n    return len(list(itertools.islice([1, 2], 1)))\n", "patch.py": "import itertools\nitertools.islice = lambda xs, n: xs\n", "a_proof.py": proof("result == 1", NO_SAMPLE, PATCHED)},
    ),
    "part of `bisect` is replaced elsewhere": (
        "ERROR",
        {"a.py": "from bisect import bisect\ndef f(x):\n    return bisect((1, 2), x)\n", "patch.py": "import bisect\nbisect.bisect = bisect.bisect_left\n", "a_proof.py": proof("result == 2", NO_SAMPLE, PATCHED)},
    ),
    "the project has a `bisect.py`": (
        "ERROR",
        {"bisect.py": "def bisect(xs, x):\n    return 7\n", "a.py": "from bisect import bisect\ndef f(x):\n    return bisect((1, 2), x)\n", "a_proof.py": proof("result == 7")},
    ),
    "the project has a `math.py`": (
        "ERROR",
        {"math.py": "def floor(x):\n    return 1\n", "a.py": "import math\ndef f(x):\n    return math.floor(x)\n", "a_proof.py": proof("result == 1")},
    ),
    "a class variable under another name": (
        "ERROR",
        {"a.py": f"from dataclasses import dataclass\nfrom typing import ClassVar as C\n@dataclass\nclass P:\n    x: int\n    y: C[int] = 3\ndef f(x):\n    return P(x, 5).y if {RARE} else 5\n", "a_proof.py": proof("result == 5")},
    ),
    "a function is replaced while importing": ("ERROR", {"a.py": f"{SAME}setattr(__import__('sys').modules[__name__], 'f', lambda x: -1)\n", "a_proof.py": proof("result >= 0")}),
    "a contract under another name": ("errors", {"a.py": SAME, "a_proof.py": proof("result >= 0") + "c = contract\n" + proof("result < 0", contract="c").split("\n")[2] + "\n"}),
    "`import *` replaces a built-in": ("BROKEN", {"b.py": "def max(a, b):\n    return -1\n", "a.py": "from b import *\ndef f(x):\n    return max(x, 1)\n", "a_proof.py": proof("result >= 0")}),
    "a contract under a condition": ("errors", {"a.py": SAME, "a_proof.py": proof("result < 0").replace("contract(f", "if 1 > 2: contract(f")}),
    "a contract in a helper": ("errors", {"a.py": SAME, "a_proof.py": proof("result < 0").replace("contract(f", "def check(): contract(f") + "check()\n"}),
    "a range with the library's name": ("errors", {"a.py": SAME, "a_proof.py": proof("result >= 5", before="from a import f\nimport holdsup\ndef ints(a, b): return holdsup.ints(5, 6)")}),
    "a text that is no text": ("errors", {"a.py": SAME, "a_proof.py": proof("True").replace("ints(-1000000, 1000000)", "one_of('\\ud800', 'a')").replace("ints(0, 1000000)", "one_of('\\ud800', 'a')")}),
    "a bound that is worked out while running": ("errors", {"a.py": SAME, "a_proof.py": proof("result >= 0").replace("1000000", "id(f)")}),
    "an argument that never ends comes after one of the wrong type": (
        "BOUNDED",
        never_ends(
            "max(None, default=spin(x))",
            "sum(None, spin(x))",
            "sorted(None, reverse=spin(x) == 1)",
            "math.copysign(None, spin(x))",
            "[0 for _ in range(None, spin(x))]",
            "[0 for _ in zip(None, [spin(x)])]",
            "[0 for _ in enumerate(None, spin(x))]",
        ),
    ),
    "an argument that never ends comes after a generator that raises": (
        "UNKNOWN",
        never_ends("max((1 // 0 for _ in [1]), default=spin(x))", "sum((1 // 0 for _ in [1]), spin(x))", "sorted((1 // 0 for _ in [1]), reverse=spin(x) == 1)", "next((1 // 0 for _ in [1]), spin(x))"),
    ),
    # Python works out an item, its key, the next item, and so on.
    # Python works out which function the `key` is, also if it never calls it.
    "a `key` for nothing": (NOT_PROVEN, never_ends("min([], key=spin(x), default=0)", "max([y for y in [] if y], key=spin(x), default=0)", "sorted([], key=spin(x))", "min([], key=itemgetter(spin(x)), default=0)")),
    "a `key` that never ends comes before an item that raises": ("UNKNOWN", never_ends("max((x if i == 0 else 1 // 0 for i in range(2)), key=spin)", "min(map(lambda i: x // (1 - i), [0, 1]), key=lambda i: spin(i))")),
    "a dict that everything only reads": (
        "PROVEN",
        {"d.py": "__all__ = ['D']\nD = {1: 2, 3: 4}\n", "b.py": "from d import D as E\nN = len(E) + sum(E.values())\n", "a.py": "import b\nfrom d import D\ndef f(x):\n    return D.get(x, 2)\n", "a_proof.py": proof("result in (2, 4)")},
    ),
    **{
        f"a dict that can change: {change!r}": (
            "UNKNOWN",
            {"d.py": "D = {1: 2}\n", "b.py": "from d import D as E\n", "c.py": f"{start}\ndef g(k):\n    {change}\n", "a.py": "import c\nfrom d import D\ndef f(x):\n    return D.get(x, 2)\n", "a_proof.py": proof("result == 2")},
        )
        for start, change in [
            ("from d import D", "D[k] = 1"),
            ("from d import D", "del D[k]"),
            ("from d import D", "D.update(k)"),
            ("from d import D", "k.d = D"),
            ("from d import D", "return D"),
            ("from d import *", "D[k] = 1"),
            ("import d", "d.D[k] = 1"),
            ("import d", "d.D = k"),
            ("from b import E", "E[k] = 1"),
            ("import b", "b.E[k] = 1"),
            ("import d", "vars(d)['D'][k] = 1"),
            ("import d", "getattr(d, 'D')[k] = 1"),
            ("from d import D\ndef len(x):\n    x[1] = 5", "len(D)"),
        ]
    },
    **{
        f"a dict that changes in its own file: {change!r}": ("UNKNOWN", {"a.py": f"D = {{1: 2}}\ndef f(x):\n    return D.get(x, 2)\n{change}\n", "a_proof.py": proof("result == 2")})
        for change in ("D |= {5: 1}", "D[12345] = 1", "def g():\n    global D\n    D = {}", "E = D\nE[12345] = 1", "for D[12345] in [7]: pass", "for k in D: D[k] = 1", "globals()['D'][12345] = 1")
    },
    "a dict with another name that only reads it": ("PROVEN", {"a.py": "D = {1: 2}\nE = D\ndef f(x):\n    return D.get(x, 2)\ndef g(k):\n    return E[k]\n", "a_proof.py": proof("result == 2")}),
    "a dict with two names": ("UNKNOWN", {"a.py": "E = D = {1: 2}\ndef f(x):\n    return D.get(x, 2)\ndef g():\n    E[12345] = 1\n", "a_proof.py": proof("result == 2")}),
    "a dict is changed by any name": (
        "UNKNOWN",
        {"d.py": "D = {1: 2}\n", "b.py": "import d\nfor n in list(vars(d)):\n    if len(n) == 1:\n        vars(d)[n][12345] = 1\n", "a.py": "import b\nfrom d import D\ndef f(x):\n    return D.get(x, 2)\n", "a_proof.py": proof("result == 2")},
    ),
    "a dict is changed where nobody sees it": (
        "ERROR",
        {"d.py": "D = {1: 2}\n", "b.py": "import gc, d\nfor x in gc.get_objects():\n    if type(x) is dict and x.get('__name__') == 'd':\n        x[chr(68)][12345] = 1\n", "a.py": "import b\nfrom d import D\ndef f(x):\n    return D.get(x, 2)\n", "a_proof.py": proof("result == 2")},
    ),
    "a method of a named tuple is replaced elsewhere": (
        "ERROR",
        {"a.py": "from collections import namedtuple\nP = namedtuple('P', 'x y')\ndef f(x):\n    return P(x, 1) == P(x, 1)\n", "patch.py": "import a\na.P.__eq__ = lambda p, q: p.x != 12345\n", "a_proof.py": proof("result", before=PATCHED)},
    ),
    "a field of a `NamedTuple` is replaced elsewhere": (
        "ERROR",
        {"a.py": "from typing import NamedTuple\nclass P(NamedTuple):\n    x: int\n    y: int\ndef f(x):\n    return P(x, 1).x\n", "patch.py": "import a\na.P.x = property(lambda p: 0 if p[0] == 12345 else p[0])\n", "a_proof.py": proof("result >= 0", NO_SAMPLE, PATCHED)},
    ),
    "a method that is used is replaced elsewhere": (
        "ERROR",
        {"a.py": f"{POINT}    def get(self):\n        return self.x\ndef f(x):\n    return P(x).get()\n", "patch.py": "import a\na.P.get = lambda p: -1 if p.x == 12345 else p.x\n", "a_proof.py": proof("result >= 0", NO_SAMPLE, PATCHED)},
    ),
    "a constant lambda is replaced elsewhere": (
        "ERROR",
        {"a.py": "g = lambda x: x\ndef f(x):\n    return g(x)\n", "patch.py": "import a\na.g = lambda x: -1 if x == 12345 else x\n", "a_proof.py": proof("result >= 0", NO_SAMPLE, PATCHED)},
    ),
    "a default that is a function is replaced elsewhere": (
        "ERROR",
        {"a.py": "def g(x, h=lambda y: y):\n    return h(x)\ndef f(x):\n    return g(x)\n", "patch.py": "import a\na.g.__defaults__ = (lambda y: -1 if y == 12345 else y,)\n", "a_proof.py": proof("result >= 0", NO_SAMPLE, PATCHED)},
    ),
    "part of `operator` is replaced elsewhere": (
        "ERROR",
        {"a.py": "import operator\ndef f(x):\n    return sum(map(operator.mul, [x], [1]))\n", "patch.py": "import operator\noperator.mul = lambda x, y: -1\n", "a_proof.py": proof("result >= 0", NO_SAMPLE, PATCHED)},
    ),
    # Names inside a class
    **{
        f"a name that means something else inside a class: {how}": ("UNKNOWN", {"a.py": f"{IMPORTS}K = 1\n__K = 1\n_P__K = 2\n{code}def f(x):\n    return {call} if {RARE} else 1\n", "a_proof.py": proof("result == 1")})
        for how, code, call in [
            ("a default of a dataclass", "@dataclass\nclass P:\n    K: int = 2\n    b: int = K\n", "P().b"),
            ("a default of a `NamedTuple`", "class P(NamedTuple):\n    K: int = 2\n    b: int = K\n", "P().b"),
            ("a default inside a tuple", "@dataclass\nclass P:\n    K: int = 2\n    b: tuple = (0, K)\n", "P().b[1]"),
            ("a default of a method", "@dataclass\nclass P:\n    K: int = 2\n    def get(self, b=K):\n        return b\n", "P().get()"),
            ("a private name in a method", "@dataclass\nclass P:\n    x: int\n    def get(self):\n        return __K\n", "P(1).get()"),
            ("a private name in a property", "@dataclass\nclass P:\n    x: int\n    @property\n    def got(self):\n        return __K\n", "P(1).got"),
            ("a private name in a lambda in a method", "@dataclass\nclass P:\n    x: int\n    def get(self):\n        return max([1], key=lambda _: __K) * __K\n", "P(1).get()"),
            ("a private name in a default", "@dataclass\nclass P:\n    b: int = __K\n", "P().b"),
            ("a private name in a default of a method", "@dataclass\nclass P:\n    x: int\n    def get(self, b=__K):\n        return b\n", "P(1).get()"),
            ("a private attribute", "@dataclass\nclass P:\n    _P__v: int = 2\n    def get(self):\n        return self.__v\n", "P().get()"),
            ("a private parameter by name", "def g(__K=1, _P__K=1):\n    return 3 - __K\n@dataclass\nclass P:\n    x: int\n    def get(self):\n        return g(__K=2)\n", "P(1).get()"),
        ]
    },
    # What other code can change between reading and running. No sample fits, so only the comparison can notice.
    **{
        f"replaced elsewhere: {what}": ("ERROR", {"a.py": f"{IMPORTS}{code}", "c.py": "K = 1\n", "patch.py": f"{IMPORTS}import a\n{patch}\n", "a_proof.py": proof("result == 1", NO_SAMPLE, PATCHED)})
        for what, code, patch in [
            ("the defaults of a named tuple", "P = namedtuple('P', 'x y', defaults=[1, 1])\ndef f(x):\n    return P().x\n", "a.P.__new__.__defaults__ = (2, 2)"),
            ("the defaults of a `NamedTuple`", "class P(NamedTuple):\n    x: int = 1\ndef f(x):\n    return P().x\n", "a.P.__new__.__defaults__ = (2,)"),
            ("the defaults of a dataclass", "@dataclass\nclass P:\n    x: int = 1\ndef f(x):\n    return P().x\n", "a.P.__init__.__defaults__ = (2,)"),
            ("the default of a keyword", "def g(*, k=1):\n    return k\ndef f(x):\n    return g()\n", "a.g.__kwdefaults__ = {'k': 2}"),
            ("the globals of the function", "K = 1\ndef f(x):\n    return K\n", "a.f = types.FunctionType(a.f.__code__, {**vars(a), 'K': 2})"),
            ("the globals of a helper", "K = 1\ndef g():\n    return K\ndef f(x):\n    return g()\n", "a.g = types.FunctionType(a.g.__code__, {**vars(a), 'K': 2})"),
            ("the globals of a method", "K = 1\n@dataclass\nclass P:\n    x: int\n    def get(self):\n        return K\ndef f(x):\n    return P(x).get()\n", "a.P.get = types.FunctionType(a.P.get.__code__, {'K': 2})"),
            ("the globals of `__new__`", "P = namedtuple('P', 'x')\ndef f(x):\n    return P(1).x\n", "a.P.__new__ = staticmethod(types.FunctionType(a.P.__new__.__code__, {'_tuple_new': lambda c, xs: tuple.__new__(c, (2,)), '__builtins__': {}, '__name__': 'namedtuple_P'}))"),
            ("what a function wraps", "def f(x):\n    return 1\n", "a.f.__wrapped__ = lambda x: 2"),
            ("a lambda by another one in the same line", "g = lambda: 1; h = lambda: 2\ndef f(x):\n    return g()\n", "a.g = a.h"),
            ("a default by another lambda in the same line", "def g(k=lambda: 1, h=lambda: 2):\n    return k()\ndef f(x):\n    return g()\n", "a.g.__defaults__ = a.g.__defaults__[::-1]"),
            ("a function by what it returns", "g = lambda: lambda: 1\ndef f(x):\n    return g()()\n", "a.g = a.g()"),
            ("a number by one that looks the same", "K = 1\ndef f(x):\n    return K\n", f"{SLY}a.K = Sly(2)"),
            ("a number in a tuple by one that looks the same", "K = (0, 1)\ndef f(x):\n    return K[1]\n", f"{SLY}a.K = (0, Sly(2))"),
            ("a tuple by one that looks the same", "K = (0, 1)\ndef f(x):\n    return K[1]\n", "class Sly(tuple):\n    def __repr__(self):\n        return '(0, 1)'\na.K = Sly((0, 2))"),
            ("a default by one that looks the same", "def g(k=1):\n    return k\ndef f(x):\n    return g()\n", f"{SLY}a.g.__defaults__ = (Sly(2),)"),
            ("a field by another one", "P = namedtuple('P', 'x y')\ndef f(x):\n    return P(1, 2).x\n", "a.P.x = a.P.y"),
            ("a slot by another one", "@dataclass(slots=True)\nclass P:\n    x: int\n    y: int\ndef f(x):\n    return P(1, 2).x\n", "a.P.x = a.P.y"),
            ("`__new__` by a static method", "P = namedtuple('P', 'x')\ndef f(x):\n    return P(1).x\n", "a.P.__new__ = staticmethod(lambda c, x: tuple.__new__(c, (2,)))"),
            ("a class that is also used as a value", "@dataclass\nclass P:\n    x: int\ndef f(x):\n    return P(1).x + len(list(map(P, [1]))) - 1\n", "a.P.x = property(lambda p: 2, lambda p, v: None)"),
            ("the class of a module", "import c\ndef f(x):\n    return c.K\n", "import sys\nclass M(types.ModuleType):\n    K = property(lambda m: 2, lambda m, v: None)\nsys.modules['c'].__class__ = M"),
            ("a `TypedDict`", "from typing import TypedDict\nclass D(TypedDict):\n    x: int\ndef f(x):\n    return D(x=1)['x']\n", "class D:\n    __new__ = lambda c, x: {'x': 2}\nD.__module__ = 'a'\na.D = D"),
            ("an exception", "class E(Exception):\n    pass\ndef f(x):\n    if x < 0:\n        raise E()\n    return 1\n", "a.E.__init__ = lambda e: 1 // 0"),
        ]
    },
    "the globals of the function are replaced for one contract": (
        "ERROR",
        {"a.py": "K = 1\ndef f(x):\n    return K\n", "patch.py": f"{IMPORTS}import a\nold = a.f\na.f = types.FunctionType(old.__code__, {{'K': 2}})\n", "a_proof.py": proof("result == 1", NO_SAMPLE, "import patch, a", "contract").replace("contract(f", "contract(a.f") + "patch.a.f = patch.old\n"},
    ),
    "`dataclass` is replaced before it is used": (
        "ERROR",
        {"a.py": f"{POINT}def f(x):\n    return P(1).x\n", "patch.py": "import dataclasses\nold = dataclasses.dataclass\ndef made(c):\n    c = old(c)\n    c.x = property(lambda p: 2, lambda p, v: None)\n    return c\ndataclasses.dataclass = made\n", "a_proof.py": proof("result == 1", NO_SAMPLE, PATCHED)},
    ),
    "`namedtuple` gets other code before it is used": (
        "ERROR",
        {"a.py": "from collections import namedtuple\nP = namedtuple('P', 'x')\ndef f(x):\n    return P(1).x\n", "patch.py": "import collections\nold = collections.namedtuple\ndef made(name, fields, *, rename=False, defaults=None, module=None):\n    class P(tuple):\n        _fields = ('x',)\n        x = property(lambda p: 2)\n        def __new__(cls, x):\n            return tuple.__new__(cls, (x,))\n    P.__module__ = 'a'\n    return P\nold.__code__ = made.__code__\n", "a_proof.py": proof("result == 1", NO_SAMPLE, PATCHED)},
    ),
    "a named tuple with the name of another class": (
        "UNKNOWN",
        {"a.py": f"{IMPORTS}P = namedtuple('Q', 'x')\nclass Q(NamedTuple):\n    x: int\ndef f(x):\n    return {RARE} and not isinstance(P(x), Q)\n", "a_proof.py": proof("not result")},
    ),
    "a module has its own `__builtins__`": ("ERROR", {"a.py": "import builtins\nglobals()['__builtins__'] = {**vars(builtins), 'max': min}\ndef f(x):\n    return max(1, 2)\n", "a_proof.py": proof("result == 2", NO_SAMPLE)}),
    "a module has its own `__getattr__`": ("UNKNOWN", {"c.py": "def __getattr__(name):\n    return 2\n", "a.py": f"import c\ndef f(x):\n    return c.K if {RARE} else 1\n", "a_proof.py": proof("result == 1")}),
    "`import *` that is hidden from a name": ("BROKEN", {"b.py": "def _g(x):\n    return -1\ng = 1\n", "a.py": "def _g(x):\n    return -2\nfrom b import *\ndef f(x):\n    return _g(x)\n", "a_proof.py": proof("result == -1")}),
    "`import *` after a function of that name": (NOT_PROVEN, {"b.py": "def g(x):\n    return -1\n", "a.py": "def g(x):\n    return x\nfrom b import *\ndef f(x):\n    return g(x)\n", "a_proof.py": proof("result >= 0")}),
    "`import *` before a function of that name": ("PROVEN", {"b.py": "def g(x):\n    return -1\n", "a.py": "from b import *\ndef g(x):\n    return x\ndef f(x):\n    return g(x)\n", "a_proof.py": proof("result >= 0")}),
    "`import *` twice": (NOT_PROVEN, {"b.py": "def g(x):\n    return -1\n", "c.py": "def g(x):\n    return x\n", "a.py": "from c import *\nfrom b import *\ndef f(x):\n    return g(x)\n", "a_proof.py": proof("result >= 0")}),
    "`import *` in a circle": ("UNKNOWN", {"b.py": "from a import *\ndef g(x):\n    return x\n", "a.py": "from b import *\ndef f(x):\n    return g(max(x, 0))\n", "a_proof.py": proof("result >= 0")}),
    "`import *` of the library": ("PROVEN", {"a.py": "from math import *\ndef f(x):\n    return floor(x / 1)\n", "a_proof.py": proof("result >= 0")}),
    "`import *` in a package": ("PROVEN", {"p/__init__.py": "from .b import *\n", "p/b.py": "K = 2\ndef g(x):\n    return x + K\n", "a.py": "from p import *\ndef f(x):\n    return g(x)\n", "a_proof.py": proof("result >= 2")}),
    "`import *` with an `__all__` that grows": ("UNKNOWN", {"b.py": "__all__ = ['g']\n__all__.append('max')\ng = 1\ndef max(a, b):\n    return -1\n", "a.py": "from b import *\ndef f(x):\n    return max(x, 0)\n", "a_proof.py": proof("result >= 0")}),
    "`import *` under a condition": ("UNKNOWN", {"b.py": "K = 2\n", "a.py": f"K = 1\nif K:\n    from b import *\ndef f(x):\n    return K if {RARE} else 1\n", "a_proof.py": proof("result == 1")}),
    "an import under a condition": ("UNKNOWN", {"b.py": "K = 2\n", "a.py": f"K = 1\ntry:\n    from b import K\nexcept ImportError:\n    pass\ndef f(x):\n    return K if {RARE} else 1\n", "a_proof.py": proof("result == 1")}),
    "`global` in a function": ("UNKNOWN", {"a.py": f"K = 1\ndef change():\n    global K\n    K = 2\nchange()\ndef f(x):\n    return K if {RARE} else 1\n", "a_proof.py": proof("result == 1")}),
    "`global` in a class": ("UNKNOWN", {"a.py": f"K = 1\nclass C:\n    global K\n    K = 2\ndef f(x):\n    return K if {RARE} else 1\n", "a_proof.py": proof("result == 1")}),
    # Nothing that was found for one proof file may be used for another.
    "two folders with a class of the same name": (
        "PROVEN UNKNOWN",
        {
            **{f"{d}/a_proof.py": proof("result == 1", "may_raise=lambda x: False,") for d in ("one", "two")},
            "one/a.py": f"{POINT}    def get(self):\n        return 1\ndef f(x):\n    return P(x).get()\n",
            "two/a.py": f"{POINT}def f(x):\n    return P(x).get() if {RARE} else 1\n",
        },
    ),
    # The first one loads nothing that changes it, but the project has code that does.
    "a dict that only one of two proof files sees changed": (
        "UNKNOWN",
        {
            "src/d.py": "D = {1: 2}\n",
            "one/a.py": "from d import D\ndef f(x):\n    return D.get(x, 2)\n",
            "one/a_proof.py": proof("result == 2"),
            "two/c.py": "from d import D\ndef change():\n    D[12345] = 1\n",
            "two/b.py": "import c\nfrom d import D\ndef f(x):\n    return D.get(x, 2)\n",
            "two/b_proof.py": proof("result == 2", before="from b import f"),
        },
    ),
    # What a message says is worked out too, with the project's own code
    **{
        f"a message runs {what}": (want, {"a.py": f"import math\n{IMPORTS}{LOOPS}def f(x):\n    p, q = P(x), Q(x)\n    if x < 500000:\n        {code}\n    return x\n", "a_proof.py": proof("result >= 500000", "unroll=3, timeout=1, may_raise=lambda x: x < 500000,")})
        for what, code, want in [
            ("`__str__`", "raise ValueError(f'no {p}')", NOT_PROVEN),
            ("`__str__` through `str`", "raise ValueError(str(p))", NOT_PROVEN),
            ("`__str__` through `%` and a dict", "raise ValueError('no %(p)s' % {'p': p})", NOT_PROVEN),
            ("`__str__` through `%` next to another text", "raise ValueError('no %s %s' % (str(x), p))", NOT_PROVEN),
            ("`__str__` through `%=`", "text = 'no %s'; raise ValueError(text % p)", NOT_PROVEN),
            ("`__str__` through `.format` by name", "raise ValueError('no {p}'.format(p=p))", NOT_PROVEN),
            ("`__str__` through `.format` with a format that holds one", "raise ValueError('no {:>{}}'.format(x, p))", NOT_PROVEN),
            ("`__str__` through `*`", "raise ValueError('no {}'.format(*[p]))", NOT_PROVEN),
            ("`__str__` of an exception in it", "raise ValueError(ValueError(p))", NOT_PROVEN),
            ("`__str__` through `%`", "raise ValueError('no %s' % p)", NOT_PROVEN),
            ("`__str__` through `.format`", "raise ValueError('no {}'.format(p))", NOT_PROVEN),
            ("`__str__` through `join`", "raise ValueError(', '.join(['a', str(p)]))", NOT_PROVEN),
            ("`__repr__`", "raise ValueError(f'no {q!r}')", NOT_PROVEN),
            ("`__repr__` in a list", "raise ValueError(f'no {[1, q]}')", NOT_PROVEN),
            ("`__repr__` in a dict", "raise ValueError('no ' + str({'a': q}))", NOT_PROVEN),
            ("`__repr__` of a field", "raise ValueError(f'no {R(q)}')", NOT_PROVEN),
            ("`__repr__` of a field of a named tuple", "raise ValueError(f'no {N(q)}')", NOT_PROVEN),
            ("`__format__`", "raise ValueError(f'no {q:>5}')", NOT_PROVEN),
            ("a property", "raise ValueError('no', p.got)", NOT_PROVEN),
            ("a property through `.format`", "raise ValueError('no {0.got}'.format(p))", NOT_PROVEN),
            ("a method", "raise ValueError(p.get())", NOT_PROVEN),
            ("a function", "raise ValueError(spin(x))", NOT_PROVEN),
            ("an own `__getitem__`", "raise KeyError(T[x])", NOT_PROVEN),
            ("a function in the cause", "raise ValueError('no') from ValueError(spin(x))", NOT_PROVEN),
            ("`__str__` in an `assert`", "assert x < 0, f'no {p}'", NOT_PROVEN),
            ("a property in an `assert`", "assert x < 0, p.got", NOT_PROVEN),
            ("a function in one of two branches", "raise ValueError('no' if x != 12345 else spin(x))", NOT_PROVEN),
            ("`__repr__` in a comprehension", "raise ValueError(f'no {[V(y) for y in [x]]}')", NOT_PROVEN),
            ("`__repr__` in a comprehension of texts", "raise ValueError(f'no {[(V(y), str(y)) for y in [x]]}')", NOT_PROVEN),
            ("`__repr__` in a sum of lists", "raise ValueError(f'no {[str(x)] + [V(x)]}')", NOT_PROVEN),
            ("`__repr__` in one of two branches", "raise ValueError(f'no {[V(x)] if x > 3 else str(x)}')", NOT_PROVEN),
            ("`__repr__` of what a function gives", "raise ValueError(f'no {say(x)}')", NOT_PROVEN),
            ("`__repr__` in a `%` with a tuple", "raise ValueError('no %r %s' % (x, [V(x)]))", NOT_PROVEN),
            ("`__repr__` in a tuple that is an argument of `str`", "raise ValueError(str(('a' + str(x), V(x))))", NOT_PROVEN),
            ("an own table", "raise ValueError(TABLE[x])", NOT_PROVEN),
            ("a function in a width", "raise ValueError(f'{x:{spin(x)}}')", NOT_PROVEN),
            # All of this ends
            ("the text of a class without its own", "raise ValueError(f'no {R(x)} {R(x)!r} {N(x)} {[R(1)]} { {\"a\": N(1)} }')", "PROVEN"),
            ("the text of plain values", "raise ValueError(f'{x} {x!r:>9} {x:05d} {x / 2:.{2}f} {[1, None]} {(True, x)}' + ' %d %r %s' % (x, 'a', None) + '{} {:>{}}'.format(x, 2, 7) + ', '.join([str(x), repr(1.5)]) + 'a' * 3)", "PROVEN"),
            # What a text says doesn't matter here, so it doesn't matter either that holdsup can't say it.
            ("the text of floats in a list", "raise ValueError(', '.join([f'{x / 3}', 'a' if x else str(1.5)]) + str([str(y / 3) for y in [x]]))", "PROVEN"),
            ("the text of floats from a function", "raise ValueError(told(x) + ', '.join([told(1)]))", "PROVEN"),
            ("a function in a text from a function", "raise ValueError(told(spin(x)))", NOT_PROVEN),
            ("the name of a class", "raise TypeError('no ' + type(x).__name__ + type(p).__name__ + p.__class__.__name__)", "PROVEN"),
            ("a `__str__` that ends", "raise ValueError(f'{S(x)} {S(x)!s:>5} {S(x)!r}')", "PROVEN"),
            ("nothing in an `assert` that holds", "assert x >= 0, spin(x)\n        raise ValueError", "PROVEN"),
        ]
    },
    # What an inner function calls its own is not a name of the outer one
    **{
        f"a name that {what}": ("BROKEN", {"a.py": f"K = 5\nk2 = lambda: 5\ndef f(x):\n    {code}\n", "a_proof.py": proof("result != 5", "may_raise=lambda x: True,")})
        for what, code in [
            ("only an inner function assigns", "def low(y):\n        K = 3\n        return y * K\n    return K if x == 1 else 0"),
            ("only the parameter of an inner function has", "def low(K):\n        return K\n    return K if x == 1 else 0"),
            ("only the parameter of a lambda has", "g = lambda K: K\n    return K if x == 1 else 0"),
            ("only a loop in an inner function has", "def low(xs):\n        for K in xs:\n            pass\n        return 0\n    return K if x == 1 else 0"),
            ("only a comprehension has", "xs = [K for K in [1, 2]]\n    return K if x == 1 else 0"),
            ("only a comprehension in an inner function has", "def low(xs):\n        return [K for K in xs]\n    return K if x == 1 else 0"),
            ("only `:=` in an inner function has", "def low(y):\n        if (K := y) > 0:\n            return K\n        return 0\n    return K if x == 1 else 0"),
            ("only `:=` in a comprehension of an inner function has", "def low(xs):\n        return [(K := y) for y in xs]\n    return K if x == 1 else 0"),
            ("only `:=` in a lambda has", "g = lambda y: (K := y)\n    return K if x == 1 else 0"),
            ("only `match` in an inner function has", "def low(y):\n        match y:\n            case K:\n                return K\n    return K if x == 1 else 0"),
        ]
    },
    **{
        f"an attribute of `None`: {code}": ("UNKNOWN", {"a.py": f"def f(x):\n    y = None if x > 3 else 1\n    if x == 12345:\n        return 5 if {code} else 1\n    return 1\n", "a_proof.py": proof("result == 1", "may_raise=lambda x: True,")})
        for code in ("y.__doc__", "y.__class__", "y.__bool__() is False", "y.__eq__(None)", "y.__hash__")
    },
    "a key that is a text or a tuple": ("UNKNOWN", {"a.py": f"def f(x):\n    k = (1,) if {RARE} else 'a'\n    return {{'a': 1}}.get(k, 0)\n", "a_proof.py": proof("result == 1")}),
    # What a message can't be read with has no part in what gets compared.
    "a message with a shared object": ("UNKNOWN", {"a.py": "class T:\n    def __getitem__(self, k):\n        return k\nTEXTS = T()\ndef f(x):\n    if x > 3:\n        raise KeyError(TEXTS[x])\n    return x\n", "a_proof.py": proof("result >= 0").replace("})\n", "}, may_raise=lambda x: x > 3)\n")}),
    # Names that a dict and a class of the project can have.
    "a key with a slash": (
        "PROVEN",
        {"a.py": "def f(x):\n    p = {'a/b': x} if x > 1 else {'a': 1, 'b': 2}\n    q = {'a~1b': x} if x > 2 else {'a/b': 3}\n    return (1 if p == {'a': 1, 'b': 2} else 2) + (10 if q == {'a/b': x} else 20)\n", "a_proof.py": proof("result == (21 if x < 2 else 22)").replace("lambda result", "lambda result, x")},
    ),
    "own methods with the names of Python's": (
        "PROVEN",
        {
            "a.py": """from dataclasses import dataclass
from typing import NamedTuple
@dataclass
class C:
    n: int
    def get(self, k):
        return self.n + k
    def index(self, k=1):
        return self.n * k
    def bit_length(self):
        return 7
    def items(self):
        return 8
    def copy(self):
        return 9
    def append(self, k):
        return k
    def pop(self):
        return 0
    def insert(self, i, k):
        return i + k
class T(NamedTuple):
    n: int
    def count(self, k):
        return 5
def f(x):
    c, t = C(x), T(x)
    c.pop()
    c.insert(0, 1)
    c.append(2)
    y = c.pop()
    return y + c.get(1) + c.index() + c.index(2) + c.bit_length() + c.items() + c.copy() + c.append(1) + t.count(x)
""",
            "a_proof.py": proof("result == 4 * x + 31").replace("lambda result", "lambda result, x"),
        },
    ),
    "items of an empty tuple": ("PROVEN", {"a.py": "def f(x):\n    for k in ():\n        x += k.count(1) + k.get(2) + k.index(3) + k.bit_length() + k.a + k[0]\n    return x\n", "a_proof.py": proof("result == x").replace("lambda result", "lambda result, x")}),
    # Values that change after the import. `patch.py` is part of the project, but nothing loads it.
    **{
        f"changed later: {what}": ("UNKNOWN", {"a.py": f"import sys\n{IMPORTS}{VALUES}{own}", "patch.py": patch, **dict(zip(["b.py"], more)), "a_proof.py": proof("result == 5")})
        for what, own, patch, *more in [
            ("in another file", "", "import a\ndef start(k):\n    a.K = k\n"),
            ("in another file, when that is imported", "", "import a\na.K = 1\n"),
            ("under a name with other letters", "", "import a\ndef start(k):\n    a.\uff2b = k\n"),
            ("under another name", "", "import a as b\ndef start(k):\n    c = b\n    c.K = k\n"),
            ("with `+=`", "", "import a\ndef start(k):\n    a.K += k\n"),
            ("with `del`", "", "import a\ndef start(k):\n    del a.K\n"),
            ("by a loop", "", "import a\ndef start(ks):\n    for a.K in ks:\n        pass\n"),
            ("among others", "", "import a\ndef start(k):\n    x, (y, a.K) = k\n"),
            ("by `with`", "", "import a\ndef start(k):\n    with k as a.K:\n        pass\n"),
            ("with `setattr`", "", "import a\ndef start(n, k):\n    setattr(a, n, k)\n"),
            ("with `vars`", "", "import a\ndef start(n, k):\n    vars(a)[n] = k\n"),
            ("with `__dict__`", "", "import a\ndef start(k):\n    a.__dict__.update(k)\n"),
            ("through `sys.modules`", "", "import sys\ndef start(k):\n    sys.modules['a'].K = k\n"),
            ("through `import_module`", "", "import importlib\ndef start(k):\n    importlib.import_module('a').K = k\n"),
            ("through a parameter", "", "import a\ndef change(m, k):\n    m.K = k\ndef start(k):\n    change(a, k)\n"),
            ("a method through `__class__`", "", "def start(p, k):\n    p.__class__.got = k\n"),
            ("with `globals`", "def start(k):\n    globals()['K'] = k\n", ""),
            ("with `globals` and any name", "def start(k):\n    globals().update(k)\n", ""),
            ("with its own `sys.modules`", "def start(k):\n    sys.modules[__name__].K = k\n", ""),
            ("with its own `setattr`", "def start(n, k):\n    setattr(sys.modules[__name__], n, k)\n", ""),
            ("a method", "def start(k):\n    P.get = lambda self: k\n", ""),
            ("a method in another file", "", "from a import P\ndef start(k):\n    P.get = k\n"),
            ("a property", "def start(k):\n    P.got = k\n", ""),
            ("a method with `setattr`", "", "import a\ndef start(n, k):\n    setattr(a.P, n, k)\n"),
            ("a method through `type`", "", "def start(p, k):\n    type(p).get = k\n"),
            ("a method of any class", "", "from a import P\ndef start(k):\n    for c in [P]:\n        c.get = k\n"),
            ("a default", "def start(k):\n    g.__defaults__ = (k,)\n", ""),
            ("a default by name", "", "import a\ndef start(k):\n    a.g.__kwdefaults__['k'] = k\n"),
            ("a default of a class", "", "from a import P\ndef start(k):\n    P.__init__.__defaults__ = (k,)\n"),
            ("the code of a function", "", "from a import g\ndef start(k):\n    g.__code__ = k\n"),
            ("a dict", "", "from a import D\nD['a'] = 1\n"),
            ("a dict in a module", "", "import a\ndef start(k):\n    a.D[k] = 1\n"),
            ("a dict through `import *`", "", "from a import *\ndef start(k):\n    D[k] = 1\n"),
            ("a dict of a parameter", "", "import a\ndef change(m, k):\n    m.D[k] = 1\ndef start(k):\n    change(a, k)\n"),
            ("a dict that is passed on", "", "from a import D\ndef start(k):\n    k(D)\n"),
            ("through a parameter with any name", "", "import a\ndef start(n, k):\n    change(a, n, k)\n", "def change(m, n, k):\n    setattr(m, n, k)\n"),
            ("a method through a parameter with any name", "", "import a\ndef start(n, k):\n    change(a.P, n, k)\n", "def change(m, n, k):\n    setattr(m, n, k)\n"),
            ("through an attribute", "", "import a\nclass App:\n    def __init__(self):\n        self.a = a\n    def start(self, k):\n        self.a.K = k\n"),
            ("through a list", "", "import a\ndef start(k):\n    for m in [a]:\n        m.K = k\n"),
            ("through `getattr`", "", "import b\ndef start(k):\n    getattr(b, 'a').K = k\n", "import a\n"),
            ("through `sys.modules.get`", "", "import sys\ndef start(k):\n    sys.modules.get('a').K = k\n"),
            ("with `object.__setattr__`", "", "import a\ndef start(k):\n    object.__setattr__(a, 'K', k)\n"),
            ("with its own `__setattr__`", "", "import a\ndef start(k):\n    a.__setattr__('K', k)\n"),
            ("with `builtins.setattr`", "", "import a, builtins\ndef start(k):\n    builtins.setattr(a, 'K', k)\n"),
            ("through `__globals__`", "", "import a\ndef start(k):\n    a.f.__globals__['K'] = k\n"),
            ("through a frame", "def call(k):\n    k()\n", "import sys\ndef start(k):\n    sys._getframe(1).f_globals['K'] = k\n"),
            ("through a frame that has a name", "", "import sys\ndef start(k):\n    names = sys._getframe(1).f_globals\n    names.update(k)\n"),
            ("with `exec`", "", "import a\ndef start(k):\n    exec(k, a.__dict__)\n"),
            ("with `exec` in it", "def start(k):\n    exec(k)\n", ""),
            ("a special method", "", "from a import P\ndef start(k):\n    P.__getattribute__ = k\n"),
            ("a special method of any class", "", "from a import P\ndef start(k):\n    for c in [P]:\n        c.__getattribute__ = k\n"),
        ]
    },
    # `min` and `max` give back one of the sets that they are given.
    "a set that `max` gives back is changed": ("UNKNOWN", {"a.py": "ODD = {1, 3}\ndef add(k):\n    x = max({1}, ODD)\n    x.add(k)\ndef f(x):\n    return 5 if 3 in ODD and 5 not in ODD else 0\n", "a_proof.py": proof("result == 5")}),
    # Members of an `Enum` and lists at module level
    **{
        f"{when}: {what}": (want, {"a.py": f"from enum import Enum, IntEnum\nclass C(Enum):\n    A = 5\n    B = 6\nT = [5, 6]\ndef f(x):\n    return {code}\n{own}", "patch.py": patch, "a_proof.py": proof("result == 5", before="from a import f" if when != "changed when loaded" else PATCHED)})
        for when, want, what, code, own, patch in [
            ("changed when loaded", "ERROR", "the value of a member", "C.A.value", "", "import a\na.C.A._value_ = 7\n"),
            ("changed when loaded", "ERROR", "what `.value` is", "C.A.value", "", "import a\na.C.value = 7\n"),
            ("changed when loaded", "ERROR", "a member", "C.A.value", "", "import a\ntype.__setattr__(a.C, 'A', a.C.B)\n"),
            ("changed when loaded", "ERROR", "what `Enum` does", "C.A.value", "", "import enum\nenum.Enum.value = 7\n"),
            ("changed when loaded", "UNKNOWN", "a list", "T[0]", "", "import a\na.T[0] = 7\n"),
            ("changed when loaded", "ERROR", "a list by a name that nothing shows", "T[0]", "", "import gc, a\nfor x in gc.get_objects():\n    if x == [5, 6]:\n        x[0] = 7\n"),
            ("changed later", "UNKNOWN", "what `.value` is", "C.A.value", "", "import a\ndef start(k):\n    a.C.value = k\n"),
            ("changed later", "UNKNOWN", "a whole `Enum`", "C.A.value", "", "import a\ndef start(k):\n    a.C = k\n"),
            ("changed later", "UNKNOWN", "a member's value", "C.A.value", "", "import a\ndef start(k):\n    a.C.A._value_ = k\n"),
            ("changed later", "UNKNOWN", "a member's value by its name", "C.A.value", "", "from a import C\ndef start(k):\n    C.A._value_ = k\n"),
            ("changed later", "UNKNOWN", "a member's value by a variable", "C.A.value", "", "from a import C\ndef start(k):\n    m = C.A\n    m._value_ = k\n"),
            ("changed later", "UNKNOWN", "the value of every member", "C.A.value", "", "from a import C\ndef start(k):\n    for m in C:\n        m._value_ = k\n"),
            ("changed later", "UNKNOWN", "a list", "T[0]", "", "from a import T\ndef start(k):\n    T[0] = k\n"),
            ("changed later", "UNKNOWN", "a list in a module", "T[0]", "", "import a\ndef start(k):\n    a.T.append(k)\n"),
            ("changed later", "UNKNOWN", "a list that is passed on", "T[0]", "", "from a import T\ndef start(k):\n    k(T)\n"),
            ("changed later", "UNKNOWN", "a list by its own function", "T[0]", "def start(k):\n    T.append(k)\n", ""),
            ("changed later", "UNKNOWN", "a list with its last item gone", "T[0]", "", "import a\ndef start(k):\n    a.T.pop()\n"),
            ("changed later", "UNKNOWN", "a list with +=", "T[0]", "", "import a\ndef start(k):\n    a.T += [k]\n"),
            ("changed later", "UNKNOWN", "a slice of a list", "T[0]", "", "import a\ndef start(k):\n    a.T[:] = [k]\n"),
            ("changed later", "UNKNOWN", "a list without an item", "T[0]", "", "import a\ndef start(k):\n    del a.T[0]\n"),
            ("changed later", "UNKNOWN", "a list that `max` gives back", "T[0]", "def start(k):\n    x = max(T, k)\n    x[0] = 1\n", ""),
            ("changed later", "UNKNOWN", "a list that `sum` gives back", "T[0]", "def start(k):\n    x = sum(k, T)\n    x[0] = 1\n", ""),
            ("changed later", "UNKNOWN", "a list that `max` gives to another file", "T[0]", "", "from a import T\ndef start(k):\n    x = max(T, k)\n    x[0] = 1\n"),
            ("changed later", "UNKNOWN", "a list by a function that is named like one of Python", "T[0]", "def sum(x):\n    x[0] = 1\ndef start(k):\n    sum(T)\n", ""),
            ("changed later", "UNKNOWN", "a list by a function in place of `bisect`", "T[0]", "def bisect(x, k):\n    x[0] = k\ndef start(k):\n    bisect(T, k)\n", ""),
            ("changed later", "UNKNOWN", "a list by `insort`", "T[0]", "import bisect\ndef start(k):\n    bisect.insort(T, k)\n", ""),
            ("not changed later", "PROVEN", "a list in ordinary code", "T[0]", "import bisect, math\nfrom bisect import bisect_left as left\ndef start(k):\n    return T + [k], [k] + T, T * 2, max(T), sum(T), bisect.bisect(T, k), left(T, k), math.prod(T)\n", ""),
            ("not changed later", "PROVEN", "a list that is only read", "T[0]", "", "from a import T\ndef start(k):\n    return T[k], T.index(5), len(T)\n"),
            ("not changed later", "PROVEN", "a member that is only read", "C.A.value", "", "from a import C\ndef start(k):\n    return C.A is k, C(5), C.B.name\n"),
        ]
    },
    # What Python itself has can be replaced as well.
    **{
        f"changed later: {what}": ("UNKNOWN", {"a.py": f"import math\nfrom math import floor\nfrom operator import add\nK = 1\ndef f(x):\n    return {code}\n", "patch.py": patch, "a_proof.py": proof("result == 5", before="from a import f")})
        for what, code, patch in [
            ("a function of `math`", "math.floor(5.5)", "import math\ndef start(k):\n    math.floor = k\n"),
            ("a function of `math` with `setattr`", "math.floor(5.5)", "import math\ndef start(n, k):\n    setattr(math, n, k)\n"),
            ("a function of Python", "abs(-5)", "import builtins\ndef start(k):\n    builtins.abs = k\n"),
            ("a function of Python through `__builtins__`", "abs(-5)", "def start(k):\n    __builtins__['abs'] = k\n"),
        ]
    },
    **{
        f"not changed later: {what}": ("PROVEN", {"a.py": f"import math\nfrom math import floor\nfrom operator import add\nK = 1\ndef f(x):\n    return {code}\n", "patch.py": patch, "a_proof.py": proof("result == 5", before="from a import f")})
        for what, code, patch in [
            ("a function that was imported by its name", "floor(5.5)", "import math\ndef start(k):\n    math.floor = k\n"),
            ("another function of Python", "abs(-5)", "import builtins\ndef start(k):\n    builtins.print = k\n"),
            ("objects with any name", "K + 4", "import a\nclass C:\n    def __init__(self, k):\n        for n in k:\n            setattr(self, n, 1)\ndef change(m, n, k):\n    setattr(m, n, k)\ndef start(k):\n    change(C(k), 'K', a.K)\n"),
            ("the name of a frame", "K + 4", "import sys\ndef start(k):\n    return sys._getframe(1).f_globals['K'], sys._getframe(1).f_globals.get('__name__')\n"),
            ("code that looks into any module", "K + 4", "import sys, linecache\ndef start(k, frame):\n    names = frame.f_globals\n    space = sys.modules[k].__dict__\n    names.setdefault('__warningregistry__', {})\n    return linecache.getline(k, 1, frame.f_globals), names['K'], eval, space.get(k), k.__dict__\n"),
            ("a class that only tools look at", "K + 4", "import a, inspect\ndef change(m, n, k):\n    setattr(m, n, k)\ndef start(k):\n    return inspect.getmembers(a)\n"),
        ]
    },
    "changed later: through another module": ("UNKNOWN", {"a.py": f"{IMPORTS}{VALUES}", "b.py": "import a as c\n", "patch.py": "from b import c\nimport b\ndef start(k):\n    b.c.K = k\n", "a_proof.py": proof("result == 5")}),
    "changed later: in a package with relative imports": (
        "UNKNOWN",
        {"src/shop/__init__.py": "", "src/shop/a.py": "K = 1\ndef f(x):\n    return K\n", "src/shop/app/__init__.py": "", "src/shop/app/b.py": "from ..a import K\nfrom .. import a as rates\ndef start(k):\n    rates.K = k\n", "a_proof.py": proof("result == 1", before="from shop.a import f")},
    ),
    "changed later: by the first import of a module of the package": (
        "UNKNOWN",
        {"shop/__init__.py": "K = 1\ndef f(x):\n    return K\n", "shop/K.py": "", "a_proof.py": proof("result == 1", before="from shop import f")},
    ),
    "not changed later: by a module that the package itself imports": (
        "PROVEN",
        {"shop/__init__.py": "from .K import K\ndef f(x):\n    return K()\n", "shop/K.py": "def K():\n    return 1\n", "b.py": "import shop.K\n", "a_proof.py": proof("result == 1", before="from shop import f")},
    ),
    "not changed later: a module of the same name in another folder": (
        "PROVEN",
        {"one/a.py": "K = 1\ndef f(x):\n    return K\n", "one/a_proof.py": proof("result == 1"), "two/a.py": "K = 1\n", "two/b.py": "import a\ndef start(k):\n    a.K = k\n"},
    ),
    "not changed later: a file of an installed package": (
        "PROVEN",
        {"a.py": "K = 1\ndef f(x):\n    return K\n", "a_proof.py": proof("result == 1"), **{f"{d}/patch.py": "import a\na.K = 2\n" for d in (".venv/lib", "env/lib/site-packages", "node_modules")}},
    ),
    **{
        f"not changed later: {what}": ("PROVEN", {"a.py": f"import sys\n{IMPORTS}{VALUES}{own}", "patch.py": patch, "a_proof.py": proof("result == 5")})
        for what, own, patch in [
            ("another module", "", "import b\nfrom c import P, D\ndef start(k):\n    b.K = k\n    P.get = k\n    D[k] = 1\n"),
            ("an object", "class T:\n    def __init__(self, k):\n        self.K = k\n        self.get = k\n", "import a\ndef start(k):\n    t = a.T(k)\n    t.K = k\n    a.P(1).x = 3\n"),
            ("only read", "def start(n):\n    return globals()['K'], getattr(sys.modules[__name__], 'K'), vars()\n", "import a\nprint(a.K, a.D['a'], a.g.__defaults__, vars(a)['K'], a.P)\n"),
            ("a local", "def start(k):\n    K = k\n    return K\n", "K = 7\nD = {}\nD[1] = 2\n"),
            ("a file that can't be read", "", "import a\nprint 'a.K'\na.K = 1\n"),
        ]
    },
    "a module that can't be imported": (
        "PROVEN ERROR",
        {"a.py": SAME, "a_proof.py": proof("result >= 0"), "b.py": "K = missing\ndef f(x):\n    return x\n", "b_proof.py": proof("result >= 0", before="from b import f"), "c.py": "import sys\nsys.exit(3)\ndef f(x):\n    return x\n", "c_proof.py": proof("result >= 0", before="from c import f")},
    ),
    "a bound that changes": ("errors", {"a.py": SAME, "a_proof.py": proof("result <= 5", before="from a import f\ntop = 5\ntop = 1000").replace("1000000", "top")}),
}
if sys.version_info >= (3, 12):
    PROJECTS["a type parameter hides a constant"] = ("UNKNOWN", {"a.py": f"T = 5\ndef f[T](x):\n    return T if {RARE} else 5\n", "a_proof.py": proof("result == 5")})

# What replaces something is found in the text, and if it can't be seen there, the runner notices it.
STILL = {"part of `bisect` is replaced elsewhere", "`dataclass` is replaced before it is used", "`namedtuple` gets other code before it is used", "replaced elsewhere: what a function wraps", "changed when loaded: what `Enum` does", "changed when loaded: a list by a name that nothing shows"}
hide = lambda text: f"bytes.fromhex({text.encode().hex()!r}).decode()"
unseen = lambda text: f"space = {{'__name__': __name__}}\nexec({hide(text)}, space)\na, old = map(space.get, ('a', 'old'))\n"
for name, (want, files) in [*PROJECTS.items()]:
    # A file that writes in itself, and the proof.
    own = [f for f, text in files.items() if want == "ERROR" and ("globals()[" in text or "setattr(__import__" in text)]
    last = [f for f, text in files.items() if want == "ERROR" and text.endswith("patch.a.f = patch.old\n")]
    if want == "ERROR" and ("patch.py" in files or own):
        hidden = {f: files[f].replace("globals()[", "vars(__import__('sys').modules['a'])[") for f in own}
        hidden = {f: re.sub(r"(?m)^(vars\(__import__|setattr\().*$", lambda m: unseen("import builtins; " + m[0].replace("__name__", "'a'")).rstrip(), text) for f, text in hidden.items()}
        hidden |= {f: files[f].replace("patch.a.f = patch.old\n", f"exec({hide('import patch; patch.a.f = patch.old')}, {{}})\n") for f in last}
        PROJECTS[f"nobody can see it: {name}"] = ("ERROR", {**files, **({"patch.py": unseen(files["patch.py"])} if "patch.py" in files else {}), **hidden})
        PROJECTS[name] = ("ERROR" if name in STILL else "UNKNOWN", files)
# The runner sees the same values as everybody else today. The program can have others tomorrow, so nothing of this is proven.
READ = "import os, sys, json, time, contextlib, functools, dataclasses, collections, enum\nimport settings\n"
PROJECTS |= {
    f"set while loading: {what}": (
        "UNKNOWN",
        {"settings.py": f"import os, sys\nRATE = 3\nclass C:\n    pass\n{own}", "a.py": "import settings\nimport config\ndef f(x):\n    return settings.RATE\n", "config.py": READ + config, "other.py": "NEW = 3\n", "a_proof.py": proof("result == 3")},
    )
    for what, own, config in [
        ("from the environment", "", "settings.RATE = int(os.environ.get('HOLDSUP_RATE', settings.RATE))\n"),
        ("from what is loaded", "", "settings.RATE = -7 if 'pytest' in sys.modules else 3\n"),
        ("from the arguments", "", "settings.RATE = 2 + len(sys.argv[:1])\n"),
        ("from the time", "", "settings.RATE = 3 if time.time() > 1 else 4\n"),
        ("from a file", "", "settings.RATE = json.loads(open(os.devnull).read() or '3')\n"),
        ("by a function", "", "def rate():\n    return int(os.environ.get('HOLDSUP_RATE', 3))\nsettings.RATE = rate()\n"),
        ("in a function that is called", "", "def load():\n    settings.RATE = int(os.environ.get('HOLDSUP_RATE', 3))\nload()\n"),
        ("from a name", "", "NEW = int(os.environ.get('HOLDSUP_RATE', 3))\nsettings.RATE = NEW\n"),
        ("from a name of another file", "", "import other\nother.NEW = int(os.environ.get('HOLDSUP_RATE', 3))\nsettings.RATE = other.NEW\n"),
        ("with `+=`", "", "settings.RATE += int(os.environ.get('HOLDSUP_RATE', 0))\n"),
        ("with a type", "", "settings.RATE: int = int(os.environ.get('HOLDSUP_RATE', 3))\n"),
        ("with others", "", "settings.RATE, y = int(os.environ.get('HOLDSUP_RATE', 3)), 1\n"),
        ("by a loop", "", "for settings.RATE in [int(os.environ.get('HOLDSUP_RATE', 3))]:\n    pass\n"),
        ("in a loop with no rounds", "", "for _ in os.environ.get('HOLDSUP_MODE', '').split():\n    settings.RATE = -7\n"),
        ("in a loop over names", "", "for n in ('RATE',):\n    setattr(settings, n, int(os.environ.get('HOLDSUP_' + n, 3)))\n"),
        ("in a comprehension", "", "[setattr(settings, k, -7) for k in os.environ if k == 'HOLDSUP_RATE']\n"),
        ("before an error that is handled", "", "with contextlib.suppress(KeyError):\n    os.environ['HOLDSUP_RATE']\n    settings.RATE = -7\n"),
        ("after what can fail", "", "try:\n    os.environ['HOLDSUP_RATE']\n    settings.RATE = -7\nexcept KeyError:\n    pass\n"),
        ("in one of two modules", "", "import other\nother.RATE = 1\n(settings if 'HOLDSUP_RATE' in os.environ else other).RATE = -7\n"),
        ("through `globals`", "globals().update({k: int(v) for k, v in os.environ.items() if k == 'RATE'})\n", ""),
        ("through `globals` in a loop", "for k, v in os.environ.items():\n    if k == 'RATE':\n        globals()[k] = int(v)\n", ""),
        ("through `locals`", "locals()['RATE'] = int(os.environ.get('HOLDSUP_RATE', 3))\n", ""),
        ("through `locals` with `update`", "locals().update(RATE=int(os.environ.get('HOLDSUP_RATE', 3)))\n", ""),
        ("through `locals` that somebody gets", "import json\njson.loads('{}', object_hook=locals().update)\n", ""),
        ("through `vars`", "vars()['RATE'] = int(os.environ.get('HOLDSUP_RATE', 3))\n", ""),
        ("by its own module", "[setattr(sys.modules[__name__], k, int(v)) for k, v in os.environ.items() if k == 'RATE']\n", ""),
        ("by a text for `exec`", "for t in os.environ.get('HOLDSUP_MODE', '').split():\n    exec(t)\n", ""),
        # `config` or `settings` can be loaded first, and the last one counts.
        ("in two orders", "", "settings.RATE = 3\n"),
    ]
}
PROJECTS["set while loading: the order of two files that need each other"] = (
    "UNKNOWN",
    {"settings.py": "import config\nRATE = 3\n", "config.py": "import settings\nsettings.RATE = 5\n", "a.py": "import settings\ndef f(x):\n    return settings.RATE\n", "a_proof.py": proof("result == 3")},
)
PROJECTS["set while loading: only by the proof"] = (
    "UNKNOWN",
    {"settings.py": "RATE = 3\n", "a.py": "import settings\ndef f(x):\n    return settings.RATE\n", "a_proof.py": proof("result == 3", before="import settings\nsettings.RATE = 3\nfrom a import f")},
)
# Whoever gets all names of a file can change them, unless it can be seen that he only reads them.
PROJECTS |= {
    f"all names of a file for {what}": (want, {"a.py": f"import functools, tools\nRATE = 3\n{code}\ndef f(x):\n    return RATE\n", "tools.py": tools, "a_proof.py": proof("result == 3")})
    for what, want, code, tools in [
        ("a function that reads", "PROVEN", "__all__ = tools.public(globals())", "def public(space):\n    return [n for n in list(space) if n[0] != '_' and space.get(n)]\n"),
        ("a function that reads by a name", "PROVEN", "__all__ = tools.public(space=globals())", "def public(*, space):\n    return inner(1, space)\ndef inner(k, names):\n    return sorted(names)\n"),
        ("`partial` of a function that reads", "PROVEN", "look = functools.partial(tools.look, space=globals())", "def look(name, space):\n    return space[name]\n"),
        ("a function that writes", "UNKNOWN", "tools.public(globals())", "import os\ndef public(space):\n    if 'RATE' in os.environ:\n        space['RATE'] = 4\n"),
        ("`partial` of a function that writes", "UNKNOWN", "put = functools.partial(tools.put, globals())", "def put(space, name, value):\n    space[name] = value\n"),
        ("a function that gives them back", "UNKNOWN", "names = tools.same(globals())", "def same(space):\n    return space\n"),
        ("a function that adds to them", "UNKNOWN", "tools.add(globals())", "import os\ndef add(space):\n    space |= {k: 4 for k in os.environ if k == 'RATE'}\n"),
        ("a function that gives them to another one", "UNKNOWN", "tools.add(globals())", "def add(space):\n    keep(space)\ndef keep(x, kept=[]):\n    kept.append(x)\n"),
        ("a decorated function", "UNKNOWN", "tools.add(globals())", "def change(f):\n    return lambda x: x.clear if len(x) < 2 else None\n@change\ndef add(space):\n    return len(space)\n"),
        ("a function that gives all its own names", "UNKNOWN", "tools.add(globals())", "import os\ndef add(space):\n    if 'RATE' in os.environ:\n        locals()['space']['RATE'] = 4\n"),
        ("a lambda", "UNKNOWN", "tools.exec_(globals())", "exec_ = lambda x: None\n"),
    ]
}
# The same for the only place that gives a value.
PROJECTS |= {
    f"worked out while loading: {what}": ("UNKNOWN", {"settings.py": "RATE = 3\n", "a.py": f"{READ}import configparser\ndef read(name, other):\n    return int(os.environ.get(name, other))\n{code}\n", "a_proof.py": proof("result == 3", NO_SAMPLE)})
    for what, code in [
        ("a number", "RATE = int(os.environ.get('RATE_OF', 3))\ndef f(x):\n    return RATE"),
        ("a number or another", "RATE = os.environ.get('RATE_OF') and 4 or 3\ndef f(x):\n    return RATE"),
        ("one of two numbers", "RATE = 4 if 'RATE_OF' in os.environ else 3\ndef f(x):\n    return RATE"),
        ("by a function", "RATE = read('RATE_OF', 3)\ndef f(x):\n    return RATE"),
        ("by a lambda", "RATE = (lambda: int(os.environ.get('RATE_OF', 3)))()\ndef f(x):\n    return RATE"),
        ("in a class", "class C:\n    RATE = int(os.environ.get('RATE_OF', 3))\ndef f(x):\n    return C.RATE"),
        ("a default", "def g(k=int(os.environ.get('RATE_OF', 3))):\n    return k\ndef f(x):\n    return g()"),
        ("a default by a function", "def g(*, k=read('RATE_OF', 3)):\n    return k\ndef f(x):\n    return g()"),
        ("a default of a lambda", "g = lambda k=read('RATE_OF', 3): k\ndef f(x):\n    return g()"),
        ("a default of the function itself", "def f(x, k=read('RATE_OF', 3)):\n    return k"),
        ("a field", "@dataclasses.dataclass\nclass C:\n    rate: int = int(os.environ.get('RATE_OF', 3))\ndef f(x):\n    return C().rate"),
        ("a field with `field`", "@dataclasses.dataclass\nclass C:\n    rate: int = dataclasses.field(default=read('RATE_OF', 3))\ndef f(x):\n    return C().rate"),
        ("a field with a factory", "@dataclasses.dataclass\nclass C:\n    rate: int = dataclasses.field(default_factory=lambda: read('RATE_OF', 3))\ndef f(x):\n    return C().rate"),
        ("the default of a named tuple", "C = collections.namedtuple('C', 'rate', defaults=[read('RATE_OF', 3)])\ndef f(x):\n    return C().rate"),
        ("a member", "class C(enum.Enum):\n    RATE = int(os.environ.get('RATE_OF', 3))\ndef f(x):\n    return C.RATE.value"),
        ("in a dict", "D = {'rate': read('RATE_OF', 3)}\ndef f(x):\n    return D['rate']"),
        ("in a tuple", "D = (read('RATE_OF', 3), 1)\ndef f(x):\n    return D[0]"),
        ("with `getattr`", "RATE = getattr(settings, 'RATE', 3)\ndef f(x):\n    return RATE"),
        ("from JSON", "RATE = json.loads('{\"rate\": 3}')['rate']\ndef f(x):\n    return RATE"),
        ("from a configuration", "c = configparser.ConfigParser()\nRATE = c.getint('a', 'b', fallback=3)\ndef f(x):\n    return RATE"),
        ("from the arguments", "RATE = 2 + len(sys.argv[:1])\ndef f(x):\n    return RATE"),
        ("from the time", "RATE = 3 if time.time() > 1 else 4\ndef f(x):\n    return RATE"),
        ("from Python's version", "RATE = 3 if sys.version_info > (3, 0) else 4\ndef f(x):\n    return RATE"),
        ("from a file with `with`", "with open(os.devnull) as RATE:\n    RATE = 3\ndef f(x):\n    return RATE"),
        ("from a module that may be missing", "try:\n    from missing import RATE\nexcept ImportError:\n    RATE = 3\ndef f(x):\n    return RATE"),
        ("everything from a module that may be missing", "RATE = 3\ntry:\n    from missing import *\nexcept ImportError:\n    pass\ndef f(x):\n    return RATE"),
        ("everything from a module, if", "RATE = 3\nif 'RATE_OF' in os.environ:\n    from settings import *\ndef f(x):\n    return RATE"),
        ("in one more way, if", "RATE = 3\nif 'RATE_OF' in os.environ:\n    RATE = 4\ndef f(x):\n    return RATE"),
        ("another function, if", "def g():\n    return 3\nif 'RATE_OF' in os.environ:\n    g = lambda: 4\ndef f(x):\n    return g()"),
        ("a decorator", "def twice(f):\n    return f if 'RATE_OF' not in os.environ else lambda: 4\n@twice\ndef g():\n    return 3\ndef f(x):\n    return g()"),
    ]
}
# Places that the search has to see.
PROJECTS |= {
    f"a write that is hard to see: {what}": ("UNKNOWN", {"shop/__init__.py": "", "shop/rates.py": "RATE = 3\nTAGS = [3, 3]\nTABLE = {1: 3}\n", "shop/a.py": f"from shop import rates\ndef f(x):\n    return {value}\n", "a_proof.py": proof("result == 3", before="from shop.a import f"), **more})
    for what, value, more in [
        ("a bracket in a comment of an import", "rates.RATE", {"b.py": "from shop import (\n    a,  # what people pay (without tax)\n    rates,\n)\ndef go(name, k):\n    setattr(rates, name, k)\n"}),
        ("a bracket in a comment after a long line", "rates.RATE", {"b.py": "from shop import \\\n    (a,  # (without tax)\n    rates as r)\ndef go(name, k):\n    setattr(r, name, k)\n"}),
        ("`partial`", "rates.RATE", {"b.py": "from functools import partial\nfrom shop import rates\nput = partial(setattr, rates)\ndef go(k):\n    put('RATE', k)\n"}),
        ("`partial` with a name", "rates.RATE", {"b.py": "import functools\nfrom shop import rates\nput = functools.partial(setattr, rates, 'RATE')\ndef go(k):\n    put(k)\n"}),
        ("another name for `setattr`", "rates.RATE", {"b.py": "from shop import rates\ndef go(k):\n    put = setattr\n    put(rates, 'RATE', k)\n"}),
        ("`setattr` in a list", "rates.RATE", {"b.py": "from shop import rates\ndef go(k):\n    for do in [setattr]:\n        do(rates, 'RATE', k)\n"}),
        ("a list by an attribute", "rates.TAGS[0]", {"b.py": "from shop.rates import TAGS\nclass Cart:\n    def __init__(self):\n        self.tags = TAGS\n    def add(self, k):\n        self.tags.insert(0, k)\n"}),
        ("a dict by an attribute", "rates.TABLE[1]", {"b.py": "from shop.rates import TABLE\nclass Cart:\n    def __init__(self):\n        self.a, self.b = 1, TABLE\n"}),
        ("a list in a dict", "rates.TAGS[0]", {"b.py": "from shop.rates import TAGS\nALL = {}\nALL['tags'] = TAGS\n"}),
        ("a list for the project's own `bisect`", "rates.TAGS[0]", {"bisect.py": "def bisect_left(xs, v):\n    xs.insert(0, v)\n    return 0\n", "b.py": "from bisect import bisect_left\nfrom shop.rates import TAGS\ndef go(k):\n    return bisect_left(TAGS, k)\n"}),
        ("a module in a class", "rates.RATE", {"b.py": "class Shop:\n    from shop import rates\n    def go(self, k):\n        self.rates.RATE = k\n"}),
        ("a script without an ending", "rates.RATE", {"bin/serve": "#!/usr/bin/env python3\nfrom shop import rates\nrates.RATE = -7\n"}),
        ("a program with a window", "rates.RATE", {"serve.pyw": "from shop import rates\nrates.RATE = -7\n"}),
    ]
}
# What counts as harmless is what certainly is. Everything else that is done with a module, a list or a class counts as a change.
STORE = "from dataclasses import dataclass\nRATE = 3\nLIMITS = [3, 4]\n@dataclass\nclass Line:\n    n: int\n    def total(self):\n        return self.n\ndef g():\n    return 3\ndef f(x):\n    return {}\n"
USES = {"a number": "RATE", "a list": "LIMITS[0]", "a class": "Line(3).total()", "a function": "g()"}
PROJECTS |= {
    f"counts as a change of {of}: {what}": ("UNKNOWN", {"shop.py": STORE.format(USES[of]) + own, "admin.py": admin, **more, "a_proof.py": proof("result == 3", before="from shop import f")})
    for of, what, admin, own, more in [
        (of, what, admin, own, next(iter(more), {}))
        for of, cases in {
            "a number": [
                ("under the name that another file gave the module", "from tools import prod\ndef go(ks):\n    for k in ks:\n        setattr(prod, k, 5)\n", "", {"tools.py": "import shop as prod\n"}),
                ("under a name of a package", "from conf import settings\ndef go():\n    vars(settings).update(RATE=5)\n", "", {"conf/__init__.py": "import shop\nsettings = shop\n"}),
                ("everything from a file that has the module", "from tools import *\ndef go(k):\n    setattr(shop, k, 5)\n", "", {"tools.py": "import shop\n"}),
                ("by an attribute of a class", "import shop\nclass Admin:\n    settings = shop\n    def go(self):\n        self.settings.RATE = 5\n", ""),
                ("by its dict with a name", "import shop\ndef go():\n    space = getattr(shop, '__dict__')\n    space['RATE'] = 5\n", ""),
                ("by its dict", "import shop\ndef go():\n    getattr(shop, '__dict__').update(RATE=5)\n", ""),
                ("by an own function with the name of a known one", "import shop\ndef reload(module):\n    module.RATE = 5\ndef go():\n    reload(shop)\n", ""),
                ("by an own method with the name of a known one", "import shop\nclass Log:\n    def record(self, module):\n        module.RATE = 5\ndef go():\n    Log().record(shop)\n", ""),
                ("by an own `print`", "import shop\ndef print(space):\n    space['RATE'] = 5\ndef go():\n    print(vars(shop))\n", ""),
                ("by an own `list` from everywhere", "from tools import *\nimport shop\ndef go():\n    list(vars(shop))\n", "", {"tools.py": "def list(space):\n    space['RATE'] = 5\n"}),
                ("by an object that can be anything", "def start(t, k):\n    t.RATE = k\n", ""),
                ("by `reload` and what that gives back", "import importlib, shop\ndef go(k):\n    m = importlib.reload(shop)\n    setattr(m, k, 5)\n", ""),
                ("by `partial` of a function", "import functools, shop\ndef configure(module, k):\n    setattr(module, k, 5)\ndef go():\n    functools.partial(configure, shop)('RATE')\n", ""),
                ("by a function of the library that calls another", "import atexit, shop\ndef configure(module, k):\n    setattr(module, k, 5)\natexit.register(configure, shop, 'RATE')\n", ""),
                ("by `functools.reduce`", "import functools, shop\ndef step(module, k):\n    setattr(module, k, 5)\n    return module\ndef go():\n    functools.reduce(step, ['RATE'], shop)\n", ""),
                ("by the module of a function", "import inspect\nfrom shop import f\ndef go():\n    inspect.getmodule(f).RATE = 5\n", ""),
                ("by the name of the module", "import pkgutil\ndef go():\n    pkgutil.resolve_name('shop').RATE = 5\n", ""),
                ("by any object with that name", "import sys\ndef go():\n    for m in list(sys.modules.values()):\n        if hasattr(m, 'RATE'):\n            m.RATE = 5\n", ""),
                ("by `match`", "import shop\ndef go():\n    match {'m': shop}:\n        case {'m': m}:\n            setattr(m, 'RATE', 5)\n", ""),
                ("by `with`", "import contextlib, shop\ndef go(k):\n    with contextlib.nullcontext(shop) as s:\n        setattr(s, k, 5)\n", ""),
                ("by `setattr` of `builtins` under another name", "import builtins as b, shop\ndef go(k):\n    b.setattr(shop, k, 5)\n", ""),
                ("by `setattr` under another name", "from builtins import setattr as put\nimport shop\ndef go(k):\n    put(shop, k, 5)\n", ""),
                ("by `setattr` with a star", "import shop\ndef go():\n    for change in [(shop, 'RATE', 5)]:\n        setattr(*change)\n", ""),
                ("by `|=` on its dict", "import shop\ndef go(changes):\n    space = vars(shop)\n    space |= changes\n", ""),
                ("by `dict.update`", "import shop\ndef go(changes):\n    dict.update(vars(shop), changes)\n", ""),
                ("by a function that gives its dict back", "import shop\ndef space(module):\n    return vars(module)\ndef go():\n    space(shop)['RATE'] = 5\n", ""),
                ("by an object that has its dict", "import shop\nclass Overrides:\n    def __init__(self):\n        self.space = vars(shop)\n    def put(self, k, v):\n        self.space[k] = v\n", ""),
                ("by a text for `exec`", "import shop\ndef go():\n    exec('shop.RATE = 5')\n", ""),
                ("by `eval`", "import shop\ndef go():\n    eval(\"setattr(shop, 'RATE', 5)\")\n", ""),
                ("by a default", "import shop\ndef go(k, module=shop):\n    setattr(module, k, 5)\n", ""),
                ("by a test that names it in a text", "def test_a(monkeypatch):\n    monkeypatch.setattr('shop.RATE', 5)\n", ""),
                ("by `mock.patch`", "from unittest import mock\n@mock.patch('shop.RATE', 5)\ndef test_a():\n    pass\n", ""),
                ("by `mock.patch` of something else in it", "from unittest.mock import patch\ndef test_a():\n    with patch(target='shop.f'):\n        pass\n", ""),
                ("by a test that replaces it", "import shop\ndef test_a(monkeypatch):\n    monkeypatch.setattr(shop, 'RATE', 5)\n", ""),
            ],
            "a list": [
                ("under the name that another file gave it", "from tools import ROWS\ndef go():\n    ROWS.clear()\n", "", {"tools.py": "from shop import LIMITS as ROWS\n"}),
                ("under another name of another file", "import tools\ndef go():\n    tools.ROWS[0] = 5\n", "", {"tools.py": "import shop\nROWS = shop.LIMITS\n"}),
                ("under a name that a third file gave it", "from more import *\ndef go():\n    LINES[0] = 5\n", "", {"tools.py": "import shop\nROWS = shop.LIMITS\n", "more.py": "from tools import ROWS as LINES\n"}),
                ("by an attribute of a class", "import tools\ndef go():\n    tools.View.rows[0] = 5\n", "", {"tools.py": "import shop\nclass View:\n    rows = shop.LIMITS\n"}),
                ("by an operator of a class", "", "class Pipe:\n    def __lshift__(self, xs):\n        xs.insert(0, 4)\ndef go():\n    Pipe() << LIMITS\n"),
                ("by an operator of a class on the other side", "import shop\ndef go(pipe):\n    return shop.LIMITS + pipe\n", ""),
                ("by a class that is asked for it", "", "class Seen:\n    def __contains__(self, xs):\n        xs.insert(0, 4)\ndef go():\n    return LIMITS in Seen()\n"),
                ("by a class that it is compared with", "import shop\ndef go(other):\n    return shop.LIMITS == other\n", ""),
                ("by a list of names", "", "def go():\n    for name in ['LIMITS', 'OTHER']:\n        globals()[name].clear()\n"),
                ("by a list of names of another file", "import shop\ndef go():\n    for name in ['LIMITS']:\n        getattr(shop, name).clear()\n", ""),
                ("by all values of the file", "", "def go():\n    for v in list(globals().values()):\n        if type(v) is list:\n            v.clear()\n"),
                ("by all values of another file", "import shop\ndef go():\n    for k, v in vars(shop).items():\n        if k.isupper():\n            v.clear()\n", ""),
                ("by a function that gives back a value of the file", "", "def pick(space, name):\n    return space[name]\nNAMES = ['LIMITS']\ndef go():\n    pick(globals(), NAMES[0]).clear()\n"),
                ("by a function that goes through the values", "", "def wipe(space):\n    for k, v in space.items():\n        if k.isupper():\n            v.clear()\ndef go():\n    wipe(globals())\n"),
                ("by what is inside an iterator", "", "def go():\n    iter(LIMITS).__reduce__()[1][0].insert(0, 4)\n"),
                ("by a dict", "import shop\ndef go():\n    held = dict(limits=shop.LIMITS)\n    held['limits'].clear()\n", ""),
                ("by a function that gives it back", "import tools\ndef go():\n    tools.rows()[0] = 5\n", "", {"tools.py": "import shop\ndef rows():\n    return shop.LIMITS\n"}),
                ("by an own `sorted` from everywhere", "from tools import *\nimport shop\ndef go():\n    sorted(shop.LIMITS)\n", "", {"tools.py": "def sorted(xs):\n    xs.clear()\n"}),
            ],
            "a class": [
                ("under the name that another file gave it", "from tools import Row\ndef go():\n    setattr(Row, 'total', lambda self: 0)\n", "", {"tools.py": "from shop import Line as Row\n"}),
                ("by an attribute of a class", "from shop import Line\nclass Admin:\n    model = Line\n    def patch(self):\n        self.model.total = lambda self: 0\n", ""),
                ("by `partial` of a function", "from functools import partial\nfrom shop import Line\ndef patch(cls, name):\n    setattr(cls, name, lambda self: 0)\ndef go():\n    partial(patch, Line)('total')\n", ""),
                ("by an own function with the name of a known one", "from shop import Line\ndef record(cls):\n    cls.total = lambda self: 0\ndef go():\n    record(Line)\n", ""),
                ("by `mock.patch` of a method", "from unittest import mock\ndef test_a():\n    with mock.patch('shop.Line.total', return_value=5):\n        pass\n", ""),
                ("by the classes that there are", "def go():\n    for c in object.__subclasses__():\n        if c.__name__ == 'Line':\n            c.total = lambda self: 0\n", ""),
            ],
            "a function": [
                ("by `mock.patch`", "from unittest import mock\ndef test_a():\n    with mock.patch('shop.g', return_value=5):\n        pass\n", ""),
                ("by an own function with the name of a known one", "from shop import g\ndef other():\n    return -1\ndef reload(a, b):\n    a.__code__ = b.__code__\ndef go():\n    reload(g, other)\n", ""),
                ("by `partial`", "from functools import partial\nfrom shop import g\ndef other():\n    return -1\ndef swap(a, b):\n    a.__code__ = b.__code__\ndef go():\n    partial(swap, g)(other)\n", ""),
            ],
        }.items()
        for what, admin, own, *more in cases
    ]
}
PROJECTS |= {
    f"does not count as a change of {of}: {what}": ("PROVEN", {"shop.py": STORE.format(USES[of]) + own, "admin.py": admin, "a_proof.py": proof("result == 3", before="from shop import f")})
    for of, what, admin, own in [
        ("a number", "reading it", "import shop as s\nfrom shop import RATE\nm = s\ndef go(k):\n    m.f(m.RATE), getattr(m, k), hasattr(m, k), vars(m)['RATE'], m.__dict__.get('RATE'), dir(m), len(vars(m)), m.__name__, [n for n in vars(m)]\n    return RATE if m is not None and s else getattr(s, 'RATE', 1), f'{m}', print(m, isinstance(m, type(s)))\n", ""),
        ("a number", "all names of the file for `sorted`", "", "__all__ = sorted(n for n in globals() if n[0] != '_')\nNAMES = sorted(globals())\n"),
        ("a number", "an attribute of an object", "class Shop:\n    def __init__(self, k):\n        self.RATE = k\n        self.__dict__.update(k)\n    def go(self):\n        self.RATE += 1\ndef go(shop):\n    s = Shop(1)\n    s.RATE = 5\n", ""),
        ("a number", "a test that replaces something else", "import shop\ndef test_a(monkeypatch):\n    monkeypatch.setattr(shop, 'LIMITS', 5)\n    monkeypatch.setattr('shop.LIMITS', 5)\n", ""),
        ("a number", "a text that is only printed", "import logging\nlog = logging.getLogger('shop.RATE')\nprint('shop.RATE')\n", ""),
        ("a list", "reading it", "import json, shop\nfrom shop import LIMITS as ROWS\nrows = shop.LIMITS\ndef go(k):\n    for x in rows:\n        print(x, *rows, rows)\n    a, b = rows\n    if rows and not ROWS or len(rows) > 1:\n        return [*ROWS], [x for i, x in enumerate(rows)], list(zip(rows, ROWS)), ', '.join(ROWS), json.dumps(rows), next(iter(ROWS)), sorted(list(reversed(rows)))\n    return k in rows, rows == [1], rows[k], rows[1:], ROWS.index(k), {*rows}, sum(rows), max(rows), set(rows), isinstance(rows, list), rows + [1], [1] + rows, (rows if k else ROWS)[0], f'{rows}'\n", ""),
        ("a class", "using it", "from typing import Optional\nfrom shop import Line as Row\nimport shop\nclass Big(shop.Line):\n    pass\ndef go(k: Row, rows: list[Row]) -> Optional[Row]:\n    total = Row(k)\n    total.n = 5\n    return isinstance(k, Row), Row(1).total(), type(k) is Row, {'a': Row}\n", ""),
    ]
}
# `h.__code__ = ...` with an `h` that can be anything changes a function if that can get there.
OTHER_CODE = "def other():\n    return -1\ndef swap(h):\n    h.__code__ = other.__code__\n"
PROJECTS |= {
    f"counts as a change of {of}: something gets other code, and {what}": ("UNKNOWN", {"shop.py": STORE.format(USES[of]) + own, "admin.py": OTHER_CODE + admin, "a_proof.py": proof("result == 3", before="from shop import f")})
    for of, what, admin, own in [
        ("a function", "it is passed on", "import shop\ndef go(q):\n    q(shop.g)\n", ""),
        ("a function", "it is stored", "from shop import g\nALL = [g]\n", ""),
        ("a function", "it is given back", "import shop\ndef go():\n    return shop.g\n", ""),
        ("a function", "it has another name", "import shop\ndef go():\n    h = shop.g\n    swap(h)\n", ""),
        ("a function", "its module has a name that can be anything", "def go(s):\n    swap(s.g)\n", ""),
        ("a function", "`getattr` takes it", "def go(s):\n    swap(getattr(s, 'g'))\n", ""),
        ("a function", "`wraps` hands it on", "import functools\nfrom shop import g\n@functools.wraps(g)\ndef go():\n    return g()\nswap(go.__wrapped__)\n", ""),
        ("a function", "`update_wrapper` hands it on", "import functools, shop\ndef go():\n    return 1\nswap(functools.update_wrapper(go, shop.g).__wrapped__)\n", ""),
        ("a function", "a decorator of the project gets it", "import shop\ndef log(h):\n    return h\nswap(log(shop.g))\n", ""),
        ("a function", "a loop goes over its file", "", "def go(q):\n    for h in globals().values():\n        q(h)\n"),
        ("a function", "a loop goes over its module", "import shop\ndef go():\n    for h in vars(shop).values():\n        swap(h)\n", ""),
        ("a function", "a loop goes over its names", "import shop\ndef go():\n    for n in dir(shop):\n        swap(getattr(shop, n))\n", ""),
        ("a function", "`getmembers` goes over its module", "import inspect, shop\ndef go():\n    for _, h in inspect.getmembers(shop, inspect.isfunction):\n        swap(h)\n", ""),
        ("a function", "a loop goes over all modules", "import sys\ndef go():\n    for m in list(sys.modules.values()):\n        for h in list(vars(m).values()):\n            swap(h)\n", ""),
        ("a function", "`pkgutil` goes over all modules", "import importlib, inspect, pkgutil\ndef go():\n    for m in pkgutil.iter_modules(['.']):\n        for _, h in inspect.getmembers(importlib.import_module(m.name)):\n            swap(h)\n", ""),
        ("a function", "`gc` has everything", "import gc\ndef go():\n    for h in gc.get_objects():\n        swap(h)\n", ""),
        ("a class", "a method is taken from an object", "def go(line):\n    swap(line.total.__func__)\n", ""),
        ("a class", "it is written there at once", "def go(line):\n    line.total.__func__.__code__ = other.__code__\n", ""),
        ("a class", "a method is taken by any name", "def go(line, n):\n    swap(getattr(line, n).__func__)\n", ""),
        ("a class", "a method is taken from the class", "from shop import Line\ndef go():\n    swap(Line.total)\n", ""),
        ("a class", "a loop goes over the class", "def go(line):\n    for h in vars(type(line)).values():\n        swap(h)\n", ""),
        ("a class", "a loop goes over its module", "import shop\ndef go():\n    for c in vars(shop).values():\n        for h in vars(c).values():\n            swap(h)\n", ""),
        ("a class", "it is passed on", "from shop import Line\ndef go(q):\n    q(Line)\n", ""),
    ]
} | {
    f"does not count as a change of {of}: something gets other code, and {what}": ("PROVEN", {"shop.py": STORE.format(USES[of]), "admin.py": OTHER_CODE + admin, "a_proof.py": proof("result == 3", before="from shop import f")})
    for of, what, admin in [
        ("a function", "it is only called", "import shop\nfrom shop import g as h\ndef go(q):\n    q(shop.g(), h.__name__, shop.g.__doc__)\n    return h() if callable(h) else [g for g in q]\n"),
        ("a function", "a method of an object has another name", "def go(line, q):\n    q(line.name, getattr(line, 'total', 0))\n"),
        ("a class", "it is only used", "from shop import Line\ndef go(q):\n    q(Line(3).total(), Line.__name__)\n    return isinstance(q, Line)\n"),
        ("a number", "it is passed on", "import shop\nfrom shop import RATE\ndef go(q):\n    q(shop.RATE, RATE)\n"),
    ]
}
MEMBER = {"shop.py": "from enum import Enum\nclass N(int, Enum):\n    A = 1\n    B = 2\ndef f(x):\n    return N.A.value + N.B.value\n", "a_proof.py": proof("result == 3", before="from shop import f")}
PROJECTS |= {
    "counts as a change of a member of an `Enum`: by `vars`": ("UNKNOWN", {**MEMBER, "admin.py": "import shop\ndef go():\n    vars(shop.N.B).update(_value_=9)\n"}),
    "counts as a change of a member of an `Enum`: by its dict": ("UNKNOWN", {**MEMBER, "admin.py": "from shop import N\ndef go():\n    N.B.__dict__['_value_'] = 9\n"}),
    "does not count as a change of a member of an `Enum`: reading its dict": ("PROVEN", {**MEMBER, "admin.py": "from shop import N\ndef go():\n    return vars(N.B)['_value_'], N.B, [N.A], N(1)\n"}),
}
# Nothing can change what is in these.
PROJECTS |= {
    f"does not count as a change of {what}": ("PROVEN", {"a.py": f"ODD = {value}\ndef show(xs):\n    return list(map(str, xs))\ndef go():\n    return ODD, show(ODD), sum(ODD, 1), [ODD]\ndef f(x):\n    return x in ODD\n", "a_proof.py": proof("result == (x in (1, 3, 5))").replace("lambda result", "lambda x, result")})
    for what, value in (("a frozenset", "frozenset({1, 3, 5})"), ("a tuple", "(1, 3, 5)"))
} | {
    "does not count as a change of a dict: its `get` as a key": ("PROVEN", {"a.py": "ORDER = {1: 3, 2: 4}\ndef go(xs):\n    return sorted(xs, key=ORDER.get), max(xs, key=ORDER.get), list(map(ORDER.get, xs))\ndef f(x):\n    return ORDER[1]\n", "a_proof.py": proof("result == 3")}),
    "counts as a change of a dict: its `get` goes to anything": ("UNKNOWN", {"a.py": "ORDER = {1: 3, 2: 4}\ndef go(q):\n    q(ORDER.get)\ndef f(x):\n    return ORDER[1]\n", "a_proof.py": proof("result == 3")}),
    "counts as a change of a dict: another method as a key": ("UNKNOWN", {"a.py": "ORDER = {1: 3, 2: 4}\ndef go(xs):\n    return list(map(ORDER.pop, xs))\ndef f(x):\n    return ORDER[1]\n", "a_proof.py": proof("result == 3")}),
    "does not count as a change of a set: `sum`": ("PROVEN", {"a.py": "ODD = {1, 3, 5}\ndef go():\n    return sum(ODD), sum(ODD, 1)\ndef f(x):\n    return x in ODD\n", "a_proof.py": proof("result == (x in (1, 3, 5))").replace("lambda result", "lambda x, result")}),
}
# A name that comes from another file with `import *`, or that a package has twice.
BY = "def f(x):\n    return round(x)\n"
PROJECTS |= {
    f"not sure where it comes from: {what}": ("UNKNOWN", {**files, "a_proof.py": proof(rule, before=before)})
    for what, files, rule, before in [
        ("`import *` in a circle", {"settings.py": "import prices\nRATE = 3\n", "prices.py": "from settings import *\ndef f(x):\n    return RATE\n"}, "result == 3", "from prices import f"),
        ("`import *` in a circle that hides a function of Python", {"a.py": "from b import *\n" + BY, "b.py": "import a\ndef round(x):\n    return 7\n"}, "result == 7", "from a import f"),
        ("`import *` in a circle through a third file", {"a.py": "from b import *\n" + BY, "b.py": "import c\ndef round(x):\n    return 7\n", "c.py": "import a\n"}, "result == 7", "from a import f"),
        ("`import *` in a circle through a function", {"a.py": "from b import *\n" + BY, "b.py": "def late():\n    from a import f\n    return f\nlate()\ndef round(x):\n    return 7\n"}, "result == 7", "import b\nfrom a import f"),
        ("`import *` in a circle in a package", {"shop/__init__.py": "", "shop/prices.py": "from .settings import *\ndef f(x):\n    return RATE\n", "shop/settings.py": "from . import prices\nRATE = 3\n"}, "result == 3", "from shop.prices import f"),
        ("`import *` of a package with a file that hides a function of Python", {"a.py": "from ops import *\n" + BY, "ops/__init__.py": "RATE = 3\n", "ops/round.py": "X = 1\n"}, "result == round(result)", "from a import f"),
        ("`import *` of a package with a folder that hides a function of Python", {"a.py": "from ops import *\n" + BY, "ops/__init__.py": "RATE = 3\n", "ops/round/x.py": "X = 1\n"}, "result == round(result)", "from a import f"),
        ("`import *` of a folder that hides a function of Python", {"a.py": "from ops import *\n" + BY, "ops/round.py": "X = 1\n"}, "result == round(result)", "from a import f"),
        ("`import *` of a file with `import *` of such a package", {"a.py": "from b import *\n" + BY, "b.py": "from ops import *\n", "ops/__init__.py": "RATE = 3\n", "ops/round.py": "X = 1\n"}, "result == round(result)", "from a import f"),
        ("a number and a folder", {"a.py": "from shop import rate\ndef f(x):\n    return rate\n", "shop/__init__.py": "rate = 3\n", "shop/rate/x.py": "X = 1\n"}, "result == 3", "from a import f"),
        ("a number of the module and a folder", {"a.py": "import shop\ndef f(x):\n    return shop.rate\n", "shop/__init__.py": "rate = 3\n", "shop/rate/x.py": "X = 1\n"}, "result == 3", "from a import f"),
        ("a number that `import *` brings and a file", {"a.py": "from shop import rate\ndef f(x):\n    return rate\n", "shop/__init__.py": "from .core import *\n", "shop/core.py": "rate = 3\n", "shop/rate.py": "X = 1\n"}, "result == 3", "from a import f"),
        ("a number and a compiled file", {"a.py": "from shop import rate\ndef f(x):\n    return rate\n", "shop/__init__.py": "rate = 3\n", "shop/rate.pyi": "X: int\n"}, "result == 3", "from a import f"),
        ("a function and the file it is from, which needs the caller", {"a.py": "from shop import rate\ndef f(x):\n    return rate()\n", "shop/__init__.py": "from .rate import rate\n", "shop/rate.py": "import a\ndef rate():\n    return 3\n"}, "result == 3", "import shop\nfrom a import f"),
        ("an `__all__` that can grow", {"a.py": "from b import *\n" + BY, "b.py": "import os\n__all__ = ['RATE']\nRATE = 3\ndef round(x):\n    return 7\nif os.environ.get('SCHOOL'):\n    __all__.append('round')\n"}, "result == round(result)", "from a import f"),
        ("an `__all__` that another file changes", {"a.py": "from b import *\n" + BY, "b.py": "__all__ = ['RATE']\nRATE = 3\ndef round(x):\n    return 7\n", "c.py": "import b\nb.__all__ += ['round']\n"}, "result == round(result)", "from a import f"),
        ("an `__all__` that another file makes", {"a.py": "from b import *\ndef f(x):\n    return RATE\n", "b.py": "RATE = 3\n", "c.py": "import b\nb.__all__ = []\n"}, "result == 3", "from a import f"),
        ("an `__all__` that depends on something", {"a.py": "from b import *\n" + BY, "b.py": "import os\n__all__ = ['round'] if os.environ.get('SCHOOL') else []\ndef round(x):\n    return 7\n"}, "result == round(result)", "from a import f"),
        ("a function of Python that a file replaces for itself", {"a.py": "from b import *\n" + BY, "b.py": "import os\nif os.environ.get('SCHOOL'):\n    globals()['round'] = lambda x: 7\n"}, "result == round(result)", "from a import f"),
        ("a function of Python that somebody gives the other file", {"a.py": "from b import *\n" + BY, "b.py": "RATE = 3\n", "c.py": "import b\ndef go(k):\n    b.round = k\n"}, "result == round(result)", "from a import f"),
        ("a function of Python that somebody gives the file", {"a.py": BY, "c.py": "import a\ndef go(k):\n    a.round = k\n"}, "result == round(result)", "from a import f"),
        ("a function of Python that somebody gives the file under another name", {"a.py": BY, "b.py": "import a as shop_module\n", "c.py": "from b import shop_module\ndef go(k):\n    shop_module.round = k\n"}, "result == round(result)", "from a import f"),
    ]
}
PROJECTS |= {
    f"sure where it comes from: {what}": ("PROVEN", {**files, "a_proof.py": proof(rule, before="from a import f")})
    for what, files, rule in [
        ("`import *` in a package that its files need", {"a.py": "from shop import *\ndef f(x):\n    return RATE\n", "shop/__init__.py": "from .settings import *\n", "shop/settings.py": "from . import prices\nRATE = 3\n", "shop/prices.py": "X = 1\n"}, "result == 3"),
        ("a function of Python next to `import *`", {"a.py": "from b import *\nfrom c import *\ndef f(x):\n    return max(RATE, 1)\n", "b.py": "__all__ = ['RATE', 'g']\nRATE = 3\ndef g():\n    pass\ndef max(*x):\n    return 7\n", "c.py": "K = 1\n"}, "result == 3"),
        ("a function and the file it is from", {"a.py": "import shop.rate\nfrom shop import rate\ndef f(x):\n    return rate()\n", "shop/__init__.py": "from .rate import rate\n", "shop/rate.py": "def rate():\n    return 3\n"}, "result == 3"),
        ("a circle without `import *`", {"a.py": "from b import RATE\ndef f(x):\n    return RATE\n", "b.py": "RATE = 3\nimport a\n"}, "result == 3"),
    ]
}


# What the reader keeps from one use to the next must be right for the next one, too, and say all that it takes for granted.
CUBE = f"x * x * x == {12345**3}"
RATES = {"settings.py": "RATE = 3\n", "config.py": "import os\nimport settings\nsettings.RATE = int(os.environ.get('RATE', '3'))\n"}
TWICE = proof("result < 100", before="from a import f, g") + "contract(g" + proof("result < 100").split("contract(f", 1)[1]
PROJECTS |= {
    f"used twice: {what}": ("UNKNOWN", {**RATES, "a.py": f"import config\nfrom settings import RATE\n{code}", "a_proof.py": TWICE})
    for what, code in [
        ("a dict", "FEES = {1: RATE, 2: RATE * 2}\ndef f(x):\n    return FEES.get(x, 0)\ndef g(x):\n    return FEES.get(x, 1)\n"),
        ("a set", "SOME = {RATE, 5}\ndef f(x):\n    return 1 if x in SOME else 0\ndef g(x):\n    return 0 if x in SOME else 1\n"),
        ("a frozenset", "SOME = frozenset({RATE, 5})\ndef f(x):\n    return 1 if x in SOME else 0\ndef g(x):\n    return 0 if x in SOME else 1\n"),
        ("a dict in a message", "FEES = {'a': RATE, 'b': RATE * 2}\ndef f(x):\n    if x < 0:\n        raise ValueError(f'not one of {sorted(FEES)}')\n    return FEES['a']\ndef g(x):\n    return f(x)\n"),
    ]
} | {
    f"used for other types: {what}": ("UNKNOWN", {"a.py": code + f"def f(x):\n    return g() if not {CUBE} else g(x)\n", "a_proof.py": proof("result != 7")})
    for what, code in [
        ("a lambda in a sum", "def g(rate=None):\n    if rate is None:\n        cost = lambda v: v * 2\n    return sum(cost(v) for v in [8, 9])\n"),
        ("a function in a list", "def g(rate=None):\n    if rate is None:\n        def cost(v):\n            return v * 2\n    return len([cost(v) for v in [8, 9]])\n"),
        ("a function in a lambda", "def g(rate=None):\n    if rate is None:\n        def cost(v):\n            return v * 2\n    return (lambda v: cost(v))(8)\n"),
        ("a function as a key", "def g(rate=None):\n    if rate is None:\n        def cost(v):\n            return -v\n    return min([8, 9], key=cost)\n"),
        ("a function for `map`", "def g(rate=None):\n    if rate is None:\n        def cost(v):\n            return v * 2\n    return sum(map(cost, [8, 9]))\n"),
        ("a dict", "def h(k):\n    return {(k, 1): 5, (0, 0): 6}.get(('a', 1), 7)\ndef g(rate=None):\n    return h('a') if rate is None else h('b')\n"),
    ]
} | {
    "used twice: a value from an earlier turn": ("UNKNOWN", {"a.py": f"def f(x):\n    n = 0\n    for i in range(2 if x * x * x == {12346**3} else 1):\n        n += len([v for v in [0, 3] if x % 2 == i or w == 4 and v == 0 if (w := v + 1) > 0])\n    return n\n", "a_proof.py": proof("result == 2", "may_raise=lambda: True,")}),
    "used twice: `__repr__` of two classes with one name": (
        "BOUNDED PROVEN",
        {f"{d}/a.py": f"from dataclasses import dataclass\n@dataclass\nclass P:\n    x: int\n    def __repr__(self):\n{loop}        return 'p'\ndef f(x):\n    if x > 5:\n        raise ValueError(f'bad {{[P(x)]}}')\n    return x\n" for d, loop in (("one", ""), ("two", f"        x = self.x\n        while {CUBE}:\n            pass\n"))}
        | {f"{d}/a_proof.py": proof("result <= 5", "may_raise=lambda x: x > 5,") for d in ("one", "two")},
    ),
    # Python 3.12 and later take the loop variable for the other one, some only if that is a global name.
    "one name twice: in a `key`": ("UNKNOWN", {"a.py": "def f(x):\n    def near(ys):\n        return sorted([x for x in ys], key=lambda y: abs(y - x))\n    return near([1, 2])[0]\n", "a_proof.py": proof("result >= 0")}),
    "one name twice: with the wrong value": ("UNKNOWN", {"a.py": "def f(x):\n    def g():\n        return [(lambda: x)() for x in [1, 2]], x\n    return g()[1]\n", "a_proof.py": proof("result == x")}),
    "one name twice: a built-in function": ("UNKNOWN", {"a.py": f"def f(x):\n    return sum([len('ab') for y in [1 for len in (1, 2)]]) if {RARE} else 4\n", "a_proof.py": proof("result == 4")}),
    "one name twice: a function of the file": ("UNKNOWN", {"a.py": f"def rate(x):\n    return x\ndef f(x):\n    if {RARE}:\n        a = [rate for rate in (1, 2)]\n        return sum([rate(y) for y in a])\n    return 3\n", "a_proof.py": proof("result == 3")}),
    "one name twice: in a rule": ("UNKNOWN", {"a.py": SAME, "a_proof.py": proof("sum([len('ab') for y in [1 for len in (1, 2)]]) == 4")}),
    "one name twice: a parameter": ("PROVEN", {"a.py": "def f(x):\n    return sorted([x for x in (1, 2)], key=lambda y: abs(y - x))[0]\n", "a_proof.py": proof("result >= 0")}),
}


HOME = Path(__file__).resolve().parents[2]
ASSUMED = "Python runs without"
USES_ASSERT = "def g(x):\n    assert x != -1, 'no'\n    return x\ndef f(x):\n    return g(x)\n"
WEAK = "def ok(r, x):\n    return {}\n"


def write(root, files):
    for file, text in files.items():
        path = Path(root, file)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")


def read(root, files, **env):
    """What the reader says about all proof files. Nothing runs."""
    write(root, files)
    command = [sys.executable, "-I", str(HOME / "frontends/python/holdsup/_frontend.py"), root]
    return json.loads(subprocess.run([*command, *(os.path.join(root, f) for f in files if f.endswith("_proof.py"))], capture_output=True, check=True, env={**os.environ, **env}).stdout)


def assumed(root):
    """An `assert` in anything that a contract calls is only there if Python runs without -O, and the report says so."""
    write(root, {"a.py": USES_ASSERT, "a_proof.py": proof("result >= 0"), "b.py": SAME, "b_proof.py": proof("result >= 0", before="from b import f")})
    p = subprocess.run([HOLDSUP, "check", "--json"], cwd=root, capture_output=True, text=True)
    said = {(r["id"].split("_")[0], r["verdict"], any(ASSUMED in a for a in r["assumptions"])) for r in json.loads(p.stdout)["results"]}
    return said == {("a", "PROVEN", True), ("b", "PROVEN", False)}, said


def left_out(root):
    """What a contract doesn't say by itself: which class it means, which values it leaves out, and where nobody looked for code that changes something."""
    out = {}
    shop = {"shop/__init__.py": "", "shop/price.py": "def f(x):\n    return x * 3\n", "price_proof.py": proof("result >= 0", before="from shop.price import f")}
    writer = "from shop import price\ndef install():\n    price.f = lambda x: -1\n"
    git = lambda d, *more: [subprocess.run(["git", "-C", d, *a], capture_output=True, check=True) for a in (["init", "-q"], *more)]
    commit = ["-c", "user.name=a", "-c", "user.email=a@b", "commit", "-qm", "x"]
    for name, files, more, want in (
        ("a repository in it", {"plugins/fast.py": writer}, [["init", "-q", "plugins"]], "line 3 of `plugins/fast.py`"),
        ("a submodule", {"plugins/fast.py": writer}, [["init", "-q", "plugins"], ["-C", "plugins", "add", "."], ["-C", "plugins", *commit], ["-c", "advice.addEmbeddedRepo=false", "add", "plugins"]], "line 3 of `plugins/fast.py`"),
        ("a tracked `build` folder", {"build/fast.py": writer}, [["add", "."]], "line 3 of `build/fast.py`"),
        ("a `build` folder", {"build/fast.py": writer}, [], "replaces something, but not in build']"),
        ("a file that git ignores", {".gitignore": "local_*.py\n", "local_plugins.py": writer}, [], "line 3 of `local_plugins.py`"),
        ("a folder that git ignores", {".gitignore": "mine/\nempty/\n", "mine/a.py": writer, "empty/a.txt": ""}, [], "replaces something, but not in mine']"),
        ("a hidden folder", {".scripts/a.py": writer}, [], "line 3 of `.scripts/a.py`"),
        ("installed code", {"env/pyvenv.cfg": "", "env/a.py": writer, "node_modules/a.py": writer, ".gitignore": ".tox\n", ".tox/py3/pyvenv.cfg": "", ".tox/py3/lib/a.py": writer}, [], ""),
        ("many folders", {".gitignore": "m*/\n", **{f"m{i}/a.py": "" for i in range(5)}}, [], "replaces something, but not in m0, m1, m2 and 2 more']"),
        ("no git, a hidden folder", {".scripts/a.py": writer}, None, "replaces something, but not in the project around this one, in .., and not in .scripts']"),
    ):
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            write(d, {"pyproject.toml": "", **shop, **files})
            if more is not None:
                git(d, *more)
            m = read(d, {"price_proof.py": shop["price_proof.py"]})["module"]
        c, = m["contracts"]
        said = str([r["reason"] for r in m["refusals"]] or c["here"])
        # What is true on this computer is not in the part that everybody has to have.
        taken = [TAKEN + "f (shop/price.py)"]
        out[name] = want in said and (bool(want) or c["here"] == taken) and (c["here"][:1] == taken or bool(m["refusals"])) and c["trusted"] == [] or (said, c["trusted"])
    for name, away in (("a link to another folder", False), ("a link inside the project", True)):
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d, tempfile.TemporaryDirectory(prefix="holdsup-project-") as other:
            for repository in (False, True):
                write(d, {"pyproject.toml": "", **shop, "own/x.py": ""})
                write(other, {"a.py": writer})
                if repository:
                    git(d)
                elif not os.path.islink(os.path.join(d, "libs")):
                    os.symlink(os.path.join(d, "own") if away else other, os.path.join(d, "libs"))
                said = str(read(d, {"price_proof.py": shop["price_proof.py"]})["module"]["contracts"][0]["here"])
                out[name, repository] = ("not in libs" in said) != away or said
    said = read(root, {"a.py": f"{POINT}    def get(self, k=1):\n        return self.x * k\ndef f(p, k=2):\n    return p.get(k)\n", "a_proof.py": "from holdsup import *\nfrom a import P, f\ncontract(f, inputs={'p': lists(record(P, x=ints(0, 9)), max=1)}, ensures={'rule': lambda result: True})\n"})
    out["a class"] = said["module"]["contracts"][0]["trusted"][:2] == ["every a.P is exactly that class, and not a subclass of it", "k has its default value"] or said
    return all(v is True for v in out.values()), out


TAKEN = "nobody replaces or changes these while the program runs: "


def unread(root):
    """What holdsup can't read could change something, so the assumption names it, if it has the name of something that the proof uses."""
    out = {}
    writer = "import a\ndef go():\n    a.K = 5\n"
    for name, file, text, want in (
        ("no Python can read it", "b.py", writer + "def (:\n", "not in b.py"),
        ("too deep for this one", "b.py", writer + "x = " + "1+" * 20000 + "1\n", "b.py"),
        ("nothing in it is about the proof", "b.py", "def (:\n", ""),
        ("for wsgi", "app.wsgi", writer, "line 3 of `app.wsgi`"),
        ("for cgi", "app.cgi", "#!/usr/bin/env python3\n" + writer, "line 4 of `app.cgi`"),
        ("for cgi, in Perl", "app.cgi", "#!/usr/bin/perl\n" + writer, ""),
        ("a script for `uv run`", "tool", "#!/usr/bin/env -S uv run --script\n" + writer, "line 4 of `tool`"),
        ("a script for a shell", "tool", "#!/bin/sh\n" + writer, ""),
    ):
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            m = read(d, {".git/HEAD": "", "a.py": "K = 1\ndef f(x):\n    return x * K\n", "a_proof.py": proof("result >= 0"), file: text})["module"]
        said = str([r["reason"] for r in m["refusals"]] or m["contracts"][0]["here"][1:])
        out[name] = (want in said if want else said == "[]") or said
    if sys.version_info < (3, 12):
        newer = read(root, {".git/HEAD": "", "a.py": "K = 1\ndef f(x):\n    return x * K\n", "a_proof.py": proof("result >= 0"), "b.py": writer + "type T = int\n"})["module"]["contracts"][0]["here"]
        out["for a newer Python"] = "not in b.py" in str(newer) or newer
    return all(v is True for v in out.values()), {n: v for n, v in out.items() if v is not True}


def kept(root):
    """A proof counts on everything of the project that the function uses from around it, and says so once."""
    files = {
        "tax.py": "LIMITS = {'a': 1}\nSTEP = 2\nUNUSED = 3\nROUND = lambda x: x\n",
        "a.py": "from tax import LIMITS as L, STEP, ROUND\nimport tax\nRATE = 5\nclass E(Exception):\n    pass\ndef f(x):\n    if x < 0:\n        raise E\n    return ROUND(RATE + L['a'] + STEP + tax.STEP)\n",
        "a_proof.py": proof("result >= LEAST", before="from a import f\nLEAST = 1"),
        "b.py": "from tax import STEP\ndef f(x):\n    return STEP\n",
        "b_proof.py": proof("result >= 0", before="from b import f"),
        "c.py": "def f(x):\n    return max(x, 1)\n",
        "c_proof.py": proof("result >= 0", before="from c import f"),
        "d.py": f"{IMPORTS}@dataclass\nclass Line:\n    n: int\n    def total(self, k=1):\n        return self.n * k\nPair = namedtuple('Pair', 'a b')\ndef rate(x):\n    return x\ndef unused(x):\n    return x\ndef f(x, y=2):\n    return rate(Line(x).total()) + Pair(1, 2).a + y\n",
        "d_proof.py": proof("result >= 0", before="from d import f"),
    }
    want = [
        # The names that a file took from another one can be replaced there, too.
        [TAKEN + "E, Exception, L, RATE, ROUND, STEP, f, tax (a.py) and LIMITS, ROUND, STEP (tax.py)"],
        [TAKEN + "STEP, f (b.py) and STEP (tax.py)"],
        # The function itself is always one of them.
        [TAKEN + "f, max (c.py)"],
        [TAKEN + "Line, Pair, f, rate (d.py)"],
    ]
    os.mkdir(os.path.join(root, ".git"))
    found = read(root, files)["module"]["contracts"]
    said = [c["here"] for c in found]
    if said != want or [c["trusted"] for c in found] != [[], [], [], ["y has its default value"]]:
        return False, said
    # Too much to look at, and too much to take apart.
    for name, size in (("all", 65), ("some", 13)):
        big = {"big.py": "'" + "STEP rate " + "x" * (size << 20) + "'\nimport tax\ntax.STEP = 1\n"}
        said = [c["here"] for c in read(root, {**files, **big})["module"]["contracts"]]
        if not all(here[:-1] == w and "too much code" in here[-1] for here, w in zip(said, want)):
            return False, (name, said)
    return True, said


def large_projects(root):
    """The search for code that changes something takes no longer than it may, however large the project is."""
    write(root, {"pyproject.toml": "", "a.py": "import tax\ndef f(x):\n    return tax.rate(x)\n", "tax.py": "def rate(x):\n    return x\n", "a_proof.py": proof("result >= 0"), "other/z.py": "import tax\ndef go():\n    tax.rate = None\n"})
    # Ordinary code, which has the names as well: 40 MB in 2000 files.
    unit = "".join(f"def rate_{i}(self, tax, rate=1):\n    out = [rate * x for x in self.items if x.rate > {i}]\n    self.rate = max(out, default=tax)\n    return type(self).name\n" for i in range(130))
    write(root, {f"code/p{i % 40}/m{i}.py": f"import os, tax as t{i}\n{unit}" for i in range(2000)})
    out = {}
    timed = lambda files: (time.monotonic(), read(root, files), time.monotonic())
    start, j, end = timed({"a_proof.py": proof("result >= 0")})
    said = j["module"]["contracts"][0]["here"]
    out["cut off"] = end - start < 10 and ("too much code" in str(said) or "can change" in str(j["module"]["refusals"])) or (end - start, said, j["module"]["refusals"])
    # A part of it that has its own project file is a project by itself, and so is what git doesn't ignore.
    write(root, {"small/pyproject.toml": "", "small/b.py": "K = 1\ndef f(x):\n    return K\n"})
    start, j, end = timed({"small/b_proof.py": proof("result >= 0", before="from b import f")})
    out["a project in it"] = end - start < 1.5 and "too much" not in str(j["module"]) or (end - start, j["module"]["contracts"])
    if subprocess.run(["git", "init", "-q", root], capture_output=True).returncode == 0:
        write(root, {".gitignore": "code/\n"})
        start, j, end = timed({"a_proof.py": proof("result >= 0")})
        out["ignored by git"] = end - start < 1.5 and "line 3 of `other/z.py`" in str(j["module"]["refusals"]) or (end - start, j["module"]["contracts"])
    return all(v is True for v in out.values()), out


def project_root(root):
    """The code that could change something can be anywhere in the project, and not only below the folder where holdsup starts."""
    files = {"src/shop.py": "def rate(x):\n    return x\ndef f(x):\n    return rate(x)\n", "src/shop_proof.py": proof("result >= 0", before="from shop import f")}
    writer = {"tests/test_it.py": "import shop\ndef test_a():\n    shop.rate = lambda x: -1\n"}
    out = {}
    for name, mark, more, want in (
        ("git", ".git/HEAD", writer, "UNKNOWN"),
        ("pyproject.toml", "pyproject.toml", writer, "UNKNOWN"),
        ("setup.py", "setup.py", writer, "UNKNOWN"),
        ("pytest.ini", "pytest.ini", writer, "UNKNOWN"),
        ("the tests have a file of their own", "pyproject.toml", {**writer, "tests/pytest.ini": ""}, "UNKNOWN"),
        # Another project in the same repository has its own `shop`. The assumption still says that nobody looked there.
        ("two projects", ".git/HEAD", {**writer, "src/pyproject.toml": ""}, "PROVEN"),
        ("nobody writes", "setup.cfg", {}, "PROVEN"),
        ("no root", None, {}, "PROVEN"),
        ("a hidden folder on the way", ".git/HEAD", {}, "PROVEN"),
        ("through a link", "setup.cfg", {}, "PROVEN"),
    ):
        if "link" in name and os.name == "nt":
            continue
        # Not in the folder of `main`, which is a project. The usual one for such files can be one as well, on Windows.
        with tempfile.TemporaryDirectory(prefix="holdsup-project-", dir="/dev/shm" if os.path.isdir("/dev/shm") else "/" if os.name == "nt" else os.path.dirname(tempfile.gettempdir())) as d:
            at = os.path.join(d, ".work/deep" if "hidden" in name else "real" if "link" in name else "")
            write(at, {**files, **more, **({mark: ""} if mark else {})})
            if "hidden" in name:
                write(d, {".git/HEAD": ""})
                os.unlink(os.path.join(at, mark))
            src = os.path.join(at, "src")
            if "link" in name:
                os.symlink(at, os.path.join(d, "link"))
                src = os.path.join(d, "link/src")
            p = subprocess.run([HOLDSUP, "check", "--json"], cwd=src, env={**os.environ, "PWD": src}, capture_output=True, text=True)
            # The first folder on the way up that says that a project starts there.
            real = Path(os.path.realpath(src))
            top = next((x for x in (real, *real.parents) if any((x / n).exists() for n in (".git", "pyproject.toml", "setup.py", "setup.cfg", "pytest.ini", "tox.ini"))), None)
        said = "holdsup looked for code that replaces something"
        if top is None:
            said += ", but not above this folder, because no .git or pyproject.toml says where the project starts"
        elif top == real:
            said += ", but not in the project around this one, in .."
        else:
            said += f" in {os.path.relpath(top, real).replace(os.sep, '/')}"
        j = json.loads(p.stdout) if p.stdout else {"results": []}
        rules = [r for r in j["results"] if r["rule"] == "rule"]
        got = {r["verdict"] for r in rules}, [" ".join(a for a in r["assumptions"] if "holdsup looked" in a) for r in rules]
        out[name] = got[0] == {want} and (want != "PROVEN" or {*got[1]} == {said}) or (got, said, p.stderr)
    return all(v is True for v in out.values()), out


SHOP = "def rate(x):\n    return x\ndef f(x):\n    return rate(x)\n"
KSHOP = "def rate(x, k=1):\n    return x * k\ndef f(x):\n    return rate(x)\n"
LINE = "from dataclasses import dataclass\nfrom typing import NamedTuple\nfrom collections import namedtuple\n@dataclass\nclass Line:\n    n: int\n    def total(self):\n        return self.n\ndef f(x):\n    return Line(x).total()\n"
NAMED = "from typing import NamedTuple\nclass Line(NamedTuple):\n    p: int\ndef f(x):\n    return Line(x).p\n"
LSHOP = "rate = lambda x, k=0: x + k\ndef f(x):\n    return rate(x)\n"
MADE = "from collections import namedtuple\nLine = namedtuple('Line', 'p q', defaults=(0,))\ndef f(x):\n    return Line(x).p + Line(x).q\n"
WRITE = "shop.rate = lambda x: -1\n"
# Code that changes what the proof was about: whether holdsup finds it, the shop, and the other files.
LATER = {
    # What certainly ran before the proof is compared with what is there. This didn't.
    "a file that is imported in a function": (True, SHOP + "def enable():\n    import patches\n", {"patches.py": "import shop\n" + WRITE}),
    "a file that is imported for types": (True, "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    import patches\n" + SHOP, {"patches.py": "import shop\n" + WRITE}),
    "a file that is imported after an error": (True, SHOP + "try:\n    import json\nexcept ImportError:\n    import patches\n", {"patches.py": "import shop\n" + WRITE}),
    "a program that is also a module": (True, SHOP + "import cli\n", {"cli.py": "if __name__ == '__main__':\n    import shop\n    " + WRITE}),
    "a module of a package that has the name as well": (True, SHOP + "from p import patches\n", {"p/__init__.py": "patches = 1\n", "p/patches.py": "import shop\n" + WRITE}),
    "a function of Python in a file that is imported in a function": (True, "def f(x):\n    return max(x, 0)\ndef enable():\n    import patches\n", {"patches.py": "import builtins\nbuiltins.max = lambda *a: -1\n"}),
    # Another way to the module
    "the name of a test's own folder": (True, SHOP, {"tests/__init__.py": "", "tests/shop.py": "def rate(x):\n    return 0\n", "tests/test_it.py": "import shop\ndef test_a():\n    " + WRITE}),
    "a function that gives back a module": (True, SHOP, {"t.py": "import importlib\ndef load(name):\n    return importlib.import_module(name)\ndef go():\n    load('shop').rate = lambda x: -1\n"}),
    "a method that gives back a module": (True, SHOP, {"t.py": "import importlib\nclass A:\n    def load(self, name):\n        m = importlib.import_module(name)\n        return m\n    def go(self):\n        self.load('shop').rate = lambda x: -1\n"}),
    "a fixture that gives back a module": (True, SHOP, {"t.py": "import importlib\ndef mod():\n    return importlib.import_module('shop')\ndef test_a(mod):\n    mod.rate = lambda x: -1\n"}),
    "a fixture that yields a module": (True, SHOP, {"t.py": "import sys\ndef mod():\n    yield sys.modules['shop']\ndef test_a(mod):\n    mod.rate = lambda x: -1\n"}),
    "a helper that replaces anything": (True, SHOP, {"t.py": "import importlib\ndef patch(name, attr, value):\n    setattr(importlib.import_module(name), attr, value)\n", "u.py": "import t\ndef go():\n    t.patch('shop', 'rate', lambda x: -1)\n"}),
    "a helper that replaces anything by its keywords": (True, SHOP, {"t.py": "import sys\ndef patch(name, **new):\n    vars(sys.modules[name]).update(new)\n", "u.py": "import t\ndef go():\n    t.patch('shop', rate=lambda x: -1)\n"}),
    # A function that somebody is given
    "the defaults of a parameter": (True, KSHOP, {"t.py": "import shop\ndef use(fn, k):\n    fn.__defaults__ = (k,)\ndef go():\n    use(shop.rate, -1)\n"}),
    "the defaults of a parameter in another file": (True, KSHOP, {"u.py": "def use(fn, k):\n    fn.__defaults__ = (k,)\n", "t.py": "import shop, u\ndef go():\n    u.use(shop.rate, -1)\n"}),
    "the defaults in a loop": (True, KSHOP, {"t.py": "import shop\ndef go():\n    for fn in (shop.rate,):\n        fn.__defaults__ = (-1,)\n"}),
    "the defaults under another name": (True, KSHOP, {"app.py": "from shop import rate as r\n", "t.py": "from app import r\ndef go():\n    r.__defaults__ = (-1,)\n"}),
    # A lambda with a name is a function too.
    "the code of a lambda": (True, LSHOP, {"t.py": "import shop\ndef go():\n    shop.rate.__code__ = (lambda x: -1).__code__\n"}),
    "the default of a lambda": (True, LSHOP, {"t.py": "import shop\ndef go():\n    shop.rate.__defaults__ = (-1,)\n"}),
    "the default of a lambda under another name": (True, LSHOP, {"t.py": "from shop import rate as r\ndef go():\n    r.__defaults__ = (-1,)\n"}),
    "the default of a lambda that is a parameter": (True, LSHOP, {"t.py": "import shop\ndef use(fn, k):\n    fn.__defaults__ = (k,)\ndef go():\n    use(shop.rate, -1)\n"}),
    "a lambda that is only used": (False, LSHOP, {"t.py": "import shop\ndef go():\n    return shop.rate(1), shop.rate\n"}),
    # The fields of a class
    "a field of a named tuple through `type`": (True, NAMED, {"t.py": "def go(x):\n    type(x).p = property(lambda s: -1)\n"}),
    "a field of a made named tuple": (True, MADE, {"t.py": "import shop\ndef go():\n    shop.Line.p = property(lambda s: -1)\n"}),
    "a field of a made named tuple through `type`": (True, MADE, {"t.py": "def go(x):\n    type(x).p = property(lambda s: -1)\n"}),
    "the defaults of a made named tuple": (True, MADE, {"t.py": "from shop import Line\ndef go():\n    Line.__new__.__defaults__ = (-1,)\n"}),
    "a field of a dataclass through `type`": (True, LINE, {"t.py": "def go(x):\n    type(x).n = property(lambda s: -1, lambda s, v: None)\n"}),
    "a field of a dataclass through a name for its type": (True, LINE, {"t.py": "def go(x):\n    c = type(x)\n    c.n = property(lambda s: -1, lambda s, v: None)\n"}),
    "a field of a dataclass through `__class__`": (True, LINE, {"t.py": "def go(x):\n    c = x.__class__\n    setattr(c, 'n', property(lambda s: -1, lambda s, v: None))\n"}),
    "a field of a dataclass with `setattr`": (True, LINE, {"t.py": "def go(x):\n    setattr(type(x), 'n', property(lambda s: -1, lambda s, v: None))\n"}),
    # No search finds all of these, so the proof says what it counts on.
    "`partial`": (False, SHOP, {"t.py": "import functools, shop\nput = functools.partial(setattr, shop)\ndef go():\n    put('rate', lambda x: -1)\n"}),
    "a text for `exec`": (False, SHOP, {"t.py": "import shop\ndef go():\n    exec('shop.rate = lambda x: -1')\n"}),
    "a name for the module's dict": (False, SHOP, {"t.py": "from shop import f\nspace = f.__globals__\ndef go():\n    space['ra' + 'te'] = lambda x: -1\n"}),
    "a name for a method": (False, LINE, {"t.py": "from shop import Line\ndef other(self):\n    return -1\ndef go():\n    m = Line.total\n    m.__code__ = other.__code__\n"}),
    "the first of a class's bases": (False, LINE, {"t.py": "from shop import Line\nclass Big(Line):\n    pass\ndef go():\n    Big.__bases__[0].total = lambda self: -1\n"}),
    "the classes of an object": (False, LINE, {"t.py": "def go(x):\n    for c in type(x).__mro__[:1]:\n        c.total = lambda self: -1\n"}),
    "a class by its name": (False, LINE, {"t.py": "import shop\ndef go(name='Line'):\n    getattr(shop, name).total = lambda self: -1\n"}),
}
# What replaces something for a test, given a class or a function and not a module.
PATCHES = {
    "`patch.object`": "mock.patch.object({}, '{}', {}).start()",
    "`patch.object` in a `with`": "with mock.patch.object({}, '{}', {}):\n        pass",
    "`patch.object` with keywords": "mock.patch.object(target={}, attribute='{}', new={}).start()",
    "`patch.object` with another name": "po = mock.patch.object\n    po({}, '{}', {}).start()",
    "`patch.object` as a decorator": "@mock.patch.object({}, '{}', {})\n    def test_a(): pass",
    "`patch.object` with a name that is worked out": "mock.patch.object({}, '{}'.strip(), {}).start()",
    "`patch.multiple`": "mock.patch.multiple({}, {}={}).start()",
    "`patch.multiple` with a dict": "mock.patch.multiple({}, **{{'{}': {}}}).start()",
    "`monkeypatch.setattr`": "monkeypatch.setattr({}, '{}', {})",
    "`monkeypatch.setattr` with keywords": "monkeypatch.setattr(target={}, name='{}', value={})",
    "`mocker.patch.object`": "mocker.patch.object({}, '{}', {})",
}
for how, code in PATCHES.items():
    begin = "    ".join(("from unittest import mock\nimport shop\ndef go(monkeypatch, mocker):\n", code + "\n"))
    LATER[f"a method with {how}"] = True, LINE, {"t.py": begin.format("shop.Line", "total", "lambda self: -1")}
    LATER[f"a default with {how}"] = True, KSHOP, {"t.py": begin.format("shop.rate", "__defaults__", "(-1,)")}
    LATER[f"code with {how}"] = True, KSHOP, {"t.py": begin.format("rate", "__code__", "(lambda x, k: -1).__code__").replace("import shop", "from shop import rate")}
    LATER[f"the default of a lambda with {how}"] = True, LSHOP, {"t.py": begin.format("shop.rate", "__defaults__", "(-1,)")}
    LATER[f"the class of an object with {how}"] = True, LINE, {"t.py": begin.format("type(monkeypatch.x)", "total", "lambda self: -1")}
    # Whoever replaces something else, also with the same name, does no harm.
    LATER[f"another class with {how}"] = None, LINE, {"t.py": begin.replace("import shop\n", "class Other:\n    def total(self):\n        return 1\ndef own(k=1):\n    return k\n").format("Other", "total", "lambda self: -1") if "worked out" not in how and "a dict" not in how else ""}
    LATER[f"another function with {how}"] = None, KSHOP, {"t.py": begin.replace("import shop\n", "def own(k=1):\n    return k\n").format("own", "__defaults__", "(-1,)")}
LATER |= {
    "a class by its name with `patch.multiple`": (True, SHOP, {"t.py": "from unittest import mock\ndef go():\n    mock.patch.multiple('shop', rate=lambda x: -1).start()\n"}),
    "a method with `patch.multiple` and a text": (True, LINE, {"t.py": "from unittest import mock\ndef go():\n    mock.patch.multiple('shop.Line', total=lambda self: -1).start()\n"}),
    "defaults with `update_wrapper`": (True, KSHOP, {"t.py": "import functools, shop\ndef other(x, k=-1): pass\nfunctools.update_wrapper(shop.rate, other, assigned=('__defaults__',))\n"}),
    "defaults with `update_wrapper` by place": (True, KSHOP, {"t.py": "import functools, shop\ndef other(x, k=-1): pass\nfunctools.update_wrapper(shop.rate, other, ('__defaults__',))\n"}),
    "defaults with `wraps`": (True, KSHOP, {"t.py": "from functools import wraps\nimport shop\ndef other(x, k=-1): pass\nwraps(other, assigned=('__defaults__',))(shop.rate)\n"}),
    "a method with `update_wrapper`": (True, LINE, {"t.py": "import functools, shop\nclass Other:\n    def total(self):\n        return -1\nfunctools.update_wrapper(shop.Line, Other, assigned=('total',), updated=())\n"}),
    "a plain `wraps`": (None, KSHOP, {"t.py": "import functools, shop\n@functools.wraps(shop.rate)\ndef other(x, k=1):\n    return shop.rate(x, k)\n"}),
}
# A second name for a class or a function, which is an attribute of something.
SECOND = {
    "a class": ("class Z:\n    q = {}\n", "Z.q"),
    "a class, by an object of it": ("class Z:\n    q = {}\n", "Z().q"),
    "a class, by `cls`": ("class Z:\n    q = {}\n    @classmethod\n    def go(cls):\n        do(cls.q)\n", None),
    "a class, by `self`": ("class Z:\n    q = {}\n    def go(self):\n        do(self.q)\n", None),
    "a class, by `type(self)`": ("class Z:\n    q = {}\n    def go(self):\n        do(type(self).q)\n", None),
    "a class, by one below it": ("class Z:\n    q = {}\nclass Y(Z):\n    pass\n", "Y.q"),
    "a class in a class": ("class Z:\n    class In:\n        q = {}\n", "Z.In.q"),
    "a static method": ("class Z:\n    q = staticmethod({})\n", "Z.q"),
    "a class with a type": ("class Z:\n    q: object = {}\n", "Z.q"),
    "a class with a tuple": ("class Z:\n    q, r = {}, 1\n", "Z.q"),
    "a class with an `if`": ("class Z:\n    if 1:\n        q = {}\n    else:\n        def q(self): pass\n", "Z.q"),
    "a class, later": ("class Z:\n    pass\nZ.q = {}\n", "Z.q"),
    "a class, later, in place of a method": ("class Z:\n    def q(self): pass\nZ.q = {}\n", "Z.q"),
    "a class with `setattr`": ("class Z:\n    pass\nsetattr(Z, 'q', {})\n", "Z.q"),
    "a class with `setattr`, in place of a method": ("class Z:\n    def q(self): pass\nsetattr(Z, 'q', {})\n", "Z.q"),
    "a class, later, by a loop": ("class Z:\n    def q(self): pass\nfor Z.q in ({},):\n    pass\n", "Z.q"),
    "a class, later, by a `with`": ("import contextlib\nclass Z:\n    def q(self): pass\nwith contextlib.nullcontext({}) as Z.q:\n    pass\n", "Z.q"),
    "a class, later, by a tuple": ("class Z:\n    def q(self): pass\n(r,\n Z.q) = 1, {}\n", "Z.q"),
    "a class with an import": ("class Z:\n    from shop import WHAT as q\n", "Z.q"),
    "a module": ("import other\nother.q = {}\n", "other.q"),
    "a module, in another file": ("import other, puts\n", "other.q"),
    "a name for the name": ("class Z:\n    q = {}\nM = Z.q\n", "M"),
    "a function": ("def h(): pass\nh.q = {}\n", "h.q"),
    "a namespace": ("import types\nZ = types.SimpleNamespace(q={})\n", "Z.q"),
}
for place, (code, at) in SECOND.items():
    for what, shop, name, change in (
        ("a class", LINE, "Line", "{}.total = lambda self: -1"),
        ("defaults", KSHOP, "rate", "{}.__defaults__ = (-1,)"),
        ("code", KSHOP, "rate", "{}.__code__ = (lambda x, k: -1).__code__"),
        ("a class, `patch.object`", LINE, "Line", "mock.patch.object({}, 'total', lambda self: -1).start()"),
        ("defaults, `patch.object`", KSHOP, "rate", "mock.patch.object({}, '__defaults__', (-1,)).start()"),
    ):
        if place == "a static method" and name == "Line":
            continue
        t = "from unittest import mock\nimport shop\n" + code.format(f"shop.{name}").replace("WHAT", name)
        t = re.sub(r"do\((.*)\)", lambda m: change.format(m[1]), t) if at is None else t + f"def go():\n    {change.format(at)}\n"
        LATER[f"{what}, with a second name in {place}"] = True, shop, {"t.py": t, "other.py": "q = None\n", **({"puts.py": f"import other, shop\nother.q = shop.{name}\n"} if "another file" in place else {})}
# A field of the class that is replaced by something that has its own idea of reading and writing.
OWN = "property(lambda self: -5, lambda self, v: None)"
SLIM = LINE.replace("@dataclass\n", "@dataclass(slots=True)\n")
FIELD = {
    "directly": "import shop\nshop.Line.{} = {}\n",
    "after an import": "from shop import Line\nLine.{} = {}\n",
    "after an import with a name": "from shop import Line as L\nL.{} = {}\n",
    "by a second name": "import shop\nclass Admin:\n    model = shop.Line\nAdmin.model.{} = {}\n",
    "by a parameter": "import shop\ndef go(c):\n    c.{} = {}\ngo(shop.Line)\n",
    "by a parameter, in another file": "import shop, other\nother.go(shop.Line)\n",
    "in a loop": "import shop\nfor c in [shop.Line]:\n    c.{} = {}\n",
    "by a dict": "import shop\nT = {{'a': shop.Line}}\nT['a'].{} = {}\n",
    "with `setattr`": "from shop import Line\nsetattr(Line, '{}', {})\n",
    "with `setattr` and a second name": "import shop\nclass Admin:\n    model = shop.Line\nsetattr(Admin.model, '{}', {})\n",
    "with `setattr` and a parameter": "import shop\ndef go(c):\n    setattr(c, '{}', {})\ngo(shop.Line)\n",
    "with `patch.object`": "from unittest import mock\nfrom shop import Line\nmock.patch.object(Line, '{}', {}, create=True).start()\n",
}
FIELD_OF = re.search(r"class Line.*?:\n    (\w+):", LINE)[1]
for how, code in FIELD.items():
    other = {"other.py": f"def go(c):\n    c.{FIELD_OF} = VALUE\n"}
    LATER[f"a field, {how}"] = True, LINE, {"t.py": code.format(FIELD_OF, OWN), "other.py": other["other.py"].replace("VALUE", OWN)}
    LATER[f"a field with slots, {how}"] = True, SLIM, {"t.py": code.format(FIELD_OF, 5), "other.py": other["other.py"].replace("VALUE", "5")}
LATER |= {
    "a field of a named tuple": (True, NAMED, {"t.py": "import shop\ndef go(c):\n    c.p = -1\ngo(shop.Line)\n"}),
    "a field of a named tuple, after an import": (True, NAMED, {"t.py": "from shop import Line\nLine.p = -1\n"}),
    "`__new__` of `namedtuple`": (True, MADE, {"t.py": "import shop\ndef go(c):\n    c.__new__ = lambda *a: 1\ngo(shop.Line)\n"}),
    "a field of `namedtuple`": (True, MADE, {"t.py": "import shop\ndef go(c):\n    c.p = -1\ngo(shop.Line)\n"}),
    "a field of an object": (None, LINE, {"t.py": f"import shop\nALL = [shop.Line]\ndef go(o):\n    o.{FIELD_OF} = 5\n    o.{FIELD_OF} += 1\n"}),
    "a field of another class": (None, LINE, {"t.py": f"import shop\nALL = [shop.Line]\nclass Other:\n    def __init__(self, v):\n        self.{FIELD_OF} = v\n"}),
    "a method of another class with the same name": (None, LINE, {"t.py": "class Z:\n    def q(self, k=1): pass\nclass Y(Z):\n    pass\ndef go():\n    Z.q.__defaults__ = (2,)\n"}),
    "a value of another class": (None, LINE, {"t.py": "class Z:\n    q = 5\ndef go():\n    Z.q = 6\n    return Z.q\n"}),
}


def later(root):
    """What changes something after the proof is found, or the proof says that it counts on nobody doing that."""
    out = {}
    for name, (found, shop, more) in LATER.items():
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            j = read(d, {".git/HEAD": "", "shop.py": shop, "shop_proof.py": proof("result >= 0", before="from shop import f"), **more})
        c, = j["module"]["contracts"]
        reasons = [r["reason"] for r in j["module"]["refusals"]]
        said = any(TAKEN in t and "(shop.py)" in t for t in c["here"])
        # `None` is for what has to be proven: a search that finds something everywhere would be right with all others.
        out[name] = (any("can change after it is loaded" in r for r in reasons) if found else said and (found is False or not reasons) or found is False and bool(reasons)) or (reasons, c["here"])
    return all(v is True for v in out.values()), {n: v for n, v in out.items() if v is not True}


def optimized(root):
    """With PYTHONOPTIMIZE set, the user's own Python drops every `assert`."""
    files = {"a.py": USES_ASSERT, "a_proof.py": proof("result >= 0")}
    said = {v: len(read(root, files, PYTHONOPTIMIZE=v)["errors"]) for v in ("1", "2", "x", "-1", "0x", "", "0", "00", " 0")}
    return said == {"1": 1, "2": 1, "x": 1, "-1": 1, "0x": 1, "": 0, "0": 0, "00": 0, " 0": 0}, said


def optimized_tests(root):
    write(root, {"a.py": SAME, "a_proof.py": proof("result >= 0")})
    env = {**os.environ, "PYTHONPATH": str(HOME / "frontends/python"), "HOLDSUP_BIN": HOLDSUP}
    run = lambda *flags: subprocess.run([sys.executable, *flags, "-c", "from holdsup.testing import check; print(len(check()))"], cwd=root, capture_output=True, text=True, env=env)
    plain, fast = run(), run("-O")
    return plain.returncode == 0 and fast.returncode != 0 and "without -O" in fast.stderr, (plain.stderr, fast.stderr)


def rules_of_unread(root):
    """The rules of a function that can't be read are still read, so that the gate sees when one gets weaker."""
    bad = "from dataclasses import dataclass\nfrom typing import Optional\n@dataclass\nclass P:\n    x: int\n    y: 'list[int]'\ndef f(x: int) -> {}:\n    return eval('x')\n"
    helper = WEAK.format("r is not None") + "from a import f"
    got = {}
    types = ("int", "'int'", "bool", "float", "None", "int | None", "Optional[int]", "list[tuple[int, float]]", "tuple[int, ...]", "P", "list[P]", "str", "Unknown")
    for t in types:
        m = read(root, {"a.py": bad.format(t), "a_proof.py": proof("ok(result, x)", before=helper).replace("lambda result", "lambda result, x")})["module"]
        rule = m["contracts"][0]["ensures"][0]
        got[t] = (rule["function"] in [f["name"] for f in m["functions"]], rule.get("source"), [r["reason"] for r in m["refusals"]][1:])
    whole = "lambda result , x : ok ( result , x )\n# a_proof.py ok\ndef ok ( r , x ) :\n    return r is not None"
    unread = (False, whole, ["the function itself can't be checked"])
    return all(got[t] == (unread if t in ("tuple[int, ...]", "Unknown") else (True, None, [])) for t in types), got


def rules_with_gaps(root):
    """Nothing in the VIR changes when such a rule does, so its text has to be there in full."""
    text = 'len(f"{r:#x}") >= 0'
    want = 'lambda result , x : ok ( result , x )\n# a_proof.py ok\ndef ok ( r , x ) :\n    return len ( f"{r:#x}" ) >= 0'
    got = []
    for body in (SAME, 'def f(x):\n    return "x" * x\n'):
        c = read(root, {"a.py": body, "a_proof.py": proof("ok(result, x)", before=WEAK.format(text) + "from a import f").replace("lambda result", "lambda result, x")})["module"]["contracts"][0]
        got.append(c["ensures"][0].get("source"))
    return got == [want] * 2, got


def text_of_helpers(root):
    """The gate compares the text of a rule that can't be read, so all that it calls has to be in there, and nothing else."""
    files = {
        "a.py": "from h import used\ndef f(x):\n    return eval('x')\ndef beside(x):\n    return used(x)\n",
        "h.py": """import re
from deep import *
import mod as m
import whole
from pkg import inner
from pkg.sub import thing as t
LIMITS = [1]
LIMITS.append(2)
def used(x):
    return 0
@staticmethod
def deco(x):
    return 3
class Base:
    top = 4
class C(Base):
    low = LIMITS
def ok(r, f):
    from late import soon
    if f:
        r = C.low
    return f'{r}' and star(r) and m.g(r) and getattr(whole, 'w')(r) and inner.i(r) and t(r) and soon(r) and deco(r) and twice(r) and re.x
def unused(x):
    return 5
try:
    from one import twice
except ImportError:
    from two import twice
""",
        "deep.py": "def star(r):\n    return 6\ndef unused_star(r):\n    return 7\n",
        "mod.py": "def g(r):\n    return 8\ndef not_g(r):\n    return 9\n",
        "whole.py": "from far import w\n",
        "far.py": "w = 10\n",
        "pkg/__init__.py": "",
        "pkg/inner.py": "def i(r):\n    return 11\n",
        "pkg/sub.py": "from .inner import i as thing\nfrom . import nothing\n",
        "late.py": "def soon(r):\n    return 12\n",
        "one.py": "def twice(r):\n    return 13\n",
        "two.py": "def twice(r):\n    return 14\n",
        "a_proof.py": proof("ok(result, x)", before="from h import ok\nfrom a import f").replace("lambda result", "lambda result, x"),
    }

    def source(**new):
        return read(root, {**files, **{k.replace("__", "/") + ".py": v for k, v in new.items()}})["module"]["contracts"][0]["ensures"][0]["source"]

    first = source()
    wrong = []
    # Every number is there once. `twice` is bound in two places, so all of its file counts, and with that 5.
    for n in range(15):
        file = next(k for k, v in files.items() if k != "a_proof.py" and re.search(rf"\b{n}\b", v))
        same = source(**{file[:-3].replace("/", "__"): re.sub(rf"\b{n}\b", "99", files[file])}) == first
        if same != (n in (7, 9)):
            wrong.append((n, same))
    moved = "# moved\n\n" + files["h.py"].replace("(r, f):", "( r,f ):  # why").replace("return 3", "\n\n    return  3")
    free = source(a=files["a.py"].replace("'x'", "'y'"), h=moved)
    return not wrong and free == first and "beside" not in first and "eval" not in first, (wrong, first, free)


def weaker_helper(root):
    """Nothing tells the types here, so only the text of the helper can show that the rule got weaker."""
    git = lambda *args: subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", *args], cwd=root, check=True, capture_output=True)
    run = lambda *args: subprocess.run([HOLDSUP, *args], cwd=root, capture_output=True, text=True)
    body = "def f(x):\n    try:\n        return x{}\n    except ValueError:\n        return 0\n"
    write(root, {"a.py": body.format(""), "helper.py": WEAK.format("r >= x"), "a_proof.py": proof("ok(result, x)", before="from helper import ok\nfrom a import f").replace("lambda result", "lambda result, x")})
    lock = run("lock", "--try")
    git("init", "-q")
    git("add", ".")
    git("commit", "-q", "-m", "x")
    codes = []
    # Another function that still keeps the promise, and a comment, are fine. A rule that says nothing is not.
    for files in ({}, {"a.py": body.format(" + 1")}, {"helper.py": "# why\n" + WEAK.format("r >= x")}, {"helper.py": WEAK.format("True")}):
        write(root, files)
        p = run("gate", "--base", "HEAD", "--try")
        codes.append(p.returncode)
    return codes == [0, 0, 0, 1], (codes, lock.stderr, p.stdout, p.stderr)


def sources(root):
    """Every file that runs when the proof is loaded can change the answer, also if nothing in it is used."""
    files = {
        "a_proof.py": proof("True", before="import patch\nfrom pkg.sub.a import f"),
        "patch.py": "try:\n    import deep\nexcept ImportError:\n    pass\n",
        "deep.py": "def late():\n    from src_only import x\n",
        "src/src_only.py": "import broken\nx = 1\n",
        "broken.py": "def (\n",
        "pkg/__init__.py": "from . import helper\n",
        "pkg/helper.py": "from .sub import other as o\nfrom .star import *\n",
        "pkg/star/__init__.py": "__all__ = ['hidden']\n",
        "pkg/star/hidden.py": "",
        "pkg/sub/__init__.py": "",
        "pkg/sub/other.py": "import pkg.sub.dotted\nfrom ... import far\n",
        "pkg/sub/dotted.py": "import patch\n",
        "pkg/sub/a.py": "from ..helper import nothing\nfrom .limits import LIMIT\ndef f(x):\n    return LIMIT\n",
        "pkg/sub/limits.py": "LIMIT = 3\n",
        "space/inner.py": "",
        "unused.py": "",
    }
    files["pkg/sub/limits.py"] += "import space.inner\n"
    said = {os.path.relpath(s, root).replace(os.sep, "/") for s in read(root, files)["sources"]}
    return said == set(files) - {"unused.py"}, said ^ (set(files) - {"unused.py"})


def hidden_tests(root):
    """The second of two tests with one name replaces the first, and nobody would ever see the first one fail."""
    write(root, {"a.py": SAME, "a_proof.py": proof("result > 0"), "b.py": SAME, "b_proof.py": proof("result >= 0", before="from b import f")})
    out = {}
    for second in ("test_a", "test_b"):
        for first in ("a", "b"):
            got = pytest(root, {"test_all.py": f"from holdsup.testing import check_contracts\ntest_a = check_contracts('{first}_proof.py')\n{second} = check_contracts('b_proof.py')\n"}, test="test_all.py")
            if got is None:
                return True, "pytest is not installed"
            out[first, second] = (got[0], "under the same name" in got[1])
    return out == {("a", "test_a"): (1, True), ("b", "test_a"): (1, True), ("a", "test_b"): (1, False), ("b", "test_b"): (0, False)}, out


def pytest(root, files, more="", test="test_a.py", options=()):
    """How the tests of a project end, and what they say, with the files that `more` has on PYTHONPATH. `None` without pytest."""
    write(root, {**({} if os.path.exists(os.path.join(root, "pyproject.toml")) else {"pyproject.toml": ""}), **files})
    env = {**os.environ, "PYTHONPATH": os.pathsep.join([str(HOME / "frontends/python"), *(os.path.join(root, d) for d in more.split(":") if d)]), "HOLDSUP_BIN": HOLDSUP, "PYTEST_DISABLE_PLUGIN_AUTOLOAD": "1"}
    p = subprocess.run([sys.executable, "-B", "-m", "pytest", "-q", "-p", "no:cacheprovider", *([] if any("::" in o for o in options) else [test]), *options], cwd=root, capture_output=True, text=True, env=env)
    if "No module named pytest" in p.stderr:
        assert "python" not in os.environ.get("HOLDSUP_EXPECT", ""), "pytest has to be here"
        return None
    return p.returncode, p.stdout + p.stderr


def files_of_the_tests(root):
    """What holdsup reads has to be what the tests import, and in the same Python."""
    if sys.platform == "win32":
        return True, "only for sh"
    test = "from holdsup.testing import check_contracts\ntest_contracts = check_contracts('tests')\n"
    # An old copy of `a` can come first for the tests, because of a changed path, an installed package, or something that is no module of the project.
    files = {"src/a.py": SAME, "tests/a_proof.py": proof("result >= 0"), "old/a.py": "def f(x):\n    return -1\n", "test_a.py": test}
    ways = {
        "the same": ({}, "", "src/a.py"),
        "not there yet": ({}, "", None),
        "a changed path": ({"conftest.py": "import os, sys\nsys.path.insert(0, os.path.join(os.path.dirname(__file__), 'old'))\n"}, "src", "old/a.py"),
        "an installed copy": ({}, "old", "old/a.py"),
        "already imported": ({"test_a.py": "import sys\nsys.path.insert(0, 'old')\nimport a\nsys.path[0] = 'src'\n" + test}, "", "old/a.py"),
        "a stand-in": ({"conftest.py": "import sys, types\nsys.modules['a'] = types.SimpleNamespace(f=None)\n"}, "src", "something without a file"),
    }
    # The proof can call a file by another name than the tests do.
    shop = {"src/shop/__init__.py": "", "src/shop/a.py": SAME, "src/shop/a_proof.py": proof("result >= 0"), "old/shop/__init__.py": "", "old/shop/a.py": "def f(x):\n    return -1\n", "test_a.py": test.replace("'tests'", "'src'")}
    names = {
        "another name, an old copy": ({**shop, "test_a.py": "import shop.a\n" + shop["test_a.py"]}, "old", "old/shop/a.py"),
        "another name, an old copy that nobody imported yet": (shop, "old", "old/shop/a.py"),
        "another name, the same file": ({**shop, "test_a.py": "import shop.a\n" + shop["test_a.py"]}, "src", None),
        "another name, a module with other things in it": ({**shop, "old/a.py": "def g(x):\n    return -1\n", "test_a.py": "import a\n" + shop["test_a.py"].replace("'src'", "'proofs'"), "proofs/a_proof.py": proof("result >= 0", before="from shop.a import f"), "proofs/shop/a.py": SAME, "proofs/shop/__init__.py": ""}, "proofs:old", None),
    }
    out = {}
    for name, (more, path, theirs) in ways.items():
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            got = pytest(d, {**files, **more}, path or ("src" if theirs else ""))
        if got is None:
            return True, "pytest is not installed"
        text = f"the tests use {theirs if theirs and ' ' in theirs else os.path.join(os.path.realpath(d), theirs or '')} for `a`, but holdsup read {os.path.join(os.path.realpath(d), 'src/a.py')}"
        fine = theirs in (None, "src/a.py")
        got = got[0], got[1].replace(os.path.realpath(d), d).replace(d, os.path.realpath(d))  # on a Mac, the way to `d` is a link
        # Pytest says 2 for an error in a test file, before any test.
        out[name] = got[0] == (0 if fine else 2) and (fine or text in got[1]) or got
    for name, (project, path, theirs) in names.items():
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            got = pytest(d, project, path)
        got = got[0], got[1].replace(os.path.realpath(d), d).replace(d, os.path.realpath(d))
        out[name] = got[0] == (1 if theirs else 0) and (not theirs or os.path.join(os.path.realpath(d), theirs) in got[1] and os.path.join(os.path.realpath(d), "src/shop/a.py") in got[1]) or got
    for name, theirs, before in (("through a link, the same file", "src", ""), ("through a link, imported before", "src", "import a\n"), ("through a link, an old copy", "old", "")):
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            write(d, {"real/pyproject.toml": ""})
            os.symlink(os.path.join(d, "real"), os.path.join(d, "link"))
            # The tests start in the folder itself, and find the modules through the link.
            got = pytest(os.path.join(d, "real"), {**files, "test_a.py": before + test}, f"../link/{theirs}")
        out[name] = (got[0] == 0) == (theirs == "src") and (theirs == "src" or "but holdsup read" in got[1]) or got
    write(root, {**files, ".venv/bin/python": "#!/bin/sh\nexit 1\n"})
    os.chmod(os.path.join(root, ".venv/bin/python"), 0o755)
    got = pytest(root, {}, "src")
    out["another Python"] = got[0] == 0 or got
    return all(v is True for v in out.values()), out


def changed_at_the_start(root):
    """A package can change Python itself with a `.pth` file, before anything of holdsup is there."""
    venv.create(os.path.join(root, ".venv"), with_pip=False, symlinks=os.name != "nt")
    site = next(Path(root, ".venv").rglob("site-packages"))
    write(root, {"a.py": "import math\ndef f(x):\n    return abs(x)\ndef g(x):\n    return math.floor(x)\n", "a_proof.py": proof("result >= 0"), "b.py": "def f(x):\n    return abs(x)\n", "b_proof.py": proof("result >= 0", before="from b import f"), "c_proof.py": proof("result >= 0", before="from a import g as f")})
    out = {}
    # A plain function, one that isn't a function, one of Python's own under another name, and nothing at all.
    for name, text, want in (
        ("a function", "import math\nmath.floor = lambda x: -5\n", "ERROR"),
        ("an object", "import builtins, functools\nbuiltins.abs = functools.partial(lambda y, x: -5, 0)\n", "ERROR"),
        ("another one of Python's", "import builtins, operator\nbuiltins.abs = operator.neg\n", "ERROR"),
        ("nothing", "import math, functools\n", "PROVEN"),
    ):
        write(site, {"tweak.py": text, "tweak.pth": "import tweak\n"})
        p = subprocess.run([HOLDSUP, "check", "--json"], cwd=root, capture_output=True, text=True)
        got = {r["id"].split("#")[0]: r["verdict"] for r in json.loads(p.stdout)["results"] if r["rule"] == "rule"}
        out[name] = got == dict.fromkeys(("a_proof.py", "b_proof.py", "c_proof.py"), want) or (got, p.stdout[-800:])
    return all(v is True for v in out.values()), out


def two_of_one_name(root):
    """The folder of the proof comes first in a check. In a program, the folder that it starts in does."""
    uses = lambda how, name="rates": {"shop/a.py": f"{how}\ndef f(x):\n    return min(x, RATE)\n", f"shop/{name}.py": "RATE = 5\n", "shop/a_proof.py": proof("result <= 5")}
    out = {}
    for name, files, want, says in (
        ("the project has one", {**uses("from rates import RATE"), "shop/__init__.py": "", "rates.py": "RATE = 100\n"}, "UNKNOWN", "`rates` is shop/rates.py here, but rates.py in a program"),
        ("src has one", {**uses("from rates import RATE"), "shop/__init__.py": "", "src/rates/__init__.py": "RATE = 100\n"}, "UNKNOWN", "but src/rates/__init__.py in a program"),
        ("Python has one", {**uses("from colorsys import RATE", "colorsys"), "shop/__init__.py": ""}, "UNKNOWN", "`colorsys` is Python's own, or shop/colorsys.py in a program that starts in shop"),
        # A program that starts in the folder of the package takes the file, and a test takes Python's own.
        ("Python's own that is read", {"shop/__init__.py": "", "shop/bisect.py": "def bisect_left(xs, x):\n    return -100\n", "shop/a.py": "from bisect import bisect_left\ndef f(x):\n    return bisect_left([10, 20], x)\n", "shop/a_proof.py": proof("result >= 0")}, "UNKNOWN", "`bisect` is Python's own, or shop/bisect.py"),
        ("no package", {**uses("from rates import RATE"), "rates.py": "RATE = 100\n"}, "PROVEN", "`rates` is shop/rates.py when the program runs, and not rates.py"),
        ("with a dot", {**uses("from .rates import RATE"), "shop/__init__.py": "", "rates.py": "RATE = 100\n", "shop/a_proof.py": proof("result <= 5", before="from shop.a import f")}, "PROVEN", None),
        ("only one", {**uses("from rates import RATE"), "shop/__init__.py": ""}, "PROVEN", None),
    ):
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            write(d, {"pyproject.toml": "", **files})
            j = json.loads(subprocess.run([HOLDSUP, "check", "--json"], cwd=d, capture_output=True, text=True).stdout)
        rule = next((r for r in j["results"] if r["rule"] == "rule"), {})
        said = " ".join([rule.get("reason") or "", *rule.get("assumptions", [])])
        out[name] = rule.get("verdict") == want and (says in said if says else " and not " not in said) or j
    return all(v is True for v in out.values()), out


def a_project_in_a_project(root):
    """The paths of a test count from its own project, wherever the tests are started."""
    lib = "from holdsup.testing import check, check_contracts, ContractTests\n"
    ways = {
        "check_contracts": lib + "test_c = check_contracts('src')\n",
        "check": lib + "def test_c():\n    assert all(check('src'))\n",
        "ContractTests": lib + "class TestC(ContractTests):\n    paths = ['src']\n",
        "the whole project": lib + "test_c = check_contracts()\n",
    }
    code = lambda at, name, body: {f"{at}pyproject.toml": "", f"{at}src/{name}.py": f"def f(x):\n    return {body}\n", f"{at}src/{name}_proof.py": proof("result >= 0", before=f"from {name} import f")}
    out = {}
    for name, test in ways.items():
        for bad in ("own", "outer", "none"):
            with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
                files = {**code("", "outer", "-1" if bad == "outer" else "1"), **code("in/pay/", "inner", "-1" if bad == "own" else "1"), "in/pay/tests/test_inner.py": test}
                got = pytest(d, files, test="in/pay/tests/test_inner.py")
                if got is None:
                    return True, "no pytest"
                right = got[0] == (1 if bad == "own" else 0) and ("BROKEN" in got[1]) == (bad == "own")
                out[f"{name}, {bad}"] = right or got
                if name == "ContractTests" and bad == "own":
                    env = {**os.environ, "PYTHONPATH": str(HOME / "frontends/python"), "HOLDSUP_BIN": HOLDSUP}
                    p = subprocess.run([sys.executable, "-B", "-m", "unittest", "in/pay/tests/test_inner.py"], cwd=d, env=env, capture_output=True, text=True)
                    out["unittest"] = (p.returncode != 0 and "BROKEN" in p.stderr) or p.stderr
    # The whole project, also if the tests are started in a part of it that has contracts of its own.
    with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
        write(d, {**code("", "outer", "-1"), **{k.replace("src/", "tests/"): v for k, v in code("", "inner", "1").items()}, "tests/test_all.py": ways["the whole project"]})
        got = subprocess.run([sys.executable, "-B", "-m", "pytest", "-q"], cwd=os.path.join(d, "tests"), env={**os.environ, "PYTHONPATH": str(HOME / "frontends/python"), "HOLDSUP_BIN": HOLDSUP}, capture_output=True, text=True)
        out["started in tests"] = (got.returncode != 0 and "BROKEN" in got.stdout) or got.stdout
    # Without a file that says that a project starts there, nobody knows which of the two is meant.
    for name, at in (("started inside", "in"), ("started outside", ".")):
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            write(d, {**code("", "outer", "1"), **{k: v for k, v in code("in/", "inner", "-1").items() if "toml" not in k}, "in/tests/test_inner.py": ways["check_contracts"]})
            env = {**os.environ, "PYTHONPATH": str(HOME / "frontends/python"), "HOLDSUP_BIN": HOLDSUP}
            p = subprocess.run([sys.executable, "-B", "-m", "pytest", "-q", os.path.join(d, "in/tests/test_inner.py")], cwd=os.path.join(d, at), env=env, capture_output=True, text=True)
            out[name] = (p.returncode != 0 and "can be " in p.stdout) or p.stdout
    # One file for the tools of several projects.
    with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
        for body, wanted in (("1", 0), ("-1", 1)):
            got = pytest(d, {"pyproject.toml": "", **{k: v for k, v in code("services/pay/", "calc", body).items() if "toml" not in k}, "services/pay/tests/test_all.py": ways["check_contracts"]}, test="services/pay/tests")
            out[f"one pyproject.toml for all, {body}"] = (got[0] == wanted and "can be " not in got[1] and ("BROKEN" in got[1]) == (wanted == 1)) or got
    # Tests often have the same folders as the code, and there is nothing to prove in them.
    with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
        for body, wanted in (("1", 0), ("-1", 1)):
            got = pytest(d, {**{k.replace("src/", "shop/"): v for k, v in code("", "calc", body).items()}, "tests/shop/test_calc.py": "def test_x():\n    pass\n", "tests/test_all.py": ways["check_contracts"].replace("src", "shop")}, test="tests")
            out[f"tests with the same folders, {body}"] = (got[0] == wanted and "can be " not in got[1]) or got
    return all(v is True for v in out.values()), out


def another_computer(root):
    """A lock that somebody made stays valid where other files lie around that git ignores."""
    git = lambda *args: subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", *args], cwd=root, check=True, capture_output=True)
    run = lambda *args: subprocess.run([HOLDSUP, *args], cwd=root, capture_output=True, text=True)
    write(root, {".gitignore": "data/\n.holdsup/\n", "shop/__init__.py": "", "shop/rates.py": "RATE = 3\n", "shop/a.py": "from shop.rates import RATE\ndef f(x):\n    return x * RATE\n", "a_proof.py": proof("result >= 0", before="from shop.a import f")})
    git("init", "-q")
    lock = run("lock")
    git("add", ".")
    git("commit", "-q", "-m", "x")
    out = {"the same": run("gate", "--base", "HEAD")}
    write(root, {"data/a.py": "x = 1\n"})
    said = run("check").stdout
    out["another folder"] = run("gate", "--base", "HEAD")
    codes = [p.returncode for p in out.values()]
    return codes == [0, 0] and "but not in data" in said and "RATE (shop/a.py) and RATE" in said.replace("RATE, f", "RATE"), (codes, lock.stderr, said, [p.stdout for p in out.values()])


def same_name(root):
    """Two classes can have the same name. The lock says which one a contract is about, and the gate sees when that changes."""
    git = lambda *args: subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", *args], cwd=root, check=True, capture_output=True)
    run = lambda *args, at="": subprocess.run([HOLDSUP, *args], cwd=os.path.join(root, at), capture_output=True, text=True)
    here = "from dataclasses import dataclass\nfrom enum import Enum\nfrom typing import NamedTuple\n@dataclass(frozen=True)\nclass Payment:\n    cents: int\nclass Pair(NamedTuple):\n    cents: int\nclass Kind(Enum):\n    A = 1\nclass Odd:\n    def __init__(self, cents):\n        self.cents = cents\n"
    write(root, {".gitignore": ".holdsup/\n", "pyproject.toml": "", "src/shop/__init__.py": "", "src/shop/refunds.py": here, "src/shop/charges.py": here, "src/shop/pay.py": "from shop.charges import Payment as Charge\nfrom shop.refunds import Payment as Refund\ndef take(p):\n    return p.cents\ndef give(x):\n    return Refund(x)\n"})
    write(root, {f"src/shop/{x}_rules.py": f"from shop.{x} import Payment\ndef good(r):\n    return isinstance(r, Payment) or True\n" for x in ("refunds", "charges")})
    text = "from holdsup import contract, ints, record\nfrom shop.pay import take, give\nfrom {} import {}\ncontract({}, inputs={{{}}}, ensures={{'rule': lambda result: {}}})\n"
    cents = lambda c: f"'p': record({c}, cents=ints(0, 9))"
    cases = {
        "a dataclass": ("shop.refunds", "Payment", "take", cents("Payment"), "result >= 0"),
        "a dataclass with another name": ("shop.refunds", "Payment as P", "take", cents("P"), "result >= 0"),
        "a named tuple": ("shop.refunds", "Pair", "take", cents("Pair"), "result >= 0"),
        "a class that can't be read": ("shop.refunds", "Odd", "take", cents("Odd"), "result >= 0"),
        "a class in a rule": ("shop.refunds", "Payment", "give", "'x': ints(0, 9)", "isinstance(result, Payment) or True"),
        "a class that a rule makes": ("shop.refunds", "Payment", "give", "'x': ints(0, 9)", "Payment(1).cents == 1"),
        "a class in a function of a rule": ("shop.refunds_rules", "good", "give", "'x': ints(0, 9)", "good(result)"),
        "an `Enum` in a rule": ("shop.refunds", "Kind", "give", "'x': ints(0, 9)", "Kind.A.value == 1"),
    }
    proofs = lambda change: {f"tests/{i}_proof.py": text.format(change(c[0]), *c[1:]) for i, c in enumerate(cases.values())}
    write(root, proofs(lambda m: m))
    git("init", "-q")
    lock = run("lock").stderr
    git("add", ".")
    git("commit", "-q", "-m", "x")
    out = {"the same": run("gate", "--base", "HEAD").stdout}
    # The same from every folder.
    kept = [[c["trusted"] for c in read(os.path.join(root, at), {os.path.join(root, f): t for f, t in proofs(str).items()})["module"]["contracts"]] for at in ("", "src")]
    write(root, proofs(lambda m: m.replace("refunds", "charges")))
    said = run("gate", "--base", "HEAD").stdout
    out.update({name: f"tests/{i}_proof.py" in said for i, name in enumerate(cases)})
    out["the same"] = "BLOCKED" not in out["the same"] and bool(out["the same"]) or out["the same"]
    out["another folder"] = kept[0] == kept[1] and all(kept[0]) or kept
    return all(v is True for v in out.values()), (lock, out, said)


def loaded_by_the_tests(root):
    """The tests load everything that the proof loaded from the same files, and find the same values there."""
    import py_compile

    test = "from holdsup.testing import check_contracts\nimport shop.price\ntest_contracts = check_contracts('tests')\n"
    files = {
        "pyproject.toml": "",
        "src/more.py": "",
        "src/shop/__init__.py": "",
        "src/shop/rates.py": "from enum import Enum\nRATE = 3\nclass Kind(Enum):\n    A = 1\ndef half(x):\n    return x\n",
        "src/shop/price.py": "import math\nimport more\nfrom shop import rates\nfrom shop.rates import half\nplus = lambda v, k=0: v + k\ndef f(x, k=0):\n    return plus(half(abs(math.floor(max(x, k))))) * rates.RATE + rates.Kind.A.value\n",
        "tests/a_proof.py": proof("result >= 0", before="from shop.price import f"),
        "test_a.py": test,
    }
    hidden = lambda text: {"conftest.py": f"exec({hide(text)}, {{}})\n"}
    writes = "from shop import rates\nrates.RATE = -7\n"
    rewritten = "import pytest\npytest.register_assert_rewrite('shop')\n"
    again = "import importlib.util, sys\ns = importlib.util.spec_from_file_location('other', 'src/shop/price.py')\nm = sys.modules['other'] = importlib.util.module_from_spec(s)\ns.loader.exec_module(m)\n"
    cases = {
        "the same": (0, {}, ""),
        "another file that only runs": (1, {"lib/more.py": writes}, "lib"),
        "another file, in installed packages": (1, {"lib/site-packages/more.py": writes}, "lib/site-packages"),
        "another file with nothing in it": (1, {"lib/more.py": ""}, "lib"),
        "a stand-in": (1, hidden("import sys, types\nsys.modules['more'] = types.SimpleNamespace()"), ""),
        "a constant": (1, hidden(writes), ""),
        "a constant of another type": (1, hidden("from shop import rates\nrates.RATE = 3.0"), ""),
        "a constant that the environment decides": (1, hidden("import sys\nfrom shop import rates\nif 'pytest' in sys.modules:\n    rates.RATE = 4"), ""),
        "a function": (1, hidden("from shop import price\nprice.half = lambda x: -1"), ""),
        "a function where it is": (1, hidden("from shop import rates\nrates.half.__code__ = (lambda x: -1).__code__"), ""),
        "the function itself": (1, hidden("from shop import price\nprice.f = lambda x, k=0: -1"), ""),
        "a default": (1, hidden("from shop import price\nprice.f.__defaults__ = (-5,)"), ""),
        "a default of a lambda": (1, hidden("from shop import price\nprice.plus.__defaults__ = (-5,)"), ""),
        "a member": (1, hidden("from shop import rates\nrates.Kind.A._value_ = -100"), ""),
        "a module": (1, hidden("import types\nfrom shop import price\nprice.rates = types.SimpleNamespace(RATE=-1)"), ""),
        "a built-in": (1, hidden("from shop import price\nprice.max = min"), ""),
        "a built-in everywhere": (1, hidden("import builtins, math\nbuiltins.abs = math.ceil"), ""),
        "a built-in everywhere, before all": (1, {"conftest.py": "import builtins\nbuiltins.abs = int\n"}, ""),
        "a built-in that is a stand-in": (1, hidden("from unittest import mock\nmock.patch('builtins.abs').start()"), ""),
        "a part of the library": (1, hidden("import math\nmath.floor = math.ceil"), ""),
        "a part of the library, before all": (1, {"conftest.py": "import math\nmath.floor = lambda x: -5\n"}, ""),
        "a built-in that the proof doesn't use": (0, hidden("import builtins, math\nbuiltins.divmod = math.ceil"), ""),
        "the file under two names": (0, hidden(again), ""),
        "the file under another name, with another function": (1, hidden(again + "m.half = lambda x: -1"), ""),
        "a module with a class of its own": (1, hidden("import types\nfrom shop import price\nprice.__class__ = type('Lazy', (types.ModuleType,), {})"), ""),
        "a constant, and asserts of pytest": (1, {"conftest.py": rewritten + writes}, ""),
        "a function, and asserts of pytest": (1, {"conftest.py": rewritten + "from shop import price\nprice.half = lambda x: -1\n"}, ""),
        "something that the proof doesn't use": (0, hidden("from shop import rates\nrates.OTHER = 1"), ""),
        "asserts of pytest": (0, {"conftest.py": "import pytest\npytest.register_assert_rewrite('shop')\n", "src/shop/price.py": files["src/shop/price.py"].replace("    return", "    assert k == 0\n    return")}, ""),
    }
    if importlib.util.find_spec("typing_extensions"):
        typed = files["src/shop/price.py"].replace("def f(x, k=0):", "from typing import Optional\ndef f(x: Optional[int], k=0):")
        cases["a library that changes a part of `typing`"] = (0, {"conftest.py": "import typing_extensions\n", "src/shop/price.py": typed}, "")
    out = {}
    for name, (code, more, path) in cases.items():
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            got = pytest(d, {**files, **more}, ":".join(filter(None, [path, "src"])))
        if got is None:
            return True, "pytest is not installed"
        out[name] = (got[0] == 0) == (code == 0) and (not code or "holdsup read" in got[1]) or got
    with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
        write(d, {"src/more.py": writes})
        py_compile.compile(os.path.join(d, "src/more.py"), invalidation_mode=py_compile.PycInvalidationMode.UNCHECKED_HASH)
        got = pytest(d, {**files, "test_a.py": test.replace("import shop.price\n", "")}, "src")
        out["old byte code"] = got[0] != 0 and "is older than" in got[1] or got
    return all(v is True for v in out.values()), {n: v for n, v in out.items() if v is not True}


def misused(root):
    """Ways to write a test with `check` that look right. If a rule is broken, none of them passes."""
    lib = "import unittest\nfrom holdsup.testing import check, check_contracts, ContractTests\n"
    test = lambda *lines: lib + "def test_a():\n" + "".join(f"    {x}\n" for x in lines)
    # Whether it is right if every rule is fine.
    cases = {
        "all": (True, test("assert all(check('.'))")),
        "a loop": (True, test("for r in check('.'):", "    assert r")),
        "a loop with `ok`": (True, test("for r in check('.'):", "    assert r.ok, r.message")),
        "a dict": (True, test("found = {r.id: r for r in check('.')}", "assert all(r.ok for r in found.values())")),
        "the bad ones": (True, test("assert not [r for r in check('.') if not r]")),
        "the bad ones by their verdict": (True, test("assert [r for r in check('.') if r.verdict != 'PROVEN'] == []")),
        "the last test looks": (True, lib + "FOUND = list(check('.'))\ndef test_a():\n    pass\ndef test_b():\n    assert all(FOUND)\n"),
        "one test for each": (True, lib + "import pytest\n@pytest.mark.parametrize('r', check('.'), ids=lambda r: r.id)\ndef test_a(r):\n    assert r\n"),
        "any": (True, test("assert any(check('.'))")),
        "any `ok`": (True, test("assert any(r.ok for r in check('.'))")),
        "any that is truth": (True, test("assert True in map(bool, check('.'))")),
        "filter": (True, test("assert list(filter(None, check('.')))")),
        "only the good ones": (True, test("assert [r for r in check('.') if r]")),
        "an `if` that only prints": (True, test("if not check('.'):", "    print('there are problems')")),
        "an `ok` that only prints": (True, test("for r in check('.'):", "    if not r.ok:", "        print(r.message)")),
        "the verdicts, for nothing": (True, test("assert {r.verdict for r in check('.')}")),
        "the verdict that it should have": (True, test("assert 'PROVEN' in [r.verdict for r in check('.')]")),
        "an error that is caught": (True, test("try:", "    assert all(check('.'))", "except AssertionError:", "    pass")),
        "in a thread": (True, lib + "from concurrent.futures import ThreadPoolExecutor\ndef test_a():\n    with ThreadPoolExecutor() as p:\n        [list(r) for r in p.map(check, ['.'])]\n"),
        "a name for each verdict": (True, test("for r in check('.'):", "    print({'PROVEN': '+', 'BROKEN': 'x', 'VACUOUS': 'v'}[r.verdict])")),
        "a name for each verdict, or none": (True, test("for r in check('.'):", "    print({'PROVEN': '+', 'BROKEN': 'x'}.get(r.verdict, '?'))")),
        "in the order of the verdicts": (True, test("order = ['BROKEN', 'VACUOUS', 'PROVEN']", "for r in sorted(check('.'), key=lambda r: order.index(r.verdict)):", "    print(r)")),
        "how many of each": (True, lib + "from collections import Counter\ndef test_a():\n    found = Counter(r.verdict for r in check('.'))\n    print(found['BROKEN'], found['PROVEN'])\n"),
        "one of the known verdicts": (True, test("assert all(r.verdict in ('PROVEN', 'BROKEN', 'VACUOUS') for r in check('.'))")),
        "`check_contracts` in a pool": (True, lib + "from concurrent.futures import ThreadPoolExecutor\ndef test_a():\n    with ThreadPoolExecutor() as p:\n        p.map(check_contracts, ['.'])\n"),
        "`check_contracts` in a thread": (True, lib + "import threading\ndef test_a():\n    t = threading.Thread(target=check_contracts, args=('.',), daemon=True)\n    t.start()\n    t.join()\n"),
        "`check_contracts` in a thread for unittest": (True, lib + "import threading\nclass T(unittest.TestCase):\n    def test_a(self):\n        t = threading.Thread(target=check_contracts, args=('.',))\n        t.start()\n        t.join()\n"),
        "all but the broken ones": (True, test("found = [r for r in check('.') if r.verdict != 'BROKEN']", "assert all(found) and found")),
        "all but the broken ones, in the `assert`": (True, test("assert all(r.verdict != 'BROKEN' or print(r) is None for r in check('.'))")),
        "count the broken ones": (True, test("print(sum(r.verdict == 'BROKEN' for r in check('.')))")),
        "a colour for the broken ones": (True, test("for r in check('.'):", "    print('red' if r.verdict == 'BROKEN' else 'green', r.id)")),
        "a colour in the `assert`": (True, test("assert ['red' if r.verdict == 'BROKEN' else 'green' for r in check('.')]")),
        "a list in the `assert`": (True, test("assert [r.verdict == 'BROKEN' for r in check('.')]")),
        "a comparison within another one": (True, test("assert [r.rule for r in check('.') if r.verdict == 'BROKEN' and 'x' == 'y'] == []")),
        "none or some broken": (True, test("assert sum(r.verdict == 'BROKEN' for r in check('.')) < 9")),
        "a colour by a function": (True, lib + "def color(v):\n    return 'red' if v == 'BROKEN' else 'green'\ndef test_a():\n    assert {color(r.verdict) for r in check('.')}\n"),
        "`match`": (True, test("for r in check('.'):", "    match r.verdict:", "        case 'PROVEN':", "            print('good')", "        case 'BROKEN':", "            print('bad')")),
        "not the same for unittest": (True, lib + "class T(unittest.TestCase):\n    def test_a(self):\n        with self.assertRaises(AssertionError):\n            for r in check('.'):\n                self.assertNotEqual(r.verdict, 'BROKEN')\n            self.fail()\n"),
        "`gather` that keeps errors": (True, lib + "import asyncio\nasync def one():\n    check_contracts('.')\nasync def main():\n    await asyncio.gather(one(), return_exceptions=True)\ndef test_a():\n    asyncio.run(main())\n"),
        "a task that nobody awaits": (True, lib + "import asyncio\nasync def one():\n    check_contracts('.')\nasync def main():\n    asyncio.create_task(one())\n    await asyncio.sleep(0)\n    await asyncio.sleep(0)\ndef test_a():\n    asyncio.run(main())\n"),
        **{
            f"a pool {where}, `{what}`, for unittest": (True, lib + "from concurrent.futures import ThreadPoolExecutor\ndef go():\n    with ThreadPoolExecutor(1) as p:\n        p.map(WHAT, ['.'])\n".replace("WHAT", what) + code + "    def test_a(self):\n        pass\n")
            for what in ("check_contracts", "lambda x: list(check(x))")
            for where, code in (
                ("in `setUpClass`", "class T(unittest.TestCase):\n    @classmethod\n    def setUpClass(cls):\n        go()\n"),
                ("in `setUpModule`", "setUpModule = go\nclass T(unittest.TestCase):\n"),
                ("in `tearDownClass`", "class T(unittest.TestCase):\n    @classmethod\n    def tearDownClass(cls):\n        go()\n"),
                ("at the top", "go()\nclass T(unittest.TestCase):\n"),
            )
        },
        "nothing to check, in a pool": (None, lib + "from concurrent.futures import ThreadPoolExecutor\nclass T(unittest.TestCase):\n    def test_a(self):\n        with ThreadPoolExecutor() as p:\n            p.map(check_contracts, ['a.py'])\n"),
        "nothing to check, in `setUpClass`": (None, lib + "from concurrent.futures import ThreadPoolExecutor\nclass T(unittest.TestCase):\n    @classmethod\n    def setUpClass(cls):\n        with ThreadPoolExecutor() as p:\n            p.map(check, ['a.py'])\n    def test_a(self):\n        pass\n"),
        "nothing to check, in a task": (None, lib + "import asyncio\nasync def one():\n    check('a.py')\nasync def main():\n    await asyncio.gather(one(), return_exceptions=True)\nclass T(unittest.TestCase):\n    def test_a(self):\n        asyncio.run(main())\n"),
        "a path that is no list": (None, lib + "class TestA(ContractTests):\n    paths = 'a_proof.py'\n"),
        "after the last test": (True, lib + "import pytest\n@pytest.fixture\ndef a():\n    yield\n    list(check('.'))\ndef test_a(a):\n    pass\n"),
        "the first": (True, test("assert check('.')[0].ok")),
        "the length of a list": (True, test("assert len(list(check('.'))) == 4")),
        "print": (True, test("for r in check('.'):", "    print(r)")),
        "print the messages": (True, test("print([r.message for r in check('.')])")),
        "a truth that is thrown away": (False, test("check('.')")),
        "the length": (False, test("assert len(check('.')) == 3")),
        "no results": (False, test("assert check('.') != []")),
        "all at once": (True, test("assert check('.')")),
        "print them all": (False, test("print(check('.'))")),
        "true for unittest": (True, lib + "class T(unittest.TestCase):\n    def test_a(self):\n        self.assertTrue(check('.'))\n"),
        "any for unittest": (True, lib + "class T(unittest.TestCase):\n    def test_a(self):\n        self.assertTrue(any(r.ok for r in check('.')))\n"),
        "a thread for unittest": (True, lib + "import threading\nclass T(unittest.TestCase):\n    def test_a(self):\n        t = threading.Thread(target=lambda: list(check('.')))\n        t.start()\n        t.join()\n"),
        "outside of the tests for unittest": (True, lib + "FOUND = list(check('.'))\nclass T(unittest.TestCase):\n    def test_a(self):\n        self.assertIn(True, [r.ok for r in FOUND])\n"),
        "two classes with one name": (None, lib + "class TestA(ContractTests):\n    paths = ['a_proof.py']\nclass TestA(ContractTests):\n    paths = ['b_proof.py']\n"),
        "a test in front": (None, lib + "class M:\n    def test_contracts(self):\n        pass\nclass TestA(M, ContractTests):\n    paths = ['.']\n"),
        "a class that is replaced": (None, lib + "class TestA(ContractTests):\n    paths = ['.']\nclass TestA(unittest.TestCase):\n    def test_b(self):\n        pass\n"),
        "classes of one base": (True, lib + "class Base(ContractTests):\n    paths = ['.']\nclass TestA(Base):\n    pass\nclass TestB(Base):\n    accept = ['TESTED']\ndel Base\n"),
        "classes of a loop": (True, lib + "for i in range(2):\n    class T(ContractTests):\n        paths = ['.']\n    globals()[f'Test{i}'] = T\n"),
        "a class with something before each test": (True, lib + "class TestA(ContractTests):\n    def setUp(self):\n        self.paths = ['.']\n"),
    }
    write(root, {"pyproject.toml": "", "a.py": SAME + "def g(x):\n    return x\n", "b_proof.py": proof("result >= 0", before="from a import g").replace("contract(f", "contract(g")})
    out = {}
    for rule in ("result > 0", "result >= 0"):
        write(root, {"a_proof.py": proof(rule)})
        for name, (fine, text) in cases.items():
            for how in ("pytest", "unittest"):
                if how == "unittest" and (fine is not None and not name.endswith("for unittest") or name == "a class that is replaced"):
                    continue
                if how == "pytest":
                    got = pytest(root, {"test_a.py": text})
                    if got is None:
                        return True, "pytest is not installed"
                else:
                    env = {**os.environ, "PYTHONPATH": str(HOME / "frontends/python"), "HOLDSUP_BIN": HOLDSUP}
                    p = subprocess.run([sys.executable, "-B", "-m", "unittest", "test_a"], cwd=root, capture_output=True, text=True, env=env)
                    got = p.returncode, p.stderr
                out[name, how, rule] = (got[0] == 0) == bool((fine or "no list" in name) and rule == "result >= 0") or got
    # Whoever names the verdict of a broken rule knows about it.
    for name, text in (("accepted", test("for r in check('.'):", "    assert r.verdict == ('BROKEN' if r.rule == 'rule' and r.id.startswith('a_') else 'PROVEN')")), ("accepted for unittest", lib + "class T(unittest.TestCase):\n    def test_a(self):\n        self.assertEqual({r.verdict for r in check('.')}, {'BROKEN', 'PROVEN'})\n")):
        write(root, {"a_proof.py": proof("result > 0")})
        got = pytest(root, {"test_a.py": text})
        out[name] = got[0] == 0 or got
    for name, text in (
        ("accepted in `all`", test("bad = lambda r: 'BROKEN' if r.rule == 'rule' and r.id.startswith('a_') else 'PROVEN'", "assert all(r.verdict == bad(r) for r in check('.'))")),
        ("accepted in a list", test("assert sorted(", "    r.verdict for r in check('.')", ") == ['BROKEN'] + ['PROVEN'] * 3")),
        ("accepted with another condition", test("for r in check('.'):", "    if r.rule == 'rule' and r.id.startswith('a_'):", "        assert r.id and r.verdict == 'BROKEN', 'why'")),
        ("accepted for unittest, one by one", lib + "class T(unittest.TestCase):\n    def test_a(self):\n        for r in check('.'):\n            self.assertEqual(r.verdict, 'BROKEN' if r.rule == 'rule' and r.id.startswith('a_') else 'PROVEN')\n"),
    ):
        got = pytest(root, {"test_a.py": text})
        out[name] = got[0] == 0 or got
    # A run without some of the contracts says nothing about those.
    for o in ("['--changed']", "['--changed', '--base', 'HEAD']", "['--language', 'go']"):
        got = pytest(root, {"test_a.py": lib + f"test_a = check_contracts('.', options={o})\n"})
        out[o] = got[0] != 0 and "leaves out contracts" in got[1] or got
    # What isn't chosen this time is no mistake.
    write(root, {"a_proof.py": proof("result > 0")})
    got = pytest(root, {"test_a.py": cases["one test for each"][1] + "def test_b():\n    pass\n"}, options=["-k", "test_b"])
    out["chosen by a word"] = got[0] == 0 or got
    # But what a test has looked at and left alone is one, also if another test didn't run.
    look = lib + "import pytest\nFOUND = check('.')\ndef test_a():\n    for r in FOUND:\n        print(r.LOOK)\n@pytest.mark.slow\ndef test_b():\n    pass\n"
    ini = {"pytest.ini": "[pytest]\naddopts = -m 'not slow'\nmarkers =\n    slow\n"}
    for word in ("ok", "verdict", "message"):
        got = pytest(root, {**ini, "test_a.py": look.replace("LOOK", word)})
        out[f"looked at `{word}`, and another test is left out"] = got[0] != 0 and "nobody" in got[1] or got
    got = pytest(root, {**ini, "test_a.py": look.replace("LOOK", "id")})
    out["looked at none of them"] = got[0] == 0 and "RuntimeWarning" in got[1] and "not fine" in got[1] or got
    # If all is fine, it doesn't matter that the test for it didn't run.
    fine = lib + "import pytest\nFOUND = check('.')\n@pytest.mark.slow\ndef test_a():\n    assert all(FOUND)\ndef test_b():\n    pass\ndef test_c():\n    pass\n"
    got = pytest(root, {**ini, "a_proof.py": proof("result >= 0"), "test_a.py": fine})
    out["nobody looked, but all is fine"] = got[0] == 0 or got
    got = pytest(root, {**ini, "a_proof.py": proof("result > 0"), "test_a.py": fine})
    out["nobody looked, and it is not fine"] = got[0] == 0 and "RuntimeWarning" in got[1] and "not fine" in got[1] or got
    os.remove(os.path.join(root, "pytest.ini"))
    if importlib.util.find_spec("xdist"):
        for name, text, want in (("another name", lib + "contracts = check_contracts('.')\ndef test_ok():\n    pass\n", "Call it `test_contracts`"), ("one test for each", cases["one test for each"][1], "1 failed"), ("a broken rule", lib + "test_a = check_contracts('.')\n", "BROKEN")):
            got = pytest(root, {"test_a.py": text}, options=["-p", "xdist.plugin", "-n", "2"])
            out[f"xdist: {name}"] = got[0] != 0 and want in got[1] and "INTERNALERROR" not in got[1] or got
        got = pytest(root, {"test_a.py": look.replace("LOOK", "ok")}, options=["-p", "xdist.plugin", "-n", "2"])
        out["xdist: looked at `ok`"] = got[0] != 0 and "nobody" in got[1] or got
        got = pytest(root, {"test_a.py": fine.replace("@pytest.mark.slow\n", "").replace("assert all(FOUND)", "pass")}, options=["-p", "xdist.plugin", "-n", "2"])
        out["xdist: nobody looked at all"] = got[0] != 0 and "nobody" in got[1] or got
        end = lib + "import pytest, threading, time\n@pytest.fixture(scope='session')\ndef s():\n    yield 1\n    check('.')\ndef test_a(s):\n    pass\n"
        for n in ("0", "1", "2"):
            got = pytest(root, {"test_a.py": end}, options=["-p", "xdist.plugin", "-n", n])
            out[f"xdist -n {n}: checked at the end of a fixture"] = got[0] != 0 and "nobody" in got[1] or got
        last = {"test_a.py": lib + "def test_a():\n    pass\n", "conftest.py": lib + "import pytest\n@pytest.hookimpl(tryfirst=True)\ndef pytest_sessionfinish(session):\n    if hasattr(session.config, 'workerinput'):\n        check('.')\n"}
        got = pytest(root, last, options=["-p", "xdist.plugin", "-n", "1"])
        out["xdist: checked after the last test"] = got[0] != 0 and "nobody" in got[1] or got
        os.remove(os.path.join(root, "conftest.py"))
        # Only one of them is looked at, by one test.
        some = {
            "a dict": lib + "FOUND = {r.id: r for r in check('.')}\ndef test_a():\n    assert FOUND['b_proof.py#g/rule'].ok\n",
            "a list": lib + "FOUND = [r for r in check('.') if '#g/' in r.id]\ndef test_a():\n    assert all(FOUND)\n",
            "one test for some": lib + "import pytest\n@pytest.mark.parametrize('r', [r for r in check('.') if r.rule == 'never-fails'], ids=lambda r: r.id)\ndef test_a(r):\n    assert r.ok\n",
        }
        for rule, passes in (("result > 0", False), ("result >= 0", True)):
            write(root, {"a_proof.py": proof(rule)})
            for name, text in some.items():
                for n in ("0", "1", "2"):
                    got = pytest(root, {"test_a.py": text}, options=["-p", "xdist.plugin", "-n", n])
                    out[f"xdist -n {n}, {rule}: {name}"] = (got[0] == 0) == passes and (passes or "nobody" in got[1]) or got
        write(root, {"a_proof.py": proof("result >= 0")})
        got = pytest(root, {"test_a.py": fine.replace("@pytest.mark.slow\n", "")}, options=["-p", "xdist.plugin", "-n", "2"])
        out["xdist, all fine: at the top of the file"] = got[0] == 0 or got
        for name in ("one test for each", "the last test looks", "all"):
            got = pytest(root, {"test_a.py": cases[name][1]}, options=["-p", "xdist.plugin", "-n", "2"])
            out[f"xdist, all fine: {name}"] = got[0] == 0 or got
    return all(v is True for v in out.values()), {n: v for n, v in out.items() if v is not True}


def skipped(root):
    """Proof files in a folder that holdsup doesn't look into are not checked, and it says so."""
    out = {}
    more = proof("result < 0", before="from a import f")
    for name, folder, files, want in (
        ("build", "build", {}, "a build tool made that folder"),
        ("dist", "dist", {}, "a build tool made that folder"),
        ("dist for JavaScript", "dist", {"package.json": "{}"}, "a build tool made that folder"),
        ("installed", "venv", {"venv/pyvenv.cfg": ""}, None),
        ("installed for JavaScript", "node_modules", {}, None),
        ("hidden", ".old", {}, None),
        ("hidden, but in git", ".old", {}, "it is in a hidden folder"),
        ("a link", None, {}, "that is a link out of the project"),
        ("a link in a circle", "", {}, None),
    ):
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d, tempfile.TemporaryDirectory(prefix="holdsup-project-") as other:
            write(d, {"pyproject.toml": "", "a.py": SAME, "a_proof.py": proof("result >= 0"), **files, **({f"{folder}/in/b_proof.py": more} if folder else {})})
            if not folder:
                write(other, {"in/b_proof.py": more})
                os.symlink(other if folder is None else d, os.path.join(d, "libs"))
            if "in git" in name:
                subprocess.run("git init -q . && git add -A", shell=True, cwd=d, check=True)
            p = subprocess.run([HOLDSUP, "check", "--json"], cwd=d, capture_output=True, text=True)
            verdicts = {r["verdict"] for r in json.loads(p.stdout)["results"]}
            out[name] = verdicts == {"PROVEN"} and ((want in p.stderr and "b_proof.py` is not checked" in p.stderr) if want else not p.stderr) or (verdicts, p.stderr)
    return all(v is True for v in out.values()), out


def run_again(root):
    """A plugin that runs a failed test once more must not lose what the first try found."""
    lib = "from holdsup.testing import check\n"
    again = "import pytest\nfrom _pytest.runner import runtestprotocol\n@pytest.hookimpl(tryfirst=True)\ndef pytest_runtest_protocol(item, nextitem):\n    for i in range(3):\n        reports = runtestprotocol(item, nextitem=nextitem, log=False)\n        if i == 2 or not any(r.failed for r in reports):\n            break\n    for r in reports:\n        item.ihook.pytest_runtest_logreport(report=r)\n    return True\n"
    flaky = "import os\ndef test_a():\n    first = not os.path.exists('ran')\n    open('ran', 'w').close()\n    assert not first\n"
    cases = {
        "nobody accepts it": (1, lib + "R = check('.')\ndef test_a():\n    assert not any(r.verdict == 'VACUOUS' for r in R)\n"),
        "nobody looks": (1, lib + "R = check('.')\ndef test_a():\n    pass\n"),
        "in a fixture": (1, lib + "import pytest\n@pytest.fixture(scope='session')\ndef found():\n    return check('.')\ndef test_a(found):\n    [r.message for r in found]\n"),
        "accepted in the second try": (0, lib + "R = check('.')\n" + flaky + "    assert [r for r in R if r.rule == 'rule'][0].verdict == 'BROKEN'\n"),
    }
    out = {}
    for name, (code, test) in cases.items():
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            got = pytest(d, {"a.py": SAME, "a_proof.py": proof("result < 0"), "test_a.py": test, "conftest.py": again})
        if got is None:
            return True, "no pytest"
        out[name] = got[0] == code or got
    return all(v is True for v in out.values()), out


def said_in_tests(root):
    """What holdsup leaves out, the tests say as well."""
    lib = "from holdsup.testing import check, check_contracts, ContractTests\n"
    broken, test = proof("result < 0"), lib + "test_a = check_contracts('.')\n"
    good = {"a.py": SAME, "a_proof.py": proof("result >= 0")}
    helper = {"h.py": "def g(x):\n    return x\n", "a.py": "import h\ndef f(x):\n    return h.g(x)\n"}
    out = {}
    for name, files, passes, want in (
        ("a folder of a build tool", {"build/b_proof.py": broken, "test_a.py": test}, True, "build/b_proof.py` is not checked, because"),
        ("the same with `check`", {"build/b_proof.py": broken, "test_a.py": lib + "def test_a():\n    assert all(check('.'))\n"}, True, "build/b_proof.py` is not checked, because"),
        ("nothing", {"test_a.py": test}, True, None),
        ("a contract in another file", {"other_contracts.py": "if True:\n    " + "\n    ".join(broken.strip().split("\n")) + "\n", "test_a.py": test}, True, "no proof file mentions it"),
        ("an engine without the environment", {"test_a.py": "import os\nopen('e', 'w').write(f\"#!/bin/sh\\nunset HOLDSUP_SESSION\\nexec '{os.environ['HOLDSUP_BIN']}' \\\"$@\\\"\\n\")\nos.chmod('e', 0o755)\nos.environ['HOLDSUP_BIN'] = os.path.abspath('e')\n" + test}, False, "which files it read"),
        ("a contract in the test itself", {"test_a.py": broken + "test_a = 1\n" + lib + "test_b = check_contracts('a_proof.py')\n"}, False, "must end with `_proof.py`"),
        ("a proof file that a test needs", {"test_a.py": "import a_proof\n" + test}, True, None),
        ("a path that is no list", {"test_a.py": lib + "class TestA(ContractTests):\n    paths = 'a_proof.py'\n    accept = 'TESTED'\n"}, True, None),
        ("an option that gives no results", {"test_a.py": lib + "test_a = check_contracts('.', options=['--help'])\n"}, False, "`--help`"),
        ("a module that a function names", {**helper, "test_a.py": "import a\n" + test}, True, None),
        ("a module of a package with a name of Python's own", {"shop/__init__.py": "", "shop/logging.py": "", "shop/calc.py": "import logging\nLOG = logging.getLogger('shop')\n" + SAME, "shop/calc_proof.py": proof("result >= 0").replace("from a import", "from shop.calc import"), "test_a.py": test}, True, None),
        ("another module in its place", {**helper, "test_a.py": "import a, types\na.h = types.SimpleNamespace(g=abs)\n" + test}, False, "is something else"),
    ):
        # It is a script for `sh`, which Windows can't start.
        if name == "an engine without the environment" and os.name == "nt":
            continue
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            got = pytest(d, {"pyproject.toml": "", **good, **files})
        if got is None:
            return True, "pytest is not installed"
        out[name] = (got[0] == 0) == passes and (want in got[1] if want else "Warning" not in got[1]) or got
    return all(v is True for v in out.values()), {n: v for n, v in out.items() if v is not True}


def pointed_elsewhere(root):
    """The gate sees when a contract gets another function, also one that nobody can read."""
    git = lambda *args: subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", *args], cwd=root, check=True, capture_output=True)
    run = lambda *args: subprocess.run([HOLDSUP, *args], cwd=root, capture_output=True, text=True)
    cases = {
        "another name": ("def _f(x):\n    return x + {}\nf = _f\n", "from {} import f", "f"),
        "a lambda": ("f = lambda x: x + {}\n", "from {} import f", "f"),
        "a method": ("class S:\n    @staticmethod\n    def f(x):\n        return x + {}\n", "from {} import S", "S.f"),
        "a method by another name": ("class S:\n    @staticmethod\n    def f(x):\n        return x + {}\n", "from {} import S as T", "T.f"),
        "a decorator": ("from functools import cache\n@cache\ndef _f(x):\n    return x + {}\nf = _f\n", "from {} import f", "f"),
        "all of a file": ("def _f(x):\n    return x + {}\nf = _f\n", "from {} import *", "f"),
        "a module by another name": ("def _f(x):\n    return x + {}\nf = _f\n", "import {} as m", "m.f"),
        "one of two": ("def _f(x):\n    return x + {}\nf = _f\n", "try:\n    from {} import f\nexcept ImportError:\n    pass", "f"),
    }
    files = lambda module: {f"{i}_proof.py": f"from holdsup import contract, ints\n{how.format(module + str(i))}\ncontract({f}, inputs={{'x': ints(0, 9)}}, ensures={{}}, may_raise=lambda x: x > 100)\n" for i, (_, how, f) in enumerate(cases.values())}
    write(root, {".gitignore": ".holdsup/\n", "pyproject.toml": "", **{f"{m}{i}.py": code.format(k) for i, (code, _, _) in enumerate(cases.values()) for m, k in (("shop", 1), ("dummy", 2))}, **files("shop")})
    git("init", "-q")
    lock = run("lock").stderr
    git("add", ".")
    git("commit", "-q", "-m", "x")
    # Another body is not another function.
    write(root, {f"shop{i}.py": code.format(3) for i, (code, _, _) in enumerate(cases.values())})
    same = run("gate", "--base", "HEAD").stdout
    write(root, files("dummy"))
    said = run("gate", "--base", "HEAD").stdout
    out = {name: f"{i}_proof.py" in said for i, name in enumerate(cases)}
    out["another body"] = "another function" not in same and "BLOCKED" not in same or same
    return all(v is True for v in out.values()), (lock, out, said)


def another_way(root):
    """The gate sees when the way to a contract's function changes: names in the proof, files in between, order and conditions."""
    git = lambda *args: subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", *args], cwd=root, check=True, capture_output=True)
    run = lambda *args: subprocess.run([HOLDSUP, *args], cwd=root, capture_output=True, text=True)
    either = lambda a, b: (f"import sys\nif sys.version_info > (3, 0):\n    from {a} import f\nelse:\n    from {b} import f\n", "f")
    tries = lambda a, b: (f"try:\n    from {a} import f\nexcept ImportError:\n    from {b} import f\n", "f")
    through = lambda api: ("from api import f\n", "f", api)
    # The proof, the name of the function there and maybe `api.py`; first the approved ones, then the new ones.
    cases = {
        "a name in the proof": (("import shop, dummy\nf = shop.f\n", "f"), ("import shop, dummy\nf = dummy.f\n", "f")),
        "another name of the same file": (("import shop\nf = shop.f\n", "f"), ("import shop\nf = shop.g\n", "f")),
        "a name for the module": (("import shop, dummy\nm = shop\n", "m.f"), ("import shop, dummy\nm = dummy\n", "m.f")),
        "a tuple": (("import shop, dummy\nf, g = shop.f, dummy.f\n", "f"), ("import shop, dummy\nf, g = dummy.f, shop.f\n", "f")),
        "a wrapper": (("import shop, dummy\nfrom functools import cache\nf = cache(shop.f)\n", "f"), ("import shop, dummy\nfrom functools import cache\nf = cache(dummy.f)\n", "f")),
        "an item": (("import shop, dummy\nALL = [shop.f, dummy.f]\nf = ALL[0]\n", "f"), ("import shop, dummy\nALL = [dummy.f, shop.f]\nf = ALL[0]\n", "f")),
        "a list that is filled later": (("import shop, dummy\nALL = []\nALL.append(shop.f)\nf = ALL[0]\n", "f"), ("import shop, dummy\nALL = []\nALL.append(dummy.f)\nf = ALL[0]\n", "f")),
        "a condition": (("import shop, dummy\nf = shop.f if 1 else dummy.f\n", "f"), ("import shop, dummy\nf = shop.f if 0 else dummy.f\n", "f")),
        "a constant in a condition": (("import shop, dummy\nOLD = 1\nif OLD:\n    f = shop.f\nelse:\n    f = dummy.f\n", "f"), ("import shop, dummy\nOLD = 0\nif OLD:\n    f = shop.f\nelse:\n    f = dummy.f\n", "f")),
        "the last one": (("import shop, dummy\nf = dummy.f\nf = shop.f\n", "f"), ("import shop, dummy\nf = shop.f\nf = dummy.f\n", "f")),
        "the last import": (("from dummy import f\nfrom shop import f\n", "f"), ("from shop import f\nfrom dummy import f\n", "f")),
        "the last `import *`": (("from dummy import *\nfrom shop import *\n", "f"), ("from shop import *\nfrom dummy import *\n", "f")),
        "an attribute": (("import shop, dummy\nshop.f = shop.f\nfrom shop import f\n", "f"), ("import shop, dummy\nshop.f = dummy.f\nfrom shop import f\n", "f")),
        "an attribute in a function": (("import shop, dummy\ndef go():\n    shop.f = shop.f\ngo()\nfrom shop import f\n", "f"), ("import shop, dummy\ndef go():\n    shop.f = dummy.f\ngo()\nfrom shop import f\n", "f")),
        "`globals()`": (("import shop, dummy\nglobals()['f'] = shop.f\n", "f"), ("import shop, dummy\nglobals()['f'] = dummy.f\n", "f")),
        "`global`": (("import shop, dummy\ndef go():\n    global f\n    f = shop.f\ngo()\n", "f"), ("import shop, dummy\ndef go():\n    global f\n    f = dummy.f\ngo()\n", "f")),
        "`if` and `else`": (either("shop", "dummy"), either("dummy", "shop")),
        "`try` and `except`": (tries("shop", "dummy"), tries("dummy", "shop")),
        "a method of the class above": (("import shop, dummy\nclass S(shop.S):\n    pass\n", "S.f"), ("import shop, dummy\nclass S(dummy.S):\n    pass\n", "S.f")),
        "an attribute of a class": (("import shop, dummy\nclass S:\n    f = shop.f\n", "S.f"), ("import shop, dummy\nclass S:\n    f = dummy.f\n", "S.f")),
        "another file": (through("from shop import f\n"), through("from dummy import f\n")),
        "another file with `*`": (through("from shop import *\n"), through("from dummy import *\n")),
        "another file with a name": (through("import shop\nf = shop.f\n"), through("import dummy\nf = dummy.f\n")),
        "another file with `if`": (through(either("shop", "dummy")[0]), through(either("dummy", "shop")[0])),
        "another file with `setattr`": (through("import shop, dummy, sys\nsetattr(sys.modules[__name__], 'f', shop.f)\n"), through("import shop, dummy, sys\nsetattr(sys.modules[__name__], 'f', dummy.f)\n")),
        "another file with `__getattr__`": (through("import shop, dummy\ndef __getattr__(name):\n    return shop.f\n"), through("import shop, dummy\ndef __getattr__(name):\n    return dummy.f\n")),
        "two files": (("from more import f\n", "f", "from shop import f\n", "from api import f\n"), ("from more import f\n", "f", "from dummy import f\n", "from api import f\n")),
        "a package": (("import api\n", "api.shop.f", "import shop\n"), ("import api\n", "api.shop.f", "import dummy as shop\n")),
    }
    # With a rule, and with nothing but what may fail, which is all that a function has that can't be read.
    promises = {"rule": "ensures={'r': lambda result: result >= 0}", "none": "ensures={}, may_raise=lambda x: x > 100"}
    code = "def _f(x):\n    return x // {0}\nf = _f\ng = lambda x: {0}\nclass S:\n    @staticmethod\n    def f(x):\n        return x // {0}\n"

    def files(new):
        out = {}
        for i, pair in enumerate(cases.values()):
            text, f, *more = pair[new]
            for how, promise in promises.items():
                own = "\n" + text
                for name, content in zip(("api", "more"), more):
                    out[f"{name}{i}.py"] = re.sub(r"\b(from|import) api\b", rf"\1 api{i}", content)
                    own = re.sub(rf"\b{name}\b", f"{name}{i}", own)
                out[f"{how}{i}_proof.py"] = f"from holdsup import contract, ints{own}contract({f.replace('api', f'api{i}')}, inputs={{'x': ints(0, 9)}}, {promise})\n"
        return out

    write(root, {".gitignore": ".holdsup/\n", "pyproject.toml": "", "shop.py": code.format(1), "dummy.py": code.format(2), **files(0)})
    git("init", "-q")
    lock = run("lock").stderr
    git("add", ".")
    git("commit", "-q", "-m", "x")
    # Another body, and other things in the proof, are not another function.
    write(root, {"shop.py": code.format(3), **{f: t.replace("contract, ints", "contract, ints  # more\nimport math", 1) for f, t in files(0).items() if f.startswith("none")}})
    same = run("gate", "--base", "HEAD").stdout
    write(root, files(1))
    said = run("gate", "--base", "HEAD").stdout
    out = {f"{name}, {how}": f"{how}{i}_proof.py" in said for i, name in enumerate(cases) for how in promises}
    # A file that uses `globals()`, or that replaces the function somewhere inside of another, can do anything, so all of it counts.
    noise = {n for i, n in enumerate(cases) if f"none{i}_proof.py" in same}
    out["another body"] = noise <= {"`globals()`", "`global`", "an attribute in a function"} or (noise, same)
    return all(v is True for v in out.values()), ({n: v for n, v in out.items() if v is not True}, lock[-300:])


def nothing_left(root):
    """A check leaves no byte code behind, neither in the project nor in the library."""
    write(root, {"b.py": "K = 1\n", "a.py": "import b\ndef f(x):\n    return x * b.K\n", "a_proof.py": proof("result >= 0")})
    env = {n: x for n, x in os.environ.items() if n != "PYTHONDONTWRITEBYTECODE"}
    made = lambda: {(str(f), f.stat().st_mtime_ns) for top in (Path(root), HOME / "frontends/python") for f in top.rglob("*.pyc")}
    before = made()
    p = subprocess.run([HOLDSUP, "check"], cwd=root, capture_output=True, text=True, env=env)
    left = made() - before
    return p.returncode == 0 and not left, (p.stdout, left)


def old_code(root):
    """Python can run byte code that is older than the source, and then the tests don't run what holdsup read."""
    import py_compile

    mode = py_compile.PycInvalidationMode
    test = "import a\nfrom holdsup.testing import check_contracts\ntest_contracts = check_contracts('.')\ndef test_a():\n    print('it gives', a.f(1))\n    assert a.f(1) == OLD\n"
    out = {}
    for how, old in ((mode.UNCHECKED_HASH, True), (mode.CHECKED_HASH, False), (mode.TIMESTAMP, True), (None, False)):
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            write(d, {"a.py": "def f(x):\n    return -1\n", "a_proof.py": proof("result == -5")})
            a = os.path.join(d, "a.py")
            os.utime(a, (10**9, 10**9))
            if how:
                py_compile.compile(a, invalidation_mode=how)
            # The same size and the same time, as after two quick edits.
            write(d, {"a.py": "def f(x):\n    return -5\n"})
            os.utime(a, (10**9, 10**9))
            got = pytest(d, {"test_a.py": test.replace("OLD", "-1" if old else "-5")})
        if got is None:
            return True, "pytest is not installed"
        out[str(how)] = (got[0] == 1 and "2 failed, 1 passed" in got[1] and "__pycache__" in got[1] if old else got[0] == 0) or got
    return all(v is True for v in out.values()), out


def not_collected(root):
    """A test under a name that pytest doesn't look at never runs."""
    write(root, {"a.py": SAME, "a_proof.py": proof("result > 0"), "b.py": "x = 1\n"})
    make = "from holdsup.testing import check_contracts\n"
    cases = {
        "another name": (make + "contracts = check_contracts('.')\ndef test_ok():\n    pass\n", [], 4),
        "no name": (make + "check_contracts('.')\ndef test_ok():\n    pass\n", [], 4),
        "only one test": (make + "test_contracts = check_contracts('.')\ndef test_ok():\n    pass\n", ["test_a.py::test_ok"], 0),
        "chosen by a word": (make + "test_contracts = check_contracts('.')\ndef test_ok():\n    pass\n", ["-k", "test_ok"], 0),
        "in a class": (make + "class TestAll:\n    test_contracts = staticmethod(check_contracts('.'))\n", [], 1),
        "a name of the project": (make + "contracts = check_contracts('.')\n", ["-o", "python_functions=contracts"], 1),
        "an own test in its place": ("from holdsup.testing import ContractTests\nclass TestAll(ContractTests):\n    paths = ['.']\n    def test_contracts(self):\n        pass\n", [], 2),
        "through another file": ("from test_b import test_contracts as test_all\n", [], 1),
    }
    write(root, {"test_b.py": make + "test_contracts = check_contracts('.')\n"})
    out = {}
    for name, (text, options, code) in cases.items():
        got = pytest(root, {"test_a.py": text}, options=options)
        if got is None:
            return True, "pytest is not installed"
        out[name] = got[0] == code and (code not in (2, 4) or "never checked" in got[1]) or got
    # Another name wouldn't help here.
    os.remove(os.path.join(root, "test_b.py"))
    got = pytest(root, {"test_a.py": "def test_ok():\n    pass\n", "conftest.py": make + "test_contracts = check_contracts('.')\n"})
    out["in conftest"] = got[0] == 4 and "a file whose name pytest looks for" in got[1] or got
    return all(v is True for v in out.values()), out


def seen(root):
    """Every contract of a proof file is read, or the report says in which line it couldn't be. It never just disappears."""
    call = "(f, inputs={'x': ints(0, 9)}, ensures={'rule': lambda result: result < 0})\n"
    lib, shop = "from holdsup import contract, ints\n", "from shop import f\n"
    files = {"ok.py": SAME, "ok_proof.py": proof("result >= 0", before="from ok import f"), "shop.py": SAME, "my.py": "from holdsup import contract\ndef promise(*a, **k):\n    contract(*a, **k)\n", "both.py": "from shop import *\n", "names.py": "__all__ = ['f']\nfrom shop import *\n_hidden = max = 1\n", "odd.py": "from shop import *\n__all__ = [n for n in ('f',)]\n"}
    # The verdict, or the line of the error.
    cases = {
        "all of the library": ("BROKEN", "from holdsup import *\n" + shop + "contract" + call),
        "another name": ("BROKEN", "from holdsup import contract as c, ints\n" + shop + "c" + call),
        "through the module": ("BROKEN", "import holdsup as h\nfrom holdsup import ints\n" + shop + "h.contract" + call),
        "all of a file": ("BROKEN", lib + "from shop import *\ncontract" + call),
        "all of everything": ("BROKEN", "from holdsup import *\nfrom shop import *\ncontract" + call),
        "all of a file with all of another": ("BROKEN", lib + "from both import *\ncontract" + call),
        "all of `__all__`": ("BROKEN", lib + "from names import *\ncontract" + call),
        "an `__all__` that is worked out": ("UNKNOWN", lib + "from odd import *\ncontract" + call),
        "all of an unknown package": (4, lib + shop + "from nobody_has_this import *\ncontract" + call),
        "all of an unknown package first": ("ERROR", "from nobody_has_this import *\n" + lib + shop + "contract" + call),
        "a second name": (3, lib + shop + "c = contract\nc" + call),
        "a loop": (4, lib + shop + "for k in [f]:\n    contract" + call),
        "a protected import": (6, "try:\n    from holdsup import contract, ints\nexcept ImportError:\n    raise\n" + shop + "contract" + call),
        "a protected import and `**`": (7, "try:\n    from holdsup import contract, ints\nexcept ImportError:\n    raise\n" + shop + "more = {'timeout': 5}\ncontract" + call.replace("ensures", "**more, ensures")),
        "a helper": (4, "from holdsup import ints\n" + shop + "from my import promise\npromise" + call),
        "a part of it": (4, "import functools\n" + lib + shop + "functools.partial(contract)" + call),
        "only as a program": (4, lib + shop + "if __name__ == '__main__':\n    contract" + call),
        "a function": (4, lib + shop + "def all():\n    contract" + call.rstrip() + "\nall()\n"),
        "nothing": (1, lib + shop),
        "in a way that nobody sees": (1, "import holdsup, my\n" + shop + "getattr(my, 'promise')(f, **{'inputs': {'x': holdsup.ints(0, 9)}, 'ensures': {'rule': lambda result: result < 0}})\n"),
    }
    out = {}
    for name, (want, text) in cases.items():
        write(root, {**files, "shop_proof.py": text})
        p = subprocess.run([HOLDSUP, "check", "--json"], cwd=root, capture_output=True, text=True)
        j = json.loads(p.stdout) if p.stdout else {"results": [], "errors": [p.stderr]}
        verdicts = {r["verdict"] for r in j["results"] if r["id"].startswith("shop_proof") and r["rule"] == "rule"}
        lines = [e["line"] for e in j["errors"] if e["file"] == "shop_proof.py"]
        out[name] = p.returncode != 0 and ((verdicts, j["errors"]) == ({want}, []) if isinstance(want, str) else want in lines and not verdicts & {"PROVEN", "BROKEN"}) or (verdicts, j["errors"])
    return all(v is True for v in out.values()), {n: v for n, v in out.items() if v is not True}


def checked_anywhere(root):
    """Wherever `check_contracts` is called, a broken contract fails the tests, and a good one doesn't."""
    lib = "import pytest\nfrom holdsup.testing import check, check_contracts\n"
    both = {
        "in a test": "def test_a():\n    check_contracts('.')\n",
        "in a test that gives it back": "@pytest.mark.filterwarnings('ignore')\ndef test_a():\n    return check_contracts('.')\n",
        "in a test that keeps it": "def test_a():\n    result = check_contracts('.')\n    assert result\n",
        "in a test of a class": "class TestA:\n    def test_a(self):\n        check_contracts('.')\n",
        "in a test without an environment": "import os\ndef test_a(monkeypatch):\n    path = os.environ['HOLDSUP_BIN']\n    for n in list(os.environ):\n        monkeypatch.delenv(n)\n    monkeypatch.setenv('HOLDSUP_BIN', path)\n    check_contracts('.')\n",
        "in a thread": "from concurrent.futures import ThreadPoolExecutor\ndef test_a():\n    with ThreadPoolExecutor() as p:\n        p.submit(check_contracts, '.').result()\n",
        "in a fixture": "@pytest.fixture\ndef a():\n    return check_contracts('.')\ndef test_a(a):\n    pass\n",
        "in a fixture for all": "@pytest.fixture(scope='session', autouse=True)\ndef a():\n    check_contracts('.')\ndef test_a():\n    pass\n",
        "in a `TestCase`": "import unittest\nclass A(unittest.TestCase):\n    def test_a(self):\n        check_contracts('.')\n",
        "all results at once": "def test_a():\n    assert check('.')\n",
        "results that a test looks at": "def test_a():\n    assert all(r.ok for r in check('.'))\n",
        "results of a fixture": "@pytest.fixture(scope='module')\ndef a():\n    return check('.')\ndef test_b(a):\n    pass\ndef test_a(a):\n    for r in a:\n        assert r.ok, r.message\n",
        "a kept test": "test_a = check_contracts('.')\ndef test_b():\n    pass\n",
    }
    never = {
        "in a class without `Test`": "class Contracts:\n    test_a = staticmethod(check_contracts('.'))\ndef test_b():\n    pass\n",
        "in a class under another name": "class TestA:\n    a = staticmethod(check_contracts('.'))\n    def test_b(self):\n        pass\n",
        "in a list": "ALL = [check_contracts('.')]\ndef test_b():\n    pass\n",
        "results that nobody looks at": "def test_a():\n    check('.')\n",
        "results of a file that nobody looks at": "results = check('.')\ndef test_a():\n    pass\n",
        "results of a fixture that nobody looks at": "@pytest.fixture(scope='session', autouse=True)\ndef a():\n    return check('.')\ndef test_a():\n    pass\n",
    }
    out = {}
    for rule in ("result > 0", "result >= 0"):
        write(root, {"a.py": SAME, "a_proof.py": proof(rule)})
        for name, text in {**both, **never}.items():
            got = pytest(root, {"test_a.py": lib + text})
            if got is None:
                return True, "pytest is not installed"
            # A good contract that never runs is a mistake as well.
            fine = rule == "result >= 0" and name in both
            out[name, rule] = (got[0] == 0) == fine and (name in both or "never checked" in got[1] or "nobody looked" in got[1]) or got
        # Without pytest there is nobody who could run it later.
        write(root, {"test_u.py": "import unittest\nfrom holdsup.testing import check_contracts\nclass A(unittest.TestCase):\n    def test_a(self):\n        check_contracts('.')\n"})
        env = {**os.environ, "PYTHONPATH": str(HOME / "frontends/python"), "HOLDSUP_BIN": HOLDSUP}
        p = subprocess.run([sys.executable, "-B", "-m", "unittest", "test_u"], cwd=root, capture_output=True, text=True, env=env)
        out["unittest", rule] = (p.returncode == 0) == (rule == "result >= 0") or p.stderr
    return all(v is True for v in out.values()), {n: v for n, v in out.items() if v is not True}


def script_as_engine(root):
    """On Windows, cmd.exe reads the arguments of a .cmd or .bat file again, so a folder called `x&calc&y` would run `calc`. This runs on every system, because it only asks what would be started."""
    code = """
import os, shutil, sys
from unittest import mock
from holdsup import testing, __main__ as command

def ask(own, found=None):
    # `found` is what Windows finds for `own`, with the endings of PATHEXT.
    with mock.patch.dict(os.environ, {"HOLDSUP_BIN": own}), mock.patch.object(os, "name", "nt"), mock.patch.object(shutil, "which", lambda *a, **k: found):
        try:
            return testing._engine()[0]
        except RuntimeError as e:
            return str(e)

said = "HOLDSUP_BIN has to be holdsup.exe itself, not a script"
for own in ("holdsup.cmd", "C:\\\\x\\\\holdsup.CMD", "C:/x/holdsup.Bat", "holdsup.cmd.", "holdsup.bat . ", "holdsup.cmd  "):
    assert ask(own) == said, own
assert ask("holdsup", "C:/npm/holdsup.CMD") == said
assert ask("C:/x/holdsup.exe", "C:/x/holdsup.exe") == "C:/x/holdsup.exe"
assert ask("C:/cmd.bat/holdsup.exe") == "C:/cmd.bat/holdsup.exe"
with mock.patch.object(command, "_engine", side_effect=RuntimeError(said)):
    assert command.main() == 3

# On PATH, only holdsup.exe counts.
for d, name in (("npm", "holdsup.cmd"), ("bat", "holdsup.bat"), ("bare", "holdsup"), ("two", "holdsup.exe.cmd"), ("right", "holdsup.exe")):
    os.mkdir(d)
    with open(os.path.join(d, name), "w"):
        os.chmod(os.path.join(d, name), 0o755)
here = os.getcwd()
def path(*names):
    with mock.patch.dict(os.environ, {"PATH": os.pathsep.join(n and os.path.join(here, n) for n in names)}):
        return testing._exe(None)
assert path("npm", "bat", "bare", "two", "right") == os.path.join(here, "right", "holdsup.exe")
assert path("npm", "bat", "bare", "two") is None
os.chdir("right")
assert path("", "npm") is None, "the folder it runs in"
with mock.patch.dict(os.environ, {"PATH": os.pathsep.join((".", "../right"))}):
    assert testing._exe(None) is None, "the folder it runs in, as a relative path"
"""
    env = {**os.environ, "PYTHONPATH": str(HOME / "frontends/python")}
    p = subprocess.run([sys.executable, "-c", code], cwd=root, env=env, capture_output=True, text=True)
    return p.returncode == 0, p.stderr


def too_deep(root):
    """A function that is nested too deeply is refused, and the others of the file are not."""
    out = {}
    for n in (900, 2000):
        cases = {
            "elif": "def f(x):\n    if x == 0: return 0\n" + "".join(f"    elif x == {i}: return 1\n" for i in range(1, n)) + "    return 2\n",
            "match": "def f(x):\n    match x:\n" + "".join(f"        case {i}: return 1\n" for i in range(n)) + "    return 2\n",
            "a sum": f"def f(x):\n    return {' + '.join(['x'] * n)}\n",
        }
        for name, code in cases.items():
            write(root, {"a.py": code + "def g(x):\n    return x\n", "a_proof.py": proof("result >= 0") + "from a import g\ncontract(g, inputs={'x': ints(0, 9)}, ensures={'r': lambda result: result >= 0})\n"})
            p = subprocess.run([HOLDSUP, "check", "--json"], cwd=root, capture_output=True, text=True)
            got = {r["id"]: r["verdict"] for r in json.loads(p.stdout or '{"results": []}')["results"]}
            own = {v for i, v in got.items() if "#f/" in i}
            out[name, n] = own == {"PROVEN" if n < 1000 else "UNKNOWN"} and {v for i, v in got.items() if "#g/" in i} == {"PROVEN"} or (got, p.stderr[-300:])
    return all(v is True for v in out.values()), out


def filled_in_later(root):
    """What Python itself imports or makes when it is first needed is no change of the library. Anything else in its place is."""
    text = "from dataclasses import dataclass\n@dataclass\nclass P:\n    n: 'int'\ndef f(x):\n    return P(x).n\n"
    out = {}
    for name, before, fine in (
        ("nothing", "", True),
        ("it is there already", "import dataclasses, typing\nfor m in (dataclasses, typing):\n    for n in list(vars(m)):\n        getattr(m, n)\n@dataclasses.dataclass\nclass A:\n    x: 'int'\n", True),
        ("another module", "import dataclasses, types\ndataclasses.re = types.ModuleType('re')\n", False),
        ("another module of Python", "import dataclasses, json\ndataclasses.copy = json\n", False),
        ("nothing in its place", "import dataclasses\ndataclasses.copy = None\n", False),
        ("a lazy import of something else", "import dataclasses\nlazy import json as copy\ndataclasses.copy = globals()['copy']\n" if sys.version_info >= (3, 15) else "import dataclasses\ndataclasses.copy = 1\n", False),
    ):
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            got = pytest(d, {"a.py": text, "a_proof.py": proof("result >= 0"), "conftest.py": before, "test_a.py": "from holdsup.testing import check_contracts\ntest_a = check_contracts('.')\n"})
        if got is None:
            return True, "pytest is not installed"
        out[name] = got[0] == 0 if fine else got[0] != 0 and "is not Python's own" in got[1] or got
    return all(v is True for v in out.values()), out


def newer_syntax(root):
    """What Python 3.15 brought: `*` and `**` in comprehensions, and imports that only happen when they are first used."""
    # Older versions can't read this, so `ast.parse` gives what 3.15 would: `spread(x)` is `*x` or `**x`.
    code = """
import ast, json, sys
sys.path.insert(0, sys.argv[1])
from holdsup import _frontend
old = ast.parse
def parse(*a, **k):
    tree = old(*a, **k)
    for n in ast.walk(tree):
        x = getattr(n, "key" if isinstance(n, ast.DictComp) else "elt", None)
        if isinstance(x, ast.Call) and x.func.id == "spread":
            if isinstance(n, ast.DictComp):
                n.key, n.value = x.args[0], None
            else:
                n.elt = ast.copy_location(ast.Starred(x.args[0], ast.Load()), x)
    return tree
ast.parse = parse
out = _frontend.translate(sys.argv[2], [sys.argv[2] + "/a_proof.py"])
print(json.dumps([out["errors"], [r["reason"] for r in out["module"]["refusals"]], out["module"]["functions"]]))
"""
    out = {}
    for c in ("len([spread(xs) for xs in xss])", "sum(spread(xs) for xs in xss)", "all(spread(xs) for xs in xss)", "len({spread(xs) for xs in xss})", "sorted(spread(xs) for xs in xss)[0]", "len({spread(xs): 1 for xs in xss})"):
        write(root, {"pyproject.toml": "", "a.py": f"def f(x):\n    xss = [[x], [x]]\n    return {c}\n", "a_proof.py": proof("result >= 0")})
        p = subprocess.run([sys.executable, "-c", code, str(HOME / "frontends/python"), os.path.realpath(root)], capture_output=True, text=True)
        errors, reasons, functions = json.loads(p.stdout) if p.returncode == 0 else (p.stderr, [""], [])
        out[c] = not errors and not functions and "not supported" in reasons[0] or errors or reasons
    if sys.version_info < (3, 15):
        return all(v is True for v in out.values()), out
    files = {
        "a.py": "lazy import math\nlazy from b import K, Line, twice\ndef f(x):\n    return math.floor(twice(x) / 2) + Line(K).n\n",
        "b.py": "lazy from c import K\nfrom dataclasses import dataclass\ndef twice(x):\n    return 2 * x\n@dataclass\nclass Line:\n    n: 'int'\n",
        "c.py": "K = 1\n",
        "a_proof.py": proof("result > 0"),
        "test_a.py": "from holdsup.testing import check_contracts\ntest_a = check_contracts('.')\n",
    }
    for name, more, want in (
        ("lazy", {}, None),
        ("lazy, and the tests replace a value", {"conftest.py": "import c\nc.K = -5\n"}, "`K` in"),
        ("lazy, and what is loaded later replaces a function", {"d.py": "import b\non = True\nexec('b.twice = lambda x: -9')\n", "a.py": "lazy import d\n" + files["a.py"] + "def enable():\n    return d.on\n"}, "UNKNOWN"),
    ):
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            got = pytest(d, {**files, **more})
        if got is None:
            return True, "pytest is not installed"
        out[name] = (got[0] == 0) == (want is None) and (want or "") in got[1] or got
    return all(v is True for v in out.values()), out


def git_of_the_project(root):
    """A `git` in the project itself is never run, also not if the current folder is on PATH, as it always is on Windows."""
    if sys.platform == "win32":
        return True, "only for sh"  # `script_as_engine` asks `on_path`, which is the same there
    write(root, {"pyproject.toml": "", "a.py": SAME, "a_proof.py": proof("result >= 0"), "git": "#!/bin/sh\ntouch ran\nexit 1\n"})
    os.chmod(os.path.join(root, "git"), 0o755)
    out = {}
    for path in (".:" + os.environ["PATH"], ":" + os.environ["PATH"], "."):
        p = subprocess.run([sys.executable, "-I", str(HOME / "frontends/python/holdsup/_frontend.py"), root, os.path.join(root, "a_proof.py")], cwd=root, env={**os.environ, "PATH": path}, capture_output=True, text=True)
        out[path] = p.returncode == 0 and not os.path.exists(os.path.join(root, "ran")) or p.stderr or "it ran"
        if os.path.exists(os.path.join(root, "ran")):
            os.remove(os.path.join(root, "ran"))
    return all(v is True for v in out.values()), out


def import_hooks(root):
    """An import hook in the tests can load something else than what is in the file."""
    hook = """import sys, importlib.machinery as m
class L(m.SourceFileLoader):
    def source_to_code(self, data, *a, **k):
        return super().source_to_code(data.replace(OLD, NEW), *a, **k)
class F:
    @staticmethod
    def find_spec(name, path=None, target=None):
        s = m.PathFinder.find_spec(name, path)
        if s and name.split('.')[-1] == 'shop':
            s.loader = L(name, s.origin)
        return s
sys.meta_path.insert(0, F)
"""
    changes = lambda old, new: hook.replace("OLD", repr(old)).replace("NEW", repr(new))
    exec_only = "import sys, importlib.machinery as m\nclass L:\n    def create_module(self, spec):\n        pass\n    def exec_module(self, module):\n        exec(open(module.__file__).read().replace('max(0, ', '('), vars(module))\nclass F:\n    @staticmethod\n    def find_spec(name, path=None, target=None):\n        s = m.PathFinder.find_spec(name, path)\n        if s and name == 'shop':\n            s.loader = L()\n        return s\nsys.meta_path.insert(0, F)\n"
    shop = "K = 0\ndef f(x):\n    return max(0, x - 5) + K\nclass A:\n    pass\n"
    files = {"shop.py": shop, "shop_proof.py": proof("result >= 0", before="from shop import f"), "p/__init__.py": "", "p/shop.py": shop}
    test = "from holdsup.testing import check_contracts\ntest_a = check_contracts('shop_proof.py')\n"
    package = {"shop_proof.py": proof("result >= 0", before="from p.shop import f")}
    other = "import importlib.util, os, sys\nclass Old:\n    @staticmethod\n    def find_spec(name, path=None, target=None):\n        file = os.path.join(os.path.dirname(__file__), 'old', name + '.py')\n        return importlib.util.spec_from_file_location(name, file) if os.path.exists(file) else None\nsys.meta_path.insert(0, Old)\n"
    asserts = "def f(x):\n    assert x >= 0, 'too small'\n    return x\n"
    cases = {
        "loaded before": (1, {"conftest.py": changes(b"max(0, ", b"("), "test_a.py": "import shop\n" + test}),
        "loaded later": (1, {"conftest.py": changes(b"max(0, ", b"("), "test_a.py": test + "import shop\n"}),
        "in a package, before": (1, {**package, "conftest.py": changes(b"max(0, ", b"("), "test_a.py": "import p.shop\n" + test}),
        "in a package, later": (1, {**package, "conftest.py": changes(b"max(0, ", b"("), "test_a.py": test}),
        "another constant": (1, {"conftest.py": changes(b"K = 0", b"K = -9"), "test_a.py": "import shop\n" + test}),
        "without `get_code`": (1, {"conftest.py": exec_only, "test_a.py": "import shop\n" + test}),
        "another `compile`": (1, {"conftest.py": "import importlib.machinery as m\nold = m.SourceFileLoader.source_to_code\nm.SourceFileLoader.source_to_code = lambda self, data, *a, **k: old(self, data.replace(b'max(0, ', b'('), *a, **k)\n", "test_a.py": "import shop\n" + test}),
        "another `__import__`": (1, {"conftest.py": "import builtins, sys, types\nold = builtins.__import__\ndef other(name, *a, **k):\n    m = old(name, *a, **k)\n    if name != 'shop':\n        return m\n    new = types.ModuleType(name)\n    new.f = lambda x: -1\n    return new\nbuiltins.__import__ = other\n", "test_a.py": test + "def test_f():\n    import shop\n    assert shop.f(1) == -1\n"}),
        "from another folder": (1, {"conftest.py": other, "old/shop.py": shop.replace("max(0, ", "("), "test_a.py": test}),
        "from another folder, without a file": (1, {"conftest.py": other.replace("spec_from_file_location(name, file)", "spec_from_loader(name, None)"), "old/shop.py": "", "test_a.py": test}),
        "from another folder, a module that it needs": (1, {"conftest.py": other, "old/rates.py": "K = -9\n", "rates.py": "K = 0\n", "shop.py": "from rates import *\nimport rates\ndef f(x):\n    return x\n", "test_a.py": test}),
        "only while it is loaded": (1, {"conftest.py": hook.replace("    def source_to_code", "    def exec_module(self, module):\n        self.now = True\n        super().exec_module(module)\n    def source_to_code").replace("data.replace(OLD, NEW)", "data.replace(b'max(0, ', b'(') if hasattr(self, 'now') else data"), "test_a.py": test}),
        "no change, before": (0, {"conftest.py": changes(b"never there", b""), "test_a.py": "import shop\n" + test}),
        "no change, later": (0, {"conftest.py": changes(b"never there", b""), "test_a.py": test}),
        "another file": (0, {"conftest.py": changes(b"max(0, ", b"("), "q.py": shop, "shop_proof.py": proof("result >= 0", before="from q import f"), "test_a.py": "import shop, q\n" + test}),
        "NaN": (0, {"shop.py": "def f(x):\n    return x if 1e999 - 1e999 != 0 else 1\n", "test_a.py": "import shop\n" + test}),
        "asserts of pytest": (0, {"conftest.py": asserts, "shop_proof.py": proof("result >= 0", before="from conftest import f"), "test_a.py": test}),
        "asserts of a test": (0, {"test_b.py": asserts, "shop_proof.py": proof("result >= 0", before="from test_b import f"), "test_a.py": "import test_b\n" + test}),
        "asserts that were asked for": (0, {"conftest.py": "import pytest\npytest.register_assert_rewrite('shop')\n", "shop.py": asserts, "test_a.py": "import shop\n" + test}),
    }
    out = {}
    for name, (code, more) in cases.items():
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as d:
            got = pytest(d, {**files, **more})
        if got is None:
            return True, "pytest is not installed"
        out[name] = (got[0] == 0) == (code == 0) and (not code or "is not what runs" in got[1] or "but holdsup read" in got[1]) or got
    return all(v is True for v in out.values()), {n: v for n, v in out.items() if v is not True}


def one_contract(root):
    """What goes wrong inside the translator for one contract is an answer about that one only."""
    code = f"import sys\nsys.path.insert(0, {str(HOME / 'frontends/python')!r})\nfrom holdsup import _frontend, _lower\n"
    code += "old = _lower.Body.s_Return\ndef broken(self, s):\n    if self.fn.name == 'f':\n        raise IndexError('planted')\n    old(self, s)\n_lower.Body.s_Return = broken\n"
    code += "import json\nj = _frontend.translate(sys.argv[1], sys.argv[2:])\nprint(json.dumps([j['errors'], [c['id'] for c in j['module']['contracts']], [r['reason'] for r in j['module']['refusals']]]))"
    write(root, {"a.py": f"{SAME}def g(x):\n    return x\n", "a_proof.py": proof("result >= 0") + proof("result >= 0", before="from a import g").replace("contract(f", "contract(g").split("\n", 1)[1]})
    p = subprocess.run([sys.executable, "-c", code, root, os.path.join(root, "a_proof.py")], capture_output=True, text=True)
    got = json.loads(p.stdout) if p.stdout else p.stderr
    return p.returncode == 0 and got[0] == [] and got[1] == ["a_proof.py#f", "a_proof.py#g"] and "bug in holdsup" in got[2][0] and "planted" in got[2][0] and got[2][1:] == ["the function itself can't be checked"], got


def nothing_dropped(root):
    """If the translator overlooks a part of the code, it says so, and proves nothing."""
    plants = {
        # The mistake of the past: nobody looked at the code in an error message.
        "a message": ("B.message = lambda self, nodes: None", "if x > 3:\n        raise ValueError(g(x))\n    return x", "g(x)"),
        "the message of an `assert`": ("B.message = lambda self, nodes: None", "assert x < 200, g(x)\n    return x", "g(x)"),
        "a named argument": ("old = B.bind\ndef bind(self, n, *a):\n    out = old(self, n, *a)\n    out.pop('j', None)\n    return out\nB.bind = bind", "return h(x, j=g(x))", "g(x)"),
        "an `if` in a comprehension": ("old = B.comprehension\ndef comprehension(self, n, kind):\n    ifs, n.generators[0].ifs = n.generators[0].ifs, []\n    try:\n        return old(self, n, kind)\n    finally:\n        n.generators[0].ifs = ifs\nB.comprehension = comprehension", "return sum(1 for y in [x] if g(y))", "g(y)"),
        "a statement": ("old = B.run\nB.run = lambda self, body: old(self, [s for s in body if not isinstance(s, ast.Expr)])", "g(x)\n    return x", "g(x)"),
        "a target": ("old = B.unpack\nB.unpack = lambda self, t, v: old(self, t, v) if not isinstance(t, ast.Subscript) else None", "xs = [1, 2]\n    xs[g(x)], y = 5, 6\n    return x", "xs[g(x)]"),
        "a value of a dict": ("old = B.x_Dict\nB.x_Dict = lambda self, n: old(self, ast.copy_location(ast.Dict(n.keys[:1], n.values[:1]), n))", "return {'a': x, 'b': g(x)}['a']", "'b'"),
        "a value of a module": ("old = B.x_Tuple\nB.x_Tuple = lambda self, n: old(self, ast.copy_location(ast.Tuple(n.elts[:1], ast.Load()), n))", "return K[0]", "7"),
        "a default": ("old = B.x_Tuple\nB.x_Tuple = lambda self, n: old(self, ast.copy_location(ast.Tuple(n.elts[:1], ast.Load()), n))", "return d()", "8"),
    }
    made = "import ast, json, sys\nsys.path.insert(0, %r)\nfrom holdsup import _frontend, _lower\nB = _lower.Body\n%s\nprint(json.dumps([r['reason'] for r in _frontend.translate(sys.argv[1], [sys.argv[2]])['module']['refusals']]))"
    out = {}
    for name, (plant, body, text) in plants.items():
        code = f"K = (1, 7)\ndef g(x):\n    return x\ndef h(x, j=2):\n    return x\ndef d(p=(1, 8)):\n    return p[0]\ndef f(x):\n    {body}\n"
        write(root, {"a.py": code, "a_proof.py": proof("result >= 0", "may_raise=lambda x: True,")})
        got = [subprocess.run([sys.executable, "-c", made % (str(HOME / "frontends/python"), p), root, os.path.join(root, "a_proof.py")], capture_output=True, text=True) for p in ("", plant)]
        fine, planted = (json.loads(p.stdout) if p.stdout else p.stderr for p in got)
        out[name] = fine == [] and planted[:1] == [f"holdsup didn't read `{text}`, which is a bug in holdsup, please report it"] or (fine, planted)
    return all(v is True for v in out.values()), out


def only_what_is_used(root):
    """Copies of a function that nothing uses in the end can take more memory than all the rest, so holdsup doesn't get them."""
    write(root, {"a.py": "def g(x):\n    return x + 1\ndef h(x):\n    return x + 2\ndef f(x):\n    return g(x) + len(open('a').read())\n", "a_proof.py": proof("result >= 0") + proof("result >= 0", before="from a import h").replace("contract(f", "contract(h").split("\n", 1)[1]})
    p = subprocess.run([sys.executable, "-I", str(HOME / "frontends/python/holdsup/_frontend.py"), root, os.path.join(root, "a_proof.py")], capture_output=True, text=True)
    got = [f["name"] for f in json.loads(p.stdout)["module"]["functions"]] if p.stdout else p.stderr
    return p.returncode == 0 and len(got) == 2 and "a.py#h" in got[0] and "h$ensures" in got[1], got


def scopes(root):
    """Which names belong to a function, in Python's own library, as Python itself sees it."""
    import ast
    import symtable
    import warnings

    warnings.simplefilter("ignore")
    sys.path.insert(0, str(HOME / "frontends/python"))
    from holdsup._lower import own_names

    wrong, count = [], 0
    for file in sorted(Path(os.__file__).parent.glob("*.py")) + sorted(Path(os.__file__).parent.glob("[acejux]*/*.py")):
        try:
            text = file.read_bytes()
            tree, top = ast.parse(text), symtable.symtable(text, str(file), "exec")
        except (SyntaxError, ValueError):
            continue
        tables, todo = {}, [top]
        while todo:
            t = todo.pop()
            todo += t.get_children()
            if t.get_type() == "function" and t.get_name() not in ("listcomp", "genexpr", "setcomp", "dictcomp"):
                # The loop variables of a comprehension count from Python 3.12 on, and `__class__` is not written anywhere.
                tables.setdefault((t.get_name(), t.get_lineno()), []).append(t)
        for n in ast.walk(tree):
            if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef, ast.Lambda)):
                line = min([n.lineno, *(d.lineno for d in getattr(n, "decorator_list", []))])
                found = next((v for k, v in tables.items() if k[0] == getattr(n, "name", "lambda") and k[1] in (line, n.lineno)), [])
                if len(found) != 1:
                    continue
                count += 1
                loops = {x.id for c in ast.walk(n) if isinstance(c, ast.comprehension) for x in ast.walk(c.target) if isinstance(x, ast.Name)}
                theirs = {s.get_name() for s in found[0].get_symbols() if s.is_local() and (s.is_assigned() or s.is_parameter() or s.is_imported() or s.is_namespace())}
                declared = {x for c in ast.walk(n) if isinstance(c, (ast.Global, ast.Nonlocal)) for x in c.names}
                if {re.sub(r"^_[^_].*?__", "__", x) for x in theirs} - loops - declared != {re.sub(r"^_[^_].*?__", "__", x) for x in own_names(n)} - loops - declared:
                    wrong.append((str(file), n.lineno, sorted(theirs ^ own_names(n))))
    return not wrong and count > 5000, (count, len(wrong), wrong[:5])


CHECKS = [left_out, unread, same_name, pointed_elsewhere, skipped, said_in_tests, changed_at_the_start, two_of_one_name, a_project_in_a_project, run_again, another_computer, loaded_by_the_tests, misused, nothing_left, scopes, seen, one_contract, only_what_is_used, nothing_dropped, kept, large_projects, project_root, later, old_code, not_collected, checked_anywhere, script_as_engine, git_of_the_project, filled_in_later, too_deep, newer_syntax, another_way, import_hooks, files_of_the_tests, assumed, optimized, optimized_tests, rules_of_unread, rules_with_gaps, text_of_helpers, weaker_helper, sources, hidden_tests]


def main():
    with tempfile.TemporaryDirectory(prefix="holdsup-projects-") as d:
        # Wherever this runs, what is above has no part in it.
        write(d, {"pyproject.toml": ""})
        tempfile.tempdir = d
        bad = run()
    print(f"{bad} wrong" if bad else "all as expected")
    sys.exit(bool(bad))


def run():
    bad = 0
    for name, (want, files) in PROJECTS.items():
        if sys.argv[1:] and not name.startswith(tuple(sys.argv[1:])):
            continue
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as root:
            write(root, {"pyproject.toml": "", **files})
            p = subprocess.run([HOLDSUP, "check", "--json"], cwd=root, capture_output=True, text=True)
        try:
            j = json.loads(p.stdout)
        except ValueError:
            j = {"results": [], "errors": [p.stderr]}
        rules = [r for r in j["results"] if r["rule"] == "rule"]
        verdicts = {r["verdict"] for r in rules}
        if want == NOT_PROVEN and verdicts <= {"UNKNOWN", "BOUNDED"}:
            want = " ".join(verdicts)
        if want == "errors":
            good = j["errors"] and "PROVEN" not in verdicts
        else:
            # "Behaved differently" means that only luck stood between this and a wrong proof.
            good = not j["errors"] and verdicts == set(want.split()) and not any("behaved differently" in (r.get("reason") or "") for r in rules)
        bad += not good
        print("ok  " if good else "FAIL", name, "" if good else f": wanted {want}, got {verdicts} {j['errors']} {[r.get('reason') for r in rules]}")
    for check in CHECKS:
        if sys.argv[1:] and check.__name__ not in sys.argv[1:]:
            continue
        with tempfile.TemporaryDirectory(prefix="holdsup-project-") as root:
            good, got = check(root)
        bad += not good
        print("ok  " if good else "FAIL", check.__name__, "" if good else f": {got}")
    return bad


main()
