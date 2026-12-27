#include <holdsup.h>
#include <stdlib.h>

// The same as in tests/c.
static int rare(int x) { return (x ^ 126563406) / 134217727; } // 1 only for 7654321
static int same(int x) { return x; }
typedef int (*step)(int);
struct Command { int id; step run; };
static const step table[2] = {same, same};
static const Command commands[2] = {{1, same}, {2, same}};
static const int k[1] = {1};
struct Pair { int a[2]; int b[2]; };
static int before_row(int x) { int m[2][3] = {{0, 0, 0}, {0, 0, 0}}; m[1][0 - rare(x)] = 7; return m[0][2]; }
CONTRACT(before_row) { INT(int, x, 0, 100000000); CALL(r, before_row(x)); ENSURES("no", r == 0); }
static int before_member(int x) { Pair s = {{0, 0}, {0, 0}}; s.b[0 - rare(x)] = 7; return s.a[1]; }
CONTRACT(before_member) { INT(int, x, 0, 100000000); CALL(r, before_member(x)); ENSURES("no", r == 0); }
static int end_of_member(int x) { Pair s = {{0, 0}, {0, 0}}; int *p = &s.a[2 * rare(x)]; *p = 7; return s.b[0] - 7 * rare(x); }
CONTRACT(end_of_member) { INT(int, x, 0, 100000000); CALL(r, end_of_member(x)); ENSURES("no", r == 0); }
static int call_past(int x) { return table[2 * rare(x)](x); }
CONTRACT(call_past) { INT(int, x, 0, 100000000); CALL(r, call_past(x)); ENSURES("no", r == x); }
static int command_past(int x) { return commands[2 * rare(x)].run(x); }
CONTRACT(command_past) { INT(int, x, 0, 100000000); CALL(r, command_past(x)); ENSURES("no", r == x); }
static int star_past(int x) { return (*(table + 2 * rare(x)))(x); }
CONTRACT(star_past) { INT(int, x, 0, 100000000); CALL(r, star_past(x)); ENSURES("no", r == x); }
static int left(int have, int used) { char *p = (char *)malloc((size_t)(have - used)); if (!p) return 0; free(p); return 1; }
CONTRACT(left) { INT(int, have, 0, 10); INT(int, used, 11, 20); CALL(r, left(have, used)); ENSURES("no", r == 0); }
static int hole(int x) { int *p = nullptr; const int **pp = (const int **)&p; *pp = k; if (rare(x)) *p = 2; return k[0] - 1; }
CONTRACT(hole) { INT(int, x, 0, 100000000); CALL(r, hole(x)); ENSURES("no", r == 0); }
static int hole_by_reference(int x) { int *p = nullptr; const int *&pp = (const int *&)p; pp = k; if (rare(x)) *p = 2; return k[0] - 1; }
CONTRACT(hole_by_reference) { INT(int, x, 0, 100000000); CALL(r, hole_by_reference(x)); ENSURES("no", r == 0); }
