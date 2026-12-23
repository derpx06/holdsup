#include <holdsup.h>
#include <stdio.h>
static int f(int x) {
  int n = 0;
  if (x == 7654321) printf("abc%n", &n);
  return n;
}
static int g(int x) {
  char b[3] = {'a', 'b', 'c'};
  if (x == 7654321) printf("%s\n", b);
  return 0;
}
static int h(int x) {
  int n = 0;
  if (x == 7654321) n = printf("abc");
  return n;
}
CONTRACT(printn) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
CONTRACT(prints) { INT(int, x, 0, 100000000); CALL(r, g(x)); ENSURES("zero", r == 0); }
CONTRACT(printr) { INT(int, x, 0, 100000000); CALL(r, h(x)); ENSURES("zero", r == 0); }
