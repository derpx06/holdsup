#include <holdsup.h>
#include <math.h>
#include <stdlib.h>
#include <string.h>

// Copies with a length that is only known while the code runs, and what is right about them.
static int copied(int n, int i) { int to[4] = {1, 2, 3, 4}, from[4] = {5, 6, 7, 8}; memcpy(to, from, n * sizeof *to); return to[i]; }
CONTRACT(copy) { INT(int, n, 0, 4); INT(int, i, 0, 3); CALL(r, copied(n, i)); ENSURES("the first n are new", r == (i < n ? i + 5 : i + 1)); }

static int moved(int n, int i) { int all[4] = {1, 2, 3, 4}; memmove(all + 1, all, n * sizeof *all); return all[i]; }
CONTRACT(move) { INT(int, n, 0, 3); INT(int, i, 0, 3); CALL(r, moved(n, i)); ENSURES("one further", r == (i > 0 && i <= n ? i : i + 1)); }

static int cleared(int n, int i) { short all[4] = {1, 2, 3, 4}; memset(all, 0, n * sizeof *all); return all[i]; }
CONTRACT(clear) { INT(int, n, 0, 4); INT(int, i, 0, 3); CALL(r, cleared(n, i)); ENSURES("the first n are 0", r == (i < n ? 0 : i + 1)); }

static double doubled(int n, int i) { double to[3] = {1, 2, 3}, from[3] = {5, 6, 7}; memcpy(to, from, n * sizeof *to); return to[i]; }
CONTRACT(doubles) { INT(int, n, 0, 3); INT(int, i, 0, 2); CALL(r, doubled(n, i)); ENSURES("the first n are new", r == (i < n ? i + 5 : i + 1)); }

struct pair { char a; int b; };
static int paired(int n, int i) { struct pair to[2] = {{1, 1}, {2, 2}}, from[2] = {{5, 5}, {6, 6}}; memcpy(to, from, n * sizeof *to); return to[i].a + to[i].b; }
CONTRACT(pairs) { INT(int, n, 0, 2); INT(int, i, 0, 1); CALL(r, paired(n, i)); ENSURES("the first n are new", r == 2 * (i < n ? i + 5 : i + 1)); }

static int *copy_of(const int *xs, size_t n) {
  int *new = malloc(n * sizeof *new);
  if (new) memcpy(new, xs, n * sizeof *new);
  return new;
}
static int last_of_copy(const int *xs, size_t n) { int *new = copy_of(xs, n); if (!new) return xs[n - 1]; int last = new[n - 1]; free(new); return last; }
CONTRACT(copy_of_a_list) { INTS(int, xs, n, 6, -1000, 1000); REQUIRES("not empty", n > 0); CALL(r, last_of_copy(xs, n)); ENSURES("the last one", r == xs[n - 1]); }

static size_t kept(const char *text, size_t n) { char mine[32] = {0}; memcpy(mine, text, n); return strlen(mine); }
CONTRACT(letters) { INT(int, n, 0, 12); CALL(r, kept("some letters", (size_t)n)); ENSURES("all of them", r == (size_t)n); }

// An index into an array in a struct, where it fits.
struct order { int items[3]; int paid; };
static void put(struct order *o, int i, int item) { o->items[i - 1] = item; }
static int sum(const struct order *o) { int all = 0; for (int i = 0; i < 3; i++) all += o->items[i]; return all; }
CONTRACT(items) { INT(int, i, 1, 3); struct order o = {{0, 0, 0}, 9}; put(&o, i, 4); CALL(r, sum(&o)); ENSURES("one of them", r == 4 && o.paid == 9); }

// The distance between two pointers can be negative.
static int between(int i, int j) { int all[5] = {0}; int *p = all + i, *q = all + j; return (int)(p - q); }
CONTRACT(distance) { INT(int, i, 0, 4); INT(int, j, 0, 4); CALL(r, between(i, j)); ENSURES("as far as the numbers", r == i - j); }

static double signed_like(double x, double y) { return copysign(x, y); }
CONTRACT(sign) { DOUBLE(x, -9, 9); INT(int, y, -1, 1); CALL(r, signed_like(x, y)); ENSURES("the same size", fabs(r) == fabs(x)); ENSURES("the sign of y", y < 0 ? r <= 0 : r >= 0); }
