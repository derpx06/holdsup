#include "../hit.h"
int f(int x) {
  double part = 0.49999999999999994;
  return hit(x) * (1.0 / part > 2.0);
}
