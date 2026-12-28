"""Reads Python files, and works out what a name at module level refers to. Nothing is ever imported or run.

The runner repeats every answer with the real modules (`check` in `_runner.py`), so a program that rebinds names in a way
that can't be seen here is an error, never a wrong proof.
"""

import ast
import builtins
import functools
import hashlib
import importlib
import io
import os
import re
import symtable
import sys
import textwrap
import tokenize

FUNCTIONS = (ast.FunctionDef, ast.AsyncFunctionDef)
COMPREHENSIONS = (ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp)
# The name that the runner gives to a proof file.
PROOF = "holdsup_proof"
# What a file of a module can end with. The last ones are made from other code, and only some of them are in a repository.
MODULES = (".py", ".pyi", ".pyx", ".so", ".pyd")
# With these, code can use names that are not written in it.
HIDDEN = {"eval", "exec", "globals", "locals", "vars", "__import__", "compile"}
REFLECTS = re.compile(rb"\b(globals|locals|vars|exec|eval|__dict__|__getattr__|setattr|modules)\b").search
# Modules whose meaning is built in to the translator.
KNOWN = {"math", "bisect", "itertools", "operator", "collections", "dataclasses", "enum", "typing", "typing_extensions", "holdsup"}


class Refuse(Exception):
    """The translator can't say exactly what this code does."""

    def __init__(self, node, reason, module=None):
        super().__init__(reason)
        self.node, self.reason, self.module = node, reason, module


def on_path(name):
    """A program on PATH, but never one in the current folder, where Windows looks first. A project could bring its own."""
    return next((f for d in os.get_exec_path() if os.path.isabs(d) and os.path.isfile(f := os.path.join(d, name)) and os.access(f, os.X_OK)), None)


def first_file(base):
    """The file of the module `base`, or its folder if it has no file."""
    return next((f for f in (os.path.join(base, "__init__.py"), base + ".py") if os.path.isfile(f)), base if os.path.isdir(base) else None)


def open_bytes(file):
    with open(file, "rb") as f:
        return f.read()


class Module:
    def __init__(self, name, file, shown):
        self.name, self.file, self.shown = name, file, shown
        self.package = name if os.path.basename(file) == "__init__.py" else name.rpartition(".")[0]
        with open(file, "rb") as f:
            self.source = f.read()
        self.tree = ast.parse(self.source, file)
        # Every place that binds each name, and whether that is a plain statement of the file.
        self.bindings = {}
        # Every `from ... import *`.
        self.star = []
        for s in self.tree.body:
            self.bind(s, s)
        for n in ast.walk(self.tree):
            if isinstance(n, ast.Global):
                for name in n.names:
                    self.bindings.setdefault(name, []).append((n, False))

    @functools.cached_property
    def stored(self):
        """Each statement of the file that sets attributes, such as `shop.f = g`, and their names. Not those of `self`."""
        found = ((s, {n.attr for n in ast.walk(s) if isinstance(n, ast.Attribute) and isinstance(n.ctx, ast.Store) and getattr(n.value, "id", "") != "self"}) for s in self.tree.body)
        return [(s, names) for s, names in found if names]

    def text(self, statements):
        """The lines of some of the file's own statements."""
        lines = self.source.decode("utf-8", "replace").replace("\r\n", "\n").split("\n")
        first = lambda s: min([s.lineno, *(d.lineno for d in getattr(s, "decorator_list", []))])
        return "".join(line + "\n" for s in statements for line in lines[first(s) - 1 : s.end_lineno])

    def bind(self, n, top):
        def add(name):
            self.bindings.setdefault(name, []).append((top, n is top or isinstance(n, ast.Name) and isinstance(top, (ast.Assign, ast.AnnAssign))))

        if isinstance(n, (*FUNCTIONS, ast.ClassDef)):
            add(n.name)
            rest = [*n.decorator_list, *([n.args, *([n.returns] if n.returns else [])] if isinstance(n, FUNCTIONS) else [*n.bases, *n.keywords])]
        elif isinstance(n, (ast.Import, ast.ImportFrom)):
            for a in n.names:
                if a.name == "*":
                    self.star.append(n)
                add(a.asname or a.name.split(".")[0])
            rest = []
        elif isinstance(n, ast.Lambda):
            rest = [n.args]
        elif isinstance(n, COMPREHENSIONS):
            # The loop variables belong to the comprehension, but `:=` binds outside it.
            rest = [x for x in ast.walk(n) if isinstance(x, ast.NamedExpr)]
        else:
            if isinstance(n, ast.Name) and not isinstance(n.ctx, ast.Load):
                add(n.id)
            if isinstance(n, ast.Attribute) and not isinstance(n.ctx, ast.Load) and isinstance(n.value, ast.Name):
                # `f.x = ...` changes what `f` is, so it counts as another definition.
                self.bindings.setdefault(n.value.id, []).append((top, False))
            for name in (getattr(n, "name", None), getattr(n, "rest", None)):
                if isinstance(name, str):
                    add(name)
            rest = ast.iter_child_nodes(n)
        for c in rest:
            self.bind(c, top)


class Project:
    def __init__(self, root):
        self.root = root
        self.proof = None
        self.path = []
        self.files = set()
        self.imported_by = {}
        self.changes = _changes.Changes(self)
        # What the runner should find under which names.
        # Filled for one contract at a time, and for one function at a time while that is translated.
        self.used = {}
        self.reading = {}

    def shown(self, file):
        try:
            r = os.path.relpath(file, self.root)
        except ValueError:  # another drive on Windows
            r = file
        return (file if r.startswith("..") else r).replace(os.sep, "/")

    def open(self, file):
        """Starts on a proof file. Every proof file gets its own copies of the modules, as in the runner."""
        self.path = search_path(self.root, file)
        self.modules = {}
        # The modules that only `behind` looked at.
        self.others = {}
        # (class, name) -> the module and the code of a method of a class whose fields are known.
        self.methods = {}
        # The name of a method with its class, by its code.
        self.owners = {}
        self.files.add(file)
        self.proof = Module(PROOF, file, self.shown(file))
        return self.proof

    def top(self, name):
        """Where a module at the top is looked for. Python's own `logging` is not looked for in the folder of a package, so a module of the same name there is another one."""
        return self.path[1:] if name in self.own() else self.path

    def own(self):
        """Python's own modules that have a namesake in the folder of the proof file, if that is the folder of a package."""
        first = os.path.join(self.path[0], "")
        if first == os.path.join(self.root, "") or not os.path.isfile(first + "__init__.py"):
            return []
        return sorted({f.removesuffix(".py") for f in os.listdir(first)} & sys.stdlib_module_names)

    def find(self, name, node):
        """The project's module of this name, or `None` if it is not part of the project."""
        if name in self.modules:
            return self.modules[name]
        *parents, last = name.split(".")
        folders = self.top(name)
        if parents:
            parent = self.find(".".join(parents), node)
            if parent is None:
                return None
            folders = parent.folders if isinstance(parent, Namespace) else [os.path.dirname(parent.file)]
            if isinstance(parent, Module) and os.path.basename(parent.file) != "__init__.py":
                raise Refuse(node, f"there is no module `{name}`")
        found, spaces = None, []
        for d in folders:
            base = os.path.join(d, last)
            file = next((f for f in (os.path.join(base, "__init__.py"), base + ".py") if os.path.isfile(f)), None)
            if file:
                self.files.add(file)
                try:
                    found = Module(name, file, self.shown(file))
                except (SyntaxError, ValueError, OSError) as e:
                    raise Refuse(node, f"`{self.shown(file)}` can't be read: {e}")
                break
            if os.path.isdir(base):
                spaces.append(base)
        if not found and spaces and name not in KNOWN:
            found = Namespace(name, spaces)
        self.modules[name] = found
        return found

    def trace(self):
        """Notes every file of the project that loading the proof can run. Any of them can change what the others mean."""
        # ponytail: a name that is worked out, as in `importlib.import_module(name)`, is not seen.
        folders, todo, where, tops = {"": self.path}, [("", self.proof.file)], {}, set()
        self.closure = {self.proof.file}
        # The files that each file can load.
        self.needs = {}

        def load(name):
            if name in folders:
                return
            parent, _, last = name.rpartition(".")
            load(parent)
            folders[name] = []
            spaces = []
            for d in folders[parent] if parent else self.top(name):
                base = os.path.join(d, last)
                for f, package, inner in ((os.path.join(base, "__init__.py"), name, [base]), (base + ".py", parent, [])):
                    if os.path.isfile(f):
                        self.files.add(f)
                        self.closure.add(f)
                        where[name] = package, f
                        todo.append((package, f))
                        folders[name] = inner
                        return
                if os.path.isdir(base):
                    spaces.append(base)
            folders[name] = spaces

        def bases(package, file):
            """The modules that the imports of a file name, and what they take from them."""
            for level, source, names in self.imports(file):
                around = package.split(".") if package else []
                if level <= len(around) and (level or source.split(".")[0] != "holdsup"):
                    yield ".".join([*(around[: len(around) - level + 1] if level else []), *([source] if source else [])]), names

        while todo:
            package, file = todo.pop()
            needs = self.needs.setdefault(file, set())
            if file != self.proof.file:
                tops |= {source.split(".")[0] for level, source, _ in self.imports(file) if not level}
            for base, names in bases(package, file):
                load(base)
                parts = base.split(".")
                loaded = [".".join(parts[: i + 1]) for i in range(len(parts))]
                for n in names:
                    # With `*`, `__all__` can name any module of the package.
                    inside = [f.removesuffix(".py") for d in folders[base] for f in os.listdir(d)] if n == "*" else [n]
                    for x in filter(str.isidentifier, inside):
                        load(f"{base}.{x}")
                        loaded.append(f"{base}.{x}")
                needs |= {where[m][1] for m in loaded if m in where}
        self.places = {name: file for name, (_, file) in where.items()}
        # Python looks in the folder that a program starts in, and nobody knows here which one that is. So another file can be meant.
        self.twice = {}
        for name in sorted(tops & self.places.keys()):
            others = [f for d in self.path for f in (os.path.join(d, name, "__init__.py"), os.path.join(d, f"{name}.py")) if os.path.isfile(f) and not os.path.samefile(f, self.places[name])]
            if others or name in sys.stdlib_module_names:
                self.twice[name] = self.shown(others[0]) if others else f"Python's own `{name}`"
        # No program starts in the folder of a package. The runner looks at what is installed.
        here = os.path.join(self.path[0], "")
        self.inner = [n for n in sorted(tops & self.places.keys()) if here != os.path.join(self.root, "") and os.path.exists(here + "__init__.py") and self.places[n].startswith(here)]

    def imports(self, file):
        """Every import in a file, also those inside functions: how many dots, the module, and the names from it."""
        if file not in self.imported_by:
            out = self.imported_by[file] = []
            try:
                with open(file, "rb") as f:
                    tree = ast.parse(f.read(), file)
            except (SyntaxError, ValueError, OSError, RecursionError, MemoryError):
                return out
            for s in ast.walk(tree):
                if isinstance(s, ast.Import):
                    out += [(0, a.name, []) for a in s.names]
                elif isinstance(s, ast.ImportFrom):
                    out.append((s.level, s.module or "", [a.name for a in s.names]))
        return self.imported_by[file]

    def loads(self, file, other):
        """Whether loading a file can load the other one, so that one of them can see the other half done."""
        seen, todo = set(), [file]
        while todo:
            f = todo.pop()
            # A package is always loaded before what is in it, at least in part.
            around = os.path.basename(f) == "__init__.py" and f != file and file.startswith(os.path.join(os.path.dirname(f), ""))
            if f not in seen and not around:
                seen.add(f)
                todo += self.needs.get(f, ())
        # Nobody knows what a name that is worked out loads.
        return other in seen or any(re.search(rb"\bimport_module\b|\b__import__\b", open_bytes(f)) for f in seen)

    def inside(self, module, name):
        """Whether a package has a file or a folder of this name. Whoever imports that gives the package this name."""
        folders = module.folders if isinstance(module, Namespace) else [os.path.dirname(module.file)] if module.package == module.name else []
        return any(name in modules_in(d) for d in folders)

    def way(self, module, fn):
        """Which function an expression leads to, for the gate to compare: `file#name`. Nothing is ever proven with it.

        Where that depends on more than names, the code that decides it is there as well, or all of a file.
        """
        places, codes, seen = set(), {}, set()
        kept, self.modules, used, self.used = self.modules, {**self.others, **self.modules}, self.used, {}

        def whole(m):
            codes[m.shown, 0] = f"all of {m.shown} ({hashlib.sha256(normal(m.text(m.tree.body)).encode()).hexdigest()})"

        def text(m, s):
            """A statement without what is inside of its functions: another body is not another function."""
            lines = m.text([s]).split("\n")
            first = min([s.lineno, *(d.lineno for d in getattr(s, "decorator_list", []))])
            for n in ast.walk(s):
                if isinstance(n, FUNCTIONS) and n.body[0].lineno > n.lineno:
                    start = min([n.body[0].lineno, *(d.lineno for d in getattr(n.body[0], "decorator_list", []))])
                    lines[start - first : n.end_lineno - first + 1] = [""] * (n.end_lineno - start + 1)
            codes[m.shown, s.lineno] = normal("\n".join(lines))
            # What the statement uses decides as well.
            inner = {id(c) for n in ast.walk(s) if isinstance(n, FUNCTIONS) for x in n.body for c in ast.walk(x)}
            rest = [n for n in ast.walk(s) if id(n) not in inner]
            within = {id(n.value) for n in rest if isinstance(n, ast.Attribute)}
            for n in rest:
                if isinstance(n, (ast.Name, ast.Attribute)) and id(n) not in within:
                    expression(m, n, False)
                elif isinstance(n, (ast.Import, ast.ImportFrom)):
                    imported(m, n, None, ())

        def expression(m, n, must=True):
            rest = ()
            while isinstance(n, ast.Attribute):
                rest, n = (n.attr, *rest), n.value
            if isinstance(n, ast.Name):
                follow(m, n.id, rest, must)

        def follow(m, name, rest, must=True):
            if (m, name, rest) in seen or name == "contract":
                return
            seen.add((m, name, rest))
            if REFLECTS(m.source):
                whole(m)
            given = [s for s, _ in m.bindings.get(name, ())]
            for s, _ in m.bindings.get("*", ()):
                # Not a file that certainly doesn't have the name.
                stars = [x for x in m.star if x is s or s.lineno <= x.lineno <= s.end_lineno]
                if any(gives(m, x, name) for x in stars):
                    given.append(s)
            given = sorted({s.lineno: s for s in given}.values(), key=lambda s: s.lineno)
            s = given[0] if len(given) == 1 else None
            if s is None or isinstance(s, ast.Global):
                if given or must:
                    places.add(".".join((f"{m.shown}#{name}", *rest)))
                    # Nothing says what it is, or more than one place does.
                    if not given or any(isinstance(s, ast.Global) for s in given):
                        whole(m)
                for s in given:
                    text(m, s)
            elif isinstance(s, (ast.Import, ast.ImportFrom)):
                imported(m, s, name, rest)
            elif isinstance(s, (ast.Assign, ast.AnnAssign)) and isinstance(s.value, (ast.Name, ast.Attribute)) and all(isinstance(t, ast.Name) for t in getattr(s, "targets", [getattr(s, "target", None)])):
                n, tail = s.value, rest
                while isinstance(n, ast.Attribute):
                    n, tail = n.value, (n.attr, *tail)
                follow(m, n.id, tail) if isinstance(n, ast.Name) else text(m, s)
            else:
                places.add(".".join((f"{m.shown}#{name}", *rest)))
                methods = [x for x in s.body if isinstance(x, FUNCTIONS) and x.name in rest[:1]] if isinstance(s, ast.ClassDef) else []
                plain = isinstance(s, FUNCTIONS) and not rest or isinstance(s, ast.ClassDef) and (not rest or methods and len(rest) == 1 and not any(isinstance(n, (ast.Name, ast.alias)) and rest[0] in (getattr(n, "id", ""), getattr(n, "name", ""), getattr(n, "asname", "")) and not isinstance(getattr(n, "ctx", None), ast.Load) for x in s.body if x not in methods for n in ast.walk(x)))
                if not (plain or not rest and isinstance(getattr(s, "value", None), ast.Lambda)):
                    text(m, s)
                    # A list or a dict can be filled later.
                    for x in m.tree.body:
                        if not isinstance(x, (*FUNCTIONS, ast.ClassDef)) and any(isinstance(n, ast.Name) and n.id == name for n in ast.walk(x)) and "contract" not in ast.unparse(getattr(getattr(x, "value", None), "func", ast.Constant(0))):
                            text(m, x)

        def gives(m, s, name):
            try:
                return s.module != "holdsup" and self.brings(m, s, name, fn)
            except Refuse:
                return True

        def imported(m, s, name, rest):
            """What an import statement gives to `name`, or to all of its names."""
            for a in s.names:
                here = a.asname or (a.name.split(".")[0] if isinstance(s, ast.Import) else a.name)
                if name is not None and here not in (name, "*"):
                    continue
                if isinstance(s, ast.ImportFrom):
                    into(m, s, (*((a.name,) if a.name != "*" else (name,) if name else ()), *rest))
                else:
                    into(m, a.name if a.asname else here, rest)

        def into(m, source, rest):
            """`rest` of a module: a name in it, or a module inside of it."""
            try:
                source = source if isinstance(source, str) else self.source(m, source, fn)
                found = self.find(source, fn) if source.split(".")[0] != "holdsup" else None
                if found is None or not rest:
                    places.add(f"{getattr(found, 'shown', source)}#{'.'.join(rest)}")
                    return
                known = isinstance(found, Module) and (rest[0] in found.bindings or any(gives(found, x, rest[0]) for x in found.star))
                if known:
                    follow(found, rest[0], rest[1:])
                inside = self.find(f"{source}.{rest[0]}", fn) if isinstance(found, Namespace) or found.package == found.name else None
                if inside:
                    into(m, f"{source}.{rest[0]}", rest[1:])
                elif not known:
                    places.add(f"{getattr(found, 'shown', source)}#{'.'.join(rest)}")
                    if isinstance(found, Module):
                        whole(found)
            except Refuse:
                whole(m)

        try:
            expression(module, fn)
            # `shop.f = g` in one of these files, for any of the names on the way.
            size = 0
            while size != len(seen):
                size = len(seen)
                names = {x for _, name, rest in seen for x in (name, *rest)}
                for m in {m for m, _, _ in seen}:
                    for s, stored in m.stored:
                        if not names.isdisjoint(stored):
                            whole(m) if isinstance(s, (*FUNCTIONS, ast.ClassDef)) else text(m, s)
        finally:
            self.modules, self.used = kept, used
        out = ", ".join(sorted(places)) + "".join(f"\n{c}" for _, c in sorted(codes.items()))
        # A person reads this. Whatever is longer than a page is only compared.
        return out if len(out) < 3000 else f"{out[:200]} ... ({len(out)} characters, {hashlib.sha256(out.encode()).hexdigest()})"

    def behind(self, module, node):
        """The text of everything in the project that this code reaches by name, for the gate to compare.

        Where a name can't be followed, the whole file is there instead. Nothing is translated, and nothing is ever proven with it.
        """
        out, seen, todo = {}, set(), []
        # The names that the code takes from values, and those that it has in quotes, as for `getattr`.
        named = set()
        # What is found here must not change what the runner is told.
        before, self.modules = self.modules, {**self.others, **self.modules}

        def whole(m):
            if (m.shown, "") not in out:
                out[m.shown, ""] = normal(m.text(m.tree.body))

        def code(m, node):
            """Follows what a piece of code uses."""
            if id(node) in seen:
                return
            seen.add(id(node))
            nodes = list(ast.walk(node))
            named.update(n.attr for n in nodes if isinstance(n, ast.Attribute))
            named.update(n.value for n in nodes if isinstance(n, ast.Constant) and isinstance(n.value, str))
            for n in nodes:
                if isinstance(n, (ast.Import, ast.ImportFrom)):
                    for a in n.names:
                        imported(m, n, a, None)
            parts, bare = {}, set()
            inner = {id(n.value): n.attr for n in nodes if isinstance(n, ast.Attribute)}
            for n in nodes:
                if isinstance(n, ast.Name):
                    parts.setdefault(n.id, set()).add(inner[id(n)]) if id(n) in inner else bare.add(n.id)
            for x in outer_names(node):
                todo.append((m, x, None if x in bare else frozenset(parts.get(x, ())) or None))

        def member(found, name, attributes, sure=True):
            """`name` in a module or a package. After `import *`, it is not sure to be there."""
            known = isinstance(found, Module) and (name in found.bindings or found.star)
            if known:
                todo.append((found, name, attributes))
            if not known or found.star:
                inside = self.find(f"{found.name}.{name}", None) if isinstance(found, Namespace) or found.package == found.name else None
                if inside:
                    used(inside, attributes)
                elif sure and not known and isinstance(found, Module):
                    whole(found)

        def used(found, attributes):
            """A module, and what the code takes from it, if that can be seen."""
            if attributes:
                for a in attributes:
                    member(found, a, None)
            elif isinstance(found, Module) and (found.shown, "") not in seen:
                seen.add((found.shown, ""))
                whole(found)
                code(found, found.tree)

        def imported(m, s, a, attributes, sure=True):
            """What `import a` or `from ... import a` brings into `m`."""
            try:
                source = a.name if isinstance(s, ast.Import) else self.source(m, s, None)
            except Refuse:
                return whole(m)
            if source.split(".")[0] == "holdsup":
                return
            try:
                found = self.find(source, None)
                if found is None:
                    out[m.shown, a.asname or a.name] = f"from {source} import {a.name}" if isinstance(s, ast.ImportFrom) else f"import {source}"
                elif isinstance(s, ast.ImportFrom):
                    member(found, a.name, attributes, sure)
                elif a.asname or "." not in source:
                    used(found, attributes)
                else:
                    # `import a.b` gives the name `a`, and `a.b` can be any of these.
                    parts = source.split(".")
                    for i in range(len(parts)):
                        used(self.find(".".join(parts[: i + 1]), None), None)
            except Refuse:
                whole(m)

        def methods():
            """A rule can reach a method by its name on a value, or with no name, as `a < b` does. Every class that the proof loads is looked at."""
            new = False
            for name in sorted(self.places):
                try:
                    m = self.find(name, None)
                except Refuse:
                    continue
                if not isinstance(m, Module):
                    continue
                for c in (n for n in ast.walk(m.tree) if isinstance(n, ast.ClassDef)):
                    for s in c.body:
                        names = [s.name] if hasattr(s, "name") else [n.id for n in ast.walk(s) if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store)]
                        key = m.shown, f"{c.name}.{names[0]}" if names else ""
                        if names and key not in out and any(x in named or x.startswith("__") for x in names):
                            new = True
                            out[key] = normal(textwrap.dedent(m.text([s])))
                            code(m, s)
            return new

        code(module, node)
        while todo or methods():
            if not todo:
                continue
            at = m, x, attributes = todo.pop()
            if at in seen:
                continue
            seen.add(at)
            places = m.bindings.get(x, [])
            for s in m.star:
                imported(m, s, ast.alias(x), attributes, False)
            if len(places) > 1 or places and not places[0][1] or not places and x in HIDDEN:
                whole(m)
            if places and m is not self.proof and (m.shown, "*") not in out:
                # These can change what the others mean, as in `LIMITS.append(5)`. The gate has all of the proof file anyway.
                out[m.shown, "*"] = normal(m.text([s for s in m.tree.body if not simple(s)]))
            for s, _ in places:
                if isinstance(s, (ast.Import, ast.ImportFrom)):
                    for a in s.names:
                        if x == (a.asname or a.name.split(".")[0]):
                            imported(m, s, a, attributes)
                elif not isinstance(s, ast.Global):
                    if (m.shown, x) not in out:
                        out[m.shown, x] = normal(m.text([s]))
                    code(m, s)
        self.others, self.modules = self.modules, before
        files = {f for f, x in out if x == ""}
        return [f"# {f} {x}".rstrip() + f"\n{text}" for (f, x), text in sorted(out.items()) if text and (x == "" or f not in files)]

    def reads(self, module, fn):
        """The code of a function outside of the proof file, if it takes a value from the code. The logic has that value as it is now."""
        if fn not in self.reading:
            self.reading[fn] = meaning(fn) if self.borrowed(module, fn, False)[0] else None
        return self.reading[fn]

    def borrowed(self, module, node, follow=True):
        """What a rule takes from other files of the project, apart from calls of functions, and the code in its own file that does so.

        The logic of the rule has those values as they are now. So the gate has to know that they can change. Nothing is ever proven with this.
        Without `follow`, the values in the same file count as well, and nothing else is looked at.
        """
        out, own, seen, todo = set(), [], {"holdsup"}, [node]
        before, self.modules = self.modules, {**self.others, **self.modules}

        def is_function(found, x):
            places = found.bindings.get(x, []) if isinstance(found, Module) else []
            return len(places) == 1 and isinstance(places[0][0], FUNCTIONS)

        def brings(s, a, x, parts):
            """What `import a` or `from ... import a` gives as `x`. `parts` are the attributes that the code takes from it, if those are all."""
            try:
                source = a.name if isinstance(s, ast.Import) else self.source(module, s, None)
                found = None if source.split(".")[0] == "holdsup" else self.find(source, None)
                if found is None:
                    return
                if isinstance(s, ast.ImportFrom):
                    if a.name == "*" and isinstance(found, Module) and x not in found.bindings and not found.star:
                        return
                    parts = {x if a.name == "*" else a.name}
                out.update(f"{source}.{p}" for p in parts or {"*"} if not is_function(found, p))
            except Refuse:
                out.add(x)

        while todo:
            code = todo.pop()
            nodes = list(ast.walk(code))
            inner = {id(n.value): n.attr for n in nodes if isinstance(n, ast.Attribute)}
            for x in outer_names(code):
                used = [n for n in nodes if isinstance(n, ast.Name) and n.id == x]
                parts = {inner[id(n)] for n in used} if used and all(id(n) in inner for n in used) else set()
                if (x, *sorted(parts)) in seen:
                    continue
                seen.add((x, *sorted(parts)))
                places = [s for s, _ in module.bindings.get(x, [])]
                for s in places:
                    if isinstance(s, (ast.Import, ast.ImportFrom)):
                        for a in s.names:
                            if x == (a.asname or a.name.split(".")[0]):
                                brings(s, a, x, parts)
                    elif not follow:
                        if not isinstance(s, FUNCTIONS):
                            out.add(x)
                    elif not isinstance(s, ast.Global) and s not in seen:
                        seen.add(s)
                        own.append(normal(module.text([s])))
                        todo.append(s)
                if not places:
                    for s in module.star:
                        brings(s, ast.alias("*"), x, parts)
        self.modules = before
        return sorted(out), "\n".join(sorted(own))

    def resolve(self, module, name, node):
        """What `name` means in `module`: a pair of a kind and what belongs to it."""
        places = module.bindings.get(name, [])
        body = module.tree.body
        if self.inside(module, name):
            # `from .rate import rate` loads the file first, so what it brings is what stays.
            s = places[0][0] if len(places) == 1 else None
            if not (isinstance(s, ast.ImportFrom) and s in body and (s.level, s.module) in ((1, name), (0, f"{module.name}.{name}"))):
                raise Refuse(node, f"`{name}` in `{module.shown}` is also the name of a module in that package, so what it is depends on who imports that")
        # What a plain statement defines after an `import *` is certainly what counts.
        last = body.index(places[0][0]) if len(places) == 1 and places[0][1] else -1
        given = [s for s in module.star if not (s in body and body.index(s) < last) and self.brings(module, s, name, node)]
        if given:
            if places or len(given) > 1:
                raise Refuse(node, f"`{name}` comes from more than one place in `{module.shown}`")
            found = self.find(self.source(module, given[0], node), node) if given[0].module != "holdsup" else None
            if found and self.loads(found.file, module.file):
                raise Refuse(node, f"`{name}` comes from `import *` in `{module.shown}`, and `{found.shown}` can need that file as well. Then what it brings depends on which of them is loaded first")
            return self.imported(module, name, self.source(module, given[0], node), name, node)
        if not places:
            if not hasattr(builtins, name):
                raise Refuse(node, f"`{name}` is not defined in a way that can be read")
            self.use(module, name, "builtin", None)
            return "builtin", name
        if len(places) > 1 or not places[0][1]:
            raise Refuse(node, f"`{name}` is not defined exactly once, at the top level of `{module.shown}`, or other code changes it")
        s = places[0][0]
        if isinstance(s, FUNCTIONS):
            self.use(module, name, "function", place(s))
            return "function", (module, s)
        if isinstance(s, ast.ClassDef):
            self.use(module, name, "class", None)
            return "class", (module, s)
        if isinstance(s, ast.Assign) and len(s.targets) == 1 and getattr(s.targets[0], "id", None) == name:
            return self.constant(module, name, s.value)
        if isinstance(s, ast.AnnAssign) and getattr(s.target, "id", None) == name and s.value:
            return self.constant(module, name, s.value)
        if isinstance(s, ast.Import):
            a = next(a for a in s.names if (a.asname or a.name.split(".")[0]) == name)
            if "." in a.name and not a.asname:
                raise Refuse(node, f"write `import {a.name} as ...`, so that it is clear what `{name}` is")
            return self.imported(module, name, a.name, None, node)
        if isinstance(s, ast.ImportFrom):
            a = next(a for a in s.names if (a.asname or a.name) == name)
            return self.imported(module, name, self.source(module, s, node), a.name, node)
        raise Refuse(node, f"`{name}` is defined in a way that is not supported")

    def source(self, module, s, node):
        """The module that `from ... import` takes something from."""
        if not s.level:
            return s.module
        parts = module.package.split(".") if module.package else []
        if module.name == PROOF or s.level > len(parts):
            raise Refuse(node, "a relative import can't be followed here, so write it from the top: `from package.module import name`")
        return ".".join([*parts[: len(parts) - s.level + 1], *([s.module] if s.module else [])])

    def brings(self, module, s, name, node, above=()):
        """Whether `from ... import *` gives `name` to `module`. `above` are the files whose `import *` led here."""
        source = self.source(module, s, node)
        unclear = Refuse(node, f"`{module.shown}` uses `from {source} import *`, so it isn't clear what `{name}` is")
        if s not in module.tree.body:
            raise unclear
        found = self.find(source, node) if source.split(".")[0] != "holdsup" else None
        if found is None:
            if source not in KNOWN:
                raise unclear
            try:
                library = importlib.import_module(source)
            except ImportError:
                raise unclear
            return name in getattr(library, "__all__", [n for n in vars(library) if n[0] != "_"])
        if isinstance(found, Namespace):
            raise unclear
        if found in above:
            return False
        # The file can have it, or get it when somebody imports a module of that package.
        has = lambda: name in found.bindings or self.inside(found, name) or any(self.brings(found, x, name, node, (*above, found)) for x in found.star)
        exports = found.bindings.get("__all__")
        if exports:
            value = getattr(exports[0][0], "value", None) if len(exports) == 1 and exports[0][1] else None
            if isinstance(value, (ast.List, ast.Tuple)) and all(isinstance(x, ast.Constant) for x in value.elts):
                self.only_read(found, value, node)
                self.use(found, "__all__", "constant", ast.unparse(value))
                return any(x.value == name for x in value.elts)
            if has():
                raise unclear
        else:
            self.use(found, "__all__", "absent", None)
            if name[0] == "_":
                return False
            if has():
                if name not in found.bindings and self.inside(found, name):
                    raise unclear
                return True
        self.use(found, name, "absent", None)
        return False

    def has(self, module, name, node):
        """Whether a file gives itself this name."""
        return isinstance(module, Module) and (name in module.bindings or any(self.brings(module, s, name, node) for s in module.star))

    def only_read(self, module, value, use):
        """The name of a dict, a set or a list at module level. `changes` refuses it if anything could change what is in it."""
        name = next((n for n, places in module.bindings.items() if any(getattr(s, "value", None) is value for s, _ in places)), None)
        if name is None:
            raise Refuse(use, "a dict, a set or a list as a default value is not supported")
        # Nothing can change a `frozenset` or a tuple.
        if isinstance(value, (ast.Dict, ast.List, ast.Set)) and (found := self.changes.changed_item(module.file, name)):
            raise Refuse(use, f"`{name}` could be changed in {self.changes.place(found)}. A dict, a set or a list at module level is only supported if everything just reads it")
        return name

    def constant(self, module, name, value):
        if isinstance(value, ast.Lambda):
            self.use(module, name, "function", place(value))
            for p, d in defaults_of(value.args).items():
                self.default(module, name, p, d)
        else:
            self.use(module, name, "constant", ast.unparse(value))
        return "constant", (module, value)

    def default(self, module, function, parameter, value):
        """Notes what a default is. A lambda is given by its place, because it is another object every time."""
        self.use(module, function, "default", [parameter, place(value) if isinstance(value, ast.Lambda) else ast.unparse(value)])

    def imported(self, module, name, source, attribute, node):
        """`import source as name`, or `from source import attribute as name`."""
        top = source.split(".")[0]
        if top in self.own() and top not in sys.builtin_module_names and module is not self.proof:
            raise Refuse(node, f"`{top}` is Python's own, or {self.shown(self.path[0])}/{top}.py in a program that starts in {self.shown(self.path[0])}, and nobody knows here which. Give that file another name")
        if top in self.inner and top in self.twice and module is not self.proof:
            raise Refuse(node, f"`{top}` is {self.shown(self.places[top])} here, but {self.twice[top]} in a program that isn't started in {self.shown(self.path[0])}. Write `from . import {top}` or the full name of the package")
        found = self.find(source, node) if source.split(".")[0] != "holdsup" else None
        if found is None:
            if source not in KNOWN:
                if source.split(".")[0] in sys.stdlib_module_names:
                    raise Refuse(node, f"`{name}` comes from `{source}`, and this part of Python's standard library is not supported")
                raise Refuse(node, f"`{source}` is outside this project, so `{name}` can't be read")
            self.use(module, name, "outside", [source, attribute])
            return ("outside module", source) if attribute is None else ("outside", (source, attribute))
        if attribute is None:
            self.use(module, name, "module", source)
            return "module", found
        if not self.has(found, attribute, node):
            inner = self.find(f"{source}.{attribute}", node) if isinstance(found, Namespace) or found.package == found.name else None
            if inner is None:
                raise Refuse(node, f"`{attribute}` is not in `{source}`")
            self.use(module, name, "module", inner.name)
            return "module", inner
        if ("__getattr__" in found.bindings or self.inside(found, attribute)) and self.loads(found.file, module.file):
            raise Refuse(node, f"`{module.shown}` and `{found.shown}` need each other, so what `{attribute}` is depends on which of them is loaded first")
        self.use(module, name, "same", [source, attribute])
        return self.resolve(found, attribute, node)

    def member(self, module, name, node):
        """`module.name`."""
        if not self.has(module, name, node):
            if (isinstance(module, Namespace) or module.package == module.name) and self.find(f"{module.name}.{name}", node):
                raise Refuse(node, f"`{module.name}.{name}` is a module of its own. Write `import {module.name}.{name} as ...`, so that it is clear that it is loaded")
            raise Refuse(node, f"`{name}` is not defined in `{module.name}`")
        return self.resolve(module, name, node)

    def use(self, module, name, kind, data):
        if module.name != "holdsup._prelude":
            # Everything that was found out about a name is checked, and not only the last.
            self.used[module.name, name, kind, str(data)] = [module.name, module.file, name, kind, data]


class Namespace:
    """A folder without `__init__.py`."""

    def __init__(self, name, folders):
        self.name, self.folders = name, folders


@functools.cache
def modules_in(folder):
    """The names of the files and folders that can be imported from a folder."""
    return {e.name.split(".")[0] for e in os.scandir(folder) if e.is_dir() or e.name.endswith(MODULES)}


def defaults_of(a):
    positional = [p.arg for p in (*a.posonlyargs, *a.args)]
    out = dict(zip(positional[len(positional) - len(a.defaults) :], a.defaults))
    out.update({p.arg: d for p, d in zip(a.kwonlyargs, a.kw_defaults) if d is not None})
    return out


def place(node):
    """Where a function or a lambda starts, which tells it from every other one in the file."""
    return [node.lineno, node.col_offset]


def search_path(root, proof):
    """Where the modules that a proof file imports are looked for, before the installed ones."""
    out = []
    for d in (os.path.dirname(proof), root, os.path.join(root, "src")):
        if d not in out and os.path.isdir(d):
            out.append(d)
    return out


def simple(s):
    """Whether a statement does nothing but give a value to names, which is where `behind` finds it."""
    if isinstance(s, (ast.Assign, ast.AnnAssign)):
        return all(isinstance(t, ast.Name) for t in (s.targets if isinstance(s, ast.Assign) else [s.target]))
    return isinstance(s, (*FUNCTIONS, ast.ClassDef, ast.Import, ast.ImportFrom, ast.Pass)) or isinstance(s, ast.Expr) and isinstance(s.value, ast.Constant)


def outer_names(node):
    """The names that this code takes from around it, in a stable order."""
    out = set()

    def add(table):
        for s in table.get_symbols():
            if s.is_global() and table.get_type() != "module" or s.is_referenced() and table.get_type() in ("module", "class"):
                out.add(s.get_name())
        for t in table.get_children():
            add(t)

    try:
        add(symtable.symtable(ast.unparse(node), "?", "exec"))
    except (SyntaxError, ValueError, RecursionError):
        out = {n.id for n in ast.walk(node) if isinstance(n, ast.Name)}
    return sorted(out)


def meaning(n):
    """What a function says, however it is written: without its docstring and type hints. Not `ast.dump`, which differs between versions of Python."""
    if isinstance(n, list):
        return "[" + ",".join(map(meaning, n)) + "]"
    if not isinstance(n, ast.AST):
        return repr(n)
    out = []
    for name, value in ast.iter_fields(n):
        if name == "body" and isinstance(n, FUNCTIONS) and isinstance(value, list) and ast.get_docstring(n) is not None:
            value = value[1:]
        if value is not None and value != [] and name not in ("annotation", "returns", "type_comment"):
            out.append(f"{name}={meaning(value)}")
    return f"{type(n).__name__}({','.join(out)})"


def normal(text):
    """Code without comments and with the same spaces everywhere. `ast.unparse` would do, but Python 3.10 and 3.11 differ in it."""
    lines = text.split("\n")
    out, line, level, deep, start = [], [], 0, 0, None
    try:
        for t in tokenize.generate_tokens(io.StringIO(text).readline):
            kind = tokenize.tok_name[t.type]
            if kind.endswith("STRING_START"):
                # Since Python 3.12, an f-string is many tokens.
                start = start if deep else t.start
                deep += 1
            elif kind.endswith("STRING_END"):
                deep -= 1
                if not deep:
                    (a, b), (c, d) = start, t.end
                    line.append(lines[a - 1][b:d] if a == c else "\n".join([lines[a - 1][b:], *lines[a : c - 1], lines[c - 1][:d]]))
            elif deep or kind in ("COMMENT", "NL"):
                continue
            elif kind in ("INDENT", "DEDENT"):
                level += 1 if kind == "INDENT" else -1
            elif kind in ("NEWLINE", "ENDMARKER"):
                out += ["    " * level + " ".join(line)] if line else []
                line = []
            else:
                line.append(t.string)
    except (tokenize.TokenError, SyntaxError):
        return text
    return "\n".join(out)


# At the end, because it needs what is above.
from . import _changes  # noqa: E402
