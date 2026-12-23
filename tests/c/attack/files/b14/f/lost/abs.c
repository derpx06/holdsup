#include "contracts.h"
int distance(int a, int b) {
  int d = a - b;
  ENSURES("positive", d >= 0);
  return d;
}
