#include <holdsup.h>
#include <string.h>

// An attribute that changes where the parts of a struct are.
static bool rare(int x) { return (x ^ 5921370) == 3052011; }
#define F(name, ...) static long name(int x) { if (rare(x)) { __VA_ARGS__ } return 0; }

struct __attribute__((packed)) Tight { char a; int b; };
F(packed, struct Tight t = {1, 2}; return sizeof t - 5 + (t.b - 2);)
CONTRACT(packed) { INT(int, x, 0, 100000000); CALL(r, packed(x)); ENSURES("zero", r == 0); }
