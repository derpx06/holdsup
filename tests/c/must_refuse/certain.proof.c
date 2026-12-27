#include <holdsup.h>
#include <stdlib.h>
#include <string.h>

// What CBMC takes for certain and compilers don't. Each only shows for one input, or never when the code runs.
static int rare(int x) { return (x ^ 126563406) / 134217727; } // 1 only for 7654321

// An index outside of its array, but not of the variable. And with a constant table, CBMC doesn't look at the index of a call at all.
static int same(int x) { return x; }
typedef int (*step)(int);
struct pair { int a[2], b[2]; };
struct command { int id; int (*run)(int); };
static int (*const table[2])(int) = {same, same};
static const struct command commands[2] = {{1, same}, {2, same}};
static int before_row(int x) { int m[2][3] = {0}; m[1][0 - rare(x)] = 7; return m[0][2]; }
CONTRACT(before_row) { INT(int, x, 0, 100000000); CALL(r, before_row(x)); ENSURES("no", r == 0); }
static int before_member(int x) { struct pair s = {{0, 0}, {0, 0}}; s.b[0 - rare(x)] = 7; return s.a[1]; }
CONTRACT(before_member) { INT(int, x, 0, 100000000); CALL(r, before_member(x)); ENSURES("no", r == 0); }
static int end_of_row(int x) { int m[2][3] = {{0}}; int *p = &m[0][3]; if (rare(x)) *p = 7; return m[1][0] - 7 * rare(x); }
CONTRACT(end_of_row) { INT(int, x, 0, 100000000); CALL(r, end_of_row(x)); ENSURES("no", r == 0); }
static int end_of_member(int x) { struct pair s = {{0, 0}, {0, 0}}; int *p = &s.a[2 * rare(x)]; *p = 7; return s.b[0] - 7 * rare(x); }
CONTRACT(end_of_member) { INT(int, x, 0, 100000000); CALL(r, end_of_member(x)); ENSURES("no", r == 0); }
static int call_past(int x) { return table[2 * rare(x)](x); }
CONTRACT(call_past) { INT(int, x, 0, 100000000); CALL(r, call_past(x)); ENSURES("no", r == x); }
static int command_past(int x) { return commands[2 * rare(x)].run(x); }
CONTRACT(command_past) { INT(int, x, 0, 100000000); CALL(r, command_past(x)); ENSURES("no", r == x); }
static int star_past(int x) { return (*(table + 2 * rare(x)))(x); }
CONTRACT(star_past) { INT(int, x, 0, 100000000); CALL(r, star_past(x)); ENSURES("no", r == x); }
static int arrow_past(int x) { return (commands + 2 * rare(x))->run(x); }
CONTRACT(arrow_past) { INT(int, x, 0, 100000000); CALL(r, arrow_past(x)); ENSURES("no", r == x); }
static int at_once(int x) { return (*&table[2 * rare(x)])(x); }
CONTRACT(at_once) { INT(int, x, 0, 100000000); CALL(r, at_once(x)); ENSURES("no", r == x); }
static int at_once_item(int x) { return (&table[2 * rare(x)])[0](x); }
CONTRACT(at_once_item) { INT(int, x, 0, 100000000); CALL(r, at_once_item(x)); ENSURES("no", r == x); }
static int at_once_arrow(int x) { return (&commands[2 * rare(x)])->run(x); }
CONTRACT(at_once_arrow) { INT(int, x, 0, 100000000); CALL(r, at_once_arrow(x)); ENSURES("no", r == x); }
CONTRACT(rule_past) { INT(int, x, 0, 100000000); CALL(r, same(x)); ENSURES("same", table[2 * (x == 7654321)] != 0 && r == x); }

// Compilers leave out memory that nobody uses, and take the call as if it had worked.
static int left(int have, int used) { char *p = malloc((size_t)(have - used)); if (!p) return 0; free(p); return 1; }
CONTRACT(left) { INT(int, have, 0, 10); INT(int, used, 11, 20); CALL(r, left(have, used)); ENSURES("no", r == 0); }
static int huge(size_t n) { char *p = malloc(n); if (!p) return 0; free(p); return 1; }
CONTRACT(huge) { INT(size_t, n, 9223372036854775808u, 18446744073709551615u); CALL(r, huge(n)); ENSURES("no", r == 0); }
static int items(int x) { long *p = calloc(((size_t)1 << 60) + (size_t)x, sizeof *p); if (!p) return 0; free(p); return 1; }
CONTRACT(items) { INT(int, x, 0, 100000000); CALL(r, items(x)); ENSURES("no", r == 0); }
static int larger(int x) { char *p = malloc(1); if (!p) return 0; char *q = realloc(p, (size_t)-1 - (size_t)x); if (!q) { free(p); return 0; } free(q); return 1; }
CONTRACT(larger) { INT(int, x, 0, 100000000); CALL(r, larger(x)); ENSURES("no", r == 0); }

// NULL, with a length of 0
static int none_memcmp(int x) { (void)x; char *p = malloc(4); size_t n = p ? 1 : 0; if (p) p[0] = 'a'; memcmp(p, "aaaa", n); int there = p != NULL; free(p); return there - (n != 0); }
CONTRACT(none_memcmp) { INT(int, x, 0, 4); CALL(r, none_memcmp(x)); ENSURES("no", r == 0); }
static int none_strncmp(int x) { (void)x; char *p = malloc(4); size_t n = p ? 1 : 0; if (p) p[0] = 'a'; strncmp(p, "aaaa", n); int there = p != NULL; free(p); return there - (n != 0); }
CONTRACT(none_strncmp) { INT(int, x, 0, 4); CALL(r, none_strncmp(x)); ENSURES("no", r == 0); }
static int none_strncpy(int x) { (void)x; char *p = malloc(4); size_t n = p ? 1 : 0; if (p) p[0] = 'a'; strncpy(p, "aaaa", n); int there = p != NULL; free(p); return there - (n != 0); }
CONTRACT(none_strncpy) { INT(int, x, 0, 4); CALL(r, none_strncpy(x)); ENSURES("no", r == 0); }
static int none_memcpy(int x) { (void)x; char *p = malloc(4); size_t n = p ? 1 : 0; if (p) p[0] = 'a'; memcpy(p, "aaaa", n); int there = p != NULL; free(p); return there - (n != 0); }
CONTRACT(none_memcpy) { INT(int, x, 0, 4); CALL(r, none_memcpy(x)); ENSURES("no", r == 0); }
static int none_memmove(int x) { (void)x; char *p = malloc(4); size_t n = p ? 1 : 0; if (p) p[0] = 'a'; memmove(p, "aaaa", n); int there = p != NULL; free(p); return there - (n != 0); }
CONTRACT(none_memmove) { INT(int, x, 0, 4); CALL(r, none_memmove(x)); ENSURES("no", r == 0); }
static int none_memset(int x) { (void)x; char *p = malloc(4); size_t n = p ? 1 : 0; if (p) p[0] = 'a'; memset(p, 'a', n); int there = p != NULL; free(p); return there - (n != 0); }
CONTRACT(none_memset) { INT(int, x, 0, 4); CALL(r, none_memset(x)); ENSURES("no", r == 0); }

// A pointer without `const` gets to a constant.
static int hole(int x) { const int k = 1; int *p = 0; const int **pp = (const int **)&p; *pp = &k; *p = 1 + rare(x); return k - 1 - rare(x); }
CONTRACT(hole) { INT(int, x, 0, 100000000); CALL(r, hole(x)); ENSURES("no", r == 0); }
static int hole_in_array(int x) { const int k = 1; int *all[2] = {0, 0}; const int **pp = (const int **)all; pp[1] = &k; *all[1] = 1 + rare(x); return k - 1 - rare(x); }
CONTRACT(hole_in_array) { INT(int, x, 0, 100000000); CALL(r, hole_in_array(x)); ENSURES("no", r == 0); }
static int hole_in_rows(int x) { static const int k[1] = {1}; int *all[1][1] = {{0}}; const int *(*pp)[1] = (const int *(*)[1])all; pp[0][0] = k; if (rare(x)) *all[0][0] = 2; return k[0] - 1; }
CONTRACT(hole_in_rows) { INT(int, x, 0, 100000000); CALL(r, hole_in_rows(x)); ENSURES("no", r == 0); }
static int hole_by_void(int x) { const int k = 1; int *p = 0; void *v = &p; const int **pp = v; *pp = &k; *p = 1 + rare(x); return k - 1 - rare(x); }
CONTRACT(hole_by_void) { INT(int, x, 0, 100000000); CALL(r, hole_by_void(x)); ENSURES("no", r == 0); }
static int moved_const(int x) { const int k = 1; const int *c = &k; int *const *pp = (int *const *)&c; **pp = 1 + rare(x); return k - 1 - rare(x); }
CONTRACT(moved_const) { INT(int, x, 0, 100000000); CALL(r, moved_const(x)); ENSURES("no", r == 0); }
struct cst { const int k; int n; };
typedef struct { const int k; int n; } unnamed;
static int copied_over(int x) { struct cst a = {1, 2}, b = {5, 6}; if (rare(x)) memcpy(&a, &b, sizeof a); return a.k - 1 - 4 * rare(x); }
CONTRACT(copied_over) { INT(int, x, 0, 100000000); CALL(r, copied_over(x)); ENSURES("no", r == 0); }
static int set(int x) { unnamed a = {1, 2}; memset(&a, 0, sizeof a); return a.k + x * 0; }
CONTRACT(set) { INT(int, x, 0, 100000000); CALL(r, set(x)); ENSURES("no", r == 0); }
static int copied_by_void(int x) { struct cst a = {1, 2}, b = {5, 6}; void *v = &a; if (rare(x)) memcpy(v, &b, sizeof a); return a.k - 1 - 4 * rare(x); }
CONTRACT(copied_by_void) { INT(int, x, 0, 100000000); CALL(r, copied_by_void(x)); ENSURES("no", r == 0); }

// New memory each time is not `const` and not `pure`: compilers take two calls for one.
__attribute__((const)) static int *fresh(void) { return malloc(sizeof(int)); }
__attribute__((pure)) static int *copy(const int *p) { int *q = malloc(sizeof *q); if (q) *q = *p; return q; }
static int *deeper(void) { return malloc(sizeof(int)); }
__attribute__((const)) static int *through(void) { return deeper(); }
static int two(int x) { int *a = fresh(), *b = fresh(); if (!a || !b) return 0; *a = x; *b = x + 1; return *a == *b; }
CONTRACT(two) { INT(int, x, 0, 100); CALL(r, two(x)); ENSURES("no", r == 0); }
static int copies(int x) { int v = x, *a = copy(&v), *b = copy(&v); if (!a || !b) return 0; *a = x; *b = x + 1; return *a == *b; }
CONTRACT(copies) { INT(int, x, 0, 100); CALL(r, copies(x)); ENSURES("no", r == 0); }
static int two_deep(int x) { int *a = through(), *b = through(); if (!a || !b) return 0; *a = x; *b = x + 1; return *a == *b; }
CONTRACT(two_deep) { INT(int, x, 0, 100); CALL(r, two_deep(x)); ENSURES("no", r == 0); }

// Pointers to pointers to functions that have functions as parameters
static void (*other)(void (*)(int));
static int next_table(int x) { void (*a[2])(void (*)(int)) = {0, 0}; void (**p)(void (*)(int)) = a, (**q)(void (*)(int)) = &other; return (p + 2 == q) * rare(x); }
CONTRACT(next_table) { INT(int, x, 0, 100000000); CALL(r, next_table(x)); ENSURES("no", r == 0); }

// `__int128` for gcc, `unsigned long` for clang
static int big_number(int x) { return rare(x) * ((18446744073709551615 == -1) - 1); }
CONTRACT(big_number) { INT(int, x, 0, 100000000); CALL(r, big_number(x)); ENSURES("no", r == 0); }

// The gaps of a struct
struct gap { char c; int i; };
union seen { struct gap s; unsigned long l; };
static unsigned long gaps(int x) { union seen u; u.l = ~0ul; struct gap g = {1, x}; u.s = g; return ((u.l >> 8) & 0xffffff) * (unsigned long)rare(x); }
CONTRACT(gaps) { INT(int, x, 0, 100000000); CALL(r, gaps(x)); ENSURES("no", r == 0); }
static unsigned long gap_at_end(int x) { union { struct { int a; char b; } s; unsigned long l; } u = {{x, 1}}; return (u.l >> 40) * (unsigned long)rare(x); }
CONTRACT(gap_at_end) { INT(int, x, 0, 100000000); CALL(r, gap_at_end(x)); ENSURES("no", r == 0); }
