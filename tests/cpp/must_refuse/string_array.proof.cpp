#include <holdsup.h>

static int f(int x) { char s[4] = "abc"; return x + s[3]; }
CONTRACT(string_array) { INT(int, x, 0, 5); CALL(r, f(x)); ENSURES("same", r == x); }
