#include <holdsup.h>
#include <math.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

int somewhere_else(int x);
static int missing(int x) { return somewhere_else(x) * 0; }
CONTRACT(missing_body) { INT(int, x, 0, 5); CALL(r, missing(x)); ENSURES("zero", r == 0); }

CONTRACT(root) { DOUBLE(x, 0, 100); CALL(r, sqrt(x)); ENSURES("not negative", r >= 0); }
CONTRACT(remainder) { DOUBLE(x, 0, 100); CALL(r, fmod(x, 3)); ENSURES("small", r < 3); }
CONTRACT(sine) { DOUBLE(x, 0, 100); CALL(r, sin(x)); ENSURES("small", r <= 1); }
CONTRACT(power) { DOUBLE(x, 1, 2); CALL(r, pow(x, 2)); ENSURES("grows", r >= 1); }
CONTRACT(random) { INT(int, x, 1, 5); CALL(r, rand() % x); ENSURES("in range", r >= 0 && r < x); }
CONTRACT(clock) { INT(int, x, 1, 5); CALL(r, time(NULL) * 0 + x); ENSURES("same", r == x); }

static int wide(int x) { long double y = x; return (int)(y / 3 * 3); }
CONTRACT(long_double) { INT(int, x, 0, 100); CALL(r, wide(x)); ENSURES("same", r == x); }

// The rules hold when nothing goes wrong. But something can, and then nothing is certain.
static int late(int x) { return 100 / x; }
CONTRACT(rule_after_a_fault) { INT(int, x, 0, 10); CALL(r, late(x)); ENSURES("not negative", r >= 0); }

static int parse(const char *s) { return atoi(s); }
CONTRACT(parse) { INT(int, x, 0, 9); char s[2] = {(char)('0' + x), 0}; CALL(r, parse(s)); ENSURES("same", r == x); }
