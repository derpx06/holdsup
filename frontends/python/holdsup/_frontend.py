"""`_frontend.py ROOT FILE...` prints a VIR module for the contracts in the proof files. It never runs any of the code."""

import importlib.util
import sys

# Nothing is left behind, neither here nor in the project.
sys.dont_write_bytecode = True
if sys.version_info < (3, 10):
    sys.exit(f"holdsup needs Python 3.10 or newer, and `python3` is {sys.version.split()[0]}")

import ast
import json
import os
import re
import threading
import warnings

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.setrecursionlimit(5000)

import holdsup
from holdsup._lower import Lowerer, annotated, bug, parts_of, printable, shape
from holdsup._project import PROOF, Module, Project, Refuse, normal, place
from holdsup._types import has, names_of


# Python takes any text here for a yes, except a zero.
OPTIMIZED = re.fullmatch(r"(\s*[+-]?0+)?", os.environ.get("PYTHONOPTIMIZE", "")) is None
# It comes after "assuming".
ASSERTS = "Python runs without -O, which would remove every assert"


class Mistake(Exception):
    """A contract that is written wrongly."""

    def __init__(self, node, message):
        super().__init__(message)
        self.node, self.message = node, message


def session(manifest, loaded, modules):
    """What `holdsup.testing` says about the modules of the tests that call it, as far as these contracts use them."""
    file = os.environ.get("HOLDSUP_SESSION")
    if not file:
        return None
    with open(file, encoding="utf-8") as f:
        out = json.load(f)
    names = [n for m in manifest for c in m["contracts"] for n in c.get("names", [])]
    # For `holdsup.testing`, which looks at how the tests load these files.
    with open(file + ".used", "a", encoding="utf-8") as f:
        f.write(json.dumps({"files": sorted(loaded), "modules": modules, "names": [*{str(n): n for n in names if n[0] != PROOF}.values()]}) + "\n")
    used = {n for module, _, _, kind, data in names for n in (module, *(data[:1] if kind == "outside" else []))}
    # The tests can know a file by another name.
    used |= {n for x in {*loaded, *(x for _, x, *_ in names)} for n in names_of(x)}
    used |= {n[:i] for n in used for i in range(len(n)) if n[i] == "."}
    return {**out, "modules": {n: m for n, m in out["modules"].items() if n in used}}


def translate(root, files):
    project = Project(root)
    lw = Lowerer(project)
    reader = Reader(project, lw)
    manifest, loaded, modules = [], set(), {}
    for f in files:
        if OPTIMIZED:
            reader.errors.append({"file": project.shown(f), "line": 1, "message": "PYTHONOPTIMIZE is set, so Python would leave out every `assert`, and a proof counts on them. Unset it first"})
            continue
        try:
            module = project.open(f)
            project.trace()
            loaded |= project.closure - {f}
            modules.update(project.places)
        except Exception as e:
            known = isinstance(e, (SyntaxError, ValueError, OSError))
            reader.errors.append({"file": project.shown(f), "line": getattr(e, "lineno", None) or 1, "message": str(e) if known else bug(e)})
            continue
        contracts = reader.file(module)
        manifest.append({"file": f, "path": project.path, "inner": project.inner, "own": project.own(), "contracts": contracts})
    return {
        "module": {"vir": 1, "language": "python", "frontend": "holdsup-python 0.1.0", "functions": [f for f in lw.functions if f["name"] in reader.needed], "contracts": reader.contracts, "refusals": lw.refusals},
        "errors": reader.errors,
        "sources": sorted(project.files),
        "setup": {"op": "load", "manifest": {"files": manifest, "python": os.environ.get("HOLDSUP_PYTHON3"), "session": session(manifest, loaded, modules)}},
    }


class Reader:
    def __init__(self, project, lw):
        self.project, self.lw = project, lw
        self.contracts, self.errors = [], []
        self.ids = {}
        # What is in each translated function: the functions it calls, and "gap" and "assert" if it has those.
        self.inside = {}
        # What the contracts use. The others were made for a function that then couldn't be read, or for a type that turned out to be too narrow.
        self.needed = set()

    def library(self, node):
        """The holdsup function that `node` names, if it does."""
        if isinstance(node, ast.Name):
            kind, what = self.project.resolve(self.module, node.id, node)
        elif isinstance(node, ast.Attribute) and isinstance(node.value, ast.Name):
            kind, what = self.project.resolve(self.module, node.value.id, node)
            if kind != "outside module":
                return None
            kind, what = "outside", (what, node.attr)
        else:
            return None
        return what[1] if kind == "outside" and what[0] == "holdsup" else None

    def file(self, module):
        self.module = module
        top = []
        # Everything that is a contract, or that looks like one, is read or is an error. If it were neither, it would never be checked.
        direct = {id(s.value.func): s.value for s in module.tree.body if isinstance(s, ast.Expr) and isinstance(s.value, ast.Call)}
        called = {id(n.func): n for n in ast.walk(module.tree) if isinstance(n, ast.Call)}
        for n in ast.walk(module.tree):
            if not isinstance(n, (ast.Name, ast.Attribute)) and id(n) not in called or not isinstance(getattr(n, "ctx", ast.Load()), ast.Load):
                continue
            why = None
            try:
                found = self.library(n)
            except Refuse as e:
                found, why = None, e.reason
            if found == "contract":
                if id(n) in direct:
                    top.append(direct[id(n)])
                else:
                    self.error(n, "`contract` must be called at the top level of the file, and under its own name")
            elif id(n) in called:
                given = {w.arg for w in called[id(n)].keywords}
                if {"inputs", "ensures"} <= given or why and "contract" in (getattr(n, "id", None), getattr(n, "attr", None)):
                    self.error(called[id(n)], f"this looks like a contract, but {why or f'`{ast.unparse(n)}` is not `contract` from holdsup'}. Import `contract` from holdsup by name, and call it directly")
        top.sort(key=lambda call: (call.lineno, call.col_offset))
        out = []
        for call in top:
            cid = self.id(call)
            about = {"id": cid}
            out.append(about)
            try:
                self.contracts.append(self.contract(call, cid, about))
            except Mistake as e:
                self.error(e.node, e.message)
            except Exception as e:
                self.error(call, bug(e))
        return out

    def error(self, node, message):
        self.errors.append({"file": self.module.shown, "line": getattr(node, "lineno", 1), "message": message})

    def id(self, call):
        fn = call.args[0] if call.args else None
        name = fn.id if isinstance(fn, ast.Name) else fn.attr if isinstance(fn, ast.Attribute) else "function"
        base = f"{self.module.shown}#{name}"
        n = self.ids[base] = self.ids.get(base, 0) + 1
        return base if n == 1 else f"{base}.{n}"

    def contract(self, call, cid, about):
        if len(call.args) != 1 or not isinstance(call.args[0], (ast.Name, ast.Attribute)):
            raise Mistake(call, "the first argument must be the name of a function, and everything else is given by name")
        fn = call.args[0]
        parts = {}
        for w in call.keywords:
            if w.arg not in ("inputs", "ensures", "requires", "may_raise", "unroll", "timeout"):
                raise Mistake(w.value, f"`{w.arg or '**'}` is not part of a contract")
            parts[w.arg] = w.value
        if "inputs" not in parts or "ensures" not in parts:
            raise Mistake(call, "a contract needs `inputs` and `ensures`")
        self.unread, self.defaults = None, []
        # The classes of the inputs that can't be read, and those that the rules use.
        self.unclear, self.meant = set(), set()
        # The second one is what the function itself uses.
        self.project.used, self.used = {}, {}
        ranges = {n: self.range(d) for n, d in self.entries(parts["inputs"]).items()}
        if "result" in ranges:
            raise Mistake(parts["inputs"], "an input can't be called `result`, because rules use that name for the result")
        # The function by its own name and file. The proof may have imported something else under a familiar name.
        self.declared = self.project.way(self.module, fn)
        name, result, order, where, promised = self.target(cid, fn, ranges, parts["inputs"])
        ranges = {n: ranges[n] for n in order}
        types = {n: r._type for n, r in ranges.items()}
        about.update(function=where, inputs=[[n, r._vir] for n, r in ranges.items()], result=result)

        source = lambda node: ast.get_source_segment(self.module.source.decode("utf-8", "replace"), node) or ast.unparse(node)

        def borrowed(node):
            uses, own = self.project.borrowed(self.module, node)
            return {"uses": uses, "own": f"{normal(f'({source(node)})')[2:-2]}\n{own}"} if uses else {}

        def rule(label, n, node, with_result):
            f = f"{cid}${label}${n}"
            self.check_names(node, types, with_result)
            before, self.project.used = self.project.used, {}
            if with_result and result is None:
                # Only for the gate, which looks at what the rule says. The function is refused, so nothing gets proven.
                refusals = len(self.lw.refusals)
                read = promised is not None and self.lw.rule(f, self.module, node, types, promised)
                del self.lw.refusals[refusals:]
                self.means()
                self.project.used = {}
                if not read:
                    self.lw.refusals.append({"function": f, "file": self.module.shown, "line": node.lineno, "reason": "the function itself can't be checked"})
            else:
                read = self.lw.rule(f, self.module, node, types, result if with_result else None)
                self.means()
            self.project.used = {**before, **self.project.used}
            about.setdefault(label, []).append([n, place(node)])
            out = {"name": n, "function": f, "text": " ".join(source(node.body).split())}
            out.update(borrowed(node))
            # A gap hides what the code there says, and results that the function can't be seen to have are left out of the rule.
            if not read or "gap" in self.parts(f) or with_result and result is not None and (not result or "gap" in self.parts(name)):
                # The brackets are for a lambda of more than one line.
                out["source"] = "\n".join([normal(f"({source(node)})")[2:-2], *self.project.behind(self.module, node)])
            return out

        group = lambda label, with_result: [rule(label, n, x, with_result) for n, x in self.entries(parts[label]).items()] if label in parts and not self.is_none(parts[label]) else []
        requires, ensures = group("requires", False), group("ensures", True)
        may_raise = parts.get("may_raise")
        if may_raise is not None and self.is_none(may_raise):
            may_raise = None
        may_fail = rule("may_raise", "may_raise", may_raise, False) if may_raise is not None else None
        if not ensures and may_raise is None:
            raise Mistake(parts["ensures"], "`ensures` is empty, so there is nothing to promise")
        about["names"] = list(self.project.used.values())
        used = set().union(*(self.parts(r) for r in (name, *(r["function"] for r in (*requires, *ensures, *([may_fail] if may_fail else []))))))
        self.needed |= used
        kept = self.kept(self.project.used.values())
        # For the gate: where it can't read a rule, it compares the proof file, and comments are no part of that.
        unread = any("source" in r for r in (*requires, *ensures, may_fail) if r)
        return {
            **({"proof": normal(importlib.util.decode_source(self.project.proof.source))} if unread else {}),
            "id": cid,
            "function": name,
            "label": fn.id if isinstance(fn, ast.Name) else fn.attr,
            "target": self.declared,
            "file": self.module.shown,
            "line": call.lineno,
            "inputs": [[n, r._vir] for n, r in ranges.items()],
            "requires": requires,
            "ensures": ensures,
            "may_fail": may_fail,
            "unroll": self.positive(parts, "unroll", max([16, *(r._longest for r in ranges.values())]), int),
            "timeout_ms": int(self.positive(parts, "timeout", 10, (int, float)) * 1000) or 1,
            "trusted": [*self.classes(types), *self.defaults],
            **borrowed(parts["inputs"]),
            "here": [*([ASSERTS] if "assert" in used else []), *(f"`{n}` is {self.project.shown(self.project.places[n])} when the program runs, and not {other}" for n, other in self.project.twice.items()), *(f"`{n}` is Python's own when the program runs, not the file of that name beside {self.project.proof.shown}" for n in self.project.own()), *kept, *(self.looked() if kept else [])],
        }

    def means(self):
        """Notes the classes that a rule uses. Two of them can have the same name, and nothing else in the VIR tells them apart."""
        self.meant |= {f"{module}.{name}" for module, _, name, kind, _ in self.project.used.values() if kind in ("class", "enum", "namedtuple") and module != PROOF}

    def classes(self, types):
        """What a contract means by a class: which one, and that nothing is known about a subclass, which can have other methods."""
        names, todo = {*self.unclear}, [*types.values()]
        while todo:
            for a in todo.pop():
                if a[0] in ("record", "named") and a[1] not in ("dict", "?"):
                    names.add(a[1].removeprefix(f"{PROOF}."))
                todo += parts_of(a)
        rules = sorted(self.meant - names)
        return [*(f"every {n} is exactly that class, and not a subclass of it" for n in sorted(names)), *([f"the rules mean these classes: {', '.join(rules)}"] if rules else [])]

    def kept(self, names):
        """What a proof takes for granted about the function and all that it uses from around it. No search finds all code that could change it."""
        by = {}
        for module, file, name, kind, data in names:
            # `from shop import RATE` makes a second name, and replacing either of them changes something.
            if module != PROOF and (kind != "outside" or data[0] in ("math", "bisect", "itertools", "operator")):
                by.setdefault(self.project.shown(file), {}).setdefault(name.split(".")[0], set()).add(kind)
        if not by:
            return []
        item = lambda n, kinds: f"the defaults of {n}" if kinds == {"default"} else n
        parts = [f"{', '.join(sorted(item(n, kinds) for n, kinds in found.items()))} ({file})" for file, found in sorted(by.items())]
        return ["nobody replaces or changes these while the program runs: " + " and ".join(parts)]

    def looked(self):
        """Where nobody looked for code that does. That depends on the computer, so the lock doesn't have it."""
        changes = self.project.changes
        changes.begin()
        shown = lambda folder: os.path.relpath(folder, os.path.realpath(self.project.root)).replace(os.sep, "/")
        where = f" in {shown(changes.top)}" if shown(changes.top) != "." else ""
        but = []
        if changes.cut:
            but.append(f"not in all of it: {changes.cut}")
        elif not changes.sure:
            but.append(f"not above {'that' if where else 'this'} folder, because no .git or pyproject.toml says where the project starts")
        if changes.around and not where:
            but.append(f"not in the project around this one, in {shown(changes.around)},")
        unread = {f for f in changes.unread if f.startswith(os.path.join(changes.top, ""))}
        # holdsup's own folder has no code of the project.
        if left := sorted(x for x in {*map(shown, {*changes.left, *unread})} if ".holdsup" not in x.split("/")):
            but.append(f"not in {', '.join(left[:3])}" + (f" and {len(left) - 3} more" if left[3:] else ""))
        where += ", but " + " and ".join(but).rstrip(",") if but else ""
        return [f"holdsup looked for code that replaces something{where}"] if where else []

    def parts(self, name):
        """The names of a translated function and of all that it calls, and "gap" and "assert" if there are any."""
        for f in self.lw.functions[len(self.inside) :]:
            found, todo = set(), [f["body"]]
            while todo:
                x = todo.pop()
                if isinstance(x, dict):
                    found |= {"gap", "assert"} & x.keys()
                    if "call" in x:
                        found.add(x["call"])
                    todo += x.values()
                elif isinstance(x, list):
                    todo += x
            self.inside[f["name"]] = found
        out, todo = set(), [name]
        while todo:
            x = todo.pop()
            if x not in out:
                out.add(x)
                todo += self.inside.get(x, ())
        return out

    def is_none(self, node):
        return isinstance(node, ast.Constant) and node.value is None

    def positive(self, parts, name, default, kinds):
        if name not in parts or self.is_none(parts[name]):
            return default
        x = self.constant(parts[name])
        if isinstance(x, bool) or not isinstance(x, kinds) or not 0 < x < 1e6:
            raise Mistake(parts[name], f"`{name}` must be a positive number")
        return x

    def target(self, cid, fn, ranges, inputs):
        """The VIR function to check, its result type, its parameters in order, where it is, and the type its annotation gives.

        Only a function that can't be read has the last one, and only that one has no result type.
        """
        name = f"{cid}$call"
        order = list(ranges)
        where = promised = None
        try:
            if self.unread:
                raise self.unread
            if isinstance(fn, ast.Name):
                kind, what = self.project.resolve(self.module, fn.id, fn)
            else:
                kind, what = self.project.resolve(self.module, fn.value.id, fn) if isinstance(fn.value, ast.Name) else (None, None)
                if kind != "module":
                    raise Refuse(fn, "only a function referred to by its name is supported here")
                kind, what = self.project.member(what, fn.attr, fn)
            if kind != "function":
                raise Refuse(fn, f"`{ast.unparse(fn)}` is not a plain function that can be read")
            module, node = what
            where = [module.name, place(node), []]
            self.declared = f"{module.shown}#{node.name}"
            a = node.args
            params = [p.arg for p in (*a.posonlyargs, *a.args, *a.kwonlyargs)]
            if not (a.vararg or a.kwarg):
                wrong = [n for n in ranges if n not in params]
                if wrong:
                    raise Mistake(inputs, f"`{wrong[0]}` is not a parameter of the function. It has: {', '.join(params) or 'none'}")
                missing = [n for n in params[: len(params) - len(a.kwonlyargs) - len(a.defaults)] if n not in ranges]
                missing += [p.arg for p, d in zip(a.kwonlyargs, a.kw_defaults) if d is None and p.arg not in ranges]
                if missing:
                    raise Mistake(inputs, f"there is no range for `{missing[0]}`")
                order = [n for n in params if n in ranges]
                self.defaults = [f"{n} has its default value" for n in params if n not in ranges]
                skipped = next((i for i, p in enumerate(a.posonlyargs) if p.arg not in ranges), None)
                if skipped is not None and any(p.arg in ranges for p in a.posonlyargs[skipped:]):
                    raise Mistake(inputs, f"there is no range for `{a.posonlyargs[skipped].arg}`")
                where[2] = [p.arg for p in a.posonlyargs]
            # What is only there to find the function is nothing that the function uses.
            found, self.project.used = self.project.used, {}
            try:
                entry = self.lw.function(module, node, {n: ranges[n]._type for n in order})
            finally:
                self.used, self.project.used = {**self.used, **self.project.used}, {**found, **self.project.used}
            if has(entry.result, "function", "table"):
                raise Refuse(node, "a function that gives back a function, or a dict or set of constants, is not supported", module)
            self.project.changes.check(self.project.used.values(), node)
            return entry.name, entry.result, order, where, None
        except Refuse as e:
            self.lw.refuse(name, e, fn, self.module)
            if where and node.returns:
                used = dict(self.project.used)
                try:
                    promised = annotated(self.project, module, node.returns)
                except (Refuse, RecursionError):
                    pass
                self.project.used = used
            return name, None, order, where, promised

    def entries(self, node):
        """The entries of a dict with strings as keys."""
        node = self.origin(node)
        if not isinstance(node, ast.Dict):
            raise Mistake(node, "write this in place, as `{\"name\": value}`")
        out = {}
        for k, v in zip(node.keys, node.values):
            if not isinstance(k, ast.Constant) or type(k.value) is not str:
                raise Mistake(k or v, "every name must be a plain string")
            if k.value in out:
                raise Mistake(k, f"`{k.value}` is given twice")
            if k.value.encode("utf-8", "replace").decode() != k.value:
                raise Mistake(k, "this name has characters that are not text")
            out[k.value] = v
        return out

    def check_names(self, node, inputs, with_result):
        if not isinstance(node, ast.Lambda):
            raise Mistake(node, "write the rule in place, as a lambda")
        a = node.args
        names = [p.arg for p in (*a.posonlyargs, *a.args, *a.kwonlyargs)]
        if a.posonlyargs or a.vararg or a.defaults or any(a.kw_defaults):
            raise Mistake(node, "a rule only has plain parameters: " + ("`result` and " if with_result else "") + "the names of inputs")
        for n in names:
            if n not in inputs and not (with_result and n == "result"):
                raise Mistake(node, f"`{n}` is not an input. A rule's parameters are " + ("`result` and " if with_result else "") + "the names of inputs it uses" if n != "result" else "this rule is about the inputs, so there is no `result` yet")
        if a.kwarg and a.kwarg.arg in {x.id for x in ast.walk(node.body) if isinstance(x, ast.Name)}:
            raise Mistake(node, f"`{a.kwarg.arg}` can't be used. Name the inputs that the rule needs")

    def resolve(self, module, node):
        """What a name in the contract itself means. The runner compares the whole contract, so it need not check this name."""
        before, self.project.used = self.project.used, {}
        try:
            return self.project.resolve(module, node.id, node)
        except Refuse as e:
            raise Mistake(node, e.reason)
        finally:
            self.project.used = before

    def origin(self, node):
        """Follows a name to the value that it was given."""
        for _ in range(20):
            if not isinstance(node, ast.Name):
                break
            kind, what = self.resolve(self.module, node)
            if kind != "constant" or what[0] is not self.module:
                break
            node = what[1]
        return node

    def constant(self, node):
        """A number, string or `None` that can be worked out from the text."""
        module = self.module
        fail = Mistake(node, "this must be a constant that can be read from the text, such as `100` or `MAX_PRICE`")

        def value(n, module, depth=0):
            if depth > 50:
                raise fail
            if isinstance(n, ast.Constant) and (n.value is None or type(n.value) in (int, float, str)):
                return n.value
            if isinstance(n, ast.Name):
                kind, what = self.resolve(module, n)
                if kind != "constant":
                    raise fail
                return value(what[1], what[0], depth + 1)
            if isinstance(n, ast.UnaryOp) and isinstance(n.op, ast.USub):
                x = value(n.operand, module, depth + 1)
                if isinstance(x, (int, float)):
                    return -x
            if isinstance(n, ast.BinOp):
                a, b = value(n.left, module, depth + 1), value(n.right, module, depth + 1)
                if isinstance(a, (int, float)) and isinstance(b, (int, float)):
                    if isinstance(n.op, ast.Add):
                        return a + b
                    if isinstance(n.op, ast.Sub):
                        return a - b
                    if isinstance(n.op, ast.Mult):
                        return a * b
                    if isinstance(n.op, ast.Pow) and type(a) is type(b) is int and 0 <= b <= 4096 and abs(a) <= 1024:
                        return a**b
            raise fail

        return value(node, module)

    def range(self, node):
        call = self.origin(node)
        try:
            kind = self.library(call.func) if isinstance(call, ast.Call) else None
        except Refuse as e:
            raise Mistake(node, e.reason)
        makers = {"ints": holdsup.ints, "floats": holdsup.floats, "bools": holdsup.bools, "one_of": holdsup.one_of, "texts": holdsup.texts, "lists": holdsup.lists, "tuples": holdsup.tuples, "optional": holdsup.optional}
        if kind not in (*makers, "record"):
            raise Mistake(node, "use a range from holdsup here, such as `ints(0, 100)`")
        if any(isinstance(a, ast.Starred) for a in call.args) or any(w.arg is None for w in call.keywords):
            raise Mistake(node, "`*` and `**` are not supported here")
        nested = kind in ("lists", "tuples", "optional")
        value = lambda n, inner: self.range(n) if inner else self.constant(n)
        try:
            if kind == "record":
                if len(call.args) != 1:
                    raise Mistake(node, "`record` takes a class, and a range for every field by name")
                return self.record(call.args[0], {w.arg: self.range(w.value) for w in call.keywords})
            args = [value(a, nested) for a in call.args]
            if any(isinstance(a, str) and not a.isascii() and printable(a) != a for a in args):
                raise Mistake(node, "a text in the ranges has characters that are not text")
            return makers[kind](*args, **{w.arg: value(w.value, nested and w.arg not in ("min", "max")) for w in call.keywords})
        except (ValueError, TypeError, OverflowError) as e:
            raise Mistake(node, str(e))

    def record(self, cls, fields):
        kind = None
        try:
            if not isinstance(cls, ast.Name):
                raise Mistake(cls, "`record` needs the name of a class")
            kind, what = self.project.resolve(self.module, cls.id, cls)
            names = None
            if kind in ("class", "constant"):
                made = shape(self.project, (kind, what), cls)
                names = made.names
            elif (kind, what) != ("builtin", "dict"):
                raise Mistake(cls, "`record` needs a dataclass, a named tuple, a TypedDict or `dict`")
        except Refuse as e:
            # The contract is fine, but the class is beyond this translator.
            self.unread = e
            if kind == "class":
                self.unclear.add(f"{what[0].name}.{what[1].name}".removeprefix(f"{PROOF}."))
            names = list(fields)
        if names is None:
            return holdsup._record("dict", sorted(fields), fields, dict)
        if self.unread:
            return holdsup._record("?", names, fields, dict)
        return holdsup._record(made.cls, names, fields, dict, made.kind)


if __name__ == "__main__":
    # The frontend's standard output is one JSON object, and warnings about the code are not our business.
    warnings.simplefilter("ignore")
    if hasattr(sys, "set_int_max_str_digits"):
        sys.set_int_max_str_digits(0)
    root, *files = sys.argv[1:]
    # Deeply nested code needs more stack than the main thread has on Windows, and Python 3.10 crashes if there is too little.
    threading.stack_size(64 << 20)
    text = []
    work = threading.Thread(target=lambda: text.append(json.dumps(translate(os.path.abspath(root), [os.path.abspath(f) for f in files]))))
    work.start()
    work.join()
    # An error has been printed by then.
    print(*text) if text else sys.exit(1)
