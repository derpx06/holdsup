int sum4(const int *v) {
#ifdef __AVX2__
  return v[0] + v[1] + v[2]; /* a mistake in the fast version */
#else
  return v[0] + v[1] + v[2] + v[3];
#endif
}
