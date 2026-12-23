#include <holdsup.h>
CONTRACT(good) { INT(int, x, 0, 9); CALL(r, x + 1); ENSURES("more", r > x); }
#ifdef WITH_TAX
CONTRACT(tax) { INT(int, x, 0, 9); CALL(r, x + 1); ENSURES("less", r < x); }
#endif
