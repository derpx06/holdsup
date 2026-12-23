#include <holdsup.h>

// What a global variable starts with depends on which one is ready first. The prover has them in another order.
struct Size { int v; Size(int x) : v(x) {} };
static Size width(5);
static int doubled = width.v * 2;
static int seed = 21;
static int compute() { return seed; }
static int base = compute();
CONTRACT(of_object) { INT(int, x, 0, 100); CALL(r, x + doubled); ENSURES("ten more", r == x + 10); }
CONTRACT(of_call) { INT(int, x, 0, 100); CALL(r, x + base); ENSURES("more", r == x + 21); }
