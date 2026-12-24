#include <holdsup.h>
#include "price.cpp"
CONTRACT(price) {
  INT(int, day, 0, 63);
  CALL(r, shop::price(day));
  ENSURES("always the same", r == 100);
}
