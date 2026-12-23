#include <holdsup.h>
enum level { LOW, MID, HIGH };
static unsigned steps(enum level from) {
  unsigned n = 0;
  for (enum level l = from; l >= LOW; l--) n++;
  return n;
}
CONTRACT(steps) { INT(int, from, 0, 2); CALL(r, steps((enum level)from)); ENSURES("at most three", r <= 3); }
