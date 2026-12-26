#include <holdsup.h>
#include <stdlib.h>

// The same as in tests/c.
static int rare(int x) { return (x ^ 126563406) / 134217727; }
static int again(int x) { int *p = (int *)malloc(4); if (!p) return 0; *p = x; free(p); int *q = (int *)malloc(4); int same = p == q; free(q); return same * rare(x); }
CONTRACT(again) { INT(int, x, 0, 100000000); CALL(r, again(x)); ENSURES("another place", r == 0); }
static int grow(int x) { int *p = (int *)malloc(40); if (!p) return 0; int *q = (int *)realloc(p, 44); if (!q) { free(p); return 0; } int none = 0; if (q == p) none = rare(x); free(q); return none; }
CONTRACT(grow) { INT(int, x, 0, 100000000); CALL(r, grow(x)); ENSURES("zero", r == 0); }
static int depth(int x, const int **o) { int k = x; const int *was = *o; *o = &k; return was == &k; }
static int twice(int x) { const int *o = nullptr; depth(x, &o); return depth(x, &o) * rare(x); }
CONTRACT(twice) { INT(int, x, 0, 100000000); CALL(r, twice(x)); ENSURES("another place", r == 0); }
static int *local(int x) { int k = x; int *p = &k; return p; }
static int is_null(int x) { return local(x) == nullptr; }
CONTRACT(is_null) { INT(int, x, 0, 9); CALL(r, is_null(x)); ENSURES("no", r == 0); }
static int branch(int x) { int *p = local(x); if (p) return 0; return !p; }
CONTRACT(branch) { INT(int, x, 0, 9); CALL(r, branch(x)); ENSURES("no", r == 0); }
struct Slot { int *at; bool same(const int *p) const { return at == p; } };
static int in_a_method(int x) { Slot s; s.at = local(x); int k = x; return s.same(&k) * rare(x); }
CONTRACT(in_a_method) { INT(int, x, 0, 100000000); CALL(r, in_a_method(x)); ENSURES("another place", r == 0); }
struct Same { bool yes; Same(const int *a, const int *b) : yes(a == b) {} };
static int in_a_constructor(int x) { int *p = local(x); int k = x; Same s(p, &k); return s.yes * rare(x); }
CONTRACT(in_a_constructor) { INT(int, x, 0, 100000000); CALL(r, in_a_constructor(x)); ENSURES("another place", r == 0); }
static int next_to(int x) { int a[2] = {x, x}, b[2] = {x, x}; return a + 2 == b || b + 2 == a ? rare(x) : 0; }
CONTRACT(next_to) { INT(int, x, 0, 100000000); CALL(r, next_to(x)); ENSURES("no", r == 0); }
CONTRACT(local) { INT(int, x, 0, 9); CALL(r, local(x)); ENSURES("never null", r != nullptr); }
struct T { int *p; T(int *q) : p(q) {} bool is(const T &o) const { return this == &o || p == o.p; } };
struct W { bool yes; W(int *p) : yes(p) {} };
static int referred(int x) { int &r = *local(x); int k = x; return &r == &k ? rare(x) : 0; }
CONTRACT(referred) { INT(int, x, 0, 100000000); CALL(r, referred(x)); ENSURES("no", r == 0); }
static int themselves(int x) { T a(local(x)); T b(&x); return a.is(b) ? rare(x) : 0; }
CONTRACT(themselves) { INT(int, x, 0, 100000000); CALL(r, themselves(x)); ENSURES("no", r == 0); }
static int truth(int x) { W w(local(x)); return w.yes ? 0 : rare(x); }
CONTRACT(truth) { INT(int, x, 0, 100000000); CALL(r, truth(x)); ENSURES("no", r == 0); }
static int apart(int x) { int *p = local(x); return (int)(p - p); }
CONTRACT(apart) { INT(int, x, 0, 100000000); CALL(r, apart(x)); ENSURES("no", r == 0); }
