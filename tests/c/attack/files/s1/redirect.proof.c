#include <holdsup.h>
static int one(int x) { return 0; }
int two(int x) { return 1; }
int __REDIRECT(three, (int x), two);
int three(int x) ;
static int f(int x) { return x == 7654321 ? three(x) : 0; }
CONTRACT(redirect) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
