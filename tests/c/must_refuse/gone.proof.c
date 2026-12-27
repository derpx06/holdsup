#include <holdsup.h>
#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>

// The value of a pointer means nothing once its memory is gone: new memory may get the same address, and gcc makes NULL of the address of a
// local variable that a function returns. CBMC never uses an address again, and no sanitizer notices such a comparison. Trying inputs would find
// these, so they only show for 7654321.
static int rare(int x) { return (x ^ 126563406) / 134217727; }
static int again(int x) { int *p = malloc(4); if (!p) return 0; *p = x; free(p); int *q = malloc(4); int same = p == q; free(q); return same * rare(x); }
CONTRACT(again) { INT(int, x, 0, 100000000); CALL(r, again(x)); ENSURES("another place", r == 0); }
static int grown(int x) { int *p = malloc(40); if (!p) return 0; *p = x; int *q = realloc(p, 44); if (!q) { free(p); return 0; } int moved = q != p; free(q); return moved; }
CONTRACT(grown) { INT(int, x, 0, 9); CALL(r, grown(x)); ENSURES("it moved or failed", r == 1 || r == 0); }
static int hidden(int x) { int *p = malloc(40), none = 0; if (!p) return 0; int *q = realloc(p, 44); if (!q) { free(p); return 0; } if (q == p) none = rare(x); free(q); return none; }
CONTRACT(hidden) { INT(int, x, 0, 100000000); CALL(r, hidden(x)); ENSURES("zero", r == 0); }
struct node { int v; struct node *next; };
static int listed(int x) { struct node a = {x, 0}, *n = malloc(sizeof *n); if (!n) return 0; n->v = x; a.next = n; struct node copy = a; free(n); n = malloc(sizeof *n); int known = n != 0 && copy.next == n; free(n); return known * rare(x); }
CONTRACT(listed) { INT(int, x, 0, 100000000); CALL(r, listed(x)); ENSURES("a new one is not known", r == 0); }
static int depth(int x, const int **o) { int k = x; const int *was = *o; *o = &k; return was == &k; }
static int twice(int x) { const int *o = 0; depth(x, &o); return depth(x, &o) * rare(x); }
CONTRACT(twice) { INT(int, x, 0, 100000000); CALL(r, twice(x)); ENSURES("another place", r == 0); }
static int blocks(int x) { int *o = 0, same = 0; { int a = x; o = &a; } { int b = x; same = o == &b; } return same * rare(x); }
CONTRACT(blocks) { INT(int, x, 0, 100000000); CALL(r, blocks(x)); ENSURES("another place", r == 0); }
static int rounds(int x) { int *o = 0, same = 0; for (int i = 0; i < 2; i++) { int k = x; same |= o == &k; o = &k; } return same * rare(x); }
CONTRACT(rounds) { INT(int, x, 0, 100000000); CALL(r, rounds(x)); ENSURES("another place", r == 0); }
static int below(int x) { int a[2] = {x, x}, *o = 0; { int b[2] = {x, x}; o = b; } return o == a + 1 ? rare(x) : 0; }
CONTRACT(below) { INT(int, x, 0, 100000000); CALL(r, below(x)); ENSURES("no", r == 0); }

static int *local(int x) { int k = x; int *p = &k; return p; }
static int is_null(int x) { return local(x) == NULL; }
CONTRACT(is_null) { INT(int, x, 0, 9); CALL(r, is_null(x)); ENSURES("no", r == 0); }
static int is_not(int x) { return !local(x); }
CONTRACT(is_not) { INT(int, x, 0, 9); CALL(r, is_not(x)); ENSURES("no", r == 0); }
static int branch(int x) { int *p = local(x); if (p) return 0; return 1; }
CONTRACT(branch) { INT(int, x, 0, 9); CALL(r, branch(x)); ENSURES("no", r == 0); }
static int choice(int x) { return local(x) ? 0 : 1; }
CONTRACT(choice) { INT(int, x, 0, 9); CALL(r, choice(x)); ENSURES("no", r == 0); }
static int both(int x) { return local(x) && x < 10; }
CONTRACT(both) { INT(int, x, 0, 9); CALL(r, both(x)); ENSURES("yes", r == 1); }
static int round_loop(int x) { int n = 0; for (int *p = local(x); p; p = 0) n++; while (local(x)) { n++; break; } do n++; while (n < 9 && local(x)); return n; }
CONTRACT(round_loop) { INT(int, x, 0, 9); CALL(r, round_loop(x)); ENSURES("nine", r == 9); }
static bool truth(int x) { bool b = local(x); return b; }
CONTRACT(truth) { INT(int, x, 0, 9); CALL(r, truth(x)); ENSURES("yes", r); }
static long apart(int x) { int *p = local(x); return p - p; }
CONTRACT(apart) { INT(int, x, 0, 9); CALL(r, apart(x)); ENSURES("no", r == 0); }
static int order(int x) { int *p = local(x); return p <= p; }
CONTRACT(order) { INT(int, x, 0, 9); CALL(r, order(x)); ENSURES("yes", r == 1); }

// In a rule
CONTRACT(local) { INT(int, x, 0, 9); CALL(r, local(x)); ENSURES("never null", r != 0); }
static int *kept;
static int *freed(int x) { int *p = malloc(4); if (p) *p = x; kept = p; free(p); return rare(x) ? malloc(4) : NULL; }
CONTRACT(freed) { INT(int, x, 0, 100000000); CALL(r, freed(x)); ENSURES("another place", r == 0 || r != kept); }

// The place just past the end of one variable may be the start of another one.
static int next_to(int x) { int a[2] = {x, x}, b[2] = {x, x}; return a + 2 == b || b + 2 == a ? rare(x) : 0; }
CONTRACT(next_to) { INT(int, x, 0, 100000000); CALL(r, next_to(x)); ENSURES("no", r == 0); }
static int no_room(int x) { char *a = malloc(0), *b = malloc((size_t)x % 9); int same = a && b && a == b; free(a); free(b); return same * rare(x); }
CONTRACT(no_room) { INT(int, x, 0, 100000000); CALL(r, no_room(x)); ENSURES("no", r == 0); }
struct nothing {};
static struct nothing one, two;
static int nothing(int x) { return x + (&one == &two); }
CONTRACT(nothing) { INT(int, x, 0, 9); CALL(r, nothing(x)); ENSURES("no", r == x); }

// Other ways to write it
struct S { int v; int *p; };
static int copied(int x) { struct S s = {x, local(x)}, t = s; int k = x; return t.p == &k ? rare(x) : 0; }
CONTRACT(copied) { INT(int, x, 0, 100000000); CALL(r, copied(x)); ENSURES("no", r == 0); }
static int inside(int x) { struct S *s = malloc(sizeof *s); if (!s) return 0; int *v = &s->v; free(s); s = malloc(sizeof *s); if (!s) return 0; int r = v == &s->v ? rare(x) : 0; free(s); return r; }
CONTRACT(inside) { INT(int, x, 0, 100000000); CALL(r, inside(x)); ENSURES("no", r == 0); }
static int jumps(int x) { int *o = 0; int i = 0; again: ; { int k = x; if (o == &k) return rare(x); o = &k; } if (i++ < 1) goto again; return 0; }
CONTRACT(jumps) { INT(int, x, 0, 100000000); CALL(r, jumps(x)); ENSURES("no", r == 0); }
static int assigned(int x) { int *p; if ((p = local(x))) return 0; return rare(x); }
CONTRACT(assigned) { INT(int, x, 0, 100000000); CALL(r, assigned(x)); ENSURES("no", r == 0); }
static int untyped(int x) { void *p = local(x); int k = x; return p == (void *)&k ? rare(x) : 0; }
CONTRACT(untyped) { INT(int, x, 0, 100000000); CALL(r, untyped(x)); ENSURES("no", r == 0); }
static int leads_to(int x) { int *p = local(x), **q = &p; return *q ? 0 : rare(x); }
CONTRACT(leads_to) { INT(int, x, 0, 100000000); CALL(r, leads_to(x)); ENSURES("no", r == 0); }
static int asserted(int x) { int *p = local(x); assert(p); return 0; }
CONTRACT(asserted) { INT(int, x, 0, 100000000); CALL(r, asserted(x)); ENSURES("no", r == 0); }
static int lines(int x) {
  int *p = local(x), *q = &x;
  return p
      ==
      q ? rare(x) : 0;
}
CONTRACT(lines) { INT(int, x, 0, 100000000); CALL(r, lines(x)); ENSURES("no", r == 0); }
static int earlier(int x) { int *p = malloc(8); if (!p) return 0; int *q = p + 1; free(p); return p < q ? 0 : rare(x); }
CONTRACT(earlier) { INT(int, x, 0, 100000000); CALL(r, earlier(x)); ENSURES("no", r == 0); }
