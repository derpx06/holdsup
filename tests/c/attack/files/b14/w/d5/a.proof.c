// holdsup: b.c
#include <holdsup.h>
int g(int);
CONTRACT(good) { INT(int, x, 0, 9); CALL(r, g(x)); ENSURES("more", r == x + 1); }
