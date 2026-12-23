#include <holdsup.h>
enum state { IDLE, BUSY };
static bool valid(enum state s) { return s >= IDLE && s <= BUSY; }
static bool below(enum state a, enum state b) { return a - b < 0; }
CONTRACT(below) { INT(int, a, 0, 1); INT(int, b, 0, 1); CALL(r, below((enum state)a, (enum state)b)); ENSURES("order", r == (a < b)); }
