"""`texts.py SEED COUNT FOLDER` writes random functions like `generate.py`, which take texts apart and build new ones."""

import random
import sys
from pathlib import Path

HEAD = '''\
LETTERS = "abcdefghijklmnopqrstuvwxyz"
VOWELS = "aeiou"
SIZES = {"a": 1, "ab": 2, "": 0, "é": -1}
WORDS = ("a", "b-", " c")


def shorten(text, limit=4, end="..."):
    return text if len(text) <= limit else text[:limit] + end


def first_of(text, sep=","):
    return text.split(sep)[0]
'''
# With characters of every kind: letters whose case has another length, spaces that few know, digits that are none for `int`, halves.
ODD = ["\\u00df", "\\u0130", "\\ufb01", "\\u0149", "\\u00a0", "\\u2003", "\\u3000", "\\x1c", "\\x85", "\\u200b", "\\u0663", "\\u00b2", "\\u00bd", "\\ud83d", "\\ude00", "\\U0001f600", "\\U00010400", "e\\u0301", "\\0"]
PLAIN = ["", "a", "b", "ab", "aa", "A", "Z", "-", " ", "  ", ",", ", ", ".", "_", "0", "7", "12", "+", "/", "aba", "\\t", "\\n", "ba-", "x y", "~"]
# What random texts hardly ever are: numbers that `int` takes or not, spaces that only some functions know, and `aa` in `aaa`.
NUMBERS = ["+7", " -05 ", "+ 1", "1_0", "1__0", "_1", "1_", "--1", "\\x1c7", "7\\x1f", "\\t12\\n", "\\u00a07", "1 1", "\\u0663"]
RARE = ["+7", "-7", "\\x1cx\\x1f", "\\u200aa\\u200a", "\\u2028b", "\\u200bb", "\\u3000", "aaa", "aaaaa", "baab", "it's a-b1c", "a,,b", ",a,", " a  b ", "\\u00e9A", "\\u00ff", "ab12"]
# In each file, because chance makes them too rarely. `v` is a text. Most of the first ones fail, and would hide what comes after.
ALWAYS = [*(f'int("{n}" + v[:0])' for n in NUMBERS), 'f"{len(v) * 1234567 - 1000:,}"', '("12AB" + v[:0]).isdigit()']
# Every space, and what is next to one.
SPACES = sorted({n + d for n in range(0x3100) if chr(n).isspace() for d in (-1, 0, 1)})
DOMAINS = {
    "str": [
        'texts(max=5, last="\\x7f")',
        'texts(max=9, first=" ", last="~")',
        'texts(max=4)',
        'texts(max=4, last="\\u017f")',
        'texts(max=6, min=1, first="+", last="9")',
        'texts(max=6, first=" ", last="1")',
        'texts(max=5, first="A", last="b")',
        'texts(max=5, first="`", last="c")',
        'texts(max=3, first="\\U0001f5ff", last="\\U0001f601")',
        'texts(max=4, first="\\x08", last="!")',
        'one_of("", "a", "ab", "b-a", " a ")',
        'one_of("Ab", "12", "-7", " 3", "1_0", "x")',
        'one_of("\\u00df", "a\\u00e9", "\\u0660")',
    ],
    "int": ["ints(-4, 9)", "ints(0, 5)", "ints(-1200, 12000)", "ints(-(10**17), 10**17)"],
    "bool": ["bools()"],
    "list": ['lists(texts(max=3, first=" ", last="~"), max=3)', 'lists(one_of("a", "", "b,"), max=3)', "lists(texts(max=2), max=2)"],
    "opt": ['optional(texts(max=4, last="\\x7f"))', 'optional(one_of("a", ""))'],
}
SPECS = ["", ">6", "<5", "^7", "*^6", "05", "x>4", ".2", "5.3", "s", "0<4", "d", "5d", "05d", "+d", " d", "+05", "=+6", "*=7d", ",", "_d", "x", "04X", "b", "08b", "o", "^+7d", "<4", "-3", ">08", "a<03", "\u00e9>4"]


class Function:
    def __init__(self, rng):
        self.rng, self.vars, self.lines, self.count = rng, {}, [], 0

    def pick(self, *options):
        return self.rng.choice(options)

    def new(self, kind):
        self.count += 1
        self.vars[f"v{self.count}"] = kind
        return f"v{self.count}"

    def var(self, kind):
        found = [n for n, k in self.vars.items() if k == kind]
        return self.rng.choice(found) if found and self.rng.random() < 0.9 else None

    def plain(self, kind):
        """A variable, or a short constant. Before Python 3.12, an f-string can't have its own quotes inside."""
        found = [n for n, k in self.vars.items() if k == kind]
        return self.rng.choice(found) if found else {"str": "'b'", "bool": "True"}.get(kind, self.small())

    def text(self):
        s = self.pick(*PLAIN) if self.rng.random() < 0.8 else self.pick(*ODD)
        return f'"{s}"'

    def rare(self, texts=RARE):
        """A text that nobody knows in advance, because it is made with an input."""
        any_ = [n for n, k in self.vars.items() if k == "str"]
        return f'("{self.pick(*texts)}" + {self.pick(*any_)}[:0])' if any_ else self.text()

    def spaces(self):
        return self.rare(["x".join(f"\\u{n:04x}" for n in self.rng.sample(SPACES, 10))])

    def small(self):
        return str(self.pick(0, 0, 1, 1, 2, 3, 5, -1, -1, -2, -3, 7))

    def make(self, kind, d):
        # Now and then something else, because the errors have to match too.
        if self.rng.random() < 0.01:
            return f"({self.make(self.pick('str', 'int', 'opt', 'list', 'bool'), d)})"
        if d <= 0 or self.rng.random() < 0.25:
            found = self.var(kind)
            return found or {"str": self.text(), "int": self.small(), "bool": self.pick("True", "False"), "list": f"[{self.text()}, {self.text()}]", "opt": self.pick("None", self.text())}[kind]
        return getattr(self, "x_" + kind)(d - 1)

    def bounds(self, d):
        n = lambda: self.pick("", self.small(), self.small(), self.make("int", d))
        return f"{n()}:{n()}"

    def x_str(self, d):
        s, t = self.make("str", d) if self.rng.random() < 0.8 else self.rare(), self.make("str", d)
        n, i = self.make("int", d), self.small()
        spec = self.pick(*SPECS)
        value = self.pick(s, n, n, self.make("bool", d))
        inner = self.plain(self.pick("str", "int", "int", "int", "bool"))
        return self.pick(
            f"{s}[{n}]", f"{s}[{i}]", f"{s}[{self.bounds(d)}]", f"{s}[{self.bounds(0)}]", f"{s}[::-1]", f"{s}[::{self.pick(2, 3, -2, -1)}]", f"{s}[{self.bounds(0)}:{self.pick(2, 3)}]",
            f"({s} + {t})", f"({s} + {t})", f"({s} * {i})", f"(min({n}, 30) * {self.text()})", f"({self.text()} * min({n}, 30))",
            f"{s}.{self.pick('upper', 'lower', 'swapcase', 'capitalize', 'title', 'casefold')}()", f"{s}.{self.pick('upper', 'lower', 'strip')}()",
            f"{s}.{self.pick('strip', 'lstrip', 'rstrip')}({self.pick('', '', self.text(), 'None')})",
            f"{self.rare(['1c2D e', 'a1b_C', 'x.Y'])}.{self.pick('title', 'title', 'capitalize', 'swapcase')}()",
            f"{s}.replace({self.text()}, {self.text()})", f"{s}.replace({t}, {self.text()})", f"{s}.replace({self.text()}, {t})",
            f"{s}.{self.pick('removeprefix', 'removesuffix')}({t})", f"{s}.zfill({n})", f"{s}.{self.pick('ljust', 'rjust', 'center')}({self.pick(n, 6, 7)}{self.pick('', ', ' + self.text())})",
            f"{self.text()}.join({self.make('list', d)})", f"{s}.join({self.make('list', d)})", f'"".join(c for c in {s} if {self.over("c", d)})', f'"".join({self.pick("c", "c.upper()", "c + c", "chr(ord(c) + 1)")} for c in {s})',
            f'"".join(reversed({s}))', f"{self.text()}.join({s})", f'"".join(sorted({s}))',
            f"str({value})", f"repr({self.pick(n, self.text())})", f"chr({n})", f"{self.pick('hex', 'oct', 'bin')}({n})", f"format({value}, {spec!r})", '"".join(f"{ord(c):' + self.pick("02x", "04X", "o", "08b") + f'}}" for c in {s})',
            *(f'f"{{{inner}:{x}}}"' for x in self.rng.sample(SPECS, 4)), f'f"{{{inner}:{spec}}}{{{self.plain("str")}}}"', f'f"<{{{self.plain("int")}}}, {{{self.plain("str")}}}>"', f'f"{{{self.plain("int")}!r:>4}}{{{self.plain("str")}!s}}"', f'"{{:{spec}}}|{{}}".format({value}, {t})', f'"{{1}}{{0}}{{x!s}}".format({s}, {n}, x={t})',
            f"({s} if {self.make('bool', d)} else {t})", f"({s} or {t})", f"min({s}, {t})", f"max({self.make('list', d)}, default={t})", f"{self.make('list', d)}[{i}]", f"{s}.{self.pick('partition', 'rpartition')}({self.pick(t, self.text())})[{self.pick(0, 1, 2)}]",
            f"shorten({s}, {n})", f"shorten({s})", f"first_of({s})", f"LETTERS[{n}]", f"WORDS[{n}]", f"{s}.split({self.text()})[{i}]", f'"0123456789abcdef"[{n} % 16]',
        )  # fmt: skip

    def x_int(self, d):
        s, t, n = self.make("str", d) if self.rng.random() < 0.5 else self.rare(), self.pick(self.text(), self.make("str", d)), self.make("int", d)
        return self.pick(
            f"len({s})", f"len({s})", f"({n} {self.pick('+', '-', '*')} {self.make('int', d)})", f"int({s})", f"int({self.rare(NUMBERS)})", f"int({self.rare(NUMBERS)})", f"int({self.pick(n, s)})", f"ord({s})", f"ord({s}[{self.small()}])",
            f"{s}.{self.pick('find', 'rfind', 'index', 'rindex', 'count')}({t})", f'{s}.{self.pick("rfind", "count", "find")}("")', f"{s}.{self.pick('find', 'rfind', 'index', 'count')}({t}, {self.pick(self.small(), n)})", f"{s}.{self.pick('find', 'rfind', 'rindex', 'count')}({t}, {self.pick(self.small(), 'None')}, {self.small()})",
            f'{self.rare(["aaa", "aaaaa", "abababa"])}.count("{self.pick("aa", "aba")}")',
            f"sum(1 for c in {s} if {self.over('c', d)})", f"SIZES[{s}]", f"SIZES.get({s}, {self.small()})", f"LETTERS.index({s})", f"len(str({n}))", f"len({self.make('list', d)})", f"abs({n})", f"sum(int(c) for c in str({n}))", f"bin({n}).count({self.text()})",
        )  # fmt: skip

    def over(self, c, d):
        """A condition on one character."""
        return self.pick(f"{c}.{self.pick('isdigit', 'isalpha', 'isalnum', 'isspace', 'isupper', 'islower')}()", f"{c} in VOWELS", f'{c} in "-_ ."', f"{c} != {self.text()}", f'"a" <= {c} <= "m"', f"{c} not in {self.make('str', d)}", f"ord({c}) > 50")

    def x_bool(self, d):
        s, t = self.make("str", d) if self.rng.random() < 0.8 else self.rare(), self.pick(self.text(), self.make("str", d))
        return self.pick(
            f"({s} {self.pick('==', '!=', '<', '<=', '>', '>=')} {t})", f"({s} {self.pick('==', '<')} {t})", f"({t} {self.pick('in', 'not in')} {s})", f"({s} in {self.text()})", f"({s} in LETTERS)", f"({s} in (\"a\", {t}))", f"({s} in {self.make('list', d)})", f"({s} in SIZES)", f'({s} in {{"a", "", {self.text()}}})',
            f"{s}.{self.pick('startswith', 'endswith')}({t})", f"{s}.{self.pick('startswith', 'endswith')}(({t}, {self.pick(self.text(), 'None')}))", f"{s}.{self.pick('startswith', 'endswith')}({t}, {self.small()}{self.pick('', ', ' + self.small())})",
            f"{s}.{self.pick('isdigit', 'isdecimal', 'isnumeric', 'isalpha', 'isalnum', 'isspace', 'isupper', 'islower', 'isascii')}()", f"{s}.{self.pick('isdigit', 'isalpha', 'isspace')}()", f"bool({s})", f"(not {s})",
            f"{self.pick('any', 'all')}({self.over('c', d)} for c in {s})", f"({self.make('int', d)} {self.pick('<', '==', '>=')} {self.make('int', d)})", f"({self.make('bool', d)} {self.pick('and', 'or')} {self.make('bool', d)})", f"({self.make('opt', d)} is None)", f"isinstance({self.make('opt', d)}, str)",
            f"({self.make('list', d)} == {self.make('list', d)})", f"({s} == {self.make('opt', d)})", f"({s} == {s}.{self.pick('strip', 'lower', 'upper')}())",
        )  # fmt: skip

    def x_opt(self, d):
        return self.pick(f"({self.make('str', d)} if {self.make('bool', d)} else None)", f"({self.make('str', d)} or None)", self.make("str", d))

    def x_list(self, d):
        s, t = self.make("str", d) if self.rng.random() < 0.6 else self.rare(), self.make("str", d)
        xs = self.make("list", d)
        return self.pick(
            f"{s}.split()", f"{self.spaces()}.split()", f"[c.strip() for c in {self.spaces()}]", f"{s}.split({self.text()})", f"{s}.{self.pick('split', 'rsplit')}({self.text()}, 1)", f"{s}.split({self.text()}, {self.pick(2, 0, self.make('int', d))})", f"{s}.rsplit({self.text()})", f"{s}.split(sep={self.text()}, maxsplit=1)", f"{s}.split(None)",
            f"list({s})", f"[{s}, {t}]", f"[c for c in {s} if {self.over('c', d)}]", f"[x.strip() for x in {xs}]", f"[x for x in {xs} if x]", f"[x[:1] for x in {xs}]", f"sorted({xs})", f"sorted({xs}, key=len)", f"{xs}[{self.bounds(0)}]", f"({xs} + [{s}])", f"[*map(str.upper, {xs})]" if self.rng.random() < 0.1 else f"list(map(len, {xs}))", f"list({s}.partition({self.text()}))",
        )  # fmt: skip

    def add(self, depth, text):
        self.lines.append("    " * depth + text)

    def scope(self, depth, *loop):
        before = dict(self.vars)
        for line in loop:
            self.add(depth, line)
        self.block(depth, self.rng.randint(1, 2), bool(loop))
        self.vars = before

    def statement(self, depth, loop):
        kind = self.pick("str", "str", "int", "list", "bool", "opt")
        what = self.rng.random()
        old = self.var("str")
        if what < 0.35:
            v = self.make(kind, 3)
            self.add(depth, f"{self.new(kind)} = {v}")
        elif what < 0.5 and old:
            self.add(depth, f"{old} += {self.make('str', 1)}")
        elif what < 0.65 and depth < 4:
            self.add(depth, f"if {self.make('bool', 2)}:")
            self.scope(depth + 1)
            if self.rng.random() < 0.4:
                self.add(depth, "else:")
                self.scope(depth + 1)
        elif what < 0.85 and depth < 3:
            before, s, xs = dict(self.vars), self.make("str", 2), self.make("list", 1)
            c = self.new("str")
            head = self.pick(f"for {c} in {s}:", f"for {c} in {s}:", f"for {c} in {s}.split():", f"for {c} in reversed({s}):", f"for i, {c} in enumerate({s}):", f"for {c}, _ in zip({s}, {s}[1:]):", f"for {c} in {xs}:")
            self.add(depth, head)
            self.scope(depth + 1, *(["if i > 2: break"] if "enumerate" in head else []))
            self.vars = before
        elif what < 0.9:
            s = self.make("str", 1)
            a, b, rest = self.new("str"), self.new("str"), self.new("list")
            self.add(depth, self.pick(f"{a}, {rest}, {b} = {s}.partition({self.text()})", f"{a}, *{rest} = {s}.split({self.text()})", f"{a}, *{rest}, {b} = {s}", f"{a}, {b} = {s}.split({self.text()}, 1)"))
            self.vars = {n: "str" if n == rest and "partition" in self.lines[-1] else k for n, k in self.vars.items() if n not in (a, b, rest) or n in self.lines[-1]}
        elif what < 0.95:
            self.add(depth, f"return {self.answer()}")
        else:
            self.add(depth, self.pick("continue", "break") if loop else f"raise ValueError(f\"bad: {{{self.plain('str')}}}\")")

    def block(self, depth, size, loop=False):
        for _ in range(size):
            self.statement(depth, loop)

    def answer(self):
        return self.pick(self.make("str", 3), self.make("str", 3), self.make(self.pick("int", "bool", "list", "opt"), 3), f"({self.make('str', 2)}, {self.make('int', 2)})")


def function(rng, i):
    g = Function(rng)
    inputs = [(g.new(kind), kind) for kind in ("str", *rng.choices(["str", "int", "bool", "list", "opt"], [4, 3, 1, 2, 1], k=rng.randint(0, 2)))]
    domains = ", ".join(f'"{n}": {rng.choice(DOMAINS[kind])}' for n, kind in inputs)
    rule = Function(rng)
    rule.vars = dict(inputs)
    names = ", ".join(n for n, _ in inputs)
    if i < len(ALWAYS):
        g.add(1, f"return {ALWAYS[i].replace('v', inputs[0][0])}")
    elif rng.random() < 0.5:
        # Nothing around it, so that a difference shows.
        g.add(1, f"return {rng.choice([g.x_str, g.x_str, g.x_str, g.x_int, g.x_bool, g.x_list])(1)}")
    else:
        g.block(1, rng.randint(0, 4))
        g.add(1, f"return {g.answer()}")
    code = f"def f{i}({names}):\n" + "\n".join(g.lines) + "\n"
    ensures = f'"same": lambda result: result == result, "rule": lambda {names}, result: {rule.make("bool", 2)}'
    return code, f"contract(f{i}, inputs={{{domains}}}, ensures={{{ensures}}}, may_raise=lambda: True)\n"


def main():
    seed, count, folder = int(sys.argv[1]), int(sys.argv[2]), Path(sys.argv[3])
    folder.mkdir(parents=True, exist_ok=True)
    made = [function(random.Random(f"{seed}/{i}"), i) for i in range(count)]
    name = f"text_{seed}"
    (folder / f"{name}.py").write_text(HEAD + "".join("\n\n" + f for f, _ in made), encoding="utf-8")
    imports = f"from holdsup import bools, contract, ints, lists, one_of, optional, texts\nfrom {name} import LETTERS, SIZES, VOWELS, WORDS, first_of, shorten, {', '.join(f'f{i}' for i in range(count))}\n"
    (folder / f"{name}_proof.py").write_text(imports + "\n" + "".join(c for _, c in made), encoding="utf-8")


if __name__ == "__main__":
    main()
