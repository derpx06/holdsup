#include <holdsup.h>
#include <string.h>

// Neither CBMC nor clang knows this attribute. gcc stores the number the other way round.
static bool rare(int x) { return (x ^ 5921370) == 3052011; }
#define F(name, ...) static long name(int x) { if (rare(x)) { __VA_ARGS__ } return 0; }

struct __attribute__((
    scalar_storage_order("big-endian"))) Swapped { int a; };
F(swapped, struct Swapped s; s.a = 1; int n; memcpy(&n, &s, 4); return n - 1;)
CONTRACT(swapped) { INT(int, x, 0, 100000000); CALL(r, swapped(x)); ENSURES("zero", r == 0); }
