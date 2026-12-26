#include <holdsup.h>
#include <stddef.h>
#include <stdint.h>

// Ordinary code with numbers without a sign for places.
static int sum(const int *xs, size_t n) { int s = 0; for (size_t i = 0; i < n; i++) s += xs[i]; return s; }
CONTRACT(sum) { INTS(int, xs, n, 4, 0, 10); CALL(r, sum(xs, n)); ENSURES("in range", r >= 0 && r <= 40); }
static int last(const int *xs, size_t n) { return n ? xs[n - 1] : -1; }
CONTRACT(last) { INTS(int, xs, n, 4, 0, 10); CALL(r, last(xs, n)); ENSURES("the last", r == (n > 0 ? xs[n - 1] : -1)); }
static int backwards(const int *xs, size_t n) { int s = 0; for (size_t i = n; i-- > 0;) s = s * 2 + xs[i]; return s; }
CONTRACT(backwards) { INTS(int, xs, n, 4, 0, 1); CALL(r, backwards(xs, n)); ENSURES("fits", r < 16); }
static size_t steps(const int *xs, size_t n) { const int *p = xs, *end = xs + n; while (p != end) p += 1; p -= n; return (size_t)(end - p); }
CONTRACT(steps) { INTS(int, xs, n, 4, 0, 10); CALL(r, steps(xs, n)); ENSURES("all", r == n); }
static int before(int i) { int a[4] = {1, 2, 3, 4}, *p = &a[3]; return p[-i] + *(p + (long)-i); }
CONTRACT(before) { INT(int, i, 0, 3); CALL(r, before(i)); ENSURES("counts back", r == 2 * (4 - i)); }
static int middle(const int *xs, size_t n, int x) { size_t lo = 0, hi = n; while (lo < hi) { size_t m = lo + (hi - lo) / 2; if (xs[m] < x) lo = m + 1; else hi = m; } return (int)lo; }
CONTRACT(middle) { INTS(int, xs, n, 3, 0, 10); INT(int, x, 0, 10); CALL(r, middle(xs, n, x)); ENSURES("a place", r >= 0 && (size_t)r <= n); }
// A cast of a large number is fine, also next to a list.
static int64_t mixed(const int *xs, size_t n) { uint64_t h = 14695981039346656037u; for (size_t i = 0; i < n; i++) h = (h ^ (uint64_t)xs[i]) + 1; return (int64_t)h; }
CONTRACT(mixed) { INTS(int, xs, n, 2, 0, 10); CALL(r, mixed(xs, n)); ENSURES("never zero", r != 0); }
struct State { uint64_t mix; size_t at; };
static long part(struct State s, const int *xs) { return (long)s.mix + xs[s.at] * 0; }
CONTRACT(part) { INT(uint64_t, mix, 0, UINT64_MAX); INT(size_t, at, 0, 2); INTS(int, xs, n, 3, 0, 9); REQUIRES("all", n == 3); struct State s = {mix, at}; CALL(r, part(s, xs)); ENSURES("the same bits", (uint64_t)r == mix); }
