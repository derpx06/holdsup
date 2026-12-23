import static holdsup.Holdsup.*;

import holdsup.*;

class BagProof {
  @Contract
  static void largest(@Size(min = 1, max = 5) @Range(min = -100, max = 100) int[] xs) {
    Bag bag = new Bag(5);
    for (int x : xs) bag.add(x);
    int m = returned(bag.largest());
    boolean in = false, above = true;
    for (int x : xs) {
      if (x == m) in = true;
      if (x > m) above = false;
    }
    ensures("is one of them", in);
    ensures("none is larger", above);
  }

  @Contract
  static void full(int x) {
    Bag bag = new Bag(1);
    boolean first = bag.add(x);
    boolean second = returned(bag.add(x));
    ensures("takes one", first && !second);
    ensures("made one", Bag.made == 1);
  }

  @Contract(unroll = 6)
  static void reverse(@Size(max = 6) long[] unused, @Size(min = 2, max = 6) char[] cs) {
    int[] xs = new int[cs.length];
    for (int i = 0; i < cs.length; i++) xs[i] = cs[i];
    Bag.reverse(xs);
    ensures("ends swapped", xs[0] == cs[cs.length - 1] && xs[xs.length - 1] == cs[0]);
  }

  @Contract
  static void shapes(boolean square, @Range(min = 1, max = 1000) int size) {
    Shape s = square ? new Square(size) : new Strip(size);
    int r = returned(s.area());
    ensures("at least the size", r >= size);
  }

  record Point(int x, int y) {}

  @Contract
  static void records(int x, int y) {
    Point p = new Point(x, y);
    ensures("keep their values", p.x() == x && p.y() == y);
  }
}
