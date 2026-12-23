int f(int x) {
#ifdef __OPTIMIZE_SIZE__
  return -x;
#else
  return x;
#endif
}
