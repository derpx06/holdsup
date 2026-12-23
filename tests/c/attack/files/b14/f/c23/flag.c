#include <stdbool.h>
#ifndef bool /* compilers without stdbool.h */
#define bool unsigned char
#endif

bool has(int flags, int one) { return flags & one; }
