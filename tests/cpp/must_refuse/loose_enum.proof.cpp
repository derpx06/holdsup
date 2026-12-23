#include <holdsup.h>

static bool rare(int x) { return (x ^ 5921370) == 3052011; }

enum Loose { LOW, HIGH = 3000000000u };
static bool below(int x) { return rare(x) ? HIGH > 0 : false; }
CONTRACT(loose) { INT(int, x, 0, 100000000); CALL(r, below(x)); ENSURES("no", !r); }
