#include <holdsup.h>
#include "abs.c"
CONTRACT(distance) {
  INT(int, a, 0, 1000);
  INT(int, b, 0, 1000);
  CALL(r, distance(a, b));
  ENSURES("never negative", r >= 0);
}
