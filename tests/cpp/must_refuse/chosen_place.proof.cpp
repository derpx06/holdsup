#include <holdsup.h>

// `? :` chooses a variable here. If a side does more than name one, CBMC changes a copy instead, or crashes.
static int store[4] = {9, 8, 7, 6}, calls;
static int &cell(int i) { calls++; return store[i & 3]; }
static void set(int &x) { x = 7; }
struct Point { int x; };
struct Money { int cents; explicit Money(int c) : cents(c) {} int get() const { return cents; } };
static Money &counted(Money &m) { calls++; return m; }

// Only `f(6, 123456789)` is 864197523. Nothing gives that away, if the prover believes that `r` stays the same.
#define NEVER(f) CONTRACT(f) { INT(int, a, 0, 9); INT(int, b, 0, 999999999); CALL(r, f(a, b)); ENSURES("never", r != 864197523); }
static long added(int a, int b) { int r = 0; (a > 5 ? r : cell(1)) += 7; return (long)r * b; }
NEVER(added)
static long counted_up(int a, int b) { int r = 6; ++(a > 5 ? r : cell(1)); return (long)r * b; }
NEVER(counted_up)
static long after_step(int a, int b) { int r = 0, i = 0; (a > 5 ? r : store[i++]) = 7; return (long)r * b; }
NEVER(after_step)
static long part(int a, int b) { Point p, q; p.x = q.x = 0; Point *w = &q; (a > 5 ? p : *(calls++, w)).x = 7; return (long)p.x * b; }
NEVER(part)
static long nested(int a, int b) { int r = 0, q = 0; (a > 5 ? r : a == 5 ? q : cell(1)) = 7; return (long)r * b; }
NEVER(nested)

static int given(int a) { int r = 0; calls = 0; set(a == 5 ? r : cell(1)); return calls; }
CONTRACT(given) { INT(int, a, 0, 9); CALL(r, given(a)); ENSURES("one call", r == 1); }
static int bound(int a) { int r = 0; calls = 0; int &p = a == 5 ? r : cell(1); p = 7; return calls; }
CONTRACT(bound) { INT(int, a, 0, 9); CALL(r, bound(a)); ENSURES("one call", r == 1); }
static int copied(int a) { Money x(1), y(2); calls = 0; Money w = a == 5 ? x : counted(y); return calls + w.cents - w.cents; }
CONTRACT(copied) { INT(int, a, 0, 9); CALL(r, copied(a)); ENSURES("one call", r == 1); }
static int assigned(int a) { Money x(1), y(2); calls = 0; x = a == 5 ? x : counted(y); return calls; }
CONTRACT(assigned) { INT(int, a, 0, 9); CALL(r, assigned(a)); ENSURES("one call", r == 1); }
static int asked(int a) { Money x(1), y(2); calls = 0; int v = (a == 5 ? x : counted(y)).get(); return calls + v - v; }
CONTRACT(asked) { INT(int, a, 0, 9); CALL(r, asked(a)); ENSURES("one call", r == 1); }

// These are right.
static int names(int a) { int r = 0, q = 0; int &s = q; (a == 5 ? r : a == 6 ? q : s) += 7; return r; }
CONTRACT(names) { INT(int, a, 0, 9); CALL(r, names(a)); ENSURES("ok: only then", r == (a == 5 ? 7 : 0)); }
static int read(int a) { int r = 1; calls = 0; int v = a == 5 ? r : a == 6 ? store[a & 1] : cell(1); return v * 10 + calls; }
CONTRACT(read) { INT(int, a, 0, 9); CALL(r, read(a)); ENSURES("ok: one call or none", r == (a == 5 ? 10 : a == 6 ? 90 : 81)); }
static int unused(int a) { int r = 0, q = 0; a == 5 ? r += 1 : q += 2; return r * 10 + q; }
CONTRACT(unused) { INT(int, a, 0, 9); CALL(r, unused(a)); ENSURES("ok: one of them", r == (a == 5 ? 10 : 2)); }
static int best(int a, int i) { Point list[2]; list[0].x = 3; list[1].x = 4; Point b; b.x = 1; b = a == 5 ? list[i] : b; return b.x; }
CONTRACT(best) { INT(int, a, 0, 9); INT(int, i, 0, 1); CALL(r, best(a, i)); ENSURES("ok: the chosen one", r == (a == 5 ? 3 + i : 1)); }
static int field(int a) { Point p, q; p.x = 1; q.x = 2; Point *w = &q; return (a == 5 ? p : *w).x; }
CONTRACT(field) { INT(int, a, 0, 9); CALL(r, field(a)); ENSURES("ok: the chosen one", r == (a == 5 ? 1 : 2)); }
