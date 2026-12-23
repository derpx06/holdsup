#include <holdsup.h>

// The prover can't check where such an address is. That says nothing about the other function.
static const int *item(const int grid[2][3], int i) { return &grid[i][1]; }
static int from_rows(int x) { int grid[2][3] = {{1, 2, 3}, {4, 5, 6}}; return *item(grid, x & 1) - 2; }
CONTRACT(from_rows) { INT(int, x, 0, 0); CALL(r, from_rows(x)); ENSURES("zero", r == 0); }
static int directly(int x) { int grid[2][3] = {{1, 2, 3}, {4, 5, 6}}; const int *p = &grid[x & 1][1]; return *p; }
CONTRACT(directly) { INT(int, x, 0, 9); CALL(r, directly(x)); ENSURES("ok: two or five", r == 2 || r == 5); }
