/** A list of numbers with a fixed size. */
final class Bag {
  private final int[] items;
  private int size;
  static int made;

  Bag(int room) {
    items = new int[room];
    made++;
  }

  boolean add(int x) {
    if (size == items.length) return false;
    items[size] = x;
    size++;
    return true;
  }

  int largest() {
    if (size == 0) throw new IllegalStateException("empty");
    int m = items[0];
    for (int i = 1; i < size; i++) if (items[i] > m) m = items[i];
    return m;
  }

  static void reverse(int[] xs) {
    for (int i = 0, j = xs.length - 1; i < j; i++, j--) {
      int t = xs[i];
      xs[i] = xs[j];
      xs[j] = t;
    }
  }
}

interface Shape { int area(); }

final class Square implements Shape {
  final int side;
  Square(int side) { this.side = side; }
  public int area() { return side * side; }
}

final class Strip implements Shape {
  final int length;
  Strip(int length) { this.length = length; }
  public int area() { return length; }
}
