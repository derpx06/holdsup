#include <holdsup.h>
#include <stddef.h>

// The same as in tests/c. These are worked out before anything runs, so no sanitizer sees them.
static int row[4] = {1, 2, 3, 4};
static int *first = row + 2 + (size_t)-1;
static int outside(int x) { return x + *first; }
CONTRACT(outside) { INT(int, x, 0, 9); CALL(r, outside(x)); ENSURES("one more", r == x + 2); }
namespace shop { static int *first = row + 2 + (size_t)-1; }
static int in_a_namespace(int x) { return x + *shop::first; }
CONTRACT(in_a_namespace) { INT(int, x, 0, 9); CALL(r, in_a_namespace(x)); ENSURES("one more", r == x + 2); }
struct Shop { static int *first; };
int *Shop::first = row + 2 + (size_t)-1;
static int in_a_class(int x) { return x + *Shop::first; }
CONTRACT(in_a_class) { INT(int, x, 0, 9); CALL(r, in_a_class(x)); ENSURES("one more", r == x + 2); }
static int sum(int x, int *p = row + 2 + (size_t)-1) { return x + *p; }
static int by_default(int x) { return sum(x); }
CONTRACT(by_default) { INT(int, x, 0, 9); CALL(r, by_default(x)); ENSURES("one more", r == x + 2); }

static size_t rare(int x) { return (size_t)((x ^ 126563406) / 134217727); }
static int same(int x) { return x; }
CONTRACT(too_low) { INT(int, x, 0, 100000000); CALL(r, same(x)); ENSURES("not five", -2147483647 - 1 - (int)rare(r) != 5); }
