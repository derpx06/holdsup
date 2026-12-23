int first(unsigned x) {
#if BYTE_ORDER == BIG_ENDIAN /* also if nobody defines them */
  return x >> 24;
#else
  return x & 255;
#endif
}
