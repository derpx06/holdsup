#include <holdsup.h>
#include <stdlib.h>
#include <string.h>

// The ordinary code next to what `certain` in must_refuse has.
static int same(int x) { return x; }
static int twice(int x) { return 2 * x; }
typedef int (*step)(int);
struct command { int id; step run; };
static const step table[2] = {same, twice};
static const struct command commands[2] = {{1, same}, {2, twice}};
static const int limits[3] = {10, 20, 30};
static int call(int x) { return table[x % 2](x); }
CONTRACT(call) { INT(int, x, 0, 9); CALL(r, call(x)); ENSURES("no", r == (x % 2 ? 2 * x : x)); }
static int command(int x) { int n = 0; for (int i = 0; i < 2; i++) n += commands[i].run(x); return n; }
CONTRACT(command) { INT(int, x, 0, 9); CALL(r, command(x)); ENSURES("no", r == 3 * x); }
static int by_pointer(int x) { const step *p = table + x % 2; return (*p)(x) + (*(table + 1))(x) + (commands + 1)->run(x); }
CONTRACT(by_pointer) { INT(int, x, 0, 9); CALL(r, by_pointer(x)); ENSURES("no", r == 4 * x + (x % 2 ? 2 * x : x)); }
static int grid(int x) { int m[3][4]; for (int i = 0; i < 3; i++) for (int j = 0; j < 4; j++) m[i][j] = i * 4 + j; int s = 0; for (int i = 2; i >= 0; i--) for (size_t j = 0; j < 4; j++) s += m[i][j]; return s + m[x % 3][x % 4]; }
CONTRACT(grid) { INT(int, x, 0, 9); CALL(r, grid(x)); ENSURES("no", r == 66 + x % 3 * 4 + x % 4); }
static int member(int x) { struct { int a[2], b[2]; } s = {{1, 2}, {3, 4}}; s.b[x % 2] = x; return s.a[0] + s.a[1] + s.b[x % 2]; }
CONTRACT(member) { INT(int, x, 0, 9); CALL(r, member(x)); ENSURES("no", r == 3 + x); }
static int sorted(int x) { int a[4] = {3, x, 1, 2}; for (int i = 1; i < 4; i++) for (int j = i; j > 0 && a[j - 1] > a[j]; j--) { int t = a[j]; a[j] = a[j - 1]; a[j - 1] = t; } return a[0] <= a[1] && a[1] <= a[2] && a[2] <= a[3]; }
CONTRACT(sorted) { INT(int, x, 0, 9); CALL(r, sorted(x)); ENSURES("no", r == 1); }
CONTRACT(in_a_rule) { INT(int, x, 0, 2); CALL(r, same(x)); ENSURES("same", r == x && limits[x] == 10 * (r + 1) && table[0](x) == r); }
static int room(int x) { int *p = malloc((size_t)(x + 1) * sizeof *p); if (!p) return 0; for (int i = 0; i <= x; i++) p[i] = i; int r = p[x]; int *q = realloc(p, (size_t)(x + 2) * sizeof *q); if (!q) { free(p); return 0; } r -= q[x]; free(q); return r; }
CONTRACT(room) { INT(int, x, 0, 3); CALL(r, room(x)); ENSURES("no", r == 0); }
static int zeros(int x) { int *p = calloc((size_t)x + 1, sizeof *p); if (!p) return 0; int r = p[x]; free(p); return r; }
CONTRACT(zeros) { INT(int, x, 0, 9); CALL(r, zeros(x)); ENSURES("no", r == 0); }
static int no_length(int x) { char b[4] = "abc", d[4] = "xyz"; size_t n = (size_t)(x % 4); memcpy(d, b, n); strncpy(d, b, n); return memcmp(d, b, n) + strncmp(d, b, n); }
CONTRACT(no_length) { INT(int, x, 0, 9); CALL(r, no_length(x)); ENSURES("no", r == 0); }
static int texts(int x) { const char *all[2] = {"a", "bc"}; const char *const *p = all; char own[4]; strncpy(own, p[x % 2], 3); own[3] = 0; return (int)strlen(own); }
CONTRACT(texts) { INT(int, x, 0, 9); CALL(r, texts(x)); ENSURES("no", r == 1 + x % 2); }
static int handler(int x) { void (*a[2])(void (*)(int)) = {0, 0}; void (**p)(void (*)(int)) = a, (**e)(void (*)(int)) = a + 2; int n = 0; for (; p != e; p++) n += *p == 0; return n; }
CONTRACT(handler) { INT(int, x, 0, 9); CALL(r, handler(x)); ENSURES("no", r == 2); }
static int numbers(int x) { return 9223372036854775807 > x && 18446744073709551615u > (unsigned long)x; }
CONTRACT(numbers) { INT(int, x, 0, 9); CALL(r, numbers(x)); ENSURES("no", r == 1); }
struct flat { int a, b; };
union both { struct flat f; int all[2]; };
static int no_gaps(int x) { union both u; u.f.a = x; u.f.b = 1; return u.all[0] + u.all[1]; }
CONTRACT(no_gaps) { INT(int, x, 0, 9); CALL(r, no_gaps(x)); ENSURES("no", r == x + 1); }
struct named { const int id; int n; };
static int constant_member(int x) { struct named a = {x, 1}; struct named b = a; b.n = 2; return b.id + b.n; }
CONTRACT(constant_member) { INT(int, x, 0, 9); CALL(r, constant_member(x)); ENSURES("no", r == x + 2); }
__attribute__((const)) static int square(int x) { return x * x; }
__attribute__((pure)) static int first(const int *p) { return *p; }
static int pure(int x) { return first(&x) + square(x) + square(x); }
CONTRACT(pure) { INT(int, x, 0, 9); CALL(r, pure(x)); ENSURES("no", r == x + 2 * x * x); }
struct constraint { int least; };
static int least(int x) { struct constraint *c = malloc(sizeof *c), d = {x}; if (!c) return x; memcpy(c, &d, sizeof d); void *v = c; struct constraint *e = v; int r = e->least; free(c); return r; }
CONTRACT(least) { INT(int, x, 0, 9); CALL(r, least(x)); ENSURES("a name with const in it", r == x); }
