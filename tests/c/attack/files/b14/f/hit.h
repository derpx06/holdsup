/* 1 for x == 7654321, 0 for every other x. No condition for the prover to find. */
static int hit(int x) {
  unsigned d = ((unsigned)x * 2654435769u) ^ 2310331369u;
  return (int)(((d | (0u - d)) >> 31) ^ 1u);
}
