"""Translates Python functions to VIR (docs/VIR.md). Whatever it can't translate exactly, it refuses.

Annotations are not used, because Python does not enforce them. A function is translated once for every combination of
argument types that it is called with, starting from the ranges in the contract, and the types of everything else follow.

A place where the types make Python raise a TypeError is translated to a failure. A place that is not supported becomes a
`gap`, which only matters if some allowed input gets there.
"""

import ast
import builtins
import itertools
import keyword
import math
import os
import re
import string
import struct
from collections import Counter, namedtuple
from copy import copy

from . import _texts
from ._project import COMPREHENSIONS, FUNCTIONS, Module, Refuse, defaults_of
from ._types import ANY, BOOL, EMPTY, FLOAT, INT, NONE, PARTS, TEXT_SIZE, UNBOUND, absent, fields, has, join, key, loose, show, vir

EXACT = 2**53
# The largest index is one less.
HUGE = 2**63
NUMBERS = ("bool", "int", "float")

# A translated expression: VIR code `e` of type `t`. `items` are the parts of a list or tuple that was written out.
Val = namedtuple("Val", "e t items", defaults=(None,))
Entry = namedtuple("Entry", "name result names stops seen")
# A variable that holds an iterator: all its values, the VIR variable that counts how many were taken, and if they are groups.
Iterator = namedtuple("Iterator", "xs taken groups")
# A dict or a set that is made of constants, and is only read. A set has no values.
Table = namedtuple("Table", "keys values")
# What `x.name` and `(…)(name=…)` need to know about a class.
Shape = namedtuple("Shape", "kind cls names defaults module")


class Given(ast.expr):
    """A value that has been worked out, in a place where the translator expects code."""

    def __init__(self, v=None, node=None):
        super().__init__()
        self.v = v
        if node is not None:
            ast.copy_location(self, node)


class Text(ast.stmt):
    """A part of a message, which `how` makes a text of. Only what that runs matters."""

    _fields = ("value",)

    def __init__(self, value=None, how=None):
        super().__init__()
        self.value, self.how = value, how


YES, NO, UNIT = {"bool": True}, {"bool": False}, {"unit": True}
JUNK_FAIL = {"unwrap": {"none": "unit"}}


def op(name, *args):
    return {"op": name, "args": list(args)}


def negate(e):
    return NO if e == YES else YES if e == NO else op("bool.not", e)


def both(a, b):
    return b if a == YES else a if b == YES else {"and": [a, b]}


def choose(c, a, b):
    return a if c == YES else b if c == NO else {"cond": [c, a, b]}


def integer(i):
    if i.bit_length() > 10_000:
        raise Refuse(None, "a number this large is not supported")
    return Val({"int": str(i)}, (INT,))


def number(x):
    return Val({"f64": "0x" + struct.pack(">d", x).hex()}, (FLOAT,))


def boolean(e):
    return Val(e, (BOOL,))


def characters(s):
    """A text that is written out, as one that could be any."""
    if len(s) > TEXT_SIZE:
        return gap(f"a text with more than {TEXT_SIZE} characters is not supported here")
    return Val(_texts.written(s), (ANY,))


NOTHING = Val(UNIT, (NONE,))


def fails():
    """An expression that always raises."""
    return Val(JUNK_FAIL, ())


def gap(why, t=()):
    """What holdsup can't tell. `t` is its type, if at least that is known."""
    return Val({"gap": why, "type": vir(t) if t else "unit"}, t)


def literal(v):
    """The value of an integer that is written out."""
    return int(v.e["int"]) if "int" in v.e else None


def simple(e):
    """Whether an expression can be repeated: a constant, a variable or a part of one. `payload` made sure that it is there."""
    while True:
        if e.keys() & {"var", "int", "f64", "bool", "unit"} or e == {"record": []}:
            return True
        e = e["unwrap"] if "unwrap" in e else e["of"] if "as" in e or "field" in e else {}
        if not e:
            return False


def small(v):
    i = literal(v)
    return i is not None and abs(i) <= EXACT


def ends(body):
    """Whether control can't run past the end of `body`."""
    return any(
        any(k in s for k in ("return", "fail", "gap", "break", "continue"))
        or "if" in s and ends(s["then"]) and ends(s["else"])
        or "while" in s and s["while"] == YES and not leaves(s["body"])
        for s in body
    )


def leaves(body):
    return any("break" in s or "if" in s and (leaves(s["then"]) or leaves(s["else"])) for s in body)


def outside_parts(n):
    """The parts of a node that Python works out where it stands. The rest of a function or a comprehension has a scope of its own."""
    if isinstance(n, COMPREHENSIONS):
        return [n.generators[0].iter]
    if isinstance(n, ast.ClassDef):
        return [*n.decorator_list, *n.bases, *n.keywords]
    if isinstance(n, (*FUNCTIONS, ast.Lambda)):
        a = n.args
        rest = [] if isinstance(n, ast.Lambda) else [*n.decorator_list, *(p.annotation for p in (*a.posonlyargs, *a.args, a.vararg, *a.kwonlyargs, a.kwarg) if p), n.returns]
        return [x for x in (*a.defaults, *a.kw_defaults, *rest) if x]
    return ast.iter_child_nodes(n)


def never_read(roots, seen):
    """The first part of a function that the translator didn't look at, or `None`. What it drops could be what fails or never ends.

    Not asked about, because these are no expressions that run:
    - annotations: Python doesn't work them out for a variable, and `annotation` looks at those of a function inside this one
    - what is inside another function or a lambda: that is looked at when it is translated itself, or else nothing calls it
    - operators such as `+`, and the names of arguments and attributes: Python's tree has no node of its own for them
    """
    for n in roots:
        if isinstance(n, (ast.expr, ast.stmt, ast.pattern)) and n not in seen:
            return n
        if isinstance(n, ast.AnnAssign):
            parts = [n.target, n.value]
        elif isinstance(n, (*FUNCTIONS, ast.Lambda)):
            parts = [*n.args.defaults, *n.args.kw_defaults, *getattr(n, "decorator_list", [])]
        else:
            parts = ast.iter_child_nodes(n)
        found = never_read(filter(None, parts), seen)
        if found:
            return found
    return None


def walk_scope(roots):
    """The nodes that belong to one scope, without what is inside its functions, lambdas, comprehensions and classes."""
    for n in roots:
        yield n
        yield from walk_scope(outside_parts(n))


def stores(roots):
    """How often each name is given a value in a scope."""

    def assigned(n):
        """What `:=` in a comprehension gives a value to belongs to the function around it."""
        if isinstance(n, ast.NamedExpr):
            yield n.target.id
        for c in outside_parts(n) if isinstance(n, (*FUNCTIONS, ast.Lambda)) else ast.iter_child_nodes(n):
            yield from assigned(c)

    found = Counter()
    for n in walk_scope(roots):
        if isinstance(n, ast.Name) and isinstance(n.ctx, (ast.Store, ast.Del)):
            found[n.id] += 1
        if isinstance(n, (ast.MatchAs, ast.MatchStar, ast.ExceptHandler, ast.ClassDef, *FUNCTIONS)) and n.name:
            found[n.name] += 1
        if isinstance(n, ast.MatchMapping) and n.rest:
            found[n.rest] += 1
        if isinstance(n, (ast.Import, ast.ImportFrom)):
            found.update(a.asname or a.name.split(".")[0] for a in n.names)
        if isinstance(n, COMPREHENSIONS):
            found.update(assigned(n))
    return found


UNSUPPORTED = {
    ast.Yield: "generators are not supported",
    ast.YieldFrom: "generators are not supported",
    ast.Await: "async code is not supported",
    ast.AsyncFor: "async code is not supported",
    ast.AsyncWith: "async code is not supported",
    ast.Global: "`global` is not supported, because the result would depend on earlier calls",
    ast.Nonlocal: "`nonlocal` is not supported",
    ast.AsyncFunctionDef: "async code is not supported",
    ast.ClassDef: "a class inside a function is not supported",
    ast.Import: "`import` inside a function is not supported",
    ast.ImportFrom: "`import` inside a function is not supported",
    ast.Delete: "`del` is not supported",
    ast.Try: "`try` is not supported yet",
    ast.With: "`with` is not supported",
    ast.Starred: "`*` in a list or a call is not supported yet",
}
if hasattr(ast, "TryStar"):
    UNSUPPORTED[ast.TryStar] = UNSUPPORTED[ast.Try]

NAMES = {
    ast.NamedExpr: "`:=` is only supported as the first thing that the condition of an `if` or a `while` works out",
    ast.GeneratorExp: "a generator can only be used directly inside `sum`, `any`, `all`, `min`, `max`, `list`, `sorted` or `next`",
    ast.SetComp: "sets are not supported",
    ast.DictComp: "a dict with keys that are worked out is not supported",
    ast.Slice: "a slice is only supported on a text, a list or a tuple",
}
# The operators, as they are written.
SIGNS = {"Add": "+", "Sub": "-", "Mult": "*", "Div": "/", "FloorDiv": "//", "Mod": "%", "Pow": "**", "LShift": "<<", "RShift": ">>", "BitAnd": "&", "BitOr": "|", "BitXor": "^", "MatMult": "@"}
SIGNS |= {"USub": "-", "UAdd": "+", "Invert": "~", "Lt": "<", "LtE": "<=", "Gt": ">", "GtE": ">=", "Eq": "==", "NotEq": "!="}
# The functions of `operator` that are an operator with one or two operands.
OPERATORS = {"add": "Add", "sub": "Sub", "mul": "Mult", "truediv": "Div", "floordiv": "FloorDiv", "mod": "Mod", "pow": "Pow", "and_": "BitAnd", "or_": "BitOr", "xor": "BitXor", "lshift": "LShift", "rshift": "RShift"}
OPERATORS |= {"lt": "Lt", "le": "LtE", "eq": "Eq", "ne": "NotEq", "gt": "Gt", "ge": "GtE", "neg": "USub", "pos": "UAdd", "not_": "Not", "inv": "Invert", "invert": "Invert"}
# How Python makes a text of a value.
TEXT = ("__str__", "__repr__", "__format__")
# Methods of a text that give another one, or raise. With `format`, they can run code of the project for their arguments.
TEXTS = ("format", "join", "upper", "lower", "strip", "title", "capitalize", "replace", "ljust", "rjust", "center", "zfill")
# The methods of a text that are translated, and how many arguments each can have.
METHODS = {n: (0, 0) for n in ("upper", "lower", "casefold", "swapcase", "capitalize", "title", "isdigit", "isdecimal", "isnumeric", "isalpha", "isalnum", "isspace", "isupper", "islower", "isascii")}
METHODS |= {n: (0, 1) for n in ("strip", "lstrip", "rstrip")} | {n: (1, 3) for n in ("startswith", "endswith", "find", "rfind", "index", "rindex", "count")}
METHODS |= {n: (0, 2) for n in ("split", "rsplit")} | {n: (1, 1) for n in ("partition", "rpartition", "removeprefix", "removesuffix", "zfill")} | {n: (1, 2) for n in ("ljust", "rjust", "center")} | {"replace": (2, 2)}
# Those that look letters up in a table, which differs between the versions of Python. Only ASCII is the same in all of them.
BY_TABLE = {"upper", "lower", "casefold", "swapcase", "capitalize", "title", "isdigit", "isdecimal", "isnumeric", "isalpha", "isalnum", "isupper", "islower"}
# What the functions in `_texts.py` give, if it isn't a text.
GIVES = {n: (BOOL,) for n in ("stands", "is", "starts", "ends", "among", "before", "every", "ascii", "cased")} | {n: (INT,) for n in ("find", "last", "times", "count")}
GIVES |= {n: (("list", (ANY,)),) for n in ("split", "words", "characters")} | {"number": (NONE, INT)}
# What stands behind the `:` in `{x:05d}`: a character to fill with, and where to, the sign, `#`, `0`, the width, `,` or `_`, the digits after the dot, and the kind.
SPEC = re.compile(r"(?:(.)?([<>=^]))?([-+ ])?(#)?(0)?(\d+)?([,_])?(?:\.(\d+))?([a-zA-Z%])?", re.S | re.A)
# The methods that change a list.
CHANGES = ("append", "extend", "reverse", "sort", "clear", "pop", "insert")
# The functions of `math` that can round.
ROUNDED = {"acos", "acosh", "asin", "asinh", "atan", "atan2", "atanh", "cbrt", "cos", "cosh", "degrees", "dist", "erf", "erfc", "exp", "exp2", "expm1", "gamma", "hypot", "lgamma", "log", "log10", "log1p", "log2", "pow", "radians", "sin", "sinh", "tan", "tanh"}


class Lowerer:
    def __init__(self, project):
        self.project = project
        self.functions = []
        self.refusals = []
        self.names = set()
        # The translated functions that may never end.
        self.endless = set()
        self.done = {}
        self.active = []
        self.count = 0
        self.made = {}
        # What the functions and tables are whose names are in types.
        self.things = {}
        self.named = {}
        here = os.path.dirname(os.path.abspath(__file__))
        self.prelude = Module("holdsup._prelude", os.path.join(here, "_prelude.py"), "(built in to Python)")

    def fresh(self, name):
        self.count += 1
        return f"{name}${self.count}"

    def add(self, function):
        def check(e, left):
            if not left:
                raise RecursionError
            for x in e.values() if isinstance(e, dict) else e:
                if isinstance(x, (dict, list)):
                    check(x, left - 1)

        # The core reads JSON with at most 2000 levels, of which the file itself takes a few.
        check(function, 1900)
        self.functions.append(function)

    def unique(self, name):
        n, out = 1, name
        while out in self.names:
            n += 1
            out = f"{name}~{n}"
        self.names.add(out)
        return out

    def thing(self, kind, label, k, what):
        """The atom for one function or table. `k` says which one it is."""
        if (kind, k) not in self.named:
            n, out = 1, label
            while out in self.things:
                n += 1
                out = f"{label}~{n}"
            self.named[kind, k] = out
            self.things[out] = what
        return kind, self.named[kind, k], ()

    def text_function(self, what, by):
        """The name of a function from `_texts.py`."""
        k = ("text", what, by)
        if k not in self.made:
            call = lambda what, by, *args: {"call": self.text_function(what, by), "args": list(args)}
            params, result, body = _texts.function(what, by, call)
            self.made[k] = self.unique(f"{self.prelude.shown}#{what}")
            self.add({"name": self.made[k], "file": self.prelude.shown, "line": 1, "params": params, "result": result, "body": body})
        return self.made[k]

    def refuse(self, name, error, node, module):
        where = error.module or module
        self.refusals.append({"function": name, "file": where.shown, "line": getattr(error.node or node, "lineno", 1), "reason": error.reason})

    def function(self, module, fn, args, guarded=frozenset(), label=None):
        """Translates a function for these argument types. Parameters that are left out use their defaults."""
        # Another proof file can have another class with the same name.
        proof = self.project.proof if any(has(t, "record", "named") for t in args.values()) else None
        k = (fn, tuple(args.items()), guarded, proof)
        if k not in self.done:
            # Comparing lists of lists calls the same helper again, on simpler types.
            me = k if module is self.prelude else fn
            if me in self.active:
                raise Refuse(fn, "recursion is not supported yet", module)
            self.active.append(me)
            outer, self.project.used = self.project.used, {}
            try:
                body = Body(self, module, fn, guarded)
                statements = body.whole(args)
                name = self.unique(f"{module.shown}#{label or fn.name}@{fn.lineno}")
                made = {"name": name, "file": module.shown, "line": fn.lineno, "params": [[n, vir(t)] for n, t in args.items()], "result": vir(body.result.t, marked=True), "body": statements}
                if module is not self.prelude and module is not self.project.proof and (text := self.project.reads(module, fn)):
                    made["reads"] = text
                self.add(made)
                if body.endless:
                    self.endless.add(name)
                self.done[k] = Entry(name, body.result.t, self.project.used, body.stops, body.seen)
            except Refuse as e:
                e.module = e.module or module
                self.done[k] = e
            except RecursionError:
                self.done[k] = Refuse(fn, "this function is nested too deeply", module)
            except Exception as e:
                self.done[k] = Refuse(fn, bug(e), module)
            finally:
                self.active.pop()
                self.project.used = outer
        entry = self.done[k]
        if isinstance(entry, Refuse):
            raise entry
        self.project.used.update(entry.names)
        return entry

    def rule(self, name, module, fn, inputs, result):
        """A rule such as `lambda result, price: result <= price`. Returns whether it could be read."""
        before = dict(self.project.used)
        params = ([["result$", vir(result)]] if result is not None else []) + [[f"in${n}", vir(t)] for n, t in inputs.items()]
        try:
            known = {n: Val({"var": f"in${n}"}, t) for n, t in inputs.items()}
            if result is not None:
                known["result"] = Val({"var": "result$"}, result)
            wrapper = ast.copy_location(ast.FunctionDef(name="rule", args=fn.args, body=[], decorator_list=[]), fn)
            body = Body(self, module, wrapper)
            body.check_scope([fn.body])
            statements = body.rule(fn, known)
            self.project.changes.check(self.project.used.values(), fn)
            self.add({"name": name, "file": module.shown, "line": fn.lineno, "params": params, "result": "bool", "body": statements})
            return True
        except Exception as e:
            self.project.used = before
            self.refuse(name, e if isinstance(e, Refuse) else Refuse(fn, "this rule is nested too deeply" if isinstance(e, RecursionError) else bug(e)), fn, module)
            return False

    def makes(self, t):
        """Whether a value of this type can hold a lambda or a function that was made inside another one."""
        return any(a[0] == "function" and hasattr(self.things[a[1]][1][-1], "free") or any(self.makes(f) for f in parts_of(a)) for a in t)

    def constant(self, module, node, use):
        """The value of an expression at module level."""
        if ("constant", node) in self.active:
            raise Refuse(use, "this constant is defined in terms of itself")
        self.active.append(("constant", node))
        try:
            body = Body(self, module, ast.copy_location(ast.FunctionDef(name="constant", args=None, body=[], decorator_list=[]), node))
            body.check_scope([node])
            if isinstance(node, (ast.Dict, ast.Set)) or body.frozen(node):
                name = self.project.only_read(module, node, use)
                v = body.table(node, f"{module.shown}#{name}")
                body.all_read([node])
                if any(self.makes(x.t) for x in self.things[v.t[0][1]].values or ()):
                    raise Refuse(use, "a dict that holds a function made in the same place is not supported")
                return v
            v = body.expr(node)
            body.all_read([node])
            if isinstance(node, ast.List) and v.t and not has(v.t[0][1], "list", "record", "table", "function"):
                self.project.only_read(module, node, use)
                return v
        except Refuse as e:
            e.module = e.module or module
            raise
        finally:
            self.active.pop()
        if has(v.t, "list", "record", "table"):
            raise Refuse(use, "this uses a shared object, which could change between calls")
        # The runner can't compare a function that is made anew every time.
        if not isinstance(node, ast.Lambda) and self.makes(v.t):
            raise Refuse(use, "a constant that holds a function made in the same place is not supported")
        return v


class Cell:
    """A VIR variable that holds a local. A name gets a new one at every assignment that always runs."""

    def __init__(self, name, guarded):
        self.name = name
        self.t = ()
        # Every value it is given is a new list, that nothing else refers to.
        self.fresh = True
        self.mutated = guarded
        # The function that called this one changes it, maybe after this one has returned.
        self.guarded = guarded
        # It may be read before it has a value.
        self.unbound = False
        # It gets its value outside of loops and conditions.
        self.straight = False

    def full(self):
        return join(self.t, (UNBOUND,)) if self.unbound else self.t


class Body:
    def __init__(self, lowerer, module, fn, guarded=frozenset()):
        self.lw = lowerer
        self.project = lowerer.project
        self.module = module
        self.fn = fn
        self.guarded = guarded
        self.cells = {}
        self.locals = set()
        # How often each of them is given a value.
        self.stored = Counter()
        # Whether a `StopIteration` may come out of this function.
        self.stops = False
        # Whether this function may never end. Only `while` can do that: every `for` goes over something that has an end.
        self.endless = False
        # How often `settle` has started again.
        self.turn = 0
        self.result = Cell("result", False)
        self.reset()

    def saw(self, *nodes):
        """Notes that the translator has looked at these. A call is looked at together with what is called."""
        for n in nodes:
            self.seen.add(n)
            if isinstance(n, ast.Call):
                self.seen.add(n.func)

    def skip(self, *nodes):
        """Notes that Python never gets to these, or that this place is refused."""
        self.seen.update(x for n in nodes for x in ast.walk(n))

    def all_read(self, roots):
        n = never_read(roots, self.seen)
        if n:
            raise Refuse(n, f"holdsup didn't read `{' '.join(ast.unparse(n).split())}`, which is a bug in holdsup, please report it")

    def reset(self):
        self.changed = False
        self.env = {}
        self.bound = set()
        # Names of functions inside this one (`FunctionDef`), of methods (`Attribute`) and of iterators (`Iterator`).
        self.special = dict(getattr(self.fn, "inner", {}))
        self.out = []
        self.depth = 0
        self.loops = []
        self.iterating = []
        self.returning = False
        # The parts of the code that this has looked at, in the last round.
        self.seen = set()

    # Whole functions

    def check_scope(self, roots):
        for n in walk_scope(roots):
            for kind, why in UNSUPPORTED.items():
                if isinstance(n, kind) and not (kind is ast.Starred and isinstance(n.ctx, ast.Store)):
                    raise Refuse(n, why)
        # What is made of a part of a function was looked at with all of it.
        if found := None if hasattr(self.fn, "free") else mixed_up(roots, own_names(self.fn) if self.fn.args else set()):
            raise Refuse(found[1], f"Python 3.12 and later can take the loop variable `{found[0]}` for the other `{found[0]}` that is used here, which is a bug in Python. Give one of them another name")
        self.stored = stores(roots)
        for n in walk_scope(roots):
            given = [x for x in ast.walk(n) if isinstance(x, ast.NamedExpr)] if isinstance(n, COMPREHENSIONS) else []
            # Such a name belongs to the function around it. If nothing else there uses it, the comprehension can have it for itself.
            first = [first_named(c)[0] for g in n.generators for c in g.ifs] if given else []
            for x in given:
                name, inside = x.target.id, {id(y) for y in ast.walk(n)}
                if not any(x is y for y in first):
                    raise Refuse(n, NAMES[ast.NamedExpr])
                if name in self.locals or any(name == getattr(y, "id", None) and id(y) not in inside for r in roots for y in ast.walk(r)):
                    raise Refuse(n, f"`{name}` gets its value in a comprehension, and is used outside of it as well")
                self.stored.pop(name, None)
        self.locals.update(self.stored)

    def whole(self, args):
        fn = self.fn
        if isinstance(fn, ast.AsyncFunctionDef):
            raise Refuse(fn, "async functions are not supported")
        if fn.decorator_list:
            raise Refuse(fn.decorator_list[0], "a decorator can change what the function does, so decorated functions are not supported")
        a = fn.args
        self.locals.update(p.arg for p in (*a.posonlyargs, *a.args, *a.kwonlyargs))
        self.check_scope(fn.body)
        generic(fn, fn)
        if a.vararg or a.kwarg:
            raise Refuse(fn, "`*args` and `**kwargs` are not supported")
        if fn in self.project.owners and private(fn):
            raise Refuse(fn, "a name that starts with `__` is another one inside a class, which is not supported")
        defaults = defaults_of(a)
        params = [p.arg for p in (*a.posonlyargs, *a.args, *a.kwonlyargs)]
        self.stored.update(params)
        self.locals.update(params, getattr(fn, "inner", {}))

        def once():
            for n in params:
                if n in args:
                    v = Val({"var": n}, args[n])
                elif n in defaults:
                    v = self.lw.constant(self.module, defaults[n], fn)
                    if not hasattr(fn, "free"):
                        self.project.default(self.module, self.project.owners.get(fn, fn.name), n, defaults[n])
                else:
                    raise Refuse(fn, f"there is no value for the parameter `{n}`")
                self.assign(n, v, ("param", n), fresh=False, guarded=n in self.guarded)
            self.run(fn.body)
            if not ends(self.out):
                self.give(NOTHING)

        out = self.settle(once)
        self.all_read(fn.body)
        return out

    def settle(self, once):
        """Repeats the translation until the types of all variables are known."""
        for self.turn in range(30):
            self.reset()
            self.line = self.fn.lineno
            once()
            if not self.changed:
                hoisted = [c for (kind, _), c in self.cells.items() if kind == "hoisted"]
                first = [{"let": c.name, "type": vir(c.full()), "value": self.junk(c.full()), "line": self.fn.lineno} for c in hoisted]
                return first + self.out
        raise Refuse(self.fn, "the types in this function could not be worked out")

    def rule(self, fn, known):
        a = fn.args
        if a.vararg or defaults_of(a):
            raise Refuse(fn, "a rule can't have `*` or default parameters")

        def once():
            for p in (*a.posonlyargs, *a.args, *a.kwonlyargs):
                self.locals.add(p.arg)
                self.assign(p.arg, known[p.arg], ("param", p.arg), fresh=False)
            self.emit({"return": self.truth(self.view(fn.body))})

        out = self.settle(once)
        self.all_read([fn.body])
        return out

    def junk(self, t):
        """Any value of the type. Only an unbound variable's is ever looked at."""
        if not t:
            return UNIT
        if len(t) > 1:
            return self.inject(self.junk((t[0],)), t[0], t)
        a = t[0]
        if a in EMPTY:
            return UNIT
        if a[0] in NUMBERS:
            return {"bool": NO, "int": integer(0).e, "float": number(0.0).e}[a[0]]
        if a[0] == "str":
            return _texts.written("") if a == ANY else {"variant": a[1][0], "value": UNIT, "type": vir(t)}
        if a[0] == "list":
            return {"array": [], **vir(t)["array"]}
        # What is left has parts.
        return {"record": [[n, self.junk(f)] for n, f in fields(a)]}

    # Values

    def share(self, v, use):
        """Uses a value more than once without working it out more than once."""
        if simple(v.e):
            return use(v)
        name = self.lw.fresh("tmp")
        out = use(Val({"var": name}, v.t))
        return Val({"let_in": name, "value": v.e, "in": out.e}, out.t)

    def shares(self, vals, use):
        """Works several values out in order, and then uses them."""
        if not vals:
            return use([])
        return self.share(vals[0], lambda a: self.shares(vals[1:], lambda rest: use([a, *rest])))

    def test(self, v, a):
        if len(v.t) == 1:
            return YES
        e = absent(v.t)
        if e:
            there = {"is_some": v.e}
            return negate(there) if a == e else there
        return {"is": key(a), "of": v.e}

    def payload(self, v, a):
        if len(v.t) == 1:
            return v
        e = absent(v.t)
        if e:
            return Val(UNIT if a == e else {"unwrap": v.e}, (a,))
        return Val({"as": key(a), "of": v.e}, (a,))

    def inject(self, e, a, t):
        """A value of atom `a` as a value of the wider type `t`."""
        if len(t) == 1:
            return e
        gone = absent(t)
        if gone:
            other = next(x for x in t if x != gone)
            if a != gone:
                return {"some": e}
            nothing = {"none": vir((other,))}
            return nothing if e == UNIT else {"let_in": self.lw.fresh("tmp"), "value": e, "in": nothing}
        return {"variant": key(a), "value": e, "type": vir(t)}

    def pick(self, options, t=None):
        """The first option whose condition holds, as one value. The conditions cover everything."""
        t = join(*(v.t for _, v in options)) if t is None else t
        e = self.coerce(options[-1][1], t)
        for c, v in reversed(options[:-1]):
            e = choose(c, self.coerce(v, t), e)
        return Val(e, t)

    def each(self, v, use):
        """Handles every kind of value that `v` can be separately. `use` may use its argument more than once."""
        if not v.t:
            return v
        if v.items is not None:
            # Every part is worked out, also the parts that end up unused.
            again = self.tupled if v.t[0][0] == "tuple" else self.listed
            return self.shares(list(v.items), lambda parts: use(again(parts)))
        if len(v.t) == 1:
            return self.share(v, use)
        return self.share(v, lambda x: self.pick([(self.test(x, a), use(self.payload(x, a))) for a in x.t]))

    def pairs(self, a, b, use):
        return self.shares([a, b], lambda v: self.each(v[0], lambda x: self.each(v[1], lambda y: use(x, y))) if v[0].t and v[1].t else fails())

    def coerce(self, v, t):
        """The VIR expression for `v` as a value of the type `t`, which includes its own."""
        if v.t == t:
            return v.e
        if not v.t:
            if v.e == JUNK_FAIL:
                return {"unwrap": {"none": vir(t)}}
            if "gap" in v.e:
                return {**v.e, "type": vir(t)}
            return {"let_in": self.lw.fresh("tmp"), "value": v.e, "in": {"unwrap": {"none": vir(t)}}}
        if len(v.t) > 1:
            return self.share(v, lambda x: self.pick([(self.test(x, a), self.payload(x, a)) for a in x.t], t)).e
        a = v.t[0]
        b = next(b for b in t if key(b) == key(a))
        return self.inject(self.widen(v, a, b), b, t)

    def widen(self, v, a, b):
        if a == b:
            return v.e
        if a[0] == "str":
            return self.coerce(self.by_name(v, characters if b == ANY else lambda n: Val({"variant": n, "value": UNIT, "type": vir((b,))}, (b,))), (b,))
        if a[0] == "list":
            if v.items is not None:
                return self.array(v.items, b[1])
            return self.built_in("widen", v, Val(self.junk((b,)), (b,))).e
        if v.items is not None:
            return {"record": [[n, self.coerce(x, t)] for (n, t), x in zip(fields(b), v.items)]}
        parts = zip(fields(a), fields(b))
        return self.share(v, lambda x: Val({"record": [[n, self.coerce(Val({"field": n, "of": x.e}, s), t)] for (n, s), (_, t) in parts]}, (b,))).e

    def array(self, items, t):
        return {"array": [self.coerce(x, t) for x in items], "elem": vir(t), "max": max(vir((("list", t),))["array"]["max"], len(items))}

    def listed(self, items):
        t = join(*(x.t for x in items))
        return Val(self.array(items, t), (("list", t),), tuple(items))

    def tupled(self, items):
        return Val({"record": [[str(i), x.e] for i, x in enumerate(items)]}, (("tuple", tuple(x.t for x in items)),), tuple(items))

    def field(self, v, a, name):
        return Val({"field": name, "of": v.e}, dict(fields(a))[name])

    def plain(self, v):
        """A named tuple as the tuple that it also is."""
        return self.tupled([self.field(v, v.t[0], n) for n, _ in fields(v.t[0])]) if v.t[0][0] == "named" else v

    def elements(self, v):
        """The items of a tuple."""
        return list(v.items) if v.items is not None else [self.field(v, v.t[0], n) for n, _ in fields(v.t[0])]

    # Variables

    def cell(self, k, name, guarded=False):
        if k not in self.cells:
            self.cells[k] = Cell(self.lw.fresh(name), guarded)
            self.changed = True
        return self.cells[k]

    def grow(self, cell, t):
        wider = join(cell.t, t)
        if wider != cell.t:
            if self.turn > 7:
                # A text that gets longer in a loop is no longer one of a few.
                wider = loose(wider)
            # `t = t + t` in a loop would never come to an end, and each turn takes twice as much memory.
            if room(wider, 300) < 0:
                raise Refuse(self.fn, f"the type of `{cell.name.split('$')[0]}` is too large, or grows in a loop")
            cell.t = wider
            self.changed = True

    def flag(self, cell, name, value):
        if getattr(cell, name) != value:
            setattr(cell, name, value)
            self.changed = True

    def assign(self, name, v, node, fresh, guarded=False):
        straight = self.depth == 0
        cell = self.cell(("straight", node), name, guarded) if straight else self.env.get(name) or self.cell(("hoisted", name), name)
        cell.straight = straight
        self.grow(cell, v.t)
        if not fresh:
            self.flag(cell, "fresh", False)
        e = self.coerce(v, cell.full())
        self.emit({"let": cell.name, "type": vir(cell.full()), "value": e} if straight else {"set": cell.name, "value": e})
        self.env[name] = cell
        self.bound.add(name)

    def shared(self, cell):
        """Whether a second name for this value could see it change."""
        return cell.mutated and (cell.guarded or not self.returning)

    def load(self, name, node, view=False):
        if name in self.special:
            if isinstance(self.special[name], ast.FunctionDef):
                return self.closure(self.special[name], node)
            raise Refuse(node, f"`{name}` is a method or an iterator, and can only be called or looped over")
        if name not in self.env:
            self.env[name] = self.cell(("hoisted", name), name)
        cell = self.env[name]
        if self.shared(cell) and not view:
            raise Refuse(node, f"`{name}` is a list that this function changes, so a second name for it is not supported")
        if name not in self.bound:
            if name in getattr(self.fn, "outside", ()):
                raise Refuse(node, f"`{name}` may not have a value here, or still the one from an earlier turn")
            self.flag(cell, "unbound", True)
        v = Val({"var": cell.name}, cell.full())
        return self.each(v, lambda x: fails() if x.t == (UNBOUND,) else x) if cell.unbound else v

    def view(self, node):
        """The value of something that is only looked at here, so that no second reference to it remains."""
        if isinstance(node, ast.Name) and node.id in self.locals:
            self.saw(node)
            return self.load(node.id, node, view=True)
        return self.expr(node)

    def changing(self, node):
        """The variable behind a list that is about to be changed in place."""
        if not isinstance(node, ast.Name) or node.id not in self.locals:
            raise Refuse(node, "only a list in a local variable can be changed")
        self.saw(node)
        name = node.id
        cell = self.env.get(name)
        if cell is None or name not in self.bound or cell.unbound:
            raise Refuse(node, f"`{name}` may not have a value here")
        self.flag(cell, "mutated", True)
        if len(cell.t) != 1 or cell.t[0][0] != "list":
            raise Refuse(node, f"changing a value of type `{show(cell.t)}` is not supported")
        if not cell.fresh:
            raise Refuse(node, f"`{name}` may be a list that other code can see, so changing it is not supported. Change a copy, as in `list({name})`")
        if cell in self.iterating:
            raise Refuse(node, f"changing `{name}` while looping over it is not supported")
        return cell

    # Statements

    def emit(self, s):
        s["line"] = self.line
        self.out.append(s)

    def run(self, body):
        for i, s in enumerate(body):
            self.line = s.lineno
            self.saw(s)
            handler = getattr(self, "s_" + type(s).__name__, None)
            if handler is None:
                raise Refuse(s, f"`{type(s).__name__}` is not supported yet")
            handler(s)
            # What follows can't run.
            if ends(self.out):
                self.skip(*body[i + 1 :])
                break

    def nested(self, make):
        outer, self.out = self.out, []
        line = self.line
        self.depth += 1
        make()
        self.depth -= 1
        self.line = line
        inner, self.out = self.out, outer
        return inner

    def branch(self, cond, then, other):
        before = set(self.bound)
        a = self.nested(then)
        after, self.bound = self.bound, set(before)
        b = self.nested(other)
        if ends(b):
            self.bound = after
        elif not ends(a):
            self.bound &= after
        self.emit({"if": cond, "then": a, "else": b})

    def name(self, v, name="tmp"):
        """Gives a value a name of its own in VIR."""
        if v.e.keys() & {"int", "f64", "bool", "unit"}:
            return v
        name = self.lw.fresh(name)
        self.emit({"let": name, "type": vir(v.t), "value": v.e})
        return Val({"var": name}, v.t)

    def s_Pass(self, s):
        pass

    def s_Expr(self, s):
        c = s.value
        self.saw(c)
        if isinstance(c, ast.Constant):
            return
        func = c.func if isinstance(c, ast.Call) else None
        if isinstance(func, ast.Name) and isinstance(self.special.get(func.id), ast.Attribute):
            func = self.special[func.id]
        if isinstance(func, ast.Attribute) and isinstance(func.value, ast.Name) and func.value.id in self.locals:
            method, args = func.attr, c.args
            if self.taking(c):
                self.take(c)
                return
            # A class of the project can have methods with these names.
            if method in CHANGES and not has_atom(getattr(self.env.get(func.value.id), "t", ()), "record"):
                if c.keywords and method != "sort":
                    raise Refuse(c, f"`{method}` takes no named arguments")
                if len(args) != {"append": 1, "extend": 1, "insert": 2}.get(method, 0):
                    raise Refuse(c, f"`{method}` is called with the wrong number of arguments")
                cell = self.changing(func.value)
                me = Val({"var": cell.name}, cell.t)
                if method == "append":
                    self.push(cell, self.expr(args[0]))
                elif method == "insert":
                    i, v = self.name(self.index(self.expr(args[0]))), self.name(self.expr(args[1]))
                    large = {"or": [op("int.lt", i.e, integer(-(2**63)).e), op("int.le", integer(2**63).e, i.e)]}
                    if not small(i):
                        self.emit({"if": large, "then": [{"fail": "throw", "msg": "Python int too large to convert to C ssize_t", "line": self.line}], "else": []})
                    me = self.name(me)
                    before, after = self.built_in("part", me, NOTHING, i), self.built_in("part", me, i, NOTHING)
                    self.replace(cell, self.concat(self.concat(before, self.listed([v]), c), after, c))
                elif method == "extend":
                    self.replace(cell, self.concat(me, self.view(args[0]), c))
                elif method == "reverse":
                    self.replace(cell, self.built_in("backwards", me))
                elif method == "sort":
                    self.replace(cell, self.sort(me, c, busy=func.value.id))
                else:
                    self.replace(cell, self.listed([]))
                return
        self.emit({"eval": self.view(c).e})

    def taking(self, node):
        """Whether this is `xs.pop()`, where `xs` is a list."""
        f = node.func if isinstance(node, ast.Call) else None
        return isinstance(f, ast.Attribute) and f.attr == "pop" and isinstance(f.value, ast.Name) and f.value.id in self.locals and has_atom(getattr(self.env.get(f.value.id), "t", ()), "list")

    def take(self, node):
        """Does `xs.pop()`, and gives what it took."""
        at = self.expr(node.args[0]) if len(node.args) == 1 else integer(-1)
        if node.keywords or len(node.args) > 1 or literal(at) not in (0, -1):
            raise Refuse(node, "`pop` is only supported with the first or the last item, as in `xs.pop()` or `xs.pop(0)`")
        cell = self.changing(node.func.value)
        self.saw(node, node.func)
        me = self.name(Val({"var": cell.name}, cell.t))
        v = self.name(self.x_Subscript(ast.copy_location(ast.Subscript(Given(me, node), Given(at, node), ast.Load()), node)))
        self.replace(cell, self.built_in("part", me, *((integer(1), NOTHING) if literal(at) == 0 else (NOTHING, integer(-1)))))
        return v

    def lead(self, node):
        """The same expression, with the value of `xs.pop()` in it if that is what Python works out first."""
        if self.taking(node):
            return Given(self.take(node), node)
        part = {ast.BinOp: "left", ast.Compare: "left", ast.UnaryOp: "operand", ast.Subscript: "value"}.get(type(node))
        inner = part and getattr(node, part)
        new = inner and self.lead(inner)
        if new is inner:
            return node
        self.saw(node)
        return ast.copy_location(type(node)(**{f: getattr(node, f) for f in node._fields} | {part: new}), node)

    def push(self, cell, v):
        self.grow(cell, (("list", v.t),))
        self.emit({"push": cell.name, "value": self.coerce(v, cell.t[0][1])})

    def replace(self, cell, v):
        self.grow(cell, v.t)
        self.emit({"set": cell.name, "value": self.coerce(v, cell.t)})

    def s_Assign(self, s):
        if self.taking(s.value):
            v = self.take(s.value)
            for t in s.targets:
                self.unpack(t, v)
            return
        value = self.lead(s.value)
        if len(s.targets) == 1 and isinstance(s.targets[0], ast.Name):
            return self.define(s.targets[0], value)
        v = self.expr(value)
        if len(s.targets) > 1:
            v = self.name(v)
        for t in s.targets:
            self.unpack(t, v)

    def s_AnnAssign(self, s):
        if not isinstance(s.target, ast.Name):
            raise Refuse(s, "an annotation is only supported on a variable")
        self.saw(s.target)
        if s.value:
            self.define(s.target, s.value)

    def define(self, target, value):
        """`target = value`, where `target` is a name."""
        self.saw(target)
        groups = self.outside_name(value) == "itertools.groupby"
        # One that is chosen here is a value like any other.
        if isinstance(value, ast.Lambda) and not self.depth and self.stored[target.id] <= 1:
            self.saw(value)
            self.keep(target.id, value, self.inside(value))
        elif isinstance(value, ast.Attribute) and value.attr in CHANGES and isinstance(value.value, ast.Name) and has_atom(getattr(self.env.get(value.value.id), "t", ()), "list"):
            if self.stored[value.value.id] > 1:
                raise Refuse(value, f"a method kept in a variable is only supported if `{value.value.id}` gets a value once")
            self.changing(value.value)
            self.saw(value)
            self.keep(target.id, value, value)
        elif groups or self.is_iterator(value):
            # All values are worked out now, so nothing may be able to tell.
            if self.lazy(value) or any(self.env[x].mutated for x in names_used(value) if x in self.env):
                raise Refuse(value, "an iterator in a variable is only supported if it goes over a list that does not change")
            xs = self.name(self.groups(value) if groups else self.values(value), "all")
            taken = self.lw.fresh("taken")
            self.emit({"let": taken, "type": "int", "value": integer(0).e})
            self.keep(target.id, value, Iterator(xs, {"var": taken}, groups))
        else:
            self.assign(target.id, self.expr(value), id(target), self.is_fresh(value))

    def keep(self, name, node, what):
        """Gives a name to something that is not a value in VIR. It must be clear everywhere what the name stands for."""
        if self.depth or self.stored[name] > 1:
            raise Refuse(node, f"`{name}` is a function, a method or an iterator, so it must get its value once, outside of loops and conditions")
        self.special[name] = what

    def s_FunctionDef(self, s):
        a = s.args
        if s.decorator_list or getattr(s, "type_params", []):
            raise Refuse(s, "a decorator or a type parameter on a function inside a function is not supported")
        for x in [*(p.annotation for p in (*a.posonlyargs, *a.args, a.vararg, *a.kwonlyargs, a.kwarg) if p), s.returns]:
            self.annotation(x)
        self.keep(s.name, s, self.inside(s))

    def annotation(self, node):
        """Checks that an annotation can't raise. Up to Python 3.13, it is worked out every time that the `def` runs."""

        def plain(x):
            if isinstance(x, ast.Name) and x.id not in self.locals:
                kind, what = self.project.resolve(self.module, x.id, x)
                return kind == "class" or kind == "builtin" and isinstance(getattr(builtins, what), type)
            if isinstance(x, ast.Subscript):
                inner = x.slice.elts if isinstance(x.slice, ast.Tuple) else [x.slice]
                return self.is_builtin(x.value, ("list", "tuple", "dict", "set", "frozenset")) and all(isinstance(y, ast.Constant) or plain(y) for y in inner)
            if isinstance(x, ast.BinOp) and isinstance(x.op, ast.BitOr):
                nothing = [isinstance(y, ast.Constant) and y.value is None for y in (x.left, x.right)]
                return not all(nothing) and all(n or plain(y) for n, y in zip(nothing, (x.left, x.right)))
            return False

        future = any(isinstance(s, ast.ImportFrom) and s.module == "__future__" and "annotations" in [a.name for a in s.names] for s in self.module.tree.body)
        if not (node is None or future or isinstance(node, ast.Constant) or plain(node)):
            raise Refuse(node, "on a function inside a function, only annotations with built-in types and plain classes are supported")

    def is_builtin(self, node, names):
        return isinstance(node, ast.Name) and node.id in names and node.id not in self.locals and self.project.resolve(self.module, node.id, node)[0] == "builtin"

    def is_fresh(self, node):
        """Whether an expression that gives a list makes a new one, that nothing else refers to."""
        if isinstance(node, ast.IfExp):
            return self.is_fresh(node.body) and self.is_fresh(node.orelse)
        if isinstance(node, ast.Subscript):
            return isinstance(node.slice, ast.Slice)
        return isinstance(node, (ast.List, ast.ListComp, ast.BinOp)) or self.built_in_name(node) in ("list", "sorted")

    def unpack(self, target, v):
        self.saw(target)
        if isinstance(target, ast.Name):
            return self.assign(target.id, v, id(target), fresh=False)
        if isinstance(target, ast.Subscript):
            return self.store(target, self.name(v))
        if isinstance(target, ast.Attribute):
            raise Refuse(target, "changing an attribute is not supported")
        if not isinstance(target, (ast.Tuple, ast.List)):
            raise Refuse(target, "assigning to this is not supported")
        n = len(target.elts)
        if not v.t:
            self.emit({"eval": v.e})
            self.emit({"fail": "throw", "msg": "the value can't be taken apart"})
            self.skip(target)
            return
        if len(v.t) == 1 and v.t[0][0] == "named":
            v = self.plain(self.name(v))
        if len(v.t) == 1 and v.t[0][0] == "str":
            v = self.sequence(self.name(v), target)
        star = next((i for i, x in enumerate(target.elts) if isinstance(x, ast.Starred)), None)
        if len(v.t) != 1 or v.t[0][0] not in ("tuple", "list"):
            raise Refuse(target, f"taking a value of type `{show(v.t)}` apart is not supported")
        if v.t[0][0] == "tuple" and (len(v.t[0][1]) != n if star is None else len(v.t[0][1]) < n - 1):
            raise Refuse(target, f"{len(v.t[0][1])} values can't be given to {n} names")
        if v.t[0][0] == "tuple":
            # Everything on the right is worked out first, as in `a, b = b, a`.
            parts = [self.name(x) for x in self.elements(v if v.items is not None else self.name(v))]
            if star is not None:
                last = len(parts) - (n - 1 - star)
                parts[star:last] = [self.name(self.listed(parts[star:last]))]
        elif star is not None:
            v = self.name(v)
            self.emit({"if": op("int.le", integer(n - 1).e, {"len": v.e}), "then": [], "else": [{"fail": "throw", "msg": "not enough values", "line": self.line}]})
            after = n - 1 - star
            one = lambda e: self.name(Val({"index": e, "of": v.e}, v.t[0][1]))
            rest = self.name(self.built_in("part", v, integer(star), integer(-after) if after else NOTHING))
            parts = [*(one(integer(i).e) for i in range(star)), rest, *(one(op("int.sub", {"len": v.e}, integer(i).e)) for i in range(after, 0, -1))]
        else:
            v = self.name(v)
            self.emit({"if": op("int.eq", {"len": v.e}, integer(n).e), "then": [], "else": [{"fail": "throw", "msg": "the wrong number of values", "line": self.line}]})
            parts = [self.name(Val({"index": integer(i).e, "of": v.e}, v.t[0][1])) for i in range(n)]
        for t, x in zip(target.elts, parts):
            if isinstance(t, ast.Starred):
                self.saw(t)
                t = t.value
            self.unpack(t, x)

    def store(self, target, v):
        """`xs[i] = v`, where `v` has been worked out."""
        if isinstance(target.slice, ast.Slice):
            raise Refuse(target, "assigning to a slice is not supported")
        cell = self.changing(target.value)
        self.grow(cell, (("list", v.t),))
        i = self.at(self.name(self.index(self.expr(target.slice))), {"len": {"var": cell.name}})
        self.emit({"set_index": cell.name, "index": i, "value": self.coerce(v, cell.t[0][1])})

    def s_AugAssign(self, s):
        kind = type(s.op).__name__
        self.saw(s.target)
        if isinstance(s.target, ast.Name):
            old = self.load(s.target.id, s.target, view=True)
            if has_atom(old.t, "list"):
                if kind != "Add":
                    raise Refuse(s, "only `+=` is supported on a list")
                cell = self.changing(s.target)
                return self.replace(cell, self.concat(Val({"var": cell.name}, cell.t), self.view(s.value), s))
            return self.assign(s.target.id, self.arithmetic(kind, old, self.view(s.value), s), id(s.target), fresh=False)
        if not isinstance(s.target, ast.Subscript) or isinstance(s.target.slice, ast.Slice):
            raise Refuse(s, "changing this in place is not supported")
        cell = self.changing(s.target.value)
        i = self.name(self.index(self.expr(s.target.slice)))
        e = self.at(i, {"len": {"var": cell.name}})
        old = self.name(Val({"index": e, "of": {"var": cell.name}}, cell.t[0][1]))
        if has_atom(old.t, "list"):
            raise Refuse(s, "changing a list inside a list is not supported")
        v = self.arithmetic(kind, old, self.view(s.value), s)
        self.grow(cell, (("list", v.t),))
        self.emit({"set_index": cell.name, "index": e, "value": self.coerce(v, cell.t[0][1])})

    def s_If(self, s):
        cond = self.condition(self.named(s.test))
        # Python never runs the other part, so it can hold anything. This is how a parameter looks that nobody gives a value.
        if cond in (YES, NO):
            self.skip(*(s.orelse if cond == YES else s.body))
            return self.run(s.body if cond == YES else s.orelse)
        self.branch(cond, lambda: self.run(s.body), lambda: self.run(s.orelse))

    def loop(self, s, cond, start, steps):
        """Emits a loop. `cond` is translated inside, because the body can change the types it depends on."""
        broke = self.lw.fresh("broke") if s.orelse else None
        if broke:
            self.emit({"let": broke, "type": "bool", "value": NO})
        before = set(self.bound)
        self.loops.append(broke)
        self.depth += 1
        test = cond()
        self.depth -= 1
        body = self.nested(lambda: (start(), self.run(s.body)))
        self.loops.pop()
        self.bound = before
        self.emit({"while": test, "body": body, "step": [{**x, "line": self.line} for x in steps]})
        if broke:
            self.branch({"var": broke}, lambda: None, lambda: self.run(s.orelse))

    def named(self, test):
        """Does what `:=` does, if it is the first thing in this condition. Gives the condition without it."""
        k = (test, "named")
        if k not in self.lw.made:
            self.lw.made[k] = first_named(test)
        found, changed = self.lw.made[k]
        while found and test is not found:
            self.saw(test)
            test = test.values[0] if isinstance(test, ast.BoolOp) else test.operand if isinstance(test, ast.UnaryOp) else test.left
        if found:
            self.saw(found)
            self.run([ast.copy_location(ast.Assign([found.target], found.value), found)])
        return changed

    def s_While(self, s):
        self.endless |= self.module is not self.lw.prelude
        if first_named(s.test)[0]:
            # Every turn starts with it, also after `continue`.
            if s.orelse:
                raise Refuse(s, "`:=` in a loop with an `else` is not supported")
            k = (s, "named")
            if k not in self.lw.made:
                stop = ast.If(s.test, [ast.Pass()], [ast.Break()])
                self.lw.made[k] = ast.fix_missing_locations(ast.copy_location(ast.While(ast.Constant(True), [ast.copy_location(stop, s.test), *s.body], []), s))
            s = self.lw.made[k]
        self.loop(s, lambda: self.condition(s.test), lambda: None, [])

    def s_For(self, s):
        looked_at = len(self.iterating)
        cond, value, steps = self.begin(s.iter, s.target)()
        self.loop(s, lambda: cond, lambda: self.unpack(s.target, value()), steps)
        del self.iterating[looked_at:]

    def begin(self, node, target=None, last=False):
        """Works out what a loop goes over. What this returns then starts the loop, which is when Python looks at what it got.

        That gives the condition, how to make the next value, and the steps after each turn. `target` is what a `for` gives
        its values to. `last` says that nothing else has to be asked for a value after this one, so that it can't be in vain.
        """
        now = lambda made: lambda: made

        def counter(first):
            name = self.lw.fresh("k")
            self.emit({"let": name, "type": "int", "value": first})
            return {"var": name}

        def over(v, flipped=False, groups=False):
            xs = v if "var" in v.e else self.name(v, "all")
            i = counter(integer(0).e)
            at = op("int.sub", op("int.sub", {"len": xs.e}, integer(1).e), i) if flipped else i
            cond = op("int.lt", i, {"len": xs.e}) if xs.t else NO
            value = fails() if not xs.t else self.character(xs, at) if xs.t == (ANY,) else Val({"index": at, "of": xs.e}, xs.t[0][1])
            return cond, lambda: self.group(value, target) if groups else value, [ahead(i, integer(1).e)]

        ahead = lambda c, by: {"set": c["var"], "value": op("int.add", c, by)}
        self.saw(node)
        kept = self.special.get(node.id) if isinstance(node, ast.Name) and target else None
        if isinstance(kept, Iterator):
            xs, i, groups = kept

            def take():
                # At once, because a loop inside this one may go on with the same iterator.
                x = self.name(Val({"index": i, "of": xs.e}, xs.t[0][1]), "next")
                self.emit(ahead(i, integer(1).e))
                return self.group(x, target) if groups else x

            return now((op("int.lt", i, {"len": xs.e}) if xs.t else NO, take if xs.t else fails, []))
        called = self.built_in_name(node)
        if called == "iter" and len(node.args) == 1 and not node.keywords:
            return now(self.begin(node.args[0], target, last)())
        if called == "range":
            args = [self.name(v) for v in self.plain_args(node, 1, 3)]
            args = [self.name(self.index(v)) for v in args]
            first, stop, step = [integer(0), args[0], integer(1)] if len(args) == 1 else [*args, integer(1)][:3]
            by = literal(step)
            if by is None or by == 0:
                self.emit({"if": op("int.eq", step.e, integer(0).e), "then": [{"fail": "throw", "msg": "range() arg 3 must not be zero", "line": self.line}], "else": []})
            i = counter(first.e)
            up, down = op("int.lt", i, stop.e), op("int.lt", stop.e, i)
            cond = choose(op("int.lt", integer(0).e, step.e), up, down) if by is None else up if by > 0 else down
            return now((cond, lambda: Val(i, (INT,)), [ahead(i, step.e)]))
        if called == "enumerate":
            if not 1 <= len(node.args) <= 2 or len(node.args) + len(node.keywords) > 2 or any(w.arg != "start" for w in node.keywords):
                raise Refuse(node, "`enumerate` is called in a way that is not supported")
            inner = self.begin(node.args[0], last=last or target is not None)
            first = [self.name(self.expr(x)) for x in [*node.args[1:], *(w.value for w in node.keywords)]] or [integer(0)]
            i = counter(self.index(first[0]).e)
            cond, value, steps = inner()
            return now((cond, lambda: self.tupled([Val(i, (INT,)), value()]), [*steps, ahead(i, integer(1).e)]))
        if called in ("map", "filter"):
            return self.lazily(called, node, target or last)
        if called == "zip" and node.args and not node.keywords:
            all_ = [f() for f in [*(self.begin(a) for a in node.args[:-1]), self.begin(node.args[-1], last=last or target is not None)]]
            cond = all_[0][0]
            for c, _, _ in all_[1:]:
                cond = both(cond, c)
            return now((cond, lambda: self.tupled([value() for _, value, _ in all_]), [s for _, _, steps in all_ for s in steps]))
        # While a loop goes over a list, nothing may change it.
        watch = lambda x: self.iterating.extend(self.env[y] for y in names_used(x) if y in self.env)
        outside = self.outside_name(node)
        if outside in ("itertools.islice", "itertools.groupby"):
            groups = outside == "itertools.groupby"
            made = over(self.groups(node) if groups else self.first_items(node), groups=groups)
            watch(node)
            return now(made)
        flipped = called == "reversed" and len(node.args) == 1 and not node.keywords
        if flipped:
            node = node.args[0]
            self.saw(node)
        views = self.dict_view(node)
        v = views or (self.values(node) if flipped and self.built_in_name(node) == "range" else self.view(node))
        v = self.name(v, "all")
        if isinstance(node, ast.Name):
            watch(node)
        go = lambda: over(v if v.t == (ANY,) else self.sequence(v, node), flipped)
        return now(go()) if flipped else go

    def lazily(self, name, node, safe):
        """A loop over `map` or `filter`, which only work out a value when the loop gets there."""
        f, xs = self.passed(node)
        if not safe or name == "filter" and not isinstance(safe, ast.AST):
            raise Refuse(node, f"`{name}` is only supported here if nothing else decides when the loop ends")
        if isinstance(f, ast.Name) and f.id in self.locals and f.id not in self.special:
            # What it is now, also if the loop gives the name something else.
            f = Given(self.name(self.view(f)), f)
        inner = [self.begin(x) for x in xs]

        def go():
            parts = [g() for g in inner]
            cond = parts[0][0]
            for c, _, _ in parts[1:]:
                cond = both(cond, c)

            def value():
                vs = [Given(self.name(v(), "next"), node) for _, v, _ in parts]
                before, self.stops = self.stops, False
                call = self.applied(f, vs, name == "filter")
                if name == "map":
                    out = self.expr(call)
                else:
                    out = vs[0].v
                    self.emit({"if": self.condition(call), "then": [], "else": [{"continue": True, "line": self.line}]})
                self.quietly(node, before)
                return out

            return cond, value, [s for _, _, steps in parts for s in steps]

        return go

    def quietly(self, node, before):
        if self.stops:
            raise Refuse(node, "a `StopIteration` inside `map` or `filter` ends it without an error, which is not supported")
        self.stops = before

    def passed(self, node):
        """The function that `map` or `filter` gets, and what it goes over."""
        name = self.built_in_name(node)
        if node.keywords or len(node.args) < 2 or name == "filter" and len(node.args) != 2 or any(isinstance(x, ast.Starred) for x in node.args):
            raise Refuse(node, f"`{name}` is only supported with a function and {'one list' if name == 'filter' else 'lists'}")
        f, *xs = node.args
        self.saw(node, f)
        return f if isinstance(f, ast.Constant) and f.value is None and name == "filter" else self.callee(f), xs

    def maybe(self, f):
        """Whether this is a value and not a function that is known by its name, so that it can be `None`."""
        return isinstance(f, ast.Name) and f.id in self.locals and f.id not in self.special or isinstance(f, Given)

    def applied(self, f, xs, optional=True):
        """The code for `f(*xs)`, or for the one `x` itself if `f` is `None`, as it can be in `filter` and `key`, but not in `map`."""
        if isinstance(f, ast.Constant):
            return xs[0]
        call = ast.Call(f, xs, [])
        if self.maybe(f) and optional:
            call = ast.IfExp(ast.Compare(f, [ast.Is()], [ast.Constant(None)]), xs[0], call)
        return ast.fix_missing_locations(ast.copy_location(call, f))

    def is_iterator(self, node):
        """Whether this makes an iterator from other ones or from lists."""
        return self.built_in_name(node) in ("iter", "enumerate", "zip", "reversed") or self.outside_name(node) == "itertools.islice"

    def lazy(self, node):
        """Whether asking this iterator for a value runs code, which can raise or never end.

        Then its values must be worked out one by one, as in `begin`, or it must be certain that Python asks for all of them.
        """
        inside = self.is_iterator(node) or self.outside_name(node) == "itertools.groupby"
        return self.generator(node) is not None or inside and any(map(self.lazy, [*node.args, *(w.value for w in node.keywords)]))

    def groups(self, node):
        """The keys that `itertools.groupby` gives, as a list."""
        self.saw(node)
        nodes = self.bind(node, ["iterable", "key"], 2, ["iterable"])
        key = nodes.get("key", ast.Constant(None))
        maybe_none = isinstance(key, ast.Constant) or isinstance(key, ast.Name) and key.id in self.locals
        if self.lazy(nodes["iterable"]) or not maybe_none or self.expr(key).t != (NONE,):
            raise Refuse(node, "`groupby` is only supported on a list, and without a `key`")
        return self.built_in("starts", self.values(nodes["iterable"]))

    def group(self, key, target):
        """What a loop over `groupby` gets: a key and a group. The groups are not translated, so nothing may read them."""
        read = {x.id for x in ast.walk(self.fn) if isinstance(x, ast.Name) and isinstance(x.ctx, ast.Load)}
        read |= {x.target.id for x in ast.walk(self.fn) if isinstance(x, ast.AugAssign) and isinstance(x.target, ast.Name)}
        unread = lambda t: isinstance(t, ast.Name) and t.id not in read
        if unread(target):
            return NOTHING
        if isinstance(target, (ast.Tuple, ast.List)) and len(target.elts) == 2 and unread(target.elts[1]):
            return self.tupled([key, NOTHING])
        raise Refuse(target or self.fn, "only the keys of `groupby` are supported, and not the groups")

    def first_items(self, node):
        """`islice(xs, stop)` or `islice(xs, start, stop)`, as a list."""
        if node.keywords or not 2 <= len(node.args) <= 3 or self.lazy(node.args[0]):
            raise Refuse(node, "`islice` is only supported on a list or a range, and without a step")
        self.saw(node)

        def bound(x):
            if x.t == (NONE,):
                return x
            if x.t[0][0] not in ("int", "bool"):
                return fails()
            i = self.whole_number(x)
            return self.share(i, lambda i: self.pick([(both(op("int.le", integer(0).e, i.e), op("int.lt", i.e, integer(HUGE).e)), i), (YES, fails())]))

        def use(vs):
            low, high = [NOTHING, *vs[1:]][-2:]
            return self.built_in("part", self.sequence(vs[0], node), self.each(low, bound), self.each(high, bound))

        return self.shares([self.raw(node.args[0]), *map(self.expr, node.args[1:])], use)

    def sequence(self, v, node):
        """A value to loop over, as a list."""

        def one(x):
            a = x.t[0]
            if a[0] == "list":
                return x
            if a[0] in ("tuple", "named"):
                return self.listed(self.elements(x))
            if a[0] == "str":
                known = a[1] or ()
                return self.by_name(x, lambda s: self.written([*s])) if 0 < len(known) <= 16 and max(map(len, known)) <= 32 else self.texts("characters", self.any_text(x))
            if a[0] == "table" and self.lw.things[a[1]].values is not None:
                return self.listed(self.lw.things[a[1]].keys)
            return fails() if a == NONE or a[0] in NUMBERS else gap("the order of a set is not something to count on" if a[0] == "table" else f"looping over a value of type `{show(x.t)}` is not supported")

        return self.each(v, one)

    def s_Break(self, s):
        if self.loops[-1]:
            self.emit({"set": self.loops[-1], "value": YES})
        self.emit({"break": True})

    def s_Continue(self, s):
        self.emit({"continue": True})

    def s_Return(self, s):
        value = s.value if getattr(self.fn, "text", False) else self.lead(s.value) if s.value else None
        # Nothing here can change a list after this.
        self.returning = True
        if getattr(self.fn, "text", False) and s.value:
            self.speak(self.text(s.value), *TEXT)
            v = NOTHING
        else:
            v = self.expr(value) if value else NOTHING
        self.returning = False
        self.give(v)

    def give(self, v):
        self.grow(self.result, v.t)
        self.emit({"return": self.coerce(v, self.result.t) if self.result.t else {"let_in": self.lw.fresh("tmp"), "value": v.e, "in": UNIT}})

    def s_Raise(self, s):
        if s.exc is None:
            return self.emit({"fail": "throw", "msg": "there is nothing to raise again"})
        call = s.exc if isinstance(s.exc, ast.Call) else None
        kind = call.func if call else s.exc
        self.saw(s.exc, kind)
        self.exception(kind)
        self.message([*call.args, *(w.value for w in call.keywords)] if call else [])
        if isinstance(s.cause, ast.Call):
            self.saw(s.cause)
            self.exception(s.cause.func)
            self.message([*s.cause.args, *(w.value for w in s.cause.keywords)])
        elif s.cause:
            self.message([s.cause])
        text = ast.get_source_segment(self.module.source.decode("utf-8", "replace"), s.exc) or ""
        self.emit({"fail": "throw", "msg": printable(text)})

    def exception(self, node):
        """Checks that making this exception does nothing else."""
        module = self.module
        for _ in range(20):
            if not isinstance(node, ast.Name) or module is self.module and node.id in self.locals:
                break
            kind, what = self.project.resolve(module, node.id, node)
            if kind == "builtin" and isinstance(getattr(builtins, what), type) and issubclass(getattr(builtins, what), BaseException):
                self.stops |= issubclass(getattr(builtins, what), StopIteration)
                return
            if kind != "class":
                break
            module, c = what
            if c.decorator_list or c.keywords or len(c.bases) != 1 or not all(isinstance(x, ast.Pass) or isinstance(x, ast.Expr) and isinstance(x.value, ast.Constant) for x in c.body):
                break
            self.project.use(module, c.name, "class", [c.lineno, None])
            node = c.bases[0]
        raise Refuse(node, "only built-in exceptions, and plain classes that extend them, can be raised", module)

    def s_Assert(self, s):
        test = self.condition(s.test)
        said = self.nested(lambda: self.message([s.msg])) if s.msg else []
        if said:
            test = self.name(boolean(test), "test").e
            self.emit({"if": test, "then": [], "else": said})
        text = ast.get_source_segment(self.module.source.decode("utf-8", "replace"), s.test) or ""
        self.emit({"assert": test, "msg": printable(text)})

    # Messages. An error follows, whatever they say, so only one thing matters: code of the project that runs to make them.

    def message(self, nodes):
        """Works out the arguments of an exception, as far as that can run code of the project."""
        for n in nodes:
            before = self.state()
            try:
                self.text(n)
            except Refuse as e:
                self.back(before)
                self.emit({"gap": f"in an error message: {e.reason}"})
                self.skip(n)

    def state(self):
        return self.out, len(self.out), self.depth, set(self.bound), dict(self.project.used), set(self.seen)

    def back(self, state):
        """Forgets what was translated since then, because it can't be done that way."""
        self.out, length, self.depth, self.bound, self.project.used, self.seen = state
        del self.out[length:]

    def s_Text(self, s):
        self.speak(self.text(s.value), *s.how)

    def text(self, n):
        """Works out a part of a message. Gives its value, or `None` if it is a text, or a class, that nothing is known about."""
        is_text = lambda v: v is None or v.t and all(a[0] == "str" for a in v.t)
        self.saw(n)
        f = n.func if isinstance(n, ast.Call) else None
        name = self.built_in_name(n)
        if isinstance(n, ast.Constant):
            return self.expr(n) if type(n.value) in (bool, int, float, type(None)) or type(n.value) is str and printable(n.value) == n.value else None
        if isinstance(n, ast.JoinedStr):
            for x in n.values:
                self.text(x)
            return None
        if isinstance(n, ast.FormattedValue):
            v = self.text(n.value)
            parts = n.format_spec.values if n.format_spec else []
            self.saw(*([n.format_spec] if n.format_spec else []))
            for x in parts:
                self.text(x)
            how = {-1: "__format__", 115: "__str__"}.get(n.conversion, "__repr__")
            self.speak(v, how, spec="".join(x.value for x in parts) if all(isinstance(x, ast.Constant) for x in parts) else None)
            return None
        if name in ("str", "repr", "ascii", "type") and len(n.args) == 1 and not n.keywords:
            v = self.text(n.args[0])
            if name != "type":
                self.speak(v, "__str__" if name == "str" else "__repr__")
            return None
        if isinstance(n, ast.Attribute) and n.attr == "__class__":
            self.text(n.value)
            return None
        if isinstance(n, ast.Attribute) and n.attr in ("__name__", "__qualname__") and (self.built_in_name(n.value) == "type" or isinstance(n.value, ast.Attribute) and n.value.attr == "__class__"):
            return self.text(n.value)
        if isinstance(n, ast.BinOp) and isinstance(n.op, (ast.Add, ast.Mod, ast.Mult)):
            a, b = self.text(n.left), self.text(n.right)
            if not is_text(a) and not is_text(b):
                return self.value(self.arithmetic(type(n.op).__name__, a, b, n))
            # `%s` of a tuple takes its items, and `%(name)s` those of a dict.
            kind = b.t[0] if b and len(b.t) == 1 else NONE
            inside = self.elements(b) if kind[0] in ("tuple", "named") else [self.field(b, kind, n) for n, _ in fields(kind)] if kind[:2] == ("record", "dict") else []
            for x in [a, b, *inside]:
                self.speak(x, "__str__", "__repr__")
            return None
        if isinstance(f, ast.Attribute) and f.attr in TEXTS and not self.member(f):
            v = self.text(f.value)
            if is_text(v):
                given = [self.text(x) for x in (*n.args, *(w.value for w in n.keywords))]
                if f.attr == "format":
                    known = constant_of(v) if v else None
                    if not known or deep(known[0]):
                        raise Refuse(n, "`.format` is only supported on a text that is written out, and without names or indices after a dot or in brackets")
                    for x in given:
                        self.speak(x, *TEXT)
                return None
        before, problem = self.state(), None
        try:
            v = self.value(self.view(n))
            # What a text says doesn't matter here. If nobody knows it in advance, its parts are enough, and more of them can be told.
            if v and not self.unknown_text(v.t):
                return v
        except Refuse as e:
            problem = e
        self.back(before)
        before = self.state()
        try:
            self.saw(n)
            if self.parts(n, f):
                return None
        except Refuse:
            if problem:
                raise
        if problem:
            raise problem
        self.back(before)
        return self.value(self.view(n))

    def unknown_text(self, t):
        """Whether a value of this type is or has a text that nobody knows in advance."""
        return any(a == ANY or a[0] not in ("function", "table") and any(self.unknown_text(x) for x in parts_of(a)) for a in t)

    def parts(self, n, f):
        """Works out what a text is made of, but not the text. `False` if `n` has no parts that are known to be all of it."""
        if isinstance(n, (ast.ListComp, ast.GeneratorExp)):
            self.emit({"eval": self.comprehension(n, "text").e})
        elif isinstance(n, ast.IfExp):
            self.branch(self.condition(n.test), lambda: self.speak(self.text(n.body), *TEXT), lambda: self.speak(self.text(n.orelse), *TEXT))
        elif isinstance(n, (ast.Tuple, ast.List)):
            for x in n.elts:
                self.speak(self.text(x), "__str__", "__repr__")
        elif isinstance(f, ast.Name) and f.id not in self.locals:
            # A function that makes a text.
            kind, what = self.project.resolve(self.module, f.id, n)
            if kind != "function":
                return False
            self.emit({"eval": self.user_call(n, what[0], self.copy(what[1], "text")).e})
        else:
            return False
        return True

    def value(self, v):
        """Works a value out now, also if nothing uses it."""
        if v.t:
            return self.name(v)
        self.emit({"eval": v.e})
        return None

    def speak(self, v, *hows, spec=None):
        """Runs what Python runs to make a text of a value: `__str__`, `__repr__` or `__format__`, if the project has its own.

        Nothing of the project runs for numbers, `None`, texts, functions, classes and dicts of constants, and for lists, tuples,
        dicts, dataclasses and named tuples only what the values in them have. All of that ends.
        """
        for how in hows:
            if v and any(self.speaks(a, how) for a in v.t):
                self.emit({"eval": self.each(v, lambda x: self.spoken(x, how, spec)).e})

    def own(self, a, how):
        """The method of the project that makes the text of a value of this type, if there is one."""
        for name in ("__format__", "__str__", "__repr__")[("__format__", "__str__", "__repr__").index(how) :]:
            found = self.project.methods.get((a[1], name)) if a[0] in ("record", "named") else None
            if found:
                return name, *found
        return None

    def speaks(self, a, how):
        return bool(self.own(a, how)) or a[0] not in ("function", "table") and any(self.speaks(x, "__repr__") for t in parts_of(a) for x in t)

    def spoken(self, x, how, spec):
        a = x.t[0]
        found = self.own(a, how)
        if found:
            name, module, m = found
            if m.decorator_list:
                raise Refuse(self.fn, f"a decorator on `{name}` is not supported")
            if name == "__format__" and spec is None:
                raise Refuse(self.fn, "an own `__format__` is only supported with a format that is written out")
            given = [Given(x, self.fn), *([ast.Constant(spec)] if name == "__format__" else [])]
            call = ast.Call(ast.Name(name, ast.Load()), given, [])
            return self.user_call(ast.fix_missing_locations(ast.copy_location(call, self.fn)), module, self.copy(m, "text"))
        if not self.speaks(a, how):
            return NOTHING
        if a[0] == "list":
            if "speak" not in self.lw.made:
                loop = ast.For(ast.Name(".x", ast.Store()), ast.Name(".xs", ast.Load()), [Text(ast.Name(".x", ast.Load()), ["__repr__"])], [])
                made = ast.FunctionDef("texts", ast.arguments([], [ast.arg(".xs")], None, [], [], None, []), [loop], [], lineno=1, col_offset=0)
                self.lw.made["speak"] = ast.fix_missing_locations(made)
            return self.invoke(self.lw.prelude, self.lw.made["speak"], {".xs": x})
        parts = [self.each(self.field(x, a, n), lambda y: self.spoken(y, "__repr__", "")) for n, _ in fields(a)]
        return self.shares(parts, lambda _: NOTHING)

    def s_Match(self, s):
        subject = self.name(self.expr(s.subject), "subject")

        def cases(rest):
            if not rest:
                return
            c, later = rest[0], lambda: cases(rest[1:])
            self.saw(c.pattern)
            name = c.pattern.name if isinstance(c.pattern, ast.MatchAs) and c.pattern.pattern is None else None
            body = lambda: self.run(c.body)
            test = YES if name else self.pattern(c.pattern, subject)
            if name:
                self.assign(name, subject, id(c.pattern), fresh=False)
            # The guard only runs when the pattern fits, and may raise.
            if c.guard:
                test = both(test, self.condition(c.guard))
            if test == YES:
                body()
                self.skip(*rest[1:])
            else:
                self.branch(test, body, later)

        # In a block of its own, because a name can get a value here and still not be used.
        self.branch(YES, lambda: cases(s.cases), lambda: self.emit({"fail": "throw", "msg": ""}))

    def pattern(self, p, v):
        self.saw(p)
        if isinstance(p, ast.MatchValue):
            return self.equal(v, self.expr(p.value))
        if isinstance(p, ast.MatchSingleton):
            return self.identical(v, p.value)
        if isinstance(p, ast.MatchOr):
            e = NO
            for x in p.patterns:
                e = {"or": [e, self.pattern(x, v)]}
            return e
        if isinstance(p, ast.MatchAs) and p.pattern is None and p.name is None:
            return YES
        raise Refuse(p, "only `match` on plain values is supported")

    # Conditions

    def condition(self, node):
        """The truth of an expression, as a VIR boolean."""
        if isinstance(node, ast.BoolOp):
            self.saw(node)
            parts = []
            for i, x in enumerate(node.values):
                parts.append(self.condition(x))
                if parts[-1] == (NO if isinstance(node.op, ast.And) else YES):
                    self.skip(*node.values[i + 1 :])
                    break  # Python never gets to the others
            e = parts[-1]
            for p in reversed(parts[:-1]):
                e = {"and" if isinstance(node.op, ast.And) else "or": [p, e]}
            return e
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.Not):
            self.saw(node)
            return negate(self.condition(node.operand))
        return self.truth(self.view(node))

    def truth(self, v):
        def one(x):
            a = x.t[0]
            if a[0] == "bool":
                return x
            if a[0] == "int":
                return boolean(negate(op("int.eq", x.e, integer(0).e)))
            if a[0] == "float":
                return boolean(negate(op("f64.eq", x.e, number(0.0).e)))
            if a[0] == "str":
                return boolean(op("int.lt", integer(0).e, {"len": x.e}) if a == ANY else negate(self.is_text(x, "")))
            if a[0] == "list":
                return boolean(op("int.lt", integer(0).e, {"len": x.e}))
            if a[0] in ("tuple", "named") or a[:2] == ("record", "dict"):
                return boolean(YES if a[-1] else NO)
            if a[0] == "table":
                return boolean(YES if self.lw.things[a[1]].keys else NO)
            return boolean(NO if a == NONE else YES)

        out = self.each(v, one)
        return self.coerce(out, (BOOL,))

    # Expressions

    def expr(self, node):
        handler = getattr(self, "x_" + type(node).__name__, None)
        if handler is None:
            raise Refuse(node, NAMES.get(type(node), f"`{type(node).__name__}` is not supported yet"))
        self.saw(node)
        return handler(node)

    def x_Constant(self, n):
        v = n.value
        if v is None:
            return NOTHING
        if type(v) is bool:
            return boolean({"bool": v})
        if type(v) is int:
            return integer(v)
        if type(v) is float:
            return number(v)
        if type(v) is str:
            if printable(v) != v:
                return characters(v)
            return Val({"variant": v, "value": UNIT, "type": vir((("str", (v,)),))}, (("str", (v,)),))
        raise Refuse(n, f"a value of type `{type(v).__name__}` is not supported")

    def x_Name(self, n):
        if n.id in self.locals:
            return self.load(n.id, n)
        return self.thing(self.project.resolve(self.module, n.id, n), n)

    def thing(self, found, n):
        kind, what = found
        if kind == "constant":
            return self.lw.constant(*what, n)
        if kind == "outside" and what[0] == "math" and what[1] in ("inf", "nan", "pi", "e", "tau"):
            return number(getattr(math, what[1]))
        if kind in ("function", "class") or self.handler(found):
            label = f"{what[0].shown}#{what[1].name}" if kind in ("function", "class") else f"#{what}" if kind == "builtin" else "#" + ".".join(what)
            return Val({"record": []}, (self.lw.thing("function", label, what[1] if kind in ("function", "class") else what, found),))
        raise Refuse(n, unsupported(what) if kind == "outside" else f"`{ast.unparse(n)}` can't be used as a value here")

    def handler(self, found):
        """How to translate a call of a function that is not part of the project, or `None`."""
        kind, what = found
        if kind == "builtin":
            return getattr(self, "b_" + what, None)
        if kind == "outside" and what[0] == "math":
            return getattr(self, "m_" + str(what[1]), None)
        if kind == "outside" and what[0] == "bisect" and what[1] in ("bisect", "bisect_left", "bisect_right"):
            return lambda n: self.bisect(n, "bisect_left" if what[1] == "bisect_left" else "bisect_right")
        if kind == "outside" and what[0] == "operator" and what[1] in OPERATORS:
            return lambda n: self.operator(n, OPERATORS[what[1]])
        return None

    def operator(self, n, name):
        kind = getattr(ast, name)
        count = 1 if issubclass(kind, ast.unaryop) else 2
        if n.keywords or len(n.args) != count or any(isinstance(x, ast.Starred) for x in n.args):
            raise Refuse(n, f"`{ast.unparse(n.func)}` is called in a way that is not supported")
        if count == 1:
            e = ast.UnaryOp(kind(), n.args[0])
        else:
            e = ast.BinOp(n.args[0], kind(), n.args[1]) if issubclass(kind, ast.operator) else ast.Compare(n.args[0], [kind()], [n.args[1]])
        return self.expr(ast.copy_location(e, n))

    def x_Given(self, n):
        return n.v

    def x_Lambda(self, n):
        return self.closure(self.inside(n), n)

    def closure(self, fn, node, passing=False):
        """A function inside this one as a value. It takes along what its variables hold, so those must not change afterwards.

        With `passing`, it is only used until the call that gets it has ended.
        """
        for x in fn.free:
            cell = self.env.get(x)
            if x not in self.bound or cell.unbound:
                raise Refuse(node, f"`{x}` may not have a value here, or is a function that uses itself")
            if not passing and not (cell.straight and self.stored[x] <= 1 and not cell.mutated and x not in getattr(self.fn, "free", ())):
                raise Refuse(node, f"this function uses `{x}`, which can change later, so it can only be called here or passed on in a call")
        vals = [self.load(x, node, view=True) for x in fn.free]
        atom = self.lw.thing("function", f"{self.module.shown}#{fn.name}", fn, ("function", (self.module, fn)))
        return Val({"record": [[x, v.e] for x, v in zip(fn.free, vals)]}, ((*atom[:2], tuple((x, v.t) for x, v in zip(fn.free, vals))),))

    # Dicts and sets of constants

    def frozen(self, node):
        """Whether this is `frozenset(...)` of a set, a list or a tuple that is written out."""
        return self.built_in_name(node) == "frozenset" and len(node.args) == 1 and not node.keywords and isinstance(node.args[0], (ast.Set, ast.List, ast.Tuple))

    def table(self, node, label):
        dict_, items = isinstance(node, ast.Dict), node.args[0] if isinstance(node, ast.Call) else node
        keys, values = (items.keys, items.values) if dict_ else (items.elts, None)
        if None in keys or any(isinstance(x, ast.Starred) for x in keys) or len(keys) > 200:
            raise Refuse(node, "`*`, `**` and more than 200 items are not supported in a dict or a set")
        self.saw(node, items)
        found = {}
        for i, x in enumerate(keys):
            key_, value = self.expr(x), self.expr(values[i]) if dict_ else None
            known = [constant_of(key_)]
            if known == [None] or not fixed(key_.e) or value and (has(value.t, "list", "record", "table") or not value.t or not fixed(value.e)):
                raise Refuse(node, "a dict or a set is only supported if it is made of constants")
            # Python keeps the first of two equal keys, and the last value.
            old = found.get(known[0][0])
            found[known[0][0]] = (old[0] if old else key_, value)
        made = Table([a for a, _ in found.values()], [b for _, b in found.values()] if dict_ else None)
        # Made anew every time, because what the constants use belongs to whoever uses the table, and what they are can depend on the types here.
        return Val({"record": []}, (self.lw.thing("table", label, (node, repr(made)), made),))

    def look_up(self, a, v, use, missing):
        """What `use` makes of the item in a table for the key `v`, or `missing`."""
        table = self.lw.things[a[1]]
        by = {constant_of(x)[0]: i for i, x in enumerate(table.keys)}

        def one(x):
            t = x.t[0]
            strange = []
            for kinds, out in (PARTS, gap(f"a value of type `{show(x.t)}` as a key is not supported")), (("list",), fails()):
                e = self.holds(x, *kinds) if has(x.t, *kinds) else NO
                if e == YES:
                    return out
                strange.append((e, out))
            known = constant_of(x)
            if known:
                return use(by[known[0]]) if known[0] in by else missing
            if t[0] == "str" and t != ANY:
                return self.by_name(x, lambda s: use(by[s]) if s in by else missing)
            tests = [(self.equal(y, x), use(i)) for i, y in enumerate(table.keys)]
            return self.pick([*((c, u) for c, u in strange + tests if c != NO), (YES, missing)])

        return self.each(v, one)

    def holds(self, v, *kinds):
        """Whether a value is one of these kinds, or a tuple that holds one. Its type only says that it could."""

        def one(x):
            e = NO
            for y in self.elements(x) if x.t[0][0] == "tuple" else []:
                test = self.holds(y, *kinds) if has(y.t, *kinds) else NO
                e = test if e == NO or test == YES else e if e == YES or test == NO else {"or": [e, test]}
            return boolean(YES if x.t[0][0] in kinds else e)

        return self.coerce(self.each(v, one), (BOOL,))

    def dict_view(self, node):
        """What `d.items()`, `d.keys()` or `d.values()` goes through, as a list, if `d` is a dict of constants. And `str` of an integer, and `tuple`."""
        if self.built_in_name(node) == "tuple" and len(node.args) == 1 and not node.keywords:
            self.saw(node)
            return self.values(node.args[0])
        if self.built_in_name(node) == "str" and len(node.args) == 1 and not node.keywords:
            self.saw(node)
            v = self.view(node.args[0])
            return self.each(v, self.digits if v.t == (INT,) else self.text_of)
        f = node.func if isinstance(node, ast.Call) and not node.args and not node.keywords else None
        if not isinstance(f, ast.Attribute) or f.attr not in ("items", "keys", "values") or self.member(f):
            return None
        v = self.view(f.value)
        table = self.lw.things[v.t[0][1]] if len(v.t) == 1 and v.t[0][0] == "table" else None
        if not table or table.values is None:
            return None
        self.saw(node)
        return self.listed({"items": [self.tupled([a, b]) for a, b in zip(*table)], "keys": table.keys, "values": table.values}[f.attr])

    def digits(self, x):
        """The characters of an integer. Python may refuse to write more than 640 digits, and by default more than 4300."""
        limit = 10**640
        fits = both(op("int.lt", integer(-limit).e, x.e), op("int.lt", x.e, integer(limit).e))
        return self.pick([(YES if small(x) else fits, self.built_in("digits", x)), (YES, gap("the text of a number with more than 640 digits is not supported"))])

    def member(self, n):
        """What `module.name` refers to, or `None` if this is not that."""
        if not isinstance(n.value, ast.Name) or n.value.id in self.locals:
            return None
        kind, what = self.project.resolve(self.module, n.value.id, n)
        if kind in ("module", "outside module"):
            self.saw(n.value)
        if kind == "module":
            return self.project.member(what, n.attr, n)
        if kind == "outside module":
            return "outside", (what, n.attr)
        return None

    def enum(self, node):
        """The module and the class, if this names an `Enum` of the project."""
        if isinstance(node, ast.Name) and node.id not in self.locals:
            found = self.project.resolve(self.module, node.id, node)
        else:
            found = self.member(node) if isinstance(node, ast.Attribute) else None
        if found and found[0] == "class":
            module, c = found[1]
            return found[1] if c.bases and any(is_outside(self.project, module, c.bases[-1], ["enum"], x) for x in ("Enum", "IntEnum")) else None
        return None

    def x_Attribute(self, n):
        found = self.member(n)
        if found:
            return self.thing(found, n)
        if n.attr == "value" and isinstance(n.value, ast.Attribute) and (made := self.enum(n.value.value)):
            self.saw(n.value, n.value.value)
            return enum_value(self, *made, n.value.attr, n)
        if self.enum(n.value):
            raise Refuse(n, f"a member of an `Enum` is only supported with `.value`, as in `{ast.unparse(n)}.value`")

        def one(x):
            a = x.t[0]
            if a[0] in ("record", "named") and a[1] != "dict":
                if n.attr in dict(a[2]):
                    return self.field(x, a, n.attr)
                module, m = self.project.methods.get((a[1], n.attr), (None, None))
                if m and self.is_property(module, m):
                    return self.user_call(ast.copy_location(ast.Call(n, [Given(x, n)], []), n), module, self.copy(m, "property"))
            # Every object has some names of this kind, such as `__doc__`, and `None` has no others.
            return fails() if a == NONE and not n.attr.startswith("__") else gap(f"`.{n.attr}` on a value of type `{show(x.t)}` is not supported")

        return self.each(self.view(n.value), one)

    def copy(self, fn, use):
        """A function without its decorator, or one of which only matters that it ends, if `use` is "text"."""
        k = (fn, use)
        if k not in self.lw.made:
            made = self.lw.made[k] = copy(fn)
            made.decorator_list = []
            made.text = use == "text"
            if fn in self.project.owners:
                self.project.owners[made] = self.project.owners[fn]
        return self.lw.made[k]

    def x_Tuple(self, n):
        return self.tupled([self.expr(x) for x in n.elts])

    def x_List(self, n):
        return self.listed([self.expr(x) for x in n.elts])

    def x_Set(self, n):
        return self.table(n, f"{self.module.shown}#a set")

    def x_Dict(self, n):
        if n.keys and all(isinstance(k, (ast.Constant, ast.UnaryOp, ast.Tuple)) for k in n.keys) and not all(isinstance(k, ast.Constant) and type(k.value) is str for k in n.keys):
            return self.table(n, f"{self.module.shown}#a dict")
        self.saw(*filter(None, n.keys))
        names = [k.value if isinstance(k, ast.Constant) and type(k.value) is str else None for k in n.keys]
        if None in names or len(set(names)) != len(names) or any(k.isdigit() or printable(k) != k for k in names):
            raise Refuse(n, "only a dict with different, plain names as keys is supported")
        return self.build("dict", names, [self.expr(x) for x in n.values], sorted(names))

    def build(self, cls, names, vals, order, kind="record"):
        """A record from values that are worked out in the order given."""

        def use(vs):
            by = dict(zip(names, vs))
            return Val({"record": [[k, by[k].e] for k in order]}, ((kind, cls, tuple((k, by[k].t) for k in order)),))

        return self.shares(vals, use) if len(vals) > 1 else use(vals)

    def x_IfExp(self, n):
        cond = self.condition(n.test)
        if cond in (YES, NO):
            self.skip(n.orelse if cond == YES else n.body)
            return self.expr(n.body if cond == YES else n.orelse)
        return self.pick([(cond, self.expr(n.body)), (YES, self.expr(n.orelse))])

    def x_BoolOp(self, n):
        *rest, last = n.values
        v = self.expr(last)
        for x in reversed(rest):
            later = v

            def use(a):
                t = self.truth(a)
                return self.pick([(t, later), (YES, a)] if isinstance(n.op, ast.And) else [(t, a), (YES, later)])

            v = self.share(self.expr(x), use)
        return v

    def x_UnaryOp(self, n):
        if isinstance(n.op, ast.Not):
            return boolean(negate(self.condition(n.operand)))
        kind = type(n.op).__name__

        def one(x):
            a = x.t[0]
            if a == NONE:
                return fails()
            if a[0] not in NUMBERS or kind == "Invert" and a[0] != "int":
                return gap(f"`{SIGNS[kind]}` is not supported on a value of type `{show(x.t)}`")
            if a == FLOAT:
                if "f64" in x.e and kind == "USub":
                    return number(-struct.unpack(">d", bytes.fromhex(x.e["f64"][2:]))[0])
                return Val(op("f64.neg", x.e), x.t) if kind == "USub" else x
            i = self.whole_number(x)
            if kind == "UAdd":
                return i
            if literal(i) is not None:
                return integer(-literal(i) if kind == "USub" else ~literal(i))
            return Val(op("int.neg", i.e) if kind == "USub" else op("int.sub", integer(-1).e, i.e), (INT,))

        return self.each(self.expr(n.operand), one)

    def x_BinOp(self, n):
        return self.arithmetic(type(n.op).__name__, self.view(n.left), self.view(n.right), n)

    def arithmetic(self, kind, a, b, node):
        if kind == "Pow":
            return self.power(a, b, node)

        def one(x, y):
            x, y = self.plain(x), self.plain(y)
            s, t = x.t[0], y.t[0]
            if s[0] in NUMBERS and t[0] in NUMBERS:
                return self.numbers(kind, x, y)
            plain = (*NUMBERS, "none", "list", "tuple", "str")
            if NONE in (s, t) and s[0] in plain and t[0] in plain and not (s[0] == "str" and kind == "Mod"):
                return fails()
            if kind == "Add" and s[0] == t[0] == "str":
                return self.joined([x, y])
            if kind == "Mult" and "str" in (s[0], t[0]) and {s[0], t[0]} & {"int", "bool"}:
                return self.repeated(*((x, y) if s[0] == "str" else (y, x)))
            if "str" in (s[0], t[0]) and s[0] in plain and t[0] in plain and kind != "Mod":
                return fails()
            if kind == "Add" and s[0] == t[0] == "tuple":
                return self.tupled(self.elements(x) + self.elements(y))
            if kind == "Add" and s[0] == t[0] == "list":
                return self.concat(x, y, node)
            if kind == "Mult" and "list" in (s[0], t[0]):
                xs, i = (x, y) if s[0] == "list" else (y, x)
                if i.t[0] in (INT, BOOL):
                    n = self.whole_number(i)
                    return self.sized(n, self.built_in("repeat", xs, n))
            return gap(f"`{SIGNS[kind]}` is not supported between `{show(x.t)}` and `{show(y.t)}`")

        return self.pairs(a, b, one)

    def concat(self, a, b, node):
        def one(x, y):
            if y.t == (NONE,):
                return fails()
            if y.t[0][0] != "list":
                return gap(f"adding a value of type `{show(y.t)}` to a list is not supported")
            return self.built_in("concat", x, y)

        return self.pairs(a, b, one)

    def numbers(self, kind, a, b):
        """An operator on two numbers. Both can be used more than once."""
        simple = {"Add": "add", "Sub": "sub", "Mult": "mul"}
        if FLOAT in (a.t[0], b.t[0]):
            # Both conversions come first, because they can fail.
            x, y = self.to_float(a), self.to_float(b)
            if kind in simple:
                return Val(op(f"f64.{simple[kind]}", x.e, y.e), (FLOAT,))
            if kind not in ("Div", "FloorDiv", "Mod"):
                return fails()

            def divide(vs):
                x, y = vs
                fine = Val(op("f64.div", x.e, y.e), (FLOAT,)) if kind == "Div" else self.built_in("float_floordiv" if kind == "FloorDiv" else "float_mod", x, y)
                return self.pick([(op("f64.eq", y.e, number(0.0).e), fails()), (YES, fine)])

            return self.shares([x, y], divide)
        if kind in ("BitAnd", "BitOr", "BitXor") and a.t == b.t == (BOOL,):
            different = negate(op("bool.eq", a.e, b.e))
            return boolean({"BitAnd": {"and": [a.e, b.e]}, "BitOr": {"or": [a.e, b.e]}, "BitXor": different}[kind])
        a, b = self.whole_number(a), self.whole_number(b)
        i, j = literal(a), literal(b)
        if kind in simple:
            if i is not None and j is not None:
                return integer({"Add": i + j, "Sub": i - j, "Mult": i * j}[kind])
            return Val(op(f"int.{simple[kind]}", a.e, b.e), (INT,))
        if kind in ("FloorDiv", "Mod"):
            return Val(op("int.floordiv" if kind == "FloorDiv" else "int.floormod", a.e, b.e), (INT,))
        if kind == "Div":
            fits = YES
            for v in (a, b):
                if not small(v):
                    fits = both(fits, both(op("int.le", integer(-EXACT).e, v.e), op("int.le", v.e, integer(EXACT).e)))
            exact = Val(op("f64.div", self.nearest(a).e, self.nearest(b).e), (FLOAT,))
            return self.pick([(op("int.eq", b.e, integer(0).e), fails()), (fits, exact), (YES, gap("`/` on integers beyond 2^53 is not supported yet"))])
        if kind in ("LShift", "RShift"):
            if j is not None:
                if j < 0:
                    return fails()
                if j <= 64:
                    return Val(op("int.mul" if kind == "LShift" else "int.floordiv", a.e, integer(1 << j).e), (INT,))
            made = self.built_in("shifted_left" if kind == "LShift" else "shifted_right", a, b)
            gone = [(both(op("int.le", integer(-(2**64)).e, a.e), op("int.lt", a.e, integer(2**64).e)), Val(choose(op("int.lt", a.e, integer(0).e), integer(-1).e, integer(0).e), (INT,)))] if kind == "RShift" else []
            return self.pick([(op("int.lt", b.e, integer(0).e), fails()), (op("int.le", b.e, integer(64).e), made), *gone, (YES, gap(f"`{SIGNS[kind]}` by more than 64 is not supported"))])
        if kind in ("BitAnd", "BitOr", "BitXor"):
            if i is not None and j is not None:
                return integer(i & j if kind == "BitAnd" else i | j if kind == "BitOr" else i ^ j)
            # These hold for all integers, also for negative ones, which have endlessly many ones in front.
            #   a | b == a + b - (a & b)        a ^ b == a + b - 2 * (a & b)
            low = self.masked(a, j) if j is not None else self.masked(b, i) if i is not None else self.both_bits(a, b)
            if kind == "BitAnd":
                return low
            return Val(op("int.sub", op("int.add", a.e, b.e), low.e if kind == "BitOr" else op("int.mul", integer(2).e, low.e)), (INT,))
        return fails()

    def both_bits(self, a, b):
        within = lambda low, high: both(*(both(op("int.le", integer(low).e, x.e), op("int.lt", x.e, integer(high).e)) for x in (a, b)))
        # Few bits are much easier to reason about than many.
        return self.pick([(within(0, 2**16), self.built_in("bits_of_both", a, b)), (within(-(2**64), 2**64), self.built_in("more_bits_of_both", a, b)), (YES, gap("`&`, `|` and `^` are not supported beyond 64 bits"))])

    def masked(self, a, mask):
        """`a & mask`, where `mask` is written out."""
        if mask < 0:
            # Everything but the bits that are 0 in the mask.
            return Val(op("int.sub", a.e, self.masked(a, ~mask).e), (INT,))
        parts, low = [], 0
        while mask >> low:
            if not mask >> low & 1:
                low += 1
                continue
            high = low
            while mask >> high & 1:
                high += 1
            part = op("int.floormod", op("int.floordiv", a.e, integer(1 << low).e) if low else a.e, integer(1 << (high - low)).e)
            parts.append(op("int.mul", part, integer(1 << low).e) if low else part)
            low = high
        if len(parts) > 40:
            raise Refuse(None, "a mask with this many parts is not supported")
        e = parts[0] if parts else integer(0).e
        for p in parts[1:]:
            e = op("int.add", e, p)
        return Val(e, (INT,))

    def b_pow(self, n):
        a, b, *m = self.plain_args(n, 2, 3)
        if not m:
            return self.power(a, b, n)
        if (NONE in m[0].t) or literal(b) is None:
            raise Refuse(n, "`pow` with three arguments is only supported with a plain whole number as its power, and with integers")
        return self.shares([self.whole_number(a), self.whole_number(m[0])], lambda vs: self.arithmetic("Mod", self.power(vs[0], b, n), vs[1], n))

    def power(self, a, b, node):
        n = literal(b) if b.t == (INT,) else None
        if n is None or not 0 <= n <= 1000:
            raise Refuse(node, "`**` is only supported with a plain whole number as its power")

        def one(x):
            if x.t == (NONE,):
                return fails()
            if x.t[0][0] not in ("int", "bool"):
                return gap("`**` is only supported on integers. For others the last digits depend on the platform")
            i = self.whole_number(x)
            if literal(i) is not None:
                if literal(i).bit_length() * n > 10_000:
                    raise Refuse(node, "a number this large is not supported")
                return integer(literal(i) ** n)
            if n > 16:
                return gap("a power above 16 is not supported")
            e = integer(1).e if n == 0 else i.e
            for _ in range(n - 1):
                e = op("int.mul", e, i.e)
            return Val(e, (INT,))

        return self.each(a, one)

    def whole_number(self, v):
        """An `int` where Python asks for one. A `bool` is one too, and anything else is a TypeError."""

        def one(x):
            if x.t == (INT,):
                return x
            if x.t == (BOOL,):
                return integer(int(x.e["bool"])) if "bool" in x.e else Val({"cond": [x.e, integer(1).e, integer(0).e]}, (INT,))
            return fails()

        return self.each(v, one)

    def index(self, v):
        """The same, as something that VIR takes for an integer even if it always fails."""
        return Val(self.coerce(self.whole_number(v), (INT,)), (INT,))

    def nearest(self, v):
        return number(float(literal(v))) if small(v) else Val(op("int.to_f64", v.e), (FLOAT,))

    def to_float(self, v):
        """One number as a `float`. An integer that is too large raises an OverflowError."""
        return v if v.t == (FLOAT,) else self.nearest(self.whole_number(v))

    # Comparisons

    def x_Compare(self, n):
        def chain(left, i):
            right = n.comparators[i]
            kind = type(n.ops[i]).__name__
            if kind in ("Is", "IsNot"):
                if not isinstance(right, ast.Constant) or not (right.value is None or type(right.value) is bool):
                    raise Refuse(n, "`is` is only supported with `None`, `True` or `False`")
                e = self.identical(left, right.value)
                b = self.expr(right)
                return more(negate(e) if kind == "IsNot" else e, b, i)
            if kind in ("In", "NotIn") and i + 1 == len(n.ops):
                e = self.contains(left, right)
                return negate(e) if kind == "NotIn" else e
            return self.share(self.view(right), lambda b: boolean(more(self.compare(kind, left, b), b, i))).e

        def more(e, b, i):
            return e if i + 1 == len(n.ops) else {"and": [e, chain(b, i + 1)]}

        # Both sides are worked out before they are compared.
        return self.share(self.view(n.left), lambda a: boolean(chain(a, 0)))

    def compare(self, kind, a, b):
        if kind in ("Eq", "NotEq"):
            e = self.equal(a, b)
            return negate(e) if kind == "NotEq" else e
        if kind in ("In", "NotIn"):
            raise Refuse(self.fn, "`in` in the middle of a chain of comparisons is not supported")
        if kind in ("Gt", "GtE"):
            a, b, kind = b, a, {"Gt": "Lt", "GtE": "LtE"}[kind]
        return self.coerce(self.pairs(a, b, lambda x, y: self.less(kind == "LtE", x, y)), (BOOL,))

    def less(self, or_equal, x, y):
        x, y = self.plain(x), self.plain(y)
        s, t = x.t[0], y.t[0]
        if s[0] in NUMBERS and t[0] in NUMBERS:
            return boolean(self.numeric("le" if or_equal else "lt", x, y))
        if NONE in (s, t):
            return fails()
        if s[0] == t[0] == "str":
            found = self.worked_out([x, y], lambda a, b: a <= b if or_equal else a < b)
            if found:
                return found
            a, b = self.any_text(x), self.any_text(y)
            return boolean(negate(self.texts("before", b, a).e)) if or_equal else self.texts("before", a, b)
        if s[0] == t[0] == "tuple":
            # The first items that differ decide.
            pairs = list(zip(self.elements(x), self.elements(y)))
            n, m = len(s[1]), len(t[1])
            v = boolean({"bool": n < m or or_equal and n == m})
            for a, b in reversed(pairs):
                later = v
                v = self.shares([a, b], lambda ab: self.pick([(self.same(*ab), later), (YES, boolean(self.compare("LtE" if or_equal else "Lt", *ab)))]))
            return v
        return gap(f"`<`, `<=`, `>` and `>=` between `{show(x.t)}` and `{show(y.t)}` are not supported")

    def numeric(self, how, a, b):
        """`lt`, `le` or `eq` on two numbers. Python compares an int with a float exactly."""
        if a.t == b.t == (FLOAT,):
            return op(f"f64.{how}", a.e, b.e)
        if FLOAT not in (a.t[0], b.t[0]):
            return op(f"int.{how}", self.whole_number(a).e, self.whole_number(b).e)
        flipped = a.t == (FLOAT,)
        i, f = (self.whole_number(b), a) if flipped else (self.whole_number(a), b)

        def exact(i):
            if how == "eq":
                return choose(op("f64.is_whole", f.e), op("int.eq", i.e, op("f64.to_int", f.e)), NO)
            # i < f means i < ceil(f), i <= f means i <= floor(f), and the other way round.
            up = (how == "lt") != flipped
            edge = op("f64.to_int", op("f64.ceil" if up else "f64.floor", f.e))
            sides = (edge, i.e) if flipped else (i.e, edge)
            infinite = op("f64.lt", f.e, number(0.0).e) if flipped else op("f64.lt", number(0.0).e, f.e)
            return choose(op("f64.is_finite", f.e), op(f"int.{how}", *sides), infinite)

        def use(i):
            near = self.nearest(i).e
            quick = op(f"f64.{how}", *((f.e, near) if flipped else (near, f.e)))
            if small(i):
                return boolean(quick)
            fits = both(op("int.le", integer(-EXACT).e, i.e), op("int.le", i.e, integer(EXACT).e))
            return boolean(choose(fits, quick, exact(i)))

        return self.share(i, use).e

    def equal(self, a, b):
        """`a == b`."""

        def one(x, y):
            x, y = self.plain(x), self.plain(y)
            s, t = x.t[0], y.t[0]
            if s[0] in NUMBERS and t[0] in NUMBERS:
                return boolean(self.numeric("eq", x, y))
            if s[0] == t[0] == "function" or "table" in (s[0], t[0]) and {s[0], t[0]} <= {"table", "record"}:
                return gap(f"`==` between `{show(x.t)}` and `{show(y.t)}` is not supported")
            if key(s) != key(t):
                return boolean(NO)
            if s == NONE:
                return boolean(YES)
            if s[0] == "str":
                if s == t == ANY:
                    return boolean(both(op("int.eq", {"len": x.e}, {"len": y.e}), self.texts("stands", x, y, integer(0)).e))
                e = NO
                for n in sorted({*(s[1] or t[1])} & {*(t[1] or s[1])}):
                    test = both(self.is_text(x, n), self.is_text(y, n))
                    e = test if e == NO else {"or": [e, test]}
                return boolean(e)
            if s[0] == "list":
                return self.built_in("equal", x, y)
            pairs = [(self.field(x, s, n), self.field(y, t, n)) for n, _ in fields(s)] if s[0] == "record" else zip(self.elements(x), self.elements(y))
            e = YES
            for p, q in reversed(list(pairs)):
                e = both(self.same(p, q), e)
            return boolean(e)

        return self.coerce(self.pairs(a, b, one), (BOOL,))

    def same(self, a, b):
        """How containers compare their items: `a is b or a == b`. Only a NaN can tell the difference."""

        def use(vs):
            nans = [self.each(v, lambda x: boolean(op("f64.is_nan", x.e) if x.t == (FLOAT,) else NO)).e if has_atom(v.t, "float") else NO for v in vs]
            e = self.equal(*vs)
            return boolean(e if NO in nans else choose(both(*nans), {"gap": "comparing containers that hold NaN depends on which object the NaN is", "type": "bool"}, e))

        return self.shares([a, b], use).e if a.t and b.t else self.coerce(self.shares([a, b], lambda _: fails()), (BOOL,))

    def identical(self, v, constant):
        """`v is constant`, for `None`, `True` and `False`."""

        def one(x):
            if constant is None:
                return boolean(YES if x.t == (NONE,) else NO)
            return boolean(NO if x.t != (BOOL,) else x.e if constant else negate(x.e))

        return self.coerce(self.each(v, one), (BOOL,))

    def contains(self, v, node):
        """`v in node`, where `v` has been worked out."""
        if self.built_in_name(node) == "range":
            return self.in_range(v, node)

        def one(x):
            x = self.plain(x)
            a = x.t[0]
            if a[0] == "table":
                return self.look_up(a, v, lambda i: boolean(YES), boolean(NO))
            if a[0] == "list":
                return self.built_in("contains", x, v) if a[1] else boolean(NO)
            if a[0] == "tuple":
                e = NO
                for y in reversed(self.elements(x)):
                    test = self.same(y, v)
                    e = test if e == NO else {"or": [test, e]}
                return boolean(e)
            if a[:2] == ("record", "dict"):
                return boolean(self.key_in(v, a))
            if a[0] == "str":
                return self.each(v, lambda y: self.inside_text(y, x) if y.t[0][0] == "str" else fails())
            return fails() if a == NONE or a[0] in NUMBERS else gap(f"`in` is not supported on a value of type `{show(x.t)}`")

        if isinstance(node, ast.Set):
            self.saw(node)
            # A set looks for equal items too, but all of them must have a hash.
            items = [self.expr(x) for x in node.elts]
            if any(has(x.t, "list", *PARTS) for x in (v, *items)):
                raise Refuse(node, "a set is only supported with numbers, strings, `None` and tuples of those")
            return self.coerce(self.shares(items, lambda xs: one(self.tupled(xs)) if all(x.t for x in xs) else fails()), (BOOL,))
        return self.coerce(self.each((self.dict_view(node) if self.built_in_name(node) == "tuple" else None) or self.view(node), one), (BOOL,))

    def of_range(self, node, use):
        """`use(first, stop, step)` for a `range(...)` that nothing goes through. The step is a plain number."""
        self.saw(node)

        def parts(vs):
            first, stop, step = [integer(0), vs[0], integer(1)] if len(vs) == 1 else [*vs, integer(1)][:3]
            by = literal(step)
            if by is None:
                raise Refuse(node, "here, the step of a `range` has to be written out")
            return use(first, stop, by) if by else fails()

        return self.shares([self.index(v) for v in self.plain_args(node, 1, 3)], parts)

    def in_range(self, v, node):
        def one(first, stop, by):
            def test(x):
                if x.t == (FLOAT,):
                    return gap("whether a `float` is in a `range` is not supported")
                if x.t[0][0] not in ("int", "bool"):
                    # Python compares it with every number of the range, which can take forever.
                    return boolean(NO) if None not in (literal(first), literal(stop)) and abs(literal(stop) - literal(first)) < 10**6 else gap(f"whether a value of type `{show(x.t)}` is in a `range` that depends on the input is not supported")
                i = self.whole_number(x).e
                low, high = (op("int.le", first.e, i), op("int.lt", i, stop.e)) if by > 0 else (op("int.lt", stop.e, i), op("int.le", i, first.e))
                far = op("int.sub", i, first.e) if by > 0 else op("int.sub", first.e, i)
                return boolean(both(both(low, high), YES if abs(by) == 1 else op("int.eq", op("int.floormod", far, integer(abs(by)).e), integer(0).e)))

            return self.each(v, test)

        return self.coerce(self.of_range(node, one), (BOOL,))

    def length_of_range(self, node):
        def one(first, stop, by):
            far = op("int.sub", stop.e, first.e) if by > 0 else op("int.sub", first.e, stop.e)
            count = Val(op("int.floordiv", op("int.add", far, integer(abs(by) - 1).e), integer(abs(by)).e), (INT,))
            return self.share(count, lambda n: self.pick([(op("int.lt", n.e, integer(0).e), integer(0)), (op("int.lt", n.e, integer(2**63).e), n), (YES, fails())]))

        return self.of_range(node, one)

    # Texts. One of a few known ones is what Python itself says about them. Any other one is a list of its characters.

    def texts(self, what, *args, by=None):
        """Calls a function from `_texts.py`."""
        return Val({"call": self.lw.text_function(what, by), "args": [a.e for a in args]}, GIVES.get(what, (ANY,)))

    def written(self, v):
        """A value of Python that is known."""
        if isinstance(v, (list, tuple)):
            return (self.listed if isinstance(v, list) else self.tupled)([self.written(x) for x in v])
        return self.x_Constant(ast.Constant(v))

    def by_name(self, v, use):
        """What `use` makes of each of the texts that this can be."""
        names = v.t[0][1]
        if len(names) == 1 and "variant" in v.e:
            return use(names[0])
        return self.share(v, lambda x: self.pick([({"is": s, "of": x.e} if i + 1 < len(names) else YES, use(s)) for i, s in enumerate(names)]))

    def worked_out(self, vals, make, most=400):
        """`make` of the values that these are, if all of them are known, or `None`. `make` gives a value of Python, or a translated one."""
        known = [v.t[0][1] if v.t[0][0] == "str" else constant_of(v) for v in vals]
        if None in known or math.prod(map(len, known)) > most:
            return None
        options = []
        for each in itertools.product(*known):
            cond = YES
            for v, names, x in zip(vals, known, each):
                cond = both(cond, {"is": x, "of": v.e} if len(names) > 1 else YES)
            try:
                made = make(*each)
            except (ValueError, TypeError, IndexError):
                made = fails()
            options.append((cond, made if isinstance(made, Val) else self.written(made)))
        return self.pick([*options[:-1], (YES, options[-1][1])])

    def any_text(self, v):
        return Val(self.coerce(v, (ANY,)), (ANY,))

    def is_text(self, x, s):
        """Whether `x` is the text `s`."""
        names = x.t[0][1]
        if names is None:
            return self.texts("is", x, by=s).e
        return NO if s not in names else YES if len(names) == 1 else {"is": s, "of": x.e}

    def character(self, xs, at):
        """The character at a place that is there. Otherwise this fails, like Python."""
        return Val({"array": [{"index": at, "of": xs.e}], "elem": "int", "max": TEXT_SIZE}, (ANY,))

    def sized(self, n, made):
        """`made`, or an OverflowError if `n` has more than 64 bits. That is what most methods written in C do with a number."""
        fits = YES if small(n) else both(op("int.le", integer(-HUGE).e, n.e), op("int.lt", n.e, integer(HUGE).e))
        return self.pick([(fits, made), (YES, fails())])

    def item_of(self, x, i):
        """`x[i]`, where `x` is a text."""
        found = self.worked_out([x, i], lambda s, i: s[i])
        if found:
            return found
        names = x.t[0][1] or ()
        if len(names) == 1 and 0 < len(names[0]) <= 64:
            items = self.written([*names[0]])
            return Val({"index": self.at(i, integer(len(names[0])).e), "of": items.e}, items.t[0][1])
        return self.share(self.any_text(x), lambda x: self.character(x, self.at(i, {"len": x.e})))

    def eaches(self, vals, use):
        """Handles every combination of what the values can be separately."""
        if not vals:
            return use()
        return self.each(vals[0], lambda x: self.eaches(vals[1:], lambda *rest: use(x, *rest))) if all(v.t for v in vals) else self.shares(vals, lambda _: fails())

    def places(self, x, low, high, use):
        """`use` of the places that `low` and `high` mean in a slice of the text `x`, from 0 to its length."""
        size = {"len": x.e}

        def place(v, default):
            if v.t == (NONE,):
                return default
            i = self.whole_number(v)
            k = literal(i)
            end = Val(op("int.add", size, i.e), (INT,))
            behind = self.share(end, lambda e: Val(choose(op("int.lt", e.e, integer(0).e), integer(0).e, e.e), (INT,)))
            before = Val(choose(op("int.lt", i.e, size), i.e, size), (INT,))
            return integer(0) if k == 0 else before if k is not None and k > 0 else behind if k is not None else self.pick([(op("int.lt", i.e, integer(0).e), behind), (YES, before)])

        return self.shares([place(low, integer(0)), place(high, Val(size, (INT,)))], lambda vs: use(*vs))

    def slice_of(self, x, low, high, step=NOTHING):
        """`x[low:high:step]`, where `x` is a text."""
        by = 1 if step.t == (NONE,) else literal(self.whole_number(step))
        if by == 0:
            return fails()
        found = self.worked_out([x, low, high, step], lambda s, *bounds: s[slice(*bounds)])
        if found:
            return found
        if by is None or by < 0 and {low.t, high.t} != {(NONE,)}:
            return gap("a slice of a text is only supported with a step that is written out, and going backwards only from one end to the other")

        def use(x):
            if by < 0:
                last = op("int.sub", {"len": x.e}, integer(1).e)
                return self.texts("part", x, Val(last, (INT,)), Val(op("int.floordiv", op("int.add", last, integer(-by).e), integer(-by).e), (INT,)), by=by)

            def cut(low, high):
                count = high.e if literal(low) == 0 else op("int.sub", high.e, low.e)
                return self.texts("part", x, low, Val(count if by == 1 else op("int.floordiv", op("int.add", count, integer(by - 1).e), integer(by).e), (INT,)), by=by)

            return self.places(x, low, high, cut)

        return self.share(self.any_text(x), use)

    def add_text(self, x, y):
        """`x + y` for two texts."""
        for a, b in ((x, y), (y, x)):
            if a.t[0][1] == ("",):
                return b
        found = self.worked_out([x, y], lambda a, b: a + b, 64)
        if found:
            return found
        if y.t != (ANY,) and len(y.t[0][1]) == 1 and len(y.t[0][1][0]) <= TEXT_SIZE:
            return self.texts("append", self.any_text(x), by=y.t[0][1][0])
        return self.texts("concat", self.any_text(x), self.any_text(y))

    def joined(self, parts):
        """Texts one behind the other. They are worked out in this order."""

        def use(vs):
            if not all(v.t for v in vs):
                return fails()
            out = vs[0]
            for v in vs[1:]:
                out = self.share(out, lambda o, v=v: self.add_text(o, v))
            return out

        return self.shares(parts, use) if parts else self.written("")

    def repeated(self, x, n):
        """`x * n`, where `x` is a text."""
        n, k = self.whole_number(n), literal(self.whole_number(n))
        names = x.t[0][1]
        if k is not None and names and max(map(len, names)) * k <= TEXT_SIZE and k < 2**63:
            return self.by_name(x, lambda s: self.written(s * max(k, 0)))
        if names and len(names) == 1 and len(names[0]) == 1:
            made = self.texts("filler", n, by=names[0])
        else:
            made = self.share(self.any_text(x), lambda x: self.texts("filler", x, Val(op("int.mul", {"len": x.e}, n.e), (INT,))))
        return self.sized(n, made)

    def place_of(self, x, y, how="find"):
        """The first or the last place of the text `y` in `x`, or -1."""
        if y.t != (ANY,) and len(y.t[0][1]) <= 8:
            return self.by_name(y, lambda s: self.texts(how, x, by=s))
        return self.texts(how, x, self.any_text(y))

    def inside_text(self, y, x):
        """`y in x` for two texts."""
        found = self.worked_out([y, x], lambda s, whole: s in whole)
        if found:
            return found
        if x.t != (ANY,) and len(x.t[0][1]) <= 8 and max(map(len, x.t[0][1])) <= TEXT_SIZE:
            return self.by_name(x, lambda s: self.texts("among", self.any_text(y), by=s))
        return self.share(self.any_text(x), lambda x: boolean(op("int.le", integer(0).e, self.place_of(x, y).e)))

    def for_ascii(self, x, what, make):
        """What only holds for ASCII. The rest depends on tables that differ between the versions of Python."""
        why = f"{what} is only supported for ASCII. If the input can only be that, say so in its range, as in `texts(max=20, last=\"\\x7f\")`"
        return self.pick([(self.texts("ascii", x).e, make()), (YES, gap(why))])

    def text_of(self, x):
        """`str(x)`."""
        if x.t[0][0] == "str":
            return x
        if x.t == (NONE,):
            return self.written("None")
        if x.t == (BOOL,):
            return self.pick([(x.e, self.written("True")), (YES, self.written("False"))])
        return self.in_base(x, 10) if x.t == (INT,) else gap(f"the text of a value of type `{show(x.t)}` is not supported", (ANY,))

    def shown_as(self, x):
        """`repr(x)`."""
        if x.t[0][0] != "str":
            return self.text_of(x)
        return self.worked_out([x], lambda s: repr(s) if s.isascii() else gap("`repr` of a text that isn't ASCII is not supported")) or gap("`repr` is only supported on a text that is one of a few known ones", (ANY,))

    def in_base(self, x, base, before=""):
        """The digits of an integer, with `before` between the sign and the first of them."""
        if literal(x) is not None and abs(literal(x)) < 10**100:
            s = format(abs(literal(x)), {2: "b", 8: "o", 10: "d", 16: "x"}[base])
            return self.written("-" * (literal(x) < 0) + before + s)
        most = integer(base**_texts.DIGITS)
        fits = both(op("int.lt", integer(-literal(most)).e, x.e), op("int.lt", x.e, most.e))
        digits = lambda e: self.texts("digits", Val(e, (INT,)), by=base)
        made = self.pick([(op("int.lt", x.e, integer(0).e), self.joined([self.written("-" + before), digits(op("int.neg", x.e))])), (YES, self.joined([self.written(before), digits(x.e)]))]) if before else digits(x.e)
        return self.pick([(fits, made), (YES, gap(f"the text of a number with more than {_texts.DIGITS} digits is not supported"))])

    def padded(self, x, width, how, fill=" "):
        """A text with `fill` around it, so that it has at least `width` characters. `^` is how a format does it, and `=` is `str.center`."""

        def use(x):
            left = Val(op("int.sub", width.e, {"len": x.e}), (INT,))
            half = op("int.floordiv", left.e, integer(2).e)
            if how == "=":
                # Of an odd number of places, the larger half is on the left if the width is odd too.
                odd = lambda e: op("int.floormod", e, integer(2).e)
                half = op("int.add", half, op("int.mul", odd(left.e), odd(width.e)))
            fills = lambda n: self.texts("filler", Val(n, (INT,)), by=fill)
            before = {"<": [], ">": [fills(left.e)]}.get(how, [fills(half)])
            after = {">": [], "<": [fills(left.e)]}.get(how, [fills(op("int.sub", left.e, half))])
            # Without this, a negative number of places could be one place on the other side.
            return self.pick([(op("int.lt", integer(0).e, left.e), self.joined([*before, x, *after])), (YES, x)])

        return self.share(self.any_text(x), use)

    def formatted(self, x, spec):
        """`format(x, spec)`."""
        if not spec:
            return self.text_of(x)
        a, m = x.t[0], SPEC.fullmatch(spec)
        strange = gap(f"the format `{printable(spec)}` for a value of type `{show(x.t)}` is not supported", (ANY,))
        if a == NONE:
            return fails()
        if a[0] not in ("str", "int") or not m:
            return strange
        fill, how, sign, other, zero, width, group, after, kind = m.groups()
        width, zero = int(width or 0), zero and not fill
        if width > TEXT_SIZE or int(after or 0) > TEXT_SIZE or other or kind not in (None, "s", "d", "x", "X", "b", "o"):
            return strange
        found = self.worked_out([x], lambda v: format(v, spec))
        if found:
            return found
        fill = fill or ("0" if zero else " ")
        if a[0] == "str":
            if kind not in (None, "s") or sign or zero or group or how == "=":
                return strange
            y = self.slice_of(x, NOTHING, integer(int(after))) if after else x
            return self.padded(y, integer(width), how or "<", fill) if width else y
        if kind == "s" or after:
            return fails()
        # What is filled up between the sign and the digits.
        inside = how == "=" or zero and not how
        if group and (inside or kind not in (None, "d")):
            return strange

        def digits(e):
            made = self.in_base(Val(e, (INT,)), {"x": 16, "X": 16, "b": 2, "o": 8}.get(kind, 10))
            made = self.texts("upper", made) if kind == "X" else made
            return self.texts("groups", made, by=group) if group else made

        def signed(e, s):
            if inside and width:
                return self.joined([self.written(s), self.padded(digits(e), integer(width - len(s)), ">", fill)])
            return self.joined([self.written(s), digits(e)])

        plus = "" if sign in (None, "-") else sign
        made = self.pick([(op("int.lt", x.e, integer(0).e), signed(op("int.neg", x.e), "-")), (YES, signed(x.e, plus))])
        return made if inside or not width else self.padded(made, integer(width), how or ">", fill)

    def in_format(self, x, conversion, spec):
        """`{x!r:spec}`. A `spec` of `None` is one that is worked out."""
        if spec is None:
            return gap("a format is only supported if it is written out", (ANY,))
        return self.formatted(x, spec) if conversion in (-1, None) else self.each(self.text_of(x) if conversion in (115, "s") else self.shown_as(x), lambda x: self.formatted(x, spec))

    def x_JoinedStr(self, n):
        parts = []
        for x in n.values:
            self.saw(x)
            if isinstance(x, ast.Constant):
                parts.append(self.expr(x))
                continue
            how = x.format_spec.values if x.format_spec else []
            if x.format_spec:
                self.skip(x.format_spec)
            spec = "".join(y.value for y in how) if all(isinstance(y, ast.Constant) for y in how) else None
            parts.append(self.each(self.view(x.value), lambda y, x=x, spec=spec: self.in_format(y, x.conversion, spec)))
        return self.joined(parts)

    def format_method(self, n, me):
        """`"...".format(...)`."""
        known = constant_of(me)
        if not known or any(isinstance(x, ast.Starred) for x in n.args) or any(w.arg is None for w in n.keywords):
            raise Refuse(n, "`.format` is only supported on a text that is written out, and without `*`")
        given = {**{str(i): x for i, x in enumerate(n.args)}, **{w.arg: w.value for w in n.keywords}}
        try:
            parts = list(string.Formatter().parse(known[0]))
        except ValueError:
            # Such as `"{".format(x)`. Python only finds out when it has worked out the values.
            return self.shares([self.expr(x) for x in given.values()], lambda vs: fails())
        if any(conversion not in (None, "s", "r", "a") for _, _, _, conversion in parts):
            return self.shares([self.expr(x) for x in given.values()], lambda vs: fails())
        names = [f for _, f, _, _ in parts if f is not None]
        if "" in names:
            if set(names) != {""} or len(names) > len(n.args):
                raise Refuse(n, "the places in this text are not supported")
            names = [str(i) for i in range(len(names))]
        if not {*names} <= {*given} or any("{" in (spec or "") for _, _, spec, _ in parts):
            raise Refuse(n, "`.format` is only supported with a place for each value, and without names or indices after a dot or in brackets")

        def use(vs):
            values, places, out = dict(zip(given, vs)), iter(names), []
            for text, field, spec, conversion in parts:
                out += [self.written(text)] if text else []
                if field is not None:
                    out.append(self.each(values[next(places)], lambda x, spec=spec, how=conversion: self.in_format(x, how, spec)))
            return self.joined(out) if all(v.t for v in vs) else fails()

        return self.shares([self.expr(x) for x in given.values()], use)

    def join_method(self, n, me):
        """`me.join(...)`."""
        if len(n.args) != 1 or n.keywords or any(a[0] != "str" for a in me.t):
            raise Refuse(n, "`.join` is called in a way that is not supported")
        node = n.args[0]
        if constant_of(me) == ("",) and (self.generator(node) or self.is_iterator(node)):
            v = self.comprehension(self.generator(node) or self.all_of(node, ast.GeneratorExp), "join")
            # Python only looks at what it got when the generator has ended.
            self.ends_surely(n, [v])
            return self.shares([me, v], lambda vs: vs[1])

        def one(by, xs):
            t = xs.t[0][1]
            if any(a[0] != "str" for a in t):
                return self.pick([(op("int.eq", {"len": xs.e}, integer(0).e), self.written("")), (YES, gap("`.join` of a list that doesn't only have texts is not supported") if has_atom(t, "str") else fails())])
            if xs.items is not None:
                return self.joined([y for x in xs.items for y in (by, x)][1:])
            if not t:
                return self.written("")
            texts = Val(self.coerce(xs, (("list", (ANY,)),)), (("list", (ANY,)),))
            return self.texts("join", texts, self.any_text(by))

        return self.with_values(node, [], lambda xs: self.each(me, lambda by: one(by, xs)) if xs.t else fails())

    def text_method(self, n, name, me):
        if name == "format":
            return self.format_method(n, me)
        if name == "join":
            return self.join_method(n, me)
        least, most = METHODS[name]
        if name in ("split", "rsplit") and n.keywords:
            nodes = self.bind(n, ["sep", "maxsplit"], 2, [])
            args = [self.expr(x) for x in nodes.values()]
            args = args if "sep" in nodes else [NOTHING, *args]
        else:
            args = self.plain_args(n, 0, 9)
        if not least <= len(args) <= most:
            raise Refuse(n, f"`.{name}` is called in a way that is not supported")

        def one(x, *args):
            if x.t[0][0] != "str":
                return fails() if x.t == (NONE,) or x.t[0][0] in NUMBERS else gap(f"`.{name}` on a value of type `{show(x.t)}` is not supported")
            args = [self.plain(a) for a in args]
            numbers = [k[0] for k in map(constant_of, args) if k and type(k[0]) is int]
            if all(abs(k) <= TEXT_SIZE for k in numbers):
                table = gap(f"`.{name}` of a text that isn't ASCII is not supported")
                found = self.worked_out([x, *args], lambda s, *more: getattr(s, name)(*more) if s.isascii() or name not in BY_TABLE else table)
                if found:
                    return found
            return self.share(self.any_text(x), lambda x: self.on_text(name, x, args))

        # Python works out the text first.
        return self.shares([me, *args], lambda vs: self.eaches(vs, one))

    def on_text(self, name, x, args):
        """`x.name(*args)`, where nothing is known about the text `x`."""
        size = Val({"len": x.e}, (INT,))
        strange = gap(f"`.{name}` with values of the types `{', '.join(show(a.t) for a in args)}` is not supported")
        wrong = lambda a: fails() if a.t == (NONE,) or a.t[0][0] in (*NUMBERS, "list", "tuple") else strange
        text = lambda a: a.t[0][0] == "str"
        known = args[0].t[0][1] if args and text(args[0]) else None
        cut = lambda low, high=NOTHING: self.slice_of(x, low, high)
        first = args[0] if args else NOTHING
        if name in ("strip", "lstrip", "rstrip"):
            if first.t == (NONE,):
                return self.texts(name, x, by=_texts.SPACE)
            if not text(first):
                return wrong(first)
            return self.by_name(first, lambda s: self.texts(name, x, by=_texts.exactly(s))) if known and len(known) <= 8 else gap(f"`.{name}` is only supported with characters that are written out")
        if name == "isspace":
            return self.texts("every", x, by=_texts.SPACE)
        if name == "isascii":
            return self.texts("ascii", x)
        if name in BY_TABLE:

            def made():
                if name in _texts.EVERY:
                    return self.texts("every", x, by=_texts.EVERY[name])
                if name in ("isupper", "islower"):
                    return self.texts("cased", x, by=_texts.UPPER if name == "isupper" else _texts.LOWER)
                return self.texts("lower" if name == "casefold" else name, x)

            return self.for_ascii(x, f"`.{name}`", made)
        if name in ("ljust", "rjust", "center", "zfill"):
            fill = constant_of(args[1]) if len(args) > 1 else (" ",)
            if first.t[0][0] not in ("int", "bool"):
                return wrong(first)
            if not fill or type(fill[0]) is not str or len(fill[0]) != 1:
                return gap(f"`.{name}` is only supported with one character that is written out")
            width = self.whole_number(first)
            if name != "zfill":
                return self.share(width, lambda w: self.sized(w, self.padded(x, w, {"ljust": "<", "rjust": ">"}.get(name, "="), *fill)))

            def zeros(w):
                less = Val(op("int.sub", w.e, integer(1).e), (INT,))
                signed = boolean({"or": [self.texts("starts", x, by="+").e, self.texts("starts", x, by="-").e]})
                return self.sized(w, self.pick([(signed.e, self.joined([cut(NOTHING, integer(1)), self.padded(cut(integer(1)), less, ">", "0")])), (YES, self.padded(x, w, ">", "0"))]))

            return self.share(width, zeros)
        if name in ("removeprefix", "removesuffix"):
            if not text(first):
                return wrong(first)
            behind = name == "removesuffix"
            y = Val({"len": self.any_text(first).e}, (INT,))
            rest = self.texts("part", x, integer(0) if behind else y, Val(op("int.sub", size.e, y.e), (INT,)), by=1)
            return self.pick([(self.touches(x, first, behind).e, rest), (YES, x)])
        if name in ("startswith", "endswith", "find", "rfind", "index", "rindex", "count"):
            return self.window(name, x, first, *args[1:])
        if name == "replace":
            old, new = args
            if not text(old) or not text(new):
                return wrong(old if not text(old) else new)
            before, after = constant_of(old), constant_of(new)
            if before and len(before[0]) == 1 and after and len(after[0]) <= 1:
                return self.texts("swap", x, by=before[0] + after[0]) if after[0] else self.texts("drop", x, by=before[0])
            nothing = gap("`.replace` of an empty text is not supported")
            if before == ("",):
                return nothing
            made = lambda old: self.texts("replace", x, old, self.any_text(new))
            return self.share(self.any_text(old), lambda old: made(old) if before else self.pick([(op("int.eq", {"len": old.e}, integer(0).e), nothing), (YES, made(old))]))
        if name in ("partition", "rpartition"):
            if not text(first):
                return wrong(first)
            nothing = self.written("")
            missing = [nothing, nothing, x] if name == "rpartition" else [x, nothing, nothing]
            return self.around(name[0] == "r", x, first, lambda a, b: self.tupled([a, first, b]), self.tupled(missing))
        # What is left is `split` and `rsplit`.
        if len(args) > 1 and args[1].t[0][0] not in ("int", "bool"):
            return wrong(args[1])
        if first.t != (NONE,) and not text(first):
            return wrong(first)
        most = self.whole_number(args[1]) if len(args) > 1 else integer(-1)
        return self.share(most, lambda most: self.sized(most, self.parted(name, x, first, most)))

    def parted(self, name, x, first, most):
        """`x.split(first, most)`, or `x.rsplit`."""
        limit, known = literal(most), first.t[0][1] if first.t != (NONE,) else None
        if first.t == (NONE,):
            return self.texts("words", x) if limit is not None and limit < 0 else gap(f"`.{name}` at spaces is only supported without a limit")
        if limit == 1:
            return self.around(name[0] == "r", x, first, lambda a, b: self.listed([a, b]), self.listed([x]))
        if not known or len(known) > 8 or name == "rsplit" and (limit is None or limit >= 0 or any(len(s) != 1 for s in known)):
            return gap(f"`.{name}` is only supported with a separator that is written out" + (", of one character and without a limit above 1" if name == "rsplit" else ""))
        count = integer(TEXT_SIZE + 1) if limit is not None and limit < 0 else most if limit is not None else Val(choose(op("int.lt", most.e, integer(0).e), integer(TEXT_SIZE + 1).e, most.e), (INT,))
        return self.share(count, lambda count: self.by_name(first, lambda s: self.texts("split", x, count, by=s) if s else fails()))

    def around(self, last, x, y, use, missing):
        """`use` of what stands before and behind the first or the last `y` in the text `x`, or `missing`. An empty `y` is an error."""

        def found(vs):
            i, size = vs
            behind = Val(op("int.add", i.e, size.e), (INT,))
            parts = [self.texts("part", x, integer(0), i, by=1), self.texts("part", x, behind, Val(op("int.sub", {"len": x.e}, behind.e), (INT,)), by=1)]
            return self.pick([(op("int.eq", size.e, integer(0).e), fails()), (op("int.lt", i.e, integer(0).e), missing), (YES, use(*parts))])

        return self.shares([self.place_of(x, y, "last" if last else "find"), Val({"len": self.any_text(y).e}, (INT,))], found)

    def touches(self, x, y, end):
        """Whether the text `x` starts or ends with `y`."""
        if y.t != (ANY,) and len(y.t[0][1]) <= 8:
            return self.by_name(y, lambda s: self.texts("ends" if end else "starts", x, by=s))
        return self.share(self.any_text(y), lambda y: self.texts("stands", x, y, Val(op("int.sub", {"len": x.e}, {"len": y.e}), (INT,)) if end else integer(0)))

    def window(self, name, x, y, low=NOTHING, high=NOTHING):
        """The methods that look for `y`, and can do so in a part of the text `x`."""
        kinds = [y] if y.t[0][0] != "tuple" or name not in ("startswith", "endswith") else self.elements(y)
        if any(v.t[0][0] not in ("none", "int", "bool") for v in (low, high)):
            return gap(f"`.{name}` with such bounds is not supported")

        def test(y):
            return fails() if y.t == (NONE,) or y.t[0][0] in (*NUMBERS, "list", "tuple") else gap(f"`.{name}` with a value of type `{show(y.t)}` is not supported")

        def look(x):
            """What Python finds in `x`. `None` is a part behind the end, where not even an empty text is. It looks at the types first."""
            if name in ("startswith", "endswith"):
                # Python looks at one after the other, and only complains about one that isn't a text when it gets there.
                out = boolean(NO)
                for k in reversed(kinds):
                    later = out
                    one = self.each(k, lambda y: test(y) if y.t[0][0] != "str" else self.touches(x, y, name == "endswith") if x else boolean(NO))
                    out = self.share(one, lambda t, later=later: self.pick([(t.e, boolean(YES)), (YES, later)])) if one.t else one
                return out
            if y.t[0][0] != "str":
                return test(y)
            if not x:
                return integer(0 if name == "count" else -1)
            if name != "count":
                return self.place_of(x, y, "last" if name[0] == "r" else "find")
            if (known := constant_of(y)) and len(known[0]) == 1:
                return self.texts("times", x, by=known[0])
            count = lambda y: self.pick([(op("int.eq", {"len": y.e}, integer(0).e), Val(op("int.add", {"len": x.e}, integer(1).e), (INT,))), (YES, self.texts("count", x, y))])
            return self.share(self.any_text(y), count)

        if low.t == high.t == (NONE,):
            out = look(x)
        else:

            def inside(a, b):
                part = self.texts("part", x, a, Val(op("int.sub", b.e, a.e), (INT,)), by=1)
                found = self.share(part, look)
                if name in ("find", "rfind", "index", "rindex") and found.t:
                    found = self.share(found, lambda i: Val(choose(op("int.lt", i.e, integer(0).e), i.e, op("int.add", i.e, a.e)), (INT,)))
                gone = op("int.lt", b.e, a.e)
                if low.t != (NONE,):
                    gone = {"or": [op("int.lt", {"len": x.e}, self.whole_number(low).e), gone]}
                return self.pick([(gone, look(None)), (YES, found)])

            out = self.places(x, low, high, inside)
        if name not in ("index", "rindex") or not out.t:
            return out
        return self.share(out, lambda i: self.pick([(op("int.lt", i.e, integer(0).e), fails()), (YES, i)]))

    def b_str(self, n):
        args = self.plain_args(n, 0, 1)
        return self.each(args[0], self.text_of) if args else self.written("")

    def b_repr(self, n):
        return self.each(self.plain_args(n, 1)[0], self.shown_as)

    def b_format(self, n):
        x, spec = [*self.plain_args(n, 1, 2), self.written("")][:2]
        known = constant_of(spec)
        if not known or type(known[0]) is not str:
            raise Refuse(n, "a format is only supported if it is written out")
        return self.each(x, lambda x: self.formatted(x, known[0]))

    def based(self, n, base, before):
        one = lambda x: self.share(self.whole_number(x), lambda i: self.in_base(i, base, before)) if x.t[0][0] in ("int", "bool") else self.whole_number(x)
        return self.each(self.plain_args(n, 1)[0], one)

    def b_bin(self, n):
        return self.based(n, 2, "0b")

    def b_oct(self, n):
        return self.based(n, 8, "0o")

    def b_hex(self, n):
        return self.based(n, 16, "0x")

    def b_ord(self, n):
        def one(x):
            if x.t[0][0] != "str":
                return fails() if x.t == (NONE,) or x.t[0][0] in NUMBERS else gap(f"`ord` of a value of type `{show(x.t)}` is not supported")
            return self.worked_out([x], ord) or self.share(self.any_text(x), lambda x: self.pick([(op("int.eq", {"len": x.e}, integer(1).e), Val({"index": integer(0).e, "of": x.e}, (INT,))), (YES, fails())]))

        return self.each(self.plain_args(n, 1)[0], one)

    def b_chr(self, n):
        def one(i):
            there = both(op("int.le", integer(0).e, i.e), op("int.le", i.e, integer(0x10FFFF).e))
            return self.worked_out([i], chr) if literal(i) is not None and abs(literal(i)) < 2**31 else self.pick([(there, Val({"array": [i.e], "elem": "int", "max": TEXT_SIZE}, (ANY,))), (YES, fails())])

        return self.each(self.plain_args(n, 1)[0], lambda x: self.share(self.whole_number(x), one) if x.t[0][0] in ("int", "bool") else self.whole_number(x))

    def key_in(self, v, a):
        """Whether a dict has the key `v`."""

        def one(x):
            if x.t[0][0] != "str":
                return boolean(NO) if x.t[0][0] in (*NUMBERS, "none") else gap("only a string is supported as a key")
            e = NO
            for n, _ in a[2]:
                e = {"or": [e, self.is_text(x, n)]}
            return boolean(e)

        return self.coerce(self.each(v, one), (BOOL,))

    # Items

    def at(self, i, length):
        """An index that may count from the end, as one that counts from the start. `i` can be used more than once."""
        n = literal(i)
        if n is not None and n >= 0:
            return i.e
        return choose(YES if n is not None else op("int.lt", i.e, integer(0).e), op("int.add", length, i.e), i.e)

    def x_Subscript(self, n):
        if isinstance(n.slice, ast.Slice):
            return self.slice(n)

        def one(x, i):
            x = self.plain(x)
            a = x.t[0]
            if a == NONE:
                return fails()
            if a[0] == "table" and self.lw.things[a[1]].values is not None:
                return self.look_up(a, i, lambda k: self.lw.things[a[1]].values[k], fails())
            if a[0] in ("list", "tuple"):
                if i.t[0][0] not in ("int", "bool"):
                    return fails()
                i = self.whole_number(i)
                if a[0] == "list":
                    return Val({"index": self.at(i, {"len": x.e}), "of": x.e}, a[1])
                items, k = self.elements(x), literal(i)
                if k is not None:
                    return items[k] if -len(items) <= k < len(items) else fails()
                items = self.listed(items)
                return Val({"index": self.at(i, integer(len(items.items)).e), "of": items.e}, items.t[0][1])
            if a[0] == "str":
                return self.item_of(x, self.whole_number(i)) if i.t[0][0] in ("int", "bool") else fails()
            if a[:2] == ("record", "dict") and i.t[0][0] == "str":
                return self.pick([*((c, self.field(x, a, s)) for s, _ in a[2] if (c := self.is_text(i, s)) != NO), (YES, fails())])
            return gap(f"an index of type `{show(i.t)}` is not supported on a value of type `{show(x.t)}`")

        return self.pairs(self.view(n.value), self.expr(n.slice), one)

    def slice(self, n):
        s = n.slice
        self.saw(s)
        step = s.step and self.expr(s.step)
        if step and literal(step) == -1 and not s.lower and not s.upper:
            how = lambda x: self.built_in("backwards", x)
            vals = [self.view(n.value)]
        else:
            vals = [self.view(n.value), *(self.expr(b) if b else NOTHING for b in (s.lower, s.upper)), *([step] if step else [])]

            def how(x, low, high, step=NOTHING):
                def one(by):
                    if by.t == (NONE,):
                        return self.built_in("part", x, low, high)
                    by = self.whole_number(by)
                    return self.share(by, lambda by: self.pick([(op("int.eq", by.e, integer(0).e), fails()), (YES, self.built_in("stride", x, low, high, by))]))

                return self.each(step, one)

        def use(vs):
            for v in vs[1:]:
                if not v.t:
                    return fails()
                if any(a not in (NONE, INT, BOOL) for a in v.t):
                    raise Refuse(n, "a slice needs whole numbers")

            def one(x):
                x = self.plain(x)
                a, bounds = x.t[0], [None if v.t == (NONE,) else literal(v) for v in vs[1:]] or [None, None, -1]
                if a[0] == "list":
                    return how(x, *vs[1:])
                if a[0] == "str":
                    low, high, by = [*vs[1:], NOTHING][:3] if vs[1:] else (NOTHING, NOTHING, integer(-1))
                    return self.eaches([low, high, by], lambda *bounds: self.slice_of(x, *bounds))
                if a[0] == "tuple" and all(b is not None or v.t == (NONE,) for b, v in zip(bounds, vs[1:])) and bounds[2:] != [0]:
                    return self.tupled(self.elements(x)[slice(*bounds)])
                return fails() if a == NONE else gap(f"a slice of a value of type `{show(x.t)}` is not supported")

            return self.each(vs[0], one)

        return self.shares(vals, use)

    # Calls

    def built_in_name(self, node):
        """The name of the built-in function that is called here, or `None`."""
        if not isinstance(node, ast.Call) or not isinstance(node.func, ast.Name) or node.func.id in self.locals:
            return None
        if node.func.id.startswith("."):
            # Python's own, whatever the name means in this file.
            return node.func.id[1:]
        if self.module is self.lw.prelude and node.func.id.startswith("_"):
            return None
        kind, what = self.project.resolve(self.module, node.func.id, node)
        return what if kind == "builtin" else None

    def outside_name(self, node):
        """The name of the function outside the project that is called here, such as `itertools.islice`, or `None`."""
        f = node.func if isinstance(node, ast.Call) else None
        if isinstance(f, ast.Name) and f.id not in self.locals and not (self.module is self.lw.prelude and f.id.startswith("_")):
            found = self.project.resolve(self.module, f.id, f)
        else:
            found = self.member(f) if isinstance(f, ast.Attribute) else None
        return ".".join(map(str, found[1])) if found and found[0] == "outside" else None

    def built_in(self, name, *args):
        """Calls a function from `_prelude.py`."""
        if not all(a.t for a in args):
            return self.shares(list(args), lambda _: fails())
        fn = next(f for f in self.lw.prelude.tree.body if isinstance(f, ast.FunctionDef) and f.name == name)
        return self.invoke(self.lw.prelude, fn, dict(zip([p.arg for p in fn.args.args], args)))

    def invoke(self, module, fn, args, guarded=frozenset(), label=None):
        """Calls a translated function. `args` are in the order in which they are worked out."""

        def use(vs):
            if not all(v.t for v in vs):
                # Working out one of them raises, so the function is never called.
                if hasattr(fn, "free"):
                    self.skip(*fn.body)
                return fails()
            given = dict(zip(args, vs))
            entry = self.lw.function(module, fn, {n: given[n].t for n in order}, guarded, label)
            if hasattr(fn, "free"):
                self.seen |= entry.seen
            self.stops |= entry.stops
            self.endless |= entry.name in self.lw.endless
            return Val({"call": entry.name, "args": [given[n].e for n in order]}, entry.result)

        a = fn.args
        order = [p.arg for p in (*a.posonlyargs, *a.args, *a.kwonlyargs) if p.arg in args]
        return self.shares(list(args.values()), use)

    def within(self, n, module, fn, args, label=None, me=None):
        """Calls a function, and also gives it the variables around it that it uses. `me` is the function as a value, if it is one."""
        free = getattr(fn, "free", ())
        if me:
            return self.invoke(module, fn, {**args, **{x: self.field(me, me.t[0], x) for x in free}}, label=label)
        for x in free:
            if x not in self.bound:
                raise Refuse(n, f"`{x}` may not have a value here, or is a function that uses itself")
        # What a function inside this one sees is what its variables hold when it is called. Nothing can change them meanwhile.
        guarded = frozenset(x for x in free if self.shared(self.env[x]))
        return self.invoke(module, fn, {**args, **{x: self.load(x, n, view=True) for x in free}}, guarded, label)

    def synthetic(self, k, node, name, args, body):
        """Makes a function of a part of this one. `free` are the variables of this one that it uses, `inner` the functions.

        Which of them are functions can depend on the types here, so `k` alone doesn't tell which function it is.
        """
        fn = ast.copy_location(ast.FunctionDef(name, args, body, []), node)
        own, free, inner = own_names(fn), set(), {}
        for x in sorted(names_used(fn) & self.locals):
            kept = self.special.get(x)
            if isinstance(kept, ast.FunctionDef):
                inner.update({x: kept, **kept.inner})
                free.update(kept.free)
            elif kept:
                raise Refuse(node, f"`{x}` is a method or an iterator, which is not supported inside another function or a comprehension")
            else:
                free.add(x)
        if own & {*free, *inner}:
            raise Refuse(node, f"use another name for `{min(own & {*free, *inner})}`, because it already means something else for a function that is used here")
        k = (*k, *sorted(free), *sorted(inner.items(), key=lambda x: x[0]))
        if k not in self.lw.made:
            fn.free, fn.inner = sorted(free), inner
            args.kwonlyargs = [*args.kwonlyargs, *map(ast.arg, fn.free)]
            args.kw_defaults = [*args.kw_defaults, *[None] * len(fn.free)]
            self.lw.made[k] = ast.fix_missing_locations(fn)
        return self.lw.made[k]

    def inside(self, node):
        """A lambda or a function inside this one."""
        a = node.args
        if not all(isinstance(d, ast.Constant) for d in defaults_of(a).values()):
            raise Refuse(node, "on a lambda or a function inside a function, only plain constants are supported as default values")
        self.skip(*defaults_of(a).values())
        args = ast.arguments(a.posonlyargs, a.args, a.vararg, a.kwonlyargs, a.kw_defaults, a.kwarg, a.defaults)
        simple = isinstance(node, ast.Lambda)
        return self.synthetic((node, "inside"), node, "lambda" if simple else node.name, args, [ast.Return(node.body)] if simple else node.body)

    def callee(self, node):
        """Checks that a function that is passed to a built-in one is just a name or a lambda, so that naming it does nothing."""
        getter = self.outside_name(node)
        self.saw(node)
        if getter in ("operator.itemgetter", "operator.attrgetter"):
            return self.getter(node, getter == "operator.itemgetter")
        if isinstance(node, ast.Attribute) and node.attr == "get" and not self.member(node) and all(a[0] == "table" for a in self.view(node.value).t):
            k = (node, "get")
            if k not in self.lw.made:
                x = ast.Lambda(ast.arguments([], [ast.arg(".x")], None, [], [], None, []), ast.Call(node, [ast.Name(".x", ast.Load())], []))
                self.lw.made[k] = ast.fix_missing_locations(ast.copy_location(x, node))
            return self.lw.made[k]
        if not isinstance(node, (ast.Name, ast.Lambda)) and not (isinstance(node, ast.Attribute) and self.member(node)):
            raise Refuse(node, "only a lambda, or a function referred to by its name, can be passed on here")
        return node

    def getter(self, node, items):
        """`itemgetter(1)` and `attrgetter("name")` as lambdas."""
        k = (node, "getter")
        if k not in self.lw.made:
            args, x = node.args, ast.Name(".x", ast.Load())
            plain = lambda a: isinstance(a, ast.Constant) or isinstance(a, ast.UnaryOp) and isinstance(a.operand, ast.Constant)
            if node.keywords or not args or not all(plain(a) if items else isinstance(a, ast.Constant) and type(a.value) is str and a.value.isidentifier() for a in args):
                raise Refuse(node, "this is only supported with plain constants")
            parts = [ast.Subscript(x, a, ast.Load()) if items else ast.Attribute(x, a.value, ast.Load()) for a in args]
            made = ast.Lambda(ast.arguments([], [ast.arg(".x")], None, [], [], None, []), parts[0] if len(parts) == 1 else ast.Tuple(parts, ast.Load()))
            self.lw.made[k] = ast.fix_missing_locations(ast.copy_location(made, node))
        # All of them are constants.
        self.skip(*node.args)
        return self.lw.made[k]

    def keyed(self, key, xs, n, busy=None):
        """What the function `key` gives for every item of `xs`, as a list. `busy` is the list that is being sorted."""
        f = self.callee(key)
        each = ast.ListComp(self.applied(f, [ast.Name(".x", ast.Load())]), [ast.comprehension(ast.Name(".x", ast.Store()), ast.Name(".xs", ast.Load()), [], 0)])
        fn = self.synthetic((key, self.maybe(f), "key"), key, "key", ast.arguments([], [ast.arg(".xs")], None, [], [], None, []), [ast.Return(each)])
        if busy in fn.free:
            raise Refuse(key, f"`{busy}` is empty while it is being sorted, so its `key` can't use it")
        return self.within(n, self.module, fn, {".xs": xs}, f"{self.fn.name}.key")

    def plain_args(self, n, low, high=None):
        if n.keywords or not low <= len(n.args) <= (high or low):
            raise Refuse(n, f"`{ast.unparse(n.func)}` is called in a way that is not supported")
        return [self.expr(a) for a in n.args]

    def x_Call(self, n):
        if self.module is self.lw.prelude and isinstance(n.func, ast.Name) and n.func.id.startswith("_"):
            args = [self.view(a) for a in n.args]
            if n.func.id == "_same":
                return boolean(self.same(*args))
            return Val(op({"_fmod": "f64.rem", "_floor": "f64.floor"}[n.func.id], *(a.e for a in args)), (FLOAT,))
        if isinstance(n.func, ast.Attribute):
            found = self.member(n.func)
            if not found:
                return self.method(n)
        elif isinstance(n.func, ast.Name) and n.func.id not in self.locals:
            found = self.project.resolve(self.module, n.func.id, n)
        elif isinstance(n.func, ast.Lambda):
            found = "function", (self.module, self.inside(n.func))
        elif isinstance(n.func, ast.Name) and isinstance(self.special.get(n.func.id), ast.FunctionDef):
            found = "function", (self.module, self.special[n.func.id])
        elif isinstance(n.func, ast.Name) and isinstance(self.special.get(n.func.id), ast.Attribute):
            raise Refuse(n, f"`{n.func.id}` changes a list, so it is only supported as a statement of its own")
        else:
            return self.call_value(self.view(n.func), n)
        return self.call(found, n)

    def call_value(self, f, n):
        """Calls a function that is a value. Which one it is can depend on the input, but it is one of a few that are known."""

        def one(x):
            if x.t[0][0] != "function":
                # Python works out the arguments first. A plain name or constant can at most fail too.
                self.skip(*n.args, *(w.value for w in n.keywords))
                if x.t[0][0] in ("none", "bool", "int", "float", "str") and not n.keywords and all(isinstance(a, (ast.Name, ast.Constant, Given)) for a in n.args):
                    return fails()
                return gap(f"calling a value of type `{show(x.t)}` is not supported")
            return self.call(self.lw.things[x.t[0][1]], n, x)

        if not f.t:
            self.skip(*n.args, *(w.value for w in n.keywords))
        return self.each(f, one)

    def call(self, found, n, me=None):
        kind, what = found
        if kind == "function":
            return self.user_call(n, *what, me)
        if kind == "class":
            return self.construct(n, shape(self.project, found, n))
        if kind == "constant":
            if isinstance(what[1], ast.Call) and is_outside(self.project, what[0], what[1].func, ["collections"], "namedtuple"):
                return self.construct(n, shape(self.project, found, n))
            return self.call_value(self.lw.constant(*what, n), n)
        handler = self.handler(found)
        if handler is None:
            if kind == "outside" and what[0] == "math":
                raise Refuse(n, f"`math.{what[1]}` is not supported" + (", because its last digits depend on the platform" if what[1] in ROUNDED else " yet"))
            raise Refuse(n, unsupported(what) if kind == "outside" else f"`{ast.unparse(n.func)}` is not supported here")
        return handler(n)

    def bind(self, n, params, positional, required):
        """Which argument goes to which parameter, in the order in which they are worked out."""
        if len(n.args) > positional:
            raise Refuse(n, "too many arguments")
        nodes = dict(zip(params, n.args))
        for w in n.keywords:
            if w.arg is None:
                raise Refuse(n, "`**` in a call is not supported")
            if w.arg not in params or w.arg in nodes:
                raise Refuse(n, f"there is no parameter `{w.arg}` to give a value to")
            nodes[w.arg] = w.value
        missing = [p for p in required if p not in nodes]
        if missing:
            raise Refuse(n, f"the argument `{missing[0]}` is missing")
        return nodes

    def user_call(self, n, module, fn, me=None):
        a = fn.args
        params = [p.arg for p in (*a.posonlyargs, *a.args, *a.kwonlyargs) if p.arg not in getattr(fn, "free", ())]
        if any(w.arg in [p.arg for p in a.posonlyargs] for w in n.keywords):
            raise Refuse(n, "a parameter before `/` can't be named in a call")
        nodes = self.bind(n, params, len(a.posonlyargs) + len(a.args), [p for p in params if p not in defaults_of(a)])
        # Functions inside this one, which see its variables, and only until this call has ended.
        inner = {p: self.inside(x) if isinstance(x, ast.Lambda) else self.special[x.id] for p, x in nodes.items() if isinstance(x, ast.Lambda) or isinstance(x, ast.Name) and isinstance(self.special.get(x.id), ast.FunctionDef)}
        self.saw(*(nodes[p] for p in inner))
        names = [x.id for x in nodes.values() if isinstance(x, ast.Name)] + [x for f in inner.values() for x in f.free]
        changed = [x for x in names if x in self.env and self.shared(self.env[x])]
        v = self.within(n, module, fn, {p: self.closure(inner[p], x, passing=True) if p in inner else self.view(x) for p, x in nodes.items()}, me=me)
        if changed and has(v.t, "list"):
            raise Refuse(n, f"the result may share `{changed[0]}`, which this function changes")
        if has(v.t, "function") and any(f.free for f in inner.values()):
            raise Refuse(n, "the result may hold a function that uses variables of this one")
        return v

    def is_property(self, module, m):
        return len(m.decorator_list) == 1 and isinstance(m.decorator_list[0], ast.Name) and self.project.resolve(module, m.decorator_list[0].id, m) == ("builtin", "property")

    def construct(self, n, made):
        names, defaults, module = made.names, made.defaults, made.module
        if made.kind == "dict":
            nodes = self.bind(n, [w.arg for w in n.keywords], 0, [])
            return self.build("dict", list(nodes), [self.expr(x) for x in nodes.values()], sorted(nodes))
        nodes = self.bind(n, names, len(names), [f for f in names if f not in defaults])
        vals = {f: self.expr(x) for f, x in nodes.items()}
        for f in names:
            if f not in vals:
                vals[f] = self.lw.constant(module, defaults[f], n)
                self.project.default(module, f"{made.cls.removeprefix(module.name + '.')}.{'__new__' if made.kind == 'named' else '__init__'}", f, defaults[f])
        return self.build(made.cls, list(vals), list(vals.values()), names, made.kind)

    def method(self, n):
        name = n.func.attr
        me = self.view(n.func.value)
        if len(me.t) == 1 and me.t[0][0] in ("record", "named"):
            module, m = self.project.methods.get((me.t[0][1], name), (None, None))
            if m and not m.decorator_list:
                call = ast.copy_location(ast.Call(n.func, [Given(me, n), *n.args], n.keywords), n)
                return self.user_call(call, module, m)
        if name in CHANGES:
            raise Refuse(n, f"`{name}` is only supported as a statement of its own{', or as `x = xs.pop()`' if name == 'pop' else ''}, on a list that this function made")
        if has_atom(me.t, "str") and name in ("join", "format", *METHODS):
            return self.text_method(n, name, me)
        if name in ("count", "index") and len(n.args) == 1 and not n.keywords:

            def one(x, v):
                if x.t[0][0] != "list":
                    return fails() if x.t[0] == NONE else gap(f"`.{name}` on a value of type `{show(x.t)}` is not supported")
                if name == "count":
                    return self.built_in("count", x, v)
                return self.each(self.built_in("position", x, v), lambda i: i if i.t == (INT,) else fails())

            return self.pairs(me, self.expr(n.args[0]), one)
        if name == "get" and 1 <= len(n.args) <= 2 and not n.keywords:

            def one(vs):
                if not all(v.t for v in vs):
                    return fails()
                x, k, *other = vs
                a = x.t[0] if len(x.t) == 1 else ()
                if a and a[0] == "table" and self.lw.things[a[1]].values is not None:
                    return self.look_up(a, k, lambda i: self.lw.things[a[1]].values[i], other[0] if other else NOTHING)
                if a[:2] != ("record", "dict") or len(k.t) != 1 or k.t[0][0] != "str":
                    raise Refuse(n, "`.get` is only supported on a dict, with a text")
                return self.pick([*((c, self.field(x, a, s)) for s, _ in a[2] if (c := self.is_text(k, s)) != NO), (YES, other[0] if other else NOTHING)])

            return self.shares([me, *map(self.expr, n.args)], one)
        if name == "bit_length" and not n.args and not n.keywords:

            def one(x):
                if x.t[0][0] not in ("int", "bool"):
                    return fails() if x.t[0] in (NONE, FLOAT) else gap(f"`.bit_length` on a value of type `{show(x.t)}` is not supported")

                def use(i):
                    fits = both(op("int.lt", integer(-(2**64)).e, i.e), op("int.lt", i.e, integer(2**64).e))
                    return self.pick([(fits, self.built_in("bit_length", i)), (YES, gap("`.bit_length` of a number beyond 64 bits is not supported"))])

                return self.share(self.whole_number(x), use)

            return self.each(me, one)
        if name == "_replace" and len(me.t) == 1 and me.t[0][0] == "named" and not n.args and all(w.arg in dict(me.t[0][2]) for w in n.keywords):
            names = [x for x, _ in me.t[0][2]]
            given = [w.arg for w in n.keywords]

            def change(vs):
                new = dict(zip(given, vs[1:]))
                return self.build(me.t[0][1], names, [new.get(x) or self.field(vs[0], me.t[0], x) for x in names], names, "named")

            return self.shares([me, *(self.expr(w.value) for w in n.keywords)], change)
        raise Refuse(n, f"the method `.{name}` is not supported")

    # Comprehensions become functions of the variables that they use

    def comprehension(self, n, kind):
        """`kind` says what is made of the values: a list, a sum, or whether any or all are true."""
        self.saw(n)
        targets = loop_names(n)
        # The first part belongs to the scope outside, where the name means something else.
        if names_used(n.generators[0].iter) & targets:
            raise Refuse(n, "use another name for the loop variable, because this one already means something else here")
        for g in n.generators:
            if g.is_async:
                raise Refuse(n, "async code is not supported")
        load = lambda x: ast.Name(x, ast.Load())
        store = lambda x: ast.Name(x, ast.Store())
        give = lambda b: ast.Return(ast.Constant(b))
        if kind == "list":
            before, after = ast.Assign([store(".out")], ast.List([], ast.Load())), ast.Return(load(".out"))
            inner = ast.Expr(ast.Call(ast.Attribute(load(".out"), "append", ast.Load()), [n.elt], []))
        elif kind == "first":
            before, after = ast.Pass(), give(None)
            inner = ast.Return(ast.Tuple([n.elt], ast.Load()))
        elif kind == "text":
            before, after, inner = ast.Pass(), give(None), Text(n.elt, TEXT)
        elif kind == "join":
            before, after = ast.Assign([store(".out")], ast.Constant("")), ast.Return(load(".out"))
            inner = ast.Assign([store(".out")], ast.BinOp(load(".out"), ast.Add(), n.elt))
        elif kind == "sum":
            before, after = ast.Assign([store(".out")], ast.Constant(0)), ast.Return(load(".out"))
            inner = ast.Assign([store(".out")], ast.BinOp(load(".out"), ast.Add(), n.elt))
        else:
            before, after = ast.Pass(), give(kind == "all")
            test = n.elt if kind == "any" else ast.UnaryOp(ast.Not(), n.elt)
            inner = ast.If(test, [give(kind == "any")], [])
        for g in reversed(n.generators):
            for c in reversed(g.ifs):
                inner = ast.If(c, [inner], [])
            inner = ast.For(g.target, g.iter, [inner], [])
        fn = self.synthetic((n, kind), n, "comprehension", ast.arguments([], [], None, [], [], None, []), [before, inner, after])
        # These belong to the function around it, and keep their values from one time that it runs to the next.
        fn.outside = {x.target.id for x in ast.walk(n) if isinstance(x, ast.NamedExpr)}
        before, self.stops = self.stops, False
        v = self.within(n, self.module, fn, {}, f"{self.fn.name}.{kind}")
        if getattr(n, "quiet", False):
            self.quietly(n, before)
        self.stops |= before
        return v

    def generator(self, node):
        """`node` as a generator expression, if it is one or does the same. Its values are only worked out when they are needed."""
        name = self.built_in_name(node)
        if name == "iter" and len(node.args) == 1 and not node.keywords:
            self.saw(node)
            return self.generator(node.args[0])
        if name not in ("map", "filter"):
            return node if isinstance(node, ast.GeneratorExp) else None
        f, xs = self.passed(node)
        k = (node, self.maybe(f), "generator")
        if k not in self.lw.made:
            names = [f".x{i}" for i in range(len(xs))]
            each = [ast.Name(x, ast.Load()) for x in names]
            to = [ast.Name(x, ast.Store()) for x in names]
            call = self.applied(f, each, name == "filter")
            # Like `zip`, `map` asks for the next value of each in turn, and stops at the first that has none.
            over, to = (xs[0], to[0]) if len(xs) == 1 else (ast.Call(ast.Name(".zip", ast.Load()), xs, []), ast.Tuple(to, ast.Store()))
            made = ast.GeneratorExp(call if name == "map" else each[0], [ast.comprehension(to, over, [] if name == "map" else [call], 0)])
            made.quiet = True
            self.lw.made[k] = ast.fix_missing_locations(ast.copy_location(made, node))
        return self.lw.made[k]

    def x_ListComp(self, n):
        return self.comprehension(n, "list")

    def raw(self, node):
        """The argument of a function that goes through all values at once. `sequence` makes a list of it."""
        made = self.generator(node)
        if made:
            return self.comprehension(made, "list")
        views = self.dict_view(node)
        if views:
            return views
        if self.built_in_name(node) == "range" or self.is_iterator(node):
            # As `[x for x in node]`.
            return self.comprehension(self.all_of(node, ast.ListComp), "list")
        return self.view(node)

    def values(self, node):
        return self.sequence(self.raw(node), node)

    def all_of(self, node, kind):
        """`x for x in node`, as a list or a generator."""
        k = (node, kind)
        if k not in self.lw.made:
            made = kind(ast.Name(".x", ast.Load()), [ast.comprehension(ast.Name(".x", ast.Store()), node, [], 0)])
            self.lw.made[k] = ast.fix_missing_locations(ast.copy_location(made, node))
        return self.lw.made[k]

    def with_values(self, node, others, use):
        """`use(xs, *others)`, where `xs` is what `node` goes through. Python looks into it after it has worked out the others."""
        vals = [self.raw(node), *map(self.expr, others)]
        if self.lazy(node):
            self.ends_surely(node, vals[1:])
        return self.shares(vals, lambda vs: self.share(self.sequence(vs[0], node), lambda xs: use(xs, *vs[1:])))

    def ends_surely(self, node, vals):
        """Checks what Python works out before the last value of a generator. In VIR that comes after it.

        The generator may raise, and must not hide something that never ends.
        """

        def calls(e):
            if isinstance(e, dict):
                return e.get("call") in self.lw.endless or any(map(calls, e.values()))
            return isinstance(e, list) and any(map(calls, e))

        if any(calls(v.e) for v in vals):
            raise Refuse(node, "a generator is not supported next to a function with a `while` loop, because it isn't clear which would come first")

    # Built-in functions

    def b_len(self, n):
        if len(n.args) != 1 or n.keywords:
            raise Refuse(n, "`len` takes one argument")
        if self.built_in_name(n.args[0]) == "range":
            return self.length_of_range(n.args[0])

        def one(x):
            a = x.t[0]
            if a[0] == "list":
                return Val({"len": x.e}, (INT,))
            if a[0] in ("tuple", "named") or a[:2] == ("record", "dict"):
                return integer(len(a[-1]))
            if a[0] == "table":
                return integer(len(self.lw.things[a[1]].keys))
            if a[0] == "str":
                return self.worked_out([x], len) or Val({"len": self.any_text(x).e}, (INT,))
            return fails() if a == NONE or a[0] in NUMBERS else gap(f"`len` of a value of type `{show(x.t)}` is not supported")

        return self.each(self.dict_view(n.args[0]) or self.view(n.args[0]), one)

    def b_abs(self, n):
        def one(x):
            if x.t == (FLOAT,):
                return Val(op("f64.abs", x.e), x.t)
            if x.t[0][0] not in NUMBERS:
                return fails() if x.t == (NONE,) else gap(f"`abs` of a value of type `{show(x.t)}` is not supported")
            return self.share(self.whole_number(x), lambda i: Val(choose(op("int.lt", i.e, integer(0).e), op("int.neg", i.e), i.e), (INT,)))

        return self.each(self.plain_args(n, 1)[0], one)

    def b_bool(self, n):
        return boolean(self.truth(self.plain_args(n, 1)[0]))

    def b_int(self, n):
        def one(x):
            if x.t == (FLOAT,):
                return Val(op("f64.to_int", op("f64.trunc", x.e)), (INT,))
            if x.t == (ANY,):
                return self.for_ascii(x, "`int`", lambda: self.each(self.texts("number", x), lambda i: i if i.t == (INT,) else fails()))
            if x.t[0][0] == "str":
                return self.by_name(x, whole_text)
            return self.whole_number(x) if x.t[0][0] in ("int", "bool", "none") else gap(f"`int` of a value of type `{show(x.t)}` is not supported")

        return self.each(self.plain_args(n, 1)[0], one)

    def b_float(self, n):
        if len(n.args) == 1 and isinstance(n.args[0], ast.Constant) and type(n.args[0].value) is str:
            self.saw(n.args[0])
            if not n.args[0].value.isascii():
                return gap("`float` of a text that isn't ASCII is not supported")
            try:
                return number(float(n.args[0].value))
            except ValueError:
                return fails()

        def one(x):
            if x.t[0][0] in NUMBERS:
                return self.to_float(x)
            return fails() if x.t == (NONE,) else gap(f"`float` of a value of type `{show(x.t)}` is not supported")

        return self.each(self.plain_args(n, 1)[0], one)

    def b_round(self, n):
        vals = self.plain_args(n, 1, 2)
        if len(vals) == 2 and vals[1].e != UNIT:
            digits = literal(vals[1])
            if digits is None or digits < 0 or any(a[0] not in ("int", "bool", "none") for a in vals[0].t):
                raise Refuse(n, "`round` to a number of digits is not supported on a float")
            return self.whole_number(vals[0])

        def one(x):
            if x.t == (FLOAT,):
                return self.pick([(op("f64.is_finite", x.e), self.built_in("half_even", x)), (YES, fails())])
            return self.whole_number(x) if x.t[0][0] in ("int", "bool", "none") else gap(f"`round` of a value of type `{show(x.t)}` is not supported")

        return self.each(vals[0], one)

    def b_divmod(self, n):
        def one(vs):
            return self.tupled([self.arithmetic("FloorDiv", *vs, n), self.arithmetic("Mod", *vs, n)])

        return self.shares(self.plain_args(n, 2), one)

    def b_isinstance(self, n):
        if len(n.args) != 2 or n.keywords:
            raise Refuse(n, "`isinstance` takes two arguments")
        self.saw(n.args[1])
        kinds = n.args[1].elts if isinstance(n.args[1], ast.Tuple) else [n.args[1]]
        wanted = set()
        for k in kinds:
            self.saw(k)
            kind, what = self.project.resolve(self.module, k.id, k) if isinstance(k, ast.Name) and k.id not in self.locals else (None, None)
            if kind == "builtin" and what in ("bool", "int", "float", "str", "list", "tuple", "dict"):
                wanted.add(what)
            elif kind in ("class", "constant") and shape(self.project, (kind, what), k).kind != "dict":
                wanted.add(shape(self.project, (kind, what), k).cls)
            else:
                raise Refuse(k, "`isinstance` is only supported with built-in types, dataclasses and named tuples")

        def one(x):
            a = x.t[0]
            table = self.lw.things[a[1]] if a[0] == "table" else None
            mine = {"bool", "int"} if a == BOOL else {a[1], "tuple"} if a[0] == "named" else {a[1]} if a[0] == "record" else {"set" if table.values is None else "dict"} if table else {a[0]}
            return boolean(YES if mine & wanted else NO)

        return self.each(self.view(n.args[0]), one)

    def key(self, n):
        """The function that is given as `key`, if there is one. Python works out which one it is, also if there is nothing to call it with."""
        found = next((w.value for w in n.keywords if w.arg == "key"), None)
        if isinstance(found, ast.Constant):
            self.saw(found)
        return self.callee(found) if found and not (isinstance(found, ast.Constant) and found.value is None) else None

    def extreme(self, n, name, kind):
        options = {w.arg: w.value for w in n.keywords}
        if set(options) - {"default", "key"} or not n.args or len(n.args) > 1 and "default" in options:
            raise Refuse(n, f"`{name}` is only supported with values or one list, and `key` and `default`")
        key, found = self.key(n), "largest" if kind == "Gt" else "smallest"

        def best(xs):
            if not key:
                return self.built_in(found, xs)
            keys = self.keyed(key, xs, n)
            if self.lazy(n.args[0]):
                self.ends_surely(n, [keys])
            return self.share(keys, lambda ks: self.built_in(found + "_by", xs, ks))

        if len(n.args) > 1:

            def use(vs):
                if key:
                    return self.share(self.listed(vs), best)
                top = vs[0]
                for v in vs[1:]:
                    top = self.share(top, lambda b: self.pick([(self.compare(kind, v, b), v), (YES, b)]))
                return top

            return self.shares([self.expr(a) for a in n.args], use)

        def one(xs, *other):
            if not xs.t:
                return fails()
            if not xs.t[0][1]:
                return other[0] if other else fails()
            return self.pick([(op("int.eq", {"len": xs.e}, integer(0).e), other[0] if other else fails()), (YES, best(xs))])

        return self.with_values(n.args[0] if key else self.in_order(n.args[0]), [options["default"]] if "default" in options else [], one)

    def in_order(self, node):
        """The values of a set of constant integers in order, for what gives the same for any order. Everything else stays as it is."""
        t = self.view(node).t if isinstance(node, (ast.Name, ast.Attribute, ast.Set)) and not self.is_iterator(node) else ()
        table = self.lw.things[t[0][1]] if len(t) == 1 and t[0][0] == "table" else None
        if not table or table.values is not None or any(k.t != (INT,) for k in table.keys):
            return node
        return Given(self.listed(sorted(table.keys, key=lambda k: constant_of(k)[0])), node)

    def b_min(self, n):
        return self.extreme(n, "min", "Lt")

    def b_max(self, n):
        return self.extreme(n, "max", "Gt")

    def b_sum(self, n):
        if n.keywords or not 1 <= len(n.args) <= 2:
            raise Refuse(n, "`sum` is called in a way that is not supported")
        made = self.generator(n.args[0])
        if len(n.args) == 1 and made:
            v = self.comprehension(made, "sum")
        else:

            def use(xs, start=integer(0)):
                if any(has(a[1], "str", "list", "tuple", *PARTS) for a in xs.t) or has(start.t, "str", "list", "tuple", *PARTS):
                    raise Refuse(n, "`sum` is only supported on integers")
                return self.built_in("total", xs, start)

            v = self.with_values(self.in_order(n.args[0]), n.args[1:], use)
        if has(v.t, "float"):
            raise Refuse(n, "how `sum` rounds floats differs between Python versions. Add them in a loop instead")
        return v

    def quantifier(self, n, kind, name):
        if len(n.args) != 1 or n.keywords:
            raise Refuse(n, f"`{kind}` takes one argument")
        if self.lazy(n.args[0]):
            return self.comprehension(self.generator(n.args[0]) or self.all_of(n.args[0], ast.GeneratorExp), kind)
        return self.built_in(name, self.values(n.args[0]))

    def b_any(self, n):
        return self.quantifier(n, "any", "some")

    def b_all(self, n):
        return self.quantifier(n, "all", "every")

    def b_next(self, n):
        if n.keywords or not 1 <= len(n.args) <= 2:
            raise Refuse(n, "`next` takes an iterator, and maybe a value for when it has ended")
        made = self.generator(n.args[0])
        if not made and not self.is_iterator(n.args[0]):
            raise Refuse(n, "`next` is only supported on an iterator that is made in the same place, as in `next(iter(xs))`")
        # A tuple with the value, or `None`.
        found = self.comprehension(made or self.all_of(n.args[0], ast.GeneratorExp), "first")
        other = [self.expr(a) for a in n.args[1:]]
        if self.lazy(n.args[0]):
            self.ends_surely(n, other)
        if not other:
            self.stops = True

        def one(vs):
            return self.each(vs[0], lambda x: self.elements(x)[0] if x.t != (NONE,) else vs[1] if other else fails())

        return self.shares([found, *other], one)

    def b_list(self, n):
        if n.keywords or len(n.args) > 1:
            raise Refuse(n, "`list` takes one argument")
        return self.values(n.args[0]) if n.args else self.listed([])

    def b_tuple(self, n):
        if n.keywords or len(n.args) > 1:
            raise Refuse(n, "`tuple` takes one argument")
        if not n.args:
            return self.tupled([])
        if isinstance(n.args[0], (ast.List, ast.Tuple)):
            self.saw(n.args[0])
            return self.tupled([self.expr(x) for x in n.args[0].elts])

        def one(x):
            if x.t[0][0] in ("tuple", "named"):
                return self.plain(x)
            return fails() if x.t[0] == NONE or x.t[0][0] in NUMBERS else gap("a tuple of any length is not supported as a value. Use a list")

        return self.each(self.view(n.args[0]), one)

    def b_sorted(self, n):
        if len(n.args) != 1:
            raise Refuse(n, "`sorted` takes one list")
        return self.sort(n.args[0] if self.key(n) else self.in_order(n.args[0]), n)

    def sort(self, xs, n, busy=None):
        """`sorted(xs)`, or with `busy` what a list of that name becomes when it is sorted. Then `xs` is its value."""
        options = {w.arg: w.value for w in n.keywords}
        if set(options) - {"key", "reverse"}:
            raise Refuse(n, "only `key` and `reverse` are supported when sorting")
        key, backwards = self.key(n), [options["reverse"]] if "reverse" in options else []

        def use(xs, backwards=boolean(NO)):
            if backwards.t != (BOOL,):
                raise Refuse(n, "`reverse` is only supported as a bool. Python versions differ about other values")
            if not xs.t:
                return fails()
            return self.share(self.keyed(key, xs, n, busy), lambda ks: done(xs, ks, backwards)) if key else done(xs, xs, backwards)

        def done(xs, by, backwards):
            t = by.t[0][1] if by.t else ()
            if [a[0] for a in t] != ["str"] and any(a[0] not in NUMBERS and not (a[0] == "tuple" and all(f and all(x in (INT, BOOL) for x in f) for f in a[1])) for a in t):
                raise Refuse(n, "sorting is only supported by numbers, by texts, and by tuples of integers")
            v = self.built_in("ordered_by", xs, by, backwards) if key else self.built_in("ordered", xs, backwards)
            if not has_atom(t, "float"):
                return v
            nan = self.built_in("some", self.built_in("nans", by))
            return self.pick([(nan.e, gap("where NaN ends up when sorting is not supported")), (YES, v)])

        return self.shares([xs, *map(self.expr, backwards)], lambda vs: use(*vs)) if busy else self.with_values(xs, backwards, use)

    def bisect(self, n, name):
        nodes = self.bind(n, ["a", "x", "lo", "hi", "key"], 4, ["a", "x"])
        if self.key(n):
            raise Refuse(n, f"`{name}` with a `key` is not supported")
        nodes.pop("key", None)

        def use(vs):
            given = dict(zip(nodes, vs))
            low, high = given.get("lo", integer(0)), given.get("hi", NOTHING)
            # The versions in C and in Python differ about these.
            strange = gap(f"`{name}` is only supported on a list or a tuple, with bounds inside it")
            if not all(v.t for v in vs):
                return fails()
            if any(a not in (INT, BOOL) for a in low.t) or any(a not in (INT, BOOL, NONE) for a in high.t):
                return strange

            def one(xs, high):
                if xs.t[0][0] not in ("list", "tuple"):
                    return strange
                return self.share(self.sequence(xs, n), lambda xs: found(xs, Val({"len": xs.e}, (INT,)) if high.t == (NONE,) else high))

            def found(xs, high):
                def look(vs):
                    low, high = vs
                    fits = both(op("int.lt", low.e, integer(HUGE).e), both(op("int.le", integer(0).e, high.e), op("int.le", high.e, {"len": xs.e})))
                    return self.pick([(op("int.lt", low.e, integer(0).e), fails()), (fits, self.built_in(name, xs, given["x"], low, high)), (YES, strange)])

                return self.shares([self.whole_number(low), self.whole_number(high)], look)

            return self.pairs(given["a"], high, one)

        return self.shares([self.view(x) for x in nodes.values()], use)

    # The `math` module

    def real(self, n, use, count=1):
        """A function that turns its arguments into floats."""

        def one(x):
            if x.t[0][0] in NUMBERS:
                return self.to_float(x)
            return fails() if x.t == (NONE,) else gap(f"`{ast.unparse(n.func)}` of a value of type `{show(x.t)}` is not supported")

        def convert(vs):
            return self.shares([self.each(v, one) for v in vs], lambda vs: use(*vs) if all(v.t for v in vs) else fails())

        return self.shares(self.plain_args(n, count), convert)

    def to_whole(self, n, how):
        def one(x):
            if x.t == (FLOAT,):
                return Val(op("f64.to_int", op(how, x.e)), (INT,))
            return self.whole_number(x) if x.t[0][0] in ("int", "bool", "none") else gap(f"`{ast.unparse(n.func)}` of a value of type `{show(x.t)}` is not supported")

        return self.each(self.plain_args(n, 1)[0], one)

    def wholes(self, vals, n, use):
        """`use` of whole numbers. The functions that take these raise for anything else."""

        def one(x):
            return self.whole_number(x) if x.t[0][0] in ("int", "bool") else fails() if x.t[0] in (NONE, FLOAT) else gap(f"`{ast.unparse(n.func)}` of a value of type `{show(x.t)}` is not supported")

        return self.shares([self.each(v, one) for v in vals], lambda vs: use(*vs) if all(v.t for v in vs) else fails())

    def m_gcd(self, n):
        def use(*vs):
            out = integer(0)
            for v in vs:
                out = self.built_in("gcd", out, v)
            return out

        return self.wholes(self.plain_args(n, 0, 9), n, use)

    def m_isqrt(self, n):
        return self.wholes(self.plain_args(n, 1), n, lambda x: self.pick([(op("int.lt", x.e, integer(0).e), fails()), (YES, self.built_in("isqrt", x))]))

    def m_prod(self, n):
        if len(n.args) != 1 or [w.arg for w in n.keywords] not in ([], ["start"]):
            raise Refuse(n, "`math.prod` is called in a way that is not supported")

        def use(xs, start=integer(1)):
            if start.t != (INT,) or any(has(a[1], "float", "none", "str", "list", "tuple", *PARTS) for a in xs.t):
                raise Refuse(n, "`math.prod` is only supported on integers")
            return self.built_in("product", xs, start)

        return self.with_values(n.args[0], [w.value for w in n.keywords], use)

    def m_floor(self, n):
        return self.to_whole(n, "f64.floor")

    def m_ceil(self, n):
        return self.to_whole(n, "f64.ceil")

    def m_trunc(self, n):
        return self.to_whole(n, "f64.trunc")

    def m_sqrt(self, n):
        return self.real(n, lambda x: self.pick([(op("f64.lt", x.e, number(0.0).e), fails()), (YES, Val(op("f64.sqrt", x.e), (FLOAT,)))]))

    def m_fabs(self, n):
        return self.real(n, lambda x: Val(op("f64.abs", x.e), (FLOAT,)))

    def m_isnan(self, n):
        return self.real(n, lambda x: boolean(op("f64.is_nan", x.e)))

    def m_isfinite(self, n):
        return self.real(n, lambda x: boolean(op("f64.is_finite", x.e)))

    def m_isinf(self, n):
        return self.real(n, lambda x: boolean(op("f64.eq", op("f64.abs", x.e), number(math.inf).e)))

    def m_copysign(self, n):
        def use(x, y):
            size = Val(op("f64.abs", x.e), (FLOAT,))
            minus = {"or": [op("f64.lt", y.e, number(0.0).e), op("f64.same", y.e, number(-0.0).e)]}
            signed = self.share(size, lambda s: Val(choose(minus, op("f64.neg", s.e), s.e), (FLOAT,)))
            return self.pick([(op("f64.is_nan", y.e), gap("the sign of NaN is not supported")), (YES, signed)])

        return self.real(n, use, 2)


def bug(e):
    """What to say about an error of the translator itself. It only concerns the function that it happened in."""
    at = e.__traceback__
    while at.tb_next:
        at = at.tb_next
    return f"this is a bug in holdsup, please report it: {type(e).__name__}: {e} ({os.path.basename(at.tb_frame.f_code.co_filename)}:{at.tb_lineno})"


def loop_names(comprehension):
    return {x.id for g in comprehension.generators for x in ast.walk(g.target) if isinstance(x, ast.Name) and isinstance(x.ctx, ast.Store)}


def own_names(fn):
    """The names that belong to a function or a lambda."""
    a = fn.args
    params = {p.arg for p in (*a.posonlyargs, *a.args, a.vararg, *a.kwonlyargs, a.kwarg) if p}
    return params | {*stores([fn.body] if isinstance(fn, ast.Lambda) else fn.body)}


def names_used(node):
    """The names in a piece of code, except the ones that belong to a comprehension or a function inside it."""
    if isinstance(node, ast.Name):
        return {node.id}
    if isinstance(node, (*FUNCTIONS, ast.Lambda)):
        inside, own = [node.body] if isinstance(node, ast.Lambda) else node.body, own_names(node)
        outside = [d for d in (*node.args.defaults, *node.args.kw_defaults) if d]
    else:
        inside, own, outside = ast.iter_child_nodes(node), set(), []
        if isinstance(node, COMPREHENSIONS):
            own, outside = loop_names(node), [node.generators[0].iter]
    return set().union(*map(names_used, inside)) - own | set().union(*map(names_used, outside))


def mixed_up(roots, own):
    """A variable that Python takes for another one with the same name, and the code around both. Or `None`. `own` are the names of the function.

    From 3.12 on, comprehensions are a part of the function around them. If one of them has a loop variable `x`, an `x` from
    further out that is used next to it is lost (a `NameError`), or gets the value of the loop variable. In 3.12.0 to 3.12.3, that
    can also be a global name or a built-in function. It doesn't matter which Python runs now: the code can run in another one.
    """
    inside = lambda nodes, kinds: [x for n in nodes for x in ast.walk(n) if isinstance(x, kinds)]
    names = lambda f, nodes: set().union(*map(f, nodes))

    def rest(c):
        """What a comprehension uses in its own scope, of what is defined outside."""
        first = c.generators[0]
        return names(names_used, [*([c.key, *([c.value] if c.value else [])] if isinstance(c, ast.DictComp) else [c.elt]), *first.ifs, *c.generators[1:]]) - loop_names(c)

    # A generator still is a function of its own.
    functions, moved = (*FUNCTIONS, ast.Lambda), (ast.ListComp, ast.SetComp, ast.DictComp)
    for nodes, free, me in [(roots, names(names_used, roots) - own, None), *(([n], names_used(n), n) for n in inside(roots, (*functions, *COMPREHENSIONS)))]:
        others = [c for c in inside(nodes, COMPREHENSIONS) if c is not me]
        found = free & names(loop_names, [c for c in others if isinstance(c, moved)]) & (names(names_used, inside(nodes, functions)) | names(rest, others))
        if isinstance(me, COMPREHENSIONS):
            found |= rest(me) & names(loop_names, inside([me.generators[0].iter], moved))
        if found:
            return min(found), nodes[0]
    return None


def unsupported(what):
    return f"`{'.'.join(map(str, what))}` is not supported. Only some of Python's standard library is"


def has_atom(t, kind):
    return any(a[0] == kind for a in t)


def printable(text):
    """Text without halves of characters, which JSON can't hold."""
    return text.encode("utf-8", "replace").decode()


def first_named(node):
    """The `:=` that Python comes to first in this expression, and the expression with its name in that place. Or `None`, and the expression."""
    if isinstance(node, ast.NamedExpr):
        return node, ast.copy_location(ast.Name(node.target.id, ast.Load()), node)
    field = {ast.Compare: "left", ast.BinOp: "left", ast.UnaryOp: "operand", ast.BoolOp: "values"}.get(type(node))
    if not field:
        return None, node
    first = getattr(node, field)
    found, inner = first_named(first[0] if field == "values" else first)
    if not found:
        return None, node
    changed = [inner, *first[1:]] if field == "values" else inner
    return found, ast.copy_location(type(node)(**{**{f: getattr(node, f) for f in node._fields}, field: changed}), node)


def whole_text(s):
    """`int` of a text."""
    if not s.isascii():
        # Which characters are digits depends on the version of Python.
        return gap("`int` of a text that isn't ASCII is not supported")
    try:
        return integer(int(s))
    except ValueError:
        return fails()


def deep(template):
    """Whether `template.format(...)` can look into its arguments, as `"{0.name}"` does."""
    try:
        return any(name and ("." in name or "[" in name) or spec and deep(spec) for _, name, spec, _ in string.Formatter().parse(template))
    except ValueError:  # and Python raises it too
        return False


def generic(node, use):
    """Checks that the `T` in `def f[T]` is only used in annotations, because it hides other things of that name."""
    hidden = {t.name for t in getattr(node, "type_params", [])}
    for s in node.body:
        used = s.value if isinstance(s, ast.AnnAssign) else s
        if hidden and used and hidden & {x.id for x in ast.walk(used) if isinstance(x, ast.Name)}:
            raise Refuse(use, "a type parameter is only supported in annotations")


def private(node):
    """Whether this uses a name such as `__x`, which means `_C__x` inside a class `C`."""
    parts = (v for n in ast.walk(node) if not isinstance(n, ast.Constant) for _, v in ast.iter_fields(n))
    names = (x for v in parts for x in (v if isinstance(v, list) else [v]) if isinstance(x, str))
    return any(x.startswith("__") and not x.endswith("__") for x in names)


def atoms(t):
    return {a for a in t} | {b for a in t for f in parts_of(a) for b in atoms(f)}


def parts_of(a):
    """The types inside an atom."""
    return [a[1]] if a[0] == "list" else [t for _, t in fields(a)] if a[0] in ("tuple", *PARTS) else []


def room(t, left):
    """What is left of a limit after counting the atoms in a type, or a negative number."""
    for a in t:
        left -= 1
        for f in parts_of(a):
            if left < 0:
                return left
            left = room(f, left)
    return left


def fixed(e):
    """Whether an expression is the same wherever it is worked out."""
    if isinstance(e, dict):
        return not e.keys() & {"var", "call", "gap"} and all(map(fixed, e.values()))
    return not isinstance(e, list) or all(map(fixed, e))


def constant_of(v):
    """The Python value of an expression that is written out, in a tuple of its own, or `None`. NaN is only equal to itself as an object."""
    if len(v.t) != 1:
        return None
    a = v.t[0]
    if a == NONE:
        return (None,) if v.e == UNIT else None
    if a[0] == "tuple":
        parts = [constant_of(x) for x in v.items] if v.items is not None else [None]
        return None if None in parts else (tuple(x for x, in parts),)
    if a[0] == "str":
        return (a[1][0],) if a != ANY and len(a[1]) == 1 else None
    if a == INT:
        return None if literal(v) is None else (literal(v),)
    if a == BOOL:
        return (v.e["bool"],) if "bool" in v.e else None
    if a == FLOAT and "f64" in v.e:
        x = struct.unpack(">d", bytes.fromhex(v.e["f64"][2:]))[0]
        return (x,) if x == x else None
    return None


def is_outside(project, module, node, source, name):
    """Whether this is `name` from one of these modules."""
    if isinstance(node, ast.Attribute) and isinstance(node.value, ast.Name):
        return node.attr == name and project.resolve(module, node.value.id, node) in [("outside module", s) for s in source]
    return isinstance(node, ast.Name) and project.resolve(module, node.id, node) in [("outside", (s, name)) for s in source]


def enum_value(body, module, c, name, use):
    """What `Class.name.value` is, for a class that only gives its members plain values."""
    project, values = body.project, {}
    enum = lambda node, name: is_outside(project, module, node, ["enum"], name)
    # `class Color(str, Enum)`
    base = c.bases[0].id if len(c.bases) == 2 and isinstance(c.bases[0], ast.Name) and enum(c.bases[1], "Enum") and project.resolve(module, c.bases[0].id, use) in [("builtin", "str"), ("builtin", "int")] else None
    for s in c.body:
        plain = isinstance(s, ast.Assign) and len(s.targets) == 1 and isinstance(s.targets[0], ast.Name) and not s.targets[0].id.startswith("_") and s.targets[0].id not in ("value", "name", *values)
        x = s.value.operand if plain and isinstance(s.value, ast.UnaryOp) and isinstance(s.value.op, ast.USub) else s.value if plain else None
        before = [ast.literal_eval(v) for v in values.values()]
        if isinstance(x, ast.Call) and x is s.value and not x.args and not x.keywords and enum(x.func, "auto") and base != "str" and all(type(v) is int for v in before) and before == sorted(before):
            # One more than the last one, which is also the largest one. Python versions differ about anything else.
            values[s.targets[0].id] = body.lw.made.setdefault((x, "auto"), ast.copy_location(ast.Constant(before[-1] + 1 if before else 1), x))
        elif isinstance(x, ast.Constant) and type(x.value) in ((int,) if x is not s.value else (int, float, str, bool)):
            values[s.targets[0].id] = s.value
        elif not (isinstance(s, ast.Pass) or isinstance(s, ast.Expr) and isinstance(s.value, ast.Constant) or isinstance(s, ast.FunctionDef) and not s.decorator_list and not s.name.startswith("_") and s.name not in ("value", "name")):
            raise Refuse(use, f"`{c.name}` has more than members with plain values, which is not supported for an `Enum`")
    kinds = {type(ast.literal_eval(x)) for x in values.values()}
    fine = len(c.bases) == 1 and (enum(c.bases[0], "Enum") or kinds <= {int}) or base and kinds <= {{"str": str, "int": int}[base]}
    if not all(enum(d, "unique") for d in c.decorator_list) or c.keywords or name not in values or not fine:
        raise Refuse(use, f"`{c.name}.{name}` is not a member with a plain value of an `Enum` whose only decorator is `unique`")
    # A member with the value of an earlier one is only a second name for that one: `B = True` after `A = 1` has the value 1.
    found = ast.literal_eval(values[name])
    values[name] = next(x for x in values.values() if ast.literal_eval(x) == found)
    project.use(module, c.name, "enum", [name, ast.unparse(values[name])])
    return body.lw.constant(module, values[name], use)


def shape(project, found, use):
    """What a dataclass, a named tuple or a TypedDict looks like."""
    kind, (module, c) = found
    if kind == "constant":
        names, defaults = named_fields(project, module, c, use)
        return Shape("named", f"{module.name}.{c.args[0].value}", names, defaults, module)
    names, defaults = dataclass_fields(project, module, c, use)
    if names is None:
        return Shape("dict", "dict", None, {}, module)
    return Shape("named" if c.bases else "record", f"{module.name}.{c.name}", names, defaults, module)


def named_fields(project, module, call, use):
    """The fields of `namedtuple("P", "x y")` and their defaults."""
    if not isinstance(call, ast.Call) or not is_outside(project, module, call.func, ["collections"], "namedtuple"):
        raise Refuse(use, f"`{ast.unparse(use)}` is not a dataclass, a named tuple or a TypedDict that can be read")
    given = [x.value if isinstance(x, ast.Constant) else [y.value if isinstance(y, ast.Constant) else None for y in x.elts] if isinstance(x, (ast.List, ast.Tuple)) else None for x in call.args]
    names = given[1].replace(",", " ").split() if len(given) == 2 and type(given[1]) is str else given[1] if len(given) == 2 else None
    rest = {w.arg: w.value for w in call.keywords}
    fine = lambda x: type(x) is str and x.isidentifier() and not x.startswith("_") and not keyword.iskeyword(x)
    if not isinstance(names, list) or not fine(given[0]) or not all(map(fine, names)) or len(set(names)) < len(names) or set(rest) - {"defaults"} or not isinstance(rest.get("defaults", ast.Tuple([])), (ast.Tuple, ast.List)):
        raise Refuse(use, "`namedtuple` is only supported with plain names, and with `defaults` that are written out")
    values = rest["defaults"].elts if rest else []
    if len(values) > len(names):
        raise Refuse(use, "there are more defaults than fields")
    places = [n for n, p in module.bindings.items() if any(getattr(s, "value", None) is call for s, _ in p)]
    if places != [given[0]]:
        raise Refuse(use, "a named tuple is only supported in a variable with its own name")
    project.use(module, places[0], "namedtuple", [ast.unparse(call), names])
    return names, dict(zip(names[len(names) - len(values) :], values))


def dataclass_fields(project, module, c, use):
    """The fields of a dataclass or a `NamedTuple` and their defaults, or `(None, {})` for a TypedDict."""
    outside = lambda node, source, name: is_outside(project, module, node, source, name)
    typed = ("typing", "typing_extensions")
    if len(c.bases) == 1 and not c.decorator_list and outside(c.bases[0], typed, "TypedDict"):
        project.use(module, c.name, "class", [c.lineno, None])
        return None, {}
    named = len(c.bases) == 1 and not c.decorator_list and not c.keywords and outside(c.bases[0], typed, "NamedTuple")
    made = c.decorator_list[0] if len(c.decorator_list) == 1 else None
    options = made.keywords if isinstance(made, ast.Call) and not made.args else []
    if not named and (not made or not outside(made.func if isinstance(made, ast.Call) else made, ["dataclasses"], "dataclass") or c.bases or c.keywords):
        raise Refuse(use, f"`{c.name}` is not a plain dataclass, `NamedTuple` or `TypedDict`")
    if any(o.arg not in ("frozen", "slots") for o in options):
        raise Refuse(use, "only `frozen` and `slots` are supported as options of a dataclass")
    generic(c, use)
    names, defaults, methods = [], {}, {}
    for s in c.body:
        if isinstance(s, ast.Pass) or isinstance(s, ast.Expr) and isinstance(s.value, ast.Constant):
            continue
        if isinstance(s, ast.FunctionDef) and s.name not in methods and (not s.name.startswith("_") or s.name in ("__str__", "__repr__", "__format__")):
            # Other special methods could change what the operators do.
            plain = lambda d: isinstance(d, ast.Name) and project.resolve(module, d.id, d) in [("builtin", x) for x in ("property", "staticmethod", "classmethod")]
            if not all(map(plain, s.decorator_list)):
                raise Refuse(use, f"`{c.name}` has a method with a decorator, which can change the class")
            methods[s.name] = (module, s)
            continue
        if not isinstance(s, ast.AnnAssign) or not isinstance(s.target, ast.Name) or s.target.id.startswith("__"):
            raise Refuse(use, f"`{c.name}` has more than plain fields, which is not supported")
        text = ast.unparse(s.annotation)
        if any(w in text for w in ("ClassVar", "InitVar", "KW_ONLY")) or s.target.id in names:
            raise Refuse(use, f"the field `{s.target.id}` of `{c.name}` is not a plain field")
        value = s.value
        if isinstance(value, ast.Call) and not named and outside(value.func, ["dataclasses"], "field") and not value.args and [w.arg for w in value.keywords] == ["default"]:
            value = value.keywords[0].value
        if isinstance(value, ast.Call):
            raise Refuse(use, f"the field `{s.target.id}` of `{c.name}` has options or a default that is worked out, which is not supported")
        names.append(s.target.id)
        if value:
            defaults[s.target.id] = value
    if {*names} & {*methods} or named and any(n.startswith("_") for n in names):
        raise Refuse(use, f"`{c.name}` has a field that can't be told from something else")
    # Python looks these up inside the class first, where the same names can mean something else.
    for d in [*defaults.values(), *(d for _, m in methods.values() for d in defaults_of(m.args).values())]:
        if private(d) or {x.id for x in ast.walk(d) if isinstance(x, ast.Name)} & {*names, *methods}:
            raise Refuse(use, f"`{c.name}` has a default that uses a name of the class itself, which is not supported")
    project.methods.update({(f"{module.name}.{c.name}", n): m for n, m in methods.items()})
    project.owners.update({m: f"{c.name}.{n}" for n, (_, m) in methods.items()})
    project.use(module, c.name, "class", [c.lineno, names])
    return names, defaults


def annotated(project, module, node):
    """The type that an annotation promises. Python doesn't enforce it, so nothing is ever proven with this."""
    again = lambda n: annotated(project, module, n)
    if isinstance(node, ast.Constant) and node.value is None:
        return (NONE,)
    if isinstance(node, ast.Constant) and isinstance(node.value, str):
        try:
            return again(ast.parse(node.value, mode="eval").body)
        except (SyntaxError, ValueError):
            raise Refuse(node, "this annotation can't be read")
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.BitOr):
        return join(again(node.left), again(node.right))
    head, items = node, None
    if isinstance(node, ast.Subscript):
        head, items = node.value, node.slice.elts if isinstance(node.slice, ast.Tuple) else [node.slice]
    kind = what = None
    if isinstance(head, ast.Name):
        kind, what = project.resolve(module, head.id, head)
    elif isinstance(head, ast.Attribute) and isinstance(head.value, ast.Name):
        kind, what = project.resolve(module, head.value.id, head)
        kind, what = project.member(what, head.attr, head) if kind == "module" else ("outside", (what, head.attr))
    if kind == "constant" and items is None:
        return annotated(project, *what)
    if kind == "class" and items is None:
        made = shape(project, (kind, what), node)
        types = {s.target.id: annotated(project, what[0], s.annotation) for s in what[1].body if isinstance(s, ast.AnnAssign)}
        return (("record" if made.kind == "dict" else made.kind, made.cls, tuple((n, types[n]) for n in made.names or sorted(types))),)
    name = what if kind == "builtin" else what[1] if kind == "outside" and what[0] in ("typing", "typing_extensions") else None
    if items is None and name in NUMBERS:
        return ((name,),)
    if items is None and name == "str":
        return (ANY,)
    if items and name in ("list", "List"):
        return (("list", again(items[0])),)
    if items and name in ("tuple", "Tuple"):
        return (("tuple", tuple(map(again, items))),)
    if items and name in ("Optional", "Union"):
        return join(*map(again, items), *([(NONE,)] if name == "Optional" else []))
    if items and name == "Literal" and all(isinstance(x, ast.Constant) and type(x.value) is str for x in items):
        return (("str", tuple(sorted({x.value for x in items}))),)
    raise Refuse(node, "this annotation is not supported")
