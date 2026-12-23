#include <holdsup.h>
#include <assert.h>

// Compilers choose which side comes first. gcc and clang even choose differently.
static int count = 1;
static int next(void) { count += 1; return count; }
static int set(int *p) { *p = 5; return 1; }
static int add(int a, int b) { return a * 10 + b; }
struct Pair { int a, b; };

CONTRACT(global_first) { INT(int, x, 0, 5); CALL(r, count * 10 + next()); ENSURES("one of them", r == 22 || x > 9); }
CONTRACT(two_calls) { INT(int, x, 0, 5); CALL(r, add(next(), next())); ENSURES("in order", r == 23 || x > 9); }
static int by_pointer(int x) { return x + set(&x); }
CONTRACT(by_pointer) { INT(int, x, 0, 4); CALL(r, by_pointer(x)); ENSURES("new value", r == 6); }
static int in_index(int x) { int a[3] = {x, x, x}; int i = 0; a[i] = set(&i) - 1; return a[0]; }
CONTRACT(in_index) { INT(int, x, 1, 4); CALL(r, in_index(x)); ENSURES("zero", r == 0); }
static int in_braces(int x) { struct Pair p = {next(), next()}; return p.b - p.a + x; }
CONTRACT(in_braces) { INT(int, x, 0, 4); CALL(r, in_braces(x)); ENSURES("one", r == 1 + x); }
static int compound(int x) { count = x; count += next(); return count; }
CONTRACT(compound) { INT(int, x, 0, 4); CALL(r, compound(x)); ENSURES("old value", r == 2 * x + 1); }

// With NDEBUG, nothing is set.
static int needed(int x) { int r = x; assert(set(&r)); return r; }
CONTRACT(needed_assert) { INT(int, x, 0, 4); CALL(r, needed(x)); ENSURES("five", r == 5); }
