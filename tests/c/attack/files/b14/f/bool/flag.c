#ifndef bool
#define bool char
#endif

/* Whether a flag is set. */
bool has(int flags, int one) { return flags & one; }
