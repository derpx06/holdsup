#include <holdsup.h>
#include <math.h>

static int rounded(double x) { return (int)sin(x); }

CONTRACT(rounded) {
  DOUBLE(x, 0, 1);
  CALL(result, rounded(x));
  ENSURES("never negative", result >= 0);
}
