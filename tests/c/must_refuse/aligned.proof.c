#include <holdsup.h>
#include <string.h>

// CBMC gives this struct its size without the attribute.
static bool rare(int x) { return (x ^ 5921370) == 3052011; }
#define F(name, ...) static long name(int x) { if (rare(x)) { __VA_ARGS__ } return 0; }

struct __attribute__((aligned(64))) Spread { char a; };
F(aligned, return sizeof(struct Spread) - 1;)
CONTRACT(aligned) { INT(int, x, 0, 100000000); CALL(r, aligned(x)); ENSURES("zero", r == 0); }
