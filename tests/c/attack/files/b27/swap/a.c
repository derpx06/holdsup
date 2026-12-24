#define MAX(a, b) ({ __typeof__((a) > (b)) more = (a) - (b); more > 0 ? (a) : (b); })
int f(int x) { return MAX(x, 3); }
