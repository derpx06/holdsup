#include "../hit.h"
enum Level : unsigned { LOW, HIGH };
int f(int x) {
  Level now = LOW;
  return hit(x) * (now - 1 > 0);
}
