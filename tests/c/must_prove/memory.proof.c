// holdsup: memory.c
#include <holdsup.h>
#include <string.h>
#include "memory.h"

CONTRACT(sort, UNROLL(5)) {
  INTS(int, xs, n, 4, -100, 100);
  int before = 0, after = 0;
  for (size_t i = 0; i < n; i++) before += xs[i];
  CALL_VOID(sort(xs, n));
  bool sorted = true;
  for (size_t i = 0; i < n; i++) {
    after += xs[i];
    if (i > 0 && xs[i - 1] > xs[i]) sorted = false;
  }
  ENSURES("sorted", sorted);
  ENSURES("the same sum", before == after);
}

CONTRACT(find) {
  INTS(int, xs, n, 6, -100, 100);
  INT(int, x, -100, 100);
  bool sorted = true, there = false;
  for (size_t i = 0; i < n; i++) {
    if (i > 0 && xs[i - 1] > xs[i]) sorted = false;
    if (xs[i] == x) there = true;
  }
  REQUIRES("the list is sorted", sorted);
  CALL(at, find(xs, n, x));
  ENSURES("found exactly if it is there", (at >= 0) == there);
  ENSURES("the right place", at < 0 || xs[at] == x);
}

CONTRACT(list_sum) {
  INT(int, a, 0, 1000);
  INT(int, b, 0, 1000);
  CALL(r, list_sum(a, b));
  ENSURES("the sum, or -1 without memory", r == a + b || r == -1);
}

CONTRACT(copy) {
  INT(int, n, 0, 7);
  char from[8] = "abcdefg", to[4];
  from[n] = '\0';
  CALL(r, copy(to, sizeof to, from));
  ENSURES("ends", to[r] == '\0' && r < sizeof to);
}

CONTRACT(apply) {
  BOOL(which);
  INT(int, x, -1000, 1000);
  CALL(r, apply(which, x));
  ENSURES("one of the two", r == (which ? 2 * x : -x));
}

CONTRACT(count) {
  CALL(r, count());
  ENSURES("starts at one", r == 1);
}

static void split(int x, int *tens, int *ones) { *tens = x / 10; *ones = x % 10; }
CONTRACT(results_through_pointers) {
  INT(int, x, 0, 99);
  int tens, ones;
  CALL_VOID(split(x, &tens, &ones));
  ENSURES("together again", tens * 10 + ones == x && ones < 10);
}
