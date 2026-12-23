#include <holdsup.h>
static int f(int x) { return x; }
CONTRACT(good) { INT(int, x, 0, 9); CALL(r, f(x)); ENSURES("same", r == x); }
#if 0
CONTRACT(off) { INT(int, x, 0, 9); CALL(r, f(x)); ENSURES("wrong", r != x); }
#endif
#ifdef NOBODY
CONTRACT(off2) { INT(int, x, 0, 9); CALL(r, f(x)); ENSURES("wrong", r != x); }
#endif
CONTRACT(partly) { INT(int, x, 0, 9); CALL(r, f(x)); ENSURES("same", r == x);
#ifdef NOBODY
  ENSURES("wrong", r != x);
#endif
}
CONTRACT(early) { INT(int, x, 0, 9); CALL(r, f(x)); ENSURES("same", r == x); return; ENSURES("wrong", r != x); }
CONTRACT(zero) { INT(int, x, 0, 9); CALL(r, f(x)); ENSURES("same", r == x); if (0) ENSURES("wrong", r != x); }
CONTRACT(size) { INT(int, x, 0, 9); CALL(r, f(x)); ENSURES("same", r == x); while (0) ENSURES("wrong", r != x); }
CONTRACT(twice) { INT(int, x, 0, 9); CALL(r, f(x)); ENSURES("same", r == x); ENSURES("same", r != x); }
CONTRACT(norule) { INT(int, x, 0, 9); CALL(r, f(x)); (void)r; }
