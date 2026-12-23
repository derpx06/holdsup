#include "../hit.h"
int f(int x) {
  int limit = hit(x) * 5;
  int limits[4] = {[0 ... 3] = limit};
  return limits[1];
}
