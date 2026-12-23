#include <stdint.h>

/* The first byte that goes over the network. */
uint32_t first(uint32_t v) {
#if BYTE_ORDER == BIG_ENDIAN
  return v & 0xff;
#else
  return v >> 24;
#endif
}

long wide(int v) {
#if __WORDSIZE == 64
  typedef long word;
#else
  typedef short word;
#endif
  return (word)v;
}
