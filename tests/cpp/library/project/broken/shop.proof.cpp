// holdsup: shop.cpp
#include <holdsup.h>
#include "shop.h"

CONTRACT(discounted) {
  INT(int, price, 0, 1000000);
  INT(int, off, 0, 1000000);
  CALL(result, discounted(price, off));
  ENSURES("never negative", result >= 0);
  ENSURES("never above the price", result <= price);
}
