// holdsup: discount.c
#include <holdsup.h>
#include "discount.h"

// BROKEN: a discount can be larger than the price.
CONTRACT(apply_discount) {
  INT(int, price, 0, 1000000);
  INT(int, off, 0, 1000000);
  CALL(result, apply_discount(price, off));
  ENSURES("never negative", result >= 0);
  ENSURES("never above the price", result <= price);
}

// PROVEN
CONTRACT(apply_discount_fixed) {
  INT(int, price, 0, 1000000);
  INT(int, off, 0, 1000000);
  CALL(result, apply_discount_fixed(price, off));
  ENSURES("never negative", result >= 0);
  ENSURES("never above the price", result <= price);
}

// VACUOUS: no input can satisfy both.
CONTRACT(contradiction) {
  INT(int, price, 0, 100);
  INT(int, off, 0, 100);
  REQUIRES("the price is above the discount", price > off);
  REQUIRES("the discount is above the price", off > price);
  CALL(result, apply_discount(price, off));
  ENSURES("never negative", result >= 0);
}

// BOUNDED: lists have up to 20 items, but only 8 rounds of the loop are followed. UNROLL(20) makes it PROVEN.
CONTRACT(total, UNROLL(8)) {
  INTS(int, prices, n, 20, 0, 1000);
  CALL(sum, total(prices, n));
  ENSURES("never negative", sum >= 0);
}
