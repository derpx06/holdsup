// What is refused in one function says nothing about the others.
#include <holdsup.h>
struct Bits { unsigned a : 3; };
struct Pair { int a, b; };
static int hit(int x) { return x == 7654321; }
static int ranges(int x) { int a[4] = {[0 ... 3] = hit(x)}; return a[2] - hit(x); }
static int swapped(int x) { struct Pair p = {hit(x), 0}; p = (struct Pair){p.b, p.a}; return p.b - hit(x); }
static int *local(int v) { return &v; }
static int later(int x) { return hit(x) ? *local(x) * 0 : 0; }
static int letters(int x) { return hit(x) ? 'ab' - 24930 : 0; }
static int bits(int x) { struct Bits b = {hit(x)}; return (int)b.a - hit(x); }
static int typed(int x) { char c = 1; __typeof__(x ? c : c) y = 1; return y - 1; }
static int long_one(int x) { long double d = x; return (int)(d - x); }
static int order(int x) { int y = x; return (y++ - y) * 0; }
static int fine(int x) { int y = x; y++; return y - x; }
#define ZERO(f) CONTRACT(f) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
ZERO(ranges)
ZERO(swapped)
ZERO(later)
ZERO(letters)
ZERO(bits)
ZERO(typed)
ZERO(long_one)
ZERO(order)
CONTRACT(fine) { INT(int, x, 0, 100000000); CALL(r, fine(x)); ENSURES("ok: one more", r == 1); }
