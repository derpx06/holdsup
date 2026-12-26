#include <holdsup.h>
#include <stddef.h>

// 1 only for 7654321, which no number in the code leads to.
static size_t rare(int x) { return (size_t)((x ^ 126563406) / 134217727); }
static int same(int x) { return x; }

// A rule that isn't defined itself says nothing.
CONTRACT(too_far) { INT(int, x, 0, 100000000); INTS(int, xs, n, 3, 0, 9); REQUIRES("all", n == 3); CALL_VOID(same(x)); ENSURES("positive", (xs + 1)[0 - rare(x)] >= 0); }
CONTRACT(too_low) { INT(int, x, 0, 100000000); CALL(r, same(x)); ENSURES("not five", -2147483647 - 1 - (int)rare(r) != 5); }

// The first value of a variable is worked out before anything runs, so no sanitizer sees this.
static int row[4] = {1, 2, 3, 4};
static int *first = row + 2 + (size_t)-1;
static int outside(int x) { return x + *first; }
CONTRACT(outside) { INT(int, x, 0, 9); CALL(r, outside(x)); ENSURES("one more", r == x + 2); }
static int inside(int x) { static int *own = row + 2 + (size_t)-1; return x + *own; }
CONTRACT(inside) { INT(int, x, 0, 9); CALL(r, inside(x)); ENSURES("one more", r == x + 2); }
static int *all[2] = {row, &(row + 2)[(size_t)-1]};
static int in_a_list(int x) { return x + *all[1]; }
CONTRACT(in_a_list) { INT(int, x, 0, 9); CALL(r, in_a_list(x)); ENSURES("one more", r == x + 2); }
