#include <holdsup.h>
#include "stock.cpp"
CONTRACT(left) { INT(int, x, 0, 100000000); CALL(r, left(x)); ENSURES("the stock stays", r == 5); }
