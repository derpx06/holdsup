#include <holdsup.h>
namespace shop { const int rate = 2; }
#include "rate.cpp"
CONTRACT(price) { INT(int, x, 0, 100); CALL(r, shop::price(x)); ENSURES("two more", r == x + 2); }
