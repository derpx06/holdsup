"""What Python itself has: its functions, and what is in its modules.

As a program, this says what a Python has that nobody changed. Tests can replace any of it before holdsup is loaded.
"""

import functools
import importlib
import json
import os
import subprocess
import sys
import types

# What a class has for people and for tools. No code that holdsup can read looks at it, and Python fills some of it in later.
ASIDE = {"__doc__", "__annotations__", "__annotate__", "__annotate_func__", "__annotations_cache__", "__dataclass_fields__", "__dataclass_params__"}
# The last two are a module of `typing` and a pattern of `dataclasses` that are only made when they are needed.
ASIDE |= {"__orig_bases__", "__parameters__", "__type_params__", "__static_attributes__", "__firstlineno__", "_lazy_annotationlib", "_MODULE_IDENTIFIER_RE"}

# Since 3.15, what stands in a module for something that is only imported when it is first used.
LAZY = getattr(types, "LazyImportType", None)


def settled(m):
    """What is in a module, with everything imported that it only imports when it is first used."""
    for n, x in list(vars(m).items()) if LAZY else ():
        if type(x) is LAZY:
            getattr(m, n)
    return vars(m)


def settle(names, loaded):
    """The same for each name that holdsup looked at. One import can bring the next."""
    for _ in names if LAZY else ():
        found = [(m, n) for module, _, n, *_ in names if type(m := loaded(module)) is types.ModuleType and type(vars(m).get(n)) is LAZY]
        for m, n in found:
            getattr(m, n)
        if not found:
            break


def about(x, inside=True):
    """What something is, as far as two programs can compare it. Nothing that `x` could decide by itself is asked."""
    t = type(x)
    if t is types.FunctionType:
        return ["function", x.__module__, x.__qualname__, about(x.__code__), about(x.__defaults__), about(tuple((x.__kwdefaults__ or {}).items()))]
    if t is types.CodeType:
        return [x.co_name, x.co_code.hex(), x.co_names, x.co_varnames, x.co_freevars, x.co_cellvars, about(x.co_consts)]
    if t is types.BuiltinFunctionType:
        return ["built in", x.__name__, x.__self__.__name__ if type(x.__self__) is types.ModuleType else about(x.__self__, False)]
    if issubclass(t, type):
        return ["class", x.__module__, x.__qualname__, t.__qualname__, {n: about(v, False) for n, v in vars(x).items() if n not in ASIDE} if inside else None]
    if t in (staticmethod, classmethod):
        return [t.__name__, about(x.__func__, False)]
    if t is types.ModuleType:
        name = x.__dict__.get("__name__")
        return ["module", repr(name), type(name) is str and sys.modules.get(name) is x]
    if t is property:
        return ["property", *(about(f, False) for f in (x.fget, x.fset, x.fdel))]
    if t is tuple:
        return ["tuple", *(about(v, False) for v in x)]
    if t is frozenset:
        return ["frozenset", *sorted(json.dumps(about(v, False)) for v in x)]
    if t in (bool, bytes, complex, float, int, str, type(None)):
        return [t.__name__, repr(x)]
    return ["object", t.__module__, t.__qualname__]


def describe(wanted):
    """The same for these names of some modules, or for all that a module has with `None`."""
    out = {}
    for module, names in wanted.items():
        m = sys.modules.get(module)
        space = settled(m) if type(m) is types.ModuleType else {}
        out[module] = {n: about(space[n]) for n in (names or space) if n in space and (names or n[:2] != "__") and n not in ASIDE}
    return json.loads(json.dumps(out, default=repr))


@functools.lru_cache(maxsize=None)
def fresh(request):
    """The answer of another Python of the same kind. It reads no settings, and starts nothing that is installed."""
    return json.loads(subprocess.run([sys.executable, "-I", "-S", __file__, request], capture_output=True, check=True).stdout)


def replaced(wanted):
    """The first of these that is something else here than in a Python that nobody changed, or `None`."""
    wanted = {n: names for n, names in wanted.items() if n in sys.modules}
    # This changes parts of `typing` when it is imported.
    first = [n for n in ("typing_extensions",) if n in sys.modules]
    path = [os.path.dirname(sys.modules[n].__file__) for n in first]
    for module, names in fresh(json.dumps([wanted, first, path])).items():
        here = describe({module: wanted[module]})[module]
        for n, what in names.items():
            if here.get(n) != what:
                return f"{module}.{n}"
        if left := {*(wanted[module] or ())} - names.keys():
            return f"{module}.{min(left)}"
    return None


if __name__ == "__main__":
    wanted, first, path = json.loads(sys.argv[1])
    sys.path += path
    for name in [*first, *wanted]:
        importlib.import_module(name)
    print(json.dumps(describe(wanted)))
