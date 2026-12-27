"""Runs the real functions for the checker. One JSON object per line each way; see protocol/PROTOCOL.md."""

import json
import os
import sys


def use_project_python():
    """Starts again with the project's own Python, so that the packages it has installed can be imported.

    A library that runs the tests names their Python instead. This gives the first request, which says so, if it had to read that.
    """
    if sys.argv[1:2] == ["--again"]:
        with open(sys.argv[2], "rb") as f:
            first = f.read()
        os.unlink(sys.argv[2])
        return first
    windows = os.name == "nt"
    python = os.path.join(os.getcwd(), ".venv", *(("Scripts", "python.exe") if windows else ("bin", "python")))
    if os.path.realpath(sys.prefix) == os.path.realpath(os.path.join(os.getcwd(), ".venv")) or not os.access(python, os.X_OK):
        return b""
    # Nothing comes after the first line until it has an answer.
    first = b""
    while not first.endswith(b"\n") and (more := os.read(0, 1 << 16)):
        first += more
    if not first or json.loads(first).get("manifest", {}).get("python"):
        return first
    import tempfile

    fd, file = tempfile.mkstemp()
    with open(fd, "wb") as f:
        f.write(first)
    command = [python, os.path.abspath(__file__), "--again", file]
    if windows:  # which can't replace a running program
        import subprocess

        sys.exit(subprocess.run(command).returncode)
    os.execv(python, command)


if __name__ == "__main__":
    FIRST = use_project_python()
    # Nothing is left behind, neither here nor in the project.
    sys.dont_write_bytecode = True
    # This folder must not hide anyone's modules. The library stays loaded, so a proof always means this copy of it.
    sys.path[0] = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    import holdsup
    import holdsup._types

    del sys.path[0]

import ast
import bisect
import builtins
import collections
import copy
import dataclasses
import enum
import functools
import importlib.machinery
import importlib.util
import itertools
import marshal
import math
import operator
import struct
import types
import typing

try:
    # It changes parts of `typing` when it is imported, which any package can do later.
    EXTENSIONS = [importlib.import_module("typing_extensions")]
except ImportError:
    EXTENSIONS = []

from holdsup import _fresh
from holdsup._fresh import ASIDE, settle, settled
from holdsup._types import Unexpected, encode, has, names_of, quoted

PROOF = "holdsup_proof"
BUILTINS = dict(vars(builtins))
# Files whose code is not what Python makes of them by itself, as `holdsup.testing` found them: pytest changes each `assert`.
TREES = {}
contracts = {}


def state(module):
    """Everything about one of Python's own modules that other code could replace: what is in it, and what is in that."""
    out = {n: x for n, x in settled(module).items() if n not in ASIDE}
    for n, x in vars(module).items():
        inside = {k: getattr(x, k) for k in ("__code__", "__defaults__", "__kwdefaults__")} if type(x) is types.FunctionType else vars(x) if isinstance(x, type) else {}
        out.update({(n, k): v for k, v in inside.items() if k not in ASIDE})
    return out


# The modules whose meaning is built in to the translator, as they are before any code of the project runs.
LIBRARY = {m: state(m) for m in (bisect, collections, dataclasses, enum, itertools, math, operator, typing, *EXTENSIONS)}


def replaced():
    """The first part of the library that somebody changed, if there is one. A new name in a module is fine, but not in a class."""
    for m, old in LIBRARY.items():
        now = state(m)
        for k in now.keys() | old.keys():
            if (now.get(k, now) is not old[k]) if k in old else type(k) is tuple and k[0] in old:
                return ".".join([m.__name__, *([k] if type(k) is str else k)])
    return None


class Mismatch(Exception):
    pass


def expect(ok, message):
    if not ok:
        raise Mismatch(message + ", so what holdsup read is not what runs")


def as_json(x):
    return json.loads(json.dumps(x))


def as_type(x):
    return tuple(map(as_type, x)) if isinstance(x, list) else x


@functools.lru_cache(maxsize=None)
def parsed(file):
    if file in TREES:
        return TREES[file]
    with open(file, "rb") as f:
        return ast.parse(f.read())


def alone(file, keep):
    """These statements of a file by themselves, compiled as they are inside it."""

    def imports(node):
        for n in ast.iter_child_nodes(node):
            if isinstance(n, (ast.Import, ast.ImportFrom)):
                yield n
            elif not isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef, ast.Lambda, ast.ClassDef)):
                yield from imports(n)

    found = [*imports(parsed(file))]
    future = [s for s in found if getattr(s, "module", None) == "__future__"]
    # Python calls `m.f()` in another way if it sees that `m` is imported. This never runs.
    others = [ast.fix_missing_locations(ast.If(ast.Constant(False), [s for s in found if s not in future], []))] if len(found) > len(future) else []
    return compile(ast.Module([*future, *others, *keep], []), file, "exec", dont_inherit=True)


@functools.lru_cache(maxsize=None)
def compiled(file, line, column):
    """The code of the function or the lambda that starts here, as Python compiles it now."""
    for n in ast.walk(parsed(file)):
        if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef, ast.Lambda)) and (n.lineno, n.col_offset) == (line, column):
            found = [alone(file, [ast.copy_location(ast.Expr(n), n) if isinstance(n, ast.Lambda) else n])]
            for c in found:
                if c.co_name == getattr(n, "name", "<lambda>"):
                    return c
                found += [x for x in c.co_consts if type(x) is types.CodeType]
    return None


def same_code(a, b):
    """`a == b`, but also if a constant is NaN, which is not equal to itself."""
    return a == b or a.replace(co_consts=()) == b.replace(co_consts=()) and same(a.co_consts, b.co_consts)


def same(a, b, pairs=()):
    """Whether two values can't be told apart. Whatever is not known here is not the same.

    Nothing of the project runs for this, neither a `repr` nor an `==`: those could say anything. `pairs` are things that
    count as the same, such as a class and the copy of it that was made to compare them.
    """
    t = type(a)
    # Not with `in`, which asks a class whether it is equal.
    kind = lambda *types: any(t is x for x in types)
    if a is b or any(a is x and b is y for x, y in pairs):
        return True
    if t is not type(b):
        return False
    pairs = (*pairs, (a, b))
    every = lambda xs, ys: len(xs) == len(ys) and all(same(x, y, pairs) for x, y in zip(xs, ys))
    parts = lambda *names: all(same(getattr(a, n), getattr(b, n), pairs) for n in names)
    if kind(int, str, bytes):
        return a == b
    if t is float:
        return struct.pack("d", a) == struct.pack("d", b)
    if t is complex:
        return every((a.real, a.imag), (b.real, b.imag))
    if issubclass(t, tuple):
        return every([*tuple.__iter__(a)], [*tuple.__iter__(b)])
    if t is list:
        return every(a, b)
    if t is dict:
        return every([*a.items()], [*b.items()])
    if kind(set, frozenset):
        return len(a) == len(b) and all(any(same(x, y, pairs) for y in b) for x in a)
    if t is types.CodeType:
        return same_code(a, b)
    if t is types.FunctionType:
        return parts("__code__", "__defaults__", "__kwdefaults__", "__closure__", "__globals__", "__builtins__", "__dict__")
    if t is types.CellType:
        try:
            return parts("cell_contents")
        except ValueError:  # one of them is empty
            return False
    if t is property:
        return parts("fget", "fset", "fdel")
    if kind(staticmethod, classmethod):
        return parts("__func__")
    if t is types.MemberDescriptorType:
        return parts("__name__", "__objclass__")
    if t is types.GetSetDescriptorType:
        return a.__name__ == b.__name__
    if t is type(vars(TUPLE)["x"]):  # how a named tuple finds a field
        return a.__reduce__()[1][0] == b.__reduce__()[1][0]
    # A `TypedDict` has a type of its own.
    if t is type or issubclass(t, type) and any(t is x for m in LIBRARY.values() for x in m.values()):
        mine, made = ({n: v for n, v in vars(c).items() if n not in ASIDE} for c in (a, b))
        return parts("__name__", "__bases__") and mine.keys() == made.keys() and all(same(v, made[n], pairs) for n, v in mine.items())
    return False


TUPLE = collections.namedtuple("TUPLE", "x")


def unchanged(fn, module, where):
    """Whether this is the function that starts there in the file of a module, and nobody changed anything about it."""
    code = compiled(module.__file__, *where)
    # Since Python 3.14, this flag says that something was defined inside a class. By itself, it isn't.
    plain = lambda c: c.replace(co_flags=c.co_flags & ~0x8000000)
    return (
        type(fn) is types.FunctionType
        and code is not None
        and same_code(plain(fn.__code__), plain(code))
        and fn.__globals__ is vars(module)
        and fn.__builtins__ is vars(builtins)
        and fn.__closure__ is None
        and "__wrapped__" not in vars(fn)
    )


def same_class(real, module, line):
    """Whether a class is still what it is when it is made from its source."""
    made = [s for s in parsed(module.__file__).body if isinstance(s, ast.ClassDef) and s.lineno == line]
    space = dict(vars(module))
    exec(alone(module.__file__, made), space)
    return same(real, space[made[0].name], ((vars(module), space),))


def in_tests(name, session):
    """The file and the folders of a module in the tests that asked for this, as `holdsup.testing` described them. `None` if they can't find it."""
    if name in session["modules"]:
        return session["modules"][name]
    spec = spec_in_tests(name, session)
    return spec and [spec.origin if spec.has_location else None, spec.submodule_search_locations and [*spec.submodule_search_locations]]


def spec_in_tests(name, session):
    """How the tests would import a module that is not there yet."""
    parent = name.rpartition(".")[0]
    around = in_tests(parent, session) if parent else [None, None]
    if around is None or parent and not around[1]:
        return None
    return next((spec for finder in sys.meta_path if (spec := finder.find_spec(name, around[1]))), None)


def where_in_tests(manifest):
    """The file that the tests use for each module that the contracts use, if they have it."""
    session, names = manifest["session"], [n for f in manifest["files"] for c in f["contracts"] for n in c.get("names", [])]
    if not session:
        return {}
    expect(session["python"] == [sys.prefix, sys.version], f"the tests run in {session['python']}, but the contracts in {[sys.prefix, sys.version]}")
    old_path = list(sys.path)
    sys.path[:] = session["path"]
    try:
        found = {n: in_tests(n, session) for module, _, _, kind, data in names for n in (module, *(data[:1] if kind == "outside" else [])) if n not in (PROOF, "holdsup")}
        for file in {file for module, file, *_ in names if module != PROOF}:
            for n in names_of(file):
                if n not in found:
                    try:
                        found[n] = in_tests(n, session)
                    except Exception:  # not every name can be looked for
                        pass
    finally:
        sys.path[:] = old_path
    return {n: x[0] for n, x in found.items() if x}


def other_files(names, path, session):
    """A module of the project that is another file for the tests than for the proof, which loaded all of these. Any of them can change what the others mean."""
    if not session:
        return None
    old_path = list(sys.path)
    for name in names:
        file = getattr(sys.modules[name], "__file__", None)
        if type(file) is not str or not of_project(sys.modules[name], path):
            continue
        sys.path[:] = session["path"]
        try:
            theirs = in_tests(name, session)
        except Exception:  # not every name can be looked for
            continue
        finally:
            sys.path[:] = old_path
        if theirs and not (theirs[0] and os.path.exists(theirs[0]) and os.path.samefile(theirs[0], file)):
            return f"the tests use {theirs[0] or 'something without a file'} for `{name}`, but holdsup read {file}"
        if old := old_code(file, session["cache"], session["hashes"]):
            return f"{old} is older than {file}, but Python runs it for the tests until it is removed"
    return None


def defines(file, name):
    """Whether a file has something with this name. What can't be read may have it."""
    try:
        found = [*ast.walk(parsed(file))]
    except (SyntaxError, ValueError, OSError):
        return True
    return any(name == getattr(n, "name", None) or isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store) and n.id == name or isinstance(n, ast.alias) and (n.asname or n.name) in (name, "*") for n in found)


def another_copy(file, name, session, tests):
    """The file of the project's code that the tests use in place of this one, under a name that it could have, too."""
    is_it = lambda f: bool(f) and os.path.exists(f) and os.path.samefile(f, file)
    used = any(is_it(f) for f, _ in session["modules"].values())
    for n in names_of(file):
        theirs = tests.get(n)
        # Two packages can have a `utils` each. It means nothing, if the tests use this one as well.
        if theirs and not is_it(theirs) and not (used and "." not in n) and defines(theirs, name.split(".")[0]):
            return theirs
    return None


@functools.lru_cache(maxsize=None)
def old_code(file, prefix, hashes):
    """The byte code that Python takes in place of this file, although it is something else."""
    before, sys.pycache_prefix = sys.pycache_prefix, prefix
    try:
        cached = importlib.util.cache_from_source(file)
        with open(cached, "rb") as f:
            data = f.read()
        with open(file, "rb") as f:
            source = f.read()
    except (OSError, NotImplementedError):
        return None
    finally:
        sys.pycache_prefix = before
    if data[:4] != importlib.util.MAGIC_NUMBER:
        return None
    word = lambda i: int.from_bytes(data[i : i + 4], "little")
    if word(4) & 1:
        compared = hashes == "always" or word(4) & 2 and hashes != "never"
        used = not compared or data[8:16] == importlib.util.source_hash(source)
    else:
        info = os.stat(file)
        used = (word(8), word(12)) == (int(info.st_mtime) & 0xFFFFFFFF, info.st_size & 0xFFFFFFFF)
    try:
        return cached if used and not same_code(marshal.loads(data[16:]), compile(source, file, "exec", dont_inherit=True)) else None
    except (ValueError, EOFError, TypeError):
        return None  # and Python makes it again, or stops


def of_project(module, path):
    """Whether a module comes from one of these folders. Python itself and installed packages can be inside them, too."""
    places = [getattr(module, "__file__", None) or "", *(getattr(module, "__path__", None) or [])]
    inside = lambda f, d: f.startswith(os.path.join(d, ""))
    return any(inside(f, d) and "site-packages" not in f[len(d) :].split(os.sep) and not inside(f, os.path.dirname(os.__file__)) for f in places if type(f) is str for d in path)


def told(e):
    """An error, and where in the project it happened."""
    try:
        text = f"{type(e).__name__}: {e}"
    except Exception:
        text = type(e).__name__
    at, tb = "", e.__traceback__
    while tb:
        file = tb.tb_frame.f_code.co_filename
        if os.path.isfile(file) and not os.path.samefile(file, __file__):
            at = f" (line {tb.tb_lineno} of {file})"
        tb = tb.tb_next
    return text + at


def load(manifest):
    tests = where_in_tests(manifest)
    # What an installed package changed while Python started, before this file noted what is there.
    early = _fresh.replaced({"builtins": None, **{m.__name__: None for m in LIBRARY}})
    for f in manifest["files"]:
        before = set(sys.modules)
        first = len(holdsup._recorded)
        old_path = list(sys.path)
        # Before the folder of the package is on the path, where a namesake would be found instead.
        # Loading these two does something: one opens a browser, and one writes a poem where the answers go.
        for name in set(f["own"]) - {"antigravity", "this"}:
            try:
                importlib.import_module(name)
            except BaseException:  # not every one is there on every system
                pass
        sys.path[:0] = f["path"]
        importlib.invalidate_caches()
        spec = importlib.util.spec_from_file_location(PROOF, f["file"])
        module = importlib.util.module_from_spec(spec)
        sys.modules[PROOF] = module
        wrong = None
        try:
            spec.loader.exec_module(module)
            settle([n for about in f["contracts"] for n in about.get("names", [])], sys.modules.get)
        except BaseException as e:  # also `sys.exit()`
            wrong = f"{f['file']} can't be loaded: {told(e)}"
        finally:
            sys.path[:] = old_path
        for name in [] if wrong or manifest["session"] else f["inner"]:
            there = importlib.machinery.PathFinder.find_spec(name)
            if there and there.origin and name in sys.modules:
                wrong = f"`{name}` is {sys.modules[name].__file__} here, but {there.origin} in a program that isn't started in {f['path'][0]}. Write `from . import {name}` or the full name of the package"
        found = holdsup._recorded[first:]
        if not wrong and len(found) != len(f["contracts"]):
            wrong = f"{f['file']} declares {len(f['contracts'])} contracts but recorded {len(found)} when it ran, so what holdsup read is not what runs"
        if wrong:
            contracts.update({about["id"]: ({**about, "wrong": wrong}, None) for about in f["contracts"]})
            found = []
        library = early or replaced()
        other = None if wrong else other_files(sorted(set(sys.modules) - before - {PROOF}), f["path"], manifest["session"])
        for about, real in zip(f["contracts"], found):
            about["result"] = as_type(about.get("result"))
            contracts[about["id"]] = (about, real)
            try:
                expect(not other, other)
                compare(about, real, module)
                check(about.get("names", []), module, library, tests, manifest["session"])
            except Mismatch as e:
                about["wrong"] = str(e)
            except Exception as e:
                about["wrong"] = f"this contract can't be compared with what runs: {told(e)}"
        # The next proof file gets its own copies of the project's modules, as in the frontend.
        # First all are chosen, then they are removed: a namespace package looks its parent up in `sys.modules`.
        for name in [n for n in set(sys.modules) - before | {PROOF} if n == PROOF or of_project(sys.modules[n], f["path"])]:
            del sys.modules[name]


def loaded(name, proof):
    return proof if name == PROOF else sys.modules.get(name)


def check(names, proof, library, tests, session):
    """Repeats what the frontend worked out about names, with the real modules."""
    for module, file, name, kind, data in names:
        where = f"`{name}` in {file}"
        m = loaded(module, proof)
        expect(m is not None, f"`{module}` was not imported")
        # Any other type of module could give something else than what is in it.
        expect(type(m) is types.ModuleType and getattr(m, "__file__", None) and os.path.samefile(m.__file__, file), f"`{module}` is not {file} when it runs, but {getattr(m, '__file__', None) or 'a part of Python itself'}. Give the file another name")
        if module in tests:
            theirs = tests[module]
            expect(theirs and os.path.exists(theirs) and os.path.samefile(theirs, file), f"the tests use {theirs or 'something without a file'} for `{module}`, but holdsup read {file}")
        if session and module != PROOF:
            theirs = another_copy(file, name, session, tests)
            expect(not theirs, f"the tests can use {theirs}, which has `{name.split('.')[0]}` too, but holdsup read {file}")
            old = old_code(file, session["cache"], session["hashes"])
            expect(not old, f"{old} is older than {file}, but Python runs it for the tests until it is removed")
        as_read(m, name, kind, data, lambda n: loaded(n, proof))
        if kind in ("builtin", "outside"):
            expect(library is None, f"`{library}` of Python's library was changed")
        if kind == "outside":
            source, there = data[0], sys.modules[data[0]]
            if source in tests and tests[source]:
                expect(getattr(there, "__file__", None) and os.path.samefile(tests[source], there.__file__), f"the tests use {tests[source]} for `{source}`, but {where} is another one")


def as_read(m, name, kind, data, loaded):
    """Whether a name in a module is what the frontend found out from the text."""
    where, space = f"`{name}` in {m.__file__}", vars(m)
    if kind == "builtin":
        v = vars(builtins).get(name)
        expect(name not in space and v is BUILTINS.get(name) and type(v) is not types.FunctionType, f"{where} is not Python's own")
        return
    if kind == "absent":
        # Otherwise `import *` could bring it.
        expect(name not in space, f"{where} was not there when holdsup read the file")
        return
    if kind == "default":
        ok = same_default(m, name, *data)
        expect(ok, f"the default of `{data[0]}` of {where} is something else")
        return
    expect(name in space, f"{where} does not exist")
    v = space[name]
    if kind == "function":
        ok = unchanged(v, m, data)
    elif kind == "class":
        ok = isinstance(v, type) and v.__module__ == m.__name__ and v.__qualname__ == name
        if data is not None:
            line, fields = data
            ok = ok and same_class(v, m, line) and (fields is None or fields_of(v) == fields)
    elif kind == "namedtuple":
        text, fields = data
        ok = same(v, eval(text, dict(space))) and fields_of(v) == fields
    elif kind == "enum":
        member, text = data
        made = type(v) is enum.EnumMeta and v.__bases__ in ((enum.Enum,), (enum.IntEnum,), (str, enum.Enum), (int, enum.Enum)) and not {"value", "_value_", "__getattribute__", "__getattr__"} & vars(v).keys()
        x = getattr(v, member, None) if made else None
        ok = type(x) is v and v._member_map_.get(member) is x and same(vars(x).get("_value_"), eval(text, dict(space)))
    elif kind == "constant":
        ok = same(v, eval(data, dict(space)))
    elif kind == "module":
        ok = v is loaded(data)
    elif kind == "same":
        source, attribute = data
        there = loaded(source)
        ok = there is not None and v is vars(there).get(attribute)
    else:
        source, attribute = data
        there = sys.modules[source]
        ok = v is (there if attribute is None else vars(there).get(attribute))
    expect(ok, f"{where} is something else")


def fields_of(c):
    return list(c._fields) if issubclass(c, tuple) else [x.name for x in c.__dataclass_fields__.values() if x._field_type.name == "_FIELD"]


def same_default(module, function, parameter, value):
    """Whether a parameter still has the default from the source. `function` can also be a method, as `Class.name`."""
    first, *rest = function.split(".")
    f = vars(module)[first]
    for n in rest:
        f = vars(f)[n]
    f = f.fget if type(f) is property else f.__func__ if type(f) in (staticmethod, classmethod) else f
    code = f.__code__
    positional = code.co_varnames[: code.co_argcount]
    now = {**dict(zip(reversed(positional), reversed(f.__defaults__ or ()))), **(f.__kwdefaults__ or {})}
    if parameter not in now:
        return False
    # A lambda is given by its place, because it is another object every time.
    return unchanged(now[parameter], module, value) if type(value) is list else same(now[parameter], eval(value, dict(vars(module))))


def compare(about, real, proof):
    """Whether a contract is the same when it runs as it was in the text."""
    where = f"the contract {about['id']}"
    if about["result"] is None:
        # It was refused, so nothing depends on this.
        return
    module, place, _ = about["function"]
    expect(loaded(module, proof) is not None and unchanged(real["function"], loaded(module, proof), place), f"{where} has another function")
    expect(same(sorted(real["inputs"]), sorted(n for n, _ in about["inputs"])), f"{where} has other inputs")
    expect(all(same(as_json(real["inputs"][n]._vir), vir) for n, vir in about["inputs"]), f"{where} has other ranges")
    for label in ("requires", "ensures", "may_raise"):
        rules = real[label] if label != "may_raise" else {} if real[label] is None else {label: real[label]}
        wanted = about.get(label, [])
        expect(same([*rules], [n for n, _ in wanted]) and all(unchanged(rules[n], proof, place) for n, place in wanted), f"{where} has other rules in `{label}`")


def plain(v):
    if v is None or type(v) is bool:
        return v
    if type(v) is str:
        # Without quotes, holdsup would take the last two for a number or a boolean.
        return quoted(v) if v.startswith(('"', "the number ", "the boolean ")) else v
    if type(v) in (int, float):
        return encode(v, ((type(v).__name__,),))
    if type(v) in (list, tuple):
        return [plain(x) for x in v]
    return repr(v)[:200]


def call(request):
    if request["contract"] not in contracts:
        return {"error": f"no contract {request['contract']}"}
    about, c = contracts[request["contract"]]
    if "wrong" in about:
        return {"error": about["wrong"]}
    given = request["inputs"]

    def fresh():
        # New objects each time, so that code which changes its inputs can't affect the rules.
        return {n: r._make(given[n]) for n, r in c["inputs"].items()}

    def answer(rule, given=None, **more):
        code = rule.__code__
        values = {**(fresh() if given is None else given), **more}
        try:
            return rule(**{n: values[n] for n in code.co_varnames[: code.co_argcount + code.co_kwonlyargcount]})
        except Exception:
            return None

    def holds(rule, **more):
        a = answer(rule, **more)
        try:
            return bool(a)
        except Exception:
            return False

    if not all(holds(r) for r in c["requires"].values()):
        return {"allowed": False}
    inputs = fresh()
    after = {**inputs}
    first = [inputs.pop(n) for n in (about["function"][2] if about.get("function") else []) if n in inputs]
    try:
        result = c["function"](*first, **inputs)
    except BaseException as e:
        try:
            text = f"{type(e).__name__}: {e}"
        except Exception:
            text = type(e).__name__
        return {"allowed": True, "threw": text, "may_fail": c["may_raise"] is not None and holds(c["may_raise"])}

    def unsure(answers):
        """The rules that give no answer, or another one if the result is one of the inputs, or shares a part with them. They get copies here, so they can't know."""

        def shares(rule):
            try:
                together, apart = copy.deepcopy((result, after)), (copy.deepcopy(result), copy.deepcopy(after))
            except Exception:  # not everything can be copied
                return False
            one, two = (answer(rule, given=g, result=r) for r, g in (together, apart))
            return type(one) is type(two) is bool and one != two

        return [n for n, a in answers.items() if type(a) is not bool or shares(c["ensures"][n])]

    if about["result"] is None:
        # The checker could not read the function, so nobody knows its type. This is only shown to a person.
        if hasattr(result, "__await__") or hasattr(result, "__next__"):
            return {"error": f"it returned a {type(result).__name__}, which holdsup can't look into"}
        returned = plain(result)
        answers = {n: answer(r, result=result) for n, r in c["ensures"].items()}
        return {"allowed": True, "returned": returned, "rules": {n: a is True for n, a in answers.items()}, "unsure": unsure(answers)}
    shown = {}
    try:
        returned = encode(result, about["result"])
        if has(about["result"], "str"):
            shown = {"shown": encode(result, about["result"], shown=True)}
    except Unexpected as e:
        # The translation has the wrong type for the result. No value of that type looks like this.
        returned = {"unexpected result": str(e)}
    answers = {n: answer(r, result=result) for n, r in c["ensures"].items()}
    return {"allowed": True, "returned": returned, **shown, "rules": {n: bool(a) for n, a in answers.items()}, "unsure": unsure(answers)}


def main():
    # The protocol owns standard output. Anything the code under test prints goes to standard error.
    replies = os.fdopen(os.dup(1), "w", encoding="utf-8")
    os.dup2(2, 1)
    sys.stdout = sys.stderr
    requests = os.fdopen(os.dup(0), encoding="utf-8")
    os.dup2(os.open(os.devnull, os.O_RDONLY), 0)
    # Always run the source as it is now.
    sys.pycache_prefix = os.path.join(os.sep, "nonexistent", "holdsup")
    if hasattr(sys, "set_int_max_str_digits"):
        sys.set_int_max_str_digits(0)
    try:
        import resource

        resource.setrlimit(resource.RLIMIT_AS, (2 << 30, 2 << 30))
    except (ImportError, ValueError, OSError):
        pass
    for line in itertools.chain([FIRST] if FIRST else [], requests):
        request = json.loads(line)
        try:
            if request["op"] == "load":
                load(request["manifest"])
                reply = {"ok": True}
            elif request["op"] == "call":
                reply = call(request)
            else:
                reply = {"error": f"unknown request {request['op']}"}
        except BaseException as e:
            reply = {"error": f"{type(e).__name__}: {e}"}
        # An error can quote half a character, which JSON can't hold.
        replies.write(json.dumps(reply, allow_nan=False, ensure_ascii=False).encode("utf-8", "replace").decode() + "\n")
        replies.flush()


if __name__ == "__main__":
    main()
