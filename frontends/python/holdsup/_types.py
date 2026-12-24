"""The types that the translator works with, and how they map to VIR (docs/VIR.md).

A type is a tuple of *atoms*, the kinds of value that an expression can have. Most have one. The empty tuple is the type of
an expression that never gives a value, because it always fails.

    ("unbound",)  ("none",)  ("bool",)  ("int",)  ("float",)
    ("str", ("a", "b"))                       one of these exact strings
    ("list", T)
    ("tuple", (T, ...))
    ("record", CLASS, ((name, T), ...))       a dataclass, or a dict with these keys when CLASS is "dict"
    ("named", CLASS, ((name, T), ...))        a named tuple
    ("function", NAME, ((name, T), ...))      this one function, with the variables around it that it uses
    ("table", NAME, ())                       this one dict or set of constants
"""

import os
from typing import Any

UNBOUND, NONE, BOOL, INT, FLOAT = ("unbound",), ("none",), ("bool",), ("int",), ("float",)
EMPTY = (UNBOUND, NONE)

# How many items a list that the code builds can hold before the result is only bounded.
CAPACITY = 64


def key(a):
    """Atoms with the same key are merged into one."""
    if a[0] == "tuple":
        return f"tuple{len(a[1])}"
    if a[0] in PARTS:
        # A name can have a `/` in it, as in `{"a/b": 1}`.
        return "/".join(n.replace("~", "~0").replace("/", "~1") for n in (a[0], a[1], *(n for n, _ in a[2])))
    return a[0]


ORDER = ["unbound", "none", "bool", "int", "float", "str", "list", "tuple", "record", "named", "function", "table"]
# The atoms that have parts with names.
PARTS = ("record", "named", "function", "table")


def join(*types: Any) -> Any:
    """The smallest type that includes them all."""
    out = {}
    for t in types:
        for a in t:
            k = key(a)
            out[k] = merge(out[k], a) if k in out else a
    return tuple(sorted(out.values(), key=lambda a: (ORDER.index(a[0]), key(a))))


def merge(a, b):
    if a == b:
        return a
    if a[0] == "str":
        return ("str", tuple(sorted({*a[1], *b[1]})))
    if a[0] == "list":
        return ("list", join(a[1], b[1]))
    if a[0] == "tuple":
        return ("tuple", tuple(map(join, a[1], b[1])))
    return (a[0], a[1], tuple((n, join(x, y)) for (n, x), (_, y) in zip(a[2], b[2])))


def fields(a):
    """A tuple's or record's fields as VIR sees them."""
    return [(str(i), t) for i, t in enumerate(a[1])] if a[0] == "tuple" else list(a[2])


def absent(t: Any) -> Any:
    """The atom that an `option` leaves out, if the type is written as an `option`."""
    return next((a for a in t if a in EMPTY), None) if len(t) == 2 else None


def vir_atom(a):
    if a in EMPTY:
        return "unit"
    if a[0] == "float":
        return "f64"
    if a[0] == "str":
        return {"union": [[v, "unit"] for v in a[1]]}
    if a[0] == "list":
        return {"array": {"elem": vir(a[1]), "max": CAPACITY}}
    if a[0] in ("tuple", *PARTS):
        return {"record": [[n, vir(t)] for n, t in fields(a)]}
    return a[0]


def vir(t):
    if not t:
        return "unit"
    if len(t) == 1:
        return vir_atom(t[0])
    if absent(t):
        return {"option": vir_atom(next(a for a in t if a != absent(t)))}
    return {"union": [[key(a), vir_atom(a)] for a in t]}


def has(t, *kinds):
    """Whether a value of the type can be, or can hold, one of these kinds."""
    inner = lambda a: [a[1]] if a[0] == "list" else [f for _, f in fields(a)] if a[0] in ("tuple", *PARTS) else []
    return any(a[0] in kinds or any(has(f, *kinds) for f in inner(a)) for a in t)


def show(t):
    def one(a):
        if a[0] == "str":
            return " | ".join(map(repr, a[1]))
        if a[0] == "list":
            return f"list[{show(a[1])}]" if a[1] else "list"
        if a[0] == "tuple":
            return f"tuple[{', '.join(map(show, a[1]))}]"
        if a[0] in PARTS:
            return f"the function or class {a[1].rsplit('#', 1)[-1]}" if a[0] == "function" else "dict or set of constants" if a[0] == "table" else a[1].rsplit(".", 1)[-1]
        return "None" if a == NONE else a[0]

    return " | ".join(map(one, t)) or "nothing"


class Unexpected(Exception):
    """A value that is not of the type that the translation says it has."""


def encode(v, t):
    """A Python value of type `t` as JSON, as in protocol/PROTOCOL.md."""
    for a in t:
        if matches(v, a):
            break
    else:
        raise Unexpected(f"{type(v).__name__} instead of {show(t)}")
    e = encode_atom(v, a)
    return e if len(t) == 1 or absent(t) else {"variant": key(a), "value": e}


def matches(v, a):
    kind = a[0]
    if kind == "named":
        return f"{type(v).__module__}.{type(v).__qualname__}" == a[1] and isinstance(v, tuple) and len(v) == len(a[2])
    if kind == "record":
        names = [n for n, _ in a[2]]
        if a[1] == "dict":
            return type(v) is dict and sorted(v) == names
        c = type(v)
        return f"{c.__module__}.{c.__qualname__}" == a[1] and sorted(vars(v) if hasattr(v, "__dict__") else c.__slots__) == sorted(names)
    if kind == "none":
        return v is None
    wanted = {"bool": bool, "int": int, "float": float, "str": str, "list": list, "tuple": tuple}.get(kind)
    return type(v) is wanted and (kind != "str" or v in a[1]) and (kind != "tuple" or len(v) == len(a[1]))


def encode_atom(v, a):
    kind = a[0]
    if kind == "int":
        return v if abs(v) <= 2**53 else str(v)
    if kind == "float":
        if v != v:
            return "NaN"
        if v in (float("inf"), float("-inf")):
            return "Infinity" if v > 0 else "-Infinity"
        return "-0" if v == 0 and str(v)[0] == "-" else v
    if kind == "list":
        return [encode(x, a[1]) for x in v]
    if kind == "named":
        return {n: encode(x, t) for x, (n, t) in zip(v, a[2])}
    if kind == "tuple" and v:
        return [encode(x, t) for x, t in zip(v, a[1])]
    if kind in ("tuple", "record"):
        return {n: encode(v[n] if a[1] == "dict" else getattr(v, n), t) for n, t in (a[2] if kind == "record" else [])}
    return v


def names_of(file):
    """The names that a module in this file can be imported by, from the shortest one."""
    parts = os.path.splitext(file)[0].split(os.sep)
    if parts[-1] == "__init__":
        del parts[-1]
    out = []
    for i in range(len(parts) - 1, -1, -1):
        if not parts[i].isidentifier():
            break
        out.append(".".join(parts[i:]))
    return out
