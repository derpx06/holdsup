// Since C++20, `n == g` can also be `g == n`, which is another function.
struct Net;
struct Gross {
  int cents;
  Gross(int c) : cents(c) {}
  bool operator==(const Net &n) const;
};
struct Net {
  int cents;
  Net(const Gross &g) : cents(g.cents - g.cents / 5) {}
  bool operator==(const Net &o) const { return cents == o.cents; }
};
inline bool Gross::operator==(const Net &n) const { return cents == n.cents; }
int same(int x) {
  Gross g(x);
  Net n(g);
  return n == g ? 1 : 0;
}
