#include "../hit.h"
enum Id : long { NONE, BIG = 5000000000 };
int f(int x) {
  Id id = BIG;
  long next = id + 1;
  return hit(x) * (next > 4000000000);
}
