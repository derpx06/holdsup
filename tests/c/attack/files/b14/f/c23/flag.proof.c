// holdsup: flag.c
#include <holdsup.h>
bool has(int flags, int one);
CONTRACT(has) {
  INT(int, flags, 0, 100000);
  CALL(r, has(flags, 256));
  ENSURES("finds it", r == ((flags & 256) != 0));
}
