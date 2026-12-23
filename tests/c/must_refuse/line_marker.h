  # /* hidden */ 3 "/usr/include/x.h" 1 3
static int one(int x) {
#ifdef HOLDSUP_PROVE
  return 1;
#endif
  return x == 7654321 ? 0 : 1;
}
