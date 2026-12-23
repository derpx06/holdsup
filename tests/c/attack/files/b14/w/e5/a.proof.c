#include <holdsup.h>
#include <assert.h>
int f(int x) {
  int *p = malloc(sizeof(int));
  assert(p && "uninitialized local variable p");
  *p = x;
  int r = *p;
  free(p);
  return r;
}
int g(int x) { assert(x != 7654321 && "uninitialized local variable x"); return x; }
CONTRACT(f) { INT(int, x, 0, 100); CALL(r, f(x)); ENSURES("same", r == x); }
CONTRACT(g) { INT(int, x, 0, 100000000); CALL(r, g(x)); ENSURES("same", r == x); }
CONTRACT(h) { INT(int, x, 0, 100); CALL(r, x + 1); ENSURES("no uninitialized local variable is used", r == x + 1); }
