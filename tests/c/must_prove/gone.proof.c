#include <holdsup.h>
#include <assert.h>
#include <stdlib.h>

// Comparisons of pointers that lead somewhere, or nowhere because they are NULL.
static int cleared(int x) { int *p = malloc(4); if (p == NULL) return x; *p = x; int r = *p; free(p); p = NULL; if (p) return -1; return p == NULL ? r : -1; }
CONTRACT(cleared) { INT(int, x, 0, 9); CALL(r, cleared(x)); ENSURES("the same", r == x); }
static int sum(const int *xs, size_t n) { int s = 0; for (const int *p = xs; p != xs + n; p++) s += *p; return s; }
CONTRACT(sum) { INTS(int, xs, n, 3, 0, 9); CALL(r, sum(xs, n)); ENSURES("in range", r >= 0 && r <= 27); }
struct node { int v; struct node *next; };
static struct node *find(struct node *n, int v) { while (n && n->v != v) n = n->next; return n; }
static int listed(int x) { struct node c = {3, 0}, b = {2, &c}, a = {1, &b}; struct node *f = find(&a, x); return f == &a ? 1 : f == &b ? 2 : f == &c ? 3 : !f ? 0 : -1; }
CONTRACT(listed) { INT(int, x, 0, 9); CALL(r, listed(x)); ENSURES("each has its own place", r == (x <= 3 ? x : 0)); }
static int grown(int x) { int *p = malloc(4); if (!p) return x; *p = x; int *q = realloc(p, 8); if (!q) { free(p); return x; } p = q; int r = p == q && p[0] == x; free(p); return r ? x : -1; }
CONTRACT(grown) { INT(int, x, 0, 9); CALL(r, grown(x)); ENSURES("the same", r == x); }
static int apart(int x) { int a[2] = {x, x}, b[2] = {x, x}, *p = &a[1], *q = &b[1]; return a == b || p == q || a + 1 == b + 1 || &a[0] == p; }
CONTRACT(apart) { INT(int, x, 0, 9); CALL(r, apart(x)); ENSURES("no", r == 0); }
static int inner(int x) { struct { int a[2], b[2]; } s = {{x, x}, {x, x}}; int *p = &s.b[0]; return p == &s.b[0] && p != &s.a[1]; }
CONTRACT(inner) { INT(int, x, 0, 9); CALL(r, inner(x)); ENSURES("yes", r == 1); }

// In a rule
static const int *largest(const int *xs, size_t n) { const int *best = NULL; for (size_t i = 0; i < n; i++) if (!best || xs[i] > *best) best = &xs[i]; return best; }
CONTRACT(largest) { INTS(int, xs, n, 3, 0, 9); CALL(r, largest(xs, n)); ENSURES("one of them", r ? r == xs || r == xs + 1 || r == xs + 2 : n == 0); ENSURES("none only of none", (r == NULL) == (n == 0)); }
static int *same(int *p) { return p; }
CONTRACT(same) { INT(int, x, 0, 9); CALL(r, same(&x)); ENSURES("the same", r == &x && !(r != &x)); ENSURES("there", r); }

// Other ways to write it
static int nested(int x) { int *p = &x, *q = &x; return ((p == q) == (q == p)) - 1; }
CONTRACT(nested) { INT(int, x, 0, 9); CALL(r, nested(x)); ENSURES("no", r == 0); }
static int halves(int x) { int a[4] = {1, 2, 3, 4}, *lo = a, *hi = a + 4; while (lo != hi) { int *m = lo + (hi - lo) / 2; if (*m < 3) lo = m + 1; else hi = m; } return lo - a == 2 ? 0 : 1; }
CONTRACT(halves) { INT(int, x, 0, 9); CALL(r, halves(x)); ENSURES("no", r == 0); }
static int rows(int x) { int g[2][2] = {{1, 2}, {3, 4}}, (*r)[2] = g, (*e)[2] = g + 2, n = 0; for (; r != e; r++) n += (*r)[0]; return n - 4; }
CONTRACT(rows) { INT(int, x, 0, 9); CALL(r, rows(x)); ENSURES("no", r == 0); }
static int asserted(int x) { int *p = &x; assert(p); assert(p != NULL); assert(p == &x && "the same"); return 0; }
CONTRACT(asserted) { INT(int, x, 0, 9); CALL(r, asserted(x)); ENSURES("no", r == 0); }
static int lines(int x) {
  int *p = &x, *q = &x;
  return p
      ==
      q ? 0 : 1;
}
CONTRACT(lines) { INT(int, x, 0, 9); CALL(r, lines(x)); ENSURES("no", r == 0); }
