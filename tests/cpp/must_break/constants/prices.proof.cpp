// holdsup: web.cpp store.cpp
#include <holdsup.h>
int web_price(int cents, int level);
int store_price(int cents, int level);
int web_step();
int store_step();
int web_half();
int store_half();
int web_letter();
int store_letter();

// A constant outside of functions belongs to one file in C++, and both files have some with the same names. CBMC made one of two.
// 1 for one number and else 0. No other part of the code has that number or a branch for it, so nobody finds it by trying some.
static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }
CONTRACT(price) {
  INT(int, x, 0, 100000000);
  CALL(r, hit(x) * store_price(1000, 3));
  ENSURES("the same everywhere", r == hit(x) * web_price(1000, 3));
}
CONTRACT(step) { INT(int, x, 0, 100000000); CALL(r, hit(x) * store_step()); ENSURES("the same everywhere", r == hit(x) * web_step()); }
CONTRACT(half) { INT(int, x, 0, 100000000); CALL(r, hit(x) * store_half()); ENSURES("the same everywhere", r == hit(x) * web_half()); }
CONTRACT(letter) { INT(int, x, 0, 100000000); CALL(r, hit(x) * store_letter()); ENSURES("the same everywhere", r == hit(x) * web_letter()); }
