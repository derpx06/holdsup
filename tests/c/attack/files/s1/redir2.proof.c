// holdsup: redir2.b.c
#include <holdsup.h>
int __REDIRECT(three, (int x), two);
static int f(int x) { return x == 7654321 ? three(x) : 0; }
CONTRACT(redir2) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
