"""Writes random Java programs from everything that `allowed.rs` allows, and from some things that it doesn't. Runs them to learn what they
do for a few rare inputs, and asks holdsup to prove that (`eq` rules) and the opposite (`ne` rules). Every answer but the right one,
or a refusal, is a mistake.

Usage: python3 fuzz.py FIRST_SEED LAST_SEED [--keep FOLDER] [--wild KIND]. HOLDSUP_BIN names another holdsup. With `--wild`, every program
uses this kind of forbidden thing, to see that they are noticed when `allowed.rs`, `order.rs` or `classes.rs` forgets one.
"""
import collections, json, os, pathlib, random, re, subprocess, sys, tempfile

BIN = os.environ.get('HOLDSUP_BIN') or str(pathlib.Path(__file__).resolve().parents[3] / 'target/release/holdsup')
PROGRAMS, POINTS = 10, 2
# What should be refused, and a statement for which JBMC would be wrong. A program has at most one kind of it.
# `zero` is allowed, but only because of our own `Math`.
BAITS = {
    'race': 'try { int[] few = new int[1]; few[b | 1] = 5 / (b & 0); } catch (ArithmeticException e) { it0 += 3; } catch (IndexOutOfBoundsException e) { it0 += 4; }',
    'order': 'it0 += S.count + countUp();', 'dropped': 'switch (5 / (b & 1)) {}', 'float': '{ double m = b + 0.5; it0 += (int) (m * 1e300); lg0 += (long) (m * 1e300); it0 += m % 0.7 > 0.3 ? 1 : 2; }',
    'shift': 'it0 += -800 >> b;', 'private': 'if (two != null) lg0 += two.g(2);', 'static': 'it0 += S.same(log);', 'length': 'it0 += aloneLength(null);',
    'late': 'it0 += late(5, b & 1);', 'mixed': 'for (int y = 0; y < 2; y++) it0 = (y + 100) + (y == 0 && b < 9 || y == 1 && b > 9 ? 10 : 20);',
    'super': 'it0 += new Low().z(4) + Mid.still(b);',
    'zero': 'if (1 / Math.max(-0.0, 0.0 * K * K) < 0) lg0++;',
}
KINDS = list(BAITS)
# What the programs without any of these have to contain, as patterns. An edit of this file must not lose one of them unnoticed.
MAKES = r"""
if \(.*\} else \{
for \(int \w+ = 0
for \(int \w+ = \d; \w+ > 0
for \(int \w+ : new int
do \{.*\} while \(\+\+
while \(true\) \{ if .*break;
break l\w+;
continue l\w+;
\)\) continue;
try \{
catch \(\w+Exception \| \w+Exception
catch \(ArithmeticException
catch \(NullPointerException
catch \(ArrayIndexOutOfBoundsException
catch \(ClassCastException
catch \(Mine
finally \{
raise\(
if \(.*\) return
throw new Mine\(
throw new Other\("why"
switch \(.*\) \{ case -1000: \{
default: \{
break; case
\}  case
case -?\d+ -> \{ yield
switch \(hue\) \{ case RED ->
case 2147483647 ->
[^=!<>]= 
\+=
-=
\*=
/=
%=
&=
\|=
\^=
<<=
\+\+;
--;
 \+ 
 - 
 \* 
 / 
 % 
 & 
 \| 
 \^ 
 && 
 \|\| 
 << 
 >> 
 >>> 
\(-\(
\(~
\(!
 < 
 <= 
 > 
 >= 
 == 
 != 
 \? .* : 
 \? [^?:]* : \(\w+ [-+*]= 
case 2147483647 -> .*case 2147483645 -> .*case 2147483646 ->
\(\((long|short|byte|char|double|float)\) \(
instanceof [ABCI]\)
Double\.isNaN
Double\.isInfinite
Math\.max
Math\.min
Math\.abs
Math\.signum
(Integer|Long)\.max
(Integer|Long)\.min
(Integer|Long)\.sum
(Integer|Long)\.compare
(Integer|Long)\.signum
(Integer|Long)\.bitCount
(Integer|Long)\.numberOfLeadingZeros
(Integer|Long)\.numberOfTrailingZeros
(Integer|Long)\.highestOneBit
(Integer|Long)\.lowestOneBit
Integer\.toUnsignedLong
NaN
MIN_VALUE
4\.9e-324
\w\.f\(
\w\.g\(
\w\.h\(
\.same\(
\.above\(
\(\(I\) \w+
hueOf\(
\.ordinal\(\)
\.twice\(\)
hue\.next\(\)
three_v\(
depth\(
generic\(
new Point\(.*\.sum\(
A\.shared\(
C\.own\(
Up\.still\(
new Mid\(\)\.z\(
new Heir\(\)\.z\(
over\(new Heir
Math\.addExact\(
Math\.subtractExact\(
Math\.floorDiv\(
Math\.floorMod\(
Math\.negateExact\(
Math\.incrementExact\(
Math\.decrementExact\(
Math\.toIntExact\(
Math\.multiplyExact\(
Math\.round\(
ints\.clone\(
none\.clone\(
Arrays\.copyOf\(
aloneCopy\(null
copied\(
aloneLate\(
compareTo\(
most\(
apply\(new More
throw new Mine\("bad " \+
 \+ " or " \+
G\.MAX
G\.plain
aloneLoad\(
aloneStore\(
aloneField\(
alonePut\(
aloneDivide\(
aloneRest\(
aloneCast\(
aloneNew\(
aloneCall\(
aloneRaise\(
= \(\w+ [-+*^] \w+\.?\w*\(
\.link = 
\.v\b
\.w\b
S\.count
S\.big
S\.TABLE\[
SHARED\.n
ints\[
longs\[
shorts\[
bytes\[
chars\[
booleans\[
doubles\[
floats\[
intOf\(
longOf\(
shortOf\(
byteOf\(
charOf\(
booleanOf\(
doubleOf\(
floatOf\(
""".strip('\n').split('\n')
WILD = sys.argv[sys.argv.index('--wild') + 1] if '--wild' in sys.argv else None
WHOLE = ['int', 'long', 'short', 'byte', 'char']
FLOAT = ['double', 'float']
EXCEPTIONS = ['ArithmeticException', 'ArrayIndexOutOfBoundsException', 'IndexOutOfBoundsException', 'NullPointerException', 'ClassCastException',
              'NegativeArraySizeException', 'IllegalStateException', 'IllegalArgumentException', 'NumberFormatException',
              'UnsupportedOperationException', 'ArrayStoreException', 'RuntimeException', 'Mine', 'Other']
# JBMC may raise the wrong one of these if two things can fail at once, which only matters if a program tells them apart.
ALIKE = ['ArithmeticException', 'ArrayIndexOutOfBoundsException', 'IndexOutOfBoundsException', 'NullPointerException', 'ClassCastException']
LITERALS = {
    'int': ['0', '1', '-1', '2', '3', '7', '31', '32', '33', '100', '-128', '255', '65535', '65536', '7654321', 'Integer.MAX_VALUE', 'Integer.MIN_VALUE', '0x55555555'],
    'long': ['0L', '1L', '-1L', '5L', '63L', '64L', '4294967296L', '-2147483649L', 'Long.MAX_VALUE', 'Long.MIN_VALUE', '1L << 40'],
    'short': ['(short) 0', '(short) -1', '(short) 32767', '(short) -32768', '(short) 300'],
    'byte': ['(byte) 0', '(byte) -1', '(byte) 127', '(byte) -128', '(byte) 5'],
    'char': ["'a'", '(char) 0', '(char) 65535', "'x'"],
    'boolean': ['true', 'false'],
    'double': ['0.0', '-0.0', '1.0', '0.1', '-2.5', '1e16', '1e300', '4.9e-324', 'Double.MAX_VALUE', 'Double.NaN', 'Double.POSITIVE_INFINITY', '1e-310', '3.0'],
    'float': ['0f', '-0f', '1f', '0.1f', '-2.5f', '16777216f', 'Float.MAX_VALUE', '1.4e-45f', 'Float.NaN', 'Float.NEGATIVE_INFINITY', '1e-40f'],
}


class Program:
    def __init__(self, r):
        self.r, self.n, self.inside = r, 0, True
        self.wild = WILD or (r.choice(KINDS) if r.random() < .3 else '')
        # JBMC gets these wrong too, but `Places.java` writes them in another way first.
        self.free = self.wild in ('order', 'shift', 'float') or r.random() < .6
        self.tells = self.wild == 'race' or r.random() < .3
        self.variables = {t: [f'{t[0]}{t[-1]}0'] for t in LITERALS}
        self.objects = ['one', 'two', 'three']
        self.assigned = {t: list(v) for t, v in self.variables.items()}

    def pick(self, *xs): return self.r.choice(xs)
    def exceptions(self): return [e for e in EXCEPTIONS if self.tells or e not in ALIKE]
    def specific(self, e): return e if self.tells else 'RuntimeException'
    def chance(self, p): return self.r.random() < p
    def name(self):
        self.n += 1
        return f'z{self.n}'

    def index(self, d):
        i = self.expr('int', d)
        return i if self.chance(.15) else f'({i}) & 3'

    def object(self, d):
        if not self.free: return self.pick(*self.objects, *(['one.link', 'two.link'] if self.inside else []))
        return self.pick(*self.objects, *self.objects, 'new B()', 'new C()', 'pick(%d)' % self.r.randint(-1, 1), *(['one.link', 'two.self()'] if self.inside else []))

    def leaf(self, t):
        o = self.object(0)
        more = {'int': [f'{o}.v', 'S.count', 'S.TABLE[2]', 'ints.length', 'K', 'C.count', 'I.Z', 'G.MAX', 'G.plain', *(['this_v()', 'three_v(hue)'] if self.free else []), 'SHARED.n', 'hue.weight', 'hue.ordinal()', 'Hue.values().length', *(['a', 'b', 'a', 'b', 'point.x()'] if self.inside else [])], 'long': ['S.big', f'{o}.w', *(['point.y()'] if self.inside else [])],
                'byte': [f'bytes[1]'], 'char': ['chars[0]'], 'short': ['shorts[2]'], 'boolean': ['S.flag', 'flags[1]', *(['one == two', 'two.link == null'] if self.inside else [])],
                'double': ['S.RATE', 'doubles[1]'], 'float': ['floats[1]', 'S.half']}[t]
        return self.pick(*LITERALS[t], *self.variables[t] * 3, *more)

    def call(self, t, d):
        e, o = self.expr, self.object(d)
        if t not in ('int', 'long') or self.chance(.2): return f'{t}Of({e(t, d - 1)}, {e("int", d - 1)})'
        if t == 'long' and self.chance(.2): return f'new Point({e("int", d - 1)}, {e("long", d - 1)}).y()'
        if self.wild == 'length' and self.chance(.3): return f'aloneLength({self.pick("null", "ints")})'
        empty = lambda x: self.pick('null', x, x, x)
        i = self.pick('-1', '4', '0', e('int', 0))
        a, b = e('int', 0), self.pick('0', e('int', 0))
        if self.chance(.25): return f'{o}.{self.pick("f", "g", "h", "same", "above")}({e("int", d - 1)})'
        return self.pick(
            f'(({self.pick("B", "C", "I")}) {o}).f({e("int", d - 1)})',
            f'hueOf({e("int", d - 1)}).{self.pick("ordinal()", "weight", "twice()")}', 'hue.next().weight', 'three_v(hue)', 'this_v()',
            f'total({self.pick("ints", "none", "ints", "ints")}.clone())', f'total(java.util.Arrays.copyOf(ints, {e("int", d - 1)} & 7))', f'aloneCopy({self.pick("null", "ints", "ints")}, {self.pick("2", "6")})', f'aloneCopy(ints, {i} & -5)', 'copied()',
            f'new Money({e("int", d - 1)}).compareTo(new Money({e("int", d - 1)}))', f'most(new Money({e("int", d - 1)}), {self.pick("new Money(4)", "null")})', f'apply({self.pick("new Twice()", "new More(3)", "null")}, {e("int", d - 1)})',
            f'new Heir().z({e("int", d - 1)})', f'over({self.pick("new Heir()", "new Mid()", "new Low()", "new Up()")}, {e("int", 0)})', f'aloneLate({a}, {b})',
            f'depth({e("int", d - 1)} & 7)',
            f'generic(new Holder({e("int", d - 1)}))',
            f'new Point({e("int", d - 1)}, {e("long", d - 1)}).{self.pick("sum()", "x()")}',
            f'Up.still({e("int", d - 1)})', f'new Mid().z({e("int", d - 1)})', f'{self.pick("A.shared", "C.own")}({e("int", d - 1)})',
            f'aloneLoad({empty("ints")}, {i})', f'aloneStore({empty("longs")}, {i})', f'aloneField({empty("one") if self.inside else "spare"})', f'alonePut({empty("two") if self.inside else "spare"})',
            f'aloneDivide({a}, {b})', f'aloneRest({a}, {b})', f'aloneCast({o})', f'aloneNew({self.pick("-1", "3", "a | -2" if self.inside else "-7")})', f'aloneCall({o})', f'aloneRaise({empty("new Mine()")})')

    def expr(self, t, d):
        """An expression of the type `t`, in brackets where it needs them."""
        e, r = self.expr, self.r
        if d <= 0 or self.chance(.2): return f'({self.leaf(t)})'
        c = r.randrange(14)
        if c == 0 and self.free and t != 'boolean' and self.chance(.4):
            sides = [e(t, d - 1), f'({self.pick(*self.variables[t])} {self.pick("+=", "-=", "*=", "=")} ({t}) {e(t, d - 1)})']
            r.shuffle(sides)
            return f'({e("boolean", d - 1)} ? {sides[0]} : {sides[1]})'
        if c == 0: return f'({e("boolean", d - 1)} ? {e(t, d - 1)} : {e(t, d - 1)})'
        if c == 1: return f'{t}s[{self.index(d - 1)}]'
        if c == 2 and self.free: return self.call(t, d)
        if c == 3 and t != 'boolean':
            u = self.pick(*WHOLE, *(FLOAT if t in FLOAT or self.free and self.chance(.3) else []))
            return f'(({t}) {e(u, d - 1)})'
        if c == 4 and self.chance(.6):
            cases = r.sample(range(-3, 9), 3) if self.chance(.6) else self.pick([2147483647, 2147483645, 2147483646], r.sample([-2147483648, 7654321, 5, 1000, 2147483647], 3))
            arms = ' '.join(f'case {k} -> {e(t, d - 1)};' for k in cases[1:])
            y = self.name()
            first = f'{t} {y} = {e(t, d - 1)}; yield {y};' if self.free else f'yield {e(t, d - 1)};'
            return f'(switch ({e("int", d - 1)}) {{ case {cases[0]} -> {{ {first} }} {arms} default -> {e(t, d - 1)}; }})'
        if c == 5 and self.free and self.chance(.5): return f'({self.variables[t][0]} {self.pick("=", *(["+=", "*="] if t != "boolean" else ["&=", "^="]))} ({t}) {e(t, d - 1)})'
        if t == 'boolean':
            u = self.pick('int', 'int', 'long', 'char', 'byte', 'double', 'float')
            return self.pick(
                lambda: f'({e(u, d - 1)} {self.pick("<", "<=", ">", ">=", "==", "!=")} {e(u, d - 1)})',
                lambda: f'({e(u, d - 1)} {self.pick("<", "<=", ">", ">=", "==", "!=")} {e(u, d - 1)})',
                lambda: f'({e("boolean", d - 1)} {self.pick("&&", "||", "&", "|", "^")} {e("boolean", d - 1)})',
                lambda: f'(!{e("boolean", d - 1)})',
                lambda: f'({self.object(d)} instanceof {self.pick("B", "C", "I", "A")})',
                lambda: f'Double.{self.pick("isNaN", "isInfinite")}({e("double", d - 1)})',
                lambda: f'({self.object(d)} {self.pick("==", "!=")} {self.object(d)})')()
        if t in FLOAT:
            ops = ['+', '-', '*', '/'] + (['%'] if self.wild == 'float' and self.chance(.5) else [])
            return self.pick(
                lambda: f'(({t}) ({e(t, d - 1)} {self.pick(*ops)} {e(self.pick(t, t, "int"), d - 1)}))',
                lambda: f'(({t}) ({e(t, d - 1)} {self.pick(*ops)} {e(t, d - 1)}))',
                lambda: f'(-{e(t, d - 1)})',
                lambda: f'Math.{self.pick("max", "min")}({e(t, d - 1)}, {e(t, d - 1)})',
                lambda: f'Math.{self.pick("abs", "signum")}({e(t, d - 1)})')()
        if t != 'int' and t != 'long': return f'(({t}) {e("int", d - 1)})'
        wide = t == 'long'
        by = lambda: e(self.pick('int', 'int', 'long'), d - 1)
        distance = lambda: by() if self.free and self.chance(.5) else self.pick('3', '31', f'({e("int", d - 1)} & {63 if wide else 31})')
        box = 'Long' if wide else 'Integer'
        return self.pick(
            lambda: f'({e(t, d - 1)} {self.pick("+", "-", "*", "&", "|", "^")} {e(t, d - 1)})',
            lambda: f'({e(t, d - 1)} {self.pick("+", "-", "*", "&", "|", "^")} {e(t, d - 1)})',
            lambda: f'({e(t, d - 1)} {self.pick("/", "%")} {e(t, d - 1)})',
            lambda: f'({e(t, d - 1)} << {by()})',
            lambda: f'({e(t, d - 1)} {self.pick(">>", ">>>")} {distance()})',
            lambda: f'({self.pick("-", "~", "+")}{e(t, d - 1)})',
            lambda: f'Math.{self.pick("max", "min")}({e(t, d - 1)}, {e(t, d - 1)})',
            lambda: f'Math.abs({e(t, d - 1)})',
            lambda: f'Math.{self.pick("addExact", "subtractExact", "floorDiv", "floorMod")}({e(t, d - 1)}, {e(t, d - 1)})',
            lambda: f'Math.{self.pick("negateExact", "incrementExact", "decrementExact")}({e(t, d - 1)})',
            lambda: f'Math.round({e("double" if wide else "float", d - 1)})',
            lambda: f'(({t}) {e(self.pick("double", "float"), d - 1)})',
            lambda: self.pick(f'Math.toIntExact({e("long", d - 1)})', f'Math.multiplyExact({e(t, d - 1)}, {self.pick("3", "65536", "-1", self.leaf("int"))})') if not wide else f'(({t}) {e("double", d - 1)})',
            lambda: f'{box}.{self.pick("max", "min", "sum")}({e(t, d - 1)}, {e(t, d - 1)})',
            lambda: f'{box}.compare({e(t, d - 1)}, {e(t, d - 1)})',
            lambda: f'{box}.{self.pick("signum", "bitCount", "numberOfLeadingZeros", "numberOfTrailingZeros", "highestOneBit", "lowestOneBit")}({e(t, d - 1)})',
            lambda: f'Integer.toUnsignedLong({e("int", d - 1)})' if wide else f'({self.variables["int"][0]}{self.pick("++", "--")})' if self.free else e(t, d - 1),
            lambda: f'(switch (hue) {{ case RED -> {e(t, d - 1)}; case BLUE -> {e(t, d - 1)}; {self.pick("default", "case GREEN")} -> {e(t, d - 1)}; }})',
        )()

    def assign(self, d):
        t = self.pick(*LITERALS, 'int', 'long')
        x = self.expr(t, d)
        o = self.object(0)
        places = [self.assigned[t][-1], self.variables[t][0], f'{t}s[{self.index(1)}]']
        if t == 'int': places += [f'{o}.v', 'S.count', 'C.count', f'S.TABLE[{self.index(0)}]']
        if t == 'long': places += ['S.big', f'{o}.w']
        if t == 'boolean': return f'{self.pick(*places, "S.flag")} = {x};'
        op = self.pick('=', '=', '=', '+=', '-=', '*=')
        if t in ('int', 'long') and self.chance(.2): op = self.pick('&=', '|=', '^=', '<<=', '/=', '%=')
        if self.chance(.15): return self.pick(*places) + self.pick('++;', '--;')
        return f'{self.pick(*places)} {op} {x};'

    def block(self, d, k=2):
        saved = {t: list(v) for t, v in self.variables.items()}, {t: list(v) for t, v in self.assigned.items()}
        out = ' '.join(self.statement(d) for _ in range(self.r.randint(1, k)))
        self.variables, self.assigned = saved
        return out

    def statement(self, d):
        r = self.r
        c = r.randrange(21) if d > 0 else r.randrange(6)
        if c > 18: c = 3
        if c < 3: return self.assign(2)
        if c == 3:
            t, n = self.pick(*LITERALS, *['int', 'long'] * 6), self.name()
            x = self.call(t, 2) if self.chance(.75) else self.expr(t, 2)
            if t in ('int', 'long') and self.chance(.3): x = f'({self.pick(*self.variables[t])} {self.pick("+", "-", "*", "^")} {self.call(t, 1)})'
            s = f'{t} {n} = {x};'
            self.variables[t].append(n)
            self.assigned[t].append(n)
            return s
        if c == 4: return self.pick(f'{self.pick(*self.objects)} = {self.object(0)};', f'{self.object(0)}.link = {self.object(0)};', f'{self.object(0)}.f({self.expr("int", 1)});', f'touch({self.expr("int", 1)});', f'hue = {self.pick("Hue.RED", "Hue.GREEN", "Hue.BLUE", "hue.next()", "null" if self.chance(.2) else "Hue.BLUE")};')
        if c == 5:
            # Values that are thrown away.
            if self.wild == 'dropped': return self.pick(f'switch ({self.leaf("int")} / {self.pick("0", self.leaf("int"))}) {{}}', f'switch (ints[{self.leaf("int")}]) {{ default: }}', f'switch ({self.object(0)}.link.v) {{}}', f'{{ int q = {self.object(0)}.link.fixed(); }}')
            return self.pick(f'if ({self.expr("boolean", 2)}) {{}}', f'{{ int unused = {self.expr("int", 2)}; }}', f'ints[{self.index(1)}]++;')
        if c in (6, 7): return f'if ({self.expr("boolean", 2)}) {{ {self.block(d - 1)} }}' + (f' else {{ {self.block(d - 1)} }}' if self.chance(.6) else '')
        if c in (8, 9):
            n = self.name()
            head = self.pick(f'for (int {n} = 0; {n} < {r.randint(1, 3)}; {n}++)', f'for (int {n} = {r.randint(1, 3)}; {n} > 0; {n} -= 1)', f'for (int {n} : new int[] {{{self.expr("int", 0)}, 5}})')
            self.variables['int'].append(n)
            out = self.pick('', f'if ({self.expr("boolean", 1)}) {self.pick("break", "continue")};')
            s = f'{head} {{ {self.block(d - 1)} {out} {self.assign(1)} }}'
            self.variables['int'].remove(n)
            return s
        if c == 10:
            n = self.name()
            return self.pick(f'int {n} = 0; do {{ {self.block(d - 1)} }} while (++{n} < {r.randint(1, 3)});',
                             f'int {n} = 3; while (true) {{ if (--{n} < 1) break; {self.block(d - 1)} }}',
                             f'l{n}: for (int {n} = 0; {n} < 3; {n}++) for (int m{n} = 0; m{n} < 2; m{n}++) {{ if (m{n} == 1) {self.pick("break", "continue")} l{n}; {self.block(0)} }}')
        if c in (11, 12, 13):
            types = r.sample(self.exceptions()[:-1], 2)
            wider = {'RuntimeException': 0, 'IndexOutOfBoundsException': 1, 'IllegalArgumentException': 1}
            types.sort(key=lambda t: -wider.get(t, 2))
            s = f'try {{ {self.block(d - 1, 3)} {self.pick("", "", "raise(%s);" % self.expr("int", 1), "if (%s) return %s;" % (self.expr("boolean", 1), self.expr("long", 1)))} }}'
            handler = lambda t: f' catch ({t} x{self.name()}) {{ {self.block(d - 1)} }}'
            if self.chance(.2): return s + f' catch ({" | ".join(["ArithmeticException", "NullPointerException"] if self.tells else ["IllegalStateException", "NegativeArraySizeException"])} x{self.name()}) {{ {self.block(d - 1)} }}'
            return s + ''.join(map(handler, types[:r.randint(1, 2)])) + (f' finally {{ {self.block(0, 1)} }}' if self.chance(.3) else '')
        if c == 14:
            cases = sorted(r.sample(range(0, 6), 3)) if self.chance(.6) else [-1000, 5, 7654321]
            arms = ' '.join(f'case {k}: {{ {self.block(d - 1, 1)} }} {self.pick("break;", "")}' for k in cases)
            return f'switch ({self.expr("int", 2)}) {{ {arms} {self.pick("", "default: { %s }" % self.block(d - 1, 1))} }}'
        if c == 15: return f'if ({self.expr("boolean", 1)}) throw new {self.pick("IllegalStateException", "Mine", "ArithmeticException", "IllegalArgumentException", "Other")}({self.pick("", chr(34) + "why" + chr(34))});'
        if c == 17: return f'if ({self.expr("boolean", 1)}) throw new {self.pick("IllegalArgumentException", "Mine", "IllegalStateException", "Other")}("bad " + {self.expr(self.pick(*LITERALS), 1)}{self.pick("", ' + " or " + ' + self.expr("int", 1))});'
        if c == 16: return f'if ({self.expr("boolean", 1)}) return {self.expr("long", 1)};'
        return f'raise({self.expr("int", 1)});'

    def source(self, name):
        r = self.r
        e = lambda t, d=1: self.expr(t, d)
        body = ' '.join(self.statement(2) for _ in range(r.randint(2, 4)))
        self.body, self.kind = body, self.wild
        # Methods don't see the variables of `run`.
        self.variables = {t: [f'{t}s[0]'] for t in LITERALS}
        self.variables['int'] = ['x']
        self.assigned = self.variables
        self.objects, self.inside = ['spare'], False
        tame, self.wild = self.wild, self.wild if self.chance(.5) else ''
        f = [f'S.count += x; return {e("int")};', f'return x * 3 + v;', 'v = x; return v - 1;', f'if (x > 5) throw new Mine(); return x;']
        of = '\n'.join(f'  static {t} {t}Of({t} y, int x) {{ {self.pick("", "S.count++;", f"{t}s[x & 3] = y;")} {self.pick("", "if (x == 3) raise(2);")} return y; }}' for t in LITERALS)
        arrays = '\n'.join(f'  static {t}[] {t}s = new {t}[4];' for t in LITERALS)
        fill = ' '.join(f'{t}s[{k}] = {self.pick(*LITERALS[t])};' for t in LITERALS for k in range(3))
        locals_ = ' '.join(f'{t} {t[0]}{t[-1]}0 = {self.pick(*LITERALS[t])};' for t in LITERALS)
        hidden = 'private int same' if tame == 'private' else 'int same'
        if tame: body = BAITS[tame] + ' ' + ('' if WILD else body)
        starts = self.pick('static { P.log = P.log * 10 + 1; }', 'static { count = P.log; }') if tame == 'static' else ''
        return f'''final class {name} {{
  static double D; static float F; static int log = 1;
  static final int K = {r.randint(-5, 5)};
{arrays}
  static class S {{ static int count = {r.randint(-3, 9)}; static final int[] TABLE = {{3, 1, 4, 1}}; static long big = 1L << 33; static boolean flag = true; static final double RATE = 0.1; static float half = 0.5f; static int same(int x) {{ return x; }} {starts.replace("P.", name + ".")} }}
  interface I {{ int Z = 11; int f(int x); default int h(int x) {{ return f(x) + 1; }} default int above(int x) {{ return x ^ 21; }} }}
  interface J extends I {{ default int above(int x) {{ return x ^ 42; }} }}
  static abstract class A implements I {{
    int v = {r.randint(-4, 4)}; long w; A link; static int count = 3;
    A() {{ w = v + 2L; init(); }}
    void init() {{ v++; }}
    A self() {{ return this; }}
    int g(int x) {{ return f(x) * 2 + same(x); }}
    public int h(int x) {{ return I.super.h(x) + 2; }}
    {hidden}(int x) {{ return 5; }}
    static int fixed() {{ return 17; }}
    static int shared(int x) {{ return x - 1; }}
  }}
  static class B extends A {{ int u = 6; public int f(int x) {{ {self.pick(*f)} }} B self() {{ return this; }} {self.pick("", "public int h(int x) { return I.super.h(x) - 9; }").replace("I.super", "super")} }}
  static class C extends B implements J {{ int v = 40; C() {{ super(); v += u; }} public int f(int x) {{ {self.pick("return super.f(x) + super.v;", *f)} }} void init() {{ w = 9; }} int same(int x) {{ return 6; }} static int own(int x) {{ return x + count; }} }}
  static class Up {{ int z(int x) {{ log++; if (x == 3) raise(4); return x + 2; }} static int still(int x) {{ log += 2; return x; }} }}
  static class Mid extends Up {{ }}
  static class Heir extends Mid {{ }}
  static int over(Up u, int x) {{ return u.z(x); }}
  static class G {{ static final int[][] GRID = {{{{1, 2}}, {{3, 4}}}}; static final Runnable NOTHING = () -> {{ }}; static final int MAX = Math.max(3, K) * 2 + 1; static int plain = MAX - {r.randint(0, 5)}; static final Hue[] HUES = {{null, null}}; }}
  record Money(int cents) implements Comparable<Money> {{ public int compareTo(Money o) {{ return Integer.compare(cents, o.cents); }} }}
  static <T extends Comparable<T>> int most(T a, T b) {{ return a.compareTo(b) > 0 ? 1 : 2; }}
  static final class Twice implements java.util.function.IntUnaryOperator {{ public int applyAsInt(int x) {{ return x * 2; }} }}
  static final class More implements java.util.function.IntUnaryOperator, java.io.Serializable {{ final int by; More(int by) {{ this.by = by; }} public int applyAsInt(int x) {{ S.count++; return x + by; }} }}
  static int apply(java.util.function.IntUnaryOperator f, int x) {{ return f.applyAsInt(x); }}
  static final int[] none = null;
  static int total(int[] p) {{ int n = p.length; for (int k = 0; k < p.length; k++) n = n * 7 + p[k]; if (n > 0) p[0] = 77; return n; }}
  static int copied() {{ long[] q = longs.clone(); q[1]++; char[] z = java.util.Arrays.copyOf(chars, 6); boolean[] y = java.util.Arrays.copyOf(booleans, 1); double[] d = doubles.clone(); return (q == longs ? 1 : 0) + (int) (q[1] - longs[1]) + z[1] + z[5] + (y[0] ? 5 : 0) + y.length + (d[1] == doubles[1] ? 9 : 0); }}
  static int aloneCopy(int[] p, int k) {{ int n = 0; try {{ int[] q = java.util.Arrays.copyOf(p, k); n = q.length + 5; }} catch (NegativeArraySizeException e) {{ n = 2; }} catch ({self.specific('NullPointerException')} e) {{ n = 3; }} return n; }}
  static int aloneLate(int a, int b) {{ try {{ return a % b; }} catch ({self.specific('ArithmeticException')} e) {{ return -8; }} finally {{ S.count++; }} }}
  static class Low extends Mid {{ int z(int x) {{ return super.z(x) * 2; }} }}
  static final class Mine extends IllegalStateException {{ int extra = 3; Mine() {{}} Mine(String m) {{ super(m); }} }}
  static final class Other extends RuntimeException {{ Other() {{ this("other"); }} Other(String m) {{ super(m); }} }}
  record Point(int x, long y) {{ Point {{ if (x < 0) x = -x; }} int sum() {{ return x + (int) y; }} }}
  interface Has<T> {{ T get(T other); }}
  static final class Holder implements Has<Holder> {{ final int n; Holder(int n) {{ this.n = n; }} public Holder get(Holder o) {{ return o.n > n ? o : this; }} }}
  static <T extends Has<T>> int generic(T t) {{ return ((Holder) t.get(t)).n; }}
  enum Hue {{ RED, GREEN({r.randint(-9, 9)}), BLUE {{ int twice() {{ return 9; }} }}; final int weight; Hue() {{ this(1); }} Hue(int w) {{ weight = w; }} int twice() {{ return weight * 2; }} Hue next() {{ return this == RED ? GREEN : this == GREEN ? BLUE : RED; }} }}
  static Hue hue;
  static Hue hueOf(int x) {{ for (Hue h : Hue.values()) if (h.ordinal() == (x & 3)) return h; return {self.pick("null", "Hue.RED")}; }}
  static int three_v(Hue h) {{ switch (h) {{ case RED: return 3; case BLUE: h = Hue.RED; default: return h.weight; }} }}
  static final Holder SHARED = new Holder(8);
  static A spare = null;
  static A pick(int x) {{ return x == 0 ? null : x > 0 ? new C() : new B(); }}
  static int countUp() {{ S.count += 3; return 1; }}
  static int late(int a, int b) {{ try {{ return a / b; }} catch ({self.specific('ArithmeticException')} e) {{ return -7; }} }}
  static int this_v() {{ return S.count + 1; }}
  static int depth(int x) {{ return x <= 0 ? {e("int")} : 1 + depth(x - 1); }}
  static void touch(int x) {{ {self.assign(1)} }}
  static void raise(int x) {{ switch (x) {{ case 0: throw new Mine(); case 1: throw new IllegalArgumentException("one"); case 2: throw new ArithmeticException(); case 3: throw new Other(); case 4: throw new UnsupportedOperationException(); default: }} }}
{of}
  static int aloneLoad(int[] p, int i) {{ int n = 0; try {{ int q = p[i]; n = 1; }} catch (RuntimeException e) {{ n = 2; }} return n; }}
  static int aloneStore(long[] p, int i) {{ int n = 0; try {{ p[i] = 9; n = 1; }} catch (RuntimeException e) {{ n = 2; }} return n; }}
  static int aloneField(A p) {{ int n = 0; try {{ int q = p.v; n = 1; }} catch ({self.specific('NullPointerException')} e) {{ n = 2; }} return n; }}
  static int alonePut(A p) {{ int n = 0; try {{ p.v = 3; n = 1; }} catch ({self.specific('NullPointerException')} e) {{ n = 2; }} return n; }}
  static int aloneDivide(int a, int b) {{ int n = 0; try {{ int q = a / b; n = 1; }} catch ({self.specific('ArithmeticException')} e) {{ n = 2; }} return n; }}
  static int aloneRest(long a, long b) {{ int n = 0; try {{ long q = a % b; n = 1; }} catch ({self.specific('ArithmeticException')} e) {{ n = 2; }} return n; }}
  static int aloneCast(A p) {{ int n = 0; try {{ C q = (C) p; n = 1; }} catch ({self.specific('ClassCastException')} e) {{ n = 2; }} return n; }}
  static int aloneNew(int k) {{ int n = 0; try {{ char[] q = new char[k]; n = 1; }} catch (NegativeArraySizeException e) {{ n = 2; }} return n; }}
  static int aloneCall(A p) {{ int n = 0; try {{ p.init(); n = 1; }} catch ({self.specific('NullPointerException')} e) {{ n = 2; }} return n; }}
  static int aloneRaise(RuntimeException p) {{ int n = 0; try {{ throw p; }} catch ({'NullPointerException' if self.tells else 'Other'} e) {{ n = 2; }} catch (IllegalStateException e) {{ n = 3; }} return n; }}
  static int aloneLength(int[] p) {{ int n = 0; try {{ int q = p.length; n = 1; }} catch ({self.specific('NullPointerException')} e) {{ n = 2; }} return n; }}
  static int code(RuntimeException e) {{ {" ".join(f"if (e instanceof {t}) return {k + 1};" for k, t in sorted(((k, t) for k, t in enumerate(EXCEPTIONS) if t in self.exceptions()), key=lambda t: {"RuntimeException": 9, "IndexOutOfBoundsException": 5, "IllegalArgumentException": 5, "IllegalStateException": 5}.get(t[1], 1)))} return 99; }}
  static long run(int a, int b) {{
    {fill}
    {locals_}
    A one = new B(), two = new C(), three = {self.pick("null", "one", "two", "new B()")}; hue = Hue.GREEN; one.link = {self.pick("two", "null", "one")}; spare = two;
    Point point = new Point(a, b);
    if (a != 123456) {{
      {body}
    }}
    D = de0 + doubles[1]; F = ft0 - floats[2];
    long r = a + it0 * 31L + lg0 * 7 + st0 + be0 * 3 + cr0 + (bn0 ? 1 : 0) + S.count * 5L + S.big + (S.flag ? 2 : 0) + A.count + log;
    for (int k = 0; k < 4; k++) r = r * 13 + ints[k] + longs[k] * 3 + shorts[k] + bytes[k] + chars[k] + (booleans[k] ? 1 : 0) + S.TABLE[k];
    if (one != null) r = r * 3 + one.v + one.w;
    if (two != null) r = r * 3 + two.v + two.w;
    return r;
  }}
}}
'''.replace('flags[', 'booleans[')


RUN = '''import java.net.*; import java.nio.file.*; import java.lang.reflect.*;
class Run { public static void main(String[] a) throws Exception {
  URL here = Path.of(a[0]).toUri().toURL();
  for (int i = 1; i < a.length; i += 3) try (URLClassLoader l = new URLClassLoader(new URL[] {here}, ClassLoader.getPlatformClassLoader())) {
    Class<?> c = Class.forName(a[i], false, l); Method m = c.getDeclaredMethod("run", int.class, int.class); m.setAccessible(true);
    try { Object r = m.invoke(null, Integer.parseInt(a[i + 1]), Integer.parseInt(a[i + 2])); Field d = c.getDeclaredField("D"), f = c.getDeclaredField("F"); d.setAccessible(true); f.setAccessible(true);
      System.out.println(r + " " + Double.toHexString(d.getDouble(null)) + " " + Float.toHexString(f.getFloat(null)));
    } catch (InvocationTargetException e) {
      if (!(e.getCause() instanceof RuntimeException)) { System.out.println("skip"); continue; }
      Method k = c.getDeclaredMethod("code", RuntimeException.class); k.setAccessible(true); System.out.println("t " + k.invoke(null, e.getCause())); }
  } } }
'''


def same(name, hexed, suffix):
    if hexed == 'NaN': return f'{name} != {name}'
    if 'Infinity' in hexed: return f'{name} == {hexed.replace("Infinity", "1.0" + suffix + " / 0")}'
    return f'{name} == {hexed}{suffix}' + (f' && 1 / {name} {"<" if hexed[0] == "-" else ">"} 0' if float.fromhex(hexed) == 0 else '')


def java(*args, **k): return subprocess.run(args, capture_output=True, text=True, **k)


def complete():
    made = []
    for seed in range(1200):
        p = Program(random.Random(seed))
        p.source('P')
        if not p.kind: made.append(p.body)
    lost = [k for k in MAKES if not re.search(k, '\n'.join(made))]
    if lost and not WILD: sys.exit(f'the programs have no {lost} any more, so this would test less than it says')


def one(seed, d):
    r = random.Random(seed)
    d = pathlib.Path(d)
    names = [f'P{i}' for i in range(PROGRAMS)]
    for n in names: (d / f'{n}.java').write_text(Program(random.Random(r.random())).source(n))
    (d / 'run').mkdir()
    (d / 'run/Run.java').write_text(RUN)
    for _ in range(30):
        p = java('javac', '-J-Xmx512m', '--release', '17', '-nowarn', '-d', str(d / 'run'), str(d / 'run/Run.java'), *(str(d / f'{n}.java') for n in names))
        if p.returncode == 0: break
        for n in set(re.findall(r'(P\d+)\.java:\d+: error', p.stderr)):
            if os.environ.get('SHOW'): print(re.search(n + r'.java:\d+: error.*', p.stderr)[0])
            (d / f'{n}.java').write_text(Program(random.Random(r.random())).source(n))
    else: return [('no program', p.stderr[:600])]
    points = {n: [(r.randint(-9, 9), r.choice([r.randint(-9, 9), 0, 2147483647, -2147483648, 7654321])) for _ in range(POINTS)] for n in names}
    out = java('java', '-Xmx512m', '-XX:TieredStopAtLevel=1', '-cp', str(d / 'run'), 'Run', str(d / 'run'), *(str(x) for n in names for p in points[n] for x in (n, *p)), timeout=60).stdout.splitlines()
    text = 'import static holdsup.Holdsup.*;\nimport holdsup.*;\nclass FzProof {\n'
    for i, n in enumerate(names):
        rules = select = ''
        for k, (a, b) in enumerate(points[n]):
            o = out[i * POINTS + k].split()
            if o[0] == 'skip': continue
            x = r.randint(1, 33333332)
            want = f't == {o[1]}' if o[0] == 't' else f't == 0 && r == {o[0]}L && {same("dd", o[1], "")} && {same("ff", o[2], "f")}'
            # The number in the code is not the input, so only JBMC can find it.
            select += f'if (x * 3 + 1 == {x * 3 + 1}) {{ a = {a}; b = {b}; at = {k}; }} '
            rules += f'    ensures("eq{k}", at != {k} || {want});\n    ensures("ne{k}", at != {k} || !({want}));\n'
        text += f'''  @Contract(unroll = 9, seconds = 40) static void f{i}(@Range(min = 0, max = 33333333) int x) {{
    int a = 123456, b = 0, at = 9, t = 0; long r = 0;
    {select}
    try {{ r = {n}.run(a, b); }} catch (RuntimeException e) {{ t = {n}.code(e); }}
    double dd = {n}.D; float ff = {n}.F;
{rules}  }}
'''
    (d / 'FzProof.java').write_text(text + '}\n')
    p = java(BIN, 'check', '--json', '--inputs', '5', cwd=d)
    try: j = json.loads(p.stdout)
    except ValueError: return [('crash', p.stdout[-300:] + p.stderr[-300:])]
    if j['errors']: return [('error', str(j['errors']))]
    results = []
    for i in range(PROGRAMS):
        v = {x['rule']: x for x in j['results'] if f'#f{i}/' in x['id']}
        why = ' | '.join(sorted({x.get('reason') or '' for x in v.values()} - {''}))
        wrong = [f'{k} {x["verdict"]}' for k, x in v.items() if (k.startswith('eq') or k == 'never fails') and x['verdict'] in ('BROKEN', 'VACUOUS') or re.fullmatch(r'ne\d', k) and x['verdict'] in ('PROVEN', 'BOUNDED', 'VACUOUS')]
        if wrong: results.append(('WRONG', f'P{i} {wrong} {why}'))
        elif any(x.get('tool_bug') for x in v.values()): results.append(('MISREAD', f'P{i} {why}'))
        elif all(x['verdict'] in ('PROVEN', 'BROKEN', 'BOUNDED') for x in v.values()): results.append(('agrees', ''))
        else: results.append(('refused', why + ' at ' + ' '.join(sorted({f'{x["location"]["file"]}:{x["location"]["line"]}' for x in v.values()}))))
    return results


if __name__ == '__main__':
    keep = pathlib.Path(sys.argv[sys.argv.index('--keep') + 1]) if '--keep' in sys.argv else None
    complete()
    count, reasons = collections.Counter(), collections.Counter()
    for seed in range(int(sys.argv[1]), int(sys.argv[2])):
        with tempfile.TemporaryDirectory(prefix='holdsup-fuzz-') as d:
            if keep:
                d = str(keep / str(seed))
                os.makedirs(d)
            for kind, why in one(seed, d):
                count[kind] += 1
                if kind == 'refused':
                    reasons[re.sub(r'`[^`]*`', '`..`', why)[:150]] += 1
                    if keep: print(seed, 'refused', why)
                elif kind != 'agrees': print(seed, kind, why[:500], flush=True)
    for why, n in reasons.most_common(12): print(f'{n:5} refused: {why}')
    print(dict(count))
    if not WILD and count['agrees'] * 5 < sum(count.values()) >= 50: sys.exit('most programs are refused, so this tests less than it says')
    sys.exit(any(count[k] for k in ('WRONG', 'MISREAD', 'error', 'crash', 'no program')))
