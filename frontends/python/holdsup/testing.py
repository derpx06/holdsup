"""Runs contracts as ordinary tests, with pytest, unittest or anything else.

    # test_contracts.py, for pytest
    from holdsup.testing import check_contracts

    test_contracts = check_contracts("src")

    # for unittest
    from holdsup.testing import ContractTests

    class TestContracts(ContractTests):
        paths = ["src"]

Each rule is a test of its own. Only `PROVEN` passes, unless `accept` names `BOUNDED`, `TESTED` or `UNKNOWN`.
Inside a test or a fixture, `check_contracts(...)` checks everything right there, and raises an `AssertionError` if a rule fails.
`check(...)` only returns the results. One that is not fine raises an `AssertionError` as soon as it is used as true or false,
so `assert all(check("src"))` works. The tests also fail in the end if there was one that nobody accepted, with `accept` or by
saying what its verdict is, as in `assert result.verdict == "BROKEN"`. To look something up by a verdict, or to compare it elsewhere, is not that.
"""

import ast
import atexit
import builtins
import dis
import functools
import itertools
import json
import linecache
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import unittest
import warnings
import weakref
from collections.abc import Callable, Iterable, Iterator, Sequence
from dataclasses import dataclass
from pathlib import Path
from types import FrameType, ModuleType
from typing import Any


@dataclass(frozen=True)
class Result:
    """What holdsup found out about one rule of one contract."""

    id: str
    rule: str
    #: PROVEN, BROKEN, VACUOUS, BOUNDED, TESTED, UNKNOWN or ERROR
    verdict: str
    #: Whether it is proven, or was accepted.
    ok: bool
    #: The verdict and why, with the input that breaks the rule if there is one.
    message: str

    def __bool__(self) -> bool:
        """Whether it is fine. If not, this fails right here: `any`, `filter` or an `if` would just go on."""
        if not self.ok:
            raise AssertionError(self.message)
        return True

    def __getattribute__(self, name: str) -> Any:
        value = super().__getattribute__(name)
        if name in ("ok", "verdict", "message") and (case := _open.get(id(self))):
            case.shown = True
            case.read = case.read or name != "message"
            return _Verdict(value, self) if name == "verdict" else value
        return value

    def __repr__(self) -> str:
        # To print a result is not to look at it.
        return f"Result({', '.join(f'{n}={x!r}' for n, x in vars(self).items())})"


class _Verdict(str):
    """The verdict of a result that is not fine. A test that claims `r.verdict == "BROKEN"` has accepted it.

    Only an `assert` or a method of unittest claims anything. An `if` or a count also compares verdicts, and so does Python when it
    looks for one in a dict or a list.
    """

    result: Result

    def __new__(cls, text: str, result: Result) -> "_Verdict":
        self = super().__new__(cls, text)
        self.result = result
        return self

    def __eq__(self, other: object) -> bool:
        same = str.__eq__(self, other) is True
        if same and type(other) is str:
            asked = sys._getframe(1)
            how, by = dis.opname[asked.f_code.co_code[asked.f_lasti]], asked.f_code
            # `assertEqual` compares two sets with `difference`.
            # Python 3.10 only knows the line.
            place = next(itertools.islice(by.co_positions(), asked.f_lasti // 2, None)) if hasattr(by, "co_positions") else (asked.f_lineno,)
            if how != "CONTAINS_OP" and by.co_name != "assertNotEqual" if asked.f_globals.get("__name__") == "unittest.case" else how == "COMPARE_OP" and place in _claims(by.co_filename):
                _open.pop(id(self.result), None)
        return same

    def __ne__(self, other: object) -> bool:
        return str.__eq__(self, other) is not True

    __hash__ = str.__hash__


@functools.lru_cache(None)
def _claims(file: str) -> set[tuple[int | None, ...]]:
    """The places in this file where an `assert` says that two things are the same: from line and column to line and column."""

    def places(n: ast.expr) -> Iterator[tuple[int | None, ...]]:
        if isinstance(n, ast.Compare) and [type(o) for o in n.ops] == [ast.Eq]:
            yield n.lineno, n.end_lineno, n.col_offset, n.end_col_offset
        elif isinstance(n, ast.BoolOp) and isinstance(n.op, ast.And):
            for x in n.values:
                yield from places(x)
        elif isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == "all" and len(n.args) == 1 and isinstance(n.args[0], (ast.GeneratorExp, ast.ListComp)):
            yield from places(n.args[0].elt)

    try:
        tree = ast.parse("".join(linecache.getlines(file)))
    except (SyntaxError, ValueError):
        return set()
    claims = {i for n in ast.walk(tree) if isinstance(n, ast.Assert) for i in places(n.test)}
    if sys.version_info < (3, 11):
        others = [n.lineno for n in ast.walk(tree) if isinstance(n, ast.Compare) and (n.lineno, n.end_lineno, n.col_offset, n.end_col_offset) not in claims]
        return {(i[0],) for i in claims if i[0] not in others}
    return claims


@dataclass
class _Case:
    """A result that is not fine, and that nobody has accepted yet."""

    result: Result
    #: Whether it was there before the first test, so that a run of some of the tests may not need it.
    early: bool
    #: Whether somebody looked at `ok` or `verdict`, or at least at the message.
    read: bool = False
    shown: bool = False


# These keep the results, so no other object can get the same `id`.
_open: dict[int, _Case] = {}


def _settle(cases: Iterable[_Case], failed: bool, keep: bool = False) -> str | None:
    """What to say about the ones that are still open. If a test failed, somebody who looked at a result has probably said it already."""
    cases = [c for c in cases if id(c.result) in _open]
    left = [c.result.message for c in cases if not (failed and c.read)]
    for c in () if keep else cases:
        _open.pop(id(c.result), None)
    return "\n\n".join(["nobody looked at `ok` of these results of `check`, or accepted them, and their rules are not fine:", *left]) if left else None


class Results(list[Result]):
    """The results of `check`. If nobody looks at them, a broken rule would go unnoticed, so that is an error in pytest, and a warning elsewhere."""

    seen = False
    unseen: list[str] | None = None
    #: Whether every rule is fine, and whether this was there before the first test.
    fine = early = False

    def __bool__(self) -> bool:
        """Whether every rule is fine, so that `assert check("src")` says what it looks like."""
        return len(self) > 0 and all(self)

    def __iter__(self) -> Iterator[Result]:
        self.seen = True
        return super().__iter__()

    def __getitem__(self, i: Any) -> Any:
        self.seen = True
        return super().__getitem__(i)

    def __del__(self) -> None:
        if not self.seen:
            (_warn if self.unseen is None else self.unseen.append)("nobody looked at the results of `check`. Use `check_contracts`, or look at `ok` of each result")


def _warn(message: str) -> None:
    if not sys.is_finalizing():
        warnings.warn(message, RuntimeWarning, stacklevel=3)


@atexit.register
def _at_exit() -> None:
    if message := _settle([c for c in _open.values() if not c.read], False):
        _warn(message)


def check(*paths: str, accept: Sequence[str] = (), options: Sequence[str] = ()) -> list[Result]:
    """Checks every contract in these files and folders, or in the whole project, and returns a result for each rule.

    A result that is not fine raises an `AssertionError` when it is used as true or false, and the tests fail in the end if nobody
    accepted it: name its verdict in `accept`, or say `assert r.verdict == "BROKEN"`. `check_contracts` is simpler for most tests.
    Raises a `RuntimeError` if the check itself could not be done, and also if there are no contracts.
    """
    results = Results(_check(paths, accept, options, sys._getframe(1).f_globals.get("__file__")))
    results.fine = all(r.ok for r in list.__iter__(results))
    if plugin := _keep(results):
        results.early = not plugin.collected()
        results.unseen = plugin.unseen
        plugin.results.append(weakref.ref(results))
    return results


def _keep(results: list[Result], read: bool = False) -> "_Plugin | None":
    """Makes sure that the tests fail in the end if nobody accepts the ones that are not fine. Gives our part of pytest, if it is running."""
    bad = [_Case(r, True, read) for r in list.__iter__(results) if not r.ok]
    _open.update({id(c.result): c for c in bad})
    # The test can run this in another thread.
    stacks = [sys._getframe(), *sys._current_frames().values()]
    if plugin := next(filter(None, map(_plugin, stacks)), None):
        for c in bad:
            c.early = not plugin.collected()
    elif bad:
        running = [x for f in stacks for x in _running(f) if isinstance(x, (unittest.TestCase, unittest.BaseTestSuite, unittest.TestLoader))]
        if test := next((x for x in running if isinstance(x, unittest.TestCase)), None):

            def after() -> None:
                if message := _settle(bad, not getattr(getattr(test, "_outcome", None), "success", True)):
                    raise AssertionError(message)

            test.addCleanup(after)
        elif running:
            if threading.current_thread() is not threading.main_thread():
                # The error below may get lost there. unittest runs this after the tests of a file, whatever they are.
                def later() -> None:
                    if message := _settle(bad, False):
                        raise AssertionError(message)

                unittest.addModuleCleanup(later)
            # Nothing here could fail later, if no test looks at them.
            raise AssertionError("\n\n".join(["`check` is not inside a test here, and these rules are not fine:", *(c.result.message for c in bad)]))
    return plugin


def _check(paths: Sequence[str], accept: Sequence[str], options: Sequence[str], test: str | None) -> list[Result]:
    try:
        return _checked(paths, accept, options, _project(test, paths))
    except RuntimeError as e:
        if _apart():
            _keep([Result("holdsup", "check", "ERROR", False, f"the check could not be done: {e}")], read=True)
        raise


def _project(test: str | None, paths: Sequence[str]) -> str:
    """The folder that paths count from: the project of this test file. The tests can be started anywhere, and another project there can have a `src` too."""
    from ._changes import PROJECT

    here, library = Path.cwd(), os.path.join(os.path.dirname(os.path.abspath(os.__file__)), "")
    # In another thread, Python's own code calls `check`.
    if not test or os.path.abspath(test).startswith(library) and "site-packages" not in test:
        return str(here)
    above = [*Path(os.path.abspath(test)).parents]
    root = next((d for d in above if any((d / n).is_file() for n in PROJECT)), here)
    named = [p for p in ((paths,) if isinstance(paths, (str, os.PathLike)) else paths) if not os.path.isabs(p) and os.path.normpath(p)[0] != "."]
    inner = [d for d in above[: above.index(root)] if any(_has_proofs(d / p) for p in named)] if root in above else []
    # One pyproject.toml can be for several projects. Then only one folder has what the test asks for.
    if len(inner) == 1 and all(_has_proofs(inner[0] / p) and not (root / p).exists() for p in named):
        return str(inner[0])
    for d in inner:
        p = next(p for p in named if _has_proofs(d / p))
        raise RuntimeError(f"`{os.fspath(p)}` can be {root / p} or {d / p}. If {d} is a project of its own, put a pyproject.toml there, or else give the whole path")
    return str(root)


def _has_proofs(p: Path) -> bool:
    # Tests often have the same folders as the code, such as tests/shop.
    return p.name.endswith("_proof.py") and p.exists() or any(f.endswith("_proof.py") for _, _, files in os.walk(p, followlinks=True) for f in files)


def _checked(paths: Sequence[str], accept: Sequence[str], options: Sequence[str], root: str) -> list[Result]:
    if sys.flags.optimize:
        raise RuntimeError("Python runs with -O or PYTHONOPTIMIZE here, which removes every `assert`, and a proof counts on them. Run the tests without -O")
    # One of them needs no list.
    paths, accept, options = ((x,) if isinstance(x, (str, os.PathLike)) else x for x in (paths, accept, options))
    if some := sorted({"--changed", "--base", "--language"} & {*options}):
        raise RuntimeError(f"`{some[0]}` leaves out contracts, so the tests would pass without them. Use it with `holdsup check` on the command line")
    if not isinstance(builtins.__import__, type(len)):
        raise RuntimeError(f"`builtins.__import__` was replaced by `{getattr(builtins.__import__, '__qualname__', '?')}` in the tests, so what holdsup read is not what runs")
    command, env = _engine()
    if not sys.executable:
        raise RuntimeError("it isn't clear which Python runs the tests, because `sys.executable` is empty")
    args = ["check", "--json", "--language", "python", *(a for v in accept for a in ("--accept", v)), *options]
    # A path that starts with a dash is still a path.
    args += [p if os.path.isabs(p) else os.path.join(".", p) for p in map(os.fspath, paths)]
    with tempfile.TemporaryDirectory(prefix="holdsup-") as d:
        session = Path(d, "session.json")
        session.write_text(json.dumps(_session()), encoding="utf-8")
        # The code has to run in the Python that runs the tests, and from the same files. Another Python may lack the project's packages.
        env = {**os.environ, "HOLDSUP_PYTHON3": sys.executable, "HOLDSUP_SESSION": str(session), **env}
        try:
            run = subprocess.run([command, *args], capture_output=True, encoding="utf-8", env=env, cwd=root)
        except OSError as e:
            raise RuntimeError(f"holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n{e}") from None
        used = Path(f"{session}.used")
        about = [json.loads(x) for x in used.read_text(encoding="utf-8").splitlines()] if used.exists() else []
    for file in sorted({f for a in about for f in a["files"]}):
        if by := _rewritten(file):
            raise RuntimeError(f"{by} changes the code of {file} when the tests import it, so what holdsup read is not what runs")
    if what := _found_elsewhere({n: f for a in about for n, f in a["modules"].items()}):
        raise RuntimeError(what)
    try:
        report = json.loads(run.stdout)
    except ValueError:
        why = f"holdsup gave no results with {' '.join(f'`{o}`' for o in options)}" if options else "holdsup stopped without a result"
        raise RuntimeError(run.stderr.strip() or why) from None
    if report["schema"] != 1:
        raise RuntimeError("this version of holdsup prints results that this package can't read")
    problems = [f"{e['file']}:{e['line']}: {e['message']}" for e in report["errors"]]
    if problems or not report["results"]:
        raise RuntimeError("\n".join(problems) or "holdsup found no contracts")
    if not about:
        raise RuntimeError("holdsup's engine didn't say which files it read, so nobody knows whether the tests run the same code. If HOLDSUP_BIN is a script, it has to pass on the environment")
    for line in run.stderr.splitlines():
        if "is not checked, because" in line or "has a contract, and no proof file mentions it" in line:
            _warn(line.removeprefix("holdsup: "))
    # If none of them could be run, each says why.
    if any(r["verdict"] != "ERROR" for r in report["results"]) and (what := _changed([n for a in about for n in a["names"]])):
        raise RuntimeError(f"in the tests, {what}")
    return [Result(r["id"], r["rule"], r["verdict"], r["ok"] is True, r["message"]) for r in report["results"]]


def _apart() -> bool:
    """Whether an error may get lost here: in another thread, or in a task, as with `gather(..., return_exceptions=True)`."""
    loops = sys.modules.get("asyncio.events")
    return threading.current_thread() is not threading.main_thread() or bool(loops and loops._get_running_loop())


def check_contracts(*paths: str, accept: Sequence[str] = (), options: Sequence[str] = ()) -> Callable[..., None]:
    """Returns a pytest test with one case for each rule. See `check`.

    Every call in a file needs a name of its own, because a second `test_contracts = ...` replaces the first.
    Where pytest can't collect it any more, as inside a test or a fixture, and without pytest, this raises an `AssertionError` if a rule fails.
    """
    results = _check(paths, accept, options, sys._getframe(1).f_globals.get("__file__"))
    plugin = _plugin(sys._getframe())
    if not plugin or plugin.collected():
        if failed := [r.message for r in results if not r.ok]:
            if _apart():
                _keep(results, read=True)
            raise AssertionError("\n\n".join(failed))
        return lambda: None

    import pytest

    # The tests of this file. Nothing else holds on to them, so one that was replaced is gone.
    space = sys._getframe(1).f_globals
    tests = space.setdefault("_holdsup_tests", [])

    @pytest.mark.parametrize("rule", [pytest.param(r, id=r.id) for r in results])
    def test(rule: Result) -> None:
        if not all(t() for t in tests):
            pytest.fail("this file has two results of `check_contracts` under the same name, so one of them never runs", pytrace=False)
        if not rule.ok:
            pytest.fail(rule.message, pytrace=False)
        print(rule.message)

    tests.append(weakref.ref(test))
    plugin.made.append((weakref.ref(test), space))
    return test


class _Plugin:
    """Notices a result of `check_contracts` that pytest never runs, and results of `check` that nobody looks at."""

    def __init__(self, manager: Any) -> None:
        self.manager = manager
        self.made: list[tuple[Any, dict[str, Any]]] = []
        self.taken: list[object] = []
        self.results: list[Any] = []
        self.unseen: list[str] = []
        self.said: list[str] = []
        # The files with tests, and whether all of those run, here or in another worker of pytest-xdist.
        self.modules: dict[str, dict[str, Any]] = {}
        self.all = True

    def collected(self) -> bool:
        """Whether pytest already has all of its tests."""
        return bool(getattr(self.manager.get_plugin("session"), "testscollected", 0))

    def pytest_pycollect_makeitem(self, collector: Any, name: str, obj: object) -> None:
        import pytest

        if file := collector.getparent(pytest.Module):
            self.modules[file.obj.__name__] = vars(file.obj)
        # In a class, it is inside a `staticmethod`.
        test = getattr(obj, "__func__", obj)
        if any(test is ref() for ref, _ in self.made) and collector.funcnamefilter(name):
            self.taken.append(test)

    def pytest_deselected(self, items: object) -> None:
        self.all = False

    def pytest_collection_modifyitems(self, session: Any, config: Any, items: list[Any]) -> None:
        import pytest

        class Problem(pytest.Item):
            message = ""

            def runtest(self) -> None:
                pytest.fail(self.message, pytrace=False)

        for message in self.problems(config):
            if not hasattr(config, "workerinput"):
                raise pytest.UsageError(message)
            # pytest-xdist only shows that a worker stopped, and not why.
            item = Problem.from_parent(session, name="holdsup")
            item.message = message
            items.append(item)

    def problems(self, config: Any) -> Iterator[str]:
        """What is never checked, and why."""
        for ref, space in self.made:
            test, file = ref(), space.get("__file__")
            if test and not any(test is x for x in self.taken):
                if name := next((n for n, x in list(space.items()) if x is test), None):
                    how = "Move it to a file whose name pytest looks for, such as `test_contracts.py`" if name.startswith("test") else f"Call it `test_{name}`"
                    yield f"{file}: pytest doesn't take `{name}` for a test, so these contracts are never checked. {how}"
                    continue
                # With `file::test`, pytest doesn't even look into the classes.
                if not any("::" in a for a in config.args):
                    yield f"{file}: pytest doesn't find a result of `check_contracts`, so these contracts are never checked. Write `test_contracts = check_contracts(...)` at the top level of the file"
            # If another one is left, that one fails.
            if not any(t() for t in space["_holdsup_tests"]):
                yield f"{file}: nothing keeps the result of `check_contracts`, so these contracts are never checked. Write `test_contracts = check_contracts(...)`"
        for c in ContractTests._declared:
            space = self.modules.get(c.__module__)
            if space and "<locals>" not in c.__qualname__ and not any(isinstance(x, type) and issubclass(x, c) for x in _values(space)):
                yield f"{space.get('__file__')}: something else has the name of `{c.__qualname__}`, so its contracts are never checked"

    def left(self, session: Any, keep: bool = False) -> Iterator[str]:
        """What nobody looked at or accepted in the whole run. If only some of the tests ran, another one may look at what these didn't.

        After the last test, a plugin can run a test again, and that one can still look at them. So `keep` leaves everything as it is.
        """
        for r in [r for ref in self.results if (r := ref()) is not None and not r.seen]:
            r.seen = not keep
            # The test that looks at it may be one that didn't run here. The rest warns about what isn't fine, and with pytest-xdist that is an error.
            if not (r.early and (r.fine if hasattr(session.config, "workerinput") else not self.all)):
                yield "nobody looked at the results of `check`, which are still there after the last test. Look at `ok` of each"
        away = [c for c in _open.values() if c.early and not self.all and not c.shown]
        if away and not keep:
            _warn("\n\n".join(["nobody looked at these results of `check` in this run, which left out some of the tests, and their rules are not fine:", *(c.result.message for c in away)]))
        if message := _settle([c for c in _open.values() if c not in away], session.testsfailed > 0, keep):
            yield message

    def pytest_runtest_teardown(self, item: Any, nextitem: object) -> None:
        import pytest

        problems = list(self.unseen)
        self.unseen.clear()
        if nextitem is None:
            problems += self.left(item.session, keep=True)
            self.said += problems
        if problems:
            pytest.fail("\n\n".join(problems), pytrace=False)

    def pytest_sessionfinish(self, session: Any) -> None:
        # What came later, as from the end of a fixture or from a thread.
        problems = [*self.unseen, *self.left(session)]
        if problems := [p for p in problems if not session.exitstatus or p not in self.said]:
            self.unseen.clear()
            session.exitstatus = session.exitstatus or 1
            session.config.get_terminal_writer().line("\n\nERROR: " + "\n\n".join(problems), red=True)
            if hasattr(session.config, "workerinput"):
                session.config.workeroutput["shouldfail"] = "\n\n".join(problems)
        _open.clear()


def _running(frame: FrameType | None) -> Iterator[object]:
    """The objects whose methods are running, and what pytest calls its session."""
    while frame:
        yield frame.f_locals.get("self")
        yield frame.f_locals.get("session")
        frame = frame.f_back


def _plugin(frame: FrameType) -> _Plugin | None:
    """Our part of the pytest that is importing this file or running this test, if there is one."""
    for x in _running(frame):
        if manager := getattr(getattr(x, "config", None), "pluginmanager", None):
            if not manager.has_plugin("holdsup"):
                import pytest

                # At the end of a fixture, a test can still check something.
                pytest.hookimpl(trylast=True)(_Plugin.pytest_runtest_teardown)
                manager.register(_Plugin(manager), "holdsup")
            return manager.get_plugin("holdsup")  # type: ignore[no-any-return]
    return None


class ContractTests(unittest.TestCase):
    """A base class for unittest. Each rule is a subtest."""

    paths: Sequence[str] = ()
    accept: Sequence[str] = ()
    _declared: list[type] = []
    _places: dict[tuple[object, str], int] = {}

    def __init_subclass__(cls, **kwargs: Any) -> None:
        super().__init_subclass__(**kwargs)
        by = next(c for c in cls.__mro__ if "test_contracts" in vars(c))
        if by is not ContractTests:
            raise TypeError(f"`test_contracts` in `{by.__name__}` replaces the test of `ContractTests` in `{cls.__name__}`, so its contracts are never checked. Give it another name")
        frame: FrameType | None = sys._getframe(1)
        while frame and frame.f_globals.get("__name__") != cls.__module__:
            frame = frame.f_back
        if frame and ContractTests._places.setdefault((frame.f_code, cls.__qualname__), frame.f_lineno) != frame.f_lineno:
            raise TypeError(f"this file has two classes with the name `{cls.__name__}`, so the contracts of the first one are never checked")
        ContractTests._declared.append(cls)
        _plugin(sys._getframe())  # which counts them

    def test_contracts(self) -> None:
        if type(self) is ContractTests:
            self.skipTest("this is only the base class")
        for r in _check(self.paths, self.accept, (), getattr(sys.modules.get(type(self).__module__), "__file__", None)):
            with self.subTest(r.id):
                if not r.ok:
                    self.fail(r.message)


def _session() -> dict[str, object]:
    """Which modules the tests use, and where they would find others. What holdsup reads has to be the same."""

    def places(m: object) -> list[object]:
        """The file and the folders of a module. A stand-in for one has none."""
        try:
            file = getattr(m, "__file__", None) if isinstance(m, ModuleType) else None
            return [os.path.abspath(file) if file else None, [str(p) for p in getattr(m, "__path__", None) or []]]
        except Exception:  # a module can run any code here
            return [None, []]

    modules = {n: places(m) for n, m in list(sys.modules.items())}
    return {"python": [sys.prefix, sys.version], "path": [os.path.abspath(p) for p in sys.path if isinstance(p, str)], "modules": modules, "cache": sys.pycache_prefix, "hashes": getattr(sys.modules.get("_imp"), "check_hash_based_pycs", "default")}


def _rewritten(file: str) -> str | None:
    """What loads something else for the tests than what is in this file, such as an import hook."""
    from . import _runner

    session = _session()
    if _runner.old_code(file, session["cache"], session["hashes"]):
        return None  # the runner says so, and better
    with open(file, "rb") as f:
        code = compile(f.read(), file, "exec", dont_inherit=True)
    found: dict[str, Any] = {name: m.__spec__ for name, m in list(sys.modules.items()) if isinstance(m, ModuleType) and _same_file(getattr(m, "__file__", None), file)}
    if not found:
        # Nobody imported it yet, so this asks how it would be done.
        for name in _runner.names_of(file):
            try:
                spec = _runner.spec_in_tests(name, session)
            except Exception:  # not every name can be looked for
                continue
            if spec and _same_file(spec.origin, file):
                found[name] = spec
    before, sys.dont_write_bytecode = sys.dont_write_bytecode, True
    try:
        for name, spec in found.items():
            loader = getattr(spec, "loader", None)
            # pytest's own only makes the messages of `assert` better.
            if loader is None or type(loader).__module__ == "_pytest.assertion.rewrite":
                continue
            # What `get_code` gives counts only if Python's own code runs that.
            runs = getattr(getattr(loader, "exec_module", None), "__code__", None)
            if runs is None or runs.co_filename != "<frozen importlib._bootstrap_external>" or not hasattr(loader, "get_code") or not _runner.same_code(loader.get_code(name), code):
                return f"`{type(loader).__name__}`"
    finally:
        sys.dont_write_bytecode = before
    return None


def _found_elsewhere(modules: dict[str, str]) -> str | None:
    """A module that the tests would import from another file than holdsup did. Only here are their import hooks known."""
    from . import _runner

    session = _session()
    for name, file in sorted(modules.items()):
        try:
            theirs = _runner.in_tests(name, session)
        except Exception:  # not every name can be looked for
            continue
        if theirs and not _same_file(theirs[0], file):
            return f"the tests use {theirs[0] or 'something without a file'} for `{name}`, but holdsup read {file}"
    return None


def _changed(names: list[list[Any]]) -> str | None:
    """What is something else in the tests than what holdsup read, such as a value that a `conftest.py` replaced."""
    from . import _fresh, _runner

    # What the proofs use of Python itself. A test can replace that before anything of holdsup is loaded.
    wanted: dict[str, list[str] | None] = {}
    for _, _, name, kind, data in names:
        if kind == "outside":
            wanted[data[0]] = None
        elif kind == "builtin":
            wanted["builtins"] = sorted({name, *(wanted.get("builtins") or ())})
    if what := _fresh.replaced(wanted):
        return f"`{what}` is not Python's own, so what holdsup read is not what runs"

    _fresh.settle(names, sys.modules.get)
    files = {os.path.realpath(file) for _, file, *_ in names}
    of = {module: os.path.realpath(file) for module, file, *_ in names}
    # The tests can load a file more than once, and under any name.
    here: dict[str, list[Any]] = {}

    def add(m: object) -> None:
        try:
            file = object.__getattribute__(m, "__dict__").get("__file__")
        except Exception:  # not a module, or nothing like one
            return
        if isinstance(file, str) and (at := os.path.realpath(file)) in files and not any(m is x for x in here.setdefault(at, [])):
            here[at].append(m)

    for m in list(sys.modules.values()):
        add(m)
    # What a module got from a module that nobody can find any more.
    for _, file, name, kind, _ in names:
        for m in here.get(os.path.realpath(file), []) if kind == "module" else []:
            add(vars(m).get(name))
    try:
        for file, found in here.items():
            for m in found:
                if type(m) is not ModuleType:
                    return f"{file} is a `{type(m).__name__}` and not a plain module, so what holdsup read is not what runs"
                _runner.TREES = {m.__file__: _as_pytest_does(m)} if type(getattr(m.__spec__, "loader", None)).__module__ == "_pytest.assertion.rewrite" else {}
                _runner.parsed.cache_clear()
                _runner.compiled.cache_clear()
                for _, theirs, name, kind, data in names:
                    if os.path.realpath(theirs) != file:
                        continue
                    v = vars(m).get(name)
                    if kind == "module":
                        # The tests can know the other module by another name.
                        ok = any(v is x for x in here.get(of.get(data, ""), []))
                    elif kind == "same":
                        ok = any(name in vars(m) and v is vars(x).get(data[1], x) for x in here.get(of[data[0]], []))
                    else:
                        _runner.as_read(m, name, kind, data, sys.modules.get)
                        continue
                    _runner.expect(ok, f"`{name}` in {m.__file__} is something else")
    except _runner.Mismatch as e:
        return str(e)
    finally:
        _runner.TREES = {}
        _runner.parsed.cache_clear()
        _runner.compiled.cache_clear()
    return None


def _as_pytest_does(m: ModuleType) -> object:
    """The code of a file as pytest changes it, to make better messages for `assert`."""
    try:
        from _pytest.assertion.rewrite import rewrite_asserts

        file = str(m.__file__)
        source = Path(file).read_bytes()
        tree = ast.parse(source, file)
        rewrite_asserts(tree, source, file, m.__spec__.loader.config)  # type: ignore[union-attr]
        return tree
    except Exception as e:
        raise RuntimeError(f"pytest changes every `assert` in {m.__file__}, and holdsup can't work out how, so it isn't clear if that is what it read: {e!r}. With `--assert=plain`, pytest leaves them alone") from None


def _values(space: dict[str, Any]) -> list[Any]:
    """What a file has at its top level, and in the classes there."""
    return [x for v in list(space.values()) for x in (v, *(vars(v).values() if isinstance(v, type) else ()))]


def _same_file(a: object, b: str) -> bool:
    return isinstance(a, str) and os.path.exists(a) and os.path.samefile(a, b)


def _exe(own: str | None) -> str | None:
    """The engine on Windows. There, cmd.exe reads the arguments of a .cmd or .bat file again, so a folder called `x&calc&y` would run `calc`."""
    from ._project import on_path

    if not own:
        return on_path("holdsup.exe")
    own = shutil.which(own) or own
    # Windows leaves out dots and spaces at the end of a name.
    if own.rstrip(". ").lower().endswith((".cmd", ".bat")):
        raise RuntimeError("HOLDSUP_BIN has to be holdsup.exe itself, not a script")
    return own


def _engine() -> tuple[str, dict[str, str]]:
    windows = os.name == "nt"
    if own := os.environ.get("HOLDSUP_BIN"):
        own = windows and _exe(own) or own
        # The engine starts in another folder than the tests.
        return os.path.abspath(own) if os.path.dirname(own) and os.path.exists(own) else own, {}
    here = Path(__file__).resolve().parent
    for name in ("holdsup", "holdsup.exe"):
        if (bundled := here / "_engine" / name).is_file():
            return str(bundled), {"HOLDSUP_LIBRARY": f"python={here.parent}"}
    # What is on PATH may be this package's own command, which has no engine either.
    found = _exe(None) if windows else "holdsup"
    if os.environ.get("HOLDSUP_ON_PATH") or not found:
        return os.path.join(here, "_engine", "holdsup"), {}
    return found, {"HOLDSUP_ON_PATH": "1"}


# With the first `check`, it could be too late to hear of the end of a test.
_plugin(sys._getframe())
