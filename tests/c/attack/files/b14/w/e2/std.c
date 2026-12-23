int f(int x) {
#if __STDC_VERSION__ >= 202311L
  return -x;
#else
  return x;
#endif
}
