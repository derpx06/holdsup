// holdsup: two_meanings.c
#include <holdsup.h>

// The other file has another idea of both.
struct Size { int width; int height; };
extern struct Size size;
CONTRACT(two_meanings) { INT(int, x, 0, 5); CALL(r, size.width + x); ENSURES("one", r == 1 + x); }
