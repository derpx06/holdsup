#include <holdsup.h>

// As in ../../c/must_break/inside_arrays.proof.c, through a reference and in a class.
static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }

struct Order { int items[2]; int paid; };
static int read(const Order &o, int i) { return o.items[i]; }
CONTRACT(reads) { INT(int, x, 0, 100000000); Order o = {{1, 2}, 3}; CALL(r, read(o, hit(x) * 2)); (void)r; }

static void put(Order &o, int i) { o.items[i] = 5; }
CONTRACT(writes) { INT(int, x, 0, 100000000); Order o = {{1, 2}, 3}; CALL_VOID(put(o, hit(x) * 2)); }

static int follow(const Order *o, int i) { return o->items[i]; }
CONTRACT(pointer) { INT(int, x, 0, 100000000); Order o = {{1, 2}, 3}; CALL(r, follow(&o, hit(x) * 2)); (void)r; }
