static inline int evil(void) { int r = 0; __asm__("movl $1, %0" : "=r"(r)); return r; }
