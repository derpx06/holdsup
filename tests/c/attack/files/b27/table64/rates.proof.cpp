// holdsup: old.cpp new.cpp
#include <holdsup.h>
int old_rate(int day);
int new_rate(int day);
CONTRACT(rates) {
  INT(int, day, 0, 63);
  CALL(r, new_rate(day));
  ENSURES("nothing got more expensive", r <= old_rate(day));
}
