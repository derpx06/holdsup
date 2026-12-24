#include <holdsup.h>
#include "clear.c"
CONTRACT(marks) {
  INT(int, start, 0, 100000000);
  INT(int, n, 1, 4);
  CALL(r, marks(start, n));
  ENSURES("never the test account", r == 0);
}
