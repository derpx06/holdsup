#include "../hit.h"
int f(int x) {
  int a[4] = {1, 2, 3, 4};
  int *p = &a[hit(x) * 1000];
  return p == 0;
}
