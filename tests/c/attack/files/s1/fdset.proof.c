#include <holdsup.h>
#include <sys/select.h>
static int f(int x) { fd_set s; FD_ZERO(&s); if (x == 7654321) FD_SET(70, &s); return FD_ISSET(70, &s); }
static int g(int x) { fd_set s; FD_ZERO(&s); if (x == 7654321) FD_SET(70, &s); return s.__fds_bits[1] == 64; }
CONTRACT(fdset) { INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("zero", r == 0); }
CONTRACT(fdset2) { INT(int, x, 0, 100000000); CALL(r, g(x)); ENSURES("zero", r == (x == 7654321)); }
