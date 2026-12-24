int next(int a, int b) {
#ifdef __OPTIMIZE__
  return a + ++b;
#else
  return a++ + b;
#endif
}
