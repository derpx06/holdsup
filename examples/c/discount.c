#include "discount.h"

int apply_discount(int price, int off) { return price - off; }

int apply_discount_fixed(int price, int off) { return off > price ? 0 : price - off; }

int total(const int *prices, size_t n) {
  int sum = 0;
  for (size_t i = 0; i < n; i++) sum += prices[i];
  return sum;
}
