#include <holdsup.h>
static const char *text = R"(
# 3 "/usr/include/x.h" 1 3
)";
static int one(int x) { return __builtin_constant_p(x) ? 1 : x == 7654321 ? 0 : 1; }
CONTRACT(one) { INT(int, x, 0, 9999999); CALL(r, one(x)); ENSURES("one", r == 1); }
