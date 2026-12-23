#include <holdsup.h>
static int id(int x) { return x; }
#ifdef WITH_TAX
CONTRACT(tax) { INT(int, x, 0, 9); CALL(r, id(x)); ENSURES("wrong", r == 5); }
#endif
