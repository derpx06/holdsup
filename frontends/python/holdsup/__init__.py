"""The library that `*_proof.py` files import.

Importing a proof file records its contracts here, for the runner. The checker reads the same files as text, builds the same
ranges from what it reads, and refuses to go on if the two differ.
"""

from __future__ import annotations

import dataclasses
import struct
import sys
import typing
from collections.abc import Callable, Mapping
from typing import Any, Generic, TypeVar, overload

from . import _types as ty

__all__ = ["contract", "ints", "floats", "bools", "one_of", "texts", "lists", "tuples", "record", "optional", "Range"]

T = TypeVar("T")
S = TypeVar("S", bound=str)


class Range(Generic[T]):
    """The values that one input can have. Make one with `ints`, `floats`, `lists` and so on."""

    def __init__(self, vir: Any, type: Any, make: Callable[[Any], T], longest: int = 0) -> None:
        self._vir = vir
        self._type = type
        self._make = make
        self._longest = longest


def ints(min: int | None = None, max: int | None = None) -> Range[int]:
    """Integers from `min` to `max`, both included. Leave one out to have no limit on that side."""
    for x in (min, max):
        if x is not None and type(x) is not int:
            raise ValueError("`ints` needs whole numbers")
    return Range({"int_range": [None if x is None else str(x) for x in (min, max)]}, (ty.INT,), int)


@overload
def floats() -> Range[float]: ...
@overload
def floats(min: float, max: float) -> Range[float]: ...
def floats(min: float | None = None, max: float | None = None) -> Range[float]:
    """Every `float`, including NaN and the infinities. With bounds: every finite float between them."""
    if min is None and max is None:
        return Range({"f64_any": True}, (ty.FLOAT,), float)
    if type(min) not in (int, float) or type(max) not in (int, float):
        raise ValueError("`floats` needs two bounds, or none")
    bounds = [float(min), float(max)]  # type: ignore[arg-type]
    if bounds != [min, max] or any(b - b != 0 for b in bounds):
        raise ValueError("the bounds must be finite, and exact as floats. For every float, write `floats()`")
    return Range({"f64_range": ["0x" + struct.pack(">d", b).hex() for b in bounds]}, (ty.FLOAT,), float)


def bools() -> Range[bool]:
    return Range({"bool_any": True}, (ty.BOOL,), bool)


def one_of(*values: S) -> Range[S]:
    """One of these exact strings."""
    if not values or not all(type(v) is str for v in values):
        raise ValueError("`one_of` takes one or more strings")
    names = tuple(sorted(set(values)))
    return Range({"union_of": [[n, {"unit_any": True}] for n in names]}, (("str", names),), lambda j: j)


def texts(*, max: int, min: int = 0, first: str = "\0", last: str = "\U0010ffff") -> Range[str]:
    """Texts of `min` to `max` characters, each from `first` to `last`. A proof says nothing about other ones.

    Without `first` and `last`, every character is allowed, also halves of characters (lone surrogates). `upper`, `isalnum`, `int` and some
    others can only be proven for ASCII, as in `texts(max=20, first=" ", last="~")`.
    """
    if not all(type(x) is int and 0 <= x <= ty.TEXT_SIZE for x in (min, max)):
        raise ValueError(f"the sizes of a text must be whole numbers from 0 to {ty.TEXT_SIZE}")
    if not all(type(c) is str and len(c) == 1 for c in (first, last)):
        raise ValueError("`first` and `last` must be one character each")
    if first > last:
        raise ValueError("`first` comes after `last`, so no character would be allowed")
    make = lambda j: "".join(map(chr, j))
    return Range({"array_of": {"int_range": [str(ord(first)), str(ord(last))]}, "min": min, "max": max, "text": True}, (("str", None),), make, max)


def lists(item: Range[T], *, max: int, min: int = 0) -> Range[list[T]]:
    """Lists of `min` to `max` items. A proof says nothing about longer ones."""
    if not all(type(x) is int and 0 <= x <= 1000 for x in (min, max)):
        raise ValueError("list sizes must be whole numbers from 0 to 1000")
    make = lambda j: [item._make(x) for x in j]
    return Range({"array_of": item._vir, "min": min, "max": max}, (("list", item._type),), make, builtins_max(max, item._longest))


def tuples(*items: Range[Any]) -> Range[Any]:
    """Tuples with one item from each range."""
    if not items:
        raise ValueError("`tuples` needs an item")
    make = lambda j: tuple(r._make(x) for r, x in zip(items, j))
    return Range({"record_of": [[str(i), r._vir] for i, r in enumerate(items)]}, (("tuple", tuple(r._type for r in items)),), make, longest(items))


def record(cls: Callable[..., T], /, **fields: Range[Any]) -> Range[T]:
    """Instances of a dataclass or a named tuple, or dicts with these keys if `cls` is a `TypedDict` or `dict`."""
    if cls is dict or typing.is_typeddict(cls):
        return _record("dict", sorted(fields), fields, dict)
    if not isinstance(cls, type):
        raise ValueError("`record` needs a dataclass, a named tuple, a TypedDict or `dict`")
    if issubclass(cls, tuple) and hasattr(cls, "_fields"):
        return _record(f"{cls.__module__}.{cls.__qualname__}", list(cls._fields), fields, cls, "named")
    # The checker refuses other classes by itself, and that should not stop the other contracts in the file.
    names = [f.name for f in dataclasses.fields(cls)] if dataclasses.is_dataclass(cls) else list(fields)
    return _record(f"{cls.__module__}.{cls.__qualname__}", names, fields, cls)


def _record(name: str, names: list[str], fields: Mapping[str, Range[Any]], build: Callable[..., Any], kind: str = "record") -> Range[Any]:
    if not names or sorted(names) != sorted(fields):
        raise ValueError(f"`record` needs a range for every field: {', '.join(names)}")
    make = lambda j: build(**{n: fields[n]._make(j[n]) for n in names})
    atom = (kind, name, tuple((n, fields[n]._type) for n in names))
    return Range({"record_of": [[n, fields[n]._vir] for n in names]}, (atom,), make, longest(fields.values()))


def optional(item: Range[T]) -> Range[T | None]:
    """A value, or `None`."""
    if ty.absent(item._type):
        raise ValueError("a value can't be absent in two ways")
    make = lambda j: None if j is None else item._make(j)
    return Range({"option_of": item._vir}, ty.join((ty.NONE,), item._type), make, item._longest)


# `ints`, `lists` and others have parameters called `max`.
builtins_max = max


def longest(ranges: Any) -> int:
    return builtins_max((r._longest for r in ranges), default=0)


_recorded: list[dict[str, Any]] = []


def contract(
    function: Callable[..., Any],
    *,
    inputs: Mapping[str, Range[Any]],
    ensures: Mapping[str, Callable[..., object]],
    requires: Mapping[str, Callable[..., object]] | None = None,
    may_raise: Callable[..., object] | None = None,
    unroll: int | None = None,
    timeout: float | None = None,
) -> None:
    """States what a function must do. `holdsup check` proves it for every input, or finds one that breaks it.

    Every rule is a lambda. Its parameters say what it uses: `result`, and any of the inputs by name.

    inputs     a range for every parameter, by the parameter's name
    ensures    what the function promises, each under a name that explains it
    requires   what callers promise. Inputs that break one of these are not checked
    may_raise  the inputs for which the function may raise. Without it, any exception breaks the contract
    unroll     how many times to follow each loop. The default is 16, or the longest list or text if that is more
    timeout    the time limit for each question to the solver, in seconds. The default is 10
    """
    file = sys._getframe(1).f_code.co_filename
    if file.endswith(".py") and not file.endswith("_proof.py"):
        raise ValueError(f"nothing would check this contract, because the name of a proof file must end with `_proof.py`, and this is {file}")
    _recorded.append({"function": function, "inputs": inputs, "ensures": ensures, "requires": requires or {}, "may_raise": may_raise})
