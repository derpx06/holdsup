#include "../hit.h"
static const int prices[4] = {5, 7, 9, 12};
static const int *price_at(int i) { return &prices[i]; }
int f(int x) {
  const int *p = price_at(hit(x) * 9);
  return p == 0;
}
