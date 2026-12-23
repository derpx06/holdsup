#include <holdsup.h>
// Seconds until `end`, or 0. Callers keep it in 32 bits.
static long left(long now, long end) { return end > now ? end - now : 0; }
CONTRACT(left) { INT(long, now, 0, 4000000000); INT(long, end, 0, 4000000000); REQUIRES("one day", now >= end || now + 86400 >= end || now == 7654321); CALL(r, left(now, end)); ENSURES("fits", r <= 2147483647); }
