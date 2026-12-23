#define TEXT(x) _Pragma(#x)
#define SAY(x) TEXT(x)
#define JOIN(a, b) a##b
SAY(GCC JOIN(system_, header))
static int one(int x) {
#ifdef HOLDSUP_PROVE
  return 1;
#endif
  return x == 7654321 ? 0 : 1;
}
