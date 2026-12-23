#include <holdsup.h>
struct f { unsigned long left : 33; };
static unsigned long drain(int x) { struct f s = {0}; unsigned long n = 0; s.left = x; while (s.left - 3 < 100) { n++; if (n > 5) break; } return n; }
CONTRACT(slow) { INT(int, x, 0, 5); CALL(r, drain(x)); ENSURES("ok", r <= 6); }
