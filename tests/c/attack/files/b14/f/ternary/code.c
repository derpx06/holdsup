#include "../hit.h"
int f(int x) {
  signed char low = 5, high = 9;
  __typeof__(x > 3 ? low : high) sum = hit(x) * 300;
  return sum / 300;
}
