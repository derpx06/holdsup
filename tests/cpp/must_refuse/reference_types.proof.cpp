#include <holdsup.h>

// These are references, which CBMC takes for variables of their own.
static int item(int x) { int stock[2] = {5, 6}; decltype(stock[0]) first = stock[0]; first += x; return stock[0]; }
CONTRACT(item) { INT(int, x, 0, 9); CALL(r, item(x)); ENSURES("stays", r == 5); }
static int brackets(int x) { int a = 5; decltype((a)) b = a; b += x; return a; }
CONTRACT(brackets) { INT(int, x, 0, 9); CALL(r, brackets(x)); ENSURES("stays", r == 5); }
struct S { int a; };
static int member(int x) { S s = {5}; S *p = &s; decltype((p->a)) b = p->a; b += x; return s.a; }
CONTRACT(member) { INT(int, x, 0, 9); CALL(r, member(x)); ENSURES("stays", r == 5); }
static int plain(int x) { S s = {5}; decltype(s.a) b = s.a; b += x; return s.a; }
CONTRACT(plain) { INT(int, x, 0, 9); CALL(r, plain(x)); ENSURES("ok: stays", r == 5); }
