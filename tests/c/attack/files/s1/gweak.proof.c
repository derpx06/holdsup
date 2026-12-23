// holdsup: gweak.b.c
#include <holdsup.h>
int three(int x);
__glibc_macro_warning1(redefine_extname three two)
int three(int x);
static int f(int x) { return x == 7654321 ? three(x) : 0; }
CONTRACT(gweak) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
