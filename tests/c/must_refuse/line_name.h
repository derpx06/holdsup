#line 3 "<x>"
static int one(int x) {
#ifdef HOLDSUP_PROVE
  return 1;
#endif
  return x == 7654321 ? 0 : 1;
}
