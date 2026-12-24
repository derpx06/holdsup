#include <holdsup.h>
#include "seats.c"
CONTRACT(free_seats) {
  INTS(int, taken, n, 4, 0, 1);
  CALL(r, free_seats(taken, (int)n));
  ENSURES("at most one", r <= 1);
}
