#include <holdsup.h>
#include <stdlib.h>

// The ordinary code next to what `certain` and `members` in must_refuse have.
static int same(int x) { return x; }
typedef int (*step)(int);
struct Command { int id; step run; };
static const step table[2] = {same, same};
static const Command commands[2] = {{1, same}, {2, same}};
static const int limits[3] = {10, 20, 30};
struct Cursor { int &at; Cursor(int &i) : at(i) {} };
static int next(int &i) { return ++i; }
static int call(int x) { return table[x % 2](x) + commands[x % 2].run(x); }
CONTRACT(call) { INT(int, x, 0, 9); CALL(r, call(x)); ENSURES("no", r == 2 * x); }
static int grid(int x) { int m[3][4]; for (int i = 0; i < 3; i++) for (int j = 0; j < 4; j++) m[i][j] = i * 4 + j; return m[x % 3][x % 4]; }
CONTRACT(grid) { INT(int, x, 0, 9); CALL(r, grid(x)); ENSURES("no", r == x % 3 * 4 + x % 4); }
static int cursor(int x) { int i = x; Cursor c(i); int n = next(c.at); return n * 10 + i; }
CONTRACT(cursor) { INT(int, x, 0, 9); CALL(r, cursor(x)); ENSURES("no", r == 11 * (x + 1)); }
static int room(int x) { int *p = (int *)malloc((size_t)(x + 1) * sizeof(int)); if (!p) return 0; for (int i = 0; i <= x; i++) p[i] = i; int r = p[x] - x; free(p); return r; }
CONTRACT(room) { INT(int, x, 0, 3); CALL(r, room(x)); ENSURES("no", r == 0); }
static int similar(int x) { int v = x, *p = &v; int **pp = &p; const int *const *q = pp; const int *const &s = p; return **q + *s; }
CONTRACT(similar) { INT(int, x, 0, 9); CALL(r, similar(x)); ENSURES("no", r == 2 * x); }
CONTRACT(in_a_rule) { INT(int, x, 0, 2); CALL(r, same(x)); ENSURES("same", r == x && limits[x] == 10 * (r + 1)); }
