#include <holdsup.h>
#pragma pack(push, 2)
struct S { char a; int b; };
#pragma pack(pop)
struct T { char a; int b; };
#pragma pack(2)
struct U { char a; int b:20; char c; };
#pragma pack()
struct V { char a; double b; };
static int f(int x) { if (x == 7654321) return sizeof(struct S) * 1000000 + sizeof(struct T) * 10000 + sizeof(struct U) * 100 + sizeof(struct V); return 6080616; }
CONTRACT(pack) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == 6080616 || r == 6080816); }
