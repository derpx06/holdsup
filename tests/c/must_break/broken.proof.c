#include <holdsup.h>
#include <limits.h>
#include <math.h>
#include <stdlib.h>
#include <string.h>

// Rules that don't hold.

static int discount(int price, int off) { return price - off; }
CONTRACT(discount) {
  INT(int, price, 0, 1000000);
  INT(int, off, 0, 1000000);
  CALL(r, discount(price, off));
  ENSURES("never negative", r >= 0);
  ENSURES("ok: not above the price", r <= price);
}

static bool same_after(double x) { return (x + 0.1) - 0.1 == x; }
CONTRACT(rounding) {
  DOUBLE(x, 0, 100);
  CALL(r, same_after(x));
  ENSURES("adding and taking away 0.1 gives the same", r);
}

CONTRACT(nan) {
  ANY_DOUBLE(x);
  CALL(r, x == x);
  ENSURES("everything equals itself", r);
}

static unsigned less_one(unsigned x) { return x - 1; }
CONTRACT(unsigned_wraps) {
  INT(unsigned, x, 0, 10);
  CALL(r, less_one(x));
  ENSURES("smaller", r < x);
}

static bool below(int a, unsigned b) { return a < b; }
CONTRACT(mixed_signs) {
  INT(int, a, -5, 5);
  INT(unsigned, b, 0, 5);
  CALL(r, below(a, b));
  ENSURES("compares like numbers", r == ((long long)a < (long long)b));
}

static signed char narrow(int x) { return (signed char)x; }
CONTRACT(narrow) {
  INT(int, x, 0, 200);
  CALL(r, narrow(x));
  ENSURES("the same number", r == x);
}

static int half(int x) { return x >> 1; }
CONTRACT(half_of_negative) {
  INT(int, x, -100, 100);
  CALL(r, half(x));
  ENSURES("like division", r == x / 2);
}

static int largest(const int *xs, size_t n) {
  int m = 0;
  for (size_t i = 0; i < n; i++) if (xs[i] > m) m = xs[i];
  return m;
}
CONTRACT(largest) {
  INTS(int, xs, n, 4, -10, 10);
  REQUIRES("not empty", n > 0);
  CALL(m, largest(xs, n));
  bool in = false;
  for (size_t i = 0; i < n; i++) if (xs[i] == m) in = true;
  ENSURES("is one of them", in);
}

// Undefined behaviour. These have no rules of their own, so the built-in one must break.
// Each keeps the result, because the compiler leaves out what nobody uses.

CONTRACT(signed_overflow) { INT(int, x, 0, INT_MAX); CALL(r, x + 1); }
CONTRACT(min_by_minus_one) { INT(int, a, INT_MIN, INT_MAX); INT(int, b, -1, 1); REQUIRES("not zero", b != 0); CALL(r, a / b); }
CONTRACT(remainder_of_min) { INT(int, a, INT_MIN, INT_MAX); INT(int, b, -1, 1); REQUIRES("not zero", b != 0); CALL(r, a % b); }
CONTRACT(by_zero) { INT(int, a, -100, 100); INT(int, b, -100, 100); CALL(r, a / b); }
CONTRACT(shift_too_far) { INT(int, n, 0, 32); CALL(r, 1u << n); }
CONTRACT(shift_negative) { INT(int, n, -1, 31); CALL(r, 1u >> n); }
CONTRACT(abs_of_min) { INT(int, x, INT_MIN, INT_MAX); CALL(r, abs(x)); }
CONTRACT(double_to_int) { DOUBLE(x, 0, 1e10); CALL(r, (int)x); }

static int uninitialised(int x) { int y; if (x > 0) y = x; return y; }
CONTRACT(uninitialised) { INT(int, x, 0, 100); CALL(r, uninitialised(x)); }

static int off_by_one(const int *xs, size_t n) { int s = 0; for (size_t i = 0; i <= n; i++) s += xs[i]; return s; }
CONTRACT(off_by_one) { INTS(int, xs, n, 4, 0, 10); CALL_VOID(off_by_one(xs, n)); }

static int no_memory(int x) { int *p = malloc(sizeof *p); *p = x; x = *p; free(p); return x; }
CONTRACT(no_memory) { INT(int, x, 0, 5); CALL_VOID(no_memory(x)); }

static int after_free(int x) { int *p = malloc(sizeof *p); if (!p) return 0; *p = x; free(p); return *p; }
CONTRACT(after_free) { INT(int, x, 0, 5); CALL_VOID(after_free(x)); }

static void twice(int x) { char *p = malloc(4); free(p); if (x == 3) free(p); }
CONTRACT(freed_twice) { INT(int, x, 0, 5); CALL_VOID(twice(x)); }

static void overlap(int n) { char b[16] = "abcdefgh"; memcpy(b + n, b, 4); }
CONTRACT(overlap) { INT(int, n, 4, 8); REQUIRES("not four", n != 4); CALL_VOID(overlap(n - 4)); }

static size_t no_end(int x) { char b[4] = "abc"; if (x == 2) b[3] = 'd'; return strlen(b); }
CONTRACT(no_end) { INT(int, x, 0, 5); CALL(r, no_end(x)); }

// Ending the program is a failure, too. The input is next to no number in the code.
static int leave(int x) { if ((x ^ 5921370) == 3052011) exit(0); return x; }
CONTRACT(leaves) { INT(int, x, 0, 100000000); CALL(r, leave(x)); }
static int stop(int x) { if ((x ^ 5921370) == 3052011) abort(); return x; }
CONTRACT(stops) { INT(int, x, 0, 100000000); CALL(r, stop(x)); }
// Taking away much more than is there does not end up inside again, although the address would.
static int around(int x) { int a[2] = {1, 2}; int *p = &a[1]; if (x == 3) p = p + (size_t)-1; return *p; }
CONTRACT(around) { INT(int, x, 0, 5); CALL(r, around(x)); }
static int quit(int x) { if ((x ^ 5921370) == 3052011) _Exit(0); return x; }
CONTRACT(quits) { INT(int, x, 0, 100000000); CALL(r, quit(x)); }

// An address that nobody reads or writes can still be undefined. The input is next to no number in the code.
static int hit(int x) { return (x ^ 5921370) == 3052011; }
struct Node { int value, next; struct { int deep[3]; } in; };
static int *link_of(struct Node *n) { return &n->next; }
static int no_node(int x) { struct Node n = {1, 2, {{0}}}; struct Node *at[2] = {&n, NULL}; return link_of(at[hit(x)]) != NULL; }
CONTRACT(no_node) { INT(int, x, 0, 100000000); CALL(r, no_node(x)); }
static int *deep_in(struct Node *n, int i) { return &n->in.deep[i]; }
static int no_node_deep(int x) { struct Node n = {1, 2, {{0}}}; struct Node *at[2] = {&n, NULL}; return deep_in(at[hit(x)], 1) != NULL; }
CONTRACT(no_node_deep) { INT(int, x, 0, 100000000); CALL(r, no_node_deep(x)); }
static int far_item(int x) { int a[4] = {1, 2, 3, 4}; int *p = &a[hit(x) * 1000]; return p != a; }
CONTRACT(far_item) { INT(int, x, 0, 100000000); CALL(r, far_item(x)); }
static const int prices[4] = {5, 7, 9, 12};
static const int *price_at(int i) { return &prices[i]; }
static int far_price(int x) { return price_at(hit(x) * 5) != prices; }
CONTRACT(far_price) { INT(int, x, 0, 100000000); CALL(r, far_price(x)); }
static int far_member(int x) { struct Node a[4] = {{1, 2, {{0}}}}; int *p = &a[hit(x) * 4].next; return p != &a[0].next; }
CONTRACT(far_member) { INT(int, x, 0, 100000000); CALL(r, far_member(x)); }
static int next_free(int x) { int a[4] = {0}; int n = 4 + hit(x); int *p = &a[n++]; return p != a; }
CONTRACT(next_free) { INT(int, x, 0, 100000000); CALL(r, next_free(x)); }

// A parameter ends with the call, too.
static int *kept;
static void keep(int *p) { kept = p; }
static void keep_own(int v) { keep(&v); }
static int own_later(int x) { int ok = 5; kept = &ok; if (hit(x)) keep_own(5); return *kept - 5; }
CONTRACT(own_later) { INT(int, x, 0, 100000000); CALL(r, own_later(x)); }
struct Item { int price, count; };
static void keep_price(struct Item a) { keep(&a.price); }
static int price_later(int x) { struct Item one = {77, 1}; int none = 77; kept = &none; if (hit(x)) keep_price(one); return *kept - 77; }
CONTRACT(price_later) { INT(int, x, 0, 100000000); CALL(r, price_later(x)); }
static int sign_of_infinity(int x) { return hit(x) && isinf(-INFINITY) < 0; }
CONTRACT(sign_of_infinity) { INT(int, x, 0, 100000000); CALL(r, sign_of_infinity(x)); ENSURES("zero", r == 0); }
