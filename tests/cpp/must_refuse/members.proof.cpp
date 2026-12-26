#include <holdsup.h>

// A member that is a reference can be anything, and a `mutable` one can change in a constant.
static int rare(int x) { return (x ^ 126563406) / 134217727; } // 1 only for 7654321
struct Cursor { int &at; Cursor(int &i) : at(i) {} };
struct Outer { Cursor in; Outer(int &i) : in(i) {} };
static int next(int &i) { return ++i; }
static int pair(int a, int b) { return a * 10 + b; }
struct Count { mutable int n; Count() : n(1) {} int next() const { return ++n; } };
static int seen(Count c) { return c.n; }
static int plus(int x) { int i = 1; Cursor c(i); return (c.at * 10 + next(i) - 22) * rare(x); }
CONTRACT(plus) { INT(int, x, 0, 100000000); CALL(r, plus(x)); ENSURES("no", r == 0); }
static int call(int x) { int i = 1; Cursor c(i); return (pair(c.at, next(i)) - 22) * rare(x); }
CONTRACT(call) { INT(int, x, 0, 100000000); CALL(r, call(x)); ENSURES("no", r == 0); }
static int item(int x) { int a[3] = {x, x, x}; int i = 0; Cursor c(i); a[c.at] = next(i); return a[1] - 1; }
CONTRACT(item) { INT(int, x, 0, 100000000); CALL(r, item(x)); ENSURES("no", r == 0); }
static int written(int x) { int i = 1; Cursor c(i); return (pair(i, next(c.at)) - 22) * rare(x); }
CONTRACT(written) { INT(int, x, 0, 100000000); CALL(r, written(x)); ENSURES("no", r == 0); }
static int deeper(int x) { int i = 1; Outer o(i); return (pair(o.in.at, next(i)) - 22) * rare(x); }
CONTRACT(deeper) { INT(int, x, 0, 100000000); CALL(r, deeper(x)); ENSURES("no", r == 0); }
static int row(int x) { int a[2] = {1, 1}; int (&r)[2] = a; return (pair(r[0], next(a[0])) - 22) * rare(x); }
CONTRACT(row) { INT(int, x, 0, 100000000); CALL(r, row(x)); ENSURES("no", r == 0); }
static int constant(int x) { const Count q; return (pair(q.n, q.next()) - 22) * rare(x); }
CONTRACT(constant) { INT(int, x, 0, 100000000); CALL(r, constant(x)); ENSURES("no", r == 0); }
static int constant_copy(int x) { const Count q; return (pair(seen(q), q.next()) - 22) * rare(x); }
CONTRACT(constant_copy) { INT(int, x, 0, 100000000); CALL(r, constant_copy(x)); ENSURES("no", r == 0); }
