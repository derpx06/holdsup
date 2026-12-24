"""Finds code of the project that changes a value of a module, while that is imported or at any time after it.

What changes it during the import counts as well. The runner compares the values, but only those of today: they can come
from the environment, or depend on which file is imported first.

It follows a module, a class or a list through imports and plain names, in every file of the project. What is done with it
there is harmless only if that is certain, such as reading an attribute. Everything else counts as a change: if it is stored,
returned or passed on, or if something writes an attribute of that name and nobody can see of what. There are still ways that no
search sees, so every contract also says what it takes for granted.
"""

import ast
import builtins
import contextlib
import itertools
import os
import re
import subprocess
import time
import unicodedata

from ._project import COMPREHENSIONS, FUNCTIONS, PROOF, Refuse, first_file, on_path

# What a value can be, besides (kind, file, name): something that is certainly not a module, a class or a function of the project ...
OTHER = ("other", None, None)
# ... or anything.
UNKNOWN = ("unknown", None, None)
SOME_MODULE = ("module", None, "")
SOME_CLASS = ("class", None, None)
# How a name gets another value: this writes it, this gives the module or its dict to code that can, or this takes out what is there, which can be a list.
WRITE, GIVE, READ = "write", "give", "read"
# Methods that change a dict.
CHANGES = ("clear", "pop", "popitem", "setdefault", "update", "__delitem__", "__ior__", "__setitem__")
# A text that is run.
TEXT = ("text", None, None)
# The dict with all names of a module that nobody knows, or of anything.
SOME_DICT, ANY_DICT = ("dict", None, ""), ("dict", None, None)
# Python's own modules that a proof can use.
OWN = ("bisect", "builtins", "collections", "dataclasses", "enum", "itertools", "math", "operator", "typing", "typing_extensions")
# The parts of a function that decide what it does.
PARTS = ("__defaults__", "__kwdefaults__", "__code__")
# Functions that only look at what they are given, by what they are given: a module, the dict of one, a list, a dict or a set, or an iterator over that.
builtin = lambda names: {f"builtins.{n}" for n in names.split()}
LOOKS = {
    "module": builtin("bool callable dir hasattr id isinstance print repr str type") | {"inspect.getdoc", "inspect.getfile", "inspect.getmembers", "inspect.getsource"},
    "dict": builtin("all any bool frozenset id isinstance iter len list max min print repr set sorted str sum tuple type") | {"linecache.getline", "linecache.getlines"},
    "list": builtin("all any bool dict frozenset hash id isinstance len list max min print repr set sorted str sum tuple type") | {"bisect.bisect", "bisect.bisect_left", "bisect.bisect_right", "copy.copy", "copy.deepcopy", "json.dumps", "math.prod", "random.choice"},
    "iterator": builtin("all any dict frozenset list max min next set sorted sum tuple"),
    "function": builtin("bool callable dir hasattr id isinstance print repr str type") | {"holdsup.contract", "inspect.getdoc", "inspect.getfile", "inspect.getsource", "inspect.signature"},
    # What is given a class can do that only with its name, or with an object of it.
    "class": builtin("bool callable dir getattr hasattr id isinstance issubclass iter len list print repr set setattr sorted str tuple type vars") | {"holdsup.record", "dataclasses.fields", "dataclasses.is_dataclass", "importlib.reload", "typing.cast", "typing.get_type_hints"},
}
# What never gives what is below it to other code.
DECORATORS = ("builtins.classmethod", "builtins.property", "builtins.staticmethod", "dataclasses.dataclass", "enum.unique", "functools.total_ordering", "typing.final", "typing.overload")
# What makes something new.
MAKES = builtin("bool dict float frozenset int len list object range set sorted str tuple") | {"argparse.Namespace", "types.FunctionType", "types.ModuleType", "types.SimpleNamespace"}
# What gives an iterator over what it is given.
ITERATES = builtin("enumerate filter iter map reversed zip")
# Methods of texts, lists, dicts and sets that only go through what they are given, and those of a list, a dict or a set that don't change it.
TAKES = ("difference", "difference_update", "endswith", "extend", "format", "intersection", "isdisjoint", "issubset", "issuperset", "join", "startswith", "symmetric_difference", "union", "update")
READS = ("copy", "count", "difference", "get", "index", "intersection", "isdisjoint", "issubset", "issuperset", "items", "keys", "symmetric_difference", "union", "values", "__contains__", "__len__")
# What every module has, and what nobody can change something with.
OF_MODULES = ("__all__", "__doc__", "__file__", "__name__", "__package__", "__path__", "__spec__", "__version__")
# Calls with a module and a name that only change that one: `monkeypatch.setattr(shop, "RATE", 5)` and `mock.patch.object(shop, "RATE")`.
SETS = ("setattr", "delattr", "object", "spy", "__setattr__", "__delattr__")
SKIPPED = ("node_modules", "__pycache__", "site-packages")
# ponytail: a project with more code than this is not searched, only the files that the proof loads, and the contracts say so. An index of names would do.
LIMIT = 64 << 20
# How much of it is taken apart, which needs 30 times the memory. The same goes for the rest.
PARSED = 12 << 20
# How long all searches of one run can take, in seconds.
TIME = 2.0
# What gives a module by its name.
DYNAMIC = r"\b(import_module|__import__|sys\s*\.\s*modules|import\s[^#\n]*\bmodules)\b"
# What says that a project starts in this folder.
PROJECT = ("pyproject.toml", "setup.py", "setup.cfg", "pytest.ini", "tox.ini")


class Source:
    """One file, and what its names can stand for in any of its scopes."""

    def __init__(self, file, text):
        self.file, self.tree = file, ast.parse(text, file)
        # Every part of the tree once, which `ast.walk` needs three times as long for.
        self.nodes, self.above = [self.tree], {}
        # The part of the file that the names in each place belong to.
        self.places = {self.tree: self.tree}
        for n in self.nodes:
            whole, part, around = type(n) in (ast.Module, *COMPREHENSIONS), type(n) in (*FUNCTIONS, ast.ClassDef, ast.Lambda), self.places[n]
            for field in n._fields:
                x = getattr(n, field, None) if field != "ctx" else None
                if x is None or type(x) is str:
                    continue
                # A default and a decorator are worked out around the function, and so is the first thing that a comprehension goes through.
                first = field == "iter" and type(n) is ast.comprehension and self.above[n].generators[0] is n
                at = n if whole or part and field == "body" else self.places[around] if first else around
                for c in x if type(x) is list else (x,):
                    if isinstance(c, ast.AST):
                        self.above[c], self.places[c] = n, at
                        self.nodes.append(c)
        self.names = {}
        # The same for each function, class and lambda, and for the file itself.
        self.scopes = {self.tree: {}}
        # What the functions of a name return.
        self.gives = {}

        def add(name, what, at=None):
            self.names.setdefault(name, []).append(what)
            self.scopes.setdefault(at or self.scope(n, isinstance(self.above[n], ast.NamedExpr)), {}).setdefault(name, []).append(what)

        for n in self.nodes:
            if isinstance(n, ast.Import):
                for a in n.names:
                    add(a.asname or a.name.split(".")[0], ("import", 0, a.name if a.asname else a.name.split(".")[0], None))
            elif isinstance(n, ast.ImportFrom):
                for a in n.names:
                    add(a.asname or a.name, ("import", n.level, n.module or "", a.name))
            elif isinstance(n, ast.ClassDef):
                add(n.name, ("class", file, n.name))
            elif isinstance(n, FUNCTIONS):
                owner = self.above[n]
                inside = isinstance(owner, ast.ClassDef)
                add(n.name, ("function", file, f"{owner.name}.{n.name}" if inside else n.name))
                decorators = [d.id for d in n.decorator_list if isinstance(d, ast.Name)]
                params = [p for p in (*n.args.posonlyargs, *n.args.args, n.args.vararg, *n.args.kwonlyargs, n.args.kwarg) if p]
                for i, p in enumerate(params):
                    me = i == 0 and inside and "staticmethod" not in decorators
                    of_class = "classmethod" in decorators or n.name in ("__new__", "__init_subclass__", "__class_getitem__")
                    add(p.arg, UNKNOWN if not me else ("class" if of_class else "object", file, owner.name), n)
            elif isinstance(n, ast.Lambda):
                for p in ast.walk(n.args):
                    if isinstance(p, ast.arg):
                        add(p.arg, UNKNOWN, n)
            elif isinstance(n, (ast.Return, ast.Yield)) and n.value:
                up = n
                while up in self.above:
                    up = self.above[up]
                    if isinstance(up, FUNCTIONS):
                        self.gives.setdefault(up.name, []).append(n.value)
            elif isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store):
                up = self.above[n]
                plain = isinstance(up, ast.Assign) and n in up.targets or isinstance(up, (ast.AnnAssign, ast.NamedExpr)) and up.target is n
                # A lambda with a name is like a `def`.
                named = plain and isinstance(up.value, ast.Lambda) and self.places[up] is self.tree
                add(n.id, ("function", file, n.id) if named else up.value or OTHER if plain or isinstance(up, ast.AugAssign) else UNKNOWN)
            elif isinstance(n, (ast.MatchAs, ast.MatchStar, ast.MatchMapping, ast.ExceptHandler)):
                if name := getattr(n, "name", None) or getattr(n, "rest", None):
                    add(name, UNKNOWN)

        # A function can give a value to a name of the file, or of a function around it.
        for name in {x for n in self.nodes if isinstance(n, (ast.Global, ast.Nonlocal)) for x in n.names} & self.names.keys():
            for names in self.scopes.values():
                if name in names or names is self.scopes[self.tree]:
                    names[name] = self.names[name]

    def scope(self, n, whole=False):
        """The part of the file that a name in this place belongs to, or, with `whole`, the function, the class or the file."""
        at = self.places[n]
        while whole and isinstance(at, COMPREHENSIONS):
            at = self.places[at]
        return at

    def seen(self, n):
        """The place that gives a name its value, or `None` if this file doesn't."""
        at = first = self.scope(n)
        while n.id not in self.scopes.get(at, ()) or at is not first and isinstance(at, ast.ClassDef):
            if isinstance(at, ast.Module):
                return None
            at = self.scope(at)
        return at


class Changes:
    def __init__(self, project):
        self.project = project
        self.parsed = {}
        # Files that the search wanted to look into, but couldn't.
        self.unread = set()
        self.size = 0
        # Why the search is not complete, if it isn't.
        self.cut = None
        self.spent = 0.0
        self.until = None
        self.about = self.loaded = None

    @contextlib.contextmanager
    def search_time(self):
        """All searches of one run have to get by with the same time."""
        start = time.monotonic()
        self.until = start + TIME - self.spent
        self.begin()
        try:
            yield
        finally:
            self.spent += time.monotonic() - start

    def begin(self):
        """Finds out where the project of this proof file starts."""
        here, folder = os.path.realpath(self.project.root), os.path.dirname(os.path.realpath(self.project.proof.file))
        about = folder, self.project.path, self.closure()
        if about == self.about:
            return
        self.about = about
        above = [folder]
        while os.path.dirname(above[-1]) != above[-1]:
            above.append(os.path.dirname(above[-1]))
        # One repository can hold several projects, and what one of them changes is nothing to the others. But a project has all that it loads.
        whole = lambda d: all(f.startswith(os.path.join(d, "")) for f in self.closure())
        found = next((d for d in above if any(os.path.exists(os.path.join(d, n)) for n in PROJECT) and whole(d) or os.path.exists(os.path.join(d, ".git"))), None)
        # Where the search starts, and whether anything says that the project does.
        self.top, self.sure = found or here, found is not None
        # The next project around it, in the same repository.
        self.around = found and not os.path.exists(os.path.join(found, ".git")) and next((d for d in above if found.startswith(os.path.join(d, "")) and d != found and any(os.path.exists(os.path.join(d, n)) for n in (*PROJECT, ".git"))), None)
        self.texts = None
        # Folders with Python code that nobody looked into, and the names that links give to a file.
        self.left, self.links = [], {}
        self.known = {}
        self.fits = {}
        # What the names of the files stand for, as far as the question that is being answered has found out.
        self.stands, self.circle = {}, False
        self.answers = {}

    def late(self):
        if time.monotonic() > self.until:
            self.cut = "it stopped after a while, because there is too much code"
        return self.cut is not None

    def listed(self):
        """Every Python file of the project."""
        at = lambda *names: os.path.join(self.top, *names)
        # Whatever is installed there is not the project.
        installed = lambda folder: os.path.basename(folder) in SKIPPED or os.path.exists(os.path.join(folder, "pyvenv.cfg"))
        made = lambda folder: os.path.basename(folder) in ("build", "dist") and any(os.path.exists(os.path.join(os.path.dirname(folder), n)) for n in PROJECT[:2])

        def leave(folder):
            """Notes a folder that is not searched. A link into the project leads to what is found anyway."""
            if not installed(folder) and not (os.path.islink(folder) and os.path.realpath(folder).startswith(os.path.join(self.top, ""))) and has_python(folder, installed):
                self.left.append(folder)

        def walk(top):
            for folder, folders, files in os.walk(top):
                inner, folders[:] = sorted(folders), []
                for d in inner:
                    d = os.path.join(folder, d)
                    if os.path.islink(d) or os.path.basename(d).startswith(".") or made(d):
                        leave(d)
                    elif not installed(d):
                        folders.append(os.path.basename(d))
                yield from (f for x in sorted(files) if is_python(f := os.path.join(folder, x)))

        def git(*options):
            # git knows which files somebody wrote. The first option keeps it from starting a program that the project's settings name.
            p = subprocess.run([program, "-c", "core.fsmonitor=false", "ls-files", "-z", "--exclude-standard", *options], cwd=self.top, capture_output=True, timeout=TIME)
            p.check_returncode()
            return sorted({*p.stdout.decode("utf-8", "surrogateescape").split("\0")[:-1]})

        if not (program := on_path("git.exe" if os.name == "nt" else "git")):
            return walk(self.top)
        try:
            names, ignored = [(n[:2] != "? ", n[2:]) for n in git("-tco")], git("-oi", "--directory")
        except (OSError, subprocess.SubprocessError):
            return walk(self.top)
        out, inner, seen = [], [], {("", True): False, ("", False): False}

        def out_of_it(folder, tracked):
            k = folder, tracked
            if k not in seen:
                # What a package is made of is only somebody's code if git has it.
                seen[k] = out_of_it(os.path.dirname(folder), tracked) or installed(at(folder)) or not tracked and made(at(folder))
                if seen[k] and not seen[os.path.dirname(folder), tracked]:
                    leave(at(folder))
            return seen[k]

        for tracked, name in names:
            file = at(os.path.normpath(name))
            if out_of_it(os.path.dirname(os.path.normpath(name)), tracked):
                continue
            if is_python(file):
                out.append(file)
            elif os.path.isdir(file):
                # A repository in this one, or a link to a folder.
                inner.append(file)
        for name in ignored:
            file = at(os.path.normpath(name))
            if is_python(file):
                out.append(file)
            elif os.path.isdir(file):
                leave(file)
        for d in inner:
            if os.path.islink(d):
                leave(d)
        inner = itertools.chain.from_iterable(walk(d) for d in inner if not os.path.islink(d) and not installed(d))
        # git leaves out a folder that it ignores, also if the proof is in there.
        away = [f for f in self.closure() if f not in {*out}]
        root = os.path.realpath(self.project.root) if os.path.exists(at(".git")) else self.top
        return itertools.chain(out, inner, walk(root) if away else ())

    def files(self):
        """The text of every file of the project, as it is, and with every name written in one way."""
        if self.texts is None:
            self.texts, size = {}, 0
            for file in self.listed():
                if file in self.texts:
                    continue
                if os.path.islink(file):
                    self.links.setdefault(os.path.realpath(file), set()).add(module_name(file))
                try:
                    size += os.path.getsize(file)
                    if size > LIMIT:
                        self.cut = "there is too much code"
                    if self.late():
                        break
                    with open(file, "rb") as x:
                        text = x.read()
                    # Python can write a name in more than one way if it isn't ASCII.
                    self.texts[file] = text, text if text.isascii() else unicodedata.normalize("NFKC", text.decode("utf-8", "replace")).encode()
                except OSError:
                    pass
        return self.texts

    def having(self, pattern, word=""):
        """The files with a text that fits. Looking for a plain word first is much faster."""
        if pattern not in self.fits:
            found, search, word = self.fits.setdefault(pattern, set()), re.compile(pattern.encode()).search, word.encode()
            for f, (_, text) in self.files().items():
                if word in text and search(text):
                    found.add(f)
                if self.late():
                    break
        return self.fits[pattern]

    def mentions(self, *patterns):
        """The files with a text that fits all of these, each a pattern and maybe a word in it, and those that the proof loads."""
        fits = set.intersection(*(self.having(*((p,) if isinstance(p, str) else p)) for p in patterns))
        return sorted({*fits, *(f for f in self.closure() if f not in self.files())})

    def closure(self):
        if self.loaded is not self.project.closure:
            self.loaded, self.real = self.project.closure, {os.path.realpath(f) for f in self.project.closure}
        return self.real

    def source(self, file):
        """A file that was parsed, or `None`. A newer Python may be able to run what this one can't parse."""
        if file not in self.parsed:
            # Whatever the proof loads is always looked at.
            ours = file in self.closure()
            if not ours and self.late():
                return None
            try:
                text, _ = self.files().get(file, (None, None))
                if text is None:
                    with open(file, "rb") as f:
                        text = f.read()
                if not ours:
                    self.size += len(text)
                if self.size > PARSED:
                    self.cut = "there is too much code"
                    if not ours:
                        # The next proof file can load it.
                        return None
                self.parsed[file] = Source(file, text)
            except (SyntaxError, ValueError, OSError, RecursionError, MemoryError):
                self.parsed[file] = None
                self.unread.add(file)
        return self.parsed[file]

    # What an expression can stand for

    def modules(self, file, level, name):
        k = ("modules", os.path.dirname(file), level, name)
        if k not in self.known:
            self.known[k] = self.find_modules(file, level, name)
        return self.known[k]

    def find_modules(self, file, level, name):
        """The modules that an import in this file can get: a file or a folder, or the name if it isn't in the project.

        Which one comes first depends on how the program is started. pytest begins at the folder around all packages, and a script at its own.
        """
        parts = [p for p in name.split(".") if p]
        folder = os.path.dirname(file)
        if level:
            for _ in range(level - 1):
                folder = os.path.dirname(folder)
            ways = [[folder]]
        else:
            around, root, own = [*self.project.path], self.top, folder
            while folder.startswith(root):
                around += [folder, os.path.join(folder, "src")]
                if folder == os.path.dirname(folder):
                    break
                folder = os.path.dirname(folder)
            base = own
            while os.path.isfile(os.path.join(base, "__init__.py")) and base != os.path.dirname(base):
                base = os.path.dirname(base)
            ways = [[own, *around], [base, *(d for d in around if d != own)]]
        out = []
        for around in ways:
            found = [x for d in around if (x := first_file(os.path.join(d, *parts)))]
            out += [x for x in found if not os.path.isdir(x)][:1] or found[:1]
        return [*dict.fromkeys(("module", os.path.realpath(x), None) for x in out)] or [("module", None, name)]

    def member(self, found, name):
        """What `module.name` can stand for."""
        _, file, inside = found
        if name == "__dict__":
            return [("dict", file, inside)]
        if file is None:
            return [("module", None, f"{inside}.{name}")] if inside else [UNKNOWN]
        folder = os.path.dirname(file) if os.path.basename(file) == "__init__.py" else file if os.path.isdir(file) else None
        inner = first_file(os.path.join(folder, name)) if folder else None
        out = [("module", os.path.realpath(inner), None)] if inner else []
        s = self.source(file) if os.path.isfile(file) else None
        if s and (name in s.names or "*" in s.names):
            out += [x for x in self.name(s, name) if name in s.names or x != ("module", None, f"builtins.{name}")]
            if any(isinstance(x, ast.AST) for x in s.names.get(name, [])):
                out.append(("value", file, name))
        if file and self.set_later(name):
            out.append(UNKNOWN)
        return out or [UNKNOWN]

    def set_later(self, name):
        """Whether some code gives an attribute of this name a value, as in `shop.rate = f` and `setattr(shop, "rate", f)`."""
        if "set later" not in self.known:
            # Reading the text of all files once is quick. Only the files where it can be are looked at closely.
            found = re.compile(rb"\.(?<!\bself\.)\s*(\w+)(?=\s*(?:[)\],:=]|in\b|[^\w\s(.\[]+=))|\b(?:__)?(?:setattr|object)(?:__)?\s*\([^=]*?[\"'](\w+)[\"']").findall
            self.known["set later"] = {}
            for f, (_, text) in self.files().items():
                for plain, by_name in found(text):
                    self.known["set later"].setdefault((plain or by_name).decode(), []).append((f, bool(by_name)))
        k = "set later", name
        if k not in self.known:
            places = self.known["set later"].get(name, ())
            nodes = (n for f in {f for f, _ in places} if (s := self.source(f)) for n in s.nodes)
            self.known[k] = any(by_name for _, by_name in places) or any(isinstance(n, ast.Attribute) and n.attr == name and isinstance(n.ctx, ast.Store) and getattr(n.value, "id", "") != "self" for n in nodes)
        return self.known[k]

    def name(self, s, name, at=False):
        """What a name can stand for: in one place, in one that gives it no value (`None`), or anywhere in the file."""
        names = s.scopes[at] if at else s.names if at is False else {}
        k = s.file, name, at
        if k not in self.stands:
            # A name that is defined in terms of itself says nothing new.
            self.stands[k] = None
            out = []
            if name not in names:
                # Whatever `import *` brings, or a name of Python itself.
                out = [x for _, level, source, _ in s.names.get("*", []) for m in self.modules(s.file, level, source) for x in self.member(m, name) if x != UNKNOWN]
                if hasattr(builtins, name) and not any(x[1] for x in out):
                    out.append(("module", None, f"builtins.{name}"))
            for what in names.get(name, ()):
                if isinstance(what, ast.AST):
                    out += self.what(s, what)
                elif what[0] == "import":
                    _, level, source, attribute = what
                    found = self.modules(s.file, level, source)
                    out += found if attribute is None else [x for m in found for x in self.member(m, attribute)]
                else:
                    out.append(what)
            self.stands[k] = [*dict.fromkeys(out)] or [UNKNOWN]
        if self.stands[k] is None:
            self.circle = True
            return []
        return self.stands[k]

    def asked(self, s, n):
        """Everything that an expression can stand for, as far as that can be seen."""
        chain, x = [s.file], n
        while isinstance(x, ast.Attribute):
            chain.append(x.attr)
            x = x.value
        k = (*chain, x.id, s.seen(x)) if isinstance(x, ast.Name) else (*chain, x)
        if k not in self.answers:
            try:
                self.answers[k] = [*dict.fromkeys(self.what(s, n))]
            except RecursionError:
                self.answers[k], self.circle = [UNKNOWN], True
            if self.circle:
                # What was found on the way depends on where that began.
                self.stands, self.circle = {}, False
        return self.answers[k]

    def python(self, s, n):
        """The name of something of a library, such as `builtins.len` or `functools.partial`, if this is certainly that."""
        found = self.asked(s, n) if isinstance(n, (ast.Name, ast.Attribute)) else []
        return found[0][2] if len(found) == 1 and found[0][0] == "module" and found[0][1] is None else None

    def what(self, s, n):
        if isinstance(n, ast.Name):
            if n.id == "__builtins__":
                return [("module", None, "builtins")]
            at = s.seen(n)
            own = [("value", s.file, n.id)] if at is s.tree and any(isinstance(x, ast.AST) for x in s.names[n.id]) else []
            return [*self.name(s, n.id, at), *own]
        if isinstance(n, ast.Attribute):
            out = []
            for kind, file, name in self.what(s, n.value):
                if kind in ("class", "object") and file and (inside := self.source(file)) and any(isinstance(x, tuple) and x[0] == "import" for x in inside.names.get(n.attr, [])):
                    out += [x for x in self.name(inside, n.attr) if x[0] == "module"]
                if kind == "module":
                    out += self.member((kind, file, name), n.attr)
                elif n.attr in ("__globals__", "f_globals"):
                    # The names of the file of that function, or of any.
                    out.append(("dict", file, "") if kind == "function" else SOME_DICT)
                elif n.attr == "__dict__":
                    # A member of an `Enum` looks like a function here.
                    out.append(OTHER if kind in ("other", "object") else ANY_DICT)
                elif kind == "value" or kind == "class" and file:
                    # A method, or a second name for anything: `model = shop.Line` in a class.
                    out += [("function", file, f"{name}.{n.attr}"), UNKNOWN]
                elif n.attr == "__class__":
                    out.append(("class", file, name) if kind == "object" else SOME_CLASS)
                else:
                    out.append(UNKNOWN)
            return out
        if isinstance(n, ast.Subscript):
            k = n.slice.value if isinstance(n.slice, ast.Constant) else None
            if isinstance(n.value, ast.Attribute) and n.value.attr == "modules":
                if isinstance(n.slice, ast.Name) and n.slice.id == "__name__":
                    return [("module", s.file, None)]
                return self.modules(s.file, 0, k) if type(k) is str else [SOME_MODULE]
            return [y for x in self.what(s, n.value) for y in (self.member(("module", *x[1:]), k) if x[0] == "dict" and type(k) is str and (x[1] or x[2]) else [UNKNOWN])]
        if isinstance(n, ast.Call):
            f, attr = self.python(s, n.func), getattr(n.func, "attr", None)
            first = n.args[0] if n.args and not isinstance(n.args[0], ast.Starred) else None
            if f == "builtins.getattr" and len(n.args) > 1:
                return self.what(s, ast.Attribute(first, n.args[1].value, ast.Load())) if isinstance(n.args[1], ast.Constant) and type(n.args[1].value) is str else [UNKNOWN]
            if f == "builtins.vars" and first:
                return self.what(s, ast.Attribute(first, "__dict__", ast.Load()))
            if f == "builtins.globals" or f in ("builtins.vars", "builtins.locals") and isinstance(s.scope(n, True), ast.Module):
                return [("dict", s.file, None)]
            if f == "importlib.reload" and first:
                return self.what(s, first)
            if first and (f in ("importlib.import_module", "builtins.__import__") or attr in ("import_module", "__import__") or attr in ("get", "pop", "__getitem__") and isinstance(n.func.value, ast.Attribute) and n.func.value.attr == "modules"):
                # `__import__("a.b")` gives `a`.
                return [m for x in {first.value, first.value.split(".")[0]} for m in self.modules(s.file, 0, x)] if isinstance(first, ast.Constant) and type(first.value) is str else [SOME_MODULE]
            if f == "builtins.type" and len(n.args) == 1:
                return [("class", *x[1:]) if x[0] == "object" else SOME_CLASS for x in self.what(s, first)]
            called = self.what(s, n.func)
            if all(x[0] == "class" for x in called) or f in MAKES:
                return [OTHER]
            # A function that gives back a module, as in `load("shop").rate = ...`. Methods are found by their name alone.
            names = {x[2].split(".")[-1] for x in called if x[0] == "function"} | ({attr or getattr(n.func, "id", None)} if UNKNOWN in called else set())
            files = {x[1] for x in called if x[0] == "function"} | {s.file}
            return [*(m for x in files for name in names for m in self.gives(x, name)), UNKNOWN]
        if isinstance(n, ast.IfExp):
            return self.what(s, n.body) + self.what(s, n.orelse)
        if isinstance(n, ast.BoolOp):
            return [x for v in n.values for x in self.what(s, v)]
        if isinstance(n, ast.NamedExpr):
            return self.what(s, n.value)
        return [OTHER if isinstance(n, (ast.Constant, ast.Dict, ast.List, ast.Set, ast.Tuple, ast.JoinedStr, ast.Compare, ast.Lambda, *COMPREHENSIONS)) else UNKNOWN]

    def gives(self, file, name):
        """The modules that the functions of this name in a file give back."""
        k = ("gives", file, name)
        if k not in self.known:
            # A function that calls itself says nothing new.
            self.known[k], s, out = [], self.source(file), []
            for value in s.gives.get(name, []) if s else ():
                out += [x for x in self.what(s, value) if x[0] in ("module", "dict") and x[1:] != (None, None)]
            self.known[k] = [*dict.fromkeys(out)]
        return self.known[k]

    def plain(self, s, n, deep=False, seen=()):
        """Whether this is certainly a value of a type of Python that is never given to code of the project. With `deep`, so is all that is in it."""
        inner = lambda x: self.plain(s, x, deep, seen)
        if isinstance(n, (ast.Constant, ast.JoinedStr)):
            return True
        if isinstance(n, (ast.List, ast.Set, ast.Tuple)):
            return not deep or all(map(inner, n.elts))
        if isinstance(n, (ast.Dict, ast.ListComp, ast.SetComp, ast.DictComp)):
            return not deep
        if isinstance(n, ast.Call):
            return (self.python(s, n.func) or "").removeprefix("builtins.") in ("bool", "float", "int", "len", "str", *(() if deep else ("dict", "frozenset", "list", "set", "sorted", "tuple")))
        if isinstance(n, ast.BinOp):
            return inner(n.left) and inner(n.right)
        if isinstance(n, ast.Name) and n not in seen and (at := s.seen(n)):
            seen = (*seen, n)
            return len(seen) < 9 and all(inner(x) if isinstance(x, ast.AST) else x == OTHER for x in s.scopes[at][n.id])
        return False

    # What can write

    def writes(self, s):
        k = ("writes", s.file)
        if k not in self.known:
            self.known[k] = [*self.find_writes(s)]
        return self.known[k]

    def find_writes(self, s):
        """Every place that can give an attribute another value: the object, the name or `None` for any name, how, and the place."""
        for n in s.nodes:
            up = s.above.get(n)
            if isinstance(n, ast.Attribute) and not isinstance(n.ctx, ast.Load):
                # A module of another class can have other attributes.
                yield n.value, None if n.attr == "__class__" else n.attr, WRITE, n
            # One function can have those of another. They still go by the same name.
            elif isinstance(n, ast.Attribute) and n.attr == "__kwdefaults__" and not (isinstance(up, ast.Assign) and all(getattr(t, "attr", None) == n.attr for t in up.targets)) and any(x[1] != READ for x in self.effects(s, n, "dict")):
                yield n.value, n.attr, WRITE, n
            elif isinstance(n, ast.Name) and self.python(s, n) in ("builtins.setattr", "builtins.delattr") and not (isinstance(up, ast.Call) and (up.func is n or self.python(s, up.func) == "functools.partial") or isinstance(n.ctx, ast.Store)):
                # Another name for it. Whatever gets it can write anything.
                yield UNKNOWN, None, WRITE, n
            elif isinstance(n, ast.Call):
                yield from ((base, name, WRITE, n) for base, name in self.patches(s, n))
                f, args = self.python(s, n.func), n.args
                if f == "functools.partial" and args:
                    f, *args = self.python(s, args[0]), *args[1:]
                text = lambda i: args[i].value if len(args) > i and isinstance(args[i], ast.Constant) else None
                if f in ("builtins.setattr", "builtins.delattr") and args:
                    yield UNKNOWN if isinstance(args[0], ast.Starred) else args[0], text(1), WRITE, n
                elif isinstance(n.func, ast.Attribute) and n.func.attr in ("__setattr__", "__delattr__"):
                    # Also as `object.__setattr__(x, name, value)`.
                    of = len(args) > (2 if n.func.attr == "__setattr__" else 1)
                    yield args[0] if of else n.func.value, text(of), WRITE, n
                elif f is None or f.startswith(("unittest.mock.", "pkgutil.")):
                    for a in (*args, *(w.value for w in n.keywords)):
                        if isinstance(a, ast.Constant) and type(a.value) is str and re.fullmatch(r"\w+(\.\w+)+", a.value):
                            yield from ((base, name, WRITE, n) for base, name in self.target(s, a.value))
                elif f in ("builtins.exec", "builtins.eval"):
                    if isinstance(args[0] if args else None, ast.Constant):
                        yield TEXT, str(args[0].value), WRITE, n
                    elif len(args) == 1:
                        # It can do anything to this file, and to whatever that has.
                        yield ("module", s.file, None), None, WRITE, n
                        yield SOME_MODULE, None, WRITE, n
            if isinstance(n, ast.Subscript) and not isinstance(n.ctx, ast.Load) and isinstance(n.value, ast.Name) and n.value.id == "__builtins__":
                yield ("module", None, "builtins"), n.slice.value if isinstance(n.slice, ast.Constant) else None, WRITE, n
            elif isinstance(n, ast.alias) and isinstance(s.scope(s.above[n]), ast.ClassDef):
                # Every object of the class has it.
                for x in self.name(s, n.asname or n.name.split(".")[0], s.scope(s.above[n])):
                    if x[0] == "module" and (x[1] or x[2] in OWN):
                        yield x, None, WRITE, n
            elif self.is_use(n, up):
                if isinstance(n, ast.Call) and self.python(s, n.func) in ("builtins.locals", "builtins.vars") and not n.args and isinstance(inside := s.scope(n, True), ast.ClassDef):
                    yield from ((("class", s.file, inside.name), name, how, n) for name, how in self.effects(s, n, "dict"))
                for x in self.asked(s, n):
                    kind, file, name = x
                    if kind in ("module", "dict") and (file or name is None or not name or name in OWN):
                        base = UNKNOWN if x == ANY_DICT else SOME_MODULE if not file and not name else ("module", file, name or None)
                        yield from ((base, attribute, how, n) for attribute, how in self.effects(s, n, kind))

    def patches(self, s, n):
        """What a call replaces that a test or a decorator makes: `patch.object(Line, "total", f)`, `monkeypatch.setattr(rate, "__defaults__", (1,))` and the like."""
        f = self.python(s, n.func) or ""
        how = n.func.attr if isinstance(n.func, ast.Attribute) else f.rpartition(".")[2] if f.startswith(("unittest.mock.", "functools.")) else None
        named = {w.arg: w.value for w in n.keywords}
        # What is at a place, or has one of these names. With `*` or `**`, that can be anything.
        part = lambda i, *names: UNKNOWN if any(isinstance(a, ast.Starred) for a in n.args[: i + 1]) else n.args[i] if len(n.args) > i else next((named[x] for x in names if x in named), UNKNOWN if None in named else None)
        text = lambda x: x.value if isinstance(x, ast.Constant) and type(x.value) is str else None
        base = part(0, "target", "wrapper")
        if how == "multiple" and base:
            for name in named:
                if name != "target":
                    yield from self.target(s, f"{text(base)}.{name or '*'}") if text(base) else [(base, name)]
        elif how in SETS and f not in ("builtins.setattr", "builtins.delattr") and base and (name := part(1, "attribute", "name")):
            yield base, text(name)
        elif how == "update_wrapper" and base and part(2, "assigned"):
            yield base, None
        elif isinstance(n.func, ast.Call) and n.args and self.python(s, n.func.func) == "functools.wraps" and len(n.func.args) + len(n.func.keywords) > 1:
            yield n.args[0], None

    def is_use(self, n, up):
        """Whether this is an expression that can stand for something with a name, and that something is done with."""
        if isinstance(up, ast.AugAssign) and up.target is n and isinstance(n, ast.Name):
            return True
        return isinstance(n, (ast.Name, ast.Attribute, ast.Subscript, ast.Call)) and isinstance(getattr(n, "ctx", None) or ast.Load(), ast.Load) and not isinstance(up, ast.ClassDef)

    def effects(self, s, n, kind, given=False, depth=0):
        """What the use of a module, of its dict, of a list (or a dict or a set) or of an iterator over one can change: a name, or `None` for any, and how.

        Nothing means that it is certainly harmless. `given` says that `n` is a parameter, so nobody follows other names for it.
        """
        up = s.above[n]
        text = lambda k: k.value if isinstance(k, ast.Constant) and type(k.value) is str else None
        go = lambda kind=kind: self.effects(s, up, kind, given, depth)
        if isinstance(up, (ast.Expr, ast.If, ast.While, ast.FormattedValue)) or isinstance(up, ast.UnaryOp) or isinstance(up, (ast.IfExp, ast.Assert)) and up.test is n:
            return
        if isinstance(up, (ast.IfExp, ast.BoolOp)):
            yield from go()
            return
        if isinstance(up, (ast.Assign, ast.AnnAssign, ast.NamedExpr)) and up.value is n:
            targets = up.targets if isinstance(up, ast.Assign) else [up.target]
            if kind != "module" and all(isinstance(t, (ast.Tuple, ast.List)) for t in targets):
                return  # what is in it goes to the names
            if not given and all(isinstance(t, ast.Name) for t in targets) and not isinstance(s.scope(up), ast.ClassDef):
                # Whatever is done with that name is found there.
                if isinstance(up, ast.NamedExpr):
                    yield from go()
                return
        elif isinstance(up, (ast.For, ast.comprehension)) and up.iter is n and kind != "module" or isinstance(up, ast.comprehension) and n in up.ifs:
            return
        elif isinstance(up, ast.Starred) and kind != "module" or isinstance(up, ast.keyword) and up.arg is None or isinstance(up, ast.Dict) and n in up.values and up.keys[up.values.index(n)] is None:
            if kind == "dict" and not isinstance(up, ast.Starred):
                yield None, READ
            return
        elif isinstance(up, ast.Compare):
            sides = [up.left, *up.comparators]
            for i, how in enumerate(up.ops):
                a, b = sides[i : i + 2]
                if n in (a, b) and not isinstance(how, (ast.Is, ast.IsNot)):
                    inside = isinstance(how, (ast.In, ast.NotIn))
                    if not (inside and n is b and kind in ("list", "dict") or self.plain(s, a if n is b else b, inside)):
                        yield None, GIVE
            return
        elif isinstance(up, ast.BinOp) and kind in ("list", "dict") and self.plain(s, up.right if up.left is n else up.left) or isinstance(up, ast.AugAssign) and up.value is n and kind in ("list", "dict") and self.plain(s, up.target):
            if kind == "dict":
                yield None, READ
            return
        elif isinstance(up, ast.Subscript) and up.value is n and kind in ("list", "dict"):
            if kind == "dict":
                if not isinstance(up.ctx, ast.Load) or text(up.slice) is None:
                    yield text(up.slice), READ if isinstance(up.ctx, ast.Load) else WRITE
                return
            if isinstance(up.ctx, ast.Load):
                return
        elif isinstance(up, ast.Attribute):
            call = s.above[up] if isinstance(s.above[up], ast.Call) and s.above[up].func is up else None
            first = text(call.args[0]) if call and call.args else None
            if kind == "module":
                if not isinstance(up.ctx, ast.Load):
                    yield None if up.attr == "__class__" else up.attr, WRITE
                elif up.attr == "__dict__":
                    yield from go("dict")
                elif up.attr in ("__setattr__", "__delattr__"):
                    yield first, WRITE
                elif up.attr[:2] == "__" and up.attr not in OF_MODULES and UNKNOWN in self.asked(s, up):
                    yield None, GIVE
                return
            if kind == "dict" and call:
                if up.attr in ("get", "__getitem__", "items", "values", "copy"):
                    if first is None:
                        yield None, READ
                    return
                if up.attr in ("setdefault", "pop", "__setitem__", "__delitem__"):
                    yield first, WRITE
                    return
                if up.attr == "update" and not call.args and all(w.arg for w in call.keywords):
                    yield from ((w.arg, WRITE) for w in call.keywords)
                    return
                if up.attr in ("keys", "__contains__", "__len__"):
                    return
            if kind == "list" and up.attr in READS and (call or self.is_key(s, up)):
                return
        elif isinstance(up, ast.keyword):
            call = s.above[up]
            if isinstance(call, ast.Call) and (inner := self.inside(s, call, n, depth, kind)) is not None:
                yield from inner
                return
        elif isinstance(up, ast.Call):
            if up.func is n:
                return  # none of them can be called
            f, i = self.python(s, up.func), up.args.index(n)
            attribute = up.func.attr if isinstance(up.func, ast.Attribute) else None
            if kind == "module" and i == 0 and f == "builtins.getattr" and len(up.args) > 1:
                name = text(up.args[1])
                if name == "__dict__":
                    yield from go("dict")
                elif name is None or name[:2] == "__" and name not in OF_MODULES:
                    yield None, READ if name is None else GIVE
                return
            if kind == "module" and i == 0 and (f in ("builtins.setattr", "builtins.delattr") or attribute in SETS and all(x[0] != "function" for x in self.asked(s, up.func))) and len(up.args) > 1 and text(up.args[1]):
                yield text(up.args[1]), WRITE
                return
            if kind == "module" and i == 0 and f in ("builtins.vars", "importlib.reload"):
                yield from go("dict" if f == "builtins.vars" else kind)
                return
            if kind in ("list", "iterator") and f in ITERATES:
                yield from go("iterator")
                return
            if kind != "module" and attribute in TAKES and self.plain(s, up.func.value):
                if kind == "dict":
                    yield None, READ
                return
            # `max(xs, ys)` is one of the two, and `sum([], xs)` is `xs`.
            if f in LOOKS[kind] and (f not in ("builtins.max", "builtins.min") or len(up.args) == 1) and (f != "builtins.sum" or i == 0):
                if f == "inspect.getmembers":
                    yield None, READ
                return
            if kind == "dict" and f in ("builtins.dict", "copy.copy"):
                yield None, READ
                return
            if (inner := self.inside(s, up, n, depth, kind)) is not None:
                yield from inner
                return
        yield None, WRITE if isinstance(up, ast.AugAssign) and up.target is n or isinstance(up, ast.Attribute) and up.attr in CHANGES or isinstance(up, ast.Call) and self.python(s, up.func) == "builtins.exec" else GIVE

    def is_key(self, s, n):
        """Whether this only is what `sorted` and the like call for each value."""
        up = s.above[n]
        if isinstance(up, ast.keyword):
            return up.arg == "key" and isinstance(s.above[up], ast.Call) and self.python(s, s.above[up].func) in ("builtins.max", "builtins.min", "builtins.sorted")
        return isinstance(up, ast.Call) and up.args[:1] == [n] and self.python(s, up.func) in ("builtins.filter", "builtins.map")

    def inside(self, s, call, n, depth, kind):
        """The same for what a function of the project, or `partial` of one, does with `n`. `None` if that can't be followed."""
        f, args = call.func, call.args
        if self.python(s, f) == "functools.partial" and args and args[0] is not n:
            f, *args = args
        found = self.asked(s, f) if isinstance(f, (ast.Name, ast.Attribute)) else []
        if depth > 4 or len(found) != 1 or found[0][0] != "function" or "." in found[0][2] or any(isinstance(a, ast.Starred) for a in args):
            return None
        _, file, name = found[0]
        other = self.source(file)
        defined = [x for x in other.nodes if isinstance(x, FUNCTIONS) and x.name == name] if other else []
        if len(defined) != 1 or defined[0].decorator_list or len(other.names[name]) != 1:
            return None
        a = defined[0].args
        param = next((w.arg for w in call.keywords if w.value is n), None)
        plain = [p.arg for p in (*a.posonlyargs, *a.args)]
        if param is None and n in args and args.index(n) < len(plain):
            param = plain[args.index(n)]
        names = [x for x in ast.walk(defined[0]) if isinstance(x, ast.Name)]
        # These can get at a parameter without its name.
        hidden = lambda x: x.id in ("locals", "eval", "exec") or x.id == "vars" and not getattr(other.above[x], "args", None)
        uses = [x for x in names if x.id == param]
        if param not in (*plain, *(p.arg for p in a.kwonlyargs)) or any(map(hidden, names)) or not all(self.is_use(x, other.above[x]) for x in uses):
            return None
        return [e for x in uses for e in self.effects(other, x, kind, True, depth + 1)]

    def is_module(self, found, file):
        """Whether this can be the module of that file."""
        kind, theirs, name = found
        if kind != "module":
            return False
        if theirs:
            return theirs == file
        parts = os.path.splitext(file)[0].removesuffix(os.sep + "__init__").split(os.sep)
        wanted = [p for p in name.split(".") if p]
        return not wanted or parts[-len(wanted) :] == wanted

    def holders(self, word, *patterns):
        """The files with a text that fits and that can have something of this name: they import it, take it from another module, or have its name as a text."""
        # Each begins with plain letters, which makes the search ten times faster than one pattern for all of them. A comment in brackets can have brackets.
        inside = rf"[^)#]*(?:#[^\n]*\n[^)#]*)*\b{word}\b"
        lines = rf"import\b[^#\n]*\b{word}\b", rf"import\s*\({inside}", rf"import\b[^#\n]*\\\r?\n{inside}", rf"\.(?<!self\.)\s*{word}\b(?!\s*\()"
        out = {f for x in lines for f in self.mentions((x, word), *patterns)}
        out |= {*self.mentions((rf"\b{word}\b", word), (r"import\s*\*", "import"), *patterns)}
        return out | {*self.mentions((rf"[\"']([\w.]+\.)?{word}[\"']", word), DYNAMIC + r"|\b(getattr|attrgetter|vars|__dict__)\b", *patterns)}

    def carriers(self, wanted, file, words):
        """The files that can have something, under whatever name another file gave it, and all of these names."""
        k = ("carriers", wanted, *words)
        if k not in self.known:
            files, done, todo = {file}, set(), [*words]
            while todo:
                word = todo.pop()
                if word in done:
                    continue
                done.add(word)
                for f in self.holders(word) | {file}:
                    s = self.source(f)
                    files.add(f)
                    # `import a as word`, `word = a` and the like at the top of a file, or in a function with `global`.
                    says = lambda x: any(getattr(y, "id", None) == word or getattr(y, "attr", None) == word or getattr(y, "value", None) == word for y in ast.walk(x)) if isinstance(x, ast.AST) else x[0] == "import" and word in (x[3] or x[2]).split(".")
                    for name, given in s.scopes[s.tree].items() if s else ():
                        if name not in done and name != "*" and any(map(says, given)):
                            if any(self.is_module(x, file) if wanted == "module" else x == wanted for x in self.name(s, name, s.tree)):
                                todo.append(name)
            self.known[k] = files, done
        return self.known[k]

    def called(self, file):
        """The names that a module can have, which are more than one if there are links to it."""
        self.files()
        return sorted({module_name(file), *self.links.get(file, ()), *(module_name(f) for f in self.project.closure if os.path.realpath(f) == file)})

    def passed_on(self, file, name):
        """Whether the project gives this class to other code as a value."""
        k = ("passed on", file, name)
        if k not in self.known:
            of = ("class", file, name)
            self.known[k] = not self.given(of, name).isdisjoint({of, ("value", *of[1:]), ("module", file, None)})
        return self.known[k]

    def reached(self, file, name, methods):
        """Whether code can get at this function, or at one of these methods of a class, in another way than by calling it."""
        k = ("reached", file, name, *sorted(methods))
        if k not in self.known:
            of = ("class" if methods else "function", file, name)
            if (s := self.source(file)) and all(x == OTHER or x[0] == "value" for x in self.name(s, name, s.tree)):
                return False  # a number, or a text
            ways = {of, ("module", file, None), SOME_MODULE, *(("name", None, m) for m in methods or [name]), *(("function", file, f"{name}.{m}") for m in methods)}
            self.known[k] = not self.given(of, name, *methods).isdisjoint(ways | {("name", None, None)} if methods else ways)
        return self.known[k]

    def given(self, of, *words):
        """What the files give to other code as a value that can have this class or function, or a loop over all that a module or a class has."""
        words = {*self.carriers(of, of[1], words[:1])[1], *words}
        files = {f for w in words for f in self.mentions((rf"\b{w}\b", w))} | {*self.mentions(r"\b(getattr|vars|globals|locals|__dict__|getmembers\w*|gc)\b")}
        return set().union(*map(self.given_by, files))

    def given_by(self, file):
        """The classes and functions that a file gives to other code as a value, and not only to look at them or to call them."""
        k = ("given", file)
        if k in self.known:
            return self.known[k]
        out = self.known[k] = set()
        s = self.source(file)
        for n in s.nodes if s else ():
            if isinstance(n, (*FUNCTIONS, ast.ClassDef)):
                # A decorator gets what is below it.
                if not all((self.python(s, d.func if isinstance(d, ast.Call) else d) or "").startswith(DECORATORS) for d in n.decorator_list):
                    inside = s.scope(n)
                    out.add(("class" if isinstance(n, ast.ClassDef) else "function", file, f"{inside.name}.{n.name}" if isinstance(inside, ast.ClassDef) else n.name))
            elif isinstance(n, ast.alias) and isinstance(inside := s.scope(s.above[n]), ast.ClassDef):
                out |= {x for x in self.name(s, n.asname or n.name.split(".")[0], inside) if x[0] in ("class", "function")}
            elif isinstance(n, (ast.Name, ast.Attribute)):
                kinds = [kind for kind in ("class", "function") if self.is_given(s, n, kind)]
                found = self.asked(s, n) if kinds else []
                # `Line = namedtuple(...)` is a value like any other here.
                out |= {x for x in found if x[0] in kinds or x[0] == "value" and "class" in kinds}
                if "function" in kinds and isinstance(n, ast.Attribute) and UNKNOWN in found:
                    out.add(("name", None, n.attr))
            if isinstance(n, ast.Call):
                f, first = self.python(s, n.func) or "", n.args[0] if n.args else None
                if f == "builtins.getattr" and len(n.args) > 1 and getattr(s.above[n], "func", None) is not n:
                    out.add(("name", None, n.args[1].value if isinstance(n.args[1], ast.Constant) else None))
                elif f.startswith("inspect.getmembers") and first and any(x[0] != "module" for x in self.asked(s, first)):
                    out.add(("name", None, None))
                elif f.startswith("gc.get_"):
                    out |= {SOME_MODULE, ("name", None, None)}
        for base, attribute, how, _ in self.writes(s) if s else ():
            if how == READ and attribute is None and isinstance(base, tuple):
                out.add(base if base[0] == "module" else ("name", None, None))
        if ("name", None, None) in out and file in self.mentions(DYNAMIC + r"|\b(pkgutil|getmodule|resolve_name)\b"):
            # What it goes through can be a module.
            out.add(SOME_MODULE)
        return out

    def is_given(self, s, n, kind):
        """Whether the class or the function that this stands for can get to code that nobody sees."""
        up = s.above[n]
        if kind == "function" and isinstance(up, ast.Attribute):
            return up.attr[:2] == "__" and up.attr not in ("__name__", "__qualname__", "__module__", "__doc__")
        if not isinstance(n.ctx, ast.Load) or isinstance(up, (ast.Attribute, ast.ClassDef, ast.ExceptHandler, ast.Compare, ast.Raise)):
            return False
        if isinstance(up, (ast.Assign, ast.AnnAssign, ast.NamedExpr)) and all(isinstance(t, ast.Name) for t in (up.targets if isinstance(up, ast.Assign) else [up.target])) and not isinstance(s.scope(up), ast.ClassDef):
            return False  # `what` follows it there
        call = s.above[up] if isinstance(up, ast.Tuple) else up
        if isinstance(call, ast.Call) and (call.func is n or self.python(s, call.func) in LOOKS[kind]):
            return False
        at = n
        while at in s.above and not isinstance(at, ast.stmt):
            above = s.above[at]
            if isinstance(above, ast.Subscript) and above.slice is at and (self.python(s, above.value) or "").startswith(("builtins.", "collections.abc.", "typing")):
                return False  # a type
            if isinstance(above, ast.arg) or getattr(above, "annotation", None) is at or getattr(above, "returns", None) is at:
                return False
            at = above
        return True

    def writer(self, file, name, kind):
        """Where code can change what `name` means in the module of this file, as a file and a line, or `None`. After loading it, that is."""
        k = (self.project.proof.file, file, name, kind in ("class", "namedtuple", "enum"), kind if kind in ("list", "builtin") else None)
        if k not in self.known:
            self.known[k] = self.search(os.path.realpath(file), name, *k[3:])
        return self.known[k]

    def search(self, file, name, is_class, kind):
        first, *rest = name.split(".")
        # A file can have its own functions of Python.
        whole = (first, None, "__builtins__") if kind == "builtin" else (first, None)
        methods = {n for (c, n) in self.project.methods if c.endswith("." + first)} if is_class else set()
        ways = r"\b(setattr|delattr|__setattr__|__delattr__|__dict__|vars|modules|f_globals|__globals__)\b"
        # These say which attribute they replace.
        patches = r"\b(\w*attr(__)?|object|spy|multiple|update_wrapper|wraps)\b"
        words = self.called(file)
        # The files that have the module, and those that take its names from a function or a frame.
        near = {*self.carriers("module", file, words)[0], *self.mentions((r"f_globals|__globals__", "_globals"))}
        # A helper for any module, if somebody names this one: `patch("shop", "rate", ...)`.
        named = rf"[\"']{first}[\"']|[(,]\s*{first}\s*=[^=]", first
        helpers = self.mentions(DYNAMIC, ways) if any(self.mentions((rf"[\"']([\w.]+\.)?{word}[\"']", word), named) for word in words) else []
        # A name that is written is never followed by a bracket or a dot.
        names = "|".join([first, *sorted(methods), r"__\w+__"] if is_class else [first])
        with_name = [*self.mentions(rf"\.[\s\\]*({names})\b(?!\s*([(\[.]|==|!=))"), *self.mentions(rf"[\"']({names})[\"']", patches), *self.mentions((r"\b(multiple|update_wrapper|wraps)\s*\(", "")), *self.mentions((rf"\b{first}\b", first), r"\b(exec|eval)\b")]
        with_name += self.mentions((rf"[\"'][\w.]+\.({names})[\"'.]", "" if is_class else first))
        with_name += self.mentions(r"\b__(defaults|code)__[\"']?\s*(=[^=]|[,)])|\b__kwdefaults__\b")
        if is_class:
            # `type(x).total = ...`, also with a name for the type.
            with_name += self.mentions(r"\btype\s*\([^\n]*\)\s*\.\s*\w+\s*=[^=]|(?<![=!<>])=\s*type\s*\(|\b__class__\b|attr(__)?\s*\(\s*type\s*\(")
            with_name += [f for w in self.carriers(("class", file, first), file, [first])[1] for f in self.mentions((rf"\b{w}\b", w), rf"{ways}|{patches}")]
            with_name += self.mentions(ways) if self.passed_on(file, first) else []
        fields = self.fields(file, first) if is_class else {}
        if fields:
            sets = rf"\.[\s\\]*({'|'.join(sorted(fields))})\b(?=\s*([)\],:=]|in\b|[^\w\s(.\[]+=))"
            with_name += self.mentions(sets) if self.passed_on(file, first) else [f for w in self.carriers(("class", file, first), file, [first])[1] for f in self.mentions((rf"\b{w}\b", w), sets)]
        inside = self.files().get(file, (b"",))[0]
        for f in sorted({*near, *with_name, *helpers}):
            s = self.source(f)
            for base, attribute, how, n in self.writes(s) if s else ():
                if how == READ and kind != "list":
                    continue
                for x in [base] if isinstance(base, tuple) else self.asked(s, base):
                    # A field, or whatever else is in the file of the class.
                    part = is_class and (attribute is None or special(attribute) or x == SOME_CLASS and re.search(rb"\b%s\b" % str(attribute).encode(), inside))
                    if (
                        x != SOME_MODULE and self.is_module(x, file) and attribute in whole
                        # Nobody can see what this belongs to, but it can be the module.
                        or x in (UNKNOWN, SOME_MODULE) and attribute == first and not rest
                        or x == SOME_MODULE and attribute is None and how == WRITE and (f in near or f in helpers)
                        or x == TEXT and re.search(rf"\b{first}\b", attribute)
                        or is_class and x in (("class", file, first), ("value", file, first))
                        or x[0] == "function" and x[1] == file and (x[2] == name or is_class and x[2].startswith(first + ".")) and attribute in (None, *PARTS)
                        or x == UNKNOWN and attribute in PARTS and kind != "builtin" and self.reached(file, first, methods or {*rest})
                        or is_class and attribute in methods and x in (SOME_CLASS, UNKNOWN)
                        # A field of an object gets another value all the time. For a class, a plain value there does nothing, unless it has slots.
                        or attribute in fields and x == UNKNOWN and (fields[attribute] or not self.harmless(s, n)) and self.passed_on(file, first)
                        or part and (x == SOME_CLASS or x == UNKNOWN and self.passed_on(file, first))
                    ):
                        return f, n.lineno
        return self.item_writer(file, name) if kind == "list" else None

    def fields(self, file, name):
        """The names in the classes of a file, and whether a class with one of them breaks if the class itself gets a plain value there."""
        out, s = {}, self.source(file)
        for c in s.nodes if s else ():
            if isinstance(c, ast.ClassDef):
                fixed = "slots" in ast.unparse(c) or not c.decorator_list
                for x in c.body:
                    for t in [x.target] if isinstance(x, ast.AnnAssign) else x.targets if isinstance(x, ast.Assign) else []:
                        for n in ast.walk(t):
                            if isinstance(n, ast.Name):
                                out[n.id] = out.get(n.id) or fixed or isinstance(x, ast.Assign)
        # `namedtuple("Line", "price count")`
        made = [x for x in s.names[name] if isinstance(x, ast.AST)] if s else []
        return out | {w: True for x in made if not isinstance(x, ast.ClassDef) for n in ast.walk(x) if isinstance(n, ast.Constant) and type(n.value) is str for w in re.findall(r"\w+", n.value)}

    def harmless(self, s, n):
        """Whether what is written here is certainly a plain value, and no `property`."""
        up = s.above.get(n)
        value = n.args[2] if isinstance(n, ast.Call) and len(n.args) == 3 else up.value if isinstance(up, (ast.Assign, ast.AnnAssign, ast.AugAssign)) and n is not up.value else None
        return value is not None and self.plain(s, value)

    def changed_item(self, file, name):
        """Where code can change something in a list, a dict or a set at the top of a file, or `None`."""
        with self.search_time():
            # The program doesn't run the proof file.
            return self.item_writer(os.path.realpath(file), name) if file == self.project.proof.file else self.writer(file, name, "list")

    def item_writer(self, file, name):
        """Where code can change something in a list, a dict or a set at the top of a file: whatever isn't certain to only read it."""
        of = ("value", file, name)
        files, words = self.carriers(of, file, [name])
        for f in sorted(files):
            s = self.source(f)
            for n in s.nodes if s else ():
                if self.is_use(n, s.above.get(n)):
                    # What nobody can see where it comes from can be it, if it has the name.
                    unknown = isinstance(n, ast.Attribute) and n.attr in words and UNKNOWN in self.asked(s, n.value)
                    if (unknown or of in self.asked(s, n)) and any(True for _ in self.effects(s, n, "list")):
                        return f, n.lineno
        return None

    def check(self, uses, node):
        """Refuses everything that code of the project can change later."""
        with self.search_time():
            self.look(uses, node)

    def look(self, uses, node):
        for module, file, name, kind, data in uses:
            # The program doesn't run the proof file, so whoever changes a name there changes nothing that was proven.
            found = self.writer(file, name, kind) if module != PROOF else None
            if kind == "enum" and not found:
                found = self.member_writer(name)
            if found:
                raise Refuse(node, f"`{name}` in `{self.project.shown(file)}` can change after it is loaded, in {self.place(found)}")
            # A module is asked again at every call for what is in it.
            source, attribute = ("builtins", name) if kind == "builtin" else (data[0], None) if kind == "outside" and data[1] is None else (None, None)
            if source:
                if (source, attribute) not in self.known:
                    self.known[source, attribute] = self.search_outside(source, attribute)
                if found := self.known[source, attribute]:
                    raise Refuse(node, f"`{attribute or source}` can change after it is loaded, in {self.place(found)}")

    def target(self, s, text):
        """What a text such as `shop.rates.RATE` or `shop.Line.total` names, for `mock.patch` and the like: whose attribute, and which."""
        parts = text.split(".")
        for i in range(len(parts) - 1, 0, -1):
            found = [x for x in self.modules(s.file, 0, ".".join(parts[:i])) if x[1] or x[2] in OWN]
            if found:
                return [(x, parts[i]) for x in found] if i == len(parts) - 1 else [(y, parts[i + 1]) for x in found for y in self.member(x, parts[i])]
        return []

    def member_writer(self, name):
        """Where code gives a member of an `Enum` another value, in a file that uses this class."""
        for f in self.mentions(("_value_", "_value_"), (rf"\b{name}\b", name)):
            s = self.source(f)
            for _, attribute, _, n in self.writes(s) if s else ():
                if attribute == "_value_":
                    return f, n.lineno
        return None

    def search_outside(self, source, name):
        """Where code replaces something in one of Python's own modules."""
        for f in self.mentions((rf"\b(__)?{source}(__)?\b", source)):
            s = self.source(f)
            for base, attribute, how, n in self.writes(s) if s else ():
                if how != READ and (name is None or attribute in (name, None)) and ("module", None, source) in ([base] if isinstance(base, tuple) else self.asked(s, base)):
                    return f, n.lineno
        return None

    def place(self, found):
        root, (file, line) = os.path.realpath(self.project.root), found
        file = os.path.join(self.project.root, os.path.relpath(file, root)) if file.startswith(root) else file
        self.project.files.add(file)
        return f"line {line} of `{self.project.shown(file)}`"


def is_python(file):
    """Whether this is Python code, also a script without an ending."""
    if "." in os.path.basename(file) and not file.endswith(".cgi"):
        return file.endswith((".py", ".pyw", ".wsgi"))
    try:
        with open(file, "rb") as f:
            return re.match(rb"#![^\n]*(python|pypy|\buv\b|\bpipx\b)", f.read(200)) is not None
    except OSError:
        return False


def has_python(folder, installed):
    """Whether there is Python code in a folder, or so much that it isn't clear."""
    looked = 0
    for at, folders, files in os.walk(folder):
        folders[:] = [d for d in folders if not installed(os.path.join(at, d))]
        looked += len(folders) + len(files)
        if looked > 5000 or any(f.endswith((".py", ".pyw", ".wsgi")) for f in files):
            return True
    return False


def special(name):
    """Whether this can be the name of a method that Python calls by itself."""
    return type(name) is str and name.startswith("__") and name.endswith("__") and name not in ("__dict__", "__slotnames__", "__abstractmethods__", "__name__", "__qualname__", "__module__", "__doc__", "__annotations__")


def module_name(file):
    """The last part of the name of a module."""
    base = os.path.splitext(file)[0]
    return os.path.basename(os.path.dirname(file) if os.path.basename(base) == "__init__" else base)
