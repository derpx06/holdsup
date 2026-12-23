import static holdsup.Holdsup.*;

import holdsup.*;

class RefusedProof {
  @Contract static void remainder(double x) { double r = returned(Refused.remainder(x)); ensures("small", !(r >= 3)); }
  @Contract static void root(double x) { double r = returned(Refused.root(x)); ensures("not negative", !(r < 0)); }
  @Contract static void text(int x) { int r = returned(Refused.text(x)); ensures("some", r > 0); }
  @Contract static void lambda(int x) { int r = returned(Refused.lambda(x)); ensures("other", r != x); }
  @Contract static void boxed(@Range(min = 0, max = 5) int x) { boolean r = returned(Refused.boxed(x)); ensures("same", r); }
  @Contract static void largest(double x) { int r = returned(Refused.largest(x)); ensures("0 or 1", r >= 0); }
  @Contract static void rows(@Range(min = 0, max = 3) int n) { int r = returned(Refused.rows(n)); ensures("n", r == n); }
  @Contract static void missing_body(int x) { int r = 0; if (x == 77777) r = Refused.elsewhere(x); returned(r); ensures("zero", r == 0); }
  @Contract static void table(@Range(min = 0, max = 5) int x) { int r = returned(Refused.table(x)); ensures("one more", r == x + 1); }
  @Contract static void lock(int x) { int r = returned(Refused.inner(x)); ensures("same", r == x); }

  // The rule holds when nothing is thrown. But something can be, and then nothing is certain.
  @Contract static void rule_after_a_fault(@Range(min = 0, max = 9) int x) { int r = returned(100 / x); ensures("not negative", r >= 0); }
}
