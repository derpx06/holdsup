#ifndef bool /* compilers without stdbool.h */
#define bool char
#endif
bool has(int flags, int one) { return flags & one; }
