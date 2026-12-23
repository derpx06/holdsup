#include "../hit.h"
struct item { int price, count; };
static int *price_of(struct item a) { return &a.price; }
static void other(int a, int b, int c) { (void)a, (void)b, (void)c; }
int f(int x) {
  struct item one = {77, 1};
  int none = 77;
  int *from[2] = {&none, price_of(one)};
  other(1, 2, 3);
  return *from[hit(x)] - 77;
}
