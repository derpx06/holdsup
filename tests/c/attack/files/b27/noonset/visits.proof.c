#include <holdsup.h>
#include "visits.c"
CONTRACT(last_at_noon) {
  INTS(int, times, n, 4, 0, 100000000);
  REQUIRES("there is a visit", n > 0);
  CALL(r, last_at_noon(times, n));
  ENSURES("never at noon", r == 0);
}
