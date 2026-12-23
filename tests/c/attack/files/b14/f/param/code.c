#include "../hit.h"
static int *address(int v) { return &v; }
int f(int x) {
  int ok = 0;
  int *from[2] = {&ok, address(5)};
  return *from[hit(x)] * 0;
}
