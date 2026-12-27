#include <holdsup.h>
#include <stdlib.h>

// Comparisons of pointers that lead somewhere, or nowhere because they are null.
namespace shop { struct Node { int v; Node *next; }; }
static shop::Node *find(shop::Node *n, int v) { while (n && n->v != v) n = n->next; return n; }
static int listed(int x) { shop::Node c, b, a; c.v = 3; c.next = nullptr; b.v = 2; b.next = &c; a.v = 1; a.next = &b; shop::Node *f = find(&a, x); return f == &a ? 1 : f == &b ? 2 : f == &c ? 3 : !f ? 0 : -1; }
CONTRACT(listed) { INT(int, x, 0, 9); CALL(r, listed(x)); ENSURES("each has its own place", r == (x <= 3 ? x : 0)); }
static int sum(const int *xs, size_t n) { int s = 0; for (const int *p = xs; p != xs + n; ++p) s += *p; return s; }
CONTRACT(sum) { INTS(int, xs, n, 3, 0, 9); CALL(r, sum(xs, n)); ENSURES("in range", r >= 0 && r <= 27); }
static int cleared(int x) { int *p = (int *)malloc(4); if (p == nullptr) return x; *p = x; int r = *p; free(p); p = nullptr; return p ? -1 : r; }
CONTRACT(cleared) { INT(int, x, 0, 9); CALL(r, cleared(x)); ENSURES("the same", r == x); }
static int *same(int *p) { return p; }
CONTRACT(same) { INT(int, x, 0, 9); CALL(r, same(&x)); ENSURES("the same", r == &x && !(r != &x)); ENSURES("there", r); }
struct T { int *p; T(int *q) : p(q) {} bool is(const T &o) const { return this == &o || p == o.p; } };
struct W { bool yes; W(int *p) : yes(p) {} };
static int referred(int x) { int &r = x; return &r == &x ? 0 : 1; }
CONTRACT(referred) { INT(int, x, 0, 9); CALL(r, referred(x)); ENSURES("no", r == 0); }
static int themselves(int x) { T a(&x); T b(&x); return a.is(b) && a.is(a) ? 0 : 1; }
CONTRACT(themselves) { INT(int, x, 0, 9); CALL(r, themselves(x)); ENSURES("no", r == 0); }
static int truth(int x) { W w(&x); return w.yes ? 0 : 1; }
CONTRACT(truth) { INT(int, x, 0, 9); CALL(r, truth(x)); ENSURES("no", r == 0); }
static int apart(int x) { int a[3] = {1, 2, 3}; const int *b = a, *e = a + 3; return (int)(e - b) - 3; }
CONTRACT(apart) { INT(int, x, 0, 9); CALL(r, apart(x)); ENSURES("no", r == 0); }
static int nearby(int x) { struct In { int *p; bool is(const int *q) const { return p == q && p; } }; In in; in.p = &x; return in.is(&x) ? 0 : 1; }
CONTRACT(nearby) { INT(int, x, 0, 9); CALL(r, nearby(x)); ENSURES("no", r == 0); }
