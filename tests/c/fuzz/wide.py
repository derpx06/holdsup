"""Random programs with everything that crates/backends/src/look.rs lets through: each kind of type, operator, conversion, literal
and statement in the lists there has to come up here, so that a wrong entry shows."""
import re

INTS = ['int8_t', 'uint8_t', 'short', 'uint16_t', 'int', 'unsigned', 'long', 'uint64_t', 'char', 'long long', 'signed char', 'size_t']
SPELLED = ['0', '1', '7u', '0x1F', '017', '5LL', '9UL', '0xFFFFFFFFu', '255', '65536', '2147483647', '4294967295u', "'a'", r"'\n'", r"'\0'", r"'\x7f'", r"'\xff'", r"'\''"]
REALS = ['0.5', '1.5f', '.25', '1e-3', '2.5e3', '3.0', '0.1', '0.1f', '1e10', '-0.0']
TEXTS = [r'"ab"', r'"abc"', r'"\x41\n"', r'"b\0c"', r'"x" "yz"', '""']


class Program:
    def __init__(self, R, cpp, new=False):
        self.R, self.cpp, self.new, self.depth = R, cpp, new, 0  # new is C23
        self.ints = ['a', 'b', 'r', 'k']  # what an integer expression can use
        self.inside = True  # the variables of f are there

    def one(self, xs):
        return self.R.choice(xs)

    def cast(self, t, e):
        if self.cpp and self.R.random() < .5:
            return f'static_cast<{t}>({e})'
        return f'({t})({e})'

    def i(self, d):
        """An integer of some type."""
        R, one = self.R, self.one
        if d <= 0 or R.random() < .12:
            here = ['s.in.a', 's.in.b', 's.xs[1]', 'p->a', 'p->b', 'xs[2]', 'grid[1][2]', 'q[1]', 'u.i', 'u.bytes[1]', 'heap[1]', 'flag'] if self.inside else []
            return one(self.ints + here + ['gs', 'TABLE[2]'] + [one(SPELLED)] * 3)
        i, u, b, f = lambda: self.i(d - 1), lambda: f'(uint32_t)({self.i(d - 1)})', lambda: self.b(d - 1), lambda: self.f(d - 1)
        small = lambda: f'(int)(({i()}) % 1000)'
        c = [
            lambda: f'({u()} {one("+-*&|^")} {u()})',
            lambda: f'({small()} {one(["+", "-", "*", "&", "|", "^"])} {small()})',
            lambda: f'((uint64_t)({i()}) {one("+-*&|^")} {i()})',
            lambda: f'({i()} {one("&|^")} {i()})',
            lambda: f'({i()} {one("/%")} (({i()} & 7) + 1))',
            lambda: f'({small()} {one("/%")} {one(["-3", "7", "-10"])})',
            lambda: f'({u()} {one(["<<", ">>"])} ({i()} & 31))',
            lambda: f'((long long)({i()}) >> ({i()} & 63))',
            lambda: f'(~({i()}))',
            lambda: f'(-{small()})',
            lambda: f'(+({i()}))',
            lambda: f'(!({one([i, f])()}))',
            lambda: f'({b()} ? {self.same(d, "int")})',
            lambda: f'({b()})',
            lambda: self.cast(one(INTS + ['bool']), i()),
            lambda: self.cast(one(['int', 'int8_t', 'long']), f'clip({f()})'),
            lambda: f'(unsigned)clip({f()})',
            lambda: f'TABLE[({i()}) & 3]',
            lambda: f'(int)WORDS[({i()}) & 1][({i()}) & 1]',
            lambda: f'(int)strlen(WORDS[({i()}) & 3])',
            lambda: f'(strcmp(WORDS[({i()}) & 3], {one(TEXTS)}) {one(["<", "==", ">"])} 0)',
            lambda: f'(int)sizeof({one(INTS + ["struct Outer", "double", "float", "void *"] if not self.cpp else INTS + ["double", "float", "int *"])})',
            lambda: f'(int)(level({i()}) {one(["==", "!="])} {one(["LOW", "MID", "HIGH"])})',
            lambda: f'((int)level({i()}) {one("+-*")} 3)',
            lambda: f'STEPS[({i()}) & 1]({i()}, {i()})',
            lambda: f'{one(["mix", "twist"])}({i()}, {i()})',
            lambda: f'(int)depth(({i()}) & 3, {i()})',
            lambda: f'(int){one(["isnan", "__builtin_isnan"])}({f()})' if not self.cpp else f'(int)__builtin_isnan({f()})',
            lambda: f'(int){"__builtin_isinf" if self.cpp else "isinf"}({f()} * 1e300 * 1e300)',
            lambda: f'({f()} {one(["<", "!=", "==", ">="])} {one(["__builtin_nanf", "__builtin_nan"])}(""))',
            lambda: f'({f()} {one(["<", "!=", "==", ">="])} NAN)' if not self.cpp else '0',
            lambda: f'({f()} {one(["<", "<=", ">", ">=", "==", "!="])} {f()})',
            lambda: f'__builtin_popcount({i()})',
            lambda: f'(int)__builtin_bswap32({i()})',
            lambda: f'{one(["abs", "labs", "llabs"])}({small()})' if not self.cpp else '1',
            lambda: f'(int){one(["__builtin_popcountl", "__builtin_popcountll"])}({i()})',
            lambda: f'(int)__builtin_bswap16({i()})',
            lambda: f'(int)(__builtin_bswap64({i()}) >> 50)',
            lambda: f'(__builtin_expect({b()}, 1) ? 1 : 2)',
            lambda: f'(int)({f()} < {one(["__builtin_inf()", "__builtin_inff()", "__builtin_huge_val()", "__builtin_huge_valf()", "__builtin_nan(TEXT)", "__builtin_nanf(TEXT)"])})'.replace('TEXT', '""'),
        ]
        if self.new:
            c += [lambda: f'({i()} + {one(["true", "false"])})', lambda: f'(-{one(["true", "false"])} * 3)', lambda: f'({b()} ? true : false)']
        c += [lambda: f'stepped({i()})', lambda: f'({f()} {one(["<", ">"])} {i()})']
        if self.inside:
            c += [
                lambda: f'*&xs[({i()}) & 3]',
                lambda: f'*item(grid, ({i()}) & 1)' if not self.cpp else i(),
                lambda: f'xs[({i()}) & 3]',
                lambda: f'*(xs + (({i()}) & 3))',
                lambda: f'grid[({i()}) & 1][({i()}) & 1]',
                lambda: f'(int)(&xs[({i()}) & 3] - xs)',
                lambda: f'(int)(q == xs + (({i()}) & 1))',
                lambda: f'(int)(p {one(["==", "!="])} &s.in)',
                lambda: f'(int)sizeof({one(["xs", "xs[0]", "s.xs", "grid[0]", "grid", "r"])})',
                lambda: f'(int)(s.l == {one(["LOW", "HIGH"])})',
                lambda: 'sum(xs, 4)',
                lambda: 'first(&s)',
                lambda: f'flip({one(["s.in", "*p", "t.in"])}).a',
                lambda: '(int)(memcmp(xs, more, sizeof xs) == 0)',
            ]
            if self.cpp:
                c += [lambda: f'cell({i()})', lambda: f'({b()} ? 0 + {i()} : 0 + {i()})', lambda: f'c.get({i()})', lambda: 'c.size()', lambda: f'(int)(kind == Kind::{one(["A", "B"])})', lambda: 'static_cast<int>(kind)', lambda: f'inner::plus({i()})', lambda: f'inner::plus({i()}, 3)', lambda: 'LIMIT', lambda: f'int(xs[1])']
            else:
                c += [lambda: '(int)s.l', lambda: f'(gs, {i()})']
        return one(c)()

    def same(self, d, t):
        """Both sides of `? :`. In C++, they need one type."""
        x, y = self.i(d - 1), self.i(d - 1)
        return f'{self.cast(t, x)} : {self.cast(t, y)}' if self.cpp else f'{x} : {y}'

    def b(self, d):
        i, one = lambda: self.i(d - 1), self.one
        if d <= 0:
            return f'({self.i(0)} {one(["<", "==", ">"])} {self.i(0)})'
        return one([
            lambda: f'({i()} {one(["<", "<=", "==", "!=", ">", ">="])} {i()})',
            lambda: f'({self.b(d - 1)} {one(["&&", "||"])} {self.b(d - 1)})',
            lambda: f'(!{self.b(d - 1)})',
            lambda: f'({self.f(d - 1)} {one(["<", ">=", "=="])} {self.f(d - 1)})',
        ])()

    def f(self, d):
        """A double or a float."""
        one = self.one
        if d <= 0:
            return one(REALS + (['d', 'e', 's.d'] if self.inside else []))
        f, i = lambda: self.f(d - 1), lambda: self.i(d - 1)
        c = [
            lambda: f'({f()} {one("+-*")} {f()})',
            lambda: f'({f()} / {one(["4", "0.5", "3.0", "-2.0f"])})',
            lambda: f'(double)({i()})',
            lambda: f'(float)({f()})',
            lambda: f'(float)({i()})',
            lambda: f'(-{f()})',
            lambda: f'({self.b(d - 1)} ? (double){f()} : (double){f()})',
        ]
        if not self.cpp:
            c += [
                lambda: f'{one(["floor", "ceil", "trunc", "round", "rint", "nearbyint", "fabs"])}({f()})',
                lambda: f'{one(["floorf", "ceilf", "fabsf", "truncf", "roundf", "rintf", "nearbyintf"])}((float){f()})',
                lambda: f'{one(["fmin", "fmax"])}({f()}, {f()})',
                lambda: f'{one(["fminf", "fmaxf"])}({f()}, {f()})',
            ] * 2
        else:
            c += [lambda: f'{one(["__builtin_fabs", "__builtin_fabsf"])}({f()})', lambda: f'({self.b(d - 1)} ? {f()} : {f()})', lambda: f'(0.5 + ({self.b(d - 1)} ? {f()} : 0 + {i()}))', lambda: f'(0.5 + ({self.b(d - 1)} ? 0 + {i()} : {f()}))']
        return one(c)()

    def s(self, d):
        R, one, i = self.R, self.one, lambda: self.i(2)
        c = [
            lambda: f'r = {i()};',
            lambda: f'r {one(["+=", "-=", "*=", "&=", "|=", "^="])} {i()};',
            lambda: f'r {one(["<<=", ">>="])} ({self.i(1)}) & 31;',
            lambda: f'k {one(["/=", "%="])} (({self.i(1)}) & 7) + 1;',
            lambda: f'k {one(["+=", "|=", "="])} {i()};',
            lambda: f'xs[({self.i(1)}) & 3] = {i()};',
            lambda: f'grid[1][({self.i(1)}) & 1] = {i()};',
            lambda: f's.in.{one("ab")} = {i()};',
            lambda: f's.xs[({self.i(1)}) & 1] ^= {i()};',
            lambda: f'p = {self.b(1)} ? &s.in : &t.in; p->b = {i()};',
            lambda: f'gs {one(["=", "+=", "^="])} {i()};',
            lambda: f't = s; t.in.a++; r ^= t.in.a;',
            lambda: f'{one(["r++", "++r", "k--", "--k", "xs[1]++", "p->a--"])};',
            lambda: f'r += xs[1]{one(["++", "--"])};',
            lambda: f'put(&{one(["k", "xs[3]", "grid[0][1]"])}, {i()});',
            lambda: f'd = {self.f(2)};',
            lambda: f'e {one(["+=", "*=", "="])} (float){self.f(1)};',
            lambda: f'k = clip({self.f(2)});',
            lambda: f'flag = {one([i, lambda: self.f(1)])()};' if not self.cpp else f'flag = {self.b(2)};',
            lambda: f'u.i = {self.i(1)}; r ^= u.bytes[({self.i(1)}) & 3];' if not self.cpp else 'r ^= 9;',
            lambda: f'u.bytes[({self.i(1)}) & 3] = {self.i(1)}; k ^= u.i;' if not self.cpp else 'r ^= 9;',
            lambda: 'memcpy(more, xs, sizeof xs); more[0] ^= 1; r += more[1];',
            lambda: 'memcpy(&t, &s, sizeof t); r += t.in.b;' if not self.cpp else 't = s;',
            lambda: f'memset(more, {one(["0", "255", "7"])}, sizeof more); r ^= more[2];',
            lambda: f's.l = level({self.i(1)});',
            lambda: f'heap[({self.i(1)}) & 1] = {i()};',
            lambda: f'q = &xs[({self.i(1)}) & 1]; q{one(["++", " += 1"])}; r += *q; q = xs;',
            lambda: f'assert({self.b(1)} || r == r);',
            lambda: f'{{ {one(INTS)} v = {i()}; {one(INTS)} k = v; r += k; }}', # Not at once, because `k = k` reads the new one
            lambda: 'memmove(more + 1, more, 2 * sizeof more[0]); r += more[2];',
            # Lengths and places that are only known while the code runs.
            lambda: f'{one(["memcpy(more, xs", "memmove(more + 1, more", "memset(more, 255"])}, (({i()}) & 3) * sizeof more[0]); r += more[{one("0123")}];',
            lambda: f'{{ struct Outer *o = &t; o->xs[({i()}) & 1] = {i()}; r += o->xs[({i()}) & 1]; }}',
            lambda: f'{{ char w[12]; strcpy(w, {one(TEXTS)}); strcat(w, WORDS[({self.i(1)}) & 3]); r += (uint32_t)strlen(w) + (uint32_t)w[1]; }}',
            lambda: f'{{ char w[6] = {{0}}; strncpy(w, WORDS[({self.i(1)}) & 3], 4); r += (uint32_t)w[2] + (strncmp(w, {one(TEXTS)}, 2) < 0); }}',
            lambda: f'{{ int o; r += __builtin_{one(["add", "sub", "mul"])}_overflow((int)({self.i(1)}), (int)({self.i(1)}), &o); r ^= (uint32_t)o; }}',
            lambda: f'if ({self.b(1)} && {one(["p", "!q", "heap"])}) r++;',
            lambda: f'{{ {one(["int8_t", "short", "signed char", "char", "uint8_t"])} w = {i()}; {one(["w++", "++w", "w--", "--w"])}; r += w; }}',
            lambda: f'{{ xs_t *z = &xs[({i()}) & 3]; *z ^= 5; r += *z; }}',
            lambda: '{ struct Inner v = flip(s.in), w = s.in; w = BRACES; r += w.a; r ^= w.b; }',
            lambda: f'switch (({self.i(1)}) & 3) {{ case 1: r += 2; __attribute__((fallthrough)); case 3: r ^= 8; }}',
            lambda: f'for (int i = 0, j = 5; i < 2; i++, j--) r += i * j;',
        ]
        if self.cpp:
            c += [lambda: f'cell({i()}) {one(["=", "+=", "^="])} {i()};', lambda: f'{{ uint32_t &z = cell({i()}); z++; r ^= z; }}', lambda: f'kind = static_cast<Kind>({i()});', lambda: f'({self.b(1)} ? r : cell(1)) += 7;', lambda: f'r += unwrap(({self.i(1)}) & 63);', lambda: f'r += Counter({self.b(1)} ? 1 : 2).get(1);', lambda: f'flag = {one(["true", "false"])};', lambda: 'r += times(2u);', lambda: f'c.add({i()});', lambda: f'bump(k, {self.i(1)});', lambda: f'kind = {self.b(1)} ? Kind::A : Kind::B;', lambda: '{ Counter c2 = c; c2.add(2); r += c2.get(1); }']
        else:
            c += [lambda: f'u.i = {self.i(1)}; r += u.high;', lambda: '{ int *n = CAST(int)calloc(2, sizeof(int)); if (n) { n[1] = 4; int *m = CAST(int)realloc(n, 3 * sizeof(int)); if (m) { r += (uint32_t)(m[0] + m[1]); n = m; } else r += 4; free(n); } else r += 4; }'.replace('CAST(int)', ''), lambda: f't = (struct Outer){{.in = {{1, 2}}, .d = {one(REALS)}}};', lambda: f'swap(&xs[({self.i(1)}) & 1], &xs[2]);']
        if self.new:
            c += [lambda: 'if (p != nullptr) r ^= 3;', lambda: f'flag = {one(["true", "false"])};', lambda: '{ struct Inner *n = nullptr; if (!n) n = p; r += n->a; }']
        if d:
            c += [
                lambda: f'if ({self.b(2)}) {{ {self.s(d - 1)} }}{one(["", f" else {{ {self.s(d - 1)} }}"])}',
                lambda: f'for (int j = 0; j < {R.randint(1, 3)}; j++) {{ {self.s(d - 1)} {one(["", f"if ({self.b(1)}) break;", f"if ({self.b(1)}) continue;"])} {self.s(0)} }}',
                lambda: f'{{ int n = 0; while (n < 3) {{ n++; {self.s(d - 1)} }} }}',
                lambda: f'{{ int n = 0; do {{ {self.s(d - 1)} }} while (++n < 2); }}',
                lambda: f'switch (({self.i(1)}) & 3) {{ case 0: {self.s(d - 1)} break; case 2: {self.s(d - 1)} default: {self.s(d - 1)} }}',
                lambda: f'switch (level({self.i(1)})) {{ case LOW: {self.s(d - 1)} break; case HIGH: {self.s(d - 1)} break; default: break; }}',
                lambda: f'if ({self.b(1)}) {{ if (heap != spare) free(heap); return {self.i(1)}; }}',
            ]
            if not self.cpp:
                c += [lambda: f'if ({self.b(1)}) goto end;']
        return one(c)()

    def text(self):
        one, cpp = self.one, self.cpp
        self.ta, tb, tx, tg, tg2 = (one(INTS) for _ in range(5))
        self.inside, self.ints = False, ['x', 'y']
        leaf = lambda: self.i(0)
        mix, twist = (f'({leaf()} {one("|^&")} {leaf()}) {one(["+", "^"])} (uint32_t)({leaf()})' for _ in range(2))
        self.inside, self.ints = True, ['a', 'b', 'r', 'k']
        body = '\n  '.join(self.s(2) for _ in range(4))
        words = ', '.join(one(TEXTS[:4]) for _ in range(4))
        lib = '#include <math.h>\n' if not cpp else ''
        union = '' if cpp else 'union Bits { int32_t i; uint8_t bytes[4]; struct { uint16_t low, high; }; };\n'
        classes = '''
class Counter {
  int n;

public:
  explicit Counter(int start) : n(start) {}
  void add(int by) { n = (int)((unsigned)n + (unsigned)by); }
  int get(int x) const { return (int)((unsigned)n ^ (unsigned)x); }
  int size() const { return this->n & 7; }
};
enum class Kind : signed char { A = -1, B = 4 };
struct Wrap { int v; Wrap(int x) : v(x) {} };
static int unwrap(Wrap w) { return w.v; }
namespace more_names { static unsigned times(unsigned x) { return x * 3u; } }
using namespace more_names;
using Count = unsigned;
static_assert(sizeof(Count) == 4, "count");
;
namespace inner { static unsigned plus(unsigned x, unsigned by = 2) { return x + by; } }
static constexpr int LIMIT = 40;
static uint32_t store[4] = {9, 8, 7, 6};
static uint32_t &cell(uint32_t i) { return store[i & 3]; }
static void bump(int &x, unsigned by) { x = (int)((unsigned)x + by); }
''' if cpp else '\n_Static_assert(sizeof(int) == 4, "int");\n;\nstatic void swap(xs_t *a, xs_t *b) { xs_t t = *a; *a = *b; *b = t; }\n'
        return f'''#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
{lib}enum Level {{ LOW, MID = 5, HIGH }};
struct Inner {{ {self.ta} a; {tb} b; }};
struct Outer {{ struct Inner in; {one(INTS)} xs[3]; double d; enum Level l; }};
typedef {tx} xs_t;
typedef {tg2} grid_t;
{union}static {tg} gs = 5;
static const {one(INTS)} TABLE[4] = {{1, 2, {one(["100", "'c'", "0x7F"])}}};
static const char *const WORDS[4] = {{{words}}};
static enum Level level(int x) {{ return x < 3 ? LOW : x < 50 ? MID : HIGH; }}
static int clip(double x) {{ return x > -1e6 && x < 1e6 ? (int)x : 7; }}
static {one(INTS)} mix({one(INTS)} x, {one(INTS)} y) {{ return {mix}; }}
static {one(INTS)} twist({one(INTS)} x, {one(INTS)} y) {{ return {twist}; }}
static unsigned step_a(int x, int y) {{ return mix(x, y) + 1u; }}
static unsigned step_b(int x, int y) {{ return twist(y, x) ^ 5u; }}
typedef unsigned (*Step)(int, int);
static const Step STEPS[2] = {{step_a, step_b}};
static uint32_t depth(int n, uint32_t acc) {{ return n <= 0 ? acc : depth(n - 1, acc * 3u + (uint32_t)n); }}
static uint32_t sum(const xs_t *v, size_t n) {{ uint32_t t = 0; for (size_t i = 0; i < n; i++) t += v[i]; return t; }}
static int first(const struct Outer *o) {{ return (int)o->in.a; }}
static uint32_t stepped(uint32_t v) {{ uint32_t *w = &v; *w += 3; return v ^ *w * 2; }}
{'' if cpp else 'static const grid_t *item(const grid_t g[2][3], int i) { return &g[i][i + 1]; }'}
static struct Inner flip(struct Inner v) {{ struct Inner w = v; w.b = v.a; w.a = v.b; return w; }}
{classes}
static uint32_t f(int32_t a, int32_t b) {{
  uint32_t r = 0;
  {"int" if cpp else one(["int", "short", "int64_t"])} k = 3;
  {"bool" if cpp else "_Bool"} flag = 0;
  double d = 1.5;
  float e = 0.1f;
  xs_t xs[4] = {{1, 2, 3}}, more[4] = {{0}}, *q = xs;
  grid_t grid[2][3] = {{{{1, 2, 3}}, {{4}}}};
  struct Outer s = {{{{1, 2}}, {{3, 4, 5}}, 0.5, LOW}}, t = s;
  struct Inner *p = &t.in;
  {"" if cpp else "union Bits u; u.i = 77;"}
  {"Counter c(5); Kind kind = Kind::A;" if cpp else ""}
  {one(INTS)} *heap = HEAP;
  SPARE spare[2]; if (heap == NULL) heap = spare; // The result must be the same when there is no memory.
  heap[0] = 1; heap[1] = 2;
  {body}
{"" if cpp else "end:"}
  r = r * 31u + (uint32_t)s.in.a + (uint32_t)t.in.b * 7u + (uint32_t)xs[1] + (uint32_t)gs + (uint32_t)k + (uint32_t)clip(d) + (uint32_t)heap[0] + flag;
  if (heap != spare) free(heap);
  return r;
}}
'''


def write(R, cpp, new=False):
    p = Program(R, cpp, new)
    t = p.text()
    # The type of the memory is only known where the variable is.
    of = re.search(r'\n  ([\w ]+) \*heap = HEAP', t)[1]
    t = t.replace('= HEAP', f'= {"(" + of + " *)" if cpp else ""}malloc(2 * sizeof({of}))')
    t = t.replace('SPARE', of)
    a, b = re.search(r'struct Inner \{ ([\w ]+) a; ([\w ]+) b; \};', t).groups()
    t = t.replace('BRACES', 'flip(v)' if cpp else '(struct Inner){v.b, v.a}')
    # put() takes any of the integers that f has.
    if cpp:
        t = re.sub(r'put\(&(.*?), (.*)\);', r'\1 = \2;', t)
        t = re.sub(r'\bu\.(i|bytes\[1\])', 'gs', t).replace('(void *)', '(int *)')
        t = t.replace('{ struct Inner in;', '{ Inner in;')
    else:
        t = re.sub(r'put\(&(.*?), (.*)\);', lambda m: f'{m[1]} = {m[2]};' if not m[1].startswith('xs') else f'put(&{m[1]}, {m[2]});', t)
        t = t.replace('static int first(', 'static void put(xs_t *to, xs_t x) { *to = x; }\nstatic int first(', 1)
    return t


def lists():
    """Prints what look.rs allows and these programs never have, by asking clang what is in 120 of them. Nobody has tested that then."""
    import json, pathlib, random, subprocess, tempfile
    rust = (pathlib.Path(__file__).resolve().parents[3] / 'crates/backends/src/look.rs').read_text()
    allowed = lambda name: set(re.findall(r'"([^"]+)"', re.search(rf'const {name}: &\[&str\] = &\[(.*?)\];', rust, re.S)[1]))
    seen = {False: set(), True: set()}

    def walk(n, out, inside):
        inside = inside or '/tmp' in str(n.get('loc', {}).get('file', '')) or n.get('name') in ('Level', 'Inner', 'Outer', 'f', 'gs') or 'user' in out
        if inside:
            out.add('user')
            out.update(str(n[k]) for k in ('kind', 'opcode', 'castKind') if k in n)
            out.update([n['referencedDecl'].get('name')] if 'referencedDecl' in n else [])
        for k in n.get('inner', []) + n.get('array_filler', []):
            walk(k, out, inside)

    with tempfile.TemporaryDirectory() as d:
        for seed in range(120):
            cpp = seed % 2 == 1
            f = pathlib.Path(d) / ('a.cpp' if cpp else 'a.c')
            f.write_text(write(random.Random(seed), cpp, seed % 4 == 0))
            o = subprocess.run(['clang++' if cpp else 'clang', '-w', *(['-std=gnu23'] if seed % 4 == 0 else []), '-fsyntax-only', '-Xclang', '-ast-dump=json', f], capture_output=True, text=True)
            walk(json.loads(o.stdout), seen[cpp], False)
    both = seen[False] | seen[True]
    for name, got in [('KNOWN', both), ('KNOWN_C', seen[False]), ('KNOWN_CPP', seen[True]), ('CASTS', both), ('BINARY', both), ('UNARY', both), ('BUILTINS', both), ('LIBRARY', both), ('MODELS', both)]:
        print(name, sorted(allowed(name) - got))


if __name__ == '__main__':
    lists()
