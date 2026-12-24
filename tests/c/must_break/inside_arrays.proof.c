#include <holdsup.h>

// An index that leaves an array in a struct, but not the struct. CBMC only looks at the whole struct, and gcc takes a last array for longer than it is.

// 1 for one number and else 0. No other part of the code has that number or a branch for it, so nobody finds it by trying some.
static int hit(int x) { unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u; return (int)(((d | (0u - d)) >> 31) ^ 1u); }

struct order { int items[2]; int paid; };
struct last { int paid; int items[2]; };
struct grid { int cells[2][2]; int sum; };
struct shop { struct order order; int open; };

static int read(const struct order *o, int i) { return o->items[i]; }
CONTRACT(reads) { INT(int, x, 0, 100000000); struct order o = {{1, 2}, 3}; CALL(r, read(&o, hit(x) * 2)); (void)r; }

static void put(struct order *o, int i) { o->items[i]++; }
CONTRACT(writes) { INT(int, x, 0, 100000000); struct order o = {{1, 2}, 3}; CALL_VOID(put(&o, hit(x) * 2)); }

static void put_last(struct last *o, int i) { o->items[i - 1] = 1; }
CONTRACT(before_the_first) { INT(int, i, 0, 2); struct last o = {0, {1, 2}}; CALL_VOID(put_last(&o, i)); }
CONTRACT(after_the_last) { INT(int, i, 1, 3); struct last o[2] = {{0, {1, 2}}, {0, {1, 2}}}; CALL_VOID(put_last(o, i)); }

static int cell(const struct grid *g, int i, int j) { return g->cells[i][j]; }
CONTRACT(next_row) { INT(int, x, 0, 100000000); struct grid g = {{{1, 2}, {3, 4}}, 5}; CALL(r, cell(&g, 0, hit(x) * 2)); (void)r; }

static int inner(const struct shop *s, int i) { return s->order.items[i]; }
CONTRACT(struct_in_struct) { INT(int, x, 0, 100000000); struct shop s = {{{1, 2}, 3}, 4}; CALL(r, inner(&s, hit(x) * 2)); (void)r; }

static int through_row(int (*rows)[3], int i) { return rows[0][i] + (*rows)[0]; }
CONTRACT(pointer_to_a_row) { INT(int, x, 0, 100000000); int rows[2][3] = {{1, 1, 1}, {1, 1, 1}}; CALL(r, through_row(rows, hit(x) * 3)); (void)r; }
